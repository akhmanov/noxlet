use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

const WAIT: Duration = Duration::from_secs(8);

#[test]
fn first_supervisor_and_intake_share_one_queue_and_shutdown_survives_bad_marker() {
    let p = Project(tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap());
    let marker = p.0.path().join("noxlet.yaml");
    fs::write(&marker, "team: {writer: {instructions: Draft}}").unwrap();
    thread::scope(|s| {
        let start = s.spawn(|| p.json(&["start"]));
        assert_eq!(p.json(&["task", "first"])["id"], "t1");
        assert_eq!(start.join().unwrap()["supervisor"], "running");
    });
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    fs::remove_file(&marker).unwrap();
    fs::create_dir(&marker).unwrap();
    assert_eq!(p.json(&["status"])["tasks"]["done"], 1);
    assert_eq!(p.json(&["stop"])["supervisor"], "stopped");
    let report = p.json(&["report"]);
    assert_eq!(report["attempts"].as_array().unwrap().len(), 1);
    assert_eq!(report["tasks"][0]["result"], "checked");
}

#[test]
fn follow_before_first_write_sees_the_first_event_without_bootstrapping() {
    let p = Project(tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap());
    fs::write(
        p.0.path().join("noxlet.yaml"),
        "team: {writer: {instructions: Draft}}",
    )
    .unwrap();
    let stream = p.stream(&["log", "--follow", "--after", "0"]);
    assert!(matches!(
        stream.lines.recv_timeout(Duration::from_millis(250)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    assert!(!p.0.path().join("state").exists());
    p.json(&["task", "first"]);
    let event = stream.next();
    assert_eq!(event["sequence"], 1);
    assert_eq!(event["type"], "task.queued");
}

#[test]
fn human_views_keep_context_without_raw_json_or_terminal_escapes_in_pipes() {
    let p = Project::new();
    let show = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .current_dir(p.0.path())
            .env_clear()
            .env("NOXLET_HOME", p.0.path().join("state"))
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains(['\x1b', '{', '}']), "{text}");
        text
    };
    let roster = show(&["team"]);
    assert!(
        roster.contains("Member")
            && roster.contains("Model")
            && roster.find("@sam") < roster.find("@kim"),
        "{roster}"
    );
    assert!(!roster.contains("noxlet.yaml"));
    assert!(show(&["team", "show", "sam", "--verbose"]).contains("First instructions"));
    assert!(show(&["config", "show", "--effective"]).contains("sam"));
    let receipt = show(&["task", "--require-approval", "Запуск проекта"]);
    assert!(
        receipt.contains("waiting") && !receipt.contains("Queued"),
        "{receipt}"
    );
    for args in [&["status"][..], &["decision"], &["decision", "show", "d1"]] {
        let text = show(args);
        assert!(
            text.contains("d1") && text.contains("t1") && text.contains("Approve"),
            "{text}"
        );
    }
    assert!(show(&["decision"]).contains("reject"));
    assert!(show(&["status"]).contains("Запуск проекта"));
    assert!(!show(&["report", "--verbose"]).contains("Attempts"));
    p.json(&[
        "decision",
        "add",
        "Use A",
        "--task",
        "t1",
        "--reason",
        "Fewer steps",
    ]);
    assert!(show(&["task", "show", "t1"]).contains("Use A"));
    assert!(show(&["decision", "show", "r1"]).contains("Fewer steps"));
    assert!(show(&["log"]).contains("decision.requested"));
    assert!(show(&["--verbose", "@kim", "Hello"]).contains("@kim"));
    let question = show(&["ask", "First question"]);
    for hint in [
        "stopped",
        "noxlet start",
        "noxlet thread show th2",
        "noxlet wait m2",
    ] {
        assert!(question.contains(hint), "{question}");
    }
    assert_eq!(p.json(&["team", "--verbose"]), p.json(&["team"]));
}

struct Project(tempfile::TempDir);

impl Project {
    fn new() -> Self {
        let project = Self(tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap());
        fs::write(
            project.0.path().join("noxlet.yaml"),
            r#"default_member: sam
team:
  sam: {instructions: First instructions, tools: project, session: fresh}
  kim: {instructions: Edit, tools: project}
  quiet: {instructions: Use supplied data only}
"#,
        )
        .unwrap();
        project.json(&["init"]);
        project
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_noxlet"));
        cmd.current_dir(self.0.path())
            .env_clear()
            .env("HOME", self.0.path().join("user"))
            .env("NOXLET_HOME", self.0.path().join("state"))
            .env("NOXLET_TRUSTED_PROJECT", self.0.path())
            .env(
                "NOXLET_OPENCODE",
                concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/worker.sh"),
            )
            .env("NOXLET_PROFILE", "trusted")
            .env("NOXLET_MODEL", "test/fixture")
            .env("SECRET_TOKEN", "must-not-reach-child")
            .arg("--json")
            .args(args);
        cmd
    }

    fn json(&self, args: &[&str]) -> Value {
        let out = self.command(args).output().unwrap();
        assert!(
            out.status.success() && out.stderr.is_empty(),
            "{args:?}: {out:?}"
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn stream(&self, args: &[&str]) -> Stream {
        let mut child = self
            .command(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (send, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if send.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        Stream { child, lines }
    }

    fn db(&self) -> rusqlite::Connection {
        let dir = self
            .0
            .path()
            .join("state/projects")
            .read_dir()
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        rusqlite::Connection::open(dir.join("state.db")).unwrap()
    }

    fn until(&self, args: &[&str], ready: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(12);
        loop {
            let value = self.json(args);
            if ready(&value) {
                return value;
            }
            assert!(Instant::now() < deadline, "timed out: {value}");
            thread::sleep(Duration::from_millis(30));
        }
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::write(self.0.path().join("release"), "");
        let _ = self.command(&["stop"]).output();
    }
}

struct Stream {
    child: Child,
    lines: Receiver<String>,
}

impl Stream {
    fn next(&self) -> Value {
        serde_json::from_str(&self.lines.recv_timeout(WAIT).unwrap()).unwrap()
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn failure(out: Output, code: &str) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], code, "{error}");
}

#[test]
fn reconnect_replays_only_unprocessed_events_then_follows_offline_writes() {
    let p = Project::new();
    for title in ["a", "b"] {
        p.json(&["task", "--to", "sam", title]);
    }
    let first = p.stream(&["log", "--follow", "--after", "0"]);
    let event = first.next();
    assert_eq!(event["sequence"], 1);
    assert_eq!(event["type"], "task.queued");
    assert_eq!(event["project_id"], p.json(&["status"])["project_id"]);
    drop(first);
    let resumed = p.stream(&["log", "--follow", "--after", "1"]);
    p.json(&["task", "--to", "sam", "c"]);
    for n in 2..=3 {
        let event = resumed.next();
        assert_eq!(event["sequence"], n);
        assert_eq!(event["data"]["task_id"], format!("t{n}"));
    }
    p.json(&["task", "--to", "sam", "d"]);
    assert_eq!(resumed.next()["sequence"], 4);
    failure(
        p.command(&["log", "--follow", "--after", "5"])
            .output()
            .unwrap(),
        "invalid_cursor",
    );
}

#[test]
fn two_tasks_one_offline_answer_and_no_duplicate_after_restart() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "ASK"]);
    p.json(&["task", "--to", "sam", "SECOND"]);
    let events = p.stream(&["log", "--follow", "--after", "0"]);
    assert_eq!(events.next()["sequence"], 1);
    p.json(&["start"]);
    let tasks = p.until(&["task", "list"], |b| b["tasks"][1]["state"] == "done");
    assert_eq!(tasks["tasks"][0]["state"], "waiting");
    assert_eq!(tasks["tasks"][1]["evidence"], "checked");
    let decisions = p.json(&["decision"]);
    assert_eq!(decisions["decisions"][0]["question"], "Which scope?");
    assert_eq!(p.json(&["status"])["pending_decisions"], 1);
    let request = loop {
        let event = events.next();
        if event["type"] == "decision.requested" {
            break event;
        }
    };
    drop(events);
    p.json(&["stop"]);
    let filtered = p.stream(&["decision", "subscribe", "--after", "0"]);
    assert_eq!(filtered.next(), request);
    let answer = |value: &str| {
        p.command(&["decision", "answer", "d1", value])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
    };
    let a = answer("alpha");
    let b = answer("beta");
    let mut results = [a.wait_with_output().unwrap(), b.wait_with_output().unwrap()];
    results.sort_by_key(|r| r.status.code());
    let [won, lost] = results;
    assert!(won.status.success(), "{won:?}");
    failure(lost, "decision_conflict");
    let accepted: Value = serde_json::from_slice(&won.stdout).unwrap();
    let resolved = filtered.next();
    assert_eq!(resolved["type"], "decision.resolved");
    assert!(resolved["sequence"].as_i64().unwrap() > request["sequence"].as_i64().unwrap() + 1);
    let replay = p.stream(&[
        "decision",
        "subscribe",
        "--after",
        &request["sequence"].to_string(),
    ]);
    assert_eq!(replay.next(), resolved);
    assert_eq!(p.json(&["status"])["supervisor"], "stopped");
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    p.json(&["stop"]);
    let history = p.json(&["decision", "show", "d1"]);
    assert_eq!(history["answer"], accepted["answer"]);
    assert_eq!(history["options"], serde_json::json!(["alpha", "beta"]));
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert_eq!(calls.lines().count(), 3);
    assert!(
        calls
            .lines()
            .last()
            .unwrap()
            .contains(history["answer"].as_str().unwrap())
    );
    assert_eq!(calls.matches("SECOND").count(), 1);
    assert_eq!(
        p.db()
            .query_row(
                "SELECT count(*) FROM events WHERE type='decision.resolved'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
}

#[test]
fn changed_instruction_requires_a_fresh_answer_before_dispatch() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "ASK"]);
    p.json(&["start"]);
    p.until(&["decision"], |d| d["decisions"][0]["id"] == "d1");
    p.json(&["stop"]);
    p.json(&["decision", "answer", "d1", "alpha"]);
    p.db()
        .execute("UPDATE jobs SET title='changed'", [])
        .unwrap();
    p.json(&["start"]);
    p.until(&["decision"], |d| d["decisions"][0]["id"] == "d2");
    assert_eq!(p.json(&["decision", "show", "d1"])["answer"], "alpha");
    assert_eq!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    p.json(&["decision", "answer", "d2", "beta"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    let last = calls.lines().last().unwrap();
    assert!(last.contains("beta") && !last.contains("alpha"));
}

#[test]
fn first_conversation_offline_check_setup_and_revocation() {
    let p = Project::new();
    let root = p.0.path().join("new project");
    let bin = p.0.path().join("bin");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&bin).unwrap();
    fs::copy("tests/fixtures/worker.sh", bin.join("opencode")).unwrap();
    fs::write(
        root.join("noxlet.yaml"),
        "team: {writer: {instructions: Draft}}",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .current_dir(&root)
            .env_clear()
            .env("HOME", p.0.path().join("user"))
            .env("PATH", &bin)
            .arg("--json")
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success() && out.stderr.is_empty(),
            "{args:?} {out:?}"
        );
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let d = run(&["doctor"]);
    assert_eq!(d["trusted"], false);
    assert_eq!(d["missing_models"][0], "writer");
    assert_eq!(d["authentication"], "unknown");
    assert!(!p.0.path().join("user").exists());
    let human = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .current_dir(&root)
            .env_clear()
            .env("HOME", p.0.path().join("user"))
            .env("PATH", &bin)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let text = human(&["doctor"]);
    assert!(
        text.contains("noxlet setup --model") && !text.contains("Install"),
        "{text}"
    );
    let setup = human(&["setup", "--model", "test/fixture"]);
    assert!(
        setup.contains("noxlet trust") && !setup.contains("noxlet start"),
        "{setup}"
    );
    assert!(
        setup.find("noxlet trust") < setup.find("--login") && setup.contains("if required"),
        "{setup}"
    );
    assert_eq!(run(&["doctor"])["trusted"], false);
    run(&["trust"]);
    assert_eq!(run(&["doctor"])["trusted"], true);
    assert_eq!(run(&["doctor"])["project_tools"], false);
    run(&["trust", "--project-tools"]);
    assert_eq!(run(&["doctor"])["project_tools"], true);
    run(&["trust"]);
    let refused = p
        .command(&["start"])
        .current_dir(&root)
        .env_remove("NOXLET_HOME")
        .output()
        .unwrap();
    failure(refused, "untrusted_project");
    run(&["start"]);
    let status = run(&["status"]);
    run(&["thread", "Unrelated"]);
    let reply = human(&["ask", "First"]);
    let follow = human(&["ask", "--thread", "th2", "--to", "writer", "Next"]);
    let task = run(&["task", "context"]);
    let scoped = human(&[
        "ask",
        "--task",
        task["id"].as_str().unwrap(),
        "Task question",
    ]);
    run(&["stop"]);
    assert!(
        scoped.contains(&format!(
            "noxlet ask --task {} --to writer",
            task["id"].as_str().unwrap()
        )),
        "{scoped}"
    );
    assert_eq!(status["profile"], "no-tools");
    assert!(
        reply.contains("@writer: checked") && reply.contains("noxlet ask --thread th2 --to writer"),
        "{reply}"
    );
    assert!(follow.contains("@writer: checked"));
    assert_eq!(
        run(&["thread", "show", "th2"])["messages"][3]["reply_to"],
        "m3"
    );
    run(&["untrust"]);
    assert_eq!(run(&["doctor"])["trusted"], false);
    failure(
        p.command(&["start"])
            .current_dir(&root)
            .env_remove("NOXLET_HOME")
            .env_remove("NOXLET_TRUSTED_PROJECT")
            .output()
            .unwrap(),
        "untrusted_project",
    );
}

#[test]
fn first_conversation_cannot_take_trust_or_an_adapter_from_the_checkout() {
    let p = Project::new();
    let root = p.0.path();
    let state = root
        .join("state/projects")
        .join(p.json(&["status"])["project_id"].as_str().unwrap());
    fs::write(state.join("trust"), "trusted").unwrap();
    fs::copy("tests/fixtures/worker.sh", root.join("opencode")).unwrap();
    let out = p
        .command(&["doctor"])
        .env_remove("NOXLET_TRUSTED_PROJECT")
        .env_remove("NOXLET_OPENCODE")
        .env("PATH", root)
        .output()
        .unwrap();
    let d: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(d["trusted"], false);
    assert!(d["adapters"]["opencode"].is_null());
    failure(
        p.command(&["start"])
            .env_remove("NOXLET_TRUSTED_PROJECT")
            .output()
            .unwrap(),
        "untrusted_project",
    );
    failure(
        p.command(&["setup", "--login", "test"]).output().unwrap(),
        "terminal_required",
    );
}

#[test]
fn provider_requires_operator_trust_and_model_before_probe() {
    let p = Project::new();
    for (name, code) in [
        ("NOXLET_TRUSTED_PROJECT", "untrusted_project"),
        ("NOXLET_MODEL", "missing_model"),
    ] {
        let out = p
            .command(&["start", "--foreground"])
            .env_remove(name)
            .output()
            .unwrap();
        if code == "missing_model" {
            let diagnostic: Value = serde_json::from_slice(&out.stderr).unwrap();
            assert!(
                diagnostic["error"]["message"]
                    .as_str()
                    .unwrap()
                    .contains("noxlet config set --model"),
                "{diagnostic}"
            );
        }
        failure(out, code);
    }
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn exclusive_owner_pause_resume_and_bounded_stop() {
    let p = Project::new();
    let foreground = p.stream(&["start", "--foreground"]);
    p.until(&["status"], |s| s["supervisor"] == "running");
    failure(p.command(&["start"]).output().unwrap(), "already_running");
    p.json(&["task", "--to", "sam", "HANG"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["task_id"] == "t1");
    p.json(&["pause"]);
    p.json(&["task", "--to", "sam", "SECOND"]);
    fs::write(p.0.path().join("release"), "").unwrap();
    let s = p.until(&["status"], |s| s["tasks"]["done"] == 1);
    assert_eq!(s["tasks"]["queued"], 1);
    assert_eq!(s["supervisor"], "paused");
    p.json(&["resume"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    fs::remove_file(p.0.path().join("release")).unwrap();
    p.json(&["task", "--to", "sam", "HANG"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["task_id"] == "t3");
    p.json(&["stop"]);
    drop(foreground);
    let s = p.json(&["status"]);
    assert_eq!(s["supervisor"], "stopped");
    assert_eq!(s["tasks"]["interrupted"], 1);
    let report = p.json(&["report"]);
    let interrupted = report["attempts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["state"] == "interrupted")
        .unwrap();
    assert!(interrupted["steps"].is_null() && interrupted["tool_calls"].is_null());
}

#[test]
fn lost_supervisor_quarantines_attempt_until_exact_confirmation() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "HANG"]);
    p.json(&["task", "--to", "sam", "SECOND"]);
    let mut foreground = p.stream(&["start", "--foreground"]);
    p.until(&["status"], |_| p.0.path().join("calls").exists());
    foreground.child.kill().unwrap();
    foreground.child.wait().unwrap();
    let report = p.json(&["report"]);
    assert_eq!(report["attempts"][0]["state"], "needs_reconciliation");
    assert_eq!(report["attention"][0]["job"], "t1");
    assert!(report["attempts"][0]["input_tokens"].is_null());
    assert_eq!(
        p.json(&["worker", "list"])["workers"],
        serde_json::json!([])
    );
    assert_eq!(
        p.json(&["task", "list"])["tasks"][0]["state"],
        "needs_reconciliation"
    );
    p.json(&["start"]);
    let status = p.json(&["status"]);
    fs::write(p.0.path().join("release"), "").unwrap();
    assert_eq!(status["tasks"]["needs_reconciliation"], 1);
    assert_eq!(status["tasks"]["queued"], 1);
    let reconcile = [
        "task",
        "reconcile",
        "t1",
        "--generation",
        "1",
        "--confirm-stopped",
    ];
    failure(p.command(&reconcile).output().unwrap(), "supervisor_active");
    p.json(&["stop"]);
    failure(
        p.command(&reconcile[..5]).output().unwrap(),
        "confirmation_required",
    );
    let mut stale = reconcile;
    stale[4] = "2";
    failure(p.command(&stale).output().unwrap(), "retry_conflict");
    assert_eq!(p.json(&reconcile)["state"], "interrupted");
    failure(p.command(&reconcile).output().unwrap(), "retry_conflict");
    assert_eq!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}

#[test]
fn false_success_and_throttle_are_not_completions() {
    let p = Project::new();
    for title in ["BAD_EXIT", "MISSING", "BROKEN", "THROTTLE", "SECOND"] {
        p.json(&["task", "--to", "sam", title]);
    }
    p.json(&["start"]);
    let s = p.until(&["status"], |s| s["blocked_route"] == "test/fixture");
    assert_eq!(s["tasks"]["failed"], 4);
    assert_eq!(s["tasks"]["queued"], 1);
    assert!(
        !p.json(&["task", "list"])
            .to_string()
            .contains("secret-value")
    );
    p.json(&["stop"]);
    p.json(&["start"]);
    assert_eq!(p.json(&["status"])["blocked_route"], "test/fixture");
    p.json(&["resume"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    assert_eq!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .count(),
        5
    );
}

#[test]
fn provider_retry_halts_even_when_the_child_does_not_exit() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "RETRY"]);
    p.json(&["task", "--to", "sam", "SECOND"]);
    p.json(&["start"]);
    let status = p.until(&["status"], |s| s["blocked_route"] == "test/fixture");
    assert_eq!(status["tasks"]["queued"], 1);
}

#[test]
fn reject_incompatible_adapter_before_ready() {
    let p = Project::new();
    let exe = p.0.path().join("fixture");
    fs::write(
        &exe,
        "#!/bin/sh\ncase $1 in --version) echo 'opencode v2.1.1';; *) echo 'no json flag';; esac\n",
    )
    .unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    failure(
        p.command(&["start"])
            .env("NOXLET_OPENCODE", exe)
            .output()
            .unwrap(),
        "unsupported_adapter",
    );
    assert_eq!(p.json(&["status"])["supervisor"], "stopped");
}

#[test]
fn stale_generation_cannot_finish_a_later_attempt() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "HANG"]);
    let foreground = p.stream(&["start", "--foreground"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["task_id"] == "t1");
    p.db()
        .execute("UPDATE jobs SET generation=generation+1", [])
        .unwrap();
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["status"], |s| s["supervisor"] == "stopped");
    drop(foreground);
    assert_eq!(
        p.db()
            .query_row(
                "SELECT count(*) FROM events WHERE type='task.done'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}

#[test]
fn stale_question_and_failed_answer_event_preserve_pending_state() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "ASK"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    let db = p.db();
    db.execute_batch(
        "CREATE TRIGGER reject_resolution BEFORE INSERT ON events WHEN NEW.type='decision.resolved'
        BEGIN SELECT RAISE(ABORT,'rollback'); END;",
    )
    .unwrap();
    let answer = || {
        p.command(&["decision", "answer", "d1", "alpha"])
            .output()
            .unwrap()
    };
    failure(answer(), "database_error");
    assert_eq!(p.json(&["decision", "show", "d1"])["state"], "pending");
    assert_eq!(p.json(&["status"])["tasks"]["waiting"], 1);
    db.execute_batch("DROP TRIGGER reject_resolution; UPDATE jobs SET title='revised';")
        .unwrap();
    failure(answer(), "decision_conflict");
    p.json(&["start"]);
    p.until(&["decision"], |d| d["decisions"][0]["id"] == "d2");
    assert_eq!(p.json(&["decision", "show", "d1"])["state"], "superseded");
}

#[test]
fn worker_cannot_repeat_questions_without_bound() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "ASK"]);
    p.json(&["start"]);
    for id in ["d1", "d2", "d3"] {
        p.until(&["decision"], |d| d["decisions"][0]["id"] == id);
        p.json(&["decision", "answer", id, "more"]);
    }
    p.until(&["task", "list"], |b| {
        b["tasks"][0]["error"] == "attempt_limit"
    });
    assert_eq!(p.json(&["status"])["pending_decisions"], 0);
}

#[test]
fn worker_rejects_mixed_sessions_duplicate_results_and_unbounded_output() {
    let p = Project::new();
    for title in ["MIXED", "DUPLICATE", "OVERFLOW", "VERBOSE"] {
        p.json(&["task", "--to", "sam", title]);
    }
    p.json(&["start"]);
    p.until(&["task", "list"], |b| b["tasks"][3]["state"] == "done");
    let tasks = p.json(&["task", "list"]);
    assert_eq!(tasks["tasks"][0]["error"], "invalid_output");
    let report = p.json(&["report"]);
    assert!(
        report["attempts"][0]["steps"].is_null(),
        "mixed-session usage is not attributable"
    );
    assert!(report["attempts"][2]["tool_calls"].is_null());
    assert_eq!(tasks["tasks"][1]["error"], "payload_json");
    assert_eq!(tasks["tasks"][2]["error"], "output_limit");
}

#[test]
fn payload_failure_codes_never_echo_content_or_create_effects() {
    let p = Project::new();
    let cases = [
        ("NOT_JSON", "payload_json"),
        ("UNKNOWN_STATUS", "payload_status"),
        ("WRONG_TYPE", "payload_schema"),
        ("NUMBER_RESULT", "payload_schema"),
        ("MISSING", "payload_evidence"),
        ("BAD_RECORD", "payload_decisions"),
        ("BAD_QUESTION", "payload_question"),
        ("NOT_JSON BAD_EXIT", "worker_exit"),
    ];
    for (title, _) in cases {
        p.json(&["task", title]);
    }
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["failed"] == cases.len());
    let report = p.json(&["report"]);
    assert_eq!(report["tasks"].as_array().unwrap().len(), cases.len());
    for (i, (_, code)) in cases.iter().enumerate() {
        assert_eq!(report["tasks"][i]["error"], *code);
        assert_eq!(report["attempts"][i]["error"], *code);
        assert!(report["tasks"][i]["result"].is_null());
    }
    assert_eq!(p.json(&["status"])["pending_decisions"], 0);
    assert_eq!(
        p.json(&["decision", "list"])["records"],
        serde_json::json!([])
    );
    for value in [report, p.json(&["log"])] {
        assert!(!value.to_string().contains("fixture-secret"));
    }
}

#[test]
fn report_counts_steps_tools_and_cache_per_launch_route_and_request() {
    let p = Project::new();
    p.json(&["task", "METERED"]);
    p.json(&["task", "METERED_PARTIAL"]);
    p.json(&["send", "--to", "sam,kim", "plain"]);
    p.json(&["start"]);
    p.until(&["status"], |s| {
        s["tasks"]["done"] == 2 && s["deliveries"]["done"] == 2
    });
    p.json(&["stop"]);
    let r = p.json(&["report"]);
    assert!(!r.to_string().contains("fixture-secret"));
    assert!(!p.json(&["log"]).to_string().contains("fixture-secret"));
    let a = &r["attempts"][0];
    assert_eq!(a["steps"], 2);
    assert_eq!(a["tool_calls"], 1);
    assert_eq!(a["input_tokens"], 18);
    assert_eq!(a["output_tokens"], 5);
    assert_eq!(a["cache_read_tokens"], 18);
    assert_eq!(a["cache_write_tokens"], 0);
    let sam = &r["usage"][1];
    assert_eq!(sam["runs"], 3);
    assert_eq!(sam["steps"], 5);
    assert_eq!(sam["tool_calls"], 2);
    assert!(sam["cache_read_tokens"].is_null());
    assert_eq!(sam["known"]["cache_read_tokens"], 18);
    assert_eq!(sam["measured_runs"]["cache_read_tokens"], 1);
    assert_eq!(r["requests"][2]["root"], "x3");
    assert_eq!(r["requests"][2]["runs"], 2);
    assert_eq!(r["requests"][2]["tool_calls"], 0);
    assert!(r["requests"][2]["cache_write_tokens"].is_null());
    p.db().execute("UPDATE events SET data=json_remove(data,'$.steps','$.tool_calls','$.cache_read_tokens','$.cache_write_tokens') WHERE type='worker.measured'",[]).unwrap();
    let old = p.json(&["report"]);
    assert!(old["attempts"][0]["steps"].is_null());
    assert_eq!(old["usage"][1]["measured_runs"]["tool_calls"], 0);
    assert_eq!(old["requests"][0]["input_tokens"], 18);
}

#[test]
fn aborted_measurement_cannot_publish_partial_usage_or_success() {
    let p = Project::new();
    p.db()
        .execute_batch(
            "CREATE TRIGGER reject_measurement BEFORE INSERT ON events
        WHEN NEW.type='worker.measured' BEGIN SELECT RAISE(ABORT,'meter failure'); END;",
        )
        .unwrap();
    p.json(&["task", "METERED"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["supervisor"] == "stopped");
    let r = p.json(&["report"]);
    assert_eq!(r["tasks"][0]["state"], "needs_reconciliation");
    assert!(r["attempts"][0]["steps"].is_null());
    assert!(r["attempts"][0]["input_tokens"].is_null());
    assert_eq!(r["requests"][0]["runs"], 1);
}

#[test]
fn interrupted_child_with_open_descendant_pipes_is_not_a_clean_stop() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "DESCENDANT"]);
    p.json(&["start"]);
    p.until(&["status"], |_| p.0.path().join("child-ready").exists());
    p.json(&["stop"]);
    fs::write(p.0.path().join("release"), "").unwrap();
    assert_eq!(p.json(&["status"])["tasks"]["needs_reconciliation"], 1);
}

#[test]
fn missing_cursor_history_fails_instead_of_skipping_a_gap() {
    let p = Project::new();
    for title in ["one", "two", "three"] {
        p.json(&["task", "--to", "sam", title]);
    }
    p.db()
        .execute("DELETE FROM events WHERE sequence=2", [])
        .unwrap();
    let mut stream = p.stream(&["log", "--follow", "--after", "2"]);
    let result = stream.lines.recv_timeout(WAIT);
    assert!(
        matches!(result, Err(mpsc::RecvTimeoutError::Disconnected)),
        "{result:?}"
    );
    assert_eq!(stream.child.wait().unwrap().code(), Some(1));
}

#[test]
fn answer_context_includes_the_original_question() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "ASK"]);
    p.json(&["start"]);
    p.until(&["decision"], |d| d["decisions"][0]["id"] == "d1");
    p.json(&["decision", "answer", "d1", "alpha"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert!(calls.lines().last().unwrap().contains("Which scope?"));
}

#[test]
fn simultaneous_foreground_and_background_start_have_one_winner() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "SECOND"]);
    let mut foreground = p.stream(&["start", "--foreground"]);
    let start = p.command(&["start"]).output().unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    if start.status.success() {
        assert_eq!(
            foreground.child.try_wait().unwrap().unwrap().code(),
            Some(1)
        );
        let message = BufReader::new(foreground.child.stderr.take().unwrap())
            .lines()
            .next()
            .unwrap()
            .unwrap();
        let error: Value = serde_json::from_str(&message).unwrap();
        assert_eq!(error["error"]["code"], "already_running");
    } else {
        failure(start, "already_running");
    }
    p.json(&["stop"]);
    assert_eq!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}

#[test]
fn provider_delay_survives_restart_and_resume_then_reopens() {
    let p = Project::new();
    p.json(&["task", "--to", "sam", "COOLDOWN"]);
    p.json(&["task", "--to", "sam", "SECOND"]);
    p.json(&["start"]);
    let status = p.until(&["status"], |s| s["blocked_route"] == "test/fixture");
    assert!(status["retry_at"].is_i64());
    p.json(&["stop"]);
    p.json(&["start"]);
    failure(p.command(&["resume"]).output().unwrap(), "provider_backoff");
    assert_eq!(p.json(&["status"])["tasks"]["queued"], 1);
    p.db()
        .execute("UPDATE cooldowns SET retry_at=unixepoch()-1", [])
        .unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    assert_eq!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .count(),
        2
    );
}

#[test]
fn restricted_worker_refuses_to_replace_an_existing_policy() {
    let p = Project::new();
    let state =
        p.0.path()
            .join("state/projects")
            .join(p.json(&["status"])["project_id"].as_str().unwrap());
    let dir = state.join("restricted");
    fs::create_dir(&dir).unwrap();
    let file = dir.join("opencode.json");
    fs::write(&file, "{}").unwrap();
    failure(
        p.command(&["start"]).output().unwrap(),
        "restricted_policy_conflict",
    );
    assert_eq!(fs::read_to_string(file).unwrap(), "{}");
}

#[test]
fn profile_denial_and_restricted_tool_output() {
    let p = Project::new();
    p.json(&["task", "--to", "quiet", "FORBIDDEN"]);
    for profile in ["worktree", "engineering", "deny"] {
        failure(
            p.command(&["start"])
                .env("NOXLET_PROFILE", profile)
                .output()
                .unwrap(),
            "execution_denied",
        );
    }
    assert!(!p.0.path().join("calls").exists());
    let out = p
        .command(&["start"])
        .env("NOXLET_PROFILE", "no-tools")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let b = p.until(&["task", "list"], |b| b["tasks"][0]["state"] == "failed");
    assert_eq!(b["tasks"][0]["error"], "tool_denied");
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn restricted_task_cannot_gain_tools_on_restart() {
    let p = Project::new();
    p.json(&["task", "--to", "quiet", "ASK"]);
    assert!(
        p.command(&["start"])
            .env("NOXLET_PROFILE", "no-tools")
            .output()
            .unwrap()
            .status
            .success()
    );
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    p.json(&["decision", "answer", "d1", "alpha"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn restricted_tool_attempt_is_stopped_before_waiting_for_exit() {
    let p = Project::new();
    p.json(&["task", "--to", "quiet", "FORBIDDEN_LONG"]);
    assert!(
        p.command(&["start"])
            .env("NOXLET_PROFILE", "no-tools")
            .output()
            .unwrap()
            .status
            .success()
    );
    p.until(&["task", "list"], |b| {
        b["tasks"][0]["error"] == "tool_denied"
    });
    assert_eq!(p.json(&["status"])["tasks"]["failed"], 1);
}

mod collaboration;
mod conversations;
mod operator;
mod portable;
mod single;
