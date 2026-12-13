# Memory → process (13.12.2026)

Owner 13.12: «также нужно разделить память и процессинг. например аксиома что все должно быть быстрое - все процессы с упором на скорость - не должно лежать в памяти тк память не всегда читается. должно лежать там где это будет использоваться».

Finding (измерено by grep): the digest header claimed «one home per rule (TK-1011)», but 24 of 33 digest items had their rule text only in the memory digest (a hook enforced the form of some): `preferences.md` items ended «→ digest N», and `RULEBOOK.md`, `SKILL.md`, `executor.md`, `critic.md`, `landing.md`, `refactoring.md`, `orca-runtime.md`, `alpha-research/SKILL.md` pointed to «digest N» too. `preferences.md` is the coordinator's file and is not auto-loaded. T3 worktree threads key the memory dir by path: all 13 past T3 alpha worktree memory dirs were empty (owner's evidence), so the digest never loaded there. `AGENTS.md` (via `CLAUDE.md`) is the only file loaded in every thread, so it now carries the index `Core rules C1–C35` (rule text, or a pointer to the one file that holds it); «digest N» became «Core N» everywhere.

Memory dir backup (outside git): `~/.claude/projects/C--visual-projects-alpha/memory.bak-2026-12-13`.

## 1. Digest items (33) and the speed / TypeSafe additions

Column «before»: where the rule text was operative before this pass. «Home» = the file that holds the text now.

| C | rule (short) | applied at | before | home now |
|---|---|---|---|---|
| 1 | never agree; line 1 = verdict + number | coordinator reply | hook agree-opener (form only); text: memory | AGENTS Core 1 + hook |
| 2 | critical thinking, 7 moves | coordinator, critic | `CRITICAL-THINKING.md` §2 | same (homed) |
| 3 | research is search, direction | executor, critic, coordinator | RULEBOOK §4 | same (homed) |
| 4 | attack every result | executor, critic | memory only (RULEBOOK had yes/no lines) | RULEBOOK §4 |
| 5 | cause before better / worse | executor | RULEBOOK §3 «Cause before verdict» | same (homed) |
| 6 | study claim → critic first; no final verdict | coordinator | critic.md (critic side); coordinator side: memory | RULEBOOK §4 + critic.md |
| 7 | before a run: thesis, data sees object | executor | RULEBOOK §2 | same (homed) |
| 8 | «X broke» = hypothesis | coordinator, executor | memory only | executor.md |
| 9 | read card Result before «open» | coordinator | memory only | RULEBOOK §4 |
| 10 | labels измерено / модель / догадка | all reports | memory only (+ user CLAUDE.md) | RULEBOOK §5 + executor.md |
| 11 | money units, first number | reports | memory only | RULEBOOK §5 |
| 12 | sum + count, no median | reports | RULEBOOK §5 | same (homed) |
| 13 | monthly table, next rung, robustness block | reports | memory only | RULEBOOK §5 |
| 14 | owner answers: short, meaning not lines, only on result | coordinator | hooks (length, idle, event-number); text: memory | poteto-mode SKILL «Writing the reply» + hooks |
| 15 | trade question → own tick check | coordinator | memory only | poteto-mode SKILL «Writing the reply» |
| 16 | terms DD SL WR TP BE, buy/sell | coordinator | memory only (hook bps partial) | poteto-mode SKILL «Writing the reply» |
| 17 | quote owner verbatim | coordinator, briefs | hook spawn-quote (partial); text: memory | AGENTS Core 17 |
| 18 | owner gets money / direction / risk | coordinator | memory; hook go-question (form) | poteto-mode SKILL «Who decides what» + hook go-question |
| 19 | exploring idea → collect | coordinator | memory only | poteto-mode SKILL «Who decides what» |
| 20 | minimal version, tokens | coordinator, executor | memory only | poteto-mode SKILL «Who decides what» + executor.md |
| 21 | no rent / hire / real money proposals | coordinator | memory only | poteto-mode SKILL «Who decides what» |
| 22 | exists / new / cost; one plan one batch | coordinator, executor | RULEBOOK §2 (exists/new/cost); batch: memory | RULEBOOK §2 + SKILL «Plan and batch» |
| 23 | PC ≤ 2 python; ≤ 4 children, 5th by RAM/CPU | executor, coordinator | orca-runtime.md (children, partial); PC: memory | executor.md + orca-runtime.md |
| 24 | artifact on disk, archive replaced doc | executor | AGENTS «Checks, git, code» | same (homed) |
| 25 | safeguards mechanical | all | memory only | AGENTS Core 25 (now also «rules live where applied») |
| 26 | handoff 265 k | coordinator | hook context guard | same (homed) |
| 27 | models, effort, split | coordinator | hook spawn-split (split); effort: preferences 50/52 (not loaded) | SKILL «Child agents» + hook |
| 28 | blocked by hook = rewrite | all | memory only | AGENTS Core 28 |
| 29 | RULEBOOK is one file | all | RULEBOOK authority line | same (homed) |
| 30 | Sofia: Solta / docker are owner's | executor | hook sofia-owner-services + `kb/machine/sofia.md:25` | same + AGENTS Machines line |
| 31 | owner pages React + shadcn dark | executor | memory only | owner-rules.md row |
| 32 | no copy of Binance-re-downloadable data | executor | memory only (hook = delete guard only) | executor.md |
| 33 | refactor cuts code, lines before / after | executor | `refactoring.md` pointed to «digest 33» | refactoring.md |
| 34 (new) | **speed axiom** (В-304, В-305) | every run brief, executor, perf work | hook spawn-speed (brief line only); kb cards; nowhere in executor.md / SKILL / playbook | executor.md, SKILL «The brief» SPEED line, perf-issue.md step 0, RULEBOOK §3 |
| 35 (new) | TypeSafe boundary (from situational file) | executor code | memory only | executor.md |

## 2. Situational memory files (12)

| file | rule or fact | applied at | before | home now |
|---|---|---|---|---|
| alpha-owner-business-answers | reply 2–5 lines, GMT+4, money over bps, no status chatter; TypeSafe S-81 | coordinator, executor | hooks (length, utc, bps) + memory | poteto-mode SKILL «Writing the reply» / executor.md, executor.md; archived |
| alpha-owner-preferences | «не понял» options, «хз» my call, one remark ≠ rule, «исправляй», plan→execute, one batch, fast mode, CPU ≤ 93 %, «Обнови память», collector «ниче не рви» | coordinator | owner-rules.md (CPU, «Обнови память»); SKILL «No fast tier»; G-022 plan §2; rest memory | poteto-mode SKILL «Who decides what» (18–20) and «Plan and batch» (22), AGENTS Core 25; SKILL «Plan and batch»; owner-rules row fixed; archived |
| research-rules | protocol first, claims = computed, signal before backtest, doubt «no», event-level data, no break-fix churn, flaky A/B | executor, critic | RULEBOOK §2–§4 + owner-rules rows; «signal first» was NOWHERE | RULEBOOK §2 «Signal before backtest» added; archived |
| p42-fast-rule-loop | one-key rule loop: tests once, binrel, byte gate, publish at once, batch rules | executor on P-42 rules | AGENTS «Checks» (tests once) + memory | owner-rules.md row; archived |
| p42-two-months-period | «Сделки» default 25.09–24.11, period switch | executor | `tools/p42/review_loop.sh` default (`LO`/`HI`) | script default (homed) + owner-rules row; archived |
| arb-goal-predictable-swings | owner's goal for the arb screener (arb is off) | context | memory | **kept as fact** in MEMORY.md |
| speedup-over-compute | speedup has srv priority; HOLD at batch boundary | speed work | memory | perf-issue.md step 0; archived |
| no-measurement-beside-production | heavy measurements only in HOLD windows | speed work | memory | perf-issue.md step 0; archived |
| perf-hold-file | `/data/perf/HOLD` pauses arb-stats | speed work | memory | perf-issue.md step 0; archived |
| lgbm-threads-small-data | small-data fits 1 thread; check nproc / load | executor on ML fits | memory | executor.md compute line; archived |
| sofia-click-tests | Playwright on Sofia (node 18, playwright-core 1.48.2), Sofia ban on collectors | executor on page tests | memory | `kb/machine/sofia.md` Грабли; archived |
| viking-mcp-ram | viking-docs MCP 1.7 GB / session, keep project-scoped | PC setup | memory | AGENTS «Pitfalls»; archived |

## 3. Counts

- Digest items 33: rules moved into an operative home 24 (C1, 4, 6, 8–11, 13–23, 25, 27, 28, 31–33), already homed 9 (C2, 3, 5, 7, 12, 24, 26, 29, 30).
- Added: C34 speed axiom, C35 TypeSafe (2 rules).
- Situational files 12: 11 migrated and archived, 1 fact kept (arb goal).
- MEMORY.md: 54 lines before → 10 after (9077 → ~1000 bytes).

## 3a. Second pass (verifier RETURN, after `drop-orca` merged)

Merged master (the Orca → T3 rename; `orca-runtime.md` → `t3-runtime.md`, pointers updated, `t3-runtime.md` «digest 23» → the TK-1057 map row 23). Coordinator-only rules C14–C16, C18–C21 moved out of `AGENTS.md` into `poteto-mode/SKILL.md` «Writing the reply» / «Who decides what»; C8, C34, C35 have their text only in `executor.md`. C7 MFE / MAE read restored in RULEBOOK §2 and the protocol template; C14 short items restored (SKILL). research-rules' Selection block, September rank-by-tail block and episode search homed in RULEBOOK §3. Speed axiom added to RULEBOOK §3, alpha-research gate 2 and the protocol template §10. This file moved from `docs/findings/` (frozen) to this card's directory.

## 4. Not done in this pass

- Run scripts: `--sig-cache` is already in `tools/p42/tk671_lab.sh`, `tk700_sig.sh`; `--jobs`, the PGO default and the cell-queue driver are TK-1054 part 2 (another executor, in flight) — their defaults are listed there, not touched here.
- `docs/research/reviews/*` records still cite «digest N» (frozen records).

## 5. Hook candidates (mechanically checkable, no hook yet; not written in this pass)

1. 5th child spawn: PreToolUse on Agent counts live children and requires a RAM ≥ 4 GB / CPU < 70 % sample line (В-302, C23).
2. Run report wall time and engine idle share (В-305, C34): SubagentStop check on an executor whose brief had `Speed:`.
3. Executor spawn effort (В-295, C27): code / doc / config edit without `effort: high`, or a research run without xhigh.
4. `num_threads` > 1 on small-data fits (C35 / lgbm): a pre-commit grep in `tools/`.
5. HOLD files older than N hours on srv (perf-issue step 0): a timer that alerts, loud failure (C25).
6. Binance re-downloadable bulk write under `/data` outside derived formats (C32): partial, a path guard.
7. PC python processes > 2 (C23): partial, hard to see from a shell command.
8. Label «измерено / модель / догадка» on result numbers (C10): heuristic only; RESULT_NUM already guards child-event replies.

## 6. Development paths

Works: AGENTS.md spells out 5 rules (C1, C2, C17, C25, C28), this map points to the rest at their point of use; «digest N» no longer depends on memory. Next: move more of `preferences.md` items that still say «→ coordinator (this file)» (50–52) into SKILL (50, 52 done here, 51 `portable-workflow` mirror rule is not); write hooks 1–3 above; after TK-1054 part 2 set `--jobs` / driver as script defaults.
