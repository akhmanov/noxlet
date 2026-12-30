use crate::member::{Request, denied};
use clap::{Parser, Subcommand};
use serde_json::json;
use std::{io::Read, path::PathBuf};

use crate::{
    Error, conversation, decisions, events, onboarding, operator, project::Project, store,
    supervisor, ui::Ui,
};

#[derive(Parser)]
#[command(
    version,
    about,
    arg_required_else_help = true,
    after_help = "New project: noxlet init creates a starter team. Skip it if you have noxlet.yaml.\nIn a terminal: noxlet doctor → noxlet setup → noxlet start → noxlet ask \"1+1=?\"\nWithout prompts: noxlet setup --model provider/model → review the project → noxlet trust → noxlet start\nMessages: noxlet \"Hello\" or noxlet @member \"Hello\". Use send for text matching a command.\nWork stays queued until you configure a worker and run noxlet start."
)]
pub struct Cli {
    /// Print machine-readable results and errors.
    #[arg(long, global = true)]
    pub json: bool,
    /// Include technical details, sources and attempt information in human output.
    #[arg(long, global = true)]
    pub verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Authorize, inspect or control a bounded series of coordinator tasks.
    #[command(subcommand)]
    Cycle(crate::cycle::Action),
    /// Identify the current operator or member and its effective authority.
    Whoami,
    /// Stage a result and end this turn (member only).
    Complete {
        #[arg(required_unless_present_any=["stdin","file"],conflicts_with_all=["stdin","file"])]
        result: Option<String>,
        #[arg(long, conflicts_with = "file")]
        stdin: bool,
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Stage failure and end this turn (member only).
    Fail {
        #[arg(long, value_enum, default_value = "execution")]
        kind: crate::member::FailureKind,
        reason: String,
    },
    /// Release the slot on exit until your children or questions finish (member only).
    Yield {
        #[arg(long, value_delimiter = ',', required = true)]
        after: Vec<String>,
    },
    /// Print the offline Markdown guide for an external operator or AI agent.
    Guide,
    /// Initialize a project in the current directory.
    Init {
        /// Upgrade a stopped, backed-up schema 19 queue in place.
        #[arg(long)]
        upgrade: bool,
    },
    /// Check local execution prerequisites without starting a worker.
    Doctor,
    /// Choose an OpenCode model and configure a user or project connection.
    Setup(onboarding::Setup),
    /// Allow execution in this project on future starts.
    Trust {
        /// Also allow members that request project tools to use them as your user.
        #[arg(long)]
        project_tools: bool,
    },
    /// Revoke saved permission for future starts, without stopping active work.
    Untrust,
    /// Show the nearest project's local state.
    Status {
        /// Refresh every two seconds; JSON writes one snapshot per line.
        #[arg(long)]
        watch: bool,
    },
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
        /// Read the multiline brief from stdin.
        #[arg(long, conflicts_with = "body_file")]
        body_stdin: bool,
        /// Read the multiline brief from a UTF-8 file.
        #[arg(long)]
        body_file: Option<PathBuf>,
        /// Stable operation key for a member handoff.
        #[arg(long)]
        key: Option<String>,
        /// Reserve a parent resumption until this turn ends (member only).
        #[arg(long)]
        reserve: bool,
        /// Assign to this member instead of the default or sole member.
        #[arg(long, value_name = "MEMBER")]
        to: Option<String>,
        /// Load an assigned skill when queuing this task.
        #[arg(long)]
        skill: Option<String>,
        /// Run trusted project workers in this existing directory (operator only).
        #[arg(long)]
        workspace: Option<PathBuf>,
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
    /// Ask one member and wait up to five minutes while processing is active.
    Ask {
        #[command(flatten)]
        message: Message,
        /// Return the receipt immediately, without waiting for the answer.
        #[arg(long)]
        no_wait: bool,
    },
    /// Read or wait for the answer to an existing question (for example m1).
    Wait { id: String },
    /// Talk to @member in a new thread. Enter /exit to finish.
    Chat { member: String },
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
    Report(crate::trace::Options),
    /// Start all eligible work. Readiness does not mean work is complete.
    Start {
        /// Keep the supervisor in this terminal instead of detaching.
        #[arg(long)]
        foreground: bool,
        /// Collect content-free execution detail for this supervisor lifetime.
        #[arg(long)]
        trace: bool,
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
    /// Stage a question for the operator and end this turn (member only).
    Request {
        question: String,
        #[arg(long)]
        option: Vec<String>,
        #[arg(long)]
        recommendation: Option<String>,
    },
    /// Record a choice, not an operator approval.
    Add {
        title: String,
        /// Stable operation key (member only).
        #[arg(long)]
        key: Option<String>,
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
    /// Issue one linked replacement for an eligible failed child (member only).
    Replace {
        id: String,
        #[arg(long)]
        generation: i64,
        #[arg(long)]
        key: String,
        #[arg(long, conflicts_with = "body_file")]
        body_stdin: bool,
        #[arg(long)]
        body_file: Option<PathBuf>,
        title: String,
    },
    /// Accept a verified linked replacement (delegating member only).
    Accept {
        id: String,
        #[arg(long)]
        generation: i64,
        #[arg(long)]
        replacement: String,
        #[arg(long)]
        key: String,
        #[arg(long)]
        reason: String,
    },
    /// List tasks and what they are waiting for.
    List,
    /// Inspect an assignment, its result or its failure.
    Show { id: String },
    /// Cancel future repetitions using the original task ID.
    Unschedule { id: String },
    /// Retry a failed or interrupted task (t1) or delivery (x1) while stopped.
    Retry {
        id: String,
        #[arg(long)]
        synthesis_only: bool,
    },
    /// Record a stopped workspace inspection without retrying or settling the cycle.
    Inspect {
        id: String,
        #[arg(long)]
        generation: i64,
        #[arg(long)]
        reason: String,
    },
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

pub fn member_help(identity: &serde_json::Value, args: &[std::ffi::OsString]) {
    println!(
        "Member @{} · {}",
        identity["member"].as_str().unwrap(),
        identity["job"].as_str().unwrap()
    );
    let path = args
        .iter()
        .filter_map(|s| s.to_str())
        .filter(|s| !s.starts_with('-') && *s != "help")
        .take(2)
        .collect::<Vec<_>>()
        .join(" ");
    let operations = identity["operations"].as_array().unwrap();
    let mut matched = false;
    for op in operations.iter().filter_map(|v| v.as_str()) {
        if !path.is_empty() && path != op && !op.starts_with(&format!("{path} ")) {
            continue;
        }
        matched = true;
        let usage = match op {
            "task" => "--to MEMBER [--key KEY] [--reserve] [--body-stdin | --body-file PATH] TITLE",
            "task show" | "thread show" => "ID",
            "task replace" => "ID --generation N --key KEY [--body-stdin | --body-file PATH] TITLE",
            "task accept" => "ID --generation N --replacement ID --key KEY --reason TEXT",
            "wait" => "MESSAGE_ID (current snapshot only; yield to release the slot)",
            "decision show" => "RECORD_ID",
            "decision list" => "[--task ID]",
            "cycle next" => {
                "--key KEY [--after-minutes N] [--body-stdin | --body-file PATH] --summary TEXT TITLE"
            }
            "cycle defer" => "--key KEY --after-minutes N --summary TEXT REASON",
            "cycle finish" => "--key KEY [--summary TEXT] REASON",
            "report" => {
                "[--task ID] [--member MEMBER] [--generation N] [--prompts] [--steps] [--commands] [--efficiency]"
            }
            "decision add" => {
                "TITLE --reason TEXT [--alternative TEXT] [--supersedes ID] [--key KEY]"
            }
            "decision request" => "QUESTION [--option TEXT] [--recommendation TEXT] (end turn)",
            "send" => "--to MEMBER [--key KEY] TEXT",
            "ask" => "--to MEMBER [--key KEY] [--no-wait] TEXT (always asynchronous)",
            "yield" => "--after t2,m3 (end turn)",
            "complete" => "TEXT | --stdin | --file PATH (end turn)",
            "fail" => "[--kind execution|implementation|uncertain] REASON (end turn)",
            _ => "",
        };
        println!("  noxlet {op} {usage}");
    }
    if !matched {
        println!("Unavailable to this member.");
    }
    println!(
        "Use --json for machine-readable errors. Delegate: {} · Communicate: {} · Recover: {}",
        identity["delegate"], identity["communicate"], identity["recover"]
    );
}

pub(crate) fn input(
    stdin: bool,
    file: Option<&PathBuf>,
    field: &str,
) -> Result<Option<String>, Error> {
    let reader: Box<dyn Read> = if let Some(path) = file {
        Box::new(std::fs::File::open(path)?)
    } else if stdin {
        Box::new(std::io::stdin())
    } else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    reader.take(32769).read_to_end(&mut bytes)?;
    if bytes.len() > 32768 {
        return Err(Error::new(
            &format!("invalid_{field}"),
            format!("{field}: too long (at least 32769 bytes, limit 32768). Shorten the input."),
        ));
    }
    let value = String::from_utf8(bytes).map_err(|_| {
        Error::new(
            &format!("invalid_{field}"),
            format!("{field}: invalid encoding. Supply UTF-8."),
        )
    })?;
    Ok(Some(value))
}

impl Cli {
    fn member_request(&self) -> Result<Request, Error> {
        Ok(match &self.command {
            Command::Cycle(action) => action.request()?,
            Command::Whoami => Request::Identity,
            Command::Team { action: None } => Request::Team,
            Command::Report(options) => Request::Report(options.clone()),
            Command::Status { watch: false } => Request::Status,
            Command::Wait { id } => Request::Answer { id: id.clone() },
            Command::Task {
                action:
                    Some(TaskAction::Replace {
                        id,
                        generation,
                        key,
                        title,
                        body_stdin,
                        body_file,
                    }),
                ..
            } => Request::Replace {
                id: id.clone(),
                generation: *generation,
                key: key.clone(),
                title: title.clone(),
                body: input(*body_stdin, body_file.as_ref(), "body")?,
            },
            Command::Task {
                action:
                    Some(TaskAction::Accept {
                        id,
                        generation,
                        key,
                        replacement,
                        reason,
                    }),
                ..
            } => Request::Accept {
                id: id.clone(),
                generation: *generation,
                key: key.clone(),
                replacement: replacement.clone(),
                reason: reason.clone(),
            },
            Command::Task {
                action: Some(TaskAction::List),
                ..
            } => Request::Tasks { id: None },
            Command::Task {
                action: Some(TaskAction::Show { id }),
                ..
            } => Request::Tasks {
                id: Some(id.clone()),
            },
            Command::Thread {
                action: Some(ThreadAction::Show { id }),
                ..
            } => Request::Thread { id: id.clone() },
            Command::Task {
                action: None,
                title: Some(title),
                to: Some(to),
                key,
                body_file,
                body_stdin,
                reserve,
                thread: None,
                every_minutes: None,
                after,
                require_approval: false,
                skill: None,
                workspace: None,
            } if after.is_empty() => Request::Task {
                to: to.clone(),
                title: title.clone(),
                body: input(*body_stdin, body_file.as_ref(), "body")?,
                key: key.clone(),
                wait: *reserve,
            },
            Command::Send(m) | Command::Ask { message: m, .. }
                if m.to.len() == 1 && m.task.is_none() && m.thread.is_none() =>
            {
                Request::Send {
                    to: m.to[0].clone(),
                    text: m.text.clone(),
                    ask: matches!(self.command, Command::Ask { .. }),
                    key: m.key.clone(),
                }
            }
            Command::Decision {
                action: Some(Decision::List { task }),
            } => Request::Records {
                task: task.clone(),
                id: None,
            },
            Command::Decision {
                action: Some(Decision::Show { id }),
            } if id.starts_with('r') => Request::Records {
                task: None,
                id: Some(id.clone()),
            },
            Command::Decision {
                action:
                    Some(Decision::Add {
                        title,
                        reason,
                        alternative,
                        task: None,
                        thread: None,
                        supersedes,
                        key,
                    }),
            } => Request::Decide {
                record: decisions::Record {
                    title: title.clone(),
                    reason: reason.clone(),
                    alternatives: alternative.clone(),
                },
                supersedes: supersedes.clone(),
                key: key.clone(),
            },
            Command::Decision {
                action:
                    Some(Decision::Request {
                        question,
                        option,
                        recommendation,
                    }),
            } => Request::Question {
                question: question.clone(),
                options: option.clone(),
                recommendation: recommendation.clone(),
            },
            Command::Yield { after } => Request::Yield {
                after: after.clone(),
            },
            Command::Complete {
                result,
                stdin,
                file,
            } => Request::Complete {
                result: input(*stdin, file.as_ref(), "result")?
                    .or_else(|| result.clone())
                    .ok_or_else(denied)?,
            },
            Command::Fail { reason, kind } => Request::Fail {
                kind: *kind,
                reason: reason.clone(),
            },
            _ => return Err(denied()),
        })
    }
    pub fn run(&self) -> Result<(), Error> {
        if let Some(context) = std::env::var_os("NOXLET_CALLER") {
            let token = context.to_str().unwrap_or_default();
            if token.len() < 65 {
                return Err(Error::new("stale_attempt", "Invalid member context"));
            }
            let request = self.member_request()?;
            println!("{}", crate::collaboration::call(token, request)?);
            return Ok(());
        }
        if matches!(self.command, Command::Whoami) {
            if self.json {
                println!("{}", json!({"role":"operator"}));
            } else {
                println!("Operator");
            }
            return Ok(());
        }
        let project = match self.command {
            Command::Guide => {
                const GUIDE: &str = include_str!("../docs/operator-guide.md");
                if self.json {
                    println!("{}", json!({"guide": GUIDE}));
                } else {
                    print!("{GUIDE}");
                }
                return Ok(());
            }
            Command::Init { upgrade: false } => Project::init()?,
            Command::Init { upgrade: true } => {
                let p = Project::discover(false)?;
                if p.root != std::env::current_dir()?.canonicalize()? {
                    return Err(Error::new(
                        "upgrade_conflict",
                        "Run init --upgrade in the company root",
                    ));
                }
                p
            }
            Command::Cycle(crate::cycle::Action::Create { .. }) => Project::discover(true)?,
            Command::Cycle(_) => Project::discover(false)?,
            Command::Stop
            | Command::Untrust
            | Command::Wait { .. }
            | Command::Status { .. }
            | Command::Pause
            | Command::Worker(_)
            | Command::Report(_)
            | Command::Task {
                action:
                    Some(
                        TaskAction::List
                        | TaskAction::Show { .. }
                        | TaskAction::Unschedule { .. }
                        | TaskAction::Inspect { .. }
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
        let ui = Ui::new(self.verbose);
        let show = |value: &serde_json::Value, render: &dyn Fn(&serde_json::Value)| {
            if self.json {
                println!("{value}");
            } else {
                render(value);
            }
        };
        match &self.command {
            Command::Cycle(action) => {
                let value = action.operator(&project)?;
                show(&value, &|v| ui.cycle(v));
            }
            Command::Whoami
            | Command::Complete { .. }
            | Command::Fail { .. }
            | Command::Yield { .. } => {
                return Err(Error::new(
                    "member_required",
                    "Requires an active member attempt",
                ));
            }
            Command::Guide => unreachable!("standalone command"),
            Command::Doctor | Command::Setup(_) => {
                if let Command::Setup(options) = &self.command {
                    onboarding::setup(&project, options, self.json)?;
                }
                show(&onboarding::doctor(&project)?, &|v| ui.doctor(v));
            }
            Command::Trust { .. } | Command::Untrust => {
                let grant = match self.command {
                    Command::Trust { project_tools } => Some(project_tools),
                    _ => None,
                };
                onboarding::save(&project, grant)?;
                show(
                    &json!({"project":project.root,"saved_trust":grant.is_some(),"project_tools":grant==Some(true)}),
                    &|_| {
                        ui.receipt(&format!(
                            "{} · {}",
                            match grant {
                                Some(true) => "Trusted with project tools",
                                Some(false) => "Trusted without project tools",
                                None => "Saved trust removed for future starts",
                            },
                            project.root.display()
                        ));
                        if std::env::var_os("NOXLET_TRUSTED_PROJECT").is_some() {
                            ui.receipt(
                                "NOXLET_TRUSTED_PROJECT overrides saved trust for this shell.",
                            );
                        }
                    },
                );
            }
            Command::Team { action } => {
                let effective = operator::effective(&project)?;
                if let Some(TeamAction::Show { id }) = action {
                    let member = effective["team"].get(id).ok_or_else(|| {
                        Error::new("unknown_member", format!("Unknown member {id}"))
                    })?;
                    show(member, &|m| ui.member(m, self.verbose));
                } else {
                    show(&effective, &|v| ui.team(&project, v, false));
                }
            }
            Command::Config {
                action: Some(operator::Config::Validate),
            } => {
                let count = operator::effective(&project)?["team"]
                    .as_object()
                    .unwrap()
                    .len();
                show(&json!({"valid":true,"members":count}), &|_| {
                    ui.receipt(&format!("Valid configuration: {count} members"))
                });
            }
            Command::Config {
                action: Some(operator::Config::Show { effective: true }),
            } => {
                show(&operator::effective(&project)?, &|v| {
                    ui.team(&project, v, true)
                });
            }
            Command::Config { action } => {
                show(&operator::config(&project, action.as_ref())?, &|v| {
                    ui.preferences(v)
                })
            }
            Command::Send(m) | Command::Ask { message: m, .. } => {
                let ask = matches!(self.command, Command::Ask { .. });
                let result = conversation::send(
                    &project,
                    m.thread.as_deref(),
                    m.task.as_deref(),
                    &m.to,
                    &m.text,
                    ask,
                    m.key.as_deref(),
                )?;
                if !self.json {
                    ui.message(&result);
                }
                if let Command::Ask { no_wait, .. } = self.command
                    && !(self.json && no_wait)
                {
                    let value =
                        conversation::wait(&project, result["id"].as_str().unwrap(), no_wait)?;
                    show(&value, &|v| ui.answer(v, false));
                } else if self.json {
                    println!("{result}");
                }
            }
            Command::Wait { id } => {
                show(&conversation::wait(&project, id, false)?, &|v| {
                    ui.answer(v, false)
                });
            }
            Command::Chat { member } => {
                if self.json {
                    return Err(Error::new(
                        "invalid_usage",
                        "Use ask --json for scripted questions",
                    ));
                }
                ui.chat(&project, member.strip_prefix('@').unwrap_or(member))?;
            }
            Command::Thread {
                action,
                title,
                with,
            } => {
                let value = match action {
                    None => conversation::new_thread(&project, title.as_deref().unwrap(), with)?,
                    Some(ThreadAction::List) => conversation::list(&store::reader(&project)?)?,
                    Some(ThreadAction::Show { id }) => {
                        conversation::show(&project, id, !self.json && self.verbose)?
                    }
                    Some(ThreadAction::Subscribe { id, member }) => {
                        conversation::subscribe(&project, id, member, true)?
                    }
                    Some(ThreadAction::Unsubscribe { id, member }) => {
                        conversation::subscribe(&project, id, member, false)?
                    }
                };
                show(&value, &|v| ui.thread(v));
            }
            Command::Task {
                action: None,
                body_stdin,
                body_file,
                key,
                reserve,
                title,
                to,
                skill,
                workspace,
                thread,
                every_minutes,
                after,
                require_approval,
            } => {
                if key.is_some() || *reserve {
                    return Err(Error::new(
                        "member_required",
                        "Task keys and --reserve require an active member attempt",
                    ));
                }
                let options = store::Intake {
                    workspace: workspace.as_deref(),
                    body: input(*body_stdin, body_file.as_ref(), "body")?,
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
                    println!("{}", json!(task));
                } else {
                    let stopped =
                        supervisor::status(&project).is_ok_and(|s| s["supervisor"] == "stopped");
                    ui.queued(&task, stopped);
                }
            }
            Command::Task {
                action: Some(action),
                ..
            } => match action {
                TaskAction::Replace { .. } | TaskAction::Accept { .. } => {
                    return Err(Error::new(
                        "member_required",
                        "Requires the active delegating parent",
                    ));
                }
                TaskAction::List => {
                    let mut tasks = supervisor::backlog(&project)?;
                    if self.json {
                        for task in &mut tasks {
                            task.body = None;
                        }
                        println!("{}", json!({"project_id":project.id,"tasks":tasks}));
                    } else {
                        ui.tasks(&tasks);
                    }
                }
                TaskAction::Show { id } => {
                    let tasks = supervisor::backlog(&project)?;
                    let task = tasks
                        .iter()
                        .find(|t| t.id == *id)
                        .ok_or_else(|| Error::new("unknown_task", "Unknown task"))?;
                    let db = store::reader(&project)?;
                    let prerequisites = store::prerequisites(&db, id)?;
                    let mut detail = json!(task);
                    crate::recovery::describe(&db, &mut detail)?;
                    if self.json {
                        detail["prerequisites"] = json!(prerequisites);
                        println!("{detail}");
                    } else {
                        ui.task(
                            task,
                            &prerequisites,
                            &tasks,
                            &decisions::records(&db, Some(id), None)?,
                            &decisions::list(&db, None)?,
                        );
                        ui.recovery(&detail);
                    }
                }
                TaskAction::Unschedule { id } => show(&store::unschedule(&project, id)?, &|_| {
                    ui.receipt(&format!("Cancelled future repetitions of {id}"))
                }),
                TaskAction::Retry { id, synthesis_only } => show(
                    &store::recover(&project, id, None, false, *synthesis_only)?,
                    &|_| ui.receipt(&format!("Queued {id} for retry")),
                ),
                TaskAction::Inspect {
                    id,
                    generation,
                    reason,
                } => show(
                    &crate::recovery::inspect(&project, id, *generation, reason)?,
                    &|r| ui.record(r),
                ),
                TaskAction::Reconcile {
                    id,
                    generation,
                    confirm_stopped,
                } => show(
                    &store::recover(&project, id, Some(*generation), *confirm_stopped, false)?,
                    &|_| ui.receipt(&format!("Marked {id} generation {generation} interrupted")),
                ),
            },
            Command::Decision { action } => match action {
                Some(Decision::Request { .. }) => {
                    return Err(Error::new(
                        "member_required",
                        "Requires an active member attempt",
                    ));
                }
                None => {
                    let db = store::reader(&project)?;
                    let mut pending = decisions::list(&db, None)?;
                    if self.json {
                        println!("{}", json!({"project_id":project.id,"decisions":pending}));
                    } else {
                        for item in &mut pending {
                            decisions::add_path(&db, item)?;
                        }
                        ui.questions(&pending);
                    }
                }
                Some(Decision::Add {
                    title,
                    key,
                    reason,
                    alternative,
                    task,
                    thread,
                    supersedes,
                }) => {
                    if key.is_some() {
                        return Err(Error::new(
                            "member_required",
                            "Choice keys require an active member attempt",
                        ));
                    }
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
                    show(&result, &|v| {
                        ui.receipt(&format!("Recorded {} · {title}", v["id"].as_str().unwrap()))
                    });
                }
                Some(Decision::List { task }) => {
                    let records =
                        decisions::records(&store::reader(&project)?, task.as_deref(), None)?;
                    if self.json {
                        println!("{}", json!({"records":records}));
                    } else {
                        ui.records(&records, task.is_none());
                    }
                }
                Some(Decision::Discuss { id, comment }) => {
                    show(&decisions::discuss(&project, id, comment)?, &|_| {
                        ui.receipt(&format!("Added comment to {id}. Decision still pending."))
                    })
                }
                Some(Decision::Show { id }) => {
                    let db = store::reader(&project)?;
                    if id.starts_with('r') {
                        show(&decisions::record_show(&db, id)?, &|r| ui.record(r));
                    } else {
                        let mut d = decisions::show(&db, id)?;
                        if !self.json {
                            decisions::add_path(&db, &mut d)?;
                        }
                        show(&d, &|d| ui.question(d, true));
                    }
                }
                Some(Decision::Answer { id, answer }) => {
                    let mut d = decisions::answer(&project, id, answer)?;
                    if !self.json {
                        decisions::add_path(&store::reader(&project)?, &mut d)?;
                    }
                    show(&d, &|d| {
                        ui.receipt(&format!("Resolved {id}."));
                        ui.decision_path(d);
                    })
                }
                Some(Decision::Subscribe { after }) => {
                    return events::log(
                        &project,
                        *after,
                        true,
                        self.json,
                        true,
                        &events::Filter::default(),
                        &ui,
                    );
                }
            },
            Command::Report(options) if options.selected() => {
                let mut db = store::reader(&project)?;
                let tx = db.transaction()?;
                let owner = tx.query_row("SELECT owner FROM supervisor", [], |r| r.get(0))?;
                let live = supervisor::occupied(&project, owner)?;
                show(&options.report(&tx, None, live)?, &|v| {
                    ui.execution_report(v)
                });
            }
            Command::Report(_) => show(&store::report(&project)?, &|v| ui.report(v)),
            Command::Log {
                after,
                follow,
                filter,
            } => return events::log(&project, *after, false, self.json, *follow, filter, &ui),
            Command::Start {
                foreground: true,
                trace,
            } => {
                supervisor::run(
                    &project,
                    onboarding::authorize(&project, self.json)?,
                    *trace,
                )?;
                if self.json && std::env::var_os("NOXLET_BACKGROUND_CHILD").is_none() {
                    println!("{}", json!({"supervisor":"stopped"}));
                }
            }
            Command::Start {
                foreground: false, ..
            }
            | Command::Pause
            | Command::Resume
            | Command::Stop => {
                let state = match self.command {
                    Command::Start { trace, .. } => supervisor::start(
                        &project,
                        onboarding::authorize(&project, self.json)?,
                        trace,
                    )?,
                    Command::Pause => supervisor::control(&project, "paused")?,
                    Command::Resume => supervisor::control(&project, "running")?,
                    _ => supervisor::control(&project, "stopping")?,
                };
                show(&state, &|s| {
                    ui.receipt(&format!(
                        "Supervisor: {}",
                        s["supervisor"].as_str().unwrap()
                    ))
                });
            }
            Command::Init { upgrade: true } => {
                let upgraded = store::upgrade(&project)?;
                show(
                    &json!({"project_id":project.id,"schema":store::VERSION,"upgraded":upgraded}),
                    &|_| {
                        ui.receipt(&format!(
                            "{} · schema {}",
                            if upgraded {
                                "Queue upgraded"
                            } else {
                                "Already up to date"
                            },
                            store::VERSION
                        ))
                    },
                );
            }
            Command::Init { upgrade: false } => {
                store::initialize(&project)?;
                show(&json!({"project_id":project.id}), &|_| {
                    ui.initialized(&project)
                });
            }
            Command::Status { watch } => loop {
                use std::io::Write;
                let state = supervisor::snapshot(&project, !self.json, !self.json && self.verbose)?;
                if self.json {
                    let mut out = std::io::stdout().lock();
                    if let Err(e) = writeln!(out, "{state}").and_then(|_| out.flush()) {
                        if e.kind() == std::io::ErrorKind::BrokenPipe {
                            break;
                        }
                        return Err(e.into());
                    }
                } else {
                    let config = Project::discover(true)
                        .and_then(|p| operator::effective(&p))
                        .ok();
                    let view = Ui::new(self.verbose);
                    if *watch {
                        view.refresh();
                    }
                    view.status(&project, &state, config.as_ref());
                    std::io::stdout().flush()?;
                }
                if !watch {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            },
            Command::Worker(Worker::List) => {
                let state = supervisor::status(&project)?;
                if self.json {
                    println!(
                        "{}",
                        json!({"project_id":project.id,"workers":state["workers"]})
                    );
                } else {
                    ui.workers(state["workers"].as_array().unwrap());
                }
            }
        }
        Ok(())
    }
}
