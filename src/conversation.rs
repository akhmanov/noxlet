use crate::{Error, events::append, jobs::Claim, project::Project, store, team::Team};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn invalid(message: &str) -> Error {
    Error::new("invalid_message", message)
}
pub fn create(tx: &Transaction<'_>, title: &str) -> Result<i64, Error> {
    tx.execute("INSERT INTO threads(title) VALUES(?1)", [title])?;
    Ok(tx.last_insert_rowid())
}
pub fn thread_id(db: &Connection, id: &str) -> Result<i64, Error> {
    db.query_row("SELECT id FROM threads WHERE 'th'||id=?1", [id], |r| {
        r.get(0)
    })
    .optional()?
    .ok_or_else(|| Error::new("unknown_thread", format!("Unknown thread {id}")))
}
pub fn join(tx: &Transaction<'_>, thread: i64, member: &str) -> Result<(), Error> {
    tx.execute(
        "INSERT OR IGNORE INTO participants(thread,member) VALUES(?1,?2)",
        params![thread, member],
    )?;
    Ok(())
}
pub fn new_thread(project: &Project, title: &str, members: &[String]) -> Result<Value, Error> {
    if title.trim().is_empty() || title.len() > 512 || title.contains(char::is_control) {
        return Err(invalid("Invalid thread title"));
    }
    store::write(project, |tx| {
        let id = create(tx, title)?;
        for member in members {
            project.team.step(member)?;
            join(tx, id, member)?;
        }
        append(tx, "thread.created", json!({"thread":format!("th{id}")}))?;
        Ok(json!({"id":format!("th{id}"),"title":title}))
    })
}
pub fn subscribe(project: &Project, id: &str, member: &str, enabled: bool) -> Result<Value, Error> {
    if enabled {
        project.team.step(member)?;
    }
    store::write(project, |tx| {
        let thread = thread_id(tx, id)?;
        if enabled {
            join(tx, thread, member)?;
        }
        let value = json!({"thread":id,"member":member,"subscribed":enabled});
        if tx.execute(
        "UPDATE participants SET subscribed=?3 WHERE thread=?1 AND member=?2 AND subscribed<>?3",
        params![thread, member, enabled],
    )? == 1
    {
        append(tx, "thread.subscription", value.clone())?;
    }
        Ok(value)
    })
}
pub fn list(db: &Connection) -> Result<Value, Error> {
    let mut s=db.prepare("SELECT id,title,(SELECT count(*) FROM posts WHERE thread=threads.id) FROM threads ORDER BY id")?;
    let rows = s
        .query_map([], |r| {
            Ok(json!({
                "id":format!("th{}",r.get::<_,i64>(0)?),
                "title":r.get::<_,String>(1)?,"messages":r.get::<_,i64>(2)?
            }))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!({"threads":rows}))
}
pub fn show(project: &Project, id: &str, include_task_scope: bool) -> Result<Value, Error> {
    let mut conn = store::reader(project)?;
    let db = conn.transaction()?;
    let owner = db.query_row("SELECT owner FROM supervisor", [], |r| r.get(0))?;
    let live = crate::supervisor::occupied(project, owner)?;
    let thread = thread_id(&db, id)?;
    let title: String = db.query_row("SELECT title FROM threads WHERE id=?1", [thread], |r| {
        r.get(0)
    })?;
    let mut s =
        db.prepare("SELECT member,subscribed FROM participants WHERE thread=?1 ORDER BY member")?;
    let people = s
        .query_map([thread], |r| {
            Ok(json!({"member":r.get::<_,String>(0)?,"subscribed":r.get::<_,bool>(1)?}))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut s = db.prepare(
        "SELECT id,sender,kind,body,reply_to,CASE WHEN ?2 THEN scope END
         FROM posts WHERE thread=?1 ORDER BY id",
    )?;
    let messages = s
        .query_map(params![thread, include_task_scope], |r| {
            let mut message = read_message(r)?;
            if let Some(task) = r.get::<_, Option<i64>>(5)? {
                message["task_scope"] = json!(format!("t{task}"));
            }
            Ok(message)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut s=db.prepare("SELECT id,delivery,member,state,error,generation FROM jobs WHERE thread=?1 AND delivery IS NOT NULL ORDER BY id")?;
    let deliveries=s.query_map([thread],|r|{
        let state:String=r.get(3)?;
        Ok(json!({"id":format!("x{}",r.get::<_,i64>(0)?),"message":format!("m{}",r.get::<_,i64>(1)?),
            "member":r.get::<_,String>(2)?,"state":if !live && state=="running" {"needs_reconciliation"}else{&state},
            "error":r.get::<_,Option<String>>(4)?,"generation":r.get::<_,i64>(5)?}))
    })?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(
        json!({"id":id,"title":title,"participants":people,"messages":messages,"deliveries":deliveries}),
    )
}

fn read_message(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id":format!("m{}",r.get::<_,i64>(0)?),"sender":r.get::<_,String>(1)?,
        "kind":r.get::<_,String>(2)?,"text":r.get::<_,String>(3)?,
        "reply_to":r.get::<_,Option<i64>>(4)?.map(|n|format!("m{n}"))
    }))
}

// Re-read committed state, including replies that arrived before the first read.
// Never keep a read transaction open while waiting for the supervisor.
pub fn wait(project: &Project, id: &str, immediate: bool) -> Result<Value, Error> {
    use std::time::{Duration, Instant};
    let unknown = || {
        Error::new(
            "unknown_question",
            "Expected an operator question ID such as m1. Run noxlet thread list.",
        )
    };
    let number = id
        .strip_prefix('m')
        .and_then(|s| s.parse::<i64>().ok())
        .filter(|n| *n > 0 && format!("m{n}") == id)
        .ok_or_else(unknown)?;
    let db = store::reader(project)?;
    let mut query = db.prepare(
        "SELECT j.id,j.state,j.error,s.state,s.owner,s.blocked_route IS NOT NULL,p.thread
         FROM posts p JOIN jobs j ON j.delivery=p.id CROSS JOIN supervisor s
         WHERE p.id=?1 AND p.kind='question' AND p.origin IS NULL",
    )?;
    let deadline = Instant::now() + Duration::from_secs(300);
    loop {
        let (job, mut state, error, mut supervisor, owner, blocked, thread) = query
            .query_row([number], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get(4)?,
                    r.get::<_, bool>(5)?,
                    r.get::<_, i64>(6)?,
                ))
            })
            .optional()?
            .ok_or_else(unknown)?;
        if !crate::supervisor::occupied(project, owner)? {
            supervisor = "stopped".into();
            if state == "running" {
                state = "needs_reconciliation".into();
            }
        }
        if !immediate
            && (state == "running" || (state == "queued" && supervisor == "running" && !blocked))
        {
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "wait_timeout",
                    format!(
                        "Still waiting for {id}. Continue with noxlet wait {id} or inspect noxlet thread show th{thread}."
                    ),
                ));
            }
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }
        if !immediate && !matches!(state.as_str(), "queued" | "waiting" | "done") {
            return Err(Error::new(
                "delivery_failed",
                format!(
                    "Question {id} · x{job}: {state} ({}). Inspect noxlet thread show th{thread} and noxlet status.",
                    error.as_deref().unwrap_or("no result")
                ),
            ));
        }
        let mut result = receipt(&db, number)?;
        result["state"] = json!(state);
        result["supervisor"] = json!(supervisor);
        result["blocked"] = json!(blocked);
        if state == "done" {
            result["reply"] = db.query_row(
                "SELECT id,sender,kind,body,reply_to FROM posts WHERE origin=?1 AND reply_to=?2",
                params![job, number],
                read_message,
            )?;
        }
        return Ok(result);
    }
}
pub fn history(
    db: &Connection,
    thread: i64,
    task: i64,
    revision: &str,
) -> Result<Vec<Value>, Error> {
    let mut s=db.prepare("SELECT id,sender,kind,body,reply_to FROM posts WHERE thread=?1 AND (revision IS NULL OR (revision=?2 AND scope=?3)) ORDER BY id DESC LIMIT 16")?;
    let mut rows = s.query_map(params![thread, revision, task], read_message)?;
    let mut bytes = 0;
    let mut result = Vec::new();
    for item in &mut rows {
        let item = item?;
        bytes += item.to_string().len();
        if bytes > 32768 {
            break;
        }
        result.push(item);
    }
    result.reverse();
    Ok(result)
}

pub fn send(
    project: &Project,
    thread: Option<&str>,
    task: Option<&str>,
    to: &[String],
    text: &str,
    ask: bool,
    key: Option<&str>,
) -> Result<Value, Error> {
    store::write(project, |tx| {
        let fingerprint =
            crate::decisions::revision(&json!([thread, task, to, text, ask]).to_string());
        if let Some(key) = key {
            if key.is_empty() || key.len() > 128 || key.contains(char::is_control) {
                return Err(invalid("Invalid message key"));
            }
            if let Some((id, hash)) = tx
                .query_row(
                    "SELECT id,request_hash FROM posts WHERE request_key=?1",
                    [format!("operator:{key}")],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
                )
                .optional()?
            {
                if hash != fingerprint {
                    return Err(Error::new(
                        "message_conflict",
                        "Key already used for a different message",
                    ));
                }
                return receipt(tx, id);
            }
        }
        let mut note = None;
        let th = if let Some(id) = task {
            let (th, title, scope): (i64, String, i64) = tx
                .query_row(
                    "SELECT thread,instruction,id FROM jobs WHERE delivery IS NULL AND 't'||id=?1",
                    [id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?
                .ok_or_else(|| invalid("Unknown task"))?;
            note = Some((scope, crate::decisions::revision(&title)));
            th
        } else if let Some(id) = thread {
            thread_id(tx, id)?
        } else {
            tx.execute(
                "INSERT OR IGNORE INTO threads(title,general) VALUES('General',1)",
                [],
            )?;
            tx.query_row("SELECT id FROM threads WHERE general=1", [], |r| r.get(0))?
        };
        let mut targets = to.iter().cloned().collect::<BTreeSet<_>>();
        if targets.is_empty() && (ask || (thread.is_none() && task.is_none())) {
            targets.insert(project.team.recipient(None)?.name);
        }
        let msg = Post {
            thread: th,
            text,
            ask,
            targets,
            note,
        };
        let result = post(tx, &project.team, None, msg)?;
        if let Some(key) = key {
            tx.execute(
                "UPDATE posts SET request_key=?1,request_hash=?2 WHERE 'm'||id=?3",
                params![
                    format!("operator:{key}"),
                    fingerprint,
                    result["id"].as_str()
                ],
            )?;
        }
        Ok(result)
    })
}

fn receipt(db: &Connection, id: i64) -> Result<Value, Error> {
    let raw: String = db.query_row(
        "SELECT data FROM events WHERE type='message.sent' AND data->>'id'=?1",
        [format!("m{id}")],
        |r| r.get(0),
    )?;
    serde_json::from_str(&raw).map_err(|_| invalid("Invalid receipt"))
}

struct Post<'a> {
    thread: i64,
    text: &'a str,
    ask: bool,
    targets: BTreeSet<String>,
    note: Option<(i64, String)>,
}

pub fn member_post(
    tx: &Transaction<'_>,
    team: &Team,
    c: &Claim,
    to: &str,
    text: &str,
    ask: bool,
) -> Result<Value, Error> {
    crate::collaboration::validate(tx, c)?;
    if !crate::collaboration::contacts(team, c)
        .iter()
        .any(|id| id == to)
    {
        return Err(Error::new("recipient_denied", "Communication denied"));
    }
    post(
        tx,
        team,
        Some(c),
        Post {
            thread: c.thread,
            text,
            ask,
            targets: BTreeSet::from([to.to_owned()]),
            note: None,
        },
    )
}

fn post(
    tx: &Transaction<'_>,
    team: &Team,
    caller: Option<&Claim>,
    msg: Post<'_>,
) -> Result<Value, Error> {
    let Post {
        thread,
        text,
        ask,
        targets,
        note,
    } = msg;
    if text.trim().is_empty() || text.len() > 4096 || text.contains(char::is_control) {
        return Err(invalid("Use one line up to 4096 bytes"));
    }
    if ask && targets.len() != 1 {
        return Err(invalid("Address a question to one member"));
    }
    let mut recipients = targets.clone();
    // A subscription is to operator posts, never to replies or private member requests.
    if caller.is_none() && !ask && note.is_none() {
        let mut stmt =
            tx.prepare("SELECT member FROM participants WHERE thread=?1 AND subscribed")?;
        for id in stmt.query_map([thread], |r| r.get::<_, String>(0))? {
            recipients.insert(id?);
        }
    }
    let kind = if ask { "question" } else { "message" };
    let sender = caller.map_or("operator", |c| &c.assignment.name);
    let scoped = if let Some((source, _)) = &note
        && !recipients.is_empty()
        && let Some(budget) = crate::cycle::budget(tx, *source)?
    {
        crate::cycle::allow(tx, *source)?;
        Some((*source, budget["id"].clone()))
    } else {
        None
    };
    let available = if let Some(c) = caller {
        if ask {
            crate::collaboration::continuation_space(tx, c, team)? - 1
        } else {
            crate::collaboration::remaining(tx, c.task, team)?
        }
    } else if let Some((source, _)) = &scoped {
        crate::collaboration::remaining(tx, *source, team)?
    } else {
        team.max_runs as i64
    };
    if recipients.len() as i64 > available {
        return Err(Error::new("run_limit", "Not enough calls for recipients"));
    }
    for id in &recipients {
        team.step(id)?;
    }
    let (scope, revision) = note.unzip();
    tx.execute(
        "INSERT INTO posts(thread,sender,kind,body,origin,generation,revision,request_key,scope)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            thread,
            sender,
            kind,
            text,
            caller.map(|c| c.task),
            caller.map(|c| c.generation),
            revision,
            Option::<String>::None,
            scope
        ],
    )?;
    let id = tx.last_insert_rowid();
    let mut root = if let Some(source) = caller
        .map(|c| c.task)
        .or_else(|| scoped.as_ref().map(|s| s.0))
    {
        Some(tx.query_row(
            "SELECT coalesce(root,id) FROM jobs WHERE id=?1",
            [source],
            |r| r.get::<_, i64>(0),
        )?)
    } else {
        None
    };
    let workspace = if let Some(source) = scope {
        tx.query_row("SELECT assignment FROM jobs WHERE id=?1", [source], |r| {
            r.get::<_, crate::assignment::Step>(0)
        })?
        .workspace
    } else {
        caller.and_then(|c| c.assignment.workspace.clone())
    };
    for target in &recipients {
        join(tx, thread, target)?;
        let mut step = team.step(target)?;
        step.workspace = workspace.clone();
        crate::recovery::check_effects(tx, &step, caller.map(|c| c.task), text, None)?;
        tx.execute(
            "INSERT INTO jobs(thread,title,assignment,delivery,subscribed,root,max_runs,max_depth)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                thread,
                text,
                step,
                id,
                !targets.contains(target),
                root,
                team.max_runs,
                team.max_depth
            ],
        )?;
        let job = tx.last_insert_rowid();
        root.get_or_insert(job);
    }
    let mut value = json!({"id":format!("m{id}"),"thread":format!("th{thread}"),"sender":sender,"kind":kind,"recipients":recipients});
    if let Some((_, series)) = scoped {
        value["series"] = series;
    } else if let Some(c) = caller
        && let Some(b) = crate::cycle::budget(tx, c.task)?
    {
        value["series"] = b["id"].clone();
    }
    if let Some(job) = scope.or_else(|| caller.map(|c| c.task)) {
        value["job"] = json!(job);
    }
    crate::events::append_returning(tx, "message.sent", value)
}

pub fn reply(tx: &Transaction<'_>, c: &Claim, text: &str) -> Result<(), Error> {
    let Some(cause) = c.delivery else {
        return Ok(());
    };
    tx.execute("INSERT INTO posts(thread,sender,kind,body,reply_to,origin,generation) VALUES(?1,?2,'reply',?3,?4,?5,?6)",params![c.thread,c.assignment.name,text,cause,c.task,c.generation])?;
    append(
        tx,
        "message.reply",
        json!({"id":format!("m{}",tx.last_insert_rowid()),"thread":format!("th{}",c.thread),"reply_to":format!("m{cause}"),"member":c.assignment.name}),
    )
}
