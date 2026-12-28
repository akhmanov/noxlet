use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, TransactionBehavior, params};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{Error, project::Project, workflow::Workflow};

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
    if version == 13 {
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
    pub generation: i64,
    pub id: String,
    pub title: String,
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow: Option<Workflow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptance: Option<String>,
    pub depends_on: Vec<String>,
    pub blocked_by: Vec<String>,
}

fn read_task(row: &Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        generation: row.get(8)?,
        id: format!("t{}", row.get::<_, i64>(0)?),
        title: row.get(1)?,
        state: row.get(2)?,
        evidence: row.get(3)?,
        error: row.get(4)?,
        workflow: row.get(5)?,
        goal_id: row.get::<_, Option<i64>>(6)?.map(|id| format!("g{id}")),
        acceptance: row.get(7)?,
        depends_on: vec![],
        blocked_by: vec![],
    })
}

pub fn enqueue(
    project: &Project,
    title: &str,
    name: Option<&str>,
    role: Option<&str>,
    agent: Option<&str>,
) -> Result<Task, Error> {
    if title.trim().is_empty() || title.contains(char::is_control) {
        return Err(Error::new(
            "invalid_title",
            "Use a nonempty title without control characters",
        ));
    }
    let workflow = if let Some(id) = agent {
        let team = &project.team;
        Some(Workflow::assigned(id, title, vec![team.step(id)?]))
    } else {
        match role {
            Some(id) => Some(Workflow::assigned(
                id,
                title,
                vec![
                    project
                        .team
                        .roles
                        .get(id)
                        .ok_or_else(|| Error::new("invalid_role", "Unknown YAML role"))?
                        .step(id, true),
                ],
            )),
            None => name
                .map(|name| Workflow::select(project, name, title))
                .transpose()?,
        }
    };
    let mut conn = writer(project)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let task = tx.query_row(
        "INSERT INTO tasks(title, state, workflow) VALUES (?1, 'queued',?2) RETURNING id, title, state, evidence, error, workflow, goal,acceptance,generation",
        rusqlite::params![title,workflow],
        read_task,
    )?;
    crate::events::append(&tx, "task.queued", json!({"task_id": task.id}))?;
    tx.commit()?;
    Ok(task)
}

pub fn backlog(conn: &Connection) -> Result<Vec<Task>, Error> {
    let mut stmt = conn.prepare(
        "SELECT id, title, state, evidence, error, workflow, goal,acceptance,generation FROM tasks ORDER BY id",
    )?;
    let mut tasks = stmt
        .query_map([], read_task)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut deps=conn.prepare("SELECT p.id,p.state FROM dependencies d JOIN tasks p ON d.prerequisite=p.id WHERE d.task=?1 ORDER BY p.id")?;
    for task in tasks.iter_mut().filter(|t| t.goal_id.is_some()) {
        let mut rows = deps.query([&task.id[1..]])?;
        while let Some(row) = rows.next()? {
            let id = format!("t{}", row.get::<_, i64>(0)?);
            if row.get::<_, String>(1)? != "done" {
                task.blocked_by.push(id.clone());
            }
            task.depends_on.push(id);
        }
    }
    Ok(tasks)
}
pub fn usage(db: &Connection) -> Result<Vec<Value>, Error> {
    let mut stmt = db.prepare(
        "SELECT role,route,count(*),sum(elapsed_ms),
        CASE WHEN count(input_tokens)=count(*) THEN sum(input_tokens) END,
        CASE WHEN count(output_tokens)=count(*) THEN sum(output_tokens) END,
        CASE WHEN count(cost)=count(*) THEN sum(cost) END
        FROM observations GROUP BY role,route ORDER BY role,route",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({
            "role":r.get::<_,String>(0)?,"model":r.get::<_,String>(1)?,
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
        let flow=t.workflow.as_ref();
        json!({
            "id":t.id,"title":t.title,"state":state,"generation":t.generation,
            "goal_id":t.goal_id,"acceptance":t.acceptance,"error":t.error,"result":t.evidence,
            "outputs":flow.map(|f|&f.outputs),"workflow":flow.map(|f|&f.name),"step":flow.map(|f|&f.step)
        })
    }).collect::<Vec<_>>();
    Ok(json!({"project_id":project.id,"tasks":tasks,"usage":usage(&tx)?}))
}

pub fn reconcile_lead(project: &Project, round: i64, confirmed: bool) -> Result<Value, Error> {
    if !confirmed {
        return Err(Error::new(
            "confirmation_required",
            "Verify the lost lead has stopped first",
        ));
    }
    let _lock = stopped(project)?;
    let mut db = writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if tx.execute(
        "UPDATE lead_rounds SET state='interrupted',reason='operator_confirmed'
         WHERE id=?1 AND state IN ('launching','running','needs_reconciliation')",
        [round],
    )? != 1
    {
        return Err(Error::new(
            "retry_conflict",
            "No matching ambiguous lead round",
        ));
    }
    tx.execute("UPDATE goals SET state='held',assessment='lead_interrupted'
        WHERE (id,cycle)=(SELECT goal,cycle FROM lead_rounds WHERE id=?1) AND state IN ('planning','assessing')",[round])?;
    crate::events::append(
        &tx,
        "lead.interrupted",
        json!({"round":round,"operator":true}),
    )?;
    crate::events::append(&tx, "lead.resume", json!({"round":round}))?;
    tx.commit()?;
    Ok(json!({"round":round,"state":"interrupted"}))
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
    let conflict = || {
        Error::new(
            "retry_conflict",
            "Check task state, cycle and attempt generation",
        )
    };
    let (task,attempt,state,mut flow,goal)=tx.query_row(
        "SELECT t.id,t.generation,t.state,t.workflow,t.goal FROM tasks t LEFT JOIN goals g ON t.goal=g.id
         WHERE 't'||t.id=?1 AND t.workflow IS NOT NULL AND (t.goal IS NULL OR (t.cycle=g.cycle AND (g.state<>'stopped' OR ?2)))",params![id,generation.is_some()],
        |r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get::<_,Workflow>(3)?,r.get::<_,Option<i64>>(4)?))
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
        tx.execute("UPDATE goals SET state='blocked',assessment='interrupted' WHERE id=?1 AND state='active'",[goal])?;
        "interrupted"
    } else {
        if !matches!(state.as_str(), "failed" | "interrupted") {
            return Err(conflict());
        }
        flow.reset();
        tx.execute("UPDATE tasks SET retry_base=generation WHERE id=?1", [task])?;
        tx.execute("UPDATE goals SET state=CASE WHEN mode='manual' THEN 'task_pending' ELSE 'active' END WHERE id=?1 AND state='blocked'",[goal])?;
        "queued"
    };
    tx.execute(
        "UPDATE tasks SET state=?2,error=NULL,workflow=?3 WHERE id=?1",
        params![task, next, flow],
    )?;
    crate::events::append(
        &tx,
        &format!("task.{next}"),
        json!({"task_id":id,"generation":attempt,"operator":true}),
    )?;
    tx.commit()?;
    Ok(json!({"task_id":id,"state":next}))
}
