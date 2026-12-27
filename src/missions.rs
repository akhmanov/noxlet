use clap::Subcommand;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::{Value, json};

use crate::{
    Error, decisions, events::append, lead::Proposal, project::Project, store, workflow::Workflow,
};

#[derive(Subcommand)]
pub enum Goal {
    /// Record a desired outcome and its success criteria.
    Add {
        title: String,
        #[arg(long)]
        criteria: String,
    },
}

#[derive(Subcommand)]
pub enum Mission {
    /// Authorize a bounded, recurring search for local analysis tasks.
    Add {
        goal: String,
        #[arg(long)]
        workflow: String,
        #[arg(long,value_parser=clap::value_parser!(u8).range(1..=10))]
        budget: u8,
    },
    /// Schedule another search within the remaining budget.
    Wake { id: String },
    /// Permanently stop discovery for this mission.
    Disable { id: String },
}

fn valid(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 1024 && !s.contains(char::is_control)
}

pub fn goals(project: &Project, action: Option<&Goal>) -> Result<Value, Error> {
    if let Some(Goal::Add { title, criteria }) = action {
        if !valid(title) || !valid(criteria) {
            return Err(Error::new(
                "invalid_goal",
                "Use a single line of 1–1024 bytes for each field",
            ));
        }
        let mut db = store::writer(project)?;
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO goals(title,criteria) VALUES (?1,?2)",
            [title, criteria],
        )?;
        let id = format!("g{}", tx.last_insert_rowid());
        append(&tx, "goal.added", json!({"goal_id":id}))?;
        tx.commit()?;
        return Ok(json!({"id":id,"title":title,"criteria":criteria}));
    }
    let db = store::reader(project)?;
    let mut stmt = db.prepare("SELECT id,title,criteria FROM goals ORDER BY id")?;
    let goals = stmt
        .query_map([], |r| {
            Ok(json!({"id":format!("g{}",r.get::<_,i64>(0)?),
        "title":r.get::<_,String>(1)?,"criteria":r.get::<_,String>(2)?}))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!({"goals":goals}))
}

fn list(db: &Connection, id: Option<&str>) -> Result<Vec<Value>, Error> {
    let mut stmt = db.prepare(
        "SELECT id,goal,json_extract(workflow,'$.name'),remaining,enabled,ready,last_result,reason
        FROM missions WHERE ?1 IS NULL OR 'm'||id=?1 ORDER BY id",
    )?;
    let rows=stmt.query_map([id],|r|{
        Ok(json!({
            "id":format!("m{}",r.get::<_,i64>(0)?),"goal_id":format!("g{}",r.get::<_,i64>(1)?),
            "workflow":r.get::<_,String>(2)?,"remaining":r.get::<_,i64>(3)?,"enabled":r.get::<_,bool>(4)?,
            "ready":r.get::<_,bool>(5)?,"last_result":r.get::<_,String>(6)?,"reason":r.get::<_,Option<String>>(7)?
        }))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn missions(project: &Project, action: Option<&Mission>) -> Result<Value, Error> {
    let Some(action) = action else {
        return Ok(json!({"missions":list(&store::reader(project)?,None)?}));
    };
    let mut db = store::writer(project)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (id, kind) = match action {
        Mission::Add {
            goal,
            workflow,
            budget,
        } => {
            let flow = Workflow::select(project, workflow, "")?;
            if flow.checks.is_some() {
                return Err(Error::new(
                    "execution_denied",
                    "Missions cannot authorize engineering work",
                ));
            }
            if tx.execute("INSERT INTO missions(goal,workflow,remaining) SELECT id,?2,?3 FROM goals WHERE 'g'||id=?1",params![goal,flow,budget])?!=1 {
                return Err(Error::new("goal_not_found","Unknown goal"));
            }
            (format!("m{}", tx.last_insert_rowid()), "mission.added")
        }
        Mission::Wake { id } | Mission::Disable { id } => {
            let (sql, kind) = if matches!(action, Mission::Wake { .. }) {
                (
                    "UPDATE missions SET ready=1 WHERE 'm'||id=?1 AND enabled AND remaining>0 AND last_result<>'running'",
                    "mission.woken",
                )
            } else {
                (
                    "UPDATE missions SET enabled=0,ready=0 WHERE 'm'||id=?1 AND enabled",
                    "mission.disabled",
                )
            };
            if tx.execute(sql, [id])? != 1 {
                return Err(Error::new(
                    "mission_unavailable",
                    "Unknown or unavailable mission",
                ));
            }
            (id.clone(), kind)
        }
    };
    append(&tx, kind, json!({"mission_id":id}))?;
    let result = list(&tx, Some(&id))?.remove(0);
    tx.commit()?;
    Ok(result)
}

pub struct Search {
    pub id: i64,
    pub input: Value,
}

pub fn claim(tx: &Transaction<'_>) -> Result<Option<Search>, Error> {
    let mission=tx.query_row("SELECT m.id,g.title,g.criteria FROM missions m JOIN goals g ON g.id=m.goal
        WHERE m.enabled AND m.ready AND m.remaining>0 AND NOT EXISTS(SELECT 1 FROM tasks WHERE state='queued')
        AND NOT EXISTS(SELECT 1 FROM tasks WHERE mission=m.id AND state='waiting') ORDER BY m.id LIMIT 1",[],
        |r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?))).optional()?;
    let Some((id, goal, criteria)) = mission else {
        return Ok(None);
    };
    let mut stmt =
        tx.prepare("SELECT substr(title,1,160),state FROM tasks ORDER BY id DESC LIMIT 32")?;
    let known = stmt
        .query_map([], |r| {
            Ok(json!({"title":r.get::<_,String>(0)?,"state":r.get::<_,String>(1)?}))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    tx.execute("UPDATE missions SET ready=0,remaining=remaining-1,last_result='running',reason=NULL WHERE id=?1",[id])?;
    append(
        tx,
        "mission.started",
        json!({"mission_id":format!("m{id}")}),
    )?;
    Ok(Some(Search {
        id,
        input: json!({"goal":goal,"criteria":criteria,"known":known}),
    }))
}

fn normalized(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn propose(
    tx: &Transaction<'_>,
    id: i64,
    proposal: Proposal,
    session: Option<&str>,
) -> Result<(&'static str, String, Option<i64>), Error> {
    let flow = tx
        .query_row(
            "SELECT workflow FROM missions WHERE id=?1 AND enabled",
            [id],
            |r| r.get::<_, Workflow>(0),
        )
        .optional()?;
    let Some(mut workflow) = flow else {
        return Ok(("cancelled", "disabled".into(), None));
    };
    let (title, reason, question) = match proposal {
        Proposal::Idle { reason } if valid(&reason) => return Ok(("idle", reason, None)),
        Proposal::Candidate {
            title,
            reason,
            question,
        } if valid(&title) && valid(&reason) && question.as_deref().is_none_or(valid) => {
            (title, reason, question)
        }
        _ => return Ok(("rejected", "invalid_proposal".into(), None)),
    };
    let key = normalized(&title);
    let mut stmt = tx.prepare("SELECT title FROM tasks")?;
    for existing in stmt.query_map([], |r| r.get::<_, String>(0))? {
        if normalized(&existing?) == key {
            return Ok(("duplicate", reason, None));
        }
    }
    let revision = decisions::revision(&title);
    workflow.refresh(&revision);
    tx.execute(
        "INSERT INTO tasks(title,state,workflow,mission) VALUES (?1,'queued',?2,?3)",
        params![title, workflow, id],
    )?;
    let task = tx.last_insert_rowid();
    append(
        tx,
        "task.queued",
        json!({"task_id":format!("t{task}"),"mission_id":format!("m{id}")}),
    )?;
    if let Some(question) = question {
        tx.execute(
            "INSERT INTO runs(task,generation,revision,route,state,role,session)
            SELECT ?1,0,?2,route,'waiting','mission',?3 FROM supervisor",
            params![task, revision, session],
        )?;
        append(
            tx,
            "task.waiting",
            json!({"task_id":format!("t{task}"),"generation":0,"role":"mission"}),
        )?;
        decisions::request(tx, task, 0, &title, &question, &[], None)?;
    }
    Ok(("proposed", reason, Some(task)))
}
