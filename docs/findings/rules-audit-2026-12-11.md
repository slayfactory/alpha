# Standing-rules audit — 11.12.2026

Goal: rebuild the rule system. What code can check → hook; the core → one digest loaded whole; duplicates and dead → archive.
Owner (11.12): «ну вот постоянно складывалось в память и память проебывалась» · «да перестройка и валидация. надо не надо.»
Cause: only the `MEMORY.md` index (90 lines, 11.6 KB) loads each session; a rule body is read only if the model opens the file (measured by the critic: a memory body opened in 2 of 404 sessions of a week).
Status 11.12 (TK-1006): the critic's FIX list of part A applied (12 rows, hooks kept / dropped, the validation section); the rebuild is done — digest, agent files, skill references, hooks, preferences marks.

Read in full (measured): 89 memory files (139 KB), `.claude/preferences.md` items 0–48, `AGENTS.md`, 5 agent files, `alpha_hooks.py`, `.claude/settings.json`, global `~/.claude/hooks/alpha_one_build.py`, git `pre-commit`. kb checks: В-269, В-271, В-272, В-279, В-104, TK-1005.
Sources key: `m:` memory file · `p<N>` preferences item · `A:` AGENTS.md section · `ag:` agent file · `hk` alpha_hooks.py · `kb:` card · `sk:` skill. Memory files whose rules are split across rows appear in several rows; every one of the 89 files is in at least one.
Verdicts: DOC = the hook was dropped by the critic, the rule stays in AGENTS.md / the preferences header. HOOK (exists) = already enforced by `alpha_hooks.py` / global guard / pre-commit. `H<n>` = a hook of the section «Hooks: kept, dropped, implemented». «(pages)» after SKILL = a section of the skill's `references/owner-rules.md` (the planned skill `owner-pages` was not created: two rules do not need a new skill listed in every session).
«—» in the date column = no owner quote recorded in the source (incident or coordinator note).

## Table

| id | sources | rule (≤15 words) | owner quote date | verdict | why (≤12 words) |
|---|---|---|---|---|---|
| E01 | p0, A:MAIN ORDER, m:no-agreeing-by-default | Never agree because the owner said so; first line = agree/disagree/partly WITH the number | 11.12 (В-277) | CORE | judgment on every reply; opener regex H6 is only a proxy |
| E02 | p0a, A:ORDER В-278, m:framing-kills-hypotheses, CRITICAL-THINKING.md | Critical thinking is not distrust: parts first, nearest variant, opposite direction, count not opinion | 11.12 (В-278) | CORE | stands above research; Fable framing audit named seven defects |
| E03 | m:search-to-find-not-kill | Search mode: best working candidates first; Holm is info only; develop a partial hit | 07.12, 09.12 | CORE | not a DUP (critic): «parts first» ≠ «a partial hit is developed»; digest line 2 |
| E04 | p46, m:good-facts-not-guilty, m:no-stop-devaluation, m:audit-nitpick-everything (05.12) | Good result first, one caveat line; skip filters by stop enrichment; «no» attacked like «yes» | 05.12 | AGENT: critic + SKILL: alpha-research | critic: the stop-enrichment rule goes to critic.md and the skill; H6c dropped (prefs 47–48 contradict the regex) |
| E05 | p45, m:audit-nitpick-everything | Attack every result before report: method artefact, blind check, list of what was not checked | 02.12 (В-247) | CORE | attack on substance is judgment; critic agent carries it for children |
| E06 | p6, p45, ag:executor | Card holds «Algorithm: variants — measurement — chosen — because» and «Weak points»; else report returned | 02.12 (В-247); В-170 | HOOK (H1) | pre-commit can see both sections missing in a task card |
| E07 | p43, m:causes-before-verdict | No «better/worse» before the cause: mechanism by trades → 1–3 fixes → then compare | 01.12 | CORE | a one-setting run is not a result (TK-812) |
| E08 | m:fix-engine-not-kill-trades | Bad trade: deviation from owner's rule → cut its loss → turn positive; filters last | 30.11 | SKILL: alpha-research | trade-review task type only |
| E09 | m:owner-tunes-in-builder | Owner idea: critic reads his words, defaults from P&L-blind stats, one prereg run vs base | 29.11, 01.12 | SKILL: alpha-research | fires when an owner idea becomes a builder key |
| E10 | p47 | Check a new rule in 3 stages: alone → each lever → combinations; count trials | 06.12 (В-261) | SKILL: alpha-research | every rule-check brief names the stages |
| E11 | В-264, hk CHECK, m:two-axes-four-cells, m:owner-proposals-under-critic | Every verdict sits in TP/FP/TN/FN with its checks; attack «works» and «doesn't» | 07.12 (В-264), 09.12 | HOOK (exists) | UserPromptSubmit injects CHECK when a child result arrives |
| E12 | p48, m:owner-proposals-under-critic (07.12) | Every claim: n vs expected count, split chosen after outcomes?, splits looked at, top-3-out | 06.12, 07.12 | AGENT: critic, verifier | add to both files; else label «фрейминг» |
| E13 | m:claims-through-critic, m:owner-proposals-under-critic | Any claim about a study goes to the critic first; never invent a child's rationale | 08.12, 07.12 | CORE | coordinator-only; code cannot tell a claim from a sentence |
| E14 | A:Research, m:research-rules (protocol first) | Trading conclusion: protocol before run, noise and trials in report, verdict by pre-set rule | 25.09 | SKILL: alpha-research (carried) | skill already holds the five gates; memory copy duplicates |
| E15 | m:research-rules (claims = what was computed) | Name scope of an inherited conclusion; restate and credit owner's idea; no estimates | 24–25.09 | SKILL: alpha-research | tension: «never open with contradiction» vs E01; E01 wins |
| E16 | m:research-rules (per month, per coin) | Statistics per month and per coin separately; pooled only as extra column; bands from data | 24–25.09 | SKILL: alpha-research (carried) | skill's statistics section already says by months |
| E17 | m:research-rules (signal first) | Markout/event study with controls per month before any strategy form or backtest | 22.10 | SKILL: alpha-research | protocol step; not in the skill yet |
| E18 | m:research-rules (doubt negative verdicts) | «No edge» only after the verifier audited the method against the source idea | 24.10 | DUP-of E02 | same: a «no» is checked as hard as a «yes» |
| E19 | m:research-rules (event-level data) | No per-second aggregates; verdicts on them invalid; use event data | 25.10 | SKILL: alpha-research | data-contract step; a hook cannot see what a script aggregates |
| E20 | m:research-rules (known trials), p9 | After a grid never pick a new rule from the same cells; unseen data decides | 30.11 | SKILL: alpha-research (carried) | skill's selection-bias reference covers it |
| E21 | m:research-rules (selection, September block) | Variant passes only if «not minus» each month; new month computed for all variants together | 28.09 | SITUATIONAL | text itself says «not confirmed later»; M01 supersedes ranking |
| E22 | m:research-rules (episode search) | Convergence search: episode study, maker limit entries, no stop rules in the search phase | 08.11 | SITUATIONAL | arb/convergence era; arbitrage is off |
| E23 | m:research-rules (break-fix churn, flaky test) | No infra deploys while a count runs; flaky fix = A/B on failing run | 13.10, 08.10 | SKILL: poteto-mode | bug and infra work only |
| E24 | A:VESSELS, kb:В-276, kb:В-272, m:thesis-before-run | No run or recut without one-line thesis and a VESSELS row (ceiling counted before run) | 10.12; 11.12 (В-272) | HOOK (H4) | brief can be checked for Thesis and row fields |
| E25 | m:design-vs-owner-words-before-run (11.12), kb:В-272 | Run only when its data can SEE the object; a proxy is no first step | 11.12 (В-272) | CORE | critic also checks; one digest line with E24 |
| E26 | m:design-vs-owner-words-before-run (08–09.12) | Before a heavy run: plan vs owner's design, unit cost × count, data sanity, smoke slice | 08.12, 09.12 | AGENT: critic + digest | critic: the coordinator checks plan numbers against the owner's design himself; digest 6 |
| E27 | m:design-vs-owner-words-before-run (09.12) | A rule changed mid-run: find and kill every unit still implementing the old rule | 09.12 | SKILL: poteto-mode | run-control practice |
| E28 | m:tune-perception-top-down | Write the target top-down before a run; check accounting lens first; benchmark = plan element | 10.12 | SKILL: alpha-research | fires when a benchmark is shown; VESSELS.md carries the frame |
| E29 | m:risk-reward-first | Strategy task opens with stop, avg win/loss, WR, R:R, loss per stop; R:R<1 → fix stop | 19.11 | SKILL: alpha-research | first table of any strategy task; act, do not propose |
| E30 | m:horizons-match-trade-length | Windows and horizons on the trade-length scale (P-42: 5/15/30/60 min) | 22.11 | SKILL: alpha-research | protocol-parameter check; critic checklist item |
| E31 | m:one-line-not-sum | Judge and improve each P-42 line on its own; line combinations are not the fix | 21.11 | SKILL: alpha-research | lines are not levers (VESSELS adds levers) |
| E32 | m:ml-full-dataset-rules-as-features | ML brief: all candidate events, every feature plus rule parameters, no pre-filter | 21.11 | SKILL: alpha-research | ML tasks only |
| E33 | p11 | Data as on the exchange; first proposal is the exact model; simplify only if proven | В-172 | SKILL: alpha-research | model-design step |
| E34 | p23, m:our-code-first-not-network | «X broke» is a hypothesis until reproduced; cause = our code until independent proof of network | 16.11 | CORE | every «why failed»; tension: p23 says exclude environment first |
| E35 | m:chft-data-source | Before any «no data» on Binance book, liquidations, ticks check CHFT (key on srv) | 07.12 | SKILL: alpha-research | data step; owner had to point at it twice |
| E36 | m:pnl-simple-not-log | P&L in simple returns (short = 1 − c1/c0); ln only for labels | — | AGENT: executor | code convention; no owner quote recorded |
| E37 | m:p42-venue-binance | P-42 data = Binance only (aggTrades, bookDepth, exchangeInfo), never Bybit | 29.11 | AGENT: executor | one line in executor.md |
| E38 | m:auc-not-hit-rate | Model claim to owner = «из 100 сигналов верны N» + base rate; AUC only beside baseline | 10.12 | HOOK (H6) | regex: «AUC» or «угадывает N %» without «из 100» |
| E39 | m:read-cards-not-statuses | Read the card's Result/Verdict before calling an item open; never describe the bot from memory | 03.12 | CORE | stale statuses were wrong on 4 of 4 items |
| E40 | p9, m:research-rules (09.10), m:context-size-from-jsonl | Numbers only measured, labelled измерено/модель/догадка; no back-of-envelope; unscored → «не посчитано» | 09.10, 27.11 | CORE | every number; label presence is not reliably checkable |
| E41 | p9 (found-on-this-data) | Selection-found result flagged «найдено на этих данных»; gain by construction called so | — | SKILL: alpha-research (carried) | skill's selection section |
| M01 | p35, p48, m:owner-dollars-sharpe, В-263 | Every run: перехай (max days to new high), DD $ and %, WR, Sharpe, stop/minus streaks, R:R | 19.11, 21.11, 07.12, 08.12 | HOOK (H2) | card gate H2 + the 08.12 list added to executor.md; digest: first number = перехай, never compare by Σ $ |
| M02 | p48, m:owner-proposals-under-critic, m:four-levers-tradeoff, В-263 | Stops n·$ and small minuses n·$ as separate lines by month, with wins and NET | 07.12, 09.12 | AGENT: executor | already in executor.md; month table is a report spec |
| M03 | m:win-loss-separate | Avg win and avg loss each with count, stops split out; no mean per trade | 01.12 | AGENT: executor + digest | critic: «never a mixed mean per trade» was in no file; added to executor.md and the digest |
| M04 | m:owner-dollars-sharpe | Owner numbers in $ and % of margin, never bps; перехай column in every table | 19.11, 21.11 | HOOK (H5) | regex « bps» / « bp» in owner-facing text |
| M05 | p42, m:owner-dollars-sharpe | Position $1,500 = $500 margin × 3; $ per position, % and DD from $500 | 01.12 (В-238) | CORE | base of every $ figure; memory still says $250 |
| M06 | m:no-median-for-strategy, p47 | Sum + count + share in plus, never median; trade-by-trade list, top-3-out | 17.11, 06.12 | AGENT: executor, verifier + digest | critic: the old «carried in both files» was false (neither had the word); added to both |
| M07 | m:no-yearly-benchmark | Year or 2-year return is never a benchmark; monthly table with WR, Sharpe, %, stops | 06.12 | CORE | recurs; owner's wording «никогда … бенчмаркой» is the rule |
| M08 | m:owner-goal-smooth-monthly, kb:В-271 | Goal = smooth unleveraged %/month; ladder 2→3→4→5; a direction, not pass/fail | 09.12, 11.12 (В-271) | CORE | the bar every result is shown against; digest carries the В-271 wording (the NEXT rung with its deposit) |
| M09 | p12, m:default-fee-bybit-vip3, kb:В-269 | Fee Bybit VIP 3 (futures maker 1.4, taker 3.5 bps), Binance too; VIP 0 aside | 10.12 (В-269) | AGENT: executor | p12 spot 6.25/7.5 and refund clause predate В-269 |
| M10 | p39, m:equity-compound-percent | Equity charts: 100 % compounding, second axis % of $500 margin, non-reinvest dashed | 30.11 | SKILL: poteto-mode (pages) | chart tasks only; memory file still says $250 |
| M11 | p44 | Next to R2 and each P-42 variant also show the p=1 number ($1,500 total) | 02.12 (В-243) | AGENT: executor | a report column, no judgment |
| M12 | p31 | Run window = all data for all participants; shorter only with named reason | — | AGENT: executor | line in brief and report |
| M13 | p10 | Readiness only from the machine's counter in percent, never the executor's report | — | AGENT: executor | report spec; coordinator checks the counter |
| O01 | p4, hk, m:alpha-owner-business-answers, m:short-messages-verdicts-only | Answer to owner: Russian, ≤5 prose lines, one table ≤10 rows, number first | 21.09 … 11.12 (×8) | HOOK (exists) | Stop hook length_verdict; escape «Подробно по запросу:» |
| O02 | p4, p29, m:no-process-reports, m:no-idle-reports, m:alpha-owner-business-answers (22.11) | Child event with no result or decision → no owner text; no «Простой», «waiting», «ещё идёт» | 22.11, 27.11, 10.12 | HOOK (H6) | length hook still lets 4 lines through; word list closes it |
| O03 | m:lists-as-compact-table | Any list → one table (№ · суть ≤6 words · данные · статус) | 06.12 | DUP-of O01 | length hook already blocks prose lists over 5 lines |
| O04 | m:name-the-line-first | First words of a relayed result = its line in trading words; question answered first | 11.12 | CORE | code cannot know which line a result belongs to |
| O05 | p4, m:plain-words-no-task-ids | Plain trading words; never a bare task or decision number (TK-, В-, G-) | 03.12, 11.12 | HOOK (H5) | regex: bare id outside «…» and backticks |
| O06 | m:why-means-own-reasoning, m:alpha-owner-business-answers (30.11) | «Почему?» → own mechanism in 2–3 theses; no file paths, no «critic says» | 27.11, 30.11 | CORE | judgment; the task-id part is caught by H5 |
| O07 | m:answer-trade-questions-myself | Trade question → my own tick/level check; yes/no first, then mechanism and side cost | 30.11 | CORE | relaying executors' text is the failure |
| O08 | p41, m:term-buy-sell-side, m:alpha-term-prosadka, m:owner-glossary | Buy/sell = order side only; entry/exit = trade parts; DD, SL, WR, TP, BE; просадка ≠ пролив | 23.09, 30.11, 07.12 | CORE | one glossary line; a regex would hit ordinary words |
| O09 | m:owner-words-exact, p26, m:coordinator-context (02.10) | Quote owner verbatim; never «вы сказали»; never invent his approval or his number | 28.10; 02.10 | CORE | trust; only a human can verify a quote |
| O10 | p21, p25, p26, p37, m:owner-pages-design-first | Pages: mockup only for a new page; existing page straight to live; click-test before «готово» | 28.09, 16.11, 18.11, 29.11, 04.12 | SKILL: poteto-mode (pages) | fires on page tasks only; no such skill exists yet |
| O11 | m:owner-text-not-artifacts | «Сформулируй чтобы показать» → text in chat; page or artifact only on direct request | 08.10 | HOOK (H16) | artifact tools now exist and publish unasked by default |
| O12 | p5, p36, m:shortest-estimates | Deadline question → ONE nearest clock time GMT+4, labelled «оценка»; no ranges, no «дни» | 28.11, 01.12 | HOOK (H5) | regex: «N–M мин/ч» range or «дн» in an estimate |
| O13 | p4, m:alpha-owner-business-answers (22.09) | Owner's clock is GMT+4; never bare UTC or «…Z» | 22.09 | HOOK (H5) | regex: «UTC» or «hh:mmZ» without GMT+4 |
| O14 | p4 (В-163) | No «стоит / не стоит» forecasts; token and $ spend only if asked; no repeated totals | 20.11 (В-163) | SKILL: poteto-mode (owner-rules.md) | the «стоит» regex fired on ordinary words (8,3 %) and was dropped by the critic; judgment, no hook |
| O15 | m:design-talk-no-relay | Owner exploring an idea → answer and collect; launch only when he closes it | 08.12 | CORE | the one exception to O16; code cannot read «exploring» |
| O16 | m:next-step-launch-dont-ask, A:Permission, m:coordinator-context (closed wave), m:alpha-owner-preferences, hk | Next step of the owner's direction → launch now, report «запущено»; never end by asking go | 27.11, 10.12 | HOOK (exists) | Stop hook go_verdict; escape «Owner decision:» |
| O17 | m:next-step-launch-dont-ask (10.12 «я ушел») | Owner away → decide with critic, launch, leave a report; a question idles until he returns | 10.12 | DUP-of O16 | go_verdict already blocks ending on a question |
| O18 | p1, m:no-research-forks-to-owner, A:Permission | To the owner only money, direction, risk, irreversible; research forks → coordinator + critic | 20.11 | CORE | no code classifies a question as fork or money |
| O19 | p2, m:alpha-owner-preferences («исправляй») | Direct order («стоп», «удаляй», «запускай», «исправляй») at once, verbatim; unclear scope → ask | — | CORE | judgment; owner's quotes for «исправляй» carry no date |
| O20 | m:alpha-owner-preferences («не понял», «хз») | «не понял» → plain words, 2–3 options; «хз» → my call, in force by his word | — (25.09 digest, «unsure») | SITUATIONAL | one-off phrases; kept on the coordinator's word |
| O21 | m:alpha-owner-preferences (one remark) | Never infer a permanent rule from one remark or a short run; ask one question | — («unsure») | SITUATIONAL | kept on the coordinator's word; no owner quote |
| O22 | m:no-scope-inflation, m:side-task-light-footprint | Minimal version that meets the words; extras = one-line offer after; housekeeping = one slot | 03.10, 02.12 | CORE | judgment; executor and light agents carry «exactly the brief» |
| O23 | m:no-shadow-lines-without-ask, p18 | Spawn only for a named, quoted owner order; a child's «Next» is no order | 08.12 | HOOK (H3) | brief can be checked for a «…» owner quote |
| O24 | m:no-redundant-questions | Rule covered by an owner rule → switch off, one line; mechanics only on request | 28.11 | DUP-of O18 | critic: a covered rule is switched off with one line — the length hook cannot see a question; O18 carries it |
| O25 | m:owner-ambition-order-of-magnitude | Speed goal: plan backward from ×10; a found ceiling is the next task | 04.10 (В-185) | SKILL: poteto-mode | perf-issue playbook; P&L goal softened by M08 |
| O26 | p7 | No workarounds (renting or buying servers, hiring); speed up the method | В-159 | CORE | one «never propose» digest line with O27, O28 |
| O27 | m:no-live-trading-offers | Never propose real-money trading to speed things; «до денег?» = forward-point dates | 20.11 (no verbatim) | CORE | rare; folded into the «never propose» line |
| O28 | m:no-btc-hedge | No BTC hedge leg in designs; exposure by caps, sizing, loss limits | 28.11 | CORE | folded into the «never propose» line |
| O29 | m:alpha-owner-business-answers (TypeSafe В-85) | Rules, numbers, statuses checked by code; model only for free-text meaning, labelled «мнение модели» | В-85 | SITUATIONAL | product-feature design rule, not session conduct |
| O30 | m:alpha-owner-preferences (don't economize to a stall) | Token budget never stops the owner's task midway; no licence for new work | 28.09 | CORE | pairs with P01 in one digest line |
| P01 | p15 | No multi-agent workflows or wide fan-outs unless the owner asked; do not overspend tokens | — | CORE | tokens are the main cost (В-279); digest 18 carries «no fan-outs unless asked»; balanced by O30 |
| P02 | m:alpha-owner-preferences (one plan one run), m:p42-fast-rule-loop, m:pipeline-speed-rules | One plan → one batch run; batch rules into one branch; code in parallel | 28.09, 29.11 | SKILL: poteto-mode + digest | critic: same tier failure; one plan → one batch run → digest line with P29, P03 |
| P03 | p14, m:pipeline-speed-rules, m:alpha-owner-preferences (owner question never blocks) | No pointless waiting: long work = background unit; owner's tasks never wait | В-147; 27.09 | SKILL: poteto-mode + digest | critic: same tier failure; the owner's tasks never wait → digest line with P29, P02 |
| P04 | p33 | Wait for srv/Sofia only via tools/srv-wait.sh in background; no ssh+sleep polling | — | HOOK (H8) | regex: loop with sleep and ssh |
| P05 | p34 | Command output via tail/grep/head; logs to reader; never read a big file whole | В-158 | AGENT: executor, reader | both files carry it; a hook cannot see sizes |
| P06 | p34 | Prove the bug (test or measurement on old code) before the fix; no blind writing | — | AGENT: executor | in executor.md |
| P07 | p38, m:p42-fast-rule-loop | Tests once, only the touched module; verifier and coordinator do not rerun; no full all | 29.11 | AGENT: executor, verifier | both files carry it |
| P08 | p6 | Algorithm optimal, not first; drop extra old steps before a run; speedup needs byte gate | В-170, В-32 | SKILL: poteto-mode | perf-issue playbook; the report line is E06 |
| P09 | p17, m:thread-titles-plain | Child title «role · TK-N · topic-kebab · vN»; the verifier uses the same TK | 16.11 | HOOK (H3) | regex on the Agent description |
| P10 | p26, m:spawn-merge-master | Brief = owner's words verbatim plus context; no own blocks; first command git merge master | 18.11 | HOOK (H3) | quote checked by H3; merge-master half is in executor.md |
| P11 | A:Hot path, m:alpha-owner-preferences (live bot) | Hot path: zero allocations, event time only, no REST in loop, no f64 price/size | — | AGENT: executor | code rule for src/ work; add to executor.md |
| P12 | m:one-modular-system | One codebase: new sims and tools reuse crate modules; no standalone copies | 30.10 | AGENT: executor | text names src/lob (removed TK-981); the rule stands |
| P13 | p20 | Moving or rewriting: verified behaviour as it was; experiments only if worse by measurement | — | SKILL: poteto-mode | refactoring playbook |
| P14 | p19, m:coordinator-context, hk | Handoff at 260 k, clear by 265 k; never ask the owner for /clear | В-161; 16.11; 08.12 | HOOK (exists) | UserPromptSubmit guard; add «never ask for /clear» to its text (A1) |
| P15 | p40, m:max-4-threads, m:coordinator-needs-slot, m:pc-no-heavy-compute (02.12) | At most 4 at once: coordinator + 3 children; 8 hung the 16 GB PC | 30.11, 09.12 | CORE | no hook sees live child count; Orca limit not in kb |
| P16 | m:max-4-threads (bb limits, «до 8», Deck overflow), p40 (T3), m:coordinator-context (t3_thread_send, ctx_guard.py) | bb concurrency commands, T3, Steam Deck overflow, global ctx_guard | 09.12 | OBSOLETE: mooted by В-279 | critic: no bb host any more; AGENTS «Do not use: Steam Deck» (В-104, 08.11) is older than the 08–09.12 words — see conflicts |
| P17 | m:team-orca, kb:В-279 | Never `bb …`; never paste preferences.md into a brief; Orca workers only for long work | 11.12 (В-279) | DOC: preferences header, orca-runtime | critic: `bb` is not on PATH, the command fails by itself; H9 dropped |
| P18 | m:child-models, kb:В-279 | Models and effort only in agent frontmatter: executor Sonnet 5.5 xhigh; verifier, critic Opus 5.5 high; turbo-critic Fable 5.2 high only on the owner's request (owner 11.12) | 09.12, 11.12 | AGENT: all five | already done; memory file duplicates it |
| P19 | m:alpha-owner-preferences (fast mode), m:child-models | Fast mode OFF for coordinator and children | 27.09, 10.12, 11.12 | AGENT: settings | harness setting; history flipped three times, 11.12 stands |
| P20 | A:Child threads, p16, hk | Children: English, silent, final report ≤5 lines, ≤20 words each | 27.11; В-164 | HOOK (exists) | SubagentStop child_verdict |
| P21 | A:Language (В-248), p16 | Repository documents in English; owner quotes verbatim in Russian inside «…» | В-248 | DOC: AGENTS.md Language | critic: H10 fails the audit's own file on 9 lines; dropped as a block |
| P22 | p3, A:Machines | Do not delete raw data without the owner's word (srv datasets, Storage Box) | В-131, В-132 | HOOK (H11, protected paths) | critic: by a protected-path list under /data/ and the Storage Box with an «Owner delete: «…»» escape, not by the last owner message |
| P23 | m:srv-delete-grep-constructed-paths | Before deleting /data/X/sub grep "/sub and ROOT constants in live tools; check after | — | SKILL: poteto-mode | incident rule; companion to P22 |
| P24 | m:rejected-call-may-have-run | After a rejected production call verify the real state; split change from check; keep .bak | — | SKILL: poteto-mode | rare prod-ops; incident rule, no owner quote |
| P25 | m:no-measurement-beside-production, m:speedup-over-compute, m:perf-hold-file, A:srv one engine | Heavy measurement only in HOLD windows; speedup gets srv at batch boundary | 25.11 | SITUATIONAL | TK-700 and TK-706 dropped; HOLD paths of dead tasks |
| P26 | p13, m:alpha-owner-preferences (collector) | G-022 collectors: correct vs exchange, ≤80 % IP limit, never tear down on silence | В-150, В-148, В-156 | SITUATIONAL | G-022 on hold (В-166), collectors stopped 09.12 |
| P27 | m:alpha-owner-preferences (CPU), m:pipeline-speed-rules | Compute box ≤ ~93 % CPU; allow 6–7 cores when srv is free | 03.10 | SKILL: poteto-mode | run launch; systemd CPUQuota |
| P28 | m:lgbm-threads-small-data | Small-data fits: 1 thread; check nproc and load first | 09.12 | SITUATIONAL | measured fact for LightGBM on srv |
| P29 | m:never-recompute-same, m:no-redundant-verification, A:Pitfalls | Before a pass over 15 min list exists / new / cost; cut repeated checks | 09.10, 19.11 | SKILL: poteto-mode + digest | critic: the skill was opened in ≤ 4 % of sessions; coordinator conduct at every long launch → one digest line |
| P30 | A:Pitfalls (tick store) | Tick store proven: no --store-verify, no repeated zip checks | 19.11 | HOOK (H8) | regex on the flag |
| P31 | A:Pitfalls (pkill, find/du) | srv: no pkill/killall by name; no find/du on big dirs outside systemd-run | 19.11 | HOOK (H8, pkill only) | pkill / killall by name kept (19.11 incident); the find / du half is a judgment, stays in AGENTS Pitfalls |
| P32 | m:ci-after-merge, A:Checks | After each merge check master CI; red → fix task first, before more merges | 29.11 | SKILL: poteto-mode (landing) | critic: H12 is a network call that blocks the merge repairing a red master; landing.md + reference line instead |
| P33 | m:pipeline-speed-rules (SHA), A:Trunk | Merge only the verifier-reported head SHA; tag archive/<name> | 28.11 | SKILL: poteto-mode (carried) | landing playbook keys the verdict by SHA |
| P34 | A:Trunk, ag:executor | No force-push; commit only your own files; merge only after tests and verifier | — | HOOK (H13) | regex: git push --force / -f |
| P35 | A:Machines, m:windows-ssh-cyrillic-home | ssh and scp always with -i and UserKnownHostsFile | — | DOC: AGENTS.md Machines | critic: ssh without -i fails by itself («Host key verification failed»); hook H7 half dropped |
| P36 | m:windows-python-utf8-symbol-names | Python on the PC always with PYTHONUTF8=1 | — | DOC: docs/COMMANDS.md Pitfalls | C1 (a `settings.json` env line) was not done — it would set it for the whole repo, left to the machine setup; the pitfall line stays |
| P37 | p8, m:pc-no-heavy-compute, A:Machines | No heavy runs, cargo or headless browsers on the owner's PC; ≤2 python processes | 28.09, 06.11 | HOOK (exists, cargo) + AGENT: executor + digest | critic: ≤ 2 python processes, no pools, heavy → srv was in no file; global guard blocks cargo only |
| P38 | A:Machines (Do not use), В-102, В-104 | Do not use calc, Steam Deck, old collector 139.99.91.22; Storage Box: ls/du/df/rsync/sftp only | В-102, В-104 | HOOK (H7, forbidden host) | the old collector IP kept; Storage Box verbs covered by the delete guard H11 |
| P39 | m:sofia-click-tests | Click tests on Sofia: Playwright-core 1.48.2 + Chrome, never the owner's PC | 16.11 | SITUATIONAL | environment facts; the ban half is P37, P38 |
| P40 | m:viking-mcp-ram | viking-docs MCP at project scope only; RAM high → check mcp_server.py copies | — | SITUATIONAL | infra fact from 18.11; no owner order |
| P41 | A:Secrets | Secrets only as variable names; never print values | — | DOC: AGENTS.md Secrets | critic: no incident, no owner quote; «TOKEN» hits tools/token-split.py; H15 dropped |
| P42 | A:Checks (artifact), A:Where things are | A step is not closed without an artifact on disk; replaced document → docs/archive same commit | — | CORE | judgment; the link check is P43 |
| P43 | A:kb, A:Chronicle, kb:TK-629, kb:TK-646 | Decision → card В-next verbatim; verdict and prereg via chron.py; kb check before commit | — | HOOK (exists) | git pre-commit runs kb.py precommit |
| P44 | m:results-in-db-not-md | Analysis tables → DB on srv (run-keyed, one command); md only a pointer | 23.11 (В-179) | AGENT: executor | tension: AGENTS keeps tables in docs/findings |
| P45 | m:p42-fast-rule-loop | One-key rule loop: byte gate, publish to :8090 at once, batch owner rules | 29.11 | SITUATIONAL | P-42 :8090 review loop; P02 and P07 carry the general part |
| P46 | m:p42-two-months-period | «Сделки» default view 25.09–24.11; ra off; period switch since 01.12 | 29.11 | SITUATIONAL | page default; research uses M12 |
| P47 | m:arb-goal-predictable-swings | Arb screener: ±N swings, forward-confirmed, time scales from data, not fixed windows | 15.11 | SITUATIONAL | arb is off; no superseding decision found |
| P48 | m:alpha-owner-preferences («Обнови память») | «Обнови память» = rewrite AGENTS «Now», memory, coord-handoff — not append | — («unsure») | SKILL: poteto-mode | ritual; redefine once memory is rebuilt |
| P49 | m:alpha-owner-preferences (safeguards, failures loud) | Safeguards are mechanical, not remembered; failures loud, never «притворяться, что всё ок» | 26.09 | CORE | the rule behind this audit |
| P50 | p22 | Do not turn on sounds and banners of notifications | — | SITUATIONAL | settings hold none; nothing to remember |
| P51 | A:Now | Collectors stopped, arb-live not to start, П-40 paused, one run engine on srv | 09.12 | SITUATIONAL | state, lives in AGENTS «Now»; goes stale |

## Counts

135 rows from 89 memory files + 45 preferences items (numbers 0–48; 24, 27, 28, 30, 32 were merged) + AGENTS.md + 5 agent files + hooks. Verdict = primary one, recounted by script after the critic's fixes (TK-1006).

| verdict | rows | note |
|---|---|---|
| HOOK | 28 | 7 already enforced («exists»); 21 rows go to the 12 kept hooks below |
| CORE | 30 | → the digest, 27 lines (E03 added, E04 moved to critic.md and the skill) |
| SKILL | 33 | alpha-research and poteto-mode `references/owner-rules.md`; the pages rules went into poteto-mode, no new skill (P32 added) |
| AGENT | 20 | executor, verifier, critic files; `mcp__claude-artifacts` denied to all four children |
| SITUATIONAL | 15 | stays a memory file with one pointer line in the digest |
| DOC | 4 | P17, P21, P35, P41: the hook was dropped by the critic, the rule stays in AGENTS.md / the preferences header |
| DUP-of | 4 | E18, O03, O17, O24 (E03 and M03 are not duplicates, critic) |
| OBSOLETE | 1 | P16 (bb, T3, Steam Deck overflow: mooted by В-279) |

Files (done, TK-1006): 77 of 89 memory files moved to `memory/archive/` (every old rule has its new home in this table); 12 stay with a pointer line (arb-goal-predictable-swings, lgbm-threads-small-data, no-measurement-beside-production, p42-two-months-period, perf-hold-file, sofia-click-tests, speedup-over-compute, viking-mcp-ram; split, remainder stays: alpha-owner-business-answers, alpha-owner-preferences, p42-fast-rule-loop, research-rules). The old 90-line index is `archive/MEMORY-index-before-tk1006.md`; 4 dead `[[links]]` fixed, the double `owner-proposals-under-critic` line gone.
Size (bytes, measured): index 11 607 → digest 5 550 (27 core lines + 12 pointer lines); preferences.md (20 063) and the memory bodies no longer load.

## Digest (final, = the top of the memory index)

Each line ≤ 20 words (ids in brackets are not counted). Loaded whole at session start; everything a hook enforces is not repeated. Critic additions applied: E03, M01, M03, M06, M08, P37, E26, P01 and one line for P29 + P03 + P02.

1. Never agree because the owner said it: first line = agree / disagree / partly WITH the number; none → «не посчитано». [E01]
2. Critical thinking ≠ distrust: never accept a phrase, never drop a hypothesis by first look or average; check its parts first. [E02]
3. Search mode: nearest-to-working variant first, a partial hit is developed, never closed; a good result is reported as good. [E03, E04]
4. Attack every result before it leaves: artefact, blind check, what was not checked; a «no» as hard as a «yes». [E05]
5. No «better / worse» before the cause: mechanism by trades → 1–3 fixes → then compare. [E07]
6. Any claim about a study goes to the critic first; never invent a child's rationale; else say «проверяю у критика». [E13]
7. Before a run: thesis, VESSELS row, data that SEES the object; plan numbers vs the owner's design, unit cost × count. [E24, E25, E26]
8. «X broke» is a hypothesis until reproduced; the cause is our code until independent proof of network. [E34]
9. Read the card's Result and Verdict before calling anything open; never describe the bot from memory. [E39]
10. Numbers only measured, labelled измерено / модель / догадка; unscored → «не посчитано». [E40]
11. Money: position $1,500 = $500 margin × 3; show $ and % of $500. First number = перехай (max days); never compare variants by Σ $. [M05, M01]
12. Strategy stats: sum + count, never a median or mixed per-trade mean; avg win and avg loss with counts, stops split. [M03, M06]
13. Never a year total as benchmark: monthly table. Goal = the NEXT rung 2→3→4→5 % a month unleveraged, with deposit size. [M07, M08]
14. Owner answers: its line named in trading words, number first; «почему» = my own mechanism in 2–3 theses. [O04, O06]
15. A trade question → my own tick and level check, yes / no first, then mechanism and cost on other trades. [O07]
16. Terms: DD, SL, WR, TP, BE; buy / sell = order side only, вход / выход = trade parts; просадка ≠ пролив. [O08]
17. Quote the owner verbatim; never «вы сказали X» unless he did; never invent his approval or his number. [O09]
18. Owner gets only money, direction, risk, irreversible; research forks → coordinator + critic. Direct order: at once, verbatim. [O18, O19]
19. Owner exploring an idea → answer, collect; launch when he closes it. A step of his settled order → launch, never ask. [O15, O16]
20. Minimal version that meets his words; extras = one-line offer after. Spend tokens little, never stall his task; no unasked fan-outs. [O22, O30, P01]
21. Never propose renting or buying servers, hiring, real-money trading, a BTC hedge leg — speed up the method instead. [O26, O27, O28]
22. Before a pass over 15 min: what exists, what is new, cost. His tasks never wait; one plan, one batch. [P29, P03, P02]
23. At most 4 threads: coordinator + 3 children. On the PC ≤ 2 python processes, no pools; heavy compute on srv. [P15, P37]
24. A step is not closed without an artifact on disk; a replaced document goes to docs/archive in the same commit. [P42]
25. Safeguards are mechanical, not remembered: a checkable rule becomes a hook; failures are loud, never «всё ок» for show. [P49]
26. Handoff at 265 k tokens (В-280): write it to docs/plan/coord-handoff.md; never ask the owner for /clear. [P14]
27. Blocked by a hook = rewrite, never argue: answer length, child report, go-question, style (bps, task ids, UTC), force-push, cargo. [hooks]

## Hooks: kept, dropped, implemented (TK-1006)

All PreToolUse checks are ONE handler of `.claude/hooks/alpha_hooks.py` (event `PreToolUse`, matcher `Bash|PowerShell|Agent|Task|<4 artifact write tools>` in `.claude/settings.json`); the style checks sit in the existing `Stop` handler; the card checks in `tools/kb.py precommit` (git pre-commit). The command runs `python -S` (no site import) and a call that cannot hit a rule leaves before `json` / `re` are imported. Every hook fails open. Escapes are one visible line, so a bypass is on the record. Blocks are logged to `~/.claude/alpha-hook-blocks.jsonl`. Result of the critic's replay: **12 kept (5 trimmed), 4 dropped (H9, H10, H12, H15)**; tests: `tools/tests/test_alpha_hooks.py`, a positive and a false-positive case per hook.

| id | rows | event | trigger | check | block message | false-positive risk |
|---|---|---|---|---|---|---|
| H1 **keep → `kb.py precommit`** | E06 | git pre-commit (`kb.py precommit`) | staged `kb/task/TK-*.md` with `status: done`, new or changed | staged `kb/task/TK-*.md` set to `status: done` IN THIS COMMIT (new, or changed from another status): has «Algorithm: variants — … measurement — … chosen — …» (or «Algorithm: n/a — reason») and a heading «Weak points» | «Card lacks Algorithm line / Weak points (preferences 6, 45): add and recommit.» | low: only cards touched in the commit; infra card uses «Algorithm: n/a — reason» |
| H2 **keep → `kb.py precommit`** | M01 | git pre-commit | staged task card containing «Σ», «Sharpe» or «P&L» | the same cards, when they contain «Σ», «Sharpe» or «P&L»: also перехай / re-high, DD / drawdown, WR, Sharpe, a stops line and a small-minuses line; escape «Metrics: n/a — reason» | «Run card lacks key metrics (preferences 35, 48): перехай max days, DD $ and %, WR, Sharpe, stops n·$, minuses n·$, R:R.» | medium: cards quoting a number from another run; escape «Metrics: n/a — no run» |
| H3 **keep → one Agent handler** | O23, P09, P10 | PreToolUse, matcher `Agent` | spawn of executor, verifier or critic | `Agent` with subagent_type executor / verifier / critic: description `<исп|пров|крит> · TK-N · topic-kebab · vN` (role = type); the prompt has one «…» owner quote (≥ 8 chars) or «Owner words: n/a — reason» | пров\ | крит) · TK-\d+ · [a-z0-9-]+ · v\d+$`; prompt contains one «…» owner quote | «Spawn refused: title not «role · TK-N · topic · vN», or no owner quote in the brief (preferences 17, 18, 26).» | low: own helper tasks use the escape line «Owner words: n/a — reason» |
| H4 **keep → one Agent handler, every executor spawn** | E24 | PreToolUse, matcher `Agent` | every executor spawn | every executor spawn (critic: not on the word «run»): the prompt has «Thesis:», «Vessel:», «Ceiling:» or «Row: n/a — reason» | «Run brief without thesis / VESSELS row (В-272, В-276): add them or Row: n/a.» | medium: keyword «run» in code tasks; escape line |
| H5 **keep, trimmed (3 patterns dropped)** | M04, O05, O12, O13, O14 | Stop (coordinator turns only) | every coordinator message | Stop, coordinator: « bps»; bare `TK-N`, `G-N`, `В-N` outside «…» and backticks; «UTC» / `hh:mmZ` on a line without GMT+4; a range «N–M мин/ч» on a line with «оценка / срок / ждать». DROPPED by the critic: «стоит / не стоит» (8,3 % ordinary verb), «дн» (11,4 % the KPI itself) | one sentence per pattern, e.g. «Owner rule: $ and %, never bps (19.11).» | medium: owner asks about a task id → quoting in «…» passes |
| H6 **keep, trimmed (6c dropped, 6d on agent events)** | O02, E38, E01 and E04 (proxies) | Stop (coordinator turns) | every coordinator message | Stop, coordinator: (a) first line «Согласен / Верно / Ты прав» with no digit; (b) «AUC» or «угадывает … %» without «из 100»; (d) on an agent-event turn: «Простой» as the first word, «ещё идёт», «waiting:», «critic PASS». DROPPED: (c) «держится на N стопах» — preferences 47–48 demand that sentence | (a) «В-277: first line = what the checked numbers say, with the number.» (b) «Give «из 100 сигналов верны N» + base rate.» (c) «Judge a skip filter by stop enrichment (preferences 46).» (d) «Silent event: write nothing.» | medium for (a): a real agreement follows numbers — passes when line 1 has a digit |
| H7 **keep: forbidden host only (-i half dropped)** | P35, P38 | PreToolUse, matcher `Bash` | command with `ssh ` or `scp ` | `ssh / scp / rsync / sftp / curl / ping` with 139.99.91.22. The `-i` half dropped: plain ssh fails by itself | «ssh without -i / forbidden host (AGENTS Machines): use the form from windows-ssh note.» | low |
| H8 **keep: pkill, --store-verify, ssh+sleep (find/du half dropped)** | P04, P30, P31 | PreToolUse, matcher `Bash` | command text | `ssh` command with `pkill` / `killall` (not on Sofia); `--store-verify` outside text verbs (git, grep, echo…); a `while` / `until` loop with `ssh` and `sleep`. The find / du half dropped (a judgment) | «srv safety (AGENTS Pitfalls, preferences 33): use systemctl stop <own unit>, systemd-run, tools/srv-wait.sh.» | low–medium: local `pkill` of an own process → pattern requires ssh or srv path |
| H9 **DROP** | P17 | PreToolUse, matcher `Bash` | command starts `bb ` | regex | «bb is retired (В-279): use the Agent tool and native agents.» | very low |
| H10 **DROP** | P21 | git pre-commit | added lines in `docs/**`, `kb/**`, `.claude/**`, `AGENTS.md` | ≥ 3 consecutive Cyrillic letters outside «…», backticks and links | «В-248: repository documents are English; Russian only as an owner quote in «…».» | high on edits of old Russian files → run on new files and added lines only; warn, not block, on edits |
| H11 **keep, protected-path list** | P22 | PreToolUse, matcher `Bash` | `rm -r`, `find … -delete`, `shutil.rmtree`, `Remove-Item -Recurse`, also inside ssh | a delete verb (`rm`, `rmtree`, `-delete`, `unlink`, `xargs rm`) and a raw-dataset token (/data/{collect, bnws, bbws, health, p42-tk599, p42-live, srv-cold, liq-vendor}, `collect/`) anywhere in the command text, /box/ or the Storage Box; a bare dataset name only as an argument of rm / find; /box/ names with tmp / test / bench / scratch / smoke are exempt; escape «Owner delete: «…»» in the command | «Deleting raw data needs the owner's word (preferences 3).» | medium: own tmp/scratch under /data → exempt those names |
| H12 **DROP** | P32 | PreToolUse, matcher `Bash` | `git merge` on master, or `git push` to master | `gh run list --branch master --limit 1 --json conclusion` — block only a COMPLETED failure | «Master CI is red: fix it before another merge (ci-after-merge, 29.11).» | low: offline `gh` or a running job → pass |
| H13 **keep** | P34 | PreToolUse, matcher `Bash` | `git push` with `--force`, `-f`, `--force-with-lease` | `git push` with `--force*`, `-f` or a `+refspec` | «No force-push (AGENTS): merge and tag archive/<name>.» | very low |
| H14 **keep, in the one shell guard** | P37 | PreToolUse, matcher `Bash` | local (no ssh) browser automation | a command that is not ssh: `playwright` / `puppeteer` in command position or `--headless`. Built into the project hook, not the global `alpha_one_build.py` (outside the repo); cargo stays in the global guard | «No browser or heavy runs on the owner's PC (preferences 8): Sofia.» | low |
| H15 **DROP** | P41 | PreToolUse, matcher `Bash` | `echo`, `printf`, `cat`, `type` | target matches `KEY`, `SECRET`, `TOKEN` or `.env` (not `*.example`) | «Print only the variable name, never the value (AGENTS Secrets).» | medium: `cat` of a non-secret file with a key-like name |
| H16 **keep (coordinator); children: deny the server in agent files** | O11 | PreToolUse, matcher on the four artifact write tools (publish_version, publish_files, create_from_type, edit_version) | any artifact write | the last REAL owner message (agent events skipped) has no «страниц / артефакт / дашборд / сайт / слайд / page / dashboard / artifact / deck»; escape «Owner asked: «…»» in a field. Children: `mcp__claude-artifacts` in `disallowedTools` of the agent files | «Owner rule 08.10: text in chat; a page only on his direct request.» | low–medium: a request worded differently → one retry with the escape |

Also, not new hooks: **A1** (done) the `UserPromptSubmit` text at the handoff threshold says «never ask the owner for /clear»; the threshold itself is one number, 265 k (В-280, owner 11.12 «передача на 265к нормально»). **C1** `PYTHONUTF8=1` (P36) — a config line, not done here (settings.json `env` would also set it for the whole repo; left to the owner's machine setup).

## Validation (the missing part; the owner's «валидация»)

«Надо не надо» is answered row by row above; this section answers «did it work». One script, weekly, three counts: `PYTHONUTF8=1 python tools/rules-validate.py --days 7` (one Python process, read only, 30 s). Definitions: (1) owner messages that scold a repeat («сколько раз», «я же говорил», «опять», «приказ») — a proxy of the outcome itself; (2) the hook patterns replayed over the week's Russian coordinator messages (≥ 30 % Cyrillic letters) and over every shell command, plus the live block log; (3) sessions that opened a memory body, a skill, preferences.md by a tool call.

Base week, measured 11.12 (window 04.12 18:48 UTC → now; 430 session files):

| count | base | reading |
|---|---|---|
| 1. owner repeats | 10 of 1 276 owner messages = 0,8 % | the number to bring down; read the 10 once a month |
| 2a. Stop style, 1 493 coordinator messages | bps 38 (2,5 %) · bare id 34 (2,3 %) · idle 22 (1,5 %) · estimate range 21 (1,4 %) · agree opener 18 (1,2 %) · AUC 12 (0,8 %) · UTC 11 (0,7 %) | each block = one more turn ≈ 24 k tokens (critic); the critic's replay found the same rates (bps 2,8, UTC 0,8, opener 1,1, AUC 0,6) |
| 2b. shell guard, 20 776 commands | 4 854 (23 %) reach the slow path; ssh-poll 61 · force-push 4 (3 `push -f` of archive tags, 1 the smoke test of this task) · delete 6 · pkill 2 | 73 blocks a week = 0,35 % of calls; polling loops, `push -f` and pkill read as real; all 6 delete blocks are false positives of the text rule (own `rm` beside a read of a dataset path, one stop-note `rm`) — 0 real dataset deletes in the week |
| 2c. live blocks | none yet | filled after the hooks run a week |
| 3. loading rate | memory body 1 of 430 · alpha-research 116 · poteto-mode 2 · preferences.md 9 | the digest is read by construction (the index loads whole); poteto-mode ≤ 0,5 % is why P29, P03, P02 went to the digest |

Decision rule: a hook pattern with > 3 % hits on ordinary messages is dropped (the three the critic dropped had 8,3 %, 11,4 %, 0,3 %); a pattern with 0 hits in a month and no incident is a candidate to drop too. Not measured yet: whether the lines of the digest change behaviour — only count 1 over the next weeks can say; the base is one week and the regex proxy misses repeats worded differently.

## Conflicts and stale items found

- **M09 vs p12** — the futures numbers are equal (0.014 % / 0.035 % = 1.4 / 3.5 bps). p12's spot maker 6.25 / taker 7.5 bps are not in В-269 (derivatives only; S-63 holds the account's rates — unchecked here, left to the owner). The 10 % rebate: В-269 keeps it «where the engine already applies it» (critic: the earlier line «refund clause not in В-269» was wrong).
- **M05, M10** — memory `equity-compound-percent` says $250 margin / $500 stake; p39, p42 and В-238 say $500 margin («250 $ was wrong»). The memory line is stale.
- **O11 vs the artifact tools** — the claude-artifacts server tells Claude to publish unasked; owner 08.10 «артефакт не нужно было делать. убирай его». The owner's word stands → H16.
- **P44 vs AGENTS «docs/findings»** — owner 23.11 «в мд такое не храним» (tables to DB) vs AGENTS keeps analyses in `docs/findings/`; this very file is such a file (the brief asked for it).
- **P15** — three numbers on record: 4 (30.11), 8 (09.12 «до 8 напиши тредов может теперь»), 3 children (09.12 04:45 «максимум 3 треда дочерних»); the later one stands; 02.12 «one child at a time» is older. The Orca worker limit is in no kb card.
- **E15 vs E01** — 24–25.09 «never open with a contradiction» vs В-277 (first line = verdict with the number); В-277 is later and «stands above every item».
- **P32 vs the landing playbook** — playbook (owner 12.11): never wait for CI, fix a red run as a new task; `ci-after-merge` (29.11) is stricter. H12 is dropped (critic: a network call inside a hook that blocks the merge repairing a red master); the stricter rule is a line in poteto-mode `references/owner-rules.md`.
- **Enforcement that is not where preferences say** — p8 «cargo is forbidden by a hook»: the hook is global (`~/.claude/hooks/alpha_one_build.py`, repo copy `tools/hooks/`), project `settings.json` has none. p3 delete guard belonged to plugin `role-play-vibing`, which `.claude/settings.json` sets `false`: p3 is unenforced now (checked: config only, not run).
- **Steam Deck** — AGENTS «Do not use: Steam Deck» (В-104, 08.11) is OLDER than the owner's 08–09.12 orders that sent overflow threads to the Deck (critic: the audit had cited the older text against the newer words). Both are mooted by В-279: no bb host, no thread-host decision left → P16 «OBSOLETE: mooted by В-279», no owner question.
- **Index (fixed in TK-1006)** — disk `MEMORY.md` had 90 lines for 89 rule files (`owner-proposals-under-critic` is listed twice); this session's in-context copy of the index still lists entries deleted on disk (team-bb, bb-lag-burn-plugin, steam-deck-heavy-threads, stop-finished-children, child-context-watchdog, fast-tier-children, spawn-parent-self) — a stale snapshot. Dead `[[links]]`: team-t3 (3 files), bb-lag-burn-plugin, steam-deck-heavy-threads (max-4-threads), stop-finished-children (pc-no-heavy-compute).
- **No owner quote in the source** (23 rows marked «—»): E36, E41, M12, M13, O19, O20, O21, P01, P04, P06, P11, P13, P23, P24, P34, P35, P36, P40, P41, P42, P43, P48, P50. Memory rules marked «unsure, kept on the coordinator's word»: O20, O21, P19, P26, P27, P48 — candidates for the owner to confirm or drop, not dropped here.
- **Not verified live** — a PreToolUse event for `Agent` and the artifact tools was never seen: the handler reads `tool_input.subagent_type / description / prompt` and `tool_name`, and passes when a field is missing (fail open). The shell fields (`tool_name`, `tool_input.command`) are the ones the live global guard already reads. A worktree child cannot load a changed settings.json, so the smoke test is the coordinator's first Agent spawn after merge: `~/.claude/alpha-hook-blocks.jsonl` shows the block.
- **H14 placement** — the critic asked for H14 in the one shell guard; the global `~/.claude/hooks/alpha_one_build.py` is outside the repo, so the browser check lives in the project hook (a second Python start per shell call that survives `-S` and the fast path: ≈ 110 ms of ≈ 20 600 calls a week). Folding both into the global process would save that start; not done (config outside the brief).
- **Handoff threshold** — 260 k / 265 k pair (В-161) replaced by one threshold, 265 k (В-280, owner 11.12 «передача на 265к нормально»).
