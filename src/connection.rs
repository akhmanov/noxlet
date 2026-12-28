//! One operator-selected OpenCode connection. Only OpenCode interprets auth data.
use crate::{Error, onboarding, operator, project::Project, worker};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

const DEFAULT: &str = "opencode-default.json";
const CONFIG: &str = ".config/opencode/opencode.json";

#[derive(Serialize, Deserialize)]
pub struct DefaultModel {
    pub model: String,
    connection: Option<String>,
    executable: Option<PathBuf>,
}

fn failed() -> Error {
    Error::new(
        "connection_failed",
        "OpenCode could not transfer this provider. Check the saved login or choose a separate sign-in with noxlet setup.",
    )
}

fn provider(model: &str) -> Result<&str, Error> {
    let id = model.split('/').next().unwrap();
    if !operator::valid_model(model)
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    {
        return Err(Error::new("invalid_route", "Expected provider/model"));
    }
    Ok(id)
}

fn outside(project: &Project, path: &Path) -> Result<(), Error> {
    if path.canonicalize()?.starts_with(&project.root) {
        return Err(Error::new(
            "invalid_home",
            "Choose a NOXLET_HOME and OpenCode executable outside the project for user setup.",
        ));
    }
    Ok(())
}

pub fn load(project: &Project) -> Result<Option<DefaultModel>, Error> {
    let path = project.home.join(DEFAULT);
    if !path.try_exists()? || path.canonicalize()?.starts_with(&project.root) {
        return Ok(None);
    }
    let value: DefaultModel = serde_json::from_slice(&fs::read(path)?).map_err(|_| failed())?;
    provider(&value.model)?;
    if let Some(id) = &value.connection
        && (!id.starts_with("connection-")
            || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    {
        return Err(failed());
    }
    Ok(Some(value))
}

pub fn reset(project: &Project) -> Result<(), Error> {
    let path = project.home.join(DEFAULT);
    if !path.try_exists()? {
        return Ok(());
    }
    outside(project, &project.home)?;
    let old = load(project).ok().flatten();
    fs::remove_file(path)?;
    if let Some(id) = old.and_then(|v| v.connection) {
        remove_source(project, &id)?;
    }
    Ok(())
}

fn remove_source(project: &Project, id: &str) -> Result<(), Error> {
    let source = project.home.join(id);
    if source.try_exists()? {
        fs::remove_dir_all(source)?;
    }
    Ok(())
}

fn command(exe: &Path, home: &Path) -> Command {
    let mut cmd = Command::new(exe);
    cmd.env_clear()
        .env("HOME", home)
        .env("PATH", worker::WORKER_PATH)
        .env("TERM", "dumb")
        .current_dir(home)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    cmd
}

// Drain concurrently and suppress any diagnostic or payload from the adapter.
async fn invoke(mut command: Command, input: Option<Vec<u8>>) -> Result<Vec<u8>, Error> {
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.spawn().map_err(|_| failed())?;
    let mut stdin = child.stdin.take();
    let stdout = child.stdout.take().unwrap();
    let (status, bytes, written) = timeout(Duration::from_secs(8), async {
        tokio::join!(
            child.wait(),
            worker::drain(stdout, 1024 * 1024),
            async move {
                if let Some(bytes) = input {
                    stdin.as_mut().unwrap().write_all(&bytes).await?;
                }
                Ok::<_, std::io::Error>(())
            }
        )
    })
    .await
    .map_err(|_| failed())?;
    if !status.is_ok_and(|s| s.success()) || written.is_err() {
        return Err(failed());
    }
    bytes.ok_or_else(failed)
}

async fn transfer(exe: &Path, from: &Path, to: &Path, id: &str) -> Result<(), Error> {
    let mut export = command(exe, from);
    export.args(["auth", "export", "--standalone", id]);
    let payload = invoke(export, None).await?;
    #[derive(Deserialize)]
    struct Account {
        #[serde(rename = "integrationID")]
        provider: String,
    }
    let accounts: Vec<Account> = serde_json::from_slice(&payload).map_err(|_| failed())?;
    if accounts.is_empty() || accounts.iter().any(|a| a.provider != id) {
        return Err(failed());
    }
    let mut import = command(exe, to);
    import.args(["auth", "import", "--standalone"]);
    invoke(import, Some(payload)).await?;
    Ok(())
}

fn runtime() -> Result<tokio::runtime::Runtime, Error> {
    Ok(tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?)
}

fn personal(project: &Project) -> Result<PathBuf, Error> {
    let home = env::home_dir().ok_or_else(failed)?;
    outside(project, &home)?;
    Ok(home)
}

pub fn choose(project: &Project, exe: &Path) -> Result<(), Error> {
    outside(project, exe)?;
    let home = personal(project)?;
    let mut cmd = command(exe, &home);
    cmd.args(["models", "--standalone"]);
    let listing = runtime()?.block_on(invoke(cmd, None)).map_err(|_| {
        Error::new("catalog_failed", "Cannot list OpenCode models. Run noxlet setup --user --model provider/model to set a model manually.")
    })?;
    let text = String::from_utf8(listing).map_err(|_| failed())?;
    let mut models = text
        .lines()
        .filter(|s| provider(s).is_ok())
        .collect::<Vec<_>>();
    if models.is_empty() {
        return Err(Error::new(
            "missing_model",
            "No available models. Choose a separate sign-in in noxlet setup.",
        ));
    }
    let providers = models
        .iter()
        .map(|m| m.split_once('/').unwrap().0)
        .collect::<std::collections::BTreeSet<_>>();
    if providers.len() > 1 {
        let names = providers.into_iter().collect::<Vec<_>>();
        eprintln!("Available OpenCode providers (login not verified)");
        let Some(id) = pick(&names, "Provider")? else {
            return Ok(());
        };
        models.retain(|m| m.split_once('/').unwrap().0 == id);
    }
    eprintln!("Available OpenCode models (login not verified)");
    let Some(model) = pick(&models, "Model")? else {
        return Ok(());
    };
    let id = provider(model)?;
    if onboarding::confirm(&format!(
        "Copy saved {id} accounts with {exe:?} and use {model} as your default for trusted projects?"
    ))? {
        save(project, model, true, None)?;
    }
    Ok(())
}

fn pick<'a>(models: &[&'a str], label: &str) -> Result<Option<&'a str>, Error> {
    for (i, model) in models.iter().enumerate() {
        eprintln!("  {}. {model}", i + 1);
    }
    let answer = onboarding::prompt(&format!("{label} number or ID (Enter to skip):"))?;
    if answer.is_empty() {
        return Ok(None);
    }
    let model = answer
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .and_then(|n| models.get(n).copied())
        .or_else(|| models.iter().copied().find(|m| *m == answer))
        .ok_or_else(|| Error::new("invalid_route", "Choose a listed number or ID."))?;
    Ok(Some(model))
}

// A custom OpenAI-compatible provider needs its endpoint and model identifiers.
// Do not copy arbitrary options, headers, plugins, credentials or file references.
fn custom_config(home: &Path, dest: &Path, id: &str) -> Result<(), Error> {
    let path = home.join(CONFIG);
    if !path.try_exists()? {
        return Ok(());
    }
    let raw: Value = serde_json::from_slice(&fs::read(path)?).map_err(|_| {
        Error::new(
            "invalid_config",
            "Cannot read OpenCode JSON. Use a project-only login for custom JSONC settings.",
        )
    })?;
    let p = &raw["provider"][id];
    if p.is_null() {
        return Ok(());
    }
    let Some(url) = p["options"]["baseURL"].as_str() else {
        return Ok(());
    };
    if p["npm"] != "@ai-sdk/openai-compatible"
        || !url.starts_with("https://")
        || url.contains(['@', '?', '#', '{', '}'])
        || url.contains(char::is_whitespace)
    {
        return Err(Error::new(
            "unsupported_provider",
            "Use project-only setup for this custom OpenCode provider.",
        ));
    }
    let mut models = json!({});
    for (name, model) in p["models"].as_object().ok_or_else(failed)? {
        if name.contains(['{', '}']) || name.contains(char::is_control) {
            continue;
        }
        let mut clean = json!({"name":name});
        for key in ["reasoning", "tool_call"] {
            if let Some(v) = model[key].as_bool() {
                clean[key] = json!(v);
            }
        }
        for key in ["context", "input", "output"] {
            if let Some(v) = model["limit"][key].as_u64() {
                clean["limit"][key] = json!(v);
            }
        }
        if let Some(variants) = model["variants"].as_object() {
            for (variant, settings) in variants {
                if let Some(effort) = settings["reasoningEffort"].as_str()
                    && matches!(
                        effort,
                        "none" | "minimal" | "low" | "medium" | "high" | "xhigh"
                    )
                    && variant == effort
                {
                    clean["variants"][variant] = json!({"reasoningEffort":effort});
                }
            }
        }
        models[name] = clean;
    }
    let config = json!({"provider":{(id):{"npm":"@ai-sdk/openai-compatible","options":{"baseURL":url},"models":models}}});
    let out = dest.join(CONFIG);
    fs::create_dir_all(out.parent().unwrap())?;
    fs::write(out, config.to_string())?;
    Ok(())
}

pub fn save(project: &Project, model: &str, reuse: bool, login: Option<&str>) -> Result<(), Error> {
    let id = provider(model)?;
    if login.is_some_and(|p| p != id) {
        return Err(Error::new(
            "invalid_route",
            "Login provider must match the model.",
        ));
    }
    fs::create_dir_all(&project.home)?;
    outside(project, &project.home)?;
    let old = load(project)?;
    let mut setting = DefaultModel {
        model: model.to_owned(),
        connection: None,
        executable: None,
    };
    let mut stage = None;
    if reuse || login.is_some() {
        let exe = onboarding::executable(project, false)?;
        outside(project, &exe)?;
        let dir = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .prefix("connection-")
            .tempdir_in(&project.home)?;
        if reuse {
            let home = personal(project)?;
            custom_config(&home, dir.path(), id)?;
            runtime()?.block_on(transfer(&exe, &home, dir.path(), id))?;
        } else {
            onboarding::sign_in(&exe, dir.path(), id)?;
        }
        setting.connection = Some(
            dir.path()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        setting.executable = Some(exe);
        stage = Some(dir);
    }
    let mut file = tempfile::NamedTempFile::new_in(&project.home)?;
    file.write_all(&serde_json::to_vec(&setting).map_err(|_| failed())?)?;
    file.persist(project.home.join(DEFAULT))
        .map_err(|e| e.error)?;
    if let Some(dir) = stage {
        let _ = dir.keep();
    }
    if let Some(id) = old.and_then(|v| v.connection) {
        remove_source(project, &id)?;
    }
    Ok(())
}

impl DefaultModel {
    pub fn applies(&self, project: &Project, settings: &Value) -> bool {
        let prefix = self.model.split_once('/').unwrap().0;
        self.connection.is_some()
            && !fs::read_to_string(project.state.join("local-login")).is_ok_and(|id| id == prefix)
            && settings["team"].as_object().unwrap().values().any(|a| {
                a["adapter"] == "opencode"
                    && a["model"]
                        .as_str()
                        .and_then(|m| m.split_once('/'))
                        .is_some_and(|(id, _)| id == prefix)
            })
    }

    pub fn worker_home(&self, project: &Project) -> PathBuf {
        project.state.join(self.connection.as_ref().unwrap())
    }

    pub fn check_executable(&self, exe: &Path) -> Result<(), Error> {
        if self.executable.as_deref() != Some(exe) {
            return Err(Error::new(
                "connection_mismatch",
                "OpenCode executable changed. Review it and run noxlet setup again.",
            ));
        }
        Ok(())
    }

    pub async fn prepare(&self, project: &Project, exe: &Path) -> Result<PathBuf, Error> {
        outside(project, &project.state)?;
        let home = self.worker_home(project);
        if home.try_exists()? {
            if !home.symlink_metadata()?.is_dir() {
                return Err(failed());
            }
            return Ok(home);
        }
        let source = project.home.join(self.connection.as_ref().unwrap());
        outside(project, &source)?;
        let stage = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(&project.state)?;
        if source.join(CONFIG).try_exists()? {
            let config = stage.path().join(CONFIG);
            fs::create_dir_all(config.parent().unwrap())?;
            fs::copy(source.join(CONFIG), config)?;
        }
        transfer(exe, &source, stage.path(), provider(&self.model)?).await?;
        fs::rename(stage.path(), &home)?;
        Ok(home)
    }
}
