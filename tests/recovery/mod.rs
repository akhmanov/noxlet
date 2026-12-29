use super::*;

fn team(target: &str) -> Project {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.yaml"),format!("default_member: lead\nlimits: {{concurrency: 1, max_runs_per_task: 10}}\nteam:\n  lead: {{instructions: Coordinate., tools: project, permissions: {{delegate: [check], recover: [check]}}}}\n  check: {{instructions: Inspect., {target}}}\n")).unwrap();
    p
}

fn setup(target: &str, limit: &str, title: &str) -> Project {
    let p = team(target);
    p.json(&[
        "cycle",
        "create",
        "--key",
        "trial",
        "--to",
        "lead",
        "--for-hours",
        "1",
        "--max-runs",
        limit,
        "--report-every-minutes",
        "10",
        title,
    ]);
    p
}

#[test]
fn temporary_text_failure_retries_once_without_waking_parent_early() {
    let p = setup("tools: none", "4", "RECOVERY_ONCE");
    p.json(&["start"]);
    let s = p.until(&["cycle", "show", "c1"], |s| s["state"] == "finished");
    assert_eq!(s["charged"], 4);
    assert_eq!(s["summary"], "checked after retry");
    let r = p.json(&["report"]);
    assert_eq!(r["tasks"][0]["generation"], 2);
    assert_eq!(r["tasks"][1]["generation"], 2);
    assert_eq!(r["attention"][0]["failure_class"], "transient");
    assert_eq!(r["attention"][0]["error"], "provider_transient");
    assert_eq!(
        p.json(&["log"])["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["type"] == "recovery.retry")
            .count(),
        1
    );
}

#[test]
fn automatic_retry_rechecks_original_instruction_and_grant_before_launch() {
    for mode in ["changed", "revoked", "unchanged"] {
        let p = setup("tools: none", "5", "RECOVERY_ONCE");
        p.db().execute_batch("CREATE TRIGGER stop_retry BEFORE INSERT ON runs WHEN NEW.task=2 AND NEW.generation=2 BEGIN SELECT RAISE(ABORT,'crash'); END;").unwrap();
        p.json(&["start"]);
        p.until(&["status"], |s| s["supervisor"] == "stopped");
        p.db().execute_batch("DROP TRIGGER stop_retry").unwrap();
        assert_eq!(p.json(&["task", "show", "t2"])["state"], "queued");
        assert_eq!(p.json(&["task", "show", "t1"])["state"], "blocked");
        if mode == "changed" {
            p.db()
                .execute_batch("UPDATE jobs SET body='different work' WHERE id=2")
                .unwrap();
        }
        if mode == "revoked" {
            let config = p.0.path().join("noxlet.yaml");
            fs::write(
                &config,
                fs::read_to_string(&config)
                    .unwrap()
                    .replace("recover: [check]", "recover: []"),
            )
            .unwrap();
        }
        p.json(&["start"]);
        p.until(&["task", "show", "t1"], |t| t["state"] == "done");
        let s = p.json(&["cycle", "show", "c1"]);
        if mode == "unchanged" {
            assert_eq!(s["state"], "finished");
            assert_eq!(s["charged"], 4);
        } else {
            assert_eq!(s["operator_required"], true, "{mode}: {s}");
            assert_eq!(s["charged"], 3);
        }
    }
}

#[test]
fn partial_provider_stream_does_not_authorize_an_automatic_retry() {
    let p = setup("tools: none", "6", "RECOVERY_PARTIAL");
    p.json(&["start"]);
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    let t = p.json(&["task", "show", "t2"]);
    assert_eq!(t["generation"], 1, "{t}");
    assert_eq!(t["error"], "provider_error");
}

#[test]
fn a_completed_parent_cannot_consume_a_recovery_launch() {
    let p = setup("tools: none", "5", "CAPTURE_HANG");
    p.json(&["start"]);
    assert!(
        member(&p, &["task", "--to", "check", "TEMPORARY_ALWAYS"])
            .status
            .success()
    );
    fs::write(p.0.path().join("release"), "").unwrap();
    let s = p.until(&["cycle", "show", "c1"], |s| s["operator_required"] == true);
    assert_eq!(s["charged"], 2);
}

#[test]
fn manager_replaces_failed_review_and_accepts_it_before_series_close() {
    let p = setup("tools: project, recovery: review", "5", "RECOVERY_REVIEW");
    p.json(&["start", "--trace"]);
    let s = p.until(&["cycle", "show", "c1"], |s| s["state"] == "finished");
    assert_eq!(s["charged"], 5);
    assert_eq!(s["resolved"][0]["replacement"], "t3");
    assert_eq!(p.json(&["task", "show", "t2"])["state"], "failed");
    assert_eq!(p.json(&["task", "show", "t2"])["replacement"], "t3");
    assert_eq!(p.json(&["task", "show", "t3"])["replaces"], "t2");
    assert_eq!(p.json(&["decision", "show", "r1"])["author"], "lead");
    assert_eq!(p.json(&["report"])["tasks"].as_array().unwrap().len(), 3);
    let reports = p.json(&["cycle", "report", "c1"]);
    assert!(
        reports["reports"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["state"] != "held")
    );
    let manager = &reports["reports"][0];
    assert_eq!(manager["state"], "recovering");
    assert_eq!(manager["operator_required"], false);
    assert_eq!(manager["unsettled"][1]["manager"], "t1");
    assert_eq!(manager["unsettled"][1]["failure_class"], "execution");
    assert_eq!(s["operator_required"], false);
    let plain = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .current_dir(p.0.path())
            .env_clear()
            .env("NOXLET_HOME", p.0.path().join("state"))
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    let status = plain(&["status"]);
    assert!(!status.contains("worker_exit"), "{status}");
    assert!(status.contains("1 failed (1 resolved)"), "{status}");
    let list = plain(&["task", "list"]);
    assert!(
        list.lines()
            .any(|l| l.contains("t2") && l.contains("failed") && l.contains("resolved by t3 (r1)")),
        "{list}"
    );
    assert_eq!(p.json(&["report"])["attention"][0]["resolution"], "r1");
    let trace = p.json(&["report", "--commands", "--task", "t1"]);
    assert_eq!(
        trace["attempts"][1]["commands"]["task replace"]["calls"], 2,
        "{trace}"
    );
    assert_eq!(trace["attempts"][2]["commands"]["task accept"]["calls"], 1);
}

#[test]
fn exhausted_retry_and_missing_budget_escalate_without_a_third_attempt() {
    for (limit, runs) in [("3", 3), ("7", 4)] {
        let p = setup("tools: none", limit, "RECOVERY_ALWAYS");
        p.json(&["start"]);
        p.until(&["task", "show", "t1"], |t| t["state"] == "done");
        p.json(&["stop"]);
        let s = p.json(&["cycle", "show", "c1"]);
        assert_eq!(s["operator_required"], true, "{s}");
        assert_eq!(s["charged"], runs);
        assert_eq!(p.json(&["task", "show", "t2"])["generation"], runs - 2);
        p.json(&["start"]);
        p.json(&["stop"]);
        assert_eq!(
            p.json(&["report"])["attempts"].as_array().unwrap().len(),
            runs as usize
        );
    }
}

#[test]
fn project_writer_and_explicit_implementation_failure_are_not_replayed() {
    for (target, title, kind) in [
        ("tools: project", "RECOVERY_WRITE", "execution"),
        (
            "tools: project, recovery: review",
            "RECOVERY_BUG",
            "implementation",
        ),
    ] {
        let p = setup(target, "6", title);
        p.json(&["start"]);
        p.until(&["task", "show", "t1"], |t| t["state"] == "done");
        p.json(&["stop"]);
        let s = p.json(&["cycle", "show", "c1"]);
        assert_eq!(s["operator_required"], true, "{s}");
        assert_eq!(s["charged"], 3);
        let t = p.json(&["task", "show", "t2"]);
        assert_eq!(t["failure_class"], kind, "{t}");
        if title == "RECOVERY_WRITE" {
            assert!(p.0.path().join("artifact").exists());
            assert_eq!(t["effects"], "unknown");
            assert_eq!(s["unsettled"][0]["effects"], "unknown");
        }
    }
}

fn member(p: &Project, args: &[&str]) -> std::process::Output {
    let path = p.0.path().join("attempt-context");
    p.until(&["status"], |_| path.exists());
    p.command(args)
        .env("NOXLET_CALLER", fs::read_to_string(path).unwrap())
        .output()
        .unwrap()
}

fn block(p: &Project, id: &str) {
    assert!(member(p, &["yield", "--after", id]).status.success());
    let release = p.0.path().join("release-parent");
    p.json(&["pause"]);
    fs::remove_file(p.0.path().join("attempt-context")).unwrap();
    fs::write(&release, "").unwrap();
    p.until(&["status"], |s| s["tasks"]["blocked"] == 1);
    fs::remove_file(&release).unwrap();
}

#[test]
fn recovery_requires_direct_ownership_and_explicit_matching_verification() {
    let p = setup("tools: project, recovery: review", "8", "CAPTURE_HANG");
    p.json(&["start"]);
    let member = |args: &[&str]| member(&p, args);
    let resume = |id: &str| {
        block(&p, id);
        p.json(&["resume"]);
    };
    assert!(
        member(&["task", "--to", "check", "BROKEN"])
            .status
            .success()
    );
    resume("t2");
    failure(
        member(&["task", "--to", "check", "unlinked retry"]),
        "recovery_conflict",
    );
    let replace = [
        "task",
        "replace",
        "t2",
        "--generation",
        "1",
        "--key",
        "recover",
        "inspect",
    ];
    let mut stale = replace;
    stale[4] = "2";
    failure(member(&stale), "recovery_conflict");
    let new = member(&replace);
    assert!(new.status.success(), "{new:?}");
    assert_eq!(member(&replace).stdout, new.stdout);
    let mut changed = replace;
    changed[7] = "new scope";
    failure(member(&changed), "key_conflict");
    let mut second = replace;
    second[6] = "second";
    failure(member(&second), "recovery_conflict");
    let accept = [
        "task",
        "accept",
        "t2",
        "--generation",
        "1",
        "--replacement",
        "t3",
        "--key",
        "verdict",
        "--reason",
        "same revision verified",
    ];
    failure(member(&accept), "recovery_conflict");
    resume("t3");
    let read = |args: &[&str]| serde_json::from_slice::<Value>(&member(args).stdout).unwrap();
    assert_eq!(read(&["status"])["resolved_failures"], 0);
    assert!(
        read(&["task", "list"])["tasks"][1]
            .get("resolution")
            .is_none()
    );
    let mut wrong = accept;
    wrong[6] = "t1";
    failure(member(&wrong), "recovery_conflict");
    let done = member(&accept);
    assert!(done.status.success(), "{done:?}");
    assert_eq!(member(&accept).stdout, done.stdout);
    assert_eq!(read(&["status"])["resolved_failures"], 1);
    let inventory = read(&["task", "list"]);
    let failed = &inventory["tasks"][1];
    assert_eq!(failed["resolution"], "r1");
    assert_eq!(failed["replacement"], "t3");
    assert!(failed.get("evidence").is_none());
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["cycle", "show", "c1"], |s| s["state"] == "finished");
    assert_eq!(p.json(&["task", "show", "t2"])["failure_class"], "model");
    assert_eq!(
        p.json(&["decision", "list"])["records"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn stopped_resolution_cannot_orphan_a_linked_check() {
    let p = queued_with_sibling();
    let mut args = [
        "cycle",
        "resolve",
        "c1",
        "t2",
        "--generation",
        "1",
        "--replacement",
        "t3",
        "--reason",
        "Equivalent result",
    ];
    let before = p.json(&["log"]);
    failure(p.command(&args).output().unwrap(), "cycle_conflict");
    assert_eq!(p.json(&["log"]), before);
    assert!(
        p.json(&["decision", "list"])["records"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    fs::write(p.0.path().join("release"), "").unwrap();
    p.json(&["start"]);
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    p.json(&["stop"]);
    failure(p.command(&args).output().unwrap(), "cycle_conflict");
    args[7] = "t4";
    assert_eq!(p.json(&args)["state"], "finished");
}

fn queued_with_sibling() -> Project {
    let p = setup("tools: project, recovery: review", "8", "CAPTURE_HANG");
    p.json(&["start"]);
    for title in ["BAD_EXIT", "other check"] {
        assert!(
            member(&p, &["task", "--to", "check", title])
                .status
                .success()
        );
    }
    block(&p, "t2,t3");
    p.json(&["resume"]);
    assert!(
        member(
            &p,
            &[
                "task",
                "replace",
                "t2",
                "--generation",
                "1",
                "--key",
                "recover",
                "inspect"
            ]
        )
        .status
        .success()
    );
    block(&p, "t4");
    p.json(&["stop"]);
    assert_eq!(p.json(&["task", "show", "t4"])["state"], "queued");
    p
}

#[test]
fn restart_refuses_already_settled_legacy_replacement() {
    let p = queued_with_sibling();
    p.db().execute_batch(r#"INSERT INTO records(task,thread,author,title,reason,alternatives) VALUES(2,1,'operator','Accepted t3','Equivalent result','[]');
        INSERT INTO events(type,data) VALUES('cycle.resolved','{"series":"c1","task_id":"t2","generation":1,"replacement":"t3","record":"r1"}');"#).unwrap();
    fs::write(p.0.path().join("release"), "").unwrap();
    p.json(&["start"]);
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    let stale = p.json(&["task", "show", "t4"]);
    assert_eq!(stale["generation"], 0, "{stale}");
    assert_eq!(stale["error"], "policy_denied");
    assert_eq!(p.json(&["cycle", "show", "c1"])["charged"], 5);
}

#[test]
fn queued_replacement_rechecks_grant_after_restart() {
    let p = setup("tools: project, recovery: review", "8", "CAPTURE_HANG");
    p.json(&["start"]);
    let member = |args: &[&str]| member(&p, args);
    assert!(
        member(&["task", "--to", "check", "BAD_EXIT"])
            .status
            .success()
    );
    block(&p, "t2");
    p.json(&["resume"]);
    p.until(&["status"], |_| p.0.path().join("attempt-context").exists());
    let v = p.json(&["cycle", "show", "c1"]);
    assert_eq!(v["state"], "recovering");
    assert_eq!(v["operator_required"], false);
    assert_eq!(p.json(&["status"])["cycles"][0]["state"], "recovering");
    assert_eq!(p.json(&["status"])["cycles"][0]["operator_required"], false);
    assert!(
        member(&[
            "task",
            "replace",
            "t2",
            "--generation",
            "1",
            "--key",
            "recover",
            "inspect"
        ])
        .status
        .success()
    );
    block(&p, "t3");
    p.json(&["stop"]);
    failure(
        p.command(&["task", "retry", "t2"]).output().unwrap(),
        "retry_conflict",
    );
    let config = p.0.path().join("noxlet.yaml");
    fs::write(
        &config,
        fs::read_to_string(&config)
            .unwrap()
            .replace("recover: [check]", "recover: []"),
    )
    .unwrap();
    fs::write(p.0.path().join("release"), "").unwrap();
    p.json(&["start"]);
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    let t = p.json(&["task", "show", "t3"]);
    assert_eq!(t["error"], "policy_denied");
    assert_eq!(t["generation"], 0);
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["operator_required"], true);
    assert_eq!(s["state"], "held");
}

#[test]
fn uncertain_effects_require_reconciliation_before_any_new_work() {
    let p = setup("tools: project, recovery: review", "8", "RECOVERY_UNKNOWN");
    p.json(&["start"]);
    let s = p.until(&["cycle", "show", "c1"], |s| {
        s["reason"] == "needs_reconciliation"
    });
    assert_eq!(s["unsettled"][1]["failure_class"], "uncertain");
    assert_eq!(s["operator_required"], true);
    let paused = p.json(&["cycle", "pause", "c1"]);
    assert_eq!(paused["operator_required"], true);
    p.json(&["cycle", "resume", "c1"]);
    p.json(&["stop"]);
    p.json(&["start"]);
    p.json(&["stop"]);
    assert_eq!(p.json(&["report"])["attempts"].as_array().unwrap().len(), 2);
    failure(
        p.command(&["task", "retry", "t2"]).output().unwrap(),
        "retry_conflict",
    );
}

#[test]
fn staged_uncertainty_survives_an_unsuccessful_exit() {
    let p = setup("tools: project, recovery: review", "8", "RECOVERY_CRASH");
    p.json(&["start"]);
    let s = p.until(&["cycle", "show", "c1"], |s| !s["reason"].is_null());
    assert_eq!(s["reason"], "needs_reconciliation", "{s}");
    assert_eq!(s["charged"], 2);
}

#[test]
fn no_recursive_replacement_or_automatic_replay_of_a_review() {
    let p = setup("tools: project, recovery: review", "9", "RECOVERY_TWICE");
    p.json(&["start"]);
    p.until(&["task", "show", "t1"], |s| s["state"] == "done");
    let s = p.json(&["cycle", "show", "c1"]);
    assert_eq!(s["state"], "held");
    assert_eq!(s["operator_required"], true);
    assert_eq!(s["charged"], 5);
    assert_eq!(s["resolved"], serde_json::json!([]));
    assert_eq!(p.json(&["task", "show", "t2"])["generation"], 1);
    assert_eq!(p.json(&["task", "show", "t3"])["generation"], 1);
}

#[test]
fn a_new_grant_cannot_retroactively_authorize_a_retry() {
    let p = team("tools: none");
    let config = p.0.path().join("noxlet.yaml");
    let policy = fs::read_to_string(&config).unwrap();
    fs::write(&config, policy.replace("recover: [check]", "recover: []")).unwrap();
    p.json(&["task", "--to", "lead", "RECOVERY_ALWAYS"]);
    fs::write(&config, policy).unwrap();
    p.json(&["start"]);
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    assert_eq!(p.json(&["task", "show", "t2"])["generation"], 1);
}

#[test]
fn accepted_replacement_outside_a_series_is_not_retryable() {
    let p = team("tools: project, recovery: review");
    p.json(&["task", "--to", "lead", "RECOVERY_REVIEW"]);
    p.json(&["start"]);
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    p.json(&["stop"]);
    assert_eq!(p.json(&["task", "show", "t2"])["resolution"], "r1");
    failure(
        p.command(&["task", "retry", "t2"]).output().unwrap(),
        "retry_conflict",
    );
}

#[test]
fn inventory_scopes_resolved_failures_and_ignores_stale_generations() {
    let p = team("tools: project, recovery: review");
    p.json(&["task", "--to", "lead", "RECOVERY_REVIEW"]);
    p.json(&["start"]);
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    p.json(&["task", "--to", "check", "BAD_EXIT"]);
    p.until(&["status"], |s| s["tasks"]["failed"] == 2);
    p.json(&["task", "--to", "lead", "CAPTURE_HANG"]);
    let scoped: Value = serde_json::from_slice(&member(&p, &["status"]).stdout).unwrap();
    assert_eq!(scoped["resolved_failures"], 0);
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["task", "show", "t5"], |t| t["state"] == "done");
    p.json(&["stop"]);
    let status = p.json(&["status"]);
    assert_eq!(status["tasks"]["failed"], 2);
    assert_eq!(status["resolved_failures"], 1);
    let list = p.json(&["task", "list"]);
    let tasks = list["tasks"].as_array().unwrap();
    assert_eq!(tasks[1]["state"], "failed");
    assert_eq!(tasks[1]["replacement"], "t3");
    assert_eq!(tasks[1]["resolution"], "r1");
    assert!(tasks[3].get("resolution").is_none());
    p.db()
        .execute_batch("UPDATE jobs SET generation=generation+1 WHERE id=2")
        .unwrap();
    assert_eq!(p.json(&["status"])["resolved_failures"], 0);
    assert!(
        p.json(&["task", "list"])["tasks"][1]
            .get("resolution")
            .is_none()
    );
}

#[test]
fn a_returning_manager_needs_current_permission_and_funded_capacity() {
    for mode in ["revoked", "spent"] {
        let p = setup("tools: project, recovery: review", "5", "RECOVERY_REVIEW");
        p.db().execute_batch("CREATE TRIGGER stop_parent BEFORE INSERT ON runs WHEN NEW.task=1 AND NEW.generation=2 BEGIN SELECT RAISE(ABORT,'crash'); END;").unwrap();
        p.json(&["start"]);
        p.until(&["status"], |s| s["supervisor"] == "stopped");
        assert_eq!(p.json(&["cycle", "show", "c1"])["state"], "recovering");
        p.db().execute_batch("DROP TRIGGER stop_parent; CREATE TRIGGER suspend_parent AFTER INSERT ON events WHEN NEW.type='supervisor.running' BEGIN UPDATE supervisor SET state='paused'; END;").unwrap();
        let config = p.0.path().join("noxlet.yaml");
        let policy = fs::read_to_string(&config).unwrap();
        fs::write(
            &config,
            if mode == "revoked" {
                policy.replace("recover: [check]", "recover: []")
            } else {
                policy.replace("max_runs_per_task: 10", "max_runs_per_task: 4")
            },
        )
        .unwrap();
        p.json(&["start"]);
        let s = p.json(&["cycle", "show", "c1"]);
        assert_eq!(s["operator_required"], true, "{mode}: {s}");
        assert_eq!(s["charged"], 2);
    }
}

#[test]
fn accepted_review_unblocks_one_successor_without_repeating_the_passing_test() {
    let p = team("tools: project, recovery: review, session: fresh");
    let config = p.0.path().join("noxlet.yaml");
    let policy = fs::read_to_string(&config)
        .unwrap()
        .replace("delegate: [check]", "delegate: [check, tester]");
    fs::write(&config,format!("{policy}  tester: {{instructions: Test., tools: project}}\n  owner: {{instructions: Decide., tools: project, permissions: {{inspect_project: true, delegate: [lead, check], recover: [check]}}}}\n")).unwrap();
    p.json(&[
        "cycle",
        "create",
        "--key",
        "trial",
        "--to",
        "owner",
        "--for-hours",
        "1",
        "--max-runs",
        "9",
        "--report-every-minutes",
        "10",
        "RECOVERY_SERIES",
    ]);
    p.json(&["start"]);
    let s = p.until(&["cycle", "show", "c1"], |s| {
        s["state"] == "finished" || s["operator_required"] == true
    });
    assert_eq!(s["state"], "finished", "{s}");
    assert_eq!(s["ordinal"], 2);
    assert_eq!(s["charged"], 9);
    assert_eq!(s["resolved"][0]["task"], "t3");
    assert_eq!(s["resolved"][0]["replacement"], "t5");
    p.json(&["stop"]);
    let r = p.json(&["report"]);
    assert_eq!(r["attention"][0]["error"], "provider_error");
    assert_eq!(
        r["attempts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["member"] == "tester")
            .count(),
        1
    );
    let db = p.db();
    let order:bool=db.query_row("SELECT (SELECT sequence FROM events WHERE type='cycle.resolved') < (SELECT sequence FROM events WHERE type='cycle.advanced')",[],|r|r.get(0)).unwrap();
    assert!(order);
}
