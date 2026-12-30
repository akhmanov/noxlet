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
fn operator_guide_works_before_discovery_and_preserves_local_files() {
    let temp = sandbox();
    let p = temp.path();
    fs::write(p.join("noxlet.yaml"), "[broken").unwrap();
    fs::write(p.join("AGENTS.md"), "Local policy").unwrap();
    let guide = run(p, p, &["guide"]);
    assert!(
        guide.status.success() && guide.stderr.is_empty(),
        "{guide:?}"
    );
    let body = String::from_utf8(guide.stdout).unwrap();
    assert!(body.starts_with("# ") && !body.contains('\x1b'));
    assert_eq!(json(p, p, &["guide", "--json"])["guide"], body);
    assert!(!p.join(".agents").exists());
    assert!(!p.join("state").exists());
    assert_eq!(
        fs::read_to_string(p.join("AGENTS.md")).unwrap(),
        "Local policy"
    );
    assert_eq!(
        fs::read_to_string(p.join("noxlet.yaml")).unwrap(),
        "[broken"
    );
}

#[test]
fn installing_host_skill_does_not_change_the_worker_catalog() {
    let temp = sandbox();
    let p = temp.path();
    fs::write(
        p.join("noxlet.yaml"),
        "team: {writer: {instructions: Edit, skills: '*'}}",
    )
    .unwrap();
    let dir = p.join(".noxlet/skills/existing");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("SKILL.md"),
        "---\nname: noxlet\ndescription: Local worker skill\n---\nUse the local rules.",
    )
    .unwrap();
    let before = json(p, p, &["team", "--json"]);
    let path = p.join(".agents/skills/noxlet/SKILL.md");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, include_bytes!("../skills/noxlet/SKILL.md")).unwrap();
    assert_eq!(json(p, p, &["team", "--json"]), before);
    fs::remove_dir_all(dir).unwrap();
    assert!(json(p, p, &["team", "--json"])["team"]["writer"]["skills"].is_null());
}

#[test]
fn operator_guide_does_not_bypass_the_member_protocol() {
    let temp = sandbox();
    let p = temp.path();
    let args = ["guide", "--json"];
    let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
        .current_dir(p)
        .env_clear()
        .env("NOXLET_CALLER", "x".repeat(65))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        serde_json::from_slice::<Value>(&out.stderr).unwrap()["error"]["code"],
        "member_denied"
    );
    assert!(out.stdout.is_empty());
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
    drop(conn);
    fs::write(&db, []).unwrap();
    for args in [
        &["init", "--json"][..],
        &["status", "--json"],
        &["task", "First", "--json"],
    ] {
        assert_eq!(error(p, p, args)["error"]["code"], "unsupported_schema");
        assert!(fs::read(&db).unwrap().is_empty());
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
    let missing = error(home, Path::new("/"), &["task", "First", "--json"]);
    assert_eq!(missing["error"]["code"], "project_not_found");
    assert!(!home.join("state").exists());
    let outer = json(home, home, &["init", "--json"]);
    let status = json(home, &child, &["status", "--json"]);
    assert_eq!(status["project_id"], outer["project_id"]);
    assert_eq!(status["supervisor"], "stopped");
    fs::copy(home.join("noxlet.yaml"), inner.join("noxlet.yaml")).unwrap();
    let before = json(home, &child, &["status", "--json"]);
    assert_ne!(before["project_id"], outer["project_id"]);
    assert_eq!(before["supervisor"], "stopped");
    assert_eq!(before["tasks"]["queued"], 0);
    assert_eq!(
        fs::read_dir(home.join("state/projects")).unwrap().count(),
        1
    );
    assert!(!inner.join(".noxlet").exists());
    let nested = json(home, &inner, &["init", "--json"]);
    assert_ne!(outer["project_id"], nested["project_id"]);
    let status = json(home, &child, &["status", "--json"]);
    assert_eq!(status["project_id"], nested["project_id"]);
    let other = sandbox();
    assert_eq!(json(other.path(), &child, &["status", "--json"]), before);
    assert!(!other.path().join("state").exists());
}

#[test]
fn upgrading_assignment_contract_requires_explicit_stopped_intact_state() {
    let temp = sandbox();
    let p = temp.path();
    let project = json(p, p, &["init", "--json"]);
    let task = json(p, p, &["task", "--require-approval", "before", "--json"]);
    let db = p
        .join("state/projects")
        .join(project["project_id"].as_str().unwrap())
        .join("state.db");
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.pragma_update(None, "user_version", 19).unwrap();
    let upgrade = ["init", "--upgrade", "--json"];
    let old = fs::read(&db).unwrap();
    assert_eq!(
        error(p, p, &["status", "--json"])["error"]["code"],
        "unsupported_schema"
    );
    assert_eq!(fs::read(&db).unwrap(), old);
    conn.execute_batch("UPDATE jobs SET state='needs_reconciliation'")
        .unwrap();
    let unresolved = fs::read(&db).unwrap();
    assert_eq!(error(p, p, &upgrade)["error"]["code"], "upgrade_conflict");
    assert_eq!(fs::read(&db).unwrap(), unresolved);
    conn.execute_batch("UPDATE jobs SET state='waiting'")
        .unwrap();
    assert_eq!(json(p, p, &upgrade)["schema"], 20);
    let current = fs::read(&db).unwrap();
    assert_eq!(json(p, p, &upgrade)["upgraded"], false);
    assert_eq!(fs::read(&db).unwrap(), current);
    assert_eq!(json(p, p, &["task", "list", "--json"])["tasks"][0], task);
    assert_eq!(
        json(p, p, &["decision", "--json"])["decisions"][0]["id"],
        "d1"
    );
    assert_eq!(
        json(p, p, &["report", "--json"])["attempts"],
        serde_json::json!([])
    );
    conn.execute_batch("PRAGMA user_version=19; ALTER TABLE runs DROP COLUMN prompt_trace")
        .unwrap();
    let missing_column = fs::read(&db).unwrap();
    assert_eq!(error(p, p, &upgrade)["error"]["code"], "unsupported_schema");
    assert_eq!(fs::read(&db).unwrap(), missing_column);
    conn.execute_batch("DROP VIEW cycle_budget").unwrap();
    let incomplete = fs::read(&db).unwrap();
    assert_eq!(error(p, p, &upgrade)["error"]["code"], "unsupported_schema");
    assert_eq!(fs::read(&db).unwrap(), incomplete);
}

#[test]
fn terminal_status_distinguishes_a_space_at_the_wrap_boundary() {
    use nix::pty::{Winsize, openpty};
    use std::io::Read;
    let temp = sandbox();
    let root = temp.path();
    fs::write(
        root.join("noxlet.yaml"),
        "team: {lead: {instructions: Coordinate.}}",
    )
    .unwrap();
    let status = |home: &str| {
        let size = Winsize {
            ws_row: 24,
            ws_col: 16,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let pair = openpty(Some(&size), None).unwrap();
        let slave = fs::File::from(pair.slave);
        let mut master = fs::File::from(pair.master);
        let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .current_dir(root)
            .env_clear()
            .env("HOME", root)
            .env("NOXLET_HOME", home)
            .env("TERM", "xterm")
            .env("NO_COLOR", "1")
            .arg("status")
            .stdout(slave.try_clone().unwrap())
            .output()
            .unwrap();
        assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
        // The child has exited. Drain all available fragments with the slave
        // still open (closing the last slave reports EIO on Linux).
        rustix::io::ioctl_fionbio(&master, true).unwrap();
        let mut buf = Vec::new();
        if let Err(e) = master.read_to_end(&mut buf) {
            assert_eq!(e.kind(), std::io::ErrorKind::WouldBlock);
        }
        let text = String::from_utf8_lossy(&buf);
        assert!(text.contains("Noxlet home"), "{text}");
        text.into_owned()
    };
    let suffix = |tail: &str| root.join(tail).to_string_lossy().into_owned();
    let n = 12 - (suffix("").len() + 1) % 12;
    let prefix = "a".repeat(n);
    let plain = status(&suffix(&format!("{prefix}g")));
    let spaced = status(&suffix(&format!("{prefix} g")));
    assert_ne!(plain, spaced);
    assert!(spaced.replace("\r\n    ", "").contains("\\x20g"));
}

#[test]
fn status_identifies_selected_queue_before_first_task() {
    let temp = sandbox();
    let base = temp.path().canonicalize().unwrap();
    let first = base.join("first");
    let second = base.join("second");
    for root in [&first, &second] {
        fs::create_dir_all(root.join("child")).unwrap();
        fs::write(
            root.join("noxlet.yaml"),
            "team: {ana: {instructions: Edit}}",
        )
        .unwrap();
    }
    let other = base.join("other");
    let child = first.join("child");
    let snapshot = json(&base, &child, &["status", "--json"]);
    assert_eq!(snapshot, json(&other, &child, &["status", "--json"]));
    assert!(!snapshot.to_string().contains(base.to_str().unwrap()));
    for (root, home) in [(&first, &base), (&first, &other), (&second, &base)] {
        let out = run(home, &root.join("child"), &["status"]);
        assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
        let status = String::from_utf8(out.stdout).unwrap();
        let (before, _) = status.split_once("Create your first task").unwrap();
        let selection = format!("Project: {root:?}\nNoxlet home: {:?}", home.join("state"));
        assert!(
            before.contains(&selection)
                && before.contains("No tasks in this project and home")
                && before.contains("Compare both paths with trusted launch details"),
            "{status}"
        );
        assert!(!home.join("state").exists());
    }
}

#[test]
fn status_escapes_selected_paths_with_default_and_relative_homes() {
    let temp = sandbox();
    let user = temp.path().canonicalize().unwrap();
    let root = user.join("review\nTeam: fake\x1b[2J");
    let child = root.join("child");
    fs::create_dir_all(&child).unwrap();
    fs::write(
        root.join("noxlet.yaml"),
        "team: {ana: {instructions: Edit}, ben: {instructions: Draft}}",
    )
    .unwrap();
    let relative = "queue\r\n\\n\x1b[0m";
    for (setting, home) in [
        (None, user.join(".noxlet")),
        (Some(relative), root.join(relative)),
    ] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_noxlet"));
        cmd.current_dir(&child).env_clear().env("HOME", &user);
        if let Some(value) = setting {
            cmd.env("NOXLET_HOME", value);
        }
        let out = cmd.arg("status").output().unwrap();
        assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
        let status = String::from_utf8(out.stdout).unwrap();
        assert!(!status.contains(['\x1b', '\r']) && !status.contains("\nTeam: fake"));
        let (before, _) = status.split_once("Choose a recipient").unwrap();
        assert!(before.contains(&format!("Project: {root:?}\nNoxlet home: {home:?}")));
        assert!(before.contains("Compare both paths with trusted launch details"));
        assert!(!home.exists());
    }
}

#[test]
fn configured_readers_and_idle_control_do_not_create_state() {
    let temp = sandbox();
    let p = temp.path();
    fs::write(
        p.join("noxlet.yaml"),
        "team: {writer: {instructions: Draft}}",
    )
    .unwrap();
    for args in [
        &["status", "--json"][..],
        &["task", "list", "--json"],
        &["log", "--json"],
        &["decision", "--json"],
        &["report", "--json"],
        &["thread", "list", "--json"],
        &["config", "--json"],
        &["worker", "list", "--json"],
    ] {
        json(p, p, args);
    }
    for cmd in ["stop", "pause", "resume"] {
        assert_eq!(
            error(p, p, &[cmd, "--json"])["error"]["code"],
            "not_running"
        );
    }
    assert_eq!(
        error(p, p, &["task", "retry", "t1", "--json"])["error"]["code"],
        "retry_conflict"
    );
    assert!(!p.join("state").exists());
    let project = json(p, p, &["init", "--json"]);
    let db = p
        .join("state/projects")
        .join(project["project_id"].as_str().unwrap())
        .join("state.db");
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute_batch("DROP VIEW eligible_jobs").unwrap();
    for args in [&["task", "First", "--json"][..], &["start", "--json"]] {
        assert_eq!(error(p, p, args)["error"]["code"], "unsupported_schema");
    }
    assert_eq!(
        conn.query_row("SELECT count(*) FROM jobs", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
    drop(conn);
    fs::remove_file(&db).unwrap();
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.pragma_update(None, "user_version", 18).unwrap();
    drop(conn);
    assert_eq!(
        error(p, p, &["init", "--json"])["error"]["code"],
        "unsupported_schema"
    );
}

#[test]
fn rejected_first_submissions_do_not_publish_a_queue() {
    let temp = sandbox();
    let p = temp.path();
    fs::write(
        p.join("noxlet.yaml"),
        "team: {writer: {instructions: Draft}}",
    )
    .unwrap();
    let id = json(p, p, &["status", "--json"]);
    let state = p
        .join("state/projects")
        .join(id["project_id"].as_str().unwrap());
    for (args, code) in [
        (
            &["task", "--after", "t99", "Test", "--json"][..],
            "invalid_dependency",
        ),
        (&["@unknown", "Hi", "--json"], "unknown_member"),
        (
            &["decision", "answer", "d2", "yes", "--json"],
            "decision_not_found",
        ),
        (
            &["thread", "subscribe", "th1", "writer", "--json"],
            "unknown_thread",
        ),
        (&["task", "unschedule", "t1", "--json"], "unknown_schedule"),
        (
            &["config", "set", "--model", "invalid", "--json"],
            "invalid_route",
        ),
    ] {
        assert_eq!(error(p, p, args)["error"]["code"], code);
        assert!(!state.join("state.db").exists(), "{args:?}");
    }
    assert_eq!(json(p, p, &["@writer", "Hi", "--json"])["id"], "m1");
    assert_eq!(json(p, p, &["log", "--json"])["events"][0]["sequence"], 1);
}

#[test]
fn configured_first_writes_share_one_queue() {
    for race_init in [false, true] {
        let temp = sandbox();
        let home = temp.path();
        let config = "team: {author: {instructions: Edit}}\n";
        fs::write(home.join("noxlet.yaml"), config).unwrap();
        let start = std::sync::Barrier::new(10 + usize::from(race_init));
        let tasks = std::thread::scope(|scope| {
            let tasks: Vec<_> = (0..8)
                .map(|i| {
                    let start = &start;
                    scope.spawn(move || {
                        start.wait();
                        json(home, home, &["task", &format!("First batch {i}"), "--json"])
                    })
                })
                .collect();
            let status = scope.spawn(|| {
                start.wait();
                json(home, home, &["status", "--json"])
            });
            let init = race_init.then(|| {
                scope.spawn(|| {
                    start.wait();
                    json(home, home, &["init", "--json"])
                })
            });
            start.wait();
            let status = status.join().unwrap();
            assert_eq!(status["supervisor"], "stopped");
            assert!(status["tasks"]["queued"].as_u64().unwrap() <= 8);
            if let Some(init) = init {
                assert_eq!(init.join().unwrap()["project_id"], status["project_id"]);
            }
            tasks
                .into_iter()
                .map(|task| task.join().unwrap())
                .collect::<Vec<_>>()
        });
        let backlog = json(home, home, &["task", "list", "--json"]);
        let queued = backlog["tasks"].as_array().unwrap();
        assert_eq!(queued.len(), tasks.len());
        assert!(tasks.iter().all(|task| queued.contains(task)));
        json(home, home, &["init", "--json"]);
        assert_eq!(json(home, home, &["task", "list", "--json"]), backlog);
        assert_eq!(
            fs::read_to_string(home.join("noxlet.yaml")).unwrap(),
            config
        );
    }
}

#[test]
fn invalid_configuration_is_preserved_and_does_not_create_state() {
    let temp = sandbox();
    let home = temp.path();
    for marker in ["noxlet.toml", "noxlet.yaml"] {
        let config = home.join(marker);
        fs::write(&config, "[broken").unwrap();
        for args in [
            &["init", "--json"][..],
            &["status", "--json"],
            &["task", "First", "--json"],
        ] {
            assert_eq!(error(home, home, args)["error"]["code"], "invalid_config");
        }
        assert_eq!(fs::read_to_string(&config).unwrap(), "[broken");
        fs::remove_file(config).unwrap();
        assert!(!home.join("state").exists());
    }
    json(home, home, &["init", "--json"]);
    fs::write(home.join("noxlet.yaml"), "[broken").unwrap();
    assert_eq!(
        json(home, home, &["status", "--json"])["supervisor"],
        "stopped"
    );
    assert_eq!(
        error(home, home, &["stop", "--json"])["error"]["code"],
        "not_running"
    );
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
