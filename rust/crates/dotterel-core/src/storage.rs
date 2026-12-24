//! Where the services read and write: [`Disk`] for real use, [`Memory`] for
//! tests. Writes are atomic: a failed or interrupted run leaves the old file
//! or none, never half of one.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::{Error, Result};

pub trait Source {
    fn read(&self, path: &Path) -> Result<Vec<u8>>;
}

pub trait Sink {
    fn exists(&self, path: &Path) -> bool;
    /// Whether `a` and `b` name the same file (either may not exist yet).
    fn same_file(&self, a: &Path, b: &Path) -> bool;
    /// Writes `bytes` to `path`; refuses an existing file unless `overwrite`.
    fn write(&self, path: &Path, bytes: &[u8], overwrite: bool) -> Result<()>;
}

/// The filesystem.
pub struct Disk;

impl Source for Disk {
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        fs::read(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })
    }
}

/// The canonical form of a path that may not exist yet: its parent's,
/// joined with its name.
fn canonical(path: &Path) -> Option<PathBuf> {
    if let Ok(p) = fs::canonicalize(path) {
        return Some(p);
    }
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    Some(fs::canonicalize(parent).ok()?.join(path.file_name()?))
}

impl Sink for Disk {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn same_file(&self, a: &Path, b: &Path) -> bool {
        match (canonical(a), canonical(b)) {
            (Some(a), Some(b)) => a == b,
            _ => a == b,
        }
    }

    fn write(&self, path: &Path, bytes: &[u8], overwrite: bool) -> Result<()> {
        let error = |source| Error::Write {
            path: path.to_path_buf(),
            source,
        };
        let dir = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        let name = path.file_name().ok_or_else(|| {
            error(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "not a file name",
            ))
        })?;
        let temp = dir.join(format!(
            ".{}.{}.partial",
            name.to_string_lossy(),
            std::process::id()
        ));
        let result = (|| {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            if overwrite {
                fs::rename(&temp, path)
            } else {
                // A hard link fails if the destination exists: no-clobber
                // without a window between checking and writing.
                fs::hard_link(&temp, path)?;
                fs::remove_file(&temp)
            }
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        match result {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(Error::Exists(path.to_path_buf()))
            }
            other => other.map_err(error),
        }
    }
}

/// An in-memory filesystem, for tests.
#[derive(Default)]
pub struct Memory {
    files: Mutex<HashMap<PathBuf, Vec<u8>>>,
}

impl Memory {
    pub fn new() -> Self {
        Memory::default()
    }

    pub fn insert(&self, path: impl Into<PathBuf>, bytes: Vec<u8>) {
        self.files.lock().unwrap().insert(path.into(), bytes);
    }

    pub fn get(&self, path: impl AsRef<Path>) -> Option<Vec<u8>> {
        self.files.lock().unwrap().get(path.as_ref()).cloned()
    }
}

impl Source for Memory {
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        self.get(path).ok_or_else(|| Error::Read {
            path: path.to_path_buf(),
            source: std::io::ErrorKind::NotFound.into(),
        })
    }
}

impl Sink for Memory {
    fn exists(&self, path: &Path) -> bool {
        self.files.lock().unwrap().contains_key(path)
    }

    fn same_file(&self, a: &Path, b: &Path) -> bool {
        a == b
    }

    fn write(&self, path: &Path, bytes: &[u8], overwrite: bool) -> Result<()> {
        let mut files = self.files.lock().unwrap();
        if !overwrite && files.contains_key(path) {
            return Err(Error::Exists(path.to_path_buf()));
        }
        files.insert(path.to_path_buf(), bytes.to_vec());
        Ok(())
    }
}
