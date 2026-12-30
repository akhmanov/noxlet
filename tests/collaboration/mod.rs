use super::*;

#[test]
fn trace_counts_refusals_and_repeated_reads_without_expanding_member_scope() {
    let p = team(6, 1);
    p.json(&["task", "--to", "observer", "other"]);
    p.json(&["task", "CAPTURE_HANG"]);
    p.json(&["start", "--trace"]);
    let path = p.0.path().join("attempt-context");
    p.until(&["status"], |_| path.exists());
    let ctx = fs::read_to_string(path).unwrap();
    let member = |args: &[&str]| p.command(args).env("NOXLET_CALLER", &ctx).output().unwrap();
    let out = member(&["report", "--task", "t1", "--steps"]);
    assert!(out.status.success());
    let other: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(other["attempts"], serde_json::json!([]));
    let out = member(&["status"]);
    assert!(out.status.success());
    assert_eq!(member(&["status"]).stdout, out.stdout);
    failure(member(&["task", "show", "t1"]), "member_denied");
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    p.json(&["stop"]);
    let v = p.json(&["report", "--member", "author", "--commands"]);
    let status = &v["commands"]["status"];
    assert_eq!(status["calls"], 2);
    assert_eq!(status["repeats"], 1);
    assert_eq!(status["response_bytes"], out.stdout.len() * 2);
    assert_eq!(v["commands"]["task show"]["failures"], 1);
    assert_eq!(v["commands"]["report"]["calls"], 1);
    assert!(!v.to_string().contains(&ctx));
}

#[test]
fn keyed_operations_survive_yield_and_synthesis_does_not_repeat_work() {
    let p = team(5, 1);
    p.json(&["task", "RECOVER_SUMMARY"]);
    p.json(&["start", "--trace"]);
    let failed = p.until(&["task", "show", "t1"], |t| t["state"] == "failed");
    assert_eq!(failed["error"], "invalid_result");
    p.json(&["stop"]);
    p.json(&[
        "task",
        "inspect",
        "t1",
        "--generation",
        "2",
        "--reason",
        "Verified prior draft before synthesis",
    ]);
    p.json(&["task", "retry", "t1", "--synthesis-only"]);
    p.json(&["start", "--trace"]);
    let t = p.until(&["task", "show", "t1"], |t| {
        t["state"] == "done" || t["state"] == "failed"
    });
    assert_eq!(t["evidence"].as_str().unwrap(), "Я".repeat(6000));
    assert_eq!(
        p.json(&["task", "list"])["tasks"].as_array().unwrap().len(),
        2
    );
    assert_eq!(
        p.json(&["decision", "list"])["records"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(p.json(&["decision", "show", "r1"])["superseded_by"], "r2");
    assert_eq!(p.json(&["report"])["requests"][0]["runs"], 4);
    let detail = p.json(&["report", "--task", "t1", "--prompts", "--efficiency"]);
    let s = &detail["efficiency"];
    assert_eq!(s["launches"], 3);
    assert_eq!(s["retries"], 1);
    assert_eq!(s["resumes"], 1);
    assert_eq!(s["repeated_result_bytes"], 7);
    assert_eq!(s["inline_result_bytes"], 14);
    let last = p.json(&["report", "--task", "t1", "--generation", "3", "--prompts"]);
    assert_eq!(last["attempts"][0], detail["attempts"][2]);
    assert_eq!(last["attempts"][0]["elapsed_ms"], s["retry_ms"]);
    assert_eq!(last["attempts"][0]["repeated_result_bytes"], 7);
}

#[test]
fn multiple_waits_do_not_resume_until_the_last_child_even_if_first_already_finished() {
    let p = team(4, 1);
    p.json(&["config", "set", "--workers", "2"]);
    p.json(&["task", "CAPTURE_HANG"]);
    p.json(&["start"]);
    let path = p.0.path().join("attempt-context");
    p.until(&["status"], |_| path.exists());
    let token = fs::read_to_string(path).unwrap();
    let run = |args: &[&str]| {
        let out = p
            .command(args)
            .env("NOXLET_CALLER", &token)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    };
    run(&["task", "--to", "editor", "early"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    run(&["task", "--to", "editor", "HANG"]);
    run(&["yield", "--after", "t2,t3"]);
    fs::write(p.0.path().join("release-parent"), "").unwrap();
    let blocked = p.until(&["task", "show", "t1"], |t| t["state"] == "blocked");
    assert_eq!(blocked["blocked_by"], serde_json::json!(["t3"]));
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 3);
    assert_eq!(p.json(&["task", "show", "t1"])["generation"], 2);
}

#[test]
fn a_body_only_change_invalidates_approval() {
    let p = team(4, 1);
    fs::write(p.0.path().join("body"), "First scope\n").unwrap();
    p.json(&[
        "task",
        "--require-approval",
        "--body-file",
        "body",
        "Review",
    ]);
    p.db()
        .execute("UPDATE jobs SET body='Different scope'", [])
        .unwrap();
    failure(
        p.command(&["decision", "answer", "d1", "approve"])
            .output()
            .unwrap(),
        "decision_conflict",
    );
    p.json(&["start"]);
    let next = p.until(&["decision"], |d| d["decisions"][0]["id"] == "d2");
    assert_eq!(
        next["decisions"][0]["instruction"],
        "Review\nDifferent scope"
    );
    assert_eq!(p.json(&["status"])["tasks"]["running"], 0);
}

#[test]
fn member_cli_repairs_handoff_and_retrieves_exact_result_after_restart() {
    let p = team(5, 1);
    p.json(&["task", "--to", "observer", "private-other"]);
    p.json(&["task", "CAPTURE_HANG"]);
    p.json(&["start"]);
    let context = p.0.path().join("attempt-context");
    p.until(&["status"], |_| context.exists());
    let token = fs::read_to_string(context).unwrap();
    let member = |args: &[&str]| {
        p.command(args)
            .env("NOXLET_CALLER", &token)
            .output()
            .unwrap()
    };
    let read = |args: &[&str]| {
        let out = member(args);
        assert!(out.status.success(), "{args:?} {out:?}");
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    assert_eq!(read(&["whoami"])["task"], "t2");
    assert!(!read(&["report"]).to_string().contains("private-other"));
    failure(member(&["task", "show", "t1"]), "member_denied");
    failure(member(&["thread", "show", "th1"]), "member_denied");
    failure(
        member(&["decision", "answer", "d1", "approve"]),
        "member_denied",
    );
    assert!(
        !String::from_utf8(member(&["task", "--help"]).stdout)
            .unwrap()
            .contains("--require-approval")
    );
    failure(
        member(&["task", "--to", "editor", &"Я".repeat(1025)]),
        "invalid_title",
    );
    let body = "Контекст\n".repeat(900);
    let file = p.0.path().join("brief");
    fs::write(&file, &body).unwrap();
    let submit = [
        "task",
        "--to",
        "editor",
        "--key",
        "review",
        "--body-file",
        "brief",
        "ASK for scope",
    ];
    assert_eq!(read(&submit)["id"], "t3");
    assert_eq!(read(&submit)["id"], "t3");
    fs::write(file, "changed").unwrap();
    failure(member(&submit), "key_conflict");
    assert_eq!(read(&["task", "show", "t3"])["body"], body);
    assert_eq!(read(&["yield", "--after", "t3"])["staged"], "yield");
    failure(member(&["fail", "late"]), "intent_conflict");
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    let answer = Command::new(env!("CARGO_BIN_EXE_noxlet"))
        .current_dir(p.0.path())
        .env_clear()
        .env("NOXLET_HOME", p.0.path().join("state"))
        .args(["decision", "answer", "d1", "alpha"])
        .output()
        .unwrap();
    let text = String::from_utf8(answer.stdout).unwrap();
    assert!(
        text.contains("task show t2") && text.contains("task show t3"),
        "{text}"
    );
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 3);
    assert_eq!(p.json(&["task", "show", "t2"])["generation"], 2);
    assert_eq!(p.json(&["task", "show", "t3"])["generation"], 2);
}

#[test]
fn report_separates_a_failed_attempt_from_a_refused_retry() {
    let p = team(5, 1);
    p.json(&["task", "CHECK_ARTIFACT"]);
    p.json(&["start"]);
    p.inspect_and_resume("t2");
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
    p.inspect_and_resume("t2");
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
        assert_eq!(b["tasks"][0]["evidence"], "recipient_denied");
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
    p.inspect("t1");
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
fn fragmented_member_frame_is_bounded_and_only_complete_commands_commit() {
    use std::{io::Write, net::TcpStream};
    let p = team(4, 1);
    p.json(&["task", "CAPTURE_HANG"]);
    p.json(&["start"]);
    let file = p.0.path().join("attempt-context");
    p.until(&["status"], |_| file.exists());
    let token = fs::read_to_string(file).unwrap();
    let (port, key) = token.split_once(':').unwrap();
    let open = || {
        let socket =
            TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port.parse::<u16>().unwrap()))
                .unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        socket
    };
    let response = |socket| {
        let mut line = String::new();
        BufReader::new(socket).read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()
    };
    let request = serde_json::json!({"command":"Task","to":"editor","title":"check","key":"one","wait":false});
    let mut incomplete = open();
    write!(incomplete, "{key} {request}").unwrap();
    assert_eq!(response(incomplete)["error"]["code"], "stale_attempt");
    assert_eq!(
        p.json(&["task", "list"])["tasks"].as_array().unwrap().len(),
        1
    );
    let mut split = open();
    write!(split, "{key} ").unwrap();
    // Observe the gap without exceeding the receive deadline. A nonblocking
    // accepted socket can reject the command before the second write.
    let mut byte = [0];
    let deadline = Instant::now() + Duration::from_millis(85);
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        if left.is_zero() {
            break;
        }
        split.set_read_timeout(Some(left)).unwrap();
        match split.peek(&mut byte) {
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::Interrupted
                        | std::io::ErrorKind::WouldBlock
                        | std::io::ErrorKind::TimedOut
                ) =>
            {
                continue;
            }
            gap => panic!("premature response: {gap:?}"),
        }
    }
    split
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    writeln!(split, "{request}").unwrap();
    assert_eq!(response(split)["value"]["id"], "t2");
    assert_eq!(
        p.json(&["task", "list"])["tasks"].as_array().unwrap().len(),
        2
    );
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
        p.inspect_and_resume("t2");
        let b = p.until(&["task", "list"], |b| {
            b["tasks"][0]["state"] == "done" || b["tasks"][0]["state"] == "failed"
        });
        assert_eq!(b["tasks"][1]["evidence"], error, "{b}");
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
        let task = &b["tasks"][0];
        assert_eq!(task["state"], "failed");
        assert_eq!(
            task["evidence"].as_str().or(task["error"].as_str()),
            Some(reason),
            "{b}"
        );
        assert_eq!(b["tasks"].as_array().unwrap().len(), 1);
    }
}
