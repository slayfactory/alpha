# alpha

Rust + Python. Data and research for crypto exchanges: websocket collectors, backtests, search for trading regularities. The bot belongs to the robot of ФК «Викинг» (documentation — MCP `viking-docs`).

Work in Orca follows pstack: the coordinator is the main chat, executors / verifiers / critics / readers are native child agents `.claude/agents/*.md` (model and effort in their frontmatter; `.claude/skills/poteto-mode/references/orca-runtime.md`). The owner's standing orders — `.claude/preferences.md` (his words; each item ends with the one file where its rule is operative; the coordinator's file, children get their part through the agent file — В-279, tokens). **The two main orders — В-277 and В-278 — are Core rules 1–2 below (hook: agree-opener); the standard — `docs/research/CRITICAL-THINKING.md`.** **Permission (27.11):** the next step in the owner's direction (protocol, critic, run, verifier, merge after PASS, the next task from a result) — at once, without «Запускаю?» ("Launching?"); what is the owner's to decide: Core 18.

**Child agents (исп / пров / чит / крит): English only, silent until the final report.** No text between tool calls; the report language and length below are enforced by `.claude/hooks/alpha_hooks.py` (SubagentStop); mid-run only a blocker or an owner question (owner's words verbatim in Russian). MANDATORY (В-164, owner 27.11 «нахуя они вообще тогда что тоо пишут?»): final report ≤ 5 lines, one idea per line, ≤ 20 words each: status · answer + key numbers · branch + SHA · card (`kb/task/TK-NNN.md`) · deviations; the rest goes into the kb card. **Language of repository documents (В-248, replaces В-151 for documents): all repository documents — `docs/**`, `kb/**`, `.claude/**`, `AGENTS.md` — are written in English; a new document is written in English at once; the owner's words are quoted verbatim in Russian inside «…»; answers to the owner in chat stay Russian (п. 4).**

## Core rules (C1–C35)

The owner's standing rules, one home each (owner 13.12: «не должно лежать в памяти тк память не всегда читается. должно лежать там где это будет использоваться»). Text here, or the one file that holds it; the auto-memory keeps facts only. «→ hook» = enforced by `.claude/hooks/alpha_hooks.py`. The owner's words and cases: `.claude/preferences.md`, `.claude/preferences-why.md`.

1. Never agree because the owner (or anyone, a critic, a child, you) said it: first line = agree / disagree / partly WITH the number; none → «не посчитано: <the count that decides>». [В-277; → hook agree-opener]
2. Critical thinking is not distrust: accept no phrase, drop no hypothesis by first look or average; the seven moves → `docs/research/CRITICAL-THINKING.md` §2. [В-278]
3. Research is search, every result is a direction → RULEBOOK §4. [В-282]
4. Attack every result before it leaves → RULEBOOK §4. [В-247]
5. No «better / worse» before the cause → RULEBOOK §3 «Cause before verdict». [no card: E07]
6. A claim about a study goes to the critic first; the coordinator gives no final study verdict without a critic record (else «проверяю у критика» / «моё рассуждение, не вердикт»); «тупик / закрыто» never; never invent a child's rationale → RULEBOOK §4 and `.claude/agents/critic.md`. [В-263, В-282]
7. Before a run: thesis, data that SEES the object, VESSELS row as guidance, unit cost × count → RULEBOOK §2. [В-272, В-276, В-282, В-293]
8. «X broke» is a hypothesis until reproduced; the cause is our code until independent proof of network. [no card: E34]
9. Read the card's Result and Verdict before calling anything open; never describe the bot from memory → RULEBOOK §4. [no card: E39]
10. Labels measured / model / guess → RULEBOOK §5 «Labels». [no card: E40]
11. Money units, first number → RULEBOOK §5 «Money units». [В-274, В-238, В-169, В-267]
12. Strategy stats: sum + count, never a median or a mixed per-trade mean → RULEBOOK §5. [no card: M03 M06]
13. Monthly table, never a year total; the next rung 2→3→4→5 % → RULEBOOK §5 «Monthly table and robustness». [В-271, В-268, В-78, В-299]
14. Owner answers: Russian, its line in trading words with the number first, «почему» = my own mechanism in 2–3 theses, never «critic says»; ≤ 5 lines (hook length); GMT+4 (hook). Brevity is of meaning (13.12: «Это касалось не только строк но и смыслов. Воды ты нахуй льешь много»): no status lists of running agents, no restating; write to him ONLY on a result with a number or a decision of his — no «запустил / проверяет / правки внесены» (13.12: «это действительно не избыточно … и нужно»); no variant codes or jargon. A «why» question → 1–2 sentences with the mechanism. [no card: O04 O06; → hook length, idle, event-number]
15. A trade question → my own tick and level check, yes / no first, then mechanism and cost on other trades. [no card: O07]
16. Terms: DD, SL, WR, TP, BE; buy / sell = order side only, вход / выход = trade parts; просадка ≠ пролив. [S-86]
17. Quote the owner verbatim; never «вы сказали X» unless he did; never invent his approval or his number. [no card: O09; → hook spawn-quote]
18. The owner gets only money, direction, risk, the irreversible; research forks → coordinator + critic. A direct order → at once, verbatim; «исправляй» → fix now, no pause; «не понял» → plain words + 2–3 options; «хз / как хочешь» → my call, in force only by his word. A step of his settled order → no «Запускаю?» (→ hook go-question; escape line «Owner decision: …»). [В-53, В-165, В-39]
19. The owner exploring an idea → answer and collect; launch when he closes it. One remark is not a rule: ask one short question before replanning. An owner question never blocks the part of a run common to all answers. [no card: O15]
20. The minimal version that meets his words; extras = a one-line offer after. Tokens little, never stall his task; no unasked fan-outs. [S-149, В-279]
21. Never propose renting or buying servers, hiring, real-money trading, a BTC hedge leg — speed up the method instead. [S-159]
22. Before a pass over 15 min and before developing anything: what exists (a revision first), what is new, the cost; one plan → one batch → `.claude/skills/poteto-mode/SKILL.md` «Plan and batch». [S-196, S-213, В-147, S-109, В-292, В-300]
23. Compute and child limits: the PC ≤ 2 python processes, no pools, heavy compute on srv → `.claude/agents/executor.md`; ≤ 4 children, a 5th by the RAM / CPU sample → `.claude/skills/poteto-mode/references/orca-runtime.md`. [В-103, S-147, В-302]
24. An artifact on disk; a replaced document → archive → «Checks, git, code» below.
25. Safeguards are mechanical, not remembered: a checkable rule becomes a hook (the PreToolUse / Stop hooks), failures are loud, never «всё ок» for show. A rule that governs how work is done lives where the work executes — a hook, the role's agent file, the skill / playbook of the step, this file — never in auto-memory (owner 13.12). [В-283]
26. Handoff at 265 k tokens → hook (context guard), the procedure it injects. [В-280]
27. Models, effort, the split of a big task → `.claude/skills/poteto-mode/SKILL.md` «Child agents». [В-281, В-295, В-297; → hook spawn-split]
28. Blocked by a hook = rewrite, never argue: answer length, child report, go-question, style (bps, task ids, UTC), force-push, cargo, owner-order (a decision said in chat → a card or «Не решение: …»); a hook message is one short line. [В-288, В-290]
29. Research rules are one file: `docs/research/RULEBOOK.md`. [В-283, В-287]
30. Sofia: Solta and docker services there are the owner's → «Machines» below. [В-154; → hook sofia-owner-services]
31. Owner pages: React + shadcn/ui front, dark theme by default → `.claude/skills/poteto-mode/references/owner-rules.md`. [В-193]
32. No copy of data re-downloadable from Binance → `.claude/agents/executor.md`. [В-258]
33. A refactor cuts code → `.claude/skills/poteto-mode/playbooks/refactoring.md`. [S-222]
34. **Speed is an axiom, not a goal** (owner 13.12: «скорость не цель а аксиома блять. мы год стратегию делать будем или неделю?», «надо ульра быстро на сколько вохможно»): the fastest existing path is the default of every run, a slower one needs a written reason; a run brief carries a `Speed:` line (→ hook spawn-speed), the report gives wall time and engine idle share → `.claude/agents/executor.md`, `.claude/skills/poteto-mode/SKILL.md` «The brief». [В-304, В-305]
35. TypeSafe boundary: rules, numbers and statuses are checked by code with a hard failure; a model only for the meaning of free text, printed as «мнение модели», never next to metrics → `.claude/agents/executor.md`. [S-81, В-163]

## Now

- State — `docs/plan/coord-handoff.md` (read first); П-42 (breakouts) — c539, 539 crypto contracts (В-175).
- G-022 (Rust collectors) is on hold (В-166); collectors are STOPPED (owner 09.12 «коллектор стопаем»; restart: `systemctl start collect-binance`, unit re-created by `alpha-restore.service`), health at http://5.231.25.224:8088/; handoff — `docs/archive/plan/G-022-handoff-2026-11-13.md`.
- srv: one run engine at a time (units get `MemoryMax 40G`). Arbitrage is off (do not start arb-live), П-40 is paused.

## Where things are

| kind | the one place to write and to look |
|---|---|
| owner decision | card `kb/decision/` (`kb.py show / find`) |
| third-party material (other traders' systems, videos, tables) | `kb/source/SRC-NNN` (В-296; originals in `data/external/`, not in git) |
| task state, «Next» | card `kb/task/TK-NNN.md`; the coordinator's state `docs/plan/coord-handoff.md` |
| result: report, tables, data | the task card + `kb/task/TK-NNN/` (not `docs/findings/`, frozen) |
| verdict, numbers, protocol, pre-registration, hypothesis | the Chronicle DB (`chron.py add / psec add / hyp`) |
| critic / verifier record | `docs/research/reviews/tkNNN-<role>-<date>.md` |
| standing rules | `.claude/` (hook > agent file > skill reference), map `docs/findings/rules-audit-2026-12-11.md` |
| how-to, machines | `kb/runbook`, `kb/machine`, `docs/COMMANDS.md` |
| scripts | `tools/p42/tkNNN/` per task; code `src/` |
| old / frozen | `docs/archive/` |

- The owner's decisions — cards in `kb/decision/` (В-N from 14.10.2026, S-N = «SETTLED В-N»): `python tools/kb.py show В-NNN` / `find "<words>"`; a new one — a card В-<next number> (`kb/README.md`). the old registries are frozen in `docs/archive/` (`decisions-2026-11-20.md`, `SETTLED-2026-11-20.md`); do not edit `docs/plan/BUSINESS-TASK.md`.
- Research: skill `.claude/skills/alpha-research/` (mandatory before a trading conclusion), a critic / verifier record — `docs/research/reviews/tkNNN-<role>-<YYYY-MM-DD>.md` (the existing rule, not `kb/task/TK-N/data`).
- **The working frame of П-42 (В-276): communicating vessels — `docs/research/VESSELS.md`**; a task is framed as a row of that page (guidance, В-282) — `docs/research/RULEBOOK.md` §1–§2.
- **The Chronicle is a DB on srv** (TK-646; no site since TK-1019, read with `python tools/chron.py find / show / list`): a verdict / pre-registration / amendment — `python tools/chron.py add`, a protocol section — `chron.py psec add` (`--prereg` = before the run, immutable afterwards), not md (the old md snapshots — `docs/archive/chronicle-2026-11-20/`; `docs/research/P-42-level-breakout.md` is the pointer to the live П-42 protocol); before a merge — `python tools/chron.py check`; the procedure — `docs/research/CHRONICLE.md`.
- **The hypothesis bank is in the same DB** (TK-970): `python tools/chron.py hyp list / show / add / set`, one row H-NNN per idea, old ids (Г-NN, Fable:A1 …) as aliases; the old md / csv banks — `docs/archive/plan/`, `docs/archive/research/`.
- **The knowledge base `kb/`** (TK-629; no site since TK-1019, read with `python tools/kb.py find / show / list`, archived cards need `--all`): a thread's result is a card; the status and the «Дальше» ("Next") section live in the task card, not in new handoff files; before a commit `python tools/kb.py check`.
- **Where a new result goes (TK-1007): the task card `kb/task/TK-NNN.md` + its directory `kb/task/TK-NNN/` (report, tables, csv, png); the verdict and numbers — a Chronicle entry. `docs/findings/` is frozen: it takes no new files** (the old ones: `docs/findings/README.md`; stale ones — `docs/archive/findings/`). Raw data — `data/` (gitignored). Architecture and modules of `src/` — `docs/ARCHITECTURE.md`, commands and pitfalls — `docs/COMMANDS.md`.

## Machines

Cards — `kb/machine/`. ssh from the PC — always with `-i` and `-o UserKnownHostsFile=...` (Cyrillic in HOME).

- **srv `5.231.25.224`**: runs, downloads, collectors (`/data/collect/`), builds; long processes — `systemd-run`.
- **VPS Sofia `13.140.29.171`**: the Solta and docker services there are the owner's — never stop, remove, restart or prune them (В-154, hook); builds and checks by default; no runs (except В-101); the disk-space watchdog cuts builds when free space < 12 GB (10 GB reserve + 2 GB check peak, В-232).
- **Storage Box** `u677479@u677479.your-storagebox.de:23`, key; only ls, du, df, rsync/sftp.
- Do not use: calc, Steam Deck, the old collector `139.99.91.22` (В-102, В-104).

## Checks, git, code

- `bash tools/vps-check.sh <tree> all|test <filter>` (test + clippy -D warnings + fmt on Sofia; `CHECK_HOST=srv` — on srv; build — srv). Tests run once, by the executor, only for the touched module (owner 29.11); the verifier and the coordinator do not rerun, there is no full `all` before a merge. Locally from cargo — only `cargo fmt --check`.
- The trunk is `master`; a branch = one topic, its own worktree; no force-push, never delete `archive/*` tags; the merge protocol (verdict, tag, CI) — `.claude/skills/poteto-mode/playbooks/landing.md`. Commit only your own files.
- Hot path of the strategy: zero allocations per event after warm-up, time only from event timestamps (no wall clock in the decision path), no `async` that captures state in the decision thread, no REST in the event loop, the order is built before the trigger, no `f64` for price/size, no `BTreeMap`/`HashMap` on the event path. Distances — in bps. The only strategy is the П-42 breakout engine `breakout::tick` (`alpha breakout tick`, `src/breakout/tick/`; the old `lob` was removed in TK-981, В-270); tests — `<module>/tests.rs` or `<module>_tests/`.
- A step is not closed without an artifact on disk. A replaced document goes to `docs/archive/` in the same commit, links fixed.
- Secrets — only variable names (`BYBIT_API_KEY`, `BYBIT_API_SECRET`), never print the values.

## Pitfalls

- The `viking-docs` MCP commits ~1.7 GB per Claude session (18.11: user-scoped, 11 threads crashed the owner's browser, commit 35 GB): keep it project-scoped, never back in user `mcpServers`; when PC RAM is high check the `mcp_server.py` copies first.
- Bybit returns 403 from some countries (the PC and srv have access).
- On servers no `find`/`du` over big directories outside `systemd-run` (a dropped ssh leaves them running).
- On srv no `pkill`/`killall` by name (on 19.11 it killed someone else's run TK-599): only `systemctl stop <your own unit>`.
- The tick store `/data/p42-tk599/tick-store` is proven: no `--store-verify` and no repeated zip checks (owner 19.11: «сверка зип архива до после? ты еблан?»); new code — final tables against the reference.
