//! The menu bar menu: what it lists, and what a click does.

use crate::flows::{self, Session};
use crate::ports::Host;
use crate::store::ProfileStore;

#[derive(Debug, Clone, PartialEq)]
pub enum MenuEntry {
    Save,
    /// "Update Profile": opens a submenu of `UpdateProfile`s.
    Update,
    /// A profile in the "Update Profile" submenu: saves over it.
    UpdateProfile(String),
    Separator,
    Profile(String),
    NoProfiles,
    Dashboard,
    Quit,
}

impl MenuEntry {
    pub fn title(&self) -> String {
        match self {
            MenuEntry::Save => "Save Window Positions…".into(),
            MenuEntry::Update => "Update Profile".into(),
            MenuEntry::Separator => String::new(),
            MenuEntry::Profile(name) | MenuEntry::UpdateProfile(name) => name.clone(),
            MenuEntry::NoProfiles => "No Saved Profiles".into(),
            MenuEntry::Dashboard => "Open Dashboard…".into(),
            MenuEntry::Quit => "Quit Layoutsmart".into(),
        }
    }

    pub fn is_separator(&self) -> bool {
        *self == MenuEntry::Separator
    }

    pub fn is_enabled(&self) -> bool {
        !matches!(self, MenuEntry::Separator | MenuEntry::NoProfiles)
    }
}

/// Every entry in the order shown, submenu entries right after the item that opens them.
/// A click is reported by position in this list.
pub fn entries(profiles: &[String]) -> Vec<MenuEntry> {
    let mut entries = vec![MenuEntry::Save];
    if profiles.is_empty() {
        entries.extend([MenuEntry::Separator, MenuEntry::NoProfiles]);
    } else {
        entries.push(MenuEntry::Update);
        entries.extend(profiles.iter().cloned().map(MenuEntry::UpdateProfile));
        entries.push(MenuEntry::Separator);
    }
    entries.extend(profiles.iter().cloned().map(MenuEntry::Profile));
    entries.extend([
        MenuEntry::Separator,
        MenuEntry::Dashboard,
        MenuEntry::Separator,
        MenuEntry::Quit,
    ]);
    entries
}

/// One item of the menu as AppKit shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Its position in `entries`: what a click on it reports.
    pub index: usize,
    pub entry: MenuEntry,
    /// The items of the submenu it opens, if it opens one.
    pub submenu: Option<Vec<Item>>,
}

/// `entries` nested as AppKit shows them: each `UpdateProfile` goes in the submenu of the
/// item before it ("Update Profile").
pub fn items(entries: &[MenuEntry]) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let item = Item {
            index,
            entry: entry.clone(),
            submenu: None,
        };
        match (entry, items.last_mut()) {
            (MenuEntry::UpdateProfile(_), Some(parent)) => {
                parent.submenu.get_or_insert_with(Vec::new).push(item);
            }
            _ => items.push(item),
        }
    }
    items
}

/// The menu as it was last shown. Items are identified by their position.
pub struct Menu {
    entries: Vec<MenuEntry>,
}

impl Menu {
    pub fn load(store: &ProfileStore) -> Menu {
        Menu {
            entries: entries(&store.names()),
        }
    }

    pub fn entries(&self) -> &[MenuEntry] {
        &self.entries
    }

    pub fn items(&self) -> Vec<Item> {
        items(&self.entries)
    }

    pub fn click(&self, index: usize, session: &Session, host: &dyn Host) {
        match self.entries.get(index) {
            Some(MenuEntry::Save) => {
                flows::save_flow(session);
            }
            Some(MenuEntry::UpdateProfile(name)) => {
                flows::update_flow(session, name);
            }
            Some(MenuEntry::Profile(name)) => {
                flows::restore_flow(session, name);
            }
            Some(MenuEntry::Dashboard) => host.open_dashboard(),
            Some(MenuEntry::Quit) => host.quit(),
            Some(MenuEntry::Update | MenuEntry::Separator | MenuEntry::NoProfiles) | None => {}
        }
    }
}

#[cfg(test)]
mod tests;
