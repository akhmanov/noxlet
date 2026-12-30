//! A finite grant spans ordinary task roots. Only the supervisor advances the chain.
use crate::{
    Error,
    assignment::Step,
    cli::input,
    conversation, decisions,
    events::append,
    jobs::Claim,
    member::{self, Request, check_text},
    project::Project,
    store,
    team::Team,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Body {
    #[arg(long, conflicts_with = "body_file")]
    body_stdin: bool,
    #[arg(long)]
    body_file: Option<PathBuf>,
}

#[derive(clap::Args)]
pub struct Outcome {
    #[arg(long)]
    key: String,
    #[arg(long,conflicts_with_all=["summary_file","summary_stdin"])]
    summary: Option<String>,
    #[arg(long, conflicts_with = "summary_stdin")]
    summary_file: Option<PathBuf>,
    #[arg(long)]
    summary_stdin: bool,
}

#[derive(clap::Subcommand)]
pub enum Action {
    /// Queue the first root under an operator-owned launch and time limit.
    Create {
        /// Pin the existing working directory for trusted workers in this series.
        #[arg(long)]
        workspace: Option<PathBuf>,
        #[arg(long)]
        key: String,
        #[arg(long)]
        to: String,
        #[arg(long, value_parser=clap::value_parser!(u32).range(1..))]
        for_hours: u32,
        #[arg(long, value_parser=clap::value_parser!(u32).range(1..))]
        max_runs: u32,
        #[arg(long, required_unless_present="report_every_minutes",conflicts_with="report_every_minutes",value_parser=clap::value_parser!(u32).range(1..))]
        report_every_hours: Option<u32>,
        #[arg(long, required_unless_present="report_every_hours",value_parser=clap::value_parser!(u32).range(1..))]
        report_every_minutes: Option<u32>,
        #[command(flatten)]
        body: Body,
        title: String,
    },
    /// List grants and their current roots.
    List,
    /// Inspect live headroom, current work and previous outcomes.
    Show { id: String },
    /// Read committed local snapshots after a series-local cursor.
    Report {
        id: String,
        #[arg(long,default_value_t=0,value_parser=clap::value_parser!(i64).range(0..))]
        after: i64,
    },
    /// Block new admissions in this series.
    Pause { id: String },
    /// Reopen an eligible paused series.
    Resume { id: String },
    /// Permanently close admission without killing an active process.
    Cancel { id: String },
    /// Settle one failed child by replacement or inspected writer output while stopped.
    Resolve {
        id: String,
        task: String,
        #[arg(long)]
        generation: i64,
        #[arg(
            long,
            required_unless_present = "inspected_revision",
            conflicts_with = "inspected_revision"
        )]
        replacement: Option<String>,
        /// Attest to the exact output revision after checking termination and effects.
        #[arg(long)]
        inspected_revision: Option<String>,
        #[arg(long)]
        reason: String,
    },
    /// Stage a new brief on successful exit (coordinator only).
    Next {
        #[command(flatten)]
        outcome: Outcome,
        #[command(flatten)]
        body: Body,
        /// Earliest admission after this many minutes, measured from successful exit.
        #[arg(long, default_value_t = 0)]
        after_minutes: u32,
        title: String,
    },
    /// Stage a single delayed review (coordinator only).
    Defer {
        #[command(flatten)]
        outcome: Outcome,
        #[arg(long)]
        after_minutes: u32,
        reason: String,
    },
    /// Close after this tree settles (coordinator only).
    Finish {
        #[command(flatten)]
        outcome: Outcome,
        reason: String,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "action", deny_unknown_fields)]
pub enum Choice {
    Next {
        title: String,
        body: Option<String>,
        summary: String,
        after_minutes: u32,
    },
    Defer {
        reason: String,
        after_minutes: u32,
        summary: String,
    },
    Finish {
        reason: String,
        summary: String,
    },
}

impl Choice {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Next { .. } => "cycle next",
            Self::Defer { .. } => "cycle defer",
            Self::Finish { .. } => "cycle finish",
        }
    }
    fn fields(&self) -> (&str, Option<&str>, &str, i64) {
        match self {
            Self::Next {
                title,
                body,
                summary,
                after_minutes,
            } => (
                title,
                body.as_deref(),
                summary,
                i64::from(*after_minutes) * 60,
            ),
            Self::Defer {
                reason,
                after_minutes,
                summary,
            } => (reason, None, summary, i64::from(*after_minutes) * 60),
            Self::Finish { reason, summary } => (reason, None, summary, 0),
        }
    }
}

impl Outcome {
    fn read(&self, default: Option<&str>) -> Result<String, Error> {
        input(self.summary_stdin, self.summary_file.as_ref(), "summary")?
            .or_else(|| self.summary.clone())
            .or_else(|| default.map(str::to_owned))
            .ok_or_else(|| {
                Error::new(
                    "missing_summary",
                    "Supply --summary, --summary-file or --summary-stdin",
                )
            })
    }
}

impl Body {
    fn read(&self) -> Result<Option<String>, Error> {
        input(self.body_stdin, self.body_file.as_ref(), "body")
    }
}

impl Action {
    pub fn request(&self) -> Result<Request, Error> {
        let (o, choice) = match self {
            Self::Next {
                outcome: o,
                body,
                title,
                after_minutes,
            } => {
                if body.body_stdin && o.summary_stdin {
                    return Err(Error::new("invalid_usage", "Only one field can read stdin"));
                }
                (
                    o,
                    Choice::Next {
                        title: title.clone(),
                        body: body.read()?,
                        summary: o.read(None)?,
                        after_minutes: *after_minutes,
                    },
                )
            }
            Self::Defer {
                outcome: o,
                reason,
                after_minutes,
            } => (
                o,
                Choice::Defer {
                    reason: reason.clone(),
                    after_minutes: *after_minutes,
                    summary: o.read(None)?,
                },
            ),
            Self::Finish { outcome: o, reason } => (
                o,
                Choice::Finish {
                    reason: reason.clone(),
                    summary: o.read(Some(reason))?,
                },
            ),
            _ => return Err(member::denied()),
        };
        Ok(Request::Cycle {
            key: o.key.clone(),
            choice,
        })
    }

    pub fn operator(&self, p: &Project) -> Result<Value, Error> {
        match self {
            Self::Create {
                workspace,
                key,
                to,
                for_hours,
                max_runs,
                report_every_hours,
                report_every_minutes,
                body,
                title,
            } => {
                let cadence = report_every_hours
                    .map(|n| i64::from(n) * 3600)
                    .unwrap_or_else(|| i64::from(report_every_minutes.unwrap()) * 60);
                let brief = body.read()?;
                check_text("key", key, 128, false)?;
                check_text("title", title, 2048, false)?;
                if let Some(b) = &brief {
                    check_text("body", b, 32768, true)?;
                }
                let mut request = json!([to, title, brief, for_hours, max_runs, cadence]);
                if let Some(path) = workspace {
                    let path = path.to_str().ok_or_else(|| {
                        Error::new("invalid_workspace", "Expected a UTF-8 workspace path")
                    })?;
                    request.as_array_mut().unwrap().push(json!(path));
                }
                let fp = decisions::revision(&request.to_string());
                // Validate before the first write can create state inside the candidate.
                if let Some(path) = workspace
                    && !store::exists(p)?
                {
                    crate::assignment::Workspace::select(p, path)?;
                }
                store::write(p, |tx| {
                    if let Some((id, old)) = tx
                        .query_row(
                            "SELECT id,fingerprint FROM series WHERE request_key=?1",
                            [key],
                            |r| Ok((r.get(0)?, r.get::<_, String>(1)?)),
                        )
                        .optional()?
                    {
                        if old != fp {
                            return Err(Error::new(
                                "key_conflict",
                                "Series key already used with different parameters",
                            ));
                        }
                        return receipt(tx, id);
                    }
                    let mut step = p.team.step(to)?;
                    if let Some(path) = workspace {
                        step.workspace = Some(crate::assignment::Workspace::select(p, path)?);
                    }
                    if step.agent.tools == crate::team::Tools::None {
                        return Err(Error::new(
                            "member_denied",
                            "Coordinator needs the member CLI",
                        ));
                    }
                    let th = conversation::create(tx, title)?;
                    let root = store::insert_task(tx, &p.team, title, brief.as_deref(), &step, th)?;
                    tx.execute("INSERT INTO series(request_key,fingerprint,original,ceiling,expires,cadence,report_due,observed)
                        VALUES(?1,?2,?3,?4,unixepoch()+?5*3600,?6,unixepoch()+?6,unixepoch())",params![key,fp,root,max_runs,for_hours,cadence])?;
                    let id = tx.last_insert_rowid();
                    tx.execute(
                        "INSERT INTO cycles(series,ordinal,root) VALUES(?1,1,?2)",
                        [id, root],
                    )?;
                    let v = receipt(tx, id)?;
                    append(tx, "cycle.created", v.clone())?;
                    Ok(v)
                })
            }
            Self::List | Self::Show { .. } | Self::Report { .. } => {
                let mut db = store::reader(p)?;
                let tx = db.transaction()?;
                let live = crate::supervisor::occupied(
                    p,
                    tx.query_row("SELECT owner FROM supervisor", [], |r| r.get(0))?,
                )?;
                if matches!(self, Self::List) {
                    let mut items = Vec::new();
                    for id in ids(&tx, false)? {
                        items.push(snapshot(&tx, id, live)?);
                    }
                    return Ok(json!({"series":items}));
                }
                let (Self::Show { id } | Self::Report { id, .. }) = self else {
                    unreachable!()
                };
                let n = lookup(&tx, id)?;
                if let Self::Report { after, .. } = self {
                    if *after
                        > tx.query_row(
                            "SELECT coalesce(max(sequence),0) FROM cycle_reports WHERE series=?1",
                            [n],
                            |r| r.get::<_, i64>(0),
                        )?
                    {
                        return Err(Error::new(
                            "invalid_cursor",
                            "Cursor exceeds the latest series report",
                        ));
                    }
                    let mut stmt=tx.prepare("SELECT snapshot FROM cycle_reports WHERE series=?1 AND sequence>?2 ORDER BY sequence")?;
                    let mut reports = Vec::new();
                    for row in stmt.query_map(params![n, after], |r| r.get::<_, String>(0))? {
                        reports.push(serde_json::from_str::<Value>(&row?).map_err(|_| {
                            Error::new("invalid_report", "Invalid stored snapshot")
                        })?);
                    }
                    return Ok(json!({"id":id,"reports":reports}));
                }
                let mut v = snapshot(&tx, n, live)?;
                let mut stmt = tx.prepare(
                    "SELECT ordinal,cycles.root,action,j.state,j.evidence,j.title,cycles.title
                    FROM cycles JOIN jobs j ON j.id=cycles.root WHERE series=?1 ORDER BY ordinal",
                )?;
                v["cycles"] = Value::Array(
                    stmt.query_map([n], |r| {
                        Ok(json!({
                            "ordinal":r.get::<_,i64>(0)?,"root":format!("t{}",r.get::<_,i64>(1)?),
                            "action":r.get::<_,Option<String>>(2)?,"state":r.get::<_,String>(3)?,
                            "summary":r.get::<_,Option<String>>(4)?,"title":r.get::<_,String>(5)?,
                            "disposition":r.get::<_,Option<String>>(6)?
                        }))
                    })?
                    .collect::<rusqlite::Result<_>>()?,
                );
                Ok(v)
            }
            Self::Resolve {
                id,
                task,
                generation,
                replacement,
                inspected_revision,
                reason,
            } => {
                check_text("reason", reason, 2048, false)?;
                if let Some(rev) = inspected_revision {
                    check_text("revision", rev, 128, false)?;
                }
                if !store::exists(p)? {
                    return Err(Error::new("unknown_cycle", "Unknown series"));
                }
                let _lock = store::stopped(p)?;
                store::write(p, |tx| {
                    let n = lookup(tx, id)?;
                    let target:Option<(i64,i64)>=tx.query_row(
                        "SELECT a.id,a.thread FROM jobs a
                         JOIN cycles c ON c.root=a.root JOIN series s ON c.series=s.id
                         WHERE s.id=?1 AND 't'||a.id=?2 AND a.generation=?3 AND a.parent IS NOT NULL
                         AND a.state='failed' AND a.delivery IS NULL
                         AND s.state IN ('active','paused') AND s.expires>unixepoch()
                         AND NOT EXISTS(SELECT 1 FROM cycles newer WHERE newer.series=s.id AND newer.ordinal>c.ordinal)
                         AND NOT EXISTS(SELECT 1 FROM events WHERE type='cycle.resolved' AND data->>'task_id'=?2)",
                        params![n,task,generation],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
                    let conflict = || {
                        Error::new(
                            "cycle_conflict",
                            "Check the failed generation, completed sibling or inspected project timeout and unresolved effects",
                        )
                    };
                    let Some((job, thread)) = target else {
                        return Err(conflict());
                    };
                    let title = if let Some(replacement) = replacement {
                        let eligible:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM jobs a JOIN jobs b ON a.parent=b.parent AND b.member=a.member AND b.root=a.root
                            WHERE a.id=?1 AND 't'||b.id=?2 AND b.state='done' AND b.id>a.id AND b.delivery IS NULL
                            AND NOT EXISTS(SELECT 1 FROM events e JOIN jobs linked ON 't'||linked.id=e.data->>'replacement'
                            WHERE e.type='recovery.replaced' AND e.data->>'task_id'='t'||a.id AND e.data->>'generation'=a.generation
                            AND linked.id<>b.id AND linked.state NOT IN ('failed','interrupted','rejected')))",params![job,replacement],|r|r.get(0))?;
                        if !eligible {
                            return Err(conflict());
                        }
                        format!("Accepted {replacement} as replacement for {task} #{generation}")
                    } else {
                        let revision = inspected_revision.as_deref().ok_or_else(conflict)?;
                        if !crate::recovery::inspectable_timeout(tx, job)? {
                            return Err(conflict());
                        }
                        format!("Inspected output of {task} #{generation} at {revision}")
                    };
                    // Store the rationale as an operator record, not free text in the event stream.
                    let record = decisions::insert(
                        tx,
                        &decisions::Record {
                            title,
                            reason: reason.clone(),
                            alternatives: vec![],
                        },
                        "operator",
                        Some(job),
                        Some(thread),
                        None,
                        Some(*generation),
                    )?;
                    append(
                        tx,
                        "cycle.resolved",
                        json!({"job":job,"series":id,"generation":generation,"replacement":replacement,"inspected_revision":inspected_revision,"record":record["id"],"actor":"operator"}),
                    )?;
                    reconcile(tx, n, None)?;
                    snapshot(tx, n, false)
                })
            }
            Self::Pause { id } | Self::Resume { id } | Self::Cancel { id } => {
                store::write(p, |tx| {
                    let n = lookup(tx, id)?;
                    let state = match self {
                        Self::Pause { .. } => "paused",
                        Self::Resume { .. } => "active",
                        _ => "cancelled",
                    };
                    if tx.execute(
                        "UPDATE series SET state=?2,observed=unixepoch() WHERE id=?1
                         AND state IN ('active','paused') AND expires>unixepoch()
                         AND (?2='cancelled' OR (?2='active' AND state='paused') OR (?2='paused' AND state='active'))",
                        params![n,state],
                    )?!=1 {
                        return Err(Error::new("cycle_closed","Series closed, expired or already in requested state"));
                    }
                    append(tx, "cycle.control", json!({"id":id,"state":state}))?;
                    reconcile(tx, n, None)?;
                    snapshot(tx, n, true)
                })
            }
            _ => Err(Error::new(
                "member_required",
                "Only the active coordinator can choose the next cycle",
            )),
        }
    }
}

pub fn status(db: &Connection, live: bool) -> Result<Vec<Value>, Error> {
    let mut q = db.prepare(
        "SELECT id FROM series WHERE last_hold IS NOT 'final' OR state<>'finished' ORDER BY id",
    )?;
    let mut items = Vec::new();
    for id in q.query_map([], |r| r.get(0))? {
        let v = snapshot(db, id?, live)?;
        let mut item = json!({"root":v["current_root"]});
        for field in [
            "id",
            "state",
            "ordinal",
            "coordinator",
            "workspace",
            "max_runs",
            "charged",
            "acknowledged",
            "reserved",
            "remaining",
            "expires_at",
            "next_report_at",
            "report_overdue",
            "reason",
            "operator_required",
        ] {
            item[field] = v[field].clone();
        }
        // Never expand a brief or an arbitrary model result into the overview.
        item["objective"] = json!(v["objective"].as_str().unwrap_or_default().lines().next());
        item["current"] = json!(db.query_row(
            "SELECT title FROM jobs WHERE 't'||id=?1",
            [item["root"].as_str().unwrap()],
            |r| r.get::<_, String>(0)
        )?);
        items.push(item);
    }
    Ok(items)
}

fn ids(db: &Connection, open: bool) -> Result<Vec<i64>, Error> {
    let mut q=db.prepare("SELECT id FROM series WHERE NOT ?1 OR state IN ('active','paused') OR last_hold IS NOT 'final' ORDER BY id")?;
    Ok(q.query_map([open], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

fn lookup(db: &Connection, id: &str) -> Result<i64, Error> {
    db.query_row("SELECT id FROM series WHERE 'c'||id=?1", [id], |r| r.get(0))
        .optional()?
        .ok_or_else(|| Error::new("unknown_cycle", "Unknown series"))
}

fn receipt(db: &Connection, id: i64) -> Result<Value, Error> {
    Ok(db.query_row("SELECT original,thread,expires,ceiling,j.assignment->>'$.workspace.path' FROM series s JOIN jobs j ON j.id=s.original WHERE s.id=?1",[id],|r|Ok(json!({"id":format!("c{id}"),"root":format!("t{}",r.get::<_,i64>(0)?),"thread":format!("th{}",r.get::<_,i64>(1)?),"expires_at":r.get::<_,i64>(2)?,"max_runs":r.get::<_,i64>(3)?,"workspace":r.get::<_,Option<String>>(4)?})))?)
}

pub fn remaining(db: &Connection, task: i64) -> Result<Option<i64>, Error> {
    Ok(db.query_row("SELECT b.ceiling-b.charged-b.reserved FROM cycle_jobs j JOIN cycle_budget b ON b.id=j.series WHERE j.id=?1",[task],|r|r.get(0)).optional()?)
}

pub fn budget(db: &Connection, task: i64) -> Result<Option<Value>, Error> {
    Ok(db.query_row("SELECT s.id,b.ceiling,b.charged,b.reserved,s.expires,s.state,j.ordinal FROM cycle_jobs j JOIN series s ON j.series=s.id JOIN cycle_budget b ON b.id=s.id WHERE j.id=?1",[task],|r|{
        let (max,charged,reserved):(i64,i64,i64)=(r.get(1)?,r.get(2)?,r.get(3)?);
        Ok(json!({"id":format!("c{}",r.get::<_,i64>(0)?),"max_runs":max,"charged":charged,"reserved":reserved,"remaining":max-charged-reserved,"expires_at":r.get::<_,i64>(4)?,"state":r.get::<_,String>(5)?,"ordinal":r.get::<_,i64>(6)?}))
    }).optional()?)
}

// Expiry also applies to offline reads before the next supervisor tick.
pub const CLOSED_TASKS: &str = "SELECT j.id FROM cycle_jobs j JOIN series s ON j.series=s.id
    WHERE s.state NOT IN ('active','paused') OR s.expires<=unixepoch()";

pub fn check_answer(db: &Connection, task: i64) -> Result<(), Error> {
    if db.query_row(&format!("SELECT ?1 IN ({CLOSED_TASKS})"), [task], |r| {
        r.get::<_, bool>(0)
    })? {
        return Err(Error::new(
            "cycle_closed",
            "This question belongs to a closed grant",
        ));
    }
    Ok(())
}

pub fn allow(db: &Connection, task: i64) -> Result<(), Error> {
    if db.query_row("SELECT EXISTS(SELECT 1 FROM cycle_jobs j JOIN series s ON s.id=j.series WHERE j.id=?1 AND
        (s.state<>'active' OR unixepoch() NOT BETWEEN s.observed AND s.expires-1 OR EXISTS(SELECT 1 FROM cycles c WHERE c.series=s.id AND c.ordinal>j.ordinal)
         OR EXISTS(SELECT 1 FROM events WHERE type='cycle.resolved' AND data->>'task_id'='t'||j.id)))",[task],|r|r.get::<_,bool>(0))? {
        return Err(Error::new("cycle_closed","Series not admitting work"));
    }
    Ok(())
}

pub fn validate_choice(
    tx: &Transaction<'_>,
    c: &Claim,
    choice: &Choice,
) -> Result<&'static str, Error> {
    let Some(left)=tx.query_row("SELECT expires-unixepoch() FROM cycles JOIN series ON series.id=cycles.series WHERE cycles.root=?1 AND action IS NULL",[c.task],|r|r.get::<_,i64>(0)).optional()? else {return Err(member::denied())};
    let (title, body, summary, delay) = choice.fields();
    check_text("title", title, 2048, false)?;
    check_text("summary", summary, 8192, true)?;
    if let Some(body) = body {
        check_text("body", body, 32768, true)?;
    }
    if (matches!(choice, Choice::Defer { .. }) && delay == 0) || delay >= left {
        return Err(Error::new("invalid_delay", "Review must be before expiry"));
    }
    if !matches!(choice, Choice::Finish { .. }) {
        let held: i64 = tx.query_row(
            "SELECT resume_reserved FROM runs WHERE task=?1 AND generation=?2",
            [c.task, c.generation],
            |r| r.get(0),
        )?;
        if remaining(tx, c.task)?.unwrap_or(0) + held < 1 {
            return Err(Error::new(
                "run_limit",
                "No series capacity for another cycle",
            ));
        }
    }
    Ok(choice.name())
}

pub fn commit(tx: &Transaction<'_>, c: &Claim, choice: Choice) -> Result<String, Error> {
    let (title, body, summary, delay) = choice.fields();
    // Pausing preserves an admitted worker's outcome. Cancellation/expiry cannot authorize another root.
    if !tx.query_row("SELECT s.state IN ('active','paused') AND unixepoch()+?2<s.expires FROM cycles k JOIN series s ON s.id=k.series WHERE k.root=?1",params![c.task,delay],|r|r.get::<_,bool>(0))? {
        append(tx,"cycle.discarded",json!({"job":c.task,"generation":c.generation,"action":choice.name()}))?;
        return Ok(summary.to_owned());
    }
    let advance = !matches!(choice, Choice::Finish { .. });
    if tx.execute("UPDATE cycles SET action=?2,title=?3,body=?4,due=CASE WHEN ?5 THEN unixepoch()+?6 END WHERE root=?1 AND action IS NULL",params![c.task,choice.name(),title,body,advance,delay])?!=1 {return Err(member::denied());}
    append(
        tx,
        "cycle.disposition",
        json!({"job":c.task,"generation":c.generation,"action":choice.name()}),
    )?;
    Ok(summary.to_owned())
}

pub fn context(db: &Connection, task: i64) -> Result<Option<Value>, Error> {
    Ok(db.query_row("SELECT c.series,c.ordinal,j.instruction,prev.evidence,s.expires,s.report_due,b.ceiling-b.charged-b.reserved
        FROM cycles c JOIN series s ON c.series=s.id JOIN jobs j ON j.id=s.original JOIN cycle_budget b ON b.id=s.id
        LEFT JOIN cycles old ON old.series=c.series AND old.ordinal=c.ordinal-1 LEFT JOIN jobs prev ON prev.id=old.root
        WHERE c.root=?1",[task],|r|{
        let ordinal:i64=r.get(1)?;
        Ok(json!({"id":format!("c{}",r.get::<_,i64>(0)?),"ordinal":ordinal,
            "objective":if ordinal==1 {"See instruction".to_owned()} else {r.get::<_,String>(2)?},
            "previous_summary":r.get::<_,Option<String>>(3)?,"expires_at":r.get::<_,i64>(4)?,"next_report_at":r.get::<_,i64>(5)?,"remaining":r.get::<_,i64>(6)?,
            "guide":"Coordinator only: stage cycle next --key KEY --summary TEXT [--after-minutes N] [--body-file PATH] TITLE, cycle defer --key KEY --summary TEXT --after-minutes N REASON, or cycle finish --key KEY --summary TEXT REASON. End turn immediately. Ordinary completion ends the series. Use yield for intermediate waits. Never assume a release or integration grant."}))
    }).optional()?)
}

fn snapshot(db: &Connection, id: i64, live: bool) -> Result<Value, Error> {
    let (root,ordinal,mut state,due,report_due,now,expires,observed):(i64,i64,String,Option<i64>,i64,i64,i64,i64)=db.query_row(
        "SELECT c.root,c.ordinal,s.state,c.due,s.report_due,unixepoch(),s.expires,s.observed FROM series s JOIN cycles c ON c.series=s.id WHERE s.id=?1 ORDER BY ordinal DESC LIMIT 1",
        [id],|r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?)))?;
    let mut v = budget(db, root)?.ok_or_else(member::denied)?;
    v["workspace"] = json!(db.query_row(
        "SELECT assignment->>'$.workspace.path' FROM jobs WHERE id=?1",
        [root],
        |r| r.get::<_, Option<String>>(0)
    )?);
    let (ack,measured,worker_ms):(i64,i64,Option<i64>)=db.query_row("SELECT count(r.pid),count(o.elapsed_ms),sum(o.elapsed_ms) FROM cycle_jobs j JOIN runs r ON r.task=j.id LEFT JOIN observations o ON o.task=r.task AND o.generation=r.generation WHERE j.series=?1 AND r.generation>0",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
    let mut resolved=db.prepare("SELECT data->>'task_id',data->>'generation',data->>'replacement',data->>'record',data->>'inspected_revision' FROM events WHERE type='cycle.resolved' AND data->>'series'=?1 ORDER BY sequence")?;
    let resolutions=resolved.query_map([format!("c{id}")],|r|Ok(json!({"task":r.get::<_,String>(0)?,"generation":r.get::<_,i64>(1)?,"replacement":r.get::<_,Option<String>>(2)?,"record":r.get::<_,String>(3)?,"inspected_revision":r.get::<_,Option<String>>(4)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
    let mut jobs=db.prepare("SELECT j.id,j.state,j.delivery,j.generation,a.error,a.assignment FROM cycle_jobs j JOIN jobs a ON a.id=j.id WHERE series=?1 AND ordinal=?2 AND j.state<>'done' ORDER BY j.id")?;
    let mut pending=jobs.query_map([id,ordinal],|r|{
        let prefix=if r.get::<_,Option<i64>>(2)?.is_some(){"x"}else{"t"};
        let error:Option<String>=r.get(4)?;
        let mut item=json!({"job":format!("{prefix}{}",r.get::<_,i64>(0)?),"state":r.get::<_,String>(1)?,"generation":r.get::<_,i64>(3)?});
        if let Some(error)=error {
            item["effects"]=json!(crate::recovery::effects(&r.get::<_,Step>(5)?.agent,&error));
            item["failure_class"]=json!(crate::recovery::class(&error));
            item["error"]=json!(error);
        }
        Ok(item)
    })?.collect::<rusqlite::Result<Vec<_>>>()?;
    pending.retain(|j| {
        j["state"] != "failed"
            || !resolutions
                .iter()
                .any(|r| r["task"] == j["job"] && r["generation"] == j["generation"])
    });
    v["resolved"] = Value::Array(resolutions);
    let mut internal = false;
    let mut external = false;
    for item in &mut pending {
        if !live && item["state"] == "running" {
            item["state"] = json!("needs_reconciliation");
            item["error"] = json!("lost_owner");
            item["effects"] = json!("unknown");
            item["failure_class"] = json!("uncertain");
        }
        if matches!(
            item["state"].as_str(),
            Some("failed" | "interrupted" | "rejected" | "needs_reconciliation")
        ) {
            if let Some(parent) = crate::recovery::manager(db, item["job"].as_str().unwrap())? {
                internal = true;
                item["manager"] = json!(parent);
            } else {
                external = true;
            }
        }
    }
    let closed = !matches!(state.as_str(), "active" | "paused");
    let decisions = if closed || now >= expires {
        Vec::new()
    } else {
        let mut questions=db.prepare("SELECT 'd'||d.id FROM decisions d JOIN cycle_jobs j ON j.id=d.task WHERE j.series=?1 AND d.answer IS NULL AND NOT d.superseded ORDER BY d.id")?;
        questions
            .query_map([id], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    let has = |s: &str| pending.iter().any(|j| j["state"] == s);
    let unsettled = has("running") || has("needs_reconciliation");
    let spent = v["charged"] == v["max_runs"];
    let cooldown: bool = db.query_row(
        "SELECT blocked_route IS NOT NULL FROM supervisor",
        [],
        |r| r.get(0),
    )?;
    let reason = if closed {
        None
    } else if now >= expires {
        state = "expired".into();
        None
    } else if now < observed {
        Some("clock_regression")
    } else if pending.is_empty() && due.is_none() {
        state = "finished".into();
        None
    } else if spent && !unsettled {
        state = "exhausted".into();
        None
    } else if state == "paused" {
        Some("operator_pause")
    } else if has("needs_reconciliation") {
        Some("needs_reconciliation")
    } else if cooldown {
        Some("provider_backoff")
    } else if !decisions.is_empty() {
        Some("decision")
    } else if external {
        Some("recovery")
    } else if internal {
        state = "recovering".into();
        Some("manager_recovery")
    } else if pending.is_empty() && due.is_some_and(|t| t > now) {
        state = "deferred".into();
        None
    } else {
        None
    };
    if reason.is_some() && state == "active" {
        state = "held".into();
    }
    let (owner,thread,objective,summary,next):(String,i64,String,Option<String>,Option<String>)=db.query_row(
        "SELECT j.member,j.thread,j.instruction,(SELECT a.evidence FROM cycles k JOIN jobs a ON a.id=k.root WHERE k.series=s.id AND a.state='done' ORDER BY k.ordinal DESC LIMIT 1),c.title
         FROM series s JOIN jobs j ON j.id=s.original JOIN cycles c ON c.root=?2 WHERE s.id=?1",[id,root],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    let terminal = matches!(
        state.as_str(),
        "expired" | "cancelled" | "finished" | "exhausted"
    );
    v["state"] = json!(state);
    v["operator_required"] = json!(
        external
            || (terminal && internal)
            || !decisions.is_empty()
            || reason == Some("clock_regression")
    );
    v["reason"] = json!(reason);
    v["current_root"] = json!(format!("t{root}"));
    v["thread"] = json!(format!("th{thread}"));
    v["coordinator"] = json!(owner);
    v["objective"] = json!(objective);
    v["summary"] = json!(summary);
    v["next"] = json!(if terminal { None } else { next });
    v["due"] = json!(if terminal { None } else { due });
    v["next_report_at"] = json!((!terminal).then_some(report_due));
    v["report_overdue"] = json!(!terminal && report_due <= now);
    v["acknowledged"] = json!(ack);
    v["measured"] = json!(measured);
    v["worker_ms"] = json!(worker_ms);
    v["pending_decisions"] = json!(decisions);
    v["unsettled"] = json!(pending);
    v["draining"] = json!(terminal && unsettled);
    Ok(v)
}

fn record(tx: &Transaction<'_>, id: i64, kind: &str, mut v: Value) -> Result<(), Error> {
    let seq: i64 = tx.query_row(
        "SELECT coalesce(max(sequence),0)+1 FROM cycle_reports WHERE series=?1",
        [id],
        |r| r.get(0),
    )?;
    append(
        tx,
        "cycle.report",
        json!({"id":format!("c{id}"),"sequence":seq,"kind":kind,"reason":v["reason"],"operator_required":v["operator_required"]}),
    )?;
    v["event_cursor"] = json!(tx.last_insert_rowid());
    v["sequence"] = json!(seq);
    v["kind"] = json!(kind);
    v["at"] = json!(tx.query_row("SELECT unixepoch()", [], |r| r.get::<_, i64>(0))?);
    tx.execute(
        "INSERT INTO cycle_reports VALUES(?1,?2,?3)",
        params![id, seq, v.to_string()],
    )?;
    Ok(())
}

pub fn settled(tx: &Transaction<'_>, task: i64) -> Result<(), Error> {
    if let Some(id) = tx
        .query_row("SELECT series FROM cycle_jobs WHERE id=?1", [task], |r| {
            r.get(0)
        })
        .optional()?
    {
        reconcile(tx, id, None)?;
    }
    Ok(())
}

fn reconcile(tx: &Transaction<'_>, id: i64, team: Option<&Team>) -> Result<(), Error> {
    let mut v = snapshot(tx, id, true)?;
    let state = v["state"].as_str().unwrap();
    let (now, last): (i64, Option<String>) = tx.query_row(
        "SELECT unixepoch(),last_hold FROM series WHERE id=?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if matches!(state, "finished" | "expired" | "cancelled" | "exhausted") {
        tx.execute(
            "UPDATE series SET state=?2 WHERE id=?1 AND state<>?2",
            params![id, state],
        )?;
        if v["draining"] == false && last.as_deref() != Some("final") {
            tx.execute("UPDATE series SET last_hold='final' WHERE id=?1", [id])?;
            record(tx, id, "final", v)?;
        }
        return Ok(());
    }
    let reason = v["reason"].as_str();
    if reason != last.as_deref() {
        tx.execute(
            "UPDATE series SET last_hold=?2 WHERE id=?1",
            params![id, reason],
        )?;
        if reason.is_some() {
            record(
                tx,
                id,
                if reason == Some("manager_recovery") {
                    "recovery"
                } else {
                    "hold"
                },
                v.clone(),
            )?;
        }
    }
    if reason == Some("clock_regression") {
        tx.execute(
            "UPDATE series SET state='paused' WHERE id=?1 AND state='active'",
            [id],
        )?;
        return Ok(());
    }
    tx.execute(
        "UPDATE series SET observed=?2 WHERE id=?1 AND observed<?2",
        [id, now],
    )?;
    if v["report_overdue"] == true
        && tx.query_row(
            "SELECT state IN ('running','paused') FROM supervisor",
            [],
            |r| r.get::<_, bool>(0),
        )?
    {
        let next:i64=tx.query_row("UPDATE series SET report_due=report_due+(1+(?2-report_due)/cadence)*cadence WHERE id=?1 RETURNING report_due",[id,now],|r|r.get(0))?;
        v["period_start"] = v["next_report_at"].clone();
        v["next_report_at"] = json!(next);
        v["report_overdue"] = json!(false);
        record(tx, id, "periodic", v.clone())?;
    }
    let Some(team) = team else { return Ok(()) };
    if v["state"] != "active"
        || !v["unsettled"].as_array().unwrap().is_empty()
        || v["due"].is_null()
    {
        return Ok(());
    }
    let (ordinal,title,body,step,thread):(i64,String,Option<String>,Step,i64)=tx.query_row(
        "SELECT c.ordinal,c.title,c.body,j.assignment,j.thread FROM cycles c JOIN series s ON s.id=c.series JOIN jobs j ON j.id=s.original WHERE c.series=?1 AND c.due IS NOT NULL",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    if !tx.query_row("SELECT state='active' AND unixepoch() BETWEEN observed AND expires-1 FROM series WHERE id=?1",[id],|r|r.get::<_,bool>(0))? {return Ok(());}
    let root = store::insert_task(tx, team, &title, body.as_deref(), &step, thread)?;
    tx.execute("UPDATE jobs SET max_runs=min(jobs.max_runs,first.max_runs),max_depth=min(jobs.max_depth,first.max_depth)
        FROM (SELECT j.max_runs,j.max_depth FROM jobs j JOIN series s ON j.id=s.original WHERE s.id=?1) first WHERE jobs.id=?2",[id,root])?;
    tx.execute(
        "UPDATE cycles SET due=NULL WHERE series=?1 AND ordinal=?2",
        [id, ordinal],
    )?;
    tx.execute(
        "INSERT INTO cycles(series,ordinal,root) VALUES(?1,?2,?3)",
        [id, ordinal + 1, root],
    )?;
    append(
        tx,
        "cycle.advanced",
        json!({"id":format!("c{id}"),"job":root,"ordinal":ordinal+1,"previous":v["current_root"]}),
    )?;
    Ok(())
}

pub fn tick(db: &mut Connection, team: &Team) -> Result<(), Error> {
    if !db.query_row("SELECT EXISTS(SELECT 1 FROM series s WHERE last_hold IS NOT 'final' AND
        (observed<>unixepoch() OR report_due<=unixepoch() OR EXISTS(SELECT 1 FROM cycles c WHERE c.series=s.id AND c.due<=unixepoch())))",[],|r|r.get::<_,bool>(0))? {return Ok(());}
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let active:bool=tx.query_row("SELECT state='running' AND blocked_route IS NULL AND NOT EXISTS(SELECT 1 FROM jobs WHERE state='needs_reconciliation') FROM supervisor",[],|r|r.get(0))?;
    for id in ids(&tx, true)? {
        reconcile(&tx, id, active.then_some(team))?;
    }
    tx.commit()?;
    Ok(())
}
