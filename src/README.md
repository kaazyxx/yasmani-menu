# Yasmani trainer source

The Yasmani mod menu and its injector. See `README.txt` one folder up for how to use and build it.

- `crates/yasmani-inject`: `Yasmani.exe`, puts the trainer into the running game.
- `crates/yasmani-patch`: links the trainer into the game image (used by the injector), or into a copy of the game file.
- `crates/yasmani`, `crates/yasmani-rt`, `crates/yasmani-layout`: the mod runtime and the game's layout tables.
- `crates/yasmani/menu`: the menu's look (Haxe, built to `menu.gfx`).
- `mods/examples/trainer`: the trainer itself (menu pages, noclip, clothes, character switch, No NPCs).

License: GPL-3.0-or-later, see `LICENSE`.
