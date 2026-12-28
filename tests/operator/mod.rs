use super::*;

#[test]
fn pending_guidance_is_bounded_and_does_not_follow_a_changed_instruction() {
    let p = Project::new();
    p.json(&["task", "original"]);
    for n in 0..8 {
        p.json(&["message", "t1", &format!("Old note {n}")]);
    }
    failure(
        p.command(&["message", "t1", "one too many"])
            .output()
            .unwrap(),
        "message_limit",
    );
    p.db()
        .execute("UPDATE tasks SET title='revised'", [])
        .unwrap();
    p.json(&["message", "t1", "New note"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert!(calls.contains("New note") && !calls.contains("Old note"));
    assert_eq!(p.json(&["messages", "t1"])["messages"][0]["current"], false);
}

#[test]
fn discover_and_assign_without_a_workflow_file() {
    let p = Project::new();
    p.json(&["task", "GUIDED", "--role", "guide"]);
    let path = p.0.path().join("noxlet.yaml");
    fs::write(
        &path,
        fs::read_to_string(&path)
            .unwrap()
            .replace("First instructions", "New instructions"),
    )
    .unwrap();
    assert_eq!(
        p.json(&["roles", "show", "guide"])["instructions"],
        "New instructions"
    );
    assert_eq!(
        p.json(&["workflows", "show", "pair"])["steps"],
        serde_json::json!(["sam", "kim"])
    );
    p.json(&["task", "ordinary", "--agent", "sam"]);
    p.json(&["task", "second", "--role", "guide"]);
    let b = p.json(&["backlog"]);
    assert_eq!(
        b["tasks"][2]["workflow"]["steps"][0]["instructions"],
        "New instructions"
    );
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 3);
    assert_eq!(
        p.json(&["backlog"])["tasks"][0]["evidence"],
        "Original guidance used"
    );
}

#[test]
fn reject_ambiguous_assignments() {
    let p = Project::new();
    assert!(
        !p.command(&["task", "test", "--role", "author", "--workflow", "test"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(p.json(&["backlog"])["tasks"], serde_json::json!([]));
}

#[test]
fn saved_preferences_and_live_worker_route() {
    let p = Project::new();
    p.json(&["config", "set", "--model", "test/fixture", "--workers", "3"]);
    p.json(&[
        "config",
        "set",
        "--role",
        "guide",
        "--model",
        "test/special",
        "--workers",
        "2",
    ]);
    for value in ["0", "9"] {
        assert!(
            !p.command(&["config", "set", "--workers", value])
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    failure(
        p.command(&["config", "set", "--model", "invalid"])
            .output()
            .unwrap(),
        "invalid_route",
    );
    p.json(&["task", "HANG", "--role", "guide"]);
    let out = p
        .command(&["start"])
        .env_remove("NOXLET_MODEL")
        .env("NOXLET_GUIDE_MODEL", "test/fixture")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let w = p.until(&["worker", "list"], |s| s["workers"][0]["role"] == "guide");
    assert_eq!(w["workers"][0]["model"], "test/fixture");
    assert_eq!(w["workers"][0]["title"], "HANG");
    assert_eq!(
        p.db()
            .query_row(
                "SELECT slots FROM role_limits WHERE role='guide'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        2
    );
    let c = p.json(&["config"]);
    assert_eq!(c["roles"]["guide"]["model"], "test/special");
    assert_eq!(c["workers"], 3);
    p.json(&["config", "reset", "--role", "guide"]);
    assert!(p.json(&["config"])["roles"]["guide"].is_null());
}

#[test]
fn task_and_lead_messages_have_distinct_scopes() {
    let p = Project::new();
    p.json(&["task", "ASK", "--agent", "sam"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    p.json(&["stop"]);
    p.json(&["message", "t1", "Use concise language"]);
    p.json(&["message", "lead", "Prioritize the example"]);
    assert_eq!(p.json(&["status"])["pending_decisions"], 1);
    p.json(&["decisions", "answer", "d1", "alpha"]);
    p.json(&["task", "independent work"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    let calls = fs::read_to_string(p.0.path().join("calls")).unwrap();
    assert_eq!(calls.matches("Use concise language").count(), 1);
    assert!(!calls.contains("Prioritize the example"));
    assert_eq!(p.json(&["messages", "lead"])["messages"][0]["round"], 1);
    assert_eq!(p.json(&["messages", "t1"])["messages"][0]["generation"], 2);
    failure(
        p.command(&["message", "t1", "Too late"]).output().unwrap(),
        "message_conflict",
    );
    assert_eq!(
        p.db()
            .query_row(
                "SELECT count(*) FROM events WHERE data LIKE '%concise language%'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}
