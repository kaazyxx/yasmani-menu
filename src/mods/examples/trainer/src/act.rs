//! Second pass, batch 4: scenario animations (1,424, by group, searchable, on you or others),
//! attachments (carry a person, attach the spooner's object to you or your vehicle, saved maps),
//! people (zombies, waves, restraints, a pet), weapon wear and the extra fun guns.
//!
//! Animations: GTA VI plays its ambient and player animations through scenarios (single clips can't
//! be played from a script in this build: Kerosene's finding); the list is Kerosene's (MIT), played
//! with TASK_START_SCENARIO_IN_PLACE_HASH / _AT_POSITION. Attachments: ATTACH_ENTITY_TO_ENTITY, its
//! 14 cells read in the handler (0x03C05B90). Restraints: CUFF_PED / UNCUFF_PED.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use yasmani::commands::Args;
use yasmani::menu::{Event, Menu, Page, Row};
use yasmani::{Error, Game, Model, Result, ScriptHandle, Vec3};

use crate::anims_data::{ANIMS, GROUPS};
use crate::extras::{call, say, UNAVAILABLE};
use crate::more::{self, on, set_on, val, Shared, O};

pub mod n {
    /// `(ped, u32 scenario, i32 ms, bool enter, u32, f32, bool)` (8 cells).
    pub const TASK_START_SCENARIO_IN_PLACE_HASH: u64 = 0xEDD6_EAB0_ADB4_ABC9;
    /// `(ped, u32, vector3, f32 heading, i32 ms, bool, bool, i32, f32, bool)` (12 cells).
    pub const TASK_START_SCENARIO_AT_POSITION: u64 = 0xCB50_C32E_B2E0_9E03;
    /// `(ped, vector3, f32 radius, i32 ms, bool, bool, bool, bool)` (10 cells).
    pub const TASK_USE_NEAREST_SCENARIO_TO_COORD: u64 = 0x9991_D4F1_CDD4_0215;
    /// `(ped, bool, bool)`.
    pub const CLEAR_PED_TASKS: u64 = 0xE950_0D32_1E10_C3ED;
    /// `(ped, f32, i32)`.
    pub const TASK_WANDER_STANDARD: u64 = 0xD8B0_95E4_4463_1F88;
    /// `(entity a, entity b, i32 bone, vector3 offset, vector3 rotation, bool x4, i32)`: handler 0x03C05B90.
    pub const ATTACH_ENTITY_TO_ENTITY: u64 = 0x54F8_6920_9464_42C7;
    /// `(entity, bool, bool)`.
    pub const DETACH_ENTITY: u64 = 0x4071_352C_9B32_1629;
    /// `(ped)`.
    pub const CUFF_PED: u64 = 0x6918_2E8B_867E_FC85;
    pub const UNCUFF_PED: u64 = 0x7078_03B0_98BF_90D3;
    /// Weapon wear of the weapon in hand: `(ped, bool)` never wears; `(ped, f32)` three wear layers
    /// (chiev-vi; handlers 0x04A8F550 / 0x04A96BA0 / 0x04A8F5B0 / 0x04A96B40 read cell 2).
    pub const WEAPON_NEVER_WEARS: u64 = 0x778A_1EDA_835E_6355;
    pub const WEAPON_WEAR_A: u64 = 0x1327_1B19_192B_EE83;
    pub const WEAPON_WEAR_B: u64 = 0x7340_6ED1_1F40_30B6;
    pub const WEAPON_WEAR_C: u64 = 0xD24B_F2C8_F2E8_7588;
    /// `(vector3 from, vector3 to, i32 damage, bool, u32 weapon, entity owner, bool, f32 speed, bool)` (12 cells).
    pub const SHOOT_SINGLE_BULLET_BETWEEN_COORDS: u64 = 0x389F_90D3_7989_AB34;
    /// `(ped) -> u32`: the weapon in hand.
    pub const GET_PED_CURRENT_HELD_WEAPON: u64 = 0xA8FE_D254_7BDA_3A0F;
    /// `(vector3, f32, any, f32, i32)`.
    pub const START_SCRIPT_FIRE: u64 = 0xFBAF_C777_947C_9E81;
}

pub const P_ANIM: u32 = 260;
const P_ANIM_ALL: u32 = 261;
pub const P_MAPS: u32 = 262;
pub const P_WGROUPS: u32 = 263;
const P_WGROUP0: u32 = 2800;
static WSHOWN: Shared<Vec<u32>> = Shared(RefCell::new(Vec::new()));
const P_ANIM_G0: u32 = 2700;

const TARGETS: [&str; 4] = ["moi", "PNJ le plus proche", "tous les PNJ proches (20 m)", "mes gardes du corps"];
static TARGET: AtomicU32 = AtomicU32::new(0);
static AT_POSITION: AtomicU32 = AtomicU32::new(0);
static LAST_ANIM: AtomicU32 = AtomicU32::new(0);
static SHOWN: Shared<Vec<u16>> = Shared(RefCell::new(Vec::new()));

fn unavailable() -> Error {
    Error::Refused(UNAVAILABLE)
}

fn me(g: &Game<'_>) -> Result<ScriptHandle> {
    more::me_h(g).ok_or(Error::NotFound)
}

/// The peds an animation is played on.
fn targets(g: &Game<'_>) -> Vec<ScriptHandle> {
    let mut out = Vec::new();
    let Ok(me_) = g.player() else { return out };
    match TARGET.load(Relaxed) {
        0 => out.extend(me_.entity().handle().ok()),
        1 => {
            if let Some(p) = g.nearby_peds(20.0).ok().and_then(|v| v.into_iter().find(|p| p.entity() != me_.entity() && p.is_alive())) {
                out.extend(p.entity().handle().ok());
            }
        }
        2 => {
            for p in g.nearby_peds(20.0).unwrap_or_default() {
                if p.entity() != me_.entity() && p.is_alive() {
                    out.extend(p.entity().handle().ok());
                }
            }
        }
        _ => out.extend(more::defenders()),
    }
    out
}

pub fn play(g: &Game<'_>, hash: u32) -> Result<usize> {
    let mut n = 0;
    for p in targets(g) {
        let mut a = Args::new();
        let ok = if AT_POSITION.load(Relaxed) == 0 {
            a.handle(p).u32(hash).i32(-1).bool(true).u32(0).f32(-1.0).bool(false);
            call(g, n::TASK_START_SCENARIO_IN_PLACE_HASH, &a, 0)
        } else {
            let e = g.entity_from_handle(p)?;
            a.handle(p).u32(hash).vec3(e.position()?).f32(e.heading()?).i32(-1).bool(false).bool(true).i32(0).f32(-1.0).bool(false);
            call(g, n::TASK_START_SCENARIO_AT_POSITION, &a, 0)
        };
        if ok.is_none() {
            return Err(unavailable());
        }
        n += 1;
    }
    LAST_ANIM.store(hash, Relaxed);
    Ok(n)
}

fn stop(g: &Game<'_>) {
    for p in targets(g) {
        let mut a = Args::new();
        a.handle(p).bool(true).bool(false);
        call(g, n::CLEAR_PED_TASKS, &a, 0);
    }
}

const ANIM_FIXED: [&str; 11] = [
    "Cible",
    "Méthode",
    "Arrêter l'animation",
    "Rejouer la dernière",
    "Animation au hasard",
    "Utiliser le scénario le plus proche (assis, adossé...)",
    "Patrouiller (marche au hasard)",
    "Boucle scénario / mains en l'air",
    "Danses et vie nocturne",
    "Rechercher toutes les animations",
    "Les animations tournent en boucle jusqu'à « Arrêter »",
];

fn anim_page() -> Page {
    let mut rows = alloc::vec![
        Row::action(ANIM_FIXED[0]).detail(format!("« {} »", TARGETS[TARGET.load(Relaxed) as usize % 4])).description("Gauche / droite : sur qui jouer."),
        Row::action(ANIM_FIXED[1]).detail(if AT_POSITION.load(Relaxed) == 0 { "« sur place »" } else { "« ancrée à la position »" }).description("Gauche / droite."),
        Row::action(ANIM_FIXED[2]),
        Row::action(ANIM_FIXED[3]),
        Row::action(ANIM_FIXED[4]),
        Row::action(ANIM_FIXED[5]),
        Row::action(ANIM_FIXED[6]),
        Row::toggle(ANIM_FIXED[7], on(O::AnimHandsLoop)).description("Alterne le dernier scénario et les mains en l'air toutes les 10 s."),
        Row::submenu(ANIM_FIXED[8]),
        Row::submenu(ANIM_FIXED[9]).detail(format!("{}", ANIMS.len())),
        Row::action(ANIM_FIXED[10]).description("Durée -1 : le jeu les répète tant qu'on ne les arrête pas."),
    ];
    for (gi, gname) in GROUPS.iter().enumerate() {
        let c = ANIMS.iter().filter(|a| a.1 as usize == gi).count();
        rows.push(Row::submenu(*gname).detail(format!("{c}")));
    }
    Page::new(P_ANIM, "Animations et scénarios", rows)
}

fn list_page(id: u32, group: Option<usize>, q: &str) -> Page {
    let q = q.to_lowercase();
    let mut shown = SHOWN.0.borrow_mut();
    shown.clear();
    let mut rows = Vec::new();
    for (i, a) in ANIMS.iter().enumerate() {
        if group.is_some_and(|gi| a.1 as usize != gi) || (!q.is_empty() && !a.2.to_lowercase().contains(&q)) {
            continue;
        }
        shown.push(i as u16);
        rows.push(Row::action(String::from(a.2)).description(GROUPS[a.1 as usize]));
    }
    let title = group.map_or("Toutes les animations", |gi| GROUPS[gi]);
    Page::new(id, title, rows).with_search()
}

fn anim_event(g: &Game<'_>, menu: &mut Menu, row: usize, delta: i32) -> Result<Option<u32>> {
    let label = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()).unwrap_or_default();
    match ANIM_FIXED.iter().position(|l| *l == label) {
        Some(0) => {
            TARGET.store(((TARGET.load(Relaxed) as i32 + delta.max(1).min(1) * if delta < 0 { -1 } else { 1 }).rem_euclid(4)) as u32, Relaxed);
        }
        Some(1) => AT_POSITION.store(1 - AT_POSITION.load(Relaxed).min(1), Relaxed),
        _ if delta != 0 => return Ok(None),
        Some(2) => stop(g),
        Some(3) => {
            let h = LAST_ANIM.load(Relaxed);
            if h == 0 {
                return Err(Error::Refused("aucune animation jouée"));
            }
            play(g, h)?;
        }
        Some(4) => {
            let a = ANIMS[more::rand(g, ANIMS.len() as u32) as usize];
            play(g, a.0)?;
            say(g, a.2);
        }
        Some(5) => {
            for p in targets(g) {
                let at = g.entity_from_handle(p)?.position()?;
                let mut a = Args::new();
                a.handle(p).vec3(at).f32(25.0).i32(-1).bool(true).bool(false).bool(false).bool(false);
                call(g, n::TASK_USE_NEAREST_SCENARIO_TO_COORD, &a, 0).ok_or_else(unavailable)?;
            }
        }
        Some(6) => {
            for p in targets(g) {
                let mut a = Args::new();
                a.handle(p).f32(10.0).i32(10);
                call(g, n::TASK_WANDER_STANDARD, &a, 0).ok_or_else(unavailable)?;
            }
        }
        Some(7) => {
            let want = !on(O::AnimHandsLoop);
            set_on(O::AnimHandsLoop, want);
        }
        Some(8) => return Ok(Some(P_ANIM_G0 + GROUPS.iter().position(|g| *g == "Danse").unwrap_or(4) as u32)),
        Some(9) => return Ok(Some(P_ANIM_ALL)),
        Some(_) => {}
        None => {
            if let Some(gi) = GROUPS.iter().position(|g| *g == label) {
                return Ok(Some(P_ANIM_G0 + gi as u32));
            }
        }
    }
    refresh(menu, anim_page());
    Ok(None)
}

// ---- Attachments and saved maps -------------------------------------------------------------------

pub fn attach(g: &Game<'_>, what: ScriptHandle, to: ScriptHandle, off: Vec3, rot: Vec3) -> Result<()> {
    let mut a = Args::new();
    a.handle(what).handle(to).i32(0).vec3(off).vec3(rot).bool(false).bool(false).bool(false).bool(false).i32(2);
    call(g, n::ATTACH_ENTITY_TO_ENTITY, &a, 0).ok_or_else(unavailable)?;
    Ok(())
}

pub fn detach(g: &Game<'_>, what: ScriptHandle) -> bool {
    let mut a = Args::new();
    a.handle(what).bool(true).bool(true);
    call(g, n::DETACH_ENTITY, &a, 0).is_some()
}

/// The person carried on the shoulder.
static CARRIED: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

pub fn toggle_carry(g: &Game<'_>) -> Result<()> {
    let held = ScriptHandle([CARRIED[0].load(Relaxed), CARRIED[1].load(Relaxed)]);
    if held != ScriptHandle([0, 0]) {
        detach(g, held);
        CARRIED[0].store(0, Relaxed);
        CARRIED[1].store(0, Relaxed);
        say(g, "Personne posée");
        return Ok(());
    }
    let me_ = g.player()?;
    let p = g.nearby_peds(4.0)?.into_iter().find(|p| p.entity() != me_.entity()).ok_or(Error::NotFound)?;
    let h = p.entity().handle()?;
    attach(g, h, me_.entity().handle()?, Vec3::new(0.25, 0.1, 0.55), Vec3::new(0.0, 90.0, 0.0))?;
    CARRIED[0].store(h.0[0], Relaxed);
    CARRIED[1].store(h.0[1], Relaxed);
    say(g, "Personne portée sur l'épaule (encore : poser)");
    Ok(())
}

/// Attach the spooner's selected object to you (`vehicle` false) or your vehicle, with the offsets.
pub fn attach_selected(g: &Game<'_>, vehicle: bool) -> Result<()> {
    let sel = crate::spooner::selected().ok_or(Error::Refused("aucun objet sélectionné dans l'éditeur"))?;
    let to = if vehicle { more::veh_h(g)? } else { me(g)? };
    let off = Vec3::new(val(O::AttachX) as f32 / 10.0, val(O::AttachY) as f32 / 10.0, val(O::AttachZ) as f32 / 10.0);
    let rot = Vec3::new(val(O::AttachPitch) as f32, val(O::AttachRoll) as f32, val(O::AttachYaw) as f32);
    attach(g, sel, to, off, rot)
}

fn maps_page(g: &Game<'_>) -> Page {
    let mut rows = alloc::vec![Row::action("Sauvegarder la scène actuelle").description("Tous les objets placés : modèle, position, rotation, gel.")];
    for k in g.store().keys() {
        if let Some(n) = k.strip_prefix("map.") {
            rows.push(Row::action(String::from(n)).description("Entrée : replacer ces objets."));
        }
    }
    Page::new(P_MAPS, "Cartes et scènes sauvegardées", rows)
}

fn save_map(g: &Game<'_>) -> Result<()> {
    let list = crate::spooner::placed();
    if list.is_empty() {
        return Err(Error::Refused("aucun objet placé"));
    }
    let mut parts = Vec::new();
    for (h, model, rot, frozen) in &list {
        let Ok(e) = g.entity_from_handle(*h) else { continue };
        let p = e.position()?;
        parts.push(format!("{:016X}:{:.2}:{:.2}:{:.2}:{:.1}:{:.1}:{:.1}:{}", model.hash(), p.x, p.y, p.z, rot.x, rot.y, rot.z, *frozen as u8));
    }
    let n = g.store().keys().iter().filter(|k| k.starts_with("map.")).count() + 1;
    g.store().set(&format!("map.Scène {n}"), parts.join(";"))?;
    say(g, &format!("Scène {n} sauvegardée ({} objets)", parts.len()));
    Ok(())
}

fn load_map(g: &Game<'_>, name: &str) -> Result<()> {
    let data = g.store().get(&format!("map.{name}")).ok_or(Error::NotFound)?;
    let mut n = 0;
    for part in data.split(';') {
        let f: Vec<&str> = part.split(':').collect();
        if f.len() < 8 {
            continue;
        }
        let Ok(m) = u64::from_str_radix(f[0], 16) else { continue };
        let num = |i: usize| f[i].parse::<f32>().unwrap_or(0.0);
        let at = Vec3::new(num(1), num(2), num(3));
        let rot = Vec3::new(num(4), num(5), num(6));
        let frozen = f[7] == "1";
        let model = Model::from_hash(m);
        if let Ok(o) = g.spawn_object(model, at, rot.z.to_radians()) {
            if let Ok(h) = o.entity().handle() {
                crate::extras::set_rotation(g, h, rot);
                if frozen {
                    crate::extras::freeze(g, h, true);
                }
                crate::spooner::track(h, model, rot, frozen);
                n += 1;
            }
        }
    }
    say(g, &format!("{n} objet(s) replacé(s)"));
    Ok(())
}

// ---- People: zombies and waves ----------------------------------------------------------------------

static HORDE: Shared<Vec<ScriptHandle>> = Shared(RefCell::new(Vec::new()));
static WAVE: AtomicU32 = AtomicU32::new(0);
static WAVE_AT: AtomicU64 = AtomicU64::new(0);

fn hostile_model(g: &Game<'_>) -> Model {
    let me_ = g.player().ok();
    g.nearby_peds(80.0)
        .ok()
        .and_then(|v| v.into_iter().find(|p| me_.as_ref().is_none_or(|m| p.entity() != m.entity())).and_then(|p| p.model().ok()))
        .or_else(|| me_.and_then(|m| m.model().ok()))
        .unwrap_or(Model::from_hash(0))
}

/// Spawns `n` attackers in a ring at `radius` m that come for the player.
pub fn spawn_horde(g: &Game<'_>, n: usize, radius: f32, zombie: bool) -> Result<usize> {
    let me_ = g.player()?;
    let at = me_.position()?;
    let model = hostile_model(g);
    let mut made = 0;
    for k in 0..n {
        let a = k as f32 / n as f32 * core::f32::consts::TAU;
        let p = at + Vec3::new(crate::plus::cos(a) * radius, crate::plus::sin(a) * radius, 0.5);
        let Ok(ped) = g.spawn_ped(model, p, 0.0) else { continue };
        let _ = ped.fight(&me_);
        if zombie {
            if let Ok(h) = ped.entity().handle() {
                more::e_f32(g, more::h::SET_PED_MOVE_RATE_OVERRIDE, h, 0.6);
            }
        }
        if let Ok(h) = ped.entity().handle() {
            HORDE.0.borrow_mut().push(h);
        }
        made += 1;
    }
    Ok(made)
}

pub fn clear_horde(g: &Game<'_>) -> usize {
    let list: Vec<ScriptHandle> = HORDE.0.borrow_mut().drain(..).collect();
    let mut n = 0;
    for h in list {
        if let Ok(e) = g.entity_from_handle(h) {
            n += e.delete().is_ok() as usize;
        }
    }
    n
}

fn alive_horde(g: &Game<'_>) -> usize {
    let mut h = HORDE.0.borrow_mut();
    h.retain(|x| g.ped_from_handle(*x).is_some_and(|p| p.is_alive()));
    h.len()
}

pub fn restart_waves() {
    WAVE.store(0, Relaxed);
}

pub fn wave_status(g: &Game<'_>) -> String {
    format!("Vague {} · {} ennemi(s) en vie", WAVE.load(Relaxed), alive_horde(g))
}

pub fn next_wave(g: &Game<'_>) -> Result<()> {
    let w = WAVE.fetch_add(1, Relaxed) + 1;
    let n = spawn_horde(g, (2 + w as usize * 2).min(16), 45.0, false)?;
    let _ = g.big_message(&format!("VAGUE {w}"), &format!("{n} ennemis"), 3.0);
    Ok(())
}

/// Infection: nearby people turn on the player, a few at a time.
fn outbreak_step(g: &Game<'_>) {
    let Ok(me_) = g.player() else { return };
    for p in g.nearby_peds(40.0).unwrap_or_default().into_iter().filter(|p| p.entity() != me_.entity() && p.is_alive()).take(3) {
        let Ok(h) = p.entity().handle() else { continue };
        if HORDE.0.borrow().contains(&h) {
            continue;
        }
        let _ = p.fight(&me_);
        more::e_f32(g, more::h::SET_PED_MOVE_RATE_OVERRIDE, h, 0.6);
        HORDE.0.borrow_mut().push(h);
    }
}

// ---- Fun guns -------------------------------------------------------------------------------------

fn shooting(g: &Game<'_>) -> bool {
    let Some(m) = more::me_h(g) else { return false };
    let mut a = Args::new();
    a.handle(m);
    call(g, crate::extras::n::IS_PED_SHOOTING, &a, 1).is_some_and(|r| r.bool())
}

fn held_weapon(g: &Game<'_>) -> u32 {
    let Some(m) = more::me_h(g) else { return 0 };
    let mut a = Args::new();
    a.handle(m);
    call(g, n::GET_PED_CURRENT_HELD_WEAPON, &a, 1).map_or(0, |r| r.u32())
}

fn bullet(g: &Game<'_>, from: Vec3, to: Vec3, damage: i32) -> bool {
    let w = held_weapon(g);
    let Some(m) = more::me_h(g) else { return false };
    if w == 0 {
        return false;
    }
    let mut a = Args::new();
    a.vec3(from).vec3(to).i32(damage).bool(true).u32(w).handle(m).bool(true).f32(-1.0).bool(false);
    call(g, n::SHOOT_SINGLE_BULLET_BETWEEN_COORDS, &a, 0).is_some()
}

static FIRE_AT: AtomicU64 = AtomicU64::new(0);
static HOLE: Shared<Option<Vec3>> = Shared(RefCell::new(None));

pub fn gun_tick(g: &Game<'_>) {
    let now = g.now_ms();
    if on(O::RapidFire) && yasmani::controls::pressed(g, yasmani::controls::ATTACK) && g.is_aiming() {
        let every = 1000 / val(O::RapidFireRate).clamp(4, 25) as u64;
        if now.saturating_sub(FIRE_AT.load(Relaxed)) >= every {
            FIRE_AT.store(now, Relaxed);
            let cam = g.gameplay_camera();
            let dir = yasmani::look_direction(cam.rotation);
            bullet(g, cam.position + dir * 1.5, cam.position + dir * 300.0, 40);
        }
    }
    if on(O::Triggerbot) && g.is_aiming() && now.saturating_sub(FIRE_AT.load(Relaxed)) > 150 {
        if let Some((hit, dir, Some(e))) = crate::extras::aim_hit(g, 150.0) {
            if e.as_ped().is_some_and(|p| p.is_alive()) {
                FIRE_AT.store(now, Relaxed);
                bullet(g, hit - dir * 3.0, hit, 60);
            }
        }
    }
    if (on(O::Tranquilizer) || on(O::SlingshotGun) || on(O::AttackerGun) || on(O::BodyguardGun) || on(O::ExplosiveMelee)) && shooting(g) {
        if let Some((hit, dir, e)) = crate::extras::aim_hit(g, 200.0) {
            if on(O::Tranquilizer) {
                if let Some(p) = e.as_ref().and_then(|e| e.as_ped()) {
                    let _ = p.set_can_ragdoll(true);
                    let _ = p.entity().apply_force(yasmani::query::Force::Impulse, dir * 4.0, Vec3::new(0.0, 0.0, 0.0), false);
                    let _ = p.clear_tasks();
                }
            }
            if on(O::SlingshotGun) {
                if let Some(e) = &e {
                    let _ = e.activate_physics();
                    let _ = e.apply_force(yasmani::query::Force::Impulse, dir * 30.0 + Vec3::new(0.0, 0.0, 40.0), Vec3::new(0.0, 0.0, 0.0), false);
                }
            }
            if (on(O::AttackerGun) || on(O::BodyguardGun)) && now.saturating_sub(FIRE_AT.load(Relaxed)) > 600 {
                FIRE_AT.store(now, Relaxed);
                let model = hostile_model(g);
                if let (Ok(p), Ok(me_)) = (g.spawn_ped(model, hit + Vec3::new(0.0, 0.0, 0.5), 0.0), g.player()) {
                    if on(O::AttackerGun) {
                        let _ = p.fight(&me_);
                    } else {
                        let _ = more::make_bodyguard(g, &p);
                    }
                }
            }
        }
    }
    if on(O::ExplosiveMelee) && yasmani::controls::just_pressed(g, yasmani::controls::ATTACK) && !g.is_aiming() {
        if let Ok(me_) = g.player() {
            if let (Ok(p), Ok(ahead)) = (me_.position(), me_.ahead(1.5)) {
                let near = g.nearby_peds(3.0).unwrap_or_default().into_iter().any(|t| t.entity() != me_.entity() && t.position().is_ok_and(|tp| (tp - ahead).length() < 2.0));
                if near {
                    let _ = g.add_explosion(ahead + (ahead - p) * 0.5, 0, 0.6, true, false, 0.5);
                }
            }
        }
    }
    if on(O::BlackHole) {
        let centre = { *HOLE.0.borrow() };
        let centre = match centre {
            Some(c) => c,
            None => {
                let c = crate::extras::aim_hit(g, 60.0).map(|h| h.0).or_else(|| g.player().ok().and_then(|m| m.ahead(20.0).ok()));
                *HOLE.0.borrow_mut() = c;
                match c {
                    Some(c) => c,
                    None => return,
                }
            }
        };
        let me_ = g.player().ok();
        for e in g.nearby_vehicles(45.0).unwrap_or_default().into_iter().map(|v| v.entity()).chain(g.nearby_peds(45.0).unwrap_or_default().into_iter().map(|p| p.entity())) {
            if me_.as_ref().is_some_and(|m| m.entity() == e) {
                continue;
            }
            if let Ok(p) = e.position() {
                let d = centre - p;
                let len = d.length().max(1.0);
                let _ = e.activate_physics();
                let _ = e.set_velocity(d * (18.0 / len) + Vec3::new(0.0, 0.0, 1.0));
            }
        }
    } else if HOLE.0.borrow().is_some() {
        *HOLE.0.borrow_mut() = None;
    }
}

pub fn orbital_strike(g: &Game<'_>) -> Result<()> {
    let (hit, _, _) = crate::extras::aim_hit(g, 500.0).ok_or(Error::NotFound)?;
    for k in 0..6 {
        let a = k as f32 * 1.05;
        let p = hit + Vec3::new(crate::plus::cos(a) * 4.0, crate::plus::sin(a) * 4.0, 0.0);
        g.add_explosion(p, 0, 2.0, true, false, 2.0)?;
    }
    g.add_explosion(hit, 39, 3.0, true, false, 3.0)?;
    Ok(())
}

pub fn fire_at_crosshair(g: &Game<'_>) -> Result<()> {
    let (hit, _, _) = crate::extras::aim_hit(g, 200.0).ok_or(Error::NotFound)?;
    let mut a = Args::new();
    a.vec3(hit).f32(20.0).u32(0).f32(1.0).i32(0);
    if call(g, n::START_SCRIPT_FIRE, &a, 1).is_none() {
        g.add_explosion(hit, 2, 1.0, true, false, 0.5)?;
    }
    Ok(())
}

pub fn prop_above_crosshair(g: &Game<'_>) -> Result<()> {
    let (hit, _, _) = crate::extras::aim_hit(g, 200.0).ok_or(Error::NotFound)?;
    let near = g.objects_near(hit, 80.0);
    let models: Vec<Model> = near.iter().filter_map(|o| o.model().ok()).filter(|m| m.hash() != 0).collect();
    if models.is_empty() {
        return Err(Error::Refused("aucun objet chargé autour"));
    }
    let m = models[more::rand(g, models.len() as u32) as usize];
    g.spawn_object(m, hit + Vec3::new(0.0, 0.0, 6.0), 0.0)?;
    Ok(())
}

/// `(entity, f32, i32, i32)`.
pub const START_ENTITY_FIRE: u64 = 0x5BB2_97DD_3B23_8BE7;

pub fn ignite(g: &Game<'_>, h: ScriptHandle) -> Result<()> {
    let mut a = Args::new();
    a.handle(h).f32(1.0).i32(0).i32(0);
    call(g, START_ENTITY_FIRE, &a, 1).ok_or_else(unavailable)?;
    Ok(())
}

pub fn wear(g: &Game<'_>, hash: u64, v: f32) -> Result<()> {
    let mut a = Args::new();
    a.handle(me(g)?).f32(v);
    call(g, hash, &a, 0).ok_or_else(unavailable)?;
    Ok(())
}

// ---- Weapons by group, loadouts, spooner helpers ----------------------------------------------------

fn weapon_groups(g: &Game<'_>) -> Vec<String> {
    let mut gs: Vec<String> = Vec::new();
    for w in g.weapons() {
        let gname = if w.group.is_empty() { String::from("Autres") } else { w.group.clone() };
        if !gs.contains(&gname) {
            gs.push(gname);
        }
    }
    gs
}

fn wgroups_page(g: &Game<'_>) -> Page {
    let rows = weapon_groups(g).into_iter().map(Row::submenu).collect();
    Page::new(P_WGROUPS, "Armes par catégorie", rows)
}

fn wgroup_page(g: &Game<'_>, gi: usize) -> Option<Page> {
    let gname = weapon_groups(g).get(gi)?.clone();
    let list: Vec<yasmani::WeaponModel> = g.weapons().into_iter().filter(|w| (if w.group.is_empty() { "Autres" } else { w.group.as_str() }) == gname).collect();
    *WSHOWN.0.borrow_mut() = list.iter().map(|w| w.weapon.hash()).collect();
    let rows = list.iter().map(|w| Row::action(w.label())).collect();
    Some(Page::new(P_WGROUP0 + gi as u32, gname, rows))
}

pub fn save_loadout(g: &Game<'_>) -> Result<()> {
    let me_ = g.player()?;
    let have: Vec<String> = g.weapons().into_iter().filter(|w| me_.has_weapon(w.weapon).unwrap_or(false)).map(|w| format!("{:08X}", w.weapon.hash())).collect();
    g.store().set("loadout.saved", have.join(","))?;
    say(g, &format!("{} arme(s) sauvegardée(s)", have.len()));
    Ok(())
}

pub fn equip_loadout(g: &Game<'_>) -> Result<()> {
    let list = g.store().get("loadout.saved").ok_or(Error::Refused("aucun jeu d'armes sauvegardé"))?;
    let me_ = g.player()?;
    let mut n = 0;
    for h in list.split(',') {
        if let Ok(x) = u32::from_str_radix(h, 16) {
            n += me_.give_weapon(yasmani::Weapon::from_hash(x), 250).is_ok() as usize;
        }
    }
    say(g, &format!("{n} arme(s) remise(s)"));
    Ok(())
}

pub fn arm_nearby_held(g: &Game<'_>) -> Result<()> {
    let w = held_weapon(g);
    if w == 0 {
        return Err(Error::Refused("tu ne tiens pas d'arme"));
    }
    let me_ = g.player()?;
    let mut n = 0;
    for p in g.nearby_peds(20.0)? {
        if p.entity() != me_.entity() {
            n += g.give_weapon(&p, yasmani::Weapon::from_hash(w), 250).is_ok() as usize;
        }
    }
    say(g, &format!("{n} personne(s) armée(s)"));
    Ok(())
}

pub fn spoon_action(g: &Game<'_>, o: O) -> Result<()> {
    let me_ = g.player()?;
    match o {
        O::SpoonAddVehicle => {
            let v = match me_.vehicle()? {
                Some(v) => v,
                None => g
                    .vehicle_from_handle(ScriptHandle([more::LAST_VEHICLE[0].load(Relaxed), more::LAST_VEHICLE[1].load(Relaxed)]))
                    .ok_or(Error::Refused("aucun véhicule"))?,
            };
            crate::spooner::track(v.entity().handle()?, v.model()?, Vec3::new(0.0, 0.0, v.heading()?.to_degrees()), false);
            say(g, "Véhicule ajouté à l'éditeur");
        }
        O::SpoonGrab => {
            let o = g.closest_object(30.0)?;
            crate::spooner::track(o.entity().handle()?, o.model()?, Vec3::new(0.0, 0.0, 0.0), false);
            say(g, "Objet pris dans l'éditeur");
        }
        O::SpoonBring => {
            let h = crate::spooner::selected().ok_or(Error::Refused("aucun objet sélectionné"))?;
            g.entity_from_handle(h)?.set_position(me_.ahead(3.0)?)?;
        }
        _ => {
            let h = crate::spooner::selected().ok_or(Error::Refused("aucun objet sélectionné"))?;
            let e = g.entity_from_handle(h)?;
            let model = e.model()?;
            let o = g.spawn_object(model, e.position()? + Vec3::new(2.0, 0.0, 0.0), e.heading()?)?;
            crate::spooner::track(o.entity().handle()?, model, Vec3::new(0.0, 0.0, 0.0), false);
            say(g, "Objet cloné");
        }
    }
    Ok(())
}

static RW_AT: AtomicU64 = AtomicU64::new(0);

// ---- Ticks and dispatch ---------------------------------------------------------------------------

static SLOW_AT: AtomicU64 = AtomicU64::new(0);
static HANDS_PHASE: AtomicU32 = AtomicU32::new(0);

pub fn tick(g: &Game<'_>, frame: bool) {
    if frame {
        gun_tick(g);
        if on(O::RandomWeaponShot) && shooting(g) && g.now_ms().saturating_sub(RW_AT.load(Relaxed)) > 400 {
            RW_AT.store(g.now_ms(), Relaxed);
            let list = g.weapons();
            if !list.is_empty() {
                let w = list[more::rand(g, list.len() as u32) as usize].weapon;
                if let Ok(me_) = g.player() {
                    let _ = me_.give_weapon(w, 250);
                }
            }
        }
        if on(O::SelectedScale) {
            if let Some(h) = crate::spooner::selected() {
                crate::raw::set_entity_scale(g, h, val(O::SelectedScale2) as f32 / 100.0);
            }
        }
        return;
    }
    let now = g.now_ms();
    if now.saturating_sub(SLOW_AT.load(Relaxed)) < 2000 {
        return;
    }
    SLOW_AT.store(now, Relaxed);
    if on(O::NeverWear) {
        if let Some(m) = more::me_h(g) {
            more::e_bool(g, n::WEAPON_NEVER_WEARS, m, true);
        }
    }
    if on(O::ZombieMode) {
        outbreak_step(g);
    }
    if on(O::WaveArena) && WAVE.load(Relaxed) > 0 && alive_horde(g) == 0 && now.saturating_sub(WAVE_AT.load(Relaxed)) > 5000 {
        WAVE_AT.store(now, Relaxed);
        let _ = next_wave(g);
    }
    if on(O::AnimHandsLoop) {
        let ph = HANDS_PHASE.fetch_add(1, Relaxed);
        if ph % 5 == 0 {
            let h = LAST_ANIM.load(Relaxed);
            if (ph / 5) % 2 == 0 && h != 0 {
                let _ = play(g, h);
            } else {
                for p in targets(g) {
                    let mut a = Args::new();
                    a.handle(p).i32(8000).handle(ScriptHandle::NONE).i32(-1).i32(0);
                    call(g, more::h::TASK_HANDS_UP, &a, 0);
                }
            }
        }
    }
}

fn refresh(menu: &mut Menu, page: Page) {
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
        P_ANIM => anim_page(),
        P_ANIM_ALL => list_page(id, None, ""),
        P_MAPS => maps_page(g),
        P_WGROUPS => wgroups_page(g),
        _ if (P_WGROUP0..P_WGROUP0 + 64).contains(&id) => wgroup_page(g, (id - P_WGROUP0) as usize)?,
        _ if (P_ANIM_G0..P_ANIM_G0 + 64).contains(&id) => { let gi = (id - P_ANIM_G0) as usize; if gi >= GROUPS.len() { return None; } list_page(id, Some(gi), "") },
        _ => return None,
    })
}

pub fn event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Option<Option<u32>>> {
    let is_list = |p: u32| p == P_ANIM_ALL || (P_ANIM_G0..P_ANIM_G0 + 64).contains(&p);
    let r: Result<Option<u32>> = match ev {
        Event::Search { page, text } if is_list(*page) => {
            let fresh = list_page(*page, (*page != P_ANIM_ALL).then(|| (*page - P_ANIM_G0) as usize), text);
            if let Some(p) = menu.page_mut() {
                p.set_rows(fresh.rows);
            }
            Ok(None)
        }
        Event::Selected { page, row } if is_list(*page) => {
            let i = SHOWN.0.borrow().get(*row).copied();
            match i {
                Some(i) => play(g, ANIMS[i as usize].0).map(|_| None),
                None => Ok(None),
            }
        }
        Event::Selected { page: P_ANIM, row } | Event::Toggled { page: P_ANIM, row, .. } => anim_event(g, menu, *row, 0),
        Event::Adjust { page: P_ANIM, row, delta } => anim_event(g, menu, *row, *delta),
        Event::Selected { page: P_WGROUPS, row } => Ok(Some(P_WGROUP0 + *row as u32)),
        Event::Selected { page, row } if (P_WGROUP0..P_WGROUP0 + 64).contains(page) => {
            let w = WSHOWN.0.borrow().get(*row).copied();
            match w {
                Some(w) => g.player().and_then(|me_| me_.give_weapon(yasmani::Weapon::from_hash(w), 250)).map(|_| None),
                None => Ok(None),
            }
        }
        Event::Selected { page: P_MAPS, row } => {
            if *row == 0 {
                save_map(g).map(|_| None)
            } else {
                let label = menu.page().and_then(|p| p.rows.get(*row)).map(|r| r.label.clone()).unwrap_or_default();
                load_map(g, &label).map(|_| None)
            }
        }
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
