use crate::{Error, project::Project, team::Agent};
use rusqlite::types::{FromSql, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};
use std::{
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Workspace {
    pub path: PathBuf,
    device: u64,
    inode: u64,
}

impl Workspace {
    pub fn select(project: &Project, path: &Path) -> Result<Self, Error> {
        let invalid = || {
            Error::new(
                "invalid_workspace",
                "Use an existing UTF-8 working directory separate from the company root and Noxlet state",
            )
        };
        let path = project
            .root
            .join(path)
            .canonicalize()
            .map_err(|_| invalid())?;
        let meta = path.metadata().map_err(|_| invalid())?;
        if !meta.is_dir() || path.to_str().is_none() || project.root.starts_with(&path) {
            return Err(invalid());
        }
        // The queue may be redirected by a symlink below the home.
        for protected in [&project.home, &project.state] {
            let mut existing = protected.as_path();
            while !existing.try_exists()? {
                existing = existing.parent().ok_or_else(invalid)?;
            }
            let suffix = protected.strip_prefix(existing).unwrap();
            // An unresolved '..' can cross a symlink after mkdir creates the prefix.
            if suffix
                .components()
                .any(|c| c == std::path::Component::ParentDir)
            {
                return Err(invalid());
            }
            let target = existing.canonicalize()?.join(suffix);
            if path.starts_with(&target) || target.starts_with(&path) {
                return Err(invalid());
            }
        }
        Ok(Self {
            path,
            device: meta.dev(),
            inode: meta.ino(),
        })
    }

    pub fn checked(&self, project: &Project) -> Result<PathBuf, Error> {
        if Self::select(project, &self.path).is_ok_and(|w| w == *self) {
            return Ok(self.path.clone());
        }
        Err(Error::new(
            "workspace_changed",
            "The assigned working directory is missing or has changed identity",
        ))
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Step {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<Workspace>,
    #[serde(flatten)]
    pub agent: Agent,
}

impl FromSql for Step {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        serde_json::from_str(value.as_str()?)
            .map_err(|e| rusqlite::types::FromSqlError::Other(Box::new(e)))
    }
}
impl ToSql for Step {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(serde_json::json!(self).to_string().into())
    }
}
pub fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
}
