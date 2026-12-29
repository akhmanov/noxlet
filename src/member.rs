//! Commands accepted only on an authenticated worker attempt channel.
use crate::{
    Error, collaboration as channel, conversation, decisions, jobs::Claim, store, team::Team,
};
use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Serialize, Deserialize)]
#[serde(tag = "command", deny_unknown_fields)]
pub enum Request {
    Replace {
        id: String,
        generation: i64,
        key: String,
        title: String,
        body: Option<String>,
    },
    Accept {
        id: String,
        generation: i64,
        key: String,
        replacement: String,
        reason: String,
    },
    Cycle {
        key: String,
        choice: crate::cycle::Choice,
    },
    Identity,
    Team,
    Help,
    Tasks {
        id: Option<String>,
    },
    Thread {
        id: String,
    },
    Records {
        task: Option<String>,
        id: Option<String>,
    },
    Report(crate::trace::Options),
    Status,
    Answer {
        id: String,
    },
    Task {
        to: String,
        title: String,
        body: Option<String>,
        key: Option<String>,
        wait: bool,
    },
    Send {
        to: String,
        text: String,
        ask: bool,
        key: Option<String>,
    },
    Decide {
        record: decisions::Record,
        supersedes: Option<String>,
        key: Option<String>,
    },
    Question {
        question: String,
        options: Vec<String>,
        recommendation: Option<String>,
    },
    Yield {
        after: Vec<String>,
    },
    Complete {
        result: String,
    },
    Fail {
        reason: String,
        #[serde(default)]
        kind: FailureKind,
    },
}

#[derive(Clone, Copy, Default, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FailureKind {
    #[default]
    Execution,
    Implementation,
    Uncertain,
}

pub const RESULT_LIMIT: usize = 32768;
pub fn check_text(field: &str, value: &str, limit: usize, multiline: bool) -> Result<(), Error> {
    let reason = if value.trim().is_empty() {
        "blank"
    } else if value.len() > limit {
        "too long"
    } else if value
        .chars()
        .any(|c| c.is_control() && !(multiline && matches!(c, '\n' | '\t' | '\r')))
    {
        "disallowed control character"
    } else {
        return Ok(());
    };
    let hint = if field == "title" {
        "Use a short single line and --body-stdin for details."
    } else {
        "Use nonempty UTF-8 within the limit."
    };
    Err(Error::new(
        &format!("invalid_{field}"),
        format!(
            "{field}: {reason} ({} bytes, limit {limit}). {hint}",
            value.len()
        ),
    ))
}

pub fn denied() -> Error {
    Error::new(
        "member_denied",
        "This operation is unavailable to this member",
    )
}

fn scope(tx: &Transaction<'_>, team: &Team, c: &Claim) -> Result<(bool, i64), Error> {
    let all = c.assignment.agent.permissions.inspect_project
        && team
            .agents
            .get(&c.assignment.name)
            .is_some_and(|a| a.permissions.inspect_project);
    Ok((
        all,
        tx.query_row(
            "SELECT coalesce(root,id) FROM jobs WHERE id=?1",
            [c.task],
            |r| r.get(0),
        )?,
    ))
}

pub fn execute(tx: &Transaction<'_>, team: &Team, c: &Claim, req: Request) -> Result<Value, Error> {
    channel::validate(tx, c)?;
    let (all, root) = scope(tx, team, c)?;
    let revision = decisions::revision(&c.title);
    let delegate = if c.synthesis {
        vec![]
    } else {
        channel::recipients(team, c)
    };
    let communicate = if c.synthesis {
        vec![]
    } else {
        channel::contacts(team, c)
    };
    let remaining = channel::remaining(tx, c.task, team)?;
    let recover = crate::recovery::recipients(team, c);
    let current = format!("{}{}", if c.delivery.is_some() { "x" } else { "t" }, c.task);
    let thread = format!("th{}", c.thread);
    let root_id: String = tx.query_row(
        "SELECT (CASE WHEN delivery IS NULL THEN 't' ELSE 'x' END)||id FROM jobs WHERE id=?1",
        [root],
        |r| r.get(0),
    )?;
    let max: i64 = tx.query_row(
        "SELECT min(max_runs,?2) FROM jobs WHERE id=?1",
        params![root, team.max_runs],
        |r| r.get(0),
    )?;
    let mut budget = json!({"root":root_id,"max_runs_per_task":max,"unreserved_runs":remaining,"provider_quota":null,"operator_allowance":null});
    let series = crate::cycle::budget(tx, c.task)?;
    if let Some(ref info) = series {
        budget["series"] = info.clone();
    }
    match &req {
        Request::Identity | Request::Team | Request::Help => {
            let mut operations = vec![
                "whoami",
                "team",
                "status",
                "report",
                "wait",
                "thread show",
                "task list",
                "task show",
                "decision list",
                "decision show",
                "decision add",
                "complete",
                "fail",
            ];
            if !c.synthesis && c.delivery.is_none() {
                if series.is_some() && root == c.task {
                    operations.extend(["cycle next", "cycle defer", "cycle finish"]);
                }
                operations.extend(["yield", "decision request"]);
                if !delegate.is_empty() {
                    operations.push("task");
                }
                if !recover.is_empty() {
                    operations.extend(["task replace", "task accept"]);
                }
                if !communicate.is_empty() {
                    operations.extend(["send", "ask"]);
                }
            }
            if c.synthesis {
                operations.retain(|op| *op != "decision add");
            }
            let members = team
                .agents
                .keys()
                .filter(|name| {
                    all || *name == &c.assignment.name
                        || delegate.contains(name)
                        || communicate.contains(name)
                })
                .collect::<Vec<_>>();
            return Ok(
                json!({"role":"member","member":c.assignment.name,"members":members,"thread":thread,"recover":recover,
                "job":current,"task":c.delivery.is_none().then_some(current.clone()),"delegate":delegate,
                "communicate":communicate,"operations":operations,"inspect_project":all,"budget":budget}),
            );
        }
        Request::Report(options) => {
            if options.selected() {
                return options.report(tx, (!all).then_some(root), true);
            }
            let mut attempts = store::attempts(tx, true)?;
            attempts.retain(|a| all || a["root"] == root_id);
            let (usage, requests) = store::usage(&attempts);
            budget["attempts"] = json!(attempts);
            budget["usage"] = json!(usage);
            budget["requests"] = json!(requests);
            return Ok(budget);
        }
        Request::Status => {
            let mut stmt = tx.prepare(
                "SELECT state,count(*) FROM jobs WHERE ?1 OR coalesce(root,id)=?2 GROUP BY state",
            )?;
            let mut counts = json!({});
            for entry in stmt.query_map(params![all, root], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })? {
                let (state, n) = entry?;
                counts[state] = json!(n);
            }
            let (state, throttled): (String, bool) = tx.query_row(
                "SELECT state,blocked_route IS NOT NULL FROM supervisor",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            return Ok(
                json!({"supervisor":state,"throttled":throttled,"jobs":counts,"budget":budget,"resolved_failures":crate::recovery::resolved_count(tx,(!all).then_some(root))?}),
            );
        }
        Request::Answer { id } => {
            return tx.query_row("SELECT j.state,j.evidence,j.error,j.member FROM posts p JOIN jobs j ON j.delivery=p.id
                 JOIN runs a ON a.task=p.origin AND a.generation=p.generation
                 WHERE p.origin=?1 AND p.kind='question' AND 'm'||p.id=?2 AND a.revision=?3",params![c.task,id,revision],|r|Ok(json!({"id":id,"state":r.get::<_,String>(0)?,"result":r.get::<_,Option<String>>(1)?,"error":r.get::<_,Option<String>>(2)?,"member":r.get::<_,String>(3)?}))).optional()?.ok_or_else(denied);
        }
        Request::Tasks { id } => {
            let tasks = store::visible_tasks(tx, (!all).then_some(c.task), id.as_deref())?;
            let mut rows = Vec::new();
            for t in tasks {
                let mut row = json!({"id":t.id,"title":t.title,"member":t.member,"state":t.state,"generation":t.generation,"parent":t.parent,"blocked_by":t.blocked_by,"thread":t.thread,"error":t.error});
                if id.is_some() {
                    crate::recovery::describe(tx, &mut row)?;
                    row["body"] = json!(t.body);
                    row["evidence"] = json!(t.evidence);
                    return Ok(row);
                }
                if let Some(record) = t.resolution {
                    row["resolution"] = json!(record);
                    row["replacement"] = json!(t.replacement);
                }
                rows.push(row);
            }
            if id.is_some() {
                return Err(denied());
            }
            return Ok(json!({"tasks":rows}));
        }
        Request::Thread { id } => {
            if !all && *id != thread {
                return Err(denied());
            }
            let th = conversation::thread_id(tx, id)?;
            return Ok(json!({"id":id,"messages":conversation::history(tx,th,c.task,&revision)?}));
        }
        Request::Records { task, id } => {
            let mut records = decisions::records(tx, task.as_deref(), id.as_deref())?;
            records.retain(|v| all || v["thread"] == thread);
            return if id.is_some() {
                records.pop().ok_or_else(denied)
            } else {
                Ok(json!({"records":records}))
            };
        }
        _ => {}
    }
    let input = json!(req);
    let operation = if input["ask"] == true {
        "Ask"
    } else {
        input["command"].as_str().unwrap()
    };
    let fingerprint = decisions::revision(&input.to_string());
    let explicit = input["key"].as_str();
    if let Some(key) = explicit {
        check_text("key", key, 128, false)?;
    }
    let key = explicit
        .map(|key| {
            if matches!(req, Request::Cycle { .. }) {
                format!("{}:{key}", c.generation)
            } else {
                key.to_string()
            }
        })
        .map(|k| format!("key:{k}"))
        .unwrap_or_else(|| format!("{}:{fingerprint}", c.generation));
    if matches!(&req,Request::Task{to,..} if !delegate.contains(to))
        || matches!(&req,Request::Send{to,..} if !communicate.contains(to))
    {
        return Err(Error::new(
            "recipient_denied",
            "Recipient unavailable to this member",
        ));
    }
    if c.synthesis && !matches!(req, Request::Complete { .. } | Request::Fail { .. }) {
        return Err(denied());
    }
    if matches!(
        req,
        Request::Task { .. }
            | Request::Replace { .. }
            | Request::Accept { .. }
            | Request::Send { .. }
            | Request::Cycle { .. }
            | Request::Yield { .. }
            | Request::Question { .. }
    ) {
        crate::cycle::allow(tx, c.task)?;
    }
    if let Some((hash,reply))=tx.query_row(
        "SELECT fingerprint,response FROM receipts WHERE task=?1 AND revision=?2 AND operation=?3 AND key=?4",
        params![c.task,revision,operation,key],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)),
    ).optional()?{
        if hash!=fingerprint{return Err(Error::new("key_conflict","Operation key already used with different input"));}
        return serde_json::from_str(&reply).map_err(|_|Error::new("invalid_receipt","Invalid stored receipt"));
    }
    if tx.query_row(
        "SELECT intent IS NOT NULL FROM runs WHERE task=?1 AND generation=?2",
        [c.task, c.generation],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(Error::new(
            "intent_conflict",
            "Terminal action already staged; end this turn",
        ));
    }
    let reply = match &req {
        Request::Replace {
            id,
            generation,
            title,
            body,
            ..
        } => crate::recovery::replace(tx, team, c, id, *generation, title, body.as_deref())?,
        Request::Accept {
            id,
            generation,
            replacement,
            reason,
            ..
        } => crate::recovery::accept(tx, team, c, id, *generation, replacement, reason)?,
        Request::Task {
            to,
            title,
            body,
            wait,
            ..
        } => {
            crate::recovery::check_new(tx, c.task, to)?;
            let id = channel::delegate(tx, team, c, to, title, body.as_deref(), *wait)?;
            json!({"id":format!("t{id}"),"parent":current,"member":to})
        }
        Request::Send { to, text, ask, .. } => {
            conversation::member_post(tx, team, c, to, text, *ask)?
        }
        Request::Decide {
            record, supersedes, ..
        } => decisions::record_member(tx, c, record, supersedes.as_deref())?,
        _ => {
            let action = match &req {
                Request::Cycle { choice, .. } => crate::cycle::validate_choice(tx, c, choice)?,
                Request::Complete { result } => {
                    check_text("result", result, RESULT_LIMIT, true)?;
                    "complete"
                }
                Request::Fail { reason, .. } => {
                    check_text("reason", reason, 2048, false)?;
                    "fail"
                }
                Request::Question {
                    question,
                    options,
                    recommendation,
                } if c.delivery.is_none() => {
                    check_text("question", question, 4096, true)?;
                    if options.len() > 32 {
                        return Err(Error::new("invalid_question", "Use at most 32 options"));
                    }
                    for text in options.iter().chain(recommendation) {
                        check_text("option", text, 1024, false)?;
                    }
                    if channel::continuation_space(tx, c, team)? < 1 {
                        return Err(Error::new("run_limit", "Cannot reserve another launch"));
                    }
                    if c.generation - c.retry_base >= 4 {
                        return Err(Error::new("attempt_limit", "Question limit reached"));
                    }
                    "question"
                }
                Request::Yield { after } if c.delivery.is_none() => {
                    if channel::continuation_space(tx, c, team)? < 1 {
                        return Err(Error::new("run_limit", "Cannot reserve another launch"));
                    }
                    targets(tx, c, after)?;
                    "yield"
                }
                _ => return Err(denied()),
            };
            tx.execute(
                "UPDATE runs SET intent=?1 WHERE task=?2 AND generation=?3",
                params![input.to_string(), c.task, c.generation],
            )?;
            let mut receipt = json!({"staged":action,"job":current,"generation":c.generation});
            if let Request::Yield { after } = &req {
                receipt["after"] = json!(after);
            }
            receipt
        }
    };
    if matches!(
        req,
        Request::Cycle {
            choice: crate::cycle::Choice::Next { .. } | crate::cycle::Choice::Defer { .. },
            ..
        } | Request::Yield { .. }
            | Request::Replace { .. }
            | Request::Question { .. }
            | Request::Task { wait: true, .. }
            | Request::Send { ask: true, .. }
    ) {
        tx.execute(
            "UPDATE runs SET resume_reserved=1 WHERE task=?1 AND generation=?2",
            [c.task, c.generation],
        )?;
    }
    tx.execute(
        "INSERT INTO receipts VALUES(?1,?2,?3,?4,?5,?6)",
        params![
            c.task,
            revision,
            operation,
            key,
            fingerprint,
            reply.to_string()
        ],
    )?;
    Ok(reply)
}

pub fn targets(tx: &Transaction<'_>, c: &Claim, after: &[String]) -> Result<Vec<i64>, Error> {
    let invalid = || {
        Error::new(
            "invalid_wait",
            "Use one to eight distinct child task or consultation IDs from this assignment",
        )
    };
    if after.is_empty() || after.len() > 8 {
        return Err(invalid());
    }
    let mut ids = Vec::new();
    for id in after {
        let target = tx
            .query_row(
                "SELECT j.id FROM jobs j LEFT JOIN posts p ON p.id=j.delivery
             JOIN runs a ON a.task=?1 AND a.generation=coalesce(j.parent_generation,p.generation)
             WHERE a.revision=?2 AND ((j.parent=?1 AND 't'||j.id=?3)
                OR (p.origin=?1 AND p.kind='question' AND 'm'||p.id=?3))",
                params![c.task, decisions::revision(&c.title), id],
                |r| r.get::<_, i64>(0),
            )
            .optional()?
            .ok_or_else(invalid)?;
        if ids.contains(&target) {
            return Err(invalid());
        }
        ids.push(target);
    }
    Ok(ids)
}
