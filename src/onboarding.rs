//! Operator-only setup. Never take trust, tool grants or executables from team files.
use crate::{Error, operator, project::Project, store, team::Tools};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    os::unix::fs::PermissionsExt,
    path::PathBuf,
};

pub fn terminal(json: bool) -> bool {
    !json && io::stdin().is_terminal() && io::stderr().is_terminal()
}

pub fn prompt(label: &str) -> Result<String, Error> {
    eprint!("{label} ");
    io::stderr().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_owned())
}

pub fn confirm(label: &str) -> Result<bool, Error> {
    Ok(matches!(
        prompt(&format!("{label} [y/N]"))?
            .to_ascii_lowercase()
            .as_str(),
        "y" | "yes"
    ))
}

fn saved(project: &Project) -> Result<Option<bool>, Error> {
    let path = project.state.join("trust");
    if !path.try_exists()?
        || path.canonicalize()?.starts_with(&project.root)
        || !path.symlink_metadata()?.is_file()
    {
        return Ok(None);
    }
    Ok(match fs::read_to_string(path)?.as_str() {
        "no-tools" => Some(false),
        "trusted" => Some(true),
        _ => None,
    })
}

pub fn save(project: &Project, grant: Option<bool>) -> Result<(), Error> {
    let path = project.state.join("trust");
    if let Some(tools) = grant {
        fs::create_dir_all(&project.state)?;
        if project.state.canonicalize()?.starts_with(&project.root) {
            return Err(Error::new(
                "untrusted_project",
                "Keep NOXLET_HOME outside the project to save trust.",
            ));
        }
        let mut file = tempfile::NamedTempFile::new_in(&project.state)?;
        file.write_all(if tools { b"trusted" } else { b"no-tools" })?;
        file.persist(path).map_err(|e| e.error)?;
    } else if path.try_exists()? {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn grant(project: &Project) -> Result<Option<bool>, Error> {
    if let Some(root) = env::var_os("NOXLET_TRUSTED_PROJECT") {
        let path = PathBuf::from(root);
        return Ok((path.is_absolute()
            && path.canonicalize().ok().as_ref() == Some(&project.root))
        .then_some(false));
    }
    saved(project)
}

fn tools_enabled(saved: bool) -> Result<bool, Error> {
    match env::var("NOXLET_PROFILE").as_deref() {
        Ok("trusted") => Ok(true),
        Ok("no-tools") => Ok(false),
        Err(env::VarError::NotPresent) => Ok(saved),
        _ => Err(Error::new("execution_denied", "Use no-tools or trusted")),
    }
}

fn requested(project: &Project) -> Vec<&str> {
    project
        .team
        .agents
        .iter()
        .filter(|(_, a)| a.tools == Tools::Project)
        .map(|(id, _)| id.as_str())
        .collect()
}

pub fn authorize(project: &Project, json: bool) -> Result<&'static str, Error> {
    let tools = if let Some(tools) = grant(project)? {
        tools_enabled(tools)?
    } else {
        // Check existing state before suggesting execution of an incompatible queue.
        if store::exists(project)? {
            store::reader(project)?;
        }
        if env::var_os("NOXLET_TRUSTED_PROJECT").is_some() {
            return Err(Error::new(
                "untrusted_project",
                "NOXLET_TRUSTED_PROJECT does not match this project. Check the path or unset it.",
            ));
        }
        if !terminal(json) {
            return Err(Error::new(
                "untrusted_project",
                format!(
                    "Review {} and run noxlet trust to allow execution.",
                    project.root.display()
                ),
            ));
        }
        let members = requested(project);
        eprintln!(
            "This project has not been trusted yet.\n  Project: {:?}\n  Team: {} members\n  Project tools requested by: {}",
            project.root,
            project.team.agents.len(),
            if members.is_empty() {
                "none".into()
            } else {
                members.join(", ")
            }
        );
        eprintln!(
            "Starting runs all eligible work and may use provider credits.\n  1. Trust this project\n  2. Trust once\n  3. Cancel"
        );
        let persist = match prompt("Choose [3]:")?.as_str() {
            "1" => true,
            "2" => false,
            _ => return Err(Error::new("cancelled", "Start cancelled. No work started.")),
        };
        let allow = if env::var_os("NOXLET_PROFILE").is_some() {
            tools_enabled(false)?
        } else {
            !members.is_empty()
                && confirm("Allow project tools to read, edit and run commands as your user?")?
        };
        if persist {
            save(
                project,
                Some(allow && env::var_os("NOXLET_PROFILE").is_none()),
            )?;
        }
        allow
    };
    Ok(if tools { "trusted" } else { "no-tools" })
}

pub fn executable(project: &Project, claude: bool) -> Result<PathBuf, Error> {
    let (var, name) = if claude {
        ("NOXLET_CLAUDE_CODE", "claude")
    } else {
        ("NOXLET_OPENCODE", "opencode")
    };
    let usable = |path: PathBuf| {
        if !path.is_absolute() {
            return None;
        }
        let path = path.canonicalize().ok()?;
        let meta = path.metadata().ok()?;
        (meta.is_file() && meta.permissions().mode() & 0o111 != 0).then_some(path)
    };
    let found = match env::var_os(var) {
        Some(path) => usable(path.into()),
        None => env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .filter_map(|dir| usable(dir.join(name)))
            .find(|path| !path.starts_with(&project.root)),
    };
    found.ok_or_else(|| Error::new("missing_executable",
        format!("Install {name} on PATH outside this project or set {var} to its absolute executable path."),
    ))
}

pub fn doctor(project: &Project) -> Result<Value, Error> {
    let settings = operator::effective(project)?;
    let team = settings["team"].as_object().unwrap();
    let missing = team
        .iter()
        .filter(|(_, a)| a["model"].is_null())
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    let mut adapters = serde_json::Map::new();
    for member in project.team.agents.values() {
        adapters
            .entry(&member.adapter)
            .or_insert_with(|| json!(executable(project, member.adapter == "claude-code").ok()));
    }
    let permission = grant(project)?;
    let project_tools = tools_enabled(permission.unwrap_or(false))? && permission.is_some();
    let user = crate::connection::load(project)?;
    let active = user.as_ref().filter(|c| c.applies(project, &settings));
    let home = active.map_or_else(
        || project.state.join("worker-home"),
        |c| c.worker_home(project),
    );
    Ok(
        json!({"project":project.root,"members":team.len(),"trusted":permission.is_some(),
        "project_tools":project_tools,"requested_by":requested(project),
        "adapters":adapters,"missing_models":missing,"authentication":"unknown",
        "user_model":user.as_ref().map(|c|&c.model),"user_connection":active.is_some(),
        "worker_home":home}),
    )
}

#[derive(clap::Args)]
pub struct Setup {
    /// Set a fallback model, e.g. provider/model.
    #[arg(long)]
    model: Option<String>,
    /// Sign in separately with OpenCode in a terminal.
    #[arg(long)]
    login: Option<String>,
    /// Set the user default for projects sharing this Noxlet home.
    #[arg(long)]
    user: bool,
    /// Copy the selected provider's saved OpenCode login for trusted projects.
    #[arg(long, requires_all=["user","model"], conflicts_with="login")]
    reuse: bool,
    /// Forget the user default and its reusable connection.
    #[arg(long,requires="user",conflicts_with_all=["model","login","reuse"])]
    reset: bool,
}

pub fn setup(project: &Project, options: &Setup, json: bool) -> Result<(), Error> {
    let model = options.model.as_deref();
    let login = options.login.as_deref();
    let interactive = terminal(json);
    if options.reset {
        return crate::connection::reset(project);
    }
    if login.is_some() && !interactive {
        return Err(Error::new(
            "terminal_required",
            "Run noxlet setup --login PROVIDER in a terminal without --json.",
        ));
    }
    if !project
        .team
        .agents
        .values()
        .any(|a| a.adapter == "opencode")
    {
        return Err(Error::new(
            "invalid_route",
            "Setup configures OpenCode. Configure Claude Code in a team profile. Run noxlet doctor.",
        ));
    }
    if options.user || (interactive && model.is_none() && login.is_none()) {
        if model.is_some() || login.is_some() || !interactive {
            return crate::connection::save(
                project,
                model.ok_or_else(|| {
                    Error::new("missing_model", "Use setup --user --model provider/model")
                })?,
                options.reuse,
                login,
            );
        }
        let exe = executable(project, false)?;
        eprintln!(
            "OpenCode · {exe:?}\n  1. Use an existing OpenCode connection for trusted projects\n  2. Sign in separately for trusted projects\n  3. Set a user model without copying a login"
        );
        if !options.user {
            eprintln!("  4. Configure this project only");
        }
        eprintln!("  5. Skip");
        match prompt("Choose [5]:")?.as_str() {
            "1" => return crate::connection::choose(project, &exe),
            mode @ ("2" | "3") => {
                let selected = prompt("Default model (provider/model):")?;
                let provider = selected.split('/').next().unwrap();
                return crate::connection::save(
                    project,
                    &selected,
                    false,
                    (mode == "2").then_some(provider),
                );
            }
            "4" if !options.user => (),
            _ => return Ok(()),
        }
    }
    let mut selected = model.map(str::to_owned);
    if interactive && model.is_none() && login.is_none() {
        selected = Some(prompt("OpenCode model (provider/model):")?);
    }
    if let Some(model) = &selected {
        operator::config(
            project,
            Some(&operator::Config::Set {
                member: None,
                model: Some(model.clone()),
                workers: None,
            }),
        )?;
    }
    if !interactive {
        return Ok(());
    }
    let home = project.state.join("worker-home");
    eprintln!("Workers use a separate login in {home:?}.");
    let exe = executable(project, false)?;
    let provider = if let Some(provider) = login {
        provider.to_owned()
    } else {
        if !confirm("Sign in to an OpenCode provider now?")? {
            return Ok(());
        }
        if let Some((id, _)) = selected.as_deref().and_then(|s| s.split_once('/')) {
            id.to_owned()
        } else {
            prompt("Provider ID:")?
        }
    };
    if provider.is_empty()
        || provider.starts_with('-')
        || provider.contains(['/', ' '])
        || provider.contains(char::is_control)
    {
        return Err(Error::new(
            "invalid_route",
            "Expected a provider ID, e.g. the part before / in provider/model.",
        ));
    }
    if grant(project)?.is_none()
        && !confirm(&format!(
            "Allow {exe:?} to sign in to {provider:?} for {:?} once?",
            project.root
        ))?
    {
        return Ok(());
    }
    sign_in(&exe, &home, &provider)?;
    fs::write(project.state.join("local-login"), &provider)?;
    Ok(())
}

pub fn sign_in(exe: &std::path::Path, home: &std::path::Path, provider: &str) -> Result<(), Error> {
    fs::create_dir_all(home)?;
    let status = std::process::Command::new(exe)
        .current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("PATH", crate::worker::WORKER_PATH)
        .env("TERM", env::var_os("TERM").unwrap_or_default())
        .args(["auth", "login", "--standalone", provider])
        .status()?;
    if !status.success() {
        return Err(Error::new(
            "login_failed",
            "OpenCode login did not finish. Run noxlet setup to try again.",
        ));
    }
    Ok(())
}
