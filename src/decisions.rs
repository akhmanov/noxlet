use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{Error, events::append, project::Project, store};

pub fn revision(title: &str) -> String {
    format!("{:x}", Sha256::digest(title.as_bytes()))
}

pub fn request(
    tx: &Transaction<'_>,
    task: i64,
    generation: i64,
    title: &str,
    question: &str,
    options: &[String],
    recommendation: Option<&str>,
) -> Result<(), Error> {
    let revision = revision(title);
    tx.execute(
        "INSERT INTO decisions(task,generation,revision,instruction,question,options,recommendation)
         VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![task,generation,revision,title,question,json!(options).to_string(),recommendation],
    )?;
    let id = tx.last_insert_rowid();
    tx.execute("UPDATE tasks SET state='waiting' WHERE id=?1", [task])?;
    append(
        tx,
        "decision.requested",
        json!({"task_id":format!("t{task}"),"decision_id":format!("d{id}"),"revision":revision,"generation":generation}),
    )
}

pub fn list(conn: &Connection, id: Option<&str>) -> Result<Vec<Value>, Error> {
    let mut stmt=conn.prepare(
        "SELECT id,task,generation,revision,instruction,question,options,recommendation,answer,superseded,
            (SELECT role FROM runs WHERE task=decisions.task AND generation=decisions.generation),
            (SELECT json_group_array(comment ORDER BY id) FROM discussions WHERE decision=decisions.id)
         FROM decisions WHERE (?1 IS NULL AND answer IS NULL AND NOT superseded) OR 'd'||id=?1
         ORDER BY id",
    )?;
    let rows = stmt.query_map([id], |r| {
        let answer: Option<String> = r.get(8)?;
        let state = if r.get::<_, bool>(9)? {
            "superseded"
        } else if answer.is_some() {
            "resolved"
        } else {
            "pending"
        };
        let options: String = r.get(6)?;
        let options: Value =
            serde_json::from_str(&options).map_err(|_| rusqlite::Error::InvalidQuery)?;
        Ok(json!({
            "id": format!("d{}",r.get::<_,i64>(0)?),
            "task_id": format!("t{}",r.get::<_,i64>(1)?),
            "generation": r.get::<_,i64>(2)?,
            "revision": r.get::<_,String>(3)?,
            "instruction": r.get::<_,String>(4)?,
            "question": r.get::<_,String>(5)?,
            "options": options,
            "recommendation": r.get::<_,Option<String>>(7)?,
            "answer": answer,
            "requester": r.get::<_,String>(10)?,
            "discussion":serde_json::from_str::<Value>(&r.get::<_,String>(11)?).map_err(|_|rusqlite::Error::InvalidQuery)?,
            "state": state
        }))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn show(conn: &Connection, id: &str) -> Result<Value, Error> {
    list(conn, Some(id))?
        .pop()
        .ok_or_else(|| Error::new("decision_not_found", "Unknown decision"))
}

pub fn discuss(project: &Project, id: &str, comment: &str) -> Result<Value, Error> {
    if comment.trim().is_empty() || comment.contains(char::is_control) || comment.len() > 4096 {
        return Err(Error::new(
            "invalid_comment",
            "Use a single line of up to 4096 bytes",
        ));
    }
    let mut db = store::writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if tx.execute(
        "INSERT INTO discussions(decision,comment) SELECT id,?2 FROM decisions
        WHERE 'd'||id=?1 AND answer IS NULL AND NOT superseded",
        [id, comment],
    )? != 1
    {
        show(&tx, id)?;
        return Err(Error::new("decision_conflict", "Discussion is closed"));
    }
    append(
        &tx,
        "decision.discussed",
        json!({"decision_id":id,"comment_id":tx.last_insert_rowid()}),
    )?;
    let result = show(&tx, id)?;
    tx.commit()?;
    Ok(result)
}

pub fn answer(project: &Project, id: &str, answer: &str) -> Result<Value, Error> {
    if answer.trim().is_empty() || answer.contains(char::is_control) {
        return Err(Error::new(
            "invalid_answer",
            "Expected a nonempty single-line answer",
        ));
    }
    let mut db = store::writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let task: Option<i64> = tx
        .query_row(
            "UPDATE decisions SET answer=?2 WHERE 'd'||id=?1 AND answer IS NULL AND NOT superseded
         AND EXISTS(SELECT 1 FROM tasks t WHERE t.id=decisions.task AND t.state='waiting'
                    AND t.generation=decisions.generation AND t.title=decisions.instruction)
         RETURNING task",
            params![id, answer],
            |r| r.get(0),
        )
        .optional()?;
    let Some(task) = task else {
        show(&tx, id)?;
        return Err(Error::new(
            "decision_conflict",
            "Decision already answered or no longer current",
        ));
    };
    append(
        &tx,
        "decision.resolved",
        json!({"task_id":format!("t{task}"),"decision_id":id}),
    )?;
    if tx.execute(
        "UPDATE tasks SET state='queued' WHERE id=?1 AND NOT EXISTS(
            SELECT 1 FROM decisions WHERE task=?1 AND answer IS NULL AND NOT superseded)",
        [task],
    )? == 1
    {
        append(&tx, "task.queued", json!({"task_id":format!("t{task}")}))?;
    }
    let result = show(&tx, id)?;
    tx.commit()?;
    Ok(result)
}
