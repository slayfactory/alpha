# alpha

Rust for all computing code and every reading a result rests on; Python only for small scripts nothing rests on (В-339, В-367; → hook python-pass). Crypto-exchange data and research: websocket collectors, backtests, search for trading regularities. The bot belongs to the robot of ФК «Викинг» (documentation — MCP `viking-docs`).

Work in T3 Code follows pstack: the coordinator is the main chat, executors / verifiers / critics / readers are child agents `.claude/agents/*.md` started by `mcp__t3-code__delegate_task` (В-328; a delegate child survives the coordinator's /clear; the native Agent only outside T3, plain CLI / headless; model and effort in their frontmatter, effort passed as `target.options.effort`; `.claude/skills/poteto-mode/references/t3-runtime.md`). The owner's standing orders — `.claude/preferences.md` (the coordinator's file; each item ends with the one file where its rule is operative; children get their part through the agent file — В-279). **The two main orders — В-277 and В-278 — are Core rules 1–2 below (hook: agree-opener); the standard — `docs/research/CRITICAL-THINKING.md`.**

**Child agents (исп / пров / крит / турбо-крит / light; чит ≤ 15 lines, light ≤ 3 — their agent files): English only, silent until the final report.** No text between tool calls; the report language and length below are enforced by `.claude/hooks/alpha_hooks.py` (SubagentStop); mid-run only a blocker or an owner question (owner's words verbatim in Russian). MANDATORY (В-164; the 27.11 owner words — in its card): final report ≤ 5 lines, one idea per line, ≤ 20 words each: status · answer + key numbers · branch + SHA · card (`kb/task/TK-NNN.md`) · deviations; the rest goes into the kb card. Since 14.12 (В-314) the form (lines, words, `Wall:`, `Pre-check:`) is only counted in the block log, never returned; English (В-151) and the lines a machine reads still block (per-item «N: done», record lines). **Language of repository documents (В-248, replaces В-151 for documents): all repository documents — `docs/**`, `kb/**`, `.claude/**`, `AGENTS.md` — are written in English; a new document is written in English at once; the owner's words are quoted verbatim in Russian inside «…»; answers to the owner in chat stay Russian (п. 4).** **Children do not load `CLAUDE.md` / `AGENTS.md` and have no Skill tool (`omitClaudeMd: true`, `Skill` in `disallowedTools`, TK-1087, В-279): a rule a child needs lives in its agent file, not here (C25).**

## Core rules (C1–C35)

The owner's standing rules, one home each (owner 13.12: «не должно лежать в памяти тк память не всегда читается. должно лежать там где это будет использоваться»). Text here, or the one file that holds it; the auto-memory keeps facts only. «→ hook» = enforced by `.claude/hooks/alpha_hooks.py`. The owner's words and cases: `.claude/preferences.md`, `.claude/preferences-why.md`.

1. Never agree because the owner (or anyone, a critic, a child, you) said it: first line = «Да» / «Нет» / «Частично» WITH the number; none → «не посчитано: <the count that decides>». [В-277; → hook agree-opener]
2. Critical thinking is not distrust: accept no phrase, drop no hypothesis by first look or average; the seven moves → `docs/research/CRITICAL-THINKING.md` §2. [В-278]
17. Quote the owner verbatim; never «вы сказали X» unless he did; never invent his approval or his number. [no card: O09; → hook spawn-quote]
25. Safeguards are mechanical, not remembered: a checkable rule becomes a hook (the PreToolUse / Stop hooks), failures are loud, never «всё ок» for show. A rule that governs how work is done lives where the work executes — a hook, the role's agent file, the skill / playbook of the step, this file — never in auto-memory (owner 13.12). [В-283]
28. Blocked by a hook = rewrite, never argue: answer length, child report, go-question, style (bps, task ids, UTC), force-push, cargo, owner-order (a decision said in chat → a card or «Не решение: …»); a hook message is one short line. Escapes: «Подробно по запросу:» (length), «Owner decision:» (go-question), «Reason:» (child), «Owner words: n/a —» (spawn; the rest of the spawn brief is lines, not escapes: `Type:`, `Split:`, `Speed:`), «Owner delete: «…»», «Owner asked: «…»», «Не решение: …». [В-288, В-290]
Every other core rule (C3–C35) lives at its point of use; the map: `kb/task/TK-1057/memory-to-process-2026-12-13.md`.

## Now

- State — printed at session start by the SessionStart hook (worktrees + LAND records, open cards, last landings, newest `.claude/handoff*.md`, TK-1079); the old `docs/plan/coord-handoff.md` is no longer the target of the 265k main-chat handoff (that handoff is off for a time, В-366: auto-compact at ~300k); never /clear while a native Agent child is live (it dies with the thread); delegate children (`mcp__t3-code__delegate_task`) are unaffected (В-328); П-42 (breakouts) — c539, 539 crypto contracts (В-175).
- G-022 (Rust collectors) is on hold (В-166); collectors are STOPPED (owner 09.12 «коллектор стопаем»; restart: `systemctl start collect-binance`, unit re-created by `alpha-restore.service`), health at http://5.231.25.224:8088/; handoff — `docs/archive/plan/G-022-handoff-2026-11-13.md`.
- srv: one run engine at a time (units get `MemoryMax 40G`). Arbitrage is off (do not start arb-live), П-40 is paused.

## Where things are

| kind | the one place to write and to look |
|---|---|
| owner decision | card `kb/decision/` (`kb.py show / find`) |
| third-party material (other traders' systems, videos, tables) | `kb/source/SRC-NNN` (В-296; originals in `data/external/`, not in git) |
| task state, «Next» | card `kb/task/TK-NNN.md`; the coordinator's state: SessionStart output + untracked `.claude/handoff.md` |
| result: report, tables, data | the task card + `kb/task/TK-NNN/` (not `docs/findings/`, frozen) |
| verdict, numbers, protocol, pre-registration, hypothesis | the Chronicle DB (`chron.py add / psec add / hyp`) |
| critic record; verifier's only if the brief asks | `docs/research/reviews/tkNNN-<role>-<date>.md` |
| standing rules | `.claude/` (hook > agent file > skill reference), map `kb/task/TK-1057/memory-to-process-2026-12-13.md` |
| how-to, machines | `kb/runbook`, `kb/machine`, `docs/COMMANDS.md` |
| scripts | `tools/p42/tkNNN/` — glue only; computing code in `src/` |
| old / frozen | `docs/archive/` |

- The owner's decisions — cards in `kb/decision/` (В-N from 14.10.2026, S-N = «SETTLED В-N»): `python tools/kb.py show В-NNN` / `find "<words>"`; a new one — a card В-<next number> (`kb/README.md`). the old registries are frozen in `docs/archive/`; do not edit `docs/plan/BUSINESS-TASK.md`.
- Research: skill `.claude/skills/alpha-research/` (mandatory before a trading conclusion), a critic / verifier record — `docs/research/reviews/tkNNN-<role>-<YYYY-MM-DD>.md` (the existing rule, not `kb/task/TK-N/data`).
- **The working frame of П-42 (В-276): communicating vessels — `docs/research/VESSELS.md`**; a task is framed as a row of that page (guidance, В-282) — `docs/research/RULEBOOK.md` §1–§2.
- **The Chronicle is a DB on srv** (TK-646; no site since TK-1019, read with `python tools/chron.py find / show / list`): a verdict / pre-registration / amendment — `python tools/chron.py add`, a protocol section — `chron.py psec add` (`--prereg` = before the run, immutable afterwards), not md (the old md snapshots — `docs/archive/chronicle-2026-11-20/`; `docs/research/P-42-level-breakout.md` is the pointer to the live П-42 protocol); before a merge — `python tools/chron.py check`; the procedure — `docs/research/CHRONICLE.md`.
- **The hypothesis bank is in the same DB** (TK-970): `python tools/chron.py hyp list / show / add / set`, one row H-NNN per idea, old ids (Г-NN, Fable:A1 …) as aliases; the old md / csv banks — `docs/archive/plan/`, `docs/archive/research/`.
- **The knowledge base `kb/`** (TK-629; no site since TK-1019, read with `python tools/kb.py find / show / list`, archived cards need `--all`): a thread's result is a card; the status and the «Дальше» ("Next") section live in the task card, not in new handoff files; before a commit `python tools/kb.py check`.
- **Where a new result goes (TK-1007): the task card `kb/task/TK-NNN.md` + its directory `kb/task/TK-NNN/` (report, tables, csv, png); the verdict and numbers — a Chronicle entry. `docs/findings/` is frozen: it takes no new files** (the old ones: `docs/findings/README.md`; stale ones — `docs/archive/findings/`). Raw data — `data/` (gitignored). Architecture and modules of `src/` — `docs/ARCHITECTURE.md`, commands and pitfalls — `docs/COMMANDS.md`.

## Machines

Cards — `kb/machine/`. ssh from the PC — always with `-i` and `-o UserKnownHostsFile=...` (Cyrillic in HOME).

- **srv `5.231.25.224`**: runs, downloads, collectors (`/data/collect/`), builds; long processes — `systemd-run`.
- **VPS Sofia `13.140.29.171`**: the Solta and docker services there are the owner's — never stop, remove, restart or prune them (В-154, hook); builds of a binary (В-103); not the code gate any more (В-355); no runs (except В-101); the disk-space watchdog cuts builds when free space < 12 GB (10 GB reserve + 2 GB check peak, В-232).
- **Storage Box** `u677479@u677479.your-storagebox.de:23`, key; only ls, du, df, rsync/sftp.
- Do not use: calc, Steam Deck, the old collector `139.99.91.22` (В-102, В-104).

## Checks, git, code

- **The code gate is GitHub CI** (В-355, owner 21.12: «а зачем проверять код на сервере? этим же занимается гитхаб»): push the branch, then every workflow is a success on the head SHA — `gh run list --branch <b> --limit 4` (GC = fmt + clippy `-D warnings` + tests on ubuntu and windows + one worker; Quality = strict lints + lint budget), a red one: `gh run view <id> --log-failed | tail`. Nobody reruns the gate on srv or Sofia: the executor's «Pre-check» for Rust is the CI result of the head SHA (+ the touched python tests, run locally), the verifier reads the same result, `tools/land.sh` refuses a diff with Rust whose head SHA is not green (red, running, missing). srv is for engine runs, data passes and Equiv probes (real data GitHub lacks); `tools/vps-check.sh` stays for manual use, it is not the gate. On the PC from cargo — only `cargo fmt --check`.
- The trunk is `master`; a branch = one topic, its own worktree; no force-push, never delete `archive/*` tags; merge protocol — `.claude/skills/poteto-mode/playbooks/landing.md`. Commit only your own files.
- Hot path of the strategy: zero allocations per event after warm-up, time only from event timestamps (no wall clock in the decision path), no `async` that captures state in the decision thread, no REST in the event loop, the order is built before the trigger, no `f64` for price/size, no `BTreeMap`/`HashMap` on the event path. Distances — in bps. The only strategy is the П-42 breakout engine `breakout::tick` (`alpha breakout tick`, `src/breakout/tick/`; the old `lob` was removed in TK-981, В-270); tests — `<module>/tests.rs` or `<module>_tests/`.
- A step is not closed without an artifact on disk. A replaced document goes to `docs/archive/` in the same commit, links fixed.
- Secrets — only variable names (`BYBIT_API_KEY`, `BYBIT_API_SECRET`), never print the values.

## Pitfalls

- The `viking-docs` MCP commits ~1.7 GB per Claude session (18.11: user-scoped, 11 threads → 35 GB commit): keep it project-scoped, never back in user `mcpServers`; when PC RAM is high check the `mcp_server.py` copies first.
- Bybit returns 403 from some countries (PC, srv ok).
- On servers no `find`/`du` over big directories outside `systemd-run` (a dropped ssh leaves them running).
- On srv no `pkill`/`killall` by name (on 19.11 it killed someone else's run, `kb/rule/srv-no-pkill.md`): only `systemctl stop <your own unit>`.
- The tick store `/data/p42-tk599/tick-store` is proven: no `--store-verify` and no repeated zip checks (owner 19.11: «сверка зип архива до после? ты еблан?»); new code — final tables against the reference.
