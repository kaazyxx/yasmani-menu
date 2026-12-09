//! The mod shop (Menyoo's "Los Santos Customs" pages) for this game: every mod category the
//! vehicle has and every item of each (paint, neon, wheels, window tint, liveries, plates, body
//! parts, performance parts...), as the game lists them for that vehicle; plate text; extras; tyre
//! smoke; trackers; fuel; saved vehicles.
//!
//! Lists: the game's own functions (0x03816DB0 categories, 0x03817190 items, through `raw`). Fitting:
//! the item native 0xF8D9720AB9633C40 (`Vehicle::add_custom_item`, which checks the appearance
//! component first), then the variation commit 0x0114D590. Paint items show their colour through
//! 0xCC9674C536710C5C. The spoiler category is refused: fitting one crashed the game in chiev-vi's test.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};

use yasmani::commands::Args;
use yasmani::menu::{Event, Menu, Page, Row};
use yasmani::{Error, Game, Model, Result, ScriptHandle};

use crate::extras::{call, has, say, UNAVAILABLE};
use crate::lsc_names::SLOTS;
use crate::more::Shared;
use crate::raw;

pub const P_LSC: u32 = 250;
pub const P_EXTRAS: u32 = 251;
pub const P_SAVED_VEH: u32 = 252;
pub const P_CLASSES: u32 = 253;
/// Class pages: 2600 + class.
const P_CLASS0: u32 = 2600;
/// Category pages: 2000 + index.
const P_CAT0: u32 = 2000;

/// `(item hash, i32* r, i32* g, i32* b) -> bool`: the colour of a paint item.
const PAINT_RGB: u64 = 0xCC96_74C5_3671_0C5C;
/// `(vehicle, slot hash) -> item hash`.
const GET_ITEM_IN_SLOT: u64 = 0x5F92_5840_40AF_FA8B;
/// Extras: `(vehicle, i32 index)` on / off (they write into the extras component without a check:
/// `raw::vehicle_has_extras` first).
const EXTRA_ON: u64 = 0x9329_D119_2BF3_BB2D;
const EXTRA_OFF: u64 = 0xC94F_BBCA_D4B9_A1F2;
/// Tyre smoke `(vehicle, f32 r, g, b)` and the toggle mod `(vehicle, i32 26)`.
const TYRE_SMOKE_RGB: u64 = 0x1B9C_1D15_8B72_0C17;
const TOGGLE_MOD: u64 = 0xAA47_986C_7604_6EAA;
/// Fuel (VISE, handlers re-read): `(vehicle, f32* cap, f32* level)`, `(vehicle, f32)`, `(vehicle, f32)`.
pub const PETROL_CAP_LEVEL: u64 = 0x9D38_25FF_88C2_ACF0;
pub const SET_PETROL_FRACTION: u64 = 0x27AF_2B2C_B362_AC7B;
pub const SET_MIN_PETROL_FRACTION: u64 = 0x6B5A_E56C_DDA2_D72A;

const SPOILER: u32 = 0x8CB8_1681;
const PAINT_SLOTS: [u32; 3] = [0xFDB5_08CB, 0x9685_3611, 0x5A3D_8325];
/// Tracker items published by VISE (MIT): basic, standard, advanced, integrated...
const TRACKERS: [u32; 5] = [0x8BC8_BE8D, 0x3A40_2C7E, 0xBCD8_A25F, 0x2147_F71C, 0x6CFD_DD3E];
/// Performance slots, one at a time (chiev-vi: fitting every top part at once wrecked a car).
const PERF: [(u32, &str); 4] = [(0x1324_C9DA, "Moteur"), (0x3A25_339A, "Freins"), (0x03BC_4FB4, "Boîte de vitesses"), (0xE6DE_018F, "Suspension")];

struct Shop {
    veh: ScriptHandle,
    cats: Vec<u32>,
    items: Vec<Vec<u32>>,
}

static SHOP: Shared<Shop> = Shared(RefCell::new(Shop { veh: ScriptHandle::NONE, cats: Vec::new(), items: Vec::new() }));
pub static INFINITE_FUEL: AtomicBool = AtomicBool::new(false);
/// Fuel burn rate in percent (100: normal) and the level last seen (f32 bits).
pub static FUEL_BURN: AtomicU32 = AtomicU32::new(100);
static FUEL_LAST: AtomicU32 = AtomicU32::new(u32::MAX);
static FUEL_AT: AtomicU64 = AtomicU64::new(0);

pub fn slot_name(h: u32) -> String {
    match SLOTS.binary_search_by_key(&h, |t| t.0) {
        Ok(i) => String::from(SLOTS[i].1),
        Err(_) => format!("Catégorie 0x{h:08X}"),
    }
}

fn veh(g: &Game<'_>) -> Result<ScriptHandle> {
    crate::more::veh_h(g)
}

fn unavailable() -> Error {
    Error::Refused(UNAVAILABLE)
}

/// Reads the vehicle's categories and their items.
fn load(g: &Game<'_>, v: ScriptHandle) -> Result<()> {
    let cats = raw::vehicle_mods(g, v, 0).ok_or_else(unavailable)?;
    let mut items = Vec::with_capacity(cats.len());
    for &c in &cats {
        items.push(raw::vehicle_mods(g, v, c).unwrap_or_default());
    }
    let mut s = SHOP.0.borrow_mut();
    s.veh = v;
    s.cats = cats;
    s.items = items;
    Ok(())
}

fn fitted(g: &Game<'_>, v: ScriptHandle, slot: u32) -> Option<u32> {
    let mut a = Args::new();
    a.handle(v).u32(slot);
    let r = call(g, GET_ITEM_IN_SLOT, &a, 1)?.u32();
    (r != 0 && r != slot).then_some(r)
}

fn paint_rgb(g: &Game<'_>, item: u32) -> Option<(i32, i32, i32)> {
    let (mut r, mut gg, mut b) = (0i32, 0i32, 0i32);
    let mut a = Args::new();
    a.u32(item).ptr(&mut r as *mut i32).ptr(&mut gg as *mut i32).ptr(&mut b as *mut i32);
    let ok = call(g, PAINT_RGB, &a, 1)?.bool();
    ok.then_some((r, gg, b))
}

/// Fits an item and commits the variation.
pub fn fit(g: &Game<'_>, v: ScriptHandle, item: u32, slot: u32) -> Result<()> {
    if slot == SPOILER {
        return Err(Error::Refused("ailerons bloqués : en poser un a fait planter le jeu au test de chiev-vi"));
    }
    let car = g.vehicle_from_handle(v).ok_or(Error::NotFound)?;
    car.add_custom_item(item)?;
    raw::vehicle_apply_variation(g, v);
    Ok(())
}

fn unfit(g: &Game<'_>, v: ScriptHandle, item: u32) -> Result<()> {
    let car = g.vehicle_from_handle(v).ok_or(Error::NotFound)?;
    car.remove_custom_item(item)?;
    raw::vehicle_apply_variation(g, v);
    Ok(())
}

const FIXED: [(&str, &str); 21] = [
    ("Plaque d'immatriculation (texte)", "Tape jusqu'à 8 lettres ou chiffres."),
    ("Plaque au hasard", "8 caractères au hasard."),
    ("Extras (1 à 13)", "Les extras du véhicule (toit, barres, accessoires)."),
    ("Fumée des pneus", "Gauche / droite : couleur ; Entrée : appliquer."),
    ("Fumée des pneus RVB", "Tape « R, V, B » (0..255)."),
    ("Retirer les traceurs (véhicule vendable)", "Retire les traceurs du véhicule."),
    ("Moteur au maximum", "La meilleure pièce de cette catégorie."),
    ("Freins au maximum", ""),
    ("Boîte de vitesses au maximum", ""),
    ("Suspension au maximum", ""),
    ("Tout au maximum (catégorie par catégorie)", "Moteur, freins, boîte et suspension, une pièce à la fois."),
    ("Rafraîchir les catégories", "Relit les pièces du véhicule."),
    ("Poser un article par hash", "Un article caché ou d'un autre véhicule (0x...)."),
    ("Retirer un article par hash", ""),
    ("Activer le mod 23 (nitro)", "Interrupteur de mod du jeu (non vérifié en jeu)."),
    ("Activer le mod 24 (turbo)", "Interrupteur de mod du jeu (non vérifié en jeu)."),
    ("Activer le mod 25 (caisson de basses)", "Interrupteur de mod du jeu (non vérifié en jeu)."),
    ("Activer le mod 26 (fumée des pneus)", "Interrupteur de mod du jeu."),
    ("Activer le mod 27 (hydrauliques)", "Interrupteur de mod du jeu (non vérifié en jeu)."),
    ("Activer le mod 28 (phares xénon)", "Interrupteur de mod du jeu (non vérifié en jeu)."),
    ("Activer le mod 29 (ignifuge)", "Interrupteur de mod du jeu (non vérifié en jeu)."),
];

const SMOKE: &[(&str, (u8, u8, u8))] = &[
    ("Blanc", (240, 240, 240)),
    ("Noir", (10, 10, 10)),
    ("Rouge", (220, 20, 20)),
    ("Bleu", (20, 80, 230)),
    ("Vert", (20, 200, 60)),
    ("Jaune", (240, 210, 20)),
    ("Orange", (255, 120, 0)),
    ("Violet", (140, 40, 220)),
    ("Rose", (255, 60, 170)),
    ("Cyan", (0, 210, 230)),
];
static SMOKE_I: AtomicU32 = AtomicU32::new(0);

fn root_page(g: &Game<'_>) -> Page {
    let mut rows = Vec::new();
    for (i, (l, d)) in FIXED.iter().enumerate() {
        let mut r = if i == 2 { Row::submenu(*l) } else { Row::action(*l) };
        if i == 3 {
            r = r.detail(format!("« {} »", SMOKE[SMOKE_I.load(Relaxed) as usize % SMOKE.len()].0));
        }
        rows.push(r.description(*d));
    }
    match veh(g) {
        Ok(v) => {
            if SHOP.0.borrow().veh != v || SHOP.0.borrow().cats.is_empty() {
                if let Err(e) = load(g, v) {
                    rows.push(Row::action(format!("Catégories : {e}")));
                }
            }
            let s = SHOP.0.borrow();
            for (i, c) in s.cats.iter().enumerate() {
                let n = s.items.get(i).map_or(0, Vec::len);
                rows.push(Row::submenu(slot_name(*c)).detail(format!("{n}")).description(format!("0x{c:08X}")));
            }
        }
        Err(_) => rows.push(Row::action("(monte dans un véhicule)")),
    }
    Page::new(P_LSC, "Atelier (mod shop)", rows).with_search()
}

fn cat_page(g: &Game<'_>, ci: usize) -> Option<Page> {
    let s = SHOP.0.borrow();
    let slot = *s.cats.get(ci)?;
    let items = s.items.get(ci)?.clone();
    let v = s.veh;
    drop(s);
    let now = fitted(g, v, slot);
    let paint = PAINT_SLOTS.contains(&slot) || slot_name(slot).contains("Peinture") || slot_name(slot).contains("Néon");
    let mut rows = alloc::vec![Row::action("Retirer la pièce posée").description("Enlève l'article de cette catégorie.")];
    for (k, item) in items.iter().enumerate() {
        let mut label = format!("{} n°{}", slot_name(slot), k + 1);
        if paint {
            if let Some((r, gg, b)) = paint_rgb(g, *item) {
                label = format!("{label} · RVB {r},{gg},{b}");
            }
        }
        let mut row = Row::action(label).description(format!("0x{item:08X} · Entrée : poser"));
        if now == Some(*item) {
            row = row.detail("posé");
        }
        rows.push(row);
    }
    Some(Page::new(P_CAT0 + ci as u32, slot_name(slot), rows).with_search())
}

fn extras_page(g: &Game<'_>) -> Page {
    let mut rows = Vec::new();
    for i in 1..=13 {
        rows.push(Row::action(format!("Extra {i} : activer")));
        rows.push(Row::action(format!("Extra {i} : désactiver")));
    }
    let _ = g;
    Page::new(P_EXTRAS, "Extras", rows)
}

fn saved_page(g: &Game<'_>) -> Page {
    let mut rows = alloc::vec![Row::action("Sauvegarder le véhicule actuel").description("Modèle et pièces posées.")];
    for k in g.store().keys() {
        if let Some(n) = k.strip_prefix("veh.") {
            rows.push(Row::action(String::from(n)).description("Entrée : le faire apparaître avec ses pièces."));
        }
    }
    Page::new(P_SAVED_VEH, "Véhicules sauvegardés", rows)
}

fn rand_plate(g: &Game<'_>) -> String {
    const C: &[u8] = b"ABCDEFGHJKLMNPRSTUVWXYZ0123456789";
    (0..8).map(|_| C[crate::more::rand(g, C.len() as u32) as usize] as char).collect()
}

fn smoke(g: &Game<'_>, v: ScriptHandle, rgb: (u8, u8, u8)) -> Result<()> {
    if !raw::vehicle_has_extras(g, v) {
        return Err(Error::Refused("ce véhicule n'a pas de composant d'extras"));
    }
    let mut a = Args::new();
    a.handle(v).f32(rgb.0 as f32 / 255.0).f32(rgb.1 as f32 / 255.0).f32(rgb.2 as f32 / 255.0);
    call(g, TYRE_SMOKE_RGB, &a, 0).ok_or_else(unavailable)?;
    let mut b = Args::new();
    b.handle(v).i32(26);
    call(g, TOGGLE_MOD, &b, 0);
    raw::vehicle_apply_variation(g, v);
    Ok(())
}

/// A random paint item in each paint slot the vehicle has: how many layers changed.
pub fn random_paint(g: &Game<'_>, v: ScriptHandle) -> Result<usize> {
    let cats = raw::vehicle_mods(g, v, 0).ok_or_else(unavailable)?;
    let mut n = 0;
    for slot in PAINT_SLOTS {
        if !cats.contains(&slot) {
            continue;
        }
        let items = raw::vehicle_mods(g, v, slot).unwrap_or_default();
        if items.is_empty() {
            continue;
        }
        let item = items[crate::more::rand(g, items.len() as u32) as usize];
        if fit(g, v, item, slot).is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

pub fn remove_trackers(g: &Game<'_>, v: ScriptHandle) -> Result<usize> {
    let car = g.vehicle_from_handle(v).ok_or(Error::NotFound)?;
    let mut n = 0;
    for t in TRACKERS {
        if car.has_custom_item(t).unwrap_or(false) && car.remove_custom_item(t).is_ok() {
            n += 1;
        }
    }
    if n > 0 {
        raw::vehicle_apply_variation(g, v);
    }
    Ok(n)
}

fn max_slot(g: &Game<'_>, v: ScriptHandle, slot: u32, name: &str) -> Result<bool> {
    let items = raw::vehicle_mods(g, v, slot).ok_or_else(unavailable)?;
    let Some(&top) = items.last() else {
        say(g, &format!("{name} : aucune pièce pour ce véhicule"));
        return Ok(false);
    };
    fit(g, v, top, slot)?;
    Ok(true)
}

fn root_event(g: &Game<'_>, menu: &mut Menu, row: usize, delta: i32) -> Result<Option<u32>> {
    let label = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()).unwrap_or_default();
    let Some(fi) = FIXED.iter().position(|(l, _)| *l == label) else {
        let s = SHOP.0.borrow();
        let ci = s.cats.iter().position(|c| slot_name(*c) == label);
        return Ok(ci.map(|c| P_CAT0 + c as u32));
    };
    if delta != 0 {
        if fi == 3 {
            let n = SMOKE.len() as i32;
            let i = (SMOKE_I.load(Relaxed) as i32 + delta).rem_euclid(n);
            SMOKE_I.store(i as u32, Relaxed);
            refresh(menu, root_page(g));
        }
        return Ok(None);
    }
    let v = veh(g)?;
    match fi {
        0 => {
            g.ask_text("Texte de la plaque (8 max)", "", move |g, text| {
                let Some(t) = text else { return Ok(()) };
                say(g, if raw::set_plate(g, v, &t) { "Plaque écrite" } else { UNAVAILABLE });
                Ok(())
            })?;
        }
        1 => {
            let t = rand_plate(g);
            say(g, &if raw::set_plate(g, v, &t) { format!("Plaque : {t}") } else { String::from(UNAVAILABLE) });
        }
        2 => return Ok(Some(P_EXTRAS)),
        3 => {
            smoke(g, v, SMOKE[SMOKE_I.load(Relaxed) as usize % SMOKE.len()].1)?;
            say(g, "Fumée des pneus appliquée");
        }
        4 => {
            g.ask_text("Fumée R, V, B (0..255)", "255, 0, 0", move |g, text| {
                let Some(t) = text else { return Ok(()) };
                let n: Vec<u8> = t.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|s| s.parse().ok()).collect();
                if n.len() == 3 {
                    smoke(g, v, (n[0], n[1], n[2]))?;
                    say(g, "Fumée des pneus appliquée");
                }
                Ok(())
            })?;
        }
        5 => {
            let n = remove_trackers(g, v)?;
            say(g, &format!("{n} traceur(s) retiré(s)"));
        }
        12 | 13 => {
            let add = fi == 12;
            g.ask_text(if add { "Article à poser (hash 0x...)" } else { "Article à retirer (hash 0x...)" }, "0x", move |g, text| {
                let Some(t) = text else { return Ok(()) };
                let Ok(item) = u32::from_str_radix(t.trim().trim_start_matches("0x").trim_start_matches("0X"), 16) else { return Ok(()) };
                let r = if add { fit(g, v, item, 0) } else { unfit(g, v, item) };
                match r {
                    Ok(()) => say(g, if add { "Article posé" } else { "Article retiré" }),
                    Err(e) => say(g, &format!("{e}")),
                }
                Ok(())
            })?;
        }
        14..=20 => {
            if !raw::vehicle_has_extras(g, v) {
                return Err(Error::Refused("ce véhicule n'a pas de composant d'extras"));
            }
            let idx = 23 + (fi - 14) as i32;
            let mut a = Args::new();
            a.handle(v).i32(idx);
            call(g, TOGGLE_MOD, &a, 0).ok_or_else(unavailable)?;
            raw::vehicle_apply_variation(g, v);
            say(g, &format!("Mod {idx} activé"));
        }
        6..=9 => {
            let (slot, name) = PERF[fi - 6];
            if max_slot(g, v, slot, name)? {
                say(g, &format!("{name} : meilleure pièce posée"));
            }
        }
        10 => {
            // One per call, as chiev-vi advises; the next ones on later ticks.
            PERF_QUEUE.store(1 | (4 << 8), Relaxed);
            say(g, "Améliorations : une catégorie à la fois...");
        }
        11 => {
            load(g, v)?;
            refresh(menu, root_page(g));
            say(g, "Catégories relues");
        }
        _ => {}
    }
    Ok(None)
}

/// Pending "max everything": bit 0 running, bits 8.. how many categories left.
static PERF_QUEUE: AtomicU32 = AtomicU32::new(0);
static PERF_AT: AtomicU64 = AtomicU64::new(0);

fn refresh(menu: &mut Menu, page: Page) {
    if let Some(p) = menu.page_mut() {
        if p.id == page.id {
            let sel = p.selected();
            p.set_rows(page.rows);
            p.select(sel);
        }
    }
}

/// Saves the current vehicle: model and every fitted item.
fn save_vehicle(g: &Game<'_>) -> Result<()> {
    let v = veh(g)?;
    let car = g.vehicle_from_handle(v).ok_or(Error::NotFound)?;
    let model = car.model()?;
    load(g, v)?;
    let mut items = Vec::new();
    for &c in &SHOP.0.borrow().cats {
        if let Some(i) = fitted(g, v, c) {
            items.push(format!("{c:08X}:{i:08X}"));
        }
    }
    let n = g.store().keys().iter().filter(|k| k.starts_with("veh.")).count() + 1;
    let name = format!("veh.{} #{n}", model);
    g.store().set(&name, format!("{:016X};{}", model.hash(), items.join(",")))?;
    say(g, &format!("Véhicule sauvegardé ({} pièces)", items.len()));
    Ok(())
}

fn spawn_saved(g: &Game<'_>, key: &str) -> Result<()> {
    let data = g.store().get(&format!("veh.{key}")).ok_or(Error::NotFound)?;
    let (m, items) = data.split_once(';').unwrap_or((&data, ""));
    let model = Model::from_hash(u64::from_str_radix(m, 16).map_err(|_| Error::NotFound)?);
    let items: Vec<(u32, u32)> = items
        .split(',')
        .filter_map(|p| {
            let (a, b) = p.split_once(':')?;
            Some((u32::from_str_radix(a, 16).ok()?, u32::from_str_radix(b, 16).ok()?))
        })
        .collect();
    crate::spawn(g, model)?;
    g.after(1500, move |g| {
        if let Ok(v) = veh(g) {
            for (slot, item) in &items {
                let _ = fit(g, v, *item, *slot);
            }
            say(g, &format!("{} pièce(s) remise(s)", items.len()));
        }
        Ok(())
    });
    Ok(())
}

fn classes_page() -> Page {
    use crate::vehicle_classes::{CLASSES, VEHICLES};
    let rows = CLASSES
        .iter()
        .enumerate()
        .map(|(c, n)| Row::submenu(*n).detail(format!("{}", VEHICLES.iter().filter(|v| v.0 as usize == c).count())))
        .collect();
    Page::new(P_CLASSES, "Véhicules par catégorie", rows)
}

/// The vehicles of a class, by the name the game shows (model keys behind the rows in SHOWN).
static SHOWN: Shared<Vec<u64>> = Shared(RefCell::new(Vec::new()));

fn class_page(g: &Game<'_>, c: usize) -> Option<Page> {
    use crate::vehicle_classes::{CLASSES, VEHICLES};
    let models = g.vehicle_models();
    let mut list: Vec<(String, u64)> = VEHICLES
        .iter()
        .filter(|v| v.0 as usize == c)
        .map(|v| {
            let name = models.iter().find(|m| m.model.hash() == v.1).map(|m| {
                if m.make.is_empty() { m.name.clone() } else { format!("{} {}", m.make, m.name) }
            });
            (name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("0x{:016X}", v.1)), v.1)
        })
        .collect();
    list.sort();
    let rows = list.iter().map(|(n, _)| Row::action(n.clone()).description("Entrée : le faire apparaître.")).collect();
    *SHOWN.0.borrow_mut() = list.into_iter().map(|t| t.1).collect();
    Some(Page::new(P_CLASS0 + c as u32, *CLASSES.get(c)?, rows))
}

pub fn build(g: &Game<'_>, id: u32) -> Option<Page> {
    Some(match id {
        P_CLASSES => classes_page(),
        _ if (P_CLASS0..P_CLASS0 + 64).contains(&id) => class_page(g, (id - P_CLASS0) as usize)?,
        P_LSC => root_page(g),
        P_EXTRAS => extras_page(g),
        P_SAVED_VEH => saved_page(g),
        _ if (P_CAT0..P_CAT0 + 500).contains(&id) => cat_page(g, (id - P_CAT0) as usize)?,
        _ => return None,
    })
}

pub fn event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Option<Option<u32>>> {
    let (page, row, delta) = match ev {
        Event::Selected { page, row } => (*page, *row, 0),
        Event::Adjust { page, row, delta } => (*page, *row, *delta),
        Event::Search { page, text } if *page == P_LSC || (P_CAT0..P_CAT0 + 500).contains(page) => {
            if let (Some(fresh), Some(p)) = (build(g, *page), menu.page_mut()) {
                let q = text.to_lowercase();
                p.set_rows(fresh.rows.into_iter().filter(|r| q.is_empty() || r.label.to_lowercase().contains(&q)).collect());
            }
            return Ok(Some(None));
        }
        _ => return Ok(None),
    };
    let r: Result<Option<u32>> = match page {
        P_CLASSES if delta == 0 => Ok(Some(P_CLASS0 + row as u32)),
        _ if (P_CLASS0..P_CLASS0 + 64).contains(&page) && delta == 0 => {
            let key = SHOWN.0.borrow().get(row).copied();
            match key {
                Some(k) => crate::spawn(g, Model::from_hash(k)).map(|_| None),
                None => Ok(None),
            }
        }
        P_LSC => root_event(g, menu, row, delta),
        P_EXTRAS if delta == 0 => (|| {
            let v = veh(g)?;
            if !raw::vehicle_has_extras(g, v) {
                return Err(Error::Refused("ce véhicule n'a pas d'extras"));
            }
            let i = (row / 2 + 1) as i32;
            let mut a = Args::new();
            a.handle(v).i32(i);
            call(g, if row % 2 == 0 { EXTRA_ON } else { EXTRA_OFF }, &a, 0).ok_or_else(unavailable)?;
            raw::vehicle_apply_variation(g, v);
            say(g, &format!("Extra {i} : {}", if row % 2 == 0 { "activé" } else { "désactivé" }));
            Ok(None)
        })(),
        P_SAVED_VEH if delta == 0 => {
            if row == 0 {
                save_vehicle(g).map(|_| None)
            } else {
                let label = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()).unwrap_or_default();
                spawn_saved(g, &label).map(|_| None)
            }
        }
        _ if (P_CAT0..P_CAT0 + 500).contains(&page) && delta == 0 => (|| {
            let ci = (page - P_CAT0) as usize;
            let (v, slot, items) = {
                let s = SHOP.0.borrow();
                (s.veh, *s.cats.get(ci).ok_or(Error::NotFound)?, s.items.get(ci).cloned().unwrap_or_default())
            };
            if veh(g)? != v {
                return Err(Error::Refused("ces pièces sont celles d'un autre véhicule : rouvre l'atelier"));
            }
            if row == 0 {
                if let Some(i) = fitted(g, v, slot) {
                    unfit(g, v, i)?;
                    say(g, "Pièce retirée");
                }
            } else {
                let label = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()).unwrap_or_default();
                let k: usize = label.split("n°").nth(1).and_then(|s| s.split(' ').next()).and_then(|s| s.parse().ok()).unwrap_or(0);
                let item = *items.get(k.wrapping_sub(1)).ok_or(Error::NotFound)?;
                fit(g, v, item, slot)?;
                say(g, "Pièce posée");
            }
            if let Some(p) = cat_page(g, ci) {
                refresh(menu, p);
            }
            Ok(None)
        })(),
        _ => return Ok(None),
    };
    match r {
        Ok(Some(id)) => Ok(Some(Some(id))),
        Ok(None) => Ok(Some(None)),
        Err(e) => {
            say(g, &format!("{e}"));
            Ok(Some(None))
        }
    }
}

/// Fuel and the queued upgrades.
pub fn tick(g: &Game<'_>, frame: bool) {
    if frame {
        return;
    }
    let now = g.now_ms();
    let q = PERF_QUEUE.load(Relaxed);
    if q & 1 != 0 && now.saturating_sub(PERF_AT.load(Relaxed)) > 1000 {
        PERF_AT.store(now, Relaxed);
        let left = q >> 8;
        if left == 0 {
            PERF_QUEUE.store(0, Relaxed);
            say(g, "Améliorations terminées");
        } else {
            let (slot, name) = PERF[(4 - left) as usize];
            if let Ok(v) = veh(g) {
                let _ = max_slot(g, v, slot, name);
            }
            PERF_QUEUE.store(1 | ((left - 1) << 8), Relaxed);
        }
    }
    let Ok(v) = veh(g) else {
        FUEL_LAST.store(u32::MAX, Relaxed);
        return;
    };
    if INFINITE_FUEL.load(Relaxed) {
        let mut a = Args::new();
        a.handle(v).f32(1.0);
        call(g, SET_MIN_PETROL_FRACTION, &a, 0);
    }
    let burn = FUEL_BURN.load(Relaxed);
    if burn != 100 && has(g, PETROL_CAP_LEVEL) && now.saturating_sub(FUEL_AT.load(Relaxed)) >= 500 {
        FUEL_AT.store(now, Relaxed);
        if let Some((cap, level)) = fuel(g, v) {
            let last = FUEL_LAST.load(Relaxed);
            if last != u32::MAX && cap > 0.0 {
                let prev = f32::from_bits(last);
                let drop = prev - level;
                if drop > 0.0 && drop < cap * 0.2 {
                    let want = (prev - drop * burn as f32 / 100.0).clamp(0.0, cap);
                    let mut a = Args::new();
                    a.handle(v).f32(want / cap);
                    call(g, SET_PETROL_FRACTION, &a, 0);
                    FUEL_LAST.store(want.to_bits(), Relaxed);
                    return;
                }
            }
            FUEL_LAST.store(level.to_bits(), Relaxed);
        }
    }
}

/// The vehicle's fuel: (capacity, level).
pub fn fuel(g: &Game<'_>, v: ScriptHandle) -> Option<(f32, f32)> {
    let (mut cap, mut level) = (0f32, 0f32);
    let mut a = Args::new();
    a.handle(v).ptr(&mut cap as *mut f32).ptr(&mut level as *mut f32);
    call(g, PETROL_CAP_LEVEL, &a, 0)?;
    (cap.is_finite() && level.is_finite()).then_some((cap, level))
}
