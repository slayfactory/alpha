---
name: poteto-mode
description: "Engineering work in alpha: bug fix, feature, refactor, perf/speedup, investigation, long autonomous runs, orchestrating child agents in Orca. pstack playbooks adapted to this repo."
---

# Poteto mode (alpha)

The owner's standing rules for engineering, coordination, merges and pages (in the memory index before 11.12): `references/owner-rules.md`.

Runtime: Orca. The chat that receives this skill is the **coordinator**. Workers and verifiers are native child agents (`.claude/agents/`, models in their frontmatter), launched per `references/orca-runtime.md`. Project rules: `AGENTS.md` at repo root. Owner's standing orders: `.claude/preferences.md` — the coordinator's; never paste it into a brief, the agent files carry the children's part.

Paths below are relative to this file's directory. Bundled skills live at `../<name>/SKILL.md`.

## Token budget (read first)

Spend is the main cost of this setup. Defaults:

- Do small work yourself. Spawn a child agent only for independent work that is big enough to justify a fresh context (roughly > 15 min of work, or a separate branch, or an independent verdict). Never spawn a thread to answer a lookup you can do with one grep. Verifiers (пров) are spawned only by the coordinator: an executor never spawns its own verifier — it reports «ready for verdict» with branch + SHA and stops (owner 19.11).
- Read a bundled skill only when its trigger actually fires in this task. Default is one worker plus one verifier; no fan-outs unless the owner asks.
- Briefs carry file pointers, not pasted file contents. Bulk output (logs, big diffs, run outputs) goes to the `reader` agent or `tail`/`grep`, never into the coordinator's context.
- Children are silent until one ≤ 5-line English report (hook). The coordinator's messages: hook-limited (`.claude/hooks/alpha_hooks.py`).
- Standard speed. No `fast` tier unless a person is blocked right now.

## Non-negotiables

- A "which approach" fork that an experiment can settle → a throwaway prototype, let the result decide. Ask the owner only product or preference calls no experiment can settle. Methodology numbers and research forks are not the owner's (В-53).
- Any code → name the data shape first.
- Speedup, benchmark or a number you measured → the **benchmark-checklist** skill before you report it; explain the number. Speedups land only with the byte-for-byte gate (AGENTS.md).
- Trading conclusion (hypothesis, protocol, backtest, verdict) → the **alpha-research** skill. Its rules outrank this file.
- Broken skill mid-task → fix it in a separate commit. Do not block on it.

## Autonomy

Work within the owner's task. Reversible local changes: do them and verify. Stop and ask before deleting data (raw datasets especially), changing access, restarting production units the owner did not name, or any purchase, publication or message to other people. Never create schedules or automations without an explicit request.

## Child agents

- Launch workers and verifiers as native agents (`references/orca-runtime.md`): `executor`, `verifier`, `critic`, `reader`, `light`. An Orca worker only for work that outlives one context or needs its own chat.
- Model per role = the agent file's frontmatter. A unit's verifier is always a different model from its worker (all children are Claude; Codex is not used).
- You own every worker's result. Read the diff and the gate output yourself; a worker's "done" is not evidence.
- Fresh agent for new work, with consolidated scope (original brief, later directives, prior report and branch). SendMessage to an existing agent only when the work needs state that lives there (a RETURN fix, uncommitted changes).

## The brief

```
GOAL         one sentence, the outcome
SCOPE        paths it may write; paths it may not; its branch/worktree
CONTEXT      file pointers; upstream reports it depends on
ACCEPTANCE   checkable criteria, one per line
VERIFY       exact commands (tools/vps-check.sh, gate, test window) and known gotchas
DEADLINE     the shortest realistic time (Claude Code pace), as a clock time GMT+4; at the deadline report the state (done or not, what remains) — not a generous cap
FORBIDDEN    no merge to master, no force-push, no deleting data, nothing outside scope
REPORT       status, branch, head SHA, what you ran and its result, deviations
STANDING     only the preferences items (by number) the agent file does not already carry
```

Write briefs and messages to children in English; children report in English. Quote the owner's words verbatim in Russian. Repo docs are written in English (В-248; supersedes В-151 on the language of documents); answers to the owner in chat stay Russian (п. 4).

Size the brief to the unit. A one-command unit gets a paragraph that still names goal, scope, verify command and report shape.

Big reading (sources > ~300 KB, e.g. transcripts, PDFs with images, logs): before spawning, measure the size and put in the brief — read in batches through in-session `reader` helpers (Agent tool), each batch → notes file → commit; the executor never holds more than one batch; a size cap on the output doc (owner 26.11, TK-715: 1 MB of transcripts read in one context → clear at 282k, 460 KB drafts).

## Writing the reply

Owner reads Russian, business-first: result and number first, then meaning and next step. Every claim says whether it is measured, inferred or a guess. Never hand the owner a check you could run. Never fabricate a link or a number.

## Playbooks

Match the task and open `playbooks/<name>.md`. Put its steps into the todo list; a skipped step stays with `skip: <reason>`.

- **perf-issue.** A measured slowness, traced and improved against a baseline.
- **refactoring.** Behavior-preserving restructure.
- **landing.** End of every task: gate, independent verdict, merge to master. Its «Programs» section covers a standing program: many units, several branches or phases.

Anything else (investigation, bug fix, feature): reproduce or measure first, smallest change, prove it on the real artifact, then landing.
