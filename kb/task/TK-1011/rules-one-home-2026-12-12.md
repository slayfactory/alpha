# Rules: the engine check, the skill audit, one home per rule (TK-1011, 12.12.2026)

Owner 12.12 (verbatim): «ты все правила свёл?» · «а че не доделал то?». Finishes what the rule rebuild left: TK-1006 (`docs/findings/rules-audit-2026-12-11.md`) and TK-1008 (`docs/research/RULEBOOK.md`).

**Result: 10 of the 14 P-42 strategy rules are in the engine's base config (3 differ, 1 is no engine rule); 15 stale or wrong skill items fixed; rules with more than one operative copy 57 → 1 (42 → 1 without the owner's words in preferences.md).** All three parts are read-only on srv (no run).

## 1. The 14 P-42 strategy rules against the engine

Window and sources: code of `src/breakout/` at master `4e82ffd6b`; the effective base config read on srv, read-only (12.12): `/data/tk855/bot/run/f190c/meta.json` (the paper bot's line, file of 09.12 13:35, the full `Params` dump), graph `/data/p42-review/fx300rk-jw33-0221/graph.json`, lines `/data/tk855/keep/variants.txt`, bot call `tools/p42/tk855/tk855_fwdbot.py:322` (`--graph …0221 --ftab @hot`). Base config = graph 0221 + line `f190c` = `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1`. Labels: «in engine» = the key is on and the code path consumes it (measured: meta.json + code); «differs» = the base config does something else than the card; «no engine rule» = no key exists.

| # | rule (card) | engine key and code path | verdict |
|---|---|---|---|
| 1 | В-192 base short without a time exit | `tt` (exit.tx_min, `params.rs:1397`); graph 0221 has no time-exit block → off value 0 (`graph/v2.rs:848`); meta `tx_min: 0`; consumed only if `tx_min > 0` (`tick/pos.rs:191`) | in engine |
| 2 | В-194 no middle levels; a beaten pivot = закол, scenario cancelled | `lm=1`: level price = the nearest pivot, never the mean (`levels.rs:89` `group_ok`, `:298` `kill_from`); `lz=1`: exactly two pivots, the second beats the first beyond the pierce tolerance → no level (`levels.rs:266` `is_zakol`); meta `lm: 1, lz: true` | in engine |
| 3 | В-195 entry only with trading near the level; «touch in 4 h» is not freshness | `fh=0` yes (meta `fr_h_min: 0`). Trading near the level is NOT checked: `fm` (`fr_share`) = 0, `fc` = 0, `ft` = 0 → `touched_at` returns true (`tick/cands.rs:286`); the only entry gate is the time window `fw`/`fx` from the pivot (`tick/fresh.rs:144-148`) — В-234 «Заменяет проторговку» | differs (half) |
| 4 | В-196 freshness (owner's definition) + закол: 2 levels cancel, a cascade tolerates beats | закол and cascade: `levels.rs:264-266` (≥ 3 pivots are not cancelled); old base without закол: `lz` at group birth; ≥ 30 min after the new level: `fw=30` (`fresh.rs:144`). The «touch of the fresh level» is not required (`ft=0`, `cands.rs:286`); the «long time after old levels» has no key (В-197 dropped it) | differs (touch) |
| 5 | В-197 breakout price = the near pivot; any minute prick kills the level (≤ 0.05 %) | `lm=1` near pivot (`levels.rs:89`); `pp=1`: a minute high above the level + `pierce_tol` kills it (`tick/cands.rs:1166`; `pierce_tol` = 1 tick if ≤ `PP_TOL_MAX_PM` 0.05 %, else 0: `levels.rs:308-317`); `pb=0`, `ban=0` (meta `pb: false, ban: false`); `li=1` (`levels.rs:507`). The «характер монеты» item is a measurement ask in the card, not a rule: no key | in engine |
| 6 | В-233 fw = continuous trading ≥ 30 min; portfolio pause 3 min, no limit | the `fw` part was replaced by В-234. The portfolio line is NOT applied to the base: meta `port: cool_min 5, m_stops 3, mm_min 60, s_glob 4, w_min 10, ww_min 60, p 3, busy true` (graph 0221 blocks `coin`, `global`, `slots`; R2 keys do not override them). Only the old «Сделки» D30 cells ran `c=3 s_glob=1000000 p=100000` (`kb/task/TK-761.md:25`) | differs |
| 7 | В-234 window from the pivot 30 min … 5 h; return counted to the breakout level after a take; the return exit at once | `fw=30` and `fx=240` (`fresh.rs:144`, `:148`) — 240 = the R2 grid value (L050), the card's 300 was «по факту посмотрю»; `rk=1` (`tick/pos.rs:586`: after a take the threshold = the level), `rs=0` (meta `rt_s: 0`), `rf=0.2` | in engine (fx = 240, not 300) |
| 8 | В-236 window counted from the pivot itself, not from confirmation | `fresh.rs:144` `t < ext + fw_min`, `ext` = `Level::ext_at` = the extremum minute of the last joined pivot (doc `fresh.rs:116`); `t < set` blocks entry before confirmation | in engine |
| 9 | В-237 a beaten pivot never enters a pair | `kd=0` default (kd block off value 0, `graph/v2.rs:421`; `params.rs:927`): `kx` (`levels.rs:466`) throws a broken pivot out of the free ones and of the members; graph 0221 has no kd block | in engine |
| 10 | В-254 base = R2 keys + nc24 = 190 000 | line `f190` = R2 keys (`tools/p42/tk803_fwd.py:37`) + `nc24=190000` + `s=2.5` over graph 0221; `nc24` read at `tick/sigs.rs:313`; meta `nc24: 190000`. A run config, not a built-in default: `Params::base` `nc24 = 0` (`params.rs:934`) | in engine (as a line) |
| 11 | В-255 base stop 2.5 % per lot; page leverage 5 | `s=2.5` (meta `s_pm: 2500`); the stop is taken from each lot's own entry price (`tick/pos.rs:142`). Leverage 5 is no engine key: a page parameter (`LEV` / `TK_LEV` in `tools/p42/tk856/run.sh`) | in engine (stop); leverage outside the engine |
| 12 | В-256 skip signals 00:00–03:59 GMT+4 | `night_s0004` (`ftab.rs:24`, hour of UTC+4 in 0…3, 04:00 not) → column `h3n` (`ftab.rs:30`) → keys `fa=h3n fo=hi fv=0.5 fu=1` + `--ftab @hot` (meta `filt: h3n, hi, 0.5, fu true`). In line `f190c`, NOT in line `f190`; a run without these keys has no night skip | in engine (as keys) |
| 13 | В-257 skip an overheated coin (n60 ≥ 1.25 × nc24/24) | `HOT_N = 1.25` (`ftab.rs:16`), `hot_h3` (`ftab.rs:89`) = `n60 / (nc24/24) ≥ 1.25`, the same column `h3n`; `fu=1`: the skipped candidate uses up its level (`tick_cli/compute.rs:298`, `:782`) | in engine (as keys) |
| 14 | В-262 forward switch K5N ↔ K0N after ≥ 60 forward skipped signals | no key: a decision gate on forward days (card status running); the bot runs both lines (`variants.txt`: `f190`, `f190c`) | no engine rule |

Counts: in engine 10 (1, 2, 5, 7, 8, 9, 10, 11, 12, 13), differs 3 (3, 4, 6), no engine rule 1 (14).

Three differences to the coordinator (a research fork is the coordinator's and the critic's, В-165; no run is proposed here):
- **В-233 portfolio line** (pause 3 min, no common pause, no position cap) is not the base's: the base runs `c=5`, common pause on (4 stops in 10 min → 60 min), `p=3`. The `p=1` column of preferences 44 is the only place where the cap is shown.
- **В-195 / В-196 «trading near the level» and «touch of the fresh level»**: not checked in the base (`fm`, `fc`, `ft` = 0); the time window from the pivot stands in. В-234 replaced the trading test by time for the В-233 form (проторговка / range); that В-195 and В-196 were never re-said is my reading of the cards.
- **В-234 `fx`**: 240 min in the base against 300 in the card (the owner left it open: «по факту посмотрю по сделкам как лучше»).

## 2. Skills audit: `poteto-mode` (SKILL, 3 playbooks, 2 references) and `benchmark-checklist`

**15 stale or wrong items fixed** (measured by reading every file against the tree, the agent files and the digest; the dead references were checked against `.claude/skills/` and the skill list):

| # | file | defect | fix |
|---|---|---|---|
| 1 | `poteto-mode/SKILL.md` | «in the memory index before 11.12» (the index is gone) | rewritten: the one home of each rule |
| 2 | `poteto-mode/SKILL.md` | «No fast tier unless a person is blocked» against «No fast tier» (В-281, `orca-runtime.md`) | «No fast tier (В-281)» |
| 3 | `poteto-mode/SKILL.md` | «byte-for-byte gate (AGENTS.md)»: AGENTS.md has no such rule | pointed to `playbooks/landing.md` step 3 |
| 4 | `poteto-mode/SKILL.md` | «the benchmark-checklist skill»: it is not in the skill list (`disable-model-invocation`) | «read the file» |
| 5 | `poteto-mode/SKILL.md` | «all children are Claude; Codex is not used»; the role list lacks the turbo-critic | Codex line removed; roles → `orca-runtime.md` |
| 6 | `landing.md` | «Subject in Russian»: 7 of 8 task-branch commits among the last 25 are English (В-151) | rule matches practice |
| 7 | `perf-issue.md` | dead references: skills `how`, `architect`, «control skill», «sequence-verifiable-units», a «Subagents section», a model string `claude-code claude-sonnet-5-5 high` | rewritten to `executor` + `benchmark-checklist` |
| 8 | `perf-issue.md` | «Cite the measurement in the PR» (alpha has no PRs) | the card's Algorithm line |
| 9 | `refactoring.md` | dead references: `how`, `architect`, `figure-it-out`, eight `principle-*` skills, the «Subagents section», the model string | the principles written plainly |
| 10 | `refactoring.md` | «Rebase into small ordered commits» against «Workers never rebase» (`landing.md`, Programs 4) | «Order the commits» |
| 11 | `benchmark-checklist` | «written for Cursor, running in Orca» | Orca only |
| 12 | `benchmark-checklist` | «Keep a PR body to one primary number» | the card's result line |
| 13 | `benchmark-checklist` | «Hillclimb playbook» does not exist | removed |
| 14 | `benchmark-checklist` | «report the median» (timings) next to the repo's «never a median» (strategy), and «at least 5 runs» against engine passes of hours | clarified: timings only; the repeat count goes into the card, runs at a batch boundary on srv |
| 15 | `orca-runtime.md` | a model column that repeats the agent frontmatter (a second source of truth) | column removed |

**26 duplicates replaced by pointers** (a pointer names the home and adds no condition): `owner-rules.md` 6 rows (one plan one batch, no waiting, the algorithm line, the 15-minute pass, merge SHA, master CI — the last two now in `landing.md`); `poteto-mode/SKILL.md` 7 (who decides, reply form, language and verbatim, silence and report, deadline, FORBIDDEN list, autonomy-delete); `landing.md` 5 (tests, force-push and tags, ≤ 3 children, escalation list, owner reply form); `orca-runtime.md` 5 (title format ×2, children cap, report hook, verbatim); `alpha-research/SKILL.md` 3 (Gate 0, roles, tables).

Not changed on purpose: the performance mantras, the pin / equivalence steps of refactoring, the program section of `landing.md`, the seven benchmark questions (measured against the repo rules: no contradiction left).

## 3. One home per rule

Method: every item of `.claude/preferences.md` (45 items) plus every rule of the digest, RULEBOOK, AGENTS.md, the agent files and the two skills that has a twin in another file was written as a row (`rules-homes-2026-12-12.tsv`: id, rule, files holding it before, files after, home). An operative copy = a file that states the rule as an instruction; a pointer (names the home, adds nothing) is no copy; a hook enforces its home and counts only where it IS the home. Files: P preferences · D digest · A AGENTS.md · R RULEBOOK · E executor · C critic · T turbo-critic · V verifier · L light · Rd reader · K poteto SKILL · O owner-rules · N orca-runtime · G landing / playbooks · Q alpha-research SKILL · F agent frontmatter · H hook.

| | before | after |
|---|---|---|
| rules tabulated | 57 | 57 |
| operative copies (files holding the rule) | 178 | 58 |
| rules with > 1 operative copy, preferences.md counted | 57 | 1 |
| rules with > 1 operative copy, preferences.md not counted (words only) | 42 | 1 |

The one rule left with two copies: models and effort (R26) — the agent frontmatter plus the `orca worker-start` command line in `orca-runtime.md`, because an Orca worker session does not load the frontmatter. Homes after: digest 20 rules, RULEBOOK 14, AGENTS.md 8, hook 4, executor.md 4, owner-rules.md 4, landing.md 2, agent frontmatter 1.

What changed: `.claude/preferences.md` — all 45 items end with «→ home» (the owner's words untouched; the header says the home wins on a difference); `AGENTS.md` — the two main-order paragraphs became a pointer to digest 1–2, the proof of tests-once moved in, the П-42 frame sentence points to RULEBOOK, the stale «Work in bb» opening line fixed, the merge sentence points to `landing.md`; `docs/research/RULEBOOK.md` — 14 restatements of digest rules became pointers (header orders, target rung, verbatim, approval, card line, roles, search mode, cause, «yes», claims, line 1, monthly table, labels; one money-units pointer added); the digest (outside git, diff in `digest-diff-2026-12-12.txt`) — items 7, 11, 12, 19, 22, 24, 26, 27 reduced, numbering kept; `executor.md` 3.3 → 2.0 KB; `critic.md`, `verifier.md`, `turbo-critic.md`, `light.md`, `reader.md` — duplicates → pointers.

Not tabulated (single copy or out of scope): the rest of RULEBOOK's bullets that exist once, the digest lines 19, 25, 28, 30–32 (one copy each), `CRITICAL-THINKING.md` (an essay and a paste-into-briefs checklist that restate RULEBOOK §2 / §4 by design — derived, edit RULEBOOK first), the situational memory files, `docs/COMMANDS.md`, hook texts.

Verification: `python tools/kb.py check` 0 problems (in the card); hooks and their tests are not touched.
