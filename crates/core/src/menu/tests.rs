use super::MenuEntry::*;
use super::*;
use crate::flows::Session;
use crate::flows::UPDATE_MESSAGE;
use crate::service::{self, Backend};
use crate::store::ProfileStore;
use crate::testing::Reply::{Text, Yes};
use crate::testing::*;

fn session<'a>(sys: &'a FakeSystem, store: &'a ProfileStore, ui: &'a ScriptedUi) -> Session<'a> {
    Session {
        backend: Backend {
            sys,
            store,
            clock: &CLOCK,
        },
        ui,
    }
}

fn given_profile(store: &ProfileStore, name: &str) {
    let sys = desk();
    let backend = Backend {
        sys: &sys,
        store,
        clock: &CLOCK,
    };
    service::save(&backend, name).unwrap();
}

#[test]
fn lists_save_update_then_profiles_then_dashboard_then_quit() {
    let names = ["home".to_string(), "office".to_string()];
    assert_eq!(
        entries(&names),
        [
            Save,
            Update,
            UpdateProfile("home".into()),
            UpdateProfile("office".into()),
            Separator,
            Profile("home".into()),
            Profile("office".into()),
            Separator,
            Dashboard,
            Separator,
            Quit,
        ]
    );
}

#[test]
fn the_profiles_to_update_are_a_submenu_of_update() {
    let names = ["home".to_string(), "office".to_string()];
    let item = |index, entry| Item {
        index,
        entry,
        submenu: None,
    };
    assert_eq!(
        items(&entries(&names)),
        [
            item(0, Save),
            Item {
                index: 1,
                entry: Update,
                submenu: Some(vec![
                    item(2, UpdateProfile("home".into())),
                    item(3, UpdateProfile("office".into())),
                ]),
            },
            item(4, Separator),
            item(5, Profile("home".into())),
            item(6, Profile("office".into())),
            item(7, Separator),
            item(8, Dashboard),
            item(9, Separator),
            item(10, Quit),
        ]
    );
}

#[test]
fn without_profiles_there_is_no_submenu() {
    let shown = items(&entries(&[]));
    let indexes: Vec<usize> = shown.iter().map(|item| item.index).collect();
    assert_eq!(indexes, [0, 1, 2, 3, 4, 5, 6]);
    assert!(shown.iter().all(|item| item.submenu.is_none()));
}

#[test]
fn says_so_when_there_are_no_profiles() {
    assert_eq!(
        entries(&[]),
        [
            Save, Separator, NoProfiles, Separator, Dashboard, Separator, Quit
        ]
    );
}

#[test]
fn titles() {
    assert_eq!(Save.title(), "Save Window Positions…");
    assert_eq!(Update.title(), "Update Profile");
    assert_eq!(UpdateProfile("office".into()).title(), "office");
    assert_eq!(Profile("no monitors".into()).title(), "no monitors");
    assert_eq!(NoProfiles.title(), "No Saved Profiles");
    assert_eq!(Dashboard.title(), "Open Dashboard…");
    assert_eq!(Quit.title(), "Quit Layoutsmart");
    assert_eq!(Separator.title(), "");
}

#[test]
fn only_real_actions_can_be_clicked() {
    assert!(Save.is_enabled());
    assert!(Profile("x".into()).is_enabled());
    assert!(Update.is_enabled());
    assert!(UpdateProfile("x".into()).is_enabled());
    assert!(Dashboard.is_enabled());
    assert!(Quit.is_enabled());
    assert!(!NoProfiles.is_enabled());
    assert!(!Separator.is_enabled());
    assert!(Separator.is_separator());
    assert!(!Save.is_separator());
    assert!(!NoProfiles.is_separator());
    assert!(!Update.is_separator());
}

#[test]
fn loads_profiles_from_the_store_in_order() {
    let (_dir, store) = temp_store();
    given_profile(&store, "office");
    given_profile(&store, "Home");
    let menu = Menu::load(&store);
    assert_eq!(
        menu.entries()[5..7],
        [Profile("Home".into()), Profile("office".into())]
    );
    assert_eq!(menu.entries().len(), 11);
    assert_eq!(menu.items(), items(menu.entries()));
}

#[test]
fn clicking_save_runs_the_save_conversation() {
    let (_dir, store) = temp_store();
    let (sys, ui, host) = (
        desk(),
        ScriptedUi::new(vec![Text("home")]),
        FakeHost::default(),
    );
    Menu::load(&store).click(0, &session(&sys, &store, &ui), &host);
    assert_eq!(store.names(), ["home"]);
    assert!(host.log.borrow().is_empty());
}

#[test]
fn clicking_a_profile_restores_it() {
    let (_dir, store) = temp_store();
    given_profile(&store, "home");
    let mut sys = desk();
    sys.windows[0] = window("Safari", "Apple", 900.0);
    let (ui, host) = (ScriptedUi::silent(), FakeHost::default());
    let menu = Menu::load(&store);
    assert_eq!(menu.entries()[4], Profile("home".into()));
    menu.click(4, &session(&sys, &store, &ui), &host);
    assert_eq!(sys.moves(), [(0, frame(100.0))]);
    assert!(ui.log().is_empty());
}

#[test]
fn clicking_a_profile_under_update_saves_over_it_after_asking() {
    let (_dir, store) = temp_store();
    given_profile(&store, "home");
    let laptop = FakeSystem::new(vec![display("Built-in", 10, 0.0)], vec![]);
    let (ui, host) = (ScriptedUi::new(vec![Yes]), FakeHost::default());
    let menu = Menu::load(&store);
    assert_eq!(menu.entries()[2], UpdateProfile("home".into()));
    menu.click(2, &session(&laptop, &store, &ui), &host);
    assert_eq!(
        ui.log(),
        [format!(
            "confirm[Update “home”?|{UPDATE_MESSAGE}|Update|true]"
        )]
    );
    assert_eq!(store.load("home").unwrap().displays.len(), 1);
    assert!(laptop.moves().is_empty());
    assert!(host.log.borrow().is_empty());
}

#[test]
fn clicking_update_itself_does_nothing() {
    let (_dir, store) = temp_store();
    given_profile(&store, "home");
    let (sys, ui, host) = (desk(), ScriptedUi::silent(), FakeHost::default());
    let menu = Menu::load(&store);
    assert_eq!(menu.entries()[1], Update);
    menu.click(1, &session(&sys, &store, &ui), &host);
    assert!(ui.log().is_empty());
    assert!(host.log.borrow().is_empty());
    assert!(sys.moves().is_empty());
}

#[test]
fn dashboard_and_quit_are_passed_to_the_app() {
    let (_dir, store) = temp_store();
    let (sys, ui, host) = (desk(), ScriptedUi::silent(), FakeHost::default());
    let menu = Menu::load(&store);
    assert_eq!(menu.entries()[4], Dashboard);
    menu.click(4, &session(&sys, &store, &ui), &host);
    menu.click(6, &session(&sys, &store, &ui), &host);
    assert_eq!(*host.log.borrow(), ["dashboard", "quit"]);
}

#[test]
fn clicks_on_nothing_do_nothing() {
    let (_dir, store) = temp_store();
    let (sys, ui, host) = (desk(), ScriptedUi::silent(), FakeHost::default());
    let menu = Menu::load(&store);
    for index in [1, 2, 3, 99] {
        menu.click(index, &session(&sys, &store, &ui), &host);
    }
    assert!(ui.log().is_empty());
    assert!(host.log.borrow().is_empty());
    assert!(sys.moves().is_empty());
}

#[test]
fn entry_is_cloneable_and_printable() {
    assert_eq!(Save.clone(), Save);
    assert_eq!(format!("{:?}", Profile("x".into())), "Profile(\"x\")");
}

#[test]
fn item_is_cloneable_and_printable() {
    let item = Item {
        index: 3,
        entry: Quit,
        submenu: None,
    };
    assert_eq!(item.clone(), item);
    assert_eq!(
        format!("{item:?}"),
        "Item { index: 3, entry: Quit, submenu: None }"
    );
}
