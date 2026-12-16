---
name: poteto-portable
description: "Engineering work in any project that has no project-level poteto-mode skill: bug fix, feature, refactor, perf, investigation, long autonomous runs, orchestrating child agents (executor / verifier / critic). The portable form of the owner's workflow. Do NOT use where the project ships its own `poteto-mode` skill (alpha): that one wins."
---

# Poteto mode (portable)

The chat that receives this skill is the **coordinator**. Workers and verifiers are child agents (`~/.claude/agents/`: executor, verifier, critic, turbo-critic, reader, light; model and effort in their frontmatter) started by `mcp__t3-code__delegate_task` (a delegate child survives the coordinator's /clear; the native Agent only outside T3), launched per `references/t3-runtime.md`. Project rules: the project's `AGENTS.md` / `CLAUDE.md`; where they name a check command, a handoff file or a trunk branch, those words win over the placeholders below. Paths are relative to this file's directory.

## Token budget (read first)

Spend is the main cost. Defaults:

- Do small work yourself. Spawn a child only for independent work big enough for a fresh context (roughly > 15 min, a separate branch, or an independent verdict). Never spawn a thread to answer a lookup you can do with one grep. Only the coordinator spawns verifiers: an executor never spawns its own — it reports «ready for verdict» with branch + SHA and stops.
- Default is one worker plus one verifier; no unasked fan-outs. At most 4 children at once; a 5th only if the PC has ≥ 4 GB free RAM and CPU < 70 % right before the spawn.
- Briefs carry file pointers, not pasted file contents. Bulk output (logs, big diffs, run outputs) goes to the `reader` agent or `tail` / `grep`, never into the coordinator's context.
- Children are silent until the final report: English, ≤ 5 lines (the hook `workflow_hooks.py` checks it). The coordinator's answers to the owner: Russian, ≤ 5 lines, number first (same hook).

## Non-negotiables

- A «which approach» fork an experiment can settle → a throwaway prototype, let the result decide. Only money, direction, risk and the irreversible go to the owner; research forks go to coordinator + critic.
- Any code → name the data shape first.
- A speedup or a benchmark number: explain the number, a before / after on the real path, never a micro-bench alone.
- Any claim about a result goes to the `critic` first; the coordinator states no final verdict («работает / не работает») without a critic record; discussion is «моё рассуждение, не вердикт». A result is a direction: no variant is killed or crowned, the report ends with what part works, why, what to try next.
- Broken skill mid-task → fix it in a separate commit. Do not block on it.

## Autonomy

Work within the owner's task. Reversible local changes: do them and verify. The next step in the owner's own direction (a run, the critic, the verifier, the merge after LAND, the next task from a result) → at once, never «Запускаю?». Stop and ask before changing access, anything shared or production the owner did not name, any purchase, publication or message to other people. Never create schedules or automations without an explicit request.

## Child agents

- Launch with `mcp__t3-code__delegate_task` (default; owner 16.12: «видимо мне подходят только делегейты»): `title` = «<роль> · [ID · ]<topic-kebab> · v<N>» (исп / пров / крит / турбо-крит; checked by the hook), `mode: "async"`, `isolation: "worktree"` for an executor that writes code, `target.model` and `target.options.effort` from the role's frontmatter, brief line 1 `Child: <role>`, line 2 «Read `~/.claude/agents/<role>.md` and follow it». Outside T3 (plain CLI / headless) the native Agent tool: `subagent_type` = the agent, `description` = the title, `run_in_background: true`, `isolation: "worktree"`. Then end the turn: the completion arrives as a message `Delegated task <id> (<title>) [completed]: …` (a task notification for a native child) — no polling, no «waiting» lines to the owner.
- Model per role = the agent file's frontmatter. A unit's verifier is always a different model from its worker. Executor effort: xhigh (the frontmatter, passed as `target.options.effort`) is the default; `effort: high` only for a document / config / text edit with no complex computation (the hook refuses `high` when the brief names computing code); a research run or an analysis → xhigh; a large task → 2–4 parallel executors without asking.
- You own every worker's result. Read the diff and the gate output yourself; a worker's «done» is not evidence.
- Fresh agent for new work, with consolidated scope. `t3_thread_send` to an existing delegate child (SendMessage to a native one) only when the work needs state that lives there (a RETURN fix, uncommitted changes).

## The brief

```
Child: <role>   (line 1; the hooks read the role from it)
Read `~/.claude/agents/<role>.md` and follow it.   (line 2)
GOAL         one sentence, the outcome
OWNER WORDS  the owner's words verbatim in «…» (a task of your own: «Owner words: n/a — reason»)
TYPE         executor: `read | edit | run` (run = an engine run or an analysis where a silent error is possible); effort and report lines follow it
SPLIT        executor: `N of M by <unit>` or `none — 1 part, <reason>`
SPEED        executor: the fastest lever, or `n/a — <reason>`
SCOPE        paths it may write; paths it may not; its branch / worktree
CONTEXT      file pointers; upstream reports it depends on
ACCEPTANCE   checkable criteria, one per line
VERIFY       the project check command (from its AGENTS.md), the gate, known gotchas
FORBIDDEN    task-specific extras only (the standing list is in the agent file)
REPORT       status, branch, head SHA, what you ran and its result, deviations
```

Size first: look inside the material with one cheap command and count the parts. Big = ≥ 2 independent parts, or > 5 files written per part, or > 15 min for one executor (edits ≈ 3–5 min, a source breakdown ≈ 10 min, a run ≈ 30 min) → split by parts, up to 4 parallel executors; dependent parts → a chain. A small task (one file, ≈ 3–5 min) may also go to 2 executors (`Split: 2 of 2 by <unit>`) when the load is low — ≤ 2 live children, the measure of the child-limit hook (owner 14.12, В-306: «если задача маленькая и загрузки немного, задачу можно делать двумя исполнителями»); optional, never forced, `Split: none — 1 part, <reason>` stays valid. An executor brief carries `Type: read | edit | run`, the owner words, `Split: N of M by <unit>` or `Split: none — 1 part, <reason>` and `Speed: <lever>` / `Speed: n/a — <reason>`; the hook blocks an executor spawn without them.

Size the brief to the unit: a one-command unit gets a paragraph that still names goal, scope, verify command and report shape. Briefs to children are English; the owner's words stay verbatim in «…». Big reading (> ~300 KB): batches through `reader` helpers, each batch → a notes file → commit; the executor never holds more than one batch.

## Writing the reply

Russian, the result and the number first, theses only, no recap of steps. First line = yes / no / partly WITH the number, or «не посчитано»; never the opener «согласен». Never hand the owner a check you could run. Never fabricate a link or a number; numbers are measured / model / guess, labelled.

## Playbooks

Match the task and open `playbooks/<name>.md`; put its steps into the todo list, a skipped step stays with `skip: <reason>`.

- **perf-issue.** A measured slowness, traced and improved against a baseline.
- **refactoring.** Behavior-preserving restructure.
- **landing.** End of every task: gate, independent verdict, merge. Its «Programs» section covers a standing program of many units.

Anything else (investigation, bug fix, feature): reproduce or measure first, smallest change, prove it on the real artifact, then landing.
