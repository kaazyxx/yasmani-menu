//! Native semantic Keyboard & Mouse input + dynamic K&M button prompt rewriting for GTA VI.
//!
//! Works inside any native `victory.exe` / `kelvaroq-engine.exe` runtime (not only
//! `default_emulator.dll`). If `default_emulator.dll` or an earlier mod has already patched the
//! input/prompt sites, this mod skips silently.
//!
//! Settings (`[mod]` in `mods/yasmani_kbm.toml` or `yasmani.toml`):
//! * `enabled`: `"true"` (default) or `"false"` / `"0"` to disable the mod.
//! * `layout`: `"default"` (default), `"classic"`, or `"left-handed"`.
//! * `prompts`: `"true"` (default) or `"false"` / `"0"` to disable prompt token rewriting.
//! * `trace`: `"false"` (default) or `"true"` / `"1"` to log semantic action transitions.
//! * `bind_<action>`: override any individual binding (e.g. `bind_jump = "Space"`, `bind_weapon_wheel = "Tab"`).
//!
//! Environment variable overrides:
//! * `YASMANI_KBM=0` disables both K&M input and prompt rewriting.
//! * `YASMANI_KBM_LAYOUT=default|classic|left-handed` overrides `layout`.
//! * `YASMANI_KBM_PROMPTS=0` disables prompt rewriting.
//! * `YASMANI_KBM_TRACE=1` enables trace logging.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod kbm;
mod kbm_prompts;

use yasmani::Mod;

yasmani::register!(register);

fn is_disabled_str(s: &str) -> bool {
    let t = s.trim();
    t == "0" || t.eq_ignore_ascii_case("false") || t.eq_ignore_ascii_case("off")
}

fn is_enabled_str(s: &str) -> bool {
    let t = s.trim();
    t == "1" || t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("on")
}

fn register(m: &mut Mod) {
    m.description("Native semantic Keyboard & Mouse controls and dynamic K&M button prompts.")
        .author("Yasmani");

    let env_kbm = yasmani::host::env_var("YASMANI_KBM");
    let env_layout = yasmani::host::env_var("YASMANI_KBM_LAYOUT");
    let env_prompts = yasmani::host::env_var("YASMANI_KBM_PROMPTS");
    let env_trace = yasmani::host::env_var("YASMANI_KBM_TRACE");

    let kbm_disabled = env_kbm.as_deref().is_some_and(is_disabled_str)
        || m.setting("enabled").is_some_and(is_disabled_str);
    if kbm_disabled {
        yasmani::log!("kbm            disabled");
        return;
    }

    let layout = env_layout
        .as_deref()
        .or_else(|| m.setting("layout"))
        .map(kbm::Layout::parse)
        .unwrap_or_default();

    let mut bindings = kbm::KeyBindings::for_layout(layout);
    bindings.apply_settings(|key| m.setting(key));

    let trace = env_trace.as_deref().is_some_and(is_enabled_str)
        || m.setting("trace").is_some_and(is_enabled_str);

    let prompts_enabled = !env_prompts.as_deref().is_some_and(is_disabled_str)
        && !m.setting("prompts").is_some_and(is_disabled_str);

    let base = yasmani::hooks::game_base();
    let size = yasmani::hooks::game_size();
    if base == 0 || size == 0 {
        return;
    }

    // SAFETY: `base..base + size` is the mapped Scarlett 1.0.2.1 game image.
    if let Err(e) = unsafe { kbm::install(base, size, bindings, trace) } {
        yasmani::log!("kbm            not installed: {e}");
    }

    if prompts_enabled {
        // SAFETY: `base..base + size` is the mapped Scarlett 1.0.2.1 game image.
        if let Err(e) = unsafe { kbm_prompts::install(base, size) } {
            yasmani::log!("kbm prompts    not installed: {e}");
        }
    } else {
        yasmani::log!("kbm prompts    disabled");
    }
}
