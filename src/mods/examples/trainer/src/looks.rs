//! Appearance pages of the second pass: body sliders and size, the wardrobe slot by slot (every
//! clothing piece, hair, make-up and tattoo the game has for the character, with their colour
//! variants), the model's own outfits, saved part sets, worn pieces (yours and the nearest person's)
//! and walk styles.
//!
//! Game functions: [`crate::raw`] (MetaPed catalogue and items, outfits, body store, walk style).
//! Item categories: Kerosene's catalogue (ids only) and MetaPed category names (MIT); no item names.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use yasmani::menu::{Event, Menu, Page, Row};
use yasmani::{Error, Game, Result, ScriptHandle};

use crate::extras::{say, UNAVAILABLE};
use crate::more::Shared;
use crate::raw;
use crate::wardrobe_data::{CATS, ITEMS, METAPED_CATS};

pub const P_BODY: u32 = 220;
pub const P_WARD: u32 = 230;
pub const P_WORN: u32 = 231;
pub const P_NEAR_WORN: u32 = 232;
pub const P_MODEL_OUTFITS: u32 = 233;
pub const P_PARTSETS: u32 = 234;
pub const P_WALK: u32 = 240;
/// Wardrobe category pages: 1000 + group.
const P_WARD_CAT0: u32 = 1000;

fn me(g: &Game<'_>) -> Result<ScriptHandle> {
    crate::more::me_h(g).ok_or(Error::NotFound)
}

fn unavailable() -> Error {
    Error::Refused(UNAVAILABLE)
}

// ---- Body ----------------------------------------------------------------------------------------

/// (label, more id, less id (0: one input), kind: 0 shape, 1 fat, 2 muscle). Ids: Kerosene
/// `bodyshape.cpp` (MIT), the game's body control names via SixNG (holdmysocks) / OpenVI (GPL-3.0).
const CONTROLS: [(&str, u32, u32, u8); 36] = [
    ("Poitrine : graisse", 0xFBC1_8785, 0x4716_4EB7, 1),
    ("Poitrine : muscle", 0xF8CA_1901, 0, 2),
    ("Seins : taille", 0x377B_0101, 0x48F9_0678, 0),
    ("Seins : hauteur", 0xF9BC_636E, 0x12B6_DD5F, 0),
    ("Seins : écartement", 0xB3E7_142F, 0x36C8_00C8, 0),
    ("Seins : rondeur", 0x8A7D_0C78, 0xB2EF_CB7F, 0),
    ("Décolleté", 0xF9DC_7B4C, 0xC771_7EDF, 0),
    ("Hauteur de la poitrine", 0xA064_C82B, 0x9B89_A2B0, 0),
    ("Ventre : graisse", 0xEFC8_58C0, 0x74A5_940E, 1),
    ("Ventre : muscle (abdos)", 0x860A_629A, 0, 2),
    ("Ventre : rondeur", 0xA1AE_DE2A, 0, 0),
    ("Poignées d'amour", 0xB0C8_1E7F, 0x9FFE_C641, 1),
    ("Obliques (muscle)", 0x3F08_8CD7, 0, 2),
    ("Hanches : graisse", 0x0978_BF99, 0x596B_89F1, 1),
    ("Hanches : muscle", 0xFC1A_AED3, 0, 2),
    ("Hanches : largeur", 0x6C83_D62B, 0, 0),
    ("Hanches : hauteur", 0xA64A_2B22, 0xEE16_A69C, 0),
    ("Fessiers : graisse", 0xB65F_7951, 0x1D70_BFC2, 1),
    ("Fessiers : muscle", 0x2267_FEEB, 0, 2),
    ("Fessiers : taille", 0x5A50_2AE2, 0, 0),
    ("Cuisses : graisse", 0x525A_6395, 0x7636_CA63, 1),
    ("Cuisses : muscle", 0x9E37_DC2E, 0, 2),
    ("Mollets : graisse", 0x4C92_B04A, 0xB392_5C52, 1),
    ("Mollets : muscle", 0x798A_A11F, 0, 2),
    ("Épaules : graisse", 0x6D82_64CA, 0xFB03_9566, 1),
    ("Épaules : muscle", 0xAB82_DA7B, 0, 2),
    ("Bras : graisse", 0xC8A4_1369, 0x5A70_29E5, 1),
    ("Bras : muscle", 0x3765_7A6B, 0, 2),
    ("Biceps", 0xC0FD_5915, 0, 2),
    ("Triceps", 0xA981_E727, 0, 2),
    ("Avant-bras : graisse", 0x7E5F_130B, 0x49C5_AC98, 1),
    ("Avant-bras : muscle", 0x33C4_E1EA, 0, 2),
    ("Dos : graisse", 0x722B_3991, 0xE794_22CF, 1),
    ("Dos : muscle", 0x083E_8443, 0, 2),
    ("Cou : graisse", 0x3346_33C1, 0xEFC4_DBFF, 1),
    ("Cou : muscle", 0x97D1_11CF, 0, 2),
];

/// Presets: (name, fat, muscle, size in hundredths).
const PRESETS: [(&str, i8, i8, u8); 6] = [
    ("Préréglage : athlétique", -2, 5, 100),
    ("Préréglage : bodybuilder", 0, 10, 102),
    ("Préréglage : costaud / lourd", 7, 4, 102),
    ("Préréglage : sec / découpé", -4, 8, 100),
    ("Préréglage : mince", -6, -2, 100),
    ("Préréglage : haltérophile", 4, 9, 103),
];

struct Body {
    /// Slider per control, in tenths (-10..10).
    sliders: [i8; 36],
    fat: i8,
    muscle: i8,
    /// Body size in hundredths (100..125).
    size: u8,
    /// The store the own values were read from, and those values (id -> value).
    store: usize,
    own: Vec<(u32, f32)>,
}

static BODY: Shared<Body> = Shared(RefCell::new(Body { sliders: [0; 36], fat: 0, muscle: 0, size: 100, store: 0, own: Vec::new() }));
pub static BODY_HOLD: AtomicBool = AtomicBool::new(false);
static BODY_DIRTY: AtomicBool = AtomicBool::new(false);

const BODY_FIXED: usize = 4 + PRESETS.len();

fn tenth(v: i8) -> String {
    let s = if v < 0 { "-" } else if v > 0 { "+" } else { "" };
    format!("{s}{},{}", v.unsigned_abs() / 10, v.unsigned_abs() % 10)
}

fn body_page() -> Page {
    let b = BODY.0.borrow();
    let mut rows = alloc::vec![
        Row::toggle("Maintenir le corps", BODY_HOLD.load(Relaxed)).description("Réécrit les réglages quand le jeu remet les siens (tenues, cinématiques)."),
        Row::action("Graisse du corps (tout)").detail(format!("« {} »", tenth(b.fat))).description("Gauche / droite : toutes les zones de graisse."),
        Row::action("Muscle du corps (tout)").detail(format!("« {} »", tenth(b.muscle))).description("Gauche / droite : tous les muscles."),
        Row::action("Taille du corps").detail(format!("« {},{:02}x »", b.size / 100, b.size % 100)).description("1,00 : la tienne ; jusqu'à 1,25 (jamais plus petit)."),
    ];
    for (name, ..) in PRESETS {
        rows.push(Row::action(name).description("Graisse, muscle et taille d'un coup."));
    }
    for (i, c) in CONTROLS.iter().enumerate() {
        rows.push(Row::action(c.0).detail(format!("« {} »", tenth(b.sliders[i]))).description("Gauche / droite : -1,0 .. +1,0 autour de ton corps."));
    }
    rows.push(Row::action("Tout remettre à zéro (corps d'origine)"));
    Page::new(P_BODY, "Corps et morphologie (Jason / Lucia)", rows)
}

/// Writes the sliders on the player's body (Jason and Lucia only, as Kerosene does: adult bodies).
fn body_apply(g: &Game<'_>, reset: bool) -> Result<()> {
    let h = me(g)?;
    if raw::protagonist(g, h).is_none() {
        return Err(Error::Refused("Jason ou Lucia seulement"));
    }
    let store = raw::body_store(g, h).ok_or_else(unavailable)?;
    let mut b = BODY.0.borrow_mut();
    if b.store != store || b.own.is_empty() {
        b.own = raw::body_values(store).into_iter().filter_map(|(id, v)| v.map(|v| (id, v))).collect();
        b.store = store;
    }
    let own = |id: u32| b.own.iter().find(|(i, _)| *i == id).map(|(_, v)| *v);
    let mut n = 0;
    for (i, c) in CONTROLS.iter().enumerate() {
        let extra = match c.3 {
            1 => b.fat,
            2 => b.muscle,
            _ => 0,
        };
        let s = if reset { 0.0 } else { ((b.sliders[i] as i32 + extra as i32).clamp(-10, 10)) as f32 / 10.0 };
        let (Some(more), less) = (own(c.1), if c.2 != 0 { own(c.2) } else { None }) else { continue };
        if c.2 == 0 || less.is_none() {
            n += raw::body_set(store, c.1, more + s) as usize;
        } else {
            let less = less.unwrap_or(0.0);
            n += raw::body_set(store, c.1, more + s.max(0.0)) as usize;
            n += raw::body_set(store, c.2, less + (-s).max(0.0)) as usize;
        }
    }
    let size = if reset { 1.0 } else { b.size as f32 / 100.0 };
    if let Some(own_size) = raw::body_size_now(g, h) {
        raw::body_size(g, h, size.max(own_size.min(1.0)));
    }
    drop(b);
    BODY_DIRTY.store(!reset, Relaxed);
    if n == 0 {
        return Err(unavailable());
    }
    Ok(())
}

fn body_event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<()> {
    let (row, delta) = match ev {
        Event::Selected { row, .. } => (*row, 0),
        Event::Toggled { row, .. } => (*row, 0),
        Event::Adjust { row, delta, .. } => (*row, *delta),
        _ => return Ok(()),
    };
    {
        let mut b = BODY.0.borrow_mut();
        match row {
            0 => {
                let on = !BODY_HOLD.load(Relaxed);
                BODY_HOLD.store(on, Relaxed);
            }
            1 => b.fat = (b.fat as i32 + delta).clamp(-10, 10) as i8,
            2 => b.muscle = (b.muscle as i32 + delta).clamp(-10, 10) as i8,
            3 => b.size = (b.size as i32 + delta).clamp(100, 125) as u8,
            r if (4..BODY_FIXED).contains(&r) => {
                let p = PRESETS[r - 4];
                b.fat = p.1;
                b.muscle = p.2;
                b.size = p.3;
                b.sliders = [0; 36];
            }
            r if (BODY_FIXED..BODY_FIXED + 36).contains(&r) => {
                let i = r - BODY_FIXED;
                b.sliders[i] = (b.sliders[i] as i32 + delta).clamp(-10, 10) as i8;
            }
            _ => {
                b.sliders = [0; 36];
                b.fat = 0;
                b.muscle = 0;
                b.size = 100;
            }
        }
    }
    if row != 0 {
        let reset = row >= BODY_FIXED + 36;
        if let Err(e) = body_apply(g, reset) {
            say(g, &format!("Corps : {e}"));
        } else if delta == 0 {
            say(g, if reset { "Corps d'origine" } else { "Corps appliqué" });
        }
    }
    refresh(g, menu, body_page());
    Ok(())
}

/// Sets the whole-body fat / muscle and size (from the player options and presets elsewhere).
pub fn body_quick(g: &Game<'_>, fat: i8, muscle: i8, size: u8) -> Result<()> {
    {
        let mut b = BODY.0.borrow_mut();
        b.fat = fat;
        b.muscle = muscle;
        b.size = size;
    }
    body_apply(g, false)
}

pub fn body_reset(g: &Game<'_>) -> Result<()> {
    {
        let mut b = BODY.0.borrow_mut();
        b.sliders = [0; 36];
        b.fat = 0;
        b.muscle = 0;
        b.size = 100;
    }
    body_apply(g, true)
}

// ---- Wardrobe ------------------------------------------------------------------------------------

/// A wardrobe group: Kerosene category (index into CATS) or a MetaPed category (by hash).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Kero(u8),
    Meta(u32),
}

struct Wardrobe {
    ty: u8,
    /// (group, items (key, MetaPed category))
    groups: Vec<(Group, Vec<(u32, u32)>)>,
    /// The chosen variation index per item key.
    var: Vec<(u32, u16)>,
    /// Items waiting for the game to stream them: (item, variation, stack, deadline).
    pending: Vec<(u32, u32, bool, u64)>,
    /// Rows of the list page on screen: item keys (worn / nearest pages) or outfit hashes.
    shown: Vec<u32>,
}

static WARD: Shared<Wardrobe> =
    Shared(RefCell::new(Wardrobe { ty: 0xFF, groups: Vec::new(), var: Vec::new(), pending: Vec::new(), shown: Vec::new() }));
pub static STAY_UNDRESSED: AtomicBool = AtomicBool::new(false);
static PENDING_AT: AtomicU64 = AtomicU64::new(0);

fn kero_cat(item: u32, ty: u8) -> Option<u8> {
    let i = ITEMS.binary_search_by_key(&item, |t| t.0).ok()?;
    let (_, cat, gender) = ITEMS[i];
    // gender 1 male, 2 female; MetaPed type 0 male, 1 female.
    if gender != 0 && gender != ty + 1 {
        return None;
    }
    Some(cat)
}

fn meta_name(cat: u32) -> Option<&'static str> {
    METAPED_CATS.binary_search_by_key(&cat, |t| t.0).ok().map(|i| METAPED_CATS[i].1)
}

fn group_name(gr: Group) -> String {
    match gr {
        Group::Kero(c) => String::from(CATS.get(c as usize).map_or("?", |c| c.0)),
        Group::Meta(h) => match meta_name(h) {
            Some(n) => format!("Moteur : {n}"),
            None => format!("Moteur : 0x{h:08X}"),
        },
    }
}

fn is_tattoo(gr: Group) -> bool {
    matches!(gr, Group::Kero(c) if CATS.get(c as usize).is_some_and(|c| c.0 == "Tatouages"))
}

/// Stacked on what is in the slot (tattoos, jewellery, piercings) rather than replacing it.
fn stacks(gr: Group) -> bool {
    match gr {
        Group::Kero(c) => CATS.get(c as usize).is_some_and(|c| {
            matches!(c.0, "Tatouages" | "Piercings et boucles d'oreilles" | "Colliers et chaînes" | "Bracelets" | "Bagues" | "Maquillage")
        }),
        Group::Meta(_) => false,
    }
}

/// Reads the player's MetaPed catalogue (once per type) and groups it.
fn load_wardrobe(g: &Game<'_>) -> Result<()> {
    let h = me(g)?;
    let ty = raw::metaped_type(g, h).ok_or(Error::Refused("ce personnage n'a pas de garde-robe (animal ?)"))?;
    let mut w = WARD.0.borrow_mut();
    if w.ty == ty && !w.groups.is_empty() {
        return Ok(());
    }
    let items = raw::catalogue(ty);
    if items.is_empty() {
        return Err(unavailable());
    }
    let mut groups: Vec<(Group, Vec<(u32, u32)>)> = Vec::new();
    for (key, cat) in items {
        let gr = match kero_cat(key, ty) {
            Some(c) => Group::Kero(c),
            None => Group::Meta(cat),
        };
        match groups.iter_mut().find(|(g0, _)| *g0 == gr) {
            Some((_, v)) => v.push((key, cat)),
            None => groups.push((gr, alloc::vec![(key, cat)])),
        }
    }
    for (_, v) in groups.iter_mut() {
        v.sort_unstable();
    }
    groups.sort_by(|a, b| match (a.0, b.0) {
        (Group::Kero(x), Group::Kero(y)) => x.cmp(&y),
        (Group::Kero(_), Group::Meta(_)) => core::cmp::Ordering::Less,
        (Group::Meta(_), Group::Kero(_)) => core::cmp::Ordering::Greater,
        (Group::Meta(x), Group::Meta(y)) => meta_name(x).unwrap_or("~").cmp(meta_name(y).unwrap_or("~")).then(x.cmp(&y)),
    });
    yasmani::log!("wardrobe: MetaPed type {ty}: {} groups", groups.len());
    w.ty = ty;
    w.groups = groups;
    Ok(())
}

const WARD_FIXED: [(&str, &str); 13] = [
    ("Rester déshabillé", "Retire les vêtements dès que le jeu les remet."),
    ("Tout enlever (corps nu, sous-vêtements gardés)", "Retire chaque catégorie portée sauf le corps."),
    ("Tenue aléatoire du modèle (jeu)", "Une des tenues que le jeu a pour ton modèle."),
    ("Tenues du modèle", "Les tenues du jeu pour ton modèle, une par une."),
    ("Tenue par hash", "Tape le hash d'une tenue (0x...)."),
    ("Pièces portées (inspecter, retirer)", "Ce que tu portes, pièce par pièce."),
    ("Pièces du PNJ le plus proche", "Ce qu'il porte ; Entrée : la mettre sur toi."),
    ("Copier toutes les pièces du PNJ le plus proche", "Transfert pièce par pièce sur ton personnage."),
    ("Textures : variante suivante de chaque pièce", "Change la couleur / texture de tout ce que tu portes."),
    ("Textures : variantes au hasard", "Une couleur au hasard pour chaque pièce portée."),
    ("Sauvegarder les pièces portées", "Un jeu de pièces que tu peux remettre plus tard."),
    ("Jeux de pièces sauvegardés", "Remettre un jeu de pièces."),
    ("Retirer tous les tatouages", "Retire toutes les catégories de tatouages."),
];

fn ward_page(g: &Game<'_>) -> Page {
    let mut rows: Vec<Row> = Vec::new();
    for (i, (l, d)) in WARD_FIXED.iter().enumerate() {
        rows.push(match i {
            0 => Row::toggle(*l, STAY_UNDRESSED.load(Relaxed)).description(*d),
            3 | 5 | 6 | 11 => Row::submenu(*l).description(*d),
            _ => Row::action(*l).description(*d),
        });
    }
    match load_wardrobe(g) {
        Ok(()) => {
            let w = WARD.0.borrow();
            for (gr, items) in &w.groups {
                rows.push(Row::submenu(group_name(*gr)).detail(format!("{}", items.len())));
            }
        }
        Err(e) => rows.push(Row::action(format!("Catalogue : {e}"))),
    }
    Page::new(P_WARD, "Garde-robe pièce par pièce", rows).with_search()
}

fn var_of(w: &Wardrobe, item: u32) -> u16 {
    w.var.iter().find(|(k, _)| *k == item).map_or(0, |(_, v)| *v)
}

fn cat_page(g: &Game<'_>, gi: usize) -> Option<Page> {
    let w = WARD.0.borrow();
    let (gr, items) = w.groups.get(gi)?;
    let mut rows = alloc::vec![Row::action("Retirer cette catégorie").description("Enlève ce que tu portes dans cette catégorie.")];
    for (k, (key, _)) in items.iter().enumerate() {
        let n = raw::item_info(w.ty, *key).map_or(0, |i| i.1);
        let v = var_of(&w, *key);
        let detail = if n > 1 { format!("« variante {}/{} »", v as usize + 1, n) } else { String::new() };
        rows.push(Row::action(format!("{} n°{}", group_name(*gr), k + 1)).detail(detail).description(format!("0x{key:08X} · gauche / droite : variante ; Entrée : porter.")));
    }
    let _ = g;
    Some(Page::new(P_WARD_CAT0 + gi as u32, group_name(*gr), rows))
}

/// Fits an item now, or queues it until the game has streamed it.
fn wear(g: &Game<'_>, item: u32, var_index: u16, stack: bool) -> Result<()> {
    let h = me(g)?;
    let ty = raw::metaped_type(g, h).ok_or_else(unavailable)?;
    let vars = raw::item_variations(ty, item);
    let var = vars.get(var_index as usize).copied().unwrap_or(0);
    match raw::equip_item(g, h, item, var, true, stack) {
        Some(1) => {
            say(g, "Pièce portée");
            Ok(())
        }
        Some(2) => {
            WARD.0.borrow_mut().pending.push((item, var, stack, g.now_ms() + 4000));
            Ok(())
        }
        Some(_) => Err(Error::Refused("pas une pièce de ce personnage")),
        None => Err(unavailable()),
    }
}

fn remove_group(g: &Game<'_>, gr_items: &[(u32, u32)], reason: u8) -> Result<()> {
    let h = me(g)?;
    let mut cats: Vec<u32> = gr_items.iter().map(|(_, c)| *c).collect();
    cats.sort_unstable();
    cats.dedup();
    if raw::remove_categories(g, h, &cats, reason) {
        Ok(())
    } else {
        Err(unavailable())
    }
}

fn worn_page(g: &Game<'_>, nearest: bool) -> Page {
    let mut rows = Vec::new();
    let mut shown = Vec::new();
    let who = if nearest {
        g.player().ok().and_then(|me| {
            g.nearby_peds(15.0).ok()?.into_iter().find(|p| p.entity() != me.entity() && p.is_alive()).and_then(|p| p.entity().handle().ok())
        })
    } else {
        crate::more::me_h(g)
    };
    match who.and_then(|h| raw::worn_items(g, h)) {
        Some(items) => {
            for (key, cat) in items {
                let name = meta_name(cat).map_or_else(|| format!("0x{cat:08X}"), String::from);
                rows.push(Row::action(format!("{name} · 0x{key:08X}")).description(if nearest { "Entrée : la porter." } else { "Entrée : retirer cette catégorie." }));
                shown.push(if nearest { key } else { cat });
            }
            if rows.is_empty() {
                rows.push(Row::action("(rien de porté)"));
            }
        }
        None => rows.push(Row::action(if nearest { "(personne à 15 m, ou pas de garde-robe)" } else { UNAVAILABLE })),
    }
    WARD.0.borrow_mut().shown = shown;
    Page::new(if nearest { P_NEAR_WORN } else { P_WORN }, if nearest { "Pièces du PNJ le plus proche" } else { "Pièces portées" }, rows)
}

fn outfits_page(g: &Game<'_>) -> Page {
    let list = crate::more::me_h(g).map(|h| raw::model_outfits(g, h, 96)).unwrap_or_default();
    let rows = if list.is_empty() {
        alloc::vec![Row::action(UNAVAILABLE)]
    } else {
        list.iter().enumerate().map(|(i, o)| Row::action(format!("Tenue n°{} (0x{o:08X})", i + 1))).collect()
    };
    WARD.0.borrow_mut().shown = list;
    Page::new(P_MODEL_OUTFITS, "Tenues du modèle", rows)
}

fn partsets_page(g: &Game<'_>) -> Page {
    let mut rows = Vec::new();
    let mut shown = Vec::new();
    for (k, v) in section(g, "parts.") {
        rows.push(Row::action(k.clone()).description(format!("{} pièce(s)", v.split(',').filter(|s| !s.is_empty()).count())));
        shown.push(0);
    }
    if rows.is_empty() {
        rows.push(Row::action("(aucun jeu sauvegardé)"));
    }
    WARD.0.borrow_mut().shown = shown;
    Page::new(P_PARTSETS, "Jeux de pièces sauvegardés", rows)
}

fn ward_action(g: &Game<'_>, menu: &mut Menu, row: usize) -> Result<Option<u32>> {
    match row {
        0 => {
            let on = !STAY_UNDRESSED.load(Relaxed);
            STAY_UNDRESSED.store(on, Relaxed);
            if on {
                let _ = raw::strip(g, me(g)?);
            }
            refresh(g, menu, ward_page(g));
        }
        1 => {
            let n = raw::strip(g, me(g)?).ok_or_else(unavailable)?;
            say(g, &format!("{n} catégorie(s) retirée(s)"));
        }
        2 => match raw::apply_outfit(g, me(g)?, 0, true) {
            Some(true) => say(g, "Tenue aléatoire"),
            Some(false) => say(g, "Aucune tenue pour ce modèle"),
            None => return Err(unavailable()),
        },
        3 => return Ok(Some(P_MODEL_OUTFITS)),
        4 => {
            g.ask_text("Hash de la tenue (0x...)", "0x", |g, text| {
                let Some(text) = text else { return Ok(()) };
                let t = text.trim().trim_start_matches("0x").trim_start_matches("0X");
                let Ok(hash) = u32::from_str_radix(t, 16) else { return Ok(()) };
                match raw::apply_outfit(g, me(g)?, hash, true) {
                    Some(true) => say(g, "Tenue appliquée"),
                    Some(false) => say(g, "Ce hash n'est pas une tenue de ce modèle"),
                    None => say(g, UNAVAILABLE),
                }
                Ok(())
            })?;
        }
        5 => return Ok(Some(P_WORN)),
        6 => return Ok(Some(P_NEAR_WORN)),
        7 => {
            let me_ = g.player()?;
            let near = g.nearby_peds(15.0)?.into_iter().find(|p| p.entity() != me_.entity() && p.is_alive()).ok_or(Error::NotFound)?;
            let items = raw::worn_items(g, near.entity().handle()?).ok_or_else(unavailable)?;
            let n = items.len();
            for (key, _) in items {
                let _ = wear(g, key, 0, false);
            }
            say(g, &format!("{n} pièce(s) copiée(s)"));
        }
        8 | 9 => {
            let h = me(g)?;
            let ty = raw::metaped_type(g, h).ok_or_else(unavailable)?;
            let items = raw::worn_items(g, h).ok_or_else(unavailable)?;
            let mut n = 0;
            for (key, _) in items {
                let vars = raw::item_variations(ty, key);
                if vars.len() < 2 {
                    continue;
                }
                let next = {
                    let mut w = WARD.0.borrow_mut();
                    let cur = var_of(&w, key);
                    let nv = if row == 8 { (cur as usize + 1) % vars.len() } else { crate::more::rand(g, vars.len() as u32) as usize } as u16;
                    w.var.retain(|(k, _)| *k != key);
                    w.var.push((key, nv));
                    nv
                };
                if wear(g, key, next, false).is_ok() {
                    n += 1;
                }
            }
            say(g, &format!("{n} pièce(s) changée(s)"));
        }
        10 => {
            let items = raw::worn_items(g, me(g)?).ok_or_else(unavailable)?;
            let list: Vec<String> = items.iter().map(|(k, _)| format!("{k:08X}")).collect();
            let n = section(g, "parts.").len() + 1;
            g.store().set(&format!("parts.Jeu {n}"), list.join(","))?;
            say(g, &format!("Jeu {n} sauvegardé ({} pièces)", list.len()));
        }
        11 => return Ok(Some(P_PARTSETS)),
        12 => {
            load_wardrobe(g)?;
            let all: Vec<(u32, u32)> = {
                let w = WARD.0.borrow();
                w.groups.iter().filter(|(gr, _)| is_tattoo(*gr)).flat_map(|(_, v)| v.iter().copied()).collect()
            };
            if all.is_empty() {
                return Err(Error::Refused("aucune catégorie de tatouage connue pour ce personnage"));
            }
            remove_group(g, &all, 1)?;
            say(g, "Tatouages retirés");
        }
        r => return Ok(Some(P_WARD_CAT0 + (r - WARD_FIXED.len()) as u32)),
    }
    Ok(None)
}

// ---- Walk styles -----------------------------------------------------------------------------------

/// `(ped, u32 style)`: handler 0x04BDAA60 writes the style (see `raw::walk_style`).
pub const SET_PED_WALK_STYLE: u64 = 0x8FF7_D24E_3A0C_8899;
/// `(ped)`: handler 0x04BC8570.
pub const CLEAR_PED_WALK_STYLE: u64 = 0xBA5F_D42B_D017_8906;

fn known_walks(g: &Game<'_>) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    for (k, v) in section(g, "walk.") {
        if let Ok(h) = u32::from_str_radix(k.trim_start_matches("0x"), 16) {
            out.push((h, v));
        }
    }
    out.sort_by_key(|t| t.0);
    out
}

const WALK_FIXED: usize = 4;

fn walk_page(g: &Game<'_>) -> Page {
    let mut rows = alloc::vec![
        Row::action("Analyser les démarches autour (80 m)").description("Lit la démarche de chaque personne proche et l'ajoute à la liste."),
        Row::action("Copier la démarche du PNJ le plus proche"),
        Row::action("Démarche au hasard (parmi les connues)"),
        Row::action("Démarche par défaut"),
    ];
    for (i, (h, seen)) in known_walks(g).iter().enumerate() {
        rows.push(Row::action(format!("Démarche n°{} (0x{h:08X})", i + 1)).description(format!("Vue sur : {seen}")));
    }
    Page::new(P_WALK, "Démarches", rows).with_search()
}

fn set_walk(g: &Game<'_>, h: ScriptHandle, style: u32) -> Result<()> {
    let mut a = yasmani::commands::Args::new();
    let ok = if style == 0 {
        a.handle(h);
        crate::extras::call(g, CLEAR_PED_WALK_STYLE, &a, 0).is_some()
    } else {
        a.handle(h).u32(style);
        crate::extras::call(g, SET_PED_WALK_STYLE, &a, 0).is_some()
    };
    if ok {
        Ok(())
    } else {
        Err(unavailable())
    }
}

fn scan_walks(g: &Game<'_>) -> Result<usize> {
    let me_ = g.player()?;
    let mut n = 0;
    for p in g.nearby_peds(80.0)? {
        if p.entity() == me_.entity() {
            continue;
        }
        let Ok(h) = p.entity().handle() else { continue };
        let Some(style) = raw::walk_style(g, h) else { continue };
        if style == 0 {
            continue;
        }
        let key = format!("walk.{style:08X}");
        if g.store().get(&key).is_none() {
            let model = p.model().map(|m| format!("{m}")).unwrap_or_default();
            let _ = g.store().set(&key, model);
            n += 1;
        }
    }
    Ok(n)
}

fn walk_event(g: &Game<'_>, menu: &mut Menu, row: usize) -> Result<()> {
    let h = me(g)?;
    match row {
        0 => {
            if raw::addr(raw::F::PedC2E).is_none() {
                return Err(unavailable());
            }
            let n = scan_walks(g)?;
            say(g, &format!("{n} nouvelle(s) démarche(s)"));
            refresh(g, menu, walk_page(g));
        }
        1 => {
            let me_ = g.player()?;
            let near = g.nearby_peds(20.0)?.into_iter().find(|p| p.entity() != me_.entity()).ok_or(Error::NotFound)?;
            let style = raw::walk_style(g, near.entity().handle()?).ok_or_else(unavailable)?;
            set_walk(g, h, style)?;
            say(g, &format!("Démarche copiée (0x{style:08X})"));
        }
        2 => {
            let k = known_walks(g);
            if k.is_empty() {
                return Err(Error::Refused("analyse d'abord les démarches autour"));
            }
            let (style, _) = &k[crate::more::rand(g, k.len() as u32) as usize];
            set_walk(g, h, *style)?;
            say(g, &format!("Démarche 0x{style:08X}"));
        }
        3 => {
            set_walk(g, h, 0)?;
            say(g, "Démarche par défaut");
        }
        r => {
            let label = menu.page().and_then(|p| p.rows.get(r)).map(|r| r.label.clone()).unwrap_or_default();
            let hex = label.split("(0x").nth(1).and_then(|s| s.split(')').next()).unwrap_or("");
            let style = u32::from_str_radix(hex, 16).map_err(|_| Error::NotFound)?;
            set_walk(g, h, style)?;
            say(g, &format!("Démarche 0x{style:08X}"));
        }
    }
    Ok(())
}

// ---- Dispatch -----------------------------------------------------------------------------------

/// The stored keys starting with `prefix` (prefix removed) and their values.
fn section(g: &Game<'_>, prefix: &str) -> Vec<(String, String)> {
    let st = g.store();
    let mut out: Vec<(String, String)> = st
        .keys()
        .into_iter()
        .filter_map(|k| {
            let rest = String::from(k.strip_prefix(prefix)?);
            let v = st.get(&k)?;
            Some((rest, v))
        })
        .collect();
    out.sort();
    out
}

fn refresh(_g: &Game<'_>, menu: &mut Menu, page: Page) {
    if let Some(p) = menu.page_mut() {
        if p.id == page.id {
            let sel = p.selected();
            p.set_rows(page.rows);
            p.select(sel);
        }
    }
}

pub fn build(g: &Game<'_>, id: u32) -> Option<Page> {
    Some(match id {
        P_BODY => body_page(),
        P_WARD => ward_page(g),
        P_WORN => worn_page(g, false),
        P_NEAR_WORN => worn_page(g, true),
        P_MODEL_OUTFITS => outfits_page(g),
        P_PARTSETS => partsets_page(g),
        P_WALK => walk_page(g),
        _ if (P_WARD_CAT0..P_WARD_CAT0 + 500).contains(&id) => cat_page(g, (id - P_WARD_CAT0) as usize)?,
        _ => return None,
    })
}

fn mine(id: u32) -> bool {
    matches!(id, P_BODY | P_WARD | P_WORN | P_NEAR_WORN | P_MODEL_OUTFITS | P_PARTSETS | P_WALK) || (P_WARD_CAT0..P_WARD_CAT0 + 500).contains(&id)
}

pub fn event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Option<Option<u32>>> {
    let page = match ev {
        Event::Selected { page, .. } | Event::Toggled { page, .. } | Event::Adjust { page, .. } | Event::Search { page, .. } => *page,
        _ => return Ok(None),
    };
    if !mine(page) {
        return Ok(None);
    }
    if let Event::Search { text, .. } = ev {
        let fresh = build(g, page);
        if let (Some(fresh), Some(p)) = (fresh, menu.page_mut()) {
            let q = text.to_lowercase();
            p.set_rows(fresh.rows.into_iter().filter(|r| q.is_empty() || r.label.to_lowercase().contains(&q)).collect());
        }
        return Ok(Some(None));
    }
    let row = match ev {
        Event::Selected { row, .. } | Event::Toggled { row, .. } | Event::Adjust { row, .. } => *row,
        _ => 0,
    };
    let r: Result<Option<u32>> = match page {
        P_BODY => body_event(g, menu, ev).map(|_| None),
        P_WALK => match ev {
            Event::Selected { .. } => walk_event(g, menu, row).map(|_| None),
            _ => Ok(None),
        },
        P_WARD => match ev {
            Event::Selected { .. } | Event::Toggled { .. } => {
                // Rows are found by label: search may have filtered the page.
                let label = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()).unwrap_or_default();
                let fixed = WARD_FIXED.iter().position(|(l, _)| *l == label);
                let idx = match fixed {
                    Some(i) => i,
                    None => {
                        let w = WARD.0.borrow();
                        match w.groups.iter().position(|(gr, _)| group_name(*gr) == label) {
                            Some(gi) => WARD_FIXED.len() + gi,
                            None => return Ok(Some(None)),
                        }
                    }
                };
                ward_action(g, menu, idx)
            }
            _ => Ok(None),
        },
        P_WORN | P_NEAR_WORN | P_MODEL_OUTFITS | P_PARTSETS => match ev {
            Event::Selected { .. } => {
                let v = WARD.0.borrow().shown.get(row).copied();
                match (page, v) {
                    (P_WORN, Some(cat)) => {
                        if raw::remove_categories(g, me(g)?, &[cat], 0x1D) {
                            say(g, "Catégorie retirée");
                            refresh(g, menu, worn_page(g, false));
                        }
                        Ok(None)
                    }
                    (P_NEAR_WORN, Some(item)) => wear(g, item, 0, false).map(|_| None),
                    (P_MODEL_OUTFITS, Some(o)) => match raw::apply_outfit(g, me(g)?, o, true) {
                        Some(true) => {
                            say(g, "Tenue appliquée");
                            Ok(None)
                        }
                        _ => Err(unavailable()),
                    },
                    (P_PARTSETS, Some(_)) => {
                        let label = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()).unwrap_or_default();
                        let list = g.store().get(&format!("parts.{label}")).unwrap_or_default();
                        let mut n = 0;
                        for k in list.split(',') {
                            if let Ok(item) = u32::from_str_radix(k, 16) {
                                n += wear(g, item, 0, false).is_ok() as usize;
                            }
                        }
                        say(g, &format!("{n} pièce(s) remise(s)"));
                        Ok(None)
                    }
                    _ => Ok(None),
                }
            }
            _ => Ok(None),
        },
        _ => {
            // A wardrobe category.
            let gi = (page - P_WARD_CAT0) as usize;
            let (gr, items) = {
                let w = WARD.0.borrow();
                match w.groups.get(gi) {
                    Some((gr, items)) => (*gr, items.clone()),
                    None => return Ok(Some(None)),
                }
            };
            match ev {
                Event::Selected { row: 0, .. } => remove_group(g, &items, if is_tattoo(gr) { 1 } else { 0x1D }).map(|_| {
                    say(g, "Catégorie retirée");
                    None
                }),
                Event::Selected { row, .. } => {
                    let Some(&(key, _)) = items.get(row - 1) else { return Ok(Some(None)) };
                    if matches!(gr, Group::Kero(c) if CATS.get(c as usize).is_some_and(|c| c.0 == "Sacs")) {
                        // chiev-vi's play test (06/12): a bag fitted this way made the character disappear.
                        return Err(Error::Refused("sacs bloqués : le personnage disparaissait au test de chiev-vi"));
                    }
                    let v = var_of(&WARD.0.borrow(), key);
                    wear(g, key, v, stacks(gr)).map(|_| None)
                }
                Event::Adjust { row, delta, .. } if *row > 0 => {
                    let Some(&(key, _)) = items.get(row - 1) else { return Ok(Some(None)) };
                    let ty = WARD.0.borrow().ty;
                    let n = raw::item_info(ty, key).map_or(0, |i| i.1).max(1) as i32;
                    {
                        let mut w = WARD.0.borrow_mut();
                        let cur = var_of(&w, key) as i32;
                        let nv = (cur + delta).rem_euclid(n) as u16;
                        w.var.retain(|(k, _)| *k != key);
                        w.var.push((key, nv));
                    }
                    if let Some(p) = cat_page(g, gi) {
                        refresh(g, menu, p);
                    }
                    Ok(None)
                }
                _ => Ok(None),
            }
        }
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

/// Every frame (pending items) and every 500 ms (stay undressed, body hold).
pub fn tick(g: &Game<'_>, frame: bool) {
    let now = g.now_ms();
    if frame {
        if now.saturating_sub(PENDING_AT.load(Relaxed)) < 100 {
            return;
        }
        PENDING_AT.store(now, Relaxed);
        let pending: Vec<_> = core::mem::take(&mut WARD.0.borrow_mut().pending);
        if pending.is_empty() {
            return;
        }
        let Some(h) = crate::more::me_h(g) else { return };
        let mut keep = Vec::new();
        for (item, var, stack, until) in pending {
            match raw::equip_item(g, h, item, var, true, stack) {
                Some(2) if now < until => keep.push((item, var, stack, until)),
                Some(1) => say(g, "Pièce portée"),
                _ => {}
            }
        }
        WARD.0.borrow_mut().pending.extend(keep);
        return;
    }
    if STAY_UNDRESSED.load(Relaxed) {
        if let Some(h) = crate::more::me_h(g) {
            if raw::worn_categories(g, h).is_some_and(|c| !c.is_empty()) {
                let _ = raw::strip(g, h);
            }
        }
    }
    if BODY_HOLD.load(Relaxed) && BODY_DIRTY.load(Relaxed) {
        let _ = body_apply(g, false);
    }
}
