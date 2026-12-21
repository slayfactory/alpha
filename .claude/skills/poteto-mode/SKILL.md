---
name: poteto-mode
description: "Engineering work in alpha: bug fix, feature, refactor, perf/speedup, investigation, long autonomous runs, orchestrating child agents in T3 Code. pstack playbooks adapted to this repo."
---

# Poteto mode (alpha)

Runtime: T3 Code. The chat that receives this skill is the **coordinator**. Workers and verifiers are child agents (`.claude/agents/`, model and effort in their frontmatter) started by `mcp__t3-code__delegate_task` (В-328: a delegate child survives the coordinator's /clear), launched per `references/t3-runtime.md`; the native Agent only outside T3. Project rules: `AGENTS.md`. The owner's standing orders: `.claude/preferences.md` — the coordinator's file, each item ends with the one file where its rule is operative; never paste it into a brief, the agent files carry the children's part. Engineering rules that live nowhere else (pages, equity charts, CPU cap, rewrites): `references/owner-rules.md`.

Paths below are relative to this file's directory. Bundled skills live at `../<name>/SKILL.md`.

## Token budget (read first)

Spend is the main cost of this setup. Defaults:

- Do small work yourself. Spawn a child agent only for independent work that is big enough to justify a fresh context (roughly > 15 min of work, or a separate branch, or an independent verdict); the one exception is the optional 2-executor split of a small task in «Child agents» (low load, ≤ 2 live children). Never spawn a thread to answer a lookup you can do with one grep. Verifiers (пров) are spawned only by the coordinator: an executor never spawns its own verifier — it reports «ready for verdict» with branch + SHA and stops (owner 19.11).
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

- Launch workers and verifiers by `delegate_task` (`references/t3-runtime.md`: roles, models, launch; `isolation: "worktree"`, `mode: "async"`, brief line 1 `Child: <role>`; В-328, owner 16.12 «видимо мне подходят только делегейты» · «делай ставь в ворфлоу»). The native Agent only outside T3 (plain CLI / headless: `delegate_task` is absent). A new top-level thread only on the owner's request.
- Effort (В-295, owner «давай да»): the brief's `Type:` line decides (TK-1067): `edit` → xhigh is the default (`target.options.effort` = the frontmatter value); `effort: high` (`target.options.effort: "high"`) only for documents, cards, config, hooks, text — the hook refuses `high` when the brief names computing code (`src/`, `tools/p42/`, indicators, P&L / fills, statistics; В-315: «а блять счет имел в виду какие то сложные вычисления»); `run` (an engine run or an analysis where a silent error is possible: look-ahead, reconciliation, fills) → the frontmatter xhigh in `target.options.effort`, `high` is refused by the hook; `read` → no effort rule (the file default is the rule, `target.options.effort` the exception for edits; a native Agent outside T3 takes the `effort` Agent parameter, unproven: 0 of 79 Agent calls in the 60 newest alpha transcripts carry it, измерено 13.12 — if the tool has no such parameter, spawn the default). A big task — look inside the material with one cheap command and count the parts; big = ≥ 2 independent parts, or > 5 files a part, or > 15 min for one executor → split by parts, up to 4 parallel executors (dependent parts = a chain), without asking; A small task (one file, ≈ 3–5 min) may also go to 2 executors (`Split: 2 of 2 by <unit>`) when the load is low — ≤ 2 live children, the measure of the child-limit hook (owner 14.12, В-306: «если задача маленькая и загрузки немного, задачу можно делать двумя исполнителями»); optional, never forced, `Split: none — 1 part, <reason>` stays valid. The brief carries `Split: N of M by <unit>` or `Split: none — 1 part, <reason>` (В-297, hook spawn-split). At most 4 children at once, a 5th only per `references/t3-runtime.md`.
- Model per role = the agent file's frontmatter. A unit's verifier is always a different model from its worker.
- You own every worker's result. Read the diff and the gate output yourself; a worker's "done" is not evidence.
- Fresh agent for new work, with consolidated scope (original brief, later directives, prior report and branch). `t3_thread_send` to an existing delegate child (SendMessage to a native one) only when the work needs state that lives there (a RETURN fix, uncommitted changes).

## The brief

```
Child: <role>   (line 1; the hooks read the role from it)
Read `.claude/agents/<role>.md` and follow it.   (line 2)
Owner words: «his words verbatim» — or `Owner words: n/a — <reason>` (hook spawn-quote)
GOAL         one sentence, the outcome
Type:        executor: `read | edit | run` — run = an engine run or an analysis where a silent error is possible; read = an audit, nothing written (hook spawn-type; the effort and the report lines follow it)
Thesis:      `Type: run` only: what we see → what we do → why money comes (hook spawn-thesis); edit / read carry none
Drops:       `Type: run` only (executor / critic): `none` or a pointer to the protocol's «Drop basis» table — every condition that removes a trade / cell, with whose notion, formula, checked as a detector, count removed (В-350, hook spawn-drops)
Split:       executor: `N of M by <unit>` or `none — 1 part, <reason>`, at the start of a line (hook spawn-split)
SCOPE        paths it may write; paths it may not; its branch/worktree
CONTEXT      file pointers; upstream reports it depends on
ACCEPTANCE   checkable criteria, one per line
VERIFY       exact commands (the CI gate `gh run list --branch <b> --limit 4`, the touched python tests, test window) and known gotchas
SPEED        every executor brief of `Type: edit | run` carries a MEASURED BASE (В-319, hook `spawn-speed-base`: a number with a unit and what it measures, e.g. `Speed: base 116 s full suite on srv (measured); lever: -n 4`; `n/a` only when the task runs nothing); every executor brief: `Speed: n/a — <reason>` or `Speed: <the fastest path: resident engine / --sig-cache / PGO / cores (the queue driver when TK-1054 part 2 lands)>; report wall time and engine idle share` (В-305, hook spawn-speed; a lever named = the report carries `Wall:`)
FORBIDDEN    task-specific extras only (the standing list: `.claude/agents/executor.md`)
REPORT       status, branch, head SHA, what you ran and its result, deviations
STANDING     only the preferences items (by number) the agent file does not already carry
```

Briefs and messages to children: language and the owner's quotes — `AGENTS.md`, «Child agents»; verbatim quoting — Core 17.

Size the brief to the unit. A one-command unit gets a paragraph that still names goal, scope, verify command and report shape.

Big reading (sources > ~300 KB, e.g. transcripts, PDFs with images, logs): before spawning, measure the size and put in the brief — read in batches — the executor itself, one at a time (it cannot spawn), or `reader` children the coordinator spawns (the coordinator writes the notes) — each batch → notes file → commit; never more than one batch in one context; a size cap on the output doc (owner 26.11: 1 MB of transcripts read in one context → clear at 282k, 460 KB drafts).

## Plan and batch

Before a pass over 15 min and before developing anything: what exists (a revision first), what is new, the cost (S-196, S-213). The owner's tasks never wait (В-147): one plan → one batch — code in parallel, one build, one pass for everything queued; a long measurement is a background unit, the analysis later. Plan-queue items carry why + the checked date, none by inertia (В-300, В-292).

## Writing the reply

Never hand the owner a check you could run. Never fabricate a link or a number. Hooks enforce length, GMT+4, bps, task ids, idle chatter, the agree-opener (`.claude/hooks/alpha_hooks.py`); the form (owner's words, В-163 / S-149, cases in `.claude/preferences.md` items 4, 41):

- Russian; the result and the number first, in trading words and business terms, no technical dump; theses, ≤ 5 lines, 2 lines where 2 suffice; a table only when he asked for numbers. Compress to the short version and send THAT (07.12: «почему так много текста написано? если весь его ужать то сколько получится информации?» — the whole thing was 4 lines). A research result = 1 line rule + $ per year + stops cut + «решит форвард».
- Brevity is of meaning, not only lines (13.12: «Это касалось не только строк но и смыслов. Воды ты нахуй льешь много»): no status lists of running agents, no restating, only what changed and what he must know. Write to him ONLY on a result with a number or a decision of his (13.12: «это действительно не избыточно … и нужно»): no «запустил / проверяет / правки внесены / повтор отчёта» messages (≈ half of a day's messages were that); silent events (a child «waiting: …», a critic pass of an intermediate text, registration, monitor expiry, ticket accepted, nothing to decide) → nothing.
- «Почему» = my own mechanism in 2–3 theses (1–2 sentences for a short why), never «critic says»; the first line = yes / no / partly WITH the number (Core 1). A decision for him — one line with options and at most one question with my default pick.
- Technical detail only if asked, then one paragraph; no commit hashes, script or unit names unless he must act on them; plain words for jargon (it took 3 explanations of «вне формы»). Money and trades over bps and tokens: «+$X на позиции $500, N сделок». The owner's clock is GMT+4 («у меня время гмт+4, запомни»), never bare UTC.
- A trade question → my own tick and level check, yes / no first, then mechanism and cost on other trades (Core 15). Terms: DD, SL, WR, TP, BE; buy / sell = order side only, вход / выход = trade parts; просадка ≠ пролив (S-86, Core 16).

## Who decides what

- The owner gets only money, direction, risk, the irreversible; research forks → coordinator + critic (В-53, В-165, В-39). A direct order («стоп», «удаляй», «запускай», «исправляй») → at once, verbatim, no pause between fixes. «не понял» → plain words + 2–3 options; «хз / как хочешь» → my call, in force only by his word. A step of his settled order (protocol, critic, run, verifier, merge after LAND, the next task from a result; owner 27.11) → at once, no «Запускаю?» ("Launching?"; hook go-question; escape line «Owner decision: …»).
- The owner exploring an idea → answer and collect; launch when he closes it. One remark is not a rule: ask one short question before replanning. An owner question never blocks the part of a run common to all answers (O15).
- The minimal version that meets his words; extras = a one-line offer after. Tokens little, never stall his task, no unasked fan-outs (S-149, В-279).
- Never propose renting or buying servers, hiring, real-money trading, a BTC hedge leg — speed up the method instead (S-159).

## Playbooks

Match the task and open `playbooks/<name>.md`. Put its steps into the todo list; a skipped step stays with `skip: <reason>`.

- **perf-issue.** A measured slowness, traced and improved against a baseline.
- **refactoring.** Behavior-preserving restructure.
- **landing.** End of every task: gate, independent verdict, merge to master. Its «Programs» section covers a standing program: many units, several branches or phases.

Anything else (investigation, bug fix, feature): reproduce or measure first, smallest change, prove it on the real artifact, then landing.
