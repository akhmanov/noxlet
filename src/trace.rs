//! Opt-in, content-free measurements. Never persist adapter parts or member requests.
use crate::{Error, member::Request, worker::counter};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    time::Duration,
};

pub fn prompt(
    input: &Value,
    total: usize,
    role: usize,
    references: &[Value],
    resumed: bool,
) -> String {
    let mut parts = BTreeMap::from([("role_and_skill", role)]);
    for (key, value) in input.as_object().unwrap() {
        parts.insert(key, value.to_string().len());
    }
    parts.insert("framing", total - parts.values().sum::<usize>());
    let mut results = BTreeMap::new();
    for key in ["children", "prerequisites"] {
        for item in input[key].as_array().into_iter().flatten() {
            if !references.contains(&item["id"])
                && let Some(s) = item["result"].as_str()
            {
                results.insert(item["id"].as_str().unwrap(), s.len());
            }
        }
    }
    json!({"parts":parts,"results":results,"references":references.len(),"resumed":resumed})
        .to_string()
}

#[derive(Default)]
pub struct Steps {
    pub limit_ms: u64,
    pub start: Option<u64>,
    pub rows: Vec<Value>,
    tools: Vec<Value>,
}

impl Steps {
    pub fn new(limit_ms: u64) -> Self {
        Self {
            limit_ms,
            ..Self::default()
        }
    }
    pub fn tool(&mut self, part: &Value) {
        let category = match part["tool"].as_str() {
            Some("bash" | "shell") => "shell",
            Some(
                name @ ("read" | "write" | "edit" | "glob" | "grep" | "skill" | "patch"
                | "apply_patch" | "webfetch" | "websearch" | "task"),
            ) => name,
            _ => "other",
        };
        let state = &part["state"];
        let time = &state["time"];
        let ms = time["end"]
            .as_u64()
            .zip(time["start"].as_u64())
            .and_then(|(end, start)| end.checked_sub(start))
            .filter(|n| *n <= self.limit_ms);
        let success = match state["status"].as_str() {
            Some("completed") => Some(true),
            Some("error") => Some(false),
            _ => None,
        };
        self.tools.push(
            json!({"category":category,"elapsed_ms":ms,"success":success,
            "output_bytes":state["output"].as_str().map(str::len)}),
        );
    }

    pub fn finish(&mut self, event: &Value) {
        let tokens = &event["part"]["tokens"];
        let ms = self
            .start
            .take()
            .and_then(|start| event["timestamp"].as_u64()?.checked_sub(start))
            .filter(|n| *n <= self.limit_ms);
        self.rows.push(json!({"step":self.rows.len()+1,"elapsed_ms":ms,
            "tools":std::mem::take(&mut self.tools),"input_tokens":counter(&tokens["input"]),
            "output_tokens":counter(&tokens["output"]),"cache_read_tokens":counter(&tokens["cache"]["read"]),
            "cache_write_tokens":counter(&tokens["cache"]["write"])}));
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Counts {
    calls: u64,
    failures: u64,
    repeats: u64,
    response_bytes: u64,
    elapsed_us: u64,
}

#[derive(Default)]
pub struct Commands {
    pub counts: BTreeMap<&'static str, Counts>,
    seen: HashSet<String>,
}

impl Commands {
    pub fn begin(&mut self, req: &Request) -> &'static str {
        let name = match req {
            Request::Replace { .. } => "task replace",
            Request::Accept { .. } => "task accept",
            Request::Cycle { choice, .. } => choice.name(),
            Request::Identity => "whoami",
            Request::Team => "team",
            Request::Help => "help",
            Request::Tasks { id: None } => "task list",
            Request::Tasks { .. } => "task show",
            Request::Thread { .. } => "thread show",
            Request::Records { id: None, .. } => "decision list",
            Request::Records { .. } => "decision show",
            Request::Report(_) => "report",
            Request::Status => "status",
            Request::Answer { .. } => "wait",
            Request::Task { .. } => "task",
            Request::Send { ask: true, .. } => "ask",
            Request::Send { .. } => "send",
            Request::Decide { .. } => "decision add",
            Request::Question { .. } => "decision request",
            Request::Yield { .. } => "yield",
            Request::Complete { .. } => "complete",
            Request::Fail { .. } => "fail",
        };
        let counts = self.counts.entry(name).or_default();
        counts.calls += 1;
        // Compare requests only in memory, within this single attempt.
        if !self
            .seen
            .insert(crate::decisions::revision(&json!(req).to_string()))
        {
            counts.repeats += 1;
        }
        name
    }

    pub fn finish(&mut self, name: &'static str, elapsed: Duration, result: &Result<Value, Error>) {
        let c = self.counts.get_mut(name).unwrap();
        c.elapsed_us += elapsed.as_micros() as u64;
        match result {
            Ok(value) => c.response_bytes += value.to_string().len() as u64 + 1,
            Err(_) => c.failures += 1,
        }
    }
}

#[derive(Clone, Default, clap::Args, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    /// Select one exact task or delivery ID (tN or xN).
    #[arg(long)]
    task: Option<String>,
    /// Select attempts by a single member.
    #[arg(long)]
    member: Option<String>,
    /// Select an attempt generation of --task.
    #[arg(long, requires="task", value_parser=clap::value_parser!(i64).range(1..))]
    generation: Option<i64>,
    /// Show final prompt composition in UTF-8 bytes.
    #[arg(long)]
    prompts: bool,
    /// Show adapter steps, token counters and tool categories.
    #[arg(long)]
    steps: bool,
    /// Show member operation counts, failures, repeats and response sizes.
    #[arg(long)]
    commands: bool,
    /// Summarize wait, execution, retries and repeated result bytes.
    #[arg(long)]
    efficiency: bool,
}

impl Options {
    pub fn selected(&self) -> bool {
        self.task.is_some()
            || self.member.is_some()
            || self.generation.is_some()
            || self.prompts
            || self.steps
            || self.commands
            || self.efficiency
    }

    pub fn report(&self, db: &Connection, root: Option<i64>, live: bool) -> Result<Value, Error> {
        let mut stmt = db.prepare(
            "SELECT (CASE WHEN j.delivery IS NULL THEN 't' ELSE 'x' END)||j.id AS job_id,
             r.generation,r.member,r.state,r.pid IS NOT NULL,r.queue_ms,r.retry,o.elapsed_ms,
             r.prompt_trace,CASE WHEN ?4 THEN o.step_trace END,CASE WHEN ?5 THEN o.command_trace END,
             (CASE WHEN parent.delivery IS NULL THEN 't' ELSE 'x' END)||parent.id,
             r.route,j.assignment->>'adapter',o.input_tokens,o.output_tokens,'c'||c.series,
             (SELECT data->>'timeout_seconds' FROM events WHERE type='worker.started' AND coalesce(data->>'task_id',data->>'delivery_id')=(CASE WHEN j.delivery IS NULL THEN 't' ELSE 'x' END)||j.id AND data->>'generation'=r.generation)
             FROM runs r JOIN jobs j ON j.id=r.task JOIN jobs parent ON parent.id=coalesce(j.root,j.id)
             LEFT JOIN cycles c ON c.root=parent.id
             LEFT JOIN observations o ON o.task=r.task AND o.generation=r.generation
             WHERE r.generation>0 AND (?1 IS NULL OR parent.id=?1) AND (?2 IS NULL OR job_id=?2)
             AND (?3 IS NULL OR r.member=?3) ORDER BY r.task,r.generation")?;
        let mut rows = stmt.query(params![
            root,
            self.task,
            self.member,
            self.steps || self.efficiency,
            self.commands || self.efficiency
        ])?;
        let mut result = json!({});
        let mut attempts = Vec::new();
        let mut summary = Summary::default();
        let mut commands = BTreeMap::<String, Counts>::new();
        let mut seen = HashSet::new();
        let mut previous_job = String::new();
        let include_attempts = !self.efficiency || self.steps || self.prompts || self.commands;
        while let Some(row) = rows.next()? {
            let job: String = row.get(0)?;
            let generation: i64 = row.get(1)?;
            let detail = |i| -> Result<Value, Error> {
                row.get::<_, Option<String>>(i)?
                    .map(|s| {
                        serde_json::from_str(&s)
                            .map_err(|_| Error::new("invalid_trace", "Invalid stored measurement"))
                    })
                    .unwrap_or(Ok(Value::Null))
            };
            let prompt = detail(8)?;
            if previous_job != job {
                seen.clear();
                previous_job.clone_from(&job);
            }
            let mut repeated = 0;
            let mut inline = 0;
            for (id, size) in prompt["results"].as_object().into_iter().flatten() {
                let bytes = size.as_u64().unwrap_or_default();
                inline += bytes;
                if !seen.insert(id.clone()) {
                    repeated += bytes;
                }
            }
            if self.generation.is_some_and(|g| g != generation) {
                continue;
            }
            let mut state: String = row.get(3)?;
            if !live && matches!(state.as_str(), "running" | "launching") {
                state = "needs_reconciliation".into();
            }
            let launched: bool = row.get(4)?;
            let queue: Option<i64> = row.get(5)?;
            let retry: bool = row.get(6)?;
            let elapsed: Option<i64> = row.get(7)?;
            let traced = !prompt.is_null();
            let steps = detail(9)?;
            if self.efficiency
                && let Some(entries) = steps.as_array()
            {
                summary.add_steps(entries);
            }
            let operations = detail(10)?;
            if !operations.is_null() {
                summary.command_runs += 1;
                let counts: BTreeMap<String, Counts> =
                    serde_json::from_value(operations.clone())
                        .map_err(|_| Error::new("invalid_trace", "Invalid stored operations"))?;
                for (name, c) in counts {
                    let total = commands.entry(name).or_default();
                    total.calls += c.calls;
                    total.repeats += c.repeats;
                    total.failures += c.failures;
                    total.elapsed_us += c.elapsed_us;
                    total.response_bytes += c.response_bytes;
                }
            }
            if self.efficiency && launched {
                summary.launches += 1;
                summary.failed += u64::from(state == "failed");
                summary.retries += u64::from(retry);
                if let Some(ms) = elapsed {
                    summary.measured += 1;
                    *summary.worker_ms.get_or_insert(0) += ms;
                    if retry {
                        summary.measured_retries += 1;
                        *summary.retry_ms.get_or_insert(0) += ms;
                    }
                }
                if let Some(ms) = queue {
                    summary.queued += 1;
                    *summary.queue_ms.get_or_insert(0) += ms;
                }
                if traced {
                    summary.traced += 1;
                    for (key, n) in prompt["parts"].as_object().into_iter().flatten() {
                        *summary.prompt.entry(key.clone()).or_default() +=
                            n.as_u64().unwrap_or_default();
                    }
                    *summary.inline_result_bytes.get_or_insert(0) += inline;
                    *summary.repeated_result_bytes.get_or_insert(0) += repeated;
                    *summary.resumes.get_or_insert(0) += u64::from(prompt["resumed"] == true);
                }
            }
            if !include_attempts {
                continue;
            }
            let mut a = json!({
                "job":job, "generation":generation, "member":row.get::<_,String>(2)?,
                "root":row.get::<_,String>(11)?, "state":state, "traced":traced, "retry":retry,
                "launch_acknowledged":launched, "elapsed_ms":elapsed, "queue_ms":queue,
                "route":row.get::<_,String>(12)?, "adapter":row.get::<_,String>(13)?,
                "input_tokens":row.get::<_,Option<i64>>(14)?, "output_tokens":row.get::<_,Option<i64>>(15)?,
                "series":row.get::<_,Option<String>>(16)?,"timeout_seconds":row.get::<_,Option<i64>>(17)?
            });
            if self.prompts {
                a["prompt"] = prompt["parts"].clone();
                a["references"] = prompt["references"].clone();
                a["resumed"] = prompt["resumed"].clone();
                a["inline_result_bytes"] = json!(traced.then_some(inline));
                a["repeated_result_bytes"] = json!(traced.then_some(repeated));
            }
            if self.steps {
                a["steps"] = steps;
            }
            if self.commands {
                a["commands"] = operations;
            }
            attempts.push(a);
        }
        if self.commands || self.efficiency {
            result["command_runs"] = json!(summary.command_runs);
            result["commands"] = json!(commands);
        }
        if self.efficiency {
            result["efficiency"] = json!(summary);
        }
        if include_attempts {
            result["attempts"] = Value::Array(attempts);
        }
        Ok(result)
    }
}

#[derive(Default, Serialize)]
struct Summary {
    launches: u64,
    traced: u64,
    measured: u64,
    queued: u64,
    command_runs: u64,
    step_runs: u64,
    steps: Option<usize>,
    prompt: BTreeMap<String, u64>,
    tools: BTreeMap<String, ToolStats>,
    failed: u64,
    retries: u64,
    measured_retries: u64,
    retry_ms: Option<i64>,
    resumes: Option<u64>,
    worker_ms: Option<i64>,
    queue_ms: Option<i64>,
    inline_result_bytes: Option<u64>,
    repeated_result_bytes: Option<u64>,
}

impl Summary {
    fn add_steps(&mut self, entries: &[Value]) {
        self.step_runs += 1;
        *self.steps.get_or_insert(0) += entries.len();
        for step in entries {
            for tool in step["tools"].as_array().into_iter().flatten() {
                let name = tool["category"].as_str().unwrap_or("other");
                let stats = self.tools.entry(name.to_string()).or_default();
                stats.calls += 1;
                stats.errors += u64::from(tool["success"] == false);
                stats.outcomes += u64::from(tool["success"].is_boolean());
                if let Some(size) = tool["output_bytes"].as_u64() {
                    stats.outputs += 1;
                    *stats.output_bytes.get_or_insert(0) += size;
                }
                if let Some(ms) = tool["elapsed_ms"].as_u64() {
                    stats.timed += 1;
                    *stats.elapsed_ms.get_or_insert(0) += ms;
                }
            }
        }
    }
}

#[derive(Default, Serialize)]
struct ToolStats {
    calls: u64,
    outcomes: u64,
    errors: u64,
    timed: u64,
    elapsed_ms: Option<u64>,
    outputs: u64,
    output_bytes: Option<u64>,
}
