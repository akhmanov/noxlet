use crate::{
    Error,
    assignment::{Step, valid_id},
    operator, skills,
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

pub const STARTER: &str = include_str!("../examples/team/noxlet.yaml");

pub fn session_scope(c: &crate::jobs::Claim, restricted: bool) -> Option<String> {
    let mode = c.assignment.agent.session;
    if mode == Session::Fresh {
        return None;
    }
    let context = if c.delivery.is_some() {
        serde_json::json!(["thread", c.thread, c.retry_base])
    } else if mode == Session::Persistent {
        serde_json::json!("persistent")
    } else {
        serde_json::json!(["task", c.task, c.title, c.retry_base])
    };
    Some(crate::decisions::revision(
        &serde_json::json!([c.assignment, context, c.route, restricted]).to_string(),
    ))
}

pub fn save_session(
    tx: &rusqlite::Transaction<'_>,
    scope: Option<&str>,
    id: Option<&str>,
    keep: bool,
) -> Result<(), Error> {
    if let Some(key) = scope {
        if keep && let Some(id) = id {
            tx.execute("INSERT INTO agent_sessions(scope,session) VALUES(?1,?2) ON CONFLICT(scope) DO UPDATE SET session=excluded.session",params![key,id])?;
        } else {
            tx.execute("DELETE FROM agent_sessions WHERE scope=?1", [key])?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Session {
    Fresh,
    #[default]
    PerTask,
    Persistent,
}

#[derive(Default, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tools {
    #[default]
    None,
    Project,
}
#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Recovery {
    Review,
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    timeout_seconds: Option<u64>,
    recovery: Option<Recovery>,
    permissions: Option<Permissions>,
    skills: Option<skills::Selection>,
    mode: Option<String>,
    profile: Option<String>,
    adapter: Option<String>,
    effort: Option<String>,
    description: Option<String>,
    tools: Option<Tools>,
    model: Option<String>,
    instructions: Option<String>,
    session: Option<Session>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Definition {
    File(String),
    Inline(Box<Member>),
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    adapter: Option<String>,
    model: Option<String>,
    effort: Option<String>,
    #[serde(skip)]
    origins: BTreeMap<String, String>,
}

impl Profile {
    fn overlay(&mut self, next: Profile, source: &str) {
        for (field, slot, value) in [
            ("adapter", &mut self.adapter, next.adapter),
            ("model", &mut self.model, next.model),
            ("effort", &mut self.effort, next.effort),
        ] {
            if value.is_some() {
                *slot = value;
                self.origins.insert(field.into(), source.into());
            }
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Overrides {
    profiles: BTreeMap<String, Profile>,
    team: BTreeMap<String, RouteOverride>,
    limits: Limits,
    skills: skills::Sources,
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RouteOverride {
    profile: Option<String>,
    adapter: Option<String>,
    model: Option<String>,
    effort: Option<String>,
}

fn overrides(path: &Path) -> Result<Overrides, Error> {
    let bad = || {
        Error::new(
            "invalid_config",
            format!("Invalid settings in {}", path.display()),
        )
    };
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Overrides::default()),
        Err(e) => return Err(e.into()),
    };
    if !meta.is_file() || meta.len() > 256 * 1024 {
        return Err(bad());
    }
    serde_saphyr::from_str(&fs::read_to_string(path)?).map_err(|_| bad())
}

fn markdown(root: &Path, path: &Path) -> Result<Member, Error> {
    let bad = || invalid(&format!("invalid member file {}", path.display()));
    let file = root.join(path).canonicalize().map_err(|_| bad())?;
    if !file.starts_with(root) || file.extension().is_none_or(|x| x != "md") {
        return Err(bad());
    }
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() > 32768 {
        return Err(bad());
    }
    let text = fs::read_to_string(file)
        .map_err(|_| bad())?
        .replace("\r\n", "\n");
    let (mut member, body) = if let Some(rest) = text.strip_prefix("---\n") {
        let (header, body) = rest.split_once("\n---\n").ok_or_else(bad)?;
        (
            serde_saphyr::from_str::<Member>(header).map_err(|_| bad())?,
            body,
        )
    } else {
        (Member::default(), text.as_str())
    };
    if member.instructions.is_some() || !valid_text(body.trim()) {
        return Err(bad());
    }
    member.instructions = Some(body.trim().to_owned());
    Ok(member)
}

fn discover(
    root: &Path,
    entries: &mut BTreeMap<String, Definition>,
) -> Result<BTreeMap<String, String>, Error> {
    let mut sources = BTreeMap::new();
    let dir = root.join(".noxlet/team");
    if dir.try_exists()? {
        if !dir.canonicalize()?.starts_with(root) {
            return Err(invalid("team directory outside project"));
        }
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().is_none_or(|e| e != "md") {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|n| n.to_str())
                .ok_or_else(|| invalid("invalid member filename"))?
                .to_owned();
            sources.insert(name.clone(), format!(".noxlet/team/{name}.md"));
            entries
                .entry(name)
                .or_insert_with(|| Definition::Inline(Box::default()));
        }
    }
    for (name, entry) in entries {
        match entry {
            Definition::File(path) => {
                if sources.get(name).is_some_and(|s| {
                    root.join(s).canonicalize().ok() != root.join(&path).canonicalize().ok()
                }) {
                    return Err(invalid(&format!("conflicting sources for {name}")));
                }
                let member = markdown(root, Path::new(path))?;
                sources.insert(name.clone(), path.clone());
                *entry = Definition::Inline(Box::new(member));
            }
            Definition::Inline(m) => {
                if let Some(path) = sources.get(name) {
                    let file = markdown(root, Path::new(path))?;
                    m.permissions = m.permissions.take().or(file.permissions);
                    m.recovery = m.recovery.or(file.recovery);
                    m.timeout_seconds = m.timeout_seconds.or(file.timeout_seconds);
                    m.skills = m.skills.take().or(file.skills);
                    m.mode = m.mode.take().or(file.mode);
                    m.instructions = m.instructions.take().or(file.instructions);
                    m.description = m.description.take().or(file.description);
                    m.profile = m.profile.take().or(file.profile);
                    m.adapter = m.adapter.take().or(file.adapter);
                    m.model = m.model.take().or(file.model);
                    m.effort = m.effort.take().or(file.effort);
                    m.session = m.session.or(file.session);
                    m.tools = m.tools.or(file.tools);
                }
            }
        }
    }
    Ok(sources)
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Limits {
    concurrency: Option<usize>,
    max_runs_per_task: Option<u32>,
    max_delegation_depth: Option<u32>,
}
#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Permissions {
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub recover: BTreeSet<String>,
    pub inspect_project: bool,
    pub delegate: BTreeSet<String>,
    pub communicate: BTreeSet<String>,
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    skills: skills::Sources,
    team: BTreeMap<String, Definition>,
    profiles: BTreeMap<String, Profile>,
    default_member: Option<String>,
    limits: Limits,
}
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Agent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery: Option<Recovery>,
    pub permissions: Permissions,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skills: skills::Catalog,
    pub description: Option<String>,
    pub profile: Option<String>,
    pub effort: Option<String>,
    pub tools: Tools,
    pub adapter: String,
    pub instructions: String,
    pub model: Option<String>,
    pub session: Session,
}
#[derive(Default, Serialize)]
pub struct Team {
    pub max_runs: u32,
    pub max_depth: u32,
    pub origins: BTreeMap<String, BTreeMap<String, String>>,
    pub concurrency_source: String,
    pub default_member: Option<String>,
    pub sources: BTreeMap<String, String>,
    pub agents: BTreeMap<String, Agent>,
    pub max_workers: Option<usize>,
}
fn invalid(msg: &str) -> Error {
    Error::new("invalid_config", format!("noxlet.yaml: {msg}"))
}
fn valid_text(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 16384 && !s.contains('\0')
}
pub fn member_name(s: &str) -> bool {
    valid_id(s) && s != "operator"
}

impl Team {
    pub fn parse(root: &Path, home: &Path, raw: &str) -> Result<Self, Error> {
        if raw.len() > 256 * 1024 {
            return Err(invalid("configuration exceeds 256 KiB"));
        }
        let mut config: Config = serde_saphyr::from_str(raw)
            .map_err(|_| invalid("invalid YAML or unsupported field"))?;
        let user = overrides(&home.join("config.yaml"))?;
        let local = overrides(&root.join("noxlet.local.yaml"))?;
        let max_runs = local
            .limits
            .max_runs_per_task
            .or(config.limits.max_runs_per_task)
            .or(user.limits.max_runs_per_task)
            .unwrap_or(20);
        let max_depth = local
            .limits
            .max_delegation_depth
            .or(config.limits.max_delegation_depth)
            .or(user.limits.max_delegation_depth)
            .unwrap_or(5);
        if !(1..=1000).contains(&max_runs) || max_depth > 32 {
            return Err(invalid(
                "limits.max_runs_per_task must be 1–1000 and max_delegation_depth 0–32",
            ));
        }
        if !user.team.is_empty() {
            return Err(invalid("Use project-local overrides for named members"));
        }
        let mut origins = BTreeMap::<String, BTreeMap<String, String>>::new();
        for (id, def) in &config.team {
            if let Definition::Inline(m) = def {
                for (field, value) in [
                    ("model", &m.model),
                    ("effort", &m.effort),
                    ("adapter", &m.adapter),
                    ("profile", &m.profile),
                    ("instructions", &m.instructions),
                ] {
                    if value.is_some() {
                        origins
                            .entry(id.clone())
                            .or_default()
                            .insert(field.into(), format!("noxlet.yaml:team.{id}"));
                    }
                }
            }
        }
        let sources = discover(root, &mut config.team)?;
        for (id, m) in local.team {
            let Some(Definition::Inline(member)) = config.team.get_mut(&id) else {
                return Err(invalid(&format!("Unknown local team member {id}")));
            };
            // A local profile selects a complete route, even for an imported
            // definition with inline settings. Local field overrides follow it.
            if m.profile.is_some() {
                member.model = None;
                member.adapter = None;
                member.effort = None;
                if let Some(fields) = origins.get_mut(&id) {
                    for field in ["model", "adapter", "effort"] {
                        fields.remove(field);
                    }
                }
            }
            for (field, slot, value) in [
                ("model", &mut member.model, m.model),
                ("effort", &mut member.effort, m.effort),
                ("adapter", &mut member.adapter, m.adapter),
                ("profile", &mut member.profile, m.profile),
            ] {
                if value.is_some() {
                    *slot = value;
                    origins
                        .entry(id.clone())
                        .or_default()
                        .insert(field.into(), format!("noxlet.local.yaml:team.{id}"));
                }
            }
        }
        let mut concurrency_source = "built-in";
        let mut profiles = BTreeMap::<String, Profile>::new();
        for (file, values, limit) in [
            ("config.yaml", user.profiles, user.limits.concurrency),
            ("noxlet.yaml", config.profiles, config.limits.concurrency),
            (
                "noxlet.local.yaml",
                local.profiles,
                local.limits.concurrency,
            ),
        ] {
            for (id, p) in values {
                profiles
                    .entry(id.clone())
                    .or_default()
                    .overlay(p, &format!("{file}:profiles.{id}"));
            }
            if limit.is_some() {
                config.limits.concurrency = limit;
                concurrency_source = file;
            }
        }
        config.profiles = profiles;
        config.skills.paths.extend(local.skills.paths);
        let catalog = skills::discover(root, home, config.skills, user.skills)?;
        if config
            .limits
            .concurrency
            .is_some_and(|n| !(1..=8).contains(&n))
        {
            return Err(invalid("limits.concurrency must be 1–8"));
        }
        for (name, p) in &config.profiles {
            if !valid_id(name)
                || !p
                    .model
                    .as_deref()
                    .is_some_and(|m| valid_route(p.adapter.as_deref().unwrap_or("opencode"), m))
                || p.adapter
                    .as_deref()
                    .is_some_and(|a| !matches!(a, "opencode" | "claude-code"))
                || p.effort.as_deref().is_some_and(|e| !valid_id(e))
            {
                return Err(invalid(&format!("invalid execution profile {name}")));
            }
        }
        let mut resolve = |member: Member, name: &str| -> Result<Agent, Error> {
            if member
                .mode
                .as_deref()
                .is_some_and(|s| !matches!(s, "all" | "primary" | "subagent"))
            {
                return Err(invalid(&format!("Unsupported native mode for {name}")));
            }
            let origin = origins.entry(name.into()).or_default();
            let source = sources.get(name).map_or("noxlet.yaml", String::as_str);
            for (field, value) in [
                ("model", &member.model),
                ("effort", &member.effort),
                ("adapter", &member.adapter),
                ("profile", &member.profile),
                ("instructions", &member.instructions),
            ] {
                if value.is_some() {
                    origin.entry(field.into()).or_insert_with(|| source.into());
                }
            }
            let mut agent = Agent {
                adapter: "opencode".into(),
                ..Agent::default()
            };
            if let Some(profile) = member.profile {
                let p = config
                    .profiles
                    .get(&profile)
                    .ok_or_else(|| invalid(&format!("unknown profile {profile}")))?;
                for (field, location) in &p.origins {
                    origin
                        .entry(field.clone())
                        .or_insert_with(|| location.clone());
                }
                agent.adapter = p.adapter.clone().unwrap_or_else(|| "opencode".into());
                agent.model = p.model.clone();
                agent.effort = p.effort.clone();
                agent.profile = Some(profile);
            }
            if member
                .adapter
                .as_deref()
                .is_some_and(|a| !matches!(a, "opencode" | "claude-code"))
            {
                return Err(invalid(&format!("unsupported adapter for {name}")));
            }
            agent.effort = member.effort.or(agent.effort);
            origin
                .entry("adapter".into())
                .or_insert_with(|| "built-in".into());
            agent.skills = skills::select(&catalog, member.skills.unwrap_or_default(), name)?;
            agent.adapter = member.adapter.unwrap_or(agent.adapter);
            agent.description = member.description;
            agent.permissions = member.permissions.unwrap_or_default();
            agent.recovery = member.recovery;
            if member
                .timeout_seconds
                .is_some_and(|s| !(1..=3600).contains(&s))
            {
                return Err(invalid(&format!("{name} timeout_seconds must be 1–3600")));
            }
            agent.timeout_seconds = member.timeout_seconds;
            agent.tools = member.tools.unwrap_or(agent.tools);
            if agent.tools == Tools::None && agent.permissions != Permissions::default() {
                return Err(invalid(&format!(
                    "{name} needs tools: project for member operations; remove outbound permissions for a text-only worker"
                )));
            }
            agent.instructions = member.instructions.unwrap_or_default();
            if let Some(model) = member.model {
                agent.model = Some(model);
            }
            if !valid_text(&agent.instructions)
                || agent.effort.as_deref().is_some_and(|e| !valid_id(e))
                || agent.description.as_deref().is_some_and(|s| !valid_text(s))
                || agent
                    .model
                    .as_deref()
                    .is_some_and(|m| !valid_route(&agent.adapter, m))
            {
                return Err(invalid(&format!("invalid member settings for {name}")));
            }
            agent.session = member.session.unwrap_or_default();
            if agent.adapter == "claude-code"
                && (agent.tools != Tools::None
                    || agent.model.is_none()
                    || agent
                        .effort
                        .as_deref()
                        .is_some_and(|e| !matches!(e, "low" | "medium" | "high")))
            {
                return Err(invalid(
                    "claude-code requires a model, tools: none and optional low/medium/high effort",
                ));
            }
            Ok(agent)
        };
        let mut agents = BTreeMap::new();
        for (name, member) in config.team {
            if !member_name(&name) {
                return Err(invalid("invalid or reserved agent ID"));
            }
            let Definition::Inline(member) = member else {
                unreachable!()
            };
            agents.insert(name.clone(), resolve(*member, &name)?);
        }
        if let Some(id) = &config.default_member
            && !agents.contains_key(id)
        {
            return Err(invalid(&format!("unknown default_member {id}")));
        }
        for (id, a) in &agents {
            if !a.permissions.recover.is_subset(&a.permissions.delegate) {
                return Err(invalid(&format!(
                    "Recovery requires delegation permission for {id}"
                )));
            }
            for other in a.permissions.delegate.union(&a.permissions.communicate) {
                if other == id || !agents.contains_key(other) {
                    return Err(invalid(&format!(
                        "Invalid delegation target {other} for {id}"
                    )));
                }
            }
        }
        Ok(Self {
            max_runs,
            max_depth,
            origins,
            concurrency_source: concurrency_source.into(),
            sources,
            default_member: config.default_member,
            agents,
            max_workers: config.limits.concurrency,
        })
    }
    pub fn default_recipient(&self) -> Option<&str> {
        self.default_member.as_deref().or_else(|| {
            if self.agents.len() == 1 {
                self.agents.keys().next().map(String::as_str)
            } else {
                None
            }
        })
    }
    pub fn recipient(&self, to: Option<&str>) -> Result<Step, Error> {
        let id = to.or_else(|| self.default_recipient()).ok_or_else(|| {
            Error::new("missing_member", "Specify --to or configure default_member")
        })?;
        self.step(id)
    }
    pub fn step(&self, name: &str) -> Result<Step, Error> {
        let agent = self
            .agents
            .get(name)
            .ok_or_else(|| Error::new("unknown_member", format!("Unknown member {name}")))?;
        Ok(Step {
            name: name.into(),
            workspace: None,
            agent: agent.clone(),
        })
    }
}
impl Agent {
    pub fn timeout(&self) -> u64 {
        self.timeout_seconds.unwrap_or(300)
    }

    pub fn selector(&self, model: String) -> String {
        match &self.effort {
            Some(e) => format!("{model}#{e}"),
            None => model,
        }
    }
}
fn valid_route(adapter: &str, model: &str) -> bool {
    if adapter == "claude-code" {
        !model.is_empty()
            && !model.starts_with('-')
            && model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    } else {
        operator::valid_model(model)
    }
}
