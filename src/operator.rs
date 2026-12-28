use crate::{Error, decisions, events::append, project::Project, store, workflow};
use clap::Subcommand;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
#[derive(Subcommand)]
pub enum Roles {
    List,
    Show { name: String },
}
#[derive(Subcommand)]
pub enum Workflows {
    List,
    Show { name: String },
}
pub fn roles(project: &Project, action: Option<&Roles>) -> Result<Value, Error> {
    let roles = &project.team.roles;
    if let Some(Roles::Show { name }) = action {
        let r = roles
            .get(name)
            .ok_or_else(|| Error::new("invalid_role", "Unknown role"))?;
        return Ok(
            json!({"name":name,"instructions":r.instructions,"model":r.model,"session":r.session,"tools":r.tools}),
        );
    }
    Ok(json!({"roles":roles.keys().map(|name|json!({"name":name})).collect::<Vec<_>>()}))
}
pub fn workflows(project: &Project, action: Option<&Workflows>) -> Result<Value, Error> {
    let flows = &project.team.workflows;
    if let Some(Workflows::Show { name }) = action {
        let steps = flows
            .get(name)
            .ok_or_else(|| Error::new("invalid_workflow", "Unknown workflow"))?;
        return Ok(json!({"name":name,"steps":steps}));
    }
    Ok(
        json!({"workflows":flows.iter().map(|(name,steps)|json!({"name":name,"steps":steps})).collect::<Vec<_>>()}),
    )
}
#[derive(Subcommand)]
pub enum Config {
    Show,
    /// Save defaults or a role override for the next supervisor start.
    Set {
        #[arg(long)]
        role: Option<String>,
        #[arg(long, required_unless_present = "workers")]
        model: Option<String>,
        #[arg(long,value_parser=clap::value_parser!(u8).range(1..=8))]
        workers: Option<u8>,
    },
    /// Clear the default values or one role override.
    Reset {
        #[arg(long)]
        role: Option<String>,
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
    pub roles: BTreeMap<String, Preference>,
}

pub fn settings(db: &Connection) -> Result<Settings, Error> {
    let mut prefs = Settings::default();
    let mut stmt = db.prepare("SELECT role,model,workers FROM preferences")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let role: String = row.get(0)?;
        let value = Preference {
            model: row.get(1)?,
            workers: row.get::<_, Option<u8>>(2)?.map(usize::from),
        };
        if role.is_empty() {
            prefs.defaults = value;
        } else {
            prefs.roles.insert(role, value);
        }
    }
    Ok(prefs)
}

pub fn valid_model(model: &str) -> bool {
    !model.starts_with('-')
        && !model.contains(char::is_whitespace)
        && !model.contains(char::is_control)
        && model
            .split_once('/')
            .is_some_and(|(p, m)| !p.is_empty() && !m.is_empty())
}

pub fn config(project: &Project, action: Option<&Config>) -> Result<Value, Error> {
    let role = match action {
        Some(Config::Set { role, .. } | Config::Reset { role }) => role.as_deref(),
        _ => return Ok(json!(settings(&store::reader(project)?)?)),
    };
    if role.is_some_and(|r| !workflow::valid_role(r)) {
        return Err(Error::new("invalid_role", "Invalid role ID"));
    }
    let key = role.unwrap_or_default();
    let mut db = store::writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(Config::Set { model, workers, .. }) = action {
        if model.as_deref().is_some_and(|m| !valid_model(m)) {
            return Err(Error::new("invalid_route", "Expected provider/model"));
        }
        tx.execute("INSERT INTO preferences(role,model,workers) VALUES(?1,?2,?3) ON CONFLICT(role) DO UPDATE SET model=coalesce(excluded.model,model),workers=coalesce(excluded.workers,workers)",params![key,model,workers])?;
    } else {
        tx.execute("DELETE FROM preferences WHERE role=?1", [key])?;
    }
    append(&tx, "config.changed", json!({"role":role}))?;
    let result = json!(settings(&tx)?);
    tx.commit()?;
    Ok(result)
}

pub fn messages(project: &Project, target: &str, text: Option<&str>) -> Result<Value, Error> {
    let mut db = if text.is_some() {
        store::writer(project)?
    } else {
        store::reader(project)?
    };
    let tx = db.transaction_with_behavior(if text.is_some() {
        TransactionBehavior::Immediate
    } else {
        TransactionBehavior::Deferred
    })?;
    let conflict = || Error::new("message_conflict", "Use lead or an active task such as t1");
    let (task, revision) = if target == "lead" {
        (None, None)
    } else {
        let (id, title, state) = tx
            .query_row(
                "SELECT id,title,state FROM tasks WHERE 't'||id=?1",
                [target],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(conflict)?;
        if text.is_some() && !matches!(state.as_str(), "queued" | "running" | "waiting") {
            return Err(conflict());
        }
        (Some(id), Some(decisions::revision(&title)))
    };
    let result = if let Some(body) = text {
        if body.trim().is_empty() || body.len() > 2048 || body.contains(char::is_control) {
            return Err(Error::new(
                "invalid_message",
                "Use one line up to 2048 bytes",
            ));
        }
        let pending:i64=tx.query_row("SELECT count(*) FROM messages WHERE task IS ?1 AND revision IS ?2 AND generation IS NULL AND round IS NULL",params![task,revision],|r|r.get(0))?;
        if pending >= 8 {
            return Err(Error::new(
                "message_limit",
                "Eight notes are already waiting for this target",
            ));
        }
        tx.execute(
            "INSERT INTO messages(task,revision,body) VALUES(?1,?2,?3)",
            params![task, revision, body],
        )?;
        let result = json!({"id":tx.last_insert_rowid(),"target":target});
        append(&tx, "message.saved", result.clone())?;
        result
    } else {
        let mut stmt=tx.prepare("SELECT id,body,generation,round,revision IS ?2 FROM messages WHERE task IS ?1 ORDER BY id")?;
        let items=stmt.query_map(params![task,revision],|r|Ok(json!({"id":r.get::<_,i64>(0)?,"text":r.get::<_,String>(1)?,"generation":r.get::<_,Option<i64>>(2)?,"round":r.get::<_,Option<i64>>(3)?,"current":r.get::<_,bool>(4)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        json!({"target":target,"messages":items})
    };
    tx.commit()?;
    Ok(result)
}

pub fn task_notes(
    tx: &Transaction<'_>,
    task: i64,
    revision: &str,
    generation: i64,
) -> Result<Vec<String>, Error> {
    tx.execute(
        "UPDATE messages SET generation=?3 WHERE task=?1 AND revision=?2 AND generation IS NULL",
        params![task, revision, generation],
    )?;
    let mut stmt=tx.prepare("SELECT body FROM (SELECT id,body FROM messages WHERE task=?1 AND revision=?2 ORDER BY id DESC LIMIT 8) ORDER BY id")?;
    Ok(stmt
        .query_map(params![task, revision], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

pub fn lead_notes(tx: &Transaction<'_>, round: i64) -> Result<Vec<String>, Error> {
    tx.execute("UPDATE messages SET round=?1 WHERE id IN (SELECT id FROM messages WHERE task IS NULL AND round IS NULL ORDER BY id LIMIT 8)",[round])?;
    let mut stmt = tx.prepare("SELECT body FROM messages WHERE round=?1 ORDER BY id")?;
    Ok(stmt
        .query_map([round], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
