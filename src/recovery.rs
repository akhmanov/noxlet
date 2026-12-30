//! A failed child gets at most one autonomous recovery. The original run is immutable.
use crate::{
    Error,
    assignment::Step,
    collaboration as channel, cycle, decisions,
    events::append,
    jobs::Claim,
    member,
    team::{Agent, Team, Tools},
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::{Value, json};

// Only acknowledged project work can leave local writes here. Lost ownership
// has a stronger, project-wide barrier until exact reconciliation.
pub const WRITERS: &str = "SELECT w.id,w.member,w.generation,w.instruction,w.delivery,w.thread,w.error,
    coalesce(w.root,w.id) AS root, w.assignment->>'$.workspace.path' AS path,
    CASE WHEN w.delivery IS NULL THEN 't' ELSE 'x' END||w.id AS job
    FROM jobs w JOIN runs r ON r.task=w.id AND r.generation=w.generation
    WHERE w.state IN ('failed','interrupted') AND r.pid IS NOT NULL AND r.state=w.state
    AND w.error IS NOT NULL AND w.assignment->>'tools'='project' AND w.assignment->>'recovery' IS NULL";
pub const UNINSPECTED: &str = "NOT EXISTS(SELECT 1 FROM events e WHERE e.type IN ('cycle.resolved','workspace.inspected')
    AND coalesce(e.data->>'task_id',e.data->>'delivery_id')=f.job AND e.data->>'generation'=f.generation)";

// Used by both claim and the operator's queue inventory. No charge for a hold.
pub fn held_sql() -> String {
    format!(
        "(j.assignment->>'tools'='project' AND EXISTS(SELECT 1 FROM ({WRITERS}) f
        WHERE f.path IS (j.assignment->>'$.workspace.path') AND {UNINSPECTED}))"
    )
}

pub fn holds(db: &Connection) -> Result<Vec<Value>, Error> {
    let mut q = db.prepare(&format!(
        "SELECT job,generation,path,error FROM ({WRITERS}) f WHERE {UNINSPECTED} ORDER BY id"
    ))?;
    Ok(q.query_map([],|r|Ok(json!({"job":r.get::<_,String>(0)?,"generation":r.get::<_,i64>(1)?,"workspace":r.get::<_,Option<String>>(2)?,"error":r.get::<_,String>(3)?})))?.collect::<rusqlite::Result<_>>()?)
}

pub fn inspect(
    p: &crate::project::Project,
    id: &str,
    generation: i64,
    reason: &str,
) -> Result<Value, Error> {
    member::check_text("reason", reason, 2048, false)?;
    let conflict = || {
        Error::new(
            "inspection_conflict",
            "Check the held job and generation and reconcile uncertain processes first",
        )
    };
    if !crate::store::exists(p)? {
        return Err(conflict());
    }
    let _lock = crate::store::stopped(p)?;
    crate::store::write(p, |tx| {
        let (job,thread):(i64,i64)=tx.query_row(&format!("SELECT id,thread FROM ({WRITERS}) f WHERE job=?1 AND generation=?2 AND {UNINSPECTED}
            AND NOT EXISTS(SELECT 1 FROM jobs WHERE state IN ('running','needs_reconciliation'))"),params![id,generation],|r|Ok((r.get(0)?,r.get(1)?))).optional()?.ok_or_else(conflict)?;
        let record = decisions::insert(
            tx,
            &decisions::Record {
                title: format!("Inspected workspace effects of {id} #{generation}"),
                reason: reason.into(),
                alternatives: vec![],
            },
            "operator",
            Some(job),
            Some(thread),
            None,
            Some(generation),
        )?;
        append(
            tx,
            "workspace.inspected",
            json!({"job":job,"generation":generation,"record":record["id"]}),
        )?;
        Ok(record)
    })
}

// Explicit inspection permits new work, not an identical autonomous replay
// under a new key. Check both new requests and pre-existing queued siblings.
pub fn check_effects(
    db: &Connection,
    step: &Step,
    origin: Option<i64>,
    title: &str,
    body: Option<&str>,
) -> Result<(), Error> {
    if step.agent.tools == Tools::None {
        return Ok(());
    }
    let path = step.workspace.as_ref().and_then(|w| w.path.to_str());
    if db.query_row(&format!("SELECT EXISTS(SELECT 1 FROM ({WRITERS}) f WHERE f.path IS ?1 AND ({UNINSPECTED}
      OR (f.root=(SELECT coalesce(root,id) FROM jobs WHERE id=?2) AND f.member=?3 AND f.instruction=?4||coalesce(char(10)||?5,''))))"),params![path,origin,step.name,title,body],|r|r.get::<_,bool>(0))? {return Err(conflict());}
    Ok(())
}

// Match the current failed generation, not a prior attempt or a proposed substitute.
pub const RESOLVED_FAILURES: &str = "SELECT j.id,coalesce(j.root,j.id) AS root,
    e.data->>'replacement' AS replacement,e.data->>'record' AS resolution
    FROM events e JOIN jobs j ON j.id=CAST(substr(e.data->>'task_id',2) AS INTEGER)
    WHERE e.type='cycle.resolved' AND e.data->>'task_id'='t'||j.id
      AND e.data->>'generation'=j.generation AND j.state='failed' AND j.delivery IS NULL";

pub fn resolved_count(db: &Connection, root: Option<i64>) -> Result<i64, Error> {
    Ok(db.query_row(
        &format!("SELECT count(*) FROM ({RESOLVED_FAILURES}) WHERE ?1 IS NULL OR root=?1"),
        [root],
        |r| r.get(0),
    )?)
}

pub fn class(error: &str) -> &'static str {
    match error {
        "provider_transient" | "timeout" => "transient",
        "invalid_output" | "invalid_result" | "output_limit" | "reply_required" => "model",
        "implementation_failed" => "implementation",
        "unconfirmed_exit" | "lost_owner" | "stopped" | "uncertain_effects" => "uncertain",
        "provider_exhausted" => "cooldown",
        "policy_denied" | "tool_denied" | "recipient_denied" | "run_limit" | "attempt_limit"
        | "cycle_closed" | "session_conflict" | "workspace_changed" | "recovery_conflict" => {
            "policy"
        }
        _ => "execution",
    }
}

fn safe(agent: &Agent) -> bool {
    agent.tools == Tools::None || agent.recovery.is_some()
}

pub fn effects(agent: &Agent, error: &str) -> &'static str {
    if class(error) == "uncertain" || !safe(agent) {
        "unknown"
    } else if agent.tools == Tools::None {
        "text_only"
    } else {
        "review_contract"
    }
}

pub fn recipients(team: &Team, c: &Claim) -> Vec<String> {
    if c.synthesis {
        return vec![];
    }
    channel::recipients(team, c)
        .into_iter()
        .filter(|to| {
            c.assignment.agent.permissions.recover.contains(to)
                && team.agents[&c.assignment.name]
                    .permissions
                    .recover
                    .contains(to)
                && team.agents.get(to).is_some_and(safe)
        })
        .collect()
}

fn conflict() -> Error {
    Error::new(
        "recovery_conflict",
        "Check the failed generation, replacement and remaining recovery allowance",
    )
}

// Replaying a receipt is harmless. A new task to the same worker must not bypass recovery.
pub fn check_new(tx: &Transaction<'_>, parent: i64, to: &str) -> Result<(), Error> {
    if tx.query_row("SELECT EXISTS(SELECT 1 FROM jobs j WHERE j.parent=?1 AND j.member=?2
        AND j.state IN ('failed','interrupted','needs_reconciliation','rejected')
        AND NOT EXISTS(SELECT 1 FROM events WHERE type='cycle.resolved' AND data->>'task_id'='t'||j.id AND data->>'generation'=j.generation))",
        params![parent,to],|r|r.get::<_,bool>(0))? {return Err(conflict());}
    Ok(())
}

// Match both ends of a delegation at the failed revision. Never infer authority from a role name.
fn permitted(db: &Transaction<'_>, team: &Team, task: i64, retry: bool) -> Result<bool, Error> {
    let row=db.query_row("SELECT p.assignment,j.assignment,j.instruction,r.revision,j.error
        FROM jobs j JOIN jobs p ON p.id=j.parent
        JOIN runs r ON r.task=j.id AND r.generation=j.generation
        WHERE j.id=?1 AND r.state='failed' AND j.delivery IS NULL AND j.parent_generation>p.retry_base AND NOT p.synthesis
        AND p.state IN ('queued','running','blocked','waiting')
        AND NOT EXISTS(SELECT 1 FROM events WHERE type IN ('recovery.revoked','cycle.resolved') AND data->>'task_id'='t'||j.id AND data->>'generation'=j.generation)
        AND ((NOT ?2 AND j.state='failed' AND j.retry_base=0) OR (?2 AND j.state='queued' AND j.retry_base=j.generation))
        AND NOT EXISTS(SELECT 1 FROM jobs WHERE parent=j.id)
        AND NOT EXISTS(SELECT 1 FROM posts WHERE origin=j.id)", params![task,retry],|r|{
            Ok((r.get::<_,Step>(0)?,r.get::<_,Step>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,Option<String>>(4)?))
        }).optional()?;
    let Some((parent, child, brief, original, error)) = row else {
        return Ok(false);
    };
    let Some(lead) = team.agents.get(&parent.name) else {
        return Ok(false);
    };
    let Some(current) = team.agents.get(&child.name) else {
        return Ok(false);
    };
    let eligible = if retry {
        child.agent.tools == Tools::None
    } else {
        matches!(
            error.as_deref(),
            Some(
                "provider_transient"
                    | "provider_error"
                    | "timeout"
                    | "worker_exit"
                    | "invalid_result"
                    | "invalid_output"
                    | "output_limit"
                    | "worker_failed"
            )
        )
    };
    Ok(eligible
        && decisions::revision(&brief) == original
        && safe(&child.agent)
        && current == &child.agent
        && lead.tools == Tools::Project
        && parent.agent.permissions.recover.contains(&child.name)
        && lead.permissions.recover.contains(&child.name)
        && channel::authorized(db, task, team)?)
}

fn used(db: &Connection, id: &str) -> Result<bool, Error> {
    Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE type IN ('recovery.retry','recovery.replaced','cycle.resolved') AND (data->>'task_id'=?1 OR data->>'replacement'=?1))",[id],|r|r.get(0))?)
}

pub fn inspectable_timeout(db: &Connection, job: i64) -> Result<bool, Error> {
    let current=db.query_row("SELECT j.instruction,r.revision FROM jobs j JOIN runs r ON r.task=j.id AND r.generation=j.generation
        WHERE j.id=?1 AND j.error='timeout' AND r.state='failed' AND r.pid IS NOT NULL AND r.intent IS NULL
        AND j.assignment->>'tools'='project' AND j.assignment->>'recovery' IS NULL
        AND NOT EXISTS(SELECT 1 FROM jobs WHERE parent=j.id OR state IN ('running','needs_reconciliation'))
        AND NOT EXISTS(SELECT 1 FROM posts WHERE origin=j.id)
        AND EXISTS(SELECT 1 FROM events WHERE type='task.failed' AND data->>'task_id'='t'||j.id AND data->>'generation'=j.generation AND data->>'error'='timeout')",
        [job],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).optional()?;
    Ok(
        current
            .is_some_and(|(instruction, revision)| decisions::revision(&instruction) == revision)
            && !used(db, &format!("t{job}"))?,
    )
}

pub fn describe(db: &Connection, row: &mut Value) -> Result<(), Error> {
    if let Some(error) = row["error"]
        .as_str()
        .or_else(|| (row["state"] == "needs_reconciliation").then_some("lost_owner"))
    {
        let step: Step = db.query_row(
            "SELECT assignment FROM jobs WHERE 't'||id=?1",
            [row["id"].as_str().unwrap()],
            |r| r.get(0),
        )?;
        let effect = effects(&step.agent, error);
        row["failure_class"] = json!(class(error));
        row["effects"] = json!(effect);
    }
    let id = row["id"].as_str().unwrap();
    let link=db.query_row("SELECT data->>'task_id',data->>'replacement',data->>'generation',data->>'record',data->>'inspected_revision' FROM events
        WHERE type IN ('recovery.replaced','cycle.resolved') AND (data->>'task_id'=?1 OR data->>'replacement'=?1) ORDER BY sequence DESC LIMIT 1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,Option<String>>(1)?,r.get::<_,i64>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,Option<String>>(4)?))).optional()?;
    if let Some((source, replacement, generation, record, inspected)) = link {
        if let Some(rev) = inspected {
            row["inspected_revision"] = json!(rev);
        } else if source == id {
            row["replacement"] = json!(replacement);
        } else {
            row["replaces"] = json!(source);
        }
        row["failed_generation"] = json!(generation);
        row["resolution"] = json!(record);
    }
    Ok(())
}

fn owned(
    tx: &Transaction<'_>,
    team: &Team,
    c: &Claim,
    id: &str,
    generation: i64,
) -> Result<(i64, String), Error> {
    let (task,to)=tx.query_row(
        "SELECT id,member FROM jobs WHERE 't'||id=?1 AND parent=?2 AND generation=?3 AND state='failed'",
        params![id,c.task,generation],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?))
    ).optional()?.ok_or_else(conflict)?;
    if !recipients(team, c).contains(&to) || !permitted(tx, team, task, false)? {
        return Err(member::denied());
    }
    Ok((task, to))
}

pub fn replace(
    tx: &Transaction<'_>,
    team: &Team,
    c: &Claim,
    id: &str,
    generation: i64,
    title: &str,
    body: Option<&str>,
) -> Result<Value, Error> {
    let (task, to) = owned(tx, team, c, id, generation)?;
    if used(tx, id)? {
        return Err(conflict());
    }
    let new = channel::delegate(tx, team, c, &to, title, body, true)?;
    let replacement = format!("t{new}");
    let instruction: String =
        tx.query_row("SELECT instruction FROM jobs WHERE id=?1", [new], |r| {
            r.get(0)
        })?;
    append(
        tx,
        "recovery.replaced",
        json!({"job":task,"generation":generation,"replacement":replacement,"revision":decisions::revision(&instruction),"parent":format!("t{}",c.task)}),
    )?;
    Ok(json!({"id":replacement,"replaces":id,"failed_generation":generation,"member":to}))
}

pub fn accept(
    tx: &Transaction<'_>,
    team: &Team,
    c: &Claim,
    id: &str,
    generation: i64,
    replacement: &str,
    reason: &str,
) -> Result<Value, Error> {
    let (task, to) = owned(tx, team, c, id, generation)?;
    let valid:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM events e JOIN jobs b ON 't'||b.id=e.data->>'replacement'
        JOIN runs r ON r.task=b.id AND b.generation=r.generation AND r.revision=e.data->>'revision' AND r.state='done'
        WHERE e.type='recovery.replaced' AND e.data->>'task_id'=?1 AND e.data->>'generation'=?2
        AND e.data->>'replacement'=?3 AND b.state='done' AND b.parent=?4 AND b.member=?5 AND b.retry_base=0
        AND NOT EXISTS(SELECT 1 FROM events WHERE type='cycle.resolved' AND data->>'task_id'=?1))",
        params![id,generation,replacement,c.task,to],|r|r.get(0))?;
    if !valid {
        return Err(conflict());
    }
    let record = decisions::insert(
        tx,
        &decisions::Record {
            title: format!("Accepted {replacement} for {id} #{generation}"),
            reason: reason.to_owned(),
            alternatives: vec![],
        },
        &c.assignment.name,
        Some(task),
        Some(c.thread),
        None,
        Some(generation),
    )?;
    let series = cycle::budget(tx, c.task)?.map(|s| s["id"].clone());
    append(
        tx,
        "cycle.resolved",
        json!({"job":task,"generation":generation,"series":series,"replacement":replacement,"record":record["id"],"actor":c.assignment.name}),
    )?;
    Ok(json!({"id":record["id"],"task":id,"replacement":replacement,"generation":generation}))
}

/// Called after recording the failed generation and before releasing any wait edges.
pub fn on_failure(
    tx: &Transaction<'_>,
    team: &Team,
    c: &Claim,
    error: &str,
) -> Result<bool, Error> {
    let id = format!("t{}", c.task);
    if c.delivery.is_some() || !permitted(tx, team, c.task, false)? || used(tx, &id)? {
        return Ok(false);
    }
    let available = channel::remaining(tx, c.task, team)?;
    if cycle::allow(tx, c.task).is_err() {
        return Ok(false);
    }
    if available >= 1
        && error == "provider_transient"
        && c.assignment.agent.tools == Tools::None
        && c.generation == 1
    {
        tx.execute("UPDATE jobs SET state='queued',retry_base=generation,error=NULL,evidence=NULL WHERE id=?1",[c.task])?;
        append(
            tx,
            "recovery.retry",
            json!({"job":c.task,"generation":c.generation,"error":error}),
        )?;
        append(
            tx,
            "task.queued",
            json!({"job":c.task,"generation":c.generation,"automatic":true}),
        )?;
        return Ok(true);
    }
    let kind = if available >= 2 {
        "recovery.available"
    } else {
        "recovery.exhausted"
    };
    append(
        tx,
        kind,
        json!({"job":c.task,"generation":c.generation,"remaining":available}),
    )?;
    Ok(false)
}

// Readers use the supervisor's last loaded policy, never edits to a live configuration.
pub fn reload(tx: &Transaction<'_>, team: &Team) -> Result<(), Error> {
    let mut q=tx.prepare("SELECT j.id,j.generation,EXISTS(SELECT 1 FROM events WHERE type='recovery.replaced' AND data->>'task_id'='t'||j.id)
        FROM jobs j JOIN jobs p ON p.id=j.parent WHERE j.state='failed' AND p.state IN ('queued','blocked','waiting')
        AND EXISTS(SELECT 1 FROM events WHERE type='recovery.available' AND data->>'task_id'='t'||j.id AND data->>'generation'=j.generation)
        AND NOT EXISTS(SELECT 1 FROM events WHERE type IN ('cycle.resolved','recovery.revoked') AND data->>'task_id'='t'||j.id)")?;
    for row in q.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, bool>(2)?,
        ))
    })? {
        let (task, generation, linked) = row?;
        if !permitted(tx, team, task, false)?
            || channel::remaining(tx, task, team)? < if linked { 0 } else { 2 }
        {
            append(
                tx,
                "recovery.revoked",
                json!({"job":task,"generation":generation}),
            )?;
            cycle::settled(tx, task)?;
        }
    }
    Ok(())
}

/// A pending check still belongs to the returning parent, never to an unrelated project inspector.
pub fn manager(db: &Connection, id: &str) -> Result<Option<String>, Error> {
    Ok(db.query_row("SELECT 't'||p.id FROM jobs j JOIN jobs p ON p.id=j.parent
        JOIN events e ON e.type='recovery.available' AND e.data->>'task_id'=?1 AND e.data->>'generation'=j.generation
        LEFT JOIN events link ON link.type='recovery.replaced' AND link.data->>'task_id'=?1
        LEFT JOIN jobs b ON 't'||b.id=link.data->>'replacement'
        WHERE 't'||j.id=?1 AND j.state='failed' AND p.state IN ('queued','running','blocked') AND NOT p.synthesis
          AND NOT EXISTS(SELECT 1 FROM events WHERE type IN ('recovery.revoked','cycle.resolved') AND data->>'task_id'=?1)
          AND (b.id IS NULL OR b.state IN ('queued','running','blocked','done'))",
        [id],|r|r.get(0)).optional()?)
}

/// A stopped operator retry is a distinct, explicit authorization.
pub fn dispatch(db: &Transaction<'_>, team: &Team, task: i64) -> Result<bool, Error> {
    let source=db.query_row("SELECT a.id,e.type,j.instruction,e.data->>'revision',a.generation=e.data->>'generation' AND a.assignment=j.assignment
        FROM events e JOIN jobs a ON 't'||a.id=e.data->>'task_id' JOIN jobs j ON j.id=?1
        WHERE (e.type='recovery.replaced' AND e.data->>'replacement'='t'||?1 AND j.retry_base=0)
        OR (e.type='recovery.retry' AND a.id=?1 AND a.generation=e.data->>'generation') LIMIT 1",[task],|r|{
            Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,bool>(4)?))
        }).optional()?;
    let Some((source, kind, instruction, revision, same_assignment)) = source else {
        return Ok(true);
    };
    let retry = kind == "recovery.retry";
    Ok(same_assignment
        && (retry || revision == Some(decisions::revision(&instruction)))
        && permitted(db, team, source, retry)?)
}
