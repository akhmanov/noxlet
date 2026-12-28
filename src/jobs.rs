use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::json;

use crate::{Error, assignment::Step, decisions, events::append, worker::Outcome};

pub struct Claim {
    pub thread: i64,
    pub delivery: Option<i64>,
    pub history: Vec<serde_json::Value>,
    pub records: Vec<serde_json::Value>,
    pub consultation: Option<serde_json::Value>,
    pub prerequisites: Vec<serde_json::Value>,
    pub assignment: Step,
    pub children: Vec<serde_json::Value>,
    pub route: String,
    pub retry_base: i64,
    pub task: i64,
    pub generation: i64,
    pub title: String,
    pub answers: Vec<serde_json::Value>,
}

// Reconcile only under the project lock. A lost child might still be running.
pub fn recover(tx: &Transaction<'_>) -> Result<(), Error> {
    let mut stmt = tx.prepare("SELECT id,generation FROM jobs WHERE state='running'")?;
    let lost = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (task, generation) in lost {
        tx.execute(
            "UPDATE runs SET state='needs_reconciliation' WHERE task=?1 AND generation=?2",
            [task, generation],
        )?;
        tx.execute(
            "UPDATE jobs SET state='needs_reconciliation',error='lost_owner' WHERE id=?1",
            [task],
        )?;
        append(
            tx,
            "task.needs_reconciliation",
            json!({"task_id":format!("t{task}"),"generation":generation}),
        )?;
    }
    Ok(())
}

pub fn claim(db: &mut Connection, team: &crate::team::Team) -> Result<Option<Claim>, Error> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Admission and pause/stop serialize on this same write transaction.
    crate::execution::restore(&tx, false)?;
    let eligible: bool = tx.query_row(
        "SELECT state='running' AND blocked_route IS NULL
         AND NOT EXISTS(SELECT 1 FROM jobs WHERE state='needs_reconciliation')
         FROM supervisor",
        [],
        |r| r.get(0),
    )?;
    if !eligible {
        tx.commit()?;
        return Ok(None);
    }
    crate::store::wake_due(&tx, team)?;
    let candidate=tx.query_row(
        "SELECT j.id,j.title,j.generation,d.revision,d.id,j.assignment,j.thread,j.delivery,j.retry_base
         FROM eligible_jobs j LEFT JOIN decisions d ON d.id=(SELECT max(id) FROM decisions WHERE task=j.id AND NOT superseded)
         WHERE (j.state='queued' AND (d.id IS NULL OR d.answer IS NOT NULL)) OR (j.state='waiting' AND d.instruction<>j.title)
         ORDER BY j.id LIMIT 1",
         [], |r| Ok((
             r.get::<_,i64>(0)?, r.get::<_,String>(1)?, r.get::<_,i64>(2)?,
             r.get::<_,Option<String>>(3)?, r.get::<_,Option<i64>>(4)?, r.get::<_,Step>(5)?,
             r.get::<_,i64>(6)?, r.get::<_,Option<i64>>(7)?, r.get::<_,i64>(8)?,
         )),
    ).optional()?;
    let Some((task, title, previous, approved, decision, assignment, thread, delivery, retry_base)) =
        candidate
    else {
        tx.commit()?;
        return Ok(None);
    };
    let revision = decisions::revision(&title);
    if approved.is_some_and(|scope| scope != revision) {
        if let Some(id) = decision
            && tx.execute(
                "UPDATE decisions SET superseded=1 WHERE id=?1 AND answer IS NULL",
                [id],
            )? == 1
        {
            append(
                &tx,
                "decision.superseded",
                json!({"task_id":format!("t{task}"),"decision_id":format!("d{id}")}),
            )?;
        }
        if tx.query_row("SELECT approval FROM jobs WHERE id=?1", [task], |r| {
            r.get::<_, bool>(0)
        })? {
            decisions::approval(&tx, task, previous, &title)?;
        } else {
            decisions::request(
                &tx,
                task,
                previous,
                &title,
                "The instruction changed. What guidance applies to the revised task?",
                &[],
                None,
            )?;
        }
        tx.commit()?;
        return Ok(None);
    }
    let generation = previous + 1;

    let refusal = if !crate::collaboration::authorized(&tx, task, team)? {
        Some("policy_denied")
    } else if crate::collaboration::remaining(&tx, task, team)? < 0 {
        Some("run_limit")
    } else {
        None
    };
    if let Some(reason) = refusal {
        tx.execute(
            "UPDATE jobs SET state='failed',error=?2 WHERE id=?1",
            params![task, reason],
        )?;
        append(
            &tx,
            "task.failed",
            json!({"task_id":format!("t{task}"),"error":reason}),
        )?;
        crate::collaboration::wake(&tx, task)?;
        tx.commit()?;
        return Ok(None);
    }

    let member = &assignment.name;
    let agent = &assignment.agent;
    let model: String = tx.query_row(
        "SELECT coalesce((SELECT model FROM routes WHERE member=?1),?2,?3,route,'') FROM supervisor",
        params![member, agent.model,team.agents.get(member).and_then(|a|a.model.as_deref())],
        |r| r.get(0),
    )?;
    if tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM cooldowns WHERE route=?1)",
        [&model],
        |r| r.get::<_, bool>(0),
    )? {
        tx.execute("UPDATE supervisor SET blocked_route=?1", [model])?;
        tx.commit()?;
        return Ok(None);
    }
    let model = agent.selector(model);
    let children=tx.prepare(
        "SELECT t.id,t.member,t.state,t.evidence,t.error FROM jobs t
         JOIN runs r ON r.task=t.parent AND r.generation=t.parent_generation
         WHERE t.parent=?1 AND r.revision=?2 AND t.parent_generation>?3
         AND t.state IN ('done','failed','interrupted') ORDER BY t.id DESC LIMIT 8")?
        .query_map(params![task,revision,retry_base],|r|Ok(json!({
            "id":format!("t{}",r.get::<_,i64>(0)?),"member":r.get::<_,String>(1)?,
            "state":r.get::<_,String>(2)?,"result":r.get::<_,Option<String>>(3)?,"error":r.get::<_,Option<String>>(4)?
        })))?.collect::<rusqlite::Result<Vec<_>>>()?;
    let mut history = crate::conversation::history(&tx, thread, task, &revision)?;
    let records = decisions::current(&tx, thread)?;
    let consultation=tx.query_row(
        "SELECT p.id,j.member,j.state,j.evidence,j.error FROM posts p JOIN jobs j ON j.delivery=p.id
         JOIN runs r ON r.task=p.origin AND r.generation=p.generation
         WHERE p.origin=?1 AND p.generation=?2 AND p.kind='question' AND r.revision=?3 AND p.generation>?4",
        params![task,previous,revision,retry_base],|r|Ok(json!({"message":format!("m{}",r.get::<_,i64>(0)?),
              "member":r.get::<_,String>(1)?,"state":r.get::<_,String>(2)?,"result":r.get::<_,Option<String>>(3)?,"error":r.get::<_,Option<String>>(4)?}))).optional()?;
    // Keep identities and ordering even without a native session. Only reference
    // bodies already supplied in this same input, never other posts with equal text.
    let active = delivery.map(|id| format!("m{id}"));
    for post in &mut history {
        let source = if active
            .as_ref()
            .is_some_and(|id| post["id"] == *id && post["text"] == title)
        {
            "instruction"
        } else if consultation.as_ref().is_some_and(|answer| {
            post["reply_to"] == answer["message"] && post["text"] == answer["result"]
        }) {
            "consultation.result"
        } else {
            continue;
        };
        post.as_object_mut().unwrap().remove("text");
        post["text_from"] = json!(source);
    }
    let prerequisites=tx.prepare("SELECT j.id,j.evidence FROM dependencies d JOIN jobs j ON d.prerequisite=j.id WHERE d.task=?1 ORDER BY j.id")?
        .query_map([task],|r|Ok(json!({"id":format!("t{}",r.get::<_,i64>(0)?),"result":r.get::<_,String>(1)?})))?.collect::<rusqlite::Result<_>>()?;
    let answers = answers(&tx, task, &revision)?;
    tx.execute(
        "UPDATE jobs SET state='running',generation=?2 WHERE id=?1",
        [task, generation],
    )?;
    tx.execute("INSERT INTO runs(task,generation,revision,route,state,member) VALUES(?1,?2,?3,?4,'launching',?5)",params![task,generation,revision,model,member])?;
    append(
        &tx,
        if delivery.is_some() {
            "delivery.running"
        } else {
            "task.running"
        },
        json!({"job":task,"generation":generation,"revision":revision,"member":member,"thread":format!("th{thread}")}),
    )?;
    tx.commit()?;
    Ok(Some(Claim {
        records,
        consultation,
        prerequisites,
        history,
        children,
        route: model,
        retry_base,
        thread,
        delivery,
        assignment,
        task,
        generation,
        title,
        answers,
    }))
}

pub fn answers(
    tx: &Transaction<'_>,
    task: i64,
    revision: &str,
) -> Result<Vec<serde_json::Value>, Error> {
    let mut stmt = tx.prepare(
        "SELECT question,answer FROM decisions WHERE task=?1 AND revision=?2 AND answer IS NOT NULL
         AND id > coalesce((SELECT max(id) FROM decisions WHERE task=?1 AND revision<>?2),0)
         ORDER BY id",
    )?;
    let rows = stmt.query_map(params![task, revision], |r| {
        let question: String = r.get(0)?;
        let answer: String = r.get(1)?;
        Ok(json!({"question":question,"answer":answer}))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn launched(
    db: &mut Connection,
    claim: &Claim,
    pid: u32,
    prompt_bytes: usize,
    resumed: bool,
) -> Result<(), Error> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if tx.execute(
        "UPDATE runs SET pid=?3,state='running' WHERE task=?1 AND generation=?2 AND state='launching'",
        params![claim.task,claim.generation,pid],
    )?!=1 {
        return Err(Error::new("stale_attempt","Lost ownership before launch acknowledgement"));
    }
    append(
        &tx,
        "worker.started",
        json!({"job":claim.task,"generation":claim.generation,"pid":pid,"prompt_bytes":prompt_bytes,"resumed":resumed}),
    )?;
    tx.commit()?;
    Ok(())
}

pub fn finish(
    db: &mut Connection,
    team: &crate::team::Team,
    claim: &Claim,
    outcome: Outcome,
    session: Option<&str>,
    scope: Option<&str>,
) -> Result<(), Error> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (task, generation) = (claim.task, claim.generation);
    let current: Option<(String, Step)> = tx
        .query_row(
            "SELECT title,assignment FROM jobs WHERE id=?1 AND generation=?2 AND state='running'",
            [task, generation],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((title, assignment)) = current else {
        return Err(Error::new("stale_attempt", "Attempt is no longer current"));
    };
    if assignment != claim.assignment {
        return Err(Error::new("stale_attempt", "Step changed during execution"));
    }
    let changed = title != claim.title;

    let attempts = generation - claim.retry_base;
    let (state, evidence, error) = match &outcome {
        Outcome::Ambiguous => ("needs_reconciliation", None, Some("unconfirmed_exit")),
        Outcome::Interrupted => ("interrupted", None, Some("stopped")),
        Outcome::Exhausted(delay) => {
            crate::execution::block(&tx, *delay, &claim.route)?;
            append(
                &tx,
                "provider.exhausted",
                json!({"task_id":format!("t{task}")}),
            )?;
            ("failed", None, Some("provider_exhausted"))
        }

        _ if changed && attempts >= 3 => ("failed", None, Some("attempt_limit")),
        _ if changed => ("waiting", None, None),
        Outcome::Failed(reason) => ("failed", None, Some(*reason)),
        Outcome::Delegate { to, title } => {
            admitted(crate::collaboration::delegate(&tx, team, claim, to, title, true).map(|_| ()))?
        }
        Outcome::Ask { to, text } => admitted(
            crate::conversation::member_post(&tx, team, claim, to, text, true).map(|_| ()),
        )?,
        Outcome::Send { to, text } => {
            match admitted(
                crate::conversation::member_post(&tx, team, claim, to, text, false).map(|_| ()),
            )? {
                ("blocked", _, _) => ("done", Some("Message sent".to_owned()), None),
                failure => failure,
            }
        }
        Outcome::Question { .. } if claim.delivery.is_some() => {
            ("failed", None, Some("reply_required"))
        }
        Outcome::Question { .. } if crate::collaboration::remaining(&tx, task, team)? <= 0 => {
            ("failed", None, Some("run_limit"))
        }
        Outcome::Question { .. } if attempts >= 4 => ("failed", None, Some("attempt_limit")),
        Outcome::Question { .. } => ("waiting", None, None),
        Outcome::Completed(value, records) => {
            for record in records {
                crate::decisions::record_member(&tx, claim, record)?;
            }
            crate::conversation::reply(&tx, claim, value)?;
            ("done", Some(value.clone()), None)
        }
    };
    if tx.execute(
        "UPDATE runs SET state=?3,session=?4 WHERE task=?1 AND generation=?2
         AND state IN ('running','launching') AND revision=?5 AND member=?6",
        params![
            task,
            generation,
            state,
            session,
            decisions::revision(&claim.title),
            claim.assignment.name
        ],
    )? != 1
    {
        return Err(Error::new("stale_attempt", "Attempt is no longer current"));
    }
    tx.execute(
        "UPDATE jobs SET state=?2,evidence=?3,error=?4 WHERE id=?1",
        params![task, state, evidence, error],
    )?;
    append(
        &tx,
        &format!(
            "{}.{state}",
            if claim.delivery.is_some() {
                "delivery"
            } else {
                "task"
            }
        ),
        json!({"job":task,"thread":format!("th{}",claim.thread),"member":claim.assignment.name,"generation":generation,"error":error}),
    )?;

    if matches!(state, "done" | "failed" | "interrupted") {
        crate::collaboration::wake(&tx, task)?;
    }
    crate::team::save_session(
        &tx,
        scope,
        session,
        !changed && matches!(state, "queued" | "waiting" | "blocked" | "done"),
    )?;
    if state == "waiting" {
        if changed
            && tx.query_row("SELECT approval FROM jobs WHERE id=?1", [task], |r| {
                r.get::<_, bool>(0)
            })?
        {
            decisions::approval(&tx, task, generation, &title)?;
        } else if changed {
            decisions::request(
                &tx,
                task,
                generation,
                &title,
                "What guidance applies to the revised task?",
                &[],
                None,
            )?;
        } else if let Outcome::Question {
            question,
            options,
            recommendation,
        } = outcome
        {
            decisions::request(
                &tx,
                task,
                generation,
                &title,
                &question,
                &options,
                recommendation.as_deref(),
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

fn admitted(
    result: Result<(), Error>,
) -> Result<(&'static str, Option<String>, Option<&'static str>), Error> {
    match result {
        Ok(()) => Ok(("blocked", None, None)),
        Err(e) => {
            let code = match e.code.as_str() {
                "recipient_denied" => "recipient_denied",
                "invalid_title" => "invalid_title",
                "invalid_message" => "invalid_message",
                "delegation_cycle" => "delegation_cycle",
                "depth_limit" => "depth_limit",
                "run_limit" => "run_limit",
                "stale_attempt" => "delegation_closed",
                _ => return Err(e),
            };
            Ok(("failed", None, Some(code)))
        }
    }
}
