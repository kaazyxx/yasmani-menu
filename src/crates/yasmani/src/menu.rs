//! A trainer menu in the style of the game's own menus: a vertical list with a title, a subtitle
//! with the position ("3/25"), one highlighted row, toggles with a check box, submenus marked "›",
//! and an optional search field at the top of a page.
//!
//! This module is only the menu's state: it turns key presses into [`Input`], keeps the pages,
//! selection, scrolling and search text, reports what the player chose as [`Event`]s, and
//! describes what to show as a [`View`]. Drawing the view is separate.

use alloc::string::String;
use alloc::vec::Vec;

use yasmani_rt::keys::Key;

use crate::{Game, Result};

/// A mod's menu, registered with [`Mod::menu`](crate::Mod::menu). Yasmani opens and closes the menu
/// with its key, feeds it the player's key presses while it is open, and shows it on screen.
pub trait MenuHandler {
    /// The first page, when the player opens the menu.
    fn open(&mut self, g: &Game<'_>) -> Result<Page>;
    /// Reacts to what the player chose: run something, [`Menu::push`] a page, update rows after a
    /// search, or [`Menu::close`].
    fn event(&mut self, g: &Game<'_>, menu: &mut Menu, event: Event) -> Result<()>;
}

/// What the player did in the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Up,
    Down,
    PageUp,
    PageDown,
    Select,
    /// Back one page (closes the menu on the first page).
    Back,
    /// A character typed into the page's search field.
    Char(char),
    /// Deletes the last character of the search field, or goes back if it is empty.
    Erase,
    /// Left / right on the highlighted row: changes a value row (Menyoo-style sliders).
    Left,
    Right,
    /// Pins or unpins the highlighted row in the owner's favourites (Tab, or Y on a controller).
    Pin,
}

impl Input {
    /// The menu input for a key press, if the key means one. Letters, digits, space, `-` (Minus or
    /// NumpadSubtract), `.` (Period or NumpadDecimal) and `,` type into the search field.
    pub fn from_key(key: Key, shift: bool) -> Option<Input> {
        Some(match key {
            Key::Up | Key::Numpad8 => Input::Up,
            Key::Left | Key::Numpad4 => Input::Left,
            Key::Right | Key::Numpad6 => Input::Right,
            Key::Tab => Input::Pin,
            Key::Down | Key::Numpad2 => Input::Down,
            Key::PageUp => Input::PageUp,
            Key::PageDown => Input::PageDown,
            Key::Enter | Key::Numpad5 => Input::Select,
            Key::Escape | Key::Numpad0 => Input::Back,
            Key::Backspace => Input::Erase,
            Key::Space => Input::Char(' '),
            Key::Minus if shift => Input::Char('_'),
            Key::Minus | Key::NumpadSubtract => Input::Char('-'),
            Key::Period | Key::NumpadDecimal => Input::Char('.'),
            Key::Comma => Input::Char(','),
            k => {
                let vk = k.vk();
                match vk {
                    b'0'..=b'9' => Input::Char(vk as char),
                    b'A'..=b'Z' => Input::Char(if shift { vk as char } else { vk.to_ascii_lowercase() as char }),
                    _ => return None,
                }
            }
        })
    }
}

/// What a row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    /// Selecting it runs something.
    Action,
    /// Selecting it opens another page.
    Submenu,
    /// An on/off setting, shown with a check box.
    Toggle(bool),
}

/// One row of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub label: String,
    /// Shown on the right of the row (e.g. a vehicle's make).
    pub detail: String,
    pub kind: RowKind,
    /// Shown under the list while the row is highlighted.
    pub description: String,
}

impl Row {
    pub fn action(label: impl Into<String>) -> Self {
        Self::new(label, RowKind::Action)
    }
    pub fn submenu(label: impl Into<String>) -> Self {
        Self::new(label, RowKind::Submenu)
    }
    pub fn toggle(label: impl Into<String>, on: bool) -> Self {
        Self::new(label, RowKind::Toggle(on))
    }
    fn new(label: impl Into<String>, kind: RowKind) -> Self {
        Self {
            label: label.into(),
            detail: String::new(),
            kind,
            description: String::new(),
        }
    }
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

/// A page: a titled list of rows, optionally with a search field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Identifies the page to the code that owns the menu.
    pub id: u32,
    pub title: String,
    pub rows: Vec<Row>,
    /// `Some` for a page with a search field (the text typed so far).
    pub search: Option<String>,
    selected: usize,
    top: usize,
}

impl Page {
    pub fn new(id: u32, title: impl Into<String>, rows: Vec<Row>) -> Self {
        Self {
            id,
            title: title.into(),
            rows,
            search: None,
            selected: 0,
            top: 0,
        }
    }

    /// Gives the page a search field.
    pub fn with_search(mut self) -> Self {
        self.search = Some(String::new());
        self
    }

    /// Replaces the rows (e.g. after the search changed), keeping the selection in range.
    pub fn set_rows(&mut self, rows: Vec<Row>) {
        self.rows = rows;
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
        self.fit();
    }

    /// Scrolls so the selection is visible and the window is as full as the rows allow.
    fn fit(&mut self) {
        if self.selected < self.top {
            self.top = self.selected;
        } else if self.selected >= self.top + VISIBLE_ROWS {
            self.top = self.selected + 1 - VISIBLE_ROWS;
        }
        self.top = self.top.min(self.rows.len().saturating_sub(VISIBLE_ROWS));
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Highlights row `row` (clamped to the rows there are) and scrolls to it.
    pub fn select(&mut self, row: usize) {
        self.selected = row.min(self.rows.len().saturating_sub(1));
        self.fit();
    }
}

/// Whether the menu plays the game's frontend sounds when a row is chosen or the player goes back
/// (a setting of the trainer, read by the runtime).
pub static SOUNDS: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// The menu's look: position (stage pixels, 1920x1080), scale (hundredths), colours (0xRRGGBB), panel
/// alpha (hundredths), flags (1 description, 2 footer, 4 counter, 8 logo, 16 banner gradient, 32
/// centred labels, 64 bold options, 128 logo in the theme colours, 256 key hints) and the title. A mod sets it
/// with [`set_style`]; the runtime hands it to the menu movie (`yasmani_style`) before the next draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub x: i32,
    pub y: i32,
    pub scale: i32,
    pub accent: u32,
    pub accent2: u32,
    pub banner_top: u32,
    pub banner_bottom: u32,
    pub panel: u32,
    pub panel_alpha: i32,
    pub highlight: u32,
    pub text: u32,
    pub text_dim: u32,
    pub row_alt: u32,
    pub flags: u32,
}

impl Style {
    /// The movie's own look (compact cyan / navy panel, top-left, 1.0x).
    pub const DEFAULT: Style = Style {
        x: 126,
        y: 123,
        scale: 100,
        accent: 0x2EE6E6,
        accent2: 0x18B4C6,
        banner_top: 0x2EE6E6,
        banner_bottom: 0x18B4C6,
        panel: 0x0E1A24,
        panel_alpha: 96,
        highlight: 0xF7FAFB,
        text: 0xE4EEF2,
        text_dim: 0x86A2AE,
        row_alt: 0x0E1A24,
        flags: 1 | 2 | 4 | 8 | 16 | 256,
    };
}

static STYLE: [core::sync::atomic::AtomicU32; 14] = [const { core::sync::atomic::AtomicU32::new(0) }; 14];
static STYLE_NAME: [core::sync::atomic::AtomicU8; 24] = [const { core::sync::atomic::AtomicU8::new(0) }; 24];
/// Bumped by every [`set_style`] (0: never set, the movie keeps its own look).
pub static STYLE_GEN: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// Sets the menu's look and title (`name` up to 24 bytes; empty keeps the current one).
pub fn set_style(s: &Style, name: &str) {
    use core::sync::atomic::Ordering::Relaxed;
    let v = [
        s.x as u32, s.y as u32, s.scale as u32, s.accent, s.accent2, s.banner_top, s.banner_bottom, s.panel, s.panel_alpha as u32,
        s.highlight, s.text, s.text_dim, s.row_alt, s.flags,
    ];
    for (a, x) in STYLE.iter().zip(v) {
        a.store(x, Relaxed);
    }
    let b = name.as_bytes();
    let n = if b.len() <= 24 { b.len() } else { name.char_indices().map(|(i, _)| i).filter(|&i| i <= 24).last().unwrap_or(0) };
    for (i, a) in STYLE_NAME.iter().enumerate() {
        a.store(if i < n { b[i] } else { 0 }, Relaxed);
    }
    STYLE_GEN.fetch_add(1, Relaxed);
}

/// The look last set, its title and its generation.
pub fn style() -> (Style, String, u32) {
    use core::sync::atomic::Ordering::Relaxed;
    let g = |i: usize| STYLE[i].load(Relaxed);
    let s = Style {
        x: g(0) as i32,
        y: g(1) as i32,
        scale: g(2) as i32,
        accent: g(3),
        accent2: g(4),
        banner_top: g(5),
        banner_bottom: g(6),
        panel: g(7),
        panel_alpha: g(8) as i32,
        highlight: g(9),
        text: g(10),
        text_dim: g(11),
        row_alt: g(12),
        flags: g(13),
    };
    let bytes: Vec<u8> = STYLE_NAME.iter().map(|a| a.load(Relaxed)).take_while(|&b| b != 0).collect();
    (s, String::from_utf8(bytes).unwrap_or_default(), STYLE_GEN.load(Relaxed))
}

const HUD_MAX: usize = 1024;
static HUD: [core::sync::atomic::AtomicU8; HUD_MAX] = [const { core::sync::atomic::AtomicU8::new(0) }; HUD_MAX];
/// Bumped by every [`set_hud`] that changes the HUD.
pub static HUD_GEN: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// Sets the HUD the menu movie draws even with the menu closed (see Menu.hx `HudLayer`: lines of
/// tab-separated items, `cross`, `bars`, `clock`, `text`). Empty: nothing. Up to 1 KB.
pub fn set_hud(spec: &str) {
    use core::sync::atomic::Ordering::Relaxed;
    if hud() == spec {
        return;
    }
    let b = spec.as_bytes();
    let n = b.len().min(HUD_MAX - 1);
    for (i, a) in HUD.iter().enumerate() {
        a.store(if i < n { b[i] } else { 0 }, Relaxed);
    }
    HUD_GEN.fetch_add(1, Relaxed);
}

/// The HUD last set.
pub fn hud() -> String {
    use core::sync::atomic::Ordering::Relaxed;
    let bytes: Vec<u8> = HUD.iter().map(|a| a.load(Relaxed)).take_while(|&b| b != 0).collect();
    String::from_utf8(bytes).unwrap_or_default()
}

/// What the player chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Selected an action or submenu row (`page` id, row index). For a submenu the owner pushes the
    /// next page with [`Menu::push`].
    Selected { page: u32, row: usize },
    /// Flipped a toggle row; the row already shows the new state.
    Toggled { page: u32, row: usize, on: bool },
    /// The search text of a page changed; the owner updates its rows with [`Page::set_rows`].
    Search { page: u32, text: String },
    /// Left (-1) or right (+1) on a row: the owner changes the row's value, if it has one.
    Adjust { page: u32, row: usize, delta: i32 },
    /// The player asked to pin (or unpin) this row in the favourites.
    Pin { page: u32, row: usize },
    /// The menu was closed.
    Closed,
}

/// How many rows a page shows at once; more scroll.
pub const VISIBLE_ROWS: usize = 13;
/// The longest search text.
pub const MAX_SEARCH: usize = 40;

/// The menu: a stack of pages, open or closed.
#[derive(Clone, Debug, Default)]
pub struct Menu {
    pages: Vec<Page>,
}

impl Menu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self) -> bool {
        !self.pages.is_empty()
    }

    /// Opens the menu on `page`, closing whatever was open.
    pub fn open(&mut self, page: Page) {
        self.pages.clear();
        self.pages.push(page);
    }

    pub fn close(&mut self) {
        self.pages.clear();
    }

    /// Opens a page on top of the current one.
    pub fn push(&mut self, page: Page) {
        self.pages.push(page);
    }

    /// How many pages are open (1: the first page).
    pub fn depth(&self) -> usize {
        self.pages.len()
    }

    /// Takes the top page off (even the first one), for owners that build pages in a scratch menu.
    pub fn take_top(&mut self) -> Option<Page> {
        self.pages.pop()
    }

    /// Goes back to the page under the current one (the first page stays).
    pub fn pop(&mut self) {
        if self.pages.len() > 1 {
            self.pages.pop();
        }
    }

    /// The page being shown.
    pub fn page(&self) -> Option<&Page> {
        self.pages.last()
    }

    pub fn page_mut(&mut self) -> Option<&mut Page> {
        self.pages.last_mut()
    }

    /// Applies one input.
    pub fn input(&mut self, input: Input) -> Option<Event> {
        let page = self.pages.last_mut()?;
        let n = page.rows.len();
        match input {
            Input::Up if n > 0 => page.selected = (page.selected + n - 1) % n,
            Input::Down if n > 0 => page.selected = (page.selected + 1) % n,
            Input::PageUp => page.selected = page.selected.saturating_sub(VISIBLE_ROWS),
            Input::PageDown if n > 0 => page.selected = (page.selected + VISIBLE_ROWS).min(n - 1),
            Input::Select if n > 0 => {
                let (id, row) = (page.id, page.selected);
                let r = &mut page.rows[row];
                return Some(match r.kind {
                    RowKind::Toggle(on) => {
                        r.kind = RowKind::Toggle(!on);
                        Event::Toggled { page: id, row, on: !on }
                    }
                    RowKind::Action | RowKind::Submenu => Event::Selected { page: id, row },
                });
            }
            Input::Left | Input::Right if n > 0 => {
                let delta = if input == Input::Left { -1 } else { 1 };
                return Some(Event::Adjust { page: page.id, row: page.selected, delta });
            }
            Input::Pin if n > 0 => return Some(Event::Pin { page: page.id, row: page.selected }),
            Input::Char(c) => {
                let search = page.search.as_mut()?;
                if search.chars().count() >= MAX_SEARCH || (c == ' ' && search.is_empty()) {
                    return None;
                }
                search.push(c);
                page.selected = 0;
                page.top = 0;
                return Some(Event::Search { page: page.id, text: search.clone() });
            }
            Input::Erase if page.search.as_ref().is_some_and(|s| !s.is_empty()) => {
                let search = page.search.as_mut()?;
                search.pop();
                page.selected = 0;
                page.top = 0;
                return Some(Event::Search { page: page.id, text: search.clone() });
            }
            Input::Back | Input::Erase => {
                self.pages.pop();
                return (!self.is_open()).then_some(Event::Closed);
            }
            _ => return None,
        }
        page.fit();
        None
    }

    /// What to draw, or `None` while the menu is closed.
    pub fn view(&self) -> Option<View> {
        let page = self.pages.last()?;
        let end = (page.top + VISIBLE_ROWS).min(page.rows.len());
        let rows = page.rows[page.top..end].to_vec();
        Some(View {
            title: page.title.clone(),
            search: page.search.clone(),
            highlighted: (!rows.is_empty()).then(|| page.selected - page.top),
            position: if page.rows.is_empty() { 0 } else { page.selected + 1 },
            count: page.rows.len(),
            description: page.rows.get(page.selected).map(|r| r.description.clone()).unwrap_or_default(),
            rows,
        })
    }
}

/// What the menu shows right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub title: String,
    /// The search field's text, for a page with one.
    pub search: Option<String>,
    /// The visible rows (at most [`VISIBLE_ROWS`]).
    pub rows: Vec<Row>,
    /// Which of `rows` is highlighted.
    pub highlighted: Option<usize>,
    /// The highlighted row's position in the whole page (1-based; 0 when empty) and the row count,
    /// for the "3/25" counter.
    pub position: usize,
    pub count: usize,
    /// The highlighted row's description.
    pub description: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::vec;

    fn rows(n: usize) -> Vec<Row> {
        (0..n).map(|i| Row::action(format!("row {i}"))).collect()
    }

    #[test]
    fn keys_map_to_inputs() {
        assert_eq!(Input::from_key(Key::Down, false), Some(Input::Down));
        assert_eq!(Input::from_key(Key::Numpad5, false), Some(Input::Select));
        assert_eq!(Input::from_key(Key::B, false), Some(Input::Char('b')));
        assert_eq!(Input::from_key(Key::B, true), Some(Input::Char('B')));
        assert_eq!(Input::from_key(Key::D9, false), Some(Input::Char('9')));
        assert_eq!(Input::from_key(Key::F5, false), None);
        assert_eq!(Input::from_key(Key::Left, false), Some(Input::Left));
        assert_eq!(Input::from_key(Key::Numpad6, false), Some(Input::Right));
        assert_eq!(Input::from_key(Key::Tab, false), Some(Input::Pin));
    }

    #[test]
    fn left_right_and_pin_report_the_row() {
        let mut m = Menu::new();
        m.open(Page::new(4, "Main", rows(3)));
        m.input(Input::Down);
        assert_eq!(m.input(Input::Left), Some(Event::Adjust { page: 4, row: 1, delta: -1 }));
        assert_eq!(m.input(Input::Right), Some(Event::Adjust { page: 4, row: 1, delta: 1 }));
        assert_eq!(m.input(Input::Pin), Some(Event::Pin { page: 4, row: 1 }));
        m.page_mut().unwrap().set_rows(Vec::new());
        assert_eq!(m.input(Input::Left), None, "nothing to adjust on an empty page");
        let mut p = Page::new(5, "P", rows(30));
        p.select(25);
        m.push(p);
        assert_eq!(m.view().unwrap().position, 26);
        assert_eq!(m.depth(), 2);
        assert_eq!(m.take_top().map(|p| p.id), Some(5));
    }

    #[test]
    fn moving_wraps_and_scrolls() {
        let mut m = Menu::new();
        m.open(Page::new(1, "Main", rows(25)));
        assert_eq!(m.input(Input::Up), None);
        let v = m.view().unwrap();
        assert_eq!((v.position, v.count, v.highlighted), (25, 25, Some(VISIBLE_ROWS - 1)), "wrapped to the last row");
        assert_eq!(v.rows[0].label, format!("row {}", 25 - VISIBLE_ROWS));
        m.input(Input::Down);
        let v = m.view().unwrap();
        assert_eq!((v.position, v.highlighted, v.rows[0].label.as_str()), (1, Some(0), "row 0"));
        m.input(Input::PageDown);
        assert_eq!(m.view().unwrap().position, 1 + VISIBLE_ROWS);
        m.input(Input::PageDown);
        assert_eq!(m.view().unwrap().position, 25, "page down stops at the end");
    }

    #[test]
    fn select_toggle_and_submenu() {
        let mut m = Menu::new();
        m.open(Page::new(1, "Main", vec![Row::submenu("Spawn vehicle"), Row::toggle("Invincible", false)]));
        assert_eq!(m.input(Input::Select), Some(Event::Selected { page: 1, row: 0 }));
        m.input(Input::Down);
        assert_eq!(m.input(Input::Select), Some(Event::Toggled { page: 1, row: 1, on: true }));
        assert_eq!(m.view().unwrap().rows[1].kind, RowKind::Toggle(true));
        assert_eq!(m.input(Input::Select), Some(Event::Toggled { page: 1, row: 1, on: false }));
    }

    #[test]
    fn search_typing_and_erasing() {
        let mut m = Menu::new();
        m.open(Page::new(1, "Main", rows(3)));
        m.push(Page::new(2, "Spawn vehicle", rows(30)).with_search());
        m.input(Input::Down);
        m.input(Input::Down);
        assert_eq!(m.input(Input::Char(' ')), None, "no leading space");
        assert_eq!(m.input(Input::Char('b')), Some(Event::Search { page: 2, text: "b".into() }));
        assert_eq!(m.view().unwrap().position, 1, "typing returns to the first match");
        assert_eq!(m.input(Input::Char('a')), Some(Event::Search { page: 2, text: "ba".into() }));
        m.page_mut().unwrap().set_rows(rows(2));
        assert_eq!(m.view().unwrap().search.as_deref(), Some("ba"));
        assert_eq!(m.input(Input::Erase), Some(Event::Search { page: 2, text: "b".into() }));
        assert_eq!(m.input(Input::Erase), Some(Event::Search { page: 2, text: String::new() }));
        assert_eq!(m.input(Input::Erase), None, "empty search: back to the first page");
        assert_eq!(m.page().unwrap().id, 1);
        assert_eq!(m.input(Input::Char('x')), None, "the first page has no search field");
        assert_eq!(m.input(Input::Back), Some(Event::Closed));
        assert!(!m.is_open() && m.view().is_none());
    }

    #[test]
    fn empty_pages_and_shrinking_rows() {
        let mut m = Menu::new();
        m.open(Page::new(1, "Spawn vehicle", rows(20)).with_search());
        for _ in 0..15 {
            m.input(Input::Down);
        }
        m.page_mut().unwrap().set_rows(rows(4));
        let v = m.view().unwrap();
        assert_eq!((v.position, v.count, v.highlighted), (4, 4, Some(3)));
        m.page_mut().unwrap().set_rows(Vec::new());
        let v = m.view().unwrap();
        assert_eq!((v.position, v.count, v.highlighted), (0, 0, None));
        assert_eq!(m.input(Input::Select), None);
        assert_eq!(m.input(Input::Down), None);
    }

    #[test]
    fn description_follows_the_highlight() {
        let mut m = Menu::new();
        m.open(Page::new(1, "Main", vec![Row::action("a").description("first"), Row::action("b")]));
        assert_eq!(m.view().unwrap().description, "first");
        m.input(Input::Down);
        assert_eq!(m.view().unwrap().description, "");
    }

    #[test]
    fn closed_menu_ignores_all_inputs() {
        let mut m = Menu::new();
        m.open(Page::new(1, "Main", rows(3)));
        m.push(Page::new(2, "Sub", rows(3)));
        m.close();
        assert!(!m.is_open());
        assert_eq!(m.input(Input::Erase), None);
        assert_eq!(m.input(Input::Back), None);
        assert_eq!(m.input(Input::Select), None);
        assert_eq!(m.input(Input::Down), None);
        assert!(!m.is_open() && m.view().is_none());
    }
}
