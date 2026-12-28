use crate::{
    Error, store,
    team::{STARTER, Team},
};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const CONFIG: &str = "noxlet.yaml";
pub struct Project {
    pub team: Team,
    pub root: PathBuf,
    pub id: String,
    pub home: PathBuf,
    pub state: PathBuf,
}

impl Project {
    pub fn init() -> Result<Self, Error> {
        let root = env::current_dir()?.canonicalize()?;
        reject_obsolete(&root)?;
        match fs::File::create_new(root.join(CONFIG)) {
            Ok(mut file) => file.write_all(STARTER.as_bytes())?,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.into()),
        }
        let project = Self::load(&root, true)?;
        fs::create_dir_all(&project.state)?;
        Ok(project)
    }
    pub fn discover(load_team: bool) -> Result<Self, Error> {
        let cwd = env::current_dir()?.canonicalize()?;
        for root in cwd.ancestors() {
            reject_obsolete(root)?;
            match root.join(CONFIG).symlink_metadata() {
                Ok(_) => return Self::load(root, load_team),
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Err(Error::new(
            "project_not_found",
            "No noxlet.yaml found. Run `noxlet init` first.",
        ))
    }
    fn load(root: &Path, load_team: bool) -> Result<Self, Error> {
        let path = root.join(CONFIG);
        let meta = path.symlink_metadata()?;
        let invalid_marker = || {
            Error::new(
                "invalid_config",
                "Expected a regular noxlet.yaml up to 256 KiB",
            )
        };
        let home = env::var_os("NOXLET_HOME")
            .filter(|p| !p.is_empty())
            .map(|p| root.join(p))
            .or_else(|| env::home_dir().map(|p| p.join(".noxlet")))
            .ok_or_else(|| Error::new("missing_home", "Set NOXLET_HOME to a local directory"))?;
        let id = format!("{:x}", Sha256::digest(root.as_os_str().as_encoded_bytes()));
        let mut project = Self {
            team: Team::default(),
            root: root.into(),
            state: home.join("projects").join(&id),
            home: home.clone(),
            id,
        };
        // A broken definition must not prevent inspection or shutdown of existing state.
        if load_team || !store::exists(&project)? {
            if !meta.is_file() || meta.len() > 256 * 1024 {
                return Err(invalid_marker());
            }
            project.team = Team::parse(root, &home, &fs::read_to_string(path)?)?;
        }
        Ok(project)
    }
}

// Do not accidentally select a parent project or initialize over an old root.
fn reject_obsolete(root: &Path) -> Result<(), Error> {
    if root.join("noxlet.toml").symlink_metadata().is_ok() {
        return Err(Error::new(
            "invalid_config",
            "Unsupported noxlet.toml. Move it aside and configure noxlet.yaml.",
        ));
    }
    Ok(())
}
