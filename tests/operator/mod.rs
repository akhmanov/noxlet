use super::*;

#[test]
fn discover_and_assign_without_a_workflow_file() {
    let p = Project::new();
    p.json(&["task", "GUIDED", "--to", "sam"]);
    let path = p.0.path().join("noxlet.yaml");
    fs::write(
        &path,
        fs::read_to_string(&path)
            .unwrap()
            .replace("First instructions", "New instructions"),
    )
    .unwrap();
    assert_eq!(
        p.json(&["team", "show", "sam"])["instructions"],
        "New instructions"
    );
    p.json(&["task", "ordinary", "--to", "sam"]);
    p.json(&["task", "second", "--to", "sam"]);
    let b = p.json(&["task", "list"]);
    assert_eq!(
        b["tasks"][2]["assignment"]["instructions"],
        "New instructions"
    );
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 3);
    assert_eq!(
        p.json(&["task", "list"])["tasks"][0]["evidence"],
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
    assert_eq!(p.json(&["task", "list"])["tasks"], serde_json::json!([]));
}

#[test]
fn saved_preferences_and_live_worker_route() {
    let p = Project::new();
    p.json(&["config", "set", "--model", "test/fixture", "--workers", "3"]);
    p.json(&[
        "config",
        "set",
        "--member",
        "sam",
        "--model",
        "test/special",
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
    p.json(&["task", "HANG", "--to", "sam"]);
    let out = p
        .command(&["start"])
        .env_remove("NOXLET_MODEL")
        .env("NOXLET_SAM_MODEL", "test/fixture")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let w = p.until(&["worker", "list"], |s| s["workers"][0]["member"] == "sam");
    assert_eq!(w["workers"][0]["model"], "test/fixture");
    assert_eq!(w["workers"][0]["title"], "HANG");
    let c = p.json(&["config"]);
    assert_eq!(c["members"]["sam"]["model"], "test/special");
    assert_eq!(c["workers"], 3);
    p.json(&["config", "reset", "--member", "sam"]);
    assert!(p.json(&["config"])["members"]["sam"].is_null());
}
