use clap::{Parser, Subcommand};
use serde_json::json;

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
    /// Print the offline Markdown guide for an external operator or AI agent.
    Guide,
    /// Initialize a project in the current directory.
    Init,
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
            Command::Guide => {
                const GUIDE: &str = include_str!("../docs/operator-guide.md");
                if self.json {
                    println!("{}", json!({"guide": GUIDE}));
                } else {
                    print!("{GUIDE}");
                }
                return Ok(());
            }
            Command::Init => Project::init()?,
            Command::Stop
            | Command::Untrust
            | Command::Wait { .. }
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
        let ui = Ui::new(self.verbose);
        let show = |value: &serde_json::Value, render: &dyn Fn(&serde_json::Value)| {
            if self.json {
                println!("{value}");
            } else {
                render(value);
            }
        };
        match &self.command {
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
                    Some(ThreadAction::Show { id }) => conversation::show(&project, id)?,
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
                TaskAction::List => {
                    let tasks = supervisor::backlog(&project)?;
                    if self.json {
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
                    if self.json {
                        println!("{}", json!(task));
                    } else {
                        let db = store::reader(&project)?;
                        ui.task(
                            task,
                            &tasks,
                            &decisions::records(&db, Some(id), None)?,
                            &decisions::list(&db, None)?,
                        );
                    }
                }
                TaskAction::Unschedule { id } => show(&store::unschedule(&project, id)?, &|_| {
                    ui.receipt(&format!("Cancelled future repetitions of {id}"))
                }),
                TaskAction::Retry { id } => {
                    show(&store::recover(&project, id, None, false)?, &|_| {
                        ui.receipt(&format!("Queued {id} for retry"))
                    })
                }
                TaskAction::Reconcile {
                    id,
                    generation,
                    confirm_stopped,
                } => show(
                    &store::recover(&project, id, Some(*generation), *confirm_stopped)?,
                    &|_| ui.receipt(&format!("Marked {id} generation {generation} interrupted")),
                ),
            },
            Command::Decision { action } => match action {
                None => {
                    let pending = decisions::list(&store::reader(&project)?, None)?;
                    if self.json {
                        println!("{}", json!({"project_id":project.id,"decisions":pending}));
                    } else {
                        ui.questions(&pending);
                    }
                }
                Some(Decision::Add {
                    title,
                    reason,
                    alternative,
                    task,
                    thread,
                    supersedes,
                }) => {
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
                        ui.records(&records);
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
                        show(&decisions::show(&db, id)?, &|d| ui.question(d, true));
                    }
                }
                Some(Decision::Answer { id, answer }) => {
                    show(&decisions::answer(&project, id, answer)?, &|_| {
                        ui.receipt(&format!("Resolved {id}."))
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
            Command::Report => show(&store::report(&project)?, &|v| ui.report(v)),
            Command::Log {
                after,
                follow,
                filter,
            } => return events::log(&project, *after, false, self.json, *follow, filter, &ui),
            Command::Start { foreground: true } => {
                supervisor::run(&project, onboarding::authorize(&project, self.json)?)?;
                if self.json && std::env::var_os("NOXLET_BACKGROUND_CHILD").is_none() {
                    println!("{}", json!({"supervisor":"stopped"}));
                }
            }
            Command::Start { foreground: false }
            | Command::Pause
            | Command::Resume
            | Command::Stop => {
                let state = match self.command {
                    Command::Start { .. } => {
                        supervisor::start(&project, onboarding::authorize(&project, self.json)?)?
                    }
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
            Command::Init => {
                store::initialize(&project)?;
                show(&json!({"project_id":project.id}), &|_| {
                    ui.initialized(&project)
                });
            }
            Command::Status => {
                let state = supervisor::snapshot(&project, !self.json)?;
                if self.json {
                    println!("{state}");
                } else {
                    let config = Project::discover(true)
                        .and_then(|p| operator::effective(&p))
                        .ok();
                    ui.status(&project, &state, config.as_ref());
                }
            }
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
