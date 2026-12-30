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

fn plain(p: &Project, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
        .current_dir(p.0.path())
        .env_clear()
        .env("NOXLET_HOME", p.0.path().join("state"))
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn stored_cycle_history_distinguishes_recorded_generations() {
    let p = setup("tools: none", "5", "Synthetic replay");
    let mut snapshot = serde_json::json!({
        "id":"c1", "thread":"th1", "state":"held", "kind":"hold", "at":1700000000,
        "max_runs":5, "expires_at":1700003600, "reason":"decision",
        "operator_required":true, "pending_decisions":["d1"], "report_overdue":true
    });
    let mut stored = Vec::new();
    for (sequence, generation) in [(1, 1), (2, 1), (3, 2)] {
        snapshot["sequence"] = sequence.into();
        snapshot["draining"] = (sequence == 3).into();
        snapshot["unsettled"] = serde_json::json!([
            {"job":"t2", "state":"failed", "generation":generation, "manager":"t1",
             "failure_class":"execution", "error":"worker_exit", "effects":"unknown"},
            {"job":"x3", "state":"queued", "generation":1},
            {"job":"t4", "state":"queued", "generation":0},
            {"job":"x5", "state":"queued"},
            {"job":"t6", "state":"queued", "generation":null},
            {"job":"t1", "state":"running", "generation":2}
        ]);
        p.db()
            .execute(
                "INSERT INTO cycle_reports VALUES(1,?1,?2)",
                (sequence, snapshot.to_string()),
            )
            .unwrap();
        stored.push(snapshot.clone());
    }
    let before = p.json(&["log"]);
    let live = p.json(&["cycle", "show", "c1"]);
    let history = plain(&p, &["cycle", "report", "c1"]);
    let replay = plain(&p, &["cycle", "report", "c1", "--after", "1"]);
    println!("Synthetic history:\n{history}After 1:");
    for line in replay
        .lines()
        .filter(|l| l.starts_with("Report ") || l.contains("t2 ·"))
    {
        println!("{line}");
    }
    let reports = p.json(&["cycle", "report", "c1"]);
    assert_eq!(reports["reports"], Value::Array(stored));
    for report in reports["reports"].as_array().unwrap() {
        println!("{}: {}", report["sequence"], report["unsettled"]);
    }
    assert_eq!(replay, &history[history.find("Report 2").unwrap()..]);
    assert_eq!(
        plain(&p, &["cycle", "report", "c1", "--after", "3"]).trim(),
        "No entries."
    );
    assert_eq!(p.json(&["cycle", "show", "c1"]), live);
    assert_eq!(p.json(&["log"]), before);
    let failures: Vec<_> = history
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("t2 "))
        .collect();
    assert_eq!(
        failures,
        [
            "t2 · failed · generation 1",
            "t2 · failed · generation 1",
            "t2 · failed · generation 2"
        ]
    );
    assert!(history.contains("Final report was waiting for admitted work or reconciliation."));
    for fact in [
        "Report 1 · hold · 1700000000",
        "execution · worker_exit · effects: unknown",
        "x3 · queued · generation 1",
        "t4 · queued · unclaimed",
        "x5 · queued · generation unknown",
        "t6 · queued · generation unknown",
        "t1 · running · generation 2",
        "Recovery belonged to t1",
        "Operator attention was required",
        "Pending decision: d1",
        "Report was overdue",
        "noxlet cycle show c1",
    ] {
        assert!(history.contains(fact), "{fact}");
    }
    for advice in [
        "keep the supervisor running",
        "Inspect",
        "retry",
        "requires supervision",
    ] {
        assert!(!history.contains(advice), "{advice}");
    }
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
    let history = plain(&p, &["cycle", "report", "c1"]);
    let current = plain(&p, &["cycle", "show", "c1"]);
    println!("Stored:\n{history}Live:\n{current}");
    assert!(current.contains("c1 · finished"));
    assert!(!history.contains("keep the supervisor running"));
    assert!(history.contains("Recovery belonged to t1"));
    assert!(history.contains("noxlet cycle show c1"));
    assert!(history.contains("t2 #1 replaced by t3 · r1"));
    let status = plain(&p, &["status"]);
    assert!(!status.contains("worker_exit"), "{status}");
    assert!(status.contains("1 failed (1 resolved)"), "{status}");
    let list = plain(&p, &["task", "list"]);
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
        if title == "RECOVERY_WRITE" {
            p.inspect_and_resume("t2");
        }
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
    let show = || {
        let log = p.json(&["log"]);
        let detail = plain(&p, &["task", "show", "t3"]);
        assert_eq!(p.json(&["log"]), log);
        let replacement = p.json(&["task", "show", "t3"]);
        assert_eq!(replacement["state"], "done");
        assert_eq!(replacement["replaces"], "t2");
        assert_eq!(replacement["failed_generation"], 1);
        let source = p.json(&["task", "show", "t2"]);
        assert_eq!(source["state"], "failed");
        assert_eq!(source["generation"], 1);
        (detail, replacement)
    };
    let (before, completed) = show();
    assert!(completed["resolution"].is_null());
    assert!(read(&["task", "show", "t3"])["resolution"].is_null());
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
    let (after, accepted) = show();
    println!("Before acceptance:\n{before}\nAfter acceptance:\n{after}");
    assert_eq!(read(&["task", "show", "t3"])["resolution"], "r1");
    assert_eq!(accepted["resolution"], "r1");
    assert_eq!(accepted["evidence"], completed["evidence"]);
    let decision = p.json(&["decision", "show", "r1"]);
    assert_eq!(decision["task"], "t2");
    assert_eq!(decision["reason"], "same revision verified");
    let source = plain(&p, &["task", "show", "t2"]);
    for field in [
        "failed",
        "Failure class: model",
        "Effects:",
        "Replacement: t3",
        "Accepted for this link: r1",
    ] {
        assert!(source.contains(field), "{source}");
    }
    assert!(
        before.contains("No acceptance recorded for this link")
            && !before.contains("Accepted for this link")
            && after
                .lines()
                .any(|line| line == "Accepted for this link: r1"),
        "Before acceptance:\n{before}\nAfter acceptance:\n{after}"
    );
    for detail in [&before, &after] {
        assert!(detail.lines().any(|line| line == "done"), "{detail}");
        assert!(
            detail.contains(completed["evidence"].as_str().unwrap()),
            "{detail}"
        );
        assert!(detail.contains("Latest recorded recovery link"), "{detail}");
        assert!(detail.contains("Replaces: t2"), "{detail}");
        assert!(detail.contains("Failed generation: 1"), "{detail}");
    }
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
fn stopped_resolutions_show_only_the_latest_link_on_a_shared_replacement() {
    let p = setup("tools: project, recovery: review", "8", "CAPTURE_HANG");
    p.json(&["start"]);
    for title in ["BAD_EXIT", "BROKEN", "equivalent check"] {
        assert!(
            member(&p, &["task", "--to", "check", title])
                .status
                .success()
        );
    }
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["task", "show", "t4"], |t| t["state"] == "done");
    p.json(&["stop"]);
    let unlinked = plain(&p, &["task", "show", "t4"]);
    assert!(!unlinked.contains("recovery link"));
    assert!(!unlinked.contains("Failed generation"));
    assert!(!unlinked.contains("for this link"));
    for (task, record) in [("t2", "r1"), ("t3", "r2")] {
        p.json(&[
            "cycle",
            "resolve",
            "c1",
            task,
            "--generation",
            "1",
            "--replacement",
            "t4",
            "--reason",
            "Equivalent result",
        ]);
        let detail = plain(&p, &["task", "show", "t4"]);
        assert!(detail.starts_with(&unlinked), "{detail}");
        assert!(detail.contains("Latest recorded recovery link"), "{detail}");
        assert!(detail.contains(&format!("Replaces: {task}")), "{detail}");
        assert!(detail.contains("Failed generation: 1"), "{detail}");
        assert!(
            detail.contains(&format!("Accepted for this link: {record}")),
            "{detail}"
        );
        assert_eq!(detail.matches("Replaces:").count(), 1);
        assert_eq!(detail.matches("Accepted for this link:").count(), 1);
        assert_eq!(p.json(&["decision", "show", record])["author"], "operator");
    }
    assert_eq!(p.json(&["status"])["resolved_failures"], 2);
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
fn operator_can_settle_an_inspected_timeout_without_replaying_the_writer() {
    let p = setup("tools: project, timeout_seconds: 1", "6", "CAPTURE_HANG");
    assert_eq!(p.json(&["team", "show", "lead"])["timeout_seconds"], 300);
    p.json(&["start"]);
    assert!(
        member(&p, &["task", "--to", "check", "HANG"])
            .status
            .success()
    );
    block(&p, "t2");
    p.json(&["stop"]);
    let config = p.0.path().join("noxlet.yaml");
    fs::write(
        &config,
        fs::read_to_string(&config)
            .unwrap()
            .replace("timeout_seconds: 1", "timeout_seconds: 30"),
    )
    .unwrap();
    p.json(&["start"]);
    p.until(&["task", "show", "t2"], |t| t["state"] == "failed");
    assert_eq!(p.json(&["task", "show", "t2"])["error"], "timeout");
    let args = [
        "cycle",
        "resolve",
        "c1",
        "t2",
        "--generation",
        "1",
        "--inspected-revision",
        "freeze-42",
        "--reason",
        "Verified stopped writer and checked diff",
    ];
    failure(p.command(&args).output().unwrap(), "supervisor_active");
    fs::write(p.0.path().join("release"), "").unwrap();
    p.json(&["stop"]);
    assert_eq!(p.json(&["task", "show", "t1"])["state"], "queued");
    failure(
        p.command(&["task", "retry", "t2"]).output().unwrap(),
        "inspection_required",
    );
    let before = p.json(&["log"]);
    let mut stale = args;
    stale[5] = "2";
    failure(p.command(&stale).output().unwrap(), "cycle_conflict");
    assert_eq!(p.json(&["log"]), before);
    let s = p.json(&args);
    assert_eq!(s["state"], "active");
    assert_eq!(s["charged"], 2);
    assert_eq!(s["resolved"][0]["inspected_revision"], "freeze-42");
    assert!(s["resolved"][0]["replacement"].is_null());
    let source = p.json(&["task", "show", "t2"]);
    assert_eq!(source["state"], "failed");
    assert_eq!(source["resolution"], "r1");
    assert_eq!(source["inspected_revision"], "freeze-42");
    assert_eq!(
        p.json(&["report"])["attention"][0]["inspected_revision"],
        "freeze-42"
    );
    assert_eq!(p.json(&["decision", "show", "r1"])["author"], "operator");
    assert_eq!(p.json(&["status"])["resolved_failures"], 1);
    assert_eq!(p.json(&["report"])["attention"][0]["resolution"], "r1");
    for cmd in [
        &["task", "list"][..],
        &["task", "show", "t2"],
        &["report"],
        &["cycle", "show", "c1"],
    ] {
        let text = plain(&p, cmd);
        assert!(text.contains("r1") && !text.contains("by —"), "{text}");
    }
    failure(p.command(&args).output().unwrap(), "cycle_conflict");
    failure(
        p.command(&["task", "retry", "t2"]).output().unwrap(),
        "cycle_closed",
    );
    fs::remove_file(p.0.path().join("release")).unwrap();
    p.json(&["start"]);
    failure(
        member(&p, &["task", "--key", "another", "--to", "check", "HANG"]),
        "recovery_conflict",
    );
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["cycle", "show", "c1"], |s| s["state"] == "finished");
    p.json(&["stop"]);
    assert_eq!(p.json(&["report"])["attempts"].as_array().unwrap().len(), 3);
}

#[test]
fn inspection_refuses_non_writers_and_non_timeout_failures() {
    for (config, brief) in [
        ("tools: none, timeout_seconds: 1", "INSPECT_CONTINUE"),
        (
            "tools: project, recovery: review, timeout_seconds: 1",
            "INSPECT_CONTINUE",
        ),
        ("tools: project", "RECOVERY_BUG"),
    ] {
        let p = setup(config, "5", brief);
        p.json(&["start"]);
        p.until(&["status"], |s| s["tasks"]["failed"] == 1);
        p.json(&["stop"]);
        let t = p.json(&["task", "show", "t2"]);
        assert_eq!(
            t["error"],
            if brief == "RECOVERY_BUG" {
                "implementation_failed"
            } else {
                "timeout"
            }
        );
        let before = p.json(&["log"]);
        failure(
            p.command(&[
                "cycle",
                "resolve",
                "c1",
                "t2",
                "--generation",
                "1",
                "--inspected-revision",
                "rev1",
                "--reason",
                "Check eligibility",
            ])
            .output()
            .unwrap(),
            "cycle_conflict",
        );
        assert_eq!(p.json(&["log"]), before);
        let status = plain(&p, &["status"]);
        assert_eq!(
            status.contains("task inspect t2 --generation 1"),
            brief == "RECOVERY_BUG",
            "{status}"
        );
        assert!(!status.contains("Timed-out work"));
        assert_eq!(
            p.json(&["decision", "list"])["records"],
            serde_json::json!([])
        );
    }
}

fn stopped_writer_timeout() -> Project {
    let p = setup(
        "tools: project, timeout_seconds: 1",
        "4",
        "INSPECT_CONTINUE",
    );
    p.json(&["start"]);
    p.until(&["status"], |s| s["workspace_holds"][0]["job"] == "t2");
    p.json(&["stop"]);
    p
}

#[test]
fn workspace_hold_for_a_timed_out_delivery_offers_only_inspection() {
    let p = team("tools: project, timeout_seconds: 1");
    p.json(&["send", "--to", "check", "HANG"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["workspace_holds"][0]["job"] == "x1");
    p.json(&["stop"]);
    assert_eq!(
        p.json(&["status"])["workspace_holds"][0]["error"],
        "timeout"
    );
    let status = plain(&p, &["status", "--verbose"]);
    assert!(
        status.contains("task inspect x1 --generation 1"),
        "{status}"
    );
    assert!(!status.contains("Timed-out work"));
}

#[test]
fn workspace_hold_explains_inspection_before_releasing_only_the_hold() {
    let p = stopped_writer_timeout();
    let log = p.json(&["log"]);
    let status = plain(&p, &["status"]);
    assert!(
        status.contains("noxlet task inspect t2 --generation 1 --reason"),
        "{status}"
    );
    assert!(
        status.contains("does not settle a cycle failure"),
        "{status}"
    );
    assert!(
        status.contains("noxlet guide") && status.contains("Timed-out work"),
        "{status}"
    );
    assert!(!status.contains("cycle resolve"));
    let guide = plain(&p, &["guide"]);
    assert!(guide.contains("### Timed-out work") && guide.contains("unchanged instructions"));
    assert_eq!(p.json(&["log"]), log);
    p.inspect("t2");
    assert!(!plain(&p, &["status"]).contains("task inspect"));
    assert_eq!(
        p.json(&["status"])["workspace_holds"],
        serde_json::json!([])
    );
    let cycle = p.json(&["cycle", "show", "c1"]);
    assert!(
        cycle["unsettled"]
            .as_array()
            .unwrap()
            .iter()
            .any(|j| j["job"] == "t2" && j["generation"] == 1),
        "{cycle}"
    );
    assert_eq!(cycle["charged"], 2);
    assert_eq!(p.json(&["task", "show", "t2"])["state"], "failed");
}

#[test]
fn inspected_child_releases_only_the_funded_successor_and_never_reruns() {
    let p = stopped_writer_timeout();
    let before = p.json(&["cycle", "show", "c1"]);
    assert_eq!(before["charged"], 2);
    assert_eq!(before["reserved"], 1);
    let args = [
        "cycle",
        "resolve",
        "c1",
        "t2",
        "--generation",
        "1",
        "--inspected-revision",
        "rev1",
        "--reason",
        "Saved the inspected draft",
    ];
    let artifact = p.0.path().join("draft");
    assert_eq!(fs::read_to_string(&artifact).unwrap(), "draft\n");
    let log = p.json(&["log"]);
    p.db().execute_batch("CREATE TRIGGER reject_resolution BEFORE INSERT ON events WHEN NEW.type='cycle.resolved' BEGIN SELECT RAISE(ABORT,'no commit'); END;").unwrap();
    failure(p.command(&args).output().unwrap(), "database_error");
    assert_eq!(p.json(&["log"]), log);
    assert_eq!(
        p.json(&["decision", "list"])["records"],
        serde_json::json!([])
    );
    p.db().execute_batch("DROP TRIGGER reject_resolution; UPDATE jobs SET state='needs_reconciliation' WHERE id=1").unwrap();
    failure(p.command(&args).output().unwrap(), "cycle_conflict");
    p.db()
        .execute_batch("UPDATE jobs SET state='queued' WHERE id=1")
        .unwrap();
    let accepted = p.json(&args);
    assert_eq!(
        p.json(&["status"])["workspace_holds"],
        serde_json::json!([])
    );
    assert_eq!(accepted["resolved"][0]["inspected_revision"], "rev1");
    assert_eq!(accepted["reserved"], 1);
    assert_eq!(accepted["charged"], 2);
    failure(
        p.command(&["task", "retry", "t2"]).output().unwrap(),
        "cycle_closed",
    );
    p.json(&["start"]);
    let done = p.until(&["cycle", "show", "c1"], |s| s["state"] == "finished");
    assert_eq!(done["ordinal"], 2);
    assert_eq!(done["charged"], 4);
    assert_eq!(fs::read_to_string(artifact).unwrap(), "draft\n");
    assert_eq!(p.json(&["task", "show", "t2"])["generation"], 1);
}

#[test]
fn duplicate_already_waiting_does_not_run_after_inspection() {
    let p = setup("tools: project, timeout_seconds: 1", "6", "CAPTURE_HANG");
    p.json(&["start"]);
    for key in ["a", "b"] {
        assert!(
            member(
                &p,
                &["task", "--key", key, "--to", "check", "DRAFT_TIMEOUT"]
            )
            .status
            .success()
        );
    }
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["status"], |s| s["workspace_holds"][0]["job"] == "t2");
    p.json(&["stop"]);
    assert_eq!(p.json(&["task", "show", "t3"])["generation"], 0);
    p.json(&[
        "cycle",
        "resolve",
        "c1",
        "t2",
        "--generation",
        "1",
        "--inspected-revision",
        "draft-1",
        "--reason",
        "One write verified",
    ]);
    p.json(&["start"]);
    let t = p.until(&["task", "show", "t3"], |t| t["state"] == "failed");
    assert_eq!(t["error"], "recovery_conflict");
    assert_eq!(t["generation"], 0);
    assert_eq!(
        fs::read_to_string(p.0.path().join("draft")).unwrap(),
        "draft\n"
    );
}

#[test]
fn inspected_writer_cannot_be_replayed_by_message_or_new_key() {
    let p = team("tools: project, timeout_seconds: 1");
    let file = p.0.path().join("noxlet.yaml");
    fs::write(
        &file,
        fs::read_to_string(&file)
            .unwrap()
            .replace("recover: [check]", "communicate: [check]")
            .replace("concurrency: 1", "concurrency: 2"),
    )
    .unwrap();
    p.json(&["task", "CAPTURE_HANG"]);
    p.json(&["start"]);
    let args = ["task", "--key", "one", "--to", "check", "DRAFT_TIMEOUT"];
    let first = member(&p, &args);
    assert!(first.status.success());
    p.until(&["task", "show", "t2"], |t| t["state"] == "failed");
    for op in ["send", "ask", "task"] {
        failure(
            member(&p, &[op, "--key", "two", "--to", "check", "DRAFT_TIMEOUT"]),
            "recovery_conflict",
        );
    }
    assert_eq!(first.stdout, member(&p, &args).stdout);
    fs::write(p.0.path().join("release-parent"), "").unwrap();
    p.until(&["task", "show", "t1"], |t| t["state"] == "done");
    p.json(&["stop"]);
    p.json(&[
        "task",
        "inspect",
        "t2",
        "--generation",
        "1",
        "--reason",
        "Checked draft",
    ]);
    assert_eq!(
        fs::read_to_string(p.0.path().join("draft")).unwrap(),
        "draft\n"
    );
    assert_eq!(
        p.json(&["thread", "show", "th1"])["messages"],
        serde_json::json!([])
    );
}

#[test]
fn deadline_covers_acknowledgement_and_redirected_descendants() {
    for action in ["LATE_WRITE", "SLOW_ACK"] {
        let p = team("tools: project, timeout_seconds: 1");
        p.json(&["task", "--to", "check", action]);
        if action == "SLOW_ACK" {
            p.db().execute_batch("CREATE TRIGGER slow_ack BEFORE INSERT ON events WHEN NEW.type='worker.started' BEGIN SELECT (WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<6000000) SELECT sum(i) FROM n); END").unwrap();
        }
        p.json(&["start"]);
        let t = p.until(&["task", "show", "t1"], |t| {
            !matches!(t["state"].as_str(), Some("running" | "queued"))
        });
        p.json(&["stop"]);
        if action == "LATE_WRITE" {
            let pid = fs::read_to_string(p.0.path().join("child-ready")).unwrap();
            assert!(
                !Command::new("/bin/kill")
                    .args(["-0", pid.trim()])
                    .output()
                    .unwrap()
                    .status
                    .success()
            );
        }
        assert_eq!(t["error"], "timeout", "{t}");
        assert!(!p.0.path().join("draft").exists());
    }
}

#[test]
fn verbose_task_shows_pinned_timeout_cap_after_an_increase() {
    for (setting, old_cap) in [("", 300), (", timeout_seconds: 120", 120)] {
        let p = Project::new();
        let configure = |timeout: &str| {
            fs::write(
                p.0.path().join("noxlet.yaml"),
                format!("team: {{writer: {{instructions: Draft., tools: project{timeout}}}}}\n"),
            )
            .unwrap();
        };
        configure(setting);
        p.json(&["task", "First draft"]);
        configure(", timeout_seconds: 900");
        p.json(&["task", "Second draft"]);
        assert_eq!(p.json(&["team", "show", "writer"])["timeout_seconds"], 900);
        assert!(!plain(&p, &["task", "list"]).contains("Pinned timeout cap"));

        for (id, cap) in [("t1", old_cap), ("t2", 900)] {
            let task = p.json(&["task", "show", id]);
            assert_eq!(task["state"], "queued");
            assert_eq!(task["generation"], 0);
            if cap == 300 {
                assert!(task["assignment"].get("timeout_seconds").is_none());
            } else {
                assert_eq!(task["assignment"]["timeout_seconds"], cap);
            }
            assert!(!plain(&p, &["task", "show", id]).contains("Pinned timeout cap"));
            let detail = plain(&p, &["task", "show", id, "--verbose"]);
            assert_eq!(p.json(&["task", "show", id, "--verbose"]), task);
            let expected = format!("Pinned timeout cap: {cap} s");
            assert!(
                detail.lines().any(|line| line == expected),
                "{id}: {detail}"
            );
        }
    }
}

#[test]
fn timeout_limits_are_bounded_and_can_be_shortened_after_intake() {
    let p = Project::new();
    let config = p.0.path().join("noxlet.yaml");
    let set = |n| {
        fs::write(
            &config,
            format!(
                "team: {{writer: {{instructions: Draft., tools: project, timeout_seconds: {n}}}}}\n"
            ),
        )
        .unwrap()
    };
    for n in [0, 3601] {
        set(n);
        failure(
            p.command(&["config", "validate"]).output().unwrap(),
            "invalid_config",
        );
    }
    set(900);
    assert_eq!(p.json(&["team", "show", "writer"])["timeout_seconds"], 900);
    p.json(&["task", "HANG"]);
    set(1);
    assert!(plain(&p, &["task", "show", "t1", "--verbose"]).contains("Pinned timeout cap: 900 s"));
    p.json(&["start"]);
    let t = p.until(&["task", "show", "t1"], |t| {
        t["state"] != "queued" && t["state"] != "running"
    });
    assert_eq!(t["error"], "timeout");
    assert_eq!(t["assignment"]["timeout_seconds"], 900);
    let status = plain(&p, &["status"]);
    assert!(
        status.contains("Only for qualifying timed-out cycle children"),
        "{status}"
    );
    assert!(!status.contains("cycle resolve"));
    assert_eq!(p.json(&["report"])["attempts"][0]["timeout_seconds"], 1);
    assert!(plain(&p, &["task", "show", "t1", "--verbose"]).contains("Pinned timeout cap: 900 s"));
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
    for command in [["cycle", "show", "c1"].as_slice(), &["cycle", "list"]] {
        assert!(
            plain(&p, command).contains("Recovery belongs to t1; keep the supervisor running.")
        );
    }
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
    let historical = plain(&p, &["task", "show", "t2"]);
    assert!(historical.contains("Attempts: 2"), "{historical}");
    assert!(historical.contains("Failed generation: 1"), "{historical}");
    assert!(
        historical.contains("Accepted for this link: r1"),
        "{historical}"
    );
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
