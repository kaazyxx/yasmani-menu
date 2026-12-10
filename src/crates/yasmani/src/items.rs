//! Inventory items: any item the game defines (consumables like coffee or body armour, ammo,
//! collectables, ...), counted, given and taken by the definition's hash.
//!
//! ```ignore
//! let me = g.player()?;
//! me.give_item(Item::BODY_ARMOR, 1)?;           // in the inventory a moment later
//! let n = me.item_count(Item::BODY_ARMOR)?;
//! for (item, count) in me.items()? { yasmani::log!("{:?} x{count}", g.item_info(item)); }
//! ```
//!
//! Giving and taking go through the inventory's own transactions, the way pickups add items, so
//! they land on a later frame: read the count back from a timer, not in the same call. Weapons are
//! items too, but give them with [`Player::give_weapon`](crate::Player::give_weapon) (which also
//! sets their ammo); [`Ped::remove_item`] takes a weapon away like any item.
//!
//! The game uses an item (eating, putting on armour) only when the player does so from the
//! inventory; no way to use one on the player's behalf is known yet.

use alloc::string::String;
use alloc::vec::Vec;

use yasmani_rt::engine;
use yasmani_rt::layout::game as g;

use crate::{Error, Game, Ped, Result};

/// An item definition, by the hash the game names it with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Item(u32);

impl Item {
    /// "Body Armor", a consumable the player puts on from the inventory.
    pub const BODY_ARMOR: Item = Item(g::ITEM_BODY_ARMOR);
    /// Cash currency (`CURRENCY_CASH`, `joaat("CURRENCY_CASH")`), stored in the player's inventory.
    pub const CURRENCY_CASH: Item = Item(0x7C40_7083);

    pub const fn from_hash(hash: u32) -> Self {
        Self(hash)
    }
    pub const fn hash(self) -> u32 {
        self.0
    }
}

/// What the game says about an item definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemInfo {
    pub item: Item,
    /// The item's kind (a hash; consumables like coffee and body armour share one).
    pub kind: u32,
    /// Whether it is a weapon.
    pub is_weapon: bool,
    /// The name the game shows, if it has one.
    pub name: Option<String>,
}

/// The most of one item given or taken in one call.
pub const MAX_COUNT: u32 = 10_000;
/// The most cash added in one [`Ped::give_cash`] call.
pub const MAX_CASH_AMOUNT: u32 = 10_000_000;

impl Game<'_> {
    /// The definition of `item`, `None` if the game has no such item.
    pub fn item_info(&self, item: Item) -> Option<ItemInfo> {
        let (kind, label) = engine::item_def(item.0)?;
        Some(ItemInfo {
            item,
            kind,
            is_weapon: kind == g::ITEM_TYPE_WEAPON,
            name: self.text(label),
        })
    }
}

impl Ped<'_> {
    fn inventory(&self) -> Result<usize> {
        let ped = self.live()?;
        // SAFETY: `live` checked the ped.
        match unsafe { engine::inventory(ped) } {
            0 => Err(Error::NoInventory),
            inv => Ok(inv),
        }
    }

    /// How many of `item` the ped carries.
    pub fn item_count(&self, item: Item) -> Result<u32> {
        let inv = self.inventory()?;
        // SAFETY: a live ped's inventory.
        Ok(unsafe { engine::item_count(inv, item.0) })
    }

    /// Every item the ped carries, with how many.
    pub fn items(&self) -> Result<Vec<(Item, u32)>> {
        let inv = self.inventory()?;
        // SAFETY: a live ped's inventory.
        unsafe { Ok(engine::item_hashes(inv).into_iter().map(|h| (Item(h), engine::item_count(inv, h))).collect()) }
    }

    /// Adds `count` of `item` to the ped's inventory (a moment later). The inventory refuses an
    /// item none of its containers takes: consumables such as body armour need the bag the player
    /// gets during the story. Not for weapons: use `give_weapon`.
    pub fn give_item(&self, item: Item, count: u32) -> Result<()> {
        if count == 0 || count > MAX_COUNT {
            return Err(Error::InvalidArgument("a count from 1 to 10000"));
        }
        let (kind, _) = engine::item_def(item.0).ok_or(Error::NotFound)?;
        if kind == g::ITEM_TYPE_WEAPON {
            return Err(Error::InvalidArgument("a weapon: use give_weapon"));
        }
        let inv = self.inventory()?;
        // SAFETY: a live ped's inventory and an item the game defines.
        if unsafe { engine::give_items(inv, item.0, count) } {
            Ok(())
        } else {
            Err(Error::Refused("the inventory has no place for the item (e.g. no bag that takes consumables yet)"))
        }
    }

    /// Takes up to `count` of `item` from the ped (a moment later). Returns how many it had.
    pub fn remove_item(&self, item: Item, count: u32) -> Result<u32> {
        if count == 0 || count > MAX_COUNT {
            return Err(Error::InvalidArgument("a count from 1 to 10000"));
        }
        let inv = self.inventory()?;
        // SAFETY: a live ped's inventory.
        let have = unsafe { engine::item_count(inv, item.0) };
        if have == 0 {
            return Ok(0);
        }
        // SAFETY: as above.
        if unsafe { engine::take_items(inv, item.0, count.min(have)) } {
            Ok(have)
        } else {
            Err(Error::Refused("the inventory refused to give the item up"))
        }
    }

    /// Gives or takes `item` so the ped ends up with `count` (a moment later).
    pub fn set_item_count(&self, item: Item, count: u32) -> Result<()> {
        let have = self.item_count(item)?;
        match count.cmp(&have) {
            core::cmp::Ordering::Greater => self.give_item(item, count - have),
            core::cmp::Ordering::Less => self.remove_item(item, have - count).map(|_| ()),
            core::cmp::Ordering::Equal => Ok(()),
        }
    }

    /// Puts `count` body armour items in the ped's inventory: the player puts one on from the
    /// inventory (Yasmani can't use an item on their behalf yet). Refused while the player has no
    /// container for consumables (early in the story).
    pub fn give_armour(&self, count: u32) -> Result<()> {
        self.give_item(Item::BODY_ARMOR, count)
    }

    /// How much cash (`CURRENCY_CASH`) the ped carries in their inventory.
    pub fn cash(&self) -> Result<u32> {
        self.item_count(Item::CURRENCY_CASH)
    }

    /// Adds `amount` cash (`CURRENCY_CASH`) to the ped's inventory (lands on a later frame and
    /// updates the HUD balance).
    pub fn give_cash(&self, amount: u32) -> Result<()> {
        if amount == 0 || amount > MAX_CASH_AMOUNT {
            return Err(Error::InvalidArgument("a cash amount from 1 to 10000000"));
        }
        engine::item_def(Item::CURRENCY_CASH.0).ok_or(Error::NotFound)?;
        let inv = self.inventory()?;
        // SAFETY: a live ped's inventory and the verified `CURRENCY_CASH` item definition.
        if unsafe { engine::give_items(inv, Item::CURRENCY_CASH.0, amount) } {
            Ok(())
        } else {
            Err(Error::Refused("the wallet couldn't accept more cash"))
        }
    }
}

/// The most cash the game lets the player carry.
pub const WALLET_LIMIT: u32 = 20_000;
/// The raised limit.
pub const WALLET_RAISED: u32 = 999_999_999;

impl Game<'_> {
    /// Raises how much cash can be carried to [`WALLET_RAISED`], or puts the game's own limit
    /// back. Lasts until the game closes. Refused if the value found isn't one of the two (a
    /// different game build).
    pub fn set_wallet_unlimited(&self, on: bool) -> Result<()> {
        let limit = engine::item_carry_limit(Item::CURRENCY_CASH.0).ok_or(Error::NotFound)?;
        // SAFETY: a readable word of the game's item data, checked to hold the limit before it
        // is written.
        unsafe {
            let now = limit.read_volatile();
            if now != WALLET_LIMIT && now != WALLET_RAISED {
                return Err(Error::Refused("the wallet limit isn't where this build keeps it"));
            }
            limit.write_volatile(if on { WALLET_RAISED } else { WALLET_LIMIT });
        }
        Ok(())
    }
}

/// The player's money as the game itself counts it (its own balance getters), in dollars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Balances {
    /// Cash in the wallet.
    pub cash: i64,
    /// The bank accounts (currency bucket 0x545AA73A).
    pub bank: i64,
    /// The stash (bucket 0xA1768710; the HUD may show it as the bank).
    pub stash: i64,
    /// Everything together.
    pub total: i64,
}

impl Game<'_> {
    /// The player's balances, read through the game's own getters (read only). [`Error::NotFound`]
    /// while there is no player.
    pub fn balances(&self) -> Result<Balances> {
        // SAFETY: inside the hook; the patcher verified the four getters for this build.
        let [cash, bank, stash, total] = unsafe { engine::money_balances() }.ok_or(Error::NotFound)?;
        Ok(Balances { cash, bank, stash, total })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_by_hash() {
        assert_eq!(Item::BODY_ARMOR.hash(), 0xA4D3_299C);
        assert_eq!(Item::CURRENCY_CASH.hash(), yasmani_rt::hash::joaat("CURRENCY_CASH"));
        assert_eq!(Item::from_hash(5), Item(5));
    }
}
