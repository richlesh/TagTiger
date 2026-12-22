//! Native macOS menu bar (built with [`muda`]).
//!
//! The App and Help menus come from GlowingCatRustKit; this file adds
//! TagTiger's File and Edit menus and the Install Command-Line Tool item, and
//! routes the clicks. On Windows and Linux the declarative Slint `MenuBar` in
//! `app.slint` is used instead.
//!
//! The File and Edit items are enabled exactly like their Slint counterparts.
//! That matters for Cut, Copy and Paste: they are enabled only for a selected
//! poster, so while a text field is focused their Cmd-X/C/V shortcuts are not
//! taken by the menu and reach the field (see `ClipCtx` in `app.slint`). The
//! window calls [`sync`] whenever any of those states change.
//!
//! muda is pinned to the version Slint's winit backend uses, so there is one
//! muda and its global `MenuEvent` channel is ours (Slint's default menu bar
//! is turned off in `app::run`).

#![cfg(target_os = "macos")]

use std::cell::RefCell;

use glowingcat_rust_kit::menu_macos::{self, Quit, StandardItem};
use muda::{
    accelerator::{Accelerator, Code, Modifiers},
    Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu,
};
use slint::ComponentHandle;

use crate::app::{ClipCtx, MainWindow};

const ID_OPEN: &str = "file.open";
const ID_WRITE: &str = "file.write";
const ID_SEARCH: &str = "file.search";
const ID_UNDO: &str = "edit.undo";
const ID_REDO: &str = "edit.redo";
const ID_CUT: &str = "edit.cut";
const ID_COPY: &str = "edit.copy";
const ID_PASTE: &str = "edit.paste";
const ID_INSTALL_CLI: &str = "help.install_cli";

/// The items whose enabled state follows the window.
struct Items {
    open: MenuItem,
    write: MenuItem,
    search: MenuItem,
    undo: MenuItem,
    redo: MenuItem,
    cut: MenuItem,
    copy: MenuItem,
    paste: MenuItem,
    install_cli: MenuItem,
}

thread_local! {
    static ITEMS: RefCell<Option<Items>> = const { RefCell::new(None) };
}

fn item(id: &str, title: &str, accel: Option<Accelerator>) -> MenuItem {
    MenuItem::with_id(id, title, false, accel)
}

fn cmd(code: Code) -> Option<Accelerator> {
    Some(Accelerator::new(Some(Modifiers::META), code))
}

/// Build the menu bar, install it, and route its clicks to `window`. Keep the
/// returned menu alive for the life of the app.
pub fn install(window: &MainWindow) -> Menu {
    let parts = menu_macos::standard_parts("TagTiger", Quit::System, false);
    let items = Items {
        open: item(ID_OPEN, "Open…", cmd(Code::KeyO)),
        write: item(ID_WRITE, "Write Tags", cmd(Code::KeyS)),
        search: item(ID_SEARCH, "Search TMDB", cmd(Code::KeyF)),
        undo: item(ID_UNDO, "Undo", cmd(Code::KeyZ)),
        redo: item(
            ID_REDO,
            "Redo",
            Some(Accelerator::new(
                Some(Modifiers::META | Modifiers::SHIFT),
                Code::KeyZ,
            )),
        ),
        cut: item(ID_CUT, "Cut", cmd(Code::KeyX)),
        copy: item(ID_COPY, "Copy", cmd(Code::KeyC)),
        paste: item(ID_PASTE, "Paste", cmd(Code::KeyV)),
        install_cli: item(ID_INSTALL_CLI, "Install Command-Line Tool…", None),
    };

    // File and Edit go after the App menu (position 0), before Help.
    let file_menu = Submenu::new("File", true);
    file_menu
        .append_items(&[
            &items.open,
            &items.write,
            &items.search,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::close_window(None),
        ])
        .unwrap();
    parts.menu.insert(&file_menu, 1).unwrap();
    let edit_menu = Submenu::new("Edit", true);
    edit_menu
        .append_items(&[
            &items.undo,
            &items.redo,
            &PredefinedMenuItem::separator(),
            &items.cut,
            &items.copy,
            &items.paste,
        ])
        .unwrap();
    parts.menu.insert(&edit_menu, 2).unwrap();
    parts.help.append(&items.install_cli).unwrap();

    parts.menu.init_for_nsapp();
    ITEMS.with(|i| *i.borrow_mut() = Some(items));
    sync(window);
    install_event_handler(window);
    parts.menu
}

/// Enable the File and Edit items to match the window, the same way the Slint
/// menu bar does on Windows and Linux.
pub fn sync(w: &MainWindow) {
    let clip = w.global::<ClipCtx>();
    let ready = w.get_file_loaded() && !w.get_writing();
    ITEMS.with(|i| {
        let i = i.borrow();
        let Some(i) = i.as_ref() else { return };
        i.open.set_enabled(!w.get_writing());
        i.write.set_enabled(ready);
        i.search.set_enabled(ready);
        i.undo.set_enabled(w.get_can_undo());
        i.redo.set_enabled(w.get_can_redo());
        i.cut.set_enabled(clip.get_can_cut());
        i.copy.set_enabled(clip.get_can_copy());
        i.paste.set_enabled(clip.get_can_paste());
        i.install_cli.set_enabled(w.get_show_install_cli());
    });
}

/// Receive muda menu events and handle them on the Slint event loop.
fn install_event_handler(window: &MainWindow) {
    let weak = window.as_weak();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let weak = weak.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(window) = weak.upgrade() {
                dispatch(&window, &event.id);
            }
        });
    }));
}

/// Route a menu id to the window. Predefined items (Quit, Hide, …) are handled
/// by macOS itself.
fn dispatch(w: &MainWindow, id: &MenuId) {
    let id = id.as_ref();
    match menu_macos::standard_item(id) {
        Some(StandardItem::About) => w.set_show_about(true),
        Some(StandardItem::Settings) => w.invoke_open_settings(),
        Some(StandardItem::License) => w.invoke_open_license(),
        // TagTiger uses the system Quit and has no kit Edit menu.
        Some(_) => {}
        None => match id {
            ID_OPEN => w.invoke_open_file(),
            ID_WRITE => w.invoke_write_tags(),
            ID_SEARCH => w.invoke_title_search(),
            ID_UNDO => w.invoke_do_undo(),
            ID_REDO => w.invoke_do_redo(),
            ID_CUT => w.invoke_do_cut(),
            ID_COPY => w.invoke_do_copy(),
            ID_PASTE => w.invoke_do_paste(),
            ID_INSTALL_CLI => w.invoke_install_cli(),
            _ => {}
        },
    }
}
