//! The folder where speech models are installed: downloading, finding and
//! removing them.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use serde::Serialize;

use super::catalog::ModelId;
use super::download::download_verified;
use crate::error::Result;

const SPEECH: &str = "speech.gguf";
const DETECTOR: &str = "speech-detector.gguf";

/// Prefix of the temporary folders an installation creates, so leftovers from
/// an interrupted install can be told from installed models.
const TEMP_PREFIX: &str = ".partial-";

/// Paths of the files that make up an installed model.
#[derive(Debug, Clone)]
pub struct ModelFiles {
    pub speech: PathBuf,
    pub detector: PathBuf,
}

impl ModelFiles {
    /// Expected locations of the model files inside `dir`.
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            speech: dir.join(SPEECH),
            detector: dir.join(DETECTOR),
        }
    }

    fn all_exist(&self) -> bool {
        self.speech.is_file() && self.detector.is_file()
    }
}

/// How much of a model has been downloaded, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
}

/// Directory holding the installed speech models, one folder per model.
#[derive(Debug, Clone)]
pub struct ModelStore {
    root: PathBuf,
}

impl ModelStore {
    /// The store in `root`, which is created when the first model is installed.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Deletes what will never be used again: leftovers of installs that were
    /// killed midway, and models from older catalogs. Call it while no install
    /// is running.
    pub fn tidy(&self) -> Result<()> {
        let entries = match fs::read_dir(&self.root) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            entries => entries?,
        };
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            if ModelId::ALL.iter().any(|id| name == id.spec().folder) {
                continue;
            }
            let path = entry.path();
            let removal = if entry.file_type()?.is_dir() {
                fs::remove_dir_all(&path)
            } else {
                fs::remove_file(&path)
            };
            match removal {
                Ok(()) => log::info!("removed unused {}", path.display()),
                Err(error) => log::warn!("could not remove unused {}: {error}", path.display()),
            }
        }
        Ok(())
    }

    /// Files of `id` if the model is fully installed.
    pub fn installed_files(&self, id: ModelId) -> Option<ModelFiles> {
        let files = ModelFiles::in_dir(&self.model_dir(id));
        files.all_exist().then_some(files)
    }

    /// Downloads and verifies `id`.
    ///
    /// The model only becomes visible once every file is in place, so an
    /// interrupted or cancelled install never leaves a half-installed model.
    pub fn install(
        &self,
        id: ModelId,
        cancel: &AtomicBool,
        mut on_progress: impl FnMut(DownloadProgress),
    ) -> Result<ModelFiles> {
        fs::create_dir_all(&self.root)?;
        let staging = tempfile::Builder::new()
            .prefix(TEMP_PREFIX)
            .tempdir_in(&self.root)?;

        let spec = id.spec();
        let total = spec.download_size();
        let files = ModelFiles::in_dir(staging.path());
        let mut finished = 0;
        // The small file goes first: if the server cannot be reached, it shows
        // right away.
        for (file, path) in [
            (&spec.detector, &files.detector),
            (&spec.speech, &files.speech),
        ] {
            download_verified(file, &File::create_new(path)?, cancel, |downloaded| {
                on_progress(DownloadProgress {
                    downloaded: finished + downloaded,
                    total,
                });
            })?;
            finished += file.size;
        }

        self.put_in_place(staging.path(), id)?;
        Ok(ModelFiles::in_dir(&self.model_dir(id)))
    }

    /// Gives a finished download its final name. A copy already installed is
    /// set aside rather than deleted, so a failed rename can put it back.
    fn put_in_place(&self, staging: &Path, id: ModelId) -> Result<()> {
        let target = self.model_dir(id);
        let previous = target
            .exists()
            .then(|| self.root.join(format!("{TEMP_PREFIX}previous")));
        if let Some(previous) = &previous {
            fs::rename(&target, previous)?;
        }
        if let Err(error) = fs::rename(staging, &target) {
            if let Some(previous) = &previous
                && let Err(restore) = fs::rename(previous, &target)
            {
                log::error!("could not restore the previous copy of the model: {restore}");
            }
            return Err(error.into());
        }
        if let Some(previous) = previous
            && let Err(error) = fs::remove_dir_all(&previous)
        {
            log::warn!("could not remove the previous copy of the model: {error}");
        }
        Ok(())
    }

    /// Deletes every installed model, freeing the disk space they take. No
    /// model may be loaded, since Windows keeps the files of a loaded one.
    ///
    /// A model leaves its place before any of its files is deleted, so one that
    /// cannot be fully deleted is never mistaken for an installed one.
    pub fn clear(&self) -> Result<()> {
        for &id in ModelId::ALL {
            let model = self.model_dir(id);
            if !model.exists() {
                continue;
            }
            let bin = tempfile::Builder::new()
                .prefix(TEMP_PREFIX)
                .tempdir_in(&self.root)?;
            fs::rename(&model, bin.path().join(id.spec().folder))?;
            bin.close()?;
        }
        Ok(())
    }

    fn model_dir(&self, id: ModelId) -> PathBuf {
        self.root.join(id.spec().folder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: ModelId = ModelId::CohereTranscribe2Nano;

    fn write_model(dir: &Path, contents: &str) {
        fs::create_dir(dir).unwrap();
        fs::write(dir.join(SPEECH), contents).unwrap();
        fs::write(dir.join(DETECTOR), contents).unwrap();
    }

    #[test]
    fn tidy_keeps_catalog_models_and_removes_the_rest() {
        let root = tempfile::tempdir().unwrap();
        let known = root.path().join(MODEL.spec().folder);
        let old_model = root.path().join("sherpa-onnx-nemotron-3.5-asr");
        let leftover = root.path().join(format!("{TEMP_PREFIX}abc"));
        for dir in [&known, &old_model, &leftover] {
            fs::create_dir(dir).unwrap();
        }

        ModelStore::new(root.path()).tidy().unwrap();

        assert!(known.is_dir());
        assert!(!old_model.exists());
        assert!(!leftover.exists());
    }

    #[test]
    fn tidy_accepts_a_store_that_does_not_exist_yet() {
        let root = tempfile::tempdir().unwrap();

        ModelStore::new(root.path().join("models")).tidy().unwrap();
    }

    #[test]
    fn a_model_is_installed_only_with_all_its_files() {
        let root = tempfile::tempdir().unwrap();
        let store = ModelStore::new(root.path());
        assert!(store.installed_files(MODEL).is_none());

        let dir = root.path().join(MODEL.spec().folder);
        write_model(&dir, "model");
        assert!(store.installed_files(MODEL).is_some());

        fs::remove_file(dir.join(DETECTOR)).unwrap();
        assert!(store.installed_files(MODEL).is_none());
    }

    #[test]
    fn clearing_removes_every_installed_model() {
        let root = tempfile::tempdir().unwrap();
        let store = ModelStore::new(root.path());
        for id in ModelId::ALL {
            write_model(&root.path().join(id.spec().folder), "model");
        }

        store.clear().unwrap();

        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn clearing_accepts_a_store_that_does_not_exist_yet() {
        let root = tempfile::tempdir().unwrap();

        ModelStore::new(root.path().join("models")).clear().unwrap();
    }

    #[test]
    fn a_new_download_replaces_the_installed_copy() {
        let root = tempfile::tempdir().unwrap();
        let store = ModelStore::new(root.path());
        let staging = root.path().join(format!("{TEMP_PREFIX}staging"));
        write_model(&root.path().join(MODEL.spec().folder), "damaged");
        write_model(&staging, "new");

        store.put_in_place(&staging, MODEL).unwrap();

        let files = store.installed_files(MODEL).unwrap();
        assert_eq!(fs::read(files.speech).unwrap(), b"new");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
