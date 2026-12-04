//! `cos-gates`: this repo's gates, run on the author's machine.
//!
//! Each step is a `gate-*` Task target, run in its own process group under one
//! deadline. A step's result is a receipt in the git directory, keyed by the
//! tree it ran on and holding the tool versions it ran with, so a rerun
//! resumes at the first step without a matching pass. The verdict is one JSON
//! line in the git note `refs/notes/cos-gates` on the gated tree, merged with
//! the remote's notes and pushed. A tree, not a commit: rebasing onto an
//! unchanged base keeps it, so the pass names the merged commit only when the
//! head was gated on top of current `main`.
//!
//! Exit codes: 0 pass, 1 fail, 2 not gated or steps pending, 3 could not run.
//! Runs on macOS (process exit is read with `waitid(WNOWAIT)`).

use std::collections::BTreeMap;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitCode, ExitStatus, Output, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const STEPS: &[&str] = &[
    "gate-lint",
    "gate-suite",
    "gate-pages",
    "gate-roles",
    "gate-skills",
    "demo-check",
];
const NOTES: &str = "refs/notes/cos-gates";
const FETCHED: &str = "refs/notes/cos-gates-fetched";
const STEP_DEADLINE: Duration = Duration::from_secs(300);
const GIT_DEADLINE: Duration = Duration::from_secs(30);
/// One budget for every network call of a publish or a verdict, retries included.
const NET_BUDGET: Duration = Duration::from_secs(120);

const PASS: u8 = 0;
const FAIL: u8 = 1;
const NONE: u8 = 2;
const ERROR: u8 = 3;

type R<T> = Result<T, String>;

static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

fn main() -> ExitCode {
    // A signal only sets STOP; whatever is waiting then kills its child's
    // group and reaps it before this process exits.
    for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: the handler only stores to an atomic.
        unsafe {
            libc::signal(
                sig,
                on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t,
            )
        };
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match args.as_slice() {
        ["run"] => run(),
        ["next"] => next(),
        ["step", name] => step(name),
        ["publish"] => publish(),
        ["verdict", rest @ ..] => verdict_args(rest),
        _ => Err(format!(
            "usage: cos-gates run | next | step <{}> | publish | verdict [--tree <rev>] [--offline]",
            STEPS.join("|")
        )),
    };
    match r {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("cos-gates: {e}");
            ExitCode::from(ERROR)
        }
    }
}

/// Every step without a matching pass, in order, stopping at the first
/// failure; then publishes.
fn run() -> R<u8> {
    clean()?;
    let tree = tree("HEAD")?;
    for name in STEPS {
        if passed(&tree, name)? {
            println!("cos-gates: {name}: passed on this tree with these tools already");
            continue;
        }
        if run_step(name)? == FAIL {
            break;
        }
    }
    publish()
}

/// The first step without a matching pass, then a publish. For a caller whose
/// own command time is limited: exits 2 while steps remain.
fn next() -> R<u8> {
    clean()?;
    let tree = tree("HEAD")?;
    for name in STEPS {
        if !passed(&tree, name)? {
            run_step(name)?;
            break;
        }
    }
    publish()
}

fn step(name: &str) -> R<u8> {
    if !STEPS.contains(&name) {
        return Err(format!("no step {name}; steps: {}", STEPS.join(", ")));
    }
    clean()?;
    run_step(name)
}

fn run_step(name: &str) -> R<u8> {
    let before = tree("HEAD")?;
    let sha = git(&["rev-parse", "HEAD"])?;
    let env = fingerprint().clone();
    let task = std::env::var("COS_GATES_TASK").unwrap_or_else(|_| "task".into());
    let deadline = std::env::var("COS_GATES_STEP_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .map(Duration::from_secs)
        .unwrap_or(STEP_DEADLINE);
    println!("cos-gates: {name}: {task} {name}");
    let started = Instant::now();
    let mut group = Group::spawn(
        Command::new(&task)
            .arg(name)
            .env("COS_GATES", "1")
            .stdin(Stdio::null()),
    )
    .map_err(|e| format!("{task} {name}: {e}"))?;
    let (ok, timed_out) = match group.wait_until(started + deadline)? {
        Ended::Exited(status) => (status.success(), false),
        Ended::TimedOut => (false, true),
        Ended::Stopped => return Err(format!("{name} interrupted; nothing recorded")),
    };
    let secs = started.elapsed().as_secs_f64();
    if tree("HEAD")? != before {
        return Err(format!(
            "{name} moved HEAD to another tree; nothing recorded"
        ));
    }
    clean().map_err(|e| format!("{name} left the tree dirty, nothing recorded: {e}"))?;
    let r = json!({
        "step": name,
        "ok": ok,
        "timed_out": timed_out,
        "secs": (secs * 10.0).round() / 10.0,
        "sha": sha,
        "env": env,
        "at": jiff::Timestamp::now().to_string(),
    });
    let path = receipts(&before)?.join(format!("{name}.json"));
    std::fs::write(&path, r.to_string()).map_err(|e| format!("{}: {e}", path.display()))?;
    let word = match (ok, timed_out) {
        (true, _) => "pass",
        (false, true) => "FAIL (killed at the deadline)",
        (false, false) => "FAIL",
    };
    println!("cos-gates: {name}: {word} in {secs:.1}s");
    Ok(if ok { PASS } else { FAIL })
}

/// Publishes a fail as soon as one step failed on this tree with these tools,
/// a pass once every step passed, and nothing while neither holds.
fn publish() -> R<u8> {
    clean()?;
    let tree = tree("HEAD")?;
    let sha = git(&["rev-parse", "HEAD"])?;
    let mut steps = Vec::new();
    let mut pending = Vec::new();
    for name in STEPS {
        match receipt(&tree, name)? {
            Some(r) if r["env"] == *fingerprint() => steps.push(r),
            _ => pending.push(*name),
        }
    }
    let failed = steps.iter().any(|r| r["ok"] != true);
    if !failed && !pending.is_empty() {
        println!("cos-gates: pending: {}", pending.join(", "));
        return Ok(NONE);
    }
    let verdict = if failed { "fail" } else { "pass" };
    let line = json!({
        "verdict": verdict,
        "tree": tree,
        "sha": sha,
        "host": host(),
        "at": jiff::Timestamp::now().to_string(),
        "env": fingerprint(),
        "steps": steps,
    })
    .to_string();
    let end = Instant::now() + NET_BUDGET;
    fetch_notes(end)?;
    git(&["notes", "--ref", NOTES, "append", "-m", &line, &tree])?;
    if push_notes(end).is_err() {
        fetch_notes(end)?;
        push_notes(end).map_err(|e| {
            format!("{e}; the note is kept in this clone, `cos-gates publish` pushes it again")
        })?;
    }
    println!("{line}");
    Ok(if failed { FAIL } else { PASS })
}

fn verdict_args(args: &[&str]) -> R<u8> {
    let mut rev = "HEAD";
    let mut offline = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match *a {
            "--tree" => rev = it.next().ok_or("--tree needs a revision")?,
            "--offline" => offline = true,
            other => return Err(format!("verdict: unknown argument {other}")),
        }
    }
    verdict(rev, offline)
}

/// A pass only when every host's latest line for the tree is a pass, so one
/// machine's clock cannot order another machine's result.
fn verdict(rev: &str, offline: bool) -> R<u8> {
    let tree = tree(rev)?;
    if !offline {
        fetch_notes(Instant::now() + NET_BUDGET)
            .map_err(|e| format!("{e}; `verdict --offline` reads this clone's notes only"))?;
    }
    let Ok(note) = git(&["notes", "--ref", NOTES, "show", &tree]) else {
        println!("cos-gates: tree {tree} was never gated");
        return Ok(NONE);
    };
    let mut latest: BTreeMap<String, (jiff::Timestamp, Value)> = BTreeMap::new();
    for line in note.lines().filter(|l| !l.trim().is_empty()) {
        let v: Value = serde_json::from_str(line).map_err(|e| {
            format!("the note on tree {tree} holds a line that is not JSON ({e}): {line}")
        })?;
        let at = v["at"]
            .as_str()
            .and_then(|s| s.parse::<jiff::Timestamp>().ok())
            .ok_or_else(|| {
                format!("the note on tree {tree} holds a line without a time: {line}")
            })?;
        let host = v["host"].as_str().unwrap_or("unknown").to_string();
        if latest.get(&host).is_none_or(|(seen, _)| at > *seen) {
            latest.insert(host, (at, v));
        }
    }
    if latest.is_empty() {
        return Err(format!("the note on tree {tree} holds no verdict line"));
    }
    let mut all_pass = true;
    for (_, v) in latest.values() {
        println!("{v}");
        all_pass &= v["verdict"] == "pass";
    }
    Ok(if all_pass { PASS } else { FAIL })
}

/// Merges the remote's notes into this clone's, keeping every line from both.
fn fetch_notes(end: Instant) -> R<()> {
    let remote = remote();
    let listed = bounded(Command::new("git").args(["ls-remote", &remote, NOTES]), end)?;
    if !listed.status.success() {
        return Err(format!(
            "git ls-remote {remote}: {}",
            String::from_utf8_lossy(&listed.stderr).trim()
        ));
    }
    if listed.stdout.is_empty() {
        return Ok(());
    }
    let refspec = format!("+{NOTES}:{FETCHED}");
    let fetched = bounded(
        Command::new("git").args(["fetch", "--quiet", &remote, &refspec]),
        end,
    )?;
    if !fetched.status.success() {
        return Err(format!(
            "git fetch {remote} {NOTES}: {}",
            String::from_utf8_lossy(&fetched.stderr).trim()
        ));
    }
    if git(&["rev-parse", "--verify", "--quiet", NOTES]).is_ok() {
        git(&[
            "notes",
            "--ref",
            NOTES,
            "merge",
            "--quiet",
            "-s",
            "cat_sort_uniq",
            FETCHED,
        ])?;
    } else {
        git(&["update-ref", NOTES, FETCHED])?;
    }
    Ok(())
}

fn push_notes(end: Instant) -> R<()> {
    let remote = remote();
    let out = bounded(
        Command::new("git").args(["push", "--quiet", &remote, NOTES]),
        end,
    )?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "git push {remote} {NOTES}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Refuses tracked changes and untracked files that are not ignored, whatever
/// `status.showUntrackedFiles` says: a verdict names a tree, so the files that
/// ran must be that tree.
fn clean() -> R<()> {
    let status = git(&["status", "--porcelain", "--untracked-files=normal"])?;
    if status.is_empty() {
        return Ok(());
    }
    let shown: Vec<&str> = status.lines().take(10).collect();
    Err(format!(
        "the working tree differs from HEAD; commit, move or ignore these first:\n{}",
        shown.join("\n")
    ))
}

/// The tools the steps run with. A receipt counts only under the same set.
fn fingerprint() -> &'static Value {
    static FP: OnceLock<Value> = OnceLock::new();
    FP.get_or_init(|| {
        let version = |prog: &str, args: &[&str]| {
            bounded(Command::new(prog).args(args), Instant::now() + GIT_DEADLINE)
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| {
                    let text = String::from_utf8_lossy(&o.stdout).into_owned();
                    text.lines().next().map(|l| l.trim().to_string())
                })
                .unwrap_or_else(|| "missing".into())
        };
        json!({
            "rustc": version("rustc", &["--version"]),
            "nextest": version("cargo", &["nextest", "--version"]),
            "task": version("task", &["--version"]),
            "python3": version("python3", &["--version"]),
            "allsource-skills": version("allsource-skills", &["--version"]),
            "chrome": std::env::var("COS_E2E_CHROME").unwrap_or_else(|_| "default".into()),
        })
    })
}

fn passed(tree: &str, name: &str) -> R<bool> {
    Ok(receipt(tree, name)?.is_some_and(|r| r["ok"] == true && r["env"] == *fingerprint()))
}

fn tree(rev: &str) -> R<String> {
    git(&["rev-parse", "--verify", &format!("{rev}^{{tree}}")])
}

fn receipts(tree: &str) -> R<PathBuf> {
    let dir = PathBuf::from(git(&["rev-parse", "--git-path", "cos-gates"])?).join(tree);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

fn receipt(tree: &str, name: &str) -> R<Option<Value>> {
    let path = receipts(tree)?.join(format!("{name}.json"));
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn remote() -> String {
    std::env::var("COS_GATES_REMOTE").unwrap_or_else(|_| "origin".into())
}

fn host() -> String {
    bounded(&mut Command::new("hostname"), Instant::now() + GIT_DEADLINE)
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn git(args: &[&str]) -> R<String> {
    let out = bounded(
        Command::new("git").args(args),
        Instant::now() + GIT_DEADLINE,
    )?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Runs `cmd` in its own process group to completion, or kills the group and
/// reaps it at `end` or on a signal. Its output is drained on threads and
/// collected by `end` too.
fn bounded(cmd: &mut Command, end: Instant) -> R<Output> {
    let what = format!("{cmd:?}");
    let mut group = Group::spawn(
        cmd.env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )
    .map_err(|e| format!("{what}: {e}"))?;
    let (tx, rx) = mpsc::channel();
    let pipes: [(usize, Box<dyn Read + Send>); 2] = [
        (0, Box::new(group.0.stdout.take().expect("piped stdout"))),
        (1, Box::new(group.0.stderr.take().expect("piped stderr"))),
    ];
    for (i, mut pipe) in pipes {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = pipe.read_to_end(&mut buf);
            let _ = tx.send((i, buf));
        });
    }
    drop(tx);
    let status = match group.wait_until(end)? {
        Ended::Exited(status) => status,
        Ended::TimedOut => return Err(format!("{what}: no answer by its deadline")),
        Ended::Stopped => return Err(format!("{what}: interrupted")),
    };
    let mut out = [Vec::new(), Vec::new()];
    for _ in 0..2 {
        let left = end
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(200));
        let (i, buf) = rx
            .recv_timeout(left)
            .map_err(|_| format!("{what}: its output was still open at the deadline"))?;
        out[i] = buf;
    }
    let [stdout, stderr] = out;
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

enum Ended {
    Exited(ExitStatus),
    TimedOut,
    Stopped,
}

/// A child that leads its own process group, so the whole group is killed.
struct Group(Child);

impl Group {
    fn spawn(cmd: &mut Command) -> std::io::Result<Group> {
        cmd.process_group(0).spawn().map(Group)
    }

    fn kill_group(&self) {
        // SAFETY: plain syscall; the leader is unreaped here, so its pid (the
        // group id) cannot have been reused.
        unsafe { libc::kill(-(self.0.id() as libc::pid_t), libc::SIGKILL) };
    }

    /// Waits for the leader, then kills what is left of its group before
    /// reaping it. At `end` or on a signal, kills the group first.
    fn wait_until(&mut self, end: Instant) -> R<Ended> {
        loop {
            match self.exited() {
                Some(true) => {
                    self.kill_group();
                    let status = self.0.wait().map_err(|e| e.to_string())?;
                    return Ok(Ended::Exited(status));
                }
                Some(false) => {}
                None => {
                    if let Some(status) = self.0.try_wait().map_err(|e| e.to_string())? {
                        return Ok(Ended::Exited(status));
                    }
                }
            }
            let stop = STOP.load(Ordering::SeqCst);
            if stop || Instant::now() >= end {
                self.kill_group();
                let _ = self.0.wait();
                return Ok(if stop {
                    Ended::Stopped
                } else {
                    Ended::TimedOut
                });
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Whether the leader has exited, without reaping it; `None` when `waitid`
    /// itself failed.
    fn exited(&self) -> Option<bool> {
        // SAFETY: zeroed siginfo_t is a valid out-parameter for waitid.
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        let r = unsafe {
            libc::waitid(
                libc::P_PID,
                self.0.id() as libc::id_t,
                &mut info,
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        (r == 0).then_some(info.si_pid != 0)
    }
}
