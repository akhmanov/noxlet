use super::*;

fn company() -> Project {
    let p = Project::new();
    fs::write(p.0.path().join("noxlet.yaml"),"default_member: sam\nlimits: {concurrency: 1}\nteam:\n  sam: {tools: project, instructions: Lead., session: persistent, permissions: {delegate: [kim, quiet], communicate: [kim]}}\n  kim: {tools: project, instructions: Check.}\n  quiet: {instructions: Text.}\n").unwrap();
    for name in ["copy one", "copy2"] {
        let w = p.0.path().join(name);
        fs::create_dir(&w).unwrap();
        fs::write(w.join("noxlet.yaml"), "broken: true").unwrap();
    }
    p
}

#[test]
fn company_tracks_children_consultations_and_successor_in_one_workspace() {
    let p = company();
    let mut args = [
        "cycle",
        "create",
        "--key",
        "trial",
        "--to",
        "sam",
        "--for-hours",
        "1",
        "--max-runs",
        "6",
        "--report-every-minutes",
        "10",
        "--workspace",
        "copy one",
        "WORKSPACE_PAIR",
    ];
    let receipt = p.json(&args);
    assert_eq!(p.json(&args), receipt);
    args[13] = "copy2";
    failure(p.command(&args).output().unwrap(), "key_conflict");
    let w = p.0.path().join("copy one").canonicalize().unwrap();
    assert_eq!(receipt["workspace"], w.to_str().unwrap());
    p.json(&["start"]);
    let v = p.until(&["cycle", "show", "c1"], |s| {
        s["state"] == "finished" || s["operator_required"] == true
    });
    assert_eq!(v["state"], "finished", "{v}");
    assert_eq!(v["ordinal"], 2);
    assert_eq!(v["charged"], 6);
    assert_eq!(v["workspace"], w.to_str().unwrap());
    p.json(&["stop"]);
    assert_eq!(p.json(&["status"])["tasks"]["done"], 4);
    assert_eq!(p.json(&["status"])["deliveries"]["done"], 1);
    assert_eq!(p.json(&["decision", "show", "r1"])["task"], "t1");
    assert_eq!(
        p.json(&["task", "show", "t2"])["assignment"]["workspace"]["path"],
        w.to_str().unwrap()
    );
    assert_eq!(
        fs::read_to_string(w.join("calls")).unwrap().lines().count(),
        5
    );
    assert!(!p.0.path().join("calls").exists());
    assert!(!w.join(".noxlet").exists());
    assert_eq!(
        p.0.path()
            .join("state/projects")
            .read_dir()
            .unwrap()
            .count(),
        1
    );
}

#[test]
fn workspace_cannot_be_substituted_or_selected_by_a_member() {
    let p = company();
    let w = p.0.path().join("copy one");
    for path in ["missing", "state", "noxlet.yaml", "."] {
        failure(
            p.command(&["task", "--workspace", path, "wrong"])
                .output()
                .unwrap(),
            "invalid_workspace",
        );
    }
    p.json(&["task", "--workspace", "copy one", "CAPTURE_HANG"]);
    p.json(&["start"]);
    let path = w.join("attempt-context");
    p.until(&["status"], |_| path.exists());
    assert_eq!(
        p.json(&["status"])["workers"][0]["workspace"],
        w.canonicalize().unwrap().to_str().unwrap()
    );
    for args in [
        &["status"][..],
        &["task", "show", "t1"],
        &["worker", "list"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .current_dir(p.0.path())
            .env_clear()
            .env("NOXLET_HOME", p.0.path().join("state"))
            .args(args)
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(
            text.contains("Workspace") && text.contains("copy one"),
            "{text}"
        );
    }
    let ctx = fs::read_to_string(path).unwrap();
    failure(
        p.command(&["task", "--workspace", "copy2", "--to", "kim", "escape"])
            .env("NOXLET_CALLER", &ctx)
            .output()
            .unwrap(),
        "member_denied",
    );
    fs::write(w.join("release"), "").unwrap();
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    p.json(&["stop"]);
    p.json(&["task", "--workspace", "copy one", "must not run"]);
    fs::rename(&w, p.0.path().join("old")).unwrap();
    fs::create_dir(&w).unwrap();
    p.json(&["start"]);
    let t = p.until(&["task", "show", "t2"], |t| {
        t["state"] == "failed" || t["state"] == "done"
    });
    assert_eq!(t["error"], "workspace_changed");
    assert!(!w.join("calls").exists());
    assert!(!p.0.path().join("calls").exists());
}

#[test]
fn addressed_task_notes_keep_the_workspaces_separate() {
    let p = company();
    p.json(&["task", "--workspace", "copy2", "plain"]);
    p.json(&["send", "--task", "t1", "--to", "kim", "note"]);
    p.json(&["send", "--thread", "th1", "--to", "kim", "unscoped"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["deliveries"]["done"] == 2);
    p.json(&["stop"]);
    assert_eq!(
        fs::read_to_string(p.0.path().join("copy2/calls"))
            .unwrap()
            .lines()
            .count(),
        2
    );
    assert_eq!(
        fs::read_to_string(p.0.path().join("calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}

#[test]
fn writer_failure_holds_queued_work_but_not_other_directories() {
    let p = company();
    p.json(&["task", "--workspace", "copy2", "WRITE_ARTIFACT"]);
    p.json(&["task", "--workspace", "copy2", "--to", "kim", "second"]);
    p.json(&["send", "--task", "t1", "--to", "kim", "pending"]);
    p.json(&["task", "--workspace", "copy one", "independent"]);
    p.json(&["start"]);
    p.until(&["task", "show", "t4"], |t| t["state"] == "done");
    p.json(&["stop"]);
    let status = p.json(&["status"]);
    assert_eq!(status["deliveries"]["queued"], 1);
    assert_eq!(status["tasks"]["queued"], 1);
    assert_eq!(status["workspace_holds"][0]["job"], "t1");
    assert_eq!(p.json(&["report"])["attempts"].as_array().unwrap().len(), 2);
    let mut args = [
        "task",
        "inspect",
        "t1",
        "--generation",
        "2",
        "--reason",
        "Verified one write",
    ];
    failure(p.command(&args).output().unwrap(), "inspection_conflict");
    args[4] = "1";
    assert_eq!(p.json(&args)["author"], "operator");
    failure(p.command(&args).output().unwrap(), "inspection_conflict");
    p.json(&["start"]);
    p.until(&["status"], |s| {
        s["tasks"]["done"] == 2 && s["deliveries"]["done"] == 1
    });
    assert_eq!(p.json(&["task", "show", "t1"])["state"], "failed");
}

#[test]
fn approval_identifies_the_actual_target_and_limits() {
    let p = company();
    p.json(&["task", "--workspace", "copy2", "--require-approval", "edit"]);
    let detail = p.json(&["decision", "show", "d1"]);
    assert_eq!(
        detail["workspace"],
        p.0.path()
            .join("copy2")
            .canonicalize()
            .unwrap()
            .to_str()
            .unwrap()
    );
    assert_eq!(detail["tools"], "project");
    assert_eq!(detail["timeout_seconds"], 300);
    for args in [&["decision"][..], &["decision", "show", "d1"], &["status"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_noxlet"))
            .current_dir(p.0.path())
            .env_clear()
            .env("NOXLET_HOME", p.0.path().join("state"))
            .args(args)
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.contains("copy2") && text.contains("300 s"), "{text}");
    }
}

#[test]
fn fresh_home_cannot_normalize_into_a_workspace() {
    let p = company();
    for args in [
        &["task", "--workspace", "copy2", "wrong"][..],
        &[
            "cycle",
            "create",
            "--key",
            "bad",
            "--max-runs",
            "1",
            "--for-hours",
            "1",
            "--to",
            "sam",
            "--report-every-minutes",
            "10",
            "--workspace",
            "copy2",
            "wrong",
        ],
    ] {
        failure(
            p.command(args)
                .env("NOXLET_HOME", "missing/../copy2/state")
                .output()
                .unwrap(),
            "invalid_workspace",
        );
        assert!(!p.0.path().join("copy2/state").exists());
    }
}

#[test]
fn workspace_cannot_contain_redirected_company_state() {
    let p = company();
    let root = p.0.path();
    let projects = root.join("state/projects");
    let redirected = root.join("copy2/projects");
    fs::rename(&projects, &redirected).unwrap();
    std::os::unix::fs::symlink(&redirected, &projects).unwrap();
    failure(
        p.command(&["task", "--workspace", "copy2", "wrong"])
            .output()
            .unwrap(),
        "invalid_workspace",
    );
}

#[test]
fn workspace_workers_resolve_assigned_skills_from_the_company() {
    let p = company();
    let root = p.0.path().canonicalize().unwrap();
    let skill = root.join(".agents/skills/check/SKILL.md");
    fs::create_dir_all(skill.parent().unwrap()).unwrap();
    fs::write(
        &skill,
        "---\nname: check\ndescription: Check work.\n---\nCompany rules.\n",
    )
    .unwrap();
    fs::write(
        root.join("noxlet.yaml"),
        "team: {sam: {instructions: Lead., tools: project, skills: [check]}}",
    )
    .unwrap();
    p.json(&["task", "--workspace", "copy2", "catalog"]);
    p.json(&["task", "--workspace", "copy2", "--skill", "check", "active"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 2);
    let calls = fs::read_to_string(root.join("copy2/calls")).unwrap();
    assert_eq!(calls.matches(skill.to_str().unwrap()).count(), 2);
    assert_eq!(calls.matches("Company rules.").count(), 1);
}

#[test]
fn persistent_sessions_do_not_cross_workspaces() {
    let p = company();
    for copy in ["copy one", "copy2", "copy one"] {
        p.json(&["task", "--workspace", copy, "plain"]);
    }
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 3);
    let r = p.json(&["report"]);
    let runs = r["attempts"].as_array().unwrap();
    assert_eq!(
        runs.iter()
            .map(|a| a["resumed"].as_bool().unwrap())
            .collect::<Vec<_>>(),
        [false, false, true]
    );
}
