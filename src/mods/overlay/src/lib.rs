//! Yasmani Menu drawn over the game with Direct3D 12, in a Menyoo-like layout.
//!
//! This DLL only draws: the trainer keeps the menu's state and input, and sends the page to show
//! through [`yasmani_overlay_frame`]. Hooking the swap chain and running Dear ImGui is done by
//! [hudhook](https://github.com/veeenu/hudhook) (MIT).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use hudhook::hooks::dx12::ImguiDx12Hooks;
use hudhook::imgui::{Context, DrawListMut, FontConfig, FontGlyphRanges, FontId, FontSource, Ui};
use hudhook::{ImguiRenderLoop, RenderContext};

#[derive(Default, Clone)]
struct Frame {
    visible: bool,
    title: String,
    search: Option<String>,
    position: u32,
    count: u32,
    highlighted: i32,
    description: String,
    rows: Vec<(char, String, String)>,
}

static FRAME: Mutex<Option<Frame>> = Mutex::new(None);
/// Set once the overlay has drawn a frame: the trainer then stops using the game's own menu.
static DRAWING: AtomicBool = AtomicBool::new(false);

/// Fields separated by U+001E: visible, title, search (`+text` or `-`), position, count,
/// highlighted (-1 for none), description, rows (`kind \t label \t detail` per line).
fn parse(text: &str) -> Option<Frame> {
    let mut f = text.split('\u{1e}');
    let visible = f.next()? == "1";
    let title = f.next()?.to_owned();
    let search = f.next()?.strip_prefix('+').map(str::to_owned);
    let position = f.next()?.parse().ok()?;
    let count = f.next()?.parse().ok()?;
    let highlighted = f.next()?.parse().ok()?;
    let description = f.next()?.to_owned();
    let rows = f
        .next()?
        .lines()
        .filter_map(|line| {
            let mut c = line.split('\t');
            let kind = c.next()?.chars().next()?;
            Some((kind, c.next()?.to_owned(), c.next().unwrap_or("").to_owned()))
        })
        .collect();
    Some(Frame { visible, title, search, position, count, highlighted, description, rows })
}

/// Called by the trainer whenever the menu changes. Returns 1 while this overlay is drawing,
/// 0 until its first frame (the trainer then keeps its own menu).
///
/// # Safety
/// `data` must point to `len` readable bytes.
#[no_mangle]
pub unsafe extern "system" fn yasmani_overlay_frame(data: *const u8, len: usize) -> u32 {
    if !data.is_null() && len > 0 {
        let bytes = std::slice::from_raw_parts(data, len);
        if let Some(frame) = std::str::from_utf8(bytes).ok().and_then(parse) {
            *FRAME.lock().unwrap_or_else(|e| e.into_inner()) = Some(frame);
        }
    }
    DRAWING.load(Ordering::Relaxed) as u32
}

/// Messages shown at the top right: the text and when it arrived.
static TOASTS: Mutex<Vec<(String, std::time::Instant)>> = Mutex::new(Vec::new());
const TOAST_SECONDS: f32 = 4.0;
/// The speed the trainer last sent (km/h, bits of an f32) and when; negative: no speedometer.
static SPEED: Mutex<Option<(f32, std::time::Instant)>> = Mutex::new(None);

/// When the trainer last asked for the money bag rain.
static BAG_RAIN: Mutex<Option<std::time::Instant>> = Mutex::new(None);

/// Keeps bags of money falling across the screen; call it every frame while they should.
#[no_mangle]
pub extern "system" fn yasmani_overlay_bags() {
    *BAG_RAIN.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now());
}

/// Shows `data` (UTF-8) as a notification. Returns 1 while this overlay is drawing.
///
/// # Safety
/// `data` must point to `len` readable bytes.
#[no_mangle]
pub unsafe extern "system" fn yasmani_overlay_toast(data: *const u8, len: usize) -> u32 {
    if !DRAWING.load(Ordering::Relaxed) || data.is_null() {
        return 0;
    }
    if let Ok(text) = std::str::from_utf8(std::slice::from_raw_parts(data, len)) {
        let mut t = TOASTS.lock().unwrap_or_else(|e| e.into_inner());
        t.push((text.to_owned(), std::time::Instant::now()));
        let extra = t.len().saturating_sub(5);
        t.drain(..extra);
    }
    1
}

/// The speed of the player's vehicle in km/h, sent every frame; negative hides the speedometer.
#[no_mangle]
pub extern "system" fn yasmani_overlay_speed(kmh: f32) {
    *SPEED.lock().unwrap_or_else(|e| e.into_inner()) =
        (kmh >= 0.0 && kmh.is_finite()).then(|| (kmh, std::time::Instant::now()));
}

/// The mission name in the newest autosave under LarpCity's data folder.
fn autosave_title(data: &std::path::Path) -> Option<String> {
    fn walk(dir: &std::path::Path, depth: u32, in_save: bool, out: &mut Vec<(std::time::SystemTime, std::path::PathBuf)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if depth < 6 && name != "temp" {
                    walk(&path, depth + 1, in_save || name.starts_with("SARC"), out);
                }
            } else if in_save && name == "0" {
                if let Ok(at) = e.metadata().and_then(|m| m.modified()) {
                    out.push((at, path));
                }
            }
        }
    }
    let mut files = Vec::new();
    walk(data, 0, false, &mut files);
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.iter().find_map(|(_, path)| title_in(&std::fs::read(path).ok()?))
}

/// The text after "(Auto) " in a save (UTF-16, ending with a zero).
fn title_in(bytes: &[u8]) -> Option<String> {
    let mark: Vec<u8> = "(Auto) ".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let start = bytes.windows(mark.len()).position(|w| w == mark)? + mark.len();
    let units: Vec<u16> = bytes[start..]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&c| c != 0)
        .take(80)
        .collect();
    (!units.is_empty()).then(|| String::from_utf16_lossy(&units))
}

/// Announces the current mission, then each time the autosave moves to another one.
fn watch_saves() {
    let Ok(data) = std::env::var("LARP_DATA_DIR") else { return };
    std::thread::spawn(move || {
        let mut last: Option<String> = None;
        loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            if !DRAWING.load(Ordering::Relaxed) {
                continue;
            }
            let Some(title) = autosave_title(std::path::Path::new(&data)) else { continue };
            if last.as_ref() == Some(&title) {
                continue;
            }
            let text = match last {
                Some(_) => format!("Mission validée ! Maintenant : {title}"),
                None => format!("Mission actuelle : {title}"),
            };
            TOASTS.lock().unwrap_or_else(|e| e.into_inner()).push((text, std::time::Instant::now()));
            last = Some(title);
        }
    });
}

struct Fonts {
    title: FontId,
    row: FontId,
    bold: FontId,
    small: FontId,
    huge: FontId,
}

// SAFETY: font ids are only made and used on the thread that renders; they never move.
unsafe impl Send for Fonts {}
unsafe impl Sync for Fonts {}

#[derive(Default)]
struct Overlay {
    fonts: Option<Fonts>,
}

const fn rgb(r: u8, g: u8, b: u8) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}
const fn rgba(r: u8, g: u8, b: u8, a: f32) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a]
}

const CYAN: [f32; 4] = rgb(0x2E, 0xE0, 0xE6);
const CYAN_DARK: [f32; 4] = rgb(0x12, 0xB8, 0xC8);
const NAVY: [f32; 4] = rgba(0x0D, 0x18, 0x24, 0.96);
const PILL: [f32; 4] = rgba(0xFF, 0xFF, 0xFF, 0.10);
const WHITE: [f32; 4] = rgb(0xFF, 0xFF, 0xFF);
const SELECTED: [f32; 4] = rgb(0xEE, 0xF3, 0xF7);
const DARK: [f32; 4] = rgb(0x0A, 0x10, 0x18);
const DIM: [f32; 4] = rgb(0xC5, 0xD0, 0xDA);
const GREEN: [f32; 4] = rgb(0x3D, 0xE0, 0x7A);
const GREY: [f32; 4] = rgb(0x6B, 0x77, 0x85);

/// Latin, French ligatures, and the punctuation the menu uses (dashes, quotes, bullet, arrows).
static GLYPHS: &[u32] = &[0x20, 0xFF, 0x152, 0x153, 0x2013, 0x2026, 0x2039, 0x203A, 0x20AC, 0x20AC, 0];

fn fit(ui: &Ui, text: &str, width: f32) -> String {
    if ui.calc_text_size(text)[0] <= width {
        return text.to_owned();
    }
    let mut out = text.to_owned();
    while out.pop().is_some() {
        let candidate = format!("{out}…");
        if ui.calc_text_size(&candidate)[0] <= width {
            return candidate;
        }
    }
    String::new()
}

/// Greedy word wrap for the description box.
fn wrap(ui: &Ui, text: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let next = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if ui.calc_text_size(&next)[0] > width && !line.is_empty() {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn outlined(dl: &DrawListMut<'_>, at: [f32; 2], text: &str) {
    for (dx, dy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0), (2.0, 2.0)] {
        dl.add_text([at[0] + dx, at[1] + dy], DARK, text);
    }
    dl.add_text(at, WHITE, text);
}

impl Overlay {
    fn draw_menu(&self, ui: &Ui, fonts: &Fonts, f: &Frame) {
        let dl = ui.get_foreground_draw_list();
        let s = (ui.io().display_size[1] / 1080.0).max(0.6);
        let (x, w) = (80.0 * s, 360.0 * s);
        let mut y = 80.0 * s;
        let radius = 12.0 * s;

        let header_h = 78.0 * s;
        let search_h = if f.search.is_some() { 30.0 * s } else { 0.0 };
        let row_h = 30.0 * s;
        let body_h = search_h + row_h * f.rows.len().max(1) as f32 + 14.0 * s;
        let footer_h = 28.0 * s;
        let total = header_h + body_h + footer_h;

        // Soft shadow.
        for i in (1..6).rev() {
            let g = i as f32 * 3.0 * s;
            dl.add_rect([x - g, y - g + 4.0 * s], [x + w + g, y + total + g + 4.0 * s], rgba(0, 0, 0, 0.07))
                .filled(true)
                .rounding(radius + g)
                .build();
        }

        // Header: cyan band with a few diagonal stripes and the page title.
        dl.add_rect([x, y], [x + w, y + header_h + radius], CYAN).filled(true).rounding(radius).build();
        dl.with_clip_rect([x, y], [x + w, y + header_h], || {
            for i in 0..9 {
                let sx = x + i as f32 * 52.0 * s - 40.0 * s;
                dl.add_line([sx, y + header_h], [sx + 60.0 * s, y], rgba(255, 255, 255, 0.12))
                    .thickness(10.0 * s)
                    .build();
            }
        });
        dl.add_rect([x, y + header_h - 6.0 * s], [x + w, y + header_h], CYAN_DARK).filled(true).build();
        {
            let _t = ui.push_font(fonts.title);
            let title = fit(ui, &f.title, w - 70.0 * s);
            let size = ui.calc_text_size(&title);
            outlined(&dl, [x + (w - size[0]) / 2.0, y + (header_h - size[1]) / 2.0 - 3.0 * s], &title);
        }
        // Search lens.
        let lens = [x + w - 26.0 * s, y + 26.0 * s];
        dl.add_circle(lens, 13.0 * s, rgba(10, 16, 24, 0.75)).filled(true).build();
        dl.add_circle([lens[0] - 2.0 * s, lens[1] - 2.0 * s], 5.0 * s, WHITE).thickness(2.0 * s).build();
        dl.add_line([lens[0] + 2.0 * s, lens[1] + 2.0 * s], [lens[0] + 6.0 * s, lens[1] + 6.0 * s], WHITE)
            .thickness(2.0 * s)
            .build();
        y += header_h;

        dl.add_rect([x, y], [x + w, y + body_h], NAVY).filled(true).build();
        y += 7.0 * s;
        if let Some(search) = &f.search {
            dl.add_rect([x + 10.0 * s, y], [x + w - 10.0 * s, y + search_h - 5.0 * s], PILL)
                .filled(true)
                .rounding(6.0 * s)
                .build();
            let _t = ui.push_font(fonts.row);
            let shown = if search.is_empty() { "Rechercher : tape au clavier".to_owned() } else { format!("{search}_") };
            dl.add_text([x + 20.0 * s, y + 3.0 * s], if search.is_empty() { GREY } else { WHITE }, shown);
            y += search_h;
        }
        if f.rows.is_empty() {
            let _t = ui.push_font(fonts.row);
            dl.add_text([x + 20.0 * s, y + 6.0 * s], GREY, "Aucun résultat");
        }
        for (i, (kind, label, detail)) in f.rows.iter().enumerate() {
            let top = y + i as f32 * row_h;
            // A label such as "--- Titre ---" is a section separator.
            if label.starts_with("---") {
                let caption = label.trim_matches(|c| c == '-' || c == ' ').to_uppercase();
                let _t = ui.push_font(fonts.small);
                let size = ui.calc_text_size(&caption);
                let mid = top + row_h / 2.0;
                let left = x + (w - size[0]) / 2.0;
                dl.add_line([x + 14.0 * s, mid], [left - 8.0 * s, mid], CYAN_DARK).build();
                dl.add_line([left + size[0] + 8.0 * s, mid], [x + w - 14.0 * s, mid], CYAN_DARK).build();
                dl.add_text([left, mid - size[1] / 2.0], CYAN, &caption);
                continue;
            }
            let selected = f.highlighted == i as i32;
            if selected {
                dl.add_rect([x + 8.0 * s, top + 2.0 * s], [x + w - 8.0 * s, top + row_h - 2.0 * s], SELECTED)
                    .filled(true)
                    .rounding(7.0 * s)
                    .build();
            }
            let ink = if selected { DARK } else { DIM };
            let _t = ui.push_font(if selected { fonts.bold } else { fonts.row });
            let line = ui.calc_text_size("Ag")[1];
            let ty = top + (row_h - line) / 2.0;
            dl.add_circle([x + 22.0 * s, top + row_h / 2.0], 3.0 * s, if selected { CYAN_DARK } else { CYAN })
                .filled(true)
                .build();

            let mut right = x + w - 18.0 * s;
            match kind {
                's' => {
                    dl.add_text([right - 6.0 * s, ty], ink, "›");
                    right -= 18.0 * s;
                }
                '0' | '1' => {
                    let c = [right - 5.0 * s, top + row_h / 2.0];
                    dl.add_circle(c, 6.5 * s, if *kind == '1' { GREEN } else { GREY }).filled(true).build();
                    right -= 22.0 * s;
                }
                _ => {}
            }
            if !detail.is_empty() {
                let _s = ui.push_font(fonts.small);
                let text = fit(ui, detail, w * 0.38);
                let size = ui.calc_text_size(&text);
                let left = right - size[0] - 12.0 * s;
                dl.add_rect([left, top + 6.0 * s], [right, top + row_h - 6.0 * s], if selected { rgba(10, 16, 24, 0.85) } else { PILL })
                    .filled(true)
                    .rounding(5.0 * s)
                    .build();
                dl.add_text([left + 6.0 * s, top + (row_h - size[1]) / 2.0], WHITE, &text);
                right = left - 8.0 * s;
            }
            let label = fit(ui, label, right - (x + 34.0 * s));
            dl.add_text([x + 34.0 * s, ty], ink, &label);
        }
        y += body_h - 7.0 * s;

        // Footer.
        dl.add_rect([x, y - radius], [x + w, y + footer_h], CYAN).filled(true).rounding(radius).build();
        dl.add_rect([x, y - radius], [x + w, y], NAVY).filled(true).build();
        {
            let _t = ui.push_font(fonts.small);
            let line = ui.calc_text_size("Ag")[1];
            let ty = y + (footer_h - line) / 2.0;
            dl.add_text([x + 14.0 * s, ty], DARK, "F4  •  YASMANI  •  DX12");
            let counter = format!("{} / {}", f.position, f.count);
            let size = ui.calc_text_size(&counter);
            dl.add_text([x + w - size[0] - 14.0 * s, ty], DARK, counter);
        }
        y += footer_h + 8.0 * s;

        // Description of the highlighted row.
        if !f.description.is_empty() {
            let _t = ui.push_font(fonts.row);
            let lines = wrap(ui, &f.description, w - 28.0 * s);
            let line = ui.calc_text_size("Ag")[1];
            let h = line * lines.len() as f32 + 16.0 * s;
            dl.add_rect([x, y], [x + w, y + h], NAVY).filled(true).rounding(8.0 * s).build();
            for (i, text) in lines.iter().enumerate() {
                dl.add_text([x + 14.0 * s, y + 8.0 * s + i as f32 * line], DIM, text);
            }
        }

        self.draw_hints(ui, &dl, fonts, s);
    }

    /// Notifications at the top right: they slide in, stay a few seconds and fade out.
    fn draw_toasts(&self, ui: &Ui, fonts: &Fonts) {
        let now = std::time::Instant::now();
        let list = {
            let mut t = TOASTS.lock().unwrap_or_else(|e| e.into_inner());
            t.retain(|(_, at)| now.duration_since(*at).as_secs_f32() < TOAST_SECONDS);
            t.clone()
        };
        if list.is_empty() {
            return;
        }
        let dl = ui.get_foreground_draw_list();
        let s = (ui.io().display_size[1] / 1080.0).max(0.6);
        let w = 340.0 * s;
        let mut y = 150.0 * s;
        let _t = ui.push_font(fonts.row);
        let line = ui.calc_text_size("Ag")[1];
        for (text, at) in list {
            let age = now.duration_since(at).as_secs_f32();
            let slide = (age / 0.25).min(1.0);
            let slide = 1.0 - (1.0 - slide) * (1.0 - slide);
            let alpha = ((TOAST_SECONDS - age) / 0.5).min(1.0).max(0.0);
            let lines = wrap(ui, &text, w - 40.0 * s);
            let h = line * lines.len() as f32 + 22.0 * s;
            let x = ui.io().display_size[0] - (w + 50.0 * s) * slide + (1.0 - slide) * 20.0 * s;
            dl.add_rect([x, y], [x + w, y + h], rgba(0x0D, 0x18, 0x24, 0.94 * alpha))
                .filled(true)
                .rounding(10.0 * s)
                .build();
            dl.add_rect([x, y + 6.0 * s], [x + 5.0 * s, y + h - 6.0 * s], rgba(0x2E, 0xE0, 0xE6, alpha))
                .filled(true)
                .rounding(3.0 * s)
                .build();
            for (i, l) in lines.iter().enumerate() {
                dl.add_text([x + 20.0 * s, y + 11.0 * s + i as f32 * line], rgba(255, 255, 255, alpha), l);
            }
            // The time left.
            let left = (1.0 - age / TOAST_SECONDS).max(0.0);
            dl.add_rect([x + 12.0 * s, y + h - 4.0 * s], [x + 12.0 * s + (w - 24.0 * s) * left, y + h - 2.0 * s], rgba(0x2E, 0xE0, 0xE6, 0.7 * alpha))
                .filled(true)
                .build();
            y += h + 8.0 * s;
        }
    }

    /// Sacks marked with a dollar sign, falling.
    fn draw_bags(&self, ui: &Ui, fonts: &Fonts) {
        let asked = *BAG_RAIN.lock().unwrap_or_else(|e| e.into_inner());
        if !asked.is_some_and(|at| at.elapsed().as_millis() < 500) {
            return;
        }
        let dl = ui.get_foreground_draw_list();
        let [w, h] = ui.io().display_size;
        let s = (h / 1080.0).max(0.6);
        let t = ui.time() as f32;
        let _f = ui.push_font(fonts.title);
        let mark = ui.calc_text_size("$");
        for i in 0..28 {
            let n = i as f32;
            let size = (0.7 + (n * 0.37).fract() * 0.6) * s;
            let speed = (190.0 + (n * 0.73).fract() * 230.0) * s;
            let x = (n * 0.618_034).fract() * w + (t * 1.7 + n).sin() * 22.0 * s;
            let y = (t * speed + n * 211.0 * s) % (h + 200.0 * s) - 100.0 * s;
            let r = 30.0 * size;
            let sack = rgb(0xC8, 0x9B, 0x5A);
            let edge = rgb(0x5E, 0x43, 0x1F);
            // The neck, then the round body and the string around the neck.
            dl.add_triangle([x - r * 0.65, y - r * 1.55], [x + r * 0.65, y - r * 1.55], [x, y - r * 0.55], sack).filled(true).build();
            dl.add_circle([x, y], r, sack).filled(true).num_segments(28).build();
            dl.add_circle([x, y], r, edge).thickness(2.5 * s).num_segments(28).build();
            dl.add_line([x - r * 0.45, y - r * 0.95], [x + r * 0.45, y - r * 0.95], edge).thickness(5.0 * size).build();
            dl.add_text([x - mark[0] / 2.0, y - mark[1] / 2.0], rgb(0x1F, 0x7A, 0x2E), "$");
        }
    }

    /// A dial at the bottom centre with the speed in km/h.
    fn draw_speed(&self, ui: &Ui, fonts: &Fonts) {
        let speed = *SPEED.lock().unwrap_or_else(|e| e.into_inner());
        // Not sent for half a second: out of the vehicle, or the option is off.
        let Some((kmh, _)) = speed.filter(|(_, at)| at.elapsed().as_millis() < 500) else { return };
        let dl = ui.get_foreground_draw_list();
        let s = (ui.io().display_size[1] / 1080.0).max(0.6);
        let [dw, dh] = ui.io().display_size;
        let c = [dw / 2.0, dh - 125.0 * s];
        let r = 92.0 * s;
        dl.add_circle(c, r + 12.0 * s, rgba(0x0D, 0x18, 0x24, 0.82)).filled(true).num_segments(64).build();
        const START: f32 = 135.0;
        const SWEEP: f32 = 270.0;
        const TOP: f32 = 320.0;
        let point = |deg: f32, rr: f32| {
            let a = deg.to_radians();
            [c[0] + a.cos() * rr, c[1] + a.sin() * rr]
        };
        let steps = 54;
        let lit = ((kmh / TOP).min(1.0) * steps as f32).round() as i32;
        for i in 0..steps {
            let a = START + SWEEP * i as f32 / steps as f32;
            let colour = if i >= lit {
                rgba(255, 255, 255, 0.12)
            } else if i > steps * 4 / 5 {
                rgb(0xF6, 0x5D, 0x8E)
            } else {
                CYAN
            };
            dl.add_line(point(a, r - 12.0 * s), point(a + 3.2, r), colour).thickness(4.0 * s).build();
        }
        let text = format!("{}", kmh.round() as i32);
        {
            let _t = ui.push_font(fonts.huge);
            let size = ui.calc_text_size(&text);
            dl.add_text([c[0] - size[0] / 2.0, c[1] - size[1] / 2.0 - 8.0 * s], WHITE, &text);
        }
        let _t = ui.push_font(fonts.small);
        let size = ui.calc_text_size("KM/H");
        dl.add_text([c[0] - size[0] / 2.0, c[1] + 30.0 * s], CYAN, "KM/H");
    }

    /// Key hints at the bottom right.
    /// (The draw list is the caller's: imgui allows only one handle to it at a time.)
    fn draw_hints(&self, ui: &Ui, dl: &DrawListMut<'_>, fonts: &Fonts, s: f32) {
        let _t = ui.push_font(fonts.small);
        let hints = [("Retour", "ÉCHAP"), ("Choisir", "ENTRÉE"), ("Épingler", "TAB"), ("Page", "PGPRÉC / PGSUIV")];
        let widths: Vec<(f32, f32)> =
            hints.iter().map(|(a, k)| (ui.calc_text_size(a)[0], ui.calc_text_size(k)[0] + 12.0 * s)).collect();
        let total: f32 = widths.iter().map(|(a, k)| a + k + 24.0 * s).sum::<f32>() + 8.0 * s;
        let [dw, dh] = ui.io().display_size;
        let (mut x, y, h) = (dw - total - 40.0 * s, dh - 70.0 * s, 28.0 * s);
        dl.add_rect([x, y], [x + total, y + h], NAVY).filled(true).rounding(8.0 * s).build();
        dl.add_line([x + 8.0 * s, y + h], [x + total - 8.0 * s, y + h], CYAN).thickness(2.0 * s).build();
        x += 14.0 * s;
        let line = ui.calc_text_size("Ag")[1];
        for ((action, key), (aw, kw)) in hints.iter().zip(widths) {
            dl.add_text([x, y + (h - line) / 2.0], DIM, action);
            x += aw + 7.0 * s;
            dl.add_rect([x, y + 5.0 * s], [x + kw, y + h - 5.0 * s], SELECTED).filled(true).rounding(4.0 * s).build();
            dl.add_text([x + 6.0 * s, y + (h - line) / 2.0], DARK, key);
            x += kw + 17.0 * s;
        }
    }
}

impl ImguiRenderLoop for Overlay {
    fn initialize<'a>(&'a mut self, ctx: &mut Context, _render: &'a mut dyn RenderContext) {
        watch_saves();
        // A panic ends the game (panic = abort): say where, in a file beside the temp folder.
        std::panic::set_hook(Box::new(|info| {
            let _ = std::fs::write(std::env::temp_dir().join("yasmani_overlay.log"), format!("{info}
"));
        }));
        ctx.set_ini_filename(None);
        // SAFETY: a plain query of the screen's height.
        let screen = unsafe {
            use hudhook::windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CYSCREEN};
            GetSystemMetrics(SM_CYSCREEN)
        };
        let s = (screen as f32 / 1080.0).max(0.8);
        let regular = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf").ok();
        let bold = std::fs::read(r"C:\Windows\Fonts\segoeuib.ttf").ok();
        let (Some(regular), Some(bold)) = (regular, bold) else { return };
        let mut add = |data: &[u8], size: f32| {
            ctx.fonts().add_font(&[FontSource::TtfData {
                data,
                size_pixels: (size * s).round(),
                config: Some(FontConfig { glyph_ranges: FontGlyphRanges::from_slice(GLYPHS), ..FontConfig::default() }),
            }])
        };
        self.fonts = Some(Fonts {
            row: add(&regular, 17.0),
            title: add(&bold, 30.0),
            bold: add(&bold, 17.0),
            small: add(&bold, 13.0),
            huge: add(&bold, 52.0),
        });
    }

    fn render(&mut self, ui: &mut Ui) {
        let Some(fonts) = &self.fonts else { return };
        DRAWING.store(true, Ordering::Relaxed);
        let frame = FRAME.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(frame) = frame.filter(|f| f.visible) {
            self.draw_menu(ui, fonts, &frame);
        }
        // Each takes the foreground draw list in turn (imgui allows one handle at a time).
        self.draw_bags(ui, fonts);
        self.draw_speed(ui, fonts);
        self.draw_toasts(ui, fonts);
    }
}

hudhook::hudhook!(ImguiDx12Hooks, Overlay::default());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_from_the_trainer_is_read() {
        let f = parse("1\u{1e}Véhicule\u{1e}+ni\u{1e}2\u{1e}30\u{1e}1\u{1e}desc\u{1e}s\tGarage\t\n1\tNitro\ton").unwrap();
        assert!(f.visible);
        assert_eq!(f.title, "Véhicule");
        assert_eq!(f.search.as_deref(), Some("ni"));
        assert_eq!((f.position, f.count, f.highlighted), (2, 30, 1));
        assert_eq!(f.rows.len(), 2);
        assert_eq!(f.rows[1], ('1', "Nitro".to_owned(), "on".to_owned()));
        assert!(!parse("0\u{1e}\u{1e}-\u{1e}0\u{1e}0\u{1e}-1\u{1e}\u{1e}").unwrap().visible);
    }
}
