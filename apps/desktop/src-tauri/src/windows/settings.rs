//! The settings window, created the first time it is opened.

use tauri::utils::config::Color;
use tauri::{AppHandle, Manager, Theme, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use super::widget;
use crate::error::AppError;
use crate::shortcut;

const LABEL: &str = "settings";

/// Logical size. The page is laid out for exactly this space, so the window
/// cannot be resized.
const SIZE: (f64, f64) = (860.0, 580.0);

/// The page's background (`--canvas` in `packages/ui/src/theme.css` and in
/// `src/styles/base.css`), painted before it loads so the window never flashes.
const LIGHT_CANVAS: Color = Color(255, 248, 236, 255);
const DARK_CANVAS: Color = Color(15, 24, 44, 255);

/// Opens the settings window from an event handler, such as a menu click.
/// Building a window inside one can deadlock on Windows, so the work moves to
/// the async runtime.
pub fn open_soon(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = open(&app) {
            log::error!("could not open settings: {error}");
        }
    });
}

/// Shows the settings window, creating it on first use.
pub fn open(app: &AppHandle) -> Result<(), AppError> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.unminimize()?;
        window.show()?;
        window.set_focus()?;
        return Ok(());
    }
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("settings.html".into()))
        .title("Pirate's Parrot")
        .inner_size(SIZE.0, SIZE.1)
        .resizable(false)
        .maximizable(false)
        .background_color(canvas_color(app))
        .center()
        .build()?;

    // Closing the window while it records a new shortcut must not leave the
    // app without one.
    let app = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            shortcut::resume_if_suspended(&app);
        }
    });
    Ok(())
}

/// Matches the system theme, which the always-present widget window reports.
fn canvas_color(app: &AppHandle) -> Color {
    let theme = app
        .get_webview_window(widget::LABEL)
        .map(|window| window.theme());
    match theme {
        Some(Ok(Theme::Dark)) => DARK_CANVAS,
        Some(Err(error)) => {
            log::warn!("could not read the system theme: {error}");
            LIGHT_CANVAS
        }
        _ => LIGHT_CANVAS,
    }
}
