use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

fn sandbox() -> TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap()
}

fn run(home: &Path, cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_noxlet"))
        .current_dir(cwd)
        .env_clear()
        .env("HOME", home.join("user"))
        .env("NOXLET_HOME", home.join("state"))
        .args(args)
        .output()
        .unwrap()
}

fn json(home: &Path, cwd: &Path, args: &[&str]) -> Value {
    let output = run(home, cwd, args);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn error(home: &Path, cwd: &Path, args: &[&str]) -> Value {
    let output = run(home, cwd, args);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stderr).unwrap()
}

#[test]
fn obsolete_contracts_are_rejected_without_resetting_data() {
    let temp = sandbox();
    let p = temp.path();
    for args in [
        &["init", "--legacy"][..],
        &["init", "--preset", "research"],
        &["findings", "t1"],
        &["missions"],
        &["initiatives"],
        &["agents"],
        &["goals"],
        &["workflows"],
        &["roles"],
        &["task", "--agent", "author", "example"],
        &["roles", "add", "writer", "text"],
        &["backlog", "add", "task"],
    ] {
        assert_eq!(run(p, p, args).status.code(), Some(2), "{args:?}");
    }
    let project = json(p, p, &["init", "--json"]);
    let db = p
        .join("state/projects")
        .join(project["project_id"].as_str().unwrap())
        .join("state.db");
    let conn = rusqlite::Connection::open(&db).unwrap();
    for version in [0, 2, 12, 13, 14, 15] {
        conn.pragma_update(None, "user_version", version).unwrap();
        let before = fs::read(&db).unwrap();
        for cmd in ["init", "status", "stop"] {
            assert_eq!(
                error(p, p, &[cmd, "--json"])["error"]["code"],
                "unsupported_schema"
            );
        }
        assert_eq!(fs::read(&db).unwrap(), before);
    }
}

#[test]
fn offline_roster_predicts_plain_task_routing() {
    let pair = "team: {ana: {instructions: Edit}, ben: {instructions: Write}}";
    for (yaml, expected) in [
        (format!("default_member: ben\n{pair}"), Some("ben")),
        ("team: {ana: {instructions: Edit}}".into(), Some("ana")),
        (pair.into(), None),
        ("team: {}".into(), None),
    ] {
        let temp = sandbox();
        let root = temp.path();
        fs::write(root.join("noxlet.yaml"), yaml).unwrap();
        let output = run(root, root, &["team"]);
        assert!(output.status.success());
        let roster = String::from_utf8(output.stdout).unwrap();
        let config = json(root, root, &["team", "--json"]);
        assert!(!root.join("state").exists());
        json(root, root, &["init", "--json"]);
        let args = ["task", "Check the brief", "--json"];
        if let Some(id) = expected {
            let task = json(root, root, &args);
            assert_eq!(task["member"], id);
            assert!(
                roster.contains(&format!("Default recipient: {id}")),
                "{roster}"
            );
        } else {
            assert_eq!(error(root, root, &args)["error"]["code"], "missing_member");
            assert!(
                json(root, root, &["task", "list", "--json"])["tasks"]
                    .as_array()
                    .unwrap()
                    .is_empty()
            );
            let hint = if config["team"].as_object().unwrap().is_empty() {
                "noxlet.yaml"
            } else {
                "--to"
            };
            assert!(roster.contains(hint), "{roster}");
        }
    }
}

#[test]
fn terminal_report_keeps_queued_work_visible_without_empty_sections() {
    let temp = sandbox();
    let root = temp.path();
    json(root, root, &["init", "--json"]);
    let text = |args: &[&str]| {
        let out = run(root, root, args);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(text(&["report"]).lines().count(), 1);
    json(root, root, &["task", "Read the brief", "--json"]);
    let report = text(&["report"]);
    assert!(report.starts_with("t1  queued  Read the brief"), "{report}");
    assert!(!report.contains("No requests.") && !report.contains("No usage."));
    let status = text(&["status"]);
    assert!(
        status.contains("Tasks: 1 queued") && status.contains("Deliveries: none"),
        "{status}"
    );
    assert_eq!(
        json(root, root, &["status", "--json"])["tasks"]["queued"],
        1
    );
}

#[test]
fn new_project_defaults_to_one_yaml_team() {
    let temp = sandbox();
    let root = temp.path();
    json(root, root, &["init", "--json"]);
    assert!(root.join("noxlet.yaml").is_file());
    assert!(!root.join("noxlet.toml").exists());
    assert_eq!(
        json(root, root, &["team", "--json"])["default_member"],
        "author"
    );
    fs::write(root.join("noxlet.yaml"), "team: {}\n").unwrap();
    json(root, root, &["init", "--json"]);
    assert!(json(root, root, &["team", "--json"])["leader"].is_null());
}

#[test]
fn reinit_preserves_config_and_identity() {
    let temp = sandbox();
    let root = temp.path().join("project");
    fs::create_dir(&root).unwrap();
    let project = json(temp.path(), &root, &["init", "--json"]);
    let id = project["project_id"].as_str().unwrap();
    let state = temp.path().join("state/projects").join(id);
    assert!(state.join("state.db").is_file());
    assert!(!root.join(".noxlet").exists());
    let config = root.join("noxlet.yaml");
    assert!(config.is_file());
    let edits = "# operator configuration\nlimits: {concurrency: 1}\n";
    fs::write(&config, edits).unwrap();
    let again = json(temp.path(), &root, &["init", "--json"]);
    assert_eq!(again["project_id"], id);
    assert_eq!(fs::read_to_string(config).unwrap(), edits);
}

#[test]
fn status_discovers_nearest_project_and_never_initializes() {
    let temp = sandbox();
    let home = temp.path();
    let inner = home.join("nested");
    let child = inner.join("child");
    fs::create_dir_all(&child).unwrap();
    // The checkout itself is a Noxlet project. Use a read-only lookup above it.
    let missing = error(home, Path::new("/"), &["status", "--json"]);
    assert_eq!(missing["error"]["code"], "project_not_found");
    assert!(!home.join("state").exists());
    let outer = json(home, home, &["init", "--json"]);
    let status = json(home, &child, &["status", "--json"]);
    assert_eq!(status["project_id"], outer["project_id"]);
    assert_eq!(status["supervisor"], "stopped");
    fs::copy(home.join("noxlet.yaml"), inner.join("noxlet.yaml")).unwrap();
    error(home, &child, &["status", "--json"]);
    assert!(!inner.join(".noxlet").exists());
    let nested = json(home, &inner, &["init", "--json"]);
    assert_ne!(outer["project_id"], nested["project_id"]);
    let status = json(home, &child, &["status", "--json"]);
    assert_eq!(status["project_id"], nested["project_id"]);
    let other = sandbox();
    error(other.path(), &child, &["status", "--json"]);
    assert!(!other.path().join("state").exists());
}

#[test]
fn invalid_configuration_is_preserved_and_does_not_create_state() {
    let temp = sandbox();
    let home = temp.path();
    for marker in ["noxlet.toml", "noxlet.yaml"] {
        let config = home.join(marker);
        fs::write(&config, "[broken").unwrap();
        let failure = error(home, home, &["init", "--json"]);
        assert_eq!(failure["error"]["code"], "invalid_config");
        assert_eq!(fs::read_to_string(&config).unwrap(), "[broken");
        fs::remove_file(config).unwrap();
        assert!(!home.join("state").exists());
    }
}

#[test]
fn newer_database_is_not_downgraded() {
    let temp = sandbox();
    let home = temp.path();
    let project = json(home, home, &["init", "--json"]);
    let db = home
        .join("state/projects")
        .join(project["project_id"].as_str().unwrap())
        .join("state.db");
    let conn = rusqlite::Connection::open(db).unwrap();
    conn.pragma_update(None, "user_version", 999).unwrap();
    for cmd in ["init", "status"] {
        let failure = error(home, home, &[cmd, "--json"]);
        assert_eq!(failure["error"]["code"], "unsupported_schema");
    }
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 999);
}

#[test]
fn offline_backlog_survives_reinit_and_reports_stopped_state() {
    let temp = sandbox();
    let home = temp.path();
    let child = home.join("src");
    fs::create_dir(&child).unwrap();
    let project = json(home, home, &["init", "--json"]);
    let title = "Check 'quoted' input — тест";
    let task = json(home, &child, &["task", title, "--json"]);
    assert_eq!(task["title"], title);
    assert_eq!(task["state"], "queued");
    assert!(task["id"].is_string());
    json(home, home, &["init", "--json"]);
    let second = json(home, home, &["--json", "task", "Second"]);
    assert_ne!(task["id"], second["id"]);
    let backlog = json(home, home, &["task", "list", "--json"]);
    assert_eq!(backlog["tasks"], serde_json::json!([task, second]));
    let human = run(home, home, &["task", "list"]);
    assert!(human.status.success());
    assert!(human.stderr.is_empty());
    assert!(String::from_utf8(human.stdout).unwrap().contains(title));
    let status = json(home, &child, &["status", "--json"]);
    assert_eq!(status["project_id"], project["project_id"]);
    assert_eq!(status["supervisor"], "stopped");
    assert_eq!(status["tasks"]["queued"], 2);
    assert_eq!(status["pending_decisions"], 0);
    let workers = json(home, home, &["worker", "list", "--json"]);
    assert_eq!(workers["workers"], serde_json::json!([]));
    let other = sandbox();
    json(other.path(), home, &["init", "--json"]);
    let isolated = json(other.path(), home, &["task", "list", "--json"]);
    assert_eq!(isolated["tasks"], serde_json::json!([]));
}

#[test]
fn task_and_event_commit_or_roll_back_together() {
    let temp = sandbox();
    let home = temp.path();
    let project = json(home, home, &["init", "--json"]);
    let db = home
        .join("state/projects")
        .join(project["project_id"].as_str().unwrap())
        .join("state.db");
    let task = json(home, home, &["task", "first", "--json"]);
    let conn = rusqlite::Connection::open(db).unwrap();
    let id: String = conn.query_row("SELECT json_extract(data, '$.task_id') FROM events WHERE sequence = 1 AND type = 'task.queued'", [], |row| row.get(0)).unwrap();
    assert_eq!(task["id"], id);
    conn.execute_batch("CREATE TRIGGER reject_event BEFORE INSERT ON events BEGIN SELECT RAISE(ABORT, 'rejected'); END;").unwrap();
    error(home, home, &["task", "second", "--json"]);
    let backlog = json(home, home, &["task", "list", "--json"]);
    assert_eq!(backlog["tasks"], serde_json::json!([task]));
}

#[test]
fn invalid_title_does_not_queue_work() {
    let temp = sandbox();
    let home = temp.path();
    json(home, home, &["init", "--json"]);
    for bad in ["   ", "\u{1b}[2J", "line\nbreak"] {
        let failure = error(home, home, &["task", bad, "--json"]);
        assert_eq!(failure["error"]["code"], "invalid_title");
    }
    let status = json(home, home, &["status", "--json"]);
    assert_eq!(status["tasks"]["queued"], 0);
}

#[test]
fn json_usage_errors_are_structured_and_help_stays_informational() {
    let temp = sandbox();
    let home = temp.path();
    let bad = run(home, home, &["task", "--json"]);
    assert_eq!(bad.status.code(), Some(2));
    assert!(bad.stdout.is_empty());
    let diagnostic: Value = serde_json::from_slice(&bad.stderr).unwrap();
    assert_eq!(diagnostic["error"]["code"], "invalid_usage");
    for flag in ["--help", "--version"] {
        let out = run(home, home, &["--json", flag]);
        assert!(out.status.success());
        assert!(out.stderr.is_empty());
        assert!(String::from_utf8(out.stdout).unwrap().contains("noxlet"));
    }
    assert_eq!(home.read_dir().unwrap().count(), 0);
}

#[test]
fn relative_state_directory_is_resolved_from_project_root() {
    let temp = sandbox();
    let home = temp.path();
    fs::create_dir(home.join("src")).unwrap();
    let invoke = |dir: &str, action: &str| {
        Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .env_clear()
            .env("NOXLET_HOME", "runtime")
            .current_dir(home.join(dir))
            .arg(action)
            .output()
            .unwrap()
    };
    assert!(invoke(".", "init").status.success());
    let status = invoke("src", "status");
    assert!(status.status.success(), "{status:?}");
    assert!(!home.join("src/runtime").exists());
}
