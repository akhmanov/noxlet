use super::*;

#[test]
fn report_separates_a_failed_attempt_from_a_refused_retry() {
    let p = team(5, 1);
    p.json(&["task", "CHECK_ARTIFACT"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    p.json(&["stop"]);
    p.json(&["task", "retry", "t2"]);
    let path = p.0.path().join("noxlet.yaml");
    fs::write(
        &path,
        fs::read_to_string(&path)
            .unwrap()
            .replace("delegate: [editor]", "delegate: []"),
    )
    .unwrap();
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["failed"] == 1);
    let report = p.json(&["report"]);
    assert_eq!(report["attention"][0]["error"], "worker_exit");
    assert_eq!(report["attention"][1]["error"], "policy_denied", "{report}");
    assert!(report["attention"][1]["generation"].is_null());
    assert_eq!(report["attempts"].as_array().unwrap().len(), 3);
}

#[test]
fn report_keeps_child_failure_and_partial_usage_after_retry() {
    let p = team(5, 1);
    p.json(&["task", "CHECK_ARTIFACT"]);
    p.json(&["start"]);
    p.until(&["status"], |s| {
        s["tasks"]["done"] == 1 && s["tasks"]["failed"] == 1
    });
    p.json(&["stop"]);
    assert!(p.0.path().join("artifact").exists());
    let report = p.json(&["report"]);
    assert_eq!(report["tasks"][0]["state"], "done");
    assert_eq!(report["attention"][0]["root"], "t1");
    assert_eq!(report["attention"][0]["job"], "t2");
    assert_eq!(report["attention"][0]["error"], "worker_exit");
    p.json(&["task", "retry", "t2"]);
    assert!(
        p.json(&["report"])["attention"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["job"] == "t2" && a["state"] == "queued")
    );
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    p.json(&["stop"]);
    let report = p.json(&["report"]);
    assert_eq!(report["attempts"].as_array().unwrap().len(), 4);
    assert_eq!(report["requests"][0]["runs"], 4);
    assert_eq!(report["requests"][0]["root"], "t1");
    assert_eq!(report["requests"][0]["measured_runs"]["steps"], 3);
    assert_eq!(report["requests"][0]["known"]["steps"], 3);
    assert!(report["requests"][0]["steps"].is_null());
    assert_eq!(report["attention"].as_array().unwrap().len(), 1);
    assert_eq!(report["attention"][0]["generation"], 1);
    assert_eq!(report["attention"][0]["error"], "worker_exit");
    let editor = &report["usage"][1];
    assert_eq!(editor["runs"], 2);
    assert!(editor["input_tokens"].is_null());
    assert_eq!(editor["known"]["input_tokens"], 6);
    assert_eq!(editor["measured_runs"]["input_tokens"], 1);
    let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
        .current_dir(p.0.path())
        .env_clear()
        .env("NOXLET_HOME", p.0.path().join("state"))
        .arg("report")
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("Request t1")
            && text.contains("steps: 3 known (3/4)")
            && text.contains("cache read/write"),
        "{text}"
    );
    assert!(
        text.contains("t1: t2 #1 editor failed (worker_exit)") && text.contains("6 known (1/2)"),
        "{text}"
    );
}

fn team(max_runs: usize, depth: usize) -> Project {
    let p = Project::new();
    fs::write(
        p.0.path().join("noxlet.yaml"),
        format!(
            r#"default_member: author
limits:
  concurrency: 1
  max_runs_per_task: {max_runs}
  max_delegation_depth: {depth}
team:
  author:
    instructions: Prepare the draft.
    tools: project
    permissions: {{delegate: [editor]}}
  editor:
    instructions: Check the draft.
    tools: project
    permissions: {{delegate: [author]}}
  observer: {{instructions: Observe.}}
"#
        ),
    )
    .unwrap();
    p
}

#[test]
fn internal_cli_only_delegates_to_granted_members_during_the_owning_attempt() {
    let p = team(2, 1);
    p.json(&["task", "INTERNAL_CLI"]);
    p.json(&["start"]);
    let b = p.until(&["task", "list"], |b| {
        b["tasks"][1]["state"] == "done" || b["tasks"][0]["state"] == "failed"
    });
    assert_eq!(b["tasks"].as_array().unwrap().len(), 2, "{b}");
    assert_eq!(b["tasks"][0]["state"], "done");
    assert_eq!(b["tasks"][1]["parent"], "t1");
    assert_eq!(b["tasks"][1]["member"], "editor");
    assert_eq!(b["tasks"][1]["title"], "child review");
    let context = fs::read_to_string(p.0.path().join("attempt-context")).unwrap();
    assert!(!b.to_string().contains(&context));
    let out = p
        .command(&["task", "--to", "editor", "late"])
        .env("NOXLET_CALLER", &context)
        .output()
        .unwrap();
    failure(out, "stale_attempt");
    assert_eq!(
        p.json(&["task", "list"])["tasks"].as_array().unwrap().len(),
        2
    );
    p.json(&["stop"]);
}

#[test]
fn pinned_and_current_permissions_must_both_allow_the_recipient() {
    for grant_first in [true, false] {
        let p = team(4, 2);
        let path = p.0.path().join("noxlet.yaml");
        let allowed = fs::read_to_string(&path).unwrap();
        let denied = allowed.replace("delegate: [editor]", "delegate: []");
        if !grant_first {
            fs::write(&path, &denied).unwrap();
        }
        p.json(&["task", "WAIT_REVIEW"]);
        fs::write(&path, if grant_first { &denied } else { &allowed }).unwrap();
        p.json(&["start"]);
        let b = p.until(&["task", "list"], |b| {
            b["tasks"][0]["state"] != "queued" && b["tasks"][0]["state"] != "running"
        });
        assert_eq!(b["tasks"][0]["error"], "recipient_denied");
        assert_eq!(b["tasks"].as_array().unwrap().len(), 1);
    }
}

#[test]
fn a_queued_child_does_not_run_on_a_revoked_delegation_after_restart() {
    let p = team(5, 1);
    p.json(&["task", "WAIT_REVIEW"]);
    p.json(&["start"]);
    p.until(&["task", "list"], |b| b["tasks"][1]["state"] == "waiting");
    p.json(&["stop"]);
    p.json(&["decision", "answer", "d1", "alpha"]);
    let path = p.0.path().join("noxlet.yaml");
    fs::write(
        &path,
        fs::read_to_string(&path)
            .unwrap()
            .replace("delegate: [editor]", "delegate: []"),
    )
    .unwrap();
    p.json(&["start"]);
    let b = p.until(&["task", "list"], |b| {
        matches!(b["tasks"][0]["state"].as_str(), Some("done" | "failed"))
    });
    assert_eq!(b["tasks"][1]["error"], "policy_denied");
    assert_eq!(b["tasks"][0]["evidence"], "Child failure reported");
    let report = p.json(&["report"]);
    assert_eq!(report["attention"][0]["error"], "policy_denied");
    assert!(report["attention"][0]["generation"].is_null());
    assert_eq!(report["attempts"].as_array().unwrap().len(), 3);
    assert_eq!(
        p.db()
            .query_row("SELECT count(*) FROM observations WHERE task=2", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap(),
        1
    );
}

#[test]
fn retries_cannot_bypass_the_persisted_request_budget() {
    let p = team(1, 1);
    p.json(&["task", "BAD_EXIT"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["failed"] == 1);
    p.json(&["stop"]);
    failure(
        p.command(&["task", "retry", "t1"]).output().unwrap(),
        "run_limit",
    );
    assert_eq!(p.json(&["task", "list"])["tasks"][0]["state"], "failed");
}

#[test]
fn independent_members_use_two_slots_but_never_share_one_member() {
    let p = team(4, 1);
    p.json(&["config", "set", "--workers", "2"]);
    for member in ["author", "author", "editor", "observer"] {
        p.json(&["task", "--to", member, "HANG"]);
    }
    p.json(&["start"]);
    let s = p.until(&["status"], |s| {
        s["workers"].as_array().unwrap().len() == 2 || s["tasks"]["done"] != 0
    });
    assert_eq!(s["tasks"]["queued"], 2, "{s}");
    assert_eq!(s["workers"][0]["task_id"], "t1");
    assert_eq!(s["workers"][1]["task_id"], "t3");
    fs::write(p.0.path().join("release"), "").unwrap();
}

#[test]
fn live_channel_refuses_changed_revision_and_forged_secret() {
    let p = team(4, 1);
    p.json(&["task", "CAPTURE_HANG"]);
    p.json(&["start"]);
    let file = p.0.path().join("attempt-context");
    p.until(&["worker", "list"], |s| {
        s["workers"][0]["pid"].is_number() && file.exists()
    });
    let context = fs::read_to_string(file).unwrap();
    let forged = format!("{}:{}", context.split_once(':').unwrap().0, "0".repeat(64));
    let invoke = |ctx: &str| {
        p.command(&["task", "--to", "editor", "late"])
            .env("NOXLET_CALLER", ctx)
            .output()
            .unwrap()
    };
    failure(invoke(&forged), "stale_attempt");
    p.db()
        .execute("UPDATE jobs SET title='new revision' WHERE id=1", [])
        .unwrap();
    failure(invoke(&context), "stale_attempt");
    assert_eq!(
        p.json(&["task", "list"])["tasks"].as_array().unwrap().len(),
        1
    );
    fs::write(p.0.path().join("release"), "").unwrap();
}

#[test]
fn an_unacknowledged_member_request_can_be_repeated_without_a_second_child() {
    let p = team(5, 1);
    p.json(&["task", "CAPTURE_HANG"]);
    p.json(&["start"]);
    let file = p.0.path().join("attempt-context");
    p.until(&["worker", "list"], |s| {
        s["workers"][0]["pid"].is_number() && file.exists()
    });
    let context = fs::read_to_string(file).unwrap();
    for _ in 0..2 {
        let out = p
            .command(&["task", "--to", "editor", "same child"])
            .env("NOXLET_CALLER", &context)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        assert_eq!(
            serde_json::from_slice::<Value>(&out.stdout).unwrap()["id"],
            "t2"
        );
    }
    assert_eq!(
        p.json(&["task", "list"])["tasks"].as_array().unwrap().len(),
        2
    );
    fs::write(p.0.path().join("release"), "").unwrap();
}

#[test]
fn malformed_internal_context_never_falls_back_to_operator() {
    let p = Project::new();
    for token in ["", "forged"] {
        failure(
            p.command(&["task", "not an operator"])
                .env("NOXLET_CALLER", token)
                .output()
                .unwrap(),
            "stale_attempt",
        );
    }
    assert!(
        p.json(&["task", "list"])["tasks"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn delegated_wait_yields_the_only_slot_and_resumes_once_after_restart() {
    let p = team(4, 1);
    p.json(&["task", "WAIT_REVIEW"]);
    p.json(&["start"]);
    let b = p.until(&["task", "list"], |b| {
        b["tasks"][1]["state"] == "waiting" || b["tasks"][0]["state"] == "failed"
    });
    assert_eq!(
        b["tasks"][0]["blocked_by"],
        serde_json::json!(["t2"]),
        "{b}"
    );
    p.json(&["stop"]);
    p.json(&["decision", "answer", "d1", "alpha"]);
    p.json(&["start"]);
    let b = p.until(&["task", "list"], |b| {
        b["tasks"][0]["state"] == "done" || b["tasks"][0]["state"] == "failed"
    });
    assert_eq!(b["tasks"][0]["evidence"], "Review incorporated", "{b}");
    assert_eq!(b["tasks"][0]["generation"], 2);
    assert_eq!(b["tasks"][1]["generation"], 2);
}

#[test]
fn ancestor_cycle_and_spent_budget_are_visible_to_waiter() {
    for (title, runs, error) in [
        ("CYCLE_ROOT", 6, "delegation_cycle"),
        ("WAIT_REVIEW", 3, "run_limit"),
    ] {
        let p = team(runs, 3);
        p.json(&["task", title]);
        p.json(&["start"]);
        let b = p.until(&["task", "list"], |b| {
            b["tasks"][0]["state"] == "done" || b["tasks"][0]["state"] == "failed"
        });
        assert_eq!(b["tasks"][1]["error"], error, "{b}");
        assert_eq!(b["tasks"][0]["evidence"], "Child failure reported");
        assert_eq!(p.json(&["status"])["pending_decisions"], 0);
    }
}

#[test]
fn rejected_delegation_never_strands_the_parent() {
    for (title, runs, depth, reason) in [
        ("WAIT_REVIEW", 2, 1, "run_limit"),
        ("WAIT_REVIEW", 5, 0, "depth_limit"),
        ("DENIED_TARGET", 4, 2, "recipient_denied"),
        ("BAD_EXIT_DELEGATE", 4, 1, "worker_exit"),
    ] {
        let p = team(runs, depth);
        p.json(&["task", title]);
        p.json(&["start"]);
        let b = p.until(&["task", "list"], |b| {
            b["tasks"][0]["state"] == "failed" || b["tasks"][0]["state"] == "done"
        });
        assert_eq!(b["tasks"][0]["error"], reason, "{b}");
        assert_eq!(b["tasks"].as_array().unwrap().len(), 1);
    }
}
