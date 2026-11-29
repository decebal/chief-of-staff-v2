# Role library: what shipped

Date: 2026-11-29. Epic: t-b0b659. PR: https://github.com/decebal/chief-of-staff-v2/pull/63,
merged as `d5e003c`.

## Shipped

A person curates the staff `cos` hires from a library of twelve specialist role definitions,
each citing the public standard it draws on, and every hire in a role reads that role's
standard before its task.

- `cos roles list|show|propose|new|edit|retire|restore`, and the desktop Staff tab: New role
  (library, optional proposal, review of every field, a separate confirm for contract
  changes), Edit, Retire, Restore, a Retired group, and a role pane showing what a hire reads.
- Roles carry `principles`, `method`, `anti_patterns`, `output_format`, `escalation`, `from`
  and `retired`, rendered once and in order into every hire's preamble through
  `roles::clean` and one caps table, with the drafts-only line last.
- `roles::apply` is the one write path to `context/agents.json` after setup. A contract change
  needs a person at a terminal or the window's confirm step.
- `cos roles propose` runs the `recruiter` agent with no tools and no MCP servers. It is sent
  the entry's descriptive fields and the business context only; every contract field comes
  back from the entry. `claude` runs under `cos proc-guard`.
- Evidence: [role library evidence](2026-11-28-role-library.html). At `1594996`, whose tree
  is byte-identical to `d5e003c`: fmt, workspace clippy `-D warnings`, `cargo test
  --workspace --features cos/stand-in` (840 tests in 68 binaries, 0 failed, 252 s), and the
  flows, kit, mcp_view and role dialog pages in headless Chrome, each an allstack receipt.
  WCAG over 26 states, 0 violation nodes. One live proposal, $0.154, tools
  `["StructuredOutput"]` only. Two live hires' recorded prompts carried the preamble once,
  including a task that itself began with "Role:".

## Graph

11 beads planned (US-001 to US-011), with two roots: role fields (US-001) and the owned
`claude` (US-005). 4 beads were added after Build, all from review:

| Bead | From |
|---|---|
| R-1 every role field reaching a hire's prompt is cleaned and capped | code review 1, blocking: the finish line reached the prompt raw |
| R-2 guard sweep; no unguarded desktop propose | code review 1, blocking and should |
| R-3 proposal caps, dry-run writes nothing, out-path symlink test, `show --json` | code review 1, should and nit |
| R-4 design follows what was built; re-review and re-approval | code review 1, drift |

R-1 and R-2 are missed edges in Plan: the plan had no bead whose done-when covered the
finish line as a render sink, or the guard's own kills as sinks.

## Gates

| Gate | Caught |
|---|---|
| Design review, rounds 1 to 4 (a and b) | r1: 4 blocking, 23 should, 18 nit, including the round trip failing on legacy keys and a Cancel with no owned child. Rounds 2 to 4: `claude` owned through a `cos` child, contract fields reaching `sh -c`, `--out` path writes. The user approved after round 4 with its fixes applied and no clean round |
| Drift review, round 5 (a and b) | design text behind the code after R-1 to R-3; re-approved at `f8975e01…` |
| Code review 1 (prove-it) | 2 blocking (raw finish line; guard signalling outside the ISA and leaving SIGTERM-ignoring members), 5 should (unguarded desktop propose, no caps check on the proposal, `apply` relaxation undocumented, `--dry-run` wrote, half the `--out` matrix untested), 3 nit |
| Code review 2 | 1 blocking (the guard's child kill had no ISA row), 2 should (a prompt starting "Role: " skipped the preamble; contract fields sent to the model), 6 nit |
| Code review 3 | 0 blocking, 1 should (contract fields other than `checks` still sent), 7 nit. The should was fixed before merge; one nit closed by the PR body |
| `tests/proc_guard.rs` | the guard's SIGTERM reached the test runner (fixed with `setpgid(0,0)`); a member ignoring SIGTERM outlived the guard (fixed with the `proc_listpids` sweep) |
| `roles_page.rs` (headless Chrome) | a `lines` global collided in `app.js` and broke the window; the Saved notice rendered as an error |
| Compile after rebase onto main | `Start` gained `codex_home` and `daemon_dir`; `hire::plan` gained `SkillsAsk`; `Request` gained `skills` |

Not counted: how often fmt and clippy failed during Build. Neither failed on the final
receipts.

## Drift

- Design §8 had no row for an `agents.json` key `Role` does not know (the epic's drift note).
  The code: `policy::load` falls back to the template roles with a note naming the key
  (`tests/roles.rs` `a_file_with_an_unknown_key_keeps_todays_note`), and `roles::apply`
  refuses, because `deny_unknown_fields` makes it a parse failure. This change adds the row.
- Code review 3's finding 1 was a code fix, not a design change: the prompt now carries only
  the entry's descriptive fields, which is what the `TOOL_CALL(claude.propose)` row says.

New-sink check: code review 3 found no sink outside the design's inventory at `880879c`.
The changes from `880879c` to `d5e003c` are the rebase onto main (conflict resolution in
`main.rs`, `apps/desktop/src/lib.rs`, `Taskfile.yml`, `README.md`, `CLAUDE.md`), two test
files following main's new signatures, and the prompt built from a JSON object in
`propose.rs`. None writes a file, sends a signal or calls out.

This change edits the design (the §8 row, the Review history and the archive links), so
`cos ritual check t-b0b659` reports it changed since approval.

## Feedback

`ritual-feedback list --epic t-b0b659`: 7 events. 3 step_done (plan, build, ship),
2 gate_failed (spec rounds 1 and 2 to 4), 1 friction (spec: another session switched the
shared worktree's branch between `git switch` and commit), 1 rework (review: code review 3's
should was read as answered and the PR marked ready before it was fixed). Neither the
friction nor the rework points at the skill's text.

## Next

- t-e66082: harden `cos proc-guard` (a required guard, a stop check in `wait_until`, the
  ESRCH wording, a macOS gate on `proc_listpids`).
- t-ce4a99: a `preamble_applied` flag on `Request` instead of the prefix match; the write
  path's doc says "after setup".
- t-edf8f1: the live hire sandbox check that PR #63 could not run, because the hires stopped
  at Claude Code's folder-trust prompt.
