use std::env;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;
use tokio::{process::Command, runtime::Runtime, time::timeout};

use crate::{Error, events::append, jobs::Work, project::Project, worker};

pub fn profile() -> Result<String, Error> {
    match env::var("NOXLET_PROFILE") {
        Ok(name)
            if matches!(
                name.as_str(),
                "trusted" | "no-tools" | "worktree" | "engineering"
            ) =>
        {
            Ok(name)
        }
        Err(env::VarError::NotPresent) => Ok("trusted".into()),
        _ => Err(Error::new(
            "execution_denied",
            "Execution denied by operator profile",
        )),
    }
}

pub fn block(tx: &Transaction<'_>, delay: Option<i64>) -> Result<(), Error> {
    // SQLite returns whole seconds. Round up so we never retry early.
    tx.execute(
        "INSERT OR REPLACE INTO cooldowns(route,retry_at) SELECT route,unixepoch()+?1+1 FROM supervisor",
        [delay],
    )?;
    tx.execute("UPDATE supervisor SET blocked_route=route", [])?;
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
        "DELETE FROM cooldowns WHERE route=(SELECT route FROM supervisor)
        AND (retry_at<=unixepoch() OR (?1 AND retry_at IS NULL))",
        [manual],
    )?;
    if cleared == 1 {
        tx.execute("UPDATE supervisor SET blocked_route=NULL", [])?;
        append(tx, "provider.restored", json!({"manual":manual}))?;
        if !manual
            && tx.query_row("SELECT lead_enabled FROM supervisor", [], |r| {
                r.get::<_, bool>(0)
            })?
        {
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

fn unsafe_checkout() -> Error {
    Error::new(
        "workspace_conflict",
        "Cannot verify a clean, pinned Git worktree",
    )
}

pub async fn git(dir: &Path, args: &[&str]) -> Result<String, Error> {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/opt/homebrew/bin:/usr/local/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "user.name=Noxlet",
            "-c",
            "user.email=noxlet@localhost",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let mut child = cmd
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| unsafe_checkout())?;
    let stdout = child.stdout.take().unwrap();
    let (exit, out) = timeout(Duration::from_secs(20), async {
        tokio::join!(child.wait(), worker::drain(stdout, 128 * 1024))
    })
    .await
    .map_err(|_| unsafe_checkout())?;
    if !exit.map_err(|_| unsafe_checkout())?.success() {
        return Err(unsafe_checkout());
    }
    Ok(String::from_utf8(out.ok_or_else(unsafe_checkout)?)
        .map_err(|_| unsafe_checkout())?
        .trim_end_matches('\n')
        .to_owned())
}

fn checkout(
    rt: &Runtime,
    db: &mut Connection,
    project: &Project,
    task: i64,
    engineering: bool,
) -> Result<PathBuf, Error> {
    let root = &project.root;
    let dir = project.state.join("worktrees").join(format!("t{task}"));
    let path = dir.to_str().ok_or_else(unsafe_checkout)?;
    let existing = db
        .query_row(
            "SELECT base,path FROM workspaces WHERE task=?1",
            [task],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    let base = if let Some((base, saved)) = existing {
        if saved != path {
            return Err(unsafe_checkout());
        }
        base
    } else {
        if dir.symlink_metadata().is_ok()
            || Path::new(&rt.block_on(git(root, &["rev-parse", "--show-toplevel"]))?) != root
        {
            return Err(unsafe_checkout());
        }
        let base = rt.block_on(git(root, &["rev-parse", "--verify", "HEAD^{commit}"]))?;
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO workspaces(task,base,path) VALUES (?1,?2,?3)",
            params![task, base, path],
        )?;
        append(
            &tx,
            "workspace.pinned",
            json!({"task_id":format!("t{task}"),"base":base}),
        )?;
        tx.commit()?;
        rt.block_on(git(root, &["worktree", "add", "--detach", path, &base]))?;
        base
    };
    if dir.canonicalize().map_err(|_| unsafe_checkout())? != dir
        || Path::new(&rt.block_on(git(&dir, &["rev-parse", "--show-toplevel"]))?) != dir
        || rt.block_on(git(&dir, &["rev-parse", "HEAD"]))? != base
        || rt.block_on(git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]))? != "HEAD"
        || rt.block_on(git(
            &dir,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        ))? != rt.block_on(git(
            root,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        ))?
        || (!engineering
            && !rt
                .block_on(git(
                    &dir,
                    &["status", "--porcelain", "--untracked-files=normal"],
                ))?
                .is_empty())
    {
        return Err(unsafe_checkout());
    }
    Ok(dir)
}

pub fn directory(
    rt: &Runtime,
    db: &mut Connection,
    project: &Project,
    work: &mut Work,
    profile: &str,
) -> Result<(PathBuf, bool), Error> {
    if let Work::Task(c) = work
        && c.workflow.as_ref().is_some_and(|f| f.checks.is_some())
    {
        if profile != "engineering" || c.restricted || c.goal.is_some() {
            return Err(Error::new("execution_denied", "Engineering not authorized"));
        }
        let dir = checkout(rt, db, project, c.task, true)?;
        crate::engineering::prepare(rt, db, c, &dir)?;
        if c.role == crate::lead::Role::Reviewer {
            worker::prepare_lead(project)?;
            return Ok((project.state.join("lead"), true));
        }
        return Ok((dir, false));
    }
    let restricted = profile == "no-tools"
        || match work {
            Work::Lead(_) => true,
            Work::Task(c) => c.restricted,
        };
    if restricted {
        worker::prepare_lead(project)?;
        return Ok((project.state.join("lead"), true));
    }
    if let Work::Task(c) = work
        && (profile == "worktree"
            || db.query_row(
                "SELECT EXISTS(SELECT 1 FROM workspaces WHERE task=?1)",
                [c.task],
                |r| r.get::<_, bool>(0),
            )?)
    {
        return Ok((checkout(rt, db, project, c.task, false)?, false));
    }
    Ok((project.root.clone(), false))
}
