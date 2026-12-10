//! Settings > Theme: the menu's colours, position, scale, title and what it shows (Menyoo's themes,
//! fonts and layout options). The look goes to the menu movie through `yasmani::menu::set_style`
//! (the movie's `yasmani_style`, Menu.hx); it is kept in the settings file and put back at start.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use yasmani::menu::{Event, Menu, Page, Row, Style};
use yasmani::{Game, Result};

use crate::extras::say;
use crate::more::{on, set_on, set_val, val, O};

pub const P_THEMES: u32 = 270;

/// Colours offered for each element.
pub const PALETTE: &[(&str, u32)] = &[
    ("Rose Yasmani", 0xF0287A),
    ("Orange coucher", 0xFF9A3C),
    ("Cyan Menyoo", 0x2EC4D6),
    ("Bleu électrique", 0x1E7BFF),
    ("Cyan électrique", 0x00E5FF),
    ("Magenta", 0xE0279B),
    ("Violet profond", 0x6A2BD8),
    ("Indigo nuit", 0x2A2F8F),
    ("Émeraude", 0x16C47F),
    ("Vert toxique", 0x9BE30C),
    ("Or", 0xF2C230),
    ("Orange", 0xFF7A1A),
    ("Rouge sang", 0xC2102F),
    ("Rose vif", 0xFF4FA3),
    ("Blanc", 0xF2F2F2),
    ("Gris clair", 0xB5B5C3),
    ("Gris", 0x6E6E7A),
    ("Anthracite", 0x23232B),
    ("Noir", 0x0A0A0D),
    ("Violet sombre", 0x140A2A),
];

pub const PALETTE_NAMES: &[&str] = &[
    "Rose Yasmani", "Orange coucher", "Cyan Menyoo", "Bleu électrique", "Cyan électrique", "Magenta", "Violet profond",
    "Indigo nuit", "Émeraude", "Vert toxique", "Or", "Orange", "Rouge sang", "Rose vif", "Blanc", "Gris clair", "Gris",
    "Anthracite", "Noir", "Violet sombre",
];

/// Colour choices for an element: the preset's, then the palette.
pub const COL_NAMES: &[&str] = &[
    "Celle du thème", "Rose Yasmani", "Orange coucher", "Cyan Menyoo", "Bleu électrique", "Cyan électrique", "Magenta",
    "Violet profond", "Indigo nuit", "Émeraude", "Vert toxique", "Or", "Orange", "Rouge sang", "Rose vif", "Blanc", "Gris clair",
    "Gris", "Anthracite", "Noir", "Violet sombre",
];

/// Presets: (name, accent, accent 2, banner top, banner bottom, panel, highlight, text, dim, alternate row).
pub const PRESETS: &[(&str, u32, u32, u32, u32, u32, u32, u32, u32, u32)] = &[
    ("Cyan (défaut)", 0x2EE6E6, 0x18B4C6, 0x2EE6E6, 0x18B4C6, 0x0E1A24, 0xF7FAFB, 0xE4EEF2, 0x86A2AE, 0x0E1A24),
    ("Yasmani rose", 0xF0287A, 0xFF9A3C, 0x140A2A, 0x07030F, 0x0B0716, 0xF2F2F2, 0xF2F2F2, 0x9A93B0, 0x140B26),
    ("Classique (cyan)", 0x2EC4D6, 0x1A8FA0, 0x0E2A33, 0x061419, 0x081216, 0xEAF9FB, 0xEAF9FB, 0x8AB3BA, 0x0E1E23),
    ("Rouge sang", 0xC2102F, 0xFF5F5A, 0x2A060C, 0x0F0204, 0x120507, 0xF5E6E8, 0xF5E6E8, 0xB08A90, 0x220A0E),
    ("Magenta cyberpunk", 0xE0279B, 0x00E5FF, 0x1F0624, 0x0A020D, 0x10061A, 0xF2F2F2, 0xF2F2F2, 0xA08FB8, 0x1C0B2A),
    ("Violet profond", 0x6A2BD8, 0xB07CFF, 0x1A0B33, 0x090414, 0x0E071C, 0xF0EAFF, 0xF0EAFF, 0x9C8FC0, 0x180D30),
    ("Bleu électrique", 0x1E7BFF, 0x5CC1FF, 0x081A3A, 0x030A18, 0x06101F, 0xEAF2FF, 0xEAF2FF, 0x8FA3C2, 0x0C1A33),
    ("Cyan électrique", 0x00E5FF, 0x7AF7FF, 0x032A30, 0x011114, 0x041619, 0xE6FDFF, 0xE6FDFF, 0x86B9BF, 0x08242A),
    ("Aurore émeraude", 0x16C47F, 0x7CF2C0, 0x06281B, 0x02100A, 0x05170F, 0xE8FBF2, 0xE8FBF2, 0x86B5A1, 0x0A2419),
    ("Jaune or", 0xF2C230, 0xFFE38A, 0x2A2006, 0x100C02, 0x151005, 0xFFF8E3, 0xFFF8E3, 0xB8A87A, 0x251C08),
    ("Rose vif", 0xFF4FA3, 0xFF9AD0, 0x2D0A1C, 0x12040B, 0x170710, 0xFFEAF4, 0xFFEAF4, 0xC08FA8, 0x290D1D),
    ("Indigo minuit", 0x2A2F8F, 0x6C73E8, 0x0D0F2E, 0x050612, 0x080A1C, 0xECEDFF, 0xECEDFF, 0x9093C2, 0x12153A),
    ("Or solaire", 0xFFB000, 0xFF6A00, 0x2E1E00, 0x120C00, 0x161000, 0xFFF4DC, 0xFFF4DC, 0xC2A878, 0x2A1C04),
    ("Noir furtif", 0x6E6E7A, 0xB5B5C3, 0x141418, 0x060608, 0x0A0A0D, 0xEDEDF2, 0xEDEDF2, 0x8C8C96, 0x15151A),
    ("Coucher orange", 0xFF7A1A, 0xFFC04D, 0x2E1404, 0x120702, 0x170A04, 0xFFF0E3, 0xFFF0E3, 0xC2A08A, 0x2A1408),
    ("Synthwave magenta", 0xE0279B, 0xFF9A3C, 0x23062E, 0x0B0212, 0x12061C, 0xF7EAFF, 0xF7EAFF, 0xB08FC0, 0x200B2E),
    ("Synthwave rose", 0xFF4FA3, 0x6A2BD8, 0x260A2E, 0x0C0312, 0x14071C, 0xFFEAF7, 0xFFEAF7, 0xC08FB8, 0x230D2E),
    ("Vert toxique", 0x9BE30C, 0xD6FF5C, 0x1B2604, 0x0A0F01, 0x0F1503, 0xF4FFE3, 0xF4FFE3, 0xA8B886, 0x1A2408),
    ("Néon perso", 0x00E5FF, 0xE0279B, 0x0A0A1F, 0x03030A, 0x07071A, 0xF2F2F2, 0xF2F2F2, 0x9A93B0, 0x10102A),
    ("Moderne (clair)", 0x1E7BFF, 0x16C47F, 0xF2F2F5, 0xD9D9E0, 0xE9E9EE, 0x1E7BFF, 0x15151A, 0x5A5A66, 0xDCDCE4),
];

pub const PRESET_NAMES: &[&str] = &[
    "Cyan (défaut)", "Yasmani rose", "Classique (cyan)", "Rouge sang", "Magenta cyberpunk", "Violet profond", "Bleu électrique", "Cyan électrique",
    "Aurore émeraude", "Jaune or", "Rose vif", "Indigo minuit", "Or solaire", "Noir furtif", "Coucher orange", "Synthwave magenta",
    "Synthwave rose", "Vert toxique", "Néon perso", "Moderne (clair)",
];

/// Colours chosen by element (palette index; -1: the preset's).
const COLOUR_OPTS: [O; 6] = [O::ColAccent, O::ColAccent2, O::ColBanner, O::ColPanel, O::ColHighlight, O::ColText];
const FLAG_OPTS: [(O, u32); 9] = [
    (O::ShowDescription, 1),
    (O::ShowFooter, 2),
    (O::ShowCounter, 4),
    (O::ShowLogo, 8),
    (O::BannerGradient, 16),
    (O::CenterOptions, 32),
    (O::BoldOptions, 64),
    (O::ThemeAccentBar, 128),
    (O::KeyHints, 256),
];

/// The look the options describe now.
pub fn current() -> Style {
    let p = PRESETS[(val(O::ThemePreset) as usize).min(PRESETS.len() - 1)];
    let mut s = Style {
        x: val(O::MenuX),
        y: val(O::MenuY),
        scale: val(O::MenuScale),
        accent: p.1,
        accent2: p.2,
        banner_top: p.3,
        banner_bottom: p.4,
        panel: p.5,
        panel_alpha: val(O::PanelAlpha),
        highlight: p.6,
        text: p.7,
        text_dim: p.8,
        row_alt: p.9,
        flags: 0,
    };
    let pick = |o: O| {
        let v = val(o);
        (v > 0).then(|| PALETTE[(v as usize - 1).min(PALETTE.len() - 1)].1)
    };
    if let Some(c) = pick(O::ColAccent) {
        s.accent = c;
    }
    if let Some(c) = pick(O::ColAccent2) {
        s.accent2 = c;
    }
    if let Some(c) = pick(O::ColBanner) {
        s.banner_top = c;
        s.banner_bottom = c;
    }
    if let Some(c) = pick(O::ColPanel) {
        s.panel = c;
        s.row_alt = c;
    }
    if let Some(c) = pick(O::ColHighlight) {
        s.highlight = c;
    }
    if let Some(c) = pick(O::ColText) {
        s.text = c;
    }
    for (o, f) in FLAG_OPTS {
        if on(o) {
            s.flags |= f;
        }
    }
    s
}

/// Sends the look to the menu and keeps it.
pub fn apply(g: &Game<'_>) {
    let title = g.store().get("theme.title").unwrap_or_default();
    yasmani::menu::set_style(&current(), &title);
    let _ = g.store().set("theme.v", encode());
}

fn encode() -> String {
    let mut parts: Vec<String> = THEME_VALS.iter().map(|o| format!("{}", val(*o))).collect();
    let mut flags = 0u32;
    for (o, f) in FLAG_OPTS {
        if on(o) {
            flags |= f;
        }
    }
    parts.push(format!("{flags}"));
    parts.join(",")
}

const THEME_VALS: [O; 11] = [
    O::ThemePreset, O::MenuX, O::MenuY, O::MenuScale, O::PanelAlpha, O::ColAccent, O::ColAccent2, O::ColBanner, O::ColPanel,
    O::ColHighlight, O::ColText,
];

fn decode(s: &str) {
    let v: Vec<i32> = s.split(',').filter_map(|x| x.parse().ok()).collect();
    if v.len() != THEME_VALS.len() + 1 {
        return;
    }
    for (o, x) in THEME_VALS.iter().zip(&v) {
        set_val(*o, *x);
    }
    let flags = v[THEME_VALS.len()] as u32;
    for (o, f) in FLAG_OPTS {
        set_on(o, flags & f != 0);
    }
}

/// Defaults (the movie's own look) for the switches, then the saved look.
pub fn start(g: &Game<'_>) {
    for (o, f) in FLAG_OPTS {
        set_on(o, Style::DEFAULT.flags & f != 0);
    }
    if let Some(s) = g.store().get("theme.v") {
        decode(&s);
        apply(g);
    }
}

pub fn reset(g: &Game<'_>) {
    for o in THEME_VALS {
        crate::more::reset_val(o);
    }
    for (o, f) in FLAG_OPTS {
        set_on(o, Style::DEFAULT.flags & f != 0);
    }
    let _ = g.store().remove("theme.title");
    apply(g);
}

fn saved_page(g: &Game<'_>) -> Page {
    let mut rows = Vec::new();
    for k in g.store().keys() {
        if let Some(n) = k.strip_prefix("themes.") {
            rows.push(Row::action(String::from(n)).description("Entrée : appliquer ce thème."));
        }
    }
    if rows.is_empty() {
        rows.push(Row::action("(aucun thème sauvegardé)"));
    }
    Page::new(P_THEMES, "Thèmes sauvegardés", rows)
}

pub fn save_as(g: &Game<'_>) -> Result<()> {
    let n = g.store().keys().iter().filter(|k| k.starts_with("themes.")).count() + 1;
    g.store().set(&format!("themes.Thème {n}"), encode())?;
    say(g, &format!("Thème {n} sauvegardé"));
    Ok(())
}

pub fn build(g: &Game<'_>, id: u32) -> Option<Page> {
    (id == P_THEMES).then(|| saved_page(g))
}

pub fn event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Option<Option<u32>>> {
    let Event::Selected { page: P_THEMES, row } = ev else { return Ok(None) };
    let label = menu.page().and_then(|p| p.rows.get(*row)).map(|r| r.label.clone()).unwrap_or_default();
    if let Some(s) = g.store().get(&format!("themes.{label}")) {
        decode(&s);
        apply(g);
        say(g, &format!("Thème « {label} » appliqué"));
    }
    Ok(Some(None))
}
