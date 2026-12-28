use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::json;

use crate::{Error, decisions, events::append, lead, worker::Outcome, workflow::Workflow};

pub enum Work {
    Lead(lead::Round),
    Task(Box<Claim>),
}

pub struct Claim {
    pub notes: Vec<String>,
    pub goal_id: Option<i64>,
    pub acceptance: Option<String>,
    pub retry_base: i64,
    pub goal: Option<serde_json::Value>,
    pub workflow: Workflow,
    pub role: String,
    pub task: i64,
    pub generation: i64,
    pub title: String,
    pub answers: Vec<serde_json::Value>,
}

// Reconcile only under the project lock. A lost child might still be running.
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

pub fn claim(
    db: &mut Connection,
    route: &str,
    team: &crate::team::Team,
) -> Result<Option<Work>, Error> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Admission and pause/stop serialize on this same write transaction.
    crate::execution::restore(&tx, false)?;
    let eligible: bool = tx.query_row(
        "SELECT state='running' AND blocked_route IS NULL
         AND NOT EXISTS(SELECT 1 FROM tasks WHERE state='needs_reconciliation' OR (state='running' AND goal IS NULL))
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
            "SELECT t.id FROM eligible_tasks t JOIN decisions d ON d.id=(
        SELECT max(id) FROM decisions WHERE task=t.id AND NOT superseded)
         WHERE t.state IN ('waiting','queued') AND t.title<>d.instruction
         ORDER BY t.id LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let continuation: Option<i64> = tx
        .query_row(
            "SELECT id FROM eligible_tasks WHERE state='queued'
             AND workflow IS NOT NULL ORDER BY coalesce((SELECT priority FROM goals WHERE id=eligible_tasks.goal),0) DESC,id LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let (selected, role) = if let Some(task) = stale.or(continuation) {
        (task, None)
    } else {
        match lead::next(&tx, route, team)? {
            lead::Action::Wait => {
                tx.commit()?;
                return Ok(None);
            }
            lead::Action::Plan(round) => {
                tx.commit()?;
                return Ok(Some(Work::Lead(round)));
            }
            lead::Action::Dispatch(task, role) => (task, Some(role)),
        }
    };
    let candidate = tx
        .query_row(
            "SELECT t.id,t.title,t.generation,d.revision,d.id,t.workflow,t.goal,t.acceptance,t.retry_base
         FROM eligible_tasks t LEFT JOIN decisions d ON d.id=(
            SELECT max(id) FROM decisions WHERE task=t.id AND NOT superseded)
         WHERE t.id=?1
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
                    r.get::<_,Option<i64>>(6)?,
                    r.get::<_,Option<String>>(7)?,
                    r.get::<_,i64>(8)?,
                ))
            },
        )
        .optional()?;
    let Some((
        task,
        title,
        previous,
        approved,
        decision,
        mut workflow,
        goal_id,
        acceptance,
        retry_base,
    )) = candidate
    else {
        tx.commit()?;
        return Ok(None);
    };

    let revision = decisions::revision(&title);
    if let Some(flow) = &mut workflow {
        flow.refresh(&revision);
    }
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

    let mut workflow = match workflow {
        Some(flow) => flow,
        None => {
            let id = role.ok_or_else(|| Error::new("unknown_agent", "Missing assignment"))?;
            Workflow::assigned("team", &title, vec![team.step(&id)?])
        }
    };
    let role = workflow.step.clone();
    let agent = &workflow.current().agent;
    tx.execute("INSERT OR IGNORE INTO role_limits(role,slots,model) SELECT ?1,1,coalesce((SELECT model FROM role_limits WHERE role=?2),?3,route) FROM supervisor",params![role,agent.role,agent.model])?;
    let model: String = tx.query_row(
        "SELECT model FROM role_limits WHERE role=?1",
        [&role],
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
    workflow.started = true;
    let notes = crate::operator::task_notes(&tx, task, &revision, generation)?;
    let answers = answers(&tx, task, &revision)?;

    tx.execute(
        "UPDATE tasks SET state='running',generation=?2,workflow=?3 WHERE id=?1",
        params![task, generation, workflow],
    )?;
    let goal = if let Some(id) = goal_id {
        let inputs=tx.prepare("SELECT p.id,p.title,p.evidence FROM dependencies d JOIN tasks p ON p.id=d.prerequisite WHERE d.task=?1 ORDER BY p.id")?
            .query_map([task],|r|Ok(json!({"id":format!("t{}",r.get::<_,i64>(0)?),"title":r.get::<_,String>(1)?,"result":r.get::<_,Option<String>>(2)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Some(tx.query_row("SELECT title,criteria FROM goals WHERE id=?1",[id],|r|Ok(json!({"id":format!("g{id}"),"title":r.get::<_,String>(0)?,"criteria":r.get::<_,String>(1)?,"prerequisites":inputs})))?)
    } else {
        None
    };
    tx.execute(
        "INSERT INTO runs(task,generation,revision,route,state,role) VALUES (?1,?2,?3,?4,'launching',?5)",
        params![task, generation, revision, model,role],
    )?;
    append(
        &tx,
        "task.running",
        json!({"task_id":format!("t{task}"),"generation":generation,"revision":revision,"role":role}),
    )?;
    tx.commit()?;
    Ok(Some(Work::Task(Box::new(Claim {
        notes,
        goal_id,
        acceptance,
        retry_base,
        goal,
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
    scope: Option<&str>,
) -> Result<(), Error> {
    let claim = match work {
        Work::Lead(round) => return lead::finish(db, round, outcome, session, scope),
        Work::Task(claim) => claim,
    };
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (task, generation) = (claim.task, claim.generation);
    let current: Option<(String, Workflow)> = tx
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
    if changed {
        workflow.refresh(&decisions::revision(&title));
    }
    let attempts = generation - claim.retry_base;
    let (state, evidence, error) = match &outcome {
        Outcome::Ambiguous => ("needs_reconciliation", None, Some("unconfirmed_exit")),
        Outcome::Interrupted => ("interrupted", None, Some("stopped")),
        Outcome::Exhausted(delay) => {
            crate::execution::block(&tx, *delay, &claim.role)?;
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
        Outcome::Question { .. } if attempts - workflow.outputs.len() as i64 >= 4 => {
            ("failed", None, Some("attempt_limit"))
        }
        Outcome::Question { .. } => ("waiting", None, None),
        Outcome::Completed(value) => {
            if workflow.advance(value) {
                ("done", Some(value.clone()), None)
            } else {
                append(
                    &tx,
                    "workflow.step_requested",
                    json!({"task_id":format!("t{task}"),"role":workflow.step,"generation":generation}),
                )?;
                ("queued", None, None)
            }
        }
        _ => ("failed", None, Some("invalid_payload")),
    };
    if tx.execute(
        "UPDATE runs SET state=?3,session=?4 WHERE task=?1 AND generation=?2
         AND state IN ('running','launching') AND revision=?5 AND role=?6",
        params![
            task,
            generation,
            state,
            session,
            decisions::revision(&claim.title),
            claim.role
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

    if let Some(id) = claim.goal_id {
        if state == "done" {
            tx.execute(
                "UPDATE goals SET state=CASE
                    WHEN NOT EXISTS(SELECT 1 FROM tasks t WHERE t.goal=goals.id AND t.cycle=goals.cycle AND t.state<>'done') THEN 'assessing'
                    WHEN mode='manual' THEN 'task_pending' ELSE state END
                 WHERE id=?1 AND state='active'",[id]
            )?;
            append(
                &tx,
                "goal.advanced",
                json!({"goal_id":format!("g{id}"),"task_id":format!("t{task}")}),
            )?;
        } else if matches!(state, "failed" | "interrupted" | "needs_reconciliation")
            && tx.execute(
                "UPDATE goals SET state='blocked',assessment=?2 WHERE id=?1 AND state='active'",
                params![id, error],
            )? == 1
        {
            append(
                &tx,
                "goal.blocked",
                json!({"goal_id":format!("g{id}"),"task_id":format!("t{task}"),"error":error}),
            )?;
        }
    }
    crate::team::save_session(
        &tx,
        scope,
        session,
        !changed && matches!(state, "queued" | "waiting" | "done"),
    )?;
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
