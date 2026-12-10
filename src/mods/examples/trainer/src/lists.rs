//! Catalogue pages: dispatches to the modules that own them (appearance, mod shop, animations...).

use yasmani::menu::{Event, Menu, Page};
use yasmani::{Game, Result};

pub fn build(g: &Game<'_>, id: u32) -> Option<Page> {
    crate::looks::build(g, id).or_else(|| crate::lsc::build(g, id)).or_else(|| crate::act::build(g, id)).or_else(|| crate::theme::build(g, id)).or_else(|| crate::misc::build(g, id))
}

pub fn event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Option<Option<u32>>> {
    if let Some(r) = crate::looks::event(g, menu, ev)? {
        return Ok(Some(r));
    }
    if let Some(r) = crate::lsc::event(g, menu, ev)? {
        return Ok(Some(r));
    }
    if let Some(r) = crate::act::event(g, menu, ev)? {
        return Ok(Some(r));
    }
    if let Some(r) = crate::theme::event(g, menu, ev)? {
        return Ok(Some(r));
    }
    if let Some(r) = crate::misc::event(g, menu, ev)? {
        return Ok(Some(r));
    }
    Ok(None)
}

pub fn tick(g: &Game<'_>, frame: bool) {
    crate::looks::tick(g, frame);
    crate::lsc::tick(g, frame);
    crate::act::tick(g, frame);
    crate::hud::tick(g, frame);
    crate::misc::tick(g, frame);
}
