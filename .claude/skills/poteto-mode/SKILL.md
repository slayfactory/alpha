---
name: poteto-mode
description: "Engineering work in alpha: bug fix, feature, refactor, perf/speedup, investigation, long autonomous runs, orchestrating child agents in Orca. pstack playbooks adapted to this repo."
---

# Poteto mode (alpha)

Runtime: Orca (В-279). The chat that receives this skill is the **coordinator**. Workers and verifiers are native child agents (`.claude/agents/`, model and effort in their frontmatter), launched per `references/orca-runtime.md`. Project rules: `AGENTS.md`. The owner's standing orders: `.claude/preferences.md` — the coordinator's file, each item ends with the one file where its rule is operative; never paste it into a brief, the agent files carry the children's part. Engineering rules that live nowhere else (pages, equity charts, CPU cap, rewrites): `references/owner-rules.md`.

Paths below are relative to this file's directory. Bundled skills live at `../<name>/SKILL.md`.

## Token budget (read first)

Spend is the main cost of this setup. Defaults:

- Do small work yourself. Spawn a child agent only for independent work that is big enough to justify a fresh context (roughly > 15 min of work, or a separate branch, or an independent verdict). Never spawn a thread to answer a lookup you can do with one grep. Verifiers (пров) are spawned only by the coordinator: an executor never spawns its own verifier — it reports «ready for verdict» with branch + SHA and stops (owner 19.11).
- Read a bundled skill only when its trigger actually fires in this task. Default is one worker plus one verifier; no unasked fan-outs (Core 20).
- Briefs carry file pointers, not pasted file contents. Bulk output (logs, big diffs, run outputs) goes to the `reader` agent or `tail`/`grep`, never into the coordinator's context.
- Child silence and the report format: `AGENTS.md`, «Child agents» (checked by `.claude/hooks/alpha_hooks.py`). The coordinator's messages: Core 14 and the same hook.
- No fast tier (В-281).

## Non-negotiables

- A "which approach" fork that an experiment can settle → a throwaway prototype, let the result decide. Who decides what: Core 18.
- Any code → name the data shape first.
- Speedup, benchmark or a number you measured → read `.claude/skills/benchmark-checklist/SKILL.md` (not in the skill list: a file) before you report it; explain the number. Speedups land only with the byte-for-byte gate (`playbooks/landing.md`, step 3).
- Trading conclusion (hypothesis, protocol, backtest, verdict) → the **alpha-research** skill. Its rules outrank this file.
- Broken skill mid-task → fix it in a separate commit. Do not block on it.

## Autonomy

Work within the owner's task. Reversible local changes: do them and verify. Stop and ask before changing access, restarting production units the owner did not name, or any purchase, publication or message to other people; deleting data is guarded by the hooks (preferences 3). Never create schedules or automations without an explicit request.

## Child agents

- Launch workers and verifiers as native agents (`references/orca-runtime.md`: roles, models, launch). An Orca worker only for work that outlives one context or needs its own chat.
- Effort (В-295, owner «давай да»): a code / document / config edit → spawn the executor with `effort: high`; a research run or an analysis (a silent error is possible: look-ahead, reconciliation, fills) → the frontmatter xhigh. A big task — look inside the material with one cheap command and count the parts; big = ≥ 2 independent parts, or > 5 files a part, or > 15 min for one executor → split by parts, up to 4 parallel executors (dependent parts = a chain), without asking; the brief carries `Split: N of M by <unit>` or `Split: none — 1 part, <reason>` (В-297, hook spawn-split). At most 4 children at once, a 5th only per `references/orca-runtime.md`.
- Model per role = the agent file's frontmatter. A unit's verifier is always a different model from its worker.
- You own every worker's result. Read the diff and the gate output yourself; a worker's "done" is not evidence.
- Fresh agent for new work, with consolidated scope (original brief, later directives, prior report and branch). SendMessage to an existing agent only when the work needs state that lives there (a RETURN fix, uncommitted changes).

## The brief

```
GOAL         one sentence, the outcome
SCOPE        paths it may write; paths it may not; its branch/worktree
CONTEXT      file pointers; upstream reports it depends on
ACCEPTANCE   checkable criteria, one per line
VERIFY       exact commands (tools/vps-check.sh, gate, test window) and known gotchas
SPEED        a run brief: `Speed: <the fastest path: driver / resident engine / --sig-cache / PGO / cores>; report wall time and engine idle share` (В-305, hook spawn-speed)
DEADLINE     one clock time GMT+4 (the estimate rule: preferences 5 → hook); at it report the state (done or not, what remains)
FORBIDDEN    task-specific extras only (the standing list: `.claude/agents/executor.md`)
REPORT       status, branch, head SHA, what you ran and its result, deviations
STANDING     only the preferences items (by number) the agent file does not already carry
```

Briefs and messages to children: language and the owner's quotes — `AGENTS.md`, «Child agents»; verbatim quoting — Core 17.

Size the brief to the unit. A one-command unit gets a paragraph that still names goal, scope, verify command and report shape.

Big reading (sources > ~300 KB, e.g. transcripts, PDFs with images, logs): before spawning, measure the size and put in the brief — read in batches through in-session `reader` helpers (Agent tool), each batch → notes file → commit; the executor never holds more than one batch; a size cap on the output doc (owner 26.11, TK-715: 1 MB of transcripts read in one context → clear at 282k, 460 KB drafts).

## Plan and batch

Before a pass over 15 min and before developing anything: what exists (a revision first), what is new, the cost (S-196, S-213). The owner's tasks never wait (В-147): one plan → one batch — code in parallel, one build, one pass for everything queued; a long measurement is a background unit, the analysis later. Plan-queue items carry why + the checked date, none by inertia (В-300, В-292).

## Writing the reply

Format, language and length of the owner's answers: Core 14 and the hook. Never hand the owner a check you could run. Never fabricate a link or a number.

## Playbooks

Match the task and open `playbooks/<name>.md`. Put its steps into the todo list; a skipped step stays with `skip: <reason>`.

- **perf-issue.** A measured slowness, traced and improved against a baseline.
- **refactoring.** Behavior-preserving restructure.
- **landing.** End of every task: gate, independent verdict, merge to master. Its «Programs» section covers a standing program: many units, several branches or phases.

Anything else (investigation, bug fix, feature): reproduce or measure first, smallest change, prove it on the real artifact, then landing.
