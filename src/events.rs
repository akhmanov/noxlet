use std::io::{self, Write};
use std::time::Duration;

use rusqlite::Transaction;
use serde_json::{Value, json};

use crate::{Error, project::Project, store};

pub fn append(tx: &Transaction<'_>, kind: &str, data: Value) -> Result<(), Error> {
    append_returning(tx, kind, data).map(drop)
}

pub fn append_returning(tx: &Transaction<'_>, kind: &str, mut data: Value) -> Result<Value, Error> {
    let id = data
        .as_object_mut()
        .unwrap()
        .remove("job")
        .and_then(|v| v.as_i64())
        .or_else(|| data["task_id"].as_str()?.get(1..)?.parse().ok());
    let mut event = kind.to_owned();
    if let Some(id) = id {
        let (thread, member, delivery): (i64, String, Option<i64>) = tx.query_row(
            "SELECT thread,member,delivery FROM jobs WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        data["thread"] = json!(format!("th{thread}"));
        if data["member"].is_null() {
            data["member"] = json!(member);
        }
        if let Some(message) = delivery {
            data.as_object_mut().unwrap().remove("task_id");
            data["delivery_id"] = json!(format!("x{id}"));
            data["message_id"] = json!(format!("m{message}"));
            if let Some(suffix) = kind.strip_prefix("task.") {
                event = format!("delivery.{suffix}");
            }
        } else {
            data["task_id"] = json!(format!("t{id}"));
        }
    }
    tx.execute(
        "INSERT INTO events(type,data) VALUES (?1,?2)",
        [&event, &data.to_string()],
    )?;
    Ok(data)
}

#[derive(Default, clap::Args)]
pub struct Filter {
    /// Match a discussion ID (for example th1).
    #[arg(long)]
    thread: Option<String>,
    /// Match a task ID (for example t1).
    #[arg(long)]
    task: Option<String>,
    /// Match a member, sender or recipient.
    #[arg(long)]
    member: Option<String>,
}
pub fn log(
    project: &Project,
    after: Option<i64>,
    decisions: bool,
    json: bool,
    follow: bool,
    filter: &Filter,
    ui: &crate::ui::Ui,
) -> Result<(), Error> {
    // A transient empty reader would never see the first durable event. Anchor
    // the cursor at zero before waiting, even if intake wins the open race.
    let mut after = after;
    if follow && !store::exists(project)? {
        if after.unwrap_or(0) != 0 {
            return Err(Error::new("invalid_cursor", "Last available sequence is 0"));
        }
        after = Some(0);
        while !store::exists(project)? {
            std::thread::sleep(Duration::from_millis(75));
        }
    }
    let db = store::reader(project)?;
    let high: i64 = db.query_row("SELECT coalesce(max(sequence),0) FROM events", [], |r| {
        r.get(0)
    })?;
    let mut cursor = after.unwrap_or(if follow { high } else { 0 });
    let mut items = Vec::new();
    if !(0..=high).contains(&cursor)
        || (cursor != 0
            && !db.query_row(
                "SELECT EXISTS(SELECT 1 FROM events WHERE sequence=?1)",
                [cursor],
                |r| r.get::<_, bool>(0),
            )?)
    {
        return Err(Error::new(
            "invalid_cursor",
            format!("Last available sequence is {high}"),
        ));
    }
    let mut stmt = db.prepare(
        "SELECT sequence,type,data FROM events WHERE sequence > ?1 ORDER BY sequence LIMIT 128",
    )?;
    let mut out = io::stdout().lock();
    loop {
        if !follow && cursor >= high {
            if json {
                writeln!(out, "{}", json!({"events":items}))?;
            }
            return Ok(());
        }
        // Release the SQLite read snapshot before potentially blocking on the consumer.
        let batch = stmt
            .query_map([cursor], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if batch.is_empty() {
            if !follow {
                return Err(Error::new("invalid_cursor", "Event history is incomplete"));
            }
            std::thread::sleep(Duration::from_millis(75));
        }
        for (sequence, kind, raw) in batch {
            if !follow && sequence > high {
                break;
            }
            if cursor.checked_add(1) != Some(sequence) {
                return Err(Error::new("invalid_cursor", "Event history is incomplete"));
            }
            cursor = sequence;
            if decisions && !kind.starts_with("decision.") {
                continue;
            }
            let data: Value = serde_json::from_str(&raw)
                .map_err(|_| Error::new("invalid_event", "Invalid committed event"))?;
            if filter.thread.as_ref().is_some_and(|v| data["thread"] != *v)
                || filter.member.as_ref().is_some_and(|v| {
                    data["member"] != *v
                        && data["sender"] != *v
                        && !data["recipients"]
                            .as_array()
                            .is_some_and(|ids| ids.iter().any(|id| id == v))
                })
                || filter.task.as_ref().is_some_and(|v| data["task_id"] != *v)
            {
                continue;
            }
            if json && !follow {
                items.push(
                    json!({"project_id":project.id,"sequence":sequence,"type":kind,"data":data}),
                );
                continue;
            }
            let result = if json {
                writeln!(
                    out,
                    "{}",
                    json!({"project_id":project.id, "sequence":sequence, "type":kind, "data":data})
                )
            } else {
                writeln!(out, "{}", ui.event(sequence, &kind, &data))
            };
            if let Err(err) = result.and_then(|_| out.flush()) {
                if err.kind() == io::ErrorKind::BrokenPipe {
                    return Ok(());
                }
                return Err(err.into());
            }
        }
    }
}
