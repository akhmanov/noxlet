use crate::{
    Error, operator,
    workflow::{Step, valid_role},
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const STARTER: &str = include_str!("../examples/team/noxlet.yaml");

pub fn session_scope(
    project: &crate::project::Project,
    work: &crate::jobs::Work,
    model: &str,
    restricted: bool,
) -> Option<String> {
    use crate::jobs::Work;
    let team = &project.team;
    let scope = match work {
        Work::Lead(round) if team.leader.session != Session::Fresh => {
            let goal = if team.leader.session == Session::PerTask {
                Some(round.planning.as_ref()?.id)
            } else {
                None
            };
            serde_json::json!(["leader", team.leader, goal])
        }
        Work::Task(c) => {
            let step = c.workflow.current();
            if step.agent.session == Session::Fresh {
                return None;
            }
            let task = (step.temporary || step.agent.session == Session::PerTask).then_some((
                c.task,
                &c.title,
                c.retry_base,
            ));
            serde_json::json!(["agent", step, task])
        }
        _ => return None,
    };
    Some(crate::decisions::revision(
        &serde_json::json!([scope, model, restricted]).to_string(),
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

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Manual,
    #[default]
    Supervised,
    Autonomous,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Role {
    #[serde(default)]
    tools: Tools,
    instructions: String,
    model: Option<String>,
    session: Option<Session>,
    #[serde(default)]
    skills: Vec<String>,
}
#[derive(Default, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tools {
    #[default]
    None,
    Project,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    role: String,
    model: Option<String>,
    instructions: Option<String>,
    session: Option<Session>,
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    leader: Option<Member>,
    roles: BTreeMap<String, Role>,
    agents: BTreeMap<String, Member>,
    workflows: BTreeMap<String, Vec<String>>,
    autonomy: Mode,
    max_workers: Option<usize>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Agent {
    pub tools: Tools,
    pub role: String,
    pub instructions: String,
    pub model: Option<String>,
    pub session: Session,
}
#[derive(Serialize)]
pub struct Team {
    pub leader: Agent,
    pub agents: BTreeMap<String, Agent>,
    pub workflows: BTreeMap<String, Vec<String>>,
    pub autonomy: Mode,
    pub max_workers: Option<usize>,
    pub roles: BTreeMap<String, Agent>,
}
fn invalid(msg: &str) -> Error {
    Error::new("invalid_config", format!("noxlet.yaml: {msg}"))
}
fn valid_text(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 16384 && !s.contains('\0')
}
pub fn member_name(s: &str) -> bool {
    valid_role(s) && !matches!(s, "lead" | "leader") && !s.starts_with("temp-")
}

impl Team {
    pub fn parse(raw: &str) -> Result<Self, Error> {
        if raw.len() > 256 * 1024 {
            return Err(invalid("configuration exceeds 256 KiB"));
        }
        let mut config: Config = serde_saphyr::from_str(raw)
            .map_err(|_| invalid("invalid YAML or unsupported field"))?;
        if config.max_workers.is_some_and(|n| !(1..=8).contains(&n)) {
            return Err(invalid("max_workers must be 1–8"));
        }
        let leader = config.leader.unwrap_or_else(|| Member {
            role: "coordinator".into(),
            model: None,
            instructions: None,
            session: None,
        });
        if leader.role == "coordinator" {
            config
                .roles
                .entry(leader.role.clone())
                .or_insert_with(|| Role {
                    instructions: "Prioritize useful work, delegate to the team and ask the operator about unresolved choices.".into(),
                    ..Role::default()
                });
        }
        let mut roles = BTreeMap::new();
        for (name, role) in &config.roles {
            if !member_name(name)
                || !valid_text(&role.instructions)
                || role
                    .model
                    .as_deref()
                    .is_some_and(|m| !operator::valid_model(m))
                || role.skills.len() > 8
                || role.skills.iter().any(|s| !valid_text(s))
            {
                return Err(invalid(&format!("invalid role {name}")));
            }
            let instructions = std::iter::once(role.instructions.as_str())
                .chain(role.skills.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join("\n\n");
            if !valid_text(&instructions) {
                return Err(invalid("role instructions and skills exceed 16 KiB"));
            }
            roles.insert(
                name.clone(),
                Agent {
                    tools: role.tools,
                    role: name.clone(),
                    instructions,
                    model: role.model.clone(),
                    session: role.session.unwrap_or_default(),
                },
            );
        }
        let resolve = |member: Member, is_leader: bool| -> Result<Agent, Error> {
            let mut agent = roles
                .get(&member.role)
                .ok_or_else(|| invalid(&format!("unknown role {}", member.role)))?
                .clone();
            if let Some(extra) = member.instructions {
                agent.instructions.push_str("\n\n");
                agent.instructions.push_str(&extra);
            }
            if let Some(model) = member.model {
                agent.model = Some(model);
            }
            if !valid_text(&agent.instructions)
                || agent
                    .model
                    .as_deref()
                    .is_some_and(|m| !operator::valid_model(m))
            {
                return Err(invalid("invalid agent settings"));
            }
            agent.session = member
                .session
                .or(config.roles[&member.role].session)
                .unwrap_or(if is_leader {
                    Session::Persistent
                } else {
                    Session::PerTask
                });
            Ok(agent)
        };
        let leader = resolve(leader, true)?;
        if leader.tools != Tools::None {
            return Err(invalid("The coordinator must use tools: none"));
        }
        let mut agents = BTreeMap::new();
        for (name, member) in config.agents {
            if !member_name(&name) {
                return Err(invalid("invalid or reserved agent ID"));
            }
            agents.insert(name, resolve(member, false)?);
        }
        for (name, steps) in &config.workflows {
            let mut seen = BTreeSet::new();
            if !member_name(name)
                || !(1..=16).contains(&steps.len())
                || steps
                    .iter()
                    .any(|s| !agents.contains_key(s) || !seen.insert(s))
            {
                return Err(invalid(&format!("invalid workflow {name}")));
            }
        }
        Ok(Self {
            leader,
            agents,
            roles,
            workflows: config.workflows,
            autonomy: config.autonomy,
            max_workers: config.max_workers,
        })
    }
    pub fn step(&self, name: &str) -> Result<Step, Error> {
        let agent = self
            .agents
            .get(name)
            .ok_or_else(|| Error::new("unknown_agent", format!("Unknown agent {name}")))?;
        Ok(agent.step(name, false))
    }
}
impl Agent {
    pub fn step(&self, name: &str, temporary: bool) -> Step {
        Step {
            name: name.into(),
            temporary,
            agent: self.clone(),
        }
    }
}
