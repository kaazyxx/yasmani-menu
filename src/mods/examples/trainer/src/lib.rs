//! A trainer, as an example Yasmani mod.
//!
//! **F4** opens the trainer menu: *Spawn vehicle* (every vehicle the game has, by name, with a
//! search field: type to filter, Enter to spawn) and *Player* (heal, invincible, infinite ammo,
//! infinite stamina, fast run, bullet/fire/explosion proofs, no fall damage, no ragdoll, and
//! *Character*: play as Jason, Lucia or Mandy, and back), *Vehicle* (repair, flip upright, boost,
//! invincible vehicle, engine on/off, more power) and *Weapons* (every weapon you can carry, by name) and
//! *World* (teleport to the map waypoint, time of day, freeze time, weather, slow motion, clear the
//! area). Each action shows a short message on screen. Arrows or the numpad move, Enter
//! selects, Backspace or Escape goes back.
//!
//! Extra pages (French labels, `extras.rs` and `spooner.rs`): *Armes spéciales* (explosive,
//! incendiary, teleport, delete and force bullets; telekinesis), *Éditeur d'objets* (place, move and
//! turn props on six axes), *Argent* (balances, read only), and on the Vehicle page *Nitro* and
//! *Préréglages d'usine*, on the Player page the game's own first-person view. Commands are called
//! by hash and looked up first: a missing one shows "indisponible" and nothing is called.
//!
//! | Action            | Default   | What it does                                                         |
//! |-------------------|-----------|----------------------------------------------------------------------|
//! | `spawn_vehicle`   | F5        | Spawns a vehicle 5 m ahead of the player and seats them in it.       |
//! | `give_weapons`    | F6        | Gives the configured weapons with ammo and draws the first.          |
//! | `clear_wanted`    | F7        | Clears the wanted level.                                             |
//! | `never_wanted`    | F8        | Toggles "never wanted" (no wanted level, police ignore your crimes). |
//! | `invincible`      | F9        | Toggles invincibility (the player takes no damage).                  |
//! | `spawn_companion` | F10       | Spawns a ped 3 m ahead of the player, facing them.                   |
//! | `spawn_prop`      | F11       | Puts a prop on the ground 2 m ahead of the player.                   |
//! | `inspect`         | F12       | Entity inspector: logs the nearest people, vehicles and objects.     |
//! | `look`            | Shift+F12 | "What am I looking at": what lies straight ahead, shown on screen.   |
//!
//! Settings (`[mod]` in yasmani.toml):
//! * `vehicle`: the vehicle to spawn, by the name the game shows (`"Banshee"`, `"Bravado Banshee"`;
//!   the best search match is used) or by 64-bit model hash. Default: the model of the nearest
//!   vehicle, or the first vehicle-cheat model this build knows when no vehicle is near.
//! * `companion` / `prop`: the ped and object models `spawn_companion` and `spawn_prop` use (64-bit
//!   model hashes). Default: the model of the nearest ped (or the player's own) and of the nearest
//!   prop. A model that isn't in memory is requested; the spawn happens once it is.
//! * `weapons`: comma-separated weapons, by name or by 32-bit hash (`0x63701876`); `ammo` (default
//!   250). No default: GTA VI's weapon names differ from earlier games'.
//!
//! A vehicle model that isn't in memory is requested first; the vehicle appears once it has loaded
//! (within `yasmani.model_wait_ms`).

#![no_std]

extern crate alloc;

mod act;
mod anims_data;
mod extras;
mod hud;
mod more;
mod ped_names;
mod lists;
mod looks;
mod lsc;
mod misc;
mod lsc_names;
mod places;
mod plus;
mod preset_names;
mod raw;
mod spooner;
mod theme;
mod vehicle_classes;
mod wardrobe_data;

use alloc::string::String;
use alloc::vec::Vec;

use yasmani::menu::{Event, Menu, MenuHandler, Page, Row};
use yasmani::Vec3;
use yasmani::{
    catalog, vehicle, CriminalStatus, DamageType, Entity, Error, Flow, Game, Key, Mod, Model,
    RelationshipLevel, Result, TaskId, VehicleModel, Weapon, WeaponModel,
};

/// How far ahead of the player the vehicle appears.
const SPAWN_DISTANCE_M: f32 = 5.0;
/// How far around the player `inspect` looks, and how many of each kind it lists.
const INSPECT_RADIUS_M: f32 = 50.0;
const INSPECT_EACH: usize = 5;
/// Where companions and props appear, ahead of the player.
const COMPANION_DISTANCE_M: f32 = 3.0;
const PROP_DISTANCE_M: f32 = 2.0;
/// How far to look for a vehicle to copy when no model is configured.
const COPY_RADIUS_M: f32 = 80.0;

yasmani::register!(register);

fn register(m: &mut Mod) {
    let configured: Option<Choice> = m.setting("vehicle").map(|v| {
        let v = v.trim();
        let hash = match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
            Some(hex) => u64::from_str_radix(&hex.replace('_', ""), 16).ok(),
            None => v.parse::<u64>().ok(),
        };
        match hash {
            Some(h) => Choice::Hash(Model::from_hash(h)),
            None => Choice::Name(v.into()),
        }
    });
    let weapons: Vec<Weapon> = match m.setting("weapons") {
        Some(list) => list
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|w| match w.strip_prefix("0x").map(|h| u32::from_str_radix(&h.replace('_', ""), 16)) {
                Some(Ok(hash)) => Weapon::from_hash(hash),
                _ => Weapon::from_name(w),
            })
            .collect(),
        None => Vec::new(),
    };
    let ammo = m.setting_u64("ammo").map_or(250, |a| a.min(9999) as u32);

    m.action("spawn_vehicle", Key::F5, move |g| {
        let me = g.player()?;
        if me.vehicle()?.is_some() {
            return Err(Error::Refused("already in a vehicle"));
        }
        let model = match &configured {
            Some(Choice::Hash(m)) => *m,
            Some(Choice::Name(name)) => match g.find_vehicle_models(name).first() {
                Some(v) => v.model,
                None => return Err(Error::NotFound),
            },
            None => nearest_vehicle_model(g)?,
        };
        spawn(g, model)
    });

    m.menu(Key::F4, TrainerMenu::default());
    // Remembers how Jason, Lucia and Mandy look whenever one is around (or is the player), so a
    // switch to them can dress the new ped: a story character spawned on its own wears nothing.
    // Unloading (the menu's "Unload Yasmani"): put back what the trainer changed; Yasmani itself stops
    // the timers (noclip, No NPCs) and closes the menu.
    m.on_unload(|g| {
        more::on_unload(g);
        extras::on_unload(g);
        let _ = g.set_traffic_density(None);
        let _ = g.set_parked_vehicle_density(None);
        if g.player_model_changed() {
            let _ = g.restore_player_model();
        }
        if NOCLIP_ON.load(Relaxed) {
            let _ = set_noclip(g, false);
        }
        Ok(())
    });
    m.on_start(|g| {
        more::start(g);
        let _ = learn_outfits(g);
        g.every(5000, |g| {
            let _ = learn_outfits(g);
            Ok(Flow::Continue)
        });
        Ok(())
    });

    let companion = m.setting("companion").and_then(parse_hash);
    m.action("spawn_companion", Key::F10, move |g| {
        let me = g.player()?;
        let at = me.ahead(COMPANION_DISTANCE_M)?;
        let model = match companion {
            Some(m) => m,
            None => match g.peds_near(at, COPY_RADIUS_M).first() {
                Some(p) => p.model()?,
                None => me.model()?,
            },
        };
        // Facing the player.
        g.spawn_ped(model, at, me.heading()? + core::f32::consts::PI)?;
        g.notify("Companion spawned")
    });

    let prop = m.setting("prop").and_then(parse_hash);
    m.action("spawn_prop", Key::F11, move |g| {
        let me = g.player()?;
        let at = me.ahead(PROP_DISTANCE_M)?;
        let model = match prop {
            Some(m) => m,
            None => {
                let near = g.objects_near(at, COPY_RADIUS_M);
                near.iter().find_map(|o| o.model().ok().filter(|m| m.hash() != 0)).ok_or(Error::NotFound)?
            }
        };
        g.spawn_object_on_ground(model, at, me.heading()?)?;
        g.notify("Prop placed")
    });

    m.action("give_weapons", Key::F6, move |g| {
        if weapons.is_empty() {
            return Err(Error::InvalidArgument("no weapons configured: set `weapons` in yasmani.toml"));
        }
        let me = g.player()?;
        // The last weapon given is the one drawn, so give the first one last.
        for w in weapons.iter().rev() {
            me.give_weapon(*w, ammo)?;
        }
        Ok(())
    });

    m.action("panic", Key::F3, |g| more::act(g, more::O::Panic));
    m.action("skip_step", Key::F2, |g| more::act(g, more::O::SkipStep));
    m.action("clear_wanted", Key::F7, |g| g.player()?.clear_wanted_level());

    m.action("invincible", Key::F9, |g| {
        let me = g.player()?;
        let on = !me.is_invincible()?;
        me.set_invincible(on)?;
        yasmani::log!("invincible: {}", if on { "on" } else { "off" });
        Ok(())
    });

    let mut never_wanted = false;
    m.action("never_wanted", Key::F8, move |g| {
        g.player()?.never_wanted(!never_wanted)?;
        never_wanted = !never_wanted;
        yasmani::log!("never wanted: {}", if never_wanted { "on" } else { "off" });
        Ok(())
    });

    m.action("inspect", Key::F12, inspect);
    m.action("look", yasmani::Chord::new(Key::F12).shift(), look);
}

/// "What am I looking at": what lies straight ahead of the player, up to 60 m, shown on screen.
pub(crate) fn look(g: &Game<'_>) -> Result<()> {
    let me = g.player()?;
    let eye = me.position()? + yasmani::Vec3::new(0.0, 0.0, 0.6);
    let ahead = me.ahead(60.0)? + yasmani::Vec3::new(0.0, 0.0, 0.6);
    let text = match g.raycast(eye, ahead, yasmani::query::Hits::EVERYTHING, Some(&me.entity()))? {
        None => alloc::string::String::from("Nothing ahead"),
        Some(hit) => {
            let d = hit.position.distance(eye);
            match hit.entity {
                Some(e) => alloc::format!("{:?} {} at {d:.1} m", e.kind(), e.model()?),
                None => alloc::format!("The world (ground or a building) at {d:.1} m"),
            }
        }
    };
    yasmani::log!("look: {text}");
    g.notify(&text)
}

/// Logs what is around the player: pool use, and the nearest people, vehicles and objects with
/// their model, distance, speed and health. Shows the nearest vehicle on screen.
pub(crate) fn inspect(g: &Game<'_>) -> Result<()> {
    for s in g.pool_stats() {
        yasmani::log!("inspect: {:?} pool {}/{}", s.kind, s.count, s.capacity);
    }
    let here = g.player()?.position()?;
    let line = |e: &Entity<'_>| -> Result<alloc::string::String> {
        let (hp, max) = e.health().unwrap_or((0.0, 0.0));
        Ok(alloc::format!(
            "{:?} {} at {:.1} m, {:.1} m/s, health {hp:.0}/{max:.0}",
            e.kind(),
            e.model()?,
            e.position()?.distance(here),
            e.speed().unwrap_or(0.0),
        ))
    };
    for p in g.nearby_peds(INSPECT_RADIUS_M)?.iter().take(INSPECT_EACH) {
        yasmani::log!("inspect: {}", line(p)?);
    }
    for v in g.nearby_vehicles(INSPECT_RADIUS_M)?.iter().take(INSPECT_EACH) {
        yasmani::log!("inspect: {}", line(v)?);
    }
    for o in g.nearby_objects(INSPECT_RADIUS_M)?.iter().take(INSPECT_EACH) {
        yasmani::log!("inspect: {}{}", line(o)?, if o.is_pickup()? { " (pickup)" } else { "" });
    }
    match g.closest_vehicle(INSPECT_RADIUS_M) {
        Ok(v) => g.notify(&line(&v)?),
        Err(Error::NotFound) => g.notify("No vehicle nearby"),
        Err(e) => Err(e),
    }
}

/// Spawns `model` ahead of the player and seats them in it. A model that isn't in memory yet makes
/// `spawn_vehicle` request it and return `ModelStreaming`, which makes Yasmani run the action (or
/// timer step) again until the model is in.
pub(crate) fn spawn(g: &Game<'_>, model: Model) -> Result<()> {
    use more::{on, O};
    let me = g.player()?;
    let inside = on(O::SpawnInside);
    if inside && me.vehicle()?.is_some() {
        return Err(Error::Refused("already in a vehicle"));
    }
    if on(O::DeletePrevious) {
        let h = yasmani::ScriptHandle([more::LAST_VEHICLE[0].load(Relaxed), more::LAST_VEHICLE[1].load(Relaxed)]);
        if let Some(old) = g.vehicle_from_handle(h) {
            if me.vehicle()?.map(|v| v.entity()) != Some(old.entity()) {
                let _ = old.entity().delete();
            }
        }
    }
    let car = g.spawn_vehicle(model, me.ahead(SPAWN_DISTANCE_M)?, me.heading()?)?;
    more::LAST_MODEL.store(model.hash(), Relaxed);
    if let Ok(h) = car.entity().handle() {
        more::LAST_VEHICLE[0].store(h.0[0], Relaxed);
        more::LAST_VEHICLE[1].store(h.0[1], Relaxed);
    }
    if on(O::SpawnInvincible) {
        let _ = car.set_invincible(true);
    }
    if inside && me.enter(&car).is_err() {
        // A vehicle made this very frame can refuse its driver: try again shortly, then let the
        // character walk in.
        let handle = car.entity().handle()?;
        g.after(700, move |g| {
            let Some(car) = g.vehicle_from_handle(handle) else { return Ok(()) };
            let me = g.player()?;
            if me.vehicle()?.is_none() && me.enter(&car).is_err() {
                me.enter_vehicle(&car, yasmani::Seat::Driver, yasmani::Gait::Run, Some(15_000))?;
            }
            Ok(())
        });
    }
    Ok(())
}

// Menu pages, and the rows of the fixed pages.
pub(crate) const MAIN: u32 = 0;
pub(crate) const SPAWN: u32 = 1;
pub(crate) const PLAYER: u32 = 2;
pub(crate) const VEHICLE: u32 = 3;
pub(crate) const WEAPONS: u32 = 4;
pub(crate) const WORLD: u32 = 5;
pub(crate) const WEATHER: u32 = 6;
use core::sync::atomic::Ordering::Relaxed;
/// Whether noclip is on (run every frame by `more::tick`).
pub(crate) static NOCLIP_ON: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// Invincible / can-ragdoll as they were before noclip (bit 0 valid, bit 1 invincible, bit 2 ragdoll).
static NOCLIP_RESTORE: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);
static NOCLIP_LAST: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
const WORLD_CLEAR: usize = 0;
const WORLD_SKIP_MISSION: usize = 1;
const WORLD_SKIP_CHECKPOINT: usize = 2;
const WORLD_SKIP_CUTSCENE: usize = 3;
const WORLD_NO_NPCS: usize = 4;
/// The radius "Clear area" clears, in metres.
const CLEAR_RADIUS: f32 = 60.0;
/// "No NPCs" clears this far: everything the game has loaded around the player.
const NO_NPCS_RADIUS: f32 = 500.0;
/// Rounds given with a weapon from the menu.
const MENU_AMMO: u32 = 250;
/// The main page: Menyoo's sections, each a page id (`None`: unload).
const MAIN_ROWS: [(&str, &str, Option<u32>); 18] = [
    ("Favoris", "Les options épinglées (Tab ou Y sur une ligne pour l'épingler).", Some(more::P_FAV)),
    ("Nouveautés", "Mon gang, bouton panique, rouler sur l'eau, compteur de vitesse.", Some(more::P_NEW)),
    ("Recherche globale du menu", "Tape pour trouver une option dans tout le menu.", Some(more::P_SEARCH)),
    ("Options du joueur", "Santé, invincibilité, recherche, immunités, super-pouvoirs, no-clip, 1re personne.", Some(PLAYER)),
    ("Apparence, garde-robe et corps", "Personnages, jouer n'importe quel PNJ ou animal, tenues, vêtements.", Some(more::P_LOOK)),
    ("Options de véhicules", "Réparer, invincible, nitro, préréglages, portières, phares, cascades, pilote auto.", Some(VEHICLE)),
    ("Générateur de véhicules", "Tous les véhicules du jeu, et les réglages de création.", Some(more::P_SPAWNER)),
    ("Options d'armes", "Donner des armes, armes spéciales, kits, munitions.", Some(more::P_WEAPONS)),
    ("Téléportation et repères", "Repère, coordonnées, lieux sauvegardés, chute libre.", Some(more::P_TELEPORT)),
    ("Options météo", "Types de météo, pluie, neige, éclairs, cycle.", Some(more::P_WEATHER)),
    ("Options d'heure", "Heure, pause, vitesse du jour et du jeu, ralenti.", Some(more::P_TIME)),
    ("Monde et population", "Missions, cinématiques, trafic, PNJ, explosions.", Some(WORLD)),
    ("PNJ, escouade et IA", "Gardes du corps, attaquants, ordres, générateur de PNJ.", Some(more::P_PEDS)),
    ("Éditeur d'objets", "Place des objets, déplace-les et tourne-les sur 6 axes, supprime-les.", Some(spooner::SPOONER)),
    ("Argent et banque", "Soldes du portefeuille, de la banque et de la planque ; ajouter de l'argent.", Some(extras::MONEY)),
    ("Options diverses", "Caméra, filtres d'écran, HUD, radio, inspecteur.", Some(more::P_MISC)),
    ("Paramètres", "Sons du menu, raccourcis, favoris.", Some(more::P_SETTINGS)),
    ("Décharger Yasmani", "Désactive tout et arrête le trainer. Relance Yasmani.exe pour charger une nouvelle version.", None),
];
const VEHICLE_REPAIR: usize = 0;
const VEHICLE_FLIP: usize = 1;
const VEHICLE_BOOST: usize = 2;
const VEHICLE_INVINCIBLE: usize = 3;
const VEHICLE_ENGINE: usize = 4;
const VEHICLE_POWER: usize = 5;
/// The power change "More power" applies, in percent.
const POWER_PERCENT: f32 = 50.0;
const PLAYER_HEAL: usize = 0;
const PLAYER_INVINCIBLE: usize = 1;
const PLAYER_AMMO: usize = 2;
const PLAYER_STAMINA: usize = 3;
const PLAYER_RUN: usize = 4;
const PLAYER_BULLET: usize = 5;
const PLAYER_FIRE: usize = 6;
const PLAYER_EXPLOSION: usize = 7;
const PLAYER_FALL: usize = 8;
const PLAYER_RAGDOLL: usize = 9;
const PLAYER_CHARACTER: usize = 10;
const PLAYER_RELATIONSHIP: usize = 11;
const PLAYER_CRIMINAL: usize = 12;
const PLAYER_NOCLIP: usize = 13;
/// Pages the global search looks through, and which can hold favourites.
const SEARCHABLE: [u32; 32] = [
    MAIN, more::P_NEW, PLAYER, more::P_WANTED, more::P_PROOFS, more::P_SUPER, more::P_ACTIONS, more::P_LOOK, VEHICLE, more::P_DOORS,
    more::P_LIGHTS, more::P_STUNTS, more::P_AUTOPILOT, more::P_SPAWNER, more::P_WEAPONS, extras::GUNS, more::P_TELEPORT,
    more::P_WEATHER, more::P_TIME, WORLD, more::P_NEARBY, more::P_PEDS, spooner::SPOONER, extras::MONEY, more::P_MISC,
    more::P_CAMERA, more::P_FILTERS, more::P_HUD, more::P_RADIO, more::P_SETTINGS, more::P_KEYS, CHARACTER,
];
/// Noclip speeds, m/s: normal and while sprint is held.
const NOCLIP_SPEED: f32 = 10.0;
const NOCLIP_FAST: f32 = 40.0;
pub(crate) const CHARACTER: u32 = 7;
const RELATIONSHIP: u32 = 8;
const CRIMINAL: u32 = 9;
const CLOTHES: u32 = 10;
const CLOTHES_PART: u32 = 11;
/// Unnamed worn parts known to be clothing (most people's clothes have no item name).
const KNOWN_CLOTHING: [(u32, &str); 2] = [(0x016A_3A89, "Shorts"), (0xD4E2_C10D, "Shirt")];
/// Characters for the Character page: the name shown and the ped model.
const CHARACTERS: [(&str, Model); 3] = [
    ("Jason", Model::from_hash(0xFBF1_DAE4_1545_B75D)),
    ("Lucia", Model::from_hash(0x6B13_B6B4_3F95_9856)),
    ("Mandy", Model::from_hash(0x9546_0BFD_B390_7738)),
];
/// The sprint multiplier of "Fast run".
const FAST_RUN: f32 = 1.5;

/// The trainer menu: a vehicle picker and the player's abilities.
#[derive(Default)]
struct TrainerMenu {
    /// Every vehicle model, read when the picker first opens.
    vehicles: Vec<VehicleModel>,
    /// The models on the picker page, in row order.
    listed: Vec<Model>,
    /// The weapons on the weapons page, in row order.
    weapons: Vec<Weapon>,
    /// The weather types on the weather page after "Natural", in row order.
    weathers: Vec<u32>,
    /// Whether "Skip checkpoint on fail" is enabled.
    skip_checkpoint: bool,
    /// Periodic re-apply task while `skip_checkpoint` is enabled (mission scripts reload on retry).
    skip_task: Option<TaskId>,
    /// Fixed Jason & Lucia relationship level, if pinned.
    fixed_relationship: Option<RelationshipLevel>,
    /// Periodic re-apply task while `fixed_relationship` is set.
    relationship_task: Option<TaskId>,
    /// Fixed criminal profile (temperament) level, if pinned.
    fixed_criminal: Option<CriminalStatus>,
    /// Periodic re-apply task while `fixed_criminal` is set.
    criminal_task: Option<TaskId>,
    /// The rows of the search results: the page and label each came from.
    found: Vec<(u32, String)>,
    /// The rows of the favourites page: the page and label each came from.
    favs: Vec<(u32, String)>,
    /// What the player wore before clothes were first taken off ("Put clothes back").
    clothes_before: Option<yasmani::appearance::Outfit>,
    /// The clothing items on the Clothes page, in row order.
    clothes_listed: Vec<u32>,
    /// How many of `clothes_listed` are clothing (the rest are unnamed parts).
    clothes_named: usize,
    /// The unnamed part whose page is open.
    part_selected: Option<u32>,
    /// Whether "No NPCs" is on.
    no_npcs: bool,
    /// Periodic clearing of the people around the player while `no_npcs` is on.
    no_npcs_task: Option<TaskId>,
    /// Special bullets, telekinesis, nitro, presets, first person, money, object editor.
    extras: extras::Extras,
}

fn outfit_key(model: Model) -> String {
    alloc::format!("outfit.{:016x}", model.hash())
}

pub(crate) fn item_list(items: &[yasmani::appearance::Item]) -> String {
    items.iter().map(|i| alloc::format!("{:08x}:{}", i.hash, i.variant)).collect::<Vec<_>>().join(",")
}

/// Saves what `ped` wears as `model`'s outfit, when it wears something and that is new.
fn remember_outfit(g: &Game<'_>, name: &str, model: Model, ped: &yasmani::Ped<'_>) -> Result<()> {
    let o = yasmani::appearance::Outfit::of(g, ped)?;
    let items = o.items(g);
    o.release(g);
    if items.is_empty() {
        return Ok(());
    }
    let list = item_list(&items);
    let key = outfit_key(model);
    if g.store().get(&key).as_deref() != Some(list.as_str()) {
        g.store().set(&key, &list)?;
        yasmani::log!("outfit: remembered {name} ({} items)", items.len());
    }
    Ok(())
}

/// Looks at the player (unless playing as someone else) and the peds around for the story
/// characters, and remembers their outfits.
fn learn_outfits(g: &Game<'_>) -> Result<()> {
    if !g.player_model_changed() {
        let me = g.player()?;
        if let Ok(model) = me.model() {
            if let Some(&(name, _)) = CHARACTERS.iter().find(|(_, m)| *m == model) {
                let _ = remember_outfit(g, name, model, &me);
            }
        }
    }
    for ped in g.nearby_peds(150.0)? {
        let Ok(model) = ped.model() else { continue };
        if let Some(&(name, _)) = CHARACTERS.iter().find(|(_, m)| *m == model) {
            let _ = remember_outfit(g, name, model, &ped);
        }
    }
    Ok(())
}

/// An outfit list as saved (`hash:variant,...`), as a new outfit.
fn outfit_from_list(g: &Game<'_>, list: &str) -> Option<yasmani::appearance::Outfit> {
    if list.is_empty() {
        return None;
    }
    let o = yasmani::appearance::Outfit::new(g).ok()?;
    for part in list.split(',') {
        let (h, v) = part.split_once(':')?;
        let item = yasmani::appearance::Item { hash: u32::from_str_radix(h, 16).ok()?, variant: v.parse().ok()? };
        if o.add(g, item).is_err() {
            o.release(g);
            return None;
        }
    }
    Some(o)
}

/// Dresses a character the player just switched to, when it wears nothing of its own, in the
/// outfit remembered for it.
fn dress_switched(g: &Game<'_>, name: &'static str, model: Model) -> Result<()> {
    let list = g.store().get(&outfit_key(model));
    if list.is_none() {
        say(g, &alloc::format!("{name} has no outfit yet: get near {name} once and the trainer remembers it"));
        return Ok(());
    }
    dress(g, name, list, false)
}

/// The Character page: the story characters, yourself, clothes, and the people saved with
/// "Save the person nearest me".
fn character_page(g: &Game<'_>) -> Page {
    let mut rows: Vec<Row> = CHARACTERS.iter().map(|&(name, _)| Row::action(name)).collect();
    rows.push(Row::action("Yourself").description("Back to your own character."));
    rows.push(Row::action("Take off all clothes").description("Takes off every piece of clothing; head, hair and body stay."));
    rows.push(Row::action("Put clothes back").description("Wear again what you had on before taking clothes off."));
    rows.push(Row::submenu("Clothes").description("Every piece you wear, by name: select one to take it off."));
    rows.push(Row::action("Save the person nearest me").description("Copies the closest person (within 15 m): model and full look."));
    let count = g.store().get("people").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    for n in 1..=count {
        rows.push(Row::action(alloc::format!("Person {n}")).description("Become this saved person, looking exactly as saved."));
    }
    Page::new(CHARACTER, "Character", rows)
}

/// Saves the closest person: model and everything they wear. Returns the new entry's name and how
/// many items it holds.
fn save_nearest_person(g: &Game<'_>) -> Result<(String, usize)> {
    let peds = g.nearby_peds(15.0)?;
    let Some(ped) = peds.first() else {
        say(g, "Nobody within 15 m");
        return Err(Error::NotFound);
    };
    let model = ped.model()?;
    let o = yasmani::appearance::Outfit::of(g, ped)?;
    let items = o.items(g);
    o.release(g);
    let n = g.store().get("people").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) + 1;
    g.store().set(&alloc::format!("person.{n}"), alloc::format!("{:016x}|{}", model.hash(), item_list(&items)))?;
    g.store().set("people", n)?;
    yasmani::log!("person {n}: saved model {:016x} with {} items", model.hash(), items.len());
    Ok((alloc::format!("Person {n}"), items.len()))
}

/// Saved person `n`: model and outfit list.
fn saved_person(g: &Game<'_>, n: usize) -> Option<(Model, String)> {
    let v = g.store().get(&alloc::format!("person.{n}"))?;
    let (m, list) = v.split_once('|')?;
    Some((Model::from_hash(u64::from_str_radix(m, 16).ok()?), list.into()))
}

/// Dresses the player in `list` (an outfit as saved): when they wear nothing of their own, or
/// always with `force` (a saved person's exact look).
pub(crate) fn dress(g: &Game<'_>, name: &str, list: Option<String>, force: bool) -> Result<()> {
    let name: String = name.into();
    let me = g.player()?;
    let own = match yasmani::appearance::Outfit::of(g, &*me) {
        Ok(o) => {
            let items = o.items(g);
            o.release(g);
            items.len()
        }
        Err(_) => 0,
    };
    yasmani::log!("character {name}: wears {own} item(s) of its own");
    if own > 0 && !force {
        return Ok(());
    }
    let Some(outfit) = list.as_deref().and_then(|l| outfit_from_list(g, l)) else {
        return Ok(());
    };
    let who = name.clone();
    let r = outfit.apply(g, &*me, move |g, r| {
        let name = who;
        match &r {
            Ok(()) => yasmani::log!("character {name}: dressed in {name}'s outfit"),
            Err(e) => yasmani::log!("character {name}: dressing failed: {e}"),
        }
        outfit.release(g);
        Ok(())
    });
    if let Err(e) = r {
        yasmani::log!("character {name}: dressing failed: {e}");
        outfit.release(g);
    }
    Ok(())
}

/// One noclip move: the player flies where the gameplay camera looks, by the left stick, through
/// anything, with gravity cancelled.
/// Noclip on or off (menu row and hotkey).
pub(crate) fn set_noclip(g: &Game<'_>, on: bool) -> Result<()> {
    let me = g.player()?;
    if on {
        if NOCLIP_RESTORE.load(Relaxed) & 1 == 0 {
            let bits = 1 | (me.is_invincible()? as u8) << 1 | (me.can_ragdoll()? as u8) << 2;
            NOCLIP_RESTORE.store(bits, Relaxed);
        }
        me.set_invincible(true)?;
        me.set_can_ragdoll(false)?;
        NOCLIP_LAST.store(g.now_ms(), Relaxed);
        NOCLIP_ON.store(true, Relaxed);
    } else {
        NOCLIP_ON.store(false, Relaxed);
        let bits = NOCLIP_RESTORE.swap(0, Relaxed);
        if bits & 1 != 0 {
            me.set_invincible(bits & 2 != 0)?;
            me.set_can_ragdoll(bits & 4 != 0)?;
        }
        let _ = me.set_velocity(Vec3::new(0.0, 0.0, 0.0));
    }
    say(g, &alloc::format!("No-clip : {}", if on { "activé" } else { "désactivé" }));
    Ok(())
}

/// One noclip frame.
pub(crate) fn noclip_tick(g: &Game<'_>) {
    let mut last = NOCLIP_LAST.load(Relaxed);
    let _ = noclip_step(g, &mut last);
    NOCLIP_LAST.store(last, Relaxed);
}

fn noclip_step(g: &Game<'_>, last: &mut u64) -> Result<()> {
    use yasmani::controls;
    let now = g.now_ms();
    let dt = (now.saturating_sub(*last) as f32 / 1000.0).min(0.25);
    *last = now;
    let me = g.player()?;
    let fwd = yasmani::look_direction(g.gameplay_camera().rotation);
    let flat = Vec3::new(fwd.x, fwd.y, 0.0).length().max(1e-3);
    let right = Vec3::new(fwd.y / flat, -fwd.x / flat, 0.0);
    let ahead = -controls::value(g, controls::MOVE_UD);
    let side = controls::value(g, controls::MOVE_LR);
    let mut dir = fwd * ahead + right * side;
    if controls::pressed(g, controls::JUMP) {
        dir = dir + Vec3::new(0.0, 0.0, 1.0);
    }
    if controls::pressed(g, controls::DUCK) {
        dir = dir + Vec3::new(0.0, 0.0, -1.0);
    }
    let speed = if controls::pressed(g, controls::SPRINT) { NOCLIP_FAST } else { NOCLIP_SPEED };
    let pos = me.position()?;
    me.set_position(pos + dir * (speed * dt))?;
    let _ = me.set_velocity(Vec3::new(0.0, 0.0, 0.0));
    let _ = me.set_heading(yasmani::heading_of(fwd));
    Ok(())
}

/// Unnamed parts the player marked as clothing ("Remember as clothing").
fn learned_clothing(g: &Game<'_>) -> Vec<u32> {
    g.store()
        .get("clothing")
        .map(|v| v.split(',').filter_map(|h| u32::from_str_radix(h.trim(), 16).ok()).collect())
        .unwrap_or_default()
}

/// The item kind of hairstyles (and the like): an item definition with a name, but not clothing.
const ITEM_KIND_HAIR: u32 = 0xB9B4_0A57;

/// The clothing the ped wears: the worn items the game defines as items (with a name), except
/// hair. Head and body are worn items too but aren't item definitions, so they're left out.
pub(crate) fn worn_clothes(g: &Game<'_>, ped: &yasmani::Ped<'_>) -> Result<Vec<(u32, String)>> {
    let o = yasmani::appearance::Outfit::of(g, ped)?;
    let items = o.items(g);
    o.release(g);
    let learned = learned_clothing(g);
    Ok(items
        .into_iter()
        .filter_map(|i| {
            if let Some(&(_, name)) = KNOWN_CLOTHING.iter().find(|(h, _)| *h == i.hash) {
                return Some((i.hash, name.into()));
            }
            if learned.contains(&i.hash) {
                return Some((i.hash, alloc::format!("Clothing {:08x}", i.hash)));
            }
            let info = g.item_info(yasmani::Item::from_hash(i.hash))?;
            if info.is_weapon || info.kind == ITEM_KIND_HAIR {
                return None;
            }
            Some((i.hash, info.name.unwrap_or_else(|| alloc::format!("Item {:08x}", i.hash))))
        })
        .collect())
}

/// Logs `msg` and shows it on screen.
fn say(g: &Game<'_>, msg: &str) {
    yasmani::log!("{msg}");
    let _ = g.notify(msg);
}

impl TrainerMenu {
    /// Fills the picker with the vehicles matching `query`.
    fn list(&mut self, query: &str) -> Vec<Row> {
        let found = catalog::search(&self.vehicles, query);
        self.listed = found.iter().map(|v| v.model).collect();
        found
            .into_iter()
            .map(|v| {
                let name = if v.name.is_empty() { v.label() } else { v.name.clone() };
                Row::action(name).detail(v.make.clone())
            })
            .collect()
    }

    /// The player page, showing what is on now.
    fn player_page(&self, g: &Game<'_>) -> Result<Page> {
        let me = g.player()?;
        let rel_desc = match self.fixed_relationship {
            Some(lvl) => alloc::format!("Fixed at {}.", lvl.label()),
            None => alloc::string::String::from("Fix Jason & Lucia's relationship level (1-4)."),
        };
        let crim_desc = match self.fixed_criminal {
            Some(st) => alloc::format!("Fixed at {}.", st.label()),
            None => alloc::string::String::from("Fix Jason & Lucia's criminal profile (1-4)."),
        };
        Ok(Page::new(
            PLAYER,
            "Options du joueur",
            alloc::vec![
                Row::action("Soigner").description("Santé pleine ; te relève si tu es à terre."),
                Row::toggle("Invincibilité", me.is_invincible()?).description("Tu ne subis aucun dégât."),
                Row::toggle("Munitions infinies", me.has_infinite_ammo()).description("Plus de rechargement, les munitions ne s'épuisent jamais."),
                Row::toggle("Endurance infinie", me.has_infinite_stamina()?).description("Sprinte et nage sans te fatiguer."),
                Row::toggle("Course rapide", me.run_speed() > 1.0).description("Sprint 1,5 fois plus rapide."),
                Row::toggle("Pare-balles", me.is_proof(DamageType::BULLET)?).description("Les armes à feu ne te blessent pas."),
                Row::toggle("Ignifugé", me.is_proof(DamageType::FIRE)?).description("Le feu ne te blesse pas."),
                Row::toggle("Anti-explosion", me.is_proof(DamageType::EXPLOSION)?).description("Les explosions ne te blessent pas."),
                Row::toggle("Sans dégâts de chute", me.is_proof(DamageType::FALL)?).description("Les chutes ne te blessent pas."),
                Row::toggle("Sans ragdoll (anti-chute)", !me.can_ragdoll()?).description("Tu restes debout quand on te frappe."),
                Row::submenu("Personnage").description(if g.player_model_changed() { "Tu joues quelqu'un d'autre." } else { "Jouer un autre personnage." }),
                Row::submenu("Statut de relation").description(rel_desc),
                Row::submenu("Profil criminel").description(crim_desc),
                Row::toggle("No-clip", NOCLIP_ON.load(Relaxed))
                    .description("Vole à travers les murs vers où regarde la caméra. Sprint : plus vite. Saut : monter. Accroupi : descendre."),
            ]
            .into_iter()
            .chain(more::extra_rows(g, PLAYER))
            .collect(),
        ))
    }

    fn relationship_rows(&self) -> Vec<Row> {
        let mut rows = alloc::vec![
            Row::action("Natural")
                .detail(if self.fixed_relationship.is_none() { "active" } else { "" })
                .description("Relationship changes naturally."),
        ];
        for level in RelationshipLevel::ALL {
            rows.push(
                Row::action(level.label())
                    .detail(if self.fixed_relationship == Some(level) { "fixed" } else { "" }),
            );
        }
        rows
    }

    fn criminal_rows(&self) -> Vec<Row> {
        let mut rows = alloc::vec![
            Row::action("Natural")
                .detail(if self.fixed_criminal.is_none() { "active" } else { "" })
                .description("Criminal profile changes naturally."),
        ];
        for status in CriminalStatus::ALL {
            rows.push(
                Row::action(status.label())
                    .detail(if self.fixed_criminal == Some(status) { "fixed" } else { "" }),
            );
        }
        rows
    }
}

/// Runs `f` on the vehicle the player is in.
fn with_vehicle<T>(g: &Game<'_>, f: impl FnOnce(&yasmani::Vehicle<'_>) -> Result<T>) -> Result<T> {
    let me = g.player()?;
    let v = me.vehicle()?.ok_or(Error::Refused("you're not in a vehicle"))?;
    f(&v)
}

impl TrainerMenu {
    /// The vehicle page, showing what is on now.
    fn vehicle_page(&self, g: &Game<'_>) -> Page {
        let invincible = with_vehicle(g, |v| v.is_invincible()).unwrap_or(false);
        let engine = with_vehicle(g, |v| v.is_engine_on()).unwrap_or(false);
        let power = with_vehicle(g, |v| v.power_percent()).unwrap_or(0.0) > 0.0;
        Page::new(
            VEHICLE,
            "Options de véhicules",
            alloc::vec![
                Row::action("Réparer le véhicule").description("Répare le véhicule où tu es."),
                Row::action("Remettre sur ses roues").description("Retourne le véhicule."),
                Row::action("Boost").description("Le propulse en avant (vitesse réglable plus bas)."),
                Row::toggle("Véhicule invincible", invincible).description("Le véhicule ne subit aucun dégât."),
                Row::toggle("Moteur", engine).description("Démarre ou coupe le moteur ; coupé, il reste coupé."),
                Row::toggle("Plus de puissance", power).description("+50 % de vitesse de pointe et de reprise."),
            ]
            .into_iter()
            .chain(self.extras.vehicle_rows(g))
            .chain(more::extra_rows(g, VEHICLE))
            .collect(),
        )
    }
}

impl TrainerMenu {
    /// What the player wears, piece by piece, by name.
    /// Everything the player wears: named clothing first, then the unnamed parts (most people's
    /// clothes are unnamed, like their head and body), each one selectable to take it off.
    fn clothes_page(&mut self, g: &Game<'_>) -> Result<Page> {
        let me = g.player()?;
        let clothes = worn_clothes(g, &*me)?;
        let o = yasmani::appearance::Outfit::of(g, &*me)?;
        let all = o.items(g);
        o.release(g);
        self.clothes_listed = clothes.iter().map(|(h, _)| *h).collect();
        self.clothes_named = clothes.len();
        let mut rows: Vec<Row> = clothes
            .into_iter()
            .map(|(_, name)| Row::action(name).description("Clothing: select to take it off."))
            .collect();
        let mut part = 0;
        for i in all {
            if self.clothes_listed.contains(&i.hash) {
                continue;
            }
            let hair = g.item_info(yasmani::Item::from_hash(i.hash)).is_some_and(|info| info.kind == ITEM_KIND_HAIR);
            part += 1;
            self.clothes_listed.push(i.hash);
            let (label, what) = if hair {
                (alloc::format!("Hair {:08x}", i.hash), "Hair.")
            } else {
                (
                    alloc::format!("Part {part} ({:08x})", i.hash),
                    "Unnamed part: clothes, head or body. Take it off to see; Put clothes back undoes it.",
                )
            };
            rows.push(Row::action(label).description(what));
        }
        if rows.is_empty() {
            rows.push(Row::action("(nothing)").description("Nothing worn."));
        }
        Ok(Page::new(CLOTHES, "Clothes", rows))
    }
}

impl TrainerMenu {
    /// The world page, showing what is on now.
    fn world_page(&self, g: &Game<'_>) -> Page {
        let mut rows = alloc::vec![Row::action("Nettoyer la zone").description("Retire le trafic et les gens autour de toi.")];
        rows.push(Row::action("Passer la mission").description("Réussit et passe la mission en cours."));
        rows.push(
            Row::toggle("Passer le checkpoint en cas d'échec", self.skip_checkpoint)
                .description("Propose toujours « Passer le checkpoint » (X) sur l'écran d'échec."),
        );
        rows.push(Row::action("Passer la cinématique").description("Passe la cinématique en cours."));
        rows.push(
            Row::toggle("Sans PNJ (ville fantôme)", self.no_npcs)
                .description("Plus de trafic ni de voitures garées ; les gens autour disparaissent sans cesse."),
        );
        rows.extend(more::extra_rows(g, WORLD));
        Page::new(WORLD, "Monde et population", rows)
    }

    /// The weather types page.
    fn weather_page(&mut self, g: &Game<'_>) -> Page {
        // The named types: the rest are the game's regional and scripted variants.
        let types: alloc::vec::Vec<_> = g.weather_types().into_iter().filter(|&(_, name)| !name.is_empty()).collect();
        let held = g.held_weather();
        self.weathers = types.iter().map(|&(h, _)| h).collect();
        let mut rows = alloc::vec![Row::action("Naturelle").description("La météo change seule.")];
        rows.extend(types.iter().map(|&(h, name)| {
            let label = if name.is_empty() { alloc::format!("{h:#010x}") } else { name.into() };
            Row::action(label).detail(if held == Some(h) { "actuelle" } else { "" })
        }));
        Page::new(WEATHER, "Types de météo", rows)
    }

    /// The weapons the player can take.
    fn weapons_page(&mut self, g: &Game<'_>) -> Result<Page> {
        let me = g.player()?;
        let available: Vec<WeaponModel> = g
            .weapons()
            .into_iter()
            .filter(|w| me.can_take_weapon(w.weapon).unwrap_or(false) || me.has_weapon(w.weapon).unwrap_or(false))
            .collect();
        self.weapons = available.iter().map(|w| w.weapon).collect();
        let rows = available.iter().map(|w| Row::action(w.label()).detail(w.group.clone())).collect();
        Ok(Page::new(WEAPONS, "Donner une arme", rows))
    }

    fn main_page() -> Page {
        Page::new(
            MAIN,
            "Yasmani",
            MAIN_ROWS
                .iter()
                .map(|&(l, d, p)| if p.is_some() { Row::submenu(l).description(d) } else { Row::action(l).description(d) })
                .collect(),
        )
    }

    /// Builds any page by id (submenus, favourites and search use it).
    fn build(&mut self, g: &Game<'_>, id: u32) -> Option<Page> {
        Some(match id {
            MAIN => Self::main_page(),
            PLAYER => self.player_page(g).ok()?,
            VEHICLE => self.vehicle_page(g),
            WORLD => self.world_page(g),
            WEATHER => self.weather_page(g),
            WEAPONS => self.weapons_page(g).ok()?,
            SPAWN => {
                if self.vehicles.is_empty() {
                    self.vehicles = g.vehicle_models();
                }
                let rows = self.list("");
                Page::new(SPAWN, "Tous les véhicules", rows).with_search()
            }
            CHARACTER => character_page(g),
            extras::GUNS => self.extras.guns_page(),
            extras::MONEY => extras::Extras::money_page(g),
            spooner::SPOONER => self.extras.spooner.page(g),
            more::P_FAV => self.fav_page(g),
            more::P_SEARCH => {
                self.found.clear();
                Page::new(more::P_SEARCH, "Recherche globale du menu", alloc::vec![Row::action("Tape le nom d'une option...")]).with_search()
            }
            _ => match more::build(g, id) {
                Some(p) => p,
                None => plus::build(g, id)?,
            },
        })
    }

    /// Runs the row `label` of page `page` as if chosen there (favourites, search, hotkeys), in a
    /// scratch menu so the handlers see that page; a page it opens is pushed on `menu`.
    fn run_row(&mut self, g: &Game<'_>, menu: &mut Menu, page: u32, label: &str, delta: i32) -> Result<()> {
        let Some(built) = self.build(g, page) else {
            say(g, "Page introuvable");
            return Ok(());
        };
        let Some(row) = built.rows.iter().position(|r| r.label == label) else {
            say(g, &alloc::format!("« {label} » introuvable"));
            return Ok(());
        };
        let kind = built.rows[row].kind;
        let mut scratch = Menu::new();
        scratch.open(built);
        if let Some(p) = scratch.page_mut() {
            p.select(row);
        }
        let ev = match (kind, delta) {
            (_, d) if d != 0 => Event::Adjust { page, row, delta: d },
            (yasmani::menu::RowKind::Toggle(on), _) => {
                if let Some(p) = scratch.page_mut() {
                    p.rows[row].kind = yasmani::menu::RowKind::Toggle(!on);
                }
                Event::Toggled { page, row, on: !on }
            }
            _ => Event::Selected { page, row },
        };
        self.event(g, &mut scratch, ev)?;
        if scratch.depth() > 1 {
            if let Some(p) = scratch.take_top() {
                menu.push(p);
            }
        }
        Ok(())
    }

    /// The pinned rows, as they look on their own pages.
    fn fav_page(&mut self, g: &Game<'_>) -> Page {
        let mut list: Vec<(u32, String)> = Vec::new();
        for (_, v) in g.store().with_prefix("fav.") {
            if let Some((p, l)) = v.split_once('|') {
                if let Ok(p) = p.parse::<u32>() {
                    list.push((p, l.into()));
                }
            }
        }
        let mut rows = Vec::new();
        let mut kept = Vec::new();
        let mut cache: Vec<(u32, Page)> = Vec::new();
        for (p, l) in list {
            if !cache.iter().any(|(id, _)| *id == p) {
                if let Some(pg) = self.build(g, p) {
                    cache.push((p, pg));
                }
            }
            let row = cache.iter().find(|(id, _)| *id == p).and_then(|(_, pg)| pg.rows.iter().find(|r| r.label == l).cloned());
            if let Some(r) = row {
                rows.push(r);
                kept.push((p, l));
            }
        }
        self.favs = kept;
        if rows.is_empty() {
            rows.push(Row::action("Aucun favori épinglé").description("Sur n'importe quelle ligne, Tab (ou Y à la manette) l'épingle ici."));
        }
        Page::new(more::P_FAV, "Favoris", rows)
    }

    /// Pins or unpins a row.
    fn pin(&mut self, g: &Game<'_>, menu: &Menu, page: u32, row: usize) -> Result<()> {
        let (page, label) = if page == more::P_FAV {
            match self.favs.get(row) {
                Some(f) => f.clone(),
                None => return Ok(()),
            }
        } else if page == more::P_SEARCH {
            match self.found.get(row) {
                Some(f) => f.clone(),
                None => return Ok(()),
            }
        } else {
            match menu.page().and_then(|p| p.rows.get(row)) {
                Some(r) => (page, r.label.clone()),
                None => return Ok(()),
            }
        };
        if !SEARCHABLE.contains(&page) && !matches!(page, more::P_FAV) {
            say(g, "Cette ligne ne peut pas être épinglée");
            return Ok(());
        }
        let entry = alloc::format!("{page}|{label}");
        let existing = g.store().with_prefix("fav.").into_iter().find(|(_, v)| *v == entry);
        match existing {
            Some((k, _)) => {
                g.store().remove(&alloc::format!("fav.{k}"));
                say(g, &alloc::format!("Retiré des favoris : {label}"));
            }
            None => {
                let n = g.store().get("fav_next").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0) + 1;
                g.store().set(&alloc::format!("fav.{n:04}"), &entry)?;
                g.store().set("fav_next", n)?;
                say(g, &alloc::format!("Épinglé : {label}"));
            }
        }
        Ok(())
    }

    /// The search results for `text`.
    fn search(&mut self, g: &Game<'_>, text: &str) -> Vec<Row> {
        let q = fold(text);
        self.found.clear();
        let mut rows = Vec::new();
        if q.len() < 2 {
            return alloc::vec![Row::action("Tape au moins 2 lettres...")];
        }
        for &id in SEARCHABLE.iter() {
            let Some(p) = self.build(g, id) else { continue };
            for r in p.rows {
                if fold(&r.label).contains(&q) && !self.found.iter().any(|(pp, l)| *pp == id && *l == r.label) {
                    self.found.push((id, r.label.clone()));
                    let place = p.title.clone();
                    rows.push(r.clone().detail(if r.detail.is_empty() { place } else { r.detail.clone() }));
                }
            }
        }
        if rows.is_empty() {
            rows.push(Row::action("Aucune option correspondante"));
        }
        rows
    }
}

/// Lower case without accents, for search.
fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'À' | 'Â' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' => 'e',
            'î' | 'ï' | 'Î' => 'i',
            'ô' | 'ö' | 'Ô' => 'o',
            'ù' | 'û' | 'ü' | 'Û' => 'u',
            'ç' | 'Ç' => 'c',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

impl MenuHandler for TrainerMenu {
    fn open(&mut self, _g: &Game<'_>) -> Result<Page> {
        Ok(Self::main_page())
    }

    fn event(&mut self, g: &Game<'_>, menu: &mut Menu, event: Event) -> Result<()> {
        // Favourites, search and pins first: they work on every page.
        match event {
            Event::Pin { page, row } => return self.pin(g, menu, page, row),
            Event::Search { page: more::P_SEARCH, ref text } => {
                let rows = self.search(g, text);
                if let Some(p) = menu.page_mut() {
                    p.set_rows(rows);
                }
                return Ok(());
            }
            Event::Selected { page: p @ (more::P_FAV | more::P_SEARCH), row }
            | Event::Toggled { page: p @ (more::P_FAV | more::P_SEARCH), row, .. }
            | Event::Adjust { page: p @ (more::P_FAV | more::P_SEARCH), row, .. } => {
                let target = if p == more::P_FAV { self.favs.get(row).cloned() } else { self.found.get(row).cloned() };
                let Some((page, label)) = target else { return Ok(()) };
                let delta = if let Event::Adjust { delta, .. } = event { delta } else { 0 };
                let depth = menu.depth();
                self.run_row(g, menu, page, &label, delta)?;
                if menu.depth() == depth {
                    // Show the row's new state.
                    let fresh = if p == more::P_FAV { Some(self.fav_page(g).rows) } else { None };
                    if let (Some(rows), Some(cur)) = (fresh, menu.page_mut()) {
                        let sel = cur.selected();
                        cur.set_rows(rows);
                        cur.select(sel);
                    } else if let Some(r) = self.build(g, page).and_then(|pg| pg.rows.into_iter().find(|r| r.label == label)) {
                        if let Some(cur) = menu.page_mut() {
                            if let Some(slot) = cur.rows.get_mut(row) {
                                let place = core::mem::take(&mut slot.detail);
                                *slot = r.clone();
                                if slot.detail.is_empty() {
                                    slot.detail = place;
                                }
                            }
                        }
                    }
                }
                return Ok(());
            }
            _ => {}
        }
        match more::event(g, menu, &event)? {
            more::Handled::Yes => return Ok(()),
            more::Handled::Open(id) => {
                if let Some(p) = self.build(g, id) {
                    menu.push(p);
                }
                return Ok(());
            }
            more::Handled::No => {}
        }
        match plus::event(g, menu, &event)? {
            Some(Some(id)) => {
                if let Some(p) = self.build(g, id) {
                    menu.push(p);
                }
                return Ok(());
            }
            Some(None) => return Ok(()),
            None => {}
        }
        if self.extras.event(g, menu, &event)? {
            return Ok(());
        }
        let on_off = |on: bool| if on { "activé" } else { "désactivé" };
        match event {
            Event::Selected { page: MAIN, row } => match MAIN_ROWS.get(row) {
                Some((_, _, Some(id))) => {
                    if let Some(p) = self.build(g, *id) {
                        menu.push(p);
                    }
                }
                Some((_, _, None)) => {
                    say(g, "Yasmani déchargé");
                    g.unload_mod();
                }
                None => {}
            },
            Event::Selected { page: WORLD, row: WORLD_CLEAR } => {
                let (vehicles, people) = g.clear_area(CLEAR_RADIUS)?;
                say(g, &alloc::format!("{vehicles} véhicule(s) et {people} personne(s) retirés"));
            }
            Event::Toggled { page: WORLD, row: WORLD_NO_NPCS, on } => {
                if let Some(id) = self.no_npcs_task.take() {
                    g.cancel(id);
                }
                self.no_npcs = on;
                let density = if on { Some(0.0) } else { None };
                g.set_traffic_density(density)?;
                g.set_parked_vehicle_density(density)?;
                if on {
                    let _ = g.clear_area(NO_NPCS_RADIUS);
                    self.no_npcs_task = Some(g.every(250, |g| {
                        let _ = g.set_traffic_density(Some(0.0));
                        let _ = g.set_parked_vehicle_density(Some(0.0));
                        let _ = g.clear_area(NO_NPCS_RADIUS);
                        Ok(Flow::Continue)
                    }));
                }
                say(g, &alloc::format!("No NPCs: {}", on_off(on)));
            }
            Event::Selected { page: WORLD, row: WORLD_SKIP_MISSION } => {
                if g.skip_mission()? {
                    say(g, "Skipping mission...");
                } else {
                    say(g, "No active mission to skip");
                }
            }
            Event::Toggled { page: WORLD, row: WORLD_SKIP_CHECKPOINT, on } => {
                if let Some(id) = self.skip_task.take() {
                    g.cancel(id);
                }
                let applied = g.set_always_offer_skip_checkpoint(on)?;
                self.skip_checkpoint = on;
                if on {
                    self.skip_task = Some(g.every(2000, |g| {
                        let _ = g.set_always_offer_skip_checkpoint(true);
                        Ok(Flow::Continue)
                    }));
                    if applied {
                        say(g, "Skip checkpoint on fail: on");
                    } else {
                        say(g, "Skip checkpoint on fail: on (waiting for mission)");
                    }
                } else {
                    say(g, "Skip checkpoint on fail: off");
                }
            }
            Event::Selected { page: WORLD, row: WORLD_SKIP_CUTSCENE } => {
                if g.skip_cutscene()? {
                    say(g, "Skipped cutscene");
                } else {
                    say(g, "No skippable cutscene");
                }
            }
            Event::Selected { page: WEATHER, row: 0 } => {
                g.clear_weather();
                say(g, "Weather: natural");
            }
            Event::Selected { page: WEATHER, row } => {
                if let Some(&h) = self.weathers.get(row - 1) {
                    g.set_weather(h)?;
                    let name = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()).unwrap_or_default();
                    say(g, &alloc::format!("Weather: {name}"));
                }
            }
            Event::Selected { page: WEAPONS, row } => {
                if let Some(&w) = self.weapons.get(row) {
                    g.player()?.give_weapon(w, MENU_AMMO)?;
                    let name = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()).unwrap_or_default();
                    say(g, &alloc::format!("{name}: {MENU_AMMO} rounds"));
                }
            }
            Event::Selected { page: VEHICLE, row } => {
                let what = with_vehicle(g, |v| match row {
                    VEHICLE_REPAIR => v.repair().map(|_| "Repaired"),
                    VEHICLE_FLIP => v.flip_upright().map(|_| "Flipped upright"),
                    VEHICLE_BOOST => v.boost(more::val(more::O::BoostSpeed) as f32).map(|_| "Boost"),
                    _ => Ok(""),
                })?;
                say(g, what);
            }
            Event::Toggled { page: VEHICLE, row: VEHICLE_POWER, on } => {
                with_vehicle(g, |v| v.set_power_percent(if on { POWER_PERCENT } else { 0.0 }))?;
                say(g, &alloc::format!("More power: {}", on_off(on)));
            }
            Event::Toggled { page: VEHICLE, row: VEHICLE_ENGINE, on } => {
                with_vehicle(g, |v| v.set_engine_on(on, true, !on))?;
                say(g, &alloc::format!("Engine: {}", on_off(on)));
            }
            Event::Toggled { page: VEHICLE, row: VEHICLE_INVINCIBLE, on } => {
                with_vehicle(g, |v| v.set_invincible(on))?;
                say(g, &alloc::format!("Invincible vehicle: {}", on_off(on)));
            }
            Event::Search { page: SPAWN, text } => {
                let rows = self.list(&text);
                if let Some(page) = menu.page_mut() {
                    page.set_rows(rows);
                }
            }
            Event::Selected { page: SPAWN, row } => {
                if let Some(&model) = self.listed.get(row) {
                    // A timer step: if the model has to stream in first, it runs again until it is.
                    g.after(0, move |g| spawn(g, model));
                }
            }
            Event::Selected { page: PLAYER, row: PLAYER_CHARACTER } => menu.push(character_page(g)),
            Event::Selected { page: PLAYER, row: PLAYER_RELATIONSHIP } => {
                menu.push(Page::new(RELATIONSHIP, "Relationship status", self.relationship_rows()));
            }
            Event::Selected { page: PLAYER, row: PLAYER_CRIMINAL } => {
                menu.push(Page::new(CRIMINAL, "Criminal status", self.criminal_rows()));
            }
            Event::Selected { page: RELATIONSHIP, row: 0 } => {
                if let Some(id) = self.relationship_task.take() {
                    g.cancel(id);
                }
                self.fixed_relationship = None;
                let rows = self.relationship_rows();
                if let Some(page) = menu.page_mut() {
                    page.set_rows(rows);
                }
                say(g, "Relationship: natural");
            }
            Event::Selected { page: RELATIONSHIP, row } => {
                if let Some(&level) = RelationshipLevel::ALL.get(row - 1) {
                    if let Some(id) = self.relationship_task.take() {
                        g.cancel(id);
                    }
                    g.set_relationship_level(level)?;
                    self.fixed_relationship = Some(level);
                    self.relationship_task = Some(g.every(2000, move |g| {
                        let _ = g.set_relationship_level(level);
                        Ok(Flow::Continue)
                    }));
                    let rows = self.relationship_rows();
                    if let Some(page) = menu.page_mut() {
                        page.set_rows(rows);
                    }
                    say(g, &alloc::format!("Relationship: {} (fixed)", level.label()));
                }
            }
            Event::Selected { page: CRIMINAL, row: 0 } => {
                if let Some(id) = self.criminal_task.take() {
                    g.cancel(id);
                }
                self.fixed_criminal = None;
                let rows = self.criminal_rows();
                if let Some(page) = menu.page_mut() {
                    page.set_rows(rows);
                }
                say(g, "Criminal status: natural");
            }
            Event::Selected { page: CRIMINAL, row } => {
                if let Some(&status) = CriminalStatus::ALL.get(row - 1) {
                    if let Some(id) = self.criminal_task.take() {
                        g.cancel(id);
                    }
                    g.set_criminal_status(status)?;
                    self.fixed_criminal = Some(status);
                    self.criminal_task = Some(g.every(2000, move |g| {
                        let _ = g.set_criminal_status(status);
                        Ok(Flow::Continue)
                    }));
                    let rows = self.criminal_rows();
                    if let Some(page) = menu.page_mut() {
                        page.set_rows(rows);
                    }
                    say(g, &alloc::format!("Criminal status: {} (fixed)", status.label()));
                }
            }
            Event::Selected { page: CHARACTER, row } if row == CHARACTERS.len() + 4 => {
                let (name, items) = save_nearest_person(g)?;
                say(g, &alloc::format!("Saved as {name} ({items} items)"));
                if let Some(p) = menu.page_mut() {
                    *p = character_page(g);
                }
            }
            Event::Selected { page: CHARACTER, row } if row >= CHARACTERS.len() + 5 => {
                let n = row - (CHARACTERS.len() + 5) + 1;
                let Some((model, list)) = saved_person(g, n) else { return Ok(()) };
                g.after(0, move |g| {
                    g.set_player_model(model)?;
                    let name = alloc::format!("Person {n}");
                    say(g, &alloc::format!("Playing as {name}"));
                    dress(g, &name, Some(list.clone()), true)
                });
            }
            Event::Selected { page: CHARACTER, row } if row == CHARACTERS.len() + 1 => {
                let me = g.player()?;
                let clothes = worn_clothes(g, &*me)?;
                if clothes.is_empty() {
                    say(g, "No clothes to take off");
                    return Ok(());
                }
                if self.clothes_before.is_none() {
                    self.clothes_before = yasmani::appearance::Outfit::of(g, &*me).ok();
                }
                // One piece at a time: several taken off in the same frame can leave one on (the top
                // stayed). Each step takes off what is still on, until nothing is or 40 steps passed.
                let mut steps = 0;
                let mut tries: Vec<(u32, u32)> = Vec::new();
                g.every(250, move |g| {
                    steps += 1;
                    let me = g.player()?;
                    let left = worn_clothes(g, &*me)?;
                    let tried = |h: u32| tries.iter().find(|(t, _)| *t == h).map_or(0, |(_, n)| *n);
                    let Some((hash, name)) = left.iter().find(|(h, _)| tried(*h) < 3) else {
                        say(g, if left.is_empty() { "Clothes off" } else { "Clothes off (some pieces wouldn't come off)" });
                        return Ok(Flow::Stop);
                    };
                    match tries.iter_mut().find(|(t, _)| t == hash) {
                        Some((_, n)) => *n += 1,
                        None => tries.push((*hash, 1)),
                    }
                    let kind = g.item_info(yasmani::Item::from_hash(*hash)).map_or(0, |i| i.kind);
                    yasmani::log!("clothes: {name} is kind {kind:08x}");
                    if let Err(e) = me.take_off(*hash) {
                        yasmani::log!("clothes: {name}: {e}");
                    } else {
                        yasmani::log!("clothes: took off {name}");
                    }
                    Ok(if steps >= 40 { Flow::Stop } else { Flow::Continue })
                });
            }
            Event::Selected { page: CHARACTER, row } if row == CHARACTERS.len() + 2 => {
                let Some(outfit) = self.clothes_before.take() else {
                    say(g, "Nothing to put back");
                    return Ok(());
                };
                let me = g.player()?;
                let r = outfit.apply(g, &*me, move |g, r| {
                    match &r {
                        Ok(()) => say(g, "Clothes back on"),
                        Err(e) => say(g, &alloc::format!("Couldn't put clothes back: {e}")),
                    }
                    outfit.release(g);
                    Ok(())
                });
                if let Err(e) = r {
                    outfit.release(g);
                    return Err(e);
                }
            }
            Event::Selected { page: CHARACTER, row } if row == CHARACTERS.len() + 3 => {
                let page = self.clothes_page(g)?;
                menu.push(page);
            }
            Event::Selected { page: CLOTHES, row } if row >= self.clothes_named => {
                if let Some(&hash) = self.clothes_listed.get(row) {
                    self.part_selected = Some(hash);
                    menu.push(Page::new(
                        CLOTHES_PART,
                        "Part",
                        alloc::vec![
                            Row::action("Take it off").description("Put clothes back undoes it."),
                            Row::action("Remember as clothing")
                                .description("Take off all clothes takes it off from now on, on everyone wearing it."),
                        ],
                    ));
                }
            }
            Event::Selected { page: CLOTHES_PART, row } => {
                let Some(hash) = self.part_selected else { return Ok(()) };
                let me = g.player()?;
                if row == 0 {
                    if self.clothes_before.is_none() {
                        self.clothes_before = yasmani::appearance::Outfit::of(g, &*me).ok();
                    }
                    me.take_off(hash)?;
                    yasmani::log!("clothes: took off part {hash:08x} (model {:016x})", me.model().map_or(0, |m| m.hash()));
                } else {
                    let mut list = learned_clothing(g);
                    if !list.contains(&hash) {
                        list.push(hash);
                        let text = list.iter().map(|h| alloc::format!("{h:08x}")).collect::<Vec<_>>().join(",");
                        g.store().set("clothing", text)?;
                    }
                    yasmani::log!("clothes: part {hash:08x} remembered as clothing");
                    say(g, "Remembered as clothing");
                }
                menu.pop();
                let page = self.clothes_page(g)?;
                if let Some(p) = menu.page_mut() {
                    *p = page;
                }
            }
            Event::Selected { page: CLOTHES, row } => {
                if let Some(&hash) = self.clothes_listed.get(row) {
                    let me = g.player()?;
                    if self.clothes_before.is_none() {
                        self.clothes_before = yasmani::appearance::Outfit::of(g, &*me).ok();
                    }
                    me.take_off(hash)?;
                    yasmani::log!("clothes: took off part {hash:08x} (model {:016x})", me.model().map_or(0, |m| m.hash()));
                    let page = self.clothes_page(g)?;
                    if let Some(p) = menu.page_mut() {
                        *p = page;
                    }
                }
            }
            Event::Selected { page: CHARACTER, row } => match CHARACTERS.get(row) {
                Some(&(name, model)) => {
                    // The model may need to stream in first: retried until it is.
                    g.after(0, move |g| {
                        let _ = learn_outfits(g);
                        g.set_player_model(model)?;
                        say(g, &alloc::format!("Playing as {name}"));
                        dress_switched(g, name, model)
                    });
                }
                None => {
                    g.restore_player_model()?;
                    say(g, "Back to yourself");
                }
            },
            Event::Selected { page: PLAYER, row: PLAYER_HEAL } => {
                g.player()?.heal()?;
                say(g, "Healed");
            }
            Event::Toggled { page: PLAYER, row: PLAYER_NOCLIP, on } => set_noclip(g, on)?,
            Event::Toggled { page: PLAYER, row, on } => {
                let me = g.player()?;
                let what = match row {
                    PLAYER_INVINCIBLE => me.set_invincible(on).map(|_| "Invincible"),
                    PLAYER_AMMO => me.set_infinite_ammo(on).map(|_| "Infinite ammo"),
                    PLAYER_STAMINA => me.set_infinite_stamina(on).map(|_| "Infinite stamina"),
                    PLAYER_RUN => me.set_run_speed(if on { FAST_RUN } else { 1.0 }).map(|_| "Fast run"),
                    PLAYER_BULLET => me.set_proof(DamageType::BULLET, on).map(|_| "Bulletproof"),
                    PLAYER_FIRE => me.set_proof(DamageType::FIRE, on).map(|_| "Fireproof"),
                    PLAYER_EXPLOSION => me.set_proof(DamageType::EXPLOSION, on).map(|_| "Explosion-proof"),
                    PLAYER_FALL => me.set_proof(DamageType::FALL, on).map(|_| "No fall damage"),
                    PLAYER_RAGDOLL => me.set_can_ragdoll(!on).map(|_| "No ragdoll"),
                    _ => return Ok(()),
                }?;
                say(g, &alloc::format!("{what}: {}", on_off(on)));
            }
            _ => {}
        }
        Ok(())
    }
}

/// The `vehicle` setting.
enum Choice {
    Hash(Model),
    Name(String),
}

/// The model of the nearest vehicle, or the first vehicle-cheat model this build knows when none
/// is near.
/// A 64-bit model hash, as `0x...` or decimal.
pub(crate) fn parse_hash(v: &str) -> Option<Model> {
    let v = v.trim();
    match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(&hex.replace('_', ""), 16).ok(),
        None => v.parse::<u64>().ok(),
    }
    .map(Model::from_hash)
}

fn nearest_vehicle_model(g: &Game<'_>) -> Result<Model> {
    match g.nearest_vehicle(COPY_RADIUS_M) {
        Ok(v) => v.model(),
        Err(Error::NotFound) => vehicle::CHEAT_TABLE
            .into_iter()
            .find(|&m| g.request_model(m).is_ok())
            .ok_or(Error::NotFound),
        Err(e) => Err(e),
    }
}
