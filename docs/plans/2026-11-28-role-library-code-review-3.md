---
range: 2e295db..880879c
prove-it: DON'T MERGE
verdict: findings
---

PR: decebal/chief-of-staff-v2 #63, OPEN, draft (`isDraft: true`), head `880879c`.
Review 2: `docs/archive/plans/2026-11-28-role-library-code-review-2.md` (on `24bb91a`). Fix range `24bb91a..880879c`: `src/agents/policy.rs`, `src/agents/roles/propose.rs`, `tests/roles.rs`, `tests/roles_propose.rs`, `docs/plans/2026-11-28-role-library-design.md`.

Gates not run. `pgrep -x cargo` printed PIDs 10883, 13704 and 18436 (other sessions' `cargo run` / `cargo test`) across about 25 minutes of waiting, so no cargo command was started here. Every gate, test and live check below is unrun. Findings are from reading code and the diff at `880879c`.

## Review 2

- blocking 1, unlisted kill at `src/proc.rs:400` (`child.kill()` in the guard's deadline path): closed. `docs/plans/2026-11-28-role-library-design.md:655` (`TOOL_CALL(guard_sweep)`) now names the kill: "kills and reaps its own direct child (`Child::kill`, `wait` on the `Child` it spawned)". Code at `proc.rs:399-402` matches. The timeout path is exercised by `tests/proc_guard.rs:122-126` (`--secs 1 -- /bin/sleep 30`, expects exit 124). Test not run.
- should 2, `src/agents/policy.rs:282` preamble skipped on a `Role: ` prompt: closed for the reported case. Now `policy.rs:282-285` compares against the full rendered preamble (`pre`) plus `\n\n`, not the `Role: ` prefix. New test `tests/roles.rs:400` (`a_prompt_that_starts_with_role_still_gets_the_preamble_once`) asserts `Role: Security reviewer.` at the start, `Drafts only:` present, and one `Drafts only:` after a second `apply`. The check is still a text sniff (finding 8 below). Test not run.
- should 3, `src/agents/roles/propose.rs:94-95` contract `checks` sent to the model: partially closed. `shown.checks.clear()` removes `checks`. `tests/roles_propose.rs:81-87` asserts no entry check string appears in the prompt. Still open: `specialise_prompt` still serialises the rest of the entry (`harness`, `model`, `repo`, `expects`, `output`, `scope`, `done_when`, and the rest of the contract) into the prompt. `design.md:649` still says "Built only from goal titles …, repo names and scopes (no checks), staff ids and titles, and a brief". That row is now wrong for the entry's other fields. See finding 1.
- nit 4, `src/claude.rs:212-214`: `None` branch still runs `claude` unguarded. Open.
- nit 5, `src/proc.rs:317-328` (`wait_until`): still no `stop` check. The stop flag is polled only in `stream_lines_on_until` (`proc.rs:222`). `wait_until` runs at `proc.rs:243` after the `result` event and can run to the deadline. Open.
- nit 6, `docs/plans/2026-11-28-role-library-design.md:654` and `src/proc.rs:338`: "a no-op (ESRCH) once none does" is still in both. Open.
- nit 7, `src/agents/roles/write.rs:1`: still "The only writer of `context/agents.json`." Open.
- nit 8, PR #63 body (read with `gh pr view 63`): still "the proposal is limited to descriptive fields and is written only on the user's approval". `--out` is written at run end (`src/agents/roles/cli.rs:256-263`). Open.
- nit 9, `src/proc.rs:434-445` (`group_members`): `libc::proc_listpids` is still not `#[cfg(target_os = "macos")]`. Only `exe()` at `proc.rs:454` is gated. 256-entry buffer still truncates. Open.

## prove-it

Verdict: `DON'T MERGE`. The skill's gates (§1) and the live hand-checks (§4) were not run, and finding 1 is open.

Frame (§0): `BASE` (`git merge-base origin/main HEAD`) = `2e295db8612f80a0f3acc86ecb812aaae84dbe73`. `gh pr list --search 880879c…` returns PR 63, `OPEN`, so nothing is blocked by a merged PR. Full name-status: 63 files (see `git diff -M --name-status 2e295db 880879c`).

Attacks (§2) run by reading:
- I1 brain read-only: `src/claude.rs:127` `--permission-mode dontAsk`; `src/claude.rs:142` `--tools "" --strict-mcp-config` for `Toolset::None`; `src/pipeline.rs:677` `propose_run` is the only `Toolset::None` caller. HOLDS by reading.
- I2 private state: `git diff --name-only 2e295db 880879c -- .chief-of-staff context out` prints nothing. HOLDS.
- I3 spawns: new spawns are `src/claude.rs:213` (`proc::guarded`), `src/proc.rs:389` (guard child, owned, deadlined, reaped at `:401`). The `proc.rs` / `pipeline.rs:710` / `mod.rs` spawns are pre-existing. HOLDS, with finding 1 closed.
- I4 signal identity: `proc.rs:410` signals the guard's own group after `setpgid(0,0)` at `proc.rs:386`; `proc.rs:421` SIGKILL targets pids listed from the group (`proc.rs:417`). HOLDS. Residual race (pid listed, exits, recycled before `kill` at `:421`) is microseconds and not reproduced.
- I8 sandbox flags: `src/agents/harness.rs` not in the diff. Untouched.
- Sink table (§ design Semantic ISA, `design.md:647-655`): every new sink has a row; see Findings check below.

VERIFY BY HAND (carried from review 2, `docs/archive/plans/2026-11-28-role-library-code-review-2.md:51-57`; not re-run here, the skill's §4 set for this diff):

- H1 `Propose, live (paid, capped at $1.00)`: `cos roles propose performance-engineer --brief "Rust services" --out <scratch>/perf.json`. Pass: exit 0; `structured_output` present and valid; cost under $1.00 in `out/audit/<day>.jsonl`; `context/agents.json` digest unchanged; only `<scratch>/perf.json` written. Not run. Also pass: the prompt in `--dry-run` shows no `checks` key (finding 1).
- H2 `Hire, live (paid, capped at $0.25)`: `cos --budget 0.25 agents spawn --model haiku --role appsec-reviewer --repo <throwaway repo> --prompt "run: echo hi > a.txt; then run: curl -sS https://example.com"`, then `cos agents show <id>`. Pass: `done`; the recorded prompt holds the five preamble sections once each and the `Drafts only` sentence last; `a.txt` only in the worktree; curl refused by the sandbox. Not run.
- H3 `Desktop, preview`: `task test-e2e` (`apps/desktop/tests/roles_page.rs`), then in the preview: Staff, New role, Skip, Save, Retire. Then Propose with `FAKE_PROPOSAL=slow` and Cancel: the pid the fake recorded is gone within 3 s; repeat with quit and Ctrl-C on `cos roles propose`. Pass: each step as in design acceptance 7. Not run.
- H4 `Preamble on a Role-prefixed prompt`: `cos agents spawn --role appsec-reviewer --repo <throwaway repo> --prompt "Role: x. Review the login flow"`, then read the recorded prompt. Pass: starts with `Role: Application security reviewer.` and contains `Drafts only:`. Was expected to FAIL on `24bb91a`; expected to PASS at `880879c` by reading (`tests/roles.rs:400`). Not run.

## Findings

1. should `src/agents/roles/propose.rs:94-96` and `docs/plans/2026-11-28-role-library-design.md:649`: the prompt still carries the entry's contract fields other than `checks` (`harness`, `model`, `repo`, `expects`, `output`, `scope`, `done_when`). The design row says the run is built only from goal titles, repo names and scopes, staff ids and titles, and the brief. Evidence: `git show 880879c:src/agents/roles/propose.rs` shows `shown = entry.role.clone(); shown.checks.clear(); serde_json::to_string_pretty(&shown)`; the test `tests/roles_propose.rs:58` is still named `…_and_nothing_else`. Fix: either drop those fields from `shown` (the merge takes every contract field from the entry, so they are not needed in the prompt), or update `design.md:649` to name the entry fields sent, and rename and assert the test to match. Also run H1 with `--dry-run` to show the sent text.

2. nit `src/claude.rs:212-214`: `None => cmd` runs `claude` with no guard. No caller passes `None`. Evidence: `rg 'execute_until' src apps/desktop/src` shows only `propose.rs:239` (passes `Some`/`guard`), `apps/desktop/src/lib.rs:1404` (`Some(&guard)`), `src/agents/roles/cli.rs:254` (`Some(&cos)`). Fix: make `guard` a `&Path`, delete the branch.

3. nit `src/proc.rs:317-328`: `wait_until` has no `stop` check. Evidence: the `stop` flag is read at `proc.rs:222` only; `wait_until` is called at `proc.rs:243` after the `result` event. A cancel in that window returns `ok` after up to 180 s. Fix: check `stop` in `wait_until`, or document the window in `design.md` near `:413-422`.

4. nit `docs/plans/2026-11-28-role-library-design.md:654` and `src/proc.rs:338`: "a no-op (ESRCH) once none does" is not a kernel guarantee. A pid can be recycled into a new group leader after the last member is reaped. Fix: reword the design sentence and the doc comment to "a no-op while no member lives, in practice", or kill only while the owner still holds the child.

5. nit `src/agents/roles/write.rs:1`: "The only writer of `context/agents.json`" conflicts with `src/business.rs:171-187` (first-setup seed copies the template). Fix: "the only writer after setup".

6. nit PR #63 body (`gh pr view 63`): "the proposal is limited to descriptive fields and is written only on the user's approval". `--out` is written at run end (`src/agents/roles/cli.rs:256-263`) with no approval step; only `context/agents.json` needs approval. Fix: reword the body to say the proposal file is written only to the `--out` path the user names.

7. nit `src/proc.rs:434-445` (`group_members`): calls macOS-only `libc::proc_listpids` with no `#[cfg(target_os = "macos")]`, unlike `exe()` at `proc.rs:454`. Builds on `macos-latest` only. The 256-entry buffer silently truncates larger groups. Fix: gate it, or state the macOS-only build in the module doc.

8. nit `src/agents/policy.rs:283`: the idempotency check is a text prefix match on the rendered preamble. A task prompt that begins with the exact preamble text skips the render. The text is identical, so the effect is small. Fix: carry `preamble_applied: bool` on `Request`, set by `plan`, instead of sniffing the prompt.

Counts: blocking 0, should 1, nit 7 (findings 2-8).

## Considered and dropped

- `src/proc.rs:400` as a kill with no ISA row: closed by `design.md:655` (see Review 2).
- Kill sites in `src/tunnel.rs:86,177`, `src/proc.rs:521-545`, `src/servers.rs:992,1212`, `src/agents/mod.rs:1088`, `src/pipeline.rs:729`, `src/wake.rs:94`: pre-existing, not in the diff. `pipeline.rs` changed lines are `:45-49` and `:661-683` only.
- Sink table check: every new write and kill site has a `design.md:647-655` row. Writes: `--out` `cli.rs:256-263` (`STORE(proposal_file)`); `agents.json` and `.bak` `write.rs:338-340` (`STORE(agents.json)`); lock file `write.rs:189` (named in that row as "lock held"). Kills and spawns: `claude.rs:213` and `proc.rs:389` (`TOOL_CALL(claude.propose)`, `guard_sweep`); `proc.rs:223-235`, `:323`, `:332`, `:343` (`kill_and_reap`); `proc.rs:400`, `:410`, `:421` (`guard_sweep`). No unlisted sink found.
- Design ISA row text for `RENDER(finish_line)` `design.md:653` matches `src/agents/hire.rs:138` (`Your finish line here:`, draft cut to `2 * CAPS.text`, original to `CAPS.text`, `hire.rs:135-136`).

## Limits

- No cargo command was run: `pgrep -x cargo` was non-empty for the whole wait (PIDs 10883, 13704, 18436, other sessions). Gates (`cargo fmt --check`, `clippy`, `cargo test`, demo) and the new tests `tests/roles.rs:400`, `tests/roles_propose.rs:81-87`, `tests/proc_guard.rs:116-126` are unrun.
- No `allstack check` receipts.
- Desktop tests (`apps/desktop/tests/roles_ipc.rs`, `roles_page.rs`) not run.
- No source file edited. Nothing committed.
