use std::time::Duration;

use rusqlite::{Connection, OpenFlags, Row, TransactionBehavior};
use serde::Serialize;
use serde_json::json;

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

fn version(conn: &Connection) -> Result<i64, Error> {
    let version = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    match version {
        0..=6 => Ok(version),
        _ => Err(Error::new(
            "unsupported_schema",
            format!("Unsupported database version {version}"),
        )),
    }
}

pub fn initialize(project: &Project) -> Result<(), Error> {
    let mut conn = connect(
        project,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if version(&tx)? == 0 {
        tx.execute_batch(
            "CREATE TABLE tasks (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL,
                state TEXT NOT NULL
             );
             CREATE TABLE events (
                sequence INTEGER PRIMARY KEY,
                type TEXT NOT NULL,
                data TEXT NOT NULL CHECK (json_valid(data))
             );
             PRAGMA user_version = 1;",
        )?;
    }
    if version(&tx)? == 1 {
        tx.execute_batch(include_str!("schema_v2.sql"))?;
    }
    if version(&tx)? == 2 {
        tx.execute_batch(include_str!("schema_v3.sql"))?;
    }
    if version(&tx)? == 3 {
        tx.execute_batch("ALTER TABLE tasks ADD COLUMN workflow TEXT CHECK(workflow IS NULL OR json_valid(workflow));
                          PRAGMA user_version=4;")?;
    }
    if version(&tx)? == 4 {
        tx.execute_batch(include_str!("schema_v5.sql"))?;
    }
    if version(&tx)? == 5 {
        tx.execute_batch(
            "CREATE TABLE deliveries (
            task INTEGER PRIMARY KEY REFERENCES tasks(id), tree TEXT NOT NULL,
            checks TEXT NOT NULL CHECK(json_valid(checks)), state TEXT NOT NULL,
            commit_id TEXT, branch TEXT);
            PRAGMA user_version=6;",
        )?;
    }
    tx.commit()?;
    Ok(())
}

fn open(project: &Project, flags: OpenFlags) -> Result<Connection, Error> {
    let conn = connect(project, flags)?;
    if version(&conn)? != 6 {
        return Err(Error::new(
            "project_not_initialized",
            "Run `noxlet init` at the root to initialize or upgrade the database",
        ));
    }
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
    pub mission_id: Option<String>,
}

fn read_task(row: &Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        id: format!("t{}", row.get::<_, i64>(0)?),
        title: row.get(1)?,
        state: row.get(2)?,
        evidence: row.get(3)?,
        error: row.get(4)?,
        workflow: row.get(5)?,
        mission_id: row.get::<_, Option<i64>>(6)?.map(|id| format!("m{id}")),
    })
}

pub fn enqueue(project: &Project, title: &str, name: Option<&str>) -> Result<Task, Error> {
    if title.trim().is_empty() || title.contains(char::is_control) {
        return Err(Error::new(
            "invalid_title",
            "Use a nonempty title without control characters",
        ));
    }
    let workflow = name
        .map(|name| Workflow::select(project, name, title))
        .transpose()?;
    let mut conn = writer(project)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let task = tx.query_row(
        "INSERT INTO tasks(title, state, workflow) VALUES (?1, 'queued',?2) RETURNING id, title, state, evidence, error, workflow, mission",
        rusqlite::params![title,workflow],
        read_task,
    )?;
    crate::events::append(&tx, "task.queued", json!({"task_id": task.id}))?;
    tx.commit()?;
    Ok(task)
}

pub fn backlog(conn: &Connection) -> Result<Vec<Task>, Error> {
    let mut stmt = conn.prepare(
        "SELECT id, title, state, evidence, error, workflow, mission FROM tasks ORDER BY id",
    )?;
    let tasks = stmt.query_map([], read_task)?;
    Ok(tasks.collect::<rusqlite::Result<_>>()?)
}
