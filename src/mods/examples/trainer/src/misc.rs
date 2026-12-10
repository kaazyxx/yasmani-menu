//! Second pass, batch 6: chaos and "rainbomizer" modes, the clipboard, teleport portals and extras,
//! macros (Menyoo's .ms scripts, as Yasmani macros: a list of menu options run in order).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::ffi::c_void;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

use yasmani::menu::{Event, Menu, Page, Row};
use yasmani::{Error, Game, Result, Vec3};

use crate::extras::say;
use crate::more::{self, on, val, Shared, O};

// ---- Clipboard ------------------------------------------------------------------------------------

type OpenClip = unsafe extern "system" fn(*mut c_void) -> i32;
type NoArg = unsafe extern "system" fn() -> i32;
type GAlloc = unsafe extern "system" fn(u32, usize) -> *mut c_void;
type GLock = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
type GUnlock = unsafe extern "system" fn(*mut c_void) -> i32;
type SetData = unsafe extern "system" fn(u32, *mut c_void) -> *mut c_void;

fn proc(dll: &str, name: &str) -> Option<usize> {
    // SAFETY: looks an export up by name in a loaded system module.
    unsafe { yasmani::host::resolve_proc(dll, name) }.map(|p| p as usize)
}

/// Puts text on the Windows clipboard (user32 / kernel32 found at run time).
pub fn copy(text: &str) -> bool {
    let (Some(open), Some(empty), Some(set), Some(close), Some(alloc), Some(lock), Some(unlock)) = (
        proc("user32.dll", "OpenClipboard"),
        proc("user32.dll", "EmptyClipboard"),
        proc("user32.dll", "SetClipboardData"),
        proc("user32.dll", "CloseClipboard"),
        proc("kernel32.dll", "GlobalAlloc"),
        proc("kernel32.dll", "GlobalLock"),
        proc("kernel32.dll", "GlobalUnlock"),
    ) else {
        return false;
    };
    // SAFETY: the Win32 clipboard sequence with the exports' own signatures; the buffer is sized for
    // the text and its terminator.
    unsafe {
        let open: OpenClip = core::mem::transmute(open);
        let empty: NoArg = core::mem::transmute(empty);
        let set: SetData = core::mem::transmute(set);
        let close: NoArg = core::mem::transmute(close);
        let alloc: GAlloc = core::mem::transmute(alloc);
        let lock: GLock = core::mem::transmute(lock);
        let unlock: GUnlock = core::mem::transmute(unlock);
        let b = text.as_bytes();
        let h = alloc(0x0002, b.len() + 1);
        if h.is_null() {
            return false;
        }
        let p = lock(h) as *mut u8;
        if p.is_null() {
            return false;
        }
        core::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len());
        *p.add(b.len()) = 0;
        unlock(h);
        if open(core::ptr::null_mut()) == 0 {
            return false;
        }
        empty();
        let ok = !set(1, h).is_null();
        close();
        ok
    }
}

pub fn copy_report(g: &Game<'_>, what: &str, text: String) {
    say(g, &if copy(&text) { format!("{what} copié : {text}") } else { format!("{what} : {text} (presse-papiers indisponible)") });
}

// ---- Portals --------------------------------------------------------------------------------------

static PORTALS: Shared<[Option<Vec3>; 2]> = Shared(RefCell::new([None, None]));
static PORTAL_AT: AtomicU64 = AtomicU64::new(0);
static FENCE: Shared<Option<Vec3>> = Shared(RefCell::new(None));

pub fn drop_portal(g: &Game<'_>, i: usize) -> Result<()> {
    let p = more::here(g)?;
    PORTALS.0.borrow_mut()[i] = Some(p);
    say(g, &format!("Portail {} posé", if i == 0 { "A" } else { "B" }));
    Ok(())
}

pub fn clear_portals(g: &Game<'_>) {
    *PORTALS.0.borrow_mut() = [None, None];
    say(g, "Portails effacés");
}

pub fn set_fence(g: &Game<'_>, on_: bool) -> Result<()> {
    *FENCE.0.borrow_mut() = if on_ { Some(more::here(g)?) } else { None };
    Ok(())
}

pub fn nearest_place(g: &Game<'_>) -> Result<()> {
    let p = more::here(g)?;
    let best = crate::places::PLACES
        .iter()
        .min_by(|a, b| {
            let da = (a.4 - p.x) * (a.4 - p.x) + (a.5 - p.y) * (a.5 - p.y);
            let db = (b.4 - p.x) * (b.4 - p.x) + (b.5 - p.y) * (b.5 - p.y);
            da.partial_cmp(&db).unwrap_or(core::cmp::Ordering::Equal)
        })
        .ok_or(Error::NotFound)?;
    let z = if best.6 != 0.0 { best.6 } else { crate::raw::ground_height(best.4, best.5).map_or(p.z + 50.0, |h| h + 1.5) };
    more::go(g, Vec3::new(best.4, best.5, z))?;
    say(g, &format!("Lieu le plus proche : {}", best.0));
    Ok(())
}

// ---- Chaos --------------------------------------------------------------------------------------

static CHAOS_AT: AtomicU64 = AtomicU64::new(0);
static RAINBOW_AT: AtomicU64 = AtomicU64::new(0);

fn hue(t: u64) -> (u8, u8, u8) {
    let h = (t / 20 % 360) as i32;
    let x = (255 * (60 - (h % 120 - 60).abs()) / 60) as u8;
    match h / 60 {
        0 => (255, x, 0),
        1 => (x, 255, 0),
        2 => (0, 255, x),
        3 => (0, x, 255),
        4 => (x, 0, 255),
        _ => (255, 0, x),
    }
}

/// One random event: what it did.
pub fn random_event(g: &Game<'_>) -> Result<&'static str> {
    let me = g.player()?;
    let p = me.position()?;
    Ok(match more::rand(g, 8) {
        0 => {
            let a = more::rand(g, 360) as f32 * core::f32::consts::PI / 180.0;
            g.add_explosion(p + Vec3::new(crate::plus::cos(a) * 25.0, crate::plus::sin(a) * 25.0, 0.0), 0, 1.0, true, false, 1.0)?;
            "Explosion"
        }
        1 => {
            for v in g.nearby_vehicles(60.0)?.into_iter().take(6) {
                let _ = v.entity().apply_force(yasmani::query::Force::Impulse, Vec3::new(0.0, 0.0, 12.0), Vec3::new(0.0, 0.0, 0.0), false);
            }
            "Voitures propulsées"
        }
        2 => {
            let w = g.weather_types();
            if !w.is_empty() {
                g.set_weather(w[more::rand(g, w.len() as u32) as usize].0)?;
            }
            "Météo au hasard"
        }
        3 => {
            let _ = more::act(g, O::Riot);
            "Bagarre"
        }
        4 => {
            let _ = g.set_slow_motion(Some(0.4));
            g.after(5000, |g| {
                let _ = g.set_slow_motion(None);
                Ok(())
            });
            "Ralenti"
        }
        5 => {
            let _ = crate::act::spawn_horde(g, 3, 30.0, false);
            "Assaillants"
        }
        6 => {
            let models = g.vehicle_models();
            if !models.is_empty() {
                let m = models[more::rand(g, models.len() as u32) as usize].model;
                let _ = g.spawn_vehicle(m, me.ahead(12.0)?, me.heading()?);
            }
            "Véhicule surprise"
        }
        _ => {
            let (h, _) = g.clock();
            g.set_clock((h + 6) % 24, 0)?;
            "Saut dans le temps"
        }
    })
}

pub fn tick(g: &Game<'_>, frame: bool) {
    let now = g.now_ms();
    if frame {
        if on(O::RainbowPaint) && now.saturating_sub(RAINBOW_AT.load(Relaxed)) >= 50 {
            RAINBOW_AT.store(now, Relaxed);
            if let Some(v) = more::my_vehicle(g) {
                let (r, gg, b) = hue(now);
                let _ = v.set_tint(r, gg, b);
            }
        }
        portal_step(g);
        return;
    }
    if on(O::ChaosMode) && now.saturating_sub(CHAOS_AT.load(Relaxed)) >= val(O::ChaosSeconds).max(5) as u64 * 1000 {
        CHAOS_AT.store(now, Relaxed);
        if let Ok(w) = random_event(g) {
            say(g, &format!("Chaos : {w}"));
        }
    }
    if on(O::RainbowTraffic) && now.saturating_sub(RAINBOW_AT.load(Relaxed)) >= 300 {
        let (r, gg, b) = hue(now);
        for v in g.nearby_vehicles(60.0).unwrap_or_default().into_iter().take(12) {
            let _ = v.set_tint(r, gg, b);
        }
    }
    if on(O::RainbowPeds) && now % 4 == 0 {
        let _ = more::act(g, O::RandomNearbyOutfits);
    }
    if on(O::GeoFence) {
        let c = *FENCE.0.borrow();
        if let (Some(c), Ok(p)) = (c, more::here(g)) {
            if p.distance(c) > val(O::GeoFenceRadius) as f32 {
                say(g, &format!("Hors de la zone : {:.0} m", p.distance(c)));
            }
        }
    }
    macro_tick(g);
}

fn portal_step(g: &Game<'_>) {
    let ps = *PORTALS.0.borrow();
    let (Some(a), Some(b)) = (ps[0], ps[1]) else { return };
    let now = g.now_ms();
    if now.saturating_sub(PORTAL_AT.load(Relaxed)) < 2500 {
        return;
    }
    let Ok(p) = more::here(g) else { return };
    let to = if p.distance(a) < 1.5 {
        b
    } else if p.distance(b) < 1.5 {
        a
    } else {
        return;
    };
    PORTAL_AT.store(now, Relaxed);
    let _ = more::go(g, to + Vec3::new(2.0, 0.0, 0.3));
}

// ---- Macros ---------------------------------------------------------------------------------------

pub const P_MACROS: u32 = 280;

struct Running {
    steps: Vec<String>,
    next: usize,
    wake: u64,
}

static RUN: Shared<Option<Running>> = Shared(RefCell::new(None));

fn macros(g: &Game<'_>) -> Vec<String> {
    let mut v: Vec<String> = g.store().keys().into_iter().filter_map(|k| k.strip_prefix("macro.").map(String::from)).collect();
    v.sort();
    v
}

fn macros_page(g: &Game<'_>) -> Page {
    let mut rows = alloc::vec![
        Row::action("Nouveau script").description("Étapes séparées par « ; » : nom d'une option du menu, « attendre 2000 », « tp x y z », « dire texte »."),
        Row::action("Arrêter le script en cours"),
    ];
    for m in macros(g) {
        rows.push(Row::action(m).description("Entrée : lancer."));
    }
    Page::new(P_MACROS, "Scripts et macros", rows)
}

fn run_step(g: &Game<'_>, step: &str) -> u64 {
    let s = step.trim();
    let low = s.to_lowercase();
    if let Some(ms) = low.strip_prefix("attendre ").or_else(|| low.strip_prefix("wait ")) {
        return ms.trim().parse().unwrap_or(1000);
    }
    if let Some(rest) = low.strip_prefix("tp ") {
        let f: Vec<f32> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if f.len() == 3 {
            let _ = more::go(g, Vec3::new(f[0], f[1], f[2]));
        }
        return 0;
    }
    if let Some(t) = s.strip_prefix("dire ").or_else(|| s.strip_prefix("say ")) {
        say(g, t);
        return 0;
    }
    // A menu option, by label (case-insensitive).
    match crate::more::ALL.iter().find(|&&o| more::label(o).to_lowercase() == low) {
        Some(&o) => {
            let r = match more::def(o).kind {
                more::K::Tog => more::switch(g, o, !more::state(g, o)),
                more::K::Act => more::act(g, o),
                _ => Ok(()),
            };
            if let Err(e) = r {
                say(g, &format!("{s} : {e}"));
            }
        }
        None => say(g, &format!("Script : « {s} » inconnu")),
    }
    0
}

fn macro_tick(g: &Game<'_>) {
    let now = g.now_ms();
    let step = {
        let mut r = RUN.0.borrow_mut();
        let Some(run) = r.as_mut() else { return };
        if now < run.wake {
            return;
        }
        if run.next >= run.steps.len() {
            *r = None;
            say(g, "Script terminé");
            return;
        }
        run.next += 1;
        run.steps[run.next - 1].clone()
    };
    let wait = run_step(g, &step);
    if let Some(run) = RUN.0.borrow_mut().as_mut() {
        run.wake = now + wait;
    }
}

pub fn build(g: &Game<'_>, id: u32) -> Option<Page> {
    (id == P_MACROS).then(|| macros_page(g))
}

pub fn event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Option<Option<u32>>> {
    let Event::Selected { page: P_MACROS, row } = ev else { return Ok(None) };
    match row {
        0 => {
            g.ask_text("Étapes du script (séparées par ;)", "", |g, text| {
                let Some(t) = text else { return Ok(()) };
                let n = g.store().keys().iter().filter(|k| k.starts_with("macro.")).count() + 1;
                g.store().set(&format!("macro.Script {n}"), t.trim())?;
                say(g, &format!("Script {n} enregistré"));
                Ok(())
            })?;
        }
        1 => {
            *RUN.0.borrow_mut() = None;
            say(g, "Script arrêté");
        }
        _ => {
            let label = menu.page().and_then(|p| p.rows.get(*row)).map(|r| r.label.clone()).unwrap_or_default();
            let body = g.store().get(&format!("macro.{label}")).unwrap_or_default();
            let steps: Vec<String> = body.split(';').map(|s| String::from(s.trim())).filter(|s| !s.is_empty()).collect();
            *RUN.0.borrow_mut() = Some(Running { steps, next: 0, wake: 0 });
            say(g, &format!("Script « {label} » lancé"));
        }
    }
    Ok(Some(None))
}
