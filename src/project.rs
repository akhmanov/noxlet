use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{env, fs};

use sha2::{Digest, Sha256};

use crate::Error;

const CONFIG: &str = "noxlet.toml";

pub struct Project {
    pub config: toml::Table,
    pub root: PathBuf,
    pub id: String,
    pub state: PathBuf,
}

impl Project {
    pub fn init() -> Result<Self, Error> {
        let root = env::current_dir()?.canonicalize()?;
        // Empty TOML is valid. Exclusive creation also preserves concurrent edits.
        match fs::File::create_new(root.join(CONFIG)) {
            Ok(_) => (),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => (),
            Err(err) => return Err(err.into()),
        }
        let project = Self::load(&root)?;
        fs::create_dir_all(root.join(".noxlet"))?;
        fs::create_dir_all(project.state.join("logs"))?;
        Ok(project)
    }

    pub fn discover() -> Result<Self, Error> {
        let cwd = env::current_dir()?.canonicalize()?;
        for root in cwd.ancestors() {
            match root.join(CONFIG).symlink_metadata() {
                Ok(_) => return Self::load(root),
                Err(err) if err.kind() == ErrorKind::NotFound => continue,
                Err(err) => return Err(err.into()),
            }
        }
        Err(Error::new(
            "project_not_found",
            "No project found. Run `noxlet init` first.",
        ))
    }

    fn load(root: &Path) -> Result<Self, Error> {
        let config = root.join(CONFIG);
        if !config.is_file() {
            return Err(Error::new(
                "invalid_config",
                "Expected a regular noxlet.toml file",
            ));
        }
        let config = fs::read_to_string(config)?
            .parse::<toml::Table>()
            .map_err(|_| Error::new("invalid_config", "Invalid TOML in noxlet.toml"))?;
        let home = env::var_os("NOXLET_HOME")
            .filter(|p| !p.is_empty())
            .map(|path| root.join(path))
            .or_else(|| env::home_dir().map(|dir| dir.join(".noxlet")))
            .ok_or_else(|| Error::new("missing_home", "Set NOXLET_HOME to a local directory"))?;
        let id = format!("{:x}", Sha256::digest(root.as_os_str().as_encoded_bytes()));
        let state = home.join("projects").join(&id);
        Ok(Self {
            config,
            root: root.to_owned(),
            id,
            state,
        })
    }
}
