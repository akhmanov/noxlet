use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, TransactionBehavior, params};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{Error, assignment::Step, events::append, project::Project};

fn connect(project: &Project, flags: OpenFlags) -> Result<Connection, Error> {
    let db = project.state.join("state.db");
    if !flags.contains(OpenFlags::SQLITE_OPEN_CREATE) && !db.try_exists()? {
        return Err(Error::new(
            "project_not_initialized",
            "Run `noxlet init` in the project root first.",
        ));
    }
    let conn = Connection::open_with_flags(db, flags)?;
    conn.busy_timeout(Duration::from_secs(3))?;
    conn.pragma_update(None, "foreign_keys", true)?;
    Ok(conn)
}

fn validate(conn: &Connection, initialize: bool) -> Result<(), Error> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version == 16 {
        return Ok(());
    }
    if initialize
        && version == 0
        && !conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |r| {
            r.get::<_, bool>(0)
        })?
    {
        conn.execute_batch(include_str!("schema.sql"))?;
        return Ok(());
    }
    Err(Error::new(
        "unsupported_schema",
        format!(
            "Unsupported database version {version}. Keep this database and choose a fresh NOXLET_HOME for `noxlet init`."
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
    let mut conn = connect(
        project,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    validate(&tx, true)?;
    tx.commit()?;
    Ok(())
}
fn open(project: &Project, flags: OpenFlags) -> Result<Connection, Error> {
    let conn = connect(project, flags)?;
    validate(&conn, false)?;
    Ok(conn)
}
pub fn reader(project: &Project) -> Result<Connection, Error> {
    open(project, OpenFlags::SQLITE_OPEN_READ_ONLY)
}

pub fn writer(project: &Project) -> Result<Connection, Error> {
    open(project, OpenFlags::SQLITE_OPEN_READ_WRITE)
}

#[derive(Serialize)]
pub struct Task {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub member: Option<String>,
    pub generation: i64,
    pub id: String,
    pub title: String,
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
        id: format!("t{}", row.get::<_, i64>(0)?),
        title: row.get(1)?,
        state: row.get(2)?,
        evidence: row.get(3)?,
        error: row.get(4)?,
        assignment: row.get(5)?,
        thread: format!("th{}", row.get::<_, i64>(6)?),
        member: row.get(7)?,
        generation: row.get(8)?,
        parent: row.get::<_, Option<i64>>(9)?.map(|t| format!("t{t}")),
        blocked_by: row.get::<_, Option<String>>(10)?.into_iter().collect(),
        every_minutes: row.get(11)?,
    })
}
const TASKS:&str="SELECT j.id,j.title,j.state,j.evidence,j.error,j.assignment,j.thread,j.member,j.generation,j.parent,
 (SELECT (CASE WHEN delivery IS NULL THEN 't' ELSE 'x' END)||id FROM jobs WHERE id=j.waiting_for),s.minutes
 FROM jobs j LEFT JOIN schedules s ON s.original=j.id WHERE j.delivery IS NULL";

pub struct Intake<'a> {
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
    if title.trim().is_empty() || title.len() > 8192 || title.contains(char::is_control) {
        return Err(Error::new(
            "invalid_title",
            "Use a single line of up to 8192 bytes",
        ));
    }
    let mut step = project.team.recipient(to)?;
    if options.after.len() > 8 {
        return Err(Error::new(
            "invalid_dependency",
            "At most eight prerequisites",
        ));
    }
    if let Some(name) = skill {
        crate::skills::activate(project, &mut step, name)?;
    }
    let mut db = writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let th = match thread {
        Some(id) => crate::conversation::thread_id(&tx, id)?,
        None => crate::conversation::create(&tx, title)?,
    };
    let id = insert_task(&tx, &project.team, title, &step, th)?;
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
        tx.execute("UPDATE jobs SET approval=1 WHERE id=?1", [id])?;
        tx.execute("INSERT INTO runs(task,generation,revision,route,state,member) VALUES(?1,0,?2,'','waiting',?3)",params![id,crate::decisions::revision(title),step.name])?;
        crate::decisions::approval(&tx, id, 0, title)?;
    }
    if let Some(interval) = options.every {
        tx.execute(
            "INSERT INTO schedules VALUES(?1,?1,?2,unixepoch()+?2*60)",
            params![id, interval],
        )?;
    }
    let mut task = tx.query_row(&format!("{TASKS} AND j.id=?1"), [id], read_task)?;
    task.blocked_by.extend(blockers(&tx, &task.id)?);
    tx.commit()?;
    Ok(task)
}
fn insert_task(
    tx: &rusqlite::Transaction<'_>,
    team: &crate::team::Team,
    title: &str,
    step: &Step,
    th: i64,
) -> Result<i64, Error> {
    tx.execute(
        "INSERT INTO jobs(title,assignment,thread,max_runs,max_depth) VALUES(?1,?2,?3,?4,?5)",
        params![title, step, th, team.max_runs, team.max_depth],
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
        "SELECT s.original,j.title,j.assignment,j.thread FROM schedules s JOIN jobs j ON j.id=s.last
         WHERE s.due<=unixepoch() AND j.state='done' ORDER BY s.due LIMIT 1",
        [],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,Step>(2)?,r.get::<_,i64>(3)?)),
    ).optional()?;
    if let Some((original, title, step, thread)) = due {
        let id = insert_task(tx, team, &title, &step, thread)?;
        tx.execute(
            "UPDATE schedules SET last=?2,due=unixepoch()+60*minutes WHERE original=?1",
            [original, id],
        )?;
    }
    Ok(())
}
pub fn unschedule(project: &Project, id: &str) -> Result<Value, Error> {
    let mut db = writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if tx.execute("DELETE FROM schedules WHERE 't'||original=?1", [id])? != 1 {
        return Err(Error::new(
            "unknown_schedule",
            "Use the original scheduled task ID",
        ));
    }
    let result = json!({"task_id":id,"scheduled":false});
    append(&tx, "task.unscheduled", result.clone())?;
    tx.commit()?;
    Ok(result)
}
pub fn backlog(conn: &Connection) -> Result<Vec<Task>, Error> {
    let mut stmt = conn.prepare(&format!("{TASKS} ORDER BY j.id"))?;
    let mut tasks = stmt
        .query_map([], read_task)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for task in &mut tasks {
        task.blocked_by.extend(blockers(conn, &task.id)?);
    }
    Ok(tasks)
}
fn blockers(db: &Connection, id: &str) -> Result<Vec<String>, Error> {
    let mut stmt=db.prepare("SELECT 't'||j.id FROM dependencies d JOIN jobs j ON j.id=d.prerequisite WHERE 't'||d.task=?1 AND j.state<>'done' ORDER BY j.id")?;
    Ok(stmt
        .query_map([id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
pub fn usage(db: &Connection) -> Result<Vec<Value>, Error> {
    let mut stmt = db.prepare(
        "SELECT member,route,count(*),sum(elapsed_ms),
        CASE WHEN count(input_tokens)=count(*) THEN sum(input_tokens) END,
        CASE WHEN count(output_tokens)=count(*) THEN sum(output_tokens) END,
        CASE WHEN count(cost)=count(*) THEN sum(cost) END,adapter
        FROM observations GROUP BY member,route,adapter ORDER BY member,route,adapter",
    )?;
    let rows = stmt.query_map([], |r| {
        let route = r.get::<_, String>(1)?;
        let (model, effort) = route
            .split_once('#')
            .map_or((route.as_str(), None), |(m, e)| (m, Some(e)));
        Ok(json!({
            "member":r.get::<_,String>(0)?,"adapter":r.get::<_,String>(7)?,"model":model,"effort":effort,
            "runs":r.get::<_,i64>(2)?,"elapsed_ms":r.get::<_,i64>(3)?,
            "input_tokens":r.get::<_,Option<i64>>(4)?,"output_tokens":r.get::<_,Option<i64>>(5)?,
            "cost":r.get::<_,Option<f64>>(6)?
        }))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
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
    Ok(json!({"project_id":project.id,"tasks":tasks,"usage":usage(&tx)?}))
}

pub fn recover(
    project: &Project,
    id: &str,
    generation: Option<i64>,
    confirmed: bool,
) -> Result<Value, Error> {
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
            "UPDATE runs SET state='interrupted' WHERE task=?1 AND generation=?2 AND state IN ('running','launching','needs_reconciliation')",
            params![task, attempt],
        )? != 1 {return Err(conflict());}
        "interrupted"
    } else {
        if !matches!(state.as_str(), "failed" | "interrupted") {
            return Err(conflict());
        }
        if crate::collaboration::remaining(&tx, task, &project.team)? <= 0 {
            return Err(Error::new(
                "run_limit",
                "The request has no remaining calls",
            ));
        }
        tx.execute("UPDATE jobs SET retry_base=generation WHERE id=?1", [task])?;
        "queued"
    };
    tx.execute(
        "UPDATE jobs SET state=?2,error=NULL WHERE id=?1",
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
    tx.commit()?;
    Ok(json!({"task_id":id,"state":next}))
}
