use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::json;

use crate::{Error, assignment::Step, decisions, events::append, worker::Outcome};

pub struct Claim {
    pub timeout_seconds: u64,
    pub cycle: Option<serde_json::Value>,
    pub synthesis: bool,
    pub receipts: Vec<serde_json::Value>,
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
            json!({"task_id":format!("t{task}"),"generation":generation,"error":"lost_owner","failure_class":"uncertain"}),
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
        &format!("SELECT j.id,j.instruction,j.generation,d.revision,d.id,j.assignment,j.thread,j.delivery,j.retry_base,j.synthesis
         FROM eligible_jobs j LEFT JOIN decisions d ON d.id=(SELECT max(id) FROM decisions WHERE task=j.id AND NOT superseded)
           WHERE ((j.state='queued' AND (d.id IS NULL OR d.answer IS NOT NULL)) OR (j.state='waiting' AND d.instruction<>j.instruction))
           AND NOT EXISTS(SELECT 1 FROM cycles c JOIN series s ON c.series=s.id WHERE c.root=coalesce(j.root,j.id)
               AND (s.state<>'active' OR unixepoch() NOT BETWEEN s.observed AND s.expires-1))
         AND NOT {} ORDER BY j.id LIMIT 1",crate::recovery::held_sql()),
         [], |r| Ok((
             r.get::<_,i64>(0)?, r.get::<_,String>(1)?, r.get::<_,i64>(2)?,
             r.get::<_,Option<String>>(3)?, r.get::<_,Option<i64>>(4)?, r.get::<_,Step>(5)?,
             r.get::<_,i64>(6)?, r.get::<_,Option<i64>>(7)?, r.get::<_,i64>(8)?,r.get::<_,bool>(9)?,
         )),
    ).optional()?;
    let Some((
        task,
        title,
        previous,
        approved,
        decision,
        assignment,
        thread,
        delivery,
        retry_base,
        synthesis,
    )) = candidate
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

    let autonomous:bool=tx.query_row("SELECT parent IS NOT NULL OR EXISTS(SELECT 1 FROM posts WHERE id=j.delivery AND origin IS NOT NULL) FROM jobs j WHERE id=?1",[task],|r|r.get(0))?;
    let refusal = if autonomous
        && retry_base == 0
        && let Err(e) = crate::recovery::check_effects(&tx, &assignment, Some(task), &title, None)
    {
        if e.code != "recovery_conflict" {
            return Err(e);
        }
        Some("recovery_conflict")
    } else if !crate::collaboration::authorized(&tx, task, team)?
        || !crate::recovery::dispatch(&tx, team, task)?
    {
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
            json!({"task_id":format!("t{task}"),"error":reason,"failure_class":crate::recovery::class(reason)}),
        )?;
        crate::collaboration::wake(&tx, task)?;
        crate::cycle::settled(&tx, task)?;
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
        "SELECT t.id,t.member,t.state,t.evidence,t.error,t.generation FROM jobs t
         JOIN runs r ON r.task=t.parent AND r.generation=t.parent_generation
         WHERE t.parent=?1 AND r.revision=?2 AND t.parent_generation>?3
         AND t.state IN ('done','failed','interrupted') ORDER BY t.id DESC LIMIT 8")?
        .query_map(params![task,revision,retry_base],|r|Ok(json!({
            "id":format!("t{}",r.get::<_,i64>(0)?),"member":r.get::<_,String>(1)?,
            "state":r.get::<_,String>(2)?,"result":r.get::<_,Option<String>>(3)?,"error":r.get::<_,Option<String>>(4)?,"generation":r.get::<_,i64>(5)?
        })))?.collect::<rusqlite::Result<Vec<_>>>()?;
    let receipts=tx.prepare("SELECT operation,json_extract(response,'$.id'),key FROM receipts WHERE task=?1 AND revision=?2 AND json_extract(response,'$.id') IS NOT NULL ORDER BY rowid DESC LIMIT 32")?.query_map(params![task,revision],|r|Ok(json!({"op":r.get::<_,String>(0)?,"id":r.get::<_,String>(1)?,"key":r.get::<_,String>(2)?.strip_prefix("key:")})))?.collect::<rusqlite::Result<Vec<_>>>()?;
    let mut history = crate::conversation::history(&tx, thread, task, &revision)?;
    let records = decisions::current(&tx, thread)?;
    let consultation=tx.query_row(
        "SELECT p.id,j.member,j.state,j.evidence,j.error FROM posts p JOIN jobs j ON j.delivery=p.id
         JOIN runs r ON r.task=p.origin AND r.generation=p.generation
         JOIN receipts x ON x.task=p.origin AND x.revision=r.revision AND x.operation='Yield'
         WHERE p.origin=?1 AND p.kind='question' AND r.revision=?3
           AND x.response->>'generation'=?2 AND 'm'||p.id IN (SELECT value FROM json_each(x.response,'$.after'))
         ORDER BY p.id DESC LIMIT 1",
        params![task,previous,revision],|r|Ok(json!({"message":format!("m{}",r.get::<_,i64>(0)?),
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
    tx.execute(
        "INSERT INTO runs(task,generation,revision,route,state,member,queue_ms,retry)
        SELECT id,?2,?3,?4,'launching',member,
               CASE WHEN queued_ms<=unixepoch('subsec')*1000 THEN CAST(unixepoch('subsec')*1000 AS INTEGER)-queued_ms END,
               EXISTS(SELECT 1 FROM runs WHERE task=?1 AND generation=?2-1 AND state IN ('failed','interrupted'))
        FROM jobs WHERE id=?1",
        params![task, generation, revision, model],
    )?;
    append(
        &tx,
        if delivery.is_some() {
            "delivery.running"
        } else {
            "task.running"
        },
        json!({"job":task,"generation":generation,"revision":revision,"member":member,"thread":format!("th{thread}")}),
    )?;
    let cycle = crate::cycle::context(&tx, task)?;
    let timeout_seconds = agent
        .timeout()
        .min(team.agents.get(member).map_or(300, |m| m.timeout()));
    tx.commit()?;
    Ok(Some(Claim {
        timeout_seconds,
        cycle,
        synthesis,
        receipts,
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
    prompt_trace: Option<String>,
) -> Result<(), Error> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if tx.execute(
        "UPDATE runs SET pid=?3,state='running',prompt_trace=?4 WHERE task=?1 AND generation=?2 AND state='launching'",
        params![claim.task,claim.generation,pid,prompt_trace],
    )?!=1 {
        return Err(Error::new("stale_attempt","Lost ownership before launch acknowledgement"));
    }
    append(
        &tx,
        "worker.started",
        json!({"job":claim.task,"generation":claim.generation,"pid":pid,"prompt_bytes":prompt_bytes,"resumed":resumed,"timeout_seconds":claim.timeout_seconds}),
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
            "SELECT instruction,assignment FROM jobs WHERE id=?1 AND generation=?2 AND state='running'",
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
    let intent: Option<String> = tx.query_row(
        "SELECT intent FROM runs WHERE task=?1 AND generation=?2",
        [task, generation],
        |r| r.get(0),
    )?;
    use crate::member::{FailureKind, Request};
    let intent = intent
        .as_deref()
        .map(serde_json::from_str::<Request>)
        .transpose()
        .map_err(|_| Error::new("invalid_intent", "Invalid staged action"))?;
    // A bad exit invalidates the result, but cannot make reported uncertainty safe to repeat.
    let uncertain = matches!(
        intent,
        Some(Request::Fail {
            kind: FailureKind::Uncertain,
            ..
        })
    );
    let outcome = match (outcome, intent) {
        (Outcome::Completed(_), Some(request)) if !changed => match request {
            Request::Complete { result } => Outcome::Completed(result),
            Request::Cycle { choice, .. } if claim.cycle.is_some() && !claim.synthesis => {
                Outcome::Completed(crate::cycle::commit(&tx, claim, choice)?)
            }
            Request::Fail { reason, kind } => Outcome::MemberFailure(reason, kind),
            Request::Yield { after } => Outcome::Yield(crate::member::targets(&tx, claim, &after)?),
            Request::Question {
                question,
                options,
                recommendation,
            } => Outcome::Question {
                question,
                options,
                recommendation,
            },
            _ => return Err(Error::new("invalid_intent", "Unexpected staged operation")),
        },
        (other, _) => other,
    };
    let (mut state, evidence, mut error) = match &outcome {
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
        Outcome::MemberFailure(reason, kind) => {
            let (state, code) = match kind {
                FailureKind::Execution => ("failed", "worker_failed"),
                FailureKind::Implementation => ("failed", "implementation_failed"),
                FailureKind::Uncertain => ("needs_reconciliation", "uncertain_effects"),
            };
            (state, Some(reason.clone()), Some(code))
        }
        Outcome::Yield(targets) => {
            let mut pending = 0;
            for id in targets {
                pending+=tx.execute("INSERT INTO waits SELECT ?1,id FROM jobs WHERE id=?2 AND state NOT IN ('done','failed','interrupted','rejected')",[task,*id])?;
            }
            (if pending == 0 { "queued" } else { "blocked" }, None, None)
        }
        Outcome::Question { .. } if claim.delivery.is_some() => {
            ("failed", None, Some("reply_required"))
        }
        Outcome::Question { .. } if crate::collaboration::remaining(&tx, task, team)? < 0 => {
            ("failed", None, Some("run_limit"))
        }
        Outcome::Question { .. } if attempts >= 4 => ("failed", None, Some("attempt_limit")),
        Outcome::Question { .. } => ("waiting", None, None),
        Outcome::Completed(value)
            if crate::member::check_text("result", value, crate::member::RESULT_LIMIT, true)
                .is_err() =>
        {
            ("failed", None, Some("invalid_result"))
        }
        Outcome::Completed(value) => {
            crate::conversation::reply(&tx, claim, value)?;
            ("done", Some(value.clone()), None)
        }
    };
    if uncertain && state != "needs_reconciliation" {
        state = "needs_reconciliation";
        error = Some("uncertain_effects");
    }
    if tx.execute(
        "UPDATE runs SET state=?3,session=?4,intent=NULL WHERE task=?1 AND generation=?2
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
        json!({"job":task,"thread":format!("th{}",claim.thread),"member":claim.assignment.name,"generation":generation,"error":error,"failure_class":error.map(crate::recovery::class)}),
    )?;

    let retry = state == "failed"
        && !changed
        && crate::recovery::on_failure(&tx, team, claim, error.unwrap())?;
    if !retry && matches!(state, "done" | "failed" | "interrupted") {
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
    crate::cycle::settled(&tx, task)?;
    tx.commit()?;
    Ok(())
}
