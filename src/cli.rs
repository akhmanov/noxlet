use std::collections::HashMap;

use clap::{Parser, Subcommand};
use serde_json::json;

use crate::{
    Error, conversation, decisions, events, operator, project::Project, store, supervisor,
};

#[derive(Parser)]
#[command(
    version,
    about,
    arg_required_else_help = true,
    after_help = "First steps: noxlet init → noxlet team → noxlet task \"Your assignment\" → noxlet task list\nMessages: noxlet \"Hello\" or noxlet @member \"Hello\". Use send for text matching a command.\nWork stays queued until you configure a worker and run noxlet start."
)]
pub struct Cli {
    /// Print machine-readable results and errors.
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Initialize a project in the current directory.
    Init,
    /// Show the nearest project's local state.
    Status,
    /// List team members or inspect a member's execution settings.
    Team {
        #[command(subcommand)]
        action: Option<TeamAction>,
    },
    /// Queue an assignment or inspect and recover work.
    #[command(subcommand_negates_reqs = true, args_conflicts_with_subcommands = true)]
    Task {
        #[command(subcommand)]
        action: Option<TaskAction>,
        #[arg(required = true)]
        title: Option<String>,
        /// Assign to this member instead of the default or sole member.
        #[arg(long, value_name = "MEMBER")]
        to: Option<String>,
        /// Load an assigned skill when queuing this task.
        #[arg(long)]
        skill: Option<String>,
        /// Use an existing discussion (for example th1).
        #[arg(long, value_name = "ID")]
        thread: Option<String>,
        /// Wait for earlier tasks to succeed (for example t1,t2).
        #[arg(
            long,
            value_name = "IDS",
            value_delimiter = ',',
            conflicts_with = "every_minutes"
        )]
        after: Vec<String>,
        /// Require an explicit operator approval before the first launch.
        #[arg(long, conflicts_with = "every_minutes")]
        require_approval: bool,
        /// Queue now and repeat after success at this interval in minutes.
        #[arg(long,value_name="MINUTES",value_parser=clap::value_parser!(u32).range(1..=525600))]
        every_minutes: Option<u32>,
    },
    /// Address members or post context to a discussion.
    Send(Message),
    /// Queue a question for one member and return its message ID.
    Ask(Message),
    /// Start or inspect a discussion and manage subscriptions.
    #[command(subcommand_negates_reqs = true, args_conflicts_with_subcommands = true)]
    Thread {
        #[command(subcommand)]
        action: Option<ThreadAction>,
        #[arg(required = true)]
        title: Option<String>,
        /// Add comma-separated participants without subscribing or waking them.
        #[arg(long, value_name = "MEMBERS", value_delimiter = ',')]
        with: Vec<String>,
    },
    /// Inspect or save model and concurrency preferences.
    Config {
        #[command(subcommand)]
        action: Option<operator::Config>,
    },
    /// Inspect results and resource usage.
    Report,
    /// Start all eligible work. Readiness does not mean work is complete.
    Start {
        /// Keep the supervisor in this terminal instead of detaching.
        #[arg(long)]
        foreground: bool,
    },
    /// Prevent new assignments without stopping active runs.
    Pause,
    /// Resume admission of queued tasks.
    Resume,
    /// Stop the supervisor, interrupting workers still active after a short grace period.
    Stop,
    /// Inspect project workers.
    #[command(subcommand)]
    Worker(Worker),
    /// Inspect or follow project events.
    Log {
        /// Follow new events after the current end or the given sequence.
        #[arg(long, short)]
        follow: bool,
        /// Read events after this project-local sequence (0 for all history).
        #[arg(long, value_name = "SEQUENCE")]
        after: Option<i64>,
        #[command(flatten)]
        filter: events::Filter,
    },
    /// List pending operator questions, or manage answers and decision records.
    Decision {
        #[command(subcommand)]
        action: Option<Decision>,
    },
}
#[derive(clap::Args)]
struct Message {
    text: String,
    /// Repeat a submission safely with the same project-local key.
    #[arg(long)]
    key: Option<String>,
    /// Address one member for ask, or comma-separated members for send.
    #[arg(long, value_name = "MEMBER", value_delimiter = ',')]
    to: Vec<String>,
    /// Post in an existing discussion (for example th1).
    #[arg(long, conflicts_with = "task")]
    thread: Option<String>,
    /// Use a task's discussion. An unaddressed send adds a note without waking anyone.
    #[arg(long)]
    task: Option<String>,
}
#[derive(Subcommand)]
enum ThreadAction {
    /// List discussions and message counts.
    List,
    /// Show participants, messages, replies and delivery status.
    Show { id: String },
    /// Wake a member for operator messages in this discussion.
    Subscribe { id: String, member: String },
    /// Stop subscription wakeups without removing the participant.
    Unsubscribe { id: String, member: String },
}

#[derive(Subcommand)]
enum TeamAction {
    /// Inspect one member's instructions, permissions and model settings.
    Show { id: String },
}

#[derive(Subcommand)]
enum Decision {
    /// Record a choice, not an operator approval.
    Add {
        title: String,
        #[arg(long)]
        reason: String,
        #[arg(long)]
        alternative: Vec<String>,
        #[arg(long, conflicts_with = "thread")]
        task: Option<String>,
        #[arg(long)]
        thread: Option<String>,
        #[arg(long,conflicts_with_all=["thread","task"])]
        supersedes: Option<String>,
    },
    /// Inspect durable records including superseded choices.
    List {
        #[arg(long)]
        task: Option<String>,
    },
    /// Append a comment without resolving the question.
    Discuss { id: String, comment: String },
    /// Inspect a question (d1) or recorded choice (r1).
    Show { id: String },
    /// Resolve a current question, even while stopped.
    Answer { id: String, answer: String },
    /// Subscribe to committed questions and answers.
    Subscribe {
        #[arg(long)]
        after: Option<i64>,
    },
}

#[derive(Subcommand)]
enum TaskAction {
    /// List tasks and what they are waiting for.
    List,
    /// Inspect an assignment, its result or its failure.
    Show { id: String },
    /// Cancel future repetitions using the original task ID.
    Unschedule { id: String },
    /// Retry a failed or interrupted task (t1) or delivery (x1) while stopped.
    Retry { id: String },
    /// Resolve a stopped ambiguous attempt by exact generation.
    Reconcile {
        id: String,
        #[arg(long)]
        generation: i64,
        #[arg(long)]
        confirm_stopped: bool,
    },
}

#[derive(Subcommand)]
enum Worker {
    /// List active workers.
    List,
}

impl Cli {
    fn print(&self, value: serde_json::Value) {
        if self.json {
            println!("{value}");
        } else {
            println!("{value:#}");
        }
    }

    pub fn run(&self) -> Result<(), Error> {
        if let Some(context) = std::env::var_os("NOXLET_CALLER") {
            use crate::collaboration::{Request, call};
            let request = match &self.command {
                Command::Team { action: None } => Request::Team,
                Command::Task {
                    title: Some(title),
                    action: None,
                    thread: None,
                    every_minutes: None,
                    after,
                    require_approval: false,
                    to: Some(to),
                    skill: None,
                } if after.is_empty() => Request::Task {
                    title: title.clone(),
                    to: to.clone(),
                },
                Command::Send(m)
                    if m.to.len() == 1
                        && m.task.is_none()
                        && m.thread.is_none()
                        && m.key.is_none() =>
                {
                    Request::Send {
                        to: m.to[0].clone(),
                        text: m.text.clone(),
                    }
                }
                Command::Decision {
                    action:
                        Some(Decision::Add {
                            title,
                            reason,
                            alternative,
                            task: None,
                            thread: None,
                            supersedes: None,
                        }),
                } if alternative.is_empty() => Request::Decide {
                    title: title.clone(),
                    reason: reason.clone(),
                },
                _ if context.len() < 65 => {
                    return Err(Error::new("stale_attempt", "Invalid member context"));
                }
                _ => {
                    return Err(Error::new(
                        "member_denied",
                        "This operation is unavailable to members",
                    ));
                }
            };
            let result = call(context.to_str().unwrap_or_default(), request)?;
            println!("{result}");
            return Ok(());
        }
        let project = match self.command {
            Command::Init => Project::init()?,
            Command::Stop
            | Command::Status
            | Command::Pause
            | Command::Worker(_)
            | Command::Report
            | Command::Task {
                action:
                    Some(
                        TaskAction::List
                        | TaskAction::Show { .. }
                        | TaskAction::Unschedule { .. }
                        | TaskAction::Reconcile { .. },
                    ),
                ..
            }
            | Command::Thread {
                action:
                    Some(
                        ThreadAction::Show { .. }
                        | ThreadAction::List
                        | ThreadAction::Unsubscribe { .. },
                    ),
                ..
            }
            | Command::Log { .. }
            | Command::Decision { .. } => Project::discover(false)?,
            _ => Project::discover(true)?,
        };
        match &self.command {
            Command::Team { action } => {
                let effective = operator::effective(&project)?;
                let members = effective["team"].as_object().unwrap();
                let selected = match action {
                    Some(TeamAction::Show { id }) => Some(members.get(id).ok_or_else(|| {
                        Error::new("unknown_member", format!("Unknown member {id}"))
                    })?),
                    None => None,
                };
                if self.json {
                    if let Some(row) = selected {
                        println!("{row}");
                    } else {
                        println!("{effective}");
                    }
                } else {
                    if selected.is_none() {
                        if let Some(id) = project.team.default_recipient() {
                            println!("Default recipient: {id}");
                        } else if members.is_empty() {
                            println!("No members. Define a team in noxlet.yaml or .noxlet/team/.");
                        } else {
                            println!(
                                "No default recipient. Use --to <MEMBER> or set default_member in noxlet.yaml."
                            );
                        }
                    }
                    for row in members
                        .values()
                        .filter(|r| selected.is_none_or(|s| r["id"] == s["id"]))
                    {
                        println!(
                            "{}  {}  {}  {}  {}",
                            row["id"].as_str().unwrap(),
                            row["adapter"].as_str().unwrap(),
                            row["model"].as_str().unwrap_or("unresolved"),
                            row["effort"].as_str().unwrap_or("—"),
                            row["source"].as_str().unwrap()
                        );
                        if selected.is_some() {
                            println!("Sources: {}", row["origins"]);
                            println!("Delegation: {}", row["permissions"]["delegate"]);
                            println!("Communication: {}", row["permissions"]["communicate"]);
                            if let Some(skills) = row["skills"].as_object() {
                                for (name, skill) in skills {
                                    println!("Skill {name}: {}", skill["source"].as_str().unwrap());
                                }
                            }
                            println!("{}", row["instructions"].as_str().unwrap());
                        }
                    }
                }
            }
            Command::Config {
                action: Some(operator::Config::Validate),
            } => {
                let effective = operator::effective(&project)?;
                let count = effective["team"].as_object().unwrap().len();
                if self.json {
                    println!("{}", json!({"valid":true,"members":count}));
                } else {
                    println!("Valid configuration: {count} members");
                }
            }
            Command::Config {
                action: Some(operator::Config::Show { effective: true }),
            } => {
                let value = operator::effective(&project)?;
                if self.json {
                    println!("{value}");
                } else {
                    println!("{value:#}");
                }
            }
            Command::Config { action } => {
                let result = operator::config(&project, action.as_ref())?;
                if self.json {
                    println!("{result}");
                } else {
                    println!(
                        "Saved preferences (applied at startup; environment overrides take priority)"
                    );
                    println!(
                        "Default  model: {}  workers: {}",
                        result["model"].as_str().unwrap_or("—"),
                        result["workers"]
                            .as_u64()
                            .map_or_else(|| "—".to_owned(), |v| v.to_string())
                    );
                    for (name, row) in result["members"].as_object().unwrap() {
                        println!("{name}  model: {}", row["model"].as_str().unwrap_or("—"));
                    }
                }
            }
            Command::Send(m) | Command::Ask(m) => {
                let result = conversation::send(
                    &project,
                    m.thread.as_deref(),
                    m.task.as_deref(),
                    &m.to,
                    &m.text,
                    matches!(self.command, Command::Ask(_)),
                    m.key.as_deref(),
                )?;
                if self.json {
                    self.print(result);
                } else {
                    println!(
                        "{} · {} → {}",
                        result["id"].as_str().unwrap(),
                        result["thread"].as_str().unwrap(),
                        result["recipients"]
                    );
                }
            }
            Command::Thread {
                action,
                title,
                with,
            } => {
                let value = match action {
                    None => conversation::new_thread(&project, title.as_deref().unwrap(), with)?,
                    Some(ThreadAction::List) => conversation::list(&store::reader(&project)?)?,
                    Some(ThreadAction::Show { id }) => conversation::show(&project, id)?,
                    Some(ThreadAction::Subscribe { id, member }) => {
                        conversation::subscribe(&project, id, member, true)?
                    }
                    Some(ThreadAction::Unsubscribe { id, member }) => {
                        conversation::subscribe(&project, id, member, false)?
                    }
                };
                if self.json {
                    self.print(value);
                } else if let Some(threads) = value["threads"].as_array() {
                    if threads.is_empty() {
                        println!("No threads.");
                    }
                    for row in threads {
                        println!(
                            "{}  {}  ({} messages)",
                            row["id"].as_str().unwrap(),
                            row["title"].as_str().unwrap(),
                            row["messages"]
                        );
                    }
                } else if let Some(title) = value["title"].as_str() {
                    println!("{} · {title}", value["id"].as_str().unwrap());
                    if let Some(messages) = value["messages"].as_array() {
                        let deliveries = value["deliveries"].as_array().unwrap();
                        let mut recipients = HashMap::<_, Vec<_>>::new();
                        for delivery in deliveries {
                            recipients
                                .entry(delivery["message"].as_str().unwrap())
                                .or_default()
                                .push(delivery["member"].as_str().unwrap());
                        }
                        for m in messages {
                            let id = m["id"].as_str().unwrap();
                            let reply = m["reply_to"]
                                .as_str()
                                .map_or_else(String::new, |parent| format!(" [reply to {parent}]"));
                            let addressed =
                                recipients.get(id).map_or_else(String::new, |members| {
                                    format!(" -> {}", members.join(", "))
                                });
                            println!(
                                "{id} {}{reply}{addressed}: {}",
                                m["sender"].as_str().unwrap(),
                                m["text"].as_str().unwrap()
                            );
                        }
                        for d in deliveries.iter().filter(|d| d["state"] != "done") {
                            println!(
                                "{} {}: {} {}",
                                d["id"].as_str().unwrap(),
                                d["member"].as_str().unwrap(),
                                d["state"].as_str().unwrap(),
                                d["error"].as_str().unwrap_or("")
                            );
                        }
                    }
                } else {
                    self.print(value);
                }
            }
            Command::Task {
                action: None,
                title,
                to,
                skill,
                thread,
                every_minutes,
                after,
                require_approval,
            } => {
                let options = store::Intake {
                    every: *every_minutes,
                    after,
                    approval: *require_approval,
                };
                let task = store::enqueue(
                    &project,
                    title.as_deref().unwrap(),
                    to.as_deref(),
                    skill.as_deref(),
                    thread.as_deref(),
                    options,
                )?;
                if self.json {
                    self.print(json!(task));
                } else {
                    println!(
                        "{} · {} → {} [{}]: {}",
                        task.id, task.thread, task.assignment.name, task.state, task.title
                    );
                }
            }
            Command::Task {
                action: Some(action),
                ..
            } => match action {
                TaskAction::List => {
                    let tasks = supervisor::backlog(&project)?;
                    if self.json {
                        self.print(json!({"project_id":project.id,"tasks":tasks}));
                    } else if tasks.is_empty() {
                        println!("No tasks.");
                    } else {
                        for t in tasks {
                            println!("{}  {}  {}  {}", t.id, t.state, t.assignment.name, t.title);
                            if !t.blocked_by.is_empty() {
                                println!("  Blocked by: {}", t.blocked_by.join(", "));
                            }
                        }
                    }
                }
                TaskAction::Show { id } => {
                    let task = supervisor::backlog(&project)?
                        .into_iter()
                        .find(|t| t.id == *id)
                        .ok_or_else(|| Error::new("unknown_task", "Unknown task"))?;
                    if self.json {
                        self.print(json!(task));
                    } else {
                        println!(
                            "{} · {} → {} [{}]: {}",
                            task.id, task.thread, task.assignment.name, task.state, task.title
                        );
                        println!("Generation: {}", task.generation);
                        if let Some(parent) = task.parent {
                            println!("Parent: {parent}");
                        }
                        if !task.blocked_by.is_empty() {
                            println!("Blocked by: {}", task.blocked_by.join(", "));
                        }
                        if let Some(detail) = task.error.or(task.evidence) {
                            println!("{detail}");
                        }
                    }
                }
                TaskAction::Unschedule { id } => self.print(store::unschedule(&project, id)?),
                TaskAction::Retry { id } => self.print(store::recover(&project, id, None, false)?),
                TaskAction::Reconcile {
                    id,
                    generation,
                    confirm_stopped,
                } => self.print(store::recover(
                    &project,
                    id,
                    Some(*generation),
                    *confirm_stopped,
                )?),
            },
            Command::Decision {
                action:
                    Some(Decision::Add {
                        title,
                        reason,
                        alternative,
                        task,
                        thread,
                        supersedes,
                    }),
            } => {
                let record = decisions::Record {
                    title: title.clone(),
                    reason: reason.clone(),
                    alternatives: alternative.clone(),
                };
                let result = decisions::add(
                    &project,
                    &record,
                    task.as_deref(),
                    thread.as_deref(),
                    supersedes.as_deref(),
                )?;
                if self.json {
                    self.print(result);
                } else {
                    println!("{} · {title}", result["id"].as_str().unwrap());
                }
            }
            Command::Decision {
                action: Some(Decision::List { task }),
            } => {
                let rows = decisions::records(&store::reader(&project)?, task.as_deref(), None)?;
                if self.json {
                    self.print(json!({"records":rows}));
                } else if rows.is_empty() {
                    println!("No records.");
                } else {
                    for r in rows {
                        println!(
                            "{}  {}  {}",
                            r["id"].as_str().unwrap(),
                            r["author"].as_str().unwrap(),
                            r["title"].as_str().unwrap()
                        );
                        if let Some(id) = r["superseded_by"].as_str() {
                            println!("  Superseded by {id}");
                        }
                    }
                }
            }
            Command::Report => {
                let report = store::report(&project)?;
                if self.json {
                    println!("{report}");
                } else {
                    let attention = report["attention"].as_array().unwrap();
                    let tasks = report["tasks"].as_array().unwrap();
                    let requests = report["requests"].as_array().unwrap();
                    if tasks.is_empty() && attention.is_empty() && requests.is_empty() {
                        println!("No tasks or worker runs to report.");
                    }
                    for item in attention {
                        let generation = item["generation"]
                            .as_i64()
                            .map_or_else(String::new, |g| format!(" #{g}"));
                        let reason = item["error"]
                            .as_str()
                            .map_or_else(String::new, |e| format!(" ({e})"));
                        println!(
                            "Attention {}: {}{generation} {} {}{reason}",
                            item["root"].as_str().unwrap(),
                            item["job"].as_str().unwrap(),
                            item["member"].as_str().unwrap(),
                            item["state"].as_str().unwrap()
                        );
                    }
                    for task in tasks {
                        println!(
                            "{}  {}  {}",
                            task["id"].as_str().unwrap(),
                            task["state"].as_str().unwrap(),
                            task["title"].as_str().unwrap()
                        );
                        for key in ["parent", "thread", "member", "result", "error"] {
                            if let Some(value) = task[key].as_str() {
                                println!("  {key}: {value}");
                            }
                        }
                    }
                    for usage in requests.iter().chain(report["usage"].as_array().unwrap()) {
                        let number = |key: &str| {
                            if !usage[key].is_null() {
                                usage[key].to_string()
                            } else if usage["known"][key].is_null() {
                                "unknown".to_owned()
                            } else {
                                format!(
                                    "{} known ({}/{})",
                                    usage["known"][key], usage["measured_runs"][key], usage["runs"]
                                )
                            }
                        };
                        let label = if let Some(root) = usage["root"].as_str() {
                            format!("Request {root}")
                        } else {
                            let effort = usage["effort"]
                                .as_str()
                                .map_or_else(String::new, |e| format!("#{e}"));
                            format!(
                                "{} ({} {}{effort})",
                                usage["member"].as_str().unwrap(),
                                usage["adapter"].as_str().unwrap(),
                                usage["model"].as_str().unwrap()
                            )
                        };
                        println!(
                            "{label}  runs: {}, {} ms, steps: {}, tools: {}, tokens in/out: {}/{}, cache read/write: {}/{}, reported cost: {}",
                            usage["runs"],
                            number("elapsed_ms"),
                            number("steps"),
                            number("tool_calls"),
                            number("input_tokens"),
                            number("output_tokens"),
                            number("cache_read_tokens"),
                            number("cache_write_tokens"),
                            number("cost")
                        );
                    }
                }
            }
            Command::Decision {
                action: Some(Decision::Discuss { id, comment }),
            } => {
                let result = decisions::discuss(&project, id, comment)?;
                if self.json {
                    println!("{result}");
                } else {
                    println!("Added comment to {id}. Decision still pending.");
                }
            }
            Command::Log {
                after,
                follow,
                filter,
            } => {
                return events::log(&project, *after, false, self.json, *follow, filter);
            }
            Command::Decision {
                action: Some(Decision::Subscribe { after }),
            } => {
                return events::log(
                    &project,
                    *after,
                    true,
                    self.json,
                    true,
                    &events::Filter::default(),
                );
            }
            Command::Decision { action: None } => {
                let pending = decisions::list(&store::reader(&project)?, None)?;
                if self.json {
                    println!("{}", json!({"project_id":project.id,"decisions":pending}));
                } else if pending.is_empty() {
                    println!("No pending decisions.");
                } else {
                    for d in pending {
                        println!(
                            "{} ({}) {}",
                            d["id"].as_str().unwrap(),
                            d["task_id"].as_str().unwrap(),
                            d["question"].as_str().unwrap()
                        );
                    }
                }
            }
            Command::Decision {
                action: Some(Decision::Show { id }),
            } => {
                let db = store::reader(&project)?;
                let d = if id.starts_with('r') {
                    decisions::record_show(&db, id)?
                } else {
                    decisions::show(&db, id)?
                };
                if self.json {
                    println!("{d}");
                } else {
                    println!("{d:#}");
                }
            }
            Command::Decision {
                action: Some(Decision::Answer { id, answer }),
            } => {
                let d = decisions::answer(&project, id, answer)?;
                if self.json {
                    println!("{d}");
                } else {
                    println!("Resolved {id}.");
                }
            }
            Command::Start { foreground: true } => {
                supervisor::run(&project)?;
                if self.json && std::env::var_os("NOXLET_BACKGROUND_CHILD").is_none() {
                    println!("{}", json!({"supervisor":"stopped"}));
                }
            }
            Command::Start { foreground: false }
            | Command::Pause
            | Command::Resume
            | Command::Stop => {
                let state = match self.command {
                    Command::Start { .. } => supervisor::start(&project)?,
                    Command::Pause => supervisor::control(&project, "paused")?,
                    Command::Resume => supervisor::control(&project, "running")?,
                    _ => supervisor::control(&project, "stopping")?,
                };
                if self.json {
                    println!("{state}");
                } else {
                    println!("Supervisor: {}", state["supervisor"].as_str().unwrap());
                }
            }
            Command::Init => {
                store::initialize(&project)?;
                if self.json {
                    println!("{}", json!({"project_id": project.id}));
                } else {
                    println!("Initialized project {}", project.id);
                    println!("Edit noxlet.yaml, then run `noxlet team` to inspect the team.");
                }
            }
            Command::Status => {
                let state = supervisor::status(&project)?;
                if self.json {
                    println!("{state}");
                } else {
                    println!(
                        "Project: {}\nSupervisor: {}\nTasks: {}\nPending decisions: {}\nWorkers: {}",
                        project.id,
                        state["supervisor"].as_str().unwrap(),
                        counts(&state["tasks"]),
                        state["pending_decisions"],
                        state["workers"].as_array().unwrap().len()
                    );
                    if let Some(route) = state["blocked_route"].as_str() {
                        println!("Exhausted route: {route}");
                        if let Some(deadline) = state["retry_at"].as_i64() {
                            println!("Retry at: {deadline} (Unix seconds)");
                        }
                    }
                    println!("Profile: {}", state["profile"].as_str().unwrap());
                    println!("Deliveries: {}", counts(&state["deliveries"]));
                }
            }
            Command::Worker(Worker::List) => {
                let state = supervisor::status(&project)?;
                let workers = state["workers"].as_array().unwrap();
                if self.json {
                    println!("{}", json!({"project_id": project.id, "workers": workers}));
                } else if workers.is_empty() {
                    println!("No active workers.");
                } else {
                    for worker in workers {
                        println!(
                            "{} {} attempt {} (PID {})  {}  {}",
                            worker["member"].as_str().unwrap(),
                            worker["task_id"].as_str().unwrap(),
                            worker["generation"],
                            worker["pid"],
                            worker["model"].as_str().unwrap_or_default(),
                            worker["title"].as_str().unwrap_or_default()
                        );
                    }
                }
            }
        }
        Ok(())
    }
}

fn counts(value: &serde_json::Value) -> String {
    let active = value
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, count)| **count != 0)
        .map(|(state, count)| format!("{count} {state}"))
        .collect::<Vec<_>>();
    if active.is_empty() {
        "none".into()
    } else {
        active.join(", ")
    }
}
