use super::*;

#[test]
fn direct_team_assignment_is_pinned_without_a_leader() {
    let p = setup("team: {developer: {instructions: Inspect the change}}\n");
    assert_eq!(p.json(&["task", "solo"])["member"], "developer");
    let dir = p.0.path().join(".noxlet/team");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("architect.md"),
        "---\nprofile: reasoning\ndescription: Design review\n---\nCheck the boundaries.",
    )
    .unwrap();
    let yaml = "profiles: {reasoning: {adapter: opencode, model: test/special, effort: low}}\nteam:\n  developer: {instructions: Inspect the change, model: test/fixture}\n  architect: {effort: high}\n";
    let file = p.0.path().join("noxlet.yaml");
    fs::write(&file, yaml).unwrap();
    let a = p.json(&["team", "show", "architect"]);
    assert_eq!(a["source"], ".noxlet/team/architect.md");
    assert_eq!(a["model"], "test/special");
    assert_eq!(a["effort"], "high");
    assert_eq!(a["instructions"], "Check the boundaries.");
    failure(
        p.command(&["task", "ambiguous"]).output().unwrap(),
        "missing_member",
    );
    failure(
        p.command(&["task", "--to", "unknown", "bad"])
            .output()
            .unwrap(),
        "unknown_member",
    );
    assert_eq!(
        p.db()
            .query_row(
                "SELECT count(*) FROM events WHERE type='task.queued'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
    fs::write(&file, format!("default_member: architect\n{yaml}")).unwrap();
    assert_eq!(p.json(&["task", "CHECK_ROUTE"])["member"], "architect");
    assert_eq!(
        p.json(&["task", "--to", "developer", "direct"])["member"],
        "developer"
    );
    fs::write(
        &file,
        format!(
            "default_member: developer\n{}",
            yaml.replace("test/special", "test/fixture")
        ),
    )
    .unwrap();
    let out = p
        .command(&["start"])
        .env_remove("NOXLET_MODEL")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    p.until(&["status"], |s| {
        s["tasks"]["done"] == 3 || s["tasks"]["failed"] != 0
    });
    p.json(&["stop"]);
    let report = p.json(&["report"]);
    assert_eq!(report["tasks"][1]["result"], "checked", "{report}");
    assert_eq!(report["usage"][0]["effort"], "high");
    assert_eq!(report["usage"][0]["model"], "test/special");
    p.json(&["start"]);
    p.json(&["stop"]);
    assert_eq!(
        p.db()
            .query_row("SELECT count(*) FROM runs", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        3
    );
}

#[test]
fn pinned_route_cooldown_survives_profile_edits_and_restart() {
    let yaml = "team: {developer: {instructions: Test, model: test/special, effort: high}}";
    let p = setup(yaml);
    p.json(&["task", "COOLDOWN"]);
    p.json(&["task", "SECOND"]);
    fs::write(
        p.0.path().join("noxlet.yaml"),
        yaml.replace("test/special, effort: high", "test/fixture"),
    )
    .unwrap();
    p.json(&["start"]);
    let s = p.until(&["status"], |s| !s["blocked_route"].is_null());
    assert_eq!(s["blocked_route"], "test/special");
    p.json(&["stop"]);
    p.json(&["start"]);
    failure(p.command(&["resume"]).output().unwrap(), "provider_backoff");
    assert_eq!(p.json(&["status"])["tasks"]["queued"], 1);
}

#[test]
fn effort_requires_adapter_support_before_launch() {
    let p = setup("team: {developer: {instructions: Test, effort: high}}");
    let exe = p.0.path().join("adapter");
    fs::write(&exe, "#!/bin/sh\ncase $1 in --version) echo 2.5.1;; *) if [ \"$2\" = --help ]; then echo '--format json --model --standalone'; else exit 1; fi;; esac\n").unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    p.json(&["task", "refuse"]);
    assert!(
        p.command(&["start"])
            .env("NOXLET_OPENCODE", exe)
            .status()
            .unwrap()
            .success()
    );
    let report = p.until(&["report"], |r| r["tasks"][0]["state"] == "failed");
    assert_eq!(report["tasks"][0]["error"], "unsupported_effort");
    assert_eq!(report["usage"], serde_json::json!([]));
}

#[test]
fn team_rejects_bad_sources_and_unsupported_routes() {
    let p = Project::new();
    let dir = p.0.path().join(".noxlet/team");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("writer.md"), "Write.").unwrap();
    fs::write(p.0.path().join("other.md"), "Edit.").unwrap();
    for bad in [
        "team: {writer: other.md}",
        "team: {writer: {profile: missing}}",
        "default_member: absent",
        "team: {editor: ../outside.md}",
        "team: {writer: {adapter: unknown}}",
        "agents: {}",
    ] {
        fs::write(p.0.path().join("noxlet.yaml"), bad).unwrap();
        failure(p.command(&["init"]).output().unwrap(), "invalid_config");
    }
    fs::write(p.0.path().join("noxlet.yaml"), "team: {editor: other.md}").unwrap();
    assert_eq!(p.json(&["team", "show", "editor"])["instructions"], "Edit.");
}

#[test]
fn revoked_member_cannot_borrow_the_another_members_grant() {
    let p = setup("team: {helper: {instructions: Work locally, tools: project}}\n");
    p.json(&["task", "LOCAL_TOOLS", "--to", "helper"]);
    fs::write(
        p.0.path().join("noxlet.yaml"),
        "team: {other: {instructions: Work locally, tools: project}}\n",
    )
    .unwrap();
    p.json(&["start"]);
    let b = p.until(&["task", "list"], |b| {
        matches!(b["tasks"][0]["state"].as_str(), Some("done" | "failed"))
    });
    assert_eq!(b["tasks"][0]["error"], "policy_denied");
}

#[test]
fn persistent_agent_reuses_only_its_own_session_across_tasks() {
    let p = setup(&YAML.replace("session: per-task", "session: persistent"));
    p.json(&["task", "REMEMBER", "--to", "alice"]);
    p.json(&["task", "RECALL", "--to", "alice"]);
    p.json(&["start"]);
    let s = p.until(&["status"], |s| {
        s["tasks"]["done"] == 2 || s["tasks"]["failed"] == 1
    });
    assert_eq!(s["tasks"]["done"], 2, "{s}");
    p.json(&["stop"]);
    p.json(&["task", "SESSION_MISMATCH", "--to", "alice"]);
    p.json(&["start"]);
    let b = p.until(&["task", "list"], |s| {
        matches!(s["tasks"][2]["state"].as_str(), Some("failed" | "done"))
    });
    assert_eq!(b["tasks"][2]["error"], "session_conflict");
    let report = p.json(&["report"]);
    assert!(report["attempts"][2]["steps"].is_null());
    assert_eq!(report["usage"][0]["measured_runs"]["input_tokens"], 2);
}

#[test]
fn removing_project_tools_revokes_the_pinned_request() {
    let p = setup("team:\n  helper: {instructions: Work locally, tools: project}\n");
    p.json(&["task", "LOCAL_TOOLS", "--to", "helper"]);
    fs::write(
        p.0.path().join("noxlet.yaml"),
        "team:\n  helper: {instructions: Work locally}\n",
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
    let b = p.until(&["task", "list"], |s| {
        matches!(s["tasks"][0]["state"].as_str(), Some("failed" | "done"))
    });
    assert_eq!(b["tasks"][0]["error"], "policy_denied");
}

#[test]
fn tools_require_both_a_member_request_and_an_operator_grant() {
    let p = setup(
        "team:\n  helper: {instructions: Work locally, tools: project, model: test/fixture}\n",
    );
    p.json(&["task", "LOCAL_TOOLS", "--to", "helper"]);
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
    assert_eq!(
        p.json(&["task", "list"])["tasks"][0]["error"],
        "policy_denied"
    );
    p.json(&["task", "retry", "t1"]);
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

const YAML: &str = "team: {alice: {instructions: Write, session: per-task}}";
fn setup(yaml: &str) -> Project {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.yaml"), yaml).unwrap();
    p.json(&["init"]);
    p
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
        "team: {writer: {role: missing}}",
        "leader: {role: missing}",
        "roles: {x: {instructions: hello, model: invalid}}",
        "workflows: {w: [unknown]}",
        "leader: {}\nleader: {}",
        "team: {lead: {role: coordinator}}",
    ] {
        fs::write(&path, bad).unwrap();
        failure(p.command(&["init"]).output().unwrap(), "invalid_config");
    }
}
