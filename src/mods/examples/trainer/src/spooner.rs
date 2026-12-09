//! Object editor ("spooner"): place a prop, move it and turn it on six axes, freeze it, delete it,
//! list what was placed.
//!
//! * Moves go through the engine's own `CEntity::SetPosition` ([`Entity::set_position`]), never a
//!   repeated `SET_ENTITY_COORDS`: scripthook-vi's `docs/TRAINER.md` (GPL-3.0) saw that native wait
//!   on the entity's update jobs and the game's watchdog end the game when called over and over.
//! * Rotations: `SET_ENTITY_ROTATION` (0x0121BBE16337CEB2, degrees, order 2), used in game by
//!   Kerosene (MIT). Placed props are frozen with `FREEZE_ENTITY_POSITION` (0x294E68AB82610485) so
//!   they stay where they are put.
//! * Props: Yasmani can only create a prop whose model is in memory, i.e. one of the models of the
//!   objects around the player (`Game::spawn_object`). The page lists those; any other model can
//!   be typed as a hash.
//!
//! Keyboard (menu closed, "Contrôle clavier" on): numpad 4/6 X, 8/2 Y, 9/3 Z; with Ctrl the same
//! keys turn it (8/2 pitch, 9/3 roll, 4/6 yaw); Shift is faster; numpad 5 selects the next object.
//! On a controller: the "Objet sélectionné" page, one row per axis and direction.

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use yasmani::controls;
use yasmani::menu::{Event, Menu, Page, Row};
use yasmani::{Error, Flow, Game, Key, Model, Result, ScriptHandle, TaskId, Vec3};

use crate::extras::{freeze, has, n, say, set_rotation, UNAVAILABLE};

pub const SPOONER: u32 = 43;
const PICK: u32 = 44;
const BY_HASH: u32 = 45;
const PLACED: u32 = 46;
const EDIT: u32 = 47;

const ROW_PICK: usize = 0;
const ROW_HASH: usize = 1;
const ROW_PLACED: usize = 2;
const ROW_KEYS: usize = 3;
const ROW_STEP: usize = 4;
const ROW_DELETE_ALL: usize = 5;

/// Move / turn steps: metres and degrees.
const STEPS: [(f32, f32); 4] = [(0.05, 1.0), (0.25, 5.0), (1.0, 15.0), (5.0, 45.0)];
/// How far around the player to look for prop models, and how many to list.
const PICK_RADIUS: f32 = 120.0;
const PICK_MAX: usize = 60;
/// Where a new prop appears.
const PLACE_AHEAD: f32 = 3.0;

/// Edit page rows: label, axis (0..3 x y z, 3..6 pitch roll yaw), direction.
const MOVES: [(&str, usize, f32); 12] = [
    ("X + (est)", 0, 1.0),
    ("X - (ouest)", 0, -1.0),
    ("Y + (nord)", 1, 1.0),
    ("Y - (sud)", 1, -1.0),
    ("Z + (haut)", 2, 1.0),
    ("Z - (bas)", 2, -1.0),
    ("Tangage +", 3, 1.0),
    ("Tangage -", 3, -1.0),
    ("Roulis +", 4, 1.0),
    ("Roulis -", 4, -1.0),
    ("Lacet +", 5, 1.0),
    ("Lacet -", 5, -1.0),
];
const EDIT_FREEZE: usize = MOVES.len();
const EDIT_DELETE: usize = MOVES.len() + 1;

struct Placed {
    h: ScriptHandle,
    model: Model,
    /// Pitch, roll, yaw in degrees, as last set.
    rot: Vec3,
    frozen: bool,
}

#[derive(Default)]
struct State {
    placed: Vec<Placed>,
    selected: Option<usize>,
    step: usize,
}

pub struct Spooner {
    st: Rc<RefCell<State>>,
    keys_task: Option<TaskId>,
    candidates: Vec<Model>,
    typed: Option<Model>,
}

/// The spooner's state, for the second-pass pages (attachments, saved maps, scale).
static LIVE: crate::more::Shared<Option<Rc<RefCell<State>>>> = crate::more::Shared(RefCell::new(None));

/// The selected placed entity.
pub fn selected() -> Option<ScriptHandle> {
    let l = LIVE.0.borrow();
    let st = l.as_ref()?.borrow();
    st.selected.and_then(|i| st.placed.get(i)).map(|p| p.h)
}

/// Every placed entity: (handle, model, rotation in degrees, frozen).
pub fn placed() -> Vec<(ScriptHandle, Model, Vec3, bool)> {
    let l = LIVE.0.borrow();
    l.as_ref().map_or_else(Vec::new, |s| s.borrow().placed.iter().map(|p| (p.h, p.model, p.rot, p.frozen)).collect())
}

/// Adds an entity placed elsewhere (saved maps) and selects it.
pub fn track(h: ScriptHandle, model: Model, rot: Vec3, frozen: bool) {
    if let Some(s) = LIVE.0.borrow().as_ref() {
        let mut st = s.borrow_mut();
        st.placed.push(Placed { h, model, rot, frozen });
        st.selected = Some(st.placed.len() - 1);
    }
}

impl Default for Spooner {
    fn default() -> Self {
        let st = Rc::new(RefCell::new(State { step: 1, ..State::default() }));
        *LIVE.0.borrow_mut() = Some(st.clone());
        Self {
            st,
            keys_task: None,
            candidates: Vec::new(),
            typed: None,
        }
    }
}

/// Nothing to put back: placed props stay in the world (the game removes them later).
pub fn on_unload(_: &Game<'_>) {}

/// An angle in degrees brought into (-180, 180] (no `fmodf`: the mod links no C library).
fn wrap_deg(a: f32) -> f32 {
    if !a.is_finite() {
        return 0.0;
    }
    let mut a = a;
    while a > 180.0 {
        a -= 360.0;
    }
    while a <= -180.0 {
        a += 360.0;
    }
    a
}

fn step_label(step: usize) -> String {
    let (m, d) = STEPS[step % STEPS.len()];
    format!("{m} m / {d}°").replace('.', ",")
}

fn parse_model(text: &str) -> Option<Model> {
    let t = text.trim();
    let t = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    if t.is_empty() || t.len() > 16 {
        return None;
    }
    u64::from_str_radix(t, 16).ok().filter(|&h| h != 0).map(Model::from_hash)
}

impl State {
    /// Drops placed props that no longer exist.
    fn prune(&mut self, g: &Game<'_>) {
        let before = self.selected.and_then(|i| self.placed.get(i).map(|p| p.h));
        self.placed.retain(|p| g.entity_from_handle(p.h).is_ok());
        self.selected = before.and_then(|h| self.placed.iter().position(|p| p.h == h));
        if self.selected.is_none() && !self.placed.is_empty() {
            self.selected = Some(self.placed.len() - 1);
        }
    }

    /// Moves (axis 0..3, metres) or turns (axis 3..6, degrees) the selected prop.
    fn nudge(&mut self, g: &Game<'_>, axis: usize, amount: f32) -> core::result::Result<(), &'static str> {
        self.prune(g);
        let i = self.selected.ok_or("aucun objet sélectionné")?;
        let p = &mut self.placed[i];
        let e = g.entity_from_handle(p.h).map_err(|_| "l'objet a disparu")?;
        if axis < 3 {
            let mut d = [0.0f32; 3];
            d[axis] = amount;
            let to = e.position().map_err(|_| "l'objet a disparu")? + Vec3::new(d[0], d[1], d[2]);
            match e.set_position(to) {
                Ok(()) => Ok(()),
                Err(Error::Unsupported(_)) => Err("déplacement indisponible pour cet objet"),
                Err(_) => Err("déplacement refusé"),
            }
        } else {
            let mut r = [p.rot.x, p.rot.y, p.rot.z];
            r[axis - 3] = wrap_deg(r[axis - 3] + amount);
            let rot = Vec3::new(r[0], r[1], r[2]);
            if set_rotation(g, p.h, rot) {
                p.rot = rot;
                Ok(())
            } else {
                Err("rotation indisponible")
            }
        }
    }

    fn info(&self, g: &Game<'_>) -> String {
        let Some(p) = self.selected.and_then(|i| self.placed.get(i)) else { return String::from("Aucun objet sélectionné.") };
        let pos = g.entity_from_handle(p.h).and_then(|e| e.position()).unwrap_or(Vec3::new(0.0, 0.0, 0.0));
        format!(
            "Position {:.2} {:.2} {:.2} · rotation {:.0}° {:.0}° {:.0}° · pas {}",
            pos.x,
            pos.y,
            pos.z,
            p.rot.x,
            p.rot.y,
            p.rot.z,
            step_label(self.step)
        )
    }
}

/// One keyboard tick of the edit mode.
fn keys_step(g: &Game<'_>, st: &mut State, last: &mut u64, next_was_down: &mut bool) {
    let now = g.now_ms();
    let dt = (now.saturating_sub(*last) as f32 / 1000.0).min(0.1);
    *last = now;
    if g.menu_is_open() {
        return;
    }
    let down = |k: Key| controls::key_down(g, k);
    let next = down(Key::Numpad5);
    if next && !*next_was_down {
        st.prune(g);
        if !st.placed.is_empty() {
            let i = st.selected.map_or(0, |i| (i + 1) % st.placed.len());
            st.selected = Some(i);
            let _ = g.notify(&format!("Objet n°{} sélectionné", i + 1));
        }
    }
    *next_was_down = next;
    let axis_keys = [(Key::Numpad6, Key::Numpad4), (Key::Numpad8, Key::Numpad2), (Key::Numpad9, Key::Numpad3)];
    let rotate = down(Key::Ctrl);
    let fast = if down(Key::Shift) { 4.0 } else { 1.0 };
    let (m, d) = STEPS[st.step % STEPS.len()];
    for (i, &(plus, minus)) in axis_keys.iter().enumerate() {
        let dir = (down(plus) as i32 - down(minus) as i32) as f32;
        if dir == 0.0 {
            continue;
        }
        // Ctrl: 4/6 yaw, 8/2 pitch, 9/3 roll.
        let (axis, amount) = if rotate {
            ([5, 3, 4][i], dir * d * 10.0 * fast * dt)
        } else {
            (i, dir * m * 10.0 * fast * dt)
        };
        if let Err(why) = st.nudge(g, axis, amount) {
            let _ = g.notify(&format!("Éditeur d'objets : {why}"));
            return;
        }
    }
}

impl Spooner {
    pub fn page(&mut self, g: &Game<'_>) -> Page {
        let mut st = self.st.borrow_mut();
        st.prune(g);
        let n_placed = st.placed.len();
        let rows = alloc::vec![
            Row::submenu("Placer un objet chargé").description("Les modèles d'objets présents autour de toi : seuls ceux-là peuvent être créés."),
            Row::submenu("Placer par hash").description("Tape le hash 64 bits du modèle (hexadécimal), puis Entrée."),
            Row::submenu("Objets placés").detail(format!("{n_placed}")).description("Choisis un objet pour le déplacer, le tourner ou le supprimer."),
            Row::toggle("Contrôle clavier", self.keys_task.is_some()).description(
                "Menu fermé : pavé num. 4/6 X, 8/2 Y, 9/3 Z ; Ctrl + ces touches : rotation ; Maj : plus vite ; 5 : objet suivant.",
            ),
            Row::action("Pas").detail(step_label(st.step)).description("Taille d'un déplacement et d'une rotation."),
            Row::action("Tout supprimer").description("Supprime tous les objets placés avec l'éditeur."),
            Row::submenu("Attaches, échelle et cartes").description("Attacher l'objet sélectionné à toi ou à ton véhicule, échelle, scènes sauvegardées."),
        ];
        Page::new(SPOONER, "Éditeur d'objets", rows)
    }

    fn pick_rows(&mut self, g: &Game<'_>) -> Vec<Row> {
        self.candidates.clear();
        let Ok(me) = g.player() else { return alloc::vec![Row::action("(pas de joueur)")] };
        let Ok(here) = me.position() else { return Vec::new() };
        let mut rows = Vec::new();
        for o in g.objects_near(here, PICK_RADIUS) {
            let Ok(m) = o.model() else { continue };
            if m.hash() == 0 || self.candidates.contains(&m) {
                continue;
            }
            let d = o.position().map(|p| p.distance(here)).unwrap_or(0.0);
            self.candidates.push(m);
            rows.push(Row::action(format!("Objet {:016X}", m.hash())).detail(format!("{d:.0} m")).description("Crée cet objet 3 m devant toi, figé."));
            if self.candidates.len() >= PICK_MAX {
                break;
            }
        }
        if rows.is_empty() {
            rows.push(Row::action("(aucun objet autour)").description("Approche-toi d'objets (chaises, poubelles, barrières...)."));
        }
        rows
    }

    fn hash_rows(&mut self, text: &str) -> Vec<Row> {
        self.typed = parse_model(text);
        match self.typed {
            Some(m) => alloc::vec![Row::action(format!("Créer {:016X}", m.hash())).description("Crée ce modèle 3 m devant toi (il doit être chargé).")],
            None => alloc::vec![Row::action("(tape un hash hexadécimal)").description("Exemple : 3f2a0cf31a2b3c4d. Le modèle doit être chargé.")],
        }
    }

    fn placed_rows(&self, g: &Game<'_>) -> Vec<Row> {
        let mut st = self.st.borrow_mut();
        st.prune(g);
        let here = g.player().ok().and_then(|p| p.position().ok()).unwrap_or(Vec3::new(0.0, 0.0, 0.0));
        let mut rows: Vec<Row> = st
            .placed
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let d = g.entity_from_handle(p.h).and_then(|e| e.position()).map(|q| q.distance(here)).unwrap_or(0.0);
                let sel = if st.selected == Some(i) { " · sélectionné" } else { "" };
                Row::submenu(format!("n°{} {:016X}", i + 1, p.model.hash())).detail(format!("{d:.0} m{sel}")).description("Déplacer, tourner, figer ou supprimer cet objet.")
            })
            .collect();
        if rows.is_empty() {
            rows.push(Row::action("(aucun objet placé)").description("Place un objet d'abord."));
        }
        rows
    }

    fn edit_rows(&self, g: &Game<'_>) -> Vec<Row> {
        let st = self.st.borrow();
        let info = st.info(g);
        let frozen = st.selected.and_then(|i| st.placed.get(i)).is_some_and(|p| p.frozen);
        let mut rows: Vec<Row> = MOVES.iter().map(|&(label, _, _)| Row::action(label).description(info.clone())).collect();
        rows.push(Row::toggle("Figé", frozen).description("Figé : l'objet reste en place, sans gravité ni physique."));
        rows.push(Row::action("Supprimer cet objet").description("Le retire du monde."));
        rows
    }

    fn place(&mut self, g: &Game<'_>, model: Model) {
        let r = (|| -> Result<(ScriptHandle, Vec3)> {
            let me = g.player()?;
            let at = me.ahead(PLACE_AHEAD)?;
            let obj = g.spawn_object_on_ground(model, at, me.heading()?)?;
            let h = obj.handle()?;
            let r = obj.rotation()?;
            Ok((h, Vec3::new(r.pitch.to_degrees(), r.roll.to_degrees(), r.yaw.to_degrees())))
        })();
        match r {
            Ok((h, rot)) => {
                let frozen = freeze(g, h, true);
                let mut st = self.st.borrow_mut();
                st.placed.push(Placed { h, model, rot, frozen });
                st.selected = Some(st.placed.len() - 1);
                say(g, &format!("Objet placé (n°{}){}", st.placed.len(), if frozen { "" } else { " ; figer : indisponible" }));
            }
            Err(Error::ModelNotLoaded | Error::ModelStreaming) => say(g, "Modèle non chargé : il faut un objet de ce modèle près de toi"),
            Err(Error::UnknownModel) => say(g, "Modèle inconnu dans ce jeu"),
            Err(Error::WrongModelKind) => say(g, "Ce modèle n'est pas un objet (personne ou véhicule)"),
            Err(e) => {
                yasmani::log!("spooner: place {model}: {e}");
                say(g, "Création de l'objet refusée par le jeu");
            }
        }
    }

    fn refresh(&self, g: &Game<'_>, menu: &mut Menu) {
        let rows = self.edit_rows(g);
        if let Some(p) = menu.page_mut() {
            p.set_rows(rows);
        }
    }

    /// Handles this module's pages. `true` when the event was one of them.
    pub fn event(&mut self, g: &Game<'_>, menu: &mut Menu, event: &Event) -> Result<bool> {
        match event {
            Event::Selected { page: SPOONER, row: 6 } => {
                if let Some(p) = crate::more::build(g, crate::more::P_ATTACH) {
                    menu.push(p);
                }
            }
            Event::Selected { page: SPOONER, row: ROW_PICK } => {
                let rows = self.pick_rows(g);
                menu.push(Page::new(PICK, "Objets chargés", rows));
            }
            Event::Selected { page: SPOONER, row: ROW_HASH } => {
                let rows = self.hash_rows("");
                menu.push(Page::new(BY_HASH, "Placer par hash", rows).with_search());
            }
            Event::Selected { page: SPOONER, row: ROW_PLACED } => {
                let rows = self.placed_rows(g);
                menu.push(Page::new(PLACED, "Objets placés", rows));
            }
            Event::Toggled { page: SPOONER, row: ROW_KEYS, on } => {
                if let Some(id) = self.keys_task.take() {
                    g.cancel(id);
                }
                if *on {
                    let st = self.st.clone();
                    let mut last = g.now_ms();
                    let mut next_was_down = false;
                    self.keys_task = Some(g.every(1, move |g| {
                        keys_step(g, &mut st.borrow_mut(), &mut last, &mut next_was_down);
                        Ok(Flow::Continue)
                    }));
                    say(g, "Contrôle clavier : activé (ferme le menu, pavé numérique)");
                } else {
                    say(g, "Contrôle clavier : désactivé");
                }
            }
            Event::Selected { page: SPOONER, row: ROW_STEP } => {
                let label = {
                    let mut st = self.st.borrow_mut();
                    st.step = (st.step + 1) % STEPS.len();
                    step_label(st.step)
                };
                if let Some(p) = menu.page_mut() {
                    if let Some(r) = p.rows.get_mut(ROW_STEP) {
                        r.detail = label.clone();
                    }
                }
                say(g, &format!("Pas : {label}"));
            }
            Event::Selected { page: SPOONER, row: ROW_DELETE_ALL } => {
                let all: Vec<ScriptHandle> = self.st.borrow_mut().placed.drain(..).map(|p| p.h).collect();
                self.st.borrow_mut().selected = None;
                let mut gone = 0;
                for h in all {
                    if let Ok(e) = g.entity_from_handle(h) {
                        if e.delete().is_ok() {
                            gone += 1;
                        }
                    }
                }
                let page = self.page(g);
                if let Some(p) = menu.page_mut() {
                    *p = page;
                }
                say(g, &format!("{gone} objet(s) supprimé(s)"));
            }
            Event::Selected { page: PICK, row } => {
                if let Some(&m) = self.candidates.get(*row) {
                    self.place(g, m);
                }
            }
            Event::Search { page: BY_HASH, text } => {
                let rows = self.hash_rows(text);
                if let Some(p) = menu.page_mut() {
                    p.set_rows(rows);
                }
            }
            Event::Selected { page: BY_HASH, row: 0 } => {
                if let Some(m) = self.typed {
                    self.place(g, m);
                }
            }
            Event::Selected { page: PLACED, row } => {
                let ok = {
                    let mut st = self.st.borrow_mut();
                    st.prune(g);
                    if *row < st.placed.len() {
                        st.selected = Some(*row);
                        true
                    } else {
                        false
                    }
                };
                if ok {
                    if !has(g, n::SET_ENTITY_ROTATION) {
                        say(g, &format!("Rotation : {UNAVAILABLE} (les déplacements restent possibles)"));
                    }
                    let rows = self.edit_rows(g);
                    menu.push(Page::new(EDIT, "Objet sélectionné", rows));
                }
            }
            Event::Selected { page: EDIT, row } if *row < MOVES.len() => {
                let (_, axis, sign) = MOVES[*row];
                let r = {
                    let mut st = self.st.borrow_mut();
                    let (m, d) = STEPS[st.step % STEPS.len()];
                    st.nudge(g, axis, sign * if axis < 3 { m } else { d })
                };
                if let Err(why) = r {
                    say(g, &format!("Éditeur d'objets : {why}"));
                }
                self.refresh(g, menu);
            }
            Event::Toggled { page: EDIT, row: EDIT_FREEZE, on } => {
                let h = {
                    let st = self.st.borrow();
                    st.selected.and_then(|i| st.placed.get(i)).map(|p| p.h)
                };
                if let Some(h) = h {
                    if freeze(g, h, *on) {
                        if let Some(p) = self.st.borrow_mut().placed.iter_mut().find(|p| p.h == h) {
                            p.frozen = *on;
                        }
                        if !*on {
                            if let Ok(e) = g.entity_from_handle(h) {
                                let _ = e.activate_physics();
                            }
                        }
                        say(g, if *on { "Objet figé" } else { "Objet libéré" });
                    } else {
                        say(g, &format!("Figer : {UNAVAILABLE}"));
                    }
                }
                self.refresh(g, menu);
            }
            Event::Selected { page: EDIT, row: EDIT_DELETE } => {
                let h = {
                    let mut st = self.st.borrow_mut();
                    match st.selected {
                        Some(i) if i < st.placed.len() => {
                            st.selected = None;
                            Some(st.placed.remove(i).h)
                        }
                        _ => None,
                    }
                };
                if let Some(h) = h {
                    let done = g.entity_from_handle(h).map(|e| e.delete().is_ok()).unwrap_or(true);
                    say(g, if done { "Objet supprimé" } else { "Suppression refusée par le jeu" });
                }
                menu.pop();
                let rows = self.placed_rows(g);
                if let Some(p) = menu.page_mut() {
                    p.set_rows(rows);
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
