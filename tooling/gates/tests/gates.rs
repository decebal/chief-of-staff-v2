//! `cos-gates` against a scratch clone with a bare remote and a stand-in
//! `task` (`tests/fixtures/fake-task.sh`).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_cos-gates");
const STEPS: [&str; 6] = [
    "gate-lint",
    "gate-suite",
    "gate-pages",
    "gate-roles",
    "gate-skills",
    "demo-check",
];

struct Scratch {
    root: PathBuf,
    clone: PathBuf,
    remote: PathBuf,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .envs(identity())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn identity() -> [(&'static str, &'static str); 5] {
    [
        ("GIT_AUTHOR_NAME", "t"),
        ("GIT_AUTHOR_EMAIL", "t@t"),
        ("GIT_COMMITTER_NAME", "t"),
        ("GIT_COMMITTER_EMAIL", "t@t"),
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ]
}

fn scratch(name: &str) -> Scratch {
    let root = std::env::temp_dir().join(format!("cos-gates-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let remote = root.join("remote.git");
    let clone = root.join("clone");
    git(&root, &["init", "-q", "--bare", "-b", "main", "remote.git"]);
    git(&root, &["clone", "-q", "remote.git", "clone"]);
    std::fs::write(clone.join("a.txt"), "a\n").unwrap();
    git(&clone, &["add", "a.txt"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    git(&clone, &["push", "-q", "origin", "HEAD:main"]);
    std::fs::create_dir_all(root.join("task")).unwrap();
    Scratch {
        root,
        clone,
        remote,
    }
}

fn command(s: &Scratch, args: &[&str]) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.current_dir(&s.clone)
        .args(args)
        .env(
            "COS_GATES_TASK",
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-task.sh"),
        )
        .env("FAKE_TASK_DIR", s.root.join("task"))
        .env_remove("COS_E2E_CHROME")
        .envs(identity());
    cmd
}

fn gates(s: &Scratch, args: &[&str]) -> Output {
    command(s, args).output().unwrap()
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("exited")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn calls(s: &Scratch) -> Vec<String> {
    std::fs::read_to_string(s.root.join("task/calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

fn tree(s: &Scratch) -> String {
    git(&s.clone, &["rev-parse", "HEAD^{tree}"])
}

fn remote_note(s: &Scratch, tree: &str) -> String {
    git(
        &s.remote,
        &["notes", "--ref", "refs/notes/cos-gates", "show", tree],
    )
}

#[test]
fn a_passing_run_publishes_a_pass_on_the_tree_to_the_remote() {
    let s = scratch("pass");
    let out = gates(&s, &["run"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(calls(&s), STEPS);
    assert_eq!(
        std::fs::read_to_string(s.root.join("task/cos_gates"))
            .unwrap()
            .trim(),
        "1",
        "every step sees COS_GATES"
    );

    let tree = tree(&s);
    let note: serde_json::Value = serde_json::from_str(&remote_note(&s, &tree)).unwrap();
    assert_eq!(note["verdict"], "pass");
    assert_eq!(note["tree"], tree.as_str());
    assert_eq!(note["steps"].as_array().unwrap().len(), STEPS.len());
    assert!(note["env"]["rustc"].is_string(), "{note}");
    assert_eq!(code(&gates(&s, &["verdict"])), 0);
}

#[test]
fn a_failing_step_stops_the_run_and_publishes_a_fail() {
    let s = scratch("fail");
    std::fs::write(s.root.join("task/fail-gate-pages"), "").unwrap();
    let out = gates(&s, &["run"]);
    assert_eq!(code(&out), 1, "{}", stderr(&out));
    assert_eq!(calls(&s), ["gate-lint", "gate-suite", "gate-pages"]);

    assert!(remote_note(&s, &tree(&s)).contains(r#""verdict":"fail""#));
    assert_eq!(code(&gates(&s, &["verdict"])), 1);
}

#[test]
fn a_rerun_resumes_at_the_step_that_failed() {
    let s = scratch("resume");
    std::fs::write(s.root.join("task/fail-gate-pages"), "").unwrap();
    assert_eq!(code(&gates(&s, &["run"])), 1);
    std::fs::remove_file(s.root.join("task/fail-gate-pages")).unwrap();

    assert_eq!(code(&gates(&s, &["run"])), 0);
    assert_eq!(
        calls(&s),
        [
            "gate-lint",
            "gate-suite",
            "gate-pages",
            "gate-pages",
            "gate-roles",
            "gate-skills",
            "demo-check"
        ]
    );
    assert_eq!(code(&gates(&s, &["verdict"])), 0, "the later pass wins");
}

#[test]
fn a_receipt_from_other_tools_does_not_count() {
    let s = scratch("env");
    assert_eq!(code(&gates(&s, &["run"])), 0);
    let out = command(&s, &["run"])
        .env("COS_E2E_CHROME", "/elsewhere/chrome")
        .output()
        .unwrap();
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(calls(&s).len(), STEPS.len() * 2, "every step ran again");
}

#[test]
fn next_runs_one_step_and_says_what_is_pending() {
    let s = scratch("next");
    let out = gates(&s, &["next"]);
    assert_eq!(code(&out), 2, "{}", stderr(&out));
    assert_eq!(calls(&s), ["gate-lint"]);
    assert!(stdout(&out).contains("pending: gate-suite"));
    for _ in 1..STEPS.len() - 1 {
        assert_eq!(code(&gates(&s, &["next"])), 2);
    }
    assert_eq!(code(&gates(&s, &["next"])), 0, "the last step publishes");
    assert_eq!(calls(&s), STEPS);
}

#[test]
fn a_step_past_its_deadline_is_a_fail_and_its_whole_group_is_killed() {
    let s = scratch("deadline");
    std::fs::write(s.root.join("task/hang-gate-lint"), "").unwrap();
    // To a file, not a pipe: a surviving grandchild would hold a pipe open
    // and make the wait outlast its own `sleep`.
    let log = s.root.join("step.log");
    let status = command(&s, &["step", "gate-lint"])
        .env("COS_GATES_STEP_SECS", "1")
        .stdout(std::fs::File::create(&log).unwrap())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(1));
    assert!(
        std::fs::read_to_string(&log)
            .unwrap()
            .contains("killed at the deadline")
    );

    let pid = std::fs::read_to_string(s.root.join("task/grandchild.pid")).unwrap();
    let pid = pid.trim();
    // `kill -0` still succeeds while the killed grandchild waits to be reaped.
    let gone = (0..100).any(|_| {
        let alive = Command::new("kill")
            .args(["-0", pid])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success();
        if alive {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        !alive
    });
    assert!(gone, "the step's grandchild {pid} outlived the deadline");
}

#[test]
fn an_untracked_file_refuses_the_run_and_publishes_nothing() {
    let s = scratch("dirty");
    git(&s.clone, &["config", "status.showUntrackedFiles", "no"]);
    std::fs::write(s.clone.join("stray.txt"), "x").unwrap();
    let out = gates(&s, &["run"]);
    assert_eq!(code(&out), 3);
    assert!(stderr(&out).contains("stray.txt"), "{}", stderr(&out));
    assert!(calls(&s).is_empty());
    assert_eq!(code(&gates(&s, &["verdict"])), 2);
}

#[test]
fn publish_with_steps_pending_publishes_nothing() {
    let s = scratch("pending");
    assert_eq!(code(&gates(&s, &["step", "gate-lint"])), 0);
    let out = gates(&s, &["publish"]);
    assert_eq!(code(&out), 2);
    assert!(stdout(&out).contains("gate-suite, gate-pages"));
    assert_eq!(code(&gates(&s, &["verdict"])), 2);
}

#[test]
fn a_rebased_commit_with_the_same_tree_reads_the_pass() {
    let s = scratch("rebased");
    assert_eq!(code(&gates(&s, &["run"])), 0);
    let tree = tree(&s);
    let other = git(
        &s.clone,
        &["commit-tree", &tree, "-m", "same tree, new sha"],
    );
    assert_eq!(code(&gates(&s, &["verdict", "--tree", &other])), 0);
}

#[test]
fn a_second_clone_reads_the_verdict_from_the_remote() {
    let s = scratch("second");
    assert_eq!(code(&gates(&s, &["run"])), 0);
    git(&s.root, &["clone", "-q", "remote.git", "other"]);
    let out = Command::new(BIN)
        .current_dir(s.root.join("other"))
        .args(["verdict"])
        .envs(identity())
        .output()
        .unwrap();
    assert_eq!(code(&out), 0, "{}", stderr(&out));
}

#[test]
fn another_hosts_fail_is_not_hidden_by_this_hosts_later_clock() {
    let s = scratch("hosts");
    assert_eq!(code(&gates(&s, &["run"])), 0);
    let tree = tree(&s);
    let fail = format!(
        r#"{{"verdict":"fail","tree":"{tree}","host":"other-host","at":"2000-01-01T00:00:00Z","steps":[]}}"#
    );
    git(
        &s.clone,
        &[
            "notes",
            "--ref",
            "refs/notes/cos-gates",
            "append",
            "-m",
            &fail,
            &tree,
        ],
    );
    git(&s.clone, &["push", "-q", "origin", "refs/notes/cos-gates"]);
    let out = gates(&s, &["verdict"]);
    assert_eq!(code(&out), 1, "{}", stdout(&out));
    assert!(stdout(&out).contains("other-host"));
}

#[test]
fn an_unreachable_remote_is_an_error_unless_offline_is_asked_for() {
    let s = scratch("offline");
    assert_eq!(code(&gates(&s, &["run"])), 0);
    git(
        &s.clone,
        &["remote", "set-url", "origin", "/nonexistent/remote.git"],
    );
    let out = gates(&s, &["verdict"]);
    assert_eq!(code(&out), 3, "a stale local pass is never the answer");
    assert!(stderr(&out).contains("--offline"));
    assert_eq!(code(&gates(&s, &["verdict", "--offline"])), 0);
}

#[test]
fn an_unknown_step_is_refused() {
    let s = scratch("unknown");
    assert_eq!(code(&gates(&s, &["step", "deploy"])), 3);
    assert!(calls(&s).is_empty());
}
