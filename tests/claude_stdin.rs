//! A prompt past macOS's 1 MiB `ARG_MAX` reaches `claude` whole, through
//! `cos proc-guard`. The model is `tests/fixtures/fake-claude-proposal.sh`.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use cos::claude::{self, Run, Toolset};

const FAKE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/fake-claude-proposal.sh"
);
const COS: &str = env!("CARGO_BIN_EXE_cos");
const INSTALL: &str = env!("CARGO_MANIFEST_DIR");

fn scratch() -> PathBuf {
    let d = std::env::temp_dir().join(format!("cos-claude-stdin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.canonicalize().unwrap()
}

#[test]
fn a_prompt_larger_than_arg_max_is_piped_whole() {
    let home = scratch();
    // SAFETY: the only test in this binary.
    unsafe {
        std::env::set_var("FAKE_PROPOSAL", "ok");
        std::env::set_var("FAKE_PID_DIR", &home);
    }
    let prompt = format!("{}END", "state line\n".repeat(300_000));
    assert!(prompt.len() > 3 * 1024 * 1024);
    let run = Run {
        agent: "recruiter",
        model: "haiku",
        prompt: prompt.clone(),
        json_schema: None,
        max_budget_usd: 0.1,
        tools: Toolset::None,
        deadline: Duration::from_secs(60),
        denied: Vec::new(),
    };

    let args: Vec<String> = claude::command_with(Path::new(FAKE), Path::new(INSTALL), &run)
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert!(!args.iter().any(|a| a.contains("END")), "prompt in argv");

    let outcome = claude::execute_until(
        Path::new(FAKE),
        Path::new(INSTALL),
        &home.join("audit.jsonl"),
        &run,
        Path::new(COS),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(!outcome.is_error);
    let sent = std::fs::read_to_string(home.join("prompt")).unwrap();
    assert_eq!(sent.len(), prompt.len());
    assert!(sent == prompt, "prompt arrived altered");
}
