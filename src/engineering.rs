use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::{Value, json};
use tokio::{process::Command, runtime::Runtime, time::timeout};

use crate::{
    Error, events::append, execution::git, jobs::Claim, lead::Role, project::Project, store,
    supervisor, worker::Outcome, workflow::Workflow,
};

fn conflict() -> Error {
    Error::new(
        "workspace_conflict",
        "Engineering checkout no longer matches the recorded candidate",
    )
}

fn workspace(db: &Connection, task: i64) -> Result<(String, PathBuf), Error> {
    Ok(db.query_row(
        "SELECT base,path FROM workspaces WHERE task=?1",
        [task],
        |r| Ok((r.get(0)?, PathBuf::from(r.get::<_, String>(1)?))),
    )?)
}

// Reuse staged developer edits only if both index and working files match the receipt.
async fn matches_tree(dir: &Path, base: &str, tree: &str) -> Result<bool, Error> {
    Ok(git(dir, &["rev-parse", "HEAD"]).await? == base
        && git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]).await? == "HEAD"
        && git(dir, &["write-tree"]).await? == tree
        && git(
            dir,
            &["diff", "--no-ext-diff", "--no-textconv", "--name-only"],
        )
        .await?
        .is_empty()
        && git(dir, &["ls-files", "--others", "--exclude-standard"])
            .await?
            .is_empty())
}

async fn diff(dir: &Path, base: &str, tree: &str) -> Result<String, Error> {
    let patch = git(
        dir,
        &[
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "--no-renames",
            "--binary",
            base,
            tree,
            "--",
        ],
    )
    .await?;
    if patch.is_empty() {
        return Err(Error::new("empty_diff", "No changes to review"));
    }
    if patch.len() > 48 * 1024
        || patch
            .lines()
            .any(|l| l == "GIT binary patch" || l.starts_with("new file mode 160000"))
    {
        return Err(Error::new(
            "unsupported_diff",
            "Expected a complete text diff up to 48 KiB",
        ));
    }
    Ok(patch)
}

pub fn prepare(rt: &Runtime, db: &Connection, claim: &mut Claim, dir: &Path) -> Result<(), Error> {
    let (base, _) = workspace(db, claim.task)?;
    let saved = db
        .query_row(
            "SELECT tree,checks,state FROM deliveries WHERE task=?1",
            [claim.task],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    let (tree, checks, state) = match saved {
        Some(row) => row,
        None => (
            rt.block_on(git(dir, &["rev-parse", "HEAD^{tree}"]))?,
            "[]".into(),
            "new".into(),
        ),
    };
    if !rt.block_on(matches_tree(dir, &base, &tree))? {
        return Err(conflict());
    }
    if claim.role == Role::Reviewer {
        if state != "checked" {
            return Err(conflict());
        }
        let checks: Value = serde_json::from_str(&checks).map_err(|_| conflict())?;
        let patch = rt.block_on(diff(dir, &base, &tree))?;
        claim.review_input = Some(
            json!({"base":base,"tree":tree,"diff":patch,"checks":checks,"summary":claim.workflow.as_ref().and_then(|f|f.draft.as_ref())}),
        );
    }
    Ok(())
}

fn current(db: &Connection, claim: &Claim) -> Result<bool, Error> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM tasks t JOIN runs r ON r.task=t.id AND r.generation=t.generation
         WHERE t.id=?1 AND t.generation=?2 AND t.title=?3 AND t.workflow=?4 AND t.state='running'
         AND r.state IN ('running','checking') AND r.role=?5 AND r.revision=?6)",
        params![claim.task,claim.generation,claim.title,claim.workflow,claim.role.name(),crate::decisions::revision(&claim.title)],
        |r|r.get(0),
    )?)
}

fn check(
    rt: &Runtime,
    db: &Connection,
    claim: &Claim,
    dir: &Path,
    command: &str,
    closing: &AtomicBool,
) -> Result<i32, Outcome> {
    let mut args = command.split_whitespace();
    let mut child = Command::new(args.next().ok_or(Outcome::Failed("invalid_check"))?)
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/opt/homebrew/bin:/usr/local/bin")
        .env("HOME", dir.parent().unwrap())
        .env("CI", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| Outcome::Failed("check_launch_failed"))?;
    if db.execute("UPDATE runs SET state='checking',pid=?3 WHERE task=?1 AND generation=?2 AND state IN ('running','checking')",
        params![claim.task,claim.generation,child.id()]).map_err(|_|Outcome::Ambiguous)?!=1 {
        return Err(Outcome::Ambiguous);
    }
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if let Some(exit) = child.try_wait().map_err(|_| Outcome::Ambiguous)? {
            return Ok(exit.code().unwrap_or(-1));
        }
        let stopping = supervisor::stopping(db, closing).map_err(|_| Outcome::Ambiguous)?;
        if stopping || Instant::now() >= deadline {
            let killed = rt.block_on(async { timeout(Duration::from_secs(2), child.kill()).await });
            if !matches!(killed, Ok(Ok(()))) {
                return Err(Outcome::Ambiguous);
            }
            return Err(if stopping {
                Outcome::Interrupted
            } else {
                Outcome::Failed("check_timeout")
            });
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub fn verify(
    rt: &Runtime,
    db: &mut Connection,
    claim: &Claim,
    outcome: Outcome,
    session: Option<&str>,
    closing: &AtomicBool,
) -> Result<Outcome, Error> {
    if !matches!(
        outcome,
        Outcome::Completed(_)
            | Outcome::Approved(_)
            | Outcome::Question { .. }
            | Outcome::Rework(_)
    ) {
        return Ok(outcome);
    }
    let Some(session) = session else {
        return Ok(Outcome::Failed("missing_session"));
    };
    if !current(db, claim)? {
        return Ok(Outcome::Ambiguous);
    }
    if db.query_row(
        "SELECT EXISTS(SELECT 1 FROM runs WHERE task=?1 AND session=?2)",
        params![claim.task, session],
        |r| r.get::<_, bool>(0),
    )? {
        return Ok(Outcome::Failed("reused_session"));
    }
    let (base, dir) = workspace(db, claim.task)?;
    if claim.role == Role::Reviewer {
        if !matches!(outcome, Outcome::Approved(_)) {
            return Ok(outcome);
        }
        let tree = claim
            .review_input
            .as_ref()
            .and_then(|i| i["tree"].as_str())
            .ok_or_else(conflict)?;
        if !rt.block_on(matches_tree(&dir, &base, tree))? {
            return Ok(Outcome::Failed("workspace_conflict"));
        }
        if supervisor::stopping(db, closing)? {
            return Ok(Outcome::Interrupted);
        }
        let branch = format!("noxlet/t{}", claim.task);
        let reference = format!("refs/heads/{branch}");
        let message = format!("Implement Noxlet task t{}", claim.task);
        let commit = rt.block_on(git(
            &dir,
            &["commit-tree", tree, "-p", &base, "-m", &message],
        ))?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if !current(&tx, claim)?
            || tx.execute(
                "UPDATE deliveries SET state='pending',commit_id=?2,branch=?3
             WHERE task=?1 AND tree=?4 AND state='checked'",
                params![claim.task, commit, branch, tree],
            )? != 1
        {
            return Ok(Outcome::Ambiguous);
        }
        append(
            &tx,
            "engineering.publishing",
            json!({"task_id":format!("t{}",claim.task),"commit":commit,"tree":tree,"branch":branch}),
        )?;
        tx.commit()?;
        // A missing acknowledgement must never cause a force-update or a second commit.
        if rt
            .block_on(git(&dir, &["update-ref", &reference, &commit, ""]))
            .is_err()
        {
            return Ok(Outcome::Ambiguous);
        }
        return Ok(outcome);
    }
    if !matches!(outcome, Outcome::Completed(_) | Outcome::Question { .. }) {
        return Ok(outcome);
    }
    rt.block_on(git(&dir, &["add", "-A", "--", "."]))?;
    let tree = rt.block_on(git(&dir, &["write-tree"]))?;
    let mut checks = vec![];
    let mut result = outcome;
    let mut state = "draft";
    if matches!(result, Outcome::Completed(_)) {
        if let Err(err) = rt.block_on(diff(&dir, &base, &tree)) {
            return Ok(Outcome::Failed(if err.code == "empty_diff" {
                "empty_diff"
            } else {
                "unsupported_diff"
            }));
        }
        if !rt.block_on(matches_tree(&dir, &base, &tree))? {
            return Ok(Outcome::Failed("workspace_conflict"));
        }
        let commands = &claim
            .workflow
            .as_ref()
            .unwrap()
            .checks
            .as_ref()
            .unwrap()
            .commands;
        state = "checked";
        for command in commands {
            if supervisor::stopping(db, closing)? {
                return Ok(Outcome::Interrupted);
            }
            let exit = match check(rt, db, claim, &dir, command, closing) {
                Ok(exit) => exit,
                Err(outcome) => return Ok(outcome),
            };
            checks.push(json!({"command":command,"exit":exit}));
            if !rt.block_on(matches_tree(&dir, &base, &tree))? {
                return Ok(Outcome::Failed("workspace_conflict"));
            }
            if exit != 0 {
                result = Outcome::CheckFailed(format!(
                    "{command} exited {exit}. Reproduce and correct the failure."
                ));
                state = "check_failed";
                break;
            }
        }
    }
    if state == "draft" && !rt.block_on(matches_tree(&dir, &base, &tree))? {
        return Ok(Outcome::Failed("workspace_conflict"));
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !current(&tx, claim)? {
        return Ok(Outcome::Ambiguous);
    }
    tx.execute("INSERT INTO deliveries(task,tree,checks,state) VALUES (?1,?2,?3,?4)
        ON CONFLICT(task) DO UPDATE SET tree=excluded.tree,checks=excluded.checks,state=excluded.state",
        params![claim.task,tree,json!(checks).to_string(),state])?;
    append(
        &tx,
        &format!("engineering.{state}"),
        json!({"task_id":format!("t{}",claim.task),"generation":claim.generation,"tree":tree,"exits":checks.iter().map(|c|&c["exit"]).collect::<Vec<_>>()}),
    )?;
    tx.commit()?;
    Ok(result)
}

pub fn receipt(tx: &Transaction<'_>, task: i64) -> Result<(), Error> {
    let commit:String=tx.query_row(
        "UPDATE deliveries SET state='committed' WHERE task=?1 AND state='pending' RETURNING commit_id",
        [task],|r|r.get(0),
    )?;
    append(
        tx,
        "engineering.committed",
        json!({"task_id":format!("t{task}"),"commit":commit}),
    )
}

pub fn report(project: &Project) -> Result<Value, Error> {
    let mut db = store::reader(project)?;
    let tx = db.transaction()?;
    let owner = tx.query_row("SELECT owner FROM supervisor", [], |r| r.get(0))?;
    let live = supervisor::occupied(project, owner)?;
    let mut stmt=tx.prepare("SELECT t.id,t.title,t.state,t.error,t.workflow,w.base,w.path,d.tree,d.checks,d.state,d.commit_id,d.branch
        FROM tasks t LEFT JOIN workspaces w ON w.task=t.id LEFT JOIN deliveries d ON d.task=t.id
        WHERE json_extract(t.workflow,'$.checks') IS NOT NULL ORDER BY t.id")?;
    let rows = stmt.query_map([], |r| {
        let flow: Workflow = r.get(4)?;
        let mut state: String = r.get(2)?;
        if !live && state == "running" {
            state = "needs_reconciliation".into();
        }
        let checks = r
            .get::<_, Option<String>>(8)?
            .unwrap_or_else(|| "[]".into());
        let checks: Value =
            serde_json::from_str(&checks).map_err(|_| rusqlite::Error::InvalidQuery)?;
        Ok(json!({
            "id":format!("t{}",r.get::<_,i64>(0)?),
            "title":r.get::<_,String>(1)?,"state":state,
            "error":r.get::<_,Option<String>>(3)?,
            "review":flow.review,"feedback":flow.feedback,"reworks":flow.reworks,
            "base":r.get::<_,Option<String>>(5)?,
            "worktree":r.get::<_,Option<String>>(6)?,
            "tree":r.get::<_,Option<String>>(7)?,
            "checks":checks,"delivery":r.get::<_,Option<String>>(9)?,
            "commit":r.get::<_,Option<String>>(10)?,"branch":r.get::<_,Option<String>>(11)?
        }))
    })?;
    Ok(json!({"project_id":project.id,"tasks":rows.collect::<rusqlite::Result<Vec<_>>>()?}))
}
