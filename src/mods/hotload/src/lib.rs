//! `yasmani_hotload.dll`, the hot-reload host: while the game runs, it loads every mod DLL in the
//! `hotreload` folder next to the game, and replaces a mod with its new build as soon as the DLL
//! (or its settings) change. See `yasmani::hot` and `docs/hot-reload.md`.
//!
//! `yasmani.exe` links it on its own when the `hotreload` folder exists; with a launcher that
//! doesn't, put this DLL in `mods`.

#![no_std]

yasmani::register!(|m: &mut yasmani::Mod| yasmani::hot::host(m));
