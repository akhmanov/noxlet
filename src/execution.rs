use crate::{Error, events::append, jobs::Claim, project::Project, team::Tools, worker};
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
pub fn block(tx: &Transaction<'_>, delay: Option<i64>, selector: &str) -> Result<(), Error> {
    // Variants of the same model share provider capacity.
    let model = selector.split('#').next().unwrap();
    // SQLite returns whole seconds. Round up so we never retry early.
    tx.execute(
        "INSERT INTO cooldowns(route,retry_at) VALUES(?2,unixepoch()+?1+1)
         ON CONFLICT(route) DO UPDATE SET retry_at=max(retry_at,excluded.retry_at)",
        params![delay, model],
    )?;
    tx.execute("UPDATE supervisor SET blocked_route=?1", [model])?;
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
        tx.execute("UPDATE supervisor SET blocked_route=(SELECT route FROM cooldowns ORDER BY route LIMIT 1)", [])?;
        append(tx, "provider.restored", json!({"manual":manual}))?;
    } else if manual {
        return Err(Error::new(
            "provider_backoff",
            "Provider retry deadline has not elapsed",
        ));
    }
    Ok(())
}

pub fn directory(
    project: &Project,
    claim: &Claim,
    profile: &str,
) -> Result<(PathBuf, bool), Error> {
    let step = &claim.assignment;
    let configured = project
        .team
        .agents
        .get(&step.name)
        .ok_or_else(|| Error::new("policy_denied", "Member no longer configured"))?;
    if configured.adapter != step.agent.adapter {
        return Err(Error::new("policy_denied", "Adapter changed"));
    }
    if step.agent.tools == Tools::None {
        worker::prepare_restricted(project)?;
        return Ok((project.state.join("restricted"), true));
    }
    if profile != "trusted" || configured.tools != Tools::Project {
        return Err(Error::new(
            "policy_denied",
            "Member needs trusted project tools",
        ));
    }
    Ok((project.root.clone(), false))
}
