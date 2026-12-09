//! Catalogue pages (filled in the next batches).

use yasmani::menu::{Event, Menu, Page};
use yasmani::{Game, Result};

pub fn build(_g: &Game<'_>, _id: u32) -> Option<Page> {
    None
}

pub fn event(_g: &Game<'_>, _menu: &mut Menu, _ev: &Event) -> Result<Option<Option<u32>>> {
    Ok(None)
}

pub fn tick(_g: &Game<'_>, _frame: bool) {}
