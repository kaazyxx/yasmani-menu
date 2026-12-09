//! Second pass, batch 5: what the menu movie draws with the menu closed (crosshair, cinema bars,
//! telemetry line, analogue clock: `yasmani::menu::set_hud`, Menu.hx `HudLayer`), the dolly camera
//! (keyframes played back by a script camera) and the sky colour.
//!
//! Sky colour: the time-cycle keyframe buffers (0x0AB48D40 / 0x0AB4A400, eight RGB triples: Rayleigh,
//! Mie, three sky tints, two night colours, moon glow) as chiev-vi `vi_sky.h` (GPL-3.0, from Menyoo DX12
//! v3.1.8, MIT) describes them. chiev-vi rewrites them from a hook on the time-cycle call; Yasmani has
//! no hook there and rewrites them every frame from its tick instead (not checked in game).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

use yasmani::{Game, Result, Rotation, Vec3};

use crate::extras::say;
use crate::more::{on, val, Shared, O};

/// The HUD spec for the menu movie, rebuilt every 500 ms.
pub fn tick(g: &Game<'_>, frame: bool) {
    if frame {
        dolly_step(g);
        if on(O::SkyColour) {
            sky(g);
        }
        return;
    }
    let mut lines: Vec<String> = Vec::new();
    let cross = val(O::Crosshair);
    if cross > 0 {
        let c = crate::theme::PALETTE[(val(O::CrossColour) as usize).min(crate::theme::PALETTE.len() - 1)].1;
        lines.push(format!("cross\t{cross}\t{c}"));
    }
    if on(O::Letterbox) {
        lines.push(format!("bars\t{}", val(O::LetterboxSize)));
    }
    if on(O::AnalogClock) {
        let (h, m) = g.clock();
        lines.push(format!("clock\t1840\t80\t56\t{h}\t{m}\t{}", 0xF2F2F2));
    }
    if on(O::TelemetryBar) {
        let mut t = String::new();
        let ft = yasmani::commands::frame_time(g);
        if ft > 0.0 {
            t.push_str(&format!("{:.0} FPS   ", 1.0 / ft));
        }
        if let Ok(p) = g.player().and_then(|p| p.position()) {
            t.push_str(&format!("X {:.0}  Y {:.0}  Z {:.0}   ", p.x, p.y, p.z));
        }
        let (h, m) = g.clock();
        t.push_str(&format!("{h:02}:{m:02}"));
        lines.push(format!("text\t24\t8\t18\t{}\t{t}", 0xF2F2F2));
    }
    yasmani::menu::set_hud(&lines.join("\n"));
}

// ---- Dolly camera ---------------------------------------------------------------------------------

struct Dolly {
    keys: Vec<(Vec3, Rotation)>,
    cam: Option<yasmani::camera::Camera>,
    start: u64,
}

static DOLLY: Shared<Dolly> = Shared(RefCell::new(Dolly { keys: Vec::new(), cam: None, start: 0 }));
static DOLLY_AT: AtomicU64 = AtomicU64::new(0);

pub fn add_key(g: &Game<'_>) {
    let v = g.gameplay_camera();
    let mut d = DOLLY.0.borrow_mut();
    d.keys.push((v.position, v.rotation));
    say(g, &format!("Point {} ajouté", d.keys.len()));
}

pub fn clear(g: &Game<'_>) {
    stop(g);
    DOLLY.0.borrow_mut().keys.clear();
    say(g, "Points effacés");
}

pub fn play(g: &Game<'_>) -> Result<()> {
    let first = {
        let d = DOLLY.0.borrow();
        if d.keys.len() < 2 {
            return Err(yasmani::Error::Refused("ajoute au moins 2 points"));
        }
        d.keys[0]
    };
    let c = g.create_camera(first.0, first.1, val(O::FreeCamFov) as f32)?;
    g.render_cameras(&c, 300)?;
    let mut d = DOLLY.0.borrow_mut();
    d.cam = Some(c);
    d.start = g.now_ms();
    DOLLY_AT.store(1, Relaxed);
    Ok(())
}

pub fn stop(g: &Game<'_>) {
    let c = DOLLY.0.borrow_mut().cam.take();
    if let Some(c) = c {
        let _ = g.stop_rendering_cameras(300);
        c.destroy();
    }
    DOLLY_AT.store(0, Relaxed);
}

pub fn status() -> String {
    let d = DOLLY.0.borrow();
    format!("{} point(s), {}", d.keys.len(), if d.cam.is_some() { "en lecture" } else { "arrêté" })
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut d = b - a;
    while d > 180.0 {
        d -= 360.0;
    }
    while d < -180.0 {
        d += 360.0;
    }
    a + d * t
}

fn dolly_step(g: &Game<'_>) {
    if DOLLY_AT.load(Relaxed) == 0 {
        return;
    }
    let (c, keys, start) = {
        let d = DOLLY.0.borrow();
        let Some(c) = d.cam else { return };
        (c, d.keys.clone(), d.start)
    };
    let seg = (val(O::DollySeconds).max(1) as u64) * 1000;
    let n = keys.len() - 1;
    let mut el = g.now_ms().saturating_sub(start);
    if el >= seg * n as u64 {
        if on(O::DollyLoop) {
            el %= seg * n as u64;
        } else {
            stop(g);
            return;
        }
    }
    let i = ((el / seg) as usize).min(n - 1);
    let t = (el % seg) as f32 / seg as f32;
    let t = t * t * (3.0 - 2.0 * t);
    let (p0, r0) = keys[i];
    let (p1, r1) = keys[i + 1];
    let p = Vec3::new(lerp(p0.x, p1.x, t), lerp(p0.y, p1.y, t), lerp(p0.z, p1.z, t));
    let r = Rotation { pitch: lerp_angle(r0.pitch, r1.pitch, t), roll: lerp_angle(r0.roll, r1.roll, t) + val(O::CamRoll) as f32, yaw: lerp_angle(r0.yaw, r1.yaw, t) };
    let _ = c.set_position(p);
    let _ = c.set_rotation(r);
}

// ---- Sky colour -----------------------------------------------------------------------------------

const SKY_OFFSETS: [usize; 8] = [0x62C, 0x644, 0x6C4, 0x6D0, 0x6DC, 0x708, 0x718, 0x74C];

fn sky(_g: &Game<'_>) {
    let b = yasmani::hooks::game_base();
    if b == 0 {
        return;
    }
    let c = crate::theme::PALETTE[(val(O::SkyColourPick) as usize).min(crate::theme::PALETTE.len() - 1)].1;
    let rgb = [((c >> 16) & 0xFF) as f32 / 170.0, ((c >> 8) & 0xFF) as f32 / 170.0, (c & 0xFF) as f32 / 170.0];
    for buf in [0x0AB4_8D40usize, 0x0AB4_A400] {
        for off in SKY_OFFSETS {
            crate::raw::wr::<[f32; 3]>(b + buf + off, rgb);
        }
    }
}
