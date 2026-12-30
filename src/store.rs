use std::{collections::BTreeMap, fs, io::ErrorKind, path::Path, time::Duration};

use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Row, Transaction, TransactionBehavior, params,
};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{Error, assignment::Step, events::append, project::Project};

const DATABASE: &str = "state.db";
const SCHEMA: &str = include_str!("schema.sql");

pub fn exists(project: &Project) -> Result<bool, Error> {
    match project.state.join(DATABASE).symlink_metadata() {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn connect(path: &Path, flags: OpenFlags) -> Result<Connection, Error> {
    let conn = Connection::open_with_flags(path, flags)?;
    conn.busy_timeout(Duration::from_secs(3))?;
    conn.pragma_update(None, "foreign_keys", true)?;
    Ok(conn)
}

pub const VERSION: i64 = 20;

fn validate(conn: &Connection, expected: i64) -> Result<(), Error> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version == expected
        && conn.query_row(
            "SELECT count(*)=27 FROM sqlite_schema WHERE (type='table' AND name IN ('waits','receipts',
            'supervisor','jobs','runs','events','decisions','threads','participants','posts',
            'dependencies','schedules','records','discussions','preferences','cooldowns',
            'routes','agent_sessions','observations','series','cycles','cycle_reports'))
            OR (type='view' AND name IN ('eligible_jobs','cycle_jobs','cycle_budget'))
            OR (type='trigger' AND name='mark_requeue')
            OR (type='index' AND name='pending_question')",
            [],
            |r| r.get::<_, bool>(0),
        )?
    {
        return Ok(());
    }
    if version == 19 && expected == VERSION {
        return Err(Error::new(
            "unsupported_schema",
            "Version 19: stop with the old binary, back up the state, then run noxlet init --upgrade from the company root.",
        ));
    }
    Err(Error::new(
        "unsupported_schema",
        format!(
            "Unsupported or incomplete database (version {version}). Keep this database and choose a fresh NOXLET_HOME."
        ),
    ))
}
pub fn stopped(project: &Project) -> Result<std::fs::File, Error> {
    let lock = std::fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(project.state.join("supervisor.lock"))?;
    lock.try_lock()
        .map_err(|_| Error::new("supervisor_active", "Stop the supervisor first"))?;
    Ok(lock)
}
pub fn initialize(project: &Project) -> Result<(), Error> {
    let _lock = stopped(project)?;
    ensure_queue(project)
}
// Old supervisors ignore workspace and timeout metadata. Fence them out
// before admitting any new assignments, without rewriting the existing queue.
pub fn upgrade(project: &Project) -> Result<bool, Error> {
    if !exists(project)? {
        return Err(Error::new(
            "upgrade_conflict",
            "No existing queue to upgrade",
        ));
    }
    let _lock = stopped(project)?;
    let mut db = connect(
        &project.state.join(DATABASE),
        OpenFlags::SQLITE_OPEN_READ_WRITE,
    )?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current = tx.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? == VERSION;
    validate(&tx, if current { VERSION } else { 19 })?;
    // Versions 19 and 20 have identical DDL. Names alone cannot detect missing columns.
    let definitions = |db: &Connection| {
        db.prepare("SELECT sql FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%' ORDER BY name")?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()
    };
    let expected = Connection::open_in_memory()?;
    expected.execute_batch(SCHEMA)?;
    if definitions(&tx)? != definitions(&expected)? {
        return Err(Error::new(
            "unsupported_schema",
            "Expected an intact Noxlet queue",
        ));
    }
    let safe:bool=tx.query_row("SELECT state='stopped' AND owner IS NULL
        AND NOT EXISTS(SELECT 1 FROM jobs WHERE state IN ('running','needs_reconciliation'))
        AND NOT EXISTS(SELECT 1 FROM runs WHERE state IN ('launching','running','needs_reconciliation')) FROM supervisor",[],|r|r.get(0))?;
    if !safe {
        return Err(Error::new(
            "upgrade_conflict",
            "Stop and reconcile all prior attempts with the previous executable first",
        ));
    }
    if tx.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? != "ok"
        || tx.prepare("PRAGMA foreign_key_check")?.exists([])?
    {
        return Err(Error::new(
            "upgrade_conflict",
            "Queue integrity check failed",
        ));
    }
    if current {
        return Ok(false);
    }
    let mut stmt = tx.prepare("SELECT assignment FROM jobs")?;
    for step in stmt.query_map([], |r| r.get::<_, Step>(0))? {
        let step = step?;
        if step.workspace.is_some() || step.agent.timeout_seconds.is_some() {
            return Err(Error::new(
                "upgrade_conflict",
                "Unexpected execution settings in version 19",
            ));
        }
    }
    drop(stmt);
    tx.pragma_update(None, "user_version", VERSION)?;
    tx.commit()?;
    Ok(true)
}
fn open(project: &Project, flags: OpenFlags) -> Result<Connection, Error> {
    let conn = connect(&project.state.join(DATABASE), flags)?;
    validate(&conn, VERSION)?;
    Ok(conn)
}
pub fn reader(project: &Project) -> Result<Connection, Error> {
    if exists(project)? {
        return open(project, OpenFlags::SQLITE_OPEN_READ_ONLY);
    }
    let conn = connect(
        Path::new(":memory:"),
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )?;
    conn.execute_batch(SCHEMA)?;
    conn.pragma_update(None, "query_only", true)?;
    Ok(conn)
}

pub fn writer(project: &Project) -> Result<Connection, Error> {
    open(project, OpenFlags::SQLITE_OPEN_READ_WRITE)
}

pub fn ensure_queue(project: &Project) -> Result<(), Error> {
    write(project, |_| Ok(()))
}

// Only database effects belong here. A competing first client may publish its
// queue first; in that case discard our private copy and apply to the winner.
pub fn write<T>(
    project: &Project,
    apply: impl Fn(&Transaction<'_>) -> Result<T, Error>,
) -> Result<T, Error> {
    if !exists(project)? {
        fs::create_dir_all(&project.state)?;
        let staging = tempfile::NamedTempFile::new_in(&project.state)?.into_temp_path();
        let mut conn = connect(&staging, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(SCHEMA)?;
        let result = apply(&tx)?;
        tx.commit()?;
        drop(conn);
        match staging.persist_noclobber(project.state.join(DATABASE)) {
            Ok(()) => return Ok(result),
            Err(e) if e.error.kind() == ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.error.into()),
        }
    }
    let mut conn = writer(project)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let result = apply(&tx)?;
    tx.commit()?;
    Ok(result)
}

#[derive(Serialize)]
pub struct Task {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub member: Option<String>,
    pub generation: i64,
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub assignment: Step,
    pub thread: String,
    pub every_minutes: Option<i64>,
    pub blocked_by: Vec<String>,
}
fn read_task(row: &Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        replacement: row.get(13)?,
        resolution: row.get(14)?,
        id: format!("t{}", row.get::<_, i64>(0)?),
        title: row.get(1)?,
        body: row.get(12)?,
        state: row.get(2)?,
        evidence: row.get(3)?,
        error: row.get(4)?,
        assignment: row.get(5)?,
        thread: format!("th{}", row.get::<_, i64>(6)?),
        member: row.get(7)?,
        generation: row.get(8)?,
        parent: row.get::<_, Option<i64>>(9)?.map(|t| format!("t{t}")),
        blocked_by: serde_json::from_str(&row.get::<_, String>(10)?)
            .map_err(|_| rusqlite::Error::InvalidQuery)?,
        every_minutes: row.get(11)?,
    })
}
const TASKS:&str="SELECT j.id,j.title,j.state,j.evidence,j.error,j.assignment,j.thread,j.member,j.generation,j.parent,
  (SELECT json_group_array((CASE WHEN w.delivery IS NULL THEN 't' ELSE 'x' END)||w.id ORDER BY w.id) FROM waits JOIN jobs w ON w.id=target WHERE task=j.id),s.minutes,j.body";
const TASK_ROWS: &str = "FROM jobs j LEFT JOIN schedules s ON s.original=j.id";

pub struct Intake<'a> {
    pub workspace: Option<&'a Path>,
    pub body: Option<String>,
    pub every: Option<u32>,
    pub after: &'a [String],
    pub approval: bool,
}
pub fn enqueue(
    project: &Project,
    title: &str,
    to: Option<&str>,
    skill: Option<&str>,
    thread: Option<&str>,
    options: Intake<'_>,
) -> Result<Task, Error> {
    crate::member::check_text("title", title, 2048, false)?;
    if let Some(body) = &options.body {
        crate::member::check_text("body", body, 32768, true)?;
    }
    let mut step = project.team.recipient(to)?;
    if let Some(path) = options.workspace {
        if step.agent.tools == crate::team::Tools::None {
            return Err(Error::new(
                "invalid_workspace",
                "Text-only workers cannot use a project workspace",
            ));
        }
        step.workspace = Some(crate::assignment::Workspace::select(project, path)?);
    }
    if options.after.len() > 8 {
        return Err(Error::new(
            "invalid_dependency",
            "At most eight prerequisites",
        ));
    }
    if let Some(name) = skill {
        crate::skills::activate(project, &mut step, name)?;
    }
    write(project, |tx| {
        let th = match thread {
            Some(id) => crate::conversation::thread_id(tx, id)?,
            None => crate::conversation::create(tx, title)?,
        };
        let id = insert_task(tx, &project.team, title, options.body.as_deref(), &step, th)?;
        for dep in options.after {
            if tx.execute(
                "INSERT OR IGNORE INTO dependencies SELECT ?1,id FROM jobs
             WHERE 't'||id=?2 AND id<?1 AND delivery IS NULL",
                params![id, dep],
            )? != 1
            {
                return Err(Error::new(
                    "invalid_dependency",
                    format!("Expected a distinct earlier task: {dep}"),
                ));
            }
        }
        if options.approval {
            let instruction: String =
                tx.query_row("SELECT instruction FROM jobs WHERE id=?1", [id], |r| {
                    r.get(0)
                })?;
            let title = instruction.as_str();
            tx.execute("UPDATE jobs SET approval=1 WHERE id=?1", [id])?;
            tx.execute("INSERT INTO runs(task,generation,revision,route,state,member) VALUES(?1,0,?2,'','waiting',?3)",params![id,crate::decisions::revision(title),step.name])?;
            crate::decisions::approval(tx, id, 0, title)?;
        }
        if let Some(interval) = options.every {
            tx.execute(
                "INSERT INTO schedules VALUES(?1,?1,?2,unixepoch()+?2*60)",
                params![id, interval],
            )?;
        }
        let mut task = tx.query_row(
            &format!("{TASKS},NULL,NULL {TASK_ROWS} WHERE j.id=?1"),
            [id],
            read_task,
        )?;
        task.blocked_by.extend(blockers(tx, &task.id)?);
        Ok(task)
    })
}
pub(crate) fn insert_task(
    tx: &rusqlite::Transaction<'_>,
    team: &crate::team::Team,
    title: &str,
    body: Option<&str>,
    step: &Step,
    th: i64,
) -> Result<i64, Error> {
    tx.execute(
        "INSERT INTO jobs(title,assignment,thread,max_runs,max_depth,body) VALUES(?1,?2,?3,?4,?5,?6)",
        params![title, step, th, team.max_runs, team.max_depth,body],
    )?;
    let id = tx.last_insert_rowid();
    crate::conversation::join(tx, th, &step.name)?;
    append(
        tx,
        "task.queued",
        json!({"task_id":format!("t{id}"),"member":step.name,"thread":format!("th{th}")}),
    )?;
    Ok(id)
}
pub fn wake_due(tx: &rusqlite::Transaction<'_>, team: &crate::team::Team) -> Result<(), Error> {
    let due=tx.query_row(
        "SELECT s.original,j.title,j.assignment,j.thread,j.body FROM schedules s JOIN jobs j ON j.id=s.last
         WHERE s.due<=unixepoch() AND j.state='done' ORDER BY s.due LIMIT 1",
        [],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,Step>(2)?,r.get::<_,i64>(3)?,r.get::<_,Option<String>>(4)?)),
    ).optional()?;
    if let Some((original, title, step, thread, body)) = due {
        let id = insert_task(tx, team, &title, body.as_deref(), &step, thread)?;
        tx.execute(
            "UPDATE schedules SET last=?2,due=unixepoch()+60*minutes WHERE original=?1",
            [original, id],
        )?;
    }
    Ok(())
}
pub fn unschedule(project: &Project, id: &str) -> Result<Value, Error> {
    write(project, |tx| {
        if tx.execute("DELETE FROM schedules WHERE 't'||original=?1", [id])? != 1 {
            return Err(Error::new(
                "unknown_schedule",
                "Use the original scheduled task ID",
            ));
        }
        let result = json!({"task_id":id,"scheduled":false});
        append(tx, "task.unscheduled", result.clone())?;
        Ok(result)
    })
}
pub fn backlog(conn: &Connection) -> Result<Vec<Task>, Error> {
    visible_tasks(conn, None, None)
}
pub fn visible_tasks(
    conn: &Connection,
    caller: Option<i64>,
    id: Option<&str>,
) -> Result<Vec<Task>, Error> {
    let mut stmt = conn.prepare(&format!("{TASKS},r.replacement,r.resolution {TASK_ROWS}
        LEFT JOIN ({}) r ON r.id=j.id AND (?1 IS NULL OR j.parent=?1)
        WHERE j.delivery IS NULL AND (?1 IS NULL OR j.id=?1 OR j.parent=?1 OR j.id IN (SELECT prerequisite FROM dependencies WHERE task=?1))
        AND (?2 IS NULL OR 't'||j.id=?2) ORDER BY j.id",crate::recovery::RESOLVED_FAILURES))?;
    let mut tasks = stmt
        .query_map(params![caller, id], read_task)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for task in &mut tasks {
        task.blocked_by.extend(blockers(conn, &task.id)?);
    }
    Ok(tasks)
}
pub fn prerequisites(db: &Connection, id: &str) -> Result<Vec<String>, Error> {
    let mut stmt = db.prepare(
        "SELECT 't'||prerequisite FROM dependencies WHERE 't'||task=?1 ORDER BY prerequisite",
    )?;
    Ok(stmt
        .query_map([id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
fn blockers(db: &Connection, id: &str) -> Result<Vec<String>, Error> {
    let mut stmt=db.prepare("SELECT 't'||j.id FROM dependencies d JOIN jobs j ON j.id=d.prerequisite WHERE 't'||d.task=?1 AND j.state<>'done' ORDER BY j.id")?;
    Ok(stmt
        .query_map([id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
fn summarize(mut row: Value, runs: &[&Value]) -> Value {
    row["runs"] = json!(runs.len());
    for key in [
        "elapsed_ms",
        "input_tokens",
        "output_tokens",
        "cost",
        "steps",
        "tool_calls",
        "cache_read_tokens",
        "cache_write_tokens",
        "prompt_bytes",
    ] {
        let mut values = runs.iter().map(|a| &a[key]).filter(|v| !v.is_null());
        let measured = values.clone().count();
        let known = if measured == 0 {
            Value::Null
        } else if key == "cost" {
            json!(values.filter_map(Value::as_f64).sum::<f64>())
        } else {
            json!(values.try_fold(0i64, |sum, v| sum.checked_add(v.as_i64()?)))
        };
        row["measured_runs"][key] = json!(measured);
        row["known"][key] = known.clone();
        row[key] = if measured == runs.len() {
            known
        } else {
            Value::Null
        };
    }
    row
}

pub fn usage(attempts: &[Value]) -> (Vec<Value>, Vec<Value>) {
    let mut members = BTreeMap::new();
    let mut requests = BTreeMap::new();
    for a in attempts.iter().filter(|a| a["launch_acknowledged"] == true) {
        let field = |key: &str| a[key].as_str().unwrap();
        let route = (field("member"), field("route"), field("adapter"));
        members.entry(route).or_insert_with(Vec::new).push(a);
        let root = field("root");
        requests
            .entry((root.len(), root))
            .or_insert_with(Vec::new)
            .push(a);
    }
    let members = members
        .into_iter()
        .map(|((member, route, adapter), runs)| {
            let (model, effort) = route
                .split_once('#')
                .map_or((route, None), |(m, e)| (m, Some(e)));
            summarize(
                json!({"member":member,"adapter":adapter,"model":model,"effort":effort}),
                &runs,
            )
        })
        .collect();
    let requests = requests
        .into_iter()
        .map(|((_, root), runs)| summarize(json!({"root":root}), &runs))
        .collect();
    (members, requests)
}

pub fn attempts(db: &Connection, live: bool) -> Result<Vec<Value>, Error> {
    // The runtime records failure codes on terminal events, not on runs. Never
    // borrow a job's current error for an earlier generation.
    let mut stmt = db.prepare(
        "WITH details AS (
           SELECT coalesce(data->>'task_id',data->>'delivery_id') AS job,
                  data->>'generation' AS generation, max(data->>'error') AS error,
                  max(data->>'prompt_bytes') AS bytes, max(data->>'resumed') AS resumed,
                  max(data->>'steps') AS steps,max(data->>'tool_calls') AS tool_calls,
                  max(data->>'cache_read_tokens') AS cache_read,max(data->>'cache_write_tokens') AS cache_write,
                  max(data->>'timeout_seconds') AS timeout_seconds
           FROM events WHERE type IN ('worker.started','worker.measured','task.failed','delivery.failed',
               'task.interrupted','delivery.interrupted','task.needs_reconciliation','delivery.needs_reconciliation')
           GROUP BY 1,2
         )
         SELECT (CASE WHEN root.delivery IS NULL THEN 't' ELSE 'x' END)||root.id,
                (CASE WHEN j.delivery IS NULL THEN 't' ELSE 'x' END)||j.id AS job_id,
                r.generation,r.member,r.state,r.route,j.assignment->>'adapter',r.pid IS NOT NULL,
                d.error,d.bytes,d.resumed,o.elapsed_ms,o.input_tokens,o.output_tokens,o.cost,
                d.steps,d.tool_calls,d.cache_read,d.cache_write,d.timeout_seconds,'c'||c.series
         FROM runs r JOIN jobs j ON j.id=r.task JOIN jobs root ON root.id=coalesce(j.root,j.id)
         LEFT JOIN cycles c ON c.root=root.id
         LEFT JOIN observations o ON o.task=r.task AND o.generation=r.generation
         LEFT JOIN details d ON d.job=job_id AND d.generation=r.generation
         WHERE r.generation>0 ORDER BY r.task,r.generation")?;
    let rows = stmt.query_map([], |r| {
        let mut state: String = r.get(4)?;
        if !live && matches!(state.as_str(), "running" | "launching") {
            state = "needs_reconciliation".into();
        }
        Ok(json!({
            "root":r.get::<_,String>(0)?,"job":r.get::<_,String>(1)?,"generation":r.get::<_,i64>(2)?,
            "member":r.get::<_,String>(3)?,"state":state,"route":r.get::<_,String>(5)?,
            "adapter":r.get::<_,String>(6)?,"launch_acknowledged":r.get::<_,bool>(7)?,
            "error":r.get::<_,Option<String>>(8)?,"prompt_bytes":r.get::<_,Option<i64>>(9)?,
            "resumed":r.get::<_,Option<bool>>(10)?,"elapsed_ms":r.get::<_,Option<i64>>(11)?,
            "input_tokens":r.get::<_,Option<i64>>(12)?,"output_tokens":r.get::<_,Option<i64>>(13)?,
            "cost":r.get::<_,Option<f64>>(14)?,"steps":r.get::<_,Option<i64>>(15)?,
            "tool_calls":r.get::<_,Option<i64>>(16)?,"cache_read_tokens":r.get::<_,Option<i64>>(17)?,
            "cache_write_tokens":r.get::<_,Option<i64>>(18)?,"timeout_seconds":r.get::<_,Option<i64>>(19)?,"series":r.get::<_,Option<String>>(20)?
        }))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn attention(db: &Connection, attempts: &[Value], live: bool) -> Result<Vec<Value>, Error> {
    let mut items = Vec::new();
    for a in attempts {
        if matches!(
            a["state"].as_str(),
            Some("failed" | "interrupted" | "needs_reconciliation")
        ) {
            let class = a["error"]
                .as_str()
                .map(crate::recovery::class)
                .unwrap_or("uncertain");
            let mut item = json!({"root":a["root"],"job":a["job"],"member":a["member"],"failure_class":class,
                "generation":a["generation"],"state":a["state"],"error":a["error"]});
            if let Some((replacement,record,revision))=db.query_row("SELECT data->>'replacement',data->>'record',data->>'inspected_revision' FROM events WHERE type='cycle.resolved' AND data->>'task_id'=?1 AND data->>'generation'=?2",
                params![a["job"].as_str(),a["generation"].as_i64()],|r|Ok((r.get::<_,Option<String>>(0)?,r.get::<_,String>(1)?,r.get::<_,Option<String>>(2)?))).optional()? {
                item["replacement"]=json!(replacement);
                item["resolution"]=json!(record);
                if let Some(revision)=revision {item["inspected_revision"]=json!(revision);}
            }
            items.push(item);
        }
    }
    // A queued retry or a refusal before claim has no run of its own yet.
    let mut stmt = db.prepare(
        "SELECT (CASE WHEN root.delivery IS NULL THEN 't' ELSE 'x' END)||root.id,
                (CASE WHEN j.delivery IS NULL THEN 't' ELSE 'x' END)||j.id,j.member,j.state,j.error
         FROM jobs j JOIN jobs root ON root.id=coalesce(j.root,j.id)
         LEFT JOIN runs r ON r.task=j.id AND r.generation=j.generation
         WHERE (j.state='failed' AND (r.state IS NOT 'failed' OR j.retry_base=j.generation)) OR
               (j.root IS NOT NULL AND (j.state IN ('queued','waiting','blocked') OR (?1 AND j.state='running')))
         ORDER BY j.id",
    )?;
    let rows = stmt.query_map([live], |r| {
        Ok(json!({
            "root":r.get::<_,String>(0)?,"job":r.get::<_,String>(1)?,"member":r.get::<_,String>(2)?,
            "state":r.get::<_,String>(3)?,"error":r.get::<_,Option<String>>(4)?,"generation":null
        }))
    })?;
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn report(project: &Project) -> Result<Value, Error> {
    let mut db = reader(project)?;
    let tx = db.transaction()?;
    let owner = tx.query_row("SELECT owner FROM supervisor", [], |r| r.get(0))?;
    let live = crate::supervisor::occupied(project, owner)?;
    let tasks=backlog(&tx)?.into_iter().map(|t|{
        let state=if !live && t.state=="running"{"needs_reconciliation"}else{&t.state};

        json!({
            "id":t.id,"title":t.title,"state":state,"generation":t.generation,"parent":t.parent,"blocked_by":t.blocked_by,
            "member":t.member,"thread":t.thread,"error":t.error,"result":t.evidence,
        })
    }).collect::<Vec<_>>();
    let attempts = attempts(&tx, live)?;
    let attention = attention(&tx, &attempts, live)?;
    let (usage, requests) = usage(&attempts);
    let outside = attempts.iter().filter(|a| a["series"].is_null()).count();
    Ok(
        json!({"project_id":project.id,"tasks":tasks,"usage":usage,"requests":requests,"attempts":attempts,"attention":attention,"outside_series":outside}),
    )
}

pub fn recover(
    project: &Project,
    id: &str,
    generation: Option<i64>,
    confirmed: bool,
    synthesis: bool,
) -> Result<Value, Error> {
    if !exists(project)? {
        return Err(Error::new("retry_conflict", "No work has been queued"));
    }
    let _lock = stopped(project)?;
    let mut db = writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let conflict = || Error::new("retry_conflict", "Check job state and attempt generation");
    let (task,attempt,state)=tx.query_row(
        "SELECT id,generation,state FROM jobs WHERE (CASE WHEN delivery IS NULL THEN 't' ELSE 'x' END)||id=?1",[id],
        |r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?))
    ).optional()?.ok_or_else(conflict)?;
    let next = if let Some(expected) = generation {
        if !confirmed {
            return Err(Error::new(
                "confirmation_required",
                "Verify the process and its effects have stopped first",
            ));
        }
        if expected != attempt || !matches!(state.as_str(), "running" | "needs_reconciliation") {
            return Err(conflict());
        }
        if tx.execute(
            "UPDATE runs SET state='interrupted',intent=NULL WHERE task=?1 AND generation=?2 AND state IN ('running','launching','needs_reconciliation')",
            params![task, attempt],
        )? != 1 {return Err(conflict());}
        "interrupted"
    } else {
        if !matches!(state.as_str(), "failed" | "interrupted") {
            return Err(conflict());
        }
        crate::cycle::allow(&tx, task)?;
        if crate::recovery::holds(&tx)?.iter().any(|h| h["job"] == id) {
            return Err(Error::new(
                "inspection_required",
                format!(
                    "Verify termination and effects, then use noxlet task inspect {id} --generation {attempt} --reason ... before retry"
                ),
            ));
        }
        // A linked replacement owns any further work. Never queue both sides of the link.
        if tx.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE type IN ('recovery.replaced','cycle.resolved')
            AND data->>'task_id'=?1 AND data->>'generation'=?2)",params![id,attempt],|r|r.get::<_,bool>(0))? {
            return Err(conflict());
        }
        if crate::collaboration::remaining(&tx, task, &project.team)? <= 0 {
            return Err(Error::new(
                "run_limit",
                "The request has no remaining calls",
            ));
        }
        if synthesis
            && !tx.query_row(
                "SELECT delivery IS NULL AND error='invalid_result' FROM jobs WHERE id=?1",
                [task],
                |r| r.get::<_, bool>(0),
            )?
        {
            return Err(Error::new(
                "retry_conflict",
                "Synthesis requires a failed final result",
            ));
        }
        tx.execute("UPDATE jobs SET synthesis=?2,retry_base=CASE WHEN ?2 THEN retry_base ELSE generation END WHERE id=?1", params![task,synthesis])?;
        "queued"
    };
    tx.execute(
        "UPDATE jobs SET state=?2,error=NULL,evidence=NULL WHERE id=?1",
        params![task, next],
    )?;
    if next == "interrupted" {
        crate::collaboration::wake(&tx, task)?;
    }
    crate::events::append(
        &tx,
        &format!("task.{next}"),
        json!({"task_id":id,"generation":attempt,"operator":true}),
    )?;
    crate::cycle::settled(&tx, task)?;
    tx.commit()?;
    Ok(json!({"task_id":id,"state":next}))
}
