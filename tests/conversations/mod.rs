use super::*;

#[test]
fn first_conversation_no_wait_returns_before_a_slow_worker_finishes() {
    let p = Project::new();
    p.json(&["start"]);
    let stream = p.stream(&["ask", "--no-wait", "HANG"]);
    let receipt = stream.next();
    assert_eq!(receipt["id"], "m1");
    p.until(&["status"], |s| s["deliveries"]["running"] == 1);
    fs::write(p.0.path().join("release"), "").unwrap();
    assert_eq!(p.json(&["wait", "m1"])["reply"]["text"], "checked");
}

#[test]
fn first_conversation_waits_for_exact_reply_without_reposting() {
    let p = Project::new();
    let first = p.json(&["ask", "--key", "first", "same"]);
    assert_eq!(first["state"], "queued");
    assert_eq!(first["supervisor"], "stopped");
    let second = p.json(&["ask", "--no-wait", "same"]);
    p.json(&["start"]);
    let answer = p.json(&["ask", "--key", "first", "same"]);
    assert_eq!(answer["id"], first["id"]);
    assert_eq!(answer["reply"]["text"], "checked");
    let other = p.json(&["wait", second["id"].as_str().unwrap()]);
    assert_eq!(other["reply"]["reply_to"], "m2");
    assert_ne!(other["reply"]["id"], answer["reply"]["id"]);
    p.json(&["pause"]);
    assert_eq!(p.json(&["ask", "later"])["supervisor"], "paused");
    p.json(&["stop"]);
    assert_eq!(p.json(&["wait", "m1"])["reply"], answer["reply"]);
    failure(
        p.command(&["wait", "m3"]).output().unwrap(),
        "unknown_question",
    );
    assert_eq!(p.json(&["status"])["deliveries"]["done"], 2);
}

#[test]
fn first_conversation_chat_keeps_turns_and_exits_without_posting_commands() {
    use std::io::Write;
    let p = Project::new();
    p.json(&["thread", "Other"]);
    p.json(&["start"]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_noxlet"))
        .current_dir(p.0.path())
        .env_clear()
        .env("NOXLET_HOME", p.0.path().join("state"))
        .args(["chat", "@kim"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"one\n\ntwo\n/exit\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stdout)
            .unwrap()
            .matches("@kim: checked")
            .count(),
        2
    );
    let view = p.json(&["thread", "show", "th2"]);
    assert_eq!(view["messages"].as_array().unwrap().len(), 4);
    assert_eq!(view["messages"][3]["reply_to"], "m3");
    assert!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .last()
            .unwrap()
            .contains("one")
    );
}

#[test]
fn report_tracks_launch_bytes_without_repeating_the_current_body() {
    let p = Project::new();
    p.json(&["task", "--require-approval", "pending gate"]);
    p.json(&["ask", "--to", "kim", "Identical question"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 1);
    p.json(&["ask", "--to", "kim", "Identical question"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 2);
    p.json(&["stop"]);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    let lines = calls.lines().collect::<Vec<_>>();
    assert_eq!(lines[0].matches("Identical question").count(), 1);
    assert_eq!(lines[1].matches("Identical question").count(), 2);
    let report = p.json(&["report"]);
    let attempts = report["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    for (i, attempt) in attempts.iter().enumerate() {
        assert_eq!(attempt["job"], format!("x{}", i + 2));
        assert_eq!(attempt["root"], attempt["job"]);
        assert_eq!(attempt["prompt_bytes"], lines[i].len());
        assert_eq!(attempt["resumed"], i == 1);
    }
    assert!(!report.to_string().contains("Identical question"));
    p.db().execute_batch("UPDATE events SET data=json_remove(data,'$.prompt_bytes','$.resumed') WHERE type='worker.started'; UPDATE observations SET cost=0,output_tokens=NULL WHERE task=2;").unwrap();
    let old = p.json(&["report"]);
    assert!(old["attempts"][0]["prompt_bytes"].is_null());
    assert!(old["attempts"][0]["resumed"].is_null());
    assert_eq!(old["usage"][0]["measured_runs"]["cost"], 2);
    assert_eq!(old["usage"][0]["measured_runs"]["output_tokens"], 1);
    assert_eq!(old["usage"][0]["cost"], 0.01);
}

fn show_thread_text(p: &Project, flags: &[&str]) -> String {
    show_text(p, &[&["thread", "show", "th1"][..], flags].concat())
}

fn show_text(p: &Project, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
        .current_dir(p.0.path())
        .env_clear()
        .env("HOME", p.0.path().join("user"))
        .env("NOXLET_HOME", p.0.path().join("state"))
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn task_log_includes_notes_and_discussion_without_exposing_text() {
    let p = Project::new();
    p.json(&["task", "--require-approval", "Prepare"]);
    let args = ["send", "--task", "t1", "--key", "note1", "private note"];
    let receipt = p.json(&args);
    assert_eq!(receipt, p.json(&args));
    p.json(&["decision", "discuss", "d1", "private discussion"]);
    let log = p.json(&["log", "--task", "t1"]);
    for kind in ["message.sent", "decision.discussed"] {
        assert!(
            log["events"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["type"] == kind),
            "{log}"
        );
    }
    assert!(!log.to_string().contains("private"));
}

#[test]
fn repeated_decisions_are_deduplicated_within_one_delivery_only() {
    let p = Project::new();
    p.json(&["ask", "RECORD_CHOICE first"]);
    p.json(&["ask", "RECORD_CHOICE second"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 2);
    let rows = p.json(&["decision", "list"]);
    assert_eq!(rows["records"].as_array().unwrap().len(), 2, "{rows}");
    assert_eq!(rows["records"][0]["delivery"], "x1");
    assert_eq!(rows["records"][1]["delivery"], "x2");
    assert!(rows["records"][0]["task"].is_null());
    assert_eq!(
        p.json(&["decision", "list", "--task", "t1"])["records"],
        serde_json::json!([])
    );
    let revised = p.json(&[
        "decision",
        "add",
        "Use B",
        "--reason",
        "Faster",
        "--supersedes",
        "r1",
    ]);
    assert_eq!(revised["delivery"], "x1");
    p.json(&["stop"]);
    let verbose = show_text(&p, &["decision", "list", "--verbose"]);
    let tasks = verbose
        .lines()
        .filter_map(|line| {
            let mut cells = line.split_whitespace();
            matches!(cells.next(), Some("r1" | "r2" | "r3")).then(|| cells.nth(1).unwrap())
        })
        .collect::<Vec<_>>();
    assert_eq!(tasks, ["—", "—", "—"], "{verbose}");
}

#[test]
fn verbose_decision_inventory_shows_only_each_records_task() {
    let p = Project::new();
    p.json(&["task", "--require-approval", "same"]);
    p.json(&["task", "--thread", "th1", "--require-approval", "same"]);
    let choice = ["decision", "add", "Task t9", "--reason", "mentions t1"];
    for source in [
        &["--task", "t2"][..],
        &["--task", "t1"],
        &["--thread", "th1"],
        &[],
    ] {
        p.json(&[choice.as_slice(), source].concat());
    }
    p.json(&[
        "decision",
        "add",
        "Email",
        "--reason",
        "Full copy",
        "--supersedes",
        "r1",
    ]);

    let status = p.json(&["status"]);
    let log = p.json(&["log"]);
    assert_eq!(status["supervisor"], "stopped");
    let inventory = show_text(&p, &["decision", "list", "--verbose"]);
    let lines = |text: &str| {
        text.lines()
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        lines(&inventory),
        [
            "Decisions · 5",
            "ID Author Task Choice",
            "r1 You t2 Task t9 (superseded by r5) · mentions t1",
            "r2 You t1 Task t9 · mentions t1",
            "r3 You — Task t9 · mentions t1",
            "r4 You — Task t9 · mentions t1",
            "r5 You t2 Email · Full copy",
        ]
    );
    assert_eq!(
        lines(&show_text(&p, &["decision", "list"])),
        [
            "Decisions · 5",
            "ID Author Choice",
            "r1 You Task t9 (superseded by r5)",
            "r2 You Task t9",
            "r3 You Task t9",
            "r4 You Task t9",
            "r5 You Email"
        ]
    );
    let filtered = [
        "Decisions · 1",
        "ID Author Choice",
        "r2 You Task t9 · mentions t1",
    ];
    assert_eq!(
        lines(&show_text(
            &p,
            &["decision", "list", "--task", "t1", "--verbose"]
        )),
        filtered
    );
    let task = lines(&show_text(&p, &["task", "show", "t1", "--verbose"]));
    assert!(
        task.windows(filtered.len())
            .any(|section| section == filtered),
        "{task:?}"
    );
    let records = p.json(&["decision", "list"]);
    assert_eq!(p.json(&["decision", "list", "--verbose"]), records);
    for (record, source) in records["records"].as_array().unwrap().iter().zip([
        Some("t2"),
        Some("t1"),
        None,
        None,
        Some("t2"),
    ]) {
        assert_eq!(record["task"].as_str(), source);
        let id = record["id"].as_str().unwrap();
        assert_eq!(p.json(&["decision", "show", id]), *record);
        let detail = show_text(&p, &["decision", "show", id]);
        let task_field = detail.lines().find_map(|line| line.strip_prefix("Task: "));
        assert_eq!(task_field, source);
    }
    assert_eq!(p.json(&["status"]), status);
    assert_eq!(p.json(&["log"]), log);
    p.json(&["decision", "answer", "d1", "reject"]);
    assert_eq!(p.json(&["task", "show", "t1"])["state"], "rejected");
    assert_eq!(show_text(&p, &["decision", "list", "--verbose"]), inventory);
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn member_supersession_uses_each_assignments_own_task() {
    let p = Project::new();
    p.json(&["task", "RECORD_CHOICE"]);
    p.json(&["task", "--thread", "th1", "CAPTURE_HANG"]);
    p.json(&["start"]);
    let path = p.0.path().join("attempt-context");
    p.until(&["status"], |_| path.exists());
    let revised = p
        .command(&[
            "decision",
            "add",
            "Updated choice",
            "--supersedes",
            "r1",
            "--reason",
            "New evidence from t1",
        ])
        .env("NOXLET_CALLER", fs::read_to_string(path).unwrap())
        .output()
        .unwrap();
    assert!(revised.status.success(), "{revised:?}");
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    p.json(&["stop"]);
    let list = show_text(&p, &["decision", "list", "--verbose"]);
    for (record, task) in [("r1", "t1"), ("r2", "t2")] {
        let detail = p.json(&["decision", "show", record]);
        assert_eq!(detail["task"], task);
        let row = list.lines().find(|line| line.starts_with(record)).unwrap();
        assert_eq!(row.split_whitespace().nth(2), Some(task), "{list}");
    }
}

#[test]
fn group_send_rolls_back_when_event_insert_fails() {
    let p = Project::new();
    p.json(&["thread", "Planning"]);
    let db = p.db();
    // The CLI uses a separate connection, so a SQLite TEMP trigger would not fire.
    db.execute_batch(
        "CREATE TRIGGER reject_message_sent BEFORE INSERT ON events
         WHEN NEW.type = 'message.sent'
         BEGIN
             SELECT RAISE(ABORT, 'injected message.sent failure');
         END;",
    )
    .unwrap();

    let send = [
        "send",
        "--thread",
        "th1",
        "--to",
        "sam,kim",
        "--key",
        "group-retry",
        "hello",
    ];
    failure(p.command(&send).output().unwrap(), "database_error");
    let history = p.json(&["thread", "show", "th1"]);
    assert_eq!(history["messages"], serde_json::json!([]));
    assert_eq!(history["deliveries"], serde_json::json!([]));
    assert_eq!(history["participants"], serde_json::json!([]));

    db.execute_batch("DROP TRIGGER reject_message_sent;")
        .unwrap();
    p.json(&send);
    let history = p.json(&["thread", "show", "th1"]);
    assert_eq!(history["messages"].as_array().unwrap().len(), 1);
    assert_eq!(history["deliveries"].as_array().unwrap().len(), 2);
    let log = p.json(&["log", "--member", "kim"]);
    assert_eq!(log["events"][0]["type"], "message.sent");
}

#[test]
fn a_revoked_ancestor_cannot_leave_queued_consultations_authorized() {
    let p = Project::new();
    let file = p.0.path().join("noxlet.yaml");
    let yaml = "team:\n  lead: {instructions: Assign, tools: project, permissions: {delegate: [sam]}}\n  sam: {instructions: Ask, tools: project, permissions: {communicate: [kim]}}\n  kim: {instructions: Reply}";
    fs::write(&file, yaml).unwrap();
    p.json(&["task", "--to", "lead", "PASS_TO_SAM"]);
    p.db().execute_batch("CREATE TRIGGER pause_consult AFTER INSERT ON posts WHEN NEW.kind='question' BEGIN UPDATE supervisor SET state='paused'; END;").unwrap();
    p.json(&["start"]);
    p.until(&["status"], |s| s["supervisor"] == "paused");
    p.json(&["stop"]);
    fs::write(file, yaml.replace("delegate: [sam]", "delegate: []")).unwrap();
    p.json(&["start"]);
    let h = p.until(&["thread", "show", "th1"], |h| {
        h["deliveries"][0]["state"] != "queued" && h["deliveries"][0]["state"] != "running"
    });
    assert_eq!(h["deliveries"][0]["error"], "policy_denied", "{h}");
}

#[test]
fn lost_session_can_retry_from_history_without_replaying_completed_messages() {
    let p = Project::new();
    p.json(&["ask", "--to", "kim", "original content"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 1);
    failure(
        p.command(&["ask", "--to", "kim", "FAIL_RESUME"])
            .output()
            .unwrap(),
        "delivery_failed",
    );
    p.until(&["status"], |s| s["deliveries"]["failed"] == 1);
    p.json(&["stop"]);
    p.inspect("x2");
    p.json(&["task", "retry", "x2"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 2);
    let h = p.json(&["thread", "show", "th1"]);
    assert_eq!(h["messages"].as_array().unwrap().len(), 4);
    assert_eq!(h["messages"][3]["reply_to"], "m3");
}

#[test]
fn followup_receives_only_current_decisions_in_its_thread() {
    let p = Project::new();
    p.json(&["thread", "Plan"]);
    p.json(&[
        "decision",
        "add",
        "PreviousChoice",
        "--thread",
        "th1",
        "--reason",
        "Old",
    ]);
    p.json(&[
        "decision",
        "add",
        "ActiveChoice",
        "--supersedes",
        "r1",
        "--reason",
        "Better",
    ]);
    p.json(&["thread", "Elsewhere"]);
    p.json(&[
        "decision",
        "add",
        "OtherChoice",
        "--thread",
        "th2",
        "--reason",
        "Separate",
    ]);
    p.json(&["task", "--thread", "th1", "Review choices"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert!(
        calls.contains("ActiveChoice")
            && !calls.contains("PreviousChoice")
            && !calls.contains("OtherChoice")
    );
}

#[test]
fn full_message_history_cannot_be_submitted_from_an_unauthorized_context() {
    let p = Project::new();
    p.json(&["task", "MEMBER_POST"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["failed"] == 1);
    assert_eq!(
        p.json(&["thread", "show", "th1"])["messages"],
        serde_json::json!([])
    );
}

#[test]
fn edited_approved_task_requires_fresh_approval_even_after_a_worker_question() {
    let p = Project::new();
    p.json(&["task", "--require-approval", "ASK"]);
    p.json(&["decision", "answer", "d1", "approve"]);
    p.json(&["start"]);
    p.until(&["decision"], |s| s["decisions"][0]["id"] == "d2");
    p.db()
        .execute("UPDATE jobs SET title='new work'", [])
        .unwrap();
    p.until(&["decision"], |s| s["decisions"][0]["id"] == "d3");
    failure(
        p.command(&["decision", "answer", "d3", "alpha"])
            .output()
            .unwrap(),
        "invalid_answer",
    );
    p.json(&["decision", "answer", "d3", "reject"]);
    assert_eq!(p.json(&["task", "show", "t1"])["state"], "rejected");
}

#[test]
fn task_notes_do_not_cross_into_a_sibling_with_the_same_title() {
    let p = Project::new();
    p.json(&["task", "same"]);
    p.json(&["task", "--thread", "th1", "same"]);
    p.json(&["send", "--task", "t1", "only for the first task"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert_eq!(calls.matches("only for the first task").count(), 1);
}

#[test]
fn verbose_thread_shows_only_recorded_task_targets() {
    for (first, second) in [("t1", "t2"), ("t2", "t1")] {
        let p = Project::new();
        p.json(&["task", "same"]);
        p.json(&["task", "--thread", "th1", "same"]);
        p.json(&["send", "--task", first, "Correction"]);
        p.json(&["send", "--thread", "th1", "Ordinary context mentions t1"]);
        p.json(&["send", "--task", second, "Correction"]);
        p.json(&["ask", "--task", first, "--to", "kim", "Confirm?"]);
        // Model a historical reply without running any jobs in this inspection test.
        p.db()
            .execute(
                "INSERT INTO posts(thread,sender,kind,body,reply_to,origin,generation)
                 VALUES(1,'kim','reply','Confirmed',4,3,1)",
                [],
            )
            .unwrap();

        let status = p.json(&["status"]);
        let log = p.json(&["log"]);
        let history = p.json(&["thread", "show", "th1"]);
        assert_eq!(status["supervisor"], "stopped");
        assert_eq!(history["deliveries"].as_array().unwrap().len(), 1);
        assert_eq!(p.json(&["thread", "show", "th1", "--verbose"]), history);
        for message in history["messages"].as_array().unwrap() {
            assert_eq!(message.as_object().unwrap().len(), 5);
        }
        let plain = show_thread_text(&p, &[]);
        assert_eq!(
            plain.lines().skip(1).take(5).collect::<Vec<_>>(),
            [
                "m1 operator: Correction",
                "m2 operator: Ordinary context mentions t1",
                "m3 operator: Correction",
                "m4 operator -> kim: Confirm?",
                "m5 kim [reply to m4]: Confirmed",
            ]
        );
        let verbose = show_thread_text(&p, &["--verbose"]);
        assert_eq!(
            verbose
                .lines()
                .filter(|line| line.starts_with('m'))
                .collect::<Vec<_>>(),
            [
                format!("m1 operator [task {first}]: Correction"),
                "m2 operator: Ordinary context mentions t1".into(),
                format!("m3 operator [task {second}]: Correction"),
                format!("m4 operator [task {first}] -> kim: Confirm?"),
                "m5 kim [reply to m4]: Confirmed".into(),
            ]
        );
        assert_eq!(show_thread_text(&p, &["--verbose"]), verbose);
        assert_eq!(p.json(&["thread", "show", "th1"]), history);
        assert_eq!(p.json(&["status"]), status);
        assert_eq!(p.json(&["log"]), log);
        assert!(!p.0.path().join("calls").exists());
    }
}

#[test]
fn a_member_named_lead_is_ordinary_and_short_messages_work() {
    let p = Project::new();
    fs::write(
        p.0.path().join("noxlet.yaml"),
        "team: {lead: {instructions: Discuss}}",
    )
    .unwrap();
    assert_eq!(
        p.json(&["Привет"])["recipients"],
        serde_json::json!(["lead"])
    );
    assert_eq!(
        p.json(&["Hello"])["recipients"],
        serde_json::json!(["lead"])
    );
    p.json(&["task", "--to", "lead", "draft"]);
    assert_eq!(p.json(&["task", "show", "t3"])["member"], "lead");
}

#[test]
fn delivery_without_a_saved_session_rebuilds_context_and_never_uses_another_thread() {
    let p = Project::new();
    p.json(&["thread", "first"]);
    p.json(&["thread", "second"]);
    p.json(&["ask", "--thread", "th1", "--to", "kim", "ContextA"]);
    p.json(&["ask", "--thread", "th2", "--to", "kim", "ContextB"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 2);
    p.json(&["stop"]);
    p.db().execute("DELETE FROM agent_sessions", []).unwrap();
    p.json(&["ask", "--thread", "th1", "--to", "kim", "CheckHistory"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 3);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    let last = calls.lines().last().unwrap();
    assert!(last.contains("ContextA") && last.contains("checked") && !last.contains("ContextB"));
}

#[test]
fn child_and_consultation_share_a_single_request_limit() {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.yaml"),"default_member: sam\nlimits: {max_runs_per_task: 2}\nteam:\n  sam: {instructions: Consult, tools: project, permissions: {communicate: [kim]}}\n  kim: {instructions: Answer}").unwrap();
    p.json(&["task", "CONSULT_KIM"]);
    p.json(&["start"]);
    let b = p.until(&["task", "show", "t1"], |b| b["state"] == "failed");
    assert_eq!(b["evidence"], "run_limit");
    assert_eq!(
        p.json(&["thread", "show", "th1"])["messages"],
        serde_json::json!([])
    );
}

#[test]
fn thread_wait_reports_an_interrupted_delivery_and_survives_lost_owner() {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.yaml"),"default_member: sam\nteam:\n  sam: {instructions: Consult, tools: project, permissions: {communicate: [kim]}}\n  kim: {instructions: Answer, tools: project}").unwrap();
    p.json(&["task", "WAIT_FOR_MEMBER"]);
    let mut owner = p.stream(&["start", "--foreground"]);
    p.until(&["status"], |s| {
        s["workers"][0]["task_id"] == "x2" && p.0.path().join("calls").exists()
    });
    p.json(&["send", "--thread", "th1", "unrelated"]);
    assert_eq!(p.json(&["task", "show", "t1"])["state"], "blocked");
    owner.child.kill().unwrap();
    owner.child.wait().unwrap();
    let history = p.json(&["thread", "show", "th1"]);
    fs::write(p.0.path().join("release"), "").unwrap();
    assert_eq!(history["deliveries"][0]["state"], "needs_reconciliation");
    p.json(&["start"]);
    p.json(&["stop"]);
    p.json(&[
        "task",
        "reconcile",
        "x2",
        "--generation",
        "1",
        "--confirm-stopped",
    ]);
    p.json(&["start"]);
    let task = p.until(&["task", "show", "t1"], |t| {
        matches!(t["state"].as_str(), Some("done" | "failed"))
    });
    assert_eq!(task["evidence"], "Interruption observed");
}

#[test]
fn adapter_switch_in_one_thread_does_not_resume_a_foreign_session() {
    let p = Project::new();
    let root = p.0.path();
    fs::write(
        root.join("noxlet.yaml"),
        "team: {writer: {instructions: Write, model: test/fixture}}",
    )
    .unwrap();
    p.json(&["ask", "original note"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 1);
    p.json(&["stop"]);
    fs::write(
        root.join("noxlet.local.yaml"),
        "team: {writer: {adapter: claude-code, model: opus}}",
    )
    .unwrap();
    let exe = root.join("claude");
    fs::write(&exe,r#"#!/bin/sh
case "$1" in
--version) echo '2.1.345 (Claude Code)'; exit ;;
--help) echo '--bare --print --output-format --tools --strict-mcp-config --model --effort --resume'; exit ;;
esac
case "$*" in *--resume*) exit 1 ;; *'original note'*) ;; *) exit 1 ;; esac
echo '{"type":"result","subtype":"success","is_error":false,"session_id":"abcd1234-1234-1234-1234-123456789abc","result":"context retained"}'
"#).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    p.json(&["ask", "follow up"]);
    let out = p
        .command(&["start"])
        .env("NOXLET_CLAUDE_CODE", exe)
        .env_remove("NOXLET_OPENCODE")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    p.until(&["status"], |s| {
        s["deliveries"]["done"] == 2 || s["deliveries"]["failed"] != 0
    });
    assert_eq!(
        p.json(&["thread", "show", "th1"])["messages"][3]["text"],
        "context retained"
    );
}

#[test]
fn failed_group_intake_rolls_back_and_unsubscribe_cancels_pending_wakeup() {
    let p = Project::new();
    p.json(&["thread", "Planning"]);
    p.json(&["thread", "unsubscribe", "th1", "kim"]);
    assert_eq!(
        p.json(&["thread", "show", "th1"])["participants"],
        serde_json::json!([])
    );
    failure(
        p.command(&["send", "--thread", "th1", "--to", "sam,unknown", "test"])
            .output()
            .unwrap(),
        "unknown_member",
    );
    assert_eq!(
        p.json(&["thread", "show", "th1"])["messages"],
        serde_json::json!([])
    );
    p.json(&["thread", "subscribe", "th1", "kim"]);
    p.json(&["send", "--thread", "th1", "test"]);
    p.json(&["thread", "unsubscribe", "th1", "kim"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["failed"] == 1);
    assert_eq!(p.json(&["report"])["usage"], serde_json::json!([]));
    assert_eq!(p.json(&["report"])["attention"][0]["job"], "x1");
}

#[test]
fn member_cli_cannot_redirect_a_message_or_forge_the_author() {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.yaml"),"default_member: sam\nteam:\n  sam: {instructions: Send, tools: project, permissions: {communicate: [kim]}}\n  kim: {instructions: Answer}").unwrap();
    p.json(&["task", "MEMBER_POST"]);
    p.json(&["start"]);
    let s = p.until(&["status"], |s| {
        s["tasks"]["failed"] == 1 || s["deliveries"]["done"] == 1
    });
    assert_eq!(s["tasks"]["done"], 1, "{s}");
    assert_eq!(
        p.json(&["thread", "show", "th1"])["messages"][0]["sender"],
        "sam"
    );
    assert_eq!(p.json(&["decision", "list"])["records"][0]["author"], "sam");
}

#[test]
fn replayed_send_and_duplicate_subscriptions_have_one_effect_after_restart() {
    let p = Project::new();
    p.json(&["thread", "Updates"]);
    for _ in 0..2 {
        p.json(&["thread", "subscribe", "th1", "kim"]);
    }
    let send = [
        "send", "--thread", "th1", "--to", "kim", "--key", "client-7", "hello",
    ];
    let receipt = p.json(&send);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 1);
    p.json(&["stop"]);
    assert_eq!(p.json(&send), receipt);
    let mut changed = send;
    changed[7] = "different";
    failure(p.command(&changed).output().unwrap(), "message_conflict");
    p.json(&["start"]);
    p.json(&["stop"]);
    let h = p.json(&["thread", "show", "th1"]);
    assert_eq!(h["messages"].as_array().unwrap().len(), 2);
    assert_eq!(h["deliveries"][0]["generation"], 1);
    let log = p.json(&["log", "--thread", "th1"]);
    assert_eq!(
        log["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["type"] == "message.reply" && e["data"]["reply_to"] == receipt["id"])
            .count(),
        1
    );
}

#[test]
fn operator_gate_and_prerequisite_hold_until_both_resolve() {
    let p = Project::new();
    p.json(&["task", "--require-approval", "initial"]);
    p.json(&["task", "--after", "t1", "--to", "kim", "REQUIRE_INPUT"]);
    p.json(&["send", "--task", "t1", "approved"]);
    p.json(&[
        "decision",
        "add",
        "approved",
        "--reason",
        "suggestion",
        "--task",
        "t1",
    ]);
    p.json(&["start"]);
    assert_eq!(
        p.json(&["task", "show", "t2"])["blocked_by"],
        serde_json::json!(["t1"])
    );
    failure(
        p.command(&["decision", "answer", "d1", "maybe"])
            .output()
            .unwrap(),
        "invalid_answer",
    );
    assert_eq!(p.json(&["status"])["tasks"]["running"], 0);
    assert!(!p.0.path().join("calls").exists());
    p.json(&["decision", "answer", "d1", "approve"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    let log = p.json(&["log", "--task", "t2"]);
    assert!(
        log["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["type"] == "task.done")
    );
}

#[test]
fn rejected_approval_cannot_be_retried_or_reused_for_an_edit() {
    let p = Project::new();
    p.json(&["task", "--require-approval", "first"]);
    p.db()
        .execute("UPDATE jobs SET title='changed'", [])
        .unwrap();
    failure(
        p.command(&["decision", "answer", "d1", "approve"])
            .output()
            .unwrap(),
        "decision_conflict",
    );
    p.json(&["start"]);
    p.until(&["decision"], |s| s["decisions"][0]["id"] == "d2");
    p.json(&["decision", "answer", "d2", "reject"]);
    p.json(&["stop"]);
    failure(
        p.command(&["task", "retry", "t1"]).output().unwrap(),
        "retry_conflict",
    );
    assert_eq!(p.json(&["task", "show", "t1"])["state"], "rejected");
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn thread_delivery_failures_do_not_look_like_task_success() {
    let p = Project::new();
    p.json(&["ask", "BAD_EXIT"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["failed"] == 1);
    let h = p.json(&["thread", "show", "th1"]);
    assert_eq!(h["messages"].as_array().unwrap().len(), 1);
    let report = p.json(&["report"]);
    assert_eq!(report["attention"][0]["job"], "x1");
    assert_eq!(report["attention"][0]["error"], "worker_exit");
    assert_eq!(report["attempts"][0]["job"], "x1");
    assert_eq!(
        h["deliveries"],
        serde_json::json!([{
            "id": "x1", "message": "m1", "member": "sam", "state": "failed",
            "error": "worker_exit", "generation": 1
        }])
    );
    assert_eq!(
        show_thread_text(&p, &[]),
        "th1 · General\nm1 operator -> sam: BAD_EXIT\nx1 sam: failed worker_exit\n"
    );
    let log = p.json(&["log", "--task", "t1"]);
    assert_eq!(log["events"], serde_json::json!([]));
    let log = p.json(&["log", "--thread", "th1"]);
    assert!(
        log["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["type"] == "delivery.failed" && e["data"]["delivery_id"] == "x1")
    );
}

#[test]
fn mixed_team_uses_distinct_protocols_and_rejects_adapter_errors() {
    let p = Project::new();
    let yaml = "team:\n  writer: {instructions: Write, model: test/fixture}\n  designer: {instructions: Design, adapter: claude-code, model: opus, effort: high}";
    let root = p.0.path();
    fs::write(root.join("noxlet.yaml"), yaml).unwrap();
    let exe = root.join("claude");
    fs::write(&exe,r#"#!/bin/sh
set -eu
case "$1" in
  --version) echo '2.1.345 (Claude Code)'; exit ;;
  --help) echo '--bare --print --output-format --tools --strict-mcp-config --model --effort --resume'; exit ;;
esac
test "$1 $2 $3 $4 $5 $6 $7" = '--bare --print --output-format json --strict-mcp-config --tools '
test "$8 $9 ${10} ${11}" = '--model opus --effort high'
test -z "${NOXLET_CALLER:-}${SECRET_TOKEN:-}"
test "${ANTHROPIC_API_KEY:-}" = fixture-only
# The worker must lead its own group. No process inventory is needed.
kill -0 "-$$"
case "$*" in *FAIL_CLAUDE*) echo '{"type":"result","subtype":"success","is_error":true,"result":"ignore"}'; exit ;; esac
echo '{"type":"result","subtype":"success","is_error":false,"session_id":"12345678-1234-1234-1234-123456789abc","result":"design ready","usage":{"input_tokens":42,"output_tokens":6,"cache_read_input_tokens":8,"cache_creation_input_tokens":3}}'
"#).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    p.json(&["task", "--to", "writer", "copy"]);
    p.json(&["task", "--to", "designer", "layout"]);
    p.json(&["task", "--to", "designer", "FAIL_CLAUDE"]);
    let out = p
        .command(&["start"])
        .env("NOXLET_CLAUDE_CODE", exe)
        .env("NOXLET_CLAUDE_API_KEY", "fixture-only")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let report = p.until(&["report"], |r| r["tasks"][2]["state"] == "failed");
    let status = p.json(&["status"]);
    assert_eq!(status["adapters"]["opencode"]["version"], "2.5.1");
    assert_eq!(
        status["adapters"]["claude-code"]["version"],
        "2.1.345 (Claude Code)"
    );
    assert_eq!(report["tasks"][0]["result"], "checked");
    assert_eq!(report["tasks"][1]["result"], "design ready", "{report}");
    assert_eq!(report["tasks"][2]["error"], "provider_error");
    assert_eq!(report["usage"][0]["adapter"], "claude-code");
    assert_eq!(report["attempts"][1]["cache_read_tokens"], 8);
    assert_eq!(report["attempts"][1]["cache_write_tokens"], 3);
    assert!(report["attempts"][1]["tool_calls"].is_null());
    assert!(report["attempts"][1]["steps"].is_null());
    p.json(&["stop"]);
    fs::write(
        root.join("noxlet.yaml"),
        yaml.replace("high", "unsupported"),
    )
    .unwrap();
    failure(
        p.command(&["config", "validate"]).output().unwrap(),
        "invalid_config",
    );
}

#[test]
fn addressed_posts_are_durable_correlated_and_not_tasks() {
    let p = Project::new();
    let th = p.json(&["thread", "Planning", "--with", "sam,kim"]);
    assert_eq!(th["id"], "th1");
    let post = p.json(&["send", "--thread", "th1", "shared context"]);
    assert_eq!(post["recipients"], serde_json::json!([]));
    p.json(&["thread", "subscribe", "th1", "kim"]);
    let msg = p.json(&[
        "send",
        "--thread",
        "th1",
        "--to",
        "sam,kim,sam",
        "check context",
    ]);
    assert_eq!(msg["recipients"].as_array().unwrap().len(), 2);
    let event = p.json(&["send", "--thread", "th1", "update"]);
    assert_eq!(event["recipients"], serde_json::json!(["kim"]));
    let q = p.json(&["ask", "--thread", "th1", "--to", "sam", "What is ready?"]);
    assert_eq!(p.json(&["task", "list"])["tasks"], serde_json::json!([]));
    let queued = show_thread_text(&p, &[]);
    p.json(&["start"]);
    let h = p.until(&["thread", "show", "th1"], |h| {
        h["messages"].as_array().unwrap().len() == 8
    });
    let replies = h["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["reply_to"] == q["id"])
        .collect::<Vec<_>>();
    assert_eq!(replies.len(), 1);
    assert_eq!(
        *replies[0],
        serde_json::json!({
            "id": "m8", "sender": "sam", "kind": "reply", "text": "checked", "reply_to": "m4"
        })
    );
    assert_eq!(
        h["messages"][1],
        serde_json::json!({
            "id": "m2", "sender": "operator", "kind": "message", "text": "check context",
            "reply_to": null
        })
    );
    assert_eq!(
        h["deliveries"][0],
        serde_json::json!({
            "id": "x1", "message": "m2", "member": "kim", "state": "done",
            "error": null, "generation": 1
        })
    );
    p.json(&["stop"]);
    p.json(&["start"]);
    p.json(&["stop"]);
    assert_eq!(p.json(&["thread", "show", "th1"]), h);
    assert_eq!(p.json(&["status"])["tasks"]["done"], 0);
    assert_eq!(p.json(&["status"])["deliveries"]["done"], 4);
    p.json(&["thread", "unsubscribe", "th1", "kim"]);
    assert_eq!(
        p.json(&["send", "--thread", "th1", "quiet"])["recipients"],
        serde_json::json!([])
    );
    assert_eq!(
        show_thread_text(&p, &[]),
        concat!(
            "th1 · Planning\n",
            "m1 operator: shared context\n",
            "m2 operator -> kim, sam: check context\n",
            "m3 operator -> kim: update\n",
            "m4 operator -> sam: What is ready?\n",
            "m5 kim [reply to m2]: checked\n",
            "m6 sam [reply to m2]: checked\n",
            "m7 kim [reply to m3]: checked\n",
            "m8 sam [reply to m4]: checked\n",
            "m9 operator: quiet\n",
        )
    );
    assert_eq!(
        queued,
        concat!(
            "th1 · Planning\n",
            "m1 operator: shared context\n",
            "m2 operator -> kim, sam: check context\n",
            "m3 operator -> kim: update\n",
            "m4 operator -> sam: What is ready?\n",
            "x1 kim: queued \n",
            "x2 sam: queued \n",
            "x3 kim: queued \n",
            "x4 sam: queued \n",
        )
    );
    let log = p.json(&["log", "--thread", "th1"]);
    assert!(!log["events"].as_array().unwrap().is_empty());
    assert!(!log.to_string().contains("shared context"));
}

#[test]
fn shorthand_thread_context_and_task_are_isolated() {
    let p = Project::new();
    let path = p.0.path().join("noxlet.yaml");
    fs::write(
        &path,
        fs::read_to_string(&path)
            .unwrap()
            .replace("session: fresh", "session: per-task"),
    )
    .unwrap();
    assert_eq!(
        p.json(&["Hello there"])["recipients"],
        serde_json::json!(["sam"])
    );
    assert_eq!(
        p.json(&["@kim", "Hello"])["recipients"],
        serde_json::json!(["kim"])
    );
    let t = p.json(&["thread", "Separate"]);
    let id = t["id"].as_str().unwrap();
    p.json(&["send", "--thread", id, "private fact"]);
    p.json(&["ask", "--thread", id, "--to", "sam", "FIRST_THREAD"]);
    p.json(&["ask", "--thread", id, "--to", "sam", "NEXT_THREAD"]);
    let task = p.json(&["task", "--thread", id, "FROM_DISCUSSION"]);
    assert_eq!(task["thread"], id);
    p.json(&["start"]);
    let s = p.until(&["status"], |s| {
        s["deliveries"]["done"] == 4 && s["tasks"]["done"] == 1
            || s["deliveries"]["failed"] != 0
            || s["tasks"]["failed"] != 0
    });
    assert_eq!(s["deliveries"]["done"], 4, "{s}");
    assert_eq!(
        p.json(&["task", "show", task["id"].as_str().unwrap()])["evidence"],
        "checked"
    );
    let general = p.json(&["thread", "show", "th1"]);
    assert!(!general.to_string().contains("private fact"));
}

#[test]
fn record_cannot_approve_and_revisions_preserve_history() {
    let p = Project::new();
    p.json(&["task", "ASK"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    let record = p.json(&[
        "decision",
        "add",
        "Use A",
        "--task",
        "t1",
        "--reason",
        "Simple",
        "--alternative",
        "B",
    ]);
    assert_eq!(record["id"], "r1");
    p.json(&[
        "decision",
        "add",
        "Use B",
        "--supersedes",
        "r1",
        "--reason",
        "Fewer retries",
    ]);
    assert!(
        !p.command(&[
            "decision",
            "add",
            "Use C",
            "--supersedes",
            "r1",
            "--reason",
            "Stale"
        ])
        .output()
        .unwrap()
        .status
        .success()
    );
    let records = p.json(&["decision", "list", "--task", "t1"]);
    assert_eq!(records["records"][0]["superseded_by"], "r2");
    assert_eq!(records["records"][1]["author"], "operator");
    assert_eq!(records["records"][1]["thread"], record["thread"]);
    assert_eq!(p.json(&["status"])["pending_decisions"], 1);
    p.json(&["decision", "answer", "d1", "alpha"]);
    assert_eq!(p.json(&["status"])["tasks"]["queued"], 1);
}

#[test]
fn scheduled_assignment_fires_once_and_can_be_cancelled() {
    let p = Project::new();
    p.json(&["task", "--every-minutes", "30", "check"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    p.db()
        .execute("UPDATE schedules SET due=unixepoch()-1", [])
        .unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    p.json(&["task", "unschedule", "t1"]);
    assert_eq!(
        p.db()
            .query_row("SELECT count(*) FROM schedules", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn member_question_yields_and_resumes_with_a_record() {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.yaml"),"default_member: sam\nlimits: {concurrency: 1, max_runs_per_task: 3}\nteam:\n  sam: {instructions: Consult Kim, tools: project, permissions: {communicate: [kim]}}\n  kim: {instructions: Answer}").unwrap();
    p.json(&["task", "CONSULT_KIM"]);
    p.json(&["start"]);
    let b = p.until(&["task", "show", "t1"], |b| {
        matches!(b["state"].as_str(), Some("done" | "failed"))
    });
    assert_eq!(b["generation"], 2, "{b}");
    assert_eq!(b["evidence"], "Consulted");
    assert_eq!(
        p.json(&["task", "list"])["tasks"].as_array().unwrap().len(),
        1
    );
    let records = p.json(&["decision", "list", "--task", "t1"]);
    assert_eq!(records["records"][0]["author"], "sam");
    let history = p.json(&["thread", "show", b["thread"].as_str().unwrap()]);
    assert_eq!(history["messages"][1]["sender"], "kim");
}
