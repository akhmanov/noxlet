use super::*;

#[test]
fn doctor_explains_effective_project_tools_without_changing_trust() {
    let p = Project::new();
    let root = p.0.path().join("project");
    fs::create_dir(&root).unwrap();
    fs::write(
        root.join("noxlet.yaml"),
        "team: {lead: {instructions: Coordinate., tools: project}}\n",
    )
    .unwrap();
    let cmd = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_noxlet"));
        c.current_dir(&root)
            .env_clear()
            .env("HOME", p.0.path().join("user"))
            .env(
                "NOXLET_OPENCODE",
                concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/worker.sh"),
            )
            .env("NOXLET_MODEL", "test/fixture")
            .args(args);
        c
    };
    let project = root.to_str().unwrap();
    let path = "NOXLET_TRUSTED_PROJECT";
    let profile = "NOXLET_PROFILE";
    let doctor = |vars: &[(&str, &str)]| {
        let out = cmd(&["doctor", "--json"])
            .envs(vars.iter().copied())
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let no_grant = doctor(&[(profile, "trusted")]);
    assert_eq!(no_grant["trusted"], false);
    assert_eq!(no_grant["project_tools"], false);
    failure(
        cmd(&["start", "--json"])
            .env(profile, "trusted")
            .output()
            .unwrap(),
        "untrusted_project",
    );
    failure(
        cmd(&["doctor", "--json"])
            .env(profile, "invalid")
            .output()
            .unwrap(),
        "execution_denied",
    );
    assert!(!p.0.path().join("user").exists());
    assert!(
        cmd(&["trust", "--project-tools"])
            .output()
            .unwrap()
            .status
            .success()
    );
    for (key, value, trust) in [
        (profile, "no-tools", true),
        (path, project, true),
        (path, "wrong-path", false),
    ] {
        let result = doctor(&[(key, value)]);
        assert_eq!(result["trusted"], trust);
        assert_eq!(result["project_tools"], false);
        let out = cmd(&["doctor"]).env(key, value).output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(
            out.status.success()
                && text.contains(key)
                && !text.contains("noxlet trust --project-tools")
                && !text.contains("noxlet start"),
            "{text}"
        );
    }
    assert_eq!(
        doctor(&[(path, project), (profile, "trusted")])["project_tools"],
        true
    );
    assert_eq!(doctor(&[])["project_tools"], true);
}

#[test]
fn user_connection_is_explicit_scoped_and_reusable_across_trusted_projects() {
    let temp = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let root = temp.path();
    let home = root.join("user");
    let config = home.join(".config/opencode");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("opencode.json"),r#"{"plugins":["private-plugin"],"provider":{"test":{"npm":"@ai-sdk/openai-compatible","options":{"baseURL":"https://api.example.test/v1","apiKey":"secret-never-copy"},"models":{"fixture":{"name":"Test"}}},"other":{"models":{}}}}"#).unwrap();
    let exe = root.join("opencode");
    fs::write(&exe,format!(r#"#!/bin/sh
set -eu
test -z "${{SECRET_TOKEN:-}}"
case "$*" in
  'models --standalone') echo test/fixture; echo test/special; exit;;
  'auth export --standalone test') echo '[{{"integrationID":"test","value":"private-fixture-token"}}]'; exit;;
  'auth export --standalone empty') echo '[]'; exit;;
  'auth export --standalone reject') echo '[{{"integrationID":"reject"}}]'; exit;;
  'auth export --standalone unrelated') echo '[{{"integrationID":"another"}}]'; exit;;
  'auth export --standalone broken') echo private-fixture-token >&2; exit 1;;
  'auth import --standalone') read -r value; test "$value" = '[{{"integrationID":"test","value":"private-fixture-token"}}]'; echo imported > "$HOME/ready"; exit;;
  run\ --standalone*) test -f "$HOME/ready"; test -z "${{NOXLET_CALLER:-}}";;
esac
exec '{}/tests/fixtures/worker.sh' "$@"
"#,env!("CARGO_MANIFEST_DIR"))).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    fs::create_dir(&a).unwrap();
    fs::create_dir(&b).unwrap();
    let cmd = |dir: &std::path::Path, args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_noxlet"));
        c.current_dir(dir)
            .env_clear()
            .env("HOME", &home)
            .env("NOXLET_OPENCODE", &exe)
            .env("SECRET_TOKEN", "not-for-worker")
            .arg("--json")
            .args(args);
        c
    };
    let run = |dir: &std::path::Path, args: &[&str]| {
        let out = cmd(dir, args).output().unwrap();
        assert!(
            out.status.success() && out.stderr.is_empty(),
            "{args:?} {out:?}"
        );
        assert!(!String::from_utf8_lossy(&out.stdout).contains("private-fixture-token"));
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    run(&a, &["init"]);
    run(&b, &["init"]);
    run(
        &a,
        &["setup", "--user", "--model", "test/fixture", "--reuse"],
    );
    let fail = cmd(
        &a,
        &["setup", "--user", "--model", "broken/model", "--reuse"],
    )
    .output()
    .unwrap();
    assert!(!String::from_utf8_lossy(&fail.stderr).contains("private-fixture-token"));
    failure(fail, "connection_failed");
    for model in ["empty/model", "unrelated/model", "reject/model"] {
        failure(
            cmd(&a, &["setup", "--user", "--model", model, "--reuse"])
                .output()
                .unwrap(),
            "connection_failed",
        );
    }
    let mut homes = vec![];
    for dir in [&a, &b] {
        let team = run(dir, &["team"]);
        assert_eq!(team["team"]["author"]["model"], "test/fixture");
        assert_eq!(team["team"]["author"]["origins"]["model"], "user default");
        let d = run(dir, &["doctor"]);
        assert_eq!(d["trusted"], false);
        failure(cmd(dir, &["start"]).output().unwrap(), "untrusted_project");
        let worker = std::path::PathBuf::from(d["worker_home"].as_str().unwrap());
        assert!(!worker.exists());
        run(dir, &["trust"]);
        failure(
            cmd(dir, &["start"])
                .env("NOXLET_OPENCODE", "/bin/sh")
                .output()
                .unwrap(),
            "connection_mismatch",
        );
        run(dir, &["start"]);
        let answer = cmd(dir, &["ask", "test"]).output().unwrap();
        run(dir, &["stop"]);
        assert!(answer.status.success(), "{answer:?}");
        let copy = fs::read_to_string(worker.join(".config/opencode/opencode.json")).unwrap();
        assert!(
            copy.contains("api.example.test")
                && !copy.contains("private-plugin")
                && !copy.contains("other")
                && !copy.contains("secret-never-copy")
        );
        homes.push(worker);
    }
    assert_ne!(homes[0], homes[1]);
    run(&b, &["config", "set", "--model", "test/special"]);
    assert_eq!(
        run(&b, &["team"])["team"]["author"]["model"],
        "test/special"
    );
    run(&a, &["setup", "--user", "--reset"]);
    assert!(run(&a, &["team"])["team"]["author"]["model"].is_null());
    assert_eq!(
        run(&b, &["team"])["team"]["author"]["model"],
        "test/special"
    );
}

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
