//! Presentation for operators. Machine responses and member calls bypass it.
use std::{
    collections::HashMap,
    env,
    io::{self, IsTerminal},
};

use serde_json::Value;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::{Error, project::Project, store::Task};

const BOLD: &str = "1";
const MUTED: &str = "2";
const ACCENT: &str = "36";
const GOOD: &str = "32";
const WARN: &str = "33";
const BAD: &str = "31";
const ACTIVE: &str = "34";

pub struct Ui {
    tty: bool,
    color: bool,
    width: usize,
    verbose: bool,
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("—")
}
fn rows(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
fn who(name: &str) -> String {
    if name == "operator" {
        "You".into()
    } else {
        format!("@{name}")
    }
}
fn people(ids: &Value) -> String {
    rows(ids)
        .iter()
        .map(|id| who(text(id)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn clean(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .collect()
}

fn state_style(state: &str) -> (&'static str, &'static str) {
    match state {
        "running" | "launching" => ("●", ACTIVE),
        "done" | "resolved" | "ready" => ("✓", GOOD),
        "waiting" | "pending" | "paused" => ("◷", WARN),
        "blocked" => ("◇", WARN),
        "failed" | "rejected" => ("✗", BAD),
        "interrupted" | "needs_reconciliation" | "needs reconciliation" => ("!", BAD),
        "stopped" | "stopping" => ("■", MUTED),
        _ => ("○", MUTED),
    }
}

impl Ui {
    pub fn new(verbose: bool) -> Self {
        Self::stream(io::stdout(), verbose)
    }

    fn stream(fd: impl IsTerminal + std::os::fd::AsFd, verbose: bool) -> Self {
        let tty = fd.is_terminal() && env::var_os("TERM").is_none_or(|v| v != "dumb");
        let width = rustix::termios::tcgetwinsize(fd)
            .ok()
            .map(|s| usize::from(s.ws_col))
            .filter(|n| *n > 0)
            .or_else(|| env::var("COLUMNS").ok()?.parse().ok())
            .unwrap_or(80)
            .clamp(16, 240);
        Self {
            tty,
            color: tty && env::var_os("NO_COLOR").is_none(),
            width,
            verbose,
        }
    }

    fn paint(&self, style: &str, s: &str) -> String {
        if self.color && !style.is_empty() {
            format!("\x1b[{style}m{s}\x1b[0m")
        } else {
            s.into()
        }
    }
    fn formatted(&self, indent: usize, style: &str, s: &str) -> String {
        let left = if self.tty { indent + 2 } else { indent };
        let width = self.width.saturating_sub(left).max(1);
        let mut lines = Vec::new();
        let mut push = |line: &str| lines.push(format!("{:left$}{}", "", self.paint(style, line)));
        for line in clean(s).split('\n') {
            let mut rest = line;
            while self.tty && !rest.is_empty() {
                let mut used = 0;
                let mut space = None;
                let mut cut = rest.len();
                for (i, c) in rest.char_indices() {
                    used += c.width().unwrap_or(0);
                    if c == ' ' && i > 0 {
                        space = Some(i);
                    }
                    if used > width {
                        cut = i;
                        break;
                    }
                }
                if cut == rest.len() {
                    break;
                }
                let split = space.unwrap_or(cut);
                if split == 0 {
                    break;
                }
                push(&rest[..split]);
                rest = rest[split..].strip_prefix(' ').unwrap_or(&rest[split..]);
            }
            push(rest);
        }
        lines.join("\n")
    }
    fn line(&self, indent: usize, style: &str, s: &str) {
        println!("{}", self.formatted(indent, style, s));
    }
    fn heading(&self, s: &str) {
        if self.tty {
            println!();
        }
        self.line(0, BOLD, s);
        if self.tty {
            println!();
        }
    }
    fn field(&self, key: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        if !self.tty {
            self.line(0, "", &format!("{key}: {value}"));
            return;
        }
        if value.contains('\n') || value.width() + 19 > self.width || key.width() > 14 {
            self.line(0, MUTED, key);
            self.line(2, "", value);
        } else {
            println!(
                "  {}  {}",
                self.paint(MUTED, &format!("{:<14}", clean(key))),
                clean(value)
            );
        }
    }
    // Word wrapping consumes the separator. Escape spaces in stacked paths
    // so two distinct directories cannot collapse into one displayed value.
    fn path(&self, label: &str, path: &std::path::Path) {
        let mut value = format!("{path:?}");
        if self.tty && value.width() + 19 > self.width {
            value = value.replace(' ', "\\x20");
        }
        self.field(label, &value);
    }
    fn hint(&self, s: &str) {
        self.line(0, MUTED, s);
    }
    fn badge(&self, state: &str) -> String {
        if self.tty {
            format!("{} {}", state_style(state).0, state.replace('_', " "))
        } else {
            state.into()
        }
    }
    pub fn receipt(&self, s: &str) {
        if self.tty {
            self.line(0, GOOD, &format!("✓ {s}"));
        } else {
            self.line(0, "", s);
        }
    }

    pub fn recovery(&self, v: &Value) {
        for (key, label) in [("failure_class", "Failure class"), ("effects", "Effects")] {
            if let Some(value) = v[key].as_str() {
                self.field(label, value);
            }
        }
        if let Some(generation) = v["failed_generation"].as_i64() {
            if let Some(rev) = v["inspected_revision"].as_str() {
                self.field("Inspected revision", rev);
                self.field("Failed generation", &generation.to_string());
                self.field("Operator decision", text(&v["resolution"]));
                return;
            }
            self.heading("Latest recorded recovery link");
            if let Some(source) = v["replaces"].as_str() {
                self.field("Replaces", source);
            } else if let Some(replacement) = v["replacement"].as_str() {
                self.field("Replacement", replacement);
            }
            self.field("Failed generation", &generation.to_string());
            if let Some(record) = v["resolution"].as_str() {
                self.field("Accepted for this link", record);
            } else {
                self.hint("No acceptance recorded for this link");
            }
        }
    }

    pub fn cycle(&self, v: &Value) {
        if let Some(items) = v.get("reports").or_else(|| v.get("series")) {
            if rows(items).is_empty() {
                self.hint("No entries.");
            }
            for item in rows(items) {
                self.cycle(item);
            }
            return;
        }
        let sequence = v["sequence"].as_i64();
        let historical = sequence.is_some();
        if let Some(seq) = sequence {
            self.heading(&format!(
                "Report {seq} · {} · {} UTC (Unix)",
                text(&v["kind"]),
                v["at"]
            ));
            self.hint(&format!(
                "Stored snapshot. Before acting, check noxlet cycle show {}.",
                text(&v["id"])
            ));
        }
        self.heading(&format!(
            "{} · {} · {}",
            text(&v["id"]),
            v["state"].as_str().unwrap_or("accepted"),
            text(&v["thread"])
        ));
        if let Some(title) = v["objective"].as_str() {
            self.field("Objective", title);
        }
        if let Some(workspace) = v["workspace"].as_str() {
            self.path("Workspace", workspace.as_ref());
        }
        if let Some(root) = v["root"].as_str() {
            self.field("First root", root);
        }
        if let Some(root) = v["current_root"].as_str() {
            self.field(
                if historical {
                    "Root at report"
                } else {
                    "Current"
                },
                &format!(
                    "{} · {root} · {}",
                    v["ordinal"],
                    who(text(&v["coordinator"]))
                ),
            );
            self.field(
                "Launches",
                &format!(
                    "{} charged · {} acknowledged · {} reserved · {} remaining",
                    v["charged"], v["acknowledged"], v["reserved"], v["remaining"]
                ),
            );
        }
        self.field(
            "Grant",
            &format!(
                "{} launches · expires at {} (Unix UTC)",
                v["max_runs"], v["expires_at"]
            ),
        );
        for (key, label) in [
            ("reason", "Hold"),
            ("summary", "Latest outcome"),
            ("next", "Disposition"),
        ] {
            if let Some(s) = v[key].as_str() {
                self.field(label, s);
            }
        }
        if let Some(ms) = v["worker_ms"].as_i64() {
            self.field(
                "Worker time",
                &format!("{ms} ms · {} measured", v["measured"]),
            );
        }
        if let Some(t) = v["due"].as_i64() {
            self.field("Earliest next", &format!("{t} (Unix UTC)"));
        }
        if let Some(t) = v["next_report_at"].as_i64() {
            self.field("Next report", &format!("{t} (Unix UTC)"));
        }
        if v["report_overdue"] == true {
            self.hint(if historical {
                "Report was overdue."
            } else {
                "Report overdue; catch-up requires supervision."
            });
        }
        if v["draining"] == true {
            self.hint(if historical {
                "Final report was waiting for admitted work or reconciliation."
            } else {
                "Waiting for admitted work or reconciliation before the final report."
            });
        }
        for item in rows(&v["cycles"]) {
            self.line(
                2,
                "",
                &format!(
                    "{} · {} · {} · {}",
                    item["ordinal"],
                    text(&item["root"]),
                    text(&item["state"]),
                    text(&item["title"])
                ),
            );
        }
        for j in rows(&v["unsettled"]) {
            let mut label = format!("{} · {}", text(&j["job"]), text(&j["state"]));
            if historical {
                match j["generation"].as_u64() {
                    Some(0) => label.push_str(" · unclaimed"),
                    Some(n) => label.push_str(&format!(" · generation {n}")),
                    None => label.push_str(" · generation unknown"),
                }
            }
            self.line(2, "", &label);
            if let Some(manager) = j["manager"].as_str() {
                if historical {
                    self.line(4, "", &format!("Recovery belonged to {manager}."));
                } else if v["state"] == "recovering" {
                    self.hint(&format!(
                        "Recovery belongs to {manager}; keep the supervisor running."
                    ));
                }
            }
            if let Some(class) = j["failure_class"].as_str() {
                self.line(
                    4,
                    "",
                    &format!(
                        "{class} · {} · effects: {}",
                        text(&j["error"]),
                        text(&j["effects"])
                    ),
                );
            }
        }
        if v["operator_required"] == true {
            self.hint(if historical {
                "Operator attention was required."
            } else {
                "Operator attention required. Inspect affected work before retrying."
            });
        }
        for d in rows(&v["pending_decisions"]) {
            if historical {
                self.hint(&format!("Pending decision: {}", text(d)));
            } else {
                self.hint(&format!("Inspect: noxlet decision show {}", text(d)));
            }
        }
        for item in rows(&v["resolved"]) {
            if let Some(rev) = item["inspected_revision"].as_str() {
                self.line(
                    2,
                    "",
                    &format!(
                        "{} #{} inspected at {rev} · {}",
                        text(&item["task"]),
                        item["generation"],
                        text(&item["record"])
                    ),
                );
                continue;
            }
            self.line(
                2,
                "",
                &format!(
                    "{} #{} replaced by {} · {}",
                    text(&item["task"]),
                    item["generation"],
                    text(&item["replacement"]),
                    text(&item["record"])
                ),
            );
        }
    }
    pub fn initialized(&self, project: &Project) {
        self.receipt(&format!("Project ready · {}", project.root.display()));
        if self.verbose {
            self.field("Project ID", &project.id);
        }
        self.hint("Run noxlet team to inspect the team, then noxlet doctor to check setup.");
    }

    pub fn doctor(&self, v: &Value) {
        let check = |ok: bool, label: &str| {
            let mark = match (ok, self.tty) {
                (true, true) => "✓",
                (false, true) => "✗",
                (true, false) => "OK",
                (false, false) => "Missing",
            };
            self.line(0, if ok { GOOD } else { WARN }, &format!("{mark}  {label}"));
        };
        self.heading(text(&v["project"]));
        check(
            true,
            &format!(
                "Project configuration · {} member{}",
                v["members"],
                if v["members"] == 1 { "" } else { "s" }
            ),
        );
        let mut missing = false;
        for (adapter, path) in v["adapters"].as_object().unwrap() {
            missing |= path.is_null();
            let name = if adapter == "opencode" {
                "OpenCode"
            } else {
                "Claude Code"
            };
            check(
                !path.is_null(),
                &format!(
                    "{name} · {}",
                    path.as_str().unwrap_or("check installation and PATH")
                ),
            );
        }
        let models = people(&v["missing_models"]);
        if models.is_empty() {
            check(true, "Models configured");
        } else {
            check(false, &format!("Model for {models}"));
        }
        if let Some(model) = v["user_model"].as_str() {
            self.field("User default", model);
            if v["user_connection"] == true {
                self.hint("Using the selected OpenCode connection in an isolated worker home.");
            }
        }
        let tools = people(&v["requested_by"]);
        let denied = !tools.is_empty() && v["project_tools"] != true;
        check(v["trusted"] == true, "Project trust");
        if !tools.is_empty() {
            check(!denied, &format!("Project tools for {tools}"));
        }
        let interactive = crate::onboarding::terminal(false);
        self.heading("Next steps");
        if missing {
            self.hint("Install the missing adapter on PATH, then run noxlet doctor.");
        }
        if !models.is_empty() {
            self.hint(if interactive {
                "Choose an OpenCode model: noxlet setup"
            } else {
                "Choose an OpenCode model: noxlet setup --model provider/model"
            });
        }
        let explicit = env::var_os("NOXLET_TRUSTED_PROJECT").is_some();
        if v["trusted"] != true {
            self.hint(if explicit {
                "Check or unset NOXLET_TRUSTED_PROJECT: it does not match this project."
            } else if denied && env::var("NOXLET_PROFILE").as_deref()==Ok("trusted") {
                "NOXLET_PROFILE=trusted enables project tools once you trust this project. Review access before running noxlet trust."
            } else if interactive {
                "Review permissions at noxlet start or save trust with noxlet trust."
            } else {
                "Without a terminal, review the project and grant execution with noxlet trust."
            });
        }
        if denied && v["trusted"] == true {
            self.hint(if env::var("NOXLET_PROFILE").as_deref()==Ok("no-tools") {
                "NOXLET_PROFILE=no-tools overrides saved tool access. Unset NOXLET_PROFILE to use the project's grant, then run noxlet doctor."
            } else if explicit {
                "NOXLET_TRUSTED_PROJECT overrides saved trust. Unset it to use saved permissions, or set NOXLET_PROFILE=trusted for this launch if project access is intended."
            } else {
                "To allow requested file and command access: noxlet trust --project-tools"
            });
        } else if !missing && models.is_empty() && v["trusted"] == true {
            self.hint("Run noxlet start to process queued work.");
        }
        self.heading("Provider login · only if required");
        self.hint("Worker authentication is not verified offline.");
        if v["adapters"].get("opencode").is_some() {
            self.hint("In a terminal: noxlet setup --login PROVIDER");
            if self.verbose {
                self.field("Worker home", text(&v["worker_home"]));
            }
        }
    }

    // Measure plain cells before applying ANSI. If a column would obscure a
    // model ID or result, show complete labeled fields instead of clipping it.
    fn table<const N: usize>(&self, headers: [&str; N], data: Vec<[String; N]>) {
        if data.is_empty() {
            return;
        }
        let mut widths = headers.map(UnicodeWidthStr::width);
        for row in &data {
            for (width, cell) in widths.iter_mut().zip(row) {
                *width = (*width).max(cell.width());
            }
        }
        let total = widths.iter().sum::<usize>() + 2 * (N - 1);
        let stacked = self.tty && total + 2 > self.width;
        let indent = if self.tty { "  " } else { "" };
        if !stacked {
            let mut line = String::new();
            for (i, h) in headers.iter().enumerate() {
                line.push_str(h);
                if i + 1 < N {
                    line.push_str(&" ".repeat(widths[i] + 2 - h.width()));
                }
            }
            println!("{indent}{}", self.paint(MUTED, &line));
            if self.tty {
                println!("{indent}{}", self.paint(MUTED, &"─".repeat(total)));
            }
        }
        for (index, row) in data.iter().enumerate() {
            if stacked && index > 0 {
                println!();
            }
            let mut line = String::new();
            for (i, cell) in row.iter().enumerate() {
                let style = match headers[i] {
                    "Member" | "ID" | "Author" => ACCENT,
                    "Status" => {
                        state_style(cell.split_once(' ').map_or(cell.as_str(), |(_, s)| s)).1
                    }
                    "Adapter" | "Effort" | "Source" => MUTED,
                    _ => "",
                };
                if stacked {
                    if i == 0 {
                        self.line(0, ACCENT, cell);
                    } else if cell != "—" {
                        if headers[i] == "Model"
                            || headers[i] == "Title"
                            || headers[i] == "Assignment"
                        {
                            self.line(2, style, cell);
                        } else {
                            self.line(2, style, &format!("{}  {cell}", headers[i]));
                        }
                    }
                } else {
                    line.push_str(&self.paint(style, &clean(cell)));
                    if i + 1 < N {
                        line.push_str(&" ".repeat(widths[i] + 2 - cell.width()));
                    }
                }
            }
            if !stacked {
                println!("{indent}{line}");
            }
        }
    }

    pub fn team(&self, project: &Project, config: &Value, effective: bool) {
        let members = config["team"].as_object().unwrap();
        let default = project.team.default_recipient();
        self.heading(&format!(
            "Team · {} member{}",
            members.len(),
            if members.len() == 1 { "" } else { "s" }
        ));
        let mut ordered = members.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|(id, _)| Some(id.as_str()) != default);
        let data = ordered
            .iter()
            .map(|(id, r)| {
                [
                    who(id),
                    r["model"].as_str().unwrap_or("unresolved").into(),
                    text(&r["adapter"]).into(),
                    text(&r["effort"]).into(),
                ]
            })
            .collect();
        self.table(["Member", "Model", "Adapter", "Effort"], data);
        if self.tty && !members.is_empty() {
            println!();
        }
        if let Some(id) = default {
            if self.tty {
                self.field("Default", &who(id));
            } else {
                println!("Default recipient: {id}");
            }
        } else if members.is_empty() {
            self.hint("No members. Define a team in noxlet.yaml or .noxlet/team/.");
        } else {
            self.hint(
                "No default recipient. Use --to <MEMBER> or set default_member in noxlet.yaml.",
            );
        }
        if effective || self.verbose {
            let limits = &config["limits"];
            self.field(
                "Limits",
                &format!(
                    "{} workers · {} runs per task · depth {}",
                    limits["concurrency"],
                    limits["max_runs_per_task"],
                    limits["max_delegation_depth"]
                ),
            );
            self.field("Concurrency", text(&config["origins"]["concurrency"]));
            for (_, member) in ordered {
                self.member(member, true);
            }
        }
    }

    pub fn member(&self, m: &Value, full: bool) {
        self.heading(&who(text(&m["id"])));
        if let Some(desc) = m["description"].as_str() {
            self.line(0, "", desc);
        }
        self.heading("Execution");
        for (key, label) in [
            ("adapter", "Adapter"),
            ("model", "Model"),
            ("effort", "Effort"),
            ("session", "Session"),
            ("tools", "Tools"),
        ] {
            let fallback = if key == "model" {
                "unresolved"
            } else {
                "default"
            };
            self.field(label, m[key].as_str().unwrap_or(fallback));
        }
        if let Some(p) = m["profile"].as_str() {
            self.field("Profile", p);
        }
        self.field("Timeout", &format!("{} s", m["timeout_seconds"]));
        self.heading("Collaboration");
        if m["permissions"]["inspect_project"] == true {
            self.field("Inspection", "project-wide");
        }
        if let Some(contract) = m["recovery"].as_str() {
            self.field("Recovery contract", contract);
        }
        for (key, label) in [
            ("delegate", "Delegate"),
            ("recover", "Recover"),
            ("communicate", "Communicate"),
        ] {
            let names = people(&m["permissions"][key]);
            self.field(label, if names.is_empty() { "none" } else { &names });
        }
        if let Some(skills) = m["skills"].as_object().filter(|s| !s.is_empty()) {
            self.heading("Skills");
            for (name, skill) in skills {
                if full {
                    self.field(name, text(&skill["source"]));
                } else {
                    self.line(2, "", name);
                }
            }
        }
        if self.tty {
            println!();
        }
        self.field("Source", text(&m["source"]));
        if full {
            self.heading("Setting origins");
            for (k, v) in m["origins"].as_object().unwrap() {
                self.field(k, text(v));
            }
            self.heading("Instructions");
            self.line(0, "", text(&m["instructions"]));
        } else {
            self.hint("Use --verbose for instructions and setting origins.");
        }
    }

    pub fn preferences(&self, v: &Value) {
        self.heading("Saved preferences");
        self.field("Default model", v["model"].as_str().unwrap_or("not set"));
        self.field(
            "Workers",
            &v["workers"]
                .as_u64()
                .map_or_else(|| "not set".into(), |n| n.to_string()),
        );
        for (name, row) in v["members"].as_object().unwrap() {
            self.field(&who(name), text(&row["model"]));
        }
        self.hint("Applied at startup. See noxlet team for effective settings.");
    }

    pub fn queued(&self, t: &Task, stopped: bool) {
        let member = who(&t.assignment.name);
        if t.state == "queued" {
            self.receipt(&format!("Queued {} → {member}", t.id));
        } else {
            self.line(
                0,
                WARN,
                &format!("{}  {} → {member}", self.badge(&t.state), t.id),
            );
        }
        self.line(2, "", &t.title);
        if let Some(w) = &t.assignment.workspace {
            self.path("Workspace", &w.path);
        }
        if self.verbose {
            self.field("Discussion", &t.thread);
        }
        if !t.blocked_by.is_empty() {
            self.field("Blocked by", &t.blocked_by.join(", "));
        }
        if t.state == "waiting" {
            self.hint("Review the request with noxlet decision.");
        } else if stopped {
            self.hint("Supervisor is stopped. Run noxlet start to begin.");
        }
    }

    pub fn tasks(&self, tasks: &[Task]) {
        if tasks.is_empty() {
            self.hint("No tasks. Try noxlet task \"Your assignment\".");
            return;
        }
        self.heading(&format!("Tasks · {}", tasks.len()));
        let mut children: HashMap<Option<&str>, Vec<&Task>> = HashMap::new();
        for task in tasks {
            children
                .entry(task.parent.as_deref())
                .or_default()
                .push(task);
        }
        let mut data = Vec::new();
        let mut stack = vec![(None::<&Task>, String::new())];
        while let Some((parent, prefix)) = stack.pop() {
            if let Some(t) = parent {
                let mut title = t.title.clone();
                if let (Some(replacement), Some(record)) = (&t.replacement, &t.resolution) {
                    title = format!("resolved by {replacement} ({record}) · {title}");
                } else if let Some(record) = &t.resolution {
                    title = format!("inspected ({record}) · {title}");
                }
                if !t.blocked_by.is_empty() {
                    title += &format!("  (blocked by {})", t.blocked_by.join(", "));
                }
                if self.verbose {
                    title += &format!("  · {} · generation {}", t.thread, t.generation);
                }
                data.push([
                    format!("{prefix}{}", t.id),
                    self.badge(&t.state),
                    who(&t.assignment.name),
                    title,
                ]);
            }
            let id = parent.map(|t| t.id.as_str());
            if let Some(group) = children.get(&id) {
                for (i, t) in group.iter().enumerate().rev() {
                    let branch = match parent {
                        None => String::new(),
                        Some(p) if !self.tty => format!("{} > ", p.id),
                        Some(_) => {
                            let base = prefix.replace("├─ ", "│  ").replace("└─ ", "   ");
                            format!(
                                "{base}{}",
                                if i + 1 == group.len() {
                                    "└─ "
                                } else {
                                    "├─ "
                                }
                            )
                        }
                    };
                    stack.push((Some(*t), branch));
                }
            }
        }
        self.table(["ID", "Status", "Member", "Title"], data);
    }

    pub fn task(
        &self,
        t: &Task,
        prerequisites: &[String],
        all: &[Task],
        records: &[Value],
        pending: &[Value],
    ) {
        self.heading(&format!("{} · {}", t.id, t.title));
        if let Some(body) = &t.body {
            self.field("Brief", body);
        }
        self.line(0, state_style(&t.state).1, &self.badge(&t.state));
        self.field("Assigned to", &who(&t.assignment.name));
        if let Some(w) = &t.assignment.workspace {
            self.path("Workspace", &w.path);
        }
        self.field("Discussion", &t.thread);
        self.field("Attempts", &t.generation.to_string());
        if let Some(id) = &t.parent {
            self.field("Parent", id);
        }
        if !prerequisites.is_empty() {
            self.field("Prerequisites", &prerequisites.join(", "));
        }
        if !t.blocked_by.is_empty() {
            self.field("Blocked by", &t.blocked_by.join(", "));
        }
        if let Some(minutes) = t.every_minutes {
            self.field("Repeat", &format!("every {minutes} minutes"));
        }
        if self.verbose {
            self.field("Generation", &t.generation.to_string());
            self.field("Adapter", &t.assignment.agent.adapter);
            if let Some(model) = &t.assignment.agent.model {
                self.field("Pinned model", model);
            }
            self.field(
                "Pinned timeout cap",
                &format!("{} s", t.assignment.agent.timeout()),
            );
            self.field("Instructions", &t.assignment.agent.instructions);
        }
        if let Some(detail) = &t.evidence {
            self.heading("Result");
            self.line(0, "", detail);
        }
        if let Some(reason) = &t.error {
            self.line(0, BAD, reason);
        }
        let children = all
            .iter()
            .filter(|c| c.parent.as_ref() == Some(&t.id))
            .map(|c| {
                [
                    c.id.clone(),
                    self.badge(&c.state),
                    who(&c.assignment.name),
                    c.title.clone(),
                ]
            })
            .collect::<Vec<_>>();
        if !children.is_empty() {
            self.heading("Subtasks");
            self.table(["ID", "Status", "Member", "Title"], children);
        }
        if !records.is_empty() {
            self.records(records, false);
        }
        for d in pending.iter().filter(|d| d["task_id"] == t.id) {
            let mut question = d.clone();
            question["assignee"] = serde_json::json!(t.member);
            self.question(&question, false);
        }
    }

    pub fn message(&self, v: &Value) {
        let recipients = people(&v["recipients"]);
        let action = if recipients.is_empty() {
            "Posted".into()
        } else if v["kind"] == "question" {
            format!("Asked {recipients}")
        } else {
            format!("Sent to {recipients}")
        };
        self.receipt(&format!(
            "{action} · {} · {}",
            text(&v["thread"]),
            text(&v["id"])
        ));
        if !recipients.is_empty() {
            self.field(
                "Budget",
                v["series"].as_str().unwrap_or("Independent request"),
            );
        }
    }

    pub fn answer(&self, v: &Value, in_chat: bool) {
        if let Some(reply) = v.get("reply") {
            self.line(
                0,
                "",
                &format!("@{}: {}", text(&reply["sender"]), text(&reply["text"])),
            );
            if !in_chat {
                let context = match v["task_id"].as_str() {
                    Some(task) => format!("--task {task}"),
                    None => format!("--thread {}", text(&v["thread"])),
                };
                self.hint(&format!(
                    "Continue: noxlet ask {context} --to {} \"...\"",
                    text(&reply["sender"])
                ));
            }
            return;
        }
        let state = text(&v["state"]);
        match (state, text(&v["supervisor"])) {
            ("waiting", _) => self.line(0, WARN, "Input needed. Run noxlet decision."),
            ("queued", "stopped") => {
                self.line(0, WARN, "Supervisor is stopped. Your question is queued.");
                self.field("Start", "noxlet start");
            }
            ("queued", _) if v["blocked"] == true => {
                self.line(0, WARN, "Provider limit reached. Run noxlet status.")
            }
            ("queued", "paused") => self.line(0, WARN, "Supervisor is paused. Run noxlet resume."),
            ("queued", "stopping") => self.line(
                0,
                WARN,
                "Supervisor is stopping. Run noxlet start after it stops.",
            ),
            _ => self.field("Delivery", state),
        }
        self.field(
            "Conversation",
            &format!("noxlet thread show {}", text(&v["thread"])),
        );
        self.field("Wait for reply", &format!("noxlet wait {}", text(&v["id"])));
    }

    pub fn chat(&self, project: &Project, member: &str) -> Result<(), Error> {
        use crate::conversation;
        use std::io::Write;
        project.team.step(member)?;
        let to = [member.to_owned()];
        let mut thread = None;
        let stdin = io::stdin();
        if stdin.is_terminal() {
            self.hint(&format!("Chat with @{member} · /exit to finish"));
        }
        loop {
            if stdin.is_terminal() {
                print!("You: ");
                io::stdout().flush()?;
            }
            let mut line = String::new();
            if stdin.read_line(&mut line)? == 0 || line.trim() == "/exit" {
                break;
            }
            if line.trim().is_empty() {
                continue;
            }
            if thread.is_none() {
                let created =
                    conversation::new_thread(project, &format!("Chat with @{member}"), &to)?;
                thread = Some(text(&created["id"]).to_owned());
                self.hint(&format!(
                    "History: noxlet thread show {}",
                    text(&created["id"])
                ));
            }
            let sent = conversation::send(
                project,
                thread.as_deref(),
                None,
                &to,
                line.trim(),
                true,
                None,
            )?;
            let result = conversation::wait(project, text(&sent["id"]), false)?;
            self.answer(&result, true);
            if result["reply"].is_null() {
                break;
            }
        }
        Ok(())
    }

    pub fn thread(&self, v: &Value) {
        if let Some(list) = v["threads"].as_array() {
            if list.is_empty() {
                self.hint("No threads.");
                return;
            }
            self.heading(&format!("Threads · {}", list.len()));
            self.table(
                ["ID", "Messages", "Discussion"],
                list.iter()
                    .map(|r| {
                        [
                            text(&r["id"]).into(),
                            r["messages"].to_string(),
                            text(&r["title"]).into(),
                        ]
                    })
                    .collect(),
            );
        } else if let Some(enabled) = v["subscribed"].as_bool() {
            self.receipt(&format!(
                "{} {} · {}",
                if enabled {
                    "Subscribed"
                } else {
                    "Unsubscribed"
                },
                who(text(&v["member"])),
                text(&v["thread"])
            ));
        } else if v["messages"].is_null() {
            self.receipt(&format!("{} · {}", text(&v["id"]), text(&v["title"])));
        } else {
            let (id, title) = (text(&v["id"]), text(&v["title"]));
            if self.tty {
                self.heading(&format!("{title} · {id}"));
            } else {
                self.line(0, "", &format!("{id} · {title}"));
            }
            if self.verbose {
                for p in rows(&v["participants"]) {
                    self.field(
                        if p["subscribed"] == true {
                            "Subscribed"
                        } else {
                            "Participant"
                        },
                        &who(text(&p["member"])),
                    );
                }
            }
            let mut targets: HashMap<&str, Vec<String>> = HashMap::new();
            for d in rows(&v["deliveries"]) {
                let name = text(&d["member"]);
                targets
                    .entry(text(&d["message"]))
                    .or_default()
                    .push(if self.tty { who(name) } else { name.into() });
            }
            for m in rows(&v["messages"]) {
                let id = text(&m["id"]);
                let sender = text(&m["sender"]);
                let reply = m["reply_to"]
                    .as_str()
                    .map_or_else(String::new, |parent| format!(" [reply to {parent}]"));
                let task = m["task_scope"]
                    .as_str()
                    .map_or_else(String::new, |id| format!(" [task {id}]"));
                let addressed = targets.get(id).map_or_else(String::new, |names| {
                    format!(
                        " {} {}",
                        if self.tty { "→" } else { "->" },
                        names.join(", ")
                    )
                });
                if self.tty {
                    self.line(
                        0,
                        ACCENT,
                        &format!("{}{addressed} · {id}{reply}{task}", who(sender)),
                    );
                    self.line(0, "", text(&m["text"]));
                    println!();
                } else {
                    self.line(
                        0,
                        "",
                        &format!(
                            "{id} {sender}{reply}{task}{addressed}: {}",
                            text(&m["text"])
                        ),
                    );
                }
            }
            for d in rows(&v["deliveries"])
                .iter()
                .filter(|d| self.verbose || d["state"] != "done")
            {
                let state = text(&d["state"]);
                let name = text(&d["member"]);
                let mut line = format!(
                    "{} {}: {} {}",
                    text(&d["id"]),
                    if self.tty { who(name) } else { name.into() },
                    self.badge(state),
                    d["error"].as_str().unwrap_or("")
                );
                if self.verbose {
                    line += &format!(
                        " · {} · generation {}",
                        text(&d["message"]),
                        d["generation"]
                    );
                }
                self.line(0, state_style(state).1, &line);
            }
        }
    }

    pub fn records(&self, records: &[Value], inventory: bool) {
        if records.is_empty() {
            self.hint("No records.");
            return;
        }
        self.heading(&format!("Decisions · {}", records.len()));
        let rows = records.iter().map(|r| {
            let mut title = text(&r["title"]).to_owned();
            if let Some(id) = r["superseded_by"].as_str() {
                title += &format!("  (superseded by {id})");
            }
            if self.verbose {
                title += &format!(" · {}", text(&r["reason"]));
            }
            (
                text(&r["id"]),
                who(text(&r["author"])),
                text(&r["task"]),
                title,
            )
        });
        if inventory && self.verbose {
            self.table(
                ["ID", "Author", "Task", "Choice"],
                rows.map(|(id, author, task, title)| [id.into(), author, task.into(), title])
                    .collect(),
            );
        } else {
            self.table(
                ["ID", "Author", "Choice"],
                rows.map(|(id, author, _, title)| [id.into(), author, title])
                    .collect(),
            );
        }
    }
    pub fn record(&self, r: &Value) {
        self.heading(&format!("{} · {}", text(&r["id"]), text(&r["title"])));
        self.field("Author", &who(text(&r["author"])));
        self.field("Reason", text(&r["reason"]));
        for a in rows(&r["alternatives"]) {
            self.field("Alternative", text(a));
        }
        for (k, label) in [
            ("task", "Task"),
            ("thread", "Discussion"),
            ("delivery", "Delivery"),
            ("supersedes", "Supersedes"),
            ("superseded_by", "Superseded by"),
        ] {
            if let Some(v) = r[k].as_str() {
                self.field(label, v);
            }
        }
    }
    pub fn decision_path(&self, d: &Value) {
        self.hint(&format!("Task: noxlet task show {}", text(&d["task_id"])));
        if let Some(parent) = d["parent"].as_str() {
            self.hint(&format!("Parent: noxlet task show {parent}"));
        }
    }
    fn approval_scope(&self, d: &Value) {
        if let Some(w) = d["workspace"].as_str() {
            self.path("Workspace", w.as_ref());
        } else {
            self.field(
                "Workspace",
                if d["tools"] == "project" {
                    "Company root"
                } else {
                    "Restricted"
                },
            );
        }
        self.field(
            "Assignment cap",
            &format!("{} s · tools: {}", d["timeout_seconds"], text(&d["tools"])),
        );
    }
    pub fn question(&self, d: &Value, detail: bool) {
        let id = text(&d["id"]);
        let task = text(&d["task_id"]);
        let requester = if d["approval"] == true {
            format!("Approval · {}", who(text(&d["assignee"])))
        } else {
            who(text(&d["requester"]))
        };
        self.heading(&format!("{id} · {requester} · {task}"));
        if d["approval"] == true {
            self.approval_scope(d);
        }
        if detail || self.verbose || d["approval"] == true {
            self.field("Assignment", text(&d["instruction"]));
        }
        self.line(0, WARN, text(&d["question"]));
        for (i, opt) in rows(&d["options"]).iter().enumerate() {
            self.line(2, "", &format!("{}. {}", i + 1, text(opt)));
        }
        if let Some(r) = d["recommendation"].as_str() {
            self.field("Recommendation", r);
        }
        if detail || self.verbose {
            for entry in rows(&d["discussion"]) {
                self.field("Comment", text(entry));
            }
        }
        if self.verbose {
            self.field("Generation", &d["generation"].to_string());
            self.field("Revision", text(&d["revision"]));
        }
        if d["state"] == "pending" {
            if d["approval"] == true {
                self.hint(&format!("noxlet decision answer {id} approve"));
                self.hint(&format!("noxlet decision answer {id} reject"));
            } else {
                self.hint(&format!(
                    "Answer with noxlet decision answer {id} \"your answer\""
                ));
            }
        } else {
            self.field("State", text(&d["state"]));
            if let Some(a) = d["answer"].as_str() {
                self.field("Answer", a);
            }
            self.decision_path(d);
        }
    }

    pub fn questions(&self, list: &[Value]) {
        if list.is_empty() {
            self.hint("No pending decisions.");
            return;
        }
        self.line(
            0,
            BOLD,
            &format!(
                "{} pending question{}",
                list.len(),
                if list.len() == 1 { "" } else { "s" }
            ),
        );
        for d in list {
            self.question(d, false);
        }
    }

    pub fn workers(&self, list: &[Value]) {
        if list.is_empty() {
            self.hint("No active workers.");
            return;
        }
        self.heading("Working");
        self.table(
            ["Member", "ID", "Assignment"],
            list.iter()
                .map(|w| {
                    let mut title = text(&w["title"]).to_owned();
                    title += &format!(
                        " · {} · {} s limit",
                        w["series"].as_str().unwrap_or("independent"),
                        w["timeout_seconds"]
                    );
                    if self.verbose {
                        title += &format!(
                            " · {} · {} · PID {} · generation {}",
                            text(&w["adapter"]),
                            text(&w["model"]),
                            w["pid"],
                            w["generation"]
                        );
                    }
                    [who(text(&w["member"])), text(&w["task_id"]).into(), title]
                })
                .collect(),
        );
        for w in list {
            if let Some(path) = w["workspace"].as_str() {
                self.path(&format!("Workspace {}", text(&w["task_id"])), path.as_ref());
            }
        }
    }

    pub fn refresh(&self) {
        if self.tty {
            print!("\x1b[2J\x1b[H");
        } else {
            println!();
        }
    }

    pub fn status(&self, project: &Project, s: &Value, config: Option<&Value>) {
        let state = text(&s["supervisor"]);
        if self.tty {
            let name = format!("{:?}", project.root.file_name().unwrap_or_default());
            let badge = self.badge(state);
            let gap = self
                .width
                .min(92)
                .saturating_sub(name.width() + badge.width() + 2);
            println!();
            if gap >= 2 {
                println!(
                    "  {}{:gap$}{}",
                    self.paint(BOLD, &name),
                    "",
                    self.paint(state_style(state).1, &badge)
                );
            } else {
                self.line(0, BOLD, &name);
                self.line(0, state_style(state).1, &badge);
            }
        }
        // Debug paths escape controls and literal backslashes without lossy conversion.
        self.path("Project", &project.root);
        self.path("Noxlet home", &project.home);
        if self.tty {
            println!();
        } else {
            self.field("Supervisor", state);
        }
        for (key, label) in [("tasks", "Tasks"), ("deliveries", "Deliveries")] {
            let counts = s[key]
                .as_object()
                .unwrap()
                .iter()
                .filter(|(_, count)| **count != 0)
                .map(|(k, n)| {
                    let mut count = if self.tty {
                        format!("{} {n} {}", state_style(k).0, k.replace('_', " "))
                    } else {
                        format!("{n} {k}")
                    };
                    if key == "tasks"
                        && k == "failed"
                        && s["resolved_failures"].as_i64().unwrap_or(0) > 0
                    {
                        count.push_str(&format!(" ({} resolved)", s["resolved_failures"]));
                    }
                    count
                })
                .collect::<Vec<_>>();
            if self.tty && key == "deliveries" && counts.is_empty() {
                continue;
            }
            self.field(
                label,
                &if counts.is_empty() {
                    "none".into()
                } else {
                    counts.join(", ")
                },
            );
        }
        if s["frozen"] != 0 {
            self.field("Frozen", &format!("{} in closed series", s["frozen"]));
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        let until = |at: i64| {
            let seconds = (at - now).max(0);
            format!("{}m {:02}s", seconds / 60, seconds % 60)
        };
        for item in rows(&s["cycles"]) {
            self.line(
                0,
                ACCENT,
                &format!(
                    "{} · {} · {} · noxlet cycle show {}",
                    text(&item["id"]),
                    text(&item["state"]),
                    text(&item["root"]),
                    text(&item["id"])
                ),
            );
            self.field("Objective", text(&item["objective"]));
            if item["current"] != item["objective"] {
                self.field("Current", text(&item["current"]));
            }
            self.field(
                "Launches",
                &format!(
                    "{} / {} charged · {} reserved · {} remaining",
                    item["charged"], item["max_runs"], item["reserved"], item["remaining"]
                ),
            );
            if let Some(at) = item["next_report_at"].as_i64() {
                self.field("Time left", &until(item["expires_at"].as_i64().unwrap()));
                self.field(
                    "Next report",
                    if item["report_overdue"] == true {
                        "Overdue".into()
                    } else {
                        until(at)
                    }
                    .as_str(),
                );
            }
            if let Some(path) = item["workspace"].as_str() {
                self.path("Workspace", path.as_ref());
            }
            if let Some(reason) = item["reason"].as_str() {
                self.field("Hold", reason);
            }
            if item["operator_required"] == true {
                self.hint("Operator attention required.");
            }
        }
        if s["outside_series"] != 0 {
            self.field(
                "Outside series",
                &format!("{} charged attempts", s["outside_series"]),
            );
        }
        for w in rows(&s["waiting"]) {
            let after = rows(&w["after"])
                .iter()
                .map(text)
                .collect::<Vec<_>>()
                .join(", ");
            self.field(
                "Waiting",
                &format!(
                    "{} · {} · {}",
                    who(text(&w["member"])),
                    text(&w["id"]),
                    if after.is_empty() { "operator" } else { &after }
                ),
            );
        }
        let latest = &s["latest_decision"];
        if !latest.is_null() {
            self.field(
                "Latest decision",
                &format!(
                    "{} · {} · {}",
                    text(&latest["id"]),
                    who(text(&latest["author"])),
                    text(&latest["title"])
                ),
            );
        }
        let queued = rows(&s["queued_deliveries"]);
        if self.verbose && !queued.is_empty() {
            self.heading("Queued deliveries");
            for delivery in queued {
                self.line(
                    2,
                    "",
                    &format!(
                        "{} · {} · {} · @{}",
                        text(&delivery["id"]),
                        text(&delivery["thread"]),
                        text(&delivery["message"]),
                        text(&delivery["member"]),
                    ),
                );
            }
        }
        let workers = rows(&s["workers"]);
        if let Some(c) = config {
            let count = c["team"].as_object().unwrap().len();
            let slots = if state == "stopped" {
                format!("0/{} workers", c["limits"]["concurrency"])
            } else {
                format!("{} active", workers.len())
            };
            self.field(
                "Team",
                &format!(
                    "{count} member{} · {slots}",
                    if count == 1 { "" } else { "s" }
                ),
            );
        } else {
            self.field("Workers", &workers.len().to_string());
            self.line(
                0,
                WARN,
                "Team settings unavailable. Run noxlet config validate.",
            );
        }
        if self.verbose {
            self.field("Project ID", text(&s["project_id"]));
            self.field("Profile", text(&s["profile"]));
            if let Some(pid) = s["owner"].as_i64() {
                self.field("Owner PID", &pid.to_string());
            }
            for (id, a) in s["adapters"].as_object().into_iter().flatten() {
                self.field(
                    id,
                    &format!("{} · {}", text(&a["version"]), text(&a["executable"])),
                );
            }
        }
        if !workers.is_empty() {
            self.workers(workers);
        }
        let issues = rows(&s["issues"]);
        for hold in rows(&s["workspace_holds"]) {
            let job = text(&hold["job"]);
            let generation = &hold["generation"];
            self.line(0, WARN, &format!("Workspace held by {job} #{generation}"));
            self.path(
                "Workspace",
                hold["workspace"]
                    .as_str()
                    .map_or(project.root.as_path(), std::path::Path::new),
            );
            self.line(2, WARN, "Stop supervision, verify termination and inspect effects first. Reconcile uncertain ownership separately.");
            if job.starts_with('t') && hold["error"] == "timeout" {
                self.line(2, "", "Only for qualifying timed-out cycle children: check inspected-revision requirements in noxlet guide → Timed-out work.");
            }
            self.line(
                2,
                "",
                "Inspection releases only this hold and does not settle a cycle failure:",
            );
            self.line(
                2,
                "",
                &format!("noxlet task inspect {job} --generation {generation} --reason ..."),
            );
        }
        let questions = rows(&s["questions"]);
        if !issues.is_empty() || !questions.is_empty() || !s["blocked_route"].is_null() {
            self.heading("Needs your attention");
            if let Some(route) = s["blocked_route"].as_str() {
                self.line(0, WARN, &format!("Exhausted route: {route}"));
                if let Some(at) = s["retry_at"].as_i64() {
                    self.field("Retry at", &format!("{at} (Unix seconds)"));
                }
            }
            for d in questions {
                self.line(
                    0,
                    WARN,
                    &format!(
                        "{} · {} · {}  {}",
                        text(&d["id"]),
                        text(&d["task_id"]),
                        if d["approval"] == true {
                            format!("Approval · {}", who(text(&d["assignee"])))
                        } else {
                            who(text(&d["requester"]))
                        },
                        text(&d["question"])
                    ),
                );
                if d["approval"] == true {
                    self.line(2, "", text(&d["instruction"]));
                    self.approval_scope(d);
                }
            }
            if !questions.is_empty() {
                self.hint("Review options with noxlet decision.");
            }
            for i in issues
                .iter()
                .take(if self.verbose { usize::MAX } else { 5 })
            {
                let mut row = format!(
                    "{} · {} · {}  {}",
                    text(&i["id"]),
                    who(text(&i["member"])),
                    self.badge(text(&i["state"])),
                    i["error"].as_str().unwrap_or_else(|| text(&i["title"]))
                );
                if let (Some(thread), Some(message)) = (i["thread"].as_str(), i["message"].as_str())
                {
                    row.push_str(&format!(" · {thread} · {message}"));
                }
                self.line(0, BAD, &row);
            }
            if issues.len() > 5 && !self.verbose {
                self.hint(&format!(
                    "{} more · noxlet status --verbose",
                    issues.len() - 5
                ));
            }
            if issues.iter().any(|i| i["state"] == "needs_reconciliation") {
                self.hint("Verify stopped attempts before reconciliation. Inspect noxlet report.");
            }
        } else if state == "stopped"
            && let Some(config) = config
        {
            if s["ready"].as_i64().unwrap_or(0) > 0 {
                self.hint("Run noxlet start to begin processing.");
            } else if s["tasks"].as_object().unwrap().values().all(|n| *n == 0) {
                self.hint("No tasks in this project and home. Expected existing work? Compare both paths with trusted launch details before submitting.");
                match config["team"].as_object().unwrap().len() {
                    0=>self.hint("Define a member in noxlet.yaml or .noxlet/team/."),
                    n if n>1 && config["default_member"].is_null()=>self.hint("Choose a recipient with noxlet team, then use noxlet task --to <MEMBER> \"Your assignment\"."),
                    _=>self.hint("Create your first task with noxlet task \"Your assignment\"."),
                }
            }
        } else if state == "paused" {
            self.hint("Run noxlet resume to continue.");
        }
    }

    pub fn report(&self, report: &Value) {
        let attention = rows(&report["attention"]);
        let tasks = rows(&report["tasks"]);
        let requests = rows(&report["requests"]);
        if tasks.is_empty() && attention.is_empty() && requests.is_empty() {
            self.hint("No tasks or worker runs to report.");
            return;
        }
        if rows(&report["attempts"])
            .iter()
            .any(|a| !a["series"].is_null())
        {
            self.field(
                "Outside series",
                &format!("{} charged attempts", report["outside_series"]),
            );
        }
        if !attention.is_empty() && self.tty {
            self.heading("Exceptions and unfinished work");
        }
        for item in attention {
            let generation = item["generation"]
                .as_i64()
                .map_or_else(String::new, |g| format!(" #{g}"));
            let mut reason = item["error"]
                .as_str()
                .map_or_else(String::new, |e| format!(" ({e})"));
            if let Some(record) = item["resolution"].as_str() {
                if let Some(replacement) = item["replacement"].as_str() {
                    reason.push_str(&format!(" · resolved by {replacement} ({record})"));
                } else {
                    reason.push_str(&format!(" · inspected ({record})"));
                }
            }
            self.line(
                0,
                WARN,
                &format!(
                    "Attention {}: {}{generation} {} {}{reason}",
                    text(&item["root"]),
                    text(&item["job"]),
                    text(&item["member"]),
                    text(&item["state"])
                ),
            );
        }
        if !tasks.is_empty() && self.tty {
            self.heading("Results");
        }
        for t in tasks {
            let state = text(&t["state"]);
            self.line(
                0,
                state_style(state).1,
                &format!(
                    "{}  {}  {}",
                    text(&t["id"]),
                    self.badge(state),
                    text(&t["title"])
                ),
            );
            self.line(
                2,
                MUTED,
                &format!("{} · {}", who(text(&t["member"])), text(&t["thread"])),
            );
            for k in ["parent", "result", "error"] {
                if let Some(v) = t[k].as_str() {
                    if k == "result" && !self.verbose && v.len() > 512 {
                        self.hint(&format!("Full result: noxlet task show {}", text(&t["id"])));
                        continue;
                    }
                    self.line(2, "", &format!("{k}: {v}"));
                }
            }
        }
        for (section, items) in [
            ("By request", requests),
            ("By member", rows(&report["usage"])),
        ] {
            if items.is_empty() {
                continue;
            }
            self.heading(section);
            for u in items {
                let number = |key: &str| {
                    if !u[key].is_null() {
                        u[key].to_string()
                    } else if u["known"][key].is_null() {
                        "unknown".to_owned()
                    } else {
                        format!(
                            "{} known ({}/{})",
                            u["known"][key], u["measured_runs"][key], u["runs"]
                        )
                    }
                };
                let label = if let Some(root) = u["root"].as_str() {
                    format!("Request {root}")
                } else {
                    let effort = u["effort"]
                        .as_str()
                        .map_or_else(String::new, |e| format!("#{e}"));
                    format!(
                        "{} · {} · {}{effort}",
                        who(text(&u["member"])),
                        text(&u["adapter"]),
                        text(&u["model"])
                    )
                };
                self.line(0, ACCENT, &label);
                self.line(
                    2,
                    "",
                    &format!(
                        "runs: {} · {} ms · steps: {} · tools: {}",
                        u["runs"],
                        number("elapsed_ms"),
                        number("steps"),
                        number("tool_calls")
                    ),
                );
                self.line(
                    2,
                    MUTED,
                    &format!(
                        "tokens in/out: {}/{} · cache read/write: {}/{} · reported cost: {}",
                        number("input_tokens"),
                        number("output_tokens"),
                        number("cache_read_tokens"),
                        number("cache_write_tokens"),
                        number("cost")
                    ),
                );
            }
        }
        if self.verbose && !rows(&report["attempts"]).is_empty() {
            self.heading("Attempts");
            for a in rows(&report["attempts"]) {
                self.line(
                    0,
                    "",
                    &format!(
                        "{} #{} · {} · {} · {} · {} prompt bytes",
                        text(&a["job"]),
                        a["generation"],
                        who(text(&a["member"])),
                        text(&a["route"]),
                        text(&a["state"]),
                        a["prompt_bytes"]
                            .as_u64()
                            .map_or_else(|| "unknown".into(), |n| n.to_string())
                    ),
                );
            }
        }
    }

    pub fn execution_report(&self, report: &Value) {
        let number = |n: &Value| {
            n.as_u64()
                .map_or_else(|| "unknown".into(), |n| n.to_string())
        };
        if let Some(s) = report.get("efficiency") {
            self.heading("Execution efficiency · known subtotals");
            self.line(
                0,
                "",
                &format!(
                    "{} launches · {} failed · {} retries",
                    s["launches"], s["failed"], s["retries"]
                ),
            );
            if s["retries"] != 0 {
                self.line(
                    0,
                    "",
                    &format!(
                        "Retry work: {} ms ({} measured)",
                        number(&s["retry_ms"]),
                        s["measured_retries"]
                    ),
                );
            }
            self.line(
                0,
                "",
                &format!(
                    "Worker: {} ms ({} measured) · queue: {} ms ({} measured)",
                    number(&s["worker_ms"]),
                    s["measured"],
                    number(&s["queue_ms"]),
                    s["queued"]
                ),
            );
            self.line(
                0,
                "",
                &format!(
                    "{} traced · {} native resumes · {} of {} inline result bytes repeated",
                    s["traced"],
                    number(&s["resumes"]),
                    number(&s["repeated_result_bytes"]),
                    number(&s["inline_result_bytes"])
                ),
            );
            self.line(
                0,
                ACCENT,
                &format!(
                    "Adapter tools · {} steps across {} launches with step detail",
                    number(&s["steps"]),
                    s["step_runs"]
                ),
            );
            for (name, t) in s["tools"].as_object().into_iter().flatten() {
                self.line(2, "", &format!(
                    "{name} · {} events · {} errors ({} known outcomes) · {} ms ({} timed) · {} bytes ({} outputs)",
                    t["calls"], t["errors"], t["outcomes"], number(&t["elapsed_ms"]), t["timed"],
                    number(&t["output_bytes"]), t["outputs"]
                ));
            }
            if s["traced"] == 0 {
                self.hint("No trace. Use start --trace for future launches.");
            } else {
                self.prompt_sizes(&s["prompt"]);
            }
        }
        for a in rows(&report["attempts"]) {
            self.heading(&format!(
                "{} #{} · {} · {}",
                text(&a["job"]),
                a["generation"],
                who(text(&a["member"])),
                text(&a["state"])
            ));
            self.line(
                2,
                "",
                &format!(
                    "Worker: {} ms · queue: {} ms · tokens in/out: {}/{}",
                    number(&a["elapsed_ms"]),
                    number(&a["queue_ms"]),
                    number(&a["input_tokens"]),
                    number(&a["output_tokens"])
                ),
            );
            if a["traced"] != true {
                self.hint("No trace. Use start --trace for future launches.");
                continue;
            }
            if a["prompt"].is_object() {
                self.prompt_sizes(&a["prompt"]);
                self.line(
                    2,
                    MUTED,
                    &format!(
                        "{} references · {} repeated result bytes",
                        a["references"], a["repeated_result_bytes"]
                    ),
                );
            }
            if a.get("steps").is_some_and(Value::is_null) {
                self.hint("Step detail unavailable.");
            }
            for step in rows(&a["steps"]) {
                self.line(
                    2,
                    ACCENT,
                    &format!(
                        "Step {} · {} ms · tokens in/out: {}/{} · cache read/write: {}/{}",
                        step["step"],
                        number(&step["elapsed_ms"]),
                        number(&step["input_tokens"]),
                        number(&step["output_tokens"]),
                        number(&step["cache_read_tokens"]),
                        number(&step["cache_write_tokens"])
                    ),
                );
                for tool in rows(&step["tools"]) {
                    self.line(
                        4,
                        "",
                        &format!(
                            "{} · {} ms · {} output bytes · success: {}",
                            text(&tool["category"]),
                            number(&tool["elapsed_ms"]),
                            number(&tool["output_bytes"]),
                            tool["success"]
                                .as_bool()
                                .map_or_else(|| "unknown".into(), |v| v.to_string())
                        ),
                    );
                }
            }
        }
        if let Some(commands) = report["commands"].as_object() {
            self.heading(&format!(
                "Member commands · {} measured launches",
                report["command_runs"]
            ));
            let mut sorted: Vec<_> = commands.iter().collect();
            sorted.sort_by_key(|(_, c)| std::cmp::Reverse(c["response_bytes"].as_u64()));
            for (name, c) in sorted {
                self.line(
                    2,
                    "",
                    &format!(
                        "{name} · {} calls · {} failed · {} repeats · {} response bytes · {} µs",
                        c["calls"],
                        c["failures"],
                        c["repeats"],
                        c["response_bytes"],
                        c["elapsed_us"]
                    ),
                );
            }
        }
        if report["attempts"].as_array().is_some_and(Vec::is_empty) {
            self.hint("No matching attempts.");
        }
    }

    fn prompt_sizes(&self, prompt: &Value) {
        let Some(parts) = prompt.as_object() else {
            return;
        };
        let total: u64 = parts.values().filter_map(Value::as_u64).sum();
        self.line(2, ACCENT, &format!("Prompt composition · {total} bytes"));
        for (key, n) in parts {
            self.line(4, "", &format!("{key}: {n}"));
        }
    }

    pub fn event(&self, seq: i64, kind: &str, data: &Value) -> String {
        let mut fields = Vec::new();
        for (k, v) in data.as_object().into_iter().flatten() {
            if v.is_null()
                || (!self.verbose
                    && matches!(
                        k.as_str(),
                        "revision" | "pid" | "prompt_bytes" | "resumed" | "operator"
                    ))
            {
                continue;
            }
            let value = match v {
                Value::String(s) => s.clone(),
                Value::Array(a) => a.iter().map(text).collect::<Vec<_>>().join(","),
                Value::Object(_) => continue,
                _ => v.to_string(),
            };
            fields.push(format!("{k}={value}"));
        }
        let label = format!("{seq}  {kind}");
        let info = fields.join("  ");
        if self.tty && label.width() + info.width() + 4 > self.width {
            format!(
                "{}\n{}",
                self.formatted(0, ACCENT, &label),
                self.formatted(2, "", &info)
            )
        } else {
            format!("{}  {}", self.formatted(0, ACCENT, &label), clean(&info))
        }
    }
}

pub fn diagnostic(err: &Error, verbose: bool) {
    let ui = Ui::stream(io::stderr(), verbose);
    let (title, hint) = match err.code.as_str() {
        "project_not_found" => (
            "No project found",
            "Run noxlet init in the directory you want to configure.",
        ),
        "invalid_config" => (
            "Invalid team configuration",
            "Check noxlet.yaml and run noxlet config validate.",
        ),
        "unknown_member" | "missing_member" => (
            "No matching team member",
            "Run noxlet team to see available recipients.",
        ),
        "unknown_task" => ("Task not found", "Run noxlet task list to check the ID."),
        "unknown_thread" => (
            "Discussion not found",
            "Run noxlet thread list to check the ID.",
        ),
        "decision_conflict" | "decision_not_found" => (
            "Decision unavailable",
            "Run noxlet decision to see pending questions.",
        ),
        "untrusted_project" => (
            "Project is not trusted",
            "Run noxlet doctor to check all execution settings.",
        ),
        "missing_model" => (
            "No model configured",
            "Run noxlet setup to configure execution.",
        ),
        "missing_executable" => (
            "Adapter not configured",
            "Check the adapter path and run noxlet start again.",
        ),
        "unsupported_schema" => ("Incompatible project state", ""),
        "retry_conflict" | "not_running" | "already_running" | "supervisor_active" => (
            "Operation unavailable",
            "Check noxlet status before continuing.",
        ),
        _ => ("Command failed", ""),
    };
    let label = if ui.tty {
        format!("✗ {title}")
    } else {
        format!("error: {title}")
    };
    eprintln!("{}", ui.formatted(0, BAD, &label));
    let message = if err.code == "project_not_found" {
        "No noxlet.yaml in this directory or its parents."
    } else {
        &err.message
    };
    eprintln!("{}", ui.formatted(2, "", message));
    if !hint.is_empty() {
        eprintln!("{}", ui.formatted(2, MUTED, hint));
    }
    if verbose {
        eprintln!("{}", ui.formatted(2, MUTED, &format!("Code: {}", err.code)));
    }
}
