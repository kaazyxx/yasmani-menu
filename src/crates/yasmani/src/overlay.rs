//! The DirectX 12 overlay (`yasmani_overlay.dll`, loaded by the injector beside the trainer).
//! The menu's state stays here; the overlay only draws what it is sent. Without it, or until it
//! has drawn a frame, the game's own menu movie is used.

use alloc::format;
use alloc::string::String;

use crate::menu::{RowKind, View};

const DLL: &str = "yasmani_overlay.dll";
const EXPORT: &str = "yasmani_overlay_frame";

type FrameFn = unsafe extern "system" fn(*const u8, usize) -> u32;

fn clean(s: &str) -> String {
    s.replace(['\t', '\n', '\r', '\u{1e}'], " ")
}

/// The wire form the overlay reads: fields separated by U+001E.
pub(crate) fn encode(view: Option<&View>) -> String {
    let Some(v) = view else {
        return String::from("0\u{1e}\u{1e}-\u{1e}0\u{1e}0\u{1e}-1\u{1e}\u{1e}");
    };
    let search = v.search.as_deref().map_or_else(|| String::from("-"), |s| format!("+{}", clean(s)));
    let mut rows = String::new();
    for (i, r) in v.rows.iter().enumerate() {
        if i > 0 {
            rows.push('\n');
        }
        rows.push(match r.kind {
            RowKind::Action => 'a',
            RowKind::Submenu => 's',
            RowKind::Toggle(false) => '0',
            RowKind::Toggle(true) => '1',
        });
        rows.push('\t');
        rows.push_str(&clean(&r.label));
        rows.push('\t');
        rows.push_str(&clean(&r.detail));
    }
    let highlighted = v.highlighted.map_or(-1, |h| h as i32);
    format!(
        "1\u{1e}{}\u{1e}{search}\u{1e}{}\u{1e}{}\u{1e}{highlighted}\u{1e}{}\u{1e}{rows}",
        clean(&v.title),
        v.position,
        v.count,
        clean(&v.description),
    )
}

/// Sends the view. `true`: the overlay is drawing it, so the movie must not.
pub(crate) fn send(view: Option<&View>) -> bool {
    // SAFETY: looks the export up in the loaded modules; the signature is the overlay's own.
    let Some(f) = (unsafe { yasmani_rt::win32::resolve_proc(DLL, EXPORT) }) else {
        return false;
    };
    let f: FrameFn = unsafe { core::mem::transmute(f) };
    let wire = encode(view);
    // SAFETY: a pointer and length of a live string.
    unsafe { f(wire.as_ptr(), wire.len()) != 0 }
}

impl crate::Game<'_> {
    /// Shows a notification in the DirectX 12 overlay. `false` when there is no overlay (use
    /// the game's own message then).
    pub fn overlay_toast(&self, text: &str) -> bool {
        // SAFETY: looks the export up in the loaded modules.
        let Some(f) = (unsafe { yasmani_rt::win32::resolve_proc(DLL, "yasmani_overlay_toast") }) else {
            return false;
        };
        let f: FrameFn = unsafe { core::mem::transmute(f) };
        // SAFETY: a pointer and length of a live string.
        unsafe { f(text.as_ptr(), text.len()) != 0 }
    }

    /// Bags of money falling across the screen; call it every frame while they should.
    pub fn overlay_bags(&self) {
        // SAFETY: looks the export up in the loaded modules.
        let Some(f) = (unsafe { yasmani_rt::win32::resolve_proc(DLL, "yasmani_overlay_bags") }) else {
            return;
        };
        let f: unsafe extern "system" fn() = unsafe { core::mem::transmute(f) };
        // SAFETY: the overlay's own signature.
        unsafe { f() }
    }

    /// The speedometer of the overlay, in km/h; call it every frame, negative to hide it.
    pub fn overlay_speed(&self, kmh: f32) {
        // SAFETY: looks the export up in the loaded modules.
        let Some(f) = (unsafe { yasmani_rt::win32::resolve_proc(DLL, "yasmani_overlay_speed") }) else {
            return;
        };
        let f: unsafe extern "system" fn(f32) = unsafe { core::mem::transmute(f) };
        // SAFETY: the overlay's own signature.
        unsafe { f(kmh) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::{Menu, Page, Row};
    use alloc::vec;

    #[test]
    fn a_view_is_encoded_for_the_overlay() {
        let mut m = Menu::new();
        m.open(Page::new(1, "Joueur", vec![Row::submenu("Santé"), Row::toggle("Invincible", true).detail("x")]));
        let wire = encode(m.view().as_ref());
        assert_eq!(wire, "1\u{1e}Joueur\u{1e}-\u{1e}1\u{1e}2\u{1e}0\u{1e}\u{1e}s\tSanté\t\n1\tInvincible\tx");
        assert!(encode(None).starts_with('0'));
    }
}
