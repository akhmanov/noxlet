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
        fs::write(
            project.0.path().join("noxlet.yaml"),
            r#"roles:
  guide: {instructions: First instructions, tools: project, session: fresh}
  observer: {instructions: Use supplied data only}
agents:
  sam: {role: guide}
  kim: {role: guide}
  quiet: {role: observer}
workflows:
  pair: [sam, kim]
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
        p.json(&["task", "--agent", "sam", title]);
    }
    let first = p.stream(&["events", "--follow", "--after", "0"]);
    let event = first.next();
    assert_eq!(event["sequence"], 1);
    assert_eq!(event["type"], "task.queued");
    assert_eq!(event["project_id"], p.json(&["status"])["project_id"]);
    drop(first);
    let resumed = p.stream(&["events", "--follow", "--after", "1"]);
    p.json(&["task", "--agent", "sam", "c"]);
    for n in 2..=3 {
        let event = resumed.next();
        assert_eq!(event["sequence"], n);
        assert_eq!(event["data"]["task_id"], format!("t{n}"));
    }
    p.json(&["task", "--agent", "sam", "d"]);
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
    p.json(&["task", "--agent", "sam", "ASK"]);
    p.json(&["task", "--agent", "sam", "SECOND"]);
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
    p.json(&["task", "--agent", "sam", "ASK"]);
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
    p.json(&["task", "--agent", "sam", "HANG"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["task_id"] == "t1");
    p.json(&["pause"]);
    p.json(&["task", "--agent", "sam", "SECOND"]);
    fs::write(p.0.path().join("release"), "").unwrap();
    let s = p.until(&["status"], |s| s["tasks"]["done"] == 1);
    assert_eq!(s["tasks"]["queued"], 1);
    assert_eq!(s["supervisor"], "paused");
    p.json(&["resume"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    fs::remove_file(p.0.path().join("release")).unwrap();
    p.json(&["task", "--agent", "sam", "HANG"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["task_id"] == "t3");
    p.json(&["stop"]);
    drop(foreground);
    let s = p.json(&["status"]);
    assert_eq!(s["supervisor"], "stopped");
    assert_eq!(s["tasks"]["interrupted"], 1);
}

#[test]
fn lost_supervisor_quarantines_attempt_until_exact_confirmation() {
    let p = Project::new();
    p.json(&["task", "--agent", "sam", "HANG"]);
    p.json(&["task", "--agent", "sam", "SECOND"]);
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
    let reconcile = [
        "backlog",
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
        p.json(&["task", "--agent", "sam", title]);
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
    p.json(&["task", "--agent", "sam", "RETRY"]);
    p.json(&["task", "--agent", "sam", "SECOND"]);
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
    p.json(&["task", "--agent", "sam", "HANG"]);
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
fn stale_question_and_failed_answer_event_preserve_pending_state() {
    let p = Project::new();
    p.json(&["task", "--agent", "sam", "ASK"]);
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
    p.json(&["task", "--agent", "sam", "ASK"]);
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
        p.json(&["task", "--agent", "sam", title]);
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
    p.json(&["task", "--agent", "sam", "DESCENDANT"]);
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
        p.json(&["task", "--agent", "sam", title]);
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
    p.json(&["task", "--agent", "sam", "ASK"]);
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
    p.json(&["task", "--agent", "sam", "SECOND"]);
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
fn provider_delay_survives_restart_and_resume_then_reopens() {
    let p = Project::new();
    p.json(&["task", "--agent", "sam", "COOLDOWN"]);
    p.json(&["task", "--agent", "sam", "SECOND"]);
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
fn lead_prioritizes_urgent_work_then_delegates_other_work() {
    let p = Project::new();
    p.json(&["task", "routine"]);
    p.json(&["task", "URGENT"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    p.json(&["stop"]);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    let mut lines = calls.lines();
    let urgent = lines.next().unwrap();
    assert!(
        urgent.contains("URGENT") && urgent.contains("Role: kim") && !urgent.contains("routine")
    );
    assert!(lines.next().unwrap().contains("Role: sam"));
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
    assert_eq!(choice["role"], "kim");
}

#[test]
fn lead_question_releases_slot_and_answer_informs_both_roles() {
    let p = Project::new();
    p.json(&["task", "CHOICE"]);
    p.json(&["task", "independent"]);
    p.json(&["start"]);
    p.until(&["status"], |s| {
        s["tasks"]["done"] == 1 && s["pending_decisions"] == 1
    });
    p.json(&["stop"]);
    assert_eq!(p.json(&["decisions", "show", "d1"])["requester"], "lead");
    p.json(&["decisions", "answer", "d1", "blue"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert_eq!(calls.lines().count(), 2);
    assert!(calls.lines().last().unwrap().contains("blue"));
    assert_eq!(p.rounds(), 3);
}

#[test]
fn lead_idle_survives_restart_and_new_work_wakes_it() {
    let p = Project::new();
    p.json(&["task", "DEFER"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["lead"]["state"] == "idle");
    p.json(&["stop"]);
    p.json(&["start"]);
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 1);
    p.json(&["resume"]);
    p.until(&["status"], |s| {
        s["lead"]["round"] == 2 && s["lead"]["state"] == "idle"
    });
    p.json(&["task", "URGENT"]);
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
        p.json(&["task", title]);
        p.json(&["start"]);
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
    p.json(&["task", "SLOW"]);
    p.json(&["start"]);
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
fn lost_lead_fences_admission_across_restarts() {
    let p = Project::new();
    p.json(&["task", "SLOW"]);
    let mut child = p.command(&["run"]).spawn().unwrap();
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
    p.json(&["start"]);
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 1);
    assert!(!p.0.path().join("calls").exists());
    p.json(&["stop"]);
    failure(
        p.command(&["reconcile-lead", "1"]).output().unwrap(),
        "confirmation_required",
    );
    failure(
        p.command(&["reconcile-lead", "2", "--confirm-stopped"])
            .output()
            .unwrap(),
        "retry_conflict",
    );
    assert_eq!(
        p.json(&["reconcile-lead", "1", "--confirm-stopped"])["state"],
        "interrupted"
    );
}

#[test]
fn lead_throttle_blocks_new_work_across_restart() {
    let p = Project::new();
    p.json(&["start"]);
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 0);
    p.json(&["task", "LIMITED"]);
    p.json(&["resume"]);
    p.until(&["status"], |s| s["blocked_route"] == "test/fixture");
    p.json(&["stop"]);
    p.json(&["task", "URGENT"]);
    p.json(&["start"]);
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 1);
    assert_eq!(p.json(&["status"])["tasks"]["queued"], 2);
}

#[test]
fn lead_coalesces_events_outside_the_offered_window() {
    let p = Project::new();
    p.json(&["task", "DEFER"]);
    for _ in 1..16 {
        p.json(&["task", "later"]);
    }
    p.json(&["start"]);
    p.until(&["status"], |s| s["lead"]["state"] == "idle");
    p.json(&["task", "URGENT"]);
    p.json(&["stop"]);
    p.json(&["start"]);
    p.json(&["pause"]);
    assert_eq!(p.rounds(), 1);
}

#[test]
fn lead_oversized_input_is_visible_and_does_not_stop_supervision() {
    let p = Project::new();
    p.json(&["task", &"a".repeat(66000)]);
    p.json(&["start"]);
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
        p.command(&["start"]).output().unwrap(),
        "lead_policy_conflict",
    );
    assert_eq!(fs::read_to_string(file).unwrap(), "{}");
}

#[test]
fn profile_denial_and_restricted_tool_output() {
    let p = Project::new();
    p.json(&["task", "--agent", "quiet", "FORBIDDEN"]);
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
    let b = p.until(&["backlog"], |b| b["tasks"][0]["state"] == "failed");
    assert_eq!(b["tasks"][0]["error"], "tool_denied");
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn restricted_task_cannot_gain_tools_on_restart() {
    let p = Project::new();
    p.json(&["task", "--agent", "quiet", "ASK"]);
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
fn restricted_tool_attempt_is_stopped_before_waiting_for_exit() {
    let p = Project::new();
    p.json(&["task", "--agent", "quiet", "FORBIDDEN_LONG"]);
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

mod operator;
mod single;
