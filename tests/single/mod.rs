use super::*;

#[test]
fn shared_role_limit_applies_across_independent_goals() {
    let p = Project::new();
    p.json(&["config", "set", "--workers", "3"]);
    p.json(&["config", "set", "--role", "guide", "--workers", "1"]);
    for who in ["sam", "kim"] {
        p.json(&[
            "goals",
            "add",
            &format!("PARALLEL_{who}"),
            "--criteria",
            "Wait for release",
            "--autonomy",
            "autonomous",
        ]);
    }
    p.json(&["start"]);
    p.until(&["goals"], |g| g["goals"][1]["state"] == "active");
    let (n,running):(i64,i64)=p.db().query_row("SELECT (SELECT count(*) FROM eligible_tasks WHERE state='queued'),(SELECT count(*) FROM tasks WHERE state='running')",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!((n, running), (0, 1));
    fs::write(p.0.path().join("release"), "").unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
}

#[test]
fn stale_goal_round_cannot_enqueue_work_after_reopening() {
    let p = setup(YAML);
    p.json(&[
        "goals",
        "add",
        "SLOW_PLAN",
        "--criteria",
        "One brief",
        "--workflow",
        "brief",
    ]);
    p.json(&["start"]);
    p.until(&["worker", "list"], |s| s["workers"][0]["role"] == "lead");
    p.json(&["pause"]);
    p.json(&["goals", "stop", "g1"]);
    p.json(&["goals", "reopen", "g1"]);
    p.until(&["status"], |s| s["lead"]["reason"] == "stale_snapshot");
    assert_eq!(p.json(&["backlog"])["tasks"], serde_json::json!([]));
    assert_eq!(p.json(&["goals"])["goals"][0]["state"], "planning");
}

#[test]
fn revoked_member_cannot_borrow_the_same_named_role_grant() {
    let p = setup(
        "roles: {helper: {instructions: Work locally, tools: project}}\nagents: {helper: {role: helper}}\n",
    );
    p.json(&["task", "LOCAL_TOOLS", "--agent", "helper"]);
    fs::write(
        p.0.path().join("noxlet.yaml"),
        "roles: {helper: {instructions: Work locally, tools: project}}\n",
    )
    .unwrap();
    p.json(&["start"]);
    let b = p.until(&["backlog"], |b| {
        matches!(b["tasks"][0]["state"].as_str(), Some("done" | "failed"))
    });
    assert_eq!(b["tasks"][0]["error"], "policy_denied");
}

#[test]
fn current_goal_cannot_abandon_an_unconfirmed_generation() {
    let p = setup(YAML);
    p.json(&[
        "goals",
        "add",
        "BRIEF_GOAL",
        "--criteria",
        "Write one brief",
    ]);
    p.json(&["start"]);
    p.until(&["goals"], |g| g["goals"][0]["state"] == "plan_pending");
    p.json(&["stop"]);
    p.db().execute_batch("UPDATE goals SET state='blocked'; UPDATE tasks SET state='needs_reconciliation',generation=1;
        INSERT INTO runs(task,generation,revision,route,state,role) VALUES(1,1,'r','test/special','needs_reconciliation','bob');").unwrap();
    failure(
        p.command(&["goals", "reopen", "g1"]).output().unwrap(),
        "goal_conflict",
    );
    p.json(&[
        "backlog",
        "reconcile",
        "t1",
        "--generation",
        "1",
        "--confirm-stopped",
    ]);
    assert_eq!(p.json(&["goals", "reopen", "g1"])["cycle"], 2);
}

#[test]
fn goal_workflow_carries_answers_handoffs_dependencies_and_usage() {
    let p = setup(YAML);
    for (title, priority) in [("CITY_BRIEF", "1"), ("INVALID_PLAN", "9")] {
        p.json(&[
            "goals",
            "add",
            title,
            "--criteria",
            "One brief",
            "--workflow",
            "brief",
            "--priority",
            priority,
            "--autonomy",
            "autonomous",
        ]);
    }
    p.json(&["start"]);
    p.until(&["status"], |s| s["pending_decisions"] == 1);
    assert_eq!(p.json(&["goals"])["goals"][0]["state"], "held");
    assert_eq!(
        p.db()
            .query_row("SELECT goal FROM lead_rounds WHERE id=1", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        2
    );
    let tasks = p.json(&["backlog"]);
    assert_eq!(tasks["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(tasks["tasks"][1]["blocked_by"], serde_json::json!(["t1"]));
    p.json(&["decisions", "discuss", "d1", "Try the coast"]);
    assert_eq!(p.json(&["decisions", "show", "d1"])["state"], "pending");
    p.json(&["decisions", "answer", "d1", "North"]);
    p.until(&["goals"], |g| g["goals"][1]["state"] == "accepted");
    let report = p.json(&["report"]);
    assert_eq!(report["tasks"][1]["goal_id"], "g1");
    assert_eq!(report["tasks"][1]["outputs"]["alice"], "Draft city brief");
    assert_eq!(report["tasks"][1]["result"], "Completed city brief");
    assert_eq!(report["usage"][0]["input_tokens"], 12);
    assert!(!p.0.path().join(".git").exists());
}

#[test]
fn persistent_agent_reuses_only_its_own_session_across_tasks() {
    let p = setup(&YAML.replace("session: per-task", "session: persistent"));
    p.json(&["task", "REMEMBER", "--agent", "alice"]);
    p.json(&["task", "RECALL", "--agent", "alice"]);
    p.json(&["start"]);
    let s = p.until(&["status"], |s| {
        s["tasks"]["done"] == 2 || s["tasks"]["failed"] == 1
    });
    assert_eq!(s["tasks"]["done"], 2, "{s}");
    p.json(&["stop"]);
    p.json(&["task", "SESSION_MISMATCH", "--agent", "alice"]);
    p.json(&["start"]);
    let b = p.until(&["backlog"], |s| {
        matches!(s["tasks"][2]["state"].as_str(), Some("failed" | "done"))
    });
    assert_eq!(b["tasks"][2]["error"], "session_conflict");
}

#[test]
fn removing_project_tools_revokes_the_pinned_request() {
    let p = setup(
        "roles:\n  custom: {instructions: Work locally, tools: project}\nagents:\n  helper: {role: custom}\n",
    );
    p.json(&["task", "LOCAL_TOOLS", "--agent", "helper"]);
    fs::write(
        p.0.path().join("noxlet.yaml"),
        "roles:\n  custom: {instructions: Work locally}\nagents:\n  helper: {role: custom}\n",
    )
    .unwrap();
    assert!(
        p.command(&["start"])
            .env("NOXLET_PROFILE", "trusted")
            .output()
            .unwrap()
            .status
            .success()
    );
    let b = p.until(&["backlog"], |s| {
        matches!(s["tasks"][0]["state"].as_str(), Some("failed" | "done"))
    });
    assert_eq!(b["tasks"][0]["error"], "policy_denied");
}

#[test]
fn periodic_goal_wakes_once_after_due_time_and_stop_cancels_wakeup() {
    let p = setup(YAML);
    p.json(&[
        "goals",
        "add",
        "BRIEF_GOAL",
        "--criteria",
        "Write one brief",
        "--autonomy",
        "autonomous",
        "--continuous",
        "--every-minutes",
        "30",
    ]);
    p.json(&["start"]);
    let g = p.until(&["goals"], |g| g["goals"][0]["state"] == "idle");
    assert!(g["goals"][0]["next_run"].is_number());
    p.db()
        .execute("UPDATE goals SET next_run=unixepoch()-1", [])
        .unwrap();
    p.until(&["goals"], |g| g["goals"][0]["cycle"] == 2);
    p.json(&["goals", "stop", "g1"]);
    p.json(&["stop"]);
    let g = p.json(&["goals"]);
    assert_eq!(g["goals"][0]["state"], "stopped");
    assert!(g["goals"][0]["next_run"].is_null());
}

#[test]
fn tools_require_both_a_role_request_and_an_operator_grant() {
    let p = setup(
        "roles:\n  custom: {instructions: Work locally, tools: project, model: test/fixture}\nagents:\n  helper: {role: custom}\n",
    );
    p.json(&["task", "LOCAL_TOOLS", "--agent", "helper"]);
    assert!(
        p.command(&["start"])
            .env_remove("NOXLET_PROFILE")
            .output()
            .unwrap()
            .status
            .success()
    );
    p.until(&["status"], |s| s["tasks"]["failed"] == 1);
    p.json(&["stop"]);
    assert_eq!(p.json(&["backlog"])["tasks"][0]["error"], "policy_denied");
    p.json(&["backlog", "retry", "t1"]);
    assert!(
        p.command(&["start"])
            .env("NOXLET_PROFILE", "trusted")
            .output()
            .unwrap()
            .status
            .success()
    );
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
}

#[test]
fn yaml_failed_goal_is_visible_and_can_be_replanned() {
    let p = setup(YAML);
    p.json(&[
        "goals",
        "add",
        "BRIEF_GOAL",
        "--criteria",
        "Write one brief",
    ]);
    p.json(&["start"]);
    p.until(&["goals"], |g| g["goals"][0]["state"] == "plan_pending");
    p.json(&["stop"]);
    p.json(&["config", "set", "--role", "bob", "--model", "test/fixture"]);
    p.json(&["goals", "approve", "g1"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["failed"] == 1);
    p.json(&["stop"]);
    assert_eq!(p.json(&["goals"])["goals"][0]["state"], "blocked");
    p.json(&["goals", "reopen", "g1"]);
    failure(
        p.command(&["backlog", "retry", "t1"]).output().unwrap(),
        "retry_conflict",
    );
}

const YAML: &str = r#"
leader: {role: coordinator}
roles:
  coordinator:
    instructions: Coordinate the publication.
    model: test/special
  author:
    instructions: Write for a local audience.
    model: test/fixture
    session: per-task
agents:
  alice: {role: author, instructions: Keep it short.}
  bob: {role: author, instructions: Keep it formal., model: test/special}
workflows:
  brief: [alice, bob]
"#;

fn setup(yaml: &str) -> Project {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.yaml"), yaml).unwrap();
    p.json(&["init"]);
    p
}

#[test]
fn yaml_team_routes_members_and_keeps_context_separate() {
    let p = setup(YAML);
    let team = p.json(&["agents"]);
    assert_eq!(team["leader"]["session"], "persistent");
    assert_eq!(team["agents"]["alice"]["session"], "per-task");
    assert_eq!(team["agents"]["bob"]["role"], "author");
    p.json(&["task", "HANDOFF", "--workflow", "brief"]);
    p.json(&["task", "NEW_WORK", "--agent", "alice"]);
    let out = p
        .command(&["start"])
        .env_remove("NOXLET_MODEL")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    p.until(&["status"], |s| {
        s["pending_decisions"] == 1 || s["tasks"]["failed"] == 1
    });
    p.json(&["stop"]);
    p.json(&["decisions", "answer", "d1", "Readers"]);
    p.json(&["start"]);
    let b = p.until(&["backlog"], |s| {
        (s["tasks"][0]["state"] == "done" && s["tasks"][1]["state"] == "done")
            || s["tasks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["state"] == "failed")
    });
    assert_eq!(b["tasks"][0]["evidence"], "Formal brief", "{b}");
    assert_eq!(b["tasks"][1]["evidence"], "Separate session");
    assert_eq!(p.rounds(), 0);
}

#[test]
fn yaml_rejects_bad_references_and_ambiguous_roots() {
    let p = Project::new();
    let path = p.0.path().join("noxlet.yaml");
    fs::write(p.0.path().join("noxlet.toml"), "").unwrap();
    fs::write(&path, YAML).unwrap();
    failure(p.command(&["init"]).output().unwrap(), "invalid_config");
    fs::remove_file(p.0.path().join("noxlet.toml")).unwrap();
    for bad in [
        "agents: {writer: {role: missing}}",
        "leader: {role: missing}",
        "roles: {x: {instructions: hello, model: invalid}}",
        "workflows: {w: [unknown]}",
        "leader: {}\nleader: {}",
        "agents: {lead: {role: coordinator}}",
    ] {
        fs::write(&path, bad).unwrap();
        failure(p.command(&["init"]).output().unwrap(), "invalid_config");
    }
}

#[test]
fn yaml_supervised_goal_has_two_durable_gates() {
    let p = setup(YAML);
    p.json(&[
        "goals",
        "add",
        "BRIEF_GOAL",
        "--criteria",
        "Write one brief",
        "--priority",
        "8",
    ]);
    p.json(&["start"]);
    let g = p.until(&["goals"], |g| g["goals"][0]["state"] == "plan_pending");
    assert_eq!(g["goals"][0]["plan"][0]["agent"], "bob");
    assert_eq!(p.json(&["status"])["tasks"]["running"], 0);
    p.json(&["stop"]);
    p.json(&["goals", "approve", "g1"]);
    p.json(&["start"]);
    p.until(&["goals"], |g| g["goals"][0]["state"] == "result_pending");
    p.json(&["goals", "accept", "g1"]);
    assert_eq!(p.json(&["goals"])["goals"][0]["state"], "accepted");
    assert_eq!(p.rounds(), 2);
}

#[test]
fn manual_and_continuous_goals_use_temporary_agents_and_distinct_cycles() {
    let p = setup(YAML);
    p.json(&[
        "goals",
        "add",
        "TEMP_TEAM",
        "--criteria",
        "Write two sections",
        "--autonomy",
        "manual",
        "--continuous",
    ]);
    p.json(&["start"]);
    p.until(&["goals"], |g| g["goals"][0]["state"] == "plan_pending");
    p.json(&["goals", "approve", "g1"]);
    let n: i64 = p
        .db()
        .query_row(
            "SELECT count(*) FROM eligible_tasks WHERE state='queued' OR state='running'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(n > 0, "no eligible work after approval");
    p.until(&["goals"], |g| g["goals"][0]["state"] == "task_pending");
    assert_eq!(p.json(&["status"])["tasks"]["done"], 1);
    p.json(&["goals", "approve", "g1"]);
    p.until(&["goals"], |g| g["goals"][0]["state"] == "result_pending");
    assert_eq!(p.json(&["goals", "accept", "g1"])["state"], "idle");
    assert_eq!(p.json(&["agents"])["agents"].as_object().unwrap().len(), 2);
    p.json(&["stop"]);
    assert_eq!(p.json(&["goals", "reopen", "g1"])["cycle"], 2);
    assert_eq!(p.json(&["goals", "stop", "g1"])["state"], "stopped");
}

#[test]
fn idle_yaml_team_delegates_plain_work_to_a_named_member() {
    let p = setup(YAML);
    p.json(&["task", "ASSIGN_ME"]);
    p.json(&["start"]);
    let s = p.until(&["status"], |s| {
        s["tasks"]["done"] == 1 || s["lead"]["state"] == "rejected" || s["tasks"]["failed"] == 1
    });
    assert_eq!(s["tasks"]["done"], 1, "{s}");
    assert_eq!(
        p.json(&["backlog"])["tasks"][0]["evidence"],
        "Assigned to Bob"
    );
}

#[test]
fn automatic_goal_finishes_without_operator_and_can_be_reopened() {
    let p = setup(YAML);
    p.json(&[
        "goals",
        "add",
        "BRIEF_GOAL",
        "--criteria",
        "Write one brief",
        "--autonomy",
        "autonomous",
    ]);
    p.json(&["start"]);
    p.until(&["goals"], |g| g["goals"][0]["state"] == "accepted");
    p.json(&["stop"]);
    assert_eq!(p.json(&["goals", "reopen", "g1"])["state"], "planning");
    assert_eq!(p.json(&["goals", "priority", "g1", "9"])["priority"], 9);
    failure(
        p.command(&["goals", "approve", "g1"]).output().unwrap(),
        "goal_conflict",
    );
}
