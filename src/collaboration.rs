use crate::member::Request;
use crate::{Error, events::append, jobs::Claim, team::Team};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(2);

const MAX_FRAME: usize = 1024 * 1024;

fn stale() -> Error {
    Error::new("stale_attempt", "The member attempt is no longer active")
}

// A private, short-lived endpoint per child. Only the supervisor can admit a
// request; the client supplies neither a project path nor a sender identity.
pub struct Channel {
    listener: TcpListener,
    secret: String,
    pub commands: Option<crate::trace::Commands>,
}

impl Channel {
    pub fn new(trace: bool) -> Result<Self, Error> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let mut bytes = [0u8; 32];
        std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
        let secret = bytes.iter().map(|b| format!("{b:02x}")).collect();
        Ok(Self {
            listener,
            secret,
            commands: trace.then(Default::default),
        })
    }
    pub fn context(&self) -> Result<String, Error> {
        Ok(format!(
            "{}:{}",
            self.listener.local_addr()?.port(),
            self.secret
        ))
    }

    pub fn serve(
        &mut self,
        db: &mut Connection,
        team: &Team,
        claim: &Claim,
        finished: impl Fn() -> bool,
    ) -> Result<(), Error> {
        let (mut socket, _) = match self.listener.accept() {
            Ok(pair) => pair,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        // macOS can inherit O_NONBLOCK from the listener. Only the accepted
        // stream should wait for fragments, within one deadline for the frame.
        socket.set_nonblocking(false)?;
        socket.set_write_timeout(Some(Duration::from_millis(100)))?;
        let mut operation = None;
        let result = (|| -> Result<Value, Error> {
            let deadline = Instant::now() + Duration::from_millis(100);
            let mut data = Vec::new();
            let mut buf = [0; 4096];
            while !data.ends_with(b"\n") {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if data.len() >= MAX_FRAME || remaining.is_zero() {
                    return Err(stale());
                }
                socket.set_read_timeout(Some(remaining))?;
                let n = match socket.read(&mut buf) {
                    Ok(n) => n,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => return Err(stale()),
                };
                if n == 0 || data.len() + n > MAX_FRAME || Instant::now() >= deadline {
                    return Err(stale());
                }
                data.extend_from_slice(&buf[..n]);
            }
            let line = std::str::from_utf8(&data).map_err(|_| stale())?;
            let (secret, request) = line
                .strip_suffix('\n')
                .and_then(|l| l.split_once(' '))
                .ok_or_else(stale)?;
            if secret != self.secret {
                return Err(stale());
            }
            let request = serde_json::from_str::<Request>(request).map_err(|_| stale())?;
            if let Some(commands) = &mut self.commands {
                operation = Some((commands.begin(&request), Instant::now()));
            }
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            if finished() {
                return Err(stale());
            }
            let value = crate::member::execute(&tx, team, claim, request)?;
            if value.to_string().len() > MAX_FRAME - 64 {
                return Err(Error::new(
                    "response_limit",
                    "Request a smaller scope or an individual task",
                ));
            }
            tx.commit()?;
            Ok(value)
        })();
        if let (Some(commands), Some((name, started))) = (&mut self.commands, operation) {
            commands.finish(name, started.elapsed(), &result);
        }
        let reply = match result {
            Ok(value) => json!({"value":value}),
            Err(error) => json!({"error":error}),
        };
        let _ = socket.write_all(format!("{reply}\n").as_bytes());
        Ok(())
    }
}

pub fn call(context: &str, request: Request) -> Result<Value, Error> {
    let (port, secret) = context.split_once(':').ok_or_else(stale)?;
    if secret.len() != 64 || !secret.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(stale());
    }
    let addr = (
        Ipv4Addr::LOCALHOST,
        port.parse::<u16>().map_err(|_| stale())?,
    )
        .into();
    let mut stream = TcpStream::connect_timeout(&addr, TIMEOUT).map_err(|_| stale())?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let frame = format!("{secret} {}\n", json!(request));
    stream.write_all(frame.as_bytes()).map_err(|_| stale())?;
    let mut reply = String::new();
    BufReader::new(stream)
        .take(MAX_FRAME as u64)
        .read_line(&mut reply)
        .map_err(|_| stale())?;
    let mut response: Value = serde_json::from_str(&reply).map_err(|_| stale())?;
    if let Some(code) = response["error"]["code"].as_str() {
        return Err(Error::new(
            code,
            response["error"]["message"]
                .as_str()
                .unwrap_or("Member request refused"),
        ));
    }
    response.get_mut("value").map(Value::take).ok_or_else(stale)
}

pub fn validate(tx: &Transaction<'_>, c: &Claim) -> Result<(), Error> {
    let active:bool=tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM jobs t JOIN runs r ON r.task=t.id AND r.generation=t.generation
         CROSS JOIN supervisor s WHERE t.id=?1 AND t.generation=?2 AND t.instruction=?3 AND t.assignment=?4
         AND t.state='running' AND r.state='running' AND r.member=?5 AND s.owner=?6 AND s.state='running')",
        params![c.task,c.generation,c.title,c.assignment,c.assignment.name,std::process::id()],|r|r.get(0))?;
    if !active {
        return Err(stale());
    }
    Ok(())
}

pub fn recipients(team: &Team, c: &Claim) -> Vec<String> {
    let step = &c.assignment;
    if c.delivery.is_some() {
        return vec![];
    }
    let Some(current) = team.agents.get(&step.name) else {
        return vec![];
    };
    step.agent
        .permissions
        .delegate
        .intersection(&current.permissions.delegate)
        .cloned()
        .collect()
}

pub fn contacts(team: &Team, c: &Claim) -> Vec<String> {
    let step = &c.assignment;
    let Some(current) = team.agents.get(&step.name) else {
        return vec![];
    };
    if c.delivery.is_some() {
        return vec![];
    }
    step.agent
        .permissions
        .communicate
        .intersection(&current.permissions.communicate)
        .cloned()
        .collect()
}

// Each queued, waiting or blocked task reserves one future invocation. The
// immediate transaction serializes concurrent siblings and their continuations.
pub fn remaining(tx: &Transaction<'_>, task: i64, team: &Team) -> Result<i64, Error> {
    let local: i64 = tx.query_row(
        "WITH tree AS (SELECT coalesce(root,id) AS id FROM jobs WHERE id=?1)
         SELECT min(r.max_runs,?2)-sum(t.generation + (t.state IN ('queued','waiting','blocked') OR
         (t.state='running' AND EXISTS(SELECT 1 FROM runs a WHERE a.task=t.id AND a.generation=t.generation AND a.resume_reserved))))
        FROM tree JOIN jobs r ON r.id=tree.id JOIN jobs t ON t.id=r.id OR t.root=r.id",
        params![task, team.max_runs],
        |r| r.get(0),
    )?;
    Ok(local.min(crate::cycle::remaining(tx, task)?.unwrap_or(local)))
}

// A caller can use its own reserved continuation but siblings cannot spend it.
pub fn continuation_space(tx: &Transaction<'_>, c: &Claim, team: &Team) -> Result<i64, Error> {
    let held: i64 = tx.query_row(
        "SELECT resume_reserved FROM runs WHERE task=?1 AND generation=?2",
        [c.task, c.generation],
        |r| r.get(0),
    )?;
    Ok(remaining(tx, c.task, team)? + held)
}

// Revalidate the whole delegation chain against the supervisor's loaded team.
// The original caller's title must still match the generation that authorized it.
pub fn authorized(tx: &Transaction<'_>, task: i64, team: &Team) -> Result<bool, Error> {
    let delivery=tx.query_row(
        "SELECT p.sender,j.member,j.subscribed,coalesce(a.subscribed,0),parent.instruction,r.revision,p.origin
         FROM jobs j JOIN posts p ON p.id=j.delivery
         LEFT JOIN participants a ON a.thread=j.thread AND a.member=j.member
         LEFT JOIN jobs parent ON parent.id=p.origin
         LEFT JOIN runs r ON r.task=p.origin AND r.generation=p.generation WHERE j.id=?1",
        [task],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,bool>(2)?,
            r.get::<_,bool>(3)?,r.get::<_,Option<String>>(4)?,r.get::<_,Option<String>>(5)?,r.get::<_,Option<i64>>(6)?))).optional()?;
    let task = if let Some((sender, target, subscribed, active, title, previous, origin)) = delivery
    {
        if sender == "operator" {
            return Ok(!subscribed || active);
        }
        if !team
            .agents
            .get(&sender)
            .is_some_and(|a| a.permissions.communicate.contains(&target))
            || title.as_deref().map(crate::decisions::revision) != previous
        {
            return Ok(false);
        }
        let Some(id) = origin else { return Ok(false) };
        id
    } else {
        task
    };
    let mut stmt=tx.prepare(
        "WITH RECURSIVE chain(id,parent,parent_generation,depth) AS (
           SELECT id,parent,parent_generation,depth FROM jobs WHERE id=?1
           UNION ALL SELECT t.id,t.parent,t.parent_generation,t.depth FROM jobs t JOIN chain ON t.id=chain.parent)
         SELECT r.member, child.member,p.instruction,r.revision,chain.depth
         FROM chain JOIN jobs child ON child.id=chain.id JOIN jobs p ON p.id=chain.parent
         JOIN runs r ON r.task=p.id AND r.generation=chain.parent_generation")?;
    let mut rows = stmt.query([task])?;
    while let Some(row) = rows.next()? {
        let sender: String = row.get(0)?;
        let recipient: String = row.get(1)?;
        if !team
            .agents
            .get(&sender)
            .is_some_and(|a| a.permissions.delegate.contains(&recipient))
            || crate::decisions::revision(&row.get::<_, String>(2)?) != row.get::<_, String>(3)?
            || row.get::<_, u32>(4)? > team.max_depth
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn delegate(
    tx: &Transaction<'_>,
    team: &Team,
    c: &Claim,
    to: &str,
    title: &str,
    body: Option<&str>,
    wait: bool,
) -> Result<i64, Error> {
    validate(tx, c)?;
    if !recipients(team, c).iter().any(|id| id == to) {
        return Err(Error::new(
            "recipient_denied",
            "Member cannot delegate to this recipient",
        ));
    }
    crate::member::check_text("title", title, 2048, false)?;
    if let Some(text) = body {
        crate::member::check_text("body", text, 32768, true)?;
    }
    let (root, depth, max_depth): (i64, u32, u32) = tx.query_row(
        "SELECT coalesce(root,id),depth,max_depth FROM jobs WHERE id=?1",
        [c.task],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if depth >= max_depth.min(team.max_depth) {
        return Err(Error::new(
            "depth_limit",
            "Maximum delegation depth reached",
        ));
    }
    let cycle: bool = tx.query_row(
        "WITH RECURSIVE ancestors(id,parent) AS (SELECT id,parent FROM jobs WHERE id=?1
         UNION ALL SELECT t.id,t.parent FROM jobs t JOIN ancestors a ON t.id=a.parent)
         SELECT EXISTS(SELECT 1 FROM ancestors JOIN jobs USING(id) WHERE member=?2)",
        params![c.task, to],
        |r| r.get(0),
    )?;
    if cycle {
        return Err(Error::new(
            "delegation_cycle",
            "Cannot delegate back to an ancestor",
        ));
    }
    let available = if wait {
        continuation_space(tx, c, team)? - 1
    } else {
        remaining(tx, c.task, team)?
    };
    if available < 1 {
        return Err(Error::new(
            "run_limit",
            "No remaining calls for delegation and continuation",
        ));
    }
    let mut step = team.step(to)?;
    step.workspace = c.assignment.workspace.clone();
    crate::recovery::check_effects(tx, &step, Some(c.task), title, body)?;
    tx.execute(
        "INSERT INTO jobs(parent,root,depth,max_depth,title,assignment,parent_generation,thread,body) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![c.task, root, depth + 1, max_depth, title, step,c.generation,c.thread,body],
    )?;
    let id = tx.last_insert_rowid();
    crate::conversation::join(tx, c.thread, to)?;
    append(
        tx,
        "task.queued",
        json!({"task_id":format!("t{id}"),"member":to,"parent":format!("t{}",c.task),"sender":c.assignment.name,"generation":c.generation,"reserve":wait}),
    )?;
    Ok(id)
}

pub fn wake(tx: &Transaction<'_>, child: i64) -> Result<(), Error> {
    if let Some(parent)=tx.query_row("DELETE FROM waits WHERE target=?1 RETURNING task",[child],|r|r.get::<_,i64>(0)).optional()? && tx.execute("UPDATE jobs SET state='queued' WHERE state='blocked' AND id=?1 AND NOT EXISTS(SELECT 1 FROM waits WHERE task=?1)",[parent])?==1 {
        let cause:String=tx.query_row("SELECT (CASE WHEN delivery IS NULL THEN 't' ELSE 'x' END)||id FROM jobs WHERE id=?1",[child],|r|r.get(0))?;
        append(tx,"task.queued",json!({"task_id":format!("t{parent}"),"resumed_by":cause}))?;
    }
    Ok(())
}
