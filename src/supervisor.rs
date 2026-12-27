use std::fs::{self, File, TryLockError};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};
use std::{env, thread};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::oneshot;

use crate::{
    Error,
    events::append,
    execution, jobs, lead,
    project::Project,
    store,
    worker::{self, Outcome, Route},
};

const TICK: Duration = Duration::from_millis(75);
const BACKGROUND: &str = "NOXLET_BACKGROUND_CHILD";

pub fn occupied(project: &Project, owner: Option<i64>) -> Result<bool, Error> {
    let Some(owner) = owner else { return Ok(false) };
    let path = project.state.join("supervisor.lock");
    if !path.try_exists()? {
        return Ok(false);
    }
    let file = File::open(&path)?;
    match file.try_lock_shared() {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(fs::read_to_string(path)? == owner.to_string()),
        Err(TryLockError::Error(err)) => Err(err.into()),
    }
}

pub fn backlog(project: &Project) -> Result<Vec<store::Task>, Error> {
    let mut db = store::reader(project)?;
    let tx = db.transaction()?;
    let mut tasks = store::backlog(&tx)?;
    let owner = tx.query_row("SELECT owner FROM supervisor", [], |r| r.get(0))?;
    if !occupied(project, owner)? {
        for task in &mut tasks {
            if task.state == "running" {
                task.state = "needs_reconciliation".into();
            }
        }
    }
    Ok(tasks)
}

pub fn status(project: &Project) -> Result<Value, Error> {
    let mut db = store::reader(project)?;
    let tx = db.transaction()?;
    let mut result = tx.query_row(
        "SELECT state,route,blocked_route,version,executable,owner,profile,
         (SELECT retry_at FROM cooldowns WHERE route=supervisor.route) FROM supervisor",
        [],
        |r| {
            Ok(json!({
                "project_id": project.id,
                "supervisor": r.get::<_,String>(0)?,
                "route": r.get::<_,Option<String>>(1)?,
                "blocked_route": r.get::<_,Option<String>>(2)?,
                "version": r.get::<_,Option<String>>(3)?,
                "executable": r.get::<_,Option<String>>(4)?,
                "owner": r.get::<_,Option<i64>>(5)?,
                "profile":r.get::<_,String>(6)?,"retry_at":r.get::<_,Option<i64>>(7)?
            }))
        },
    )?;
    let live = occupied(project, result["owner"].as_i64())?;
    if !live {
        result["supervisor"] = json!("stopped");
        result["owner"] = Value::Null;
    }
    let mut counts = json!({"queued":0,"running":0,"waiting":0,"done":0,"failed":0,"interrupted":0,"needs_reconciliation":0});
    let mut stmt = tx.prepare("SELECT state,count(*) FROM tasks GROUP BY state")?;
    for pair in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
        let (state, count) = pair?;
        counts[state] = json!(count);
    }
    if !live {
        counts["needs_reconciliation"] = json!(
            counts["needs_reconciliation"].as_i64().unwrap() + counts["running"].as_i64().unwrap()
        );
        counts["running"] = json!(0);
    }
    result["tasks"] = counts;
    result["pending_decisions"] = json!(tx.query_row(
        "SELECT count(*) FROM decisions WHERE answer IS NULL AND NOT superseded",
        [],
        |r| r.get::<_, i64>(0)
    )?);
    let mut workers = vec![];
    if live {
        let mut stmt = tx.prepare(
            "SELECT task,generation,pid,CASE WHEN state='checking' THEN 'check' ELSE role END
                        FROM runs WHERE state IN ('running','checking')",
        )?;
        workers = stmt
            .query_map([], |r| {
                Ok(json!({
                    "task_id": format!("t{}",r.get::<_,i64>(0)?),
                    "generation": r.get::<_,i64>(1)?,
                    "pid": r.get::<_,i64>(2)?,
                    "role": r.get::<_,String>(3)?
                }))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
    }
    let enabled: bool = tx.query_row("SELECT lead_enabled FROM supervisor", [], |r| r.get(0))?;
    let mut lead = tx
        .query_row(
            "SELECT id,state,task,role,reason,pid FROM lead_rounds ORDER BY id DESC LIMIT 1",
            [],
            |r| {
                Ok(json!({
                    "round":r.get::<_,i64>(0)?,
                    "state":r.get::<_,String>(1)?,
                    "task_id":r.get::<_,Option<i64>>(2)?.map(|t|format!("t{t}")),
                    "role":r.get::<_,Option<String>>(3)?,
                    "reason":r.get::<_,Option<String>>(4)?,
                    "pid":r.get::<_,Option<i64>>(5)?
                }))
            },
        )
        .optional()?
        .unwrap_or_else(|| json!({"state":"idle","round":0}));
    if lead["state"] == "running" || lead["state"] == "launching" {
        if !live {
            lead["state"] = json!("needs_reconciliation");
        } else if lead["state"] == "running" {
            workers.push(json!({"role":"lead","round":lead["round"],"pid":lead["pid"]}));
        }
    }
    if lead["state"] != "running" {
        lead["pid"] = Value::Null;
    }
    lead["enabled"] = json!(enabled);
    result["lead"] = lead;
    result["workers"] = json!(workers);
    Ok(result)
}

pub fn control(project: &Project, target: &str) -> Result<Value, Error> {
    let mut db = store::writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (state, owner): (String, Option<i64>) =
        tx.query_row("SELECT state,owner FROM supervisor", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    if !occupied(project, owner)? || !matches!(state.as_str(), "running" | "paused") {
        return Err(Error::new(
            "not_running",
            "Supervisor is not accepting commands",
        ));
    }
    if target == "running" {
        execution::restore(&tx, true)?;
    }
    if tx.execute("UPDATE supervisor SET state=?1 WHERE state<>?1", [target])? == 1 {
        append(&tx, &format!("supervisor.{target}"), json!({}))?;
    }
    if target == "running"
        && tx.query_row("SELECT lead_enabled FROM supervisor", [], |r| {
            r.get::<_, bool>(0)
        })?
    {
        append(&tx, "lead.resume", json!({}))?;
    }
    tx.commit()?;
    if target == "stopping" {
        let deadline = Instant::now() + Duration::from_secs(8);
        while occupied(project, owner)? {
            if Instant::now() > deadline {
                return Err(Error::new("stop_timeout", "Shutdown has not completed"));
            }
            thread::sleep(TICK);
        }
    }
    status(project)
}

pub fn start(project: &Project) -> Result<Value, Error> {
    let mut child = Command::new(env::current_exe()?)
        .args(["run", "--json"])
        .env(BACKGROUND, "1")
        .current_dir(&project.root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (send, recv) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(stdout).read_line(&mut line);
        if line.is_empty() {
            let _ = BufReader::new(stderr).read_line(&mut line);
        }
        let _ = send.send(line);
    });
    let Ok(line) = recv.recv_timeout(Duration::from_secs(10)) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(Error::new(
            "startup_timeout",
            "Supervisor did not acknowledge readiness",
        ));
    };
    let response: Value = serde_json::from_str(&line).unwrap_or_default();
    if response["ready"] == true {
        return Ok(response);
    }
    let _ = child.wait();
    let code = response["error"]["code"]
        .as_str()
        .unwrap_or("startup_failed");
    Err(Error::new(
        code,
        response["error"]["message"]
            .as_str()
            .unwrap_or("Supervisor failed to start"),
    ))
}

pub fn run(project: &Project) -> Result<(), Error> {
    let background = env::var_os(BACKGROUND).is_some();
    if background {
        nix::unistd::setsid()
            .map_err(|_| Error::new("detach_failed", "Cannot detach supervisor"))?;
    }
    let mut db = store::writer(project)?;
    let mut lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(project.state.join("supervisor.lock"))?;
    match lock.try_lock() {
        Ok(()) => (),
        Err(TryLockError::WouldBlock) => {
            return Err(Error::new(
                "already_running",
                "Another supervisor owns this project",
            ));
        }
        Err(TryLockError::Error(err)) => return Err(err.into()),
    }
    let pid = std::process::id();
    lock.set_len(0)?;
    write!(lock, "{pid}")?;
    let runtime = Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?;
    let _entered = runtime.enter();
    let closing = Arc::new(AtomicBool::new(false));
    let flag = closing.clone();
    let mut term = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    runtime.spawn(async move {
        tokio::select! { _=term.recv()=>(), _=interrupt.recv()=>() }
        flag.store(true, Ordering::Release);
    });
    let enabled = match env::var("NOXLET_LEAD").as_deref() {
        Ok("1") => true,
        Ok("0") | Err(env::VarError::NotPresent) => false,
        _ => return Err(Error::new("invalid_lead_mode", "Set NOXLET_LEAD to 0 or 1")),
    };
    let profile = execution::profile()?;
    let route = runtime.block_on(Route::probe(project))?;
    if enabled || profile == "no-tools" {
        worker::prepare_lead(project)?;
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    jobs::recover(&tx)?;
    lead::recover(&tx)?;
    tx.execute(
        "UPDATE supervisor SET state='running',owner=?1,route=?2,version=?3,executable=?4,lead_enabled=?5,
        profile=?6,blocked_route=(SELECT route FROM cooldowns WHERE route=?2)",
        params![
            pid,
            route.model,
            route.version,
            route.executable.to_string_lossy(),enabled,profile
        ],
    )?;
    append(
        &tx,
        "supervisor.running",
        json!({"pid":pid,"route":route.model,"version":route.version}),
    )?;
    tx.commit()?;
    if background {
        writeln!(
            std::io::stdout(),
            "{}",
            json!({"ready":true,"owner":pid,"supervisor":"running","project_id":project.id})
        )?;
    }
    while !stopping(&db, &closing)? {
        let Some(mut claim) = jobs::claim(&mut db, &route.model, enabled)? else {
            thread::sleep(TICK);
            continue;
        };
        let (dir, restricted) =
            match execution::directory(&runtime, &mut db, project, &mut claim, &profile) {
                Ok(value) => value,
                Err(error) => {
                    let code = if error.code == "workspace_conflict" {
                        "workspace_conflict"
                    } else {
                        "policy_denied"
                    };
                    jobs::finish(&mut db, &claim, Outcome::Failed(code), None)?;
                    continue;
                }
            };
        let Ok(child) = route.spawn(project, &claim, &dir) else {
            jobs::finish(&mut db, &claim, Outcome::Failed("launch_failed"), None)?;
            continue;
        };
        jobs::launched(&mut db, &claim, child.id().unwrap())?;
        let (stop, cancel) = oneshot::channel();
        let handle = runtime.spawn(worker::observe(
            child,
            cancel,
            matches!(claim, jobs::Work::Lead(_)),
            restricted,
        ));
        let mut drain = None;
        while !handle.is_finished() {
            if stopping(&db, &closing)?
                && drain.get_or_insert_with(Instant::now).elapsed() >= Duration::from_secs(1)
            {
                let _ = stop.send(());
                break;
            }
            thread::sleep(TICK);
        }
        let (outcome, session) = runtime
            .block_on(handle)
            .unwrap_or((Outcome::Ambiguous, None));
        let outcome = if let jobs::Work::Task(task) = &claim
            && task.workflow.as_ref().is_some_and(|f| f.checks.is_some())
        {
            crate::engineering::verify(
                &runtime,
                &mut db,
                task,
                outcome,
                session.as_deref(),
                &closing,
            )?
        } else {
            outcome
        };
        jobs::finish(&mut db, &claim, outcome, session.as_deref())?;
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute("UPDATE supervisor SET state='stopped',owner=NULL", [])?;
    append(&tx, "supervisor.stopped", json!({}))?;
    tx.commit()?;
    Ok(())
}

pub fn stopping(db: &Connection, closing: &AtomicBool) -> Result<bool, Error> {
    Ok(closing.load(Ordering::Acquire)
        || db.query_row("SELECT state='stopping' FROM supervisor", [], |r| r.get(0))?)
}
