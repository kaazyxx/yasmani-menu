//! Game functions called directly, for what no script command does in this build: sea level, entity
//! scale, draw distance, the game's own outfits, body morphs, MetaPed items (wardrobe slot by slot,
//! tattoos, hair, make-up), the vehicle mod lists (mod shop parts, paint, neon, wheels, window tint,
//! liveries), the vehicle engine component (siren, light brightness, gravity), world gravity, the map
//! waypoint, the height map, game speed above 1 and stats.
//!
//! Every function is bound only when the first bytes of its code in the running game are the ones
//! read in `game_scarlett_master.exe` 0x6AF783D4 (the table [`SIGS`]); otherwise the caller gets
//! `None` and the menu row says "indisponible". Pointers read from the game are checked with
//! `VirtualQuery` before they are followed, so a missing object makes a row fail, not the game.
//!
//! Addresses and calling orders: chiev-vi `src/games/gta6/vi_menyoo.h` (GPL-3.0, itself a port of
//! Menyoo DX12 v3.1.0's MIT `hook.rs` / `rvas.json`), every function re-read here by disassembly;
//! the MetaPed catalogue walk (swiss table at `[0x0AB566C0] + type * 0x30`, items of 0x58 bytes,
//! category at +0x54, variations at +0x0C / +0x10 stride 0xB8) and world gravity (0x01CA5040 stores
//! the scale at 0x06C31090 and sets every vehicle's engine gravity to scale x 9.8) were read in the
//! executable for this file.

use alloc::vec::Vec;
use core::ffi::c_void;
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

use yasmani::{Game, ScriptHandle};

// ---- Memory checks -------------------------------------------------------------------------------

#[repr(C)]
struct Mbi {
    base: usize,
    alloc_base: usize,
    alloc_protect: u32,
    partition: u16,
    region: usize,
    state: u32,
    protect: u32,
    kind: u32,
}

type VirtualQueryFn = unsafe extern "system" fn(*const c_void, *mut Mbi, usize) -> usize;

/// `VirtualQuery`, found through the process's own module list (a Yasmani mod has no import table).
fn virtual_query() -> Option<VirtualQueryFn> {
    static AT: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    let mut a = AT.load(Relaxed);
    if a == 0 {
        // SAFETY: looks an export up by name in a loaded system module.
        a = unsafe { yasmani::host::resolve_proc("kernel32.dll", "VirtualQuery") }.map_or(1, |p| p as usize);
        AT.store(a, Relaxed);
    }
    // SAFETY: the export VirtualQuery has this signature.
    (a > 1).then(|| unsafe { core::mem::transmute::<usize, VirtualQueryFn>(a) })
}

const MEM_COMMIT: u32 = 0x1000;

/// Whether `len` bytes at `addr` are committed memory with the access asked for.
fn mapped(addr: usize, len: usize, write: bool) -> bool {
    if addr < 0x10000 || addr > 0x7FFF_FFFF_0000 || len == 0 {
        return false;
    }
    let end = match addr.checked_add(len) {
        Some(e) => e,
        None => return false,
    };
    let mut at = addr;
    while at < end {
        let mut m = Mbi { base: 0, alloc_base: 0, alloc_protect: 0, partition: 0, region: 0, state: 0, protect: 0, kind: 0 };
        let Some(vq) = virtual_query() else { return false };
        // SAFETY: plain query of our own address space.
        if unsafe { vq(at as *const c_void, &mut m, core::mem::size_of::<Mbi>()) } == 0 {
            return false;
        }
        let p = m.protect & 0xFF;
        let ok_read = m.state == MEM_COMMIT && m.protect & 0x100 == 0 && p != 0x01 && p != 0;
        let ok_write = matches!(p, 0x04 | 0x08 | 0x40 | 0x80);
        if !ok_read || (write && !ok_write) {
            return false;
        }
        at = m.base + m.region;
        if m.region == 0 {
            return false;
        }
    }
    true
}

/// Reads a `T` at `addr` when it is mapped.
pub fn rd<T: Copy>(addr: usize) -> Option<T> {
    if !mapped(addr, core::mem::size_of::<T>(), false) {
        return None;
    }
    // SAFETY: the range is committed and readable.
    Some(unsafe { core::ptr::read_unaligned(addr as *const T) })
}

/// Writes a `T` at `addr` when it is mapped writable.
pub fn wr<T: Copy>(addr: usize, v: T) -> bool {
    if !mapped(addr, core::mem::size_of::<T>(), true) {
        return false;
    }
    // SAFETY: the range is committed and writable.
    unsafe { core::ptr::write_unaligned(addr as *mut T, v) };
    true
}

/// A plausible heap / image pointer.
pub fn ptr_ok(p: usize) -> bool {
    p >= 0x10000 && p < 0x7FFF_FFFF_0000 && p & 7 == 0
}

fn base() -> usize {
    yasmani::hooks::game_base()
}

fn in_image(p: usize) -> bool {
    let b = base();
    b != 0 && p > b && p < b + yasmani::hooks::game_size()
}

// ---- Bound functions -----------------------------------------------------------------------------

/// Functions and data this file uses: RVA and the first 16 bytes read in 0x6AF783D4.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum F {
    MetapedData,
    OutfitLookup,
    OutfitRandom,
    OutfitApply,
    SetExpr,
    ApplyExprs,
    MetapedType,
    IsBaseBody,
    RemoveCats,
    ProtagMale,
    ProtagFemale,
    LookupItem,
    ValidateVar,
    BuildHandle,
    IsLoaded,
    Request,
    ApplyItem,
    ModCategories,
    ModItems,
    HeapFree,
    VariationComp,
    ApplyVariation,
    EngineComp,
    Siren,
    LightMult,
    Gravity,
    WorldGravity,
    GravityRestore,
    ExtrasComp,
    WaterWalk,
    SetWaypoint,
    GroundHeight,
    TimeMode,
    LodScale,
    ClockSpeed,
    StatValid,
    StatGet,
    StatSet,
    StatGate,
    EntityFromId,
    SetParam,
    PedC2E,
    VehC16,
    PlateData,
    SetPlate,
    ApplyPlate,
}

const SIGS: [(u32, [u8; 16]); 46] = [
    (0x00FE83B0, [0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00, 0x75, 0x34, 0x81, 0xE1]),
    (0x0075E940, [0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xFF, 0x44]),
    (0x0075F0E0, [0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0x89, 0xD1, 0x4C, 0x89, 0xC7, 0xE8, 0xDD]),
    (0x02797AE0, [0x56, 0x57, 0x48, 0x81, 0xEC, 0x98, 0x00, 0x00, 0x00, 0x4D, 0x89, 0xCA, 0x45, 0x89, 0xC3, 0x4C]),
    (0x027AB8D0, [0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x20, 0x48, 0x85, 0xC9, 0x74]),
    (0x027AB9E0, [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0xA8]),
    (0x02799490, [0x56, 0x48, 0x83, 0xEC, 0x20, 0x31, 0xD2, 0x45, 0x31, 0xC0, 0x31, 0xF6, 0xE8, 0x6F, 0x63, 0x92]),
    (0x011D6060, [0x56, 0x0F, 0xB7, 0x15, 0x98, 0x07, 0x98, 0x09, 0x48, 0x85, 0xD2, 0x74, 0x4F, 0x4C, 0x8B, 0x05]),
    (0x027AB720, [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x85, 0xC9, 0x74, 0x48, 0x83]),
    (0x04B31A90, [0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x85, 0xC9, 0x74, 0x43, 0x48, 0x89, 0xCE, 0x8B, 0x89, 0x9C]),
    (0x04B31AF0, [0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x85, 0xC9, 0x74, 0x43, 0x48, 0x89, 0xCE, 0x8B, 0x89, 0x9C]),
    (0x00065FB0, [0x0F, 0xB6, 0xC1, 0x48, 0x8D, 0x0C, 0x40, 0xC1, 0xE1, 0x04, 0x48, 0x03, 0x0D, 0xFF, 0x06, 0xAF]),
    (0x03E47940, [0x56, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x44, 0x89, 0xC6, 0x89, 0xCB, 0xE8, 0x60, 0xE6, 0x21, 0xFC]),
    (0x01A67930, [0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x44, 0x89, 0xC0, 0x44, 0x89, 0xC5, 0x89, 0x11]),
    (0x019E4DD0, [0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0x48, 0x8D, 0x7C, 0x24, 0x20, 0x48, 0x89]),
    (0x007A0E80, [0x56, 0x57, 0x48, 0x83, 0xEC, 0x78, 0x4C, 0x89, 0xC8, 0x4C, 0x8B, 0x8C, 0x24, 0xB8, 0x00, 0x00]),
    (0x019E4E60, [0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0x90, 0x00, 0x00, 0x00, 0x48, 0x8B, 0xB4, 0x24, 0xD8, 0x00]),
    (0x03816DB0, [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38]),
    (0x03817190, [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x48]),
    (0x04D9C130, [0xE9, 0x1B, 0x00, 0x00, 0x00, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC]),
    (0x04E24670, [0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x04, 0x00, 0x75, 0x3A, 0x81, 0xE1]),
    (0x0114D590, [0x56, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x89, 0xD3, 0x48, 0x89, 0xCE, 0xE8, 0x10, 0x11, 0x14, 0xFF]),
    (0x04DB7A10, [0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x04, 0x00, 0x75, 0x33, 0x81, 0xE1]),
    (0x00B40850, [0x8B, 0x81, 0x20, 0x02, 0x00, 0x00, 0x41, 0x89, 0xC0, 0x41, 0x30, 0xD0, 0x45, 0x0F, 0xB6, 0xC0]),
    (0x03D52950, [0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x20, 0x48, 0x8B, 0x79, 0x08]),
    (0x011D9480, [0x56, 0x57, 0x48, 0x83, 0xEC, 0x48, 0xC5, 0xF8, 0x29, 0x7C, 0x24, 0x30, 0xC5, 0xF8, 0x29, 0x74]),
    (0x01CA5040, [0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x20, 0x48, 0x8B, 0x35, 0x45]),
    (0x03CFE940, [0x48, 0x8B, 0x41, 0x08, 0x48, 0x83, 0xE0, 0xF0, 0x0F, 0xB6, 0x80, 0xFA, 0x00, 0x00, 0x00, 0xA8]),
    (0x04DB6340, [0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x04, 0x00, 0x75, 0x3A, 0x81, 0xE1]),
    (0x04E600E6, [0x48, 0x8B, 0x05, 0xC3, 0xB2, 0x47, 0x04, 0x48, 0x8D, 0x0C, 0x49, 0x4C, 0x0F, 0xBF, 0xAC, 0x88]),
    (0x02761060, [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x50, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x40]),
    (0x04F46F90, [0x48, 0x83, 0xEC, 0x58, 0xC5, 0x78, 0x29, 0x44, 0x24, 0x40, 0xC5, 0xF8, 0x29, 0x7C, 0x24, 0x30]),
    (0x03E957CA, [0x83, 0x3D, 0xDF, 0x20, 0xCE, 0x06, 0x00, 0xC5, 0xFA, 0x10, 0x35, 0x17, 0x31, 0xF4, 0x02, 0xC5]),
    (0x03E57BB0, [0xC5, 0xFA, 0x11, 0x05, 0x4C, 0x66, 0x30, 0x06, 0x80, 0x0D, 0x79, 0x66, 0x30, 0x06, 0x02, 0xC3]),
    (0x030138D0, [0x56, 0x48, 0x83, 0xEC, 0x20, 0x85, 0xC9, 0x74, 0x26, 0x89, 0xCE, 0x39, 0x0D, 0x03, 0xF0, 0xEE]),
    (0x012D0610, [0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE, 0x48, 0x8B, 0x0D, 0x79, 0x29, 0x65, 0x09, 0x48]),
    (0x00CA3610, [0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE, 0x48, 0x8B, 0x0D, 0x79, 0xF9, 0xC7, 0x09, 0x48]),
    (0x0332F990, [0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCB, 0x48, 0x8B, 0x0D, 0xF7, 0x35, 0x5F]),
    (0x04EDD480, [0x8A, 0x05, 0x3A, 0xB3, 0x68, 0x03, 0xC3, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC]),
    (0x04D9FA40, [0x48, 0x83, 0xEC, 0x28, 0xE8, 0x17, 0x00, 0x00, 0x00, 0x48, 0x85, 0xC0, 0x74, 0x09, 0x48, 0x8B]),
    (0x04F95310, [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x58]),
    (0x04DD79F0, [0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00, 0x75, 0x3A, 0x81, 0xE1]),
    (0x04EC8C40, [0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x04, 0x00, 0x75, 0x3A, 0x81, 0xE1]),
    (0x0037D880, [0x48, 0x83, 0xE1, 0xF0, 0x48, 0x8B, 0x41, 0x28, 0x48, 0x85, 0xC0, 0x74, 0x12, 0x8B, 0x88, 0x54]),
    (0x038A34C0, [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xB9, 0x88, 0x00, 0x00]),
    (0x03D3B2B0, [0x48, 0x83, 0xE1, 0xF0, 0x48, 0x8B, 0x41, 0x28, 0x48, 0x85, 0xC0, 0x74, 0x15, 0x49, 0x89, 0xD0]),
];

/// 0 unknown, 1 bound, 2 refused (bytes differ).
static STATE: [AtomicU8; 46] = [const { AtomicU8::new(0) }; 46];

/// The run-time address of `f` when its bytes are the expected ones.
pub fn addr(f: F) -> Option<usize> {
    let i = f as usize;
    let (rva, sig) = SIGS[i];
    match STATE[i].load(Relaxed) {
        1 => return Some(base() + rva as usize),
        2 => return None,
        _ => {}
    }
    let b = base();
    if b == 0 {
        return None;
    }
    let at = b + rva as usize;
    let ok = mapped(at, 16, false) && {
        // SAFETY: 16 mapped bytes.
        let got = unsafe { core::slice::from_raw_parts(at as *const u8, 16) };
        got == sig
    };
    STATE[i].store(if ok { 1 } else { 2 }, Relaxed);
    if !ok {
        yasmani::log!("raw: function at 0x{rva:08X} differs from 0x6AF783D4: not used");
    }
    ok.then_some(at)
}

/// Whether every function in `fs` is bound.
pub fn has(fs: &[F]) -> bool {
    fs.iter().all(|&f| addr(f).is_some())
}

macro_rules! fnp {
    ($f:expr, $t:ty) => {
        match addr($f) {
            // SAFETY: the bytes at this address are the function read in 0x6AF783D4, with this signature.
            Some(a) => Some(unsafe { core::mem::transmute::<usize, $t>(a) }),
            None => None,
        }
    };
}

// ---- Entities ------------------------------------------------------------------------------------

const ENT_MODEL_INFO: usize = 0x20;
const ENT_TYPE: usize = 0x30;
const ENT_RIGHT: usize = 0x40;
const ENT_POS: usize = 0x70;
const ENT_ID: usize = 0x9C;
const MI_MODEL_ID: usize = 0x5C;
const MI_HASH64: usize = 0x60;
const TYPE_VEHICLE: u8 = 2;
const TYPE_PED: u8 = 3;
const VEH_TYPE_BYTE: usize = 0xFA;

/// The entity object behind a script handle.
pub fn entity(g: &Game<'_>, h: ScriptHandle) -> Option<usize> {
    let e = g.entity_from_handle(h).ok()?.address();
    ptr_ok(e).then_some(e)
}

fn ent_type(e: usize) -> Option<u8> {
    rd::<u8>(e + ENT_TYPE)
}

fn ent_id(e: usize) -> Option<u32> {
    rd::<u32>(e + ENT_ID)
}

fn ped(g: &Game<'_>, h: ScriptHandle) -> Option<usize> {
    let e = entity(g, h)?;
    (ent_type(e)? == TYPE_PED).then_some(e)
}

fn vehicle(g: &Game<'_>, h: ScriptHandle) -> Option<(usize, u32)> {
    let e = entity(g, h)?;
    (ent_type(e)? == TYPE_VEHICLE).then_some(())?;
    Some((e, ent_id(e)?))
}

// ---- Entity scale --------------------------------------------------------------------------------

#[repr(C, align(16))]
struct Mat34 {
    right: [f32; 4],
    forward: [f32; 4],
    up: [f32; 4],
    pos: [u32; 4],
}

/// Draws the entity at `scale` (0.2..5) through its own SetMatrix (vtable +0x170), rows normalised.
/// Visual only (collision keeps its size); the game puts the matrix back, so callers repeat it.
pub fn set_entity_scale(g: &Game<'_>, h: ScriptHandle, scale: f32) -> bool {
    if !scale.is_finite() {
        return false;
    }
    let scale = scale.clamp(0.2, 5.0);
    let Some(e) = entity(g, h) else { return false };
    let Some(t) = ent_type(e) else { return false };
    if !(1..=5).contains(&t) {
        return false;
    }
    let Some(vt) = rd::<usize>(e) else { return false };
    if !in_image(vt) {
        return false;
    }
    let Some(f) = rd::<usize>(vt + 0x170) else { return false };
    if !in_image(f) {
        return false;
    }
    let mut m = Mat34 { right: [0.0; 4], forward: [0.0; 4], up: [0.0; 4], pos: [0; 4] };
    for r in 0..3 {
        let Some(row) = rd::<[f32; 4]>(e + ENT_RIGHT + r * 16) else { return false };
        let len = libm_sqrt(row[0] * row[0] + row[1] * row[1] + row[2] * row[2]);
        if !len.is_finite() || !(0.05..=10.0).contains(&len) {
            return false;
        }
        let out = match r {
            0 => &mut m.right,
            1 => &mut m.forward,
            _ => &mut m.up,
        };
        *out = [row[0] / len * scale, row[1] / len * scale, row[2] / len * scale, row[3]];
    }
    let Some(pos) = rd::<[u32; 4]>(e + ENT_POS) else { return false };
    m.pos = pos;
    // SAFETY: the entity's own SetMatrix (an image address from its vtable), called as the game does.
    let set: extern "C" fn(usize, *const Mat34, u8, u8, u8) = unsafe { core::mem::transmute(f) };
    set(e, &m, 1, 1, 1);
    true
}

fn libm_sqrt(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    // Newton steps from a bit-level guess: enough for a scale factor.
    let mut y = f32::from_bits((x.to_bits() >> 1) + 0x1FBD_1DF5);
    for _ in 0..4 {
        y = 0.5 * (y + x / y);
    }
    y
}

// ---- Draw distance, day length, game speed --------------------------------------------------------

/// Draw distance (LOD) scale for this frame (1.0..2.5: lower values crashed the game in chiev-vi's
/// test of 2026-12-06 with a lowered stream budget, so they are not offered).
pub fn lod_scale(scale: f32) -> bool {
    let Some(f) = fnp!(F::LodScale, extern "C" fn(f32)) else { return false };
    f(scale.clamp(1.0, 2.5));
    true
}

/// Real milliseconds per game minute (0: unchanged); the value now.
pub fn clock_ms_per_minute(ms: u32) -> Option<u32> {
    let f = fnp!(F::ClockSpeed, extern "C" fn(u32))?;
    if ms > 0 {
        f(ms);
    }
    rd::<u32>(base() + 0x07F0_28E4)
}

/// Lets time scales above 1 apply (the game takes the max of the scales instead of the min).
pub fn time_scale_max_mode(on: bool) -> bool {
    addr(F::TimeMode).is_some() && wr::<u32>(base() + 0x0AB7_78B0, on as u32)
}

// ---- World: gravity, sea level, waypoint, ground ---------------------------------------------------

/// World gravity scale (1.0: Earth): every vehicle's engine gravity becomes scale x 9.8, and new ones
/// take it from the scale the game keeps.
pub fn world_gravity(scale: f32) -> bool {
    let Some(f) = fnp!(F::WorldGravity, extern "C" fn(f32)) else { return false };
    if !scale.is_finite() {
        return false;
    }
    let mgr = rd::<usize>(base() + 0x099A_AD98).unwrap_or(0);
    if !ptr_ok(mgr) || !mapped(mgr, 0x38, false) {
        return false;
    }
    f(scale.clamp(0.0, 4.0));
    true
}

pub fn world_gravity_scale() -> Option<f32> {
    addr(F::WorldGravity)?;
    rd::<f32>(base() + 0x06C3_1090)
}

const WATER_MAX_QUADS: usize = 0x1C40;
const WATER_CELLS: usize = 60 * 68;

struct WaterKept {
    quads: usize,
    count: usize,
    quad_z: Vec<f32>,
    cell_z: Vec<[f32; 2]>,
}

static WATER: crate::more::Shared<Option<WaterKept>> = crate::more::Shared(core::cell::RefCell::new(None));

/// Moves the sea up or down by `offset` metres (-50..120; 0 puts it back). The water manager keeps
/// quads (0x2C bytes, height at +0x18) and a 60 x 68 grid of cells (12 bytes from +0x138); heights
/// are kept the first time and offset from those.
pub fn sea_level(offset: f32) -> bool {
    if addr(F::WaterWalk).is_none() || !offset.is_finite() || !(-50.0..=120.0).contains(&offset) {
        return false;
    }
    let Some(wm) = rd::<usize>(base() + 0x092D_B3B0) else { return false };
    if !ptr_ok(wm) || !mapped(wm, 0xC158, true) {
        return false;
    }
    if rd::<u8>(wm + 0x130).unwrap_or(0) == 0 {
        return false;
    }
    let quads = rd::<usize>(wm).unwrap_or(0) & !7;
    let count = rd::<u16>(wm + 8).unwrap_or(0) as usize;
    if !ptr_ok(quads) || count == 0 || count > WATER_MAX_QUADS || !mapped(quads, count * 0x2C, true) {
        return false;
    }
    let cells = wm + 0x138;
    let mut kept = WATER.0.borrow_mut();
    let fresh = !matches!(&*kept, Some(k) if k.quads == quads && k.count == count);
    if fresh {
        if offset == 0.0 {
            *kept = None;
            return true;
        }
        let mut quad_z = Vec::with_capacity(count);
        for i in 0..count {
            quad_z.push(rd::<f32>(quads + i * 0x2C + 0x18).unwrap_or(f32::NAN));
        }
        let mut cell_z = Vec::with_capacity(WATER_CELLS);
        for c in 0..WATER_CELLS {
            cell_z.push(rd::<[f32; 2]>(cells + c * 12).unwrap_or([f32::NAN; 2]));
        }
        *kept = Some(WaterKept { quads, count, quad_z, cell_z });
    }
    let Some(k) = kept.as_ref() else { return false };
    for i in 0..count {
        if k.quad_z[i].is_finite() {
            wr::<f32>(quads + i * 0x2C + 0x18, k.quad_z[i] + offset);
        }
    }
    for c in 0..WATER_CELLS {
        if rd::<i16>(cells + c * 12 + 8).unwrap_or(0) <= 0 || !k.cell_z[c][0].is_finite() {
            continue;
        }
        wr::<[f32; 2]>(cells + c * 12, [k.cell_z[c][0] + offset, k.cell_z[c][1] + offset]);
    }
    wr::<u8>(wm + 0xC150, 0);
    if offset == 0.0 {
        *kept = None;
    }
    true
}

/// Puts the map waypoint at a point (the game's own setter, as the map does).
pub fn set_waypoint(x: f32, y: f32, z: f32) -> bool {
    #[repr(C, align(16))]
    struct V4([f32; 4]);
    let Some(f) = fnp!(F::SetWaypoint, extern "C" fn(*const V4, *const V4, f32, u32, u32, u32)) else { return false };
    if !(x.is_finite() && y.is_finite() && z.is_finite()) || x.abs() > 60000.0 || y.abs() > 60000.0 {
        return false;
    }
    let p1 = V4([x, y, z, 0.0]);
    let p2 = V4([0.0; 4]);
    f(&p1, &p2, 60.0, 0, 1, 2);
    true
}

/// The height map's ground at (x, y), when known.
pub fn ground_height(x: f32, y: f32) -> Option<f32> {
    let f = fnp!(F::GroundHeight, extern "C" fn(f32, f32) -> f32)?;
    if !(x.is_finite() && y.is_finite()) || x.abs() > 60000.0 || y.abs() > 60000.0 {
        return None;
    }
    let h = f(x, y);
    (h.is_finite() && h > -100.0 && h < 2000.0).then_some(h)
}

// ---- Vehicles -------------------------------------------------------------------------------------

#[repr(C)]
struct GameList {
    capacity: u32,
    count: u32,
    data: usize,
}

/// The mod categories of this vehicle (`category` 0), or the items of one category.
pub fn vehicle_mods(g: &Game<'_>, h: ScriptHandle, category: u32) -> Option<Vec<u32>> {
    let (_, id) = vehicle(g, h)?;
    let free = fnp!(F::HeapFree, extern "C" fn(usize))?;
    let mut list = GameList { capacity: 0, count: 0, data: 0 };
    if category == 0 {
        let f = fnp!(F::ModCategories, extern "C" fn(u32, *mut GameList))?;
        f(id, &mut list);
    } else {
        let f = fnp!(F::ModItems, extern "C" fn(u32, u32, *mut GameList))?;
        f(id, category, &mut list);
    }
    let n = (list.count as usize).min(4096);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        match rd::<u32>(list.data + i * 4) {
            Some(v) => out.push(v),
            None => break,
        }
    }
    if list.data != 0 {
        free(list.data);
    }
    Some(out)
}

/// Commits the vehicle's variation after items, extras or toggles changed (refused when the
/// component the game reads without a check is missing: boats, aircraft).
pub fn vehicle_apply_variation(g: &Game<'_>, h: ScriptHandle) -> bool {
    let Some((_, id)) = vehicle(g, h) else { return false };
    let (Some(comp), Some(apply)) = (fnp!(F::VariationComp, extern "C" fn(u32) -> usize), fnp!(F::ApplyVariation, extern "C" fn(usize, u8)))
    else {
        return false;
    };
    let c = comp(id);
    if !ptr_ok(c) || !rd::<usize>(c + 0x700).is_some_and(ptr_ok) {
        return false;
    }
    apply(c, 1);
    true
}

/// Whether the extras natives may be used on it (road vehicle with an extras component).
pub fn vehicle_has_extras(g: &Game<'_>, h: ScriptHandle) -> bool {
    let Some((v, id)) = vehicle(g, h) else { return false };
    let Some(comp) = fnp!(F::ExtrasComp, extern "C" fn(u32) -> usize) else { return false };
    if rd::<u8>(v + VEH_TYPE_BYTE).is_none_or(|t| t > 6) {
        return false;
    }
    ptr_ok(comp(id))
}

/// What the engine component sets.
#[derive(Clone, Copy)]
pub enum Engine {
    Siren(bool),
    /// Light brightness, 0.5..10.
    Lights(f32),
    /// Gravity in m/s², 0..35.
    Gravity(f32),
    /// Back to the world's gravity.
    GravityWorld,
}

pub fn vehicle_engine(g: &Game<'_>, h: ScriptHandle, what: Engine) -> bool {
    let Some((_, id)) = vehicle(g, h) else { return false };
    let Some(comp) = fnp!(F::EngineComp, extern "C" fn(u32) -> usize) else { return false };
    let c = comp(id);
    if !ptr_ok(c) || !mapped(c, 0x228, false) {
        return false;
    }
    match what {
        Engine::Siren(on) => {
            let Some(f) = fnp!(F::Siren, extern "C" fn(usize, u8)) else { return false };
            f(c, on as u8);
        }
        Engine::Lights(v) => {
            let Some(f) = fnp!(F::LightMult, extern "C" fn(usize, f32)) else { return false };
            f(c, if v.is_finite() { v.clamp(0.5, 10.0) } else { 1.0 });
        }
        Engine::Gravity(v) => {
            let Some(f) = fnp!(F::Gravity, extern "C" fn(usize, f32)) else { return false };
            f(c, if v.is_finite() { v.clamp(0.0, 35.0) } else { 9.8 });
        }
        Engine::GravityWorld => {
            let Some(f) = fnp!(F::Gravity, extern "C" fn(usize, f32)) else { return false };
            let s = world_gravity_scale().filter(|s| s.is_finite() && (0.0..=10.0).contains(s)).unwrap_or(1.0);
            f(c, s * 9.8);
        }
    }
    true
}

// ---- Peds: outfits, body, MetaPed items -----------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OutfitHandle {
    outfit: u32,
    key: u32,
    flags: u32,
}

/// A ped with MetaPed data: (ped object, model id, entity id).
fn metaped(g: &Game<'_>, h: ScriptHandle) -> Option<(usize, u32, u32)> {
    let p = ped(g, h)?;
    let data = fnp!(F::MetapedData, extern "C" fn(u32) -> usize)?;
    let mi = rd::<usize>(p + ENT_MODEL_INFO).filter(|&m| ptr_ok(m))?;
    let model_id = rd::<u32>(mi + MI_MODEL_ID)?;
    let id = ent_id(p)?;
    ptr_ok(data(id)).then_some((p, model_id, id))
}

/// Puts on one of the model's own outfits (`outfit` 0: a random one). `Some(true)` applied,
/// `Some(false)` not one of this model's.
pub fn apply_outfit(g: &Game<'_>, h: ScriptHandle, outfit: u32, player: bool) -> Option<bool> {
    let (p, model_id, _) = metaped(g, h)?;
    let lookup = fnp!(F::OutfitLookup, extern "C" fn(*mut OutfitHandle, u32, u32))?;
    let random = fnp!(F::OutfitRandom, extern "C" fn(*mut OutfitHandle, u32, usize))?;
    let apply = fnp!(F::OutfitApply, extern "C" fn(*mut [u32; 4], usize, u8, *const OutfitHandle, u8, *const [u8; 32]))?;
    let mut hd = OutfitHandle::default();
    if outfit != 0 {
        lookup(&mut hd, model_id, outfit);
    } else {
        random(&mut hd, model_id, 0);
    }
    if hd.outfit == 0 {
        return Some(false);
    }
    if player {
        hd.flags = (hd.flags & !0xFF_0000) | 0x0F_0000;
    }
    #[repr(C, align(16))]
    struct Tok([u32; 4]);
    #[repr(C, align(32))]
    struct Z([u8; 32]);
    let mut token = Tok([0; 4]);
    let zero = Z([0; 32]);
    apply(&mut token.0, p, 2, &hd, if player { 2 } else { 0 }, &zero.0);
    Some(true)
}

const EXPR_NS: u64 = 0x8332_88FB_u64 << 32;

/// Writes one body morph (MetaPed expression, -3..5). `rebind`: write, rebind, write again (the
/// form that sticks); `reset`: rebind only, the model's own values come back.
pub fn body_morph(g: &Game<'_>, h: ScriptHandle, expression: u32, value: f32, rebind: bool, reset: bool) -> bool {
    let Some((p, _, _)) = metaped(g, h) else { return false };
    let (Some(set), Some(rebind_f)) =
        (fnp!(F::SetExpr, extern "C" fn(usize, u64, f32)), fnp!(F::ApplyExprs, extern "C" fn(usize)))
    else {
        return false;
    };
    if reset {
        rebind_f(p);
        return true;
    }
    if !value.is_finite() || !(-3.0..=5.0).contains(&value) || expression == 0 {
        return false;
    }
    let key = EXPR_NS | expression as u64;
    set(p, key, value);
    if rebind {
        rebind_f(p);
        set(p, key, value);
    }
    true
}

#[repr(C)]
struct CatList {
    list: *const u32,
    count: u32,
    pad: u32,
}

/// The MetaPed categories worn (not base body), at most 64.
pub fn worn_categories(g: &Game<'_>, h: ScriptHandle) -> Option<Vec<u32>> {
    let (_, _, id) = metaped(g, h)?;
    let data = fnp!(F::MetapedData, extern "C" fn(u32) -> usize)?;
    let base_body = fnp!(F::IsBaseBody, extern "C" fn(u32) -> u8)?;
    let d = data(id);
    let count = rd::<u32>(d + 0x160)?.min(256) as usize;
    let mut out: Vec<u32> = Vec::new();
    for i in 0..count {
        let Some(chunk) = rd::<usize>(d + 0x168 + (i / 3) * 8).filter(|&c| ptr_ok(c)) else { continue };
        let Some(asset) = rd::<usize>(chunk + (i % 3) * 0x28).filter(|&a| ptr_ok(a)) else { continue };
        let Some(cat) = rd::<u32>(asset + 0x54) else { continue };
        if cat == 0 || base_body(cat) != 0 || out.contains(&cat) {
            continue;
        }
        if out.len() < 64 {
            out.push(cat);
        }
    }
    Some(out)
}

/// The MetaPed items worn, with their category: (item key, category).
pub fn worn_items(g: &Game<'_>, h: ScriptHandle) -> Option<Vec<(u32, u32)>> {
    let (_, _, id) = metaped(g, h)?;
    let data = fnp!(F::MetapedData, extern "C" fn(u32) -> usize)?;
    let d = data(id);
    let count = rd::<u32>(d + 0x160)?.min(256) as usize;
    let mut out = Vec::new();
    for i in 0..count {
        let Some(chunk) = rd::<usize>(d + 0x168 + (i / 3) * 8).filter(|&c| ptr_ok(c)) else { continue };
        let entry = chunk + (i % 3) * 0x28;
        let Some(asset) = rd::<usize>(entry).filter(|&a| ptr_ok(a)) else { continue };
        let (Some(cat), Some(key)) = (rd::<u32>(asset + 0x54), rd::<u32>(asset)) else { continue };
        out.push((key, cat));
    }
    Some(out)
}

/// Removes these MetaPed categories in one call (`reason` 0x1D for clothes, 1 for tattoos and bags).
pub fn remove_categories(g: &Game<'_>, h: ScriptHandle, cats: &[u32], reason: u8) -> bool {
    if cats.is_empty() || cats.len() > 512 {
        return false;
    }
    let Some((p, _, _)) = metaped(g, h) else { return false };
    let Some(f) = fnp!(F::RemoveCats, extern "C" fn(usize, *const CatList, usize, u8)) else { return false };
    let l = CatList { list: cats.as_ptr(), count: cats.len() as u32, pad: 0 };
    f(p, &l, 0, reason);
    true
}

/// Takes off every worn category that is not the body: how many.
pub fn strip(g: &Game<'_>, h: ScriptHandle) -> Option<usize> {
    let cats = worn_categories(g, h)?;
    if !cats.is_empty() && !remove_categories(g, h, &cats, 0x1D) {
        return None;
    }
    Some(cats.len())
}

/// The ped's MetaPed type (0 male, 1 female; animals have none).
pub fn metaped_type(g: &Game<'_>, h: ScriptHandle) -> Option<u8> {
    let (p, _, _) = metaped(g, h)?;
    let f = fnp!(F::MetapedType, extern "C" fn(u64) -> u8)?;
    let mi = rd::<usize>(p + ENT_MODEL_INFO)?;
    Some(f(rd::<u64>(mi + MI_HASH64)?))
}

/// Whether the item is one of this MetaPed type's, and its variation count.
pub fn item_info(ty: u8, item: u32) -> Option<(u32, usize)> {
    let lookup = fnp!(F::LookupItem, extern "C" fn(u8, u32) -> usize)?;
    let a = lookup(ty, item);
    if !ptr_ok(a) {
        return None;
    }
    let cat = rd::<u32>(a + 0x54)?;
    let n = rd::<i32>(a + 0x0C)?.clamp(0, 512) as usize;
    Some((cat, n))
}

/// The variation hashes of an item (its own, else its parent's).
pub fn item_variations(ty: u8, item: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let Some(lookup) = fnp!(F::LookupItem, extern "C" fn(u8, u32) -> usize) else { return out };
    let mut key = item;
    for _ in 0..4 {
        let a = lookup(ty, key);
        if !ptr_ok(a) {
            break;
        }
        let n = rd::<i32>(a + 0x0C).unwrap_or(0).clamp(0, 512) as usize;
        let arr = rd::<usize>(a + 0x10).unwrap_or(0);
        if n > 0 && ptr_ok(arr) {
            for i in 0..n {
                if let Some(v) = rd::<u32>(arr + i * 0xB8) {
                    out.push(v);
                }
            }
            break;
        }
        match rd::<u32>(a + 4) {
            Some(p) if p != 0 && p != key => key = p,
            _ => break,
        }
    }
    out
}

/// Every item of a MetaPed type, with its category: (item key, category).
pub fn catalogue(ty: u8) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    if addr(F::LookupItem).is_none() || ty > 8 {
        return out;
    }
    let Some(table) = rd::<usize>(base() + 0x0AB5_66C0).filter(|&t| ptr_ok(t)) else { return out };
    let m = table + ty as usize * 0x30;
    let (Some(items), Some(groups_n), Some(groups), Some(mode)) =
        (rd::<usize>(m + 0x10), rd::<u32>(m + 0x18), rd::<usize>(m + 0x20), rd::<u8>(m + 0x28))
    else {
        return out;
    };
    if mode != 1 || !ptr_ok(items) || groups_n == 0 || groups_n > 0x10000 || groups == 0 {
        return out;
    }
    let groups_n = groups_n as usize;
    if !mapped(groups, groups_n * 0xD0, false) {
        return out;
    }
    for gi in 0..groups_n {
        let g0 = groups + gi * 0xD0;
        let Some(ctrl) = rd::<[u8; 16]>(g0) else { break };
        for (s, &c) in ctrl.iter().enumerate() {
            if c & 0x80 != 0 {
                continue;
            }
            let Some([key, index, _]) = rd::<[u32; 3]>(g0 + 0x10 + s * 12) else { continue };
            let Some(cat) = rd::<u32>(items + index as usize * 0x58 + 0x54) else { continue };
            out.push((key, cat));
        }
    }
    out
}

/// Fits a MetaPed item (clothing piece, hair, tattoo, make-up) on the ped: `Some(1)` fitted,
/// `Some(2)` still streaming (call again on a later tick), `Some(0)` not this ped's item.
/// `stack`: keep what is in the slot (tattoos, accessories).
pub fn equip_item(g: &Game<'_>, h: ScriptHandle, item: u32, variation: u32, player: bool, stack: bool) -> Option<u8> {
    let (p, _, _) = metaped(g, h)?;
    let ty = metaped_type(g, h)?;
    let lookup = fnp!(F::LookupItem, extern "C" fn(u8, u32) -> usize)?;
    let validate = fnp!(F::ValidateVar, extern "C" fn(u8, u32, u32) -> u8)?;
    let build = fnp!(F::BuildHandle, extern "C" fn(*mut [u8; 12], u32, u8, u32))?;
    let loaded = fnp!(F::IsLoaded, extern "C" fn(*const [u8; 12]) -> u8)?;
    let request = fnp!(F::Request, extern "C" fn(*mut [u8; 32], *const [u8; 12], u8, *const [u8; 16], *const [u8; 32], *const [u8; 32]))?;
    let fit = fnp!(F::ApplyItem, extern "C" fn(usize, *const [u8; 12], u8, usize, *const [u8; 32], *const [u8; 32]) -> u8)?;
    if !ptr_ok(lookup(ty, item)) {
        return Some(0);
    }
    const DEFAULT_VAR: u32 = 0x44E2_1C90;
    let mut var = variation;
    if var != 0 && validate(ty, item, var) == 0 {
        if var != DEFAULT_VAR && validate(ty, item, DEFAULT_VAR) != 0 {
            var = DEFAULT_VAR;
        } else if validate(ty, item, 0) != 0 {
            var = 0;
        } else {
            return Some(0);
        }
    }
    #[repr(C, align(16))]
    struct H([u8; 12]);
    let mut hd = H([0; 12]);
    build(&mut hd.0, item, ty, var);
    if hd.0[..4] == [0; 4] {
        return Some(0);
    }
    if player {
        hd.0[0x0A] = 0x0F;
    }
    #[repr(C, align(32))]
    struct Z32([u8; 32]);
    #[repr(C, align(16))]
    struct Z16([u8; 16]);
    let z32 = Z32([0; 32]);
    if loaded(&hd.0) == 0 {
        let mut out = Z32([0; 32]);
        let z16 = Z16([0; 16]);
        request(&mut out.0, &hd.0, 0x1D, &z16.0, &z32.0, &z32.0);
        return Some(2);
    }
    let replace = if stack { 1 } else if hd.0[8] & 0xF == 1 { 2 } else { 1 };
    Some(if fit(p, &hd.0, replace, 0, &z32.0, &z32.0) != 0 { 1 } else { 0 })
}

// ---- Stats ----------------------------------------------------------------------------------------

#[repr(C)]
struct StatId {
    base: u32,
    perm: u32,
    prefix: u32,
}

fn stats_ready() -> bool {
    rd::<usize>(base() + 0x0A92_2F98).is_some_and(ptr_ok)
}

/// A stat's value (base name, item, character scope hashes).
pub fn stat_get(base_h: u32, perm: u32, prefix: u32) -> Option<i32> {
    let valid = fnp!(F::StatValid, extern "C" fn(*const StatId) -> u8)?;
    let get = fnp!(F::StatGet, extern "C" fn(*const StatId) -> i32)?;
    if !stats_ready() {
        return None;
    }
    let id = StatId { base: base_h, perm, prefix };
    (valid(&id) != 0).then(|| get(&id))
}

/// Writes a stat (this changes the save). Refused while the game takes no stat writes.
pub fn stat_set(base_h: u32, perm: u32, prefix: u32, value: i32) -> bool {
    let (Some(valid), Some(set)) =
        (fnp!(F::StatValid, extern "C" fn(*const StatId) -> u8), fnp!(F::StatSet, extern "C" fn(*const StatId, i32, u64) -> u8))
    else {
        return false;
    };
    if addr(F::StatGate).is_none() || !stats_ready() || rd::<u8>(base() + 0x0856_87C0).unwrap_or(0) == 0 {
        return false;
    }
    let id = StatId { base: base_h, perm, prefix };
    if valid(&id) == 0 {
        return false;
    }
    set(&id, value, 1);
    true
}

// ---- Body controls (Kerosene's method) ------------------------------------------------------------
//
// A ped's body is shaped by named float controls in a parameter store: ECS id (+0x9C) -> entity
// (0x04D9FA40) -> component slots picked by three type indices (globals 0x0ABC3B18, 0x099A9FE8,
// 0x0A95DF30) -> store; controls at +0x20 (12-byte entries {id, type, .., slot u16 at +0xA}), count at
// +0x50, values by slot at +0x68; body controls have type 0x2DEEFADD; the game's setter 0x04F95310
// (store, id, value) writes one. From ACDevkit/Kerosene `src/bodyshape.cpp` (MIT), itself from the
// Modmee Character Editor (GPL-3.0) built on KLVS and Z-ROX's research (credit: "KLVS and Z-ROX").

const BODY_DOF: u32 = 0x2DEE_FADD;

fn component(obj: usize, ty: usize) -> Option<usize> {
    for k in 0..6 {
        let s = rd::<u8>(obj + 0x18 + ty * 6 + k)?;
        if s != 0x1E {
            return rd::<usize>(obj + 0xA0 + s as usize * 8).filter(|&p| ptr_ok(p));
        }
    }
    None
}

/// The body parameter store of a ped.
pub fn body_store(g: &Game<'_>, h: ScriptHandle) -> Option<usize> {
    let p = ped(g, h)?;
    let ent_of = fnp!(F::EntityFromId, extern "C" fn(u32) -> usize)?;
    addr(F::SetParam)?;
    let id = ent_id(p).filter(|&i| i != 0)?;
    let ent = ent_of(id);
    if !ptr_ok(ent) {
        return None;
    }
    let b = base();
    let (t3, t1, t2) = (rd::<u8>(b + 0x0ABC_3B18)?, rd::<u8>(b + 0x099A_9FE8)?, rd::<u8>(b + 0x0A95_DF30)?);
    let x = component(ent, t3 as usize)?;
    let obj = rd::<usize>(x + 8).filter(|&o| ptr_ok(o))?;
    let a = component(obj, t1 as usize)?;
    let c = rd::<usize>(a + 0x18).filter(|&c| ptr_ok(c))?;
    let i = rd::<u8>(c + 0xC0 + t2 as usize).filter(|&i| i != 0xFF)?;
    rd::<usize>(c + 0x10 + i as usize * 8).filter(|&s| ptr_ok(s))
}

/// The body controls of a store with their current value (when the store has one).
pub fn body_values(store: usize) -> Vec<(u32, Option<f32>)> {
    let mut out = Vec::new();
    let (Some(list), Some(n)) = (rd::<usize>(store + 0x20), rd::<u32>(store + 0x50)) else { return out };
    if n == 0 || n > 50_000 || !ptr_ok(list) {
        return out;
    }
    let frame = rd::<usize>(store + 0x68).unwrap_or(0);
    for k in 0..n as usize {
        let (Some(id), Some(ty), Some(slot)) = (rd::<u32>(list + k * 12), rd::<u32>(list + k * 12 + 4), rd::<u16>(list + k * 12 + 0xA)) else {
            break;
        };
        if ty != BODY_DOF {
            continue;
        }
        let v = if ptr_ok(frame) { rd::<f32>(frame + slot as usize * 4).filter(|v| v.is_finite()) } else { None };
        out.push((id, v));
    }
    out
}

/// Writes one body control (the game's setter).
pub fn body_set(store: usize, id: u32, value: f32) -> bool {
    let Some(f) = fnp!(F::SetParam, extern "C" fn(usize, u32, f32)) else { return false };
    if !value.is_finite() || !ptr_ok(store) {
        return false;
    }
    f(store, id, value.clamp(-0.5, 1.5));
    true
}

/// Whether the ped is Jason (Some(false)) or Lucia (Some(true)); None for anyone else.
pub fn protagonist(g: &Game<'_>, h: ScriptHandle) -> Option<bool> {
    let p = ped(g, h)?;
    let male = fnp!(F::ProtagMale, extern "C" fn(usize) -> u8)?;
    let female = fnp!(F::ProtagFemale, extern "C" fn(usize) -> u8)?;
    if female(p) != 0 {
        Some(true)
    } else if male(p) != 0 {
        Some(false)
    } else {
        None
    }
}

/// Body size: rows 1 and 2 of the ped's matrices hold "size - 1" in their w slots (+0x1C, +0x2C) in the
/// entity matrix and three more the ped owns (Kerosene `sizeSet`). The game puts them back: hold it.
pub fn body_size(g: &Game<'_>, h: ScriptHandle, size: f32) -> bool {
    let Some(p) = ped(g, h) else { return false };
    let Some(pm) = rd::<[f32; 16]>(p + 0x40) else { return false };
    let want = size - 1.0;
    if !want.is_finite() || !(-0.1..=0.25).contains(&want) {
        return false;
    }
    let oa = rd::<usize>(p + 0x28).unwrap_or(0);
    let ob = rd::<usize>(p + 0x38).unwrap_or(0);
    let mats = [p + 0x40, if ptr_ok(oa) { oa + 0x160 } else { 0 }, if ptr_ok(oa) { oa + 0x1E0 } else { 0 }, if ptr_ok(ob) { ob + 0x50 } else { 0 }];
    let mut wrote = false;
    for m in mats {
        if m == 0 {
            continue;
        }
        let Some(x) = rd::<[f32; 16]>(m) else { continue };
        let (w1, w2) = (x[7], x[11]);
        if !w1.is_finite() || !w2.is_finite() || w1.abs() > 0.3 || w2.abs() > 0.3 || (w1 - w2).abs() > 1e-5 {
            continue;
        }
        if (x[12] - pm[12]).abs() > 1.0 || (x[13] - pm[13]).abs() > 1.0 || (x[14] - pm[14]).abs() > 1.0 {
            continue;
        }
        if (w1 - want).abs() < 1e-5 {
            continue;
        }
        wrote |= wr::<f32>(m + 0x1C, want) && wr::<f32>(m + 0x2C, want);
    }
    wrote
}

/// The ped's own body size (1 + the w slot of its entity matrix).
pub fn body_size_now(g: &Game<'_>, h: ScriptHandle) -> Option<f32> {
    let p = ped(g, h)?;
    let m = rd::<[f32; 16]>(p + 0x40)?;
    (m[7].is_finite() && m[7].abs() <= 0.3 && (m[7] - m[11]).abs() <= 1e-5).then(|| 1.0 + m[7])
}

// ---- Walk style (the u32 the walk-style native writes) ----------------------------------------------

/// A ped's walk style: `_SET_PED_WALK_STYLE` 0x8FF7D24E3A0C8899 stores its hash at +0x1610 of the
/// component 0x04DD79F0 returns for the ped's ECS id (handler 0x04BDAA60 -> 0x04BDFEB0). 0: default.
pub fn walk_style(g: &Game<'_>, h: ScriptHandle) -> Option<u32> {
    let p = ped(g, h)?;
    let comp = fnp!(F::PedC2E, extern "C" fn(u32) -> usize)?;
    let c = comp(ent_id(p)?);
    if !ptr_ok(c) {
        return None;
    }
    rd::<u32>(c + 0x1610)
}

/// Outfits of the ped's model, collected through the game's own random pick (nothing applied).
pub fn model_outfits(g: &Game<'_>, h: ScriptHandle, tries: usize) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    let Some((_, model_id, _)) = metaped(g, h) else { return out };
    let Some(random) = fnp!(F::OutfitRandom, extern "C" fn(*mut OutfitHandle, u32, usize)) else { return out };
    for _ in 0..tries {
        let mut hd = OutfitHandle::default();
        random(&mut hd, model_id, 0);
        if hd.outfit != 0 && !out.contains(&hd.outfit) {
            out.push(hd.outfit);
        }
    }
    out.sort_unstable();
    out
}

// ---- Licence plate text ---------------------------------------------------------------------------

/// Writes 1..8 characters on the vehicle's plate: visual component 0x04EC8C40 (ECS id) -> owner (+8)
/// -> plate data 0x0037D880 -> SetPlateText 0x038A34C0 (data, ascii, 0, 8; needs the font at +0x88)
/// -> shader upload 0x03D3B2B0 (owner, data). Layout: letilav0/VISE (MIT), re-read here.
pub fn set_plate(g: &Game<'_>, h: ScriptHandle, text: &str) -> bool {
    let Some((_, id)) = vehicle(g, h) else { return false };
    let (Some(c16f), Some(dataf), Some(setf), Some(applyf)) = (
        fnp!(F::VehC16, extern "C" fn(u32) -> usize),
        fnp!(F::PlateData, extern "C" fn(usize) -> usize),
        fnp!(F::SetPlate, extern "C" fn(usize, *const u8, i32, i32) -> i32),
        fnp!(F::ApplyPlate, extern "C" fn(usize, usize)),
    ) else {
        return false;
    };
    let c16 = c16f(id);
    if !ptr_ok(c16) {
        return false;
    }
    let Some(owner) = rd::<usize>(c16 + 8).filter(|&o| o > 0x10000) else { return false };
    // The plate data getter reads (owner & ~0xF) + 0x28 without a check.
    if rd::<usize>((owner & !0xF) + 0x28).is_none_or(|p| !ptr_ok(p)) {
        return false;
    }
    let data = dataf(owner);
    if !ptr_ok(data) || rd::<usize>(data + 0x88).is_none_or(|f| !ptr_ok(f)) {
        return false;
    }
    let mut buf = [0u8; 9];
    for (i, c) in text.bytes().filter(|c| c.is_ascii_alphanumeric() || *c == b' ').take(8).enumerate() {
        buf[i] = c.to_ascii_uppercase();
    }
    setf(data, buf.as_ptr(), 0, 8);
    applyf(owner, data);
    true
}
