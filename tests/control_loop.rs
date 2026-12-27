use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

const WAIT: Duration = Duration::from_secs(8);

struct Project(tempfile::TempDir);

impl Project {
    fn new() -> Self {
        let project = Self(tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap());
        let exe = project.0.path().join("fixture");
        fs::write(&exe, include_str!("fixtures/worker.sh")).unwrap();
        fs::set_permissions(exe, fs::Permissions::from_mode(0o700)).unwrap();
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
            .env("NOXLET_OPENCODE", self.0.path().join("fixture"))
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

    fn lead(&self) {
        let out = self
            .command(&["start"])
            .env("NOXLET_LEAD", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        assert_eq!(self.json(&["status"])["lead"]["enabled"], true);
    }

    fn rounds(&self) -> i64 {
        self.db()
            .query_row("SELECT count(*) FROM lead_rounds", [], |r| r.get(0))
            .unwrap()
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
        let deadline = Instant::now() + WAIT;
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
        p.json(&["backlog", "add", title]);
    }
    let first = p.stream(&["events", "--follow", "--after", "0"]);
    let event = first.next();
    assert_eq!(event["sequence"], 1);
    assert_eq!(event["type"], "task.queued");
    assert_eq!(event["project_id"], p.json(&["status"])["project_id"]);
    drop(first);
    let resumed = p.stream(&["events", "--follow", "--after", "1"]);
    p.json(&["backlog", "add", "c"]);
    for n in 2..=3 {
        let event = resumed.next();
        assert_eq!(event["sequence"], n);
        assert_eq!(event["data"]["task_id"], format!("t{n}"));
    }
    p.json(&["backlog", "add", "d"]);
    assert_eq!(resumed.next()["sequence"], 4);
    failure(
        p.command(&["events", "--follow", "--after", "5"])
            .output()
            .unwrap(),
        "invalid_cursor",
    );
}

#[test]
fn two_tasks_one_offline_answer_and_no_duplicate_after_restart() {
    let p = Project::new();
    p.json(&["backlog", "add", "ASK"]);
    p.json(&["backlog", "add", "SECOND"]);
    let events = p.stream(&["events", "--follow", "--after", "0"]);
    assert_eq!(events.next()["sequence"], 1);
    p.json(&["start"]);
    let tasks = p.until(&["backlog"], |b| b["tasks"][1]["state"] == "done");
    assert_eq!(tasks["tasks"][0]["state"], "waiting");
    assert_eq!(tasks["tasks"][1]["evidence"], "checked");
    let decisions = p.json(&["decisions"]);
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
    let filtered = p.stream(&["decisions", "subscribe", "--after", "0"]);
    assert_eq!(filtered.next(), request);
    let answer = |value: &str| {
        p.command(&["decisions", "answer", "d1", value])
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
        "decisions",
        "subscribe",
        "--after",
        &request["sequence"].to_string(),
    ]);
    assert_eq!(replay.next(), resolved);
    assert_eq!(p.json(&["status"])["supervisor"], "stopped");
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    p.json(&["stop"]);
    let history = p.json(&["decisions", "show", "d1"]);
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
    p.json(&["backlog", "add", "ASK"]);
    p.json(&["start"]);
    p.until(&["decisions"], |d| d["decisions"][0]["id"] == "d1");
    p.json(&["stop"]);
    p.json(&["decisions", "answer", "d1", "alpha"]);
    p.db()
        .execute("UPDATE tasks SET title='changed'", [])
        .unwrap();
    p.json(&["start"]);
    p.until(&["decisions"], |d| d["decisions"][0]["id"] == "d2");
    assert_eq!(p.json(&["decisions", "show", "d1"])["answer"], "alpha");
    assert_eq!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    p.json(&["decisions", "answer", "d2", "beta"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    let last = calls.lines().last().unwrap();
    assert!(last.contains("beta") && !last.contains("alpha"));
}

#[test]
fn provider_requires_operator_trust_and_model_before_probe() {
    let p = Project::new();
    fs::write(
        p.0.path().join("noxlet.toml"),
        "trusted=true\nmodel='test/fixture'\n",
    )
    .unwrap();
    for (name, code) in [
        ("NOXLET_TRUSTED_PROJECT", "untrusted_project"),
        ("NOXLET_MODEL", "missing_model"),
    ] {
        failure(p.command(&["run"]).env_remove(name).output().unwrap(), code);
    }
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn exclusive_owner_pause_resume_and_bounded_stop() {
    let p = Project::new();
    let foreground = p.stream(&["run"]);
    p.until(&["status"], |s| s["supervisor"] == "running");
    failure(p.command(&["start"]).output().unwrap(), "already_running");
    p.json(&["backlog", "add", "HANG"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["task_id"] == "t1");
    p.json(&["pause"]);
    p.json(&["backlog", "add", "SECOND"]);
    fs::write(p.0.path().join("release"), "").unwrap();
    let s = p.until(&["status"], |s| s["tasks"]["done"] == 1);
    assert_eq!(s["tasks"]["queued"], 1);
    assert_eq!(s["supervisor"], "paused");
    p.json(&["resume"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    fs::remove_file(p.0.path().join("release")).unwrap();
    p.json(&["backlog", "add", "HANG"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["task_id"] == "t3");
    p.json(&["stop"]);
    drop(foreground);
    let s = p.json(&["status"]);
    assert_eq!(s["supervisor"], "stopped");
    assert_eq!(s["tasks"]["interrupted"], 1);
}

#[test]
fn lost_supervisor_quarantines_ambiguous_attempt_and_workspace() {
    let p = Project::new();
    p.json(&["backlog", "add", "HANG"]);
    p.json(&["backlog", "add", "SECOND"]);
    let mut foreground = p.stream(&["run"]);
    p.until(&["status"], |_| p.0.path().join("calls").exists());
    foreground.child.kill().unwrap();
    foreground.child.wait().unwrap();
    assert_eq!(
        p.json(&["worker", "list"])["workers"],
        serde_json::json!([])
    );
    assert_eq!(
        p.json(&["backlog"])["tasks"][0]["state"],
        "needs_reconciliation"
    );
    p.json(&["start"]);
    let status = p.json(&["status"]);
    fs::write(p.0.path().join("release"), "").unwrap();
    assert_eq!(status["tasks"]["needs_reconciliation"], 1);
    assert_eq!(status["tasks"]["queued"], 1);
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
        p.json(&["backlog", "add", title]);
    }
    p.json(&["start"]);
    let s = p.until(&["status"], |s| s["blocked_route"] == "test/fixture");
    assert_eq!(s["tasks"]["failed"], 4);
    assert_eq!(s["tasks"]["queued"], 1);
    assert!(!p.json(&["backlog"]).to_string().contains("secret-value"));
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
    p.json(&["backlog", "add", "RETRY"]);
    p.json(&["backlog", "add", "SECOND"]);
    p.json(&["start"]);
    let status = p.until(&["status"], |s| s["blocked_route"] == "test/fixture");
    assert_eq!(status["tasks"]["queued"], 1);
}

#[test]
fn reject_incompatible_adapter_before_ready() {
    let p = Project::new();
    fs::write(
        p.0.path().join("fixture"),
        "#!/bin/sh\ncase $1 in --version) echo 'opencode v2.1.1';; *) echo 'no json flag';; esac\n",
    )
    .unwrap();
    failure(
        p.command(&["start"]).output().unwrap(),
        "unsupported_adapter",
    );
    assert_eq!(p.json(&["status"])["supervisor"], "stopped");
}

#[test]
fn stale_generation_cannot_finish_a_later_attempt() {
    let p = Project::new();
    p.json(&["backlog", "add", "HANG"]);
    let foreground = p.stream(&["run"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["task_id"] == "t1");
    p.db()
        .execute("UPDATE tasks SET generation=generation+1", [])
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
fn migration_reopens_the_queue_and_preserves_history() {
    let p = Project::new();
    p.json(&["backlog", "add", "prior"]);
    p.db()
        .execute_batch(
            "DROP TABLE deliveries; DROP TABLE discussions; DROP TABLE workspaces; DROP TABLE cooldowns;
             ALTER TABLE tasks DROP COLUMN restricted;
             ALTER TABLE tasks DROP COLUMN mission; ALTER TABLE supervisor DROP COLUMN profile;
             ALTER TABLE lead_rounds DROP COLUMN mission; DROP TABLE missions; DROP TABLE goals;
             ALTER TABLE tasks DROP COLUMN workflow;
             DROP TABLE lead_rounds; DROP TABLE decisions; DROP TABLE runs; DROP TABLE supervisor;
        ALTER TABLE tasks DROP COLUMN generation; ALTER TABLE tasks DROP COLUMN evidence;
        ALTER TABLE tasks DROP COLUMN error; PRAGMA user_version=1;",
        )
        .unwrap();
    p.json(&["init"]);
    assert_eq!(p.json(&["backlog"])["tasks"][0]["title"], "prior");
    let stream = p.stream(&["events", "--follow", "--after", "0"]);
    assert_eq!(stream.next()["data"]["task_id"], "t1");
}

#[test]
fn stale_question_and_failed_answer_event_preserve_pending_state() {
    let p = Project::new();
    p.json(&["backlog", "add", "ASK"]);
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
        p.command(&["decisions", "answer", "d1", "alpha"])
            .output()
            .unwrap()
    };
    failure(answer(), "database_error");
    assert_eq!(p.json(&["decisions", "show", "d1"])["state"], "pending");
    assert_eq!(p.json(&["status"])["tasks"]["waiting"], 1);
    db.execute_batch("DROP TRIGGER reject_resolution; UPDATE tasks SET title='revised';")
        .unwrap();
    failure(answer(), "decision_conflict");
    p.json(&["start"]);
    p.until(&["decisions"], |d| d["decisions"][0]["id"] == "d2");
    assert_eq!(p.json(&["decisions", "show", "d1"])["state"], "superseded");
}

#[test]
fn worker_cannot_repeat_questions_without_bound() {
    let p = Project::new();
    p.json(&["backlog", "add", "ASK"]);
    p.json(&["start"]);
    for id in ["d1", "d2", "d3"] {
        p.until(&["decisions"], |d| d["decisions"][0]["id"] == id);
        p.json(&["decisions", "answer", id, "more"]);
    }
    p.until(&["backlog"], |b| b["tasks"][0]["error"] == "attempt_limit");
    assert_eq!(p.json(&["status"])["pending_decisions"], 0);
}

#[test]
fn worker_rejects_mixed_sessions_duplicate_results_and_unbounded_output() {
    let p = Project::new();
    for title in ["MIXED", "DUPLICATE", "OVERFLOW", "VERBOSE"] {
        p.json(&["backlog", "add", title]);
    }
    p.json(&["start"]);
    p.until(&["backlog"], |b| b["tasks"][3]["state"] == "done");
    let tasks = p.json(&["backlog"]);
    assert_eq!(tasks["tasks"][0]["error"], "invalid_output");
    assert_eq!(tasks["tasks"][1]["error"], "invalid_payload");
    assert_eq!(tasks["tasks"][2]["error"], "output_limit");
}

#[test]
fn interrupted_child_with_open_descendant_pipes_is_not_a_clean_stop() {
    let p = Project::new();
    p.json(&["backlog", "add", "DESCENDANT"]);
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
        p.json(&["backlog", "add", title]);
    }
    p.db()
        .execute("DELETE FROM events WHERE sequence=2", [])
        .unwrap();
    let mut stream = p.stream(&["events", "--follow", "--after", "2"]);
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
    p.json(&["backlog", "add", "ASK"]);
    p.json(&["start"]);
    p.until(&["decisions"], |d| d["decisions"][0]["id"] == "d1");
    p.json(&["decisions", "answer", "d1", "alpha"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert!(calls.lines().last().unwrap().contains("Which scope?"));
}

#[test]
fn simultaneous_foreground_and_background_start_have_one_winner() {
    let p = Project::new();
    p.json(&["backlog", "add", "SECOND"]);
    let mut foreground = p.stream(&["run"]);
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
fn lead_prioritizes_review_then_delegates_other_work() {
    let p = Project::new();
    p.json(&["backlog", "add", "routine"]);
    p.json(&["backlog", "add", "URGENT"]);
    p.lead();
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    p.json(&["stop"]);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    let mut lines = calls.lines();
    let urgent = lines.next().unwrap();
    assert!(
        urgent.contains("URGENT")
            && urgent.contains("Role: reviewer")
            && !urgent.contains("routine")
    );
    assert!(lines.next().unwrap().contains("Role: analyst"));
    assert_eq!(p.rounds(), 2);
    let db = p.db();
    let data: String = db
        .query_row(
            "SELECT data FROM events WHERE type='lead.delegated' ORDER BY sequence LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let choice: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(choice["task_id"], "t2");
    assert_eq!(choice["reason"], "Higher impact");
    assert_eq!(choice["role"], "reviewer");
}

#[test]
fn lead_question_releases_slot_and_answer_informs_both_roles() {
    let p = Project::new();
    p.json(&["backlog", "add", "CHOICE"]);
    p.json(&["backlog", "add", "independent"]);
    p.lead();
    p.until(&["status"], |s| {
        s["tasks"]["done"] == 1 && s["pending_decisions"] == 1
    });
    p.json(&["stop"]);
    assert_eq!(p.json(&["decisions", "show", "d1"])["requester"], "lead");
    p.json(&["decisions", "answer", "d1", "blue"]);
    p.lead();
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert_eq!(calls.lines().count(), 2);
    assert!(calls.lines().last().unwrap().contains("blue"));
    assert_eq!(p.rounds(), 3);
}

#[test]
fn lead_idle_survives_restart_and_new_work_wakes_it() {
    let p = Project::new();
    p.json(&["backlog", "add", "DEFER"]);
    p.lead();
    p.until(&["status"], |s| s["lead"]["state"] == "idle");
    p.json(&["stop"]);
    p.lead();
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 1);
    p.json(&["resume"]);
    p.until(&["status"], |s| {
        s["lead"]["round"] == 2 && s["lead"]["state"] == "idle"
    });
    p.json(&["backlog", "add", "URGENT"]);
    p.until(&["status"], |s| {
        s["tasks"]["done"] == 1 && s["lead"]["state"] == "idle"
    });
    assert_eq!(p.rounds(), 4);
    assert_eq!(p.json(&["backlog"])["tasks"][0]["state"], "queued");
}

#[test]
fn lead_cannot_escalate_or_claim_unoffered_work() {
    for title in ["ESCALATE", "UNKNOWN", "SELF_APPROVE", "TOOL"] {
        let p = Project::new();
        p.json(&["backlog", "add", title]);
        p.lead();
        p.until(&["status"], |s| s["lead"]["state"] == "rejected");
        p.json(&["stop"]);
        assert_eq!(p.rounds(), 1);
        assert_eq!(p.json(&["status"])["tasks"]["queued"], 1);
        assert!(!p.0.path().join("calls").exists());
    }
}

#[test]
fn lead_stale_proposal_cannot_dispatch() {
    let p = Project::new();
    p.json(&["backlog", "add", "SLOW"]);
    p.lead();
    p.until(&["worker", "list"], |s| s["workers"][0]["role"] == "lead");
    p.json(&["pause"]);
    p.db()
        .execute("UPDATE tasks SET title='DEFER'", [])
        .unwrap();
    p.until(&["status"], |s| s["lead"]["state"] == "rejected");
    p.json(&["resume"]);
    p.until(&["status"], |s| s["lead"]["state"] == "idle");
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn fifo_requires_no_lead_and_checkout_cannot_enable_one() {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.toml"), "lead=true").unwrap();
    p.json(&["backlog", "add", "routine"]);
    p.json(&["backlog", "add", "URGENT"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    assert_eq!(p.rounds(), 0);
    assert!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .contains("routine")
    );
}

#[test]
fn lost_lead_fences_fifo_and_lead_restarts() {
    let p = Project::new();
    p.json(&["backlog", "add", "SLOW"]);
    let mut child = p.command(&["run"]).env("NOXLET_LEAD", "1").spawn().unwrap();
    p.until(&["worker", "list"], |s| s["workers"][0]["role"] == "lead");
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(p.json(&["status"])["lead"]["state"], "needs_reconciliation");
    p.json(&["start"]);
    p.json(&["pause"]);
    let status = p.json(&["status"]);
    assert_eq!(status["lead"]["state"], "needs_reconciliation");
    assert_eq!(status["tasks"]["queued"], 1);
    p.json(&["stop"]);
    p.lead();
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 1);
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn lead_throttle_blocks_new_work_across_restart() {
    let p = Project::new();
    p.lead();
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 0);
    p.json(&["backlog", "add", "LIMITED"]);
    p.json(&["resume"]);
    p.until(&["status"], |s| s["blocked_route"] == "test/fixture");
    p.json(&["stop"]);
    p.json(&["backlog", "add", "URGENT"]);
    p.lead();
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 1);
    assert_eq!(p.json(&["status"])["tasks"]["queued"], 2);
}

#[test]
fn lead_coalesces_events_outside_the_offered_window() {
    let p = Project::new();
    p.json(&["backlog", "add", "DEFER"]);
    for _ in 1..16 {
        p.json(&["backlog", "add", "later"]);
    }
    p.lead();
    p.until(&["status"], |s| s["lead"]["state"] == "idle");
    p.json(&["backlog", "add", "URGENT"]);
    p.json(&["stop"]);
    p.lead();
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 1);
}

#[test]
fn lead_oversized_input_is_visible_and_does_not_stop_supervision() {
    let p = Project::new();
    p.json(&["backlog", "add", &"a".repeat(66000)]);
    p.lead();
    let status = p.until(&["status"], |s| {
        s["lead"]["reason"] == "lead_input_limit" || s["supervisor"] == "stopped"
    });
    assert_eq!(status["supervisor"], "running");
    assert_eq!(status["lead"]["state"], "rejected");
    assert_eq!(status["tasks"]["queued"], 1);
}

#[test]
fn lead_refuses_to_replace_an_existing_policy() {
    let p = Project::new();
    let state =
        p.0.path()
            .join("state/projects")
            .join(p.json(&["status"])["project_id"].as_str().unwrap());
    let dir = state.join("lead");
    fs::create_dir(&dir).unwrap();
    let file = dir.join("opencode.json");
    fs::write(&file, "{}").unwrap();
    failure(
        p.command(&["start"])
            .env("NOXLET_LEAD", "1")
            .output()
            .unwrap(),
        "lead_policy_conflict",
    );
    assert_eq!(fs::read_to_string(file).unwrap(), "{}");
}

impl Project {
    fn reviewed(&self, title: &str, limit: u8) {
        fs::write(
            self.0.path().join("noxlet.toml"),
            format!("[workflows.checked]\nsteps=['analyst','reviewer']\nmax_rework={limit}\n"),
        )
        .unwrap();
        let task = self.json(&["backlog", "add", title, "--workflow", "checked"]);
        assert_eq!(task["workflow"]["step"], "analyst");
        assert_eq!(task["workflow"]["max_rework"], limit);
    }
}

#[test]
fn workflow_rejects_undeclared_or_unsafe_steps_without_side_effects() {
    let p = Project::new();
    for spec in [
        "",
        "steps=['reviewer','analyst']\nmax_rework=1",
        "steps=['analyst','reviewer']\nmax_rework=2",
        "steps=['analyst','reviewer']\nmax_rework=0\ncommand='run'",
    ] {
        fs::write(
            p.0.path().join("noxlet.toml"),
            format!("[workflows.checked]\n{spec}"),
        )
        .unwrap();
        failure(
            p.command(&["backlog", "add", "test", "--workflow", "checked"])
                .output()
                .unwrap(),
            "invalid_workflow",
        );
    }
    failure(
        p.command(&["backlog", "add", "test", "--workflow", "missing"])
            .output()
            .unwrap(),
        "invalid_workflow",
    );
    assert_eq!(p.json(&["backlog"])["tasks"], serde_json::json!([]));
    assert_eq!(
        p.db()
            .query_row("SELECT count(*) FROM events", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn workflow_lead_review_rework_survives_restart() {
    let p = Project::new();
    p.reviewed("CORRECT", 1);
    fs::write(p.0.path().join("noxlet.toml"), "").unwrap();
    p.lead();
    p.until(&["status"], |_| p.0.path().join("review-ready").exists());
    p.json(&["pause"]);
    fs::write(p.0.path().join("release"), "").unwrap();
    let b = p.until(&["backlog"], |b| b["tasks"][0]["workflow"]["reworks"] == 1);
    let task = &b["tasks"][0];
    assert!(task["evidence"].is_null());
    assert_eq!(task["workflow"]["feedback"], "Check boundary");
    assert_eq!(task["workflow"]["step"], "analyst");
    p.json(&["stop"]);
    p.lead();
    let b = p.until(&["backlog"], |b| b["tasks"][0]["state"] == "done");
    assert_eq!(b["tasks"][0]["evidence"], "corrected draft");
    assert_eq!(
        b["tasks"][0]["workflow"]["review"],
        "Verified independently"
    );
    assert_eq!(p.rounds(), 1);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert_eq!(calls.lines().count(), 4);
    let db = p.db();
    let roles: String = db
        .query_row(
            "SELECT group_concat(role,',' ORDER BY generation) FROM runs",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(roles, "analyst,reviewer,analyst,reviewer");
    for event in ["workflow.rework", "workflow.approved", "task.done"] {
        assert_eq!(
            db.query_row("SELECT count(*) FROM events WHERE type=?1", [event], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap(),
            1
        );
    }
}

#[test]
fn workflow_reviewer_question_resumes_same_draft_offline() {
    let p = Project::new();
    p.reviewed("CLARIFY", 1);
    p.json(&["start"]);
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    assert_eq!(
        p.json(&["decisions", "show", "d1"])["requester"],
        "reviewer"
    );
    p.json(&["decisions", "answer", "d1", "include edges"]);
    p.json(&["start"]);
    let b = p.until(&["backlog"], |b| b["tasks"][0]["state"] == "done");
    assert_eq!(b["tasks"][0]["evidence"], "initial draft");
    assert_eq!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .count(),
        3
    );
}

#[test]
fn workflow_cannot_self_approve_or_exceed_its_budget() {
    for (title, limit, code, count) in [
        ("FORGED", 1, "invalid_verdict", 1),
        ("SAME_SESSION", 1, "reused_session", 2),
        ("NO_VERDICT", 1, "invalid_verdict", 2),
        ("REDO", 0, "rework_limit", 2),
        ("REDO", 1, "rework_limit", 4),
    ] {
        let p = Project::new();
        p.reviewed(title, limit);
        p.json(&["start"]);
        let b = p.until(&["backlog"], |b| b["tasks"][0]["state"] == "failed");
        assert_eq!(b["tasks"][0]["error"], code, "{title}");
        assert!(b["tasks"][0]["evidence"].is_null());
        assert_eq!(
            fs::read_to_string(p.0.path().join("calls"))
                .unwrap()
                .lines()
                .count(),
            count
        );
    }
}

#[test]
fn workflow_changed_instruction_cannot_publish_previous_draft() {
    let p = Project::new();
    p.reviewed("CORRECT", 1);
    p.json(&["start"]);
    p.until(&["status"], |_| p.0.path().join("review-ready").exists());
    p.db()
        .execute("UPDATE tasks SET title='revised'", [])
        .unwrap();
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["decisions", "answer", "d1", "continue"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    let fresh = calls.lines().nth(2).unwrap();
    assert!(fresh.contains("Role: analyst") && !fresh.contains("initial draft"));
}

#[test]
fn workflow_approval_and_publication_roll_back_together() {
    let p = Project::new();
    p.reviewed("regular", 1);
    let db = p.db();
    db.execute_batch(
        "CREATE TRIGGER reject_done BEFORE INSERT ON events WHEN NEW.type='task.done'
        BEGIN SELECT RAISE(ABORT,'rollback'); END;",
    )
    .unwrap();
    let mut foreground = p.stream(&["run"]);
    assert!(matches!(
        foreground.lines.recv_timeout(WAIT),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
    assert_eq!(foreground.child.wait().unwrap().code(), Some(1));
    let b = p.json(&["backlog"]);
    assert_eq!(b["tasks"][0]["state"], "needs_reconciliation");
    assert!(b["tasks"][0]["evidence"].is_null());
    assert!(b["tasks"][0]["workflow"]["review"].is_null());
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM events WHERE type='workflow.approved'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
}

#[test]
fn workflow_lead_cannot_skip_analyst() {
    let p = Project::new();
    p.json(&["backlog", "add", "routine"]);
    p.reviewed("URGENT", 1);
    p.lead();
    p.until(&["status"], |s| s["lead"]["state"] == "rejected");
    assert_eq!(p.json(&["status"])["tasks"]["queued"], 2);
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn workflow_review_question_reserves_room_for_a_verdict() {
    let p = Project::new();
    p.reviewed("CLARIFY", 1);
    p.json(&["start"]);
    for id in ["d1", "d2"] {
        p.until(&["decisions"], |s| s["decisions"][0]["id"] == id);
        p.json(&["decisions", "answer", id, "more"]);
    }
    let b = p.until(&["backlog"], |b| b["tasks"][0]["state"] == "failed");
    assert_eq!(b["tasks"][0]["error"], "attempt_limit");
    assert!(b["tasks"][0]["evidence"].is_null());
    assert_eq!(p.json(&["status"])["pending_decisions"], 0);
}

#[test]
fn workflow_question_cannot_reuse_the_author_session() {
    let p = Project::new();
    p.reviewed("CLARIFY SAME_SESSION", 1);
    p.json(&["start"]);
    let b = p.until(&["backlog"], |b| {
        matches!(b["tasks"][0]["state"].as_str(), Some("failed" | "waiting"))
    });
    assert_eq!(b["tasks"][0]["error"], "reused_session");
    assert_eq!(p.json(&["status"])["pending_decisions"], 0);
}

#[test]
fn workflow_does_not_request_input_when_review_cannot_fit() {
    let p = Project::new();
    p.reviewed("REPEAT_QUERY", 1);
    p.json(&["start"]);
    for id in ["d1", "d2"] {
        p.until(&["decisions"], |s| s["decisions"][0]["id"] == id);
        p.json(&["decisions", "answer", id, "more"]);
    }
    let b = p.until(&["backlog"], |b| {
        matches!(b["tasks"][0]["state"].as_str(), Some("failed" | "waiting"))
    });
    assert_eq!(b["tasks"][0]["error"], "attempt_limit");
    assert_eq!(p.json(&["status"])["pending_decisions"], 0);
}

impl Project {
    fn mission(&self, goal: &str, budget: &str) {
        fs::write(
            self.0.path().join("noxlet.toml"),
            "[workflows.checked]\nsteps=['analyst','reviewer']\nmax_rework=1\n",
        )
        .unwrap();
        let g = self.json(&["goals", "add", goal, "--criteria", "verified result"]);
        assert_eq!(g["id"], "g1");
        assert_eq!(
            self.json(&["goals"])["goals"][0]["criteria"],
            "verified result"
        );
        let m = self.json(&[
            "missions",
            "add",
            "g1",
            "--budget",
            budget,
            "--workflow",
            "checked",
        ]);
        assert_eq!(m["id"], "m1");
    }
}

#[test]
fn mission_choice_review_rework_and_idle() {
    let p = Project::new();
    p.mission("Improve recovery", "3");
    p.json(&["start"]);
    p.json(&["stop"]);
    assert_eq!(p.rounds(), 0);
    p.lead();
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    let task = p.json(&["backlog"])["tasks"][0].clone();
    assert_eq!(task["mission_id"], "m1");
    assert_eq!(task["workflow"]["name"], "checked");
    p.json(&["decisions", "discuss", "d1", "Consider both options"]);
    let d = p.json(&["decisions", "show", "d1"]);
    assert_eq!(d["discussion"][0], "Consider both options");
    assert_eq!(d["state"], "pending");
    assert!(d["answer"].is_null());
    assert_eq!(p.json(&["status"])["tasks"]["waiting"], 1);
    p.json(&["decisions", "answer", "d1", "keep original"]);
    failure(
        p.command(&["decisions", "discuss", "d1", "change"])
            .output()
            .unwrap(),
        "decision_conflict",
    );
    p.lead();
    p.until(&["missions"], |s| s["missions"][0]["last_result"] == "idle");
    let b = p.json(&["backlog"]);
    assert_eq!(b["tasks"][0]["evidence"], "corrected draft");
    assert_eq!(b["tasks"][0]["workflow"]["reworks"], 1);
    assert_eq!(p.json(&["missions"])["missions"][0]["remaining"], 1);
    let rounds = p.rounds();
    p.json(&["stop"]);
    p.lead();
    p.json(&["pause"]);
    assert_eq!(p.rounds(), rounds);
    assert_eq!(p.json(&["status"])["workers"], serde_json::json!([]));
}

#[test]
fn mission_deduplicates_and_honors_budget() {
    let p = Project::new();
    p.mission("DUP_GOAL", "1");
    p.json(&["backlog", "add", "Check   recovery"]);
    p.lead();
    p.until(&["missions"], |s| {
        s["missions"][0]["last_result"] == "duplicate"
    });
    failure(
        p.command(&["missions", "wake", "m1"]).output().unwrap(),
        "mission_unavailable",
    );
    assert_eq!(p.json(&["backlog"])["tasks"].as_array().unwrap().len(), 1);
}

#[test]
fn mission_disabled_in_flight_discards_proposal() {
    let p = Project::new();
    p.mission("SLOW_GOAL", "2");
    p.lead();
    p.until(&["worker", "list"], |s| s["workers"][0]["role"] == "lead");
    p.json(&["missions", "disable", "m1"]);
    p.until(&["missions"], |s| {
        s["missions"][0]["last_result"] == "cancelled"
    });
    assert_eq!(p.json(&["backlog"])["tasks"], serde_json::json!([]));
}

#[test]
fn profile_denial_and_restricted_tool_output() {
    let p = Project::new();
    p.json(&["backlog", "add", "FORBIDDEN"]);
    failure(
        p.command(&["start"])
            .env("NOXLET_PROFILE", "deny")
            .output()
            .unwrap(),
        "execution_denied",
    );
    assert!(!p.0.path().join("calls").exists());
    let out = p
        .command(&["start"])
        .env("NOXLET_PROFILE", "no-tools")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let b = p.until(&["backlog"], |b| b["tasks"][0]["state"] == "failed");
    assert_eq!(b["tasks"][0]["error"], "tool_denied");
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn provider_delay_survives_restart_and_resume_then_reopens() {
    let p = Project::new();
    p.json(&["backlog", "add", "COOLDOWN"]);
    p.json(&["backlog", "add", "SECOND"]);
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
fn worktree_runs_at_committed_head_and_protects_edits() {
    let p = Project::new();
    let root = p.0.path();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .current_dir(root)
            .env_clear()
            .env("HOME", root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    };
    git(&["init", "-q"]);
    fs::write(root.join("input"), "committed").unwrap();
    git(&["add", "input"]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=test@example.invalid",
        "commit",
        "-qm",
        "base",
    ]);
    fs::write(root.join("input"), "human edit").unwrap();
    p.reviewed("CHECKOUT", 1);
    let out = p
        .command(&["start"])
        .env("NOXLET_PROFILE", "worktree")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let b = p.until(&["backlog"], |b| b["tasks"][0]["state"] == "done");
    assert_eq!(b["tasks"][0]["evidence"], "initial draft");
    assert_eq!(
        fs::read_to_string(root.join("input")).unwrap(),
        "human edit"
    );
    assert!(!root.join("calls").exists());
    assert_eq!(p.json(&["status"])["profile"], "worktree");
    p.json(&[
        "backlog",
        "add",
        "CHECKOUT CLARIFY",
        "--workflow",
        "checked",
    ]);
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    let path: String = p
        .db()
        .query_row("SELECT path FROM workspaces WHERE task=2", [], |r| r.get(0))
        .unwrap();
    let input = std::path::Path::new(&path).join("input");
    fs::write(&input, "reviewer edit").unwrap();
    p.json(&["decisions", "answer", "d1", "include edges"]);
    p.json(&["start"]);
    let b = p.until(&["backlog"], |b| b["tasks"][1]["state"] == "failed");
    assert_eq!(b["tasks"][1]["error"], "workspace_conflict");
    assert_eq!(fs::read_to_string(input).unwrap(), "reviewer edit");
}

#[test]
fn mission_question_rollback_quarantines_search() {
    let p = Project::new();
    p.mission("Improve recovery", "2");
    let db = p.db();
    db.execute_batch("CREATE TRIGGER reject_question BEFORE INSERT ON events WHEN NEW.type='decision.requested' BEGIN SELECT RAISE(ABORT,'rollback'); END;").unwrap();
    p.lead();
    p.until(&["status"], |s| s["supervisor"] == "stopped");
    assert_eq!(p.json(&["backlog"])["tasks"], serde_json::json!([]));
    p.lead();
    assert_eq!(
        p.json(&["missions"])["missions"][0]["last_result"],
        "needs_reconciliation"
    );
    assert_eq!(p.rounds(), 1);
}

#[test]
fn restricted_task_cannot_gain_tools_on_restart() {
    let p = Project::new();
    p.json(&["backlog", "add", "ASK"]);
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
    p.json(&["decisions", "answer", "d1", "alpha"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn mission_worker_receives_goal_and_criteria() {
    let p = Project::new();
    p.mission("Context check", "1");
    p.lead();
    let b = p.until(&["backlog"], |b| {
        matches!(b["tasks"][0]["state"].as_str(), Some("failed" | "done"))
    });
    assert_eq!(b["tasks"][0]["state"], "done");
}

#[test]
fn restricted_tool_attempt_is_stopped_before_waiting_for_exit() {
    let p = Project::new();
    p.json(&["backlog", "add", "FORBIDDEN_LONG"]);
    assert!(
        p.command(&["start"])
            .env("NOXLET_PROFILE", "no-tools")
            .output()
            .unwrap()
            .status
            .success()
    );
    p.until(&["backlog"], |b| b["tasks"][0]["error"] == "tool_denied");
    assert_eq!(p.json(&["status"])["tasks"]["failed"], 1);
}

#[test]
fn mission_can_be_woken_after_idle_but_never_refills_its_budget() {
    let p = Project::new();
    p.mission("MISSION_RESULT", "2");
    p.lead();
    p.until(&["missions"], |m| m["missions"][0]["last_result"] == "idle");
    p.json(&["missions", "wake", "m1"]);
    p.until(&["missions"], |m| {
        m["missions"][0]["remaining"] == 0 && m["missions"][0]["last_result"] == "idle"
    });
    p.json(&["stop"]);
    failure(
        p.command(&["missions", "wake", "m1"]).output().unwrap(),
        "mission_unavailable",
    );
    assert_eq!(p.rounds(), 2);
}

#[test]
fn mission_rechecks_duplicates_after_concurrent_manual_intake() {
    let p = Project::new();
    p.mission("SLOW_GOAL", "1");
    p.lead();
    p.until(&["worker", "list"], |s| s["workers"][0]["role"] == "lead");
    p.json(&["pause"]);
    p.json(&["backlog", "add", "Cancel Me"]);
    p.until(&["missions"], |m| {
        m["missions"][0]["last_result"] == "duplicate"
    });
    assert_eq!(p.json(&["backlog"])["tasks"].as_array().unwrap().len(), 1);
}

#[test]
fn throttled_discovery_retries_only_with_remaining_budget() {
    let p = Project::new();
    p.mission("COOL_GOAL", "2");
    p.lead();
    p.until(&["status"], |s| s["blocked_route"] == "test/fixture");
    assert_eq!(p.json(&["missions"])["missions"][0]["ready"], true);
    p.db()
        .execute("UPDATE cooldowns SET retry_at=unixepoch()-1", [])
        .unwrap();
    p.until(&["missions"], |m| {
        m["missions"][0]["remaining"] == 0 && m["missions"][0]["last_result"] == "rejected"
    });
    p.json(&["stop"]);
    assert_eq!(p.rounds(), 2);
}

mod engineering;
