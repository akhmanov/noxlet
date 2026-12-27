use std::io::{self, Write};
use std::time::Duration;

use rusqlite::Transaction;
use serde_json::{Value, json};

use crate::{Error, project::Project, store};

pub fn append(tx: &Transaction<'_>, kind: &str, data: Value) -> Result<(), Error> {
    tx.execute(
        "INSERT INTO events(type,data) VALUES (?1,?2)",
        [kind, &data.to_string()],
    )?;
    Ok(())
}

pub fn follow(
    project: &Project,
    after: Option<i64>,
    decisions: bool,
    json: bool,
) -> Result<(), Error> {
    let db = store::reader(project)?;
    let high: i64 = db.query_row("SELECT coalesce(max(sequence),0) FROM events", [], |r| {
        r.get(0)
    })?;
    let mut cursor = after.unwrap_or(high);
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
            std::thread::sleep(Duration::from_millis(75));
        }
        for (sequence, kind, raw) in batch {
            if cursor.checked_add(1) != Some(sequence) {
                return Err(Error::new("invalid_cursor", "Event history is incomplete"));
            }
            cursor = sequence;
            if decisions && !kind.starts_with("decision.") {
                continue;
            }
            let data: Value = serde_json::from_str(&raw)
                .map_err(|_| Error::new("invalid_event", "Invalid committed event"))?;
            let result = if json {
                writeln!(
                    out,
                    "{}",
                    json!({"project_id":project.id, "sequence":sequence, "type":kind, "data":data})
                )
            } else {
                writeln!(out, "{sequence}\t{kind}\t{data}")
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
