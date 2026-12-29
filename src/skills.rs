use crate::{Error, assignment::valid_id};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
};

#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub struct Skill {
    pub description: String,
    pub source: String,
}
pub type Catalog = BTreeMap<String, Skill>;

#[derive(Deserialize)]
struct Header {
    name: String,
    description: String,
    #[serde(default)]
    metadata: serde_json::Value,
}

fn invalid(msg: impl Into<String>) -> Error {
    Error::new("invalid_config", msg)
}

fn open(root: &Path, source: &str) -> Result<fs::File, Error> {
    let bad = || invalid(format!("Invalid skill file {source}"));
    let path = root.join(source).canonicalize().map_err(|_| bad())?;
    if !path.starts_with(root)
        || !path.is_file()
        || path.file_name().is_none_or(|n| n != "SKILL.md")
    {
        return Err(bad());
    }
    fs::File::open(path).map_err(|_| bad())
}

// Only the frontmatter belongs in a catalog. Resources stay beside SKILL.md.
fn metadata(root: &Path, source: &str) -> Result<Header, Error> {
    let bad = || invalid(format!("Invalid skill frontmatter in {source}"));
    let mut lines = BufReader::new(open(root, source)?.take(16384)).lines();
    if lines.next().transpose()?.as_deref() != Some("---") {
        return Err(bad());
    }
    let mut header = String::new();
    for line in lines {
        let line = line?;
        if line == "---" {
            let h: Header = serde_saphyr::from_str(&header).map_err(|_| bad())?;
            if !valid_id(&h.name) || h.description.trim().is_empty() || h.description.len() > 1024 {
                return Err(bad());
            }
            return Ok(h);
        }
        header.push_str(&line);
        header.push('\n');
    }
    Err(bad())
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sources {
    pub paths: Vec<PathBuf>,
}

fn scan(root: &Path, paths: &[PathBuf]) -> Result<Catalog, Error> {
    let mut catalog = Catalog::new();
    for base in paths {
        let dir = root.join(base);
        if !dir.try_exists()? {
            continue;
        }
        if !dir.canonicalize()?.starts_with(root) {
            return Err(invalid(format!(
                "Skill directory outside permitted root: {}",
                base.display()
            )));
        }
        for entry in fs::read_dir(dir)? {
            let file = entry?.path().join("SKILL.md");
            if !file.is_file() {
                continue;
            }
            let source = file
                .strip_prefix(root)
                .ok()
                .and_then(|p| p.to_str())
                .ok_or_else(|| invalid("Invalid skill path"))?
                .to_owned();
            let header = metadata(root, &source)?;
            // Host onboarding must not change a worker's wildcard selection or
            // conflict with a separately defined worker skill of the same name.
            if header.name == "noxlet" && header.metadata["noxlet-role"] == "operator" {
                continue;
            }
            if let Some(old) = catalog.get(&header.name) {
                if root.join(&old.source).canonicalize()? == file.canonicalize()? {
                    continue;
                }
                return Err(invalid(format!(
                    "Conflicting skill {}: {} and {source}",
                    header.name, old.source
                )));
            }
            if catalog.len() >= 256 {
                return Err(invalid("Too many skills (maximum 256)"));
            }
            catalog.insert(
                header.name,
                Skill {
                    source,
                    description: header.description,
                },
            );
        }
    }
    Ok(catalog)
}

pub fn discover(
    root: &Path,
    home: &Path,
    project: Sources,
    user: Sources,
) -> Result<Catalog, Error> {
    let mut paths = project.paths;
    if paths.iter().any(|p| {
        p.is_absolute()
            || p.components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
    }) {
        return Err(invalid("Project skills.paths must stay inside the project"));
    }
    paths.extend([
        PathBuf::from(".agents/skills"),
        PathBuf::from(".noxlet/skills"),
    ]);
    let mut catalog = scan(root, &paths)?;
    // User sources are opt-in and relative to the operator's configuration directory.
    for dir in user.paths {
        let path = home
            .join(&dir)
            .canonicalize()
            .map_err(|_| invalid(format!("Missing user skill source {}", dir.display())))?;
        for (name, mut skill) in scan(&path, &[PathBuf::new()])? {
            skill.source = path.join(skill.source).to_string_lossy().into_owned();
            if let Some(other) = catalog.get(&name) {
                if !Path::new(&other.source).is_absolute() || other.source == skill.source {
                    continue;
                }
                return Err(invalid(format!(
                    "Conflicting skill {name}: {} and {}",
                    other.source, skill.source
                )));
            }
            catalog.insert(name, skill);
        }
    }
    Ok(catalog)
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Selection {
    Names(Vec<String>),
    Wildcard(String),
}
impl Default for Selection {
    fn default() -> Self {
        Self::Names(Vec::new())
    }
}

pub fn select(catalog: &Catalog, selection: Selection, member: &str) -> Result<Catalog, Error> {
    let selected = match selection {
        Selection::Wildcard(s) if s == "*" => catalog.clone(),
        Selection::Wildcard(_) => {
            return Err(invalid(format!("Use a skill list or '*' for {member}")));
        }
        Selection::Names(names) => {
            let mut selected = Catalog::new();
            for name in names {
                let skill=catalog.get(&name).ok_or_else(||invalid(format!("Missing skill {name} for {member}; check .agents/skills, .noxlet/skills and skills.paths")))?;
                selected.insert(name, skill.clone());
            }
            selected
        }
    };
    if serde_json::json!(selected).to_string().len() > 32768 {
        return Err(invalid(format!(
            "Skill catalog for {member} exceeds 32 KiB"
        )));
    }
    Ok(selected)
}

pub fn activate(
    project: &crate::project::Project,
    step: &mut crate::assignment::Step,
    name: &str,
) -> Result<(), Error> {
    let skill = step.agent.skills.get(name).ok_or_else(|| {
        Error::new(
            "unknown_skill",
            format!("Skill {name} is unavailable to {}", step.name),
        )
    })?;
    let source = Path::new(&skill.source);
    let root = if source.is_absolute() {
        source.parent().unwrap()
    } else {
        &project.root
    };
    let mut text = String::new();
    open(root, &skill.source)?
        .take(32769)
        .read_to_string(&mut text)?;
    if text.len() > 32768 || text.contains('\0') {
        return Err(invalid(format!("Invalid or oversized skill {name}")));
    }
    let body = text.replace("\r\n", "\n");
    let (_, instructions) = body
        .split_once("\n---\n")
        .ok_or_else(|| invalid(format!("Invalid skill {name}")))?;
    if instructions.trim().is_empty() {
        return Err(invalid(format!("Empty skill {name}")));
    }
    let location = if step.workspace.is_some() {
        project.root.join(source)
    } else {
        source.to_owned()
    };
    step.agent.instructions.push_str(&format!(
        "\n\nActive skill {name} ({}). Resolve relative resources from its directory.\n{}",
        location.display(),
        instructions.trim()
    ));
    step.agent.skills.remove(name);
    Ok(())
}
