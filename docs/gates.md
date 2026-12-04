# Gates

Every check on this repository runs on the author's machine. No workflow runs
on a pull request or on a push to `main`. The proof that a change passed is a
git note on the tree that was checked, pushed to `origin` where anyone can read
it.

## Why not GitHub Actions

- **No check here can block a merge.** This is a private repository on a free
  plan, so branch protection and rulesets are unavailable. A green CI run only
  ever said "someone would have seen it".
- **CI hid its own failures.** From 2026-11-29 to 2026-12-03 every run on
  `main` failed. `tests/hire_repo_skills.rs` needed `allsource-skills`, which
  CI could not install without a stored credential for a private repository,
  and `cargo test` stopped at that binary so nothing after it ran. When those
  tests came out of CI, the whole suite ran there for the first time and took
  7m01s serially. Both runs on `main` after the merge were cancelled at the
  10-minute job timeout.
- **Each developer has the tools and access the checks need.** The real-tool
  tests and the headless-Chrome tests already ran only on a developer's
  machine. A credential stored in GitHub would stand in for every developer's
  own access.

This follows longhand's ADR-093, ADR-102 and ADR-105: checks run locally, and
the verdict is a git note keyed by tree.

## Running them

```sh
task gates                          # every step without a pass, then publish
task gates -- next                  # one step, then publish; exits 2 while steps remain
task gates -- step gate-suite       # one step, no publish
task gates -- publish               # publish from the receipts already recorded
task gates -- verdict               # the published verdict for HEAD's tree
task gates -- verdict --tree <rev>  # for another revision's tree
task gates -- verdict --offline     # this clone's notes only, when origin is unreachable
```

Each step is a Task target, so the commands live in `Taskfile.yml`. The order
is `STEPS` in `tooling/gates/src/main.rs`:

| Step | Runs |
|---|---|
| `gate-lint` | `cargo fmt --check`, workspace clippy with `-D warnings` |
| `gate-suite` | the suite under cargo-nextest, and `apps/desktop`'s `servers` test (`harness = false`) under `cargo test` |
| `gate-pages` | the Flows page, the kit and the MCP App view in headless Chrome |
| `gate-roles` | the role dialog in headless Chrome, through the preview server and the `cos` binary |
| `gate-skills` | the hires against the real `allsource-skills` |
| `demo-check` | the demo home builds and renders |

`task test` is `gate-lint` and `gate-suite`; `task test-e2e` is `gate-pages`,
`gate-roles` and `gate-skills`.

Needs Task, cargo-nextest (`cargo install cargo-nextest --locked`), Python
3.10+, Google Chrome (or `COS_E2E_CHROME`) and `allsource-skills` on `PATH`.
Every step runs with `COS_GATES=1`, which turns the kit's Python checks from
a skip into a failure when Python 3.10+ is missing.

## Deadlines and processes

- **Each step has one 300-second deadline** and runs in its own process group.
  At the deadline the whole group is killed and reaped, and the step records a
  fail with `"timed_out": true`. Every command inside a step also carries its
  own `timeout 300`, so `task test` run by hand is bounded too.
- **`task gates` runs the steps one after another**, so the whole run has no
  deadline of its own. A caller whose commands are time-limited runs
  `task gates -- next` once per call.
- **SIGINT, SIGTERM or SIGHUP** stops the run: the running step's group is
  killed and reaped and nothing is recorded for it.
- **Network calls** (`ls-remote`, `fetch`, `push`) share one 120-second budget
  per publish or verdict, retries included, and each git call runs in its own
  group, killed at the deadline.

## What a verdict is

- **A receipt per step**, in `<git dir>/cos-gates/<tree>/<step>.json`. It holds
  the result, the time taken, and the versions of rustc, cargo-nextest, Task,
  Python and `allsource-skills` plus `COS_E2E_CHROME`. A receipt counts only
  when those match the current ones, so a pass recorded under other tools runs
  again. A failed rerun replaces the step's earlier receipt.
- **The tree must be HEAD's.** `cos-gates` refuses to start, to record or to
  publish while there are tracked changes or untracked files that are not
  ignored (whatever `status.showUntrackedFiles` says), and records nothing for
  a step that moved HEAD or left the tree dirty. Ignored files are not checked.
- **A fail publishes at once**, with the steps that never ran left out. A pass
  publishes only when every step has a passing receipt; with steps pending and
  none failed, nothing is published (exit 2).
- **One JSON line per verdict** (`verdict`, `tree`, `sha`, `host`, `at`,
  `env`, `steps`), appended to the note on the tree in `refs/notes/cos-gates`.
  Before appending, the remote's notes are fetched and merged with
  `cat_sort_uniq`, so two machines publishing at once keep each other's lines.
  If the push fails the note stays in the clone and `task gates -- publish`
  pushes it again.
- **A pass needs every host's latest line to be a pass.** Lines are compared
  by `at` only within one host, so one machine's clock cannot outrank another
  machine's result.
- **`verdict` fails (exit 3) when origin cannot be read**, rather than answer
  from a stale local note; `--offline` asks for the local note explicitly.
- **Keyed by tree, not commit.** A rebase merge keeps the tree only when the
  head was already on top of current `main`. Rebase onto `origin/main` before
  the final `task gates`, and `verdict --tree origin/main` finds the pass after
  the merge. If `main` moved in between, the merged tree was never gated.
- **A verdict is a claim by whoever pushed it.** Anyone with write access can
  push a note, as anyone with write access can merge. The `host` field says
  which machine ran the checks.

Exit codes: 0 pass, 1 fail, 2 not gated or steps pending, 3 could not run.

## Before marking a pull request ready

Rebase onto `origin/main`, run `task gates` on the head you will merge, and
paste the line it prints into the pull request's test plan. A reviewer checks
it with `task gates -- verdict --tree <head>`.

## Not covered

- **Nothing re-checks `main` after a merge.** Two pull requests that each
  passed can conflict semantically; the next `task gates` on a branch built on
  the new `main` is where that shows up.
- **Renovate pull requests carry no check.** Someone runs `task gates` on the
  branch before merging one.
- **Gitignored inputs.** A test that read an ignored file in the checkout
  would see something the tree does not hold; none is known to.
