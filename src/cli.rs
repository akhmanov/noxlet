use clap::{Parser, Subcommand};
use serde_json::json;

use crate::{Error, decisions, events, goals, operator, project::Project, store, supervisor};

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
    /// Show the project's coordinator and named team.
    Agents,
    /// Queue a task, optionally choosing an agent, a role template or a workflow.
    Task {
        title: String,
        #[arg(long,conflicts_with_all=["role","workflow"])]
        agent: Option<String>,
        #[arg(long, conflicts_with = "workflow")]
        role: Option<String>,
        #[arg(long)]
        workflow: Option<String>,
    },
    /// List or inspect YAML roles.
    Roles {
        #[command(subcommand)]
        action: Option<operator::Roles>,
    },
    /// List or inspect project workflows.
    Workflows {
        #[command(subcommand)]
        action: Option<operator::Workflows>,
    },
    /// Inspect or save model and concurrency preferences.
    Config {
        #[command(subcommand)]
        action: Option<operator::Config>,
    },
    /// Leave guidance for a task ID or the next lead round.
    Message { target: String, text: String },
    /// Read guidance history for a task ID or lead.
    Messages { target: String },
    /// Inspect task results and resource usage.
    Report,
    /// Confirm termination of a lost coordinator round while stopped.
    ReconcileLead {
        round: i64,
        #[arg(long)]
        confirm_stopped: bool,
    },
    /// List or add local goals.
    Goals {
        #[command(subcommand)]
        action: Option<goals::Goal>,
    },
    /// Supervise project workers in the foreground.
    Run,
    /// Start a background supervisor and wait for recovery.
    Start,
    /// Prevent new assignments without stopping active runs.
    Pause,
    /// Resume admission of queued tasks.
    Resume,
    /// Drain the active run and stop the supervisor.
    Stop,
    /// Inspect or recover queued work.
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
    /// Restart a failed or interrupted task in a fresh attempt.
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
        let project = match self.command {
            Command::Init => Project::init()?,
            _ => Project::discover()?,
        };
        match &self.command {
            Command::Agents => {
                let team = &project.team;
                if self.json {
                    println!("{}", json!(team));
                } else {
                    for (id, a) in std::iter::once(("leader", &team.leader))
                        .chain(team.agents.iter().map(|(id, a)| (id.as_str(), a)))
                    {
                        println!(
                            "{id}  {}  {}  {}",
                            a.role,
                            a.model.as_deref().unwrap_or("default"),
                            json!(a.session).as_str().unwrap()
                        );
                    }
                }
            }
            Command::Roles { action } => {
                let result = operator::roles(&project, action.as_ref())?;
                if self.json {
                    println!("{result}");
                } else if let Some(text) = result["instructions"].as_str() {
                    println!("{}\n{text}", result["name"].as_str().unwrap());
                } else {
                    for role in records(&result, "roles") {
                        println!("{}", role["name"].as_str().unwrap());
                    }
                }
            }
            Command::Workflows { action } => {
                let result = operator::workflows(&project, action.as_ref())?;
                if self.json {
                    println!("{result}");
                } else {
                    for flow in records(&result, "workflows") {
                        let name = flow["name"].as_str().unwrap();
                        let steps = flow["steps"].as_array().unwrap();
                        println!(
                            "{name}  {}",
                            steps
                                .iter()
                                .map(|s| s.as_str().unwrap())
                                .collect::<Vec<_>>()
                                .join(" → ")
                        );
                    }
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
                    for (name, row) in std::iter::once(("Default", &result)).chain(
                        result["roles"]
                            .as_object()
                            .unwrap()
                            .iter()
                            .map(|(name, v)| (name.as_str(), v)),
                    ) {
                        println!(
                            "{name}  model: {}  workers: {}",
                            row["model"].as_str().unwrap_or("—"),
                            row["workers"]
                                .as_u64()
                                .map_or_else(|| "—".to_owned(), |v| v.to_string())
                        );
                    }
                }
            }
            Command::Message { target, text } => {
                let result = operator::messages(&project, target, Some(text))?;
                if self.json {
                    println!("{result}");
                } else {
                    println!(
                        "Saved guidance #{} for {target}. Applies to future runs only.",
                        result["id"]
                    );
                }
            }
            Command::Messages { target } => {
                let result = operator::messages(&project, target, None)?;
                if self.json {
                    println!("{result}");
                } else {
                    for m in records(&result, "messages") {
                        let state = if m["current"] == false {
                            "superseded"
                        } else if m["round"].is_number() || m["generation"].is_number() {
                            "captured"
                        } else {
                            "not captured"
                        };
                        println!("#{} [{state}] {}", m["id"], m["text"].as_str().unwrap());
                    }
                }
            }
            Command::Task {
                title,
                role,
                workflow,
                agent,
            } => {
                let task = store::enqueue(
                    &project,
                    title,
                    workflow.as_deref(),
                    role.as_deref(),
                    agent.as_deref(),
                )?;
                if self.json {
                    println!("{}", json!(task));
                } else {
                    println!("Queued {}: {}", task.id, task.title);
                }
            }
            Command::ReconcileLead {
                round,
                confirm_stopped,
            } => {
                let result = store::reconcile_lead(&project, *round, *confirm_stopped)?;
                if self.json {
                    println!("{result}");
                } else {
                    println!("Released lead round {round}.");
                }
            }
            Command::Backlog {
                action: Some(Backlog::Retry { id }),
            } => {
                let value = store::recover(&project, id, None, false)?;
                if self.json {
                    println!("{value}");
                } else {
                    println!("Queued {id} for retry.");
                }
            }
            Command::Backlog {
                action:
                    Some(Backlog::Reconcile {
                        id,
                        generation,
                        confirm_stopped,
                    }),
            } => {
                let value = store::recover(&project, id, Some(*generation), *confirm_stopped)?;
                if self.json {
                    println!("{value}");
                } else {
                    println!("{id}: {}", value["state"].as_str().unwrap());
                }
            }
            Command::Report => {
                let report = store::report(&project)?;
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
                            "goal_id",
                            "acceptance",
                            "workflow",
                            "step",
                            "result",
                            "error",
                        ] {
                            if let Some(value) = task[key].as_str() {
                                println!("  {key}: {value}");
                            }
                        }
                    }
                    for usage in report["usage"].as_array().unwrap() {
                        let number = |key: &str| {
                            if usage[key].is_null() {
                                "unknown".to_owned()
                            } else {
                                usage[key].to_string()
                            }
                        };
                        println!(
                            "{} ({})  {} runs, {} ms, tokens in/out: {}/{}, reported cost: {}",
                            usage["role"].as_str().unwrap(),
                            usage["model"].as_str().unwrap(),
                            usage["runs"],
                            usage["elapsed_ms"],
                            number("input_tokens"),
                            number("output_tokens"),
                            number("cost")
                        );
                    }
                }
            }
            Command::Goals { action } => {
                let result = goals::goals(&project, action.as_ref())?;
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
                        if let Some(state) = goal["state"].as_str() {
                            println!(
                                "  {state} · {} · priority {}",
                                goal["autonomy"].as_str().unwrap(),
                                goal["priority"]
                            );
                            if let Some(plan) = goal["plan"].as_array() {
                                for (i, item) in plan.iter().enumerate() {
                                    println!(
                                        "  {}. {} — {}",
                                        i + 1,
                                        item["title"].as_str().unwrap_or_default(),
                                        item["agent"]
                                            .as_str()
                                            .or_else(|| item["role"].as_str())
                                            .unwrap_or("workflow or temporary agent")
                                    );
                                }
                            }
                            if let Some(summary) = goal["assessment"].as_str() {
                                println!("  {summary}");
                            }
                            if let Some(action) = match state {
                                "plan_pending" | "task_pending" => Some("approve"),
                                "result_pending" => Some("accept"),
                                _ => None,
                            } {
                                println!(
                                    "  Next: noxlet goals {action} {}",
                                    goal["id"].as_str().unwrap()
                                );
                            }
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
                    println!("Edit noxlet.yaml, then run `noxlet agents` to inspect the team.");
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
                    if lead["round"] != 0 {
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
                        if let Some(id) = task.goal_id {
                            println!("  Goal: {id}");
                        }
                        if !task.blocked_by.is_empty() {
                            println!("  Blocked by: {}", task.blocked_by.join(", "));
                        }
                        if let Some(flow) = task.workflow {
                            println!("  Agent: {}", flow.step);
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
                            println!(
                                "Lead round {}  {} (PID {})",
                                worker["round"],
                                worker["model"].as_str().unwrap_or_default(),
                                worker["pid"]
                            );
                            continue;
                        }
                        println!(
                            "{} {} attempt {} (PID {})  {}  {}",
                            worker["role"].as_str().unwrap(),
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
