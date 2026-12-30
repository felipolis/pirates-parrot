//! Lifecycle of the speech model: which one suits this computer, and whether
//! it is missing, downloading, loading or ready to transcribe.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use parrot_core::{DownloadProgress, Error, ModelId, ModelStore, Processor, Transcriber};
use serde::Serialize;
use tauri::async_runtime::spawn_blocking;
use tauri::{AppHandle, Manager};

use crate::error::AppError;
use crate::events;
use crate::windows;

/// State of the speech model as shown to the user.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum EngineStatus {
    NotInstalled {
        model: ModelInfo,
    },
    Installing {
        progress: DownloadProgress,
    },
    Loading,
    Ready {
        model: ModelInfo,
    },
    /// The download stopped; `message` says why.
    InstallFailed {
        message: String,
    },
    /// The model is installed but could not be loaded. Why is in the log: it
    /// is too technical to help the user.
    LoadFailed,
}

/// The model picked for this computer.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    name: &'static str,
    download_bytes: u64,
    /// Name of the graphics card or processor the model runs on.
    processor: String,
}

/// Owns the loaded [`Transcriber`] and the background job that installs or
/// loads it.
#[derive(Debug)]
pub struct Engine {
    store: ModelStore,
    inner: Mutex<Inner>,
}

#[derive(Debug)]
struct Inner {
    status: EngineStatus,
    transcriber: Option<Arc<Transcriber>>,
    /// Cancels the job under way. Only one runs at a time.
    job: Option<Arc<AtomicBool>>,
}

impl Engine {
    pub fn new(store: ModelStore) -> Self {
        Self {
            store,
            inner: Mutex::new(Inner {
                status: EngineStatus::Loading,
                transcriber: None,
                job: None,
            }),
        }
    }

    pub fn status(&self) -> EngineStatus {
        self.lock().status.clone()
    }

    /// The loaded model, if it is ready.
    pub fn transcriber(&self) -> Option<Arc<Transcriber>> {
        self.lock().transcriber.clone()
    }

    /// Loads the model in the background. If it still has to be downloaded,
    /// opens the settings window, where the user can start that.
    pub fn load(&self, app: &AppHandle) -> Result<(), AppError> {
        self.start_job(app, |engine, app, _| {
            engine.load_now(app);
            if matches!(engine.status(), EngineStatus::NotInstalled { .. }) {
                windows::settings::open_soon(app);
            }
        })
    }

    /// Downloads and installs the model in the background, then loads it.
    pub fn install(&self, app: &AppHandle) -> Result<(), AppError> {
        self.start_job(app, |engine, app, cancel| {
            match engine.install_now(app, cancel) {
                Ok(()) => engine.load_now(app),
                Err(error) => {
                    log::error!("could not install the speech model: {error}");
                    let message = error.to_string();
                    engine.set_status(app, EngineStatus::InstallFailed { message });
                }
            }
        })
    }

    /// Unloads the model and deletes it from the disk. Fails while a dictation
    /// is using it. Blocks until the files are gone.
    pub fn remove(&self, app: &AppHandle) -> Result<(), AppError> {
        self.claim_job()?;
        let removed = self.remove_now(app);
        self.release_job();
        removed
    }

    /// Stops the download under way.
    pub fn cancel_install(&self) {
        if let Some(cancel) = &self.lock().job {
            cancel.store(true, Ordering::Relaxed);
        }
    }

    fn start_job(
        &self,
        app: &AppHandle,
        job: impl FnOnce(&Self, &AppHandle, &AtomicBool) + Send + 'static,
    ) -> Result<(), AppError> {
        let cancel = self.claim_job()?;
        let app = app.clone();
        spawn_blocking(move || {
            let engine = app.state::<Self>();
            job(&engine, &app, &cancel);
            engine.release_job();
        });
        Ok(())
    }

    /// Reserves the right to work on the model, so that only one job does.
    /// Returns the flag that cancels the job.
    fn claim_job(&self) -> Result<Arc<AtomicBool>, AppError> {
        let mut inner = self.lock();
        if inner.job.is_some() {
            return Err(AppError::ModelBusy);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        inner.job = Some(Arc::clone(&cancel));
        Ok(cancel)
    }

    fn release_job(&self) {
        self.lock().job = None;
    }

    fn remove_now(&self, app: &AppHandle) -> Result<(), AppError> {
        let (id, processor) = pick_model()?;
        self.unload()?;
        let removed = self.store.clear();
        match &removed {
            Ok(()) => log::info!("speech model removed"),
            Err(error) => log::error!("could not remove the speech model: {error}"),
        }
        // A model that could not be moved away is whole, and works as before.
        if self.store.installed_files(id).is_some() {
            self.load_now(app);
        } else {
            let model = describe(id, &processor);
            self.set_status(app, EngineStatus::NotInstalled { model });
        }
        Ok(removed?)
    }

    /// Lets go of the loaded model, unless a dictation is using it.
    fn unload(&self) -> Result<(), AppError> {
        let mut inner = self.lock();
        let Some(transcriber) = inner.transcriber.take() else {
            return Ok(());
        };
        // Every other reference belongs to a dictation, and new ones are only
        // handed out under this lock.
        match Arc::try_unwrap(transcriber) {
            Ok(unused) => {
                drop(inner);
                drop(unused);
                Ok(())
            }
            Err(in_use) => {
                inner.transcriber = Some(in_use);
                Err(AppError::ModelInUse)
            }
        }
    }

    fn load_now(&self, app: &AppHandle) {
        self.set_status(app, EngineStatus::Loading);
        if let Err(error) = self.try_load(app) {
            log::error!("could not load the speech model: {error}");
            self.set_status(app, EngineStatus::LoadFailed);
        }
    }

    fn try_load(&self, app: &AppHandle) -> parrot_core::Result<()> {
        let (id, processor) = pick_model()?;
        let model = describe(id, &processor);
        let Some(files) = self.store.installed_files(id) else {
            self.set_status(app, EngineStatus::NotInstalled { model });
            return Ok(());
        };
        let transcriber = Transcriber::load(&files, &processor)?;
        log::info!("{} loaded into {}", model.name, model.processor);
        self.lock().transcriber = Some(Arc::new(transcriber));
        self.set_status(app, EngineStatus::Ready { model });
        Ok(())
    }

    fn install_now(&self, app: &AppHandle, cancel: &AtomicBool) -> parrot_core::Result<()> {
        let (id, _) = pick_model()?;
        let progress = DownloadProgress {
            downloaded: 0,
            total: id.spec().download_size(),
        };
        self.set_status(app, EngineStatus::Installing { progress });

        let installed = self.store.install(id, cancel, |progress| {
            self.set_status(app, EngineStatus::Installing { progress });
        });
        match installed {
            Ok(_) => log::info!("{} installed", id.spec().name),
            // Loading finds the model missing, which is what the user should
            // see again.
            Err(Error::Cancelled) => log::info!("download of {} cancelled", id.spec().name),
            Err(error) => return Err(error),
        }
        Ok(())
    }

    fn set_status(&self, app: &AppHandle, status: EngineStatus) {
        let mut inner = self.lock();
        if inner.status != status {
            inner.status = status;
            events::engine_status(app, &inner.status);
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // `Inner` is updated with plain assignments, so it stays consistent
        // even if a holder of the lock panicked.
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Looks at what this computer has to offer and picks the model for it.
fn pick_model() -> parrot_core::Result<(ModelId, Processor)> {
    let processor = Processor::best()?;
    Ok((ModelId::best_for(&processor), processor))
}

fn describe(id: ModelId, processor: &Processor) -> ModelInfo {
    let spec = id.spec();
    ModelInfo {
        name: spec.name,
        download_bytes: spec.download_size(),
        processor: processor.description().to_owned(),
    }
}
