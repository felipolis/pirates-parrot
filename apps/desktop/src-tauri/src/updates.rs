//! New versions of Pirate's Parrot: looked for in the background on GitHub
//! Releases, offered in the settings window and the menus, and installed only
//! when the user asks.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::error::AppError;
use crate::events;
use crate::menu;
use crate::settings::SettingsFile;

/// The first look waits, so it never slows down starting at login.
const FIRST_CHECK_DELAY: Duration = Duration::from_secs(30);
/// Releases are rare; a few looks a day are plenty.
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

/// A newer version, as the interface shows it.
#[derive(Debug, Clone, Serialize)]
pub struct AvailableUpdate {
    pub version: String,
}

/// The newer version found by the last check, ready to install.
#[derive(Default)]
pub struct UpdateState(Mutex<Option<Update>>);

impl UpdateState {
    fn lock(&self) -> MutexGuard<'_, Option<Update>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn available(&self) -> Option<AvailableUpdate> {
        self.lock().as_ref().map(|update| AvailableUpdate {
            version: update.version.clone(),
        })
    }
}

/// Looks for a newer version now and then, while the settings allow it.
pub fn schedule(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK_DELAY).await;
        loop {
            if app.state::<SettingsFile>().get().check_for_updates
                && let Err(error) = check(&app).await
            {
                log::warn!("could not look for a newer version: {error}");
            }
            tokio::time::sleep(CHECK_INTERVAL).await;
        }
    });
}

/// Looks for a newer version and offers it when there is one.
///
/// Fails when GitHub cannot be reached or answers with something that is not
/// a valid, signed release.
pub async fn check(app: &AppHandle) -> Result<Option<AvailableUpdate>, AppError> {
    let found = app.updater()?.check().await?;
    let state = app.state::<UpdateState>();
    *state.lock() = found;
    let available = state.available();
    if let Some(update) = &available {
        log::info!("version {} is available", update.version);
        if let Err(error) = menu::offer_update(app, &update.version) {
            log::error!("could not offer the update in the tray: {error}");
        }
        events::update_available(app, update);
    }
    Ok(available)
}

/// Downloads and installs the newer version found earlier, then restarts into
/// it. On Windows the installer closes the app itself while it runs.
///
/// Fails when no newer version was found, or when it cannot be downloaded or
/// its signature does not match.
pub async fn install(app: &AppHandle) -> Result<(), AppError> {
    let update = app.state::<UpdateState>().lock().clone();
    let Some(update) = update else {
        return Err(AppError::NoUpdate);
    };
    update.download_and_install(|_, _| {}, || {}).await?;
    app.restart()
}
