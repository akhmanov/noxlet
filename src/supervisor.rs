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
    execution, jobs,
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
    snapshot(project, false, false)
}

pub fn snapshot(project: &Project, details: bool, verbose: bool) -> Result<Value, Error> {
    let mut db = store::reader(project)?;
    let tx = db.transaction()?;
    let mut result = tx.query_row(
        "SELECT state,route,blocked_route,adapters,owner,profile,
         (SELECT retry_at FROM cooldowns WHERE route=supervisor.blocked_route) FROM supervisor",
        [],
        |r| {
            Ok(json!({
                "project_id": project.id,
                "supervisor": r.get::<_,String>(0)?,
                "route": r.get::<_,Option<String>>(1)?,
                "blocked_route": r.get::<_,Option<String>>(2)?,
                "adapters":serde_json::from_str::<Value>(&r.get::<_,String>(3)?).map_err(|_|rusqlite::Error::InvalidQuery)?,
                "owner": r.get::<_,Option<i64>>(4)?,
                "profile":r.get::<_,String>(5)?,"retry_at":r.get::<_,Option<i64>>(6)?
            }))
        },
    )?;
    let live = occupied(project, result["owner"].as_i64())?;
    if !live {
        result["supervisor"] = json!("stopped");
        result["owner"] = Value::Null;
    }
    for (key, delivery) in [("tasks", false), ("deliveries", true)] {
        let mut counts = json!({"queued":0,"running":0,"waiting":0,"blocked":0,"done":0,"failed":0,"interrupted":0,"needs_reconciliation":0});
        let mut stmt = tx.prepare(
            "SELECT state,count(*) FROM jobs WHERE (delivery IS NOT NULL)=?1 GROUP BY state",
        )?;
        for pair in stmt.query_map([delivery], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })? {
            let (state, n) = pair?;
            counts[state] = json!(n);
        }
        if !live {
            counts["needs_reconciliation"] = json!(
                counts["needs_reconciliation"].as_i64().unwrap()
                    + counts["running"].as_i64().unwrap()
            );
            counts["running"] = json!(0);
        }
        result[key] = counts;
    }
    result["resolved_failures"] = json!(crate::recovery::resolved_count(&tx, None)?);
    result["workspace_holds"] = json!(crate::recovery::holds(&tx)?);
    result["ready"]=json!(tx.query_row(&format!("SELECT count(*) FROM eligible_jobs j WHERE j.state='queued' AND NOT ({})
        AND NOT EXISTS(SELECT 1 FROM jobs WHERE state='needs_reconciliation' OR (state='running' AND NOT ?1))
        AND NOT EXISTS(SELECT 1 FROM cycles c JOIN series s ON c.series=s.id WHERE c.root=coalesce(j.root,j.id)
          AND (s.state<>'active' OR unixepoch() NOT BETWEEN s.observed AND s.expires-1))",crate::recovery::held_sql()),[live],|r|r.get::<_,i64>(0))?);
    result["frozen"]=json!(tx.query_row(&format!("SELECT count(*) FROM jobs WHERE state IN ('queued','waiting','blocked') AND id IN ({})",crate::cycle::CLOSED_TASKS),[],|r|r.get::<_,i64>(0))?);
    result["outside_series"]=json!(tx.query_row("SELECT count(*) FROM runs r JOIN jobs j ON j.id=r.task WHERE r.generation>0 AND NOT EXISTS(SELECT 1 FROM cycles WHERE root=coalesce(j.root,j.id))",[],|r|r.get::<_,i64>(0))?);
    result["latest_decision"]=tx.query_row("SELECT id,author,title FROM records ORDER BY id DESC LIMIT 1",[],|r|Ok(json!({"id":format!("r{}",r.get::<_,i64>(0)?),"author":r.get::<_,String>(1)?,"title":r.get::<_,String>(2)?}))).optional()?.unwrap_or(Value::Null);
    let mut waiting=tx.prepare(&format!("SELECT 't'||j.id,j.member,j.state, (SELECT json_group_array((CASE WHEN target.delivery IS NULL THEN 't' ELSE 'x' END)||target.id ORDER BY target.id) FROM waits w JOIN jobs target ON w.target=target.id WHERE w.task=j.id) FROM jobs j WHERE j.state IN ('waiting','blocked') AND j.id NOT IN ({}) ORDER BY j.id",crate::cycle::CLOSED_TASKS))?;
    result["waiting"]=json!(waiting.query_map([],|r|Ok(json!({"id":r.get::<_,String>(0)?,"member":r.get::<_,String>(1)?,"state":r.get::<_,String>(2)?,"after":serde_json::from_str::<Value>(&r.get::<_,String>(3)?).map_err(|_|rusqlite::Error::InvalidQuery)?})))?.collect::<rusqlite::Result<Vec<_>>>()?);
    let cycles = crate::cycle::status(&tx, live)?;
    if !cycles.is_empty() {
        result["cycles"] = json!(cycles);
    }
    if verbose {
        let mut stmt = tx.prepare(
            "SELECT id,thread,delivery,member FROM jobs
             WHERE delivery IS NOT NULL AND state='queued' ORDER BY id",
        )?;
        let queued = stmt
            .query_map([], |r| {
                Ok(json!({
                    "id": format!("x{}", r.get::<_, i64>(0)?),
                    "thread": format!("th{}", r.get::<_, i64>(1)?),
                    "message": format!("m{}", r.get::<_, i64>(2)?),
                    "member": r.get::<_, String>(3)?,
                }))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        result["queued_deliveries"] = json!(queued);
    }
    result["pending_decisions"] = json!(tx.query_row(
        &format!("SELECT count(*) FROM decisions WHERE answer IS NULL AND NOT superseded AND task NOT IN ({})",crate::cycle::CLOSED_TASKS),
        [],
        |r| r.get::<_, i64>(0)
    )?);
    let mut workers = vec![];
    if live {
        let mut stmt = tx.prepare(
            "SELECT r.task,r.generation,r.pid,r.member,t.title,r.route,r.state,t.delivery,t.assignment->>'adapter',
                CASE WHEN t.assignment->>'tools'='project' THEN t.assignment->>'$.workspace.path' END,
                (SELECT 'c'||series FROM cycles WHERE root=coalesce(t.root,t.id)),
                (SELECT data->>'timeout_seconds' FROM events WHERE type='worker.started' AND coalesce(data->>'task_id',data->>'delivery_id')=(CASE WHEN t.delivery IS NULL THEN 't' ELSE 'x' END)||t.id AND data->>'generation'=r.generation)
                        FROM runs r JOIN jobs t ON t.id=r.task WHERE r.state='running' ORDER BY r.task",
        )?;
        workers = stmt
            .query_map([], |r| {
                Ok(json!({
                    "task_id": format!("{}{}",if r.get::<_,Option<i64>>(7)?.is_some(){"x"}else{"t"},r.get::<_,i64>(0)?),"adapter":r.get::<_,String>(8)?,
                    "generation": r.get::<_,i64>(1)?,
                    "pid": r.get::<_,i64>(2)?,"workspace":r.get::<_,Option<String>>(9)?,
                    "series":r.get::<_,Option<String>>(10)?,"timeout_seconds":r.get::<_,Option<i64>>(11)?,
                    "member": r.get::<_,String>(3)?,"title":r.get::<_,String>(4)?,"model":r.get::<_,String>(5)?,"phase":r.get::<_,String>(6)?
                }))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
    }
    result["workers"] = json!(workers);
    if details {
        let mut questions = crate::decisions::list(&tx, None)?;
        for item in &mut questions {
            crate::decisions::add_path(&tx, item)?;
        }
        result["questions"] = json!(questions);
        let mut stmt=tx.prepare("SELECT id,delivery,member,state,error,title,thread FROM jobs
            WHERE (state IN ('failed','needs_reconciliation','interrupted','rejected') OR (state='running' AND NOT ?1))
            AND NOT EXISTS(SELECT 1 FROM events WHERE type='cycle.resolved' AND data->>'task_id'='t'||jobs.id AND data->>'generation'=jobs.generation)
            ORDER BY state='needs_reconciliation' OR state='running' DESC,id DESC")?;
        let issues = stmt
            .query_map([live], |r| {
                let delivery: Option<i64> = r.get(1)?;
                let prefix = if delivery.is_some() { "x" } else { "t" };
                let state: String = r.get(3)?;
                let mut issue = json!({
                    "id": format!("{prefix}{}", r.get::<_, i64>(0)?),
                    "member": r.get::<_, String>(2)?,
                    "state": if state == "running" { "needs_reconciliation" } else { &state },
                    "error": r.get::<_, Option<String>>(4)?,
                    "title": r.get::<_, String>(5)?,
                });
                if let Some(message) = delivery.filter(|_| verbose && state == "failed") {
                    issue["thread"] = json!(format!("th{}", r.get::<_, i64>(6)?));
                    issue["message"] = json!(format!("m{message}"));
                }
                Ok(issue)
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut external = Vec::new();
        for issue in issues {
            if issue["state"] != "failed"
                || crate::recovery::manager(&tx, issue["id"].as_str().unwrap())?.is_none()
            {
                external.push(issue);
            }
        }
        result["issues"] = json!(external);
    }
    Ok(result)
}

pub fn control(project: &Project, target: &str) -> Result<Value, Error> {
    if !store::exists(project)? {
        return Err(Error::new(
            "not_running",
            "Supervisor is not accepting commands",
        ));
    }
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

pub fn start(project: &Project, profile: &str, trace: bool) -> Result<Value, Error> {
    let mut child = Command::new(env::current_exe()?)
        .args(["start", "--foreground", "--json"])
        .args(trace.then_some("--trace"))
        .env(BACKGROUND, "1")
        .env("NOXLET_TRUSTED_PROJECT", &project.root)
        .env("NOXLET_PROFILE", profile)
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
    let Ok(line) = recv.recv_timeout(Duration::from_secs(32)) else {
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

pub fn run(project: &Project, profile: &str, trace: bool) -> Result<(), Error> {
    let background = env::var_os(BACKGROUND).is_some();
    if background {
        nix::unistd::setsid()
            .map_err(|_| Error::new("detach_failed", "Cannot detach supervisor"))?;
    }
    if !store::exists(project)? {
        store::ensure_queue(project)?;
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
    let settings = crate::operator::settings(&db)?;
    let team = &project.team;
    let mut routes = std::collections::BTreeMap::new();
    for adapter in team
        .agents
        .values()
        .map(|m| m.adapter.as_str())
        .collect::<std::collections::BTreeSet<_>>()
    {
        routes.insert(
            adapter,
            runtime.block_on(Route::probe(project, &settings, adapter == "claude-code"))?,
        );
    }
    let route = routes
        .values()
        .next()
        .ok_or_else(|| Error::new("missing_member", "Configure at least one member"))?;
    let slots = limit(
        "NOXLET_MAX_WORKERS",
        settings
            .defaults
            .workers
            .or(project.team.max_workers)
            .unwrap_or(1),
    )?;
    worker::prepare_restricted(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    jobs::recover(&tx)?;
    crate::recovery::reload(&tx, team)?;
    tx.execute("DELETE FROM routes", [])?;
    for (id, m) in &team.agents {
        let selected = settings.model_override(id)?;
        if m.adapter == "claude-code" && selected.is_some() {
            return Err(Error::new(
                "invalid_route",
                "Select Claude models through a profile",
            ));
        }
        tx.execute("INSERT INTO routes VALUES(?1,?2)", params![id, selected])?;
    }
    let adapters = routes
        .iter()
        .map(|(id, r)| {
            (
                id.to_string(),
                json!({"version":r.version,"executable":r.executable}),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    tx.execute(
        "UPDATE supervisor SET state='running',owner=?1,route=?2,adapters=?3,
        profile=?4,blocked_route=(SELECT route FROM cooldowns ORDER BY route LIMIT 1)",
        params![pid, route.model, json!(adapters).to_string(), profile],
    )?;
    append(
        &tx,
        "supervisor.running",
        json!({"pid":pid,"route":route.model,"adapters":adapters.keys().collect::<Vec<_>>()}),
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
            crate::cycle::tick(&mut db, team)?;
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
            let Some(claim) = jobs::claim(&mut db, team)? else {
                thread::sleep(TICK);
                continue;
            };
            let Some(route) = routes.get(claim.assignment.agent.adapter.as_str()) else {
                jobs::finish(
                    &mut db,
                    team,
                    &claim,
                    Outcome::Failed("policy_denied"),
                    None,
                    None,
                )?;
                continue;
            };
            let (runtime, route, profile, closing) = (&runtime, route, profile, closing.as_ref());
            active.push(
                scope.spawn(move || {
                    execute(project, runtime, route, profile, closing, claim, trace)
                }),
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

pub fn limit(key: &str, default: usize) -> Result<usize, Error> {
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
    claim: jobs::Claim,
    trace: bool,
) -> Result<(), Error> {
    let _entered = runtime.enter();
    let mut db = store::writer(project)?;
    let model = &claim.route;
    let finish =
        |db: &mut Connection, outcome| jobs::finish(db, &project.team, &claim, outcome, None, None);
    if model.is_empty() || model.starts_with('#') {
        return finish(&mut db, Outcome::Failed("missing_model"));
    }
    if model.contains('#') && !route.variants {
        return finish(&mut db, Outcome::Failed("unsupported_effort"));
    }
    let (dir, restricted) = match execution::directory(project, &claim, profile) {
        Ok(v) => v,
        Err(e) if e.code == "workspace_changed" => {
            return finish(&mut db, Outcome::Failed("workspace_changed"));
        }
        Err(_) => {
            return finish(&mut db, Outcome::Failed("policy_denied"));
        }
    };
    if stopping(&db, closing)? {
        return finish(&mut db, Outcome::Interrupted);
    }
    let started = Instant::now();
    let scope = crate::team::session_scope(&claim, restricted).map(|key| {
        if let Some(home) = route.connection_home(model) {
            format!("{}:{key}", home.file_name().unwrap().to_string_lossy())
        } else {
            key
        }
    });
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
    let mut channel = if restricted {
        None
    } else {
        match crate::collaboration::Channel::new(trace) {
            Ok(c) => Some(c),
            Err(_) => return finish(&mut db, Outcome::Failed("channel_failed")),
        }
    };
    if crate::cycle::allow(&db, claim.task).is_err() {
        return finish(&mut db, Outcome::Failed("cycle_closed"));
    }
    if !restricted
        && db.query_row(
            &format!(
                "SELECT {} FROM jobs j WHERE j.id=?1",
                crate::recovery::held_sql()
            ),
            [claim.task],
            |r| r.get::<_, bool>(0),
        )?
    {
        return finish(&mut db, Outcome::Failed("recovery_conflict"));
    }
    let deadline = tokio::time::Instant::now() + Duration::from_secs(claim.timeout_seconds);
    let (child, prompt_bytes, prompt_trace) = match route.spawn(
        project,
        &claim,
        &dir,
        resume.as_deref(),
        channel.as_ref(),
        trace,
    ) {
        Ok(pair) => pair,
        Err(e) if e.code == "context_limit" => {
            return finish(&mut db, Outcome::Failed("context_limit"));
        }
        Err(_) => return finish(&mut db, Outcome::Failed("launch_failed")),
    };
    let pid = child.id().unwrap();
    let (stop, cancel) = oneshot::channel();
    let handle = runtime.spawn(worker::observe(
        child,
        cancel,
        deadline,
        route.claude,
        restricted,
        trace.then_some(claim.timeout_seconds * 1000),
    ));
    if let Err(e) = jobs::launched(
        &mut db,
        &claim,
        pid,
        prompt_bytes,
        resume.is_some(),
        prompt_trace,
    ) {
        let _ = stop.send(());
        let _ = runtime.block_on(handle);
        return Err(e);
    }
    let mut drain = None;
    let serving = (|| -> Result<(), Error> {
        while !handle.is_finished() {
            if let Some(channel) = &mut channel
                && !closing.load(Ordering::Acquire)
            {
                channel.serve(&mut db, &project.team, &claim, || {
                    handle.is_finished()
                        || closing.load(Ordering::Acquire)
                        || tokio::time::Instant::now() >= deadline
                })?;
            }
            if stopping(&db, closing)?
                && drain.get_or_insert_with(Instant::now).elapsed() >= Duration::from_secs(1)
            {
                break;
            }
            thread::sleep(TICK);
        }
        Ok(())
    })();
    let _ = stop.send(());
    let commands = trace.then(|| {
        let counts = channel.and_then(|c| c.commands).unwrap_or_default().counts;
        json!(counts).to_string()
    });
    let (mut outcome, session, mut usage) =
        runtime
            .block_on(handle)
            .unwrap_or((Outcome::Ambiguous, None, worker::Usage::default()));
    serving?;
    if let (Some(key), Some(id)) = (&scope, &session)
        && (resume.as_ref().is_some_and(|s| s != id)
            || db.query_row(
                "SELECT EXISTS(SELECT 1 FROM agent_sessions WHERE session=?1 AND scope<>?2)",
                params![id, key],
                |r| r.get::<_, bool>(0),
            )?)
    {
        outcome = Outcome::Failed("session_conflict");
        usage = worker::Usage::default();
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute(
        "INSERT INTO observations(task,generation,adapter,member,route,elapsed_ms,input_tokens,output_tokens,cost,step_trace,command_trace)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![claim.task,claim.generation,claim.assignment.agent.adapter,claim.assignment.name,
            model,started.elapsed().as_millis() as i64,usage.input,usage.output,usage.cost,
            usage.detail.map(|steps|json!(steps).to_string()),commands],
    )?;
    append(
        &tx,
        "worker.measured",
        json!({
            "job":claim.task,"generation":claim.generation,"steps":usage.steps,"tool_calls":usage.tools,
            "cache_read_tokens":usage.cache_read,"cache_write_tokens":usage.cache_write
        }),
    )?;
    tx.commit()?;
    jobs::finish(
        &mut db,
        &project.team,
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
