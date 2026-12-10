//! The options that give the trainer Menyoo DX12's sections: player (wanted level, proofs,
//! superpowers, actions), vehicle (doors, lights, stunts, autopilot), spawner settings, weapons,
//! teleport, time, weather, world and population, peds and bodyguards, appearance, misc (camera,
//! screen filters, HUD, radio) and settings (menu sounds, hotkeys).
//!
//! Each option is an [`O`] with a definition ([`def`]): its label, help line, kind (action,
//! toggle, value changed with left / right, or submenu) and the script commands it needs. A row whose
//! commands this build lacks says "indisponible" and calls nothing. Toggles that game scripts undo
//! are held: re-applied every 500 ms ([`tick`]) or every frame.
//!
//! Labels and their French wording come from Menyoo DX12's language packs (`config/languages/en-US.json`
//! and `fr-FR.json`, (c) joeplenty, MIT); none of Menyoo's code is used. Commands, argument cells and
//! what they do in this build (0x6AF783D4) come from modpapi/scripthook-vi's NativeDB and its trainer
//! (`samples/trainer/trainer.hpp`, `docs/TRAINER.md`, GPL-3.0), which ran most of them in the game.
//! Explosion tags (grenade 0, molotov 2, water 10, firework 21, lightning 33, ...) are the numbers
//! Menyoo's labels give.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed};

use yasmani::commands::Args;
use yasmani::controls::{self, Control};
use yasmani::menu::{Event, Menu, Page, Row};
use yasmani::particles::{EffectOptions, LoopedEffect, ParticleEffect};
use yasmani::{
    Asset, BlipType, DamageType, Error, Flow, Formation, Game, Gait, Key, Model, Relationship, RelationshipGroup, Result, ScriptHandle, Seat, Vec3,
    Weapon,
};

use crate::extras::{call, has, say, UNAVAILABLE};
use crate::ped_names::{LOADOUTS, PED_NAMES};

/// Script command hashes (modpapi/scripthook-vi NativeDB, build 1794606036 = 0x6AF783D4; cells in brackets).
pub mod h {
    pub const SET_ENTITY_VISIBLE: u64 = 0x37B2_7ED0_E86B_4B03; // (entity, bool) [3]
    pub const SET_EVERYONE_IGNORE_PLAYER: u64 = 0x76DA_47AD_CB9C_F589; // (entity, bool) [3]
    pub const SET_ENTITY_CAN_BE_DAMAGED: u64 = 0x46F1_79E0_F2F9_2ADD; // (entity, bool) [3]
    pub const SET_PED_MOVE_RATE_OVERRIDE: u64 = 0x5AF5_C62E_F7A4_07F0; // (entity, f32 0..1.15) [3]
    pub const SET_PED_GRAVITY: u64 = 0x4952_69F5_600B_B849; // (entity, bool) [3]
    pub const CLEAR_PED_BLOOD_DAMAGE: u64 = 0x5A5B_A7E8_701D_D98A; // (entity) [2]
    pub const CLEAR_PED_WETNESS: u64 = 0x255B_C181_638D_F889; // (entity) [2]
    pub const SET_PED_SWEAT: u64 = 0xA69C_82E0_D84F_BFA0; // (entity, f32) [3]
    pub const SET_PED_MAX_TIME_UNDERWATER: u64 = 0xD726_1ADD_945B_D73A; // (entity, f32) [3]
    pub const SET_PED_MAX_TIME_IN_WATER: u64 = 0xF99D_EEC2_BC37_AE96; // (entity, f32) [3]
    pub const VI_CHARGE_SPECIAL_ABILITY: u64 = 0x8C63_A232_9E25_363C; // (entity, i32, f32, bool, bool) [6]
    pub const SET_PLAYER_HEALTH_RECHARGE_MULTIPLIER: u64 = 0x1430_8F21_7766_3DBB; // (i32 player, f32) [2]
    pub const GET_PLAYER_INDEX: u64 = 0x26A8_372B_B81C_7A4F; // () -> i32
    pub const SIMULATE_PLAYER_INPUT_GAIT: u64 = 0xBDD3_BCAA_05F3_F9C3; // (i32, f32, i32, f32, bool, bool) [6]
    pub const TASK_HANDS_UP: u64 = 0x8658_06EF_0D15_4CE6; // (entity, i32 ms, entity, i32, i32) [7]
    pub const TASK_COWER: u64 = 0x716F_71EA_C14E_0161; // (entity, i32 ms, entity, i32) [6]
    pub const SET_MAX_WANTED_LEVEL: u64 = 0x11DC_91E6_D75B_42D3; // (i32) [1]
    pub const DISABLE_PLAYER_WANTED_LEVEL: u64 = 0xC6E0_04E4_798B_2EC7; // (entity, bool) [3]
    pub const SET_PED_INFINITE_AMMO_CLIP: u64 = 0x4943_58BE_0455_E1F9; // (entity, bool) [3]
    pub const REFILL_AMMO_IN_CURRENT_PED_WEAPON: u64 = 0x543F_AA0B_F5D5_4848; // (entity) -> bool [2]
    pub const SET_PED_AMMO_BY_TYPE: u64 = 0xEE18_9281_A02E_1E0F; // (entity, u32 type, i32, u32 context) [5]
    pub const GIVE_WEAPON_COLLECTION_TO_PED: u64 = 0x338D_A2FB_7665_FB50; // (entity, u32, u32 0x066532DD) [4]
    pub const HIDE_PED_WEAPONS: u64 = 0x21C3_9C13_0333_7791; // (entity, i32, bool) [4]
    pub const SET_VEHICLE_STRONG: u64 = 0x3607_7FC2_54CE_AAEA; // (entity, bool) [3]
    pub const SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED: u64 = 0x17EE_ABE3_B407_ECE5; // (entity, bool) [3]
    pub const GET_VEHICLE_ENGINE_HEALTH: u64 = 0xBC4D_DF7E_6F24_0053; // (entity) -> f32, 0..1 in VI
    pub const GET_VEHICLE_BODY_HEALTH: u64 = 0x81CC_3E91_BDEE_C47A; // (entity) -> f32
    pub const SET_VEHICLE_FORWARD_SPEED: u64 = 0x60ED_0918_0606_D50B; // (entity, f32, bool) [4]
    pub const SET_VEHICLE_LIGHTS: u64 = 0x6AD3_5182_9D60_F5F1; // (entity, i32) [3]
    pub const SET_VEHICLE_DOORS_LOCKED: u64 = 0xF8A2_AA26_6908_7595; // (entity, i32) [3]
    pub const SET_VEHICLE_DOOR_OPEN: u64 = 0x5B98_DBED_AAF3_1C6D; // (entity, i32, bool loose, bool instantly) [5]
    pub const SET_VEHICLE_DOOR_SHUT: u64 = 0xE02F_15F6_95C3_DB46; // (entity, i32, bool instantly) [4]
    pub const SET_VEHICLE_DOORS_SHUT: u64 = 0xA4EE_0DA5_5B00_329B; // (entity, bool) [3]
    pub const SET_VEHICLE_DOOR_BROKEN: u64 = 0x5E39_287F_6999_30DF; // (entity, i32, bool) [4]
    pub const SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE: u64 = 0xE4B8_83B7_859A_CA96; // (entity, i32) [3]
    pub const SET_VEHICLE_GRAVITY: u64 = 0x588A_DBCC_60B3_3179; // (entity, bool) [3]
    pub const EXPLODE_VEHICLE: u64 = 0x13A8_9628_8A23_1261; // (entity, bool, bool, entity) [6]
    pub const SET_VEHICLE_HANDBRAKE: u64 = 0x3B16_68EF_6E41_AE51; // (entity, bool) [3]
    pub const SET_VEHICLE_INTERIORLIGHT: u64 = 0x0A0E_B658_A091_99B2; // (entity, bool) [3]
    pub const SET_VEHICLE_FULLBEAM: u64 = 0x9408_EC23_8C9C_66B2; // (entity, bool) [3]
    pub const SET_VEHICLE_INDICATOR_LIGHTS: u64 = 0x1561_A233_A564_614A; // (entity, bool right, bool on) [4]
    pub const SET_ENTITY_MAX_SPEED: u64 = 0x9268_5101_D5F8_B3BF; // (entity, f32) [3]
    pub const SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER: u64 = 0x12C6_863A_44A5_C057; // (entity, bool) [3]
    pub const SET_VEHICLE_IS_STOLEN: u64 = 0x200D_A365_93CD_037E; // (entity, bool) [3]
    pub const SET_CREATE_RANDOM_COPS: u64 = 0xFDB2_AC92_EFD1_974D; // (bool) [1]
    pub const SET_RANDOM_TRAINS: u64 = 0x817D_5675_EEA9_3911; // (bool) [1]
    pub const SET_RANDOM_BOATS: u64 = 0xB1C9_2478_0BB2_BB92; // (bool) [1]
    pub const SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME: u64 = 0xD0E2_14F5_2A3E_6759; // (entity) [2]
    pub const SET_PED_DENSITY_MULTIPLIER_THIS_FRAME: u64 = 0x20E1_0293_D13A_DD21; // (f32) [1]
    pub const SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME: u64 = 0x5E3F_C767_85AA_9EBC; // (f32) [1]
    pub const SET_TIME_SCALE: u64 = 0xAF7A_B7A9_697D_509F; // (f32) [1]
    pub const SET_RANDOM_WEATHER_TYPE: u64 = 0x1354_C38D_91A5_8041; // (bool, bool) [2]
    pub const SKIP_RADIO_FORWARD: u64 = 0x71D1_63DA_9224_4226; // () [0]
    pub const ANIMPOSTFX_STOP_ALL: u64 = 0xB39B_02DE_99A9_F5F2; // () [0]
    pub const VI_GET_SECONDARY_PLAYER_PED: u64 = 0xDA47_D31E_9BE2_9968; // () -> entity
    pub const SET_ENTITY_INVINCIBLE: u64 = 0x3BD9_0347_5A3C_78C9; // (entity, bool) [3]
    pub const SET_ENTITY_ALPHA: u64 = 0xE261_8458_F208_96D4; // (entity, i32, bool) [4]
}

// ---- Option ids ----------------------------------------------------------------------------------

macro_rules! opts {
    ($($v:ident),* $(,)?) => {
        /// An option.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(u16)]
        pub enum O { $($v),* }
        /// Every option, in declaration order (`ALL[o as usize] == o`).
        pub const ALL: &[O] = &[$(O::$v),*];
    };
}

opts! {
    // Player (appended to the Player page).
    SubWanted, SubProofs, SubSuper, SubActions, FirstPerson, KeepHealth, Armour, MaxHealth, HealthRegen,
    Invisible, Opacity, IgnoredByAll, NoDamage, Freeze, NoGravity, NoCollision, InfiniteBreath, Sweat, Accuracy,
    FocusInfinite, FocusCharge, AutoWalk,
    // Wanted level.
    NeverWanted, ClearWanted, WantedLevel, MaxWanted, PoliceIgnore, WantedOff,
    // Proofs.
    AllProofs, ProofMelee, ProofVehicle, ProofElectric, ProofDrowning,
    // Superpowers.
    SuperJump, SuperRun, MoveRate, Noclip, Telekinesis, ForceField, Skyfall, GroundSlam,
    // Player actions.
    Clean, HandsUp, Cower, StopTasks, Suicide, ExtinguishMe, Hop,
    // Appearance hub.
    SubCharacter, SubSkins, SubAnimals, BecomeNearest, RandomSkin, TakeNearestOutfit, StripNearby, SubOutfits,
    SaveOutfit, RestoreModel,
    // Vehicle (appended to the Vehicle page).
    SubDoors, SubLights, SubStunts, SubAutopilot, Wash, AutoRepair, Indestructible, BulletproofTyres, BurstTyres,
    FixTyres, Seatbelt, VehNoGravity, VehInvisible, VehOpacity, StopDead, BoostSpeed, PowerPercent, MaxSpeed,
    Burnout, Handbrake, Claim, ExplodeVeh, DeleteVeh, ExtinguishVeh, EnterNearest, RandomPreset, HornBoost, Tint,
    // Doors.
    DoorsOpen, DoorsShut, DoorsBreak, Door0, Door1, Door2, Door3, Door4, Door5,
    // Lights and locks.
    Lights, FullBeam, Hazards, InteriorLight, Locks,
    // Stunts.
    StuntHop, StuntSky, StuntReverse, StuntNitro, StuntBarrel, StuntLaunch, CarJump,
    // Autopilot.
    PilotWaypoint, PilotCruise, PilotStop, PilotSpeed,
    // Spawner.
    SubAllVehicles, SpawnInside, SpawnInvincible, DeletePrevious, SpawnLast, SpawnRandom, SpawnByHash, WarpLast,
    // Weapons.
    SubGive, SubFunGuns, SubLoadouts, NoReload, RefillAmmo, KeepAmmoFull, AllWeapons, RandomWeapon, RemoveWeapons,
    DropWeapon, Holster, HideWeapons, PerfectAim, GunExplosion,
    // Teleport.
    TpWaypoint, ClearWaypoint, Waypoint120, Waypoint500, Step, TpForward, TpUp, TpDown, TpCoords, ShowCoords,
    SubSaved, SaveHere, Sky180, Sky500, Sky800, Sky1200, TpNearestVeh, TpLastVeh, TpSecond, BringSecond,
    AutoTpWaypoint,
    // Time.
    Dawn, Morning, Noon, Afternoon, Dusk, Midnight, Hour, Minute, PlusHour, MinusHour, FreezeClock, SyncClock,
    DaySpeed, GameSpeed, SlowMo, BulletTime, FreezeWorld,
    // Weather.
    SubWeatherTypes, WeatherNatural, WeatherRandom, WeatherCycle, CycleMinutes, Rain, Snow, Lightning, SnowOn,
    SnowOff,
    // World (appended to the World page).
    Traffic, PedDensity, Parked, NoCops, NoTrains, NoBoats, Flee, SubNearby, ExplosionType, ExplosionAhead,
    AntiGravity, Meteors, StopFires, AutoMissions, AllMissions,
    // Nouveautés.
    Gang, Panic, WaterDrive, Speedometer, CorpseRain, BagRain, BigWallet, SkipStep,
    // Nearby.
    KillPeds, FreezePeds, UnfreezePeds, FreezeVehs, UnfreezeVehs, ExplodeVehs, RepairVehs, LaunchVehs, LaunchPeds,
    Riot, Surrender, ArmPeds, DisarmPeds,
    // Peds.
    Bodyguard, Hitman, Recruit, CloneDefender, CloneAttacker, DismissDefenders, DismissAttackers,
    DefendersInvincible, OrderFollow, OrderAttack, OrderHold, OrderHandsUp, SubPedList, SpawnRole, RandomPed,
    // Money (appended to the Money page).
    Cash1k, Cash10k, Cash100k, Cash1m, MoneyRain,
    // Misc.
    SubCamera, SubFilters, SubHud, SubRadio, Inspect, Look, LogPosition,
    FreeCam, FreeCamSpeed, FreeCamFov, ShakeAmp, StopShake, NoShake,
    Filter, FilterStrength, ClearFx, NightVision,
    HudCoords, HudSpeed, SpeedUnit, HudClock, HudFps, HudCompass,
    RadioNext,
    // Settings.
    Sounds, SubKeys, ClearKeys, ClearFavourites, ResetAll, About,
    KbNoclip, KbGod, KbWaypoint, KbRepair, KbClean, KbClearWanted, KbSuperJump, KbTelekinesis, KbSpawnLast,
    KbRagdoll,
    // ---- Second pass (plus.rs) ----
    // Player: scale and superpowers.
    PlayerScale, ScaleBurst, BulletTimeScale, Drunk, DrunkWarp, WobblyVision, BirdFlight, Grapple, SuperPunch, ZeroGFloat,
    PlayerLowGravity,
    // World: sea level, gravity, draw distance.
    SubWater, SeaLevel, WaveStrength, SeaReset, FloodAnkle, FloodStreet, FloodRoof, FloodAtlantis, DrainOcean,
    SubGravity, WorldGravity, GravZero, GravMoon, GravLow, GravEarth, GravHeavy, GravGlue, MoonBurst,
    SubVisuals, LodScale,
    // Vehicle engine component.
    VehGravity, VehGravityReset, Siren, LightMult,
    // Teleport: places.
    SubPlaces, PlaceWaypoint, PeakJump,
    // Appearance: body, wardrobe, walk, voice, gym.
    SubBody, SubWardrobe, SubWalk, SubVoice, VoiceType, VoiceNow, VoiceRandom, AnimalWarn, SubGym, GymWeight, GymMuscle,
    GymCardio, GymFocus, GymRead, GymMax, ModelOutfitRandom, VoiceAuto, AnimalAttack, StripNearbyAuto, RandomNearbyOutfits, LockSkin,
    // Vehicle: mod shop, fuel, classes, saved vehicles.
    SubLsc, InfiniteFuel, Refuel, FuelBurn, FuelShow, SubClasses, SubSavedVeh, DriveOnWater, VehGlide, VehFly, VehWeapons,
    PaintGun, RandomPaint, VehWet, AutoTracker, AutoFlip, BulletproofInside, VehDirt, ExplodeLookedAt, PilotStyle,
    // Animations, people, weapons, attachments.
    SubAnim, AnimHandsLoop, CarryNearest, Restrain, Unrestrain, PetCompanion, ZombieHorde, ZombieMode, ClearHorde, WaveArena,
    WaveNext, WaveRestart, WaveStatus, NeverWear, CleanWeapon, WearA, WearB, WearC, RapidFire, RapidFireRate, Triggerbot,
    Tranquilizer, SlingshotGun, AttackerGun, BodyguardGun, ExplosiveMelee, BlackHole, OrbitalStrike, FireAtCrosshair,
    PropAboveCrosshair, SubAttach, AttachX, AttachY, AttachZ, AttachPitch, AttachRoll, AttachYaw, AttachToMe, AttachToVeh,
    DetachSelected, DetachAll, AttachReset, PresetCarryAhead, PresetHat, PresetRoof, PresetBumper, SelectedScale,
    SelectedScale2, SubMaps, SubWeaponGroups, SaveLoadout, EquipLoadout, RandomWeaponShot, ArmNearbyHeld, SpoonAddVehicle,
    SpoonBring, SpoonClone, SpoonGrab, SpoonCollision, TowAimed, TowRelease,
    // Theme, HUD, camera, sky.
    SubTheme, ThemePreset, MenuX, MenuY, MenuScale, PanelAlpha, ColAccent, ColAccent2, ColBanner, ColPanel, ColHighlight, ColText,
    ShowDescription, ShowFooter, ShowCounter, ShowLogo, BannerGradient, CenterOptions, BoldOptions, ThemeAccentBar, MenuTitle,
    MenuSnap, ThemeSave, SubThemes, ThemeReset, Crosshair, CrossColour, Letterbox, LetterboxSize, TelemetryBar, AnalogClock,
    CamRoll, DollyAdd, DollyPlay, DollyStop, DollyClear, DollyLoop, DollySeconds, DollyStatus, SkyColour, SkyColourPick, TestSound,
    // Chaos, clipboard, teleport extras, macros.
    SubChaos, RainbowPaint, RainbowTraffic, RainbowPeds, ChaosMode, ChaosSeconds, ChaosEvent, ChaosVehicle, CopyModel, CopyLastVehicle,
    CopyLastProp, CopyPos, CopyWorn, PortalA, PortalB, PortalClear, TpToFreecam, TpToSelected, TpDeepOcean, TpNearestPlace, WaypointXY,
    TpLeft, TpRight, GeoFence, GeoFenceRadius, RandomTime, SubMacros, IgniteSelf, IgniteVehicle, IgniteNearby, FreezeVeh,
    KeepEngineOn, ClearSpawned, BreatheFire, KeyHints,
}

const N: usize = ALL.len();

// ---- State ---------------------------------------------------------------------------------------

/// Which toggles are on (indexed by `O as usize`).
static ACTIVE: [AtomicBool; N] = [const { AtomicBool::new(false) }; N];
/// Value rows' values (`i32::MIN`: the default).
static VALS: [AtomicI32; N] = [const { AtomicI32::new(i32::MIN) }; N];

pub fn on(o: O) -> bool {
    ACTIVE[o as usize].load(Relaxed)
}
pub(crate) fn set_on(o: O, v: bool) {
    ACTIVE[o as usize].store(v, Relaxed);
}
pub fn val(o: O) -> i32 {
    match VALS[o as usize].load(Relaxed) {
        i32::MIN => match def(o).kind {
            K::Val(s) => s.def,
            _ => 0,
        },
        v => v,
    }
}
pub(crate) fn reset_val(o: O) {
    VALS[o as usize].store(i32::MIN, Relaxed);
}

pub(crate) fn set_val(o: O, v: i32) {
    VALS[o as usize].store(v, Relaxed);
}

/// State only the home thread touches (the game calls the trainer from one thread at a time).
pub struct Shared<T>(pub RefCell<T>);
// SAFETY: only used from the game's hook thread (Yasmani runs timers and menu events there).
unsafe impl<T> Sync for Shared<T> {}

/// Bodyguards and attackers the trainer spawned or recruited.
static DEFENDERS: Shared<Vec<ScriptHandle>> = Shared(RefCell::new(Vec::new()));
static ATTACKERS: Shared<Vec<ScriptHandle>> = Shared(RefCell::new(Vec::new()));
static SQUAD: Shared<Option<yasmani::TaskId>> = Shared(RefCell::new(None));
/// The free camera while it is on.
static FREECAM: Shared<Option<yasmani::camera::Camera>> = Shared(RefCell::new(None));
/// Super jump: upward speed (f32 bits) while a jump rises, and the time of the last step.
static LIFT: AtomicU32 = AtomicU32::new(0);
static LIFT_AT: AtomicU64 = AtomicU64::new(0);
/// Hotkeys held last frame (one bit per keybind) and the waypoint last teleported to.
static KEYS_HELD: AtomicU32 = AtomicU32::new(0);
static LAST_WAYPOINT: AtomicU64 = AtomicU64::new(0);
/// The last weather cycle change, and the last meteor / riot step.
static CYCLE_AT: AtomicU64 = AtomicU64::new(0);
static EVENT_AT: AtomicU64 = AtomicU64::new(0);
/// Whether bullet time slowed the game (so it only gives back what it took).
static BULLET_SLOWED: AtomicBool = AtomicBool::new(false);
/// The last spawned vehicle's model and handle.
pub static LAST_MODEL: AtomicU64 = AtomicU64::new(0);
pub static LAST_VEHICLE: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static RNG: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

pub(crate) fn rand(g: &Game<'_>, n: u32) -> u32 {
    let mut x = RNG.load(Relaxed) ^ g.now_ms();
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    RNG.store(x, Relaxed);
    if n == 0 { 0 } else { (x % n as u64) as u32 }
}

// ---- Definitions ---------------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub enum Show {
    /// The value and a unit.
    Int(&'static str),
    /// The value divided by 10 / 100.
    Tenth(&'static str),
    Hundredth(&'static str),
    /// One name per value (0..).
    Names(&'static [&'static str]),
}

#[derive(Clone, Copy)]
pub struct Spec {
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub def: i32,
    pub show: Show,
}

pub(crate) const fn spec(min: i32, max: i32, step: i32, def: i32, show: Show) -> Spec {
    Spec { min, max, step, def, show }
}
pub(crate) const fn names(def: i32, n: &'static [&'static str]) -> Spec {
    Spec { min: 0, max: n.len() as i32 - 1, step: 1, def, show: Show::Names(n) }
}

#[derive(Clone, Copy)]
pub enum K {
    Act,
    Tog,
    Val(Spec),
    Sub(u32),
}

pub struct Def {
    pub label: &'static str,
    pub help: &'static str,
    pub kind: K,
    pub needs: &'static [u64],
}

pub(crate) const fn d(label: &'static str, help: &'static str, kind: K, needs: &'static [u64]) -> Def {
    Def { label, help, kind, needs }
}

/// The keys a hotkey can use (index 0: none). F4-F12 are Yasmani's own.
const KEY_NAMES: &[&str] = &[
    "Aucune", "F1", "F2", "F3", "Inser", "Suppr", "Début", "Fin", "Pavé 1", "Pavé 3", "Pavé 7", "Pavé 9", "Pavé +",
    "Pavé *", "Pavé /", "K", "J", "L", "U", "I", "O", "H", "N", "M", "B", "G",
];
const KEYS: &[Option<Key>] = &[
    None,
    Some(Key::F1),
    Some(Key::F2),
    Some(Key::F3),
    Some(Key::Insert),
    Some(Key::Delete),
    Some(Key::Home),
    Some(Key::End),
    Some(Key::Numpad1),
    Some(Key::Numpad3),
    Some(Key::Numpad7),
    Some(Key::Numpad9),
    Some(Key::NumpadAdd),
    Some(Key::NumpadMultiply),
    Some(Key::NumpadDivide),
    Some(Key::K),
    Some(Key::J),
    Some(Key::L),
    Some(Key::U),
    Some(Key::I),
    Some(Key::O),
    Some(Key::H),
    Some(Key::N),
    Some(Key::M),
    Some(Key::B),
    Some(Key::G),
];
/// Hotkey options and what they trigger (Menyoo's ten "Custom Keybinds").
const KEYBINDS: &[(O, O)] = &[
    (O::KbNoclip, O::Noclip),
    (O::KbGod, O::KbGod),
    (O::KbWaypoint, O::TpWaypoint),
    (O::KbRepair, O::KbRepair),
    (O::KbClean, O::Clean),
    (O::KbClearWanted, O::ClearWanted),
    (O::KbSuperJump, O::SuperJump),
    (O::KbTelekinesis, O::Telekinesis),
    (O::KbSpawnLast, O::SpawnLast),
    (O::KbRagdoll, O::KbRagdoll),
];

/// Explosion tags and names (the numbers Menyoo's labels give).
const EXPLOSIONS: &[(u32, &str)] = &[
    (0, "Grenade"),
    (1, "Bombe collante"),
    (2, "Molotov"),
    (4, "Hi-Octane"),
    (9, "Flamme dirigée"),
    (10, "Bouche d'incendie"),
    (13, "Fumigène"),
    (14, "Gaz BZ"),
    (16, "Extincteur"),
    (20, "Fiente d'oiseau"),
    (21, "Feu d'artifice"),
    (22, "Torpille"),
    (25, "Dynamite"),
    (32, "Phosphore"),
    (33, "Foudre"),
    (39, "Explosion de citerne"),
];
const EXPLOSION_NAMES: &[&str] = &[
    "Grenade", "Bombe collante", "Molotov", "Hi-Octane", "Flamme dirigée", "Bouche d'incendie", "Fumigène", "Gaz BZ",
    "Extincteur", "Fiente d'oiseau", "Feu d'artifice", "Torpille", "Dynamite", "Phosphore", "Foudre",
    "Explosion de citerne",
];
pub fn explosion_tag(i: i32) -> u32 {
    EXPLOSIONS.get(i as usize).map_or(0, |e| e.0)
}

/// Screen filters: the game's timecycle modifiers (names from ragetools/vi-data via scripthook-vi).
const FILTERS: &[(&str, &str)] = &[
    ("Aucun", ""),
    ("Néon Vice", "MISSION_Prolgue_intro19"),
    ("Rose Miami", "TC_MOD_Volume_Test"),
    ("Heure dorée", "MISSION_Prolgue_intro24"),
    ("Synthwave", "MISSION_Prolgue_intro18"),
    ("Noir", "Game_MeditationEndFail_Dark"),
    ("Vieux film", "Overlay_DroneDesat"),
    ("Vision nocturne", "EquipmentNightVision_Dark"),
];
const FILTER_NAMES: &[&str] = &["Aucun", "Néon Vice", "Rose Miami", "Heure dorée", "Synthwave", "Noir", "Vieux film", "Vision nocturne"];
const NIGHT_VISION: &str = "EquipmentNightVision_Dark";

/// Weapon collections scripts give, as (ped, collection, 0x066532DD "LoadOut").
const LOADOUT_CONTEXT: u32 = 0x0665_32DD;
/// Ammo types scripts raise (scripthook-vi `trainer_data.inc`).
const AMMO_TYPES: [u32; 17] = [
    0x743D_4F54, 0x0D05_319F, 0x6C7D_23B8, 0x9008_3D3B, 0x4C98_087B, 0xF84B_15C2, 0x6435_6159, 0x8328_416B, 0x57BD_498F,
    0x6AA1_343F, 0x6D31_94F3, 0x2144_350E, 0x5633_F9D5, 0x785B_097B, 0x7BCB_8955, 0x7EE6_CAA1, 0x9AAA_64AC,
];

const DOOR_NAMES: [&str; 6] = ["Avant gauche", "Avant droite", "Arrière gauche", "Arrière droite", "Capot", "Coffre"];
const COLOURS: &[(&str, (u8, u8, u8))] = &[
    ("Rouge", (200, 20, 20)),
    ("Bleu", (20, 60, 220)),
    ("Vert", (20, 170, 60)),
    ("Jaune or", (230, 180, 20)),
    ("Rose fluo", (255, 40, 160)),
    ("Orange", (255, 120, 0)),
    ("Violet", (120, 40, 200)),
    ("Cyan", (0, 200, 220)),
    ("Blanc", (240, 240, 240)),
    ("Noir", (10, 10, 10)),
];
const COLOUR_NAMES: &[&str] = &["Rouge", "Bleu", "Vert", "Jaune or", "Rose fluo", "Orange", "Violet", "Cyan", "Blanc", "Noir"];

pub fn def(o: O) -> Def {
    use h::*;
    use O::*;
    let t = K::Tog;
    let a = K::Act;
    match o {
        SubWanted => d("Recherche et police", "Indice de recherche, jamais recherché, police.", K::Sub(P_WANTED), &[]),
        SubProofs => d("Immunités aux dégâts", "Mêlée, véhicules, électricité, noyade, ou tout à la fois.", K::Sub(P_PROOFS), &[]),
        SubSuper => d("Super-pouvoirs et échelle", "Super saut, super course, no-clip, télékinésie, champ de force.", K::Sub(P_SUPER), &[]),
        SubActions => d("Actions du joueur", "Nettoyer, mains en l'air, se mettre à couvert, débloquer.", K::Sub(P_ACTIONS), &[]),
        FirstPerson => d("Mode première personne", "La vraie vue 1re personne du jeu (commande du jeu).", t, &[crate::extras::n::SET_VIEW_MODE_FIRST_PERSON]),
        KeepHealth => d("Santé toujours pleine", "Remet ta santé au maximum dès qu'elle baisse.", t, &[]),
        Armour => d("Armure pleine", "Donne une armure complète.", a, &[]),
        MaxHealth => d("Santé max (200) et soin", "Monte la santé maximale à 200 (la limite du jeu) et soigne.", a, &[]),
        HealthRegen => d("Régénération de la santé", "Vitesse à laquelle ta santé remonte seule.", K::Val(spec(0, 200, 5, 10, Show::Tenth("x"))), &[SET_PLAYER_HEALTH_RECHARGE_MULTIPLIER, GET_PLAYER_INDEX]),
        Invisible => d("Invisibilité", "Ton personnage n'est plus visible.", t, &[SET_ENTITY_VISIBLE]),
        Opacity => d("Opacité du joueur", "255 : opaque ; plus bas, transparent.", K::Val(spec(0, 255, 15, 255, Show::Int(""))), &[]),
        IgnoredByAll => d("Ignoré par tout le monde", "Les gens ne réagissent plus à toi.", t, &[SET_EVERYONE_IGNORE_PLAYER]),
        NoDamage => d("Ne peut pas être blessé", "Aucun dégât, de rien.", t, &[SET_ENTITY_CAN_BE_DAMAGED]),
        Freeze => d("Figer la position", "Tu restes sur place.", t, &[crate::extras::n::FREEZE_ENTITY_POSITION]),
        NoGravity => d("Sans gravité", "Ton personnage ne tombe plus.", t, &[SET_PED_GRAVITY]),
        NoCollision => d("Sans collision", "Tu traverses les murs et les objets.", t, &[crate::extras::n::SET_ENTITY_COLLISION]),
        InfiniteBreath => d("Ne jamais se noyer / Souffle infini", "Plus de limite de temps sous l'eau.", t, &[SET_PED_MAX_TIME_UNDERWATER, SET_PED_MAX_TIME_IN_WATER]),
        Sweat => d("Transpiration", "La sueur sur ton personnage.", K::Val(spec(0, 100, 10, 0, Show::Int(" %"))), &[SET_PED_SWEAT]),
        Accuracy => d("Précision", "Ta précision au tir.", K::Val(spec(0, 100, 10, 100, Show::Int(" %"))), &[]),
        FocusInfinite => d("Oeil de lynx / Focus infini", "Garde la capacité spéciale chargée.", t, &[VI_CHARGE_SPECIAL_ABILITY]),
        FocusCharge => d("Recharger la capacité spéciale", "Remplit la jauge de capacité spéciale.", a, &[VI_CHARGE_SPECIAL_ABILITY]),
        AutoWalk => d("Marche automatique", "Ton personnage avance tout seul.", t, &[SIMULATE_PLAYER_INPUT_GAIT, GET_PLAYER_INDEX]),
        NeverWanted => d("Jamais recherché", "Aucun indice de recherche ; la police ignore tes crimes.", t, &[]),
        ClearWanted => d("Effacer l'indice de recherche", "Retire les étoiles maintenant.", a, &[]),
        WantedLevel => d("Indice de recherche (0-5)", "Gauche / droite pour choisir, Entrée pour appliquer.", K::Val(spec(0, 5, 1, 0, Show::Int(" étoile(s)"))), &[]),
        MaxWanted => d("Indice maximal", "Le plus haut niveau que la police peut atteindre.", K::Val(spec(0, 6, 1, 5, Show::Int(""))), &[SET_MAX_WANTED_LEVEL]),
        PoliceIgnore => d("Ignoré par la police", "La police ne te poursuit plus.", t, &[]),
        WantedOff => d("Désactiver le système de recherche", "L'indice reste à zéro tant que c'est actif.", t, &[DISABLE_PLAYER_WANTED_LEVEL]),
        AllProofs => d("Immunité totale", "Insensible à tous les types de dégâts.", t, &[]),
        ProofMelee => d("Anti-mêlée", "Les coups ne te font rien.", t, &[]),
        ProofVehicle => d("Anti-collision", "Les véhicules ne te blessent plus.", t, &[]),
        ProofElectric => d("Anti-électricité", "Taser et clôtures électriques sans effet.", t, &[]),
        ProofDrowning => d("Anti-noyade", "La noyade ne te blesse plus.", t, &[]),
        SuperJump => d("Super saut", "Saute bien plus haut (touche de saut à pied).", t, &[]),
        SuperRun => d("Super course", "Court à la vitesse maximale que le jeu accepte.", t, &[SET_PED_MOVE_RATE_OVERRIDE]),
        MoveRate => d("Vitesse de déplacement", "Multiplicateur de vitesse de marche et de course (le jeu plafonne à 1,15).", K::Val(spec(20, 115, 5, 100, Show::Hundredth("x"))), &[SET_PED_MOVE_RATE_OVERRIDE]),
        Noclip => d("No-clip", "Vole à travers les murs vers où regarde la caméra. Sprint : plus vite. Saut : monter. Accroupi : descendre.", t, &[]),
        Telekinesis => d("Télékinésie", "Vise une cible, E (ou croix droite) pour la saisir ; tire pour la lancer, relâche la visée pour la lâcher.", t, &[crate::extras::n::SET_ENTITY_COLLISION]),
        ForceField => d("Champ de force", "Repousse les gens et les véhicules qui s'approchent.", t, &[]),
        Skyfall => d("Lancement Skyfall", "Te propulse haut dans le ciel.", a, &[]),
        GroundSlam => d("Frappe au sol", "Une onde de choc qui projette tout ce qui est autour.", a, &[]),
        Clean => d("Nettoyer le joueur", "Enlève sang, saleté et eau.", a, &[CLEAR_PED_BLOOD_DAMAGE, CLEAR_PED_WETNESS]),
        HandsUp => d("Mains en l'air / Reddition", "Ton personnage lève les mains (10 s).", a, &[TASK_HANDS_UP]),
        Cower => d("Se mettre à couvert", "Ton personnage se recroqueville (10 s).", a, &[TASK_COWER]),
        StopTasks => d("Effacer les tâches (débloquer)", "Arrête l'action en cours.", a, &[]),
        Suicide => d("Suicide", "Ton personnage meurt.", a, &[]),
        ExtinguishMe => d("Éteindre le feu sur soi", "Éteint le feu sur toi et autour.", a, &[]),
        Hop => d("Sauter maintenant", "Un petit bond.", a, &[]),
        SubCharacter => d("Personnage", "Jason, Lucia, Mandy, personnes sauvegardées, vêtements pièce par pièce.", K::Sub(crate::CHARACTER), &[]),
        SubSkins => d("Jouer n'importe quel PNJ", "Les modèles de personnes du jeu, par nom (tape pour filtrer).", K::Sub(P_SKINS), &[]),
        SubAnimals => d("Jouer en animal", "Les animaux du jeu.", K::Sub(P_ANIMALS), &[]),
        BecomeNearest => d("Devenir le PNJ le plus proche", "Prend le modèle et la tenue de la personne la plus proche.", a, &[]),
        RandomSkin => d("Personnage aléatoire", "Un modèle de personne au hasard.", a, &[]),
        TakeNearestOutfit => d("Prendre la tenue du PNJ (1 clic)", "Copie la tenue de la personne la plus proche sur toi.", a, &[]),
        StripNearby => d("Déshabiller les PNJ proches", "Retire les vêtements des gens autour (15 m).", a, &[]),
        SubOutfits => d("Tenues sauvegardées", "Tes tenues enregistrées.", K::Sub(P_OUTFITS), &[]),
        SaveOutfit => d("Sauvegarder la tenue actuelle", "Enregistre ce que tu portes.", a, &[]),
        RestoreModel => d("Restaurer le personnage d'origine", "Revient à ton propre personnage.", a, &[]),
        SubDoors => d("Portières, capot et coffre", "Ouvrir, fermer, arracher.", K::Sub(P_DOORS), &[]),
        SubLights => d("Phares et verrouillage", "Phares, feux de route, warnings, lumière intérieure, serrures.", K::Sub(P_LIGHTS), &[]),
        SubStunts => d("Cascades et propulsions", "Sauts, catapultages, boosts.", K::Sub(P_STUNTS), &[]),
        SubAutopilot => d("Pilote automatique", "Le jeu conduit pour toi.", K::Sub(P_AUTOPILOT), &[]),
        Wash => d("Lavage instantané", "Enlève la saleté du véhicule.", a, &[]),
        AutoRepair => d("Réparation automatique", "Répare le véhicule dès qu'il est abîmé.", t, &[GET_VEHICLE_BODY_HEALTH, GET_VEHICLE_ENGINE_HEALTH]),
        Indestructible => d("Indestructible", "Invincible, renforcé, pneus increvables, sans dégâts visibles.", t, &[SET_VEHICLE_STRONG, SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED]),
        BulletproofTyres => d("Pneus pare-balles", "Les pneus ne crèvent plus.", t, &[]),
        BurstTyres => d("Crever les pneus", "Crève tous les pneus.", a, &[]),
        FixTyres => d("Réparer les pneus", "Répare tous les pneus.", a, &[]),
        Seatbelt => d("Ceinture de sécurité", "Tu ne tombes plus de moto et ne passes plus par le pare-brise.", t, &[SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE]),
        VehNoGravity => d("Véhicule sans gravité", "Le véhicule flotte.", t, &[SET_VEHICLE_GRAVITY]),
        VehInvisible => d("Véhicule invisible", "Le véhicule n'est plus visible.", t, &[SET_ENTITY_VISIBLE]),
        VehOpacity => d("Opacité du véhicule", "255 : opaque.", K::Val(spec(0, 255, 15, 255, Show::Int(""))), &[SET_ENTITY_ALPHA]),
        StopDead => d("Arrêt complet instantané", "Le véhicule s'arrête net.", a, &[SET_VEHICLE_FORWARD_SPEED]),
        BoostSpeed => d("Vitesse du boost", "La vitesse que donne Boost (m/s).", K::Val(spec(10, 150, 5, 50, Show::Int(" m/s"))), &[]),
        PowerPercent => d("Multiplicateur moteur", "Puissance et vitesse de pointe en plus (%).", K::Val(spec(0, 300, 25, 0, Show::Int(" %"))), &[]),
        MaxSpeed => d("Limite de vitesse", "0 : débridé.", K::Val(spec(0, 100, 5, 0, Show::Int(" m/s"))), &[SET_ENTITY_MAX_SPEED]),
        Burnout => d("Burnout", "Le véhicule reste sur place : accélère pour faire patiner les roues.", t, &[]),
        Handbrake => d("Frein à main", "Serre le frein à main.", t, &[SET_VEHICLE_HANDBRAKE]),
        Claim => d("Rendre le véhicule personnel", "Marqué comme à toi, plus volé.", a, &[SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER, SET_VEHICLE_IS_STOLEN]),
        ExplodeVeh => d("Faire exploser", "Fait exploser le véhicule.", a, &[EXPLODE_VEHICLE]),
        DeleteVeh => d("Supprimer le véhicule", "Te sort et supprime le véhicule.", a, &[]),
        ExtinguishVeh => d("Éteindre le feu du véhicule", "Éteint le véhicule.", a, &[]),
        EnterNearest => d("Dans le véhicule le plus proche", "Te met au volant du véhicule le plus proche.", a, &[]),
        RandomPreset => d("Mods et peinture aléatoires", "Un préréglage d'usine au hasard pour ce véhicule.", a, &[crate::extras::n::GET_POSSIBLE_PRESETS_FOR_VEHICLE, crate::extras::n::APPLY_VEHICLE_PRESET_BY_HASH]),
        HornBoost => d("Boost klaxon", "Le klaxon propulse le véhicule.", t, &[SET_VEHICLE_FORWARD_SPEED]),
        Tint => d("Teinte de couleur (expérimental)", "Gauche / droite puis Entrée : teinte RVB du véhicule (le jeu peut l'ignorer sur certains modèles).", K::Val(names(0, COLOUR_NAMES)), &[]),
        DoorsOpen => d("Ouvrir toutes les portières", "Portières, capot et coffre.", a, &[SET_VEHICLE_DOOR_OPEN]),
        DoorsShut => d("Fermer toutes les portières", "Ferme tout.", a, &[SET_VEHICLE_DOORS_SHUT]),
        DoorsBreak => d("Arracher toutes les portières", "Les portières tombent.", a, &[SET_VEHICLE_DOOR_BROKEN]),
        Door0 | Door1 | Door2 | Door3 | Door4 | Door5 => d("", "Ouvre ou ferme cette portière.", t, &[SET_VEHICLE_DOOR_OPEN, SET_VEHICLE_DOOR_SHUT]),
        Lights => d("Phares", "Normal, éteints ou allumés.", K::Val(names(0, &["Normal", "Éteints", "Allumés"])), &[SET_VEHICLE_LIGHTS]),
        FullBeam => d("Feux de route", "Pleins phares.", t, &[SET_VEHICLE_FULLBEAM]),
        Hazards => d("Feux de détresse", "Les deux clignotants.", t, &[SET_VEHICLE_INDICATOR_LIGHTS]),
        InteriorLight => d("Lumière intérieure", "Le plafonnier.", t, &[SET_VEHICLE_INTERIORLIGHT]),
        Locks => d("Verrouillage", "Gauche / droite puis Entrée.", K::Val(names(1, &["Aucun", "Déverrouillé", "Verrouillé", "Verrouillé pour le joueur", "Verrouillé (joueur dedans)"])), &[SET_VEHICLE_DOORS_LOCKED]),
        StuntHop => d("Saut du véhicule (+10,5 m/s)", "Un bond vers le haut.", a, &[]),
        StuntSky => d("Cascade : catapultage aérien (+22 m/s)", "Projeté haut dans les airs.", a, &[]),
        StuntReverse => d("Cascade : marche arrière choc (-26 m/s)", "Projeté en arrière.", a, &[SET_VEHICLE_FORWARD_SPEED]),
        StuntNitro => d("Cascade : boost nitro avant", "Projeté en avant à 60 m/s.", a, &[SET_VEHICLE_FORWARD_SPEED]),
        StuntBarrel => d("Cascade : tonneau latéral", "Un coup sur le côté qui fait tourner le véhicule.", a, &[]),
        StuntLaunch => d("Propulser vers le haut (+25 m/s)", "Envoie le véhicule en l'air.", a, &[]),
        CarJump => d("Saut de voiture (Espace)", "Espace au volant : la voiture saute.", t, &[]),
        PilotWaypoint => d("Pilote auto : conduire au repère", "Le jeu conduit jusqu'au repère de la carte.", a, &[]),
        PilotCruise => d("Pilote auto : balade", "Le jeu conduit au hasard dans la ville.", a, &[]),
        PilotStop => d("Pilote auto : arrêter", "Reprends le volant.", a, &[]),
        PilotSpeed => d("Vitesse du pilote automatique", "Vitesse visée.", K::Val(spec(10, 85, 5, 25, Show::Int(" m/s"))), &[]),
        SubAllVehicles => d("Tous les véhicules", "Chaque véhicule du jeu, par nom (tape pour filtrer).", K::Sub(crate::SPAWN), &[]),
        SpawnInside => d("Apparaître dans le véhicule", "Te met au volant du véhicule créé.", t, &[]),
        SpawnInvincible => d("Entités invincibles", "Les véhicules créés sont invincibles.", t, &[]),
        DeletePrevious => d("Supprimer le précédent", "Le véhicule créé avant disparaît.", t, &[]),
        SpawnLast => d("Réapparaître dernier véhicule", "Le dernier modèle créé.", a, &[]),
        SpawnRandom => d("Véhicule aléatoire", "Un modèle au hasard.", a, &[]),
        SpawnByHash => d("Hash de modèle 64 bits", "Tape un hash (0x...) pour créer ce modèle.", a, &[]),
        WarpLast => d("Dans la dernière voiture générée", "Te remet au volant du dernier véhicule créé.", a, &[]),
        SubGive => d("Donner une arme", "Chaque arme que tu peux porter.", K::Sub(crate::WEAPONS), &[]),
        SubFunGuns => d("Armes spéciales", "Balles explosives, incendiaires, téléportation, foudre, gel, frappe aérienne...", K::Sub(crate::extras::GUNS), &[]),
        SubLoadouts => d("Kits d'armes", "Les collections d'armes du jeu (remplacent ce que tu portes).", K::Sub(P_LOADOUTS), &[GIVE_WEAPON_COLLECTION_TO_PED]),
        NoReload => d("Sans rechargement", "Le chargeur ne se vide jamais.", t, &[SET_PED_INFINITE_AMMO_CLIP]),
        RefillAmmo => d("Recharger toutes les munitions", "Chaque type de munitions au maximum.", a, &[SET_PED_AMMO_BY_TYPE]),
        KeepAmmoFull => d("Munitions toujours pleines", "Recharge sans cesse.", t, &[SET_PED_AMMO_BY_TYPE]),
        AllWeapons => d("Toutes les armes", "Donne chaque arme que tu peux porter.", a, &[]),
        RandomWeapon => d("Donner une arme aléatoire", "Une arme au hasard.", a, &[]),
        RemoveWeapons => d("Retirer toutes les armes", "Vide ton inventaire d'armes.", a, &[]),
        DropWeapon => d("Lâcher l'arme", "Lâche l'arme en main.", a, &[]),
        Holster => d("Ranger l'arme", "Range l'arme en main.", a, &[]),
        HideWeapons => d("Cacher les armes portées", "Les armes ne se voient plus sur toi.", t, &[HIDE_PED_WEAPONS]),
        PerfectAim => d("Sans recul et précision parfaite", "Précision au maximum en permanence.", t, &[]),
        GunExplosion => d("Type d'explosion (arme personnalisée)", "L'explosion de l'arme spéciale « Explosion personnalisée ».", K::Val(names(0, EXPLOSION_NAMES)), &[]),
        TpWaypoint => d("TP au repère", "Te téléporte au repère de la carte.", a, &[]),
        ClearWaypoint => d("Effacer le repère actif", "Retire le repère de la carte.", a, &[]),
        Waypoint120 => d("Poser un repère devant (+120 m)", "Un repère 120 m devant toi.", a, &[]),
        Waypoint500 => d("Poser un repère devant (+500 m)", "Un repère 500 m devant toi.", a, &[]),
        Step => d("Pas de téléportation", "La distance d'Avancer, Monter, Descendre.", K::Val(spec(1, 500, 1, 5, Show::Int(" m"))), &[]),
        TpForward => d("Avancer", "Te téléporte devant toi.", a, &[]),
        TpUp => d("Monter", "Te téléporte plus haut.", a, &[]),
        TpDown => d("Descendre", "Te téléporte plus bas.", a, &[]),
        TpCoords => d("Entrer des coordonnées X, Y, Z", "Tape « x, y, z » pour t'y téléporter.", a, &[]),
        ShowCoords => d("Afficher ma position", "Tes coordonnées et ton cap.", a, &[]),
        SubSaved => d("Lieux sauvegardés", "Tes positions enregistrées.", K::Sub(P_SAVED), &[]),
        SaveHere => d("Sauvegarder un signet de téléportation", "Enregistre ta position sous un nom.", a, &[]),
        Sky180 => d("Lancement aérien (+180 m)", "Te place 180 m plus haut.", a, &[]),
        Sky500 => d("Lancement haute altitude (500 m)", "Te place 500 m plus haut.", a, &[]),
        Sky800 => d("Saut au-dessus des îles (800 m)", "Te place 800 m plus haut.", a, &[]),
        Sky1200 => d("Saut stratosphérique (1200 m)", "Te place 1 200 m plus haut.", a, &[]),
        TpNearestVeh => d("Au véhicule le plus proche", "Te met dans le véhicule le plus proche.", a, &[]),
        TpLastVeh => d("Au dernier véhicule généré", "Te remet dans le dernier véhicule créé.", a, &[]),
        TpSecond => d("Au second personnage", "Te téléporte près de l'autre protagoniste.", a, &[VI_GET_SECONDARY_PLAYER_PED]),
        BringSecond => d("Amener le second personnage", "L'autre protagoniste vient devant toi.", a, &[VI_GET_SECONDARY_PLAYER_PED]),
        AutoTpWaypoint => d("Téléportation auto au repère", "Chaque nouveau repère t'y téléporte.", t, &[]),
        Dawn => d("Aube (06:00)", "", a, &[]),
        Morning => d("Matin (09:00)", "", a, &[]),
        Noon => d("Midi (12:00)", "", a, &[]),
        Afternoon => d("Après-midi (16:00)", "", a, &[]),
        Dusk => d("Crépuscule (19:30)", "", a, &[]),
        Midnight => d("Minuit (00:00)", "", a, &[]),
        Hour => d("Heure", "Gauche / droite : change l'heure.", K::Val(spec(0, 23, 1, 12, Show::Int(" h"))), &[]),
        Minute => d("Minute", "Gauche / droite : change les minutes.", K::Val(spec(0, 55, 5, 0, Show::Int(" min"))), &[]),
        PlusHour => d("Avancer d'une heure", "", a, &[]),
        MinusHour => d("Reculer d'une heure", "", a, &[]),
        FreezeClock => d("Mettre l'horloge en pause", "L'heure ne bouge plus.", t, &[]),
        SyncClock => d("Synchroniser avec le système", "L'heure du jeu suit celle de ton PC.", t, &[]),
        DaySpeed => d("Vitesse du cycle journalier", "Durée d'une minute du jeu.", K::Val(names(0, &["Normale", "Lente (15 s/min)", "Rapide (1 s/min)", "Accélérée (150 ms/min)", "Temps réel (60 s/min)"])), &[]),
        GameSpeed => d("Vitesse du jeu", "Ralenti ou accéléré (1,00 : normal).", K::Val(spec(5, 300, 5, 100, Show::Hundredth("x"))), &[SET_TIME_SCALE]),
        SlowMo => d("Ralenti", "Tout au ralenti (0,3).", t, &[]),
        BulletTime => d("Ralenti en visant", "Le temps ralentit quand tu vises.", t, &[]),
        FreezeWorld => d("Figer le monde (mode photo)", "Tout s'arrête ; le menu reste utilisable.", t, &[SET_TIME_SCALE]),
        SubWeatherTypes => d("Types de météo", "Chaque météo du jeu.", K::Sub(crate::WEATHER), &[]),
        WeatherNatural => d("Météo naturelle", "La météo change seule.", a, &[]),
        WeatherRandom => d("Météo et vent aléatoires", "Une météo au hasard.", a, &[SET_RANDOM_WEATHER_TYPE]),
        WeatherCycle => d("Changer la météo régulièrement", "Une météo au hasard à intervalle fixe.", t, &[SET_RANDOM_WEATHER_TYPE]),
        CycleMinutes => d("Intervalle du changement", "Minutes réelles entre deux changements.", K::Val(spec(1, 60, 1, 5, Show::Int(" min"))), &[]),
        Rain => d("Pluie", "0 : selon la météo.", K::Val(spec(0, 10, 1, 0, Show::Tenth(""))), &[]),
        Snow => d("Neige", "0 : selon la météo.", K::Val(spec(0, 10, 1, 0, Show::Tenth(""))), &[]),
        Lightning => d("Éclair", "Un éclair maintenant.", a, &[]),
        SnowOn => d("Activer la neige", "Neige au maximum.", a, &[]),
        SnowOff => d("Effacer la neige", "Plus de neige.", a, &[]),
        Traffic => d("Densité du trafic", "1,0 : normal.", K::Val(spec(0, 30, 1, 10, Show::Tenth("x"))), &[]),
        PedDensity => d("Densité des PNJ", "1,0 : normal.", K::Val(spec(0, 30, 1, 10, Show::Tenth("x"))), &[SET_PED_DENSITY_MULTIPLIER_THIS_FRAME, SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME]),
        Parked => d("Véhicules garés", "1,0 : normal.", K::Val(spec(0, 30, 1, 10, Show::Tenth("x"))), &[]),
        NoCops => d("Pas de police aléatoire", "Plus de patrouilles de police au hasard.", t, &[SET_CREATE_RANDOM_COPS]),
        NoTrains => d("Pas de trains", "", t, &[SET_RANDOM_TRAINS]),
        NoBoats => d("Pas de bateaux", "", t, &[SET_RANDOM_BOATS]),
        Flee => d("Tout le monde fuit", "Les passants fuient devant toi.", t, &[SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME]),
        SubNearby => d("PNJ et véhicules proches", "Figer, faire exploser, propulser, armer, émeute...", K::Sub(P_NEARBY), &[]),
        ExplosionType => d("Type d'explosion", "Pour « Déclencher une explosion devant ».", K::Val(names(0, EXPLOSION_NAMES)), &[]),
        ExplosionAhead => d("Déclencher une explosion devant", "12 m devant toi.", a, &[]),
        AntiGravity => d("Trafic anti-gravité", "Les véhicules autour flottent.", t, &[SET_VEHICLE_GRAVITY]),
        AutoMissions => d("Passer les cinématiques automatiquement", "Chaque cinématique est passée dès qu'elle commence. Pour une mission : Passer la mission.", t, &[]),
        AllMissions => d("Faire toutes les missions (en boucle)", "Te téléporte à chaque mission de la carte, la réussit, puis passe à la suivante, jusqu'à ce que tu coupes.", t, &[]),
        Gang => d("Mon gang", "Trois hommes armés te suivent, montent dans ta voiture et se battent avec toi.", t, &[]),
        Panic => d("Bouton panique", "Plus de recherche, vie au maximum, voiture réparée et retour à la planque. Touche F3.", a, &[]),
        WaterDrive => d("Rouler sur l'eau", "Ta voiture flotte et avance sur la mer : accélère pour avancer, gauche/droite pour tourner.", t, &[]),
        Speedometer => d("Compteur de vitesse", "Un compteur en bas de l'écran quand tu conduis.", t, &[]),
        CorpseRain => d("Pluie de cadavres riches", "Des corps tombent du ciel autour de toi, avec 10 000 $ chacun : marche dessus pour les ramasser.", t, &[]),
        BagRain => d("Pluie de sacs de billets", "De vrais sacs de billets tombent autour de toi : marche dessus pour remplir ton portefeuille au maximum.", t, &[]),
        BigWallet => d("Portefeuille illimité", "Tu peux garder jusqu'à 999 999 999 $ sur toi au lieu de 20 000 $.", t, &[]),
        SkipStep => d("Passer l'étape de la mission", "Touche F2. Ton perso meurt exprès : sur l'écran d'échec, choisis « Passer le checkpoint ».", a, &[]),
        Meteors => d("Mode pluie de météores", "Des explosions tombent au hasard autour de toi.", t, &[]),
        StopFires => d("Éteindre les feux proches", "Tous les feux à 60 m.", a, &[]),
        KillPeds => d("Tuer les PNJ proches", "Dans un rayon de 50 m.", a, &[]),
        FreezePeds => d("Figer les PNJ proches (60 m)", "", a, &[crate::extras::n::FREEZE_ENTITY_POSITION]),
        UnfreezePeds => d("Dégeler les PNJ proches (60 m)", "", a, &[crate::extras::n::FREEZE_ENTITY_POSITION]),
        FreezeVehs => d("Figer les véhicules proches (60 m)", "", a, &[crate::extras::n::FREEZE_ENTITY_POSITION]),
        UnfreezeVehs => d("Dégeler les véhicules proches (60 m)", "", a, &[crate::extras::n::FREEZE_ENTITY_POSITION]),
        ExplodeVehs => d("Faire exploser les véhicules proches", "", a, &[EXPLODE_VEHICLE]),
        RepairVehs => d("Réparer les véhicules proches", "", a, &[]),
        LaunchVehs => d("Propulser les véhicules proches", "Car-mageddon.", a, &[]),
        LaunchPeds => d("Propulser les PNJ proches dans les airs", "", a, &[]),
        Riot => d("Mode émeute (bagarre générale)", "Les gens autour se battent entre eux.", t, &[]),
        Surrender => d("Faire capituler les PNJ proches", "Ils lèvent les mains.", a, &[TASK_HANDS_UP]),
        ArmPeds => d("Armer les PNJ proches", "Une arme au hasard pour chacun.", a, &[]),
        DisarmPeds => d("Désarmer les PNJ proches", "", a, &[]),
        Bodyguard => d("Invoquer un garde du corps armé", "Il te suit et te défend.", a, &[]),
        Hitman => d("Invoquer un tueur à gages armé", "Il t'attaque.", a, &[]),
        Recruit => d("Recruter le PNJ le plus proche", "Devient ton garde du corps.", a, &[]),
        CloneDefender => d("Cloner le joueur (allié défenseur)", "Un double de toi qui te protège.", a, &[]),
        CloneAttacker => d("Cloner le joueur (attaquant hostile)", "Un double de toi qui t'attaque.", a, &[]),
        DismissDefenders => d("Renvoyer tous les défenseurs", "Supprime tes gardes du corps.", a, &[]),
        DismissAttackers => d("Renvoyer tous les assaillants", "Supprime les attaquants.", a, &[]),
        DefendersInvincible => d("Invincibilité des défenseurs", "Tes gardes du corps ne meurent pas.", t, &[SET_ENTITY_INVINCIBLE]),
        OrderFollow => d("Ordre : se regrouper et me suivre", "", a, &[]),
        OrderAttack => d("Ordre : attaquer la menace la plus proche", "", a, &[]),
        OrderHold => d("Ordre : tenir la position", "", a, &[]),
        OrderHandsUp => d("Ordre : mains en l'air", "", a, &[TASK_HANDS_UP]),
        SubPedList => d("Générateur de PNJ", "Chaque modèle de personne, par nom (tape pour filtrer).", K::Sub(P_PED_LIST), &[]),
        SpawnRole => d("Rôle des PNJ générés", "Neutre, garde du corps ou attaquant.", K::Val(names(0, &["Neutre", "Garde du corps", "Attaquant"])), &[]),
        RandomPed => d("PNJ aléatoire", "Fait apparaître une personne au hasard.", a, &[]),
        Cash1k => d("Ajouter 1 000 $", "Argent liquide (Mode Histoire).", a, &[]),
        Cash10k => d("Ajouter 10 000 $", "", a, &[]),
        Cash100k => d("Ajouter 100 000 $", "", a, &[]),
        Cash1m => d("Ajouter 1 000 000 $", "", a, &[]),
        MoneyRain => d("Pluie d'argent", "Ton portefeuille reçoit 1 000 $ chaque seconde. Les billets visibles dépendent du jeu.", t, &[]),
        SubCamera => d("Première personne et caméra", "Vue 1re personne, caméra libre, secousses.", K::Sub(P_CAMERA), &[]),
        SubFilters => d("Filtres d'écran", "Néon, noir et blanc, vision nocturne...", K::Sub(P_FILTERS), &[]),
        SubHud => d("Options HUD", "Coordonnées, compteur de vitesse, horloge, FPS, boussole.", K::Sub(P_HUD), &[]),
        SubRadio => d("Radio", "", K::Sub(P_RADIO), &[]),
        Inspect => d("Inspecter les alentours", "Écrit les gens, véhicules et objets proches dans yasmani.log.", a, &[]),
        Look => d("Qu'est-ce que je regarde ?", "Ce qui est droit devant toi.", a, &[]),
        LogPosition => d("Noter ma position", "Écrit ta position dans yasmani.log.", a, &[]),
        FreeCam => d("Caméra libre (vol)", "Une caméra qui vole : stick gauche / ZQSD, saut monte, accroupi descend, sprint plus vite.", t, &[]),
        FreeCamSpeed => d("Vitesse de vol", "Vitesse de la caméra libre.", K::Val(spec(1, 100, 1, 10, Show::Int(" m/s"))), &[]),
        FreeCamFov => d("FOV de la caméra libre", "Champ de vision.", K::Val(spec(10, 120, 5, 50, Show::Int("°"))), &[]),
        ShakeAmp => d("Secousse de caméra", "Amplitude de la secousse en cours.", K::Val(spec(0, 50, 5, 10, Show::Tenth(""))), &[]),
        StopShake => d("Arrêter la secousse", "", a, &[]),
        NoShake => d("Pas de secousse de caméra", "Coupe les secousses en permanence.", t, &[]),
        Filter => d("Filtre de couleur", "Gauche / droite puis Entrée.", K::Val(names(0, FILTER_NAMES)), &[]),
        FilterStrength => d("Intensité du filtre", "", K::Val(spec(0, 20, 1, 10, Show::Tenth("x"))), &[]),
        ClearFx => d("Effacer les effets d'écran", "Retire filtres et effets.", a, &[ANIMPOSTFX_STOP_ALL]),
        NightVision => d("Vision nocturne (NVG)", "Le filtre de vision nocturne du jeu.", t, &[]),
        HudCoords => d("Afficher les coordonnées", "X, Y, Z et cap en haut de l'écran.", t, &[]),
        HudSpeed => d("Compteur de vitesse", "La vitesse du véhicule.", t, &[]),
        SpeedUnit => d("Unité de vitesse", "", K::Val(names(0, &["km/h", "mph"])), &[]),
        HudClock => d("Horloge", "L'heure du jeu.", t, &[]),
        HudFps => d("Compteur FPS", "Images par seconde.", t, &[]),
        HudCompass => d("Boussole", "N / E / S / O.", t, &[]),
        RadioNext => d("Station suivante", "", a, &[SKIP_RADIO_FORWARD]),
        Sounds => d("Sons du menu", "Les sons du jeu quand tu choisis une ligne ou reviens.", t, &[]),
        SubKeys => d("Raccourcis personnalisés", "Une touche pour chaque action, menu fermé.", K::Sub(P_KEYS), &[]),
        ClearKeys => d("Effacer tous les raccourcis", "", a, &[]),
        ClearFavourites => d("Effacer tous les favoris", "", a, &[]),
        ResetAll => d("Tout remettre par défaut", "Désactive toutes les options de ce menu.", a, &[]),
        About => d("Version de Yasmani", "", a, &[]),
        KbNoclip => d("No-clip", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbGod => d("Invincibilité", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbWaypoint => d("TP au repère", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbRepair => d("Réparer le véhicule", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbClean => d("Nettoyer le joueur", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbClearWanted => d("Effacer l'indice de recherche", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbSuperJump => d("Super saut", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbTelekinesis => d("Télékinésie", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbSpawnLast => d("Réapparaître dernier véhicule", "", K::Val(names(0, KEY_NAMES)), &[]),
        KbRagdoll => d("Chute (ragdoll)", "", K::Val(names(0, KEY_NAMES)), &[]),
        _ => crate::plus::def(o),
    }
}

pub(crate) fn label(o: O) -> String {
    match o {
        O::Door0 | O::Door1 | O::Door2 | O::Door3 | O::Door4 | O::Door5 => {
            String::from(DOOR_NAMES[o as usize - O::Door0 as usize])
        }
        _ => String::from(def(o).label),
    }
}

fn show(s: Spec, v: i32) -> String {
    match s.show {
        Show::Int(u) => format!("{v}{u}"),
        Show::Tenth(u) => format!("{}{}{u}", v / 10, if v % 10 != 0 { format!(",{}", (v % 10).abs()) } else { String::new() }),
        Show::Hundredth(u) => format!("{},{:02}{u}", v / 100, (v % 100).abs()),
        Show::Names(n) => String::from(n.get(v as usize).copied().unwrap_or("?")),
    }
}

pub(crate) fn available(g: &Game<'_>, o: O) -> bool {
    def(o).needs.iter().all(|&n| has(g, n)) && crate::plus::ready(g, o)
}

/// The row of option `o`, showing its state.
pub fn row(g: &Game<'_>, o: O) -> Row {
    let df = def(o);
    let mut r = match df.kind {
        K::Act => Row::action(label(o)),
        K::Sub(_) => Row::submenu(label(o)),
        K::Tog => Row::toggle(label(o), state(g, o)),
        K::Val(s) => Row::action(label(o)).detail(format!("« {} »", show(s, val(o)))),
    };
    r = r.description(df.help);
    if !available(g, o) {
        r = r.detail(UNAVAILABLE);
    }
    r
}

/// A toggle's state: read from the game where it can be, else what the trainer set.
pub(crate) fn state(g: &Game<'_>, o: O) -> bool {
    match o {
        O::Noclip => crate::NOCLIP_ON.load(Relaxed),
        O::Telekinesis => crate::extras::TK_ON.load(Relaxed),
        O::FreezeClock => g.is_clock_frozen(),
        O::SlowMo => g.slow_motion().is_some() && !on(O::BulletTime),
        O::Sounds => yasmani::menu::SOUNDS.load(Relaxed),
        O::Door0 | O::Door1 | O::Door2 | O::Door3 | O::Door4 | O::Door5 => {
            let i = o as usize - O::Door0 as usize;
            my_vehicle(g).and_then(|v| v.door_open_ratio(door(i)).ok()).is_some_and(|r| r > 0.1)
        }
        _ => crate::plus::state(g, o).unwrap_or_else(|| on(o)),
    }
}

fn door(i: usize) -> yasmani::Door {
    use yasmani::Door as D;
    [D::FrontLeft, D::FrontRight, D::RearLeft, D::RearRight, D::Hood, D::Trunk][i.min(5)]
}

/// `x, y, z` (commas or spaces).
fn parse_xyz(t: &str) -> Option<Vec3> {
    let f: Vec<f32> = t.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
    (f.len() == 3 && f.iter().all(|v| v.is_finite())).then(|| Vec3::new(f[0], f[1], f[2]))
}

// ---- Pages ---------------------------------------------------------------------------------------

pub const P_FAV: u32 = 100;
pub const P_SEARCH: u32 = 101;
pub const P_SETTINGS: u32 = 102;
pub const P_KEYS: u32 = 103;
pub const P_TELEPORT: u32 = 104;
pub const P_SAVED: u32 = 105;
pub const P_TIME: u32 = 106;
pub const P_WEATHER: u32 = 107;
pub const P_WANTED: u32 = 108;
pub const P_PROOFS: u32 = 109;
pub const P_SUPER: u32 = 110;
pub const P_ACTIONS: u32 = 111;
pub const P_LOOK: u32 = 112;
pub const P_SKINS: u32 = 113;
pub const P_ANIMALS: u32 = 114;
pub const P_OUTFITS: u32 = 115;
pub const P_DOORS: u32 = 116;
pub const P_LIGHTS: u32 = 117;
pub const P_STUNTS: u32 = 118;
pub const P_AUTOPILOT: u32 = 119;
pub const P_SPAWNER: u32 = 120;
pub const P_WEAPONS: u32 = 121;
pub const P_LOADOUTS: u32 = 122;
pub const P_NEARBY: u32 = 123;
pub const P_PEDS: u32 = 124;
pub const P_PED_LIST: u32 = 125;
pub const P_MISC: u32 = 126;
pub const P_CAMERA: u32 = 127;
pub const P_FILTERS: u32 = 128;
pub const P_HUD: u32 = 129;
pub const P_RADIO: u32 = 130;
pub const P_WATER: u32 = 131;
pub const P_GRAVITY: u32 = 132;
pub const P_VISUALS: u32 = 133;
pub const P_VOICE: u32 = 134;
pub const P_GYM: u32 = 135;
pub const P_ATTACH: u32 = 136;
pub const P_THEME: u32 = 137;
pub const P_CHAOS: u32 = 138;
pub const P_NEW: u32 = 139;

use O::*;

/// The options of a page (the whole page, or the rows appended after the trainer's own).
pub fn page_opts(id: u32) -> Option<(&'static str, &'static [O])> {
    Some(match id {
        crate::PLAYER => ("Joueur", &[
            SubWanted, SubProofs, SubSuper, SubActions, SubAnim, FirstPerson, KeepHealth, Armour, MaxHealth, HealthRegen, Invisible,
            Opacity, IgnoredByAll, NoDamage, Freeze, NoGravity, NoCollision, InfiniteBreath, Sweat, Accuracy, FocusInfinite,
            FocusCharge, AutoWalk,
        ]),
        P_WANTED => ("Recherche et police", &[NeverWanted, ClearWanted, WantedLevel, MaxWanted, PoliceIgnore, WantedOff]),
        P_PROOFS => ("Immunités aux dégâts", &[AllProofs, ProofMelee, ProofVehicle, ProofElectric, ProofDrowning]),
        P_SUPER => ("Super-pouvoirs et échelle", &[
            SuperJump, SuperRun, MoveRate, Noclip, Telekinesis, ForceField, Skyfall, GroundSlam, PlayerScale, ScaleBurst,
            BirdFlight, Grapple, SuperPunch, PlayerLowGravity, ZeroGFloat, Drunk, DrunkWarp, WobblyVision, BreatheFire, IgniteSelf,
        ]),
        P_ACTIONS => ("Actions du joueur", &[Clean, HandsUp, Cower, StopTasks, Hop, ExtinguishMe, Suicide]),
        P_LOOK => ("Apparence et garde-robe", &[
            SubCharacter, SubSkins, SubAnimals, SubWardrobe, SubBody, SubWalk, SubVoice, SubGym, BecomeNearest, RandomSkin,
            TakeNearestOutfit, ModelOutfitRandom, RandomNearbyOutfits, StripNearby, StripNearbyAuto, SubOutfits, SaveOutfit,
            RestoreModel, LockSkin,
        ]),
        P_VOICE => ("Voix et cris", &[VoiceType, VoiceNow, VoiceRandom, VoiceAuto, AnimalWarn, AnimalAttack]),
        P_GYM => ("Salle de sport et forme", &[GymRead, GymWeight, GymMuscle, GymCardio, GymFocus, GymMax]),
        crate::VEHICLE => ("Véhicule", &[
            SubDoors, SubLights, SubStunts, SubAutopilot, Wash, AutoRepair, Indestructible, BulletproofTyres, BurstTyres, FixTyres,
            Seatbelt, VehNoGravity, VehInvisible, VehOpacity, StopDead, BoostSpeed, PowerPercent, MaxSpeed, Burnout, Handbrake,
            HornBoost, Claim, SubLsc, RandomPreset, Tint, EnterNearest, ExtinguishVeh, ExplodeVeh, DeleteVeh, VehGravity,
            VehGravityReset, Siren, LightMult, InfiniteFuel, Refuel, FuelBurn, FuelShow, RandomPaint, VehWet, AutoTracker,
            DriveOnWater, VehGlide, VehFly, VehWeapons, PaintGun, AutoFlip, BulletproofInside, VehDirt, ExplodeLookedAt, TowAimed,
            FreezeVeh, KeepEngineOn, IgniteVehicle,
            TowRelease,
        ]),
        P_DOORS => ("Portières", &[DoorsOpen, DoorsShut, DoorsBreak, Door0, Door1, Door2, Door3, Door4, Door5]),
        P_LIGHTS => ("Phares et verrouillage", &[Lights, FullBeam, Hazards, InteriorLight, Locks]),
        P_STUNTS => ("Cascades", &[StuntHop, StuntSky, StuntReverse, StuntNitro, StuntBarrel, StuntLaunch, CarJump]),
        P_AUTOPILOT => ("Pilote automatique", &[PilotWaypoint, PilotCruise, PilotStop, PilotSpeed, PilotStyle]),
        P_SPAWNER => ("Générateur de véhicules", &[
            SubAllVehicles, SubClasses, SubSavedVeh, SpawnInside, SpawnInvincible, DeletePrevious, SpawnLast, SpawnRandom,
            SpawnByHash, WarpLast,
        ]),
        P_WEAPONS => ("Armes", &[
            SubGive, SubFunGuns, SubLoadouts, NoReload, RefillAmmo, KeepAmmoFull, AllWeapons, RandomWeapon, RemoveWeapons,
            DropWeapon, Holster, HideWeapons, PerfectAim, GunExplosion, NeverWear, CleanWeapon, WearA, WearB, WearC, RapidFire,
            RapidFireRate, Triggerbot, Tranquilizer, SlingshotGun, AttackerGun, BodyguardGun, ExplosiveMelee, BlackHole,
            OrbitalStrike, FireAtCrosshair, PropAboveCrosshair, SubWeaponGroups, SaveLoadout, EquipLoadout, RandomWeaponShot,
            ArmNearbyHeld,
        ]),
        P_TELEPORT => ("Téléportation et repères", &[
            TpWaypoint, ClearWaypoint, Waypoint120, Waypoint500, AutoTpWaypoint, SubSaved, SaveHere, TpCoords, ShowCoords, Step,
            TpForward, TpUp, TpDown, Sky180, Sky500, Sky800, Sky1200, PeakJump, TpNearestVeh, TpLastVeh, TpSecond, BringSecond,
            SubPlaces, PlaceWaypoint, TpNearestPlace, WaypointXY, TpLeft, TpRight, TpToSelected, TpToFreecam, TpDeepOcean, PortalA, PortalB,
            PortalClear, GeoFence, GeoFenceRadius,
        ]),
        P_TIME => ("Heure", &[
            Dawn, Morning, Noon, Afternoon, Dusk, Midnight, Hour, Minute, PlusHour, MinusHour, FreezeClock, SyncClock, DaySpeed,
            GameSpeed, SlowMo, BulletTime, BulletTimeScale, FreezeWorld, RandomTime,
        ]),
        P_WEATHER => ("Météo", &[SubWeatherTypes, WeatherNatural, WeatherRandom, WeatherCycle, CycleMinutes, Rain, Snow, SnowOn, SnowOff, Lightning]),
        crate::WORLD => ("Monde et population", &[
            Traffic, PedDensity, Parked, NoCops, NoTrains, NoBoats, Flee, SubNearby, ExplosionType, ExplosionAhead, AntiGravity,
            AllMissions, AutoMissions, Meteors, StopFires, SubWater, SubGravity,
        ]),
        P_WATER => ("Eau et niveau de la mer", &[SeaLevel, WaveStrength, FloodAnkle, FloodStreet, FloodRoof, FloodAtlantis, DrainOcean, SeaReset]),
        P_GRAVITY => ("Gravité du monde", &[WorldGravity, GravZero, GravMoon, GravLow, GravEarth, GravHeavy, GravGlue, MoonBurst, PlayerLowGravity, VehGravity, VehGravityReset]),
        P_VISUALS => ("Visuels", &[LodScale, SkyColour, SkyColourPick]),
        P_NEARBY => ("PNJ et véhicules proches", &[
            KillPeds, FreezePeds, UnfreezePeds, FreezeVehs, UnfreezeVehs, ExplodeVehs, RepairVehs, LaunchVehs, LaunchPeds, Riot,
            Surrender, ArmPeds, DisarmPeds,
        ]),
        P_PEDS => ("PNJ, escouade et IA", &[
            SubPedList, SpawnRole, RandomPed, Bodyguard, Hitman, Recruit, CloneDefender, CloneAttacker, DefendersInvincible,
            OrderFollow, OrderAttack, OrderHold, OrderHandsUp, DismissDefenders, DismissAttackers, SubAnim, PetCompanion,
            CarryNearest, Restrain, Unrestrain, ZombieHorde, ZombieMode, ClearHorde, WaveArena, WaveNext, WaveRestart, WaveStatus,
        ]),
        P_ATTACH => ("Attaches, échelle et cartes", &[
            AttachX, AttachY, AttachZ, AttachPitch, AttachRoll, AttachYaw, AttachToMe, AttachToVeh, PresetCarryAhead, PresetHat,
            PresetRoof, PresetBumper, AttachReset, DetachSelected, DetachAll, SelectedScale, SelectedScale2, SubMaps,
            SpoonAddVehicle, SpoonGrab, SpoonBring, SpoonClone, SpoonCollision,
        ]),
        crate::extras::MONEY => ("Argent", &[BigWallet, MoneyRain, Cash1k, Cash10k, Cash100k, Cash1m]),
        P_MISC => ("Divers", &[SubCamera, SubFilters, SubHud, SubVisuals, SubRadio, SubChaos, SubMacros, Inspect, Look, LogPosition, CopyModel, CopyLastVehicle, CopyLastProp, CopyPos, CopyWorn]),
        P_NEW => ("Nouveautés", &[SkipStep, Gang, Panic, WaterDrive, Speedometer, BigWallet, CorpseRain, BagRain]),
        P_CHAOS => ("Chaos et arc-en-ciel", &[ClearSpawned, IgniteNearby, ChaosMode, ChaosSeconds, ChaosEvent, ChaosVehicle, RainbowPaint, RainbowTraffic, RainbowPeds]),
        P_CAMERA => ("Caméra", &[FirstPerson, FreeCam, FreeCamSpeed, FreeCamFov, CamRoll, ShakeAmp, StopShake, NoShake, DollyAdd, DollyPlay, DollyStop, DollyClear, DollyLoop, DollySeconds, DollyStatus]),
        P_FILTERS => ("Filtres d'écran", &[Filter, FilterStrength, NightVision, ClearFx]),
        P_HUD => ("Options HUD", &[HudCoords, HudSpeed, SpeedUnit, HudClock, HudFps, HudCompass, Crosshair, CrossColour, Letterbox, LetterboxSize, TelemetryBar, AnalogClock]),
        P_RADIO => ("Radio", &[RadioNext]),
        P_SETTINGS => ("Paramètres", &[SubTheme, Sounds, TestSound, SubKeys, ClearKeys, ClearFavourites, ResetAll, About]),
        P_THEME => ("Thème du menu", &[
            ThemePreset, MenuX, MenuY, MenuScale, PanelAlpha, ColAccent, ColAccent2, ColBanner, ColPanel, ColHighlight, ColText,
            ShowDescription, ShowFooter, ShowCounter, ShowLogo, BannerGradient, CenterOptions, BoldOptions, ThemeAccentBar, KeyHints,
            MenuTitle, MenuSnap, ThemeSave, SubThemes, ThemeReset,
        ]),
        P_KEYS => ("Raccourcis", &[KbNoclip, KbGod, KbWaypoint, KbRepair, KbClean, KbClearWanted, KbSuperJump, KbTelekinesis, KbSpawnLast, KbRagdoll]),
        _ => return None,
    })
}

/// Pages this module owns entirely (the others get rows appended).
fn owns(id: u32) -> bool {
    (100..200).contains(&id)
}

/// Builds one of this module's pages.
pub fn build(g: &Game<'_>, id: u32) -> Option<Page> {
    match id {
        P_SAVED => return Some(saved_page(g)),
        P_OUTFITS => return Some(outfits_page(g)),
        P_LOADOUTS => return Some(Page::new(P_LOADOUTS, "Kits d'armes", LOADOUTS.iter().map(|(n, _)| Row::action(*n).description("Remplace tes armes par ce kit.")).collect()).with_search()),
        P_SKINS | P_ANIMALS | P_PED_LIST => return Some(ped_list_page(id, "")),
        _ => {}
    }
    if !owns(id) {
        return None;
    }
    let (title, list) = page_opts(id)?;
    Some(Page::new(id, title, list.iter().map(|&o| row(g, o)).collect()))
}

/// The rows appended to one of the trainer's own pages.
pub fn extra_rows(g: &Game<'_>, id: u32) -> Vec<Row> {
    match page_opts(id) {
        Some((_, list)) if !owns(id) => list.iter().map(|&o| row(g, o)).collect(),
        _ => Vec::new(),
    }
}

/// Which option a row is, on a page of this module or past the trainer's own rows.
fn opt_at(menu: &Menu, page: u32, row: usize) -> Option<O> {
    if matches!(page, P_SAVED | P_OUTFITS | P_LOADOUTS | P_SKINS | P_ANIMALS | P_PED_LIST) {
        return None;
    }
    let (_, list) = page_opts(page)?;
    let total = menu.page().filter(|p| p.id == page).map_or(list.len(), |p| p.rows.len());
    let base = total.checked_sub(list.len())?;
    list.get(row.checked_sub(base)?).copied()
}

fn refresh_row(g: &Game<'_>, menu: &mut Menu, row_i: usize, o: O) {
    let r = row(g, o);
    if let Some(p) = menu.page_mut() {
        if let Some(slot) = p.rows.get_mut(row_i) {
            *slot = r;
        }
    }
}

// ---- Events --------------------------------------------------------------------------------------

/// What [`event`] did with an event.
pub enum Handled {
    /// Not one of this module's rows.
    No,
    Yes,
    /// A submenu row of a page the trainer builds: open it.
    Open(u32),
}

/// Handles the events of this module's pages and rows.
pub fn event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Handled> {
    match handle(g, menu, ev)? {
        Some(Some(p)) => Ok(Handled::Open(p)),
        Some(None) => Ok(Handled::Yes),
        None => Ok(Handled::No),
    }
}

fn handle(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Option<Option<u32>>> {
    match ev {
        Event::Selected { page: P_SAVED, row } => return saved_event(g, menu, *row).map(|_| Some(None)),
        Event::Toggled { page: P_SAVED, on, .. } => {
            set_on(O::SubSaved, *on);
            return Ok(Some(None));
        }
        Event::Selected { page: P_OUTFITS, row } => return outfit_event(g, *row).map(|_| Some(None)),
        Event::Selected { page: P_LOADOUTS, row } => {
            let Some(p) = menu.page() else { return Ok(Some(None)) };
            let Some(name) = p.rows.get(*row).map(|r| r.label.clone()) else { return Ok(Some(None)) };
            let Some(&(_, hash)) = LOADOUTS.iter().find(|(n, _)| *n == name) else { return Ok(Some(None)) };
            let me = me_h(g).ok_or(Error::NotFound)?;
            let mut a = Args::new();
            a.handle(me).u32(hash).u32(LOADOUT_CONTEXT);
            report(g, call(g, h::GIVE_WEAPON_COLLECTION_TO_PED, &a, 0).is_some(), &format!("Kit d'armes : {name}"));
            return Ok(Some(None));
        }
        Event::Search { page, text } if matches!(*page, P_LOADOUTS | P_SKINS | P_ANIMALS | P_PED_LIST) => {
            let rows = if *page == P_LOADOUTS {
                let q = text.to_ascii_lowercase();
                LOADOUTS.iter().filter(|(n, _)| n.to_ascii_lowercase().contains(&q)).map(|(n, _)| Row::action(*n)).collect()
            } else {
                ped_list_page(*page, text).rows
            };
            if let Some(p) = menu.page_mut() {
                p.set_rows(rows);
            }
            return Ok(Some(None));
        }
        Event::Selected { page, row } if matches!(*page, P_SKINS | P_ANIMALS | P_PED_LIST) => {
            let Some(name) = menu.page().and_then(|p| p.rows.get(*row)).map(|r| r.label.clone()) else { return Ok(Some(None)) };
            let Some(&(_, key)) = PED_NAMES.iter().find(|(n, _)| *n == name) else { return Ok(Some(None)) };
            let model = Model::from_hash(key);
            if *page == P_PED_LIST {
                spawn_role(g, model, val(O::SpawnRole));
            } else {
                become_model(g, model, name);
            }
            return Ok(Some(None));
        }
        _ => {}
    }
    let (page, row_i) = match *ev {
        Event::Selected { page, row } | Event::Toggled { page, row, .. } | Event::Adjust { page, row, .. } => (page, row),
        _ => return Ok(None),
    };
    let Some(o) = opt_at(menu, page, row_i) else { return Ok(None) };
    let df = def(o);
    if !available(g, o) {
        say(g, &format!("{} : {UNAVAILABLE}", label(o)));
        if let K::Tog = df.kind {
            refresh_row(g, menu, row_i, o);
        }
        return Ok(Some(None));
    }
    match (ev.clone(), df.kind) {
        (Event::Toggled { on, .. }, K::Tog) => {
            if let Err(e) = switch(g, o, on) {
                say(g, &format!("{} : {e}", label(o)));
            }
            refresh_row(g, menu, row_i, o);
        }
        (Event::Selected { .. }, K::Sub(p)) => match build(g, p) {
            Some(page) => menu.push(page),
            None => return Ok(Some(Some(p))),
        },
        (Event::Selected { .. }, K::Act) => {
            if let Err(e) = act(g, o) {
                say(g, &format!("{} : {e}", label(o)));
            }
            if matches!(o, ClearKeys | ResetAll) {
                if let Some(p) = menu.page_mut() {
                    let id = p.id;
                    if let Some(fresh) = build(g, id) {
                        p.set_rows(fresh.rows);
                    }
                }
            }
        }
        (Event::Selected { .. }, K::Val(_)) => {
            if let Err(e) = apply(g, o, val(o), true) {
                say(g, &format!("{} : {e}", label(o)));
            }
        }
        (Event::Adjust { delta, .. }, K::Val(s)) => {
            let mut v = val(o) + delta * s.step;
            if let Show::Names(_) = s.show {
                v = if v > s.max { s.min } else if v < s.min { s.max } else { v };
            } else {
                v = v.clamp(s.min, s.max);
            }
            set_val(o, v);
            if is_keybind(o) {
                let _ = g.store().set(&format!("kb.{}", o as usize), v);
            }
            if let Err(e) = apply(g, o, v, false) {
                say(g, &format!("{} : {e}", label(o)));
            }
            refresh_row(g, menu, row_i, o);
        }
        (Event::Adjust { delta, .. }, K::Tog) => {
            // Left / right on a toggle: off / on.
            let want = delta > 0;
            if state(g, o) != want {
                if let Err(e) = switch(g, o, want) {
                    say(g, &format!("{} : {e}", label(o)));
                }
            }
            refresh_row(g, menu, row_i, o);
        }
        _ => {}
    }
    Ok(Some(None))
}

fn is_keybind(o: O) -> bool {
    KEYBINDS.iter().any(|(k, _)| *k == o)
}

pub(crate) fn report(g: &Game<'_>, ok: bool, what: &str) {
    if ok {
        say(g, what);
    } else {
        say(g, &format!("{what} : {UNAVAILABLE}"));
    }
}

// ---- Helpers -------------------------------------------------------------------------------------

pub(crate) fn me_h(g: &Game<'_>) -> Option<ScriptHandle> {
    g.player().ok()?.entity().handle().ok()
}

pub(crate) fn my_vehicle<'g>(g: &'g Game<'_>) -> Option<yasmani::Vehicle<'g>> {
    let h = g.player().ok()?.vehicle().ok().flatten()?.entity().handle().ok()?;
    g.vehicle_from_handle(h)
}

pub(crate) fn veh_h(g: &Game<'_>) -> Result<ScriptHandle> {
    my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?.entity().handle()
}

/// (entity, bool) commands.
pub(crate) fn e_bool(g: &Game<'_>, hash: u64, e: ScriptHandle, b: bool) -> bool {
    let mut a = Args::new();
    a.handle(e).bool(b);
    call(g, hash, &a, 0).is_some()
}

pub(crate) fn e_f32(g: &Game<'_>, hash: u64, e: ScriptHandle, f: f32) -> bool {
    let mut a = Args::new();
    a.handle(e).f32(f);
    call(g, hash, &a, 0).is_some()
}

pub(crate) fn e_i32(g: &Game<'_>, hash: u64, e: ScriptHandle, i: i32) -> bool {
    let mut a = Args::new();
    a.handle(e).i32(i);
    call(g, hash, &a, 0).is_some()
}

pub(crate) fn e_only(g: &Game<'_>, hash: u64, e: ScriptHandle) -> bool {
    let mut a = Args::new();
    a.handle(e);
    call(g, hash, &a, 0).is_some()
}

pub(crate) fn flag(g: &Game<'_>, hash: u64, b: bool) -> bool {
    let mut a = Args::new();
    a.bool(b);
    call(g, hash, &a, 0).is_some()
}

pub(crate) fn f32_only(g: &Game<'_>, hash: u64, f: f32) -> bool {
    let mut a = Args::new();
    a.f32(f);
    call(g, hash, &a, 0).is_some()
}

pub(crate) fn player_index(g: &Game<'_>) -> Option<i32> {
    call(g, h::GET_PLAYER_INDEX, &Args::new(), 1).map(|r| r.i32())
}

fn hands_up(g: &Game<'_>, e: ScriptHandle, ms: i32) -> bool {
    let mut a = Args::new();
    a.handle(e).i32(ms).handle(ScriptHandle::NONE).i32(-1).i32(0);
    call(g, h::TASK_HANDS_UP, &a, 0).is_some()
}

/// Moves the player (or the vehicle they drive) to `to`.
pub(crate) fn go(g: &Game<'_>, to: Vec3) -> Result<()> {
    let me = g.player()?;
    match me.vehicle()? {
        Some(v) => v.set_position(to),
        None => me.teleport(to),
    }
}

pub(crate) fn here(g: &Game<'_>) -> Result<Vec3> {
    g.player()?.position()
}

pub(crate) fn vel_add(e: &yasmani::Entity<'_>, add: Vec3) -> Result<()> {
    let v = e.velocity().unwrap_or(Vec3::new(0.0, 0.0, 0.0));
    e.set_velocity(v + add)
}

/// Local time of day in seconds, from the shared user data page Windows maps in every process
/// (system time minus the time-zone bias, both in 100 ns units).
fn local_seconds() -> Option<u32> {
    const SHARED: usize = 0x7FFE_0000;
    if !controls::memory_readable(SHARED + 0x14, 0x14) {
        return None;
    }
    // SAFETY: readable per the check above (KUSER_SHARED_DATA.SystemTime at +0x14, TimeZoneBias at +0x20).
    let (t, bias) = unsafe {
        (
            core::ptr::read_volatile((SHARED + 0x14) as *const u64),
            core::ptr::read_volatile((SHARED + 0x20) as *const u64),
        )
    };
    let local = t.wrapping_sub(bias) / 10_000_000;
    Some((local % 86_400) as u32)
}

fn all_kinds() -> impl Iterator<Item = DamageType> {
    DamageType::all()
}

// ---- Toggles -------------------------------------------------------------------------------------

/// Turns a toggle on or off now (the held ones are then kept by [`tick`]).
pub fn switch(g: &Game<'_>, o: O, want: bool) -> Result<()> {
    match o {
        O::Noclip => return crate::set_noclip(g, want),
        O::Telekinesis => return crate::extras::set_telekinesis(g, want),
        O::FreezeClock => {
            g.freeze_clock(want);
            say(g, &format!("Horloge : {}", if want { "en pause" } else { "normale" }));
            return Ok(());
        }
        O::SlowMo => {
            g.set_slow_motion(want.then_some(0.3))?;
            set_on(o, want);
            say(g, &format!("Ralenti : {}", if want { "activé" } else { "désactivé" }));
            return Ok(());
        }
        O::Sounds => {
            yasmani::menu::SOUNDS.store(want, Relaxed);
            let _ = g.store().set("menu.sounds", want);
            return Ok(());
        }
        O::FirstPerson => {
            let mut a = Args::new();
            a.bool(want);
            if call(g, crate::extras::n::SET_VIEW_MODE_FIRST_PERSON, &a, 0).is_none() {
                return Err(Error::Refused(UNAVAILABLE));
            }
        }
        O::Door0 | O::Door1 | O::Door2 | O::Door3 | O::Door4 | O::Door5 => {
            let v = veh_h(g)?;
            let i = (o as usize - O::Door0 as usize) as i32;
            let mut a = Args::new();
            if want {
                a.handle(v).i32(i).bool(false).bool(false);
                call(g, h::SET_VEHICLE_DOOR_OPEN, &a, 0);
            } else {
                a.handle(v).i32(i).bool(false);
                call(g, h::SET_VEHICLE_DOOR_SHUT, &a, 0);
            }
            return Ok(());
        }
        _ => {}
    }
    if crate::plus::switch(g, o, want)? {
        return Ok(());
    }
    set_on(o, want);
    if o == O::SpawnInside {
        let _ = g.store().set("spawn.inside", want);
    }
    if want {
        if o == O::BagRain {
            bag_rain_clean(g);
        }
        hold(g, o, false);
        hold(g, o, true);
    } else {
        release(g, o);
    }
    say(g, &format!("{} : {}", label(o), if want { "activé" } else { "désactivé" }));
    Ok(())
}

/// Puts back what a toggle changed when it goes off.
fn release(g: &Game<'_>, o: O) {
    let me = me_h(g);
    let veh = veh_h(g).ok();
    match o {
        O::Invisible => {
            if let Some(m) = me {
                e_bool(g, h::SET_ENTITY_VISIBLE, m, true);
            }
        }
        O::IgnoredByAll => {
            if let Some(m) = me {
                e_bool(g, h::SET_EVERYONE_IGNORE_PLAYER, m, false);
            }
        }
        O::NoDamage => {
            if let Some(m) = me {
                e_bool(g, h::SET_ENTITY_CAN_BE_DAMAGED, m, true);
            }
        }
        O::Freeze => {
            if let Some(m) = me {
                crate::extras::freeze(g, m, false);
            }
        }
        O::NoGravity => {
            if let Some(m) = me {
                e_bool(g, h::SET_PED_GRAVITY, m, true);
            }
        }
        O::NoCollision => {
            if let Some(m) = me {
                crate::extras::set_collision(g, m, true);
            }
        }
        O::InfiniteBreath => {
            if let Some(m) = me {
                e_f32(g, h::SET_PED_MAX_TIME_UNDERWATER, m, 30.0);
                e_f32(g, h::SET_PED_MAX_TIME_IN_WATER, m, 30.0);
            }
        }
        O::NeverWanted => {
            if let Ok(p) = g.player() {
                let _ = p.never_wanted(false);
            }
        }
        O::PoliceIgnore => {
            if let Ok(p) = g.player() {
                let _ = p.set_ignored_by_police(false);
            }
        }
        O::WantedOff => {
            if let Some(m) = me {
                e_bool(g, h::DISABLE_PLAYER_WANTED_LEVEL, m, false);
            }
        }
        O::AllProofs | O::ProofMelee | O::ProofVehicle | O::ProofElectric | O::ProofDrowning => {
            if let Ok(p) = g.player() {
                for k in proof_kinds(o) {
                    let _ = p.set_proof(k, false);
                }
            }
        }
        O::SuperRun => {
            if let Some(m) = me {
                e_f32(g, h::SET_PED_MOVE_RATE_OVERRIDE, m, 1.0);
            }
        }
        O::Indestructible => {
            if let Some(v) = veh {
                e_bool(g, h::SET_ENTITY_INVINCIBLE, v, false);
                e_bool(g, h::SET_VEHICLE_STRONG, v, false);
                e_bool(g, h::SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED, v, true);
            }
            if let Some(v) = my_vehicle(g) {
                let _ = v.set_tyres_can_burst(true);
            }
        }
        O::BulletproofTyres => {
            if let Some(v) = my_vehicle(g) {
                let _ = v.set_tyres_can_burst(true);
            }
        }
        O::Seatbelt => {
            if let Some(m) = me {
                e_i32(g, h::SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE, m, 0);
            }
        }
        O::VehNoGravity => {
            if let Some(v) = veh {
                e_bool(g, h::SET_VEHICLE_GRAVITY, v, true);
            }
        }
        O::VehInvisible => {
            if let Some(v) = veh {
                e_bool(g, h::SET_ENTITY_VISIBLE, v, true);
            }
        }
        O::Handbrake => {
            if let Some(v) = veh {
                e_bool(g, h::SET_VEHICLE_HANDBRAKE, v, false);
            }
        }
        O::FullBeam => {
            if let Some(v) = veh {
                e_bool(g, h::SET_VEHICLE_FULLBEAM, v, false);
            }
        }
        O::Hazards => {
            if let Some(v) = veh {
                for right in [false, true] {
                    let mut a = Args::new();
                    a.handle(v).bool(right).bool(false);
                    call(g, h::SET_VEHICLE_INDICATOR_LIGHTS, &a, 0);
                }
            }
        }
        O::InteriorLight => {
            if let Some(v) = veh {
                e_bool(g, h::SET_VEHICLE_INTERIORLIGHT, v, false);
            }
        }
        O::NoReload => {
            if let Some(m) = me {
                e_bool(g, h::SET_PED_INFINITE_AMMO_CLIP, m, false);
            }
        }
        O::HideWeapons => {}
        O::BulletTime => {
            if BULLET_SLOWED.swap(false, Relaxed) {
                let _ = g.set_slow_motion(None);
            }
        }
        O::FreezeWorld => {
            f32_only(g, h::SET_TIME_SCALE, 1.0);
        }
        O::NoCops => {
            flag(g, h::SET_CREATE_RANDOM_COPS, true);
        }
        O::NoTrains => {
            flag(g, h::SET_RANDOM_TRAINS, true);
        }
        O::NoBoats => {
            flag(g, h::SET_RANDOM_BOATS, true);
        }
        O::AntiGravity => {
            if let Ok(vs) = g.nearby_vehicles(150.0) {
                for v in vs {
                    if let Ok(hd) = v.entity().handle() {
                        e_bool(g, h::SET_VEHICLE_GRAVITY, hd, true);
                    }
                }
            }
        }
        O::FreeCam => {
            if let Some(cam) = FREECAM.0.borrow_mut().take() {
                let _ = g.stop_rendering_cameras(500);
                cam.destroy();
            }
            if let Some(m) = me {
                crate::extras::freeze(g, m, false);
            }
        }
        O::NightVision => g.clear_timecycle_modifier(),
        O::HudCoords | O::HudSpeed | O::HudClock | O::HudFps | O::HudCompass => {
            let _ = g.clear_help_text();
        }
        O::DefendersInvincible => {
            for &d in DEFENDERS.0.borrow().iter() {
                e_bool(g, h::SET_ENTITY_INVINCIBLE, d, false);
            }
        }
        O::Burnout | O::KeepHealth | O::SuperJump | O::ForceField | O::FocusInfinite | O::AutoWalk | O::AutoRepair
        | O::HornBoost | O::CarJump | O::KeepAmmoFull | O::PerfectAim | O::AutoTpWaypoint | O::SyncClock | O::WeatherCycle
        | O::Flee | O::AutoMissions | O::AllMissions | O::Meteors | O::Riot | O::NoShake | O::SpawnInside | O::SpawnInvincible | O::DeletePrevious | O::SubSaved => {}
        O::MoneyRain => money_rain_stop(g),
        O::AllMissions => all_missions_stop(),
        O::Gang => gang_stop(g),
        O::Speedometer => g.overlay_speed(-1.0),
        O::WaterDrive | O::CorpseRain | O::BagRain => {}
        O::BigWallet => {
            let _ = g.set_wallet_unlimited(false);
        }
        _ => crate::plus::release(g, o),
    }
}

fn proof_kinds(o: O) -> Vec<DamageType> {
    match o {
        O::AllProofs => all_kinds().collect(),
        O::ProofMelee => alloc::vec![DamageType::MELEE],
        O::ProofVehicle => alloc::vec![DamageType::VEHICLE],
        O::ProofElectric => alloc::vec![DamageType::ELECTRIC],
        O::ProofDrowning => alloc::vec![DamageType::DROWNING],
        _ => Vec::new(),
    }
}

/// One step of a held toggle: `frame` for the every-frame ones, else the 500 ms ones.
fn hold(g: &Game<'_>, o: O, frame: bool) {
    let me = me_h(g);
    if frame {
        match o {
            O::WaterDrive => water_drive(g),
            O::BagRain => bags_fall(g),
            O::Speedometer => {
                let kmh = my_vehicle(g).and_then(|v| v.entity().speed().ok()).map_or(-1.0, |ms| ms * 3.6);
                g.overlay_speed(kmh);
            }
            O::SuperRun => {
                if let Some(m) = me {
                    e_f32(g, h::SET_PED_MOVE_RATE_OVERRIDE, m, 1.15);
                }
            }
            O::SuperJump => super_jump(g),
            O::Burnout => {
                if let Some(v) = my_vehicle(g) {
                    let _ = v.set_velocity(Vec3::new(0.0, 0.0, 0.0));
                }
            }
            O::HornBoost => {
                if controls::pressed(g, HORN) {
                    if let Ok(v) = veh_h(g) {
                        let speed = my_vehicle(g).and_then(|c| c.speed().ok()).unwrap_or(0.0);
                        let mut a = Args::new();
                        a.handle(v).f32((speed + 1.5).min(90.0)).bool(false);
                        call(g, h::SET_VEHICLE_FORWARD_SPEED, &a, 0);
                    }
                }
            }
            O::CarJump => {
                if controls::just_pressed(g, controls::JUMP) || controls::just_pressed(g, VEH_JUMP) {
                    if let Some(v) = my_vehicle(g) {
                        let _ = vel_add(&v.entity(), Vec3::new(0.0, 0.0, 9.0));
                    }
                }
            }
            O::BulletTime => {
                let aiming = g.is_aiming();
                if aiming && !BULLET_SLOWED.load(Relaxed) {
                    if g.set_slow_motion(Some(val(O::BulletTimeScale) as f32 / 100.0)).is_ok() {
                        BULLET_SLOWED.store(true, Relaxed);
                    }
                } else if !aiming && BULLET_SLOWED.swap(false, Relaxed) {
                    let _ = g.set_slow_motion(None);
                }
            }
            O::FreezeWorld => {
                f32_only(g, h::SET_TIME_SCALE, 0.0);
            }
            O::Flee => {
                if let Some(m) = me {
                    e_only(g, h::SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME, m);
                }
            }
            O::NoShake => g.stop_shaking_gameplay_camera(),
            O::FreeCam => freecam_step(g),
            _ => {}
        }
        return;
    }
    match o {
        O::KeepHealth => {
            if let Ok(p) = g.player() {
                if let Ok((hp, max)) = p.entity().health() {
                    if hp < max {
                        let _ = p.heal();
                    }
                }
            }
        }
        O::Invisible => {
            if let Some(m) = me {
                e_bool(g, h::SET_ENTITY_VISIBLE, m, false);
            }
        }
        O::IgnoredByAll => {
            if let Some(m) = me {
                e_bool(g, h::SET_EVERYONE_IGNORE_PLAYER, m, true);
            }
        }
        O::NoDamage => {
            if let Some(m) = me {
                e_bool(g, h::SET_ENTITY_CAN_BE_DAMAGED, m, false);
            }
        }
        O::Freeze => {
            if let Some(m) = me {
                crate::extras::freeze(g, m, true);
            }
        }
        O::NoGravity => {
            if let Some(m) = me {
                e_bool(g, h::SET_PED_GRAVITY, m, false);
            }
        }
        O::NoCollision => {
            if let Some(m) = me {
                crate::extras::set_collision(g, m, false);
            }
        }
        O::InfiniteBreath => {
            if let Some(m) = me {
                e_f32(g, h::SET_PED_MAX_TIME_UNDERWATER, m, 100_000.0);
                e_f32(g, h::SET_PED_MAX_TIME_IN_WATER, m, 100_000.0);
            }
        }
        O::FocusInfinite => charge_focus(g),
        O::AutoWalk => {
            if let (Some(i), Ok(p)) = (player_index(g), g.player()) {
                let heading = p.heading().unwrap_or(0.0);
                let mut a = Args::new();
                a.i32(i).f32(1.0).i32(1000).f32(heading).bool(false).bool(false);
                call(g, h::SIMULATE_PLAYER_INPUT_GAIT, &a, 0);
            }
        }
        O::NeverWanted => {
            if let Ok(p) = g.player() {
                let _ = p.never_wanted(true);
            }
        }
        O::PoliceIgnore => {
            if let Ok(p) = g.player() {
                let _ = p.set_ignored_by_police(true);
            }
        }
        O::WantedOff => {
            if let Some(m) = me {
                e_bool(g, h::DISABLE_PLAYER_WANTED_LEVEL, m, true);
            }
        }
        O::AllProofs | O::ProofMelee | O::ProofVehicle | O::ProofElectric | O::ProofDrowning => {
            if let Ok(p) = g.player() {
                for k in proof_kinds(o) {
                    let _ = p.set_proof(k, true);
                }
            }
        }
        O::ForceField => force_field(g),
        O::AutoRepair => {
            if let (Ok(v), Some(car)) = (veh_h(g), my_vehicle(g)) {
                let mut a = Args::new();
                a.handle(v);
                let body = call(g, h::GET_VEHICLE_BODY_HEALTH, &a, 1).map_or(1.0, |r| r.f32());
                let engine = call(g, h::GET_VEHICLE_ENGINE_HEALTH, &a, 1).map_or(1.0, |r| r.f32());
                if body < 0.99 || engine < 0.99 {
                    let _ = car.repair();
                }
            }
        }
        O::Indestructible => {
            if let Ok(v) = veh_h(g) {
                e_bool(g, h::SET_ENTITY_INVINCIBLE, v, true);
                e_bool(g, h::SET_VEHICLE_STRONG, v, true);
                e_bool(g, h::SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED, v, false);
            }
            if let Some(v) = my_vehicle(g) {
                let _ = v.set_tyres_can_burst(false);
            }
        }
        O::BulletproofTyres => {
            if let Some(v) = my_vehicle(g) {
                let _ = v.set_tyres_can_burst(false);
            }
        }
        O::Seatbelt => {
            if let Some(m) = me {
                e_i32(g, h::SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE, m, 1);
            }
        }
        O::VehNoGravity => {
            if let Ok(v) = veh_h(g) {
                e_bool(g, h::SET_VEHICLE_GRAVITY, v, false);
            }
        }
        O::VehInvisible => {
            if let Ok(v) = veh_h(g) {
                e_bool(g, h::SET_ENTITY_VISIBLE, v, false);
            }
        }
        O::Handbrake => {
            if let Ok(v) = veh_h(g) {
                e_bool(g, h::SET_VEHICLE_HANDBRAKE, v, true);
            }
        }
        O::FullBeam | O::Hazards | O::InteriorLight => {
            if let Ok(v) = veh_h(g) {
                match o {
                    O::FullBeam => {
                        e_bool(g, h::SET_VEHICLE_FULLBEAM, v, true);
                    }
                    O::InteriorLight => {
                        e_bool(g, h::SET_VEHICLE_INTERIORLIGHT, v, true);
                    }
                    _ => {
                        for right in [false, true] {
                            let mut a = Args::new();
                            a.handle(v).bool(right).bool(true);
                            call(g, h::SET_VEHICLE_INDICATOR_LIGHTS, &a, 0);
                        }
                    }
                }
            }
        }
        O::NoReload => {
            if let Some(m) = me {
                e_bool(g, h::SET_PED_INFINITE_AMMO_CLIP, m, true);
            }
        }
        O::KeepAmmoFull => refill_ammo(g),
        O::HideWeapons => {
            if let Some(m) = me {
                let mut a = Args::new();
                a.handle(m).i32(2).bool(true);
                call(g, h::HIDE_PED_WEAPONS, &a, 0);
            }
        }
        O::PerfectAim => {
            if let Ok(p) = g.player() {
                let _ = p.set_accuracy(100);
            }
        }
        O::AutoTpWaypoint => {
            if let Some((x, y)) = g.waypoint() {
                let key = (x.to_bits() as u64) << 32 | y.to_bits() as u64;
                if LAST_WAYPOINT.swap(key, Relaxed) != key {
                    if let Ok(p) = g.player() {
                        let _ = p.teleport_to_waypoint();
                    }
                }
            }
        }
        O::SyncClock => {
            if let Some(s) = local_seconds() {
                let _ = g.set_clock(s / 3600, (s / 60) % 60);
            }
        }
        O::WeatherCycle => {
            let now = g.now_ms();
            let period = val(O::CycleMinutes).max(1) as u64 * 60_000;
            let last = CYCLE_AT.load(Relaxed);
            if last == 0 || now.saturating_sub(last) >= period {
                CYCLE_AT.store(now, Relaxed);
                let mut a = Args::new();
                a.bool(false).bool(false);
                call(g, h::SET_RANDOM_WEATHER_TYPE, &a, 0);
            }
        }
        O::NoCops => {
            flag(g, h::SET_CREATE_RANDOM_COPS, false);
        }
        O::NoTrains => {
            flag(g, h::SET_RANDOM_TRAINS, false);
        }
        O::NoBoats => {
            flag(g, h::SET_RANDOM_BOATS, false);
        }
        O::AntiGravity => {
            if let Ok(vs) = g.nearby_vehicles(150.0) {
                for v in vs {
                    if let Ok(hd) = v.entity().handle() {
                        e_bool(g, h::SET_VEHICLE_GRAVITY, hd, false);
                    }
                }
            }
        }
        O::MoneyRain => money_rain(g),
        O::AutoMissions => auto_missions(g),
        O::AllMissions => all_missions(g),
        O::Gang => gang(g),
        O::CorpseRain => corpse_rain(g),
        O::BagRain => bag_rain(g),
        // Again and again: loading a save reads the limit anew.
        O::BigWallet => {
            let _ = g.set_wallet_unlimited(true);
        }
        O::Meteors => {
            let now = g.now_ms();
            if now.saturating_sub(EVENT_AT.load(Relaxed)) >= 1500 {
                EVENT_AT.store(now, Relaxed);
                if let Ok(p) = here(g) {
                    let dx = rand(g, 120) as f32 - 60.0;
                    let dy = rand(g, 120) as f32 - 60.0;
                    if dx * dx + dy * dy > 64.0 {
                        let at = p + Vec3::new(dx, dy, 0.0);
                        let _ = g.add_explosion(at, explosion_tag(rand(g, EXPLOSIONS.len() as u32) as i32), 1.0, true, false, 0.5);
                        g.lightning_flash();
                    }
                }
            }
        }
        O::Riot => {
            let now = g.now_ms();
            if now.saturating_sub(EVENT_AT.load(Relaxed)) >= 4000 {
                EVENT_AT.store(now, Relaxed);
                riot(g);
            }
        }
        O::NightVision => {
            let _ = g.set_timecycle_modifier(NIGHT_VISION);
        }
        O::HudCoords | O::HudSpeed | O::HudClock | O::HudFps | O::HudCompass => {}
        O::DefendersInvincible => {
            for &d in DEFENDERS.0.borrow().iter() {
                e_bool(g, h::SET_ENTITY_INVINCIBLE, d, true);
            }
        }
        _ => {}
    }
}

const HORN: Control = yasmani::control!("INPUT_VEH_HORN");
const VEH_JUMP: Control = yasmani::control!("INPUT_VEH_JUMP");

fn charge_focus(g: &Game<'_>) {
    if let Some(m) = me_h(g) {
        for t in 0..2 {
            let mut a = Args::new();
            a.handle(m).i32(t).f32(1.0).bool(true).bool(false);
            call(g, h::VI_CHARGE_SPECIAL_ABILITY, &a, 0);
        }
    }
}

fn refill_ammo(g: &Game<'_>) {
    let Some(m) = me_h(g) else { return };
    let mut a = Args::new();
    a.handle(m);
    call(g, h::REFILL_AMMO_IN_CURRENT_PED_WEAPON, &a, 1);
    for t in AMMO_TYPES {
        // The engine only raises a count and stops at the type's maximum.
        let mut a = Args::new();
        a.handle(m).u32(t).i32(9999).u32(0);
        call(g, h::SET_PED_AMMO_BY_TYPE, &a, 0);
    }
}

/// Super jump: on the jump button (on foot), the player rises frame by frame with the engine's own
/// position setter (velocity on the player's ped is overridden on foot) and falls back.
fn super_jump(g: &Game<'_>) {
    let Ok(me) = g.player() else { return };
    let now = g.now_ms();
    let v = f32::from_bits(LIFT.load(Relaxed));
    if v <= 0.0 {
        if controls::just_pressed(g, controls::JUMP) && me.vehicle().ok().flatten().is_none() {
            LIFT.store(16.0f32.to_bits(), Relaxed);
            LIFT_AT.store(now, Relaxed);
        }
        return;
    }
    launch_step(g, &me, now, v);
}

fn launch_step(g: &Game<'_>, me: &yasmani::Player<'_>, now: u64, v: f32) {
    let dt = (now.saturating_sub(LIFT_AT.load(Relaxed)) as f32 / 1000.0).min(0.1);
    LIFT_AT.store(now, Relaxed);
    if let Ok(p) = me.position() {
        let _ = me.set_position(p + Vec3::new(0.0, 0.0, v * dt - 1.0 + 1.0));
    }
    let next = v - 9.8 * dt;
    LIFT.store(next.max(0.0).to_bits(), Relaxed);
    let _ = g;
}

/// A rise of `speed` m/s that the frame tick carries out (super jump, hop, skyfall).
pub(crate) fn start_lift(g: &Game<'_>, speed: f32) {
    LIFT.store(speed.to_bits(), Relaxed);
    LIFT_AT.store(g.now_ms(), Relaxed);
}

fn force_field(g: &Game<'_>) {
    let Ok(me) = g.player() else { return };
    let Ok(at) = me.position() else { return };
    let mine = me.vehicle().ok().flatten().map(|v| v.entity());
    let push = |e: &yasmani::Entity<'_>| {
        if let Ok(p) = e.position() {
            let d = p - at;
            let len = d.length().max(0.5);
            let _ = e.activate_physics();
            let _ = e.apply_force(yasmani::query::Force::Impulse, d * (25.0 / len) + Vec3::new(0.0, 0.0, 6.0), Vec3::new(0.0, 0.0, 0.0), false);
        }
    };
    if let Ok(peds) = g.nearby_peds(8.0) {
        for p in peds.iter().filter(|p| p.entity() != me.entity()) {
            push(&p.entity());
        }
    }
    if let Ok(vs) = g.nearby_vehicles(10.0) {
        for v in vs.iter().filter(|v| Some(v.entity()) != mine) {
            push(&v.entity());
        }
    }
}

fn riot(g: &Game<'_>) {
    let Ok(me) = g.player() else { return };
    let Ok(peds) = g.nearby_peds(60.0) else { return };
    let others: Vec<_> = peds.iter().filter(|p| p.entity() != me.entity()).collect();
    let n = others.len();
    if n < 2 {
        return;
    }
    for (i, p) in others.iter().enumerate() {
        let target = others[(i + 1 + rand(g, (n - 1) as u32) as usize) % n];
        if target.entity() != p.entity() {
            let _ = p.fight(target);
        }
    }
}

/// The free camera: moves with the move stick (or keys), climbs with jump, sinks with crouch, faster
/// with sprint; it looks where the gameplay camera looks.
fn freecam_step(g: &Game<'_>) {
    let mut cam = FREECAM.0.borrow_mut();
    let view = g.gameplay_camera();
    let c = match *cam {
        Some(c) => c,
        None => {
            let Ok(c) = g.create_camera(view.position, view.rotation, val(O::FreeCamFov) as f32) else { return };
            if g.render_cameras(&c, 500).is_err() {
                c.destroy();
                return;
            }
            if let Some(m) = me_h(g) {
                crate::extras::freeze(g, m, true);
            }
            *cam = Some(c);
            c
        }
    };
    let Ok(cur) = c.view() else { return };
    let fwd = yasmani::look_direction(view.rotation);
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
    let mut speed = val(O::FreeCamSpeed) as f32;
    if controls::pressed(g, controls::SPRINT) {
        speed *= 4.0;
    }
    let dt = 1.0 / 30.0;
    let _ = c.set_position(cur.position + dir * (speed * dt));
    let _ = c.set_rotation(yasmani::Rotation { roll: val(O::CamRoll) as f32, ..view.rotation });
    let _ = c.set_fov(val(O::FreeCamFov) as f32);
}

// ---- Values --------------------------------------------------------------------------------------

/// Applies a value (`chosen`: Enter on the row; else left / right).
fn apply(g: &Game<'_>, o: O, v: i32, chosen: bool) -> Result<()> {
    let me = me_h(g);
    match o {
        O::HealthRegen => {
            let i = player_index(g).ok_or(Error::Refused(UNAVAILABLE))?;
            let mut a = Args::new();
            a.i32(i).f32(v as f32 / 10.0);
            call(g, h::SET_PLAYER_HEALTH_RECHARGE_MULTIPLIER, &a, 0);
        }
        O::Opacity => {
            let p = g.player()?;
            if v >= 255 { p.reset_alpha()? } else { p.set_alpha(v as u8)? }
        }
        O::Sweat => {
            if let Some(m) = me {
                e_f32(g, h::SET_PED_SWEAT, m, v as f32);
            }
        }
        O::Accuracy => g.player()?.set_accuracy(v as u32)?,
        O::WantedLevel if chosen => {
            g.player()?.set_wanted_level(v as u32)?;
            say(g, &format!("Indice de recherche : {v}"));
        }
        O::MaxWanted => {
            let mut a = Args::new();
            a.i32(v);
            call(g, h::SET_MAX_WANTED_LEVEL, &a, 0);
        }
        O::MoveRate => {
            if let Some(m) = me {
                e_f32(g, h::SET_PED_MOVE_RATE_OVERRIDE, m, v as f32 / 100.0);
            }
        }
        O::VehOpacity => {
            let veh = veh_h(g)?;
            let mut a = Args::new();
            a.handle(veh).i32(v).bool(false);
            call(g, h::SET_ENTITY_ALPHA, &a, 0);
        }
        O::PowerPercent => {
            if let Some(car) = my_vehicle(g) {
                car.set_power_percent(v as f32)?;
            }
        }
        O::MaxSpeed => {
            let veh = veh_h(g)?;
            e_f32(g, h::SET_ENTITY_MAX_SPEED, veh, if v == 0 { 1000.0 } else { v as f32 });
        }
        O::Tint if chosen => {
            let car = my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?;
            let (_, (r, gg, b)) = COLOURS[v as usize % COLOURS.len()];
            car.set_tint(r, gg, b)?;
            say(g, &format!("Teinte : {}", COLOURS[v as usize % COLOURS.len()].0));
        }
        O::Lights if chosen => {
            let veh = veh_h(g)?;
            e_i32(g, h::SET_VEHICLE_LIGHTS, veh, v);
        }
        O::Locks if chosen => {
            let veh = veh_h(g)?;
            e_i32(g, h::SET_VEHICLE_DOORS_LOCKED, veh, v);
            say(g, "Verrouillage appliqué");
        }
        O::Hour | O::Minute => {
            let (hh, mm) = g.clock();
            let (hh, mm) = if o == O::Hour { (v as u32, mm) } else { (hh, v as u32) };
            g.set_clock(hh, mm)?;
        }
        O::DaySpeed => match v {
            0 => g.reset_minute_length(),
            1 => g.set_minute_length(15_000)?,
            2 => g.set_minute_length(1_000)?,
            3 => g.set_minute_length(150)?,
            _ => g.set_minute_length(60_000)?,
        },
        O::GameSpeed => {
            // Above 1 the game must take the largest scale (chiev-vi / Menyoo's max mode).
            crate::raw::time_scale_max_mode(v > 100);
            f32_only(g, h::SET_TIME_SCALE, v as f32 / 100.0);
        }
        O::Rain => g.set_rain_level((v > 0).then_some(v as f32 / 10.0))?,
        O::Snow => g.set_snow_level((v > 0).then_some(v as f32 / 10.0))?,
        O::Traffic => g.set_traffic_density(Some(v as f32 / 10.0))?,
        O::Parked => g.set_parked_vehicle_density(Some(v as f32 / 10.0))?,
        O::ShakeAmp => {
            if v == 0 {
                g.stop_shaking_gameplay_camera();
            } else {
                g.set_gameplay_camera_shake_amplitude(v as f32 / 10.0)?;
            }
        }
        O::Filter | O::FilterStrength if chosen || o == O::FilterStrength => {
            let (_, name) = FILTERS[val(O::Filter) as usize % FILTERS.len()];
            if name.is_empty() {
                g.clear_timecycle_modifier();
            } else {
                g.set_timecycle_modifier(name)?;
                g.set_timecycle_modifier_strength(val(O::FilterStrength) as f32 / 10.0)?;
            }
        }
        _ => crate::plus::apply(g, o, v, chosen)?,
    }
    Ok(())
}

// ---- Actions -------------------------------------------------------------------------------------

/// Runs an action option.
pub fn act(g: &Game<'_>, o: O) -> Result<()> {
    let me = g.player()?;
    let mh = me.entity().handle()?;
    match o {
        O::Armour => {
            me.give_armour(100)?;
            say(g, "Armure pleine");
        }
        O::MaxHealth => {
            me.set_max_health(200)?;
            me.heal()?;
            say(g, "Santé max : 200");
        }
        O::FocusCharge => {
            charge_focus(g);
            say(g, "Capacité spéciale rechargée");
        }
        O::ClearWanted => {
            me.clear_wanted_level()?;
            say(g, "Indice de recherche effacé");
        }
        O::WantedLevel => apply(g, o, val(o), true)?,
        O::Skyfall => {
            let p = me.position()?;
            go(g, p + Vec3::new(0.0, 0.0, 300.0))?;
            say(g, "Skyfall !");
        }
        O::GroundSlam => {
            let p = me.position()?;
            let _ = g.add_explosion(p, 0, 0.0, true, true, 1.0);
            force_field(g);
            say(g, "Frappe au sol");
        }
        O::Hop => start_lift(g, 6.0),
        O::Clean => {
            e_only(g, h::CLEAR_PED_BLOOD_DAMAGE, mh);
            e_only(g, h::CLEAR_PED_WETNESS, mh);
            say(g, "Joueur nettoyé");
        }
        O::HandsUp => report(g, hands_up(g, mh, 10_000), "Mains en l'air"),
        O::Cower => {
            let mut a = Args::new();
            a.handle(mh).i32(10_000).handle(ScriptHandle::NONE).i32(0);
            report(g, call(g, h::TASK_COWER, &a, 0).is_some(), "À couvert");
        }
        O::StopTasks => {
            me.clear_tasks()?;
            say(g, "Tâches effacées");
        }
        O::Suicide => me.kill()?,
        O::ExtinguishMe => {
            let _ = me.extinguish();
            let _ = g.extinguish_fires_in_range(me.position()?, 15.0);
            say(g, "Feu éteint");
        }
        O::BecomeNearest => {
            let peds = g.nearby_peds(25.0)?;
            let Some(p) = peds.iter().find(|p| p.entity() != me.entity()) else {
                return Err(Error::Refused("personne à moins de 25 m"));
            };
            let model = p.model()?;
            let outfit = yasmani::appearance::Outfit::of(g, p).ok();
            let list = outfit.map(|o| {
                let items = o.items(g);
                o.release(g);
                crate::item_list(&items)
            });
            g.after(0, move |g| {
                g.set_player_model(model)?;
                say(g, "Tu joues la personne la plus proche");
                crate::dress(g, "PNJ proche", list.clone(), true)
            });
        }
        O::RandomSkin => {
            let humans: Vec<_> = PED_NAMES.iter().filter(|(n, _)| !n.starts_with("a_c_")).collect();
            let (name, key) = *humans[rand(g, humans.len() as u32) as usize];
            become_model(g, Model::from_hash(key), String::from(name));
        }
        O::TakeNearestOutfit => {
            let peds = g.nearby_peds(25.0)?;
            let Some(p) = peds.iter().find(|p| p.entity() != me.entity()) else {
                return Err(Error::Refused("personne à moins de 25 m"));
            };
            let o = yasmani::appearance::Outfit::of(g, p)?;
            let items = o.items(g);
            o.release(g);
            crate::dress(g, "PNJ proche", Some(crate::item_list(&items)), true)?;
            say(g, "Tenue copiée");
        }
        O::StripNearby => {
            let mut n = 0;
            for p in g.nearby_peds(15.0)? {
                if p.entity() == me.entity() {
                    continue;
                }
                if let Ok(clothes) = crate::worn_clothes(g, &p) {
                    for (hash, _) in clothes {
                        if p.take_off(hash).is_ok() {
                            n += 1;
                        }
                    }
                }
            }
            say(g, &format!("{n} vêtement(s) retiré(s)"));
        }
        O::SaveOutfit => {
            let o = yasmani::appearance::Outfit::of(g, &me)?;
            let items = o.items(g);
            o.release(g);
            let n = g.store().get("outfits").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) + 1;
            g.store().set(&format!("outfit.saved.{n}"), crate::item_list(&items))?;
            g.store().set("outfits", n)?;
            say(g, &format!("Tenue {n} sauvegardée ({} pièces)", items.len()));
        }
        O::RestoreModel => {
            g.restore_player_model()?;
            say(g, "Retour à ton personnage");
        }
        O::Wash => {
            my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?.set_dirt(0.0)?;
            say(g, "Véhicule lavé");
        }
        O::BurstTyres | O::FixTyres => {
            let car = my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?;
            for w in yasmani::Wheel::ALL {
                let _ = if o == O::BurstTyres { car.burst_tyre(w, true, 1000.0) } else { car.fix_tyre(w) };
            }
            say(g, if o == O::BurstTyres { "Pneus crevés" } else { "Pneus réparés" });
        }
        O::StopDead => {
            let v = veh_h(g)?;
            let mut a = Args::new();
            a.handle(v).f32(0.0).bool(false);
            call(g, h::SET_VEHICLE_FORWARD_SPEED, &a, 0);
        }
        O::Claim => {
            let v = veh_h(g)?;
            e_bool(g, h::SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER, v, true);
            e_bool(g, h::SET_VEHICLE_IS_STOLEN, v, false);
            say(g, "Véhicule revendiqué");
        }
        O::ExplodeVeh => {
            let v = veh_h(g)?;
            let mut a = Args::new();
            a.handle(v).bool(true).bool(false).handle(ScriptHandle::NONE);
            call(g, h::EXPLODE_VEHICLE, &a, 0);
        }
        O::DeleteVeh => {
            let car = my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?;
            let p = me.position()?;
            car.entity().delete()?;
            let _ = me.teleport(p);
            say(g, "Véhicule supprimé");
        }
        O::ExtinguishVeh => {
            let car = my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?;
            let _ = g.extinguish_fires_in_range(car.position()?, 8.0);
            say(g, "Feu éteint");
        }
        O::EnterNearest | O::TpNearestVeh => {
            let car = g.closest_vehicle(80.0)?;
            me.put_in_vehicle(&car, Seat::Driver)?;
        }
        O::RandomPreset => {
            let v = veh_h(g)?;
            let presets = crate::extras::presets_of(g, v);
            if presets.is_empty() {
                return Err(Error::Refused("aucun préréglage pour ce véhicule"));
            }
            let p = presets[rand(g, presets.len() as u32) as usize];
            crate::extras::apply_preset(g, v, p);
        }
        O::DoorsOpen => {
            let v = veh_h(g)?;
            for d in 0..6 {
                let mut a = Args::new();
                a.handle(v).i32(d).bool(false).bool(false);
                call(g, h::SET_VEHICLE_DOOR_OPEN, &a, 0);
            }
        }
        O::DoorsShut => {
            let v = veh_h(g)?;
            e_bool(g, h::SET_VEHICLE_DOORS_SHUT, v, false);
        }
        O::DoorsBreak => {
            let v = veh_h(g)?;
            for d in 0..6 {
                let mut a = Args::new();
                a.handle(v).i32(d).bool(false);
                call(g, h::SET_VEHICLE_DOOR_BROKEN, &a, 0);
            }
        }
        O::StuntHop | O::StuntSky | O::StuntLaunch | O::StuntBarrel => {
            let car = my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?;
            let add = match o {
                O::StuntHop => Vec3::new(0.0, 0.0, 10.5),
                O::StuntSky => Vec3::new(0.0, 0.0, 22.0),
                O::StuntLaunch => Vec3::new(0.0, 0.0, 25.0),
                _ => {
                    let side = me.ahead(1.0).ok().zip(me.position().ok()).map(|(a, p)| a - p).unwrap_or(Vec3::new(1.0, 0.0, 0.0));
                    Vec3::new(side.y * 8.0, -side.x * 8.0, 6.0)
                }
            };
            let _ = car.activate_physics();
            if o == O::StuntBarrel {
                let _ = car.apply_force(yasmani::query::Force::Impulse, add * 400.0, Vec3::new(0.0, 0.0, 1.5), false);
            }
            vel_add(&car.entity(), add)?;
        }
        O::StuntReverse | O::StuntNitro => {
            let v = veh_h(g)?;
            let mut a = Args::new();
            a.handle(v).f32(if o == O::StuntNitro { 60.0 } else { -26.0 }).bool(false);
            call(g, h::SET_VEHICLE_FORWARD_SPEED, &a, 0);
        }
        O::PilotWaypoint | O::PilotCruise => {
            let car = my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?;
            let speed = val(O::PilotSpeed) as f32;
            if o == O::PilotWaypoint {
                let (x, y) = g.waypoint().ok_or(Error::Refused("pas de repère sur la carte"))?;
                me.drive_to(&car, Vec3::new(x, y, me.position()?.z), speed, crate::plus::driving_style(), 10.0)?;
            } else {
                me.cruise(&car, speed, crate::plus::driving_style())?;
            }
            say(g, "Pilote automatique : en route");
        }
        O::PilotStop => {
            me.clear_tasks()?;
            say(g, "Pilote automatique : arrêté");
        }
        O::SpawnLast | O::KbSpawnLast => {
            let m = LAST_MODEL.load(Relaxed);
            if m == 0 {
                return Err(Error::Refused("aucun véhicule créé pour l'instant"));
            }
            g.after(0, move |g| crate::spawn(g, Model::from_hash(m)));
        }
        O::SpawnRandom => {
            let all = g.vehicle_models();
            if all.is_empty() {
                return Err(Error::NotFound);
            }
            let m = all[rand(g, all.len() as u32) as usize].model;
            g.after(0, move |g| crate::spawn(g, m));
        }
        O::SpawnByHash => {
            g.ask_text("Hash du modèle (0x...)", "0x", |g, text| {
                let Some(t) = text else { return Ok(()) };
                match crate::parse_hash(&t) {
                    Some(m) => {
                        g.after(0, move |g| crate::spawn(g, m));
                    }
                    None => say(g, "Hash invalide"),
                }
                Ok(())
            })?;
        }
        O::WarpLast | O::TpLastVeh => {
            let hd = ScriptHandle([LAST_VEHICLE[0].load(Relaxed), LAST_VEHICLE[1].load(Relaxed)]);
            let car = g.vehicle_from_handle(hd).ok_or(Error::Refused("le dernier véhicule n'existe plus"))?;
            me.put_in_vehicle(&car, Seat::Driver)?;
        }
        O::RefillAmmo => {
            refill_ammo(g);
            say(g, "Munitions rechargées");
        }
        O::AllWeapons => {
            let mut n = 0;
            for w in g.weapons() {
                if me.can_take_weapon(w.weapon).unwrap_or(false) && me.give_weapon(w.weapon, 250).is_ok() {
                    n += 1;
                }
            }
            say(g, &format!("{n} arme(s) données"));
        }
        O::RandomWeapon => {
            let list: Vec<Weapon> = g.weapons().into_iter().map(|w| w.weapon).filter(|w| me.can_take_weapon(*w).unwrap_or(false)).collect();
            if list.is_empty() {
                return Err(Error::NotFound);
            }
            me.give_weapon(list[rand(g, list.len() as u32) as usize], 250)?;
            say(g, "Arme aléatoire donnée");
        }
        O::RemoveWeapons => {
            let n = me.remove_all_weapons()?;
            say(g, &format!("{n} arme(s) retirée(s)"));
        }
        O::DropWeapon => me.drop_weapon()?,
        O::Holster => me.holster_weapon()?,
        O::TpWaypoint => {
            me.teleport_to_waypoint()?;
            say(g, "Téléportation au repère");
        }
        O::ClearWaypoint => {
            g.clear_waypoint()?;
            say(g, "Repère effacé");
        }
        O::Waypoint120 | O::Waypoint500 => {
            let at = me.ahead(if o == O::Waypoint120 { 120.0 } else { 500.0 })?;
            g.set_waypoint(at)?;
            say(g, "Repère posé");
        }
        O::TpForward => go(g, me.ahead(val(O::Step) as f32)?)?,
        O::TpUp | O::TpDown => {
            let s = val(O::Step) as f32 * if o == O::TpUp { 1.0 } else { -1.0 };
            go(g, me.position()? + Vec3::new(0.0, 0.0, s))?;
        }
        O::Sky180 | O::Sky500 | O::Sky800 | O::Sky1200 => {
            let up = match o {
                O::Sky180 => 180.0,
                O::Sky500 => 500.0,
                O::Sky800 => 800.0,
                _ => 1200.0,
            };
            go(g, me.position()? + Vec3::new(0.0, 0.0, up))?;
        }
        O::TpCoords => {
            g.ask_text("Coordonnées : x, y, z", "", |g, text| {
                let Some(t) = text else { return Ok(()) };
                match parse_xyz(&t) {
                    Some(p) => go(g, p)?,
                    None => say(g, "Coordonnées invalides (exemple : 1420, -1840, 12.5)"),
                }
                Ok(())
            })?;
        }
        O::ShowCoords | O::LogPosition => {
            let p = me.position()?;
            let text = format!("X {:.1}  Y {:.1}  Z {:.1}  cap {:.0}°", p.x, p.y, p.z, me.heading()?.to_degrees());
            yasmani::log!("position: {text}");
            say(g, &text);
        }
        O::SaveHere => {
            g.ask_text("Nom du lieu", "", |g, text| {
                let Some(name) = text.filter(|t| !t.trim().is_empty()) else { return Ok(()) };
                let me = g.player()?;
                let p = me.position()?;
                g.store().set(&format!("tp.{}", name.trim()), format!("{},{},{},{}", p.x, p.y, p.z, me.heading()?))?;
                say(g, &format!("Lieu sauvegardé : {}", name.trim()));
                Ok(())
            })?;
        }
        O::TpSecond | O::BringSecond => {
            let other = call(g, h::VI_GET_SECONDARY_PLAYER_PED, &Args::new(), 2).map(|r| r.handle()).unwrap_or(ScriptHandle::NONE);
            let ped = g.ped_from_handle(other).filter(|p| p.entity() != me.entity()).ok_or(Error::Refused("pas de second personnage"))?;
            if o == O::BringSecond {
                ped.teleport(me.ahead(4.0)?)?;
                say(g, "Second personnage amené");
            } else {
                let q = ped.position()?;
                if q.z > 2000.0 {
                    return Err(Error::Refused("le second personnage est hors du monde : amène-le d'abord"));
                }
                go(g, q + Vec3::new(1.0, 0.0, 0.0))?;
            }
        }
        O::Dawn | O::Morning | O::Noon | O::Afternoon | O::Dusk | O::Midnight => {
            let (hh, mm) = match o {
                O::Dawn => (6, 0),
                O::Morning => (9, 0),
                O::Noon => (12, 0),
                O::Afternoon => (16, 0),
                O::Dusk => (19, 30),
                _ => (0, 0),
            };
            g.set_clock(hh, mm)?;
            say(g, &format!("{} ({hh}:{mm:02})", label(o)));
        }
        O::PlusHour => g.advance_clock(1, 0, 0)?,
        O::MinusHour => {
            let (hh, mm) = g.clock();
            g.set_clock((hh + 23) % 24, mm)?;
        }
        O::WeatherNatural => {
            g.clear_weather();
            let _ = g.set_rain_level(None);
            let _ = g.set_snow_level(None);
            say(g, "Météo naturelle");
        }
        O::WeatherRandom => {
            let mut a = Args::new();
            a.bool(false).bool(false);
            report(g, call(g, h::SET_RANDOM_WEATHER_TYPE, &a, 0).is_some(), "Météo aléatoire");
        }
        O::Lightning => g.lightning_flash(),
        O::SnowOn => {
            g.set_snow_level(Some(1.0))?;
            say(g, "Neige activée");
        }
        O::SnowOff => {
            g.set_snow_level(None)?;
            say(g, "Neige effacée");
        }
        O::ExplosionAhead => {
            let at = me.ahead(12.0)?;
            g.add_explosion(at, explosion_tag(val(O::ExplosionType)), 1.0, true, false, 1.0)?;
        }
        O::StopFires => {
            let n = g.extinguish_fires_in_range(me.position()?, 60.0)?;
            say(g, &format!("{n} feu(x) éteint(s)"));
        }
        O::KillPeds | O::FreezePeds | O::UnfreezePeds | O::LaunchPeds | O::Surrender | O::ArmPeds | O::DisarmPeds => {
            let r = if o == O::KillPeds { 50.0 } else { 60.0 };
            let weapons: Vec<Weapon> = if o == O::ArmPeds { g.weapons().into_iter().map(|w| w.weapon).collect() } else { Vec::new() };
            let mut n = 0;
            for p in g.nearby_peds(r)? {
                if p.entity() == me.entity() || DEFENDERS.0.borrow().iter().any(|d| p.entity().handle().ok() == Some(*d)) {
                    continue;
                }
                let Ok(ph) = p.entity().handle() else { continue };
                let ok = match o {
                    O::KillPeds => p.kill().is_ok(),
                    O::FreezePeds => crate::extras::freeze(g, ph, true),
                    O::UnfreezePeds => crate::extras::freeze(g, ph, false),
                    O::LaunchPeds => {
                        let _ = p.activate_physics();
                        p.apply_force(yasmani::query::Force::Impulse, Vec3::new(0.0, 0.0, 40.0), Vec3::new(0.0, 0.0, 0.0), false).is_ok()
                    }
                    O::Surrender => hands_up(g, ph, 15_000),
                    O::ArmPeds => !weapons.is_empty() && g.give_weapon(&p, weapons[rand(g, weapons.len() as u32) as usize], 250).is_ok(),
                    _ => p.remove_all_weapons().is_ok(),
                };
                if ok {
                    n += 1;
                }
            }
            say(g, &format!("{} : {n} personne(s)", label(o)));
        }
        O::FreezeVehs | O::UnfreezeVehs | O::ExplodeVehs | O::RepairVehs | O::LaunchVehs => {
            let mine = me.vehicle()?.map(|v| v.entity());
            let mut n = 0;
            for v in g.nearby_vehicles(60.0)? {
                if Some(v.entity()) == mine {
                    continue;
                }
                let Ok(vh) = v.entity().handle() else { continue };
                let ok = match o {
                    O::FreezeVehs => crate::extras::freeze(g, vh, true),
                    O::UnfreezeVehs => crate::extras::freeze(g, vh, false),
                    O::ExplodeVehs => {
                        let mut a = Args::new();
                        a.handle(vh).bool(true).bool(false).handle(ScriptHandle::NONE);
                        call(g, h::EXPLODE_VEHICLE, &a, 0).is_some()
                    }
                    O::RepairVehs => v.repair().is_ok(),
                    _ => vel_add(&v.entity(), Vec3::new(0.0, 0.0, 25.0)).is_ok(),
                };
                if ok {
                    n += 1;
                }
            }
            say(g, &format!("{} : {n} véhicule(s)", label(o)));
        }
        O::Bodyguard | O::Hitman | O::RandomPed => {
            let humans: Vec<_> = PED_NAMES.iter().filter(|(n, _)| !n.starts_with("a_c_")).collect();
            let model = match g.nearby_peds(80.0)?.iter().find(|p| p.entity() != me.entity()) {
                Some(p) if o != O::RandomPed => p.model()?,
                _ => Model::from_hash(humans[rand(g, humans.len() as u32) as usize].1),
            };
            let role = match o {
                O::Bodyguard => 1,
                O::Hitman => 2,
                _ => val(O::SpawnRole),
            };
            spawn_role(g, model, role);
        }
        O::CloneDefender | O::CloneAttacker => spawn_role(g, me.model()?, if o == O::CloneDefender { 1 } else { 2 }),
        O::Recruit => {
            let peds = g.nearby_peds(20.0)?;
            let p = peds.iter().find(|p| p.entity() != me.entity()).ok_or(Error::Refused("personne à moins de 20 m"))?;
            make_defender(g, p)?;
            say(g, "Garde du corps recruté");
        }
        O::DismissDefenders | O::DismissAttackers => {
            let list = if o == O::DismissDefenders { &DEFENDERS } else { &ATTACKERS };
            let mut n = 0;
            for hd in list.0.borrow_mut().drain(..) {
                if let Ok(e) = g.entity_from_handle(hd) {
                    if e.delete().is_ok() {
                        n += 1;
                    }
                }
            }
            if o == O::DismissDefenders {
                if let Some(id) = SQUAD.0.borrow_mut().take() {
                    g.cancel(id);
                }
            }
            say(g, &format!("{n} renvoyé(s)"));
        }
        O::OrderFollow => {
            restart_squad(g)?;
            say(g, "Ordre : suivez-moi");
        }
        O::OrderAttack | O::OrderHold | O::OrderHandsUp => {
            if o != O::OrderFollow {
                if let Some(id) = SQUAD.0.borrow_mut().take() {
                    g.cancel(id);
                }
            }
            let at = me.position()?;
            for &d in DEFENDERS.0.borrow().iter() {
                let Some(p) = g.ped_from_handle(d) else { continue };
                let _ = match o {
                    O::OrderAttack => p.fight_nearby(at, 60.0).map(drop),
                    O::OrderHold => p.stand_still(None).map(drop),
                    _ => {
                        hands_up(g, d, 15_000);
                        Ok(())
                    }
                };
            }
            say(g, label(o).as_str());
        }
        O::Panic => panic_button(g)?,
        O::SkipStep => skip_step(g)?,
        O::Cash1k | O::Cash10k | O::Cash100k | O::Cash1m => {
            let amount = match o {
                O::Cash1k => 1_000,
                O::Cash10k => 10_000,
                O::Cash100k => 100_000,
                _ => 1_000_000,
            };
            me.give_cash(amount)?;
            say(g, &format!("+{amount} $"));
        }
        O::Inspect => crate::inspect(g)?,
        O::Look => crate::look(g)?,
        O::StopShake => g.stop_shaking_gameplay_camera(),
        O::ClearFx => {
            call(g, h::ANIMPOSTFX_STOP_ALL, &Args::new(), 0);
            g.clear_timecycle_modifier();
            set_val(O::Filter, 0);
            say(g, "Effets d'écran effacés");
        }
        O::RadioNext => {
            call(g, h::SKIP_RADIO_FORWARD, &Args::new(), 0);
        }
        O::ClearKeys => {
            for (k, _) in KEYBINDS {
                set_val(*k, 0);
                let _ = g.store().remove(&format!("kb.{}", *k as usize));
            }
            say(g, "Raccourcis effacés");
        }
        O::ClearFavourites => {
            for (k, _) in g.store().with_prefix("fav.") {
                g.store().remove(&format!("fav.{k}"));
            }
            say(g, "Favoris effacés");
        }
        O::ResetAll => {
            reset_all(g);
            say(g, "Tout est remis par défaut");
        }
        O::About => say(g, concat!("Yasmani Menu ", env!("CARGO_PKG_VERSION"), " (GPL-3.0). Options de Menyoo DX12 : voir MENYOO-PARITY.md")),
        O::KbGod => {
            let on = !me.is_invincible()?;
            me.set_invincible(on)?;
            say(g, &format!("Invincibilité : {}", if on { "activée" } else { "désactivée" }));
        }
        O::KbRepair => {
            my_vehicle(g).ok_or(Error::Refused("tu n'es pas dans un véhicule"))?.repair()?;
            say(g, "Véhicule réparé");
        }
        O::KbRagdoll => {
            me.set_can_ragdoll(true)?;
            let _ = me.activate_physics();
            me.apply_force(yasmani::query::Force::Impulse, Vec3::new(0.0, 0.0, 6.0) + (me.ahead(1.0)? - me.position()?) * 4.0, Vec3::new(0.0, 0.0, 0.5), false)?;
        }
        _ => crate::plus::act(g, o)?,
    }
    Ok(())
}

/// Switches every toggle of this module off, and values back to their defaults.
pub fn reset_all(g: &Game<'_>) {
    for &o in ALL {
        if on(o) {
            set_on(o, false);
            release(g, o);
        }
        if !is_keybind(o) {
            VALS[o as usize].store(i32::MIN, Relaxed);
        }
    }
    let _ = g.set_slow_motion(None);
    f32_only(g, h::SET_TIME_SCALE, 1.0);
    set_on(O::SpawnInside, true);
}

// ---- Peds ----------------------------------------------------------------------------------------

/// Spawns `model` 3 m ahead: role 0 neutral, 1 bodyguard, 2 attacker. Retried while it streams in.
fn spawn_role(g: &Game<'_>, model: Model, role: i32) {
    g.after(0, move |g| {
        let me = g.player()?;
        let at = me.ahead(3.0)?;
        let ped = g.spawn_ped(model, at, me.heading()? + core::f32::consts::PI)?;
        // A fresh ped can come without clothes or body (only its weapon shows): dress it from
        // its model's outfits a moment later.
        let made = ped.entity().handle()?;
        g.after(300, move |g| {
            if g.ped_from_handle(made).is_some() {
                crate::raw::apply_outfit(g, made, 0, false);
            }
            Ok(())
        });
        match role {
            1 => {
                make_defender(g, &ped)?;
                say(g, "Garde du corps invoqué");
            }
            2 => {
                arm(g, &ped);
                let hd = ped.entity().handle()?;
                ATTACKERS.0.borrow_mut().push(hd);
                let _ = ped.fight(&me);
                say(g, "Attaquant invoqué");
            }
            _ => say(g, "PNJ créé"),
        }
        Ok(())
    });
}

fn arm(g: &Game<'_>, p: &yasmani::Ped<'_>) {
    let list: Vec<Weapon> = g.weapons().into_iter().map(|w| w.weapon).collect();
    for _ in 0..4 {
        if list.is_empty() || g.give_weapon(p, list[rand(g, list.len() as u32) as usize], 500).is_ok() {
            break;
        }
    }
}

/// The bodyguards the trainer made (for the second-pass pages).
pub(crate) fn defenders() -> Vec<ScriptHandle> {
    DEFENDERS.0.borrow().clone()
}

pub(crate) fn make_bodyguard(g: &Game<'_>, p: &yasmani::Ped<'_>) -> Result<()> {
    make_defender(g, p)
}

fn make_defender(g: &Game<'_>, p: &yasmani::Ped<'_>) -> Result<()> {
    let hd = p.entity().handle()?;
    arm(g, p);
    let _ = p.set_relationship_group(RelationshipGroup::PLAYER);
    let _ = g.set_relationship_both(RelationshipGroup::PLAYER, RelationshipGroup::PLAYER, Relationship::Companion);
    {
        let mut d = DEFENDERS.0.borrow_mut();
        d.retain(|&x| g.ped_from_handle(x).is_some());
        if !d.contains(&hd) {
            d.push(hd);
        }
    }
    if on(O::DefendersInvincible) {
        e_bool(g, h::SET_ENTITY_INVINCIBLE, hd, true);
    }
    restart_squad(g)
}

fn restart_squad(g: &Game<'_>) -> Result<()> {
    if let Some(id) = SQUAD.0.borrow_mut().take() {
        g.cancel(id);
    }
    let me = g.player()?;
    let mut squad = g.squad(&me)?.formation(Formation::Wedge, 2.0).gait(Gait::Run).defend(40.0);
    let list = DEFENDERS.0.borrow().clone();
    let mut any = false;
    for d in list.iter().take(15) {
        if let Some(p) = g.ped_from_handle(*d) {
            squad = squad.member(&p)?;
            any = true;
        }
    }
    if any {
        *SQUAD.0.borrow_mut() = Some(squad.start());
    }
    Ok(())
}

fn become_model(g: &Game<'_>, model: Model, name: String) {
    g.after(0, move |g| {
        g.set_player_model(model)?;
        say(g, &format!("Tu joues {name}"));
        Ok(())
    });
}

/// A list of named ped models (people, animals or the spawner's), filtered by `query`.
fn ped_list_page(id: u32, query: &str) -> Page {
    let q = query.to_ascii_lowercase();
    let rows = PED_NAMES
        .iter()
        .filter(|(n, _)| match id {
            P_ANIMALS => n.starts_with("a_c_"),
            P_SKINS => !n.starts_with("a_c_"),
            _ => true,
        })
        .filter(|(n, _)| q.is_empty() || n.contains(q.as_str()))
        .map(|(n, k)| Row::action(*n).detail(format!("{k:016X}")))
        .collect();
    let title = match id {
        P_ANIMALS => "Jouer en animal",
        P_SKINS => "Jouer n'importe quel PNJ",
        _ => "Générateur de PNJ",
    };
    Page::new(id, title, rows).with_search()
}

// ---- Saved places and outfits --------------------------------------------------------------------

fn saved_page(g: &Game<'_>) -> Page {
    let mut rows = alloc::vec![Row::toggle("Mode suppression de signets", on(O::SubSaved)).description("Activé : choisir un lieu le supprime.")];
    for (name, _) in g.store().with_prefix("tp.") {
        rows.push(Row::action(name).description("Te téléporte à ce lieu."));
    }
    if rows.len() == 1 {
        rows.push(Row::action("(aucun lieu)").description("Téléportation › Sauvegarder un signet de téléportation."));
    }
    Page::new(P_SAVED, "Lieux sauvegardés", rows)
}

fn saved_event(g: &Game<'_>, menu: &mut Menu, row: usize) -> Result<()> {
    if row == 0 {
        return Ok(());
    }
    let Some(name) = menu.page().and_then(|p| p.rows.get(row)).map(|r| r.label.clone()) else { return Ok(()) };
    let key = format!("tp.{name}");
    let Some(v) = g.store().get(&key) else { return Ok(()) };
    if on(O::SubSaved) {
        g.store().remove(&key);
        say(g, &format!("Lieu supprimé : {name}"));
        if let Some(p) = menu.page_mut() {
            *p = saved_page(g);
        }
        return Ok(());
    }
    let f: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
    if f.len() >= 3 {
        go(g, Vec3::new(f[0], f[1], f[2]))?;
        if let (Some(&hd), Ok(me)) = (f.get(3), g.player()) {
            let _ = me.set_heading(hd);
        }
        say(g, &format!("Téléporté : {name}"));
    }
    Ok(())
}

fn outfits_page(g: &Game<'_>) -> Page {
    let n = g.store().get("outfits").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let mut rows: Vec<Row> = (1..=n)
        .filter(|i| g.store().get(&format!("outfit.saved.{i}")).is_some())
        .map(|i| Row::action(format!("Tenue {i}")).description("Porte cette tenue."))
        .collect();
    if rows.is_empty() {
        rows.push(Row::action("(aucune tenue)").description("Apparence › Sauvegarder la tenue actuelle."));
    }
    Page::new(P_OUTFITS, "Tenues sauvegardées", rows)
}

fn outfit_event(g: &Game<'_>, row: usize) -> Result<()> {
    let n = g.store().get("outfits").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let ids: Vec<usize> = (1..=n).filter(|i| g.store().get(&format!("outfit.saved.{i}")).is_some()).collect();
    let Some(&i) = ids.get(row) else { return Ok(()) };
    let list = g.store().get(&format!("outfit.saved.{i}"));
    crate::dress(g, &format!("Tenue {i}"), list, true)?;
    say(g, &format!("Tenue {i} portée"));
    Ok(())
}

// ---- Timers, hotkeys, HUD ------------------------------------------------------------------------

/// Starts the hold timers and loads the saved settings (the trainer's start hook).
pub fn start(g: &Game<'_>) {
    set_on(O::SpawnInside, g.store().get_bool("spawn.inside").unwrap_or(true));
    if let Some(on) = g.store().get_bool("menu.sounds") {
        yasmani::menu::SOUNDS.store(on, Relaxed);
    }
    for (k, _) in KEYBINDS {
        if let Some(v) = g.store().get_i64(&format!("kb.{}", *k as usize)) {
            set_val(*k, (v as i32).clamp(0, KEYS.len() as i32 - 1));
        }
    }
    crate::theme::start(g);
    g.every(1, |g| {
        tick(g, true);
        Ok(Flow::Continue)
    });
    g.every(500, |g| {
        tick(g, false);
        Ok(Flow::Continue)
    });
}

/// One pass over the held toggles; every frame also the hotkeys, the rises and the density holds.
pub fn tick(g: &Game<'_>, frame: bool) {
    for &o in ALL {
        if on(o) {
            hold(g, o, frame);
            crate::plus::hold(g, o, frame);
        }
    }
    crate::plus::tick(g, frame);
    if !frame {
        hud(g);
        return;
    }
    if crate::NOCLIP_ON.load(Relaxed) {
        crate::noclip_tick(g);
    }
    if crate::extras::TK_ON.load(Relaxed) {
        crate::extras::tk_tick(g);
    }
    if !on(O::SuperJump) {
        let v = f32::from_bits(LIFT.load(Relaxed));
        if v > 0.0 {
            if let Ok(me) = g.player() {
                launch_step(g, &me, g.now_ms(), v);
            }
        }
    }
    let pd = val(O::PedDensity);
    if pd != 10 {
        let f = pd as f32 / 10.0;
        f32_only(g, h::SET_PED_DENSITY_MULTIPLIER_THIS_FRAME, f);
        f32_only(g, h::SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME, f);
    }
    hotkeys(g);
}

fn hotkeys(g: &Game<'_>) {
    let mut held = 0u32;
    let before = KEYS_HELD.load(Relaxed);
    for (i, &(kb, target)) in KEYBINDS.iter().enumerate() {
        let Some(Some(key)) = KEYS.get(val(kb) as usize) else { continue };
        if !controls::key_down(g, *key) {
            continue;
        }
        held |= 1 << i;
        if before & (1 << i) != 0 || g.menu_is_open() {
            continue;
        }
        let r = match def(target).kind {
            K::Tog => switch(g, target, !state(g, target)),
            _ => act(g, target),
        };
        if let Err(e) = r {
            say(g, &format!("{} : {e}", label(target)));
        }
    }
    KEYS_HELD.store(held, Relaxed);
}

/// The HUD line (coordinates, speed, clock, FPS, compass) as help text, refreshed every 500 ms.
fn hud(g: &Game<'_>) {
    if ![O::HudCoords, O::HudSpeed, O::HudClock, O::HudFps, O::HudCompass].iter().any(|&o| on(o)) {
        return;
    }
    let Ok(me) = g.player() else { return };
    let mut parts: Vec<String> = Vec::new();
    if on(O::HudCoords) {
        if let Ok(p) = me.position() {
            parts.push(format!("X {:.1} Y {:.1} Z {:.1} H {:.0}°", p.x, p.y, p.z, me.heading().unwrap_or(0.0).to_degrees()));
        }
    }
    if on(O::HudSpeed) {
        let ms = match me.vehicle().ok().flatten() {
            Some(v) => v.speed().unwrap_or(0.0),
            None => me.speed().unwrap_or(0.0),
        };
        parts.push(if val(O::SpeedUnit) == 0 { format!("{:.0} km/h", ms * 3.6) } else { format!("{:.0} mph", ms * 2.237) });
    }
    if on(O::HudClock) {
        let (hh, mm) = g.clock();
        parts.push(format!("{hh:02}:{mm:02}"));
    }
    if on(O::HudFps) {
        let ft = yasmani::commands::frame_time(g);
        if ft > 0.0 {
            parts.push(format!("{:.0} FPS", 1.0 / ft));
        }
    }
    if on(O::HudCompass) {
        let mut deg = 360.0 - me.heading().unwrap_or(0.0).to_degrees();
        while deg < 0.0 {
            deg += 360.0;
        }
        while deg >= 360.0 {
            deg -= 360.0;
        }
        const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SO", "O", "NO"];
        parts.push(String::from(DIRS[(((deg + 22.5) / 45.0) as usize) % 8]));
    }
    let _ = g.help_text(&parts.join("   "), 700);
}

/// Puts back what this module changed (the trainer's unload hook).
pub fn on_unload(g: &Game<'_>) {
    reset_all(g);
    if let Some(id) = SQUAD.0.borrow_mut().take() {
        g.cancel(id);
    }
}

/// Cash effects of the game, as (effect pack, effect) pairs to try: names from scripthook-vi's
/// script hashes. The first pair whose effect is in memory once its pack loaded is used.
const CASH_EFFECTS: &[(&str, &str)] = &[
    ("scr_ws_sv", "scr_ws_sv_flying_cash_flying"),
    ("scr_ws_sv_flying_cash_flying", "scr_ws_sv_flying_cash_flying"),
    ("scr_arc_bb", "scr_arc_bb_crate_dst_cash"),
    ("scr_arc_bb_crate", "scr_arc_bb_crate_dst_cash"),
    ("scr_arc", "scr_arc_bb_crate_dst_cash"),
    ("scr_arc_bb_crate_dst_cash", "scr_arc_bb_crate_dst_cash"),
    ("scr_ws_sv", "scr_ws_sv_flying_cash"),
];
/// How many cash clouds run at once; the oldest is removed first.
const CASH_CLOUDS: usize = 10;
static CASH_AT: AtomicU64 = AtomicU64::new(0);
static CASH_LOGGED: AtomicU64 = AtomicU64::new(0);
static CASH_PAID_AT: AtomicU64 = AtomicU64::new(0);
static CASH_RUNNING: Shared<Vec<LoopedEffect>> = Shared(RefCell::new(Vec::new()));

/// While "Pluie d'argent" is on: a new cloud of notes above the player every 350 ms, and
/// 1 000 $ in the wallet every second.
fn money_rain(g: &Game<'_>) {
    let now = g.now_ms();
    if now.saturating_sub(CASH_PAID_AT.load(Relaxed)) >= 1000 {
        CASH_PAID_AT.store(now, Relaxed);
        if let Ok(me) = g.player() {
            let _ = me.give_cash(1000);
        }
    }
    if now.saturating_sub(CASH_AT.load(Relaxed)) < 350 {
        return;
    }
    CASH_AT.store(now, Relaxed);
    let mut found = None;
    for &(pack, name) in CASH_EFFECTS {
        let _ = g.request_asset(Asset::particle_asset(pack));
        let effect = ParticleEffect::from_name(name);
        if g.is_particle_effect_loaded(effect) {
            found = Some((pack, name, effect));
            break;
        }
    }
    // Said every few seconds in the log, to tell which pair works.
    if now.saturating_sub(CASH_LOGGED.load(Relaxed)) >= 5000 {
        CASH_LOGGED.store(now, Relaxed);
        let listed = g.particle_effects().len();
        match found {
            Some((pack, name, _)) => yasmani::log!("money rain: using {pack} / {name} ({listed} effects listed)"),
            None => yasmani::log!("money rain: no cash effect in memory ({listed} effects listed)"),
        }
    }
    let Some((_, _, effect)) = found else { return };
    let Ok(p) = here(g) else { return };
    let dx = rand(g, 80) as f32 / 10.0 - 4.0;
    let dy = rand(g, 80) as f32 / 10.0 - 4.0;
    let dz = 2.5 + rand(g, 20) as f32 / 10.0;
    let at = p + Vec3::new(dx, dy, dz);
    let options = EffectOptions { scale: 2.0, ..EffectOptions::default() };
    match g.start_looped_effect(effect, at, options) {
        Ok(handle) => {
            let mut running = CASH_RUNNING.0.borrow_mut();
            running.push(handle);
            while running.len() > CASH_CLOUDS {
                let old = running.remove(0);
                g.remove_looped_effect(old);
            }
        }
        Err(_) => {
            let _ = g.play_particle_effect(effect, at, options);
        }
    }
}

fn money_rain_stop(g: &Game<'_>) {
    for handle in CASH_RUNNING.0.borrow_mut().drain(..) {
        g.remove_looped_effect(handle);
    }
    for &(pack, _) in CASH_EFFECTS {
        g.release_asset(Asset::particle_asset(pack));
    }
}

static CUTSCENE_AT: AtomicU64 = AtomicU64::new(0);

/// While "Passer les cinématiques automatiquement" is on: a running cutscene is skipped.
/// (Missions are not passed by themselves: the game gives no sure way to know one is running,
/// and the skip answers "done" in free roam too.)
fn auto_missions(g: &Game<'_>) {
    let now = g.now_ms();
    if now.saturating_sub(CUTSCENE_AT.load(Relaxed)) >= 1500 {
        CUTSCENE_AT.store(now, Relaxed);
        if matches!(g.skip_cutscene(), Ok(true)) {
            say(g, "Cinématique passée");
        }
    }
}

/// Where the missions the map offers are: the blips of type `BLIP_STYLE_MISSION`, and those
/// carrying `BLIP_MODIFIER_MISSION`.
fn mission_markers(g: &Game<'_>) -> Vec<Vec3> {
    let mission = BlipType::named("BLIP_STYLE_MISSION");
    let modifier = BlipType::named("BLIP_MODIFIER_MISSION");
    let mut out: Vec<Vec3> = Vec::new();
    for (blip, info) in g.all_blips() {
        if info.kind != mission && !g.blip_styles(blip).contains(&modifier) {
            continue;
        }
        let Some(p) = info.position else { continue };
        // Parked far outside the map: not a place to go.
        if p.x.abs() > 20000.0 || p.y.abs() > 20000.0 {
            continue;
        }
        if !out.iter().any(|&q| (q - p).length() < 10.0) {
            out.push(p);
        }
    }
    out
}

static RUN_PHASE: AtomicU32 = AtomicU32::new(0);
static RUN_SINCE: AtomicU64 = AtomicU64::new(0);
static RUN_VISITED: Shared<Vec<(Vec3, u64)>> = Shared(RefCell::new(Vec::new()));

/// While "Faire toutes les missions" is on: go to the nearest mission not tried lately, give it
/// 10 s to start (skipping its cutscenes), pass it, leave 12 s for the ending, and again.
fn all_missions(g: &Game<'_>) {
    let now = g.now_ms();
    let phase = RUN_PHASE.load(Relaxed);
    let since = now.saturating_sub(RUN_SINCE.load(Relaxed));
    if phase != 0 && now.saturating_sub(CUTSCENE_AT.load(Relaxed)) >= 1500 {
        CUTSCENE_AT.store(now, Relaxed);
        let _ = g.skip_cutscene();
    }
    let next = |p: u32| {
        RUN_PHASE.store(p, Relaxed);
        RUN_SINCE.store(now, Relaxed);
    };
    match phase {
        // In a vehicle: get out first (the teleport would leave the player in the seat).
        0 if in_vehicle(g) => {
            if let Ok(ped) = g.player() {
                if let Ok(Some(v)) = ped.vehicle() {
                    let _ = ped.warp_out_of_vehicle(&v);
                }
            }
            next(3);
        }
        3 if since >= 4_000 => next(4),
        // Looking for a mission (at most once every 10 s when there is none). Phase 4: after
        // getting out; if still seated, the vehicle is taken along.
        0 | 4 => {
            let Ok(me) = here(g) else { return };
            RUN_VISITED.0.borrow_mut().retain(|&(_, at)| now.saturating_sub(at) < 180_000);
            let target = mission_markers(g)
                .into_iter()
                .filter(|&p| !RUN_VISITED.0.borrow().iter().any(|&(q, _)| (q - p).length() < 10.0))
                .min_by(|&a, &b| (a - me).length().total_cmp(&(b - me).length()));
            let Some(target) = target else {
                if since >= 8_000 {
                    RUN_SINCE.store(now, Relaxed);
                    unstick(g);
                }
                return;
            };
            RUN_VISITED.0.borrow_mut().push((target, now));
            if go(g, target + Vec3::new(0.0, 0.0, 1.0)).is_ok() {
                yasmani::log!("all missions: to ({:.0}, {:.0}, {:.0})", target.x, target.y, target.z);
                say(g, "En route vers la mission suivante");
                next(1);
            }
        }
        1 if since >= 10_000 => {
            match g.skip_mission() {
                // Only the save says whether it worked (the overlay announces that).
                Ok(true) => say(g, "J'essaie de valider la mission"),
                _ => say(g, "La mission n'a pas démarré, je passe à la suivante"),
            }
            next(2);
        }
        2 if since >= 12_000 => next(0),
        _ => {}
    }
}

static UNSTICK_STEP: AtomicU32 = AtomicU32::new(0);

/// No mission marker left to go to, usually because one is running and waits for the player:
/// try one way out after another.
fn unstick(g: &Game<'_>) {
    let Ok(me) = g.player() else { return };
    match UNSTICK_STEP.fetch_add(1, Relaxed) % 4 {
        0 => {
            let _ = g.skip_cutscene();
            say(g, "Déblocage : je passe la cinématique");
        }
        // "Go and see someone": walk to the nearest person.
        1 => {
            let Ok(at) = me.position() else { return };
            let nearest = g.nearby_peds(25.0).ok().and_then(|l| {
                l.iter()
                    .filter(|p| p.entity() != me.entity())
                    .filter_map(|p| p.position().ok())
                    .min_by(|a, b| (*a - at).length().total_cmp(&(*b - at).length()))
            });
            if let Some(p) = nearest {
                let _ = me.go_to(p, Gait::Walk);
                say(g, "Déblocage : je vais voir la personne la plus proche");
            }
        }
        // "Go in": a few steps forward.
        2 => {
            if let Ok(p) = me.ahead(5.0) {
                let _ = me.go_to(p, Gait::Walk);
                say(g, "Déblocage : j'avance");
            }
        }
        _ => {
            let _ = g.set_always_offer_skip_checkpoint(true);
            let _ = g.skip_mission();
            say(g, "Déblocage : j'essaie de passer l'étape");
        }
    }
}

fn all_missions_stop() {
    RUN_PHASE.store(0, Relaxed);
    RUN_SINCE.store(0, Relaxed);
    RUN_VISITED.0.borrow_mut().clear();
}

fn in_vehicle(g: &Game<'_>) -> bool {
    let Ok(p) = g.player() else { return false };
    let seated = matches!(p.vehicle(), Ok(Some(_)));
    seated
}

/// How many men the gang has.
const GANG_SIZE: usize = 3;
static GANG_AT: AtomicU64 = AtomicU64::new(0);
static GANG_SEATED: AtomicBool = AtomicBool::new(false);

/// While "Mon gang" is on: keep three armed men, put them in the player's vehicle when he
/// drives, and have them follow on foot (and fight) otherwise.
fn gang(g: &Game<'_>) {
    let now = g.now_ms();
    if now.saturating_sub(GANG_AT.load(Relaxed)) < 1_500 {
        return;
    }
    GANG_AT.store(now, Relaxed);
    DEFENDERS.0.borrow_mut().retain(|&x| g.ped_from_handle(x).is_some());
    if DEFENDERS.0.borrow().len() < GANG_SIZE {
        // One at a time: the game needs a moment between two spawns.
        let humans: Vec<_> = PED_NAMES.iter().filter(|(n, _)| !n.starts_with("a_c_")).collect();
        let nearby = g.nearby_peds(60.0).ok().and_then(|l| {
            let me = g.player().ok()?;
            l.iter().find(|p| p.entity() != me.entity()).and_then(|p| p.model().ok())
        });
        let model = nearby.unwrap_or_else(|| Model::from_hash(humans[rand(g, humans.len() as u32) as usize].1));
        spawn_role(g, model, 1);
        return;
    }
    let Ok(me) = g.player() else { return };
    let list = DEFENDERS.0.borrow().clone();
    // Left behind on foot (a teleport): bring them back.
    if let (Ok(None), Ok(at), Ok(behind)) = (me.vehicle(), me.position(), me.ahead(-2.5)) {
        for &d in &list {
            let Some(p) = g.ped_from_handle(d) else { continue };
            if p.position().is_ok_and(|x| (x - at).length() > 60.0) {
                let _ = p.teleport(behind);
            }
        }
    }
    match me.vehicle() {
        Ok(Some(car)) => {
            if !GANG_SEATED.swap(true, Relaxed) {
                if let Some(id) = SQUAD.0.borrow_mut().take() {
                    g.cancel(id);
                }
                say(g, "Ton gang monte avec toi");
            }
            // One man per passenger seat the vehicle really has (asking for a seat it lacks
            // crashes the game); the others wait and are brought back later.
            let seats = car.passenger_seats().unwrap_or(0).min(GANG_SIZE as u32) as u8;
            let mut next = 0;
            for &d in &list {
                let Some(p) = g.ped_from_handle(d) else { continue };
                if !matches!(p.vehicle(), Ok(None)) {
                    continue;
                }
                while next < seats && !car.is_seat_free(Seat::Passenger(next)).unwrap_or(false) {
                    next += 1;
                }
                if next >= seats {
                    break;
                }
                // Straight onto the seat: walking in, they open the driver's door and
                // pull the player out.
                let _ = p.put_in_vehicle(&car, Seat::Passenger(next));
                next += 1;
            }
        }
        _ => {
            if GANG_SEATED.swap(false, Relaxed) {
                for &d in &list {
                    let Some(p) = g.ped_from_handle(d) else { continue };
                    let car = p.vehicle();
                    if let Ok(Some(v)) = car {
                        let _ = p.leave_vehicle(&v);
                    }
                }
                let _ = restart_squad(g);
            }
        }
    }
}

fn gang_stop(g: &Game<'_>) {
    GANG_SEATED.store(false, Relaxed);
    let _ = act(g, O::DismissDefenders);
}

/// Where the safehouse was last seen (x, y, z as bits; zero: never).
static HOME: [AtomicU32; 3] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];

/// The panic button: out of trouble in one press.
fn panic_button(g: &Game<'_>) -> Result<()> {
    let me = g.player()?;
    let _ = me.set_wanted_level(0);
    let _ = me.heal();
    if let Some(car) = my_vehicle(g) {
        let _ = car.repair();
    }
    let safe = BlipType::named("BLIP_STYLE_SAFEHOUSE");
    let home = g
        .all_blips()
        .into_iter()
        .filter(|(_, i)| i.kind == safe)
        .filter_map(|(_, i)| i.position)
        // (0, 0): the marker of a safehouse the player is inside, not a place.
        .find(|p| p.x.abs() < 20000.0 && p.y.abs() < 20000.0 && (p.x.abs() > 1.0 || p.y.abs() > 1.0));
    // Inside the safehouse its marker leaves the map: use where it was last seen.
    if let Some(p) = home {
        for (slot, v) in HOME.iter().zip([p.x, p.y, p.z]) {
            slot.store(v.to_bits(), Relaxed);
        }
    }
    let [x, y, z] = [0, 1, 2].map(|i| f32::from_bits(HOME[i].load(Relaxed)));
    let home = home.or_else(|| (x != 0.0 || y != 0.0).then(|| Vec3::new(x, y, z)));
    match home {
        Some(p) => {
            go(g, p + Vec3::new(0.0, 0.0, 1.0))?;
            say(g, "Tu es à la planque, sain et sauf");
        }
        None => say(g, "Recherche effacée et vie rendue (pas de planque sur la carte)"),
    }
    Ok(())
}

/// While "Rouler sur l'eau" is on: a vehicle over water is held at the surface and driven by
/// hand (the wheels get no grip there).
fn water_drive(g: &Game<'_>) {
    let Some(car) = my_vehicle(g) else { return };
    let e = car.entity();
    let Ok(pos) = e.position() else { return };
    let Ok(Some(water)) = g.water_height(pos) else { return };
    // Well above the water (a bridge): leave the vehicle alone.
    if pos.z > water + 1.6 {
        return;
    }
    let Ok(vel) = e.velocity() else { return };
    let (Ok(heading), Ok(handle)) = (e.heading(), e.handle()) else { return };
    // The way the nose points, seen from above: taken from the right side, which stays
    // level even when the car is tipped.
    let Ok([right, _, _]) = e.basis() else { return };
    let flat = Vec3::new(-right.y, right.x, 0.0);
    let flat = flat * (1.0 / flat.length().max(0.01));
    let along = vel.x * flat.x + vel.y * flat.y;
    let gas = controls::value(g, controls::VEH_ACCELERATE);
    let brake = controls::value(g, Control::named("INPUT_VEH_BRAKE"));
    let speed = if gas > 0.1 {
        (along + 0.6 * gas).min(30.0)
    } else if brake > 0.1 {
        (along - 0.8 * brake).max(-8.0)
    } else {
        along * 0.985
    };
    let steer = controls::value(g, Control::named("INPUT_VEH_MOVE_LR"));
    let turn = if steer.abs() > 0.1 && speed.abs() > 0.5 { -steer * 0.025 * speed.signum() } else { 0.0 };
    // Held level (left to the water the car stands on its nose). Turning it stops it, so
    // this comes before the speed is set, and only when there is something to correct.
    let tipped = e.basis().is_ok_and(|[_, _, up]| up.z < 0.97);
    if tipped || turn != 0.0 {
        crate::extras::set_rotation(g, handle, Vec3::new(0.0, 0.0, (heading + turn).to_degrees()));
    }
    // Already under (it was switched on late): straight back to the surface.
    if pos.z < water - 0.8 {
        let _ = car.set_position(Vec3::new(pos.x, pos.y, water + 0.7));
    }
    let lift = ((water + 0.7 - pos.z) * 5.0).clamp(-3.0, 6.0);
    let _ = e.set_velocity(flat * speed + Vec3::new(0.0, 0.0, lift));
}

/// How much each fallen body carries, and how many are kept (older ones are removed).
const CORPSE_CASH: u32 = 10_000;
const CORPSE_MAX: usize = 12;
static CORPSE_AT: AtomicU64 = AtomicU64::new(0);
static CORPSES: Shared<Vec<ScriptHandle>> = Shared(RefCell::new(Vec::new()));

/// Walking over a fallen body takes its money (and clears the body).
fn loot_corpses(g: &Game<'_>) {
    let Ok(me) = g.player() else { return };
    let Ok(at) = me.position() else { return };
    let found = CORPSES.0.borrow().iter().copied().find(|&h| {
        g.ped_from_handle(h).and_then(|p| p.position().ok()).is_some_and(|x| (x - at).length() < 1.6)
    });
    let Some(body) = found else { return };
    CORPSES.0.borrow_mut().retain(|&h| h != body);
    if let Ok(e) = g.entity_from_handle(body) {
        let _ = e.delete();
    }
    if me.give_cash(CORPSE_CASH).is_ok() {
        say(g, &format!("+{CORPSE_CASH} $ ramassés"));
    }
}

/// While "Pluie de cadavres riches" is on: every second or so, a body with money on it falls
/// somewhere around the player.
fn corpse_rain(g: &Game<'_>) {
    loot_corpses(g);
    let now = g.now_ms();
    if now.saturating_sub(CORPSE_AT.load(Relaxed)) < 1_200 {
        return;
    }
    CORPSE_AT.store(now, Relaxed);
    let Ok(me) = g.player() else { return };
    let Ok(at) = me.position() else { return };
    // The model of someone around is already in memory.
    let nearby = g.nearby_peds(80.0).ok().and_then(|l| l.iter().find(|p| p.entity() != me.entity()).and_then(|p| p.model().ok()));
    let model = nearby.unwrap_or_else(|| {
        let humans: Vec<_> = PED_NAMES.iter().filter(|(n, _)| !n.starts_with("a_c_")).collect();
        Model::from_hash(humans[rand(g, humans.len() as u32) as usize].1)
    });
    let offset = Vec3::new(rand(g, 13) as f32 - 6.0, rand(g, 13) as f32 - 6.0, 9.0);
    g.after(0, move |g| {
        let ped = g.spawn_ped(model, at + offset, 0.0)?;
        let body = ped.entity().handle()?;
        // Dressed, paid and dropped a moment later, once the game has set it up.
        g.after(300, move |g| {
            let Some(p) = g.ped_from_handle(body) else { return Ok(()) };
            crate::raw::apply_outfit(g, body, 0, false);
            let _ = p.give_cash(CORPSE_CASH);
            let _ = p.kill();
            Ok(())
        });
        let mut list = CORPSES.0.borrow_mut();
        list.push(body);
        if list.len() > CORPSE_MAX {
            let old = list.remove(0);
            if let Ok(e) = g.entity_from_handle(old) {
                let _ = e.delete();
            }
        }
        Ok(())
    });
}

/// The game's own bags of money: a duffle bag, bagged bundles and straps of notes.
const BAG_MODELS: [u64; 3] = [0xCC8B_2EC5_037E_818D, 0x2575_6653_43C6_93A1, 0x96CB_FC24_7494_1578];
/// The most one gift can be (the game keeps what the wallet holds).
const BAG_CASH: u32 = 10_000_000;
const BAG_MAX: usize = 20;
static BAG_AT: AtomicU64 = AtomicU64::new(0);
static BAG_STEP_AT: AtomicU64 = AtomicU64::new(0);

/// A bag in the world: its object, its model, where it is and the ground it falls to.
#[derive(Clone, Copy)]
struct Bag {
    object: ScriptHandle,
    model: u64,
    at: Vec3,
    floor: f32,
}
static BAGS: Shared<Vec<Bag>> = Shared(RefCell::new(Vec::new()));

fn delete_handle(g: &Game<'_>, h: ScriptHandle) {
    if let Ok(e) = g.entity_from_handle(h) {
        let _ = e.delete();
    }
}

/// Every frame while "Pluie de sacs de billets" is on: drop the bags, and give the money of the
/// ones walked over. These props can't be moved once made, so falling is done by making each one
/// again a bit lower and removing the old one.
fn bags_fall(g: &Game<'_>) {
    let Ok(me) = g.player() else { return };
    let Ok(at) = me.position() else { return };
    let now = g.now_ms();
    let step = now.saturating_sub(BAG_STEP_AT.load(Relaxed)) >= 70;
    if step {
        BAG_STEP_AT.store(now, Relaxed);
    }
    let mut list = BAGS.0.borrow().clone();
    list.retain_mut(|bag| {
        if bag.at.z > bag.floor {
            if step {
                let to = Vec3::new(bag.at.x, bag.at.y, (bag.at.z - 0.6).max(bag.floor));
                if let Ok(lower) = g.spawn_object_streaming(Model::from_hash(bag.model), to, 0.0) {
                    if let Ok(h) = lower.entity().handle() {
                        delete_handle(g, bag.object);
                        bag.object = h;
                        bag.at = to;
                    }
                }
            }
            return true;
        }
        let near = (Vec3::new(bag.at.x, bag.at.y, at.z) - at).length() < 1.3 && (at.z - bag.at.z).abs() < 2.5;
        if near {
            delete_handle(g, bag.object);
            match me.give_cash(BAG_CASH) {
                Ok(()) => say(g, "Sac ramassé : portefeuille rempli"),
                Err(_) => say(g, "Portefeuille plein : va déposer chez toi (F3)"),
            }
        }
        !near
    });
    *BAGS.0.borrow_mut() = list;
}

/// A new bag every second or so, somewhere around the player.
fn bag_rain(g: &Game<'_>) {
    let now = g.now_ms();
    if now.saturating_sub(BAG_AT.load(Relaxed)) < 900 {
        return;
    }
    BAG_AT.store(now, Relaxed);
    let Ok(me) = g.player() else { return };
    let Ok(at) = me.position() else { return };
    // Ahead and to the sides, not on the player's head.
    let side = |n: u32| if n < 5 { n as f32 - 6.0 } else { n as f32 - 3.0 };
    let from = at + Vec3::new(side(rand(g, 10)), side(rand(g, 10)), 5.0);
    let model = BAG_MODELS[rand(g, BAG_MODELS.len() as u32) as usize];
    let Ok(made) = g.spawn_object_streaming(Model::from_hash(model), from, 0.0) else { return };
    let Ok(object) = made.entity().handle() else { return };
    let mut list = BAGS.0.borrow_mut();
    list.push(Bag { object, model, at: from, floor: at.z - 0.95 });
    if list.len() > BAG_MAX {
        let old = list.remove(0);
        delete_handle(g, old.object);
    }
}

/// Turning it on: clear bags left hanging in the air by an earlier try.
fn bag_rain_clean(g: &Game<'_>) {
    let Ok(at) = g.player().and_then(|p| p.position()) else { return };
    for o in g.objects_near(at, 150.0) {
        let e = o.entity();
        let stuck = e.model().is_ok_and(|m| BAG_MODELS.contains(&m.hash())) && e.position().is_ok_and(|p| p.z > at.z + 2.0);
        if stuck {
            let _ = e.delete();
        }
    }
}

/// "Pass this step": the game offers to skip a checkpoint on the mission-failed screen (the
/// patch makes it offer it at once, not only after several tries), so fail on purpose.
fn skip_step(g: &Game<'_>) -> Result<()> {
    if !g.set_always_offer_skip_checkpoint(true)? {
        say(g, "Aucune mission en cours : rien à passer");
        return Ok(());
    }
    // Restarting the checkpoint reloads the mission's script: keep the offer on for a while.
    let until = g.now_ms() + 60_000;
    g.every(1_000, move |g| {
        let _ = g.set_always_offer_skip_checkpoint(true);
        Ok(if g.now_ms() < until { Flow::Continue } else { Flow::Stop })
    });
    let me = g.player()?;
    let _ = me.set_invincible(false);
    me.kill()?;
    say(g, "Sur l'écran d'échec, choisis « Passer le checkpoint »");
    Ok(())
}
