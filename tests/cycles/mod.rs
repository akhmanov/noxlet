use super::*;

#[test]
fn failed_child_requires_operator_disposition_even_after_replacement() {
    let p = Project::new();
    configure(&p);
    p.json(&create("6", "CAPTURE_HANG"));
    p.json(&["start"]);
    let token = active(&p);
    for title in ["BAD_EXIT", "replacement"] {
        assert!(
            p.command(&["task", "--to", "kim", title])
                .env("NOXLET_CALLER", &token)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    fs::write(p.0.path().join("release"), "").unwrap();
    p.inspect_and_resume("t2");
    p.until(&["status"], |s| {
        s["tasks"]["done"] == 2 && s["tasks"]["failed"] == 1
    });
    p.json(&["stop"]);
    assert_eq!(p.json(&["cycle", "show", "c1"])["reason"], "recovery");
    let args = [
        "cycle",
        "resolve",
        "c1",
        "t2",
        "--generation",
        "1",
        "--replacement",
        "t3",
        "--reason",
        "Equivalent check passed",
    ];
    let mut stale = args;
    stale[5] = "2";
    failure(p.command(&stale).output().unwrap(), "cycle_conflict");
    let mut wrong = args;
    wrong[7] = "t1";
    failure(p.command(&wrong).output().unwrap(), "cycle_conflict");
    let result = p.json(&args);
    assert_eq!(result["state"], "finished");
    assert_eq!(p.json(&["status"])["resolved_failures"], 1);
    assert_eq!(
        p.json(&["task", "list"])["tasks"][1]["resolution"],
        result["resolved"][0]["record"]
    );
    assert_eq!(result["charged"], 3);
    assert_eq!(result["resolved"][0]["replacement"], "t3");
    assert_eq!(p.json(&["task", "show", "t2"])["state"], "failed");
    failure(
        p.command(&["task", "retry", "t2"]).output().unwrap(),
        "cycle_closed",
    );
    assert_eq!(p.json(&["report"])["attention"][0]["job"], "t2");
}

fn create<'a>(limit: &'a str, title: &'a str) -> [&'a str; 13] {
    [
        "cycle",
        "create",
        "--key",
        "week",
        "--to",
        "sam",
        "--for-hours",
        "168",
        "--max-runs",
        limit,
        "--report-every-hours",
        "24",
        title,
    ]
}

#[test]
fn addressed_notes_share_the_grant_but_independent_requests_do_not() {
    let p = Project::new();
    p.json(&create("2", "objective"));
    let post = [
        "send", "--key", "scope", "--task", "t1", "--to", "kim", "note",
    ];
    let receipt = p.json(&post);
    assert_eq!(receipt["series"], "c1");
    assert_eq!(p.json(&["cycle", "show", "c1"])["remaining"], 0);
    failure(
        p.command(&["ask", "--task", "t1", "--to", "kim", "extra"])
            .output()
            .unwrap(),
        "run_limit",
    );
    p.json(&["send", "--thread", "th1", "--to", "kim", "independent"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 2);
    p.json(&["stop"]);
    assert_eq!(p.json(&["cycle", "show", "c1"])["charged"], 2);
    assert_eq!(p.json(&post), receipt);
    let report = p.json(&["report"]);
    assert_eq!(report["attempts"][1]["series"], "c1");
    assert_eq!(report["outside_series"], 1);
    let c = p.json(&create_other("cancelled"));
    p.json(&["cycle", "cancel", c["id"].as_str().unwrap()]);
    let t = c["root"].as_str().unwrap();
    failure(
        p.command(&["send", "--task", t, "--to", "sam", "late"])
            .output()
            .unwrap(),
        "cycle_closed",
    );
    p.json(&["send", "--task", t, "context only"]);
    assert_eq!(p.json(&["status"])["ready"], 0);
}

fn create_other(title: &str) -> [&str; 13] {
    let mut args = create("2", title);
    args[3] = "other";
    args
}

#[test]
fn closed_grants_do_not_solicit_impossible_answers() {
    for cancel in [true, false] {
        let p = Project::new();
        p.json(&create("4", "ASK"));
        p.json(&["start"]);
        p.until(&["status"], |s| s["pending_decisions"] == 1);
        p.json(&["stop"]);
        p.json(&["decision", "discuss", "d1", "Check context"]);
        p.json(&[
            "task",
            "--thread",
            "th1",
            "--require-approval",
            "Independent",
        ]);
        assert_eq!(p.json(&["status"])["pending_decisions"], 2);
        if cancel {
            p.json(&["cycle", "cancel", "c1"]);
        } else {
            p.db()
                .execute_batch("UPDATE series SET expires=unixepoch()-1")
                .unwrap();
        }
        let before = p.json(&["log"]);
        let status = p.json(&["status"]);
        assert_eq!(status["pending_decisions"], 1, "{status}");
        assert_eq!(status["cycles"][0]["operator_required"], false);
        let pending = p.json(&["decision"]);
        assert_eq!(pending["decisions"].as_array().unwrap().len(), 1);
        assert_eq!(pending["decisions"][0]["id"], "d2");
        let detail = p.json(&["decision", "show", "d1"]);
        assert_eq!(detail["state"], "closed");
        assert_eq!(detail["discussion"][0], "Check context");
        assert!(detail["answer"].is_null());
        let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .current_dir(p.0.path())
            .env_clear()
            .env("NOXLET_HOME", p.0.path().join("state"))
            .args(["decision", "show", "d1"])
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(
            out.status.success() && text.contains("closed") && !text.contains("decision answer"),
            "{text}"
        );
        failure(
            p.command(&["decision", "answer", "d1", "alpha"])
                .output()
                .unwrap(),
            "cycle_closed",
        );
        failure(
            p.command(&["decision", "discuss", "d1", "late"])
                .output()
                .unwrap(),
            "cycle_closed",
        );
        assert_eq!(p.json(&["log"]), before);
        p.json(&["decision", "answer", "d2", "reject"]);
        p.json(&["start"]);
        let report = p.until(&["cycle", "report", "c1"], |r| {
            r["reports"]
                .as_array()
                .unwrap()
                .last()
                .is_some_and(|s| s["kind"] == "final")
        });
        p.json(&["stop"]);
        let snapshots = report["reports"].as_array().unwrap();
        assert_eq!(snapshots[0]["pending_decisions"], serde_json::json!(["d1"]));
        assert_eq!(
            snapshots.last().unwrap()["pending_decisions"],
            serde_json::json!([])
        );
        assert_eq!(p.json(&["report"])["attempts"].as_array().unwrap().len(), 1);
    }
}

#[test]
fn paused_grant_keeps_questions_open_and_cancellation_preserves_answers() {
    let p = Project::new();
    p.json(&create("3", "ASK"));
    p.json(&["start"]);
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    assert_eq!(p.json(&["cycle", "pause", "c1"])["operator_required"], true);
    assert_eq!(p.json(&["decision"])["decisions"][0]["state"], "pending");
    p.json(&["decision", "discuss", "d1", "While paused"]);
    p.json(&["decision", "answer", "d1", "alpha"]);
    p.json(&["cycle", "cancel", "c1"]);
    let detail = p.json(&["decision", "show", "d1"]);
    assert_eq!(detail["state"], "resolved");
    assert_eq!(detail["answer"], "alpha");
}

#[test]
fn cycle_receipt_is_stable_and_pause_cancel_fence_admission() {
    let p = Project::new();
    let args = create("4", "objective");
    let receipt = p.json(&args);
    assert_eq!(receipt["id"], "c1");
    assert_eq!(receipt["root"], "t1");
    assert_eq!(p.json(&args), receipt);
    failure(
        p.command(&create("5", "objective")).output().unwrap(),
        "key_conflict",
    );
    assert_eq!(p.json(&["cycle", "pause", "c1"])["state"], "paused");
    p.json(&["task", "unrelated"]);
    p.json(&["start"]);
    p.until(&["task", "show", "t2"], |t| t["state"] == "done");
    assert_eq!(p.json(&["cycle", "show", "c1"])["charged"], 0);
    p.json(&["cycle", "cancel", "c1"]);
    p.json(&["stop"]);
    failure(
        p.command(&["cycle", "resume", "c1"]).output().unwrap(),
        "cycle_closed",
    );
    assert_eq!(p.json(&args), receipt);
    let report = p.json(&["cycle", "report", "c1"]);
    assert_eq!(
        report["reports"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["kind"] == "final")
            .count(),
        1
    );
    assert_eq!(p.json(&["report"])["attempts"].as_array().unwrap().len(), 1);
}

#[test]
fn cycle_advances_once_after_restart_and_charges_the_whole_tree() {
    let p = Project::new();
    p.json(&create("4", "CYCLE_PLAN"));
    p.json(&["start"]);
    p.until(&["cycle", "show", "c1"], |v| v["state"] == "deferred");
    p.json(&["stop"]);
    let v = p.json(&["cycle", "show", "c1"]);
    assert_eq!(v["charged"], 1);
    assert_eq!(v["reserved"], 1);
    p.db()
        .execute_batch(
            "UPDATE cycles SET due=unixepoch()-1; UPDATE series SET report_due=unixepoch()-172800;",
        )
        .unwrap();
    p.json(&["start"]);
    p.until(&["cycle", "show", "c1"], |v| v["state"] == "finished");
    p.json(&["stop"]);
    let v = p.json(&["cycle", "show", "c1"]);
    assert_eq!(v["charged"], 3);
    assert_eq!(v["acknowledged"], 3);
    assert_eq!(v["ordinal"], 3);
    assert_eq!(v["summary"], "verified second outcome");
    let reports = p.json(&["cycle", "report", "c1"]);
    let items = reports["reports"].as_array().unwrap();
    assert_eq!(items.iter().filter(|r| r["kind"] == "periodic").count(), 1);
    let last = items.last().unwrap();
    assert_eq!(last["kind"], "final");
    let cursor = last["sequence"].to_string();
    p.json(&["start"]);
    p.json(&["stop"]);
    assert_eq!(
        p.json(&["cycle", "report", "c1", "--after", &cursor])["reports"],
        serde_json::json!([])
    );
    assert_eq!(p.json(&["report"])["attempts"].as_array().unwrap().len(), 3);
}

fn configure(p: &Project) {
    fs::write(p.0.path().join("noxlet.yaml"),"default_member: sam\nlimits: {concurrency: 1, max_runs_per_task: 10, max_delegation_depth: 1}\nteam:\n  sam: {tools: project, instructions: Coordinate., permissions: {delegate: [kim], communicate: [kim]}}\n  kim: {tools: project, instructions: Verify.}\n").unwrap();
}

fn active(p: &Project) -> String {
    let path = p.0.path().join("attempt-context");
    p.until(&["status"], |_| path.exists());
    fs::read_to_string(path).unwrap()
}

#[test]
fn cycle_series_reserves_returns_across_children_and_deliveries() {
    let p = Project::new();
    configure(&p);
    p.json(&create("4", "CAPTURE_HANG"));
    p.json(&["start"]);
    let token = active(&p);
    let m = |args: &[&str]| {
        p.command(args)
            .env("NOXLET_CALLER", &token)
            .output()
            .unwrap()
    };
    failure(m(&["cycle", "cancel", "c1"]), "member_denied");
    assert!(
        m(&["task", "--to", "kim", "--reserve", "work"])
            .status
            .success()
    );
    assert!(
        m(&["ask", "--to", "kim", "--no-wait", "advice"])
            .status
            .success()
    );
    failure(m(&["send", "--to", "kim", "extra"]), "run_limit");
    assert!(m(&["yield", "--after", "t2,m1"]).status.success());
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["reserved"], 3);
    assert_eq!(s["remaining"], 0);
    fs::write(p.0.path().join("release"), "").unwrap();
    let s = p.until(&["cycle", "show", "c1"], |v| v["state"] == "finished");
    assert_eq!(s["charged"], 4);
    assert_eq!(s["acknowledged"], 4);
    assert_eq!(s["ordinal"], 1);
    failure(
        m(&["cycle", "finish", "--key", "bad", "late"]),
        "stale_attempt",
    );
}

#[test]
fn cycle_pending_child_blocks_next_root_until_offline_answer() {
    let p = Project::new();
    configure(&p);
    p.json(&create("4", "CAPTURE_HANG"));
    p.json(&["start"]);
    let token = active(&p);
    let m = |args: &[&str]| {
        p.command(args)
            .env("NOXLET_CALLER", &token)
            .output()
            .unwrap()
    };
    assert!(
        m(&["task", "--to", "kim", "ASK for scope"])
            .status
            .success()
    );
    assert!(
        m(&[
            "cycle",
            "next",
            "--key",
            "n",
            "--summary",
            "first",
            "second"
        ])
        .status
        .success()
    );
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["cycle", "show", "c1"], |v| v["reason"] == "decision");
    p.json(&["stop"]);
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["ordinal"], 1);
    assert_eq!(s["reserved"], 2);
    // Simulate six days offline with one day remaining on the original week.
    p.db().execute_batch("UPDATE series SET report_due=report_due-6*86400, expires=expires-6*86400, observed=observed-6*86400").unwrap();
    let before = p.json(&["cycle", "show", "c1"]);
    assert_eq!(before["report_overdue"], true);
    p.json(&["decision", "answer", "d1", "alpha"]);
    assert_eq!(p.json(&["cycle", "show", "c1"])["report_overdue"], true);
    p.json(&["start"]);
    let s = p.until(&["cycle", "show", "c1"], |v| v["state"] == "finished");
    assert_eq!(s["ordinal"], 2);
    assert_eq!(s["charged"], 4);
    assert_eq!(s["summary"], "checked");
    let snapshots = p.json(&["cycle", "report", "c1"]);
    assert_eq!(
        snapshots["reports"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["kind"] == "periodic")
            .count(),
        1
    );
    assert_eq!(s["expires_at"], before["expires_at"]);
}

#[test]
fn cycle_expiry_blocks_ordinary_claim_and_periodic_needs_no_slot() {
    let p = Project::new();
    configure(&p);
    p.json(&create("4", "CAPTURE_HANG"));
    p.json(&["start"]);
    let token = active(&p);
    let out = p
        .command(&["task", "--to", "kim", "later"])
        .env("NOXLET_CALLER", token)
        .output()
        .unwrap();
    assert!(out.status.success());
    p.db()
        .execute_batch("UPDATE series SET report_due=unixepoch()-1")
        .unwrap();
    p.until(&["cycle", "report", "c1"], |v| {
        v["reports"][0]["kind"] == "periodic"
    });
    p.db()
        .execute_batch("UPDATE series SET expires=unixepoch()-1")
        .unwrap();
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["cycle", "report", "c1"], |v| {
        v["reports"][1]["kind"] == "final"
    });
    p.json(&["stop"]);
    p.json(&["task", "outside"]);
    p.json(&["start"]);
    p.until(&["task", "show", "t3"], |t| t["state"] == "done");
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["state"], "expired");
    assert_eq!(s["charged"], 1);
    assert_eq!(p.json(&["task", "show", "t2"])["generation"], 0);
}

#[test]
fn cycle_create_rollback_and_replay_under_competing_clients() {
    let p = Project::new();
    p.db().execute_batch("CREATE TRIGGER reject_cycle BEFORE INSERT ON events WHEN NEW.type='cycle.created' BEGIN SELECT RAISE(ABORT,'rollback'); END;").unwrap();
    failure(
        p.command(&create("2", "try")).output().unwrap(),
        "database_error",
    );
    assert_eq!(p.json(&["task", "list"])["tasks"], serde_json::json!([]));
    p.db().execute_batch("DROP TRIGGER reject_cycle").unwrap();
    let (a, b) = thread::scope(|s| {
        let h = s.spawn(|| p.json(&create("2", "try")));
        let b = p.json(&create("2", "try"));
        (h.join().unwrap(), b)
    });
    assert_eq!(a, b);
    assert_eq!(
        p.json(&["cycle", "list"])["series"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn cycle_staged_successor_does_not_survive_bad_exit_or_escape_a_child() {
    let p = Project::new();
    configure(&p);
    p.json(&create("5", "CAPTURE_HANG BAD_EXIT"));
    p.json(&["start"]);
    let token = active(&p);
    let next = [
        "cycle",
        "next",
        "--key",
        "plan",
        "--summary",
        "ready",
        "later",
    ];
    assert!(
        p.command(&next)
            .env("NOXLET_CALLER", token)
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["cycle", "show", "c1"], |v| v["reason"] == "recovery");
    p.json(&["stop"]);
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["ordinal"], 1);
    assert!(s["due"].is_null());
    assert_eq!(s["reserved"], 0);
    let p = Project::new();
    configure(&p);
    p.json(&create("3", "CAPTURE_HANG"));
    p.json(&["start"]);
    let token = active(&p);
    assert!(
        p.command(&["task", "--to", "kim", "CAPTURE_HANG"])
            .env("NOXLET_CALLER", token)
            .output()
            .unwrap()
            .status
            .success()
    );
    p.json(&["pause"]);
    fs::remove_file(p.0.path().join("attempt-context")).unwrap();
    fs::write(p.0.path().join("release-parent"), "").unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    fs::remove_file(p.0.path().join("release-parent")).unwrap();
    p.json(&["resume"]);
    let token = active(&p);
    failure(
        p.command(&next)
            .env("NOXLET_CALLER", token)
            .output()
            .unwrap(),
        "member_denied",
    );
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["cycle", "show", "c1"], |v| v["state"] == "finished");
}

#[test]
fn cycle_pre_spawn_refusal_is_charged_and_cannot_retry_over_cap() {
    let p = Project::new();
    p.json(&create("1", "plain"));
    assert!(
        p.command(&["start"])
            .env("NOXLET_PROFILE", "no-tools")
            .output()
            .unwrap()
            .status
            .success()
    );
    let s = p.until(&["cycle", "show", "c1"], |v| v["state"] == "exhausted");
    p.json(&["stop"]);
    assert_eq!(s["charged"], 1);
    assert_eq!(s["acknowledged"], 0);
    failure(
        p.command(&["task", "retry", "t1"]).output().unwrap(),
        "cycle_closed",
    );
}

#[test]
fn cycle_clock_regression_requires_operator_and_exposes_series_in_status() {
    let p = Project::new();
    p.json(&create("2", "plain"));
    p.db()
        .execute_batch("UPDATE series SET observed=unixepoch()+3600")
        .unwrap();
    p.json(&["start"]);
    p.until(&["cycle", "report", "c1"], |v| {
        v["reports"][0]["reason"] == "clock_regression"
    });
    p.db()
        .execute_batch("UPDATE series SET observed=unixepoch()-1")
        .unwrap();
    let status = p.json(&["status"]);
    assert_eq!(status["cycles"][0]["state"], "paused");
    p.json(&["cycle", "resume", "c1"]);
    p.until(&["cycle", "show", "c1"], |v| v["state"] == "finished");
}

#[test]
fn cycle_racing_reservations_cannot_overspend() {
    let p = Project::new();
    configure(&p);
    p.json(&create("3", "CAPTURE_HANG"));
    p.json(&["start"]);
    let token = active(&p);
    let run = |title: &str| {
        p.command(&["task", "--reserve", "--to", "kim", title])
            .env("NOXLET_CALLER", &token)
            .output()
            .unwrap()
    };
    let (a, b) = thread::scope(|s| {
        let h = s.spawn(|| run("first"));
        let b = run("second");
        (h.join().unwrap(), b)
    });
    let (win, lose) = if a.status.success() { (a, b) } else { (b, a) };
    assert!(win.status.success());
    failure(lose, "run_limit");
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["reserved"], 2);
    assert_eq!(s["remaining"], 0);
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["cycle", "show", "c1"], |v| v["state"] == "finished");
}

#[test]
fn cycle_successor_creation_is_atomic_across_crash_and_does_not_repeat() {
    let p = Project::new();
    p.json(&create("5", "CYCLE_PLAN"));
    p.json(&["start"]);
    p.until(&["cycle", "show", "c1"], |s| s["state"] == "deferred");
    p.json(&["stop"]);
    p.db().execute_batch("UPDATE cycles SET due=unixepoch()-1; CREATE TRIGGER crash BEFORE INSERT ON events WHEN NEW.type='cycle.advanced' BEGIN SELECT RAISE(ABORT,'crash'); END;").unwrap();
    p.json(&["start"]);
    p.until(&["status"], |s| s["supervisor"] == "stopped");
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["ordinal"], 1);
    assert_eq!(s["reserved"], 1);
    p.db().execute_batch("DROP TRIGGER crash; CREATE TRIGGER crash BEFORE INSERT ON runs WHEN NEW.task=2 BEGIN SELECT RAISE(ABORT,'crash'); END;").unwrap();
    p.json(&["start"]);
    p.until(&["status"], |s| s["supervisor"] == "stopped");
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["ordinal"], 2);
    assert_eq!(s["charged"], 1);
    assert_eq!(s["reserved"], 1);
    p.db().execute_batch("DROP TRIGGER crash;").unwrap();
    p.json(&["start"]);
    let s = p.until(&["cycle", "show", "c1"], |v| v["state"] == "finished");
    assert_eq!(s["charged"], 3);
    assert_eq!(s["ordinal"], 3);
}

#[test]
fn cycle_lost_owner_needs_exact_reconciliation_and_a_separate_retry() {
    let p = Project::new();
    p.json(&create("2", "plain"));
    p.db().execute_batch("CREATE TRIGGER crash BEFORE INSERT ON events WHEN NEW.type='worker.measured' BEGIN SELECT RAISE(ABORT,'crash'); END;").unwrap();
    p.json(&["start"]);
    p.until(&["status"], |s| s["supervisor"] == "stopped");
    let lost = p.json(&["cycle", "show", "c1"]);
    assert_eq!(lost["operator_required"], true);
    assert_eq!(lost["unsettled"][0]["error"], "lost_owner");
    p.db().execute_batch("DROP TRIGGER crash").unwrap();
    p.json(&["start"]);
    let s = p.until(&["cycle", "show", "c1"], |s| {
        s["reason"] == "needs_reconciliation"
    });
    assert_eq!(s["charged"], 1);
    p.json(&["stop"]);
    failure(
        p.command(&[
            "task",
            "reconcile",
            "t1",
            "--generation",
            "2",
            "--confirm-stopped",
        ])
        .output()
        .unwrap(),
        "retry_conflict",
    );
    p.json(&[
        "task",
        "reconcile",
        "t1",
        "--generation",
        "1",
        "--confirm-stopped",
    ]);
    assert_eq!(p.json(&["cycle", "show", "c1"])["reason"], "recovery");
    p.json(&["task", "retry", "t1"]);
    p.json(&["start"]);
    let s = p.until(&["cycle", "show", "c1"], |v| v["state"] == "finished");
    assert_eq!(s["charged"], 2);
    assert_eq!(s["measured"], 1);
}

#[test]
fn cycle_cooldown_never_dispatches_successor_before_clearance() {
    let p = Project::new();
    p.json(&create("5", "CYCLE_PLAN"));
    p.json(&["start"]);
    p.until(&["cycle", "show", "c1"], |s| s["state"] == "deferred");
    p.json(&["stop"]);
    p.db().execute_batch("UPDATE cycles SET due=unixepoch()-1; INSERT INTO cooldowns(route) VALUES('test/fixture'); UPDATE series SET report_due=unixepoch()-1;").unwrap();
    p.json(&["start"]);
    p.until(&["cycle", "report", "c1"], |s| {
        s["reports"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["kind"] == "periodic")
    });
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["ordinal"], 1);
    assert_eq!(s["reason"], "provider_backoff");
    p.json(&["resume"]);
    p.until(&["cycle", "show", "c1"], |s| s["state"] == "finished");
}
