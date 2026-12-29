use crate::{Error, assignment, events::append, project::Project, store};
use clap::Subcommand;
use rusqlite::{Connection, params};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
#[derive(Subcommand)]
pub enum Config {
    /// Show saved preferences (the same as config alone) or resolved settings.
    Show {
        /// Include team files, overrides, limits and setting origins.
        #[arg(long)]
        effective: bool,
    },
    /// Validate team configuration and references without starting workers.
    Validate,
    /// Save defaults or a member override for the next supervisor start.
    Set {
        /// Override one OpenCode member's model only.
        #[arg(long)]
        member: Option<String>,
        /// Set the OpenCode fallback or member override as provider/model.
        #[arg(long, required_unless_present = "workers")]
        model: Option<String>,
        /// Set project-wide concurrency (1–8).
        #[arg(long,conflicts_with="member",value_parser=clap::value_parser!(u8).range(1..=8))]
        workers: Option<u8>,
    },
    /// Clear the default values or one member override.
    Reset {
        /// Clear this member's saved model instead of the project defaults.
        #[arg(long)]
        member: Option<String>,
    },
}

#[derive(Default, Serialize)]
pub struct Preference {
    pub model: Option<String>,
    pub workers: Option<usize>,
}
#[derive(Default, Serialize)]
pub struct Settings {
    #[serde(flatten)]
    pub defaults: Preference,
    pub members: BTreeMap<String, Preference>,
}

impl Settings {
    pub fn inspect(&self, project: &Project) -> Result<Value, Error> {
        let team = &project.team;
        let default = self.default_model(project)?;
        let mut members = serde_json::Map::new();
        for (id, a) in &team.agents {
            let mut record = json!(a);
            record["timeout_seconds"] = json!(a.timeout());
            record["id"] = json!(id);
            record["source"] = json!(team.sources.get(id).map_or("noxlet.yaml", String::as_str));
            record["adapter"] = json!(a.adapter);
            record["origins"] = json!(team.origins[id]);
            let selected = self.model_override(id)?;
            if selected.is_some() {
                if a.adapter == "claude-code" {
                    return Err(Error::new(
                        "invalid_route",
                        "Select Claude models through a profile",
                    ));
                }
                let key = format!("NOXLET_{}_MODEL", id.to_ascii_uppercase());
                record["origins"]["model"] = json!(if std::env::var_os(&key).is_some() {
                    key.as_str()
                } else {
                    "saved preference"
                });
            } else if a.model.is_none() {
                record["origins"]["model"] = json!(if std::env::var_os("NOXLET_MODEL").is_some() {
                    "NOXLET_MODEL"
                } else if self.defaults.model.is_some() {
                    "saved preference"
                } else if default.is_some() {
                    "user default"
                } else {
                    "unresolved"
                });
            }
            record["model"] = json!(selected.as_ref().or(a.model.as_ref()).or(default.as_ref()));
            members.insert(id.clone(), record);
        }
        let concurrency = crate::supervisor::limit(
            "NOXLET_MAX_WORKERS",
            self.defaults.workers.or(team.max_workers).unwrap_or(1),
        )?;
        let source = if std::env::var_os("NOXLET_MAX_WORKERS").is_some() {
            "NOXLET_MAX_WORKERS"
        } else if self.defaults.workers.is_some() {
            "saved preference"
        } else {
            &team.concurrency_source
        };
        Ok(json!({
            "team":members,"default_member":team.default_member,
            "limits":{"concurrency":concurrency,"max_runs_per_task":team.max_runs,"max_delegation_depth":team.max_depth},
            "origins":{"concurrency":source}
        }))
    }
    pub fn model_override(&self, id: &str) -> Result<Option<String>, Error> {
        match std::env::var(format!("NOXLET_{}_MODEL", id.to_ascii_uppercase())) {
            Ok(model) if valid_model(&model) => return Ok(Some(model)),
            Err(std::env::VarError::NotPresent) => (),
            _ => return Err(Error::new("invalid_route", "Expected provider/model")),
        }
        Ok(self.members.get(id).and_then(|p| p.model.clone()))
    }
    pub fn default_model(&self, project: &Project) -> Result<Option<String>, Error> {
        match std::env::var("NOXLET_MODEL") {
            Ok(value) if valid_model(&value) => Ok(Some(value)),
            Err(std::env::VarError::NotPresent) => match &self.defaults.model {
                Some(model) => Ok(Some(model.clone())),
                None => Ok(crate::connection::load(project)?.map(|c| c.model)),
            },
            _ => Err(Error::new("invalid_route", "Expected provider/model")),
        }
    }
}

pub fn effective(project: &Project) -> Result<Value, Error> {
    let prefs = if store::exists(project)? {
        settings(&store::reader(project)?)?
    } else {
        Settings::default()
    };
    prefs.inspect(project)
}

pub fn settings(db: &Connection) -> Result<Settings, Error> {
    let mut prefs = Settings::default();
    let mut stmt = db.prepare("SELECT member,model,workers FROM preferences")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let member: String = row.get(0)?;
        let value = Preference {
            model: row.get(1)?,
            workers: row.get::<_, Option<u8>>(2)?.map(usize::from),
        };
        if member.is_empty() {
            prefs.defaults = value;
        } else {
            prefs.members.insert(member, value);
        }
    }
    Ok(prefs)
}

pub fn valid_model(model: &str) -> bool {
    !model.starts_with('-')
        && !model.contains('#')
        && !model.contains(char::is_whitespace)
        && !model.contains(char::is_control)
        && model
            .split_once('/')
            .is_some_and(|(p, m)| !p.is_empty() && !m.is_empty())
}

pub fn config(project: &Project, action: Option<&Config>) -> Result<Value, Error> {
    let member = match action {
        Some(Config::Set { member, .. } | Config::Reset { member }) => member.as_deref(),
        _ => return Ok(json!(settings(&store::reader(project)?)?)),
    };
    if member.is_some_and(|r| !assignment::valid_id(r)) {
        return Err(Error::new("invalid_id", "Invalid member ID"));
    }
    let key = member.unwrap_or_default();
    store::write(project, |tx| {
        if let Some(Config::Set { model, workers, .. }) = action {
            if member.is_some_and(|id| {
                project
                    .team
                    .agents
                    .get(id)
                    .is_none_or(|a| a.adapter != "opencode")
            }) {
                return Err(Error::new(
                    "invalid_route",
                    "Select an OpenCode team member",
                ));
            }
            if model.as_deref().is_some_and(|m| !valid_model(m)) {
                return Err(Error::new("invalid_route", "Expected provider/model"));
            }
            tx.execute(
            "INSERT INTO preferences(member,model,workers) VALUES(?1,?2,?3)
             ON CONFLICT(member) DO UPDATE SET model=coalesce(excluded.model,model),workers=coalesce(excluded.workers,workers)",
            params![key,model,workers],
        )?;
        } else {
            tx.execute("DELETE FROM preferences WHERE member=?1", [key])?;
        }
        append(tx, "config.changed", json!({"member":member}))?;
        Ok(json!(settings(tx)?))
    })
}
