use super::*;

fn git(p: &Project, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(p.0.path())
        .env_clear()
        .env("HOME", p.0.path())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap().trim().into()
}

fn repo() -> Project {
    let p = Project::new();
    git(&p, &["init", "-q"]);
    git(
        &p,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "-qm",
            "base",
        ],
    );
    fs::write(p.0.path().join("noxlet.toml"),"[workflows.development]\nsteps=['developer','reviewer']\nmax_rework=2\n[workflows.development.checks]\ncommands=['python3 -B test_slot.py','python3 -B slot.py']\n").unwrap();
    p
}

fn start(p: &Project, lead: bool) {
    let out = p
        .command(&["start"])
        .env("NOXLET_PROFILE", "engineering")
        .env("NOXLET_LEAD", if lead { "1" } else { "0" })
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn engineering_empty_base_check_failure_then_review_correction_and_commit() {
    let p = repo();
    let base = git(&p, &["rev-parse", "HEAD"]);
    let root = p.0.path();
    fs::write(root.join("slot.py"), "operator work").unwrap();
    p.json(&["backlog", "add", "SLOTCHECK", "--workflow", "development"]);
    fs::write(root.join("noxlet.toml"), "").unwrap();
    start(&p, true);
    let b = p.until(&["backlog"], |b| {
        matches!(b["tasks"][0]["state"].as_str(), Some("done" | "failed"))
    });
    assert_eq!(b["tasks"][0]["state"], "done", "{b}");
    p.json(&["stop"]);
    let report = p.json(&["report"]);
    let task = &report["tasks"][0];
    assert_eq!(task["base"], base);
    assert_eq!(task["reworks"], 2);
    assert_eq!(task["review"], "Verified diff");
    assert_eq!(task["checks"].as_array().unwrap().len(), 2);
    assert_eq!(task["checks"][1]["exit"], 0);
    let commit = git(&p, &["rev-parse", "noxlet/t1"]);
    assert_eq!(task["commit"], commit);
    assert_eq!(git(&p, &["rev-parse", "noxlet/t1^{tree}"]), task["tree"]);
    assert!(git(&p, &["show", "noxlet/t1:slot.py"]).contains("# reviewed"));
    assert!(git(&p, &["show", "noxlet/t1:test_slot.py"]).contains("assert"));
    assert_eq!(git(&p, &["rev-parse", "HEAD"]), base);
    assert_eq!(
        fs::read_to_string(root.join("slot.py")).unwrap(),
        "operator work"
    );
    assert!(!root.join("test_slot.py").exists());
    start(&p, false);
    p.json(&["stop"]);
    assert_eq!(p.json(&["report"]), report);
    assert_eq!(
        p.db()
            .query_row(
                "SELECT count(*) FROM events WHERE type='engineering.committed'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
}

#[test]
fn engineering_must_be_explicit_and_never_comes_from_a_mission() {
    let p = repo();
    p.json(&["goals", "add", "feature", "--criteria", "works"]);
    failure(
        p.command(&[
            "missions",
            "add",
            "g1",
            "--workflow",
            "development",
            "--budget",
            "1",
        ])
        .output()
        .unwrap(),
        "execution_denied",
    );
    p.json(&["backlog", "add", "SLOTCHECK", "--workflow", "development"]);
    p.json(&["start"]);
    p.json(&["stop"]);
    assert_eq!(p.json(&["status"])["tasks"]["queued"], 1);
    assert!(!p.0.path().join("calls").exists());
    assert_eq!(
        p.db()
            .query_row("SELECT count(*) FROM runs", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn engineering_rejects_empty_changes_and_failed_checks() {
    for (title, code) in [
        ("EMPTY", "empty_diff"),
        ("FAIL_ALWAYS", "rework_limit"),
        ("REUSED", "reused_session"),
        ("BINARY", "unsupported_diff"),
        ("OVERSIZE", "unsupported_diff"),
    ] {
        let p = repo();
        p.json(&["backlog", "add", title, "--workflow", "development"]);
        start(&p, false);
        let b = p.until(&["backlog"], |b| b["tasks"][0]["state"] == "failed");
        assert_eq!(b["tasks"][0]["error"], code, "{b}");
        assert!(git(&p, &["branch", "--list", "noxlet/*"]).is_empty());
    }
}

#[test]
fn engineering_stale_review_and_ref_collision_never_replace_work() {
    for mutate in [true, false] {
        let p = repo();
        if !mutate {
            git(&p, &["branch", "noxlet/t1"]);
        }
        p.json(&[
            "backlog",
            "add",
            if mutate { "SLOW_REVIEW" } else { "NORMAL" },
            "--workflow",
            "development",
        ]);
        start(&p, false);
        if mutate {
            p.until(&["worker", "list"], |w| {
                w["workers"][0]["role"] == "reviewer"
            });
            let path: String = p
                .db()
                .query_row("SELECT path FROM workspaces", [], |r| r.get(0))
                .unwrap();
            fs::write(std::path::Path::new(&path).join("slot.py"), "changed").unwrap();
        }
        let s = p.until(&["status"], |s| {
            s["tasks"]["failed"] == 1 || s["tasks"]["needs_reconciliation"] == 1
        });
        assert_eq!(s["tasks"]["done"], 0);
        if mutate {
            assert!(git(&p, &["branch", "--list", "noxlet/*"]).is_empty());
        } else {
            assert_eq!(
                git(&p, &["rev-parse", "noxlet/t1"]),
                git(&p, &["rev-parse", "HEAD"])
            );
        }
    }
}

#[test]
fn engineering_lost_commit_receipt_holds_on_restart() {
    let p = repo();
    p.json(&["backlog", "add", "NORMAL", "--workflow", "development"]);
    p.db().execute_batch("CREATE TRIGGER reject_done BEFORE INSERT ON events WHEN NEW.type='task.done' BEGIN SELECT RAISE(ABORT,'rollback'); END;").unwrap();
    start(&p, false);
    p.until(&["status"], |s| s["supervisor"] == "stopped");
    let commit = git(&p, &["rev-parse", "noxlet/t1"]);
    start(&p, false);
    assert_eq!(p.json(&["status"])["tasks"]["needs_reconciliation"], 1);
    assert_eq!(git(&p, &["rev-parse", "noxlet/t1"]), commit);
    assert_eq!(p.json(&["report"])["tasks"][0]["delivery"], "pending");
}

#[test]
fn engineering_invalid_declarations_have_no_side_effects() {
    let p = repo();
    for spec in [
        "",
        "commands=[]",
        "commands=['true; false']",
        "commands=['   ']",
    ] {
        fs::write(p.0.path().join("noxlet.toml"),format!("[workflows.dev]\nsteps=['developer','reviewer']\nmax_rework=1\n[workflows.dev.checks]\n{spec}")).unwrap();
        failure(
            p.command(&["backlog", "add", "test", "--workflow", "dev"])
                .output()
                .unwrap(),
            "invalid_workflow",
        );
    }
    assert_eq!(p.json(&["backlog"])["tasks"], serde_json::json!([]));
}

#[test]
fn engineering_stop_interrupts_check_without_publishing() {
    let p = repo();
    fs::write(p.0.path().join("noxlet.toml"),"[workflows.dev]\nsteps=['developer','reviewer']\nmax_rework=0\n[workflows.dev.checks]\ncommands=['sleep 60']").unwrap();
    p.json(&["backlog", "add", "NORMAL", "--workflow", "dev"]);
    start(&p, false);
    p.until(&["worker", "list"], |s| s["workers"][0]["role"] == "check");
    p.json(&["stop"]);
    assert_eq!(p.json(&["status"])["tasks"]["interrupted"], 1);
    assert!(git(&p, &["branch", "--list", "noxlet/*"]).is_empty());
}

#[test]
fn engineering_detects_a_check_that_changes_source_before_the_next_check() {
    let p = repo();
    fs::write(p.0.path().join("noxlet.toml"),"[workflows.dev]\nsteps=['developer','reviewer']\nmax_rework=0\n[workflows.dev.checks]\ncommands=['rm slot.py','touch ran-second']").unwrap();
    p.json(&["backlog", "add", "NORMAL", "--workflow", "dev"]);
    start(&p, false);
    p.until(&["status"], |s| s["tasks"]["failed"] == 1);
    let r = p.json(&["report"]);
    let task = &r["tasks"][0];
    assert_eq!(task["error"], "workspace_conflict");
    assert!(
        !std::path::Path::new(task["worktree"].as_str().unwrap())
            .join("ran-second")
            .exists()
    );
}

#[test]
fn engineering_uses_restricted_developer_policy() {
    let p = repo();
    p.json(&["backlog", "add", "GUARDED", "--workflow", "development"]);
    start(&p, false);
    let b = p.until(&["backlog"], |b| {
        matches!(b["tasks"][0]["state"].as_str(), Some("failed" | "done"))
    });
    assert_eq!(b["tasks"][0]["state"], "done", "{b}");
}
