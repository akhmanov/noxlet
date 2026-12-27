use clap::{Parser, Subcommand};
use serde_json::json;

use crate::{Error, decisions, events, missions, project::Project, store, supervisor};

#[derive(Parser)]
#[command(version, about, arg_required_else_help = true)]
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
    /// Inspect local engineering checks, reviews and delivery commits.
    Report,
    /// List or add local goals.
    Goals {
        #[command(subcommand)]
        action: Option<missions::Goal>,
    },
    /// Inspect or authorize bounded discovery in lead mode.
    Missions {
        #[command(subcommand)]
        action: Option<missions::Mission>,
    },
    /// Supervise one local worker in the foreground.
    Run,
    /// Start a background supervisor and wait for recovery.
    Start,
    /// Prevent new admissions without stopping the current run.
    Pause,
    /// Resume admission of queued tasks.
    Resume,
    /// Drain the active run and stop the supervisor.
    Stop,
    /// List local tasks in queue order or add a task.
    Backlog {
        #[command(subcommand)]
        action: Option<Backlog>,
    },
    /// Inspect project workers.
    #[command(subcommand)]
    Worker(Worker),
    /// Follow committed project events.
    Events {
        #[arg(long, required = true)]
        follow: bool,
        #[arg(long)]
        after: Option<i64>,
    },
    /// Inspect human decisions or follow their events.
    Decisions {
        #[command(subcommand)]
        action: Option<Decision>,
    },
}

#[derive(Subcommand)]
enum Decision {
    /// Append a comment without resolving the question.
    Discuss { id: String, comment: String },
    /// Inspect a pending or historical question.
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
enum Backlog {
    /// Queue a local analysis task.
    Add {
        title: String,
        /// Pin a named analysis or development workflow from noxlet.toml.
        #[arg(long)]
        workflow: Option<String>,
    },
}

#[derive(Subcommand)]
enum Worker {
    /// List active workers.
    List,
}

impl Cli {
    pub fn run(&self) -> Result<(), Error> {
        let project = match self.command {
            Command::Init => Project::init()?,
            _ => Project::discover()?,
        };
        match &self.command {
            Command::Report => {
                let report = crate::engineering::report(&project)?;
                if self.json {
                    println!("{report}");
                } else {
                    for task in records(&report, "tasks") {
                        println!(
                            "{}  {}  {}",
                            task["id"].as_str().unwrap(),
                            task["state"].as_str().unwrap(),
                            task["title"].as_str().unwrap()
                        );
                        for key in [
                            "base", "worktree", "tree", "review", "feedback", "delivery", "branch",
                            "commit", "error",
                        ] {
                            if let Some(value) = task[key].as_str() {
                                println!("  {key}: {value}");
                            }
                        }
                        for check in task["checks"].as_array().unwrap() {
                            println!(
                                "  {}: exit {}",
                                check["command"].as_str().unwrap(),
                                check["exit"]
                            );
                        }
                    }
                }
            }
            Command::Goals { action } => {
                let result = missions::goals(&project, action.as_ref())?;
                if self.json {
                    println!("{result}");
                } else {
                    for goal in records(&result, "goals") {
                        println!(
                            "{}  {}\n  Criteria: {}",
                            goal["id"].as_str().unwrap(),
                            goal["title"].as_str().unwrap(),
                            goal["criteria"].as_str().unwrap()
                        );
                    }
                }
            }
            Command::Missions { action } => {
                let result = missions::missions(&project, action.as_ref())?;
                if self.json {
                    println!("{result}");
                } else {
                    for m in records(&result, "missions") {
                        let state = if m["enabled"] == false {
                            "disabled"
                        } else if m["ready"] == true {
                            "ready"
                        } else {
                            m["last_result"].as_str().unwrap()
                        };
                        println!(
                            "{}  {}  {}  {}  remaining: {}",
                            m["id"].as_str().unwrap(),
                            m["goal_id"].as_str().unwrap(),
                            m["workflow"].as_str().unwrap(),
                            state,
                            m["remaining"]
                        );
                        if let Some(reason) = m["reason"].as_str() {
                            println!("  {reason}");
                        }
                    }
                }
            }
            Command::Decisions {
                action: Some(Decision::Discuss { id, comment }),
            } => {
                let result = decisions::discuss(&project, id, comment)?;
                if self.json {
                    println!("{result}");
                } else {
                    println!("Added comment to {id}. Decision still pending.");
                }
            }
            Command::Events { after, .. } => {
                return events::follow(&project, *after, false, self.json);
            }
            Command::Decisions {
                action: Some(Decision::Subscribe { after }),
            } => return events::follow(&project, *after, true, self.json),
            Command::Decisions { action: None } => {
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
            Command::Decisions {
                action: Some(Decision::Show { id }),
            } => {
                let d = decisions::show(&store::reader(&project)?, id)?;
                if self.json {
                    println!("{d}");
                } else {
                    println!("{d:#}");
                }
            }
            Command::Decisions {
                action: Some(Decision::Answer { id, answer }),
            } => {
                let d = decisions::answer(&project, id, answer)?;
                if self.json {
                    println!("{d}");
                } else {
                    println!("Resolved {id}.");
                }
            }
            Command::Run => {
                supervisor::run(&project)?;
                if self.json && std::env::var_os("NOXLET_BACKGROUND_CHILD").is_none() {
                    println!("{}", json!({"supervisor":"stopped"}));
                }
            }
            Command::Start | Command::Pause | Command::Resume | Command::Stop => {
                let state = match self.command {
                    Command::Start => supervisor::start(&project)?,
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
                        state["tasks"],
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
                    let lead = &state["lead"];
                    if lead["enabled"] == true || lead["state"] == "needs_reconciliation" {
                        println!(
                            "Lead round {}: {} {} {} {}",
                            lead["round"],
                            lead["state"].as_str().unwrap(),
                            lead["task_id"].as_str().unwrap_or_default(),
                            lead["role"].as_str().unwrap_or_default(),
                            lead["reason"].as_str().unwrap_or_default()
                        );
                    }
                }
            }
            Command::Backlog {
                action: Some(Backlog::Add { title, workflow }),
            } => {
                let task = store::enqueue(&project, title, workflow.as_deref())?;
                if self.json {
                    println!("{}", json!(task));
                } else {
                    println!("Queued {}: {}", task.id, task.title);
                }
            }
            Command::Backlog { action: None } => {
                let tasks = supervisor::backlog(&project)?;
                if self.json {
                    println!("{}", json!({"project_id": project.id, "tasks": tasks}));
                } else if tasks.is_empty() {
                    println!("No tasks.");
                } else {
                    println!("ID\tSTATE\tTITLE");
                    for task in tasks {
                        println!("{}\t{}\t{}", task.id, task.state, task.title);
                        if let Some(mission) = task.mission_id {
                            println!("  Mission: {mission}");
                        }
                        if let Some(flow) = task.workflow {
                            println!(
                                "  {}: {} (rework {}/{})",
                                flow.name,
                                flow.step.name(),
                                flow.reworks,
                                flow.max_rework
                            );
                            if let Some(feedback) = flow.feedback {
                                println!("  Feedback: {feedback}");
                            }
                            if let Some(review) = flow.review {
                                println!("  Review: {review}");
                            }
                        }
                        if let Some(detail) = task.evidence.or(task.error) {
                            println!("  {detail}");
                        }
                    }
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
                        if worker["role"] == "lead" {
                            println!("Lead round {} (PID {})", worker["round"], worker["pid"]);
                            continue;
                        }
                        println!(
                            "{} {} attempt {} (PID {})",
                            worker["role"].as_str().unwrap(),
                            worker["task_id"].as_str().unwrap(),
                            worker["generation"],
                            worker["pid"]
                        );
                    }
                }
            }
        }
        Ok(())
    }
}

fn records<'a>(result: &'a serde_json::Value, key: &str) -> &'a [serde_json::Value] {
    match result[key].as_array() {
        Some(rows) => {
            if rows.is_empty() {
                println!("No {key}.");
            }
            rows
        }
        None => std::slice::from_ref(result),
    }
}
