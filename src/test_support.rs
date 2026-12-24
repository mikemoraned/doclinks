#![expect(
    clippy::unwrap_used,
    reason = "a test helper reports failure by panicking"
)]

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::{BrokenLink, Docs, Error};

/// Writes each `(path, contents)` pair under a new temporary directory, creating the directories
/// each path names, and returns that directory.
pub fn tree(files: &[(&str, &str)]) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, contents) in files {
        let file = root.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, contents).unwrap();
    }
    root
}

pub fn roots(dirs: &[&Path]) -> Vec<PathBuf> {
    dirs.iter().map(|dir| dir.to_path_buf()).collect()
}

/// Returns the broken links of every file under `roots`.
///
/// # Errors
///
/// Fails as [`Docs::under`] and [`Docs::broken_links_in`] do.
pub fn broken(roots: &[PathBuf]) -> Result<Vec<BrokenLink>, Error> {
    let docs = Docs::under(roots)?;
    let per_file = docs
        .files()
        .iter()
        .map(|file| docs.broken_links_in(file))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(per_file.concat())
}
