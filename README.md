<div align="center">

# cos

**A chief of staff, one brief a day.**<br>
Every morning it reads your calendar, mail, tickets and PRs, tells you who is
waiting on you, and hands you a ready-to-paste agent prompt for each thing to do.
Hand one to an agent and `cos` judges the result on its diff and its checks,
never on what the agent says it did.

[![license](https://img.shields.io/badge/license-MIT_OR_Apache--2.0-blue)](#license)
[![Rust](https://img.shields.io/badge/Rust-2024-dea584?logo=rust&logoColor=white)](Cargo.toml)

[![Claude Code](https://img.shields.io/badge/Claude_Code-headless-D97757?logo=claude&logoColor=white)](#install)
[![MCP](https://img.shields.io/badge/MCP-Desktop_·_Codex_·_claude.ai-000000)](#where-it-runs)
[![macOS](https://img.shields.io/badge/macOS-launchd-000000?logo=apple&logoColor=white)](#install)
[![read-only](https://img.shields.io/badge/read--only-by_default-0ca30c)](#what-it-does)

[Install](#install) · [What it does](#what-it-does) · [Agents](#agents-judged-on-evidence) · [Where it runs](#where-it-runs) · [Try the demo](#try-the-demo) · [Limits](#limits)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/today-dark.png">
  <img alt="The Today view: what changed, shipped-per-day chart, upcoming milestones, a roadmap diagram, and the three actions that need you, each with a handoff" src="docs/assets/today.png">
</picture>

<sub>Every screenshot here is the synthetic demo (`task demo`): a fictional person, company, repos and teammates.</sub>

---

A working day spreads across a calendar, an inbox, a tracker and a review
queue, and the cost is the thing nobody surfaces: who is blocked on you. `cos`
reads the sources you approved and works down from your goals: whether this
week is moving each one and what the week should hold, then at most three
actions that need you today, each tied to a goal or an obligation. A brief
without the week part cost about **$0.35**; with it, not yet measured. It
finishes inside its **300 s** deadline, is **read-only**, and every item
cites its source.

The operating model comes from the **Chief of Staff starter kit** in this repo
([START-HERE.md](START-HERE.md)): goals → KPIs → weekly deliverables →
priorities → delegation, kept in a private journaled workspace
(`.chief-of-staff/`). The kit's skill installs in Codex and in Claude Code;
`cos` runs it on a schedule.

| | Horizon | You get |
|---|---|---|
| **Today** · tactician | today | at most 3 actions (decide / do / delegate / batch) with a handoff each, what changed, meeting prep, a backlog, what each source actually covered; a source not read in full offers Connect (claude.ai connectors) or Not needed (takes it out of the reads) |
| **Plan** · the workspace | this week | goals with finish lines and KPIs, deliverables with owners and dates (and whether those are confirmed), "Delegate this" on each |
| **Steering** · the brief's week | this week against your goals | each goal as rock / sand / water with a steer, proposed deliverables, decisions only you can take |
| **History** | every run | a year of shipped work, trends, and an archive of daily reports |

<table>
<tr>
<td width="33%"><img alt="Plan: goals with finish lines and KPIs, this week's deliverables with owner and date bases and a Delegate this handoff, commitments, source coverage" src="docs/assets/plan.png"></td>
<td width="33%"><img alt="Steering: goals by confidence, goals flywheel, each goal with its KPI, steer and handoff, proposed deliverables" src="docs/assets/quarter.png"></td>
<td width="33%"><img alt="History: calendar heatmap of a year of merged PRs, trend lines, architecture diagram, archive" src="docs/assets/history.png"></td>
</tr>
</table>

The documentation room (`cos dash` → `/docs`, the desktop app's Docs tab):
every repo document and Notion page grouped by bet, a graph to explore it,
and a reader beside the graph or full screen. Links to files in the repo but
outside the room open on GitHub.

<table>
<tr>
<td width="50%"><img alt="Docs room: every bet with its topics as a graph" src="docs/assets/docs-bets.png"></td>
<td width="50%"><img alt="Docs room: one topic's documents with one selected and its details in the inspector" src="docs/assets/docs-topic.png"></td>
</tr>
<tr>
<td width="50%"><img alt="Docs room: a document read beside the graph, with its contents and Open on GitHub" src="docs/assets/docs-reader.png"></td>
<td width="50%"><img alt="Docs room: a document full screen with its contents beside the text" src="docs/assets/docs-focus.png"></td>
</tr>
</table>

## Install

Needs Claude Code logged in (`claude`), `gh`, Rust and [Task](https://taskfile.dev).
`rust-toolchain.toml` pins Rust 1.99.1; `rustup toolchain install` in the repo fetches it.
Connect Calendar, Gmail, Atlassian or Notion in claude.ai (`/mcp`). Working on cos itself:
checks run on your machine, not in CI ([Gates](docs/gates.md)).

```sh
git clone https://github.com/decebal/chief-of-staff-v2 && cd chief-of-staff-v2
task setup                  # seed context/ and .chief-of-staff/, build, install cos + agents
# set up goals and approved sources: paste the prompt from START-HERE.md into Claude Code or Codex
cos brief                   # first brief, opens the report
task schedule               # weekdays 08:30 brief, for the active business
```

Several businesses share one install: `cos business add <name> <home> <workspace> <projects>`
registers one, `cos business use <name>` switches, `task schedule BUSINESS=<name>` binds the
scheduled jobs to one. [Usage › Customise](docs/usage.md#customise) has the steps.

## What it does

| | |
|---|---|
| **Reads** | only the sources your profile approves: Calendar, Gmail, Jira/Confluence and Notion through your claude.ai connectors; open, review-requested and merged PRs (`gh`); ready tasks (`cn`) |
| **Writes** | `out/`: briefs, facts, the history ledger, dated HTML reports. `.chief-of-staff/state.json`: a run receipt and source coverage, only if you approved local tracking, through the same validated, journaled commit as the kit's helper. Nothing is sent, merged, commented or edited — tools outside an explicit allowlist are denied, and the brains get no file tools (the workspace and `context/` are inlined). The one task-store write is a ritual approval: `cos ritual approve`, which you type at a terminal (or an agent runs with `--yes` when you tell it to approve), or the Approve button on the desktop Flows tab |
| **Flows** | every ritual flow (a Chronis epic) in the repos under `--projects`, with its step and its beads as a dependency graph: `cos flows`, `/flows` in `cos dash`, the desktop Flows tab; see [Ritual flows](docs/ritual.md) |
| **Sleep** | a brief that fires in a dark wake (a maintenance wake with no display, `pmset -g systemstate` without `Graphics`) is deferred before any model call, exit 75; otherwise `caffeinate -i` holds idle sleep off for the run (closing the lid still sleeps the Mac). The 300 s deadline counts wall-clock time, so a run cut by sleep ends on wake rather than hours later. A timeout, dropped connection or sleep mid-response gets one retry inside the same 300 s. A failed or deferred run is recorded in `out/runs/`, and the Today page says "Today's brief didn't run" above the last brief |
| **Handoffs** | each action and each goal ships a self-contained prompt for Claude Code or Codex that stops before anything outward-facing; `cos handoff D-1` builds the kit's nine-part handoff for a tracked deliverable |
| **Agents** | runs a handoff as Claude Code or Codex in its own worktree, then judges what it left; see [Agents, judged on evidence](#agents-judged-on-evidence) |
| **Design reviews** | `cos review bind` attaches a draft in a Git checkout to a commitment; `enroll` pins a reviewer program by sha256; `run` feeds it the draft on stdin in five fresh networkless processes (macOS sandbox) and records its findings; `resolve` answers each; `approve` records your approval of those exact bytes. Enrolling and approving ask for your macOS login; editing the draft voids the review. Each step is a journaled commit to `state.json`, and `show` prints the digests the next step must echo back. The Plan tab's Design reviews card shows the result |
| **Charts** | numbers from the facts `cos` collects, never from the model; hand-built SVG with a validated palette, light and dark |
| **Diagrams** | roadmap, goals flywheel and architecture via [Markdy](https://markdy.com) 1.5.7, vendored inline, generated from data |
| **Archives** | one row per day plus every merged PR, seeded with the last year; `cos dash` serves it live |
| **Bounds** | every child process has one deadline and is killed and reaped with its group; every run has a spending cap |

## Agents, judged on evidence

An agent's "done" is a claim. `cos` hires each agent against a contract, and when it ends,
judges it from what it left in the worktree, never from its own summary.

```sh
cos agents spawn --deliverable D-1 --check "task test" --scope src/   # hire against a contract
cos agents watch                                                       # follow them in Herdr until none is live
cos agents show <id>                                                   # verdict, checks, diff, its Herdr terminal
cos agents scorecard                                                   # every verdict, by harness, model and repo
```

| Verdict | When |
|---|---|
| `accepted` | every `--check` passed, re-run by `cos` itself, and the diff stays inside `--scope` |
| `needs_you` | nothing failed, but nothing proves it either: no checks, no changes, or changes outside scope |
| `rejected` | the agent did not finish, or a check failed |
| `rejected!` | *overclaimed*: the agent reported success and a check failed |

- **The contract**: `--check` commands, `--scope` paths and `done_when` (from `--deliverable`).
  Whatever a spawn leaves out comes from the hiring policy in `context/agents.json`, per repo:
  checks, scope and deadline.
- **Where it runs**: a [Herdr](https://herdr.dev) terminal named `cos-<id>`, labelled
  `hire=<id>`, in a detached worktree, the agent interactive with the work as its first message.
  Herdr owns its process; you talk to it, approve its prompts and take it over there. Without
  herdr-core running a hire is refused, with the fix (`hc server start`). Shell commands have no
  network, so it cannot push, comment or send without asking you in Herdr. Past
  `COS_AGENT_SLOTS` (default: cores / 4) live hires, a hire is refused; each worktree is seeded
  first (`.cos/seed`, else a clonefile of `target/` and `node_modules/`, else a lockfile install),
  and their `cargo` runs share one machine-wide build lock.
- **Followed, judged once**: the desktop app, `cos agents watch` and `cos mcp` read each live
  terminal; at its deadline cos presses its stop key, then ends it. It is judged exactly once:
  when Herdr says it is done after its first message, it ends, its deadline passes, or you mark
  it done. Each hire is pinned to the business that hired it.
- **The scorecard**: every verdict appends to `out/agents/ledger.jsonl`, grouped by
  `cos agents scorecard`, `/agents` and the MCP `agents` tool: runs, accepted, needs you,
  rejected, overclaimed, median time; runs in Herdr have no cost measured.
- **Skills per hire**: each hire runs with the skills its role uses, plus `--skill`, minus
  `--no-skill`, plus every skill those require. What you decided about each skill on the
  machine (relevant or not, which role uses it, which skills it requires) lives in Prime
  (`COS_PRIME_URL`, default `http://127.0.0.1:3906/mcp`, loopback only). Prime holds skill
  names only; cos finds the skills themselves in `~/.claude/skills`, `~/.agents/skills`,
  `~/.codex/skills` and any `skills.roots` in `context/agents.json`. A Claude hire loads its
  skills as a session plugin from `out/agents/<id>/skills` (`--plugin-dir`), outside its
  worktree, and the skills you marked irrelevant are switched off for that session
  (`skillOverrides`); a repo's own `.claude/skills` always win. A Codex hire gets the list in
  its prompt, and the irrelevant skills in `~/.agents/skills` and `~/.codex/skills` are
  switched off for its session (`-c skills.config=…`, your own entries kept). Skills from
  installed plugins still load.
  A hire never waits on Prime: it asks at most once per 30 s and falls back to the last graph
  it read. Prime is writable by anything on the machine, hires included through their own
  Prime MCP tools; a fact cos did not write shows as "written outside cos".

  ```sh
  cos skills curate                                  # walk the unreviewed skills at a terminal
  cos skills set rust-perf --relevant --role builder --requires tdd
  cos skills ls --unreviewed                         # what is left to decide
  cos skills show --role builder                     # the set a builder would get
  cos agents spawn --role builder --skill seo-audit --no-skill tdd --prompt "…"
  ```

  The desktop's Agents tab has the same list in its Skills pane, the hire dialog shows the
  picked skills with why each is there, and the run page shows what a hire was given.

Full flags: [Usage › Spin off agents](docs/usage.md#spin-off-agents).

### The staff: roles from a specialist library

Each role an agent is hired into carries its principles, method, what it never does, the
exact shape of what it hands back and when it stops for you; every hire reads them in its
preamble. `cos` ships sixteen specialist definitions (staff engineer, principal reviewer,
application security reviewer, SRE, test, performance, technical writer, release manager,
accessibility auditor, data analyst, product researcher, debugger, and four strategy
lenses: Pareto analyst, constraint finder, growth decomposer, capital allocator), each
citing the public standard it draws on.

```sh
cos roles list --library                       # the sixteen, with their sources
cos roles new appsec-reviewer --yes            # add one as it is
cos roles propose sre --brief "our Rust services" --out sre.json   # a version for this business; writes only sre.json
cos roles new --file sre.json                  # read it, then add it
cos roles retire reviewer --yes                # kept for its runs and scores, no longer hired
```

`propose` runs Claude with no tools and shows it only goal titles, repo names and scopes and
the staff's titles (`cos --dry-run roles propose …` prints exactly that); the role's contract
(its checks, scope and harness) always comes from the library entry. A change to a contract
needs you typing `contract` at a terminal; no flag stands in for it. The desktop Staff tab
does the same through New role, Edit and Retire.

## Where it runs

| | |
|---|---|
| **Terminal** | `cos brief` · `cos ask "release review or bug fix today?"` · `cos state …` · `cos handoff D-1` · `cos report` · `cos agents spawn` / `watch` / `show` / `judge` / `scorecard` · `cos roles list` / `propose` / `new` / `edit` / `retire` · `cos staff-sync` · `cos review` |
| **Browser, live** | `cos dash` → `127.0.0.1:8790`, reloads after every run or state change; `/agents` for running agents; localhost only |
| **Desktop** | `task desktop`: the report plus an agent launcher (any number, any repo, Claude Code or Codex) with live status, logs, stop and clean, in one Tauri window ([apps/desktop](apps/desktop/README.md)) |
| **Claude Desktop · Codex** | `task install-mcp` registers `cos mcp` through `cos connect`: `latest_brief` / `plan` / `handoff` / `agents` / `runs` / `run_status` / `businesses` (free), `brief` / `ask` / `spin_off` (paid), `stop_agent`. `brief` and `ask` answer at once with a run id and, for a registered business, a `cos://run/<business>/<run>` link that opens the run in the desktop app; `run_status` returns the result. Each tool takes an optional `business`. `cos connect status` checks both registrations |
| **Daemon** | `cos daemon`, loaded under launchd by `task install`: owns the paid runs MCP clients start, for every registered business, on a socket only you can open, and follows every business's hires |
| **claude.ai** | `cos tunnel`: a Cloudflare quick tunnel to a read-only server that can't start paid runs or read the workspace |
| **Claude Code · Codex skill** | the starter skill, from `.claude-plugin/` or `.agents/plugins/` in this repo; the `tactician` agent is installed into `~/.claude/agents/` |

## Dashboards

Each business can show its own dashboards as tabs in the desktop app. They are declared in
`dashboards.toml`, next to the registry: `COS_DASHBOARDS`, else the registry's directory
(`~/.config/cos/dashboards.toml` by default). No `cos` command writes it, and a missing file
means no dashboards.

```toml
[server.control-room]
binary = "/Users/decebaldobrica/Projects/founder-mode/portfolio-control-room/target/release/portfolio-control-room"
addr = "127.0.0.1:4777"
ready = { path = "/health", contains = "\"status\":\"ok\"" }

[[business.founding-bets]]
name = "Control room"
url = "http://127.0.0.1:4777/"
server = "control-room"
probe = { path = "/", contains = "<title>Northwind portfolio control room" }

[[business.founding-bets]]
name = "Salesroom"
url = "http://127.0.0.1:4777/sales"
server = "control-room"
probe = { path = "/sales", contains = "<script src=\"/sales.js\"" }

[[business.longhand]]
name = "Gazette"
url = "http://127.0.0.1:8790/#staff"
probe = { path = "/", contains = "<measured in Build>" }
```

A `[server.<name>]` is a server the app may start, always as `[binary, "serve", addr]`. A
dashboard with no `server` key is never started by the app. Every URL is
`http://127.0.0.1:<port>/...`, and a marker that is a single tag (such as the
`<measured in Build>` placeholder) is refused, so the file does not load until a real marker
replaces it.

Which processes the app may stop:

| State | What it is | Signalled by the app |
|---|---|---|
| **owned** | this app instance spawned it and holds its port lock until it is reaped | yes, with its process group, when the app exits |
| **external** | something else holds the port and the dashboard's identity probe passed | never; it is embedded, and probed again on every open |
| **leftover** | a pidfile from an earlier app instance whose process still matches the record, and whose executable is the binary declared for that port | stopped at the next launch, never adopted; on any mismatch only the pidfile is removed |

A listener whose probe fails is refused with a visible reason and never signalled.

```sh
cos business dashboards              # every dashboard, its server, and whether its URL answers its probe now
cos business dashboards founding-bets
```

It starts nothing and writes nothing. An invalid file prints the key path and rule and exits 1.

## Try the demo

```sh
task demo                          # synthetic home at /tmp/cos-demo; no account touched
cos --home /tmp/cos-demo dash
```

## Limits

| | |
|---|---|
| **Platform** | Scheduling (launchd) and opening the report are macOS; everything else is plain Rust |
| **Connectors** | One you have not connected is a gap, listed as *not read* — never an empty inbox |
| **History** | Fills two months per run to stay under GitHub's search rate limit; unarchived months show outlined |
| **Tunnel** | Quick-tunnel URLs change on restart; a stable one needs your own Cloudflare domain |
| **Markdy** | Pinned at 1.5.7: its grammar moves fast, so upgrades are deliberate ([vendor/markdy](vendor/markdy/README.md)) |
| **Agents** | Hires run only in Herdr, so no Herdr, no hire. Herdr measures no spend: a run's cost is not recorded and there is no spend cap. All checks for one verdict share a 300 s budget |

## Docs

| | |
|---|---|
| [Usage](docs/usage.md) | customising, agents and the hiring policy, Codex timeouts, the remote connector |
| [Gates](docs/gates.md) | every check runs locally with `task gates`; the verdict is a git note on the gated tree, pushed to origin; why there is no CI |
| [Ritual flows](docs/ritual.md) | the seven steps, the `ritual-*` markers, approval and what it does not stop, how `cos flows` infers a step |
| [WCAG measurement](docs/wcag.md) | axe-core over every view and page, light and dark: the evaluator in `examples/wcag.rs`, the 2026-11-17 result (42 violation nodes to 0), what axe cannot decide |
| [Managed staff](docs/managed-staff.md) | configured mandates, AllStack evidence refresh, handoffs and parking |
| [Local mods](docs/mods.md) | your own pages as tabs in the desktop app: the mods folder, `mod.json`, the message API, per-business data, the sandbox |
| [Design](docs/design.md) | how it works, and the measurements behind each decision |
| [Desktop plan](docs/plans/2026-10-21-desktop-app.md) | the workspace split, the agent governor and seeding, and the Tauri app |
| [Agents tab plan](docs/plans/2026-10-28-agents-tab-design.md) | roles the chief of staff runs, design pack research (shadcn/ui, Basecoat, Geist), the tab redesign |
| [Multiple businesses brief](docs/plans/2026-11-12-multi-business-brief.md) | the problem: one install, several businesses, each with its own home, workspace and projects |
| [Multiple businesses design](docs/plans/2026-11-12-multi-business-design.md) | the business registry, the one resolver, app switching, and launchd per business |
| [Multiple businesses plan](docs/plans/2026-11-12-multi-business-plan.md) | the stories, their gates and the ISA row to test table |
| [Multiple businesses design review](docs/plans/2026-11-12-multi-business-design-review.md) | the final review of the design, verdict clean |
| [Business sidebar and dashboards brief](docs/plans/2026-11-13-business-dashboards-brief.md) | four businesses in a pinned sidebar, each with its own dashboards embedded in the app |
| [Business sidebar and dashboards design](docs/plans/2026-11-13-business-dashboards-design.md) | dashboards.toml, the app's server supervisor, the sidebar signals and the Semantic ISA |
| [Business sidebar and dashboards design review](docs/plans/2026-11-13-business-dashboards-design-review.md) | 13 EGM rounds, owner decisions, what Build must prove |
| [Business sidebar and dashboards plan](docs/plans/2026-11-15-business-dashboards-plan.md) | quality gates, testing trophy and 45 stories, the Q1 spike first |
| [Business sidebar and dashboards Q1 spike](docs/plans/2026-11-15-business-dashboards-q1-spike.md) | the go/no-go record for embedding loopback dashboards in the app's iframe |
| [Limiting-factor tracker brief](docs/plans/2026-11-15-limiting-factor-brief.md) | name the delivery constraint per business from recorded waits, track it with KPIs, judge each improvement |
| [Limiting-factor tracker spec notes](docs/plans/2026-11-15-limiting-factor-spec-notes.md) | detection rules, measurement labels, instrumentation and the findings Spec must resolve |
| [rv2-kit in the desktop app brief](docs/plans/2026-11-25-rv2-kit-desktop-brief.md) | fleet, run timeline, since-last-brief digest, KPI trends and the flow decision stack, ported from rv2-kit |
| [rv2-kit in the desktop app design](docs/plans/2026-11-25-rv2-kit-desktop-design.md) | the kit sheet and tokens, hire events and KPI points as append-only history, each component's mapping and the Semantic ISA |
| [rv2-kit in the desktop app plan](docs/plans/2026-11-25-rv2-kit-desktop-plan.md) | quality gates, the testing trophy and 15 stories |
| [rv2-kit in the desktop app code reviews](docs/plans/2026-11-25-rv2-kit-desktop-code-review.md) | two fresh-context prove-it reviews ([second](docs/plans/2026-11-25-rv2-kit-desktop-code-review-2.md)), sink to VERIFY, what they left to check by hand |
| [rv2-kit in the desktop app evidence](docs/reports/2026-11-25-rv2-kit-desktop.html) | before and after, screenshots of every new view, how to reproduce, and what was not checked |
| [Flows and Today in motion brief](docs/plans/2026-11-26-flows-today-motion-brief.md) | lanes, rail, bead rings and board for Flows; a living hero, hires inbox, day timeline and ticking KPIs for Today |
| [Flows and Today in motion design](docs/plans/2026-11-26-flows-today-motion-design.md) | the motion grammar, each component's data and states, reduced motion, and acceptance |
| [Flows and Today in motion plan](docs/plans/2026-11-26-flows-today-motion-plan.md) | gates, the testing trophy and 14 stories |
| [Flows and Today in motion code reviews](docs/plans/2026-11-26-flows-today-motion-code-review.md) | two fresh-context prove-it reviews ([second](docs/plans/2026-11-26-flows-today-motion-code-review-2.md)) and what was left to check by hand |
| [Flows and Today in motion evidence](docs/reports/2026-11-27-flows-today-motion.html) | before and after, every new view in light and dark, the no-writes proof, and what was not checked |
| [MCP client bridge brief](docs/plans/2026-11-25-mcp-client-bridge-brief.md) | why the app, Claude Desktop and Codex drift apart, and the decisions taken |
| [MCP client bridge design](docs/plans/2026-11-25-mcp-client-bridge-design.md) | the cos daemon, run ids, business per call, `cos connect`, `cos://` links and the Semantic ISA |
| [MCP client bridge plan](docs/plans/2026-11-25-mcp-client-bridge-plan.md) | quality gates, testing trophy and 11 stories, the process-cleanup spike first |
| [MCP client bridge cleanup spike](docs/plans/2026-11-25-mcp-client-bridge-cleanup-spike.md) | US-001: the group list stands, five design text changes for owner approval, orphan-group measurements |
| [Hire skill graph brief](docs/plans/2026-11-28-hire-skill-graph-brief.md) | each hire pulls in only the skills its work needs, from a skill graph in Prime, with curation of the global skills |
| [Hire skill graph design](docs/plans/2026-11-28-hire-skill-graph-design.md) | skill facts in Prime, the local skill catalog, resolving a hire's skill set, the per-hire plugin bundle, `cos skills` and the Skills panel; its reviews beside it |
| [Hire skill graph plan](docs/plans/2026-11-28-hire-skill-graph-plan.md) | gates, testing trophy and the twelve stories that build it |
| [Hire skill graph evidence](docs/reports/2026-11-28-hire-skill-graph.html) | live Claude and Codex runs with the flags cos builds, steps to see a skill switched off, and what was not checked |
| [Codex skill switch spike](docs/reports/2026-11-28-codex-skill-switch-spike.md) | one Codex invocation can switch a skill off with `-c skills.config`, and reads files outside its workspace |
| [Hire skill graph: what shipped](docs/reports/2026-11-28-hire-skill-graph-reflect.md) | the Reflect report: gates and what each caught, drift against the design, the follow-up beads |
| [Archived plan reviews](docs/archive/plans/README.md) | intermediate review rounds of shipped designs; each design's Review history summarises them |
| [Role library brief](docs/plans/2026-11-28-role-library-brief.md) | curating the hired staff from world-class specialist role definitions |
| [Role library design](docs/plans/2026-11-28-role-library-design.md) | structured role fields, the shipped library, the one write path to agents.json, specialising, `cos roles` and the Staff tab editor |
| [Role library plan](docs/plans/2026-11-28-role-library-plan.md) | gates, the testing trophy and 11 stories |
| [Role library code review](docs/plans/2026-11-28-role-library-code-review-3.md) | the third and final fresh-context prove-it review; rounds 1 and 2 are archived |
| [Role library evidence](docs/reports/2026-11-28-role-library.html) | the dialog and the playbook in light and dark, the live proposal's audit line, live hires' preambles, and what was not checked |
| [Role library: what shipped](docs/reports/2026-11-29-role-library-reflect.md) | the Reflect report: beads added from review, what each gate caught, the drift fixed, the follow-up beads |

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
