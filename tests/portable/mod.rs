use super::*;

#[test]
fn malformed_skill_cannot_disable_shutdown_or_hide_a_running_worker() {
    let p = Project::new();
    p.json(&["task", "HANG"]);
    p.json(&["start"]);
    let live = p.until(&["worker", "list"], |s| s["workers"][0]["pid"].is_number());
    let dir = p.0.path().join(".agents/skills/broken");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("SKILL.md");
    fs::write(&file, "---\nbroken").unwrap();
    let status = p.command(&["status"]).output().unwrap();
    let stop = p.command(&["stop"]).output().unwrap();
    fs::remove_file(file).unwrap();
    assert!(stop.status.success(), "{stop:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&status.stdout).unwrap()["workers"][0]["pid"],
        live["workers"][0]["pid"]
    );
    assert_eq!(p.json(&["status"])["supervisor"], "stopped");
    assert_eq!(
        p.json(&["task", "list"])["tasks"][0]["state"],
        "interrupted"
    );
}

#[test]
fn local_profile_replaces_project_route_and_project_skills_shadow_user_skills() {
    let p = Project::new();
    let root = p.0.path();
    skill(&p, "state/skills", "review");
    skill(&p, "state/skills", "draft");
    skill(&p, ".agents/skills", "review");
    fs::write(
        root.join("state/config.yaml"),
        "profiles: {coding: {model: test/special, effort: high}}\nskills: {paths: [skills]}",
    )
    .unwrap();
    fs::write(
        root.join("noxlet.yaml"),
        "team: {developer: {instructions: Edit, model: test/fixture, skills: '*'}}",
    )
    .unwrap();
    fs::write(
        root.join("noxlet.local.yaml"),
        "team: {developer: {profile: coding}}",
    )
    .unwrap();
    let row = p.json(&["team", "show", "developer"]);
    assert_eq!(row["model"], "test/special");
    assert_eq!(row["origins"]["model"], "config.yaml:profiles.coding");
    assert_eq!(
        row["skills"]["review"]["source"],
        ".agents/skills/review/SKILL.md"
    );
    assert!(
        row["skills"]["draft"]["source"]
            .as_str()
            .unwrap()
            .ends_with("state/skills/draft/SKILL.md")
    );
    p.json(&["task", "--skill", "draft", "Draft"]);
    let step = p.json(&["task", "list"])["tasks"][0]["assignment"].clone();
    assert!(
        step["instructions"]
            .as_str()
            .unwrap()
            .contains("BODY_draft")
    );
    assert_eq!(step["tools"], "none");
}

#[test]
fn profiles_follow_the_operator_and_report_each_source() {
    let p = Project::new();
    let root = p.0.path();
    fs::write(root.join("state/config.yaml"),"profiles: {coding: {adapter: opencode, model: test/fixture, effort: low}}\nlimits: {concurrency: 2}").unwrap();
    fs::write(root.join("noxlet.yaml"),"profiles: {coding: {model: test/special}}\nteam: {developer: {profile: coding, instructions: Check this.}}").unwrap();
    fs::write(
        root.join("noxlet.local.yaml"),
        "team: {developer: {effort: high}}\nlimits: {concurrency: 3}",
    )
    .unwrap();
    let row = p.json(&["team", "show", "developer"]);
    assert_eq!(row["model"], "test/special");
    assert_eq!(row["effort"], "high");
    assert_eq!(row["origins"]["model"], "noxlet.yaml:profiles.coding");
    assert_eq!(row["origins"]["adapter"], "config.yaml:profiles.coding");
    assert_eq!(row["origins"]["effort"], "noxlet.local.yaml:team.developer");
    let config = p.json(&["config", "show", "--effective"]);
    assert_eq!(config["team"]["developer"], row);
    assert_eq!(config["limits"]["concurrency"], 3);
    let out = p
        .command(&["team", "show", "developer"])
        .env("NOXLET_DEVELOPER_MODEL", "test/fixture")
        .output()
        .unwrap();
    let override_row: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(override_row["model"], "test/fixture");
    assert_eq!(override_row["origins"]["model"], "NOXLET_DEVELOPER_MODEL");
    p.json(&["task", "CHECK_ROUTE"]);
    p.json(&["start"]);
    p.until(&["status"], |s| s["tasks"]["done"] == 1);
    p.json(&["stop"]);
    for bad in [
        "team: {developer: {tools: project}}",
        "team: {unknown: {profile: coding}}",
        "profiles: {coding: {adapter: unsupported}}",
        "limits: {concurrency: 9}",
    ] {
        fs::write(root.join("noxlet.local.yaml"), bad).unwrap();
        failure(
            p.command(&["config", "validate"]).output().unwrap(),
            "invalid_config",
        );
    }
}

fn skill(p: &Project, base: &str, name: &str) {
    let dir = p.0.path().join(base).join(name);
    fs::create_dir_all(dir.join("references")).unwrap();
    fs::write(dir.join("SKILL.md"),format!("---\nname: {name}\ndescription: Check the result.\nlicense: MIT\n---\nUse references/rules.md. BODY_{name}\n")).unwrap();
    fs::write(dir.join("references/rules.md"), "SIDE_FILE").unwrap();
}

#[test]
fn existing_skills_are_discovered_but_loaded_only_on_demand() {
    let p = Project::new();
    let root = p.0.path();
    skill(&p, ".agents/skills", "review");
    skill(&p, ".opencode/skills", "research");
    fs::create_dir_all(root.join(".opencode/agents")).unwrap();
    fs::write(root.join(".opencode/agents/editor.md"),"---\ndescription: Independent editor\nmode: subagent\nskills: [review, research]\n---\nEdit carefully.").unwrap();
    fs::write(root.join("noxlet.yaml"),"skills: {paths: [.opencode/skills]}\nteam: {editor: .opencode/agents/editor.md, writer: {instructions: Write, tools: project, skills: [review]}}").unwrap();
    let row = p.json(&["team", "show", "editor"]);
    assert_eq!(row["instructions"], "Edit carefully.");
    assert_eq!(row["tools"], "none");
    assert_eq!(
        row["skills"]["review"]["source"],
        ".agents/skills/review/SKILL.md"
    );
    assert_eq!(
        row["skills"]["research"]["source"],
        ".opencode/skills/research/SKILL.md"
    );
    assert!(!row.to_string().contains("BODY_"));
    failure(
        p.command(&["task", "--to", "writer", "--skill", "research", "bad"])
            .output()
            .unwrap(),
        "unknown_skill",
    );
    p.json(&["task", "--to", "writer", "LAZY_CATALOG"]);
    p.json(&[
        "task",
        "--to",
        "editor",
        "--skill",
        "review",
        "EXPLICIT_SKILL",
    ]);
    p.json(&["start"]);
    let report = p.until(&["report"], |s| {
        s["tasks"][1]["state"] == "done"
            || s["tasks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["state"] == "failed")
    });
    assert_eq!(report["tasks"][0]["result"], "checked", "{report}");
    assert_eq!(report["tasks"][1]["result"], "checked", "{report}");
}

#[test]
fn missing_ambiguous_and_escaping_skills_fail_before_intake() {
    let p = Project::new();
    let root = p.0.path();
    fs::write(
        root.join("noxlet.yaml"),
        "team: {editor: {instructions: Edit, skills: [review]}}",
    )
    .unwrap();
    let bad = || {
        let out = p.command(&["task", "edit"]).output().unwrap();
        let msg = String::from_utf8_lossy(&out.stderr).into_owned();
        failure(out, "invalid_config");
        assert!(msg.contains("review"), "{msg}");
        msg
    };
    bad();
    skill(&p, ".agents/skills", "review");
    skill(&p, ".noxlet/skills", "review");
    let msg = bad();
    assert!(msg.contains(".agents/skills") && msg.contains(".noxlet/skills"));
    fs::remove_dir_all(root.join(".noxlet/skills")).unwrap();
    assert_eq!(p.json(&["config", "validate"])["valid"], true);
    let file = root.join(".agents/skills/review/SKILL.md");
    fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(env!("CARGO_MANIFEST_DIR").to_owned() + "/README.md", file).unwrap();
    bad();
    assert_eq!(
        p.db()
            .query_row("SELECT count(*) FROM jobs", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
}
