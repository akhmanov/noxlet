use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::json;

use crate::{
    Error, decisions,
    events::append,
    lead::{self, Role},
    worker::Outcome,
    workflow::{Transition, Workflow},
};

pub enum Work {
    Lead(lead::Round),
    Task(Box<Claim>),
}

pub struct Claim {
    pub review_input: Option<serde_json::Value>,
    pub goal: Option<serde_json::Value>,
    pub restricted: bool,
    pub workflow: Option<Workflow>,
    pub role: Role,
    pub task: i64,
    pub generation: i64,
    pub title: String,
    pub answers: Vec<serde_json::Value>,
}

// Reconcile only under the project lock. A lost child may still use the checkout.
pub fn recover(tx: &Transaction<'_>) -> Result<(), Error> {
    let mut stmt = tx.prepare("SELECT id,generation FROM tasks WHERE state='running'")?;
    let lost = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (task, generation) in lost {
        tx.execute(
            "UPDATE runs SET state='needs_reconciliation' WHERE task=?1 AND generation=?2",
            [task, generation],
        )?;
        tx.execute(
            "UPDATE tasks SET state='needs_reconciliation',error='lost_owner' WHERE id=?1",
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

pub fn claim(db: &mut Connection, route: &str, enabled: bool) -> Result<Option<Work>, Error> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Admission and pause/stop serialize on this same write transaction.
    crate::execution::restore(&tx, false)?;
    let eligible: bool = tx.query_row(
        "SELECT state='running' AND blocked_route IS NULL
         AND NOT EXISTS(SELECT 1 FROM tasks WHERE state IN ('needs_reconciliation','running'))
         AND NOT EXISTS(SELECT 1 FROM lead_rounds WHERE state IN ('needs_reconciliation','running','launching'))
         FROM supervisor",
        [],
        |r| r.get(0),
    )?;
    if !eligible {
        tx.commit()?;
        return Ok(None);
    }
    // Refresh changed questions before exposing the ready window to the lead.
    let stale: Option<i64> = tx
        .query_row(
            "SELECT t.id FROM tasks t JOIN decisions d ON d.id=(
        SELECT max(id) FROM decisions WHERE task=t.id AND NOT superseded)
         WHERE t.state IN ('waiting','queued') AND t.title<>d.instruction
           AND (json_extract(t.workflow,'$.checks') IS NULL OR (SELECT profile='engineering' FROM supervisor))
         ORDER BY t.id LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let continuation: Option<i64> = tx
        .query_row(
            "SELECT id FROM tasks WHERE state='queued'
        AND json_extract(workflow,'$.started')=1
        AND (json_extract(workflow,'$.checks') IS NULL OR (SELECT profile='engineering' FROM supervisor)) ORDER BY id LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let (selected, role) = if enabled && stale.is_none() && continuation.is_none() {
        match lead::next(&tx, route)? {
            lead::Action::Wait => {
                tx.commit()?;
                return Ok(None);
            }
            lead::Action::Plan(round) => {
                tx.commit()?;
                return Ok(Some(Work::Lead(round)));
            }
            lead::Action::Dispatch(task, role) => (Some(task), role),
        }
    } else {
        (stale.or(continuation), Role::Analyst)
    };
    let candidate = tx
        .query_row(
            "SELECT t.id,t.title,t.generation,d.revision,d.id,t.workflow,t.mission IS NOT NULL
         FROM tasks t LEFT JOIN decisions d ON d.id=(
            SELECT max(id) FROM decisions WHERE task=t.id AND NOT superseded)
         WHERE (?1 IS NULL OR t.id=?1)
            AND (json_extract(t.workflow,'$.checks') IS NULL OR (SELECT profile='engineering' FROM supervisor))
            AND ((t.state='queued' AND (d.id IS NULL OR d.answer IS NOT NULL))
            OR (t.state='waiting' AND d.instruction<>t.title))
         ORDER BY t.id LIMIT 1",
            [selected],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, Option<Workflow>>(5)?,
                    r.get::<_,bool>(6)?,
                ))
            },
        )
        .optional()?;
    let Some((task, title, previous, approved, decision, mut workflow, mission)) = candidate else {
        tx.commit()?;
        return Ok(None);
    };
    let revision = decisions::revision(&title);
    let role = if let Some(flow) = &mut workflow {
        flow.refresh(&revision);
        flow.step
    } else {
        role
    };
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
        tx.execute(
            "UPDATE tasks SET workflow=?2 WHERE id=?1",
            params![task, workflow],
        )?;
        decisions::request(
            &tx,
            task,
            previous,
            &title,
            "The instruction changed. What guidance applies to the revised task?",
            &[],
            None,
        )?;
        tx.commit()?;
        return Ok(None);
    }
    let generation = previous + 1;
    if role == Role::Developer && workflow.as_ref().is_none_or(|f| f.checks.is_none()) {
        return Err(Error::new(
            "execution_denied",
            "Developer requires an engineering workflow",
        ));
    }
    if let Some(flow) = &mut workflow {
        flow.started = true;
    }
    let answers = answers(&tx, task, &revision)?;
    let restricted:bool=tx.query_row(
        "UPDATE tasks SET state='running',generation=?2,workflow=?3,
            restricted=restricted OR mission IS NOT NULL OR (SELECT profile='no-tools' FROM supervisor)
         WHERE id=?1 RETURNING restricted",
        params![task, generation, workflow],|r|r.get(0),
    )?;
    let goal = if mission {
        Some(tx.query_row(
            "SELECT goals.title,goals.criteria FROM goals JOIN missions ON missions.goal=goals.id
            JOIN tasks ON tasks.mission=missions.id WHERE tasks.id=?1",
            [task],
            |r| Ok(json!({"title":r.get::<_,String>(0)?,"criteria":r.get::<_,String>(1)?})),
        )?)
    } else {
        None
    };
    tx.execute(
        "INSERT INTO runs(task,generation,revision,route,state,role) VALUES (?1,?2,?3,?4,'launching',?5)",
        params![task, generation, revision, route,role.name()],
    )?;
    append(
        &tx,
        "task.running",
        json!({"task_id":format!("t{task}"),"generation":generation,"revision":revision,"role":role}),
    )?;
    tx.commit()?;
    Ok(Some(Work::Task(Box::new(Claim {
        review_input: None,
        goal,
        restricted,
        workflow,
        role,
        task,
        generation,
        title,
        answers,
    }))))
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

pub fn launched(db: &mut Connection, work: &Work, pid: u32) -> Result<(), Error> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let claim = match work {
        Work::Lead(round) => {
            if tx.execute(
                "UPDATE lead_rounds SET pid=?2,state='running' WHERE id=?1 AND state='launching'",
                params![round.id, pid],
            )? != 1
            {
                return Err(Error::new("stale_attempt", "Lost lead ownership"));
            }
            append(
                &tx,
                "worker.started",
                json!({"role":"lead","round":round.id,"pid":pid}),
            )?;
            tx.commit()?;
            return Ok(());
        }
        Work::Task(claim) => claim,
    };
    if tx.execute(
        "UPDATE runs SET pid=?3,state='running' WHERE task=?1 AND generation=?2 AND state='launching'",
        params![claim.task,claim.generation,pid],
    )?!=1 {
        return Err(Error::new("stale_attempt","Lost ownership before launch acknowledgement"));
    }
    append(
        &tx,
        "worker.started",
        json!({"task_id":format!("t{}",claim.task),"generation":claim.generation,"pid":pid}),
    )?;
    tx.commit()?;
    Ok(())
}

pub fn finish(
    db: &mut Connection,
    work: &Work,
    outcome: Outcome,
    session: Option<&str>,
) -> Result<(), Error> {
    let claim = match work {
        Work::Lead(round) => return lead::finish(db, round, outcome, session),
        Work::Task(claim) => claim,
    };
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (task, generation) = (claim.task, claim.generation);
    let current: Option<(String, Option<Workflow>)> = tx
        .query_row(
            "SELECT title,workflow FROM tasks WHERE id=?1 AND generation=?2 AND state='running'",
            [task, generation],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((title, mut workflow)) = current else {
        return Err(Error::new("stale_attempt", "Attempt is no longer current"));
    };
    if workflow != claim.workflow {
        return Err(Error::new(
            "stale_attempt",
            "Workflow changed during execution",
        ));
    }
    let changed = title != claim.title;
    if changed && let Some(flow) = &mut workflow {
        flow.refresh(&decisions::revision(&title));
    }
    let required = if workflow.is_some() { 2 } else { 1 };
    let (state, evidence, error) = match (&outcome, &mut workflow) {
        (Outcome::Ambiguous, _) => ("needs_reconciliation", None, Some("unconfirmed_exit")),
        (Outcome::Interrupted, _) => ("interrupted", None, Some("stopped")),
        (Outcome::Exhausted(delay), _) => {
            crate::execution::block(&tx, *delay)?;
            append(
                &tx,
                "provider.exhausted",
                json!({"task_id":format!("t{task}")}),
            )?;
            ("failed", None, Some("provider_exhausted"))
        }
        _ if changed
            && generation + required > claim.workflow.as_ref().map_or(4, Workflow::attempts) =>
        {
            ("failed", None, Some("attempt_limit"))
        }
        _ if changed => ("waiting", None, None),
        (Outcome::Failed(reason), _) => ("failed", None, Some(*reason)),
        (_, Some(flow)) => match flow.advance(&tx, claim, &outcome, session)? {
            Transition::Queued => ("queued", None, None),
            Transition::Waiting => ("waiting", None, None),
            Transition::Done(value) => ("done", Some(value), None),
            Transition::Failed(code) => ("failed", None, Some(code)),
        },
        (Outcome::Completed(value), None) => ("done", Some(value.clone()), None),
        (Outcome::Question { .. }, None) if generation >= 4 => {
            ("failed", None, Some("attempt_limit"))
        }
        (Outcome::Question { .. }, None) => ("waiting", None, None),
        _ => ("failed", None, Some("invalid_payload")),
    };
    if tx.execute(
        "UPDATE runs SET state=?3,session=?4 WHERE task=?1 AND generation=?2
         AND state IN ('running','launching','checking') AND revision=?5 AND role=?6",
        params![
            task,
            generation,
            state,
            session,
            decisions::revision(&claim.title),
            claim.role.name()
        ],
    )? != 1
    {
        return Err(Error::new("stale_attempt", "Attempt is no longer current"));
    }
    tx.execute(
        "UPDATE tasks SET state=?2,evidence=?3,error=?4,workflow=?5 WHERE id=?1",
        params![task, state, evidence, error, workflow],
    )?;
    append(
        &tx,
        &format!("task.{state}"),
        json!({"task_id":format!("t{task}"),"generation":generation,"error":error}),
    )?;
    if state == "done" && claim.workflow.as_ref().is_some_and(|f| f.checks.is_some()) {
        crate::engineering::receipt(&tx, task)?;
    }
    if state == "done" && claim.goal.is_some() {
        tx.execute("UPDATE missions SET ready=1 WHERE enabled AND remaining>0 AND id=(SELECT mission FROM tasks WHERE id=?1)",[task])?;
    }
    if state == "waiting" {
        if changed {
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
