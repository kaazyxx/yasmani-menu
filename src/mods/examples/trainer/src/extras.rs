//! Extra trainer features, called by hash (`Game::call_by_hash`) so nothing new is needed in the
//! verified layout: special bullets, telekinesis, nitro, the game's own first-person view, vehicle
//! factory presets and the money balances. Every native is looked up first: when this build has no
//! handler for it, the row says "indisponible" and nothing is called.
//!
//! Sources (hashes, argument cells and behaviour), all for build 0x6AF783D4 (Xbox 1.0.2.1):
//! * modpapi/scripthook-vi native DB (GPL-3.0): `IS_PED_SHOOTING`, `FREEZE_ENTITY_POSITION`,
//!   `SET_ENTITY_COLLISION`, `SET_ENTITY_ROTATION`, presets, cell counts;
//! * ACDevkit/Kerosene (MIT): the fun-gun loop (`src/weapons.cpp`: IS_PED_SHOOTING, then a line probe
//!   from the gameplay camera, then explosion / fire / teleport / delete / push at the hit) and the
//!   factory presets (`src/vehpresets.cpp`: the game's array, count at +0x10, hashes from +0x28);
//! * letilav0/VISE (MIT): nitrous capacity / level natives (`docs/re-deep/vehicle-physics-controls`),
//!   the carry idea (collision off while held, thrown by velocity), first-person view native;
//! * x225franc/Z-ROX-Mod-Menu (GPL-3.0): first-person view by `0xF800DCFF50A3EC2B` (bool).
//!
//! Each handler's argument reads were checked by disassembling it in the 0x6AF783D4 executable.

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use yasmani::commands::{Args, Results};
use yasmani::controls::{self, Control};
use yasmani::menu::{Event, Menu, Page, Row};
use yasmani::query::{Force, Hits};
use yasmani::{look_direction, Flow, Game, Result, ScriptHandle, TaskId, Vec3};

use crate::preset_names::PRESET_NAMES;
use crate::spooner::Spooner;

/// Script command hashes used here.
pub mod n {
    /// `(ped) -> bool`, handler 0x04BD1930.
    pub const IS_PED_SHOOTING: u64 = 0x32F8_0E5E_CB9E_97D7;
    /// `(entity, bool)`, handler 0x03C08A00.
    pub const FREEZE_ENTITY_POSITION: u64 = 0x294E_68AB_8261_0485;
    /// `(entity, bool on, bool keep_physics, bool)`, handler 0x03C134D0 (5 cells).
    pub const SET_ENTITY_COLLISION: u64 = 0xF6BA_C473_0990_7DF6;
    /// `(entity, Vec3 pitch/roll/yaw in degrees, i32 order, bool)`, handler 0x03C14D00 (6 cells).
    pub const SET_ENTITY_ROTATION: u64 = 0x0121_BBE1_6337_CEB2;
    /// `(vehicle, f32 capacity)`: writes the powertrain's nitrous capacity (+0xA8); > 0 gives nitrous.
    pub const OVERRIDE_NITROUS_CAPACITY: u64 = 0x2004_0CD6_E831_8D64;
    /// `(vehicle, f32 0..1)`: nitrous level = value x capacity (+0xA4).
    pub const SET_NITROUS_LEVEL: u64 = 0xF860_8BD9_6BB7_A1E7;
    /// `(vehicle) -> bool`: capacity > 0.
    pub const HAS_NITROUS: u64 = 0xCAC4_3A3D_F623_52DD;
    /// `(bool)`: asks the camera for view mode 2 (first person) or 0. Handler 0x03CD8C10.
    pub const SET_VIEW_MODE_FIRST_PERSON: u64 = 0xF800_DCFF_50A3_EC2B;
    /// `(vehicle, out*)`: a pointer to the game's array of the car's presets lands in `out[0]`.
    pub const GET_POSSIBLE_PRESETS_FOR_VEHICLE: u64 = 0xC16C_62D9_131B_10A7;
    /// `(vehicle, u32 preset)`: kit, parts and livery of that preset.
    pub const APPLY_VEHICLE_PRESET_BY_HASH: u64 = 0x6641_A3E9_5C5A_9BCF;
}

pub const UNAVAILABLE: &str = "indisponible";

/// Whether the game has a handler for `hash`.
pub fn has(g: &Game<'_>, hash: u64) -> bool {
    g.command_handler(hash).is_some()
}

/// Calls a command by hash; `None` (and nothing called) when the game has no handler for it.
pub fn call(g: &Game<'_>, hash: u64, a: &Args, slots: u32) -> Option<Results> {
    // SAFETY: every caller here builds the cells the handler reads (checked by disassembly, see
    // `n`), and these commands work outside a script.
    unsafe { g.call_by_hash(hash, a, slots) }
}

/// Logs and shows `msg`.
pub fn say(g: &Game<'_>, msg: &str) {
    yasmani::log!("{msg}");
    if !g.overlay_toast(msg) {
        let _ = g.notify(msg);
    }
}

pub fn freeze(g: &Game<'_>, h: ScriptHandle, on: bool) -> bool {
    let mut a = Args::new();
    a.handle(h).bool(on);
    call(g, n::FREEZE_ENTITY_POSITION, &a, 0).is_some()
}

pub fn set_collision(g: &Game<'_>, h: ScriptHandle, on: bool) -> bool {
    let mut a = Args::new();
    // Off: no collision, no physics response (as Kerosene's freecam); on: both back.
    a.handle(h).bool(on).bool(on).bool(false);
    call(g, n::SET_ENTITY_COLLISION, &a, 0).is_some()
}

/// Rotation in degrees (pitch, roll, yaw), order 2 as the game's scripts use.
pub fn set_rotation(g: &Game<'_>, h: ScriptHandle, deg: Vec3) -> bool {
    let mut a = Args::new();
    a.handle(h).vec3(deg).i32(2).bool(true);
    call(g, n::SET_ENTITY_ROTATION, &a, 0).is_some()
}

// ---- Pages and rows ----

pub const GUNS: u32 = 40;
pub const PRESETS: u32 = 41;
pub const MONEY: u32 = 42;

/// Rows this module adds to the trainer's Vehicle page (after its six own).
pub const VEHICLE_NITRO: usize = 6;
pub const VEHICLE_PRESETS: usize = 7;

/// Special bullets: what happens where a shot lands.
const GUN_MODES: [(&str, &str); 17] = [
    ("Balles normales", "Désactive les balles spéciales."),
    ("Balles explosives", "Chaque tir explose au point d'impact (jamais à moins de 3 m de toi)."),
    ("Balles incendiaires", "Chaque tir allume un feu au point d'impact."),
    ("Pistolet de téléportation", "Tire : tu es téléporté là où la balle touche."),
    ("Pistolet à suppression", "Tire sur un véhicule, une personne ou un objet créé par le menu pour le faire disparaître."),
    ("Pistolet à force", "Tire : la cible est violemment projetée."),
    ("Arme éclair foudroyant", "La foudre tombe là où la balle touche."),
    ("Arme à balles feu d'artifice", "Un feu d'artifice éclate au point d'impact."),
    ("Arme jet de bouche d'incendie", "Un jet d'eau jaillit au point d'impact."),
    ("Arme de gel d'entité", "Fige (ou dégèle) la personne, le véhicule ou l'objet touché."),
    ("Arme de réanimation / soin", "Ranime et soigne la personne touchée."),
    ("Lanceur de véhicules", "Le véhicule touché s'envole."),
    ("Arme de vol de véhicule", "Te met au volant du véhicule touché."),
    ("Arme de frappe aérienne", "Une salve d'explosions autour du point d'impact."),
    ("Arme échange d'âmes", "Tu prends le corps de la personne touchée."),
    ("Élimination en un coup", "La personne touchée meurt sur le coup."),
    ("Explosion personnalisée", "L'explosion choisie dans Armes › Type d'explosion."),
];
const GUN_ROW_TK: usize = GUN_MODES.len();

/// Telekinesis: how far a held entity can be, and the throw speed.
const TK_MIN: f32 = 3.0;
const TK_MAX: f32 = 25.0;
const TK_THROW: f32 = 45.0;
/// The nitrous capacity given (VISE's example value).
const NITRO_CAPACITY: f32 = 100.0;

/// Whether telekinesis is on (run every frame by `more::tick`).
pub static TK_ON: AtomicBool = AtomicBool::new(false);
static CARRY: crate::more::Shared<Option<Carry>> = crate::more::Shared(RefCell::new(None));
/// The entity telekinesis holds (its handle), for the unload hook: collision back on.
static CARRIED: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

#[derive(Default)]
struct Carry {
    held: Option<ScriptHandle>,
    distance: f32,
    context_was_down: bool,
    attack_was_down: bool,
}

#[derive(Default)]
pub struct Extras {
    /// The special-bullet mode (index into `GUN_MODES`, 0 off).
    gun: Rc<Cell<usize>>,
    gun_task: Option<TaskId>,
    nitro_task: Option<TaskId>,
    /// The vehicle nitro was given to, and whether it had nitrous before.
    nitro_given: Rc<RefCell<Vec<(ScriptHandle, bool)>>>,
    presets: Vec<u32>,
    pub spooner: Spooner,
}

/// Puts back what this module changed (the trainer's unload hook).
pub fn on_unload(g: &Game<'_>) {
    if crate::more::on(crate::more::O::FirstPerson) {
        let mut a = Args::new();
        a.bool(false);
        let _ = call(g, n::SET_VIEW_MODE_FIRST_PERSON, &a, 0);
    }
    TK_ON.store(false, Relaxed);
    let h = ScriptHandle([CARRIED[0].swap(0, Relaxed), CARRIED[1].swap(0, Relaxed)]);
    if !h.is_none() && g.entity_from_handle(h).is_ok() {
        set_collision(g, h, true);
    }
    crate::spooner::on_unload(g);
}

fn money(v: i64) -> String {
    // 1234567 -> "1 234 567 $"
    let neg = v < 0;
    let digits = format!("{}", v.unsigned_abs());
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    format!("{}{} $", if neg { "-" } else { "" }, out)
}

fn preset_name(h: u32) -> String {
    match PRESET_NAMES.binary_search_by_key(&h, |&(k, _)| k) {
        Ok(i) => {
            let n = PRESET_NAMES[i].1;
            String::from(n.strip_prefix("VEHICLEPRESET_").unwrap_or(n))
        }
        Err(_) => format!("Préréglage {h:08X}"),
    }
}

/// The player's vehicle handle, or a message.
fn my_vehicle(g: &Game<'_>) -> core::result::Result<ScriptHandle, &'static str> {
    let me = g.player().map_err(|_| "pas de joueur")?;
    match me.vehicle() {
        Ok(Some(v)) => v.entity().handle().map_err(|_| "véhicule introuvable"),
        _ => Err("tu n'es pas dans un véhicule"),
    }
}

/// The car's factory presets, read from the game's managed array (count at +0x10, u32 hashes from
/// +0x28), only after the OS says the memory is there.
fn possible_presets(g: &Game<'_>, v: ScriptHandle) -> Option<Vec<u32>> {
    #[repr(C, align(16))]
    struct Buf([u64; 8]);
    let mut buf = Buf([0; 8]);
    let mut a = Args::new();
    a.handle(v).ptr(buf.0.as_mut_ptr());
    call(g, n::GET_POSSIBLE_PRESETS_FOR_VEHICLE, &a, 1)?;
    let arr = buf.0[0] as usize;
    let mut out = Vec::new();
    if !controls::memory_readable(arr, 0x28) {
        return Some(out);
    }
    // SAFETY: readable per the OS check above.
    let count = unsafe { core::ptr::read_unaligned((arr + 0x10) as *const u64) } as usize;
    if count == 0 || count > 1024 || !controls::memory_readable(arr + 0x28, count * 4) {
        return Some(out);
    }
    for i in 0..count {
        // SAFETY: inside the range checked above.
        let h = unsafe { core::ptr::read_unaligned((arr + 0x28 + 4 * i) as *const u32) };
        if h != 0 && !out.contains(&h) {
            out.push(h);
        }
    }
    Some(out)
}

/// The car's factory presets (empty if none or unavailable).
pub fn presets_of(g: &Game<'_>, v: ScriptHandle) -> Vec<u32> {
    if !has(g, n::GET_POSSIBLE_PRESETS_FOR_VEHICLE) {
        return Vec::new();
    }
    possible_presets(g, v).unwrap_or_default()
}

/// Applies a factory preset and says which.
pub fn apply_preset(g: &Game<'_>, v: ScriptHandle, preset: u32) {
    let mut a = Args::new();
    a.handle(v).u32(preset);
    if call(g, n::APPLY_VEHICLE_PRESET_BY_HASH, &a, 0).is_some() {
        say(g, &format!("Préréglage appliqué : {}", preset_name(preset)));
    } else {
        say(g, "Préréglages : indisponible");
    }
}

/// Telekinesis on or off (the keybind and the menu rows).
pub fn set_telekinesis(g: &Game<'_>, on: bool) -> Result<()> {
    if on && !has(g, n::SET_ENTITY_COLLISION) {
        return Err(yasmani::Error::Refused(UNAVAILABLE));
    }
    TK_ON.store(on, Relaxed);
    if on {
        *CARRY.0.borrow_mut() = Some(Carry::default());
        say(g, "Télékinésie : activée (vise, puis E / croix droite)");
    } else {
        if let Some(mut c) = CARRY.0.borrow_mut().take() {
            tk_release(g, &mut c, None);
        }
        let h = ScriptHandle([CARRIED[0].swap(0, Relaxed), CARRIED[1].swap(0, Relaxed)]);
        if !h.is_none() && g.entity_from_handle(h).is_ok() {
            set_collision(g, h, true);
        }
        say(g, "Télékinésie : désactivée");
    }
    Ok(())
}

/// One telekinesis frame.
pub fn tk_tick(g: &Game<'_>) {
    let mut c = CARRY.0.borrow_mut();
    let c = c.get_or_insert_with(Carry::default);
    tk_step(g, c);
}

/// The point the gameplay camera's line hits (what the crosshair is on), and the entity there.
pub(crate) fn aim_hit<'g>(g: &'g Game<'_>, reach: f32) -> Option<(Vec3, Vec3, Option<yasmani::Entity<'g>>)> {
    let me = g.player().ok()?;
    let cam = g.gameplay_camera();
    let dir = look_direction(cam.rotation);
    let from = cam.position;
    let hit = g.raycast(from, from + dir * reach, Hits::EVERYTHING, Some(&me.entity())).ok()??;
    Some((hit.position, dir, hit.entity))
}

/// One look for a shot, run by the special-bullet timer.
fn gun_step(g: &Game<'_>, mode: usize, next: &mut u64) {
    let now = g.now_ms();
    if now < *next {
        return;
    }
    let Ok(me) = g.player() else { return };
    let Ok(h) = me.entity().handle() else { return };
    let mut a = Args::new();
    a.handle(h);
    if !call(g, n::IS_PED_SHOOTING, &a, 1).is_some_and(|r| r.bool()) {
        return;
    }
    *next = now + if mode == 3 { 600 } else { 120 };
    let Some((at, dir, ent)) = aim_hit(g, 1000.0) else { return };
    let mine = me.position().unwrap_or(at);
    let my_car = me.vehicle().ok().flatten().map(|v| v.entity());
    match mode {
        1 if at.distance(mine) > 3.0 => {
            let _ = g.add_explosion(at, 0, 1.0, true, false, 1.0);
        }
        2 if at.distance(mine) > 3.0 => {
            let _ = g.start_fire(at);
        }
        3 => {
            let to = at + Vec3::new(0.0, 0.0, 1.0);
            match my_car {
                Some(car) => {
                    let _ = car.set_position(to);
                }
                None => {
                    let _ = me.teleport(to);
                }
            }
        }
        4 => {
            if let Some(e) = ent.filter(|e| *e != me.entity() && Some(*e) != my_car) {
                if let Err(err) = e.delete() {
                    yasmani::log!("delete gun: {err}");
                    let _ = g.notify("Suppression refusée par le jeu (mission ou objet du décor)");
                }
            }
        }
        5 => {
            if let Some(e) = ent.filter(|e| *e != me.entity() && Some(*e) != my_car) {
                let _ = e.activate_physics();
                let _ = e.apply_force(Force::Impulse, dir * 60.0 + Vec3::new(0.0, 0.0, 10.0), Vec3::new(0.0, 0.0, 0.0), false);
            }
        }
        6 | 7 | 8 | 16 if at.distance(mine) > 3.0 => {
            let kind = match mode {
                6 => 33,
                7 => 21,
                8 => 10,
                _ => crate::more::explosion_tag(crate::more::val(crate::more::O::GunExplosion)),
            };
            let _ = g.add_explosion(at, kind, 1.0, true, false, 1.0);
            if mode == 6 {
                g.lightning_flash();
            }
        }
        13 if at.distance(mine) > 6.0 => {
            for (dx, dy) in [(0.0, 0.0), (4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)] {
                let _ = g.add_explosion(at + Vec3::new(dx, dy, 0.0), 25, 1.0, true, false, 1.0);
            }
        }
        9..=15 => {
            let Some(e) = ent.filter(|e| *e != me.entity() && Some(*e) != my_car) else { return };
            match mode {
                9 => {
                    if let Ok(h) = e.handle() {
                        let on = !FROZEN.load(Relaxed);
                        FROZEN.store(on, Relaxed);
                        freeze(g, h, on);
                    }
                }
                10 => {
                    if let Some(p) = e.as_ped() {
                        let _ = p.resurrect();
                        if let Ok(h) = e.handle() {
                            let mut a = Args::new();
                            a.handle(h).bool(false);
                            if let Some(max) = call(g, 0x92E8_F3C3_EA28_A89F, &a, 1).map(|r| r.i32()) {
                                let mut a = Args::new();
                                a.handle(h).i32(max).handle(ScriptHandle::NONE).bool(false).bool(false);
                                let _ = call(g, 0x7420_54EA_53D8_9812, &a, 0);
                            }
                        }
                    }
                }
                11 => {
                    if e.as_vehicle().is_some() {
                        let _ = e.activate_physics();
                        let _ = e.set_velocity(Vec3::new(0.0, 0.0, 30.0));
                    }
                }
                12 => {
                    if let Some(v) = e.as_vehicle() {
                        let _ = me.put_in_vehicle(&v, yasmani::Seat::Driver);
                    }
                }
                14 => {
                    if let Some(p) = e.as_ped() {
                        if let Ok(m) = p.model() {
                            g.after(0, move |g| g.set_player_model(m));
                        }
                    }
                }
                15 => {
                    if let Some(p) = e.as_ped() {
                        let _ = p.kill();
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// The freeze gun's last state (it alternates freeze / unfreeze).
static FROZEN: AtomicBool = AtomicBool::new(false);

const INPUT_CONTEXT: Control = yasmani::control!("INPUT_CONTEXT");

/// Moves a held entity with the engine's own position setter (a ped's for people).
fn move_to(e: &yasmani::Entity<'_>, to: Vec3) -> Result<()> {
    match e.as_ped() {
        Some(p) => p.teleport(to),
        None => e.set_position(to),
    }
}

fn tk_release(g: &Game<'_>, c: &mut Carry, throw: Option<Vec3>) {
    let Some(h) = c.held.take() else { return };
    CARRIED[0].store(0, Relaxed);
    CARRIED[1].store(0, Relaxed);
    set_collision(g, h, true);
    if let Ok(e) = g.entity_from_handle(h) {
        let _ = e.activate_physics();
        let v = throw.unwrap_or(Vec3::new(0.0, 0.0, 0.0));
        let _ = e.set_velocity(v);
    }
}

/// One telekinesis tick: grab with Context (E / D-pad right) while aiming, hold it in front of the
/// camera while aiming, throw it with Attack, drop it by letting go of Aim.
fn tk_step(g: &Game<'_>, c: &mut Carry) {
    let aiming = controls::pressed(g, controls::AIM);
    let context = controls::pressed(g, INPUT_CONTEXT);
    let attack = controls::pressed(g, controls::ATTACK);
    let context_edge = context && !c.context_was_down;
    let attack_edge = attack && !c.attack_was_down;
    c.context_was_down = context;
    c.attack_was_down = attack;
    let cam = g.gameplay_camera();
    let dir = look_direction(cam.rotation);
    match c.held {
        None => {
            if !(aiming && context_edge) {
                return;
            }
            let Ok(me) = g.player() else { return };
            let my_car = me.vehicle().ok().flatten().map(|v| v.entity());
            let Some((at, _, Some(e))) = aim_hit(g, 60.0) else {
                let _ = g.notify("Télékinésie : rien à saisir ici");
                return;
            };
            if e == me.entity() || Some(e) == my_car {
                return;
            }
            let Ok(h) = e.handle() else { return };
            // Must be movable by the engine's own setter (no repeated SET_ENTITY_COORDS).
            let Ok(p) = e.position() else { return };
            if move_to(&e, p).is_err() {
                let _ = g.notify("Télékinésie : indisponible pour cette cible");
                return;
            }
            c.distance = at.distance(cam.position).clamp(TK_MIN, TK_MAX);
            c.held = Some(h);
            CARRIED[0].store(h.0[0], Relaxed);
            CARRIED[1].store(h.0[1], Relaxed);
            set_collision(g, h, false);
            let _ = g.notify("Télékinésie : saisi (tire pour lancer, relâche la visée pour lâcher)");
        }
        Some(h) => {
            let Ok(e) = g.entity_from_handle(h) else {
                c.held = None;
                CARRIED[0].store(0, Relaxed);
                CARRIED[1].store(0, Relaxed);
                return;
            };
            if attack_edge {
                tk_release(g, c, Some(dir * TK_THROW));
                return;
            }
            if !aiming {
                tk_release(g, c, None);
                return;
            }
            let to = cam.position + dir * c.distance;
            let _ = move_to(&e, to);
            let _ = e.set_velocity(Vec3::new(0.0, 0.0, 0.0));
        }
    }
}

impl Extras {
    fn gun_rows(&self) -> Vec<Row> {
        let cur = self.gun.get();
        let mut rows: Vec<Row> = GUN_MODES
            .iter()
            .enumerate()
            .map(|(i, &(label, help))| Row::action(label).detail(if i == cur { "actif" } else { "" }).description(help))
            .collect();
        rows.push(
            Row::toggle("Télékinésie", TK_ON.load(Relaxed))
                .description("Vise une cible, E (ou croix droite) pour la saisir ; elle suit ta visée ; tire pour la lancer, relâche la visée pour la lâcher."),
        );
        rows
    }

    fn preset_rows(&mut self, g: &Game<'_>) -> Vec<Row> {
        self.presets.clear();
        if !has(g, n::GET_POSSIBLE_PRESETS_FOR_VEHICLE) || !has(g, n::APPLY_VEHICLE_PRESET_BY_HASH) {
            return alloc::vec![Row::action(UNAVAILABLE).description("Ce jeu n'a pas les commandes de préréglages.")];
        }
        let v = match my_vehicle(g) {
            Ok(v) => v,
            Err(why) => return alloc::vec![Row::action("(aucun véhicule)").description(why)],
        };
        self.presets = possible_presets(g, v).unwrap_or_default();
        if self.presets.is_empty() {
            return alloc::vec![Row::action("(aucun préréglage lu)").description("Le jeu n'a renvoyé aucun préréglage pour ce véhicule.")];
        }
        self.presets
            .iter()
            .map(|&h| Row::action(preset_name(h)).detail(format!("{h:08X}")).description("Applique ce préréglage d'usine (kit, pièces, livrée, peinture)."))
            .collect()
    }

    fn money_rows(g: &Game<'_>) -> Vec<Row> {
        match g.balances() {
            Ok(b) => alloc::vec![
                Row::action("Portefeuille").detail(money(b.cash)).description("L'argent liquide sur toi."),
                Row::action("Banque").detail(money(b.bank)).description("Les comptes bancaires (BuckMe)."),
                Row::action("Planque").detail(money(b.stash)).description("La planque ; le HUD l'appelle parfois « banque »."),
                Row::action("Total").detail(money(b.total)).description("Tout ton argent, comme le jeu le compte."),
                Row::action("Actualiser").description("Relit les soldes (lecture seule)."),
            ],
            Err(_) => alloc::vec![Row::action(UNAVAILABLE).description("Pas de joueur ou soldes illisibles pour l'instant.")],
        }
    }

    /// The special-bullets page.
    pub fn guns_page(&self) -> Page {
        Page::new(GUNS, "Armes spéciales", self.gun_rows())
    }

    /// The money page: balances, then the cash rows of `more`.
    pub fn money_page(g: &Game<'_>) -> Page {
        let mut rows = Self::money_rows(g);
        rows.extend(crate::more::extra_rows(g, MONEY));
        Page::new(MONEY, "Argent et banque", rows)
    }

    /// Vehicle-page rows this module adds.
    pub fn vehicle_rows(&self, g: &Game<'_>) -> [Row; 2] {
        let nitro = self.nitro_task.is_some();
        [
            Row::toggle("Nitro", nitro).description(if has(g, n::OVERRIDE_NITROUS_CAPACITY) && has(g, n::SET_NITROUS_LEVEL) {
                "Donne la nitro au véhicule et la recharge sans cesse."
            } else {
                "Nitro : indisponible dans ce jeu."
            }),
            Row::submenu("Préréglages d'usine").description("Les versions d'usine du véhicule (police, taxi, couleurs, pièces)."),
        ]
    }

    /// Handles the events of this module's pages and rows. `true` when it was one of them.
    pub fn event(&mut self, g: &Game<'_>, menu: &mut Menu, event: &Event) -> Result<bool> {
        if self.spooner.event(g, menu, event)? {
            return Ok(true);
        }
        match *event {
            Event::Selected { page: MONEY, .. } => {
                let p = Self::money_page(g);
                if let Some(cur) = menu.page_mut() {
                    cur.set_rows(p.rows);
                }
            }
            Event::Selected { page: GUNS, row } if row < GUN_MODES.len() => {
                if row != 0 && !has(g, n::IS_PED_SHOOTING) {
                    say(g, "Armes spéciales : indisponible (le jeu n'a pas IS_PED_SHOOTING)");
                    return Ok(true);
                }
                self.gun.set(row);
                if let Some(id) = self.gun_task.take() {
                    g.cancel(id);
                }
                if row != 0 {
                    let mode = self.gun.clone();
                    let mut next = 0u64;
                    self.gun_task = Some(g.every(1, move |g| {
                        let m = mode.get();
                        if m == 0 {
                            return Ok(Flow::Stop);
                        }
                        gun_step(g, m, &mut next);
                        Ok(Flow::Continue)
                    }));
                }
                say(g, &format!("{} : actif", GUN_MODES[row].0));
                let rows = self.gun_rows();
                if let Some(p) = menu.page_mut() {
                    p.set_rows(rows);
                }
            }
            Event::Toggled { page: GUNS, row: GUN_ROW_TK, on } => {
                if let Err(e) = set_telekinesis(g, on) {
                    say(g, &format!("Télékinésie : {e}"));
                    if let Some(p) = menu.page_mut() {
                        p.set_rows(self.gun_rows());
                    }
                }
            }
            Event::Toggled { page: crate::VEHICLE, row: VEHICLE_NITRO, on } => {
                if let Some(id) = self.nitro_task.take() {
                    g.cancel(id);
                }
                if !on {
                    // Take it off the cars that had none before.
                    for (h, had) in self.nitro_given.borrow_mut().drain(..) {
                        if !had && g.entity_from_handle(h).is_ok() {
                            let mut a = Args::new();
                            a.handle(h).f32(0.0);
                            let _ = call(g, n::OVERRIDE_NITROUS_CAPACITY, &a, 0);
                        }
                    }
                    say(g, "Nitro : désactivée");
                    return Ok(true);
                }
                if !has(g, n::OVERRIDE_NITROUS_CAPACITY) || !has(g, n::SET_NITROUS_LEVEL) {
                    say(g, "Nitro : indisponible");
                    if let Some(p) = menu.page_mut() {
                        if let Some(r) = p.rows.get_mut(VEHICLE_NITRO) {
                            r.kind = yasmani::menu::RowKind::Toggle(false);
                        }
                    }
                    return Ok(true);
                }
                let given = self.nitro_given.clone();
                self.nitro_task = Some(g.every(1000, move |g| {
                    let Ok(v) = my_vehicle(g) else { return Ok(Flow::Continue) };
                    let mut given = given.borrow_mut();
                    if !given.iter().any(|(h, _)| *h == v) {
                        let mut a = Args::new();
                        a.handle(v);
                        let had = call(g, n::HAS_NITROUS, &a, 1).is_some_and(|r| r.bool());
                        given.push((v, had));
                        let mut a = Args::new();
                        a.handle(v).f32(NITRO_CAPACITY);
                        let _ = call(g, n::OVERRIDE_NITROUS_CAPACITY, &a, 0);
                    }
                    let mut a = Args::new();
                    a.handle(v).f32(1.0);
                    let _ = call(g, n::SET_NITROUS_LEVEL, &a, 0);
                    Ok(Flow::Continue)
                }));
                say(g, match my_vehicle(g) {
                    Ok(_) => "Nitro : activée (recharge permanente)",
                    Err(_) => "Nitro : activée ; monte dans un véhicule",
                });
            }
            Event::Selected { page: crate::VEHICLE, row: VEHICLE_PRESETS } => {
                let rows = self.preset_rows(g);
                menu.push(Page::new(PRESETS, "Préréglages d'usine", rows));
            }
            Event::Selected { page: PRESETS, row } => {
                let Some(&preset) = self.presets.get(row) else { return Ok(true) };
                match my_vehicle(g) {
                    Ok(v) => {
                        let mut a = Args::new();
                        a.handle(v).u32(preset);
                        if call(g, n::APPLY_VEHICLE_PRESET_BY_HASH, &a, 0).is_some() {
                            say(g, &format!("Préréglage appliqué : {}", preset_name(preset)));
                        } else {
                            say(g, "Préréglages : indisponible");
                        }
                    }
                    Err(why) => say(g, &format!("Préréglages : {why}")),
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
