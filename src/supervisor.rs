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
         (SELECT retry_at FROM cooldowns WHERE route=supervisor.blocked_route) FROM supervisor",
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
            "SELECT r.task,r.generation,r.pid,r.role,t.title,r.route,r.state
                        FROM runs r JOIN tasks t ON t.id=r.task WHERE r.state='running' ORDER BY r.task",
        )?;
        workers = stmt
            .query_map([], |r| {
                Ok(json!({
                    "task_id": format!("t{}",r.get::<_,i64>(0)?),
                    "generation": r.get::<_,i64>(1)?,
                    "pid": r.get::<_,i64>(2)?,
                    "role": r.get::<_,String>(3)?,"title":r.get::<_,String>(4)?,"model":r.get::<_,String>(5)?,"phase":r.get::<_,String>(6)?
                }))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
    }
    let mut lead = tx
        .query_row(
            "SELECT id,state,task,role,reason,pid,route FROM lead_rounds ORDER BY id DESC LIMIT 1",
            [],
            |r| {
                Ok(json!({
                    "round":r.get::<_,i64>(0)?,
                    "state":r.get::<_,String>(1)?,
                    "task_id":r.get::<_,Option<i64>>(2)?.map(|t|format!("t{t}")),
                    "role":r.get::<_,Option<String>>(3)?,
                    "reason":r.get::<_,Option<String>>(4)?,
                    "pid":r.get::<_,Option<i64>>(5)?,"model":r.get::<_,String>(6)?
                }))
            },
        )
        .optional()?
        .unwrap_or_else(|| json!({"state":"idle","round":0}));
    if lead["state"] == "running" || lead["state"] == "launching" {
        if !live {
            lead["state"] = json!("needs_reconciliation");
        } else if lead["state"] == "running" {
            workers.push(json!({"role":"lead","round":lead["round"],"pid":lead["pid"],"model":lead["model"],"phase":"running"}));
        }
    }
    if lead["state"] != "running" {
        lead["pid"] = Value::Null;
    }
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
    if target == "running" {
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
    let profile = execution::profile()?;
    let settings = crate::operator::settings(&db)?;
    let route = runtime.block_on(Route::probe(project, settings.defaults.model))?;
    let slots = limit(
        "NOXLET_MAX_WORKERS",
        settings
            .defaults
            .workers
            .or(project.team.max_workers)
            .unwrap_or(1),
    )?;
    worker::prepare_lead(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    jobs::recover(&tx)?;
    lead::recover(&tx)?;
    let mut lead_model = route.model.clone();
    tx.execute("DELETE FROM role_limits", [])?;
    let mut roles = std::collections::BTreeSet::from(["lead".to_owned()]);
    roles.extend(settings.roles.keys().cloned());
    let team = &project.team;
    roles.extend(team.agents.keys().chain(team.roles.keys()).cloned());
    // Include overrides for roles that may be queued after startup.
    for (name, _) in env::vars_os() {
        if let Some(key) = name.to_str().and_then(|s| s.strip_prefix("NOXLET_"))
            && let Some(id) = key
                .strip_suffix("_MODEL")
                .or_else(|| key.strip_suffix("_LIMIT"))
        {
            roles.insert(id.to_ascii_lowercase());
        }
    }
    for role in roles {
        let key = format!("NOXLET_{}", role.to_ascii_uppercase());
        let member = if role == "lead" {
            Some(&team.leader)
        } else {
            team.agents.get(&role).or_else(|| team.roles.get(&role))
        };
        let pref = settings
            .roles
            .get(&role)
            .or_else(|| settings.roles.get(&member?.role));
        let template_env = member.map(|a| format!("NOXLET_{}_MODEL", a.role.to_ascii_uppercase()));
        let model = match env::var(format!("{key}_MODEL")) {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => template_env
                .and_then(|key| env::var(key).ok())
                .or_else(|| pref.and_then(|p| p.model.clone()))
                .or_else(|| member?.model.clone())
                .unwrap_or_else(|| route.model.clone()),
            Err(_) => return Err(Error::new("invalid_route", "Invalid model override")),
        };
        if !crate::operator::valid_model(&model) {
            return Err(Error::new("invalid_route", "Expected provider/model"));
        }
        if role == "lead" {
            lead_model = model.clone();
        }
        tx.execute(
            "INSERT INTO role_limits VALUES (?1,?2,?3)",
            params![
                role,
                limit(
                    &format!("{key}_LIMIT"),
                    pref.and_then(|p| p.workers).unwrap_or(slots)
                )?
                .min(slots) as i64,
                model
            ],
        )?;
    }
    tx.execute(
        "UPDATE supervisor SET state='running',owner=?1,route=?2,version=?3,executable=?4,
        profile=?5,blocked_route=(SELECT route FROM cooldowns WHERE route IN (SELECT model FROM role_limits) ORDER BY route LIMIT 1)",
        params![
            pid,
            route.model,
            route.version,
            route.executable.to_string_lossy(),profile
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
    thread::scope(|scope| -> Result<(), Error> {
        let mut active = Vec::<thread::ScopedJoinHandle<'_, Result<(), Error>>>::new();
        while !stopping(&db, &closing)? {
            while let Some(index) = active.iter().position(|h| h.is_finished()) {
                let result = active
                    .swap_remove(index)
                    .join()
                    .map_err(|_| Error::new("worker_lost", "Worker monitor failed"))?;
                if result.is_err() {
                    closing.store(true, Ordering::Release);
                    return result;
                }
            }
            if active.len() >= slots {
                thread::sleep(TICK);
                continue;
            }
            let Some(claim) = jobs::claim(&mut db, &lead_model, team)? else {
                thread::sleep(TICK);
                continue;
            };
            let (runtime, route, profile, closing) =
                (&runtime, &route, profile.as_str(), closing.as_ref());
            active.push(
                scope.spawn(move || execute(project, runtime, route, profile, closing, claim)),
            );
        }
        for handle in active {
            handle
                .join()
                .map_err(|_| Error::new("worker_lost", "Worker monitor failed"))??;
        }
        Ok(())
    })?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute("UPDATE supervisor SET state='stopped',owner=NULL", [])?;
    append(&tx, "supervisor.stopped", json!({}))?;
    tx.commit()?;
    Ok(())
}

fn limit(key: &str, default: usize) -> Result<usize, Error> {
    match env::var(key) {
        Err(env::VarError::NotPresent) => Ok(default),
        value => value
            .ok()
            .and_then(|v| v.parse().ok())
            .filter(|n| (1..=8).contains(n))
            .ok_or_else(|| Error::new("invalid_limit", format!("{key} must be 1–8"))),
    }
}

fn execute(
    project: &Project,
    runtime: &tokio::runtime::Runtime,
    route: &Route,
    profile: &str,
    closing: &AtomicBool,
    claim: jobs::Work,
) -> Result<(), Error> {
    let _entered = runtime.enter();
    let mut db = store::writer(project)?;
    let (role, task, generation, round) = match &claim {
        jobs::Work::Lead(r) => ("lead".to_owned(), None, None, Some(r.id)),
        jobs::Work::Task(c) => (c.role.clone(), Some(c.task), Some(c.generation), None),
    };
    let model: String = db.query_row(
        "SELECT model FROM role_limits WHERE role=?1",
        [&role],
        |r| r.get(0),
    )?;
    let (dir, restricted) = match execution::directory(project, &claim, profile) {
        Ok(v) => v,
        Err(_) => {
            return jobs::finish(
                &mut db,
                &claim,
                Outcome::Failed("policy_denied"),
                None,
                None,
            );
        }
    };
    if stopping(&db, closing)? {
        return jobs::finish(&mut db, &claim, Outcome::Interrupted, None, None);
    }
    let started = Instant::now();
    let scope = crate::team::session_scope(project, &claim, &model, restricted);
    let resume = if let Some(key) = &scope
        && route.resume
    {
        db.query_row(
            "SELECT session FROM agent_sessions WHERE scope=?1",
            [key],
            |r| r.get::<_, String>(0),
        )
        .optional()?
    } else {
        None
    };
    let Ok(child) = route.spawn(project, &claim, &dir, &model, resume.as_deref()) else {
        return jobs::finish(
            &mut db,
            &claim,
            Outcome::Failed("launch_failed"),
            None,
            None,
        );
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
        if stopping(&db, closing)?
            && drain.get_or_insert_with(Instant::now).elapsed() >= Duration::from_secs(1)
        {
            let _ = stop.send(());
            break;
        }
        thread::sleep(TICK);
    }
    let (mut outcome, session, usage) =
        runtime
            .block_on(handle)
            .unwrap_or((Outcome::Ambiguous, None, worker::Usage::default()));
    if let (Some(key), Some(id)) = (&scope, &session)
        && (resume.as_ref().is_some_and(|s| s != id)
            || db.query_row(
                "SELECT EXISTS(SELECT 1 FROM agent_sessions WHERE session=?1 AND scope<>?2)",
                params![id, key],
                |r| r.get::<_, bool>(0),
            )?)
    {
        outcome = Outcome::Failed("session_conflict");
    }
    db.execute("INSERT INTO observations(task,generation,round,role,route,elapsed_ms,input_tokens,output_tokens,cost) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![task,generation,round,role,model,started.elapsed().as_millis() as i64,usage.input,usage.output,usage.cost])?;
    jobs::finish(
        &mut db,
        &claim,
        outcome,
        session.as_deref(),
        scope.as_deref().filter(|_| route.resume),
    )
}

pub fn stopping(db: &Connection, closing: &AtomicBool) -> Result<bool, Error> {
    Ok(closing.load(Ordering::Acquire)
        || db.query_row("SELECT state='stopping' FROM supervisor", [], |r| r.get(0))?)
}
