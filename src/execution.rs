use crate::{Error, events::append, jobs::Work, project::Project, team::Tools, worker};
use rusqlite::{Transaction, params};
use serde_json::json;
use std::{env, path::PathBuf};
pub fn profile() -> Result<String, Error> {
    match env::var("NOXLET_PROFILE") {
        Ok(name) if matches!(name.as_str(), "trusted" | "no-tools") => Ok(name),
        Err(env::VarError::NotPresent) => Ok("no-tools".into()),
        _ => Err(Error::new("execution_denied", "Use no-tools or trusted")),
    }
}
pub fn block(tx: &Transaction<'_>, delay: Option<i64>, role: &str) -> Result<(), Error> {
    // SQLite returns whole seconds. Round up so we never retry early.
    tx.execute(
        "INSERT INTO cooldowns(route,retry_at) SELECT model,unixepoch()+?1+1 FROM role_limits WHERE role=?2
         ON CONFLICT(route) DO UPDATE SET retry_at=max(retry_at,excluded.retry_at)",
        params![delay,role],
    )?;
    tx.execute(
        "UPDATE supervisor SET blocked_route=(SELECT model FROM role_limits WHERE role=?1)",
        [role],
    )?;
    Ok(())
}

pub fn restore(tx: &Transaction<'_>, manual: bool) -> Result<(), Error> {
    let active: bool = tx.query_row(
        "SELECT blocked_route IS NOT NULL FROM supervisor",
        [],
        |r| r.get(0),
    )?;
    if !active {
        return Ok(());
    }
    let cleared = tx.execute(
        "DELETE FROM cooldowns WHERE route=(SELECT blocked_route FROM supervisor)
        AND (retry_at<=unixepoch() OR (?1 AND retry_at IS NULL))",
        [manual],
    )?;
    if cleared == 1 {
        tx.execute("UPDATE supervisor SET blocked_route=(SELECT route FROM cooldowns WHERE route IN (SELECT model FROM role_limits) ORDER BY route LIMIT 1)", [])?;
        append(tx, "provider.restored", json!({"manual":manual}))?;
        if !manual {
            append(tx, "lead.resume", json!({"source":"provider"}))?;
        }
    } else if manual {
        return Err(Error::new(
            "provider_backoff",
            "Provider retry deadline has not elapsed",
        ));
    }
    Ok(())
}

pub fn directory(project: &Project, work: &Work, profile: &str) -> Result<(PathBuf, bool), Error> {
    if let Work::Task(c) = work
        && c.workflow.current().agent.tools == Tools::Project
    {
        let step = c.workflow.current();
        let configured = if step.temporary {
            project.team.roles.get(&step.agent.role)
        } else {
            project.team.agents.get(&step.name)
        };
        if profile != "trusted"
            || !configured.is_some_and(|a| a.tools == Tools::Project && a.role == step.agent.role)
        {
            return Err(Error::new(
                "policy_denied",
                "Project tools require an authorized role and trusted profile",
            ));
        }
        return Ok((project.root.clone(), false));
    }
    worker::prepare_lead(project)?;
    Ok((project.state.join("lead"), true))
}
