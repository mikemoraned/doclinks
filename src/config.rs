use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::Error;

pub const FILE_NAME: &str = "doclinks.toml";

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub ignore: Vec<Ignore>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ignore {
    pub file: PathBuf,
    pub target: String,
    pub reason: String,
}

impl Config {
    /// Reads the config at the top of `root`, or returns an empty one when `root` has none.
    ///
    /// # Errors
    ///
    /// Fails when the config cannot be read, or is not valid.
    pub fn at(root: &Path) -> Result<Self, Error> {
        let path = root.join(FILE_NAME);
        match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|source| Error::Config { path, source }),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(source) => Err(Error::Read { path, source }),
        }
    }
}
