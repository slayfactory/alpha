# TK-1073 — turbo-critic: the workflow-cleanup plan (В-311, В-312) attacked before more is built

14.12.2026, ≈ 04:30 GMT+4. Read-only. Verdict: **FIX** — the plan keeps its direction, 5 of its 12 parts change, 1 is dropped, 4 things are missing.

Owner words (14.12): «что нужно сделать для того чтобы у меня был четкий гладкий воркфлоу, без костылей, как его доделать и допилить» · «мне не нужны бестолковые записи в память или обещания мне нужно чтобы это работалоне с вероятность а работало» · «ок делай только без костылей» · «а чё ты конкретно делаешь? ты выдрачиваешь воркфлоу по какой то инструкции которая у нас? или сам сделал план воркфлоу и его натягиваешь».

Answer to his last question, from the counts below: the plan is the coordinator's own. Of 12 parts, 0 cite a poteto-mode playbook step and 0 cite the Claude Code documentation; 3 playbook rules are contradicted and 5 native features that do the same job were not used.

Scope vs owner words: the 7 items of the brief, one record file, nothing else written or committed; not done — T3 Code documentation (not found in one search), per-hook false blocks by content (the block log stores no text).
Speed first: stdlib scans only — 4 passes over the block log, 5 over the 51 child transcripts and the coordinator transcript of this session (seconds each), 9 documentation fetches; no suite rerun, no engine.
False positive: the plan's «it works» is carried by one night and one kind of work — 15 of 15 tasks are workflow machinery, 0 are research; the headline «127 blocks, safety 42» holds 37 rows of two test sessions (29 % of the 127, 88 % of the 42); the cleanup added lines: hooks + landing scripts 3 580 → 3 690 (+3 %), rule text +16 lines, 0 preferences items deleted.
False negative: four steadier variants were never on the table — the native child cap (1 settings line against 528 lines and a lock race), a git `reference-transaction` gate (sees the ref, not the command text), the playbook's own queue file and «verifier only for high-risk units», touched-module tests at landing (owner 29.11). Their cost: the «+1 by load» still needs a counter; the git gate needs a throwaway prototype first; none is proven here by a run.

## 0. The coordinator's numbers, checked

| his number | measured now | note |
|---|---|---|
| 127 hook blocks, 10 sessions | 240 rows, 12 session ids; **180 real rows in 7 real sessions**, 60 rows from 5 fake ids (`s`, `x`, `t`, `x1`, none) | tests / hand probes write into the live log; at the 127-row cut 37–40 rows were fake |
| safety 42 | 17 real (records-file guard 8, trunk-move 4, raw merge 2, force-push 2, child limit 1) | 37 of the 42 are test rows of 13.12 22:17–22:30 |
| child report form 31 | **92 real = 51 % of all real blocks** | child-report 37, child-items 23, record-lines 19, child-wall 11, child-precheck 2 |
| brief form 23 | 24 real (20 more are test rows) | |
| reply text 23 | 39 real, of them 18 «length» rows are soft (nothing returned) → 21 hard | |
| form = 77 of 127 (61 %) | **155 of 180 real (86 %)** | the form share was understated |
| 9 landings ≈ 1.7M child tokens, 16 verifier runs | 13 landings (+2 in flight), 51 children: 4.81M new tokens (input + cache write + output) and 94.5M cache read; 29 verifier runs = 1.34M new (28 %); the coordinator itself 0.73M new + 59.6M cache read over 305 turns | units differ from his count; not the same measure |
| suite 263 s parallel | not re-measured | one run on a shared PC (card of TK-1065) |
| 128 rule lines: 46 / 25 / 25 / 29 / 2 | matches the card on the branch (+1 «claims a hook, none») | its verifier returned it: «rank 2 wrong», one «duplicate» is not → ±1–2, not landed |

Wall time executor start → merge, 13 tasks: median 21 min (6 … 106). Executor slots in the 210-minute child window: 0 live for 52 min (25 %), 4 live for 10 min; mean 1.41 of 4 (35 %). All children: 5 live for 1 min.

## 1. Plan vs his 14 points

| # | his words | what the plan gives | status · count |
|---|---|---|---|
| 1 | «постановщик > исполнитель > проверяющий > постановщик» | verifier LAND keyed by SHA, landing gate | served by mechanism · 13 landings, 29 verifier runs |
| 2 | «новые вводные … менять вид и формат процессинга. И это должно быть учтено оркестратором» | prompt-time list of live children + Stop refusal with the escape «Исполнителям: не касается — …» | label only · 1 block; the escape always passes. «Менять формат процессинга» is not served: cutting two brief lines cost a full task (190k new tokens, 17 min) |
| 3 | «не более 4 исполнителей +1 плавающий в зависимости от нагрузки» | hook counts **all children**, any role | mechanism, distorted · 29 verifiers took slots; ceiling reached 11 of 210 min, 65 % of executor capacity idle |
| 4 | «сперва думаем о скорости тестов/бектестов/чего угодно … аксиома» | a `Speed:` brief line, a «Speed first» record line, the full suite made parallel | label, distorted · `Speed: n/a — x` always passes; 44 of 50 children had the final report refused; the full suite runs at every landing against his 29.11 words |
| 5 | «если задача маленькая и загрузки немного, … двумя исполнителями» | optional `Split: 2 of 2` | served as said · used once in 15 tasks |
| 6 | «сообщающиеся сосуды» | `vessel` field in the hypothesis bank | served (memory) · 333 of 419 rows assigned, 86 unassigned |
| 7 | «наличие в рассуждении критика двух осей» | hook requires two labelled lines | label only · the hook sees the labels; «Q4», «P-42» count as numbers (verifier note) |
| 8 | «критическое мышление - документ созданный моделью фейбл» | untouched; children are told to read it | text only · opened by 0 of 2 critics, 2 of 29 verifiers, 3 of 17 executors tonight |
| 9 | «прогрессивная память» | staleness gates, handoff-from-cards (queued) | partly · his own definition is open («надо делать анализ заново»); 104 of 505 decisions reach a rule home |
| 10 | «запрет на словесные постановки и обещания» | regex of 8 phrases on the final reply | label only · 0 fires; hard-checked rule lines 22 of 128 (17 %) |
| 11 | «мне нужно выйти не на прибыль - а найти то, что будет устойчиво» | nothing beyond #6, #7 | not served · 0 of 15 tasks; his definition of stability still unasked; his 3 tasks untouched |
| 12 | orchestrator model and effort are his | no setting | served · but «(now Opus 5.5 high)» stands in 2 files and is already stale |
| 13 | executor Sonnet xhigh «или в некоторых случаях когде не касается счетов - хай» | `Type: edit` → high is **required**, xhigh refused | distorted · 16 of 22 executor spawns at high (73 %): his exception became the default |
| 14 | own servers | nothing | not served · the landing suite (script default, 13 landings) and all 51 children ran on his PC |

Sum: served 4 (1, 5, 6, 12) · partly 1 (9) · label or text only 4 (2, 7, 8, 10) · distorted 3 (3, 4, 13) · not served 2 (11, 14).
Parts that serve none of the 14 (coordinator's taste): stage 7 (spec generator) whole; inside other parts — the `Type:` line, the docs-weight classes, the records-file guard, the full suite at landing, the send-probe file.

Framing check — whose words are inside the measure:

| his word | definition used | whose | decisive |
|---|---|---|---|
| «исполнителей» | every child, verifier and critic included | ours | yes → owner question A |
| «не касается счетов» | `Type: edit` (code / document / config) | ours | yes → owner question B |
| «нагрузки» | PC free RAM ≥ 4 GB, CPU < 70 % | his 13.12 words, thresholds ours | no |
| «сперва думаем о скорости» | a line present in the brief and the record | ours | yes: a label, not a time |
| «учтено оркестратором» | a line present in the reply | ours | yes |
| «обещания», «словесные постановки» | 8 phrases; «постановки» not covered | ours | yes |
| «без костылей» | «one hook source» | ours | yes: machinery +3 % |
| «устойчиво» | a vessel tag | ours, his definition open | yes |

Owner questions (through the coordinator, exact): A «Лимит 4 — это исполнители, а проверяющие и критики сверху, или все дети вместе?» · B «"Не касается счетов" — это любые расчёты в коде или торговые счета?» Until answered, run his reading beside ours: count executors only; edits of counting code at xhigh.

## 2. Crutches, both axes per hook family (real rows, 11–14.12)

| family | real blocks | false positive (blocks right work) | false negative (misses the wrong) | do |
|---|---|---|---|---|
| child report form | 92 | 44 of 50 children refused at least once (first-pass 12 %); 66 refusals, after them 8 tool calls in 166 turns → ≥ 58 were rewording only; cost 0.5M new tokens (10 % of child spend), 10.1M cache read | 62 of 130 children break silence, unseen; a wrong number in 5 neat lines passes (two reports tonight, caught by verifiers) | **delete** wall, pre-check, words-per-line as blocks; keep what a machine reads (verdict token, branch, SHA, card path) |
| brief form | 24 | not counted: the log holds no text | the label is trusted (`Type: edit` + run words passes); `Split: none — x`, `Speed: n/a — x` always pass; the quote check sees «…», not whose words | effort by agent file (below) → delete spawn-effort, spawn-type; Split / Speed counted, not blocked; keep quote and thesis |
| reply text | 39 (21 hard) | each hard block = a repeated reply in his chat, ≈ 5 a day | «length» is soft: 18 over-long replies reached him unblocked while AGENTS lists it as a block; the before-display route was used in 3 of 305 turns | after stage 4: plain-text owner replies refused, or stage 4 catches only what volunteers |
| trunk and landing | 16 | 1 of 1 measured here: a read-only `grep` + `ls` of mine was refused by the records-file guard; a commit inside another worktree is refused (queue item) | by construction — the gate parses command text: verifiers found 2 bypasses in one night (env skipped the gate; a test command of `true` landed a failing test) | move the invariant into git hooks (§4), then delete both text parsers |
| child limit | 1 | not counted | counts roles he did not name; says nothing about idle slots (52 min at zero) | native cap + a thin counter |
| ssh-poll, long foreground | 8 | not counted | 20 wait-tool calls by the coordinator are outside it (what the tool does: not verified) | keep |
| research gates (thesis, critic, axes) | 2 | axes demanded on non-research records → «n/a» lines | presence of a line, not the reasoning | keep; they guard #6, #7, #11 |

Guards over guards, measured: (1) the queued hook «no `LAND_*` env on a landing» guards 8 env knobs of `tools/land.sh` — delete the knobs; the handoff's own workaround uses one as the standard path. (2) Two landing scripts (253 + 79 lines), two gate modules (198 + 349), two record files, two dispatchers registered (user + project, one silences itself), two cleanup modes (`--cleanup`, `--sweep`). (3) The docs-weight tail exists because a card line voids the LAND: 4 verifier runs tonight re-read one card line (73k tokens). (4) Lock + retries + stale-lock removal around a counter a native cap makes non-critical. (5) ≥ 10 escape lines for ≈ 35 hook ids — every escape is a hook that cannot judge. (6) Tests write into the live block log.

Measured on this record itself: the SubagentStop record check refused my final report (1 of 1) — `shared_checks.py:94` matches a path without spaces, so the absolute path of a record under `C:\visual projects\…` is never opened and the four lines standing in the file count as missing; a relative path passes. A false block for every child that follows the rule «absolute paths in the final report».

## 3. Plan vs poteto-mode

1. `landing.md` step 3, AGENTS «Checks», preferences 38 (owner 29.11: «гоняем один раз … только то чего касались»): tests of the touched module, no full pass before a merge. `tools/land.sh:227` runs the full suite on every non-docs landing (added 13.12); stage 2 made it parallel instead of removing it. 13 of 13 by the script's default (per-landing logs not read).
2. `landing.md` Programs 5: «a separate verifier only for expensive or high-risk units; one cheap VERIFY command the worker runs». The plan knows two weights only (task card ≤ 40 lines / everything else).
3. `SKILL.md:16` «do small work yourself, spawn only > 15 min» against `SKILL.md:37` (small task → 2 executors): one file, two rules. 10 of 17 executor runs were under 15 min.
4. `landing.md` Programs 1–2: a plan file with a box per unit and evidence, a queue `data/orchestrate/<slug>/units.tsv`. Unused (the directory does not exist); the state went into an untracked handoff, and the plan queues two generators (handoff from cards, spec from a registry) for what the playbook solves with one table.
5. `SKILL.md` «Plan and batch»: revision first, what is new, the cost. В-311 has 7 one-line stages, no cost, no revision.
6. Duplicates of playbook text in hooks: replan after two retries (Programs 6 ↔ spawn-replan), one writer per branch (↔ path clash).

## 4. Custom mechanism vs native

| custom | native | source |
|---|---|---|
| child limit (528 lines, lock race, 4 fail-open paths queued) | `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` — the Agent tool refuses past the cap, v2.1.217+ (installed 2.1.345); resumed children and T3 `delegate_task` are outside it | docs: https://code.claude.com/docs/en/env-vars · https://code.claude.com/docs/en/sub-agents |
| «children never spawn children» in 6 agent files | `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH=1` | docs: https://code.claude.com/docs/en/env-vars |
| effort by `Type:` line + hook on an Agent `effort` argument | frontmatter `effort`, `isolation: worktree`, `skills`, `hooks`, `maxTurns` per agent file → two files (`executor` xhigh, `executor-high`) | docs: https://code.claude.com/docs/en/sub-agents. The call-level `effort` argument: not in the docs — not verified; accepted without a schema error in 13 of 13 calls; whether it changes anything: not counted |
| related cards into a brief (memory 1) | `SubagentStart` `additionalContext`; `PreToolUse` `updatedInput` replaces the whole input | docs: https://code.claude.com/docs/en/hooks. Works in T3: 1 of 1 — my own start carried such a context |
| handoff file + memory pointer (memory 3) | `SessionStart` (startup / resume / clear / compact) adds stdout or `additionalContext`; `CLAUDE_CODE_AUTO_COMPACT_WINDOW`; `autoMemoryEnabled` / `CLAUDE_CODE_DISABLE_AUTO_MEMORY`; a `@file` import in CLAUDE.md | docs: https://code.claude.com/docs/en/hooks · https://code.claude.com/docs/en/env-vars. 0 SessionStart and 0 SubagentStart hooks are registered today |
| reply check before display through `send_to_user` | none blocks text before display: `Stop` blocks after; `MessageDisplay` only replaces on-screen text, «no decision control». `PreToolUse` does fire for MCP tools | docs: https://code.claude.com/docs/en/hooks. Whether T3 renders `MessageDisplay`: not verified |
| owner-input relay | `UserPromptSubmit` `additionalContext` (already used); no native «must relay» | docs: same page |
| landing gate by parsing shell text | permission deny rules are «not a security boundary», the docs send you to a hook; git itself: `reference-transaction` is «invoked by any Git command that performs reference updates», non-zero in «prepared» aborts; `pre-push` can block | docs: https://code.claude.com/docs/en/permissions · https://git-scm.com/docs/githooks. That the hook can read the new commit's parents in «prepared»: not verified by a run |
| judgment rules as label checks | hook types `prompt` / `agent` (a model judges) — native but probabilistic, the same thing as a critic | docs: https://code.claude.com/docs/en/hooks |
| statusline, T3 Code features | — | not verified: official T3 Code documentation not found |

## 5. Where it still depends on remembering (survives the plan)

1. Answering through the send tool — 3 of 305 turns.
2. `install.py` after a landing — 2 installed files differ from the repo now.
3. Running the landing after a LAND; picking up children after a context change «by branch».
4. The handoff content; card «State» filled in 54 % of task cards.
5. The brief's labels (`Type`, `Split`, `Speed`) and whose words stand in «…».
6. Relay relevance (escape line). 7. Sending a study claim to a critic before the owner.
8. The seven moves: 0 of 2 critics opened the document.
9. «His tasks never wait»: 3 of his tasks untouched through 15 workflow tasks, executors idle 25 % of the time.
10. PC load: `-n auto` at each landing; the «≤ 2 python processes» rule claims a hook, none exists.
11. Child silence: 48 % break it. 12. The promise ban: 8 phrases.
The number: after the plan 22 of 128 rule lines are hard-checked (17 %), 24 partial or soft, 50 stay text (25 checkable, 25 judgment). For the 25 judgment rules no hook can meet «не с вероятностью»: the only mechanism is a second reader. A label hook on a judgment rule leaves the probability where it was.

## 6. Cost

- Catches: 29 verifier runs → 12 RETURN, 10 with a real defect (8 in guard code written the same night, 2 wrong counts in reports), 2 card text; 9 of 15 tasks returned on the first pass (60 %). 134k new tokens per real catch. Misses: at least 1 — a landed change broke every later landing (interpreter without pytest).
- Not paying: report-form refusals 0.5M new tokens + 10.1M cache read, 166 turns, ≥ 58 of 66 changed wording only; 4 verifier runs for one card line; the full suite, up to 13 × ≈ 263 s on the PC.
- The question the catches answer: «does a second model find defects in fresh hook code» — yes, often. The question asked — is the process net positive for his research — not counted: no research task ran.
- Cheapest process that keeps the catches: executor → one verifier on any code diff (different model, SHA-keyed) → landing with touched-module tests; no report form beyond verdict + branch + SHA + card; no verifier for a card-only tail (landed). Expected saving ≈ 10 % of child tokens and ≈ 4 min of PC time per landing: model, not measured.

## Plan parts → keep / change / drop

(The 12 are my split: 7 stages + 3 memory + limiter + landing repair; the coordinator's list of 12 is not written in В-311.)

| # | part | verdict | count |
|---|---|---|---|
| 1 | one hook source (landed) | keep; finish | −559 lines in the alpha file, +376 elsewhere; two dispatchers still registered |
| 2 | landing weight + parallel suite (landed) | **change** | full suite contradicts owner 29.11; 13 of 13; landing scripts 254 → 547 lines |
| 3 | brief by script, lines cut (half landed) | **change** | 24 brief blocks; replace `Type:`→effort by two agent files, Split / Speed soft; no builder script |
| 4 | reply check before display (landed 04:08) | keep, close the hole | 21 hard reply blocks in 4 days; tool used 3 of 305 turns |
| 5 | memory staleness gates (landed) | keep | 12 of 60 replace relations were declared; cost 4 ritual verifier runs, since fixed |
| 6 | sweep + text-only rules | keep sweep; **change** triage into a deletion pass | 76 merged branches; 50 rule lines stay text; ≈ 12 deletable by the triage's own list (2 dead + 8 preferences duplicates + 2), the 19 agent-file restatements stay |
| 7 | spec generated from a registry | **drop** | serves 0 of 14 points; `rules.csv` is the registry |
| 8 | memory 1: cards into a brief | **change** → `SubagentStart` context | 0 such hooks today |
| 9 | memory 2: vessels (landed) | keep | 333 of 419 assigned; 22 `chron.py check` errors still red |
| 10 | memory 3: handoff from cards | **change** → `SessionStart` + the playbook queue table | handoff and landing rules collide today |
| 11 | limiter hardening | **change** → native cap; drop the child-END follow-up | 1 block in 4 days; 37 of 600 lost under load before the fix |
| 12 | landing script repair, one script | keep, first | every landing refused without an env override |

## Queue, reordered

Best working variant first: the verifier loop stays as is — it is the part with measured catches. One caveat that changes the decision: every count here is one night of hook work; on engine runs the Wall / Pre-check / Thesis lines may catch real things (not counted) — so form checks go soft with text logging for two days and are deleted by count, except the full suite at landing, which contradicts his words directly.

1. His tasks TK-1054 part 2, TK-1055, TK-1056 into the free slots now (other files than the hooks; 65 % of executor capacity idle) + owner questions A, B and his definition of stability.
2. Finish the landing repair; in the same change delete the `LAND_*` knobs and switch the landing check to touched-module tests. Replaces the queued «no `LAND_*` env» hook.
3. **Missing:** the block log stores the refused text and no test rows (60 of 240 today). Without it every «delete this hook» stays not counted.
4. Deletion pass, net-negative lines: report-form blocks, Split / Speed blocks, effort by agent file (also closes «`Type: edit` with run words»), the ≈ 12 dead / duplicate preferences lines, the stale «now Opus» clause, `SKILL.md:16` against `:37`.
5. Throwaway prototype: the trunk invariant in git `reference-transaction` + `pre-push`. If it holds — one landing script, both text parsers deleted, the «commit in another worktree» block disappears.
6. One settings edit: native child cap 5 and spawn depth 1, `SessionStart` (state from cards and the queue table), `SubagentStart` (related cards; the seven moves for critics).
7. Stage 4: refuse plain-text owner replies, or accept that it is voluntary.
8. `chron.py check` 22 errors, then `known` columns — the only queue items that serve #6 / #11.
9. `--sweep --apply` in the background, any time.

Drop: the spec generator · the limiter child-END task · the `LAND_*` hook · an «idle slots» rule (a label again; the remedy is item 1).
Missing besides item 3: `install.py` as a step of the landing itself · the landing suite off his PC (point 14; whether it passes on srv: not counted) · a cost line and a stop line for the plan (playbook Programs 5: stop spawning at ≈ 70 % of the budget) · the plan checked against the documentation before each new mechanism.

## FIX list

- `tools/land.sh:227` → touched-module tests by diff path; `:16-17,227-228` → constants, no env knobs.
- `tools/portable-workflow/hooks/workflow_hooks.py:674` → log the refused text; tests and probes never reach the live log.
- `tools/portable-workflow/hooks/workflow_hooks.py:242,339` + `shared_checks.py:352,614` → wall / pre-check / words-per-line soft, then delete by count.
- `.claude/settings.json` `env` → `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`, `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH`; `hooks` → `SessionStart`, `SubagentStart`.
- `.claude/agents/executor.md:5` → `isolation: worktree` in frontmatter; a second file with `effort: high`.
- `tools/portable-workflow/hooks/child_limit.py:309` → count per his answer to A; `:352` stays fail-open only under the native cap.
- `kb/decision/В-311.md:36` → stage 7 dropped. `.claude/skills/poteto-mode/references/t3-runtime.md:29` → remove «(now …)». `.claude/skills/poteto-mode/SKILL.md:16,37` → one rule.

## Development

- What works and why: the independent reader. A second model on a SHA found 10 real defects in 29 runs; the hooks found none of them. The SHA-keyed LAND, the single hook source and the vessel field are sound bases.
- What part of the form checks may still work: the «items» line (forces an explicit «not done») and the thesis line on runs — keep both alive under text logging; they are outsiders, not dead.
- Next variants: (a) git-level gate prototype; (b) native cap + thin counter, with executors-only counting as his reading; (c) the child writes only the card and the hook reads the card — no report form at all; (d) the landing check on srv; (e) the playbook queue table as the single state, read by `SessionStart`; (f) a `prompt`-type Stop hook for the judgment rules, measured against the critic on the same 20 replies — probabilistic, so only as a comparison.
- Not checked: T3 Code's own features; whether the call-level `effort` changes a child; any research-task night; the content behind 179 of the 180 real blocks.
