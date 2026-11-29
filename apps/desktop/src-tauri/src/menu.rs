//! The tray menu and the parrot's right-click menu, and what their items do.

use std::sync::{Mutex, PoisonError};

use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Manager, Wry};

use crate::error::AppError;
use crate::updates::{self, UpdateState};
use crate::windows::{self, widget};

const SHOW_PARROT: &str = "show-parrot";
const HIDE_PARROT: &str = "hide-parrot";
const SETTINGS: &str = "settings";
const INSTALL_UPDATE: &str = "install-update";
const QUIT: &str = "quit";

/// The parts of the tray menu that change while the app runs.
struct TrayMenu {
    menu: Menu<Wry>,
    /// The "Show parrot" check mark, kept in step with the parrot however it
    /// gets hidden or shown.
    show_parrot: CheckMenuItem<Wry>,
    /// The item that installs a newer version, added once one is found.
    install_update: Mutex<Option<MenuItem<Wry>>>,
}

/// Builds the tray menu. Call once: the menu is registered as app state so it
/// can change later.
pub fn tray_menu(app: &AppHandle) -> Result<Menu<Wry>, AppError> {
    let show_parrot = CheckMenuItem::with_id(
        app,
        SHOW_PARROT,
        "Show parrot",
        true,
        !widget::is_hidden(app),
        None::<&str>,
    )?;
    let menu = Menu::with_items(
        app,
        &[
            &show_parrot,
            &settings_item(app)?,
            &PredefinedMenuItem::separator(app)?,
            &quit_item(app)?,
        ],
    )?;
    app.manage(TrayMenu {
        menu: menu.clone(),
        show_parrot,
        install_update: Mutex::new(None),
    });
    Ok(menu)
}

/// Offers a newer version at the top of the tray menu, or updates the version
/// it names if one is offered already.
pub fn offer_update(app: &AppHandle, version: &str) -> Result<(), AppError> {
    let tray = app.state::<TrayMenu>();
    let mut install_update = tray
        .install_update
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    match install_update.as_ref() {
        Some(item) => item.set_text(update_label(version))?,
        None => {
            let item = update_item(app, version)?;
            tray.menu
                .prepend_items(&[&item, &PredefinedMenuItem::separator(app)?])?;
            *install_update = Some(item);
        }
    }
    Ok(())
}

/// Builds the menu shown when the parrot is right-clicked, with a newer
/// version on top when one was found.
pub fn parrot_menu(app: &AppHandle) -> Result<Menu<Wry>, AppError> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, HIDE_PARROT, "Hide parrot", true, None::<&str>)?,
            &settings_item(app)?,
            &PredefinedMenuItem::separator(app)?,
            &quit_item(app)?,
        ],
    )?;
    if let Some(update) = app.state::<UpdateState>().available() {
        menu.prepend_items(&[
            &update_item(app, &update.version)?,
            &PredefinedMenuItem::separator(app)?,
        ])?;
    }
    Ok(menu)
}

/// Handles a click on an item of any of the app's menus.
pub fn handle_event(app: &AppHandle, event: MenuEvent) {
    let result = match event.id().as_ref() {
        SHOW_PARROT => set_parrot_hidden(app, !widget::is_hidden(app)),
        HIDE_PARROT => set_parrot_hidden(app, true),
        SETTINGS => {
            windows::settings::open_soon(app);
            Ok(())
        }
        INSTALL_UPDATE => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = updates::install(&app).await {
                    log::error!("could not install the update: {error}");
                }
            });
            Ok(())
        }
        QUIT => {
            app.exit(0);
            Ok(())
        }
        _ => Ok(()),
    };
    if let Err(error) = result {
        log::error!("menu action failed: {error}");
    }
}

fn set_parrot_hidden(app: &AppHandle, hidden: bool) -> Result<(), AppError> {
    widget::set_hidden(app, hidden)?;
    app.state::<TrayMenu>().show_parrot.set_checked(!hidden)?;
    Ok(())
}

fn settings_item(app: &AppHandle) -> Result<MenuItem<Wry>, AppError> {
    Ok(MenuItem::with_id(
        app,
        SETTINGS,
        "Settings…",
        true,
        None::<&str>,
    )?)
}

fn update_item(app: &AppHandle, version: &str) -> Result<MenuItem<Wry>, AppError> {
    Ok(MenuItem::with_id(
        app,
        INSTALL_UPDATE,
        update_label(version),
        true,
        None::<&str>,
    )?)
}

fn update_label(version: &str) -> String {
    format!("Restart to update to {version}")
}

fn quit_item(app: &AppHandle) -> Result<MenuItem<Wry>, AppError> {
    Ok(MenuItem::with_id(
        app,
        QUIT,
        "Quit Pirate's Parrot",
        true,
        None::<&str>,
    )?)
}
