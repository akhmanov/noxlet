use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{Error, cycle::CLOSED_TASKS, events::append, project::Project, store};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub title: String,
    pub reason: String,
    #[serde(default)]
    pub alternatives: Vec<String>,
}
impl Record {
    pub fn valid(&self) -> bool {
        self.alternatives.len() <= 12
            && [&self.title, &self.reason]
                .into_iter()
                .chain(&self.alternatives)
                .all(|s| !s.trim().is_empty() && s.len() <= 2048 && !s.contains(char::is_control))
    }
}

pub(crate) fn insert(
    tx: &Transaction<'_>,
    record: &Record,
    author: &str,
    task: Option<i64>,
    thread: Option<i64>,
    old: Option<i64>,
    generation: Option<i64>,
) -> Result<Value, Error> {
    if !record.valid() {
        return Err(Error::new(
            "invalid_record",
            "Expected a title, reason and up to 12 single-line alternatives",
        ));
    }
    tx.execute(
        "INSERT INTO records(task,thread,author,title,reason,alternatives,supersedes,generation)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            task,
            thread,
            author,
            record.title,
            record.reason,
            json!(record.alternatives).to_string(),
            old,
            generation
        ],
    )?;
    let id = format!("r{}", tx.last_insert_rowid());
    append(
        tx,
        "decision.recorded",
        json!({"id":id,"member":author,"job":task,"thread":thread.map(|n|format!("th{n}"))}),
    )?;
    record_show(tx, &id)
}
pub fn record_member(
    tx: &Transaction<'_>,
    c: &crate::jobs::Claim,
    record: &Record,
    supersedes: Option<&str>,
) -> Result<Value, Error> {
    let old = if let Some(id) = supersedes {
        Some(tx.query_row("SELECT id FROM records a WHERE 'r'||id=?1 AND author=?2 AND thread=?3 AND NOT EXISTS(SELECT 1 FROM records WHERE supersedes=a.id)",params![id,c.assignment.name,c.thread],|r|r.get(0)).optional()?.ok_or_else(||Error::new("decision_conflict","Expected your own current decision in this discussion"))?)
    } else {
        None
    };
    insert(
        tx,
        record,
        &c.assignment.name,
        Some(c.task),
        Some(c.thread),
        old,
        Some(c.generation),
    )
}
pub fn add(
    p: &Project,
    record: &Record,
    task: Option<&str>,
    thread: Option<&str>,
    supersedes: Option<&str>,
) -> Result<Value, Error> {
    store::write(p, |tx| {
        let conflict = || Error::new("decision_conflict", "Unknown task or superseded decision");
        let (task, thread, old) = if let Some(id) = supersedes {
            tx.query_row(
                "SELECT task,thread,id FROM records a WHERE 'r'||id=?1
             AND NOT EXISTS(SELECT 1 FROM records WHERE supersedes=a.id)",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?
            .ok_or_else(conflict)?
        } else if let Some(id) = task {
            tx.query_row(
                "SELECT id,thread FROM jobs WHERE 't'||id=?1 AND delivery IS NULL",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, None)),
            )
            .optional()?
            .ok_or_else(conflict)?
        } else {
            (
                None,
                thread
                    .map(|id| crate::conversation::thread_id(tx, id))
                    .transpose()?,
                None,
            )
        };
        insert(tx, record, "operator", task, thread, old, None)
    })
}
pub fn records(db: &Connection, task: Option<&str>, id: Option<&str>) -> Result<Vec<Value>, Error> {
    let mut stmt = db.prepare(
        "SELECT a.id,CASE WHEN j.delivery IS NULL THEN a.task END,a.thread,a.author,
                a.title,a.reason,a.alternatives,a.supersedes,b.id,CASE WHEN j.delivery IS NOT NULL THEN a.task END
        FROM records a LEFT JOIN records b ON b.supersedes=a.id
        LEFT JOIN jobs j ON j.id=a.task
        WHERE (?1 IS NULL OR (j.delivery IS NULL AND 't'||a.task=?1))
          AND (?2 IS NULL OR 'r'||a.id=?2) ORDER BY a.id",
    )?;
    Ok(stmt.query_map(params![task,id],|r|Ok(json!({
        "id":format!("r{}",r.get::<_,i64>(0)?),
        "task":r.get::<_,Option<i64>>(1)?.map(|n|format!("t{n}")),
        "delivery":r.get::<_,Option<i64>>(9)?.map(|n|format!("x{n}")),
        "thread":r.get::<_,Option<i64>>(2)?.map(|n|format!("th{n}")),
        "author":r.get::<_,String>(3)?,"title":r.get::<_,String>(4)?,"reason":r.get::<_,String>(5)?,
        "alternatives":serde_json::from_str::<Value>(&r.get::<_,String>(6)?).map_err(|_|rusqlite::Error::InvalidQuery)?,
        "supersedes":r.get::<_,Option<i64>>(7)?.map(|n|format!("r{n}")),
        "superseded_by":r.get::<_,Option<i64>>(8)?.map(|n|format!("r{n}"))
    })))?.collect::<rusqlite::Result<_>>()?)
}
pub fn record_show(db: &Connection, id: &str) -> Result<Value, Error> {
    records(db, None, Some(id))?
        .pop()
        .ok_or_else(|| Error::new("decision_not_found", "Unknown record"))
}

pub fn current(db: &Connection, thread: i64) -> Result<Vec<Value>, Error> {
    let mut stmt = db.prepare(
        "SELECT id,author,title,reason FROM records a WHERE thread=?1
        AND NOT EXISTS(SELECT 1 FROM records WHERE supersedes=a.id) ORDER BY id DESC LIMIT 4",
    )?;
    Ok(stmt
        .query_map([thread], |r| {
            Ok(json!({
                "id":format!("r{}",r.get::<_,i64>(0)?),"author":r.get::<_,String>(1)?,
                "title":r.get::<_,String>(2)?,"reason":r.get::<_,String>(3)?
            }))
        })?
        .collect::<rusqlite::Result<_>>()?)
}

pub fn revision(title: &str) -> String {
    format!("{:x}", Sha256::digest(title.as_bytes()))
}

pub fn approval(
    tx: &Transaction<'_>,
    task: i64,
    generation: i64,
    title: &str,
) -> Result<(), Error> {
    request(
        tx,
        task,
        generation,
        title,
        "Approve this assignment before execution?",
        &["approve".into(), "reject".into()],
        None,
    )?;
    tx.execute(
        "UPDATE decisions SET gate=1 WHERE task=?1 AND answer IS NULL AND NOT superseded",
        [task],
    )?;
    Ok(())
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
    tx.execute("UPDATE jobs SET state='waiting' WHERE id=?1", [task])?;
    append(
        tx,
        "decision.requested",
        json!({"task_id":format!("t{task}"),"decision_id":format!("d{id}"),"revision":revision,"generation":generation}),
    )
}

pub fn list(conn: &Connection, id: Option<&str>) -> Result<Vec<Value>, Error> {
    let mut stmt=conn.prepare(&format!(
        "SELECT id,task,generation,revision,instruction,question,options,recommendation,answer,superseded,
            (SELECT member FROM runs WHERE task=decisions.task AND generation=decisions.generation),
            (SELECT json_group_array(comment ORDER BY id) FROM discussions WHERE decision=decisions.id),gate,
            task IN ({CLOSED_TASKS}) AS closed,
            (SELECT assignment FROM jobs WHERE id=decisions.task)
         FROM decisions WHERE (?1 IS NULL AND answer IS NULL AND NOT superseded AND NOT closed) OR 'd'||id=?1
         ORDER BY id",
    ))?;
    let rows = stmt.query_map([id], |r| {
        let answer: Option<String> = r.get(8)?;
        let state = if r.get::<_, bool>(9)? {
            "superseded"
        } else if answer.is_some() {
            "resolved"
        } else if r.get::<_,bool>(13)? {
            "closed"
        } else {
            "pending"
        };
        let options: String = r.get(6)?;
        let options: Value =
            serde_json::from_str(&options).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let step:crate::assignment::Step=r.get(14)?;
        Ok(json!({
            "workspace":step.workspace.as_ref().map(|w|&w.path),"tools":step.agent.tools,"timeout_seconds":step.agent.timeout(),
            "id": format!("d{}",r.get::<_,i64>(0)?),
            "task_id": format!("t{}",r.get::<_,i64>(1)?),
            "generation": r.get::<_,i64>(2)?,
            "revision": r.get::<_,String>(3)?,
            "instruction": r.get::<_,String>(4)?,
            "question": r.get::<_,String>(5)?,
            "options": options,
            "recommendation": r.get::<_,Option<String>>(7)?,
            "answer": answer,
            "requester": if r.get::<_,bool>(12)? {"operator".to_string()}else{r.get::<_,String>(10)?},
            "approval":r.get::<_,bool>(12)?,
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

pub fn add_path(db: &Connection, d: &mut Value) -> Result<(), Error> {
    let (member, parent): (String, Option<i64>) = db.query_row(
        "SELECT member,parent FROM jobs WHERE 't'||id=?1",
        [d["task_id"].as_str().unwrap()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    d["assignee"] = json!(member);
    d["parent"] = json!(parent.map(|n| format!("t{n}")));
    Ok(())
}

pub fn discuss(project: &Project, id: &str, comment: &str) -> Result<Value, Error> {
    if comment.trim().is_empty() || comment.contains(char::is_control) || comment.len() > 4096 {
        return Err(Error::new(
            "invalid_comment",
            "Use a single line of up to 4096 bytes",
        ));
    }
    store::write(project, |tx| {
        if tx.execute(
            "INSERT INTO discussions(decision,comment) SELECT id,?2 FROM decisions
        WHERE 'd'||id=?1 AND answer IS NULL AND NOT superseded",
            [id, comment],
        )? != 1
        {
            show(tx, id)?;
            return Err(Error::new("decision_conflict", "Discussion is closed"));
        }
        let result = show(tx, id)?;
        if result["state"] == "closed" {
            return Err(Error::new(
                "cycle_closed",
                "This question belongs to a closed grant",
            ));
        }
        append(
            tx,
            "decision.discussed",
            json!({"decision_id":id,"comment_id":tx.last_insert_rowid(),"task_id":result["task_id"]}),
        )?;
        Ok(result)
    })
}

pub fn answer(project: &Project, id: &str, answer: &str) -> Result<Value, Error> {
    if answer.trim().is_empty() || answer.contains(char::is_control) {
        return Err(Error::new(
            "invalid_answer",
            "Expected a nonempty single-line answer",
        ));
    }
    store::write(project, |tx| {
        let gate: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM decisions WHERE 'd'||id=?1 AND gate=1)",
            [id],
            |r| r.get(0),
        )?;
        if gate && !matches!(answer, "approve" | "reject") {
            return Err(Error::new("invalid_answer", "Expected approve or reject"));
        }
        let task: Option<i64> = tx
        .query_row(
            "UPDATE decisions SET answer=?2 WHERE 'd'||id=?1 AND answer IS NULL AND NOT superseded
         AND EXISTS(SELECT 1 FROM jobs t WHERE t.id=decisions.task AND t.state='waiting'
                     AND t.generation=decisions.generation AND t.instruction=decisions.instruction)
         RETURNING task",
            params![id, answer],
            |r| r.get(0),
        )
        .optional()?;
        let Some(task) = task else {
            show(tx, id)?;
            return Err(Error::new(
                "decision_conflict",
                "Decision already answered or no longer current",
            ));
        };
        crate::cycle::check_answer(tx, task)?;
        append(
            tx,
            "decision.resolved",
            json!({"task_id":format!("t{task}"),"decision_id":id}),
        )?;
        if gate && answer == "reject" {
            tx.execute("UPDATE jobs SET state='rejected' WHERE id=?1", [task])?;
            append(tx, "task.rejected", json!({"task_id":format!("t{task}")}))?;
        } else if tx.execute(
            "UPDATE jobs SET state='queued' WHERE id=?1 AND NOT EXISTS(
            SELECT 1 FROM decisions WHERE task=?1 AND answer IS NULL AND NOT superseded)",
            [task],
        )? == 1
        {
            append(tx, "task.queued", json!({"task_id":format!("t{task}")}))?;
        }
        crate::cycle::settled(tx, task)?;
        show(tx, id)
    })
}
