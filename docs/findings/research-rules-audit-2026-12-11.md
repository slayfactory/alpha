# Research rules audit — 11.12.2026

Goal: one research rulebook instead of rules spread over the skill, its references, three research pages, the preferences and decision cards. Same method as `rules-audit-2026-12-11.md` (TK-1006): row per rule, sources merged, verdict per row; that file's rows are not redone (its ids `E../M../O../P..` appear in the sources column).
Owner (11.12, verbatim): «а мы все правила сводим? бектестинга сообщающихся сосудов критического мышления рисечей бектест-рисечей правила двух осей - истинно положительн, истинно отрицательно, ложно положительно, ложно отрицательно ? или еще какие то».
Answer in one line: yes — every rule of backtesting, vessels, critical thinking and the research procedure is a row of one table (115 rows from 7 sources) and a line of one rulebook (68 lines); the four cells TP / TN / FP / FN are one rule inside it (В-264, the verdict section). «Или еще какие-то»: yes, the rest are fee, money unit, run window, prereg and Chronicle, data rules, key metrics, ML, critic-first and roles — 16 contradictions between the files were found on the way (§ Conflicts).
Plan only: no source file was edited.

Read in full (measured): `.claude/skills/alpha-research/SKILL.md` (137 lines), `references/owner-rules.md`, `01-framing.md`, `03-surface.md`, 3 templates, `VESSELS.md` (73), `CRITICAL-THINKING.md` (86), `CHRONICLE.md` (headings, rules for threads, cell store; the command table skimmed), `kb/rule/*.md` (2 cards), `.claude/preferences.md` (items 0–48), the 3 agent files that carry research rules, `alpha_hooks.py` header and CHECK, `tools/kb.py` card gate, `MEMORY.md` digest, `rules-audit-2026-12-11.md`. Read by headings and project footnotes only: `04`, `05`, `07`, `08`, `10`; `worked-example.md` (no project content, grep). Decision cards read: В-169, В-170, В-165, В-231, В-238, В-256, В-259, В-261, В-263, В-264, В-266, В-267, В-268, В-269, В-271, В-272, В-274, В-275, В-276, В-277, В-278, В-279, S-29, S-63, S-93, S-109, S-115, S-116, S-119, S-120, S-129, S-148, S-208, S-211, S-213, S-228; the other 440 cards were listed by title only (a title sweep for protocol / prereg / verdict / metric / fee / period words), not read.
Sources key: `SK` = alpha-research SKILL.md (`.data` data contract, `.gates` five gates, `.stats` statistics, `.refuse` refusals, `.roles`, `.where`) · `rf01…rf10` references · `OR` = references/owner-rules.md · `TP` / `TR` / `TV` = templates protocol / report / review · `VS§n` · `CT§n`, `CT-L<n>` = CRITICAL-THINKING.md section, item n of its brief checklist · `CH` = CHRONICLE.md · `kb:В-N` new-numbering card, `kb:S-N` SETTLED card (see C13) · `p<N>` preferences item · `AG` AGENTS.md · `ex` / `ve` / `cr` agent files executor / verifier / critic · `hkS` alpha_hooks.py · `kbP` kb.py card gate · `dg<N>` digest line · `m:` memory file (archived or kept) · `E.. M.. O.. P..` ids of the TK-1006 table.
Verdicts: **CORE-RESEARCH** = a line of the one rulebook (§ Research rulebook draft) · **HOOK (exists)** = already enforced by code, **HOOK candidate** = see § Hooks / checklist to add · **CHECKLIST** = brief / critic checklist, not code · **REF** = generic method text, stays a reference file · **DUP-of Xnn** · **CONFLICT-with Cn** (see § Conflicts) · **OBSOLETE by <card>**. Two verdicts in a cell: the first is primary and is the one counted.
«—» in the date column = no owner quote recorded in the source.

## Table

| id | sources | rule (≤15 words) | owner quote date | verdict | why (≤12 words) |
|---|---|---|---|---|---|
| F01 | p0, AG MAIN ORDER, kb:В-277, CT§3, dg1 (E01) | Never agree because it was said; line 1 = verdict WITH the number | 11.12 (В-277) | CORE-RESEARCH · HOOK (exists, H6 opener) | judgment; code sees only the «Согласен» opener |
| F02 | p0a, AG ORDER В-278, kb:В-278, CT§1–2, dg2 (E02) | Critical thinking ≠ distrust: check the parts first; never drop an idea by first look | 11.12 (В-278) | CORE-RESEARCH | seven moves stay in CT; one line in the rulebook |
| F03 | VS§1, kb:В-276, kb:В-274 | Month % = wins n×W − small minuses n×S − stops n×L; size multiplies all | 10–11.12 | CORE-RESEARCH | the frame; every result shows four vessels and NET |
| F04 | VS§2, kb:В-276, kb:В-272, SK.gates preface, hkS spawn gate, dg7 (E24) | Every task is one VESSELS row; no row, no task | 11.12 (В-276) | CORE-RESEARCH · HOOK (exists, H4 words only) | hook checks «Vessel:/Ceiling:» exist, not that the ceiling was counted |
| F05 | VS§2, SK.gates preface | Not started only if the COUNTED ceiling < 0,2 pp a month; estimates stop nothing | 11.12 | DUP-of F04 | SK holds a second copy of the gate; VS is the source |
| F06 | VS§2 and §4, CT move 7, kb:В-264 | The opposite direction is counted in the same pass | 07.12, 11.12 | CORE-RESEARCH | the FN check of В-264 |
| F07 | kb:В-271, kb:В-268, VS§2, dg13 (M07, M08) | Target = next rung 2→3→4→5 % a month, deposit named, as the SUM of levers | 11.12 (В-271) | CORE-RESEARCH · part CONFLICT-with C16 | В-268 «5–10 % direction» vs В-271 «nothing above 5» |
| F08 | VS§2 and §5, kb:В-259 | Lever with net > 0 in both years enters the ledger with its overlaps | 06.12, 11.12 | CORE-RESEARCH | the rung is called on the ledger sum |
| F09 | kb:В-259, VS§5 | A lever changes the size of trades the base takes, never which trades | 06.12 | CORE-RESEARCH | keeps the bank apart from entry rules |
| F10 | kb:В-275, VS§4, m:tune-perception-top-down (E28) | Thought experiment first: budget from target → hypothesis → tune; benchmark = plan row | 10–11.12 | CORE-RESEARCH | no run without the budget |
| F11 | VS§3, kb:В-273, CT move 4 | In-the-moment rule = «if X in feed F, do Y»: see, trades touched, twin | 10.12 | CORE-RESEARCH | one kind of lever inside the vessels |
| F12 | VS§3, kb:В-276 | A strategy trading an event itself is a separate line, opened by the owner | 10–11.12 | CORE-RESEARCH | not a rule of the breakout trade |
| F13 | kb:В-276, VS§3 | Event-driven is told to the owner in concrete words: who is forced, N of 100 | 11.12 | CORE-RESEARCH | reporting line; no term without its case |
| F14 | SK description («a bot on Bybit order-book densities»), SK.data | The skill frames the project as a Bybit density bounce | — | OBSOLETE by kb:В-270 (lob removed; only the breakout engine) | the description decides when the skill loads |
| B01 | kb:В-272, kb:В-275, m:thesis-before-run (E24), hkS H4 | One-line thesis: payer → event → reaction; none, no run; a grid winner ≠ setup | 10–11.12 | CORE-RESEARCH · HOOK (exists, H4 words only) | «нахуй ты это делаешь если идеи нет» |
| B02 | kb:В-272, CT§2.3, CT-L4, VS§2 data, cr (E25) | The data must SEE the object at the decision moment; a proxy is not run | 11.12 | CORE-RESEARCH · CHECKLIST | judgment; critic checks it before compute |
| B03 | m:design-vs-owner-words (E26), cr, kb:В-272 | Plan numbers vs owner's design; unit cost × count; data sanity; smoke slice | 08–11.12 | CHECKLIST | critic file; no code can read a design |
| B04 | CT§2.4, CT-L3 | Definitions in two columns: owner's word / ours / decides?; unsaid condition → coordinator | 11.12 | CHECKLIST | sits in the pasted brief list |
| B05 | CT§2.2, CT-L2 | The comparison answers the question asked; both written side by side | 11.12 | CHECKLIST | case: 24 same-stop cells vs «replaces the stop» |
| B06 | CT§2.5, CT-L5, p45, TP§8 | State the effect size the bar can see; a dumb rule beside; else «expected unclear» | 02.12, 11.12 | CORE-RESEARCH | TP§8 version is Aug/Sep day noise; general form kept |
| B07 | SK.gates 1, TP§1–3 §5–7 §9–10, rf01§1 §5, AG Research (E14) | Protocol before the run: question, actions, H1 + refutation, frozen set, metric, trials, verdict rule | 25.09 | CORE-RESEARCH | skill and Chronicle both carry it; one copy needed |
| B08 | SK.gates 1, SK.roles, SK description, TP status | The owner approves the protocol («ок» + date) before a run | 25.09 | CONFLICT-with C1 | later cards: В-53, В-165, p1 — forks are not his |
| B09 | CH rules 1–2, SK.roles, TP§12, kb:S-29 | A prereg section is immutable; amendment = new section; deviations written, never silent | 11.09, 20.11 | HOOK (exists, DB triggers) | `psec --prereg` and `--amends` |
| B10 | SK (mechanism before data), rf01§1, TP§2, kb:S-109 | Mechanism: who is on the other side; none → «search over noise» | 25.09 | DUP-of B01 | the thesis line carries payer → reaction |
| B11 | rf01§1, TP§3 | Falsifier with a number, written before the run | — | DUP-of V01 | part of the verdict rule |
| B12 | kb:S-129, TP§5, TK-818 (CH config sections) | Variants table: every variant, columns in trade order, values from run arguments | 27.09, 01.12 | CORE-RESEARCH · TP§5 columns OBSOLETE by TK-818 (`keys.tsv` sections) | TP columns are Bybit-wall era |
| B13 | rf01§4, SK.stats, TP§7, kb:S-228, kb:В-261, kb:В-264, p48 | Trial counter from the start: every cell looked at, discarded, chat sketch | 12.10 (S-228), 07.12 | CORE-RESEARCH | feeds «best of how many» and Holm |
| B14 | kb:S-213, kb:S-196, SK.gates gate 0, CH cell store, dg22 (P29, P03, P02) | Compute only the delta; «exists / new / cost» before a pass > 15 min | 09.10 | CORE-RESEARCH | tool `guard.py plan` exists; no hook |
| B15 | CH cell store (TK-674) | First lookup, then compute: `cells-lookup`, record all after | 22.11 | DUP-of B14 | same owner rule at cell level |
| B16 | kb:S-170, p6, ex, kbP H1 (E06) | Algorithm line: bottleneck → ways → small-sample measurement → choice | 03.10, 02.12 | HOOK (exists, H1) | card gate sees the line |
| B17 | m:research-rules (E17), OR | Signal first: markout / event study with controls per month before any backtest | 22.10 | CORE-RESEARCH | not in the skill body |
| B18 | m:research-rules (E19), OR | Event-level data only; per-second aggregates make a verdict invalid | 25.10 | CORE-RESEARCH | code cannot see what a script aggregates |
| B19 | m:chft-data-source (E35), OR | Check CryptoHFTData before any «no data» on Binance book, liquidations, ticks | 07.12 | CHECKLIST | key on srv; the owner pointed twice |
| B20 | m:horizons-match-trade-length (E30), OR | Windows and horizons on the trade-length scale: 5 / 15 / 30 / 60 min | 22.11 | CORE-RESEARCH | protocol-parameter check |
| B21 | kb:S-172, p11 (E33), OR | Data as on the exchange; first proposal = exact model; simplify only if proven | 03.10 | CORE-RESEARCH | model-design step |
| B22 | m:p42-venue-binance (E37), ex | П-42 data = Binance only (aggTrades, bookDepth, exchangeInfo), never Bybit | 29.11 | CORE-RESEARCH | one line in executor.md too |
| B23 | rf01§2, TP§4 (K1, `gaps.csv`) | Data sheet in the report: source, symbols, bounds, gaps, checks; plot the raw series | — | REF | one line in the rulebook |
| B24 | kb:S-109, SK.data | Practitioners' rules (with mechanism) are tested before searched hypotheses | 25.09 | REF | wall-bounce era; no practitioner source for П-42 |
| T01 | kb:В-269, kb:S-63, kb:В-71, kb:В-88, p12, ex, SK.gates 2 | Fee: Bybit VIP 3 maker 1,4 / taker 3,5 bps, Binance too; VIP 0 side | 10.12 (В-269), 18.09 (S-63) | CORE-RESEARCH · part CONFLICT-with C14 | p12 spot rates and refund not in В-269 |
| T02 | p31, ex, kb:В-266, kb:S-211 | Run window = all data for all participants; shorter only with a named reason | 08–09.12 | CORE-RESEARCH | S-211 «Jan–Sep» dates OBSOLETE by В-266 |
| T03 | kb:В-263, kb:В-267, kb:В-261, SK.stats, m:research-rules (E16) | Per year (2025 / 2026) and per month, each separately; pooled = extra column | 06–09.12 | CORE-RESEARCH | replaces «August and September» |
| T04 | SK.data, TP§4 §8, TR, TV, rf01 / rf05 / rf07 footnotes, kb:S-115, kb:S-109 | Decision data = August and September, each month separately | 26.09 | OBSOLETE by kb:В-266 + p31 + kb:В-267 (principle kept in T03, T06) | no card lists S-115 in `supersedes` |
| T05 | SK.data, TP§4 §8, kb:S-115 | Fresh days from 24.09 are observation only (`nightly-grid.sh`, `fresh-days.py`) | 26.09 | OBSOLETE by kb:S-119 (nightly run off) | `fresh-days.py` is in `tools/compute/archive/` |
| T06 | SK.data, kb:S-116 (2), kb:В-267, kb:В-264 | Select on one part, check on the other, both directions; must hold both ways | 26.09, 09.12 | CORE-RESEARCH | owner's preset-parameter rules are not fitting |
| T07 | m:research-rules (E20), SK.refuse, VS§5, TK-1000 | Unseen days decide; never pick a new rule from the same cells | 30.11 | CORE-RESEARCH | 27 unseen days were negative on all 4 lines |
| T08 | SK.gates 2, kb:S-68, p45, CT footer, kb:В-274 | Honest run: no look-ahead, fills, fee, latency (4 ms and 200 ms), reconciliation | 02.12 | CORE-RESEARCH · wording OBSOLETE by kb:В-270 | K1 markers, queue `prob:3` belong to the removed lob |
| T09 | SK.stats, AG Pitfalls | A number only after the method matched the reference | — | CORE-RESEARCH | no owner quote recorded |
| T10 | p42, kb:В-238, p44, kb:В-243, ex, dg11 | Position $1,500 = margin $500 × 3; $ and % of $500; p=1 beside | 01.12, 02.12 | CONFLICT-with C4 | В-274 (10.12) is later |
| T11 | kb:В-274, kb:В-268, kb:В-271, VS§1 | Headline = position is the whole deposit, no leverage, % a month, deposit named | 09–11.12 | CORE-RESEARCH · CONFLICT-with C4 | leverage only as a row on request |
| T12 | kb:S-93, SK.stats, TP§6, SK header (S-89) | Dollars only with the position size; $500 position / $2 500 account | 23.09 | DUP-of T11 (older unit; sizes OBSOLETE by kb:В-238) | S-89 size replaced |
| T13 | CH rule 3 | Entry `--usd` = $ per $500 stake; Sharpe annual from daily | 20.11 | CONFLICT-with C4 | stake unit predates В-238 |
| T14 | m:pnl-simple-not-log (E36) | P&L in simple returns; short = 1 − c1/c0 | — | CORE-RESEARCH | no owner quote recorded |
| T15 | p39, m:equity-compound (M10) | Every equity chart: 100 % compounding + a % axis; no-reinvest dashed | 30.11 | CORE-RESEARCH | memory copy still says margin $250 (stale) |
| T16 | kb:В-267, `tools/p42/affected.py` | Action vs base on AFFECTED setups only, vs same-count month-stratified null | 09.12 | CORE-RESEARCH | one shared module; the P-42 comparison |
| T17 | kb:В-261, p47 (E10), SK.gates | Rule checked in three stages: alone (K0 + base) → each lever → combinations | 06.12 | CORE-RESEARCH · CHECKLIST | failing stage 1 is not rescued by stage 3 |
| T18 | VS§3–4 | Compare with the twin by price alone; hindsight bound beside its always-fires number | 11.12 | CORE-RESEARCH | «17–37 of 100 by price alone» case |
| T19 | VS§3, kb:В-275 | Rule judged by money per vessel line and month beside its twin; hit rate descriptive | 10–11.12 | CORE-RESEARCH · part CONFLICT-with C3 | «никогда не бар» is the hit rate |
| T20 | SK.stats, SK.refuse, rf07, TP§9–10, kb:S-116 (5), kb:В-267 | Observation = a day; no t-statistic over trades; block bootstrap by days | 26.09 | CORE-RESEARCH · part CONFLICT-with C9 | block size differs |
| T21 | SK.stats, TP§10, TV, kb:S-116 | R2 (П-02 §12): same sign both months, CI excludes 0 after Holm, not 1–2 days | 26.09 | CONFLICT-with C5 | Holm as a gate; «R2» name collides (C12) |
| T22 | SK.stats, kb:S-116 (1) | «Not worse than base»: lower bound of day-difference ≥ −$X each month, X before run | 26.09 | CORE-RESEARCH | numeric form for П-42 = В-267 guards |
| T23 | rf03, SK.gates 3, SK.refuse | Plateau not peak: neighbours same sign; report the region, not the champion | — | REF · CONFLICT-with C7 | grid-era method |
| T24 | rf04, SK.gates 4, `scripts/selection_bias.py` | DSR, PBO, walk-forward, Monte Carlo, cost break-even, sub-periods | — | REF | break-even and sub-period lines carried to the rulebook |
| T25 | m:fix-engine-not-kill-trades (E08), OR | Bad trade: deviation from owner's rule → cut loss → turn positive; filters last | 30.11 | CHECKLIST | trade-review briefs only |
| T26 | m:owner-tunes-in-builder (E09), OR | Owner idea: critic reads his words; P&L-blind defaults; one prereg run vs base | 29.11, 01.12 | CHECKLIST | fires when an owner idea becomes a key |
| T27 | m:one-line-not-sum (E31), OR | Judge each П-42 line on its own; line combinations are not the fix | 21.11 | CORE-RESEARCH | «line» ≠ «lever» (VS adds levers) |
| T28 | m:ml-full-dataset (E32), kb:В-252, kb:В-253, OR | ML: all candidate events, every feature + rule parameters, no pre-filter | 21.11, 02.12 | CORE-RESEARCH | CatBoost numbers of the old engine not carried |
| T29 | kb:S-109, kb:S-116 (3), SK.data | Search on the data we have; no third independent month; no waiting for one day | 25–26.09 | CORE-RESEARCH | «don't wait» stays; «unseen days decide» = already-stored days |
| T30 | kb:В-231 (status open), m:p42-two-months | Runs on other periods only after the owner reviewed the trades | 29.11 | CONFLICT-with C2 | practice since 06.12 uses all periods; card never closed |
| V01 | SK.gates 5, TR, rf05§4, CT§2 tail | Verdict rule written before, applied unchanged; blind bar → amendment «not distinguishable» | 25.09, 11.12 | CORE-RESEARCH | never a flip to «работает» |
| V02 | kb:В-264, hkS CHECK (E11) | Every verdict sits in TP, FP, TN or FN, with that cell's checks | 07.12 | CORE-RESEARCH · HOOK (exists, CHECK text) | injected on a child result; card is not checked |
| V03 | p48, SK.gates, cr, ve, CT-L5–8 (E12) | Each claim: n vs expected count, split after outcomes?, splits looked at, top 3 out | 06.12 | CHECKLIST | four copies of one list; else «фрейминг» |
| V04 | kb:В-263, p48, VS§1, M02 | Stops n·$ and small minuses n·$ are two cost lines; both cut; never merged | 07.12 | CORE-RESEARCH · HOOK (exists, H2 words) | by month, with wins and NET |
| V05 | kb:В-263, m:claims-through-critic (E13) | Owner proposals, verdicts on them, any claim about a study: critic first | 07–08.12 | CORE-RESEARCH | coordinator-only; code cannot tell a claim |
| V06 | m:search-to-find-not-kill (E03), p46 | Search mode: best working first; Holm info only; a partial hit is developed | 07.12, 09.12 | CORE-RESEARCH · CONFLICT-with T21 | «ищешь чтобы ниче не работало?» |
| V07 | p43, m:causes-before-verdict (E07) | Cause before verdict: mechanism by trades → 1–3 fixes → then compare | 01.12 | CORE-RESEARCH | one setting is not a result |
| V08 | p45, CT-L7, SK.refuse (E05) | Every «no» ships what was NOT checked + nearest-to-working; blind ≠ «not seen» | 02.12 | CORE-RESEARCH · CHECKLIST | attack on substance is judgment |
| V09 | CT-L8, p46, p48, p9 (E41) | Every «yes»: found on these data? best of how many? by construction? | 05.12, 06.12 | CORE-RESEARCH | stated as good with one caveat |
| V10 | p46, cr (E04) | A skip filter is judged by stop enrichment; never «without N stops ≈ 0» | 05.12 | CHECKLIST | critic.md carries it |
| V11 | CT§2 tail | After a run, moves 5–7 give leads; a lead needs own prereg, unseen trades | 11.12 | CORE-RESEARCH | cuts looked at are counted |
| V12 | VS§4 | Twin not beaten → «плюс, не отличим от волатильности»; bar: net > 0, both years | 11.12 | CORE-RESEARCH | not «net ≥ the gap» |
| V13 | kb:В-267 | «Работает» for an action: both years Δ > 0 and > null p95; guards | 09.12 | CORE-RESEARCH | the P-42 gate; «кандидат», «мало сделок» |
| V14 | CT-L9, kb:В-267, kb:В-259, CH VERDICTS (`chron.py:30`), TR, rf05§4, VS§4 | Verdict vocabulary: seven different lists | — | CONFLICT-with C8 | the DB accepts 4 words; CT needs 6 |
| V15 | CT§3, CT-L10 | Line 1: Да, Нет, Частично or Не посчитано + number; last: the deciding count | 11.12 | DUP-of F01 | CT wording is the same day, more specific |
| V16 | SK last two lines, rf05§5 | «No edge» is the normal and most frequent honest conclusion | — | CONFLICT-with C6 | primes the habit the owner scolded |
| V17 | SK.refuse (10 lines) | Ten refusals (best after search, bare number, t-stat, pooled months …) | 25–26.09 | DUP-of T03 / T07 / T20 / B13 / P08 | each line maps to a row; the table can go |
| V18 | m:read-cards-not-statuses (E39) | Read the card's Result and Verdict before calling an item open | 03.12 | CORE-RESEARCH | stale statuses wrong on 4 of 4 |
| V19 | p23, m:our-code-first (E34) | «X broke» is a hypothesis until reproduced; the cause is our code first | 16.11 | CORE-RESEARCH | generic, but used on every «why failed» |
| P01 | p9, m:research-rules, m:context-size (E40) | Numbers only measured; label measured / model / guess; unscored → «не посчитано» | 09.10, 27.11 | CORE-RESEARCH | label presence is not checkable |
| P02 | p35, kb:В-169, kb:S-120, SK.stats, TP§6, kbP H2, ex (M01) | Every run: перехай first, DD, WR, Sharpe, stops and minuses in a row, R:R | 27.09, 21.11, 08.12 | HOOK (exists, H2 words) · part CONFLICT-with C3 | H2 lacks R:R and «in a row» |
| P03 | m:win-loss-separate (M03), m:no-median (M06), kb:В-261, ex | Avg win and avg loss with counts; no median; trade list, sum without top 3 | 01.12, 06.12 | CORE-RESEARCH · CHECKLIST | no code check; 123 of 146 new run cards lack «top 3» |
| P04 | m:risk-reward-first (E29), OR | Open with stop, avg win/loss, WR, R:R; R:R < 1 → fix the stop | 19.11 | CORE-RESEARCH | act, do not propose |
| P05 | kb:В-268, m:no-yearly-benchmark (M07) | Monthly table with WR, Sharpe, %; months ≥ 3 %; no year-total benchmark | 06.12, 09.12 | CORE-RESEARCH | |
| P06 | p4, m:owner-dollars-sharpe | To the owner: $ with position size, % of base; bps only in briefs | 19.11 | HOOK (exists, H5 bps) | |
| P07 | m:auc-not-hit-rate (E38), kb:В-275 | Model claim = «из 100 сигналов верны N» + base rate; AUC never as % | 10.12 | HOOK (exists, H6b) | |
| P08 | SK.refuse, rf08§4, kb:В-169 | Drawdown printed as measured and labelled «one realization»; never a worst case or budget | 21.11 | CORE-RESEARCH · CONFLICT-with C11 | rf08 «never compare on realized DD» |
| P09 | p9, SK.data, CH rule 3 `--same-data` (E41) | «Найдено на этих данных» at first mention; a gain by construction is called so | 09.10 | CORE-RESEARCH · HOOK (exists, optional flag) | flag is not required |
| P10 | CH rules 1, 3–5, SK.where | Verdict, prereg, amendment via `chron.py add`; `--metric` + src; correction = new entry | 20.11 | HOOK (exists, DB + `chron.py check`) | |
| P11 | kb:В-179, ex, SK.where | Analysis tables to the srv DB, run-keyed; md holds a pointer | 23.11 | CORE-RESEARCH · part CONFLICT-with C15 | SK sends the report to `docs/findings` |
| P12 | CH hypothesis bank (TK-970), SK.where | New idea → `hyp add`; verdict → `hyp set` | 09.12 | HOOK (exists, tool) | |
| P13 | TR, rf05§2–3 | Report: verdict line, protocol link, data, months with interval and trials, deviations | 25.09 | CORE-RESEARCH · wording OBSOLETE by T04, V14 | «confirmed / refuted», Aug/Sep |
| P14 | kb:rule/kb-cards-not-handoffs, AG | Result = kb card; status and «Дальше» in the task card; `kb.py check` | 20.11 | HOOK (exists, pre-commit) | |
| P15 | cr, ex (O04), AG | A result opens with its line in trading words, number first | 11.12 | CORE-RESEARCH | «к чему это относится блять» |
| X01 | kb:В-165, kb:В-53, p1, dg18 (O18), m:no-research-forks | Research forks: coordinator + critic; the owner gets money, direction, risk, irreversible | 22.10, 20.11 | CORE-RESEARCH · CONFLICT-with B08 | «нахуй я тут нужен? критик не справится?» |
| X02 | SK.roles, ve | The verifier is another model than the executor; checks gates before approval and verdict | — | CHECKLIST | models fixed by В-281 |
| X03 | SK.roles, TV, rf07, OR | «Judge», «executor ≤ 100 steps», «hours of the Steam Deck run» | Sept–Oct | OBSOLETE by kb:В-279 (roles = executor / verifier / critic) | the Judge is not in the agent set |
| X04 | ex, kb:В-267 («ONE shared module») | One codebase: reuse the metrics and affected modules; no standalone copies | — | CORE-RESEARCH · HOOK candidate | measured: 64 files annualise Sharpe, 11 DD / re-high defs |
| X05 | ex | An analysis needed twice goes to `tools/`; one-off scripts stay out of the branch | — | CHECKLIST | |
| X06 | kb:rule/srv-no-pkill | On srv no `pkill` by name; stop your own unit | 19.11 | HOOK (exists, H8) · not a research rule | out of scope; listed for completeness |
| L01 | rf01§3 (OOS contract, consumption) | OOS touched once; once read it is in-sample forever | — | DUP-of T07 | unseen days are the OOS now |
| L02 | rf05§1 | Portfolio level: correlation, effective breadth, joint drawdown, capacity | — | REF | |
| L03 | rf10 | Live: kill criteria before the first live trade; live vs simulated; no re-optimization | — | REF | forward bot, later |
| L04 | rf08§1–3 | Drawdown as a distribution; size on the simulated tail | — | REF | |
| L05 | rf07§2–3, `scripts/effective_n.py` | Effective N formulas (Kish, autocorrelation), capped at N on short series | 26.09 | REF | «for reference» (SK) |
| L06 | `worked-example.md` | A worked example of a sweep | — | REF | no project content |
| L07 | OR (the file) | The 19-row table of owner rules for research | — | DUP-of the rulebook | every row maps to a row above; file archived |

## Counts

115 rows (F frame 14 · B before a run 24 · T the run 30 · V verdict 19 · P reporting 15 · X roles and process 6 · L generic reference 7). Primary verdict recounted by script (`rows` = lines of the table):

| verdict | rows | note |
|---|---|---|
| CORE-RESEARCH | 67 | into the rulebook; 7 also hold an existing or partial hook, 4 also sit in a critic / brief checklist, 9 sit in a conflict as the second verdict |
| HOOK (exists) | 9 | B09 prereg immutability, B16 Algorithm line, P02 key-metric words, P06 bps, P07 AUC, P10 Chronicle, P12 hypothesis bank, P14 kb card, X06 (H8, not a research rule); no new code for them |
| CHECKLIST | 10 | B03, B04, B05, B19, T25, T26, V03, V10, X02, X05 — the brief and critic lists |
| REF | 9 | B23, B24, T23, T24, L02–L06: generic method text, stays as a reference file |
| DUP-of | 9 | F05, B10, B11, B15, T12, V15, V17, L01, L07 — a second copy of a rule that has a row |
| CONFLICT-with | 7 | B08, T10, T13, T21, T30, V14, V16 (11 more rows carry a conflict as the second verdict: F07, T01, T11, T19, T20, T23, V06, P02, P08, P11, X01) |
| OBSOLETE by | 4 | F14 (В-270), T04 (В-266 + p31 + В-267), T05 (S-119), X03 (В-279) |

Rows without an owner quote («—»): 18 (F14, B11, B23, T09, T14, T23, T24, V14, V16, X02, X04, X05, L01, L02, L03, L04, L06, L07). 16 conflicts (C1–C16): 4 need a card or file edit only (C2, C12, C13, C15), 1 needs a measurement (C10), 2 need the owner's word (C4 the headline unit, C14 only if a spot study starts), the other 9 are settled by date.
Rulebook draft: 68 lines (62 non-blank), limit 120.

## Conflicts

Each: both texts, which is later, a one-line way out. «Needs the owner» only where money, direction or risk is touched; research forks are the coordinator's and the critic's (В-165).

**C1 · owner approves the protocol.** SK.gates 1: «the protocol is written, **the owner approved** («ок» in chat → into the protocol with the date)»; SK.roles: «Do not start a heavy run without an approved protocol» (25.09). В-165 (20.11): «выбор следующего шага П-42 … координатор с критиком, владельцу не выносится»; В-53 (22.10); p1. **Later: В-165 / В-53.** Way out: approval = critic PASS on the row and the protocol, the owner's design words checked verbatim (В-272); the owner reads the result and decides money, direction, risk. No owner decision needed (В-165).

**C2 · which data decides.** S-115 (26.09): «Изменение варианта принимается, если оно лучше базы в августе и в сентябре, каждый месяц отдельно»; SK.data, TP§4, TV, three reference footnotes repeat it. p31 (run window = all data) · В-266 (08.12, history starts 28.06.2025) · В-267 (09.12, «per year (2025 / 2026) and per month», pick on one year, check on the other). В-231 (29.11, **status open**): runs on other periods «не делать и не читать» before two conditions; В-259 (06.12) already runs A1 01.01–30.06 and A2 01.07–04.12. **Later: В-266 / В-267 / В-259.** No card names S-115 or В-231 in `supersedes` (checked: В-267 `supersedes: []`). Way out: the principle «each period separately, none pooled» stays (T03); the coordinator adds the `supersedes` lines and closes В-231. The `p42-two-months` memory is the default view of the review page only (01.12: period switch), not a research window.

**C3 · what ranks variants.** SK.stats: «The KPI «дней до перехая» (В-120) is the main criterion for selecting variants, money is secondary» (S-120, 27.09). S-208 (08.10): the 5-day KPI «наблюдение, не условие»; selection by Sharpe, «не доход». В-169 (21.11): the metrics are «главный критерий сравнения вместе с деньгами … не автоматический отсев». Digest line 11 / executor.md (owner 08.12): «the first number is перехай; never compare years / variants by $». VS§3 (11.12): «A rule is judged by money: Δ pp a month per line … beside the twin». В-267 (09.12): «работает» = affected Δ $ above the null in both years, перехай only a guard (≤ base × 1,25). **Not a clean contradiction: three layers.** Display order (перехай first, 08.12) · the owner's goal (stable growth: перехай together with money, S-120, В-169) · the gate for «работает» (money vs null, перехай and stops-in-a-row as guards that can veto, В-267). Way out: the rulebook states the three layers; a verdict never rests on Σ $ alone and never on перехай alone. SK's «money is secondary» (27.09) is the older sentence and goes.

**C4 · the money unit (a factor of 3 between two percentages).** (a) SK header / TP§6 / S-89 (23.09): «$500 position, account $2 500, no leverage». (b) CH rule 3: «money — $ per $500 stake». (c) p42, В-238 (01.12), executor.md, digest 11: position $1,500 = margin $500 × 3; «$ and % of $500»; p44 / В-243: p=1 column. (d) В-274 (10.12): «position = the whole deposit, no size cut, no leverage; leverage … a separate row on request»; В-268 «P&L ÷ notional»; В-271: the rung «without leverage … with the order-book depth cost at the stated deposit»; VS§1. **Later: В-274 for the breakout headline; В-238 for the $ tables and the p=1 column.** No card replaces another (`supersedes: []` on В-238 and В-274). Risk: «+3,25 % at 500 $» (VS) and «% of margin $500 at leverage 3» are not the same number. Way out: every number names its unit (position / deposit / margin, deposit size); headline = В-274; the В-238 table is a side row. **Needs the owner:** one line confirming that the headline unit is % of deposit without leverage.

**C5 · Holm as a gate.** SK.stats / TP§10 / T21 (26.09): «the interval … does not cover 0 after Holm over the batch». E03 / V06 (07.12): «corrections (Holm) as an info column, never the reason to drop»; 09.12: «если находишь что то — не рубишь гипотезу, а развиваешь». В-267 has no Holm: null p95. **Later: 07.12, 09.12, В-267.** Way out: Holm and DSR are printed, never drop a candidate; the word «работает» uses В-267 (П-42).

**C6 · «no edge».** SK last lines: «Writing «no edge» is a normal and the most frequent honest conclusion»; rf05§5 «the most common correct finding». Owner 07.12: «ищешь чтобы ниче не работало или все таки ищем что то чтобы работало?»; В-278 (11.12): never drop a hypothesis by first look or average. **Later: owner.** Way out: delete the SK sentence; «no edge» only after the four-cell FN checks and the parts (В-264, В-278).

**C7 · size of a grid.** rf03§2: «Thousands of combinations, not dozens … 250,000 backtests is a routine grid». Owner 10.12: «не надо ниче прогонять в тупую» · «нахуй ты это делаешь если идеи нет» (В-275: «a grid winner is not a setup»); В-272. **Later: 10–11.12.** Way out: a grid only along the axes the thesis names; the plateau reading (rf03) applies to a titration that has a thesis.

**C8 · verdict words.** Seven lists: Chronicle CHECK constraint `работает / не работает / не ясно / описательно` (`tools/chron.py:30,54`); hypothesis bank `+ кандидат, in work, dropped, superseded` (`chron.py:350`); В-267 `работает / кандидат / мало сделок`; CT-L9 `true plus / true minus / framed / lead / not distinguishable / не посчитано`; TR / rf05 `confirmed / refuted / unclear`, `Trade / Reject / Retest`; VS§4 «плюс, не отличим от волатильности»; В-259 `by construction / фрейминг / candidate / dropped`. `chron.py add --verdict` cannot store CT's words. **Later: CT-L9 and В-267 (11.12, 09.12).** Way out: store one of the four DB words and put the class and cell in `--metric` (`class=…; cell=TP|FP|TN|FN`) — a mapping table is in the rulebook; no schema change.

**C9 · bootstrap block.** SK.stats: «block ⌈n^{1/3}⌉» · В-267 / `affected.py`: «day-block (7 d) bootstrap». **Later: В-267** (П-42). Way out: 7-day blocks for П-42, the formula for other studies.

**C10 · the day axis of перехай.** `tools/compute/_lib/metrics.py`: «время внутри месяца — по `t1`» (exit day, canon T-21, 27.09) and В-169 «по закрытию, UTC»; `tools/p42/tk684_metrics.py`: «суточный ряд Σ $ по дню ВХОДА» «как в летописи (tk674_stats)». Two axes for one headline number. Size of the difference: **не посчитано**; the count that decides it is one recompute of перехай on one frozen trade list in both axes, minutes. Way out: pick one in the rulebook after the count; until then the axis is named beside перехай.

**C11 · drawdown as a comparison.** rf08§4: «Never compare two strategies on realized max drawdown». p35 / В-169: drawdown and перехай «next to Σ $ and Sharpe, against the base»; В-267: «перехай ≤ base × 1,25». **Later: owner rule (В-169, 21.11).** Way out: compare as measured (the owner's KPI), print «one realization», never as a worst case or a risk budget (SK.refuse stays).

**C12 · the name «R2».** SK.stats / TP§10 / TV: «rule R2 (П-02 §12, Судья `b39d9c5`)» (26.09). p44, p45, В-240, В-243: «R2» = the П-42 base («R2 + nc24 = 190 000»). Way out: rename the first «R2-П-02» or delete it with T21.

**C13 · citation numbers.** SK, TP, TV, rf01 / rf05 / rf07 cite SETTLED numbers as «В-N» (В-115, В-116, В-120, В-109, В-129, В-93, В-68, В-39, В-213). Both numberings exist: В-115 is «Арбитраж схождений: глубина стакана не нужна никогда» (09.11), the intended card is **S-115** (26.09); same for В-109, В-116, В-120, В-129, В-93, В-68, В-39. A reader who follows the text lands on a different card (measured: eight of the nine numbers have a different card under «В-N»; В-213 has none, only S-213). Way out: S-N in the rulebook; one sweep of the skill files.

**C14 · fee for spot.** p12: «spot maker 6.25 / taker 7.5 bps, minus 10 % refund» (В-47, 20.10; В-71, В-88). В-269 (10.12): derivatives VIP 3, «the 10 % rebate … stays where the engine already applies it». Spot is not in В-269 (TK-1006 flagged it). **Later: В-269 for futures; spot stays per p12 until the owner speaks.** Needs the owner only if a spot study starts.

**C15 · where a report lives.** SK.where: «report with a verdict → `docs/findings/<topic>-<date>.md` by `templates/report.md`». В-179 (23.11): analysis results in the DB, not md; AG: «Analyses … `docs/findings/`». **Later: В-179 for tables.** Way out: tables in the srv DB; a short verdict report (≤ 1 page) in the task card or `docs/findings` with the DB pointer.

**C16 · the ladder.** В-268 (09.12): «≥ 3 % per month unleveraged, every month» as the working bar; «5–10 %/month = direction». В-271 (11.12): target = the next rung above the measured level; «больше 5 пока нет смысла». **Later: В-271.** Way out: the rungs are the ladder; 3 % is one rung; nothing is quoted above 5 for now.

## Research rulebook draft

One file, proposed path `docs/research/RULEBOOK.md`, 68 lines (the block below is the whole file; `[id]` = rows of the table). It is written so that a thread reads one page: frame → before → run → verdict → reporting. Conflicts are resolved as proposed in § Conflicts; the three marked **owner** wait for the owner's word.

```
# Research rulebook (alpha)
Orders above all: В-277 (never agree because it was said; line 1 carries the number) · В-278 (critical thinking is not distrust: parts first).
A later owner word beats an earlier one. Cards: В-N from 14.10.2026, S-N = SETTLED registry (Sept–Oct). Frame page: docs/research/VESSELS.md.

## 1. Frame
- Month % = wins n × W − small minuses n × S − stops n × L; size multiplies all three. Every result shows the four vessels and NET. [F03]
- A task = one VESSELS row: vessel · reason (who pays) · pp a month · COUNTED ceiling · opposite direction · data that sees the object. No row, no task. [F04, F06]
- Not started only if the counted ceiling < 0,2 pp a month; an estimate stops nothing; a count under an hour is always made. [F05]
- Target = the next rung (2→3→4→5 % a month, deposit named), as the SUM of levers, never one task's bar. Nothing above 5 for now. [F07, F08, C16]
- A lever changes the size of trades the base takes, never which trades; each is measured alone, then enters the ledger. [F08, F09]
- A rule «in the moment» = «if X is seen in feed F, do Y»: what we see · how many of our trades it touches · its twin by price alone. [F11]
- Headline unit: position = the whole deposit, no leverage, % a month, deposit named; the $1,500 (margin $500 × 3) tables and p=1 are a side row. [T11, T10, C4: owner]
- Thought experiment first: budget from the target → hypothesis → tune. A strategy that trades an event itself is a separate line, opened by the owner's word. [F10, F12]

## 2. Before a run
- Thesis in one line: payer → event → reaction. No thesis, no run, no recut, no grid. A grid winner is not a setup. [B01, B10]
- The data SEE the object at the decision moment (wall → book, not tape; liquidation → liquidation stream). A proxy is not run: «no data». [B02]
- Owner's words verbatim; two columns: his word | our definition | decides?; a condition he never said goes to the coordinator first. [B04]
- The comparison answers the question asked (both written). State the smallest effect the bar sees and a dumb rule beside it; blind → «expected unclear». [B05, B06]
- Plan numbers vs the owner's design; unit cost × count; data sanity; a smoke slice. [B03]
- Prereg (immutable; amend, never edit): thesis · row · data · frozen set · variants table · metric set (§5) · trial budget · verdict rule (§4) · falsifier with a number. [B07, B09, B11, B12]
- Approval = critic PASS on row + protocol, owner's design words checked. The owner decides money, direction, risk, the irreversible. [X01, B08, C1]
- Compute only the delta: «exists / new / cost» before a pass > 15 min; first look up the cell store; a byte-equal result is ready. [B14, B15]
- Data: Binance only for П-42; event level, no per-second aggregates; CryptoHFTData before «no data»; windows 5–60 min; exact model first. [B17–B22]
- Trial counter starts now: every cell, discarded variant, chat sketch; methods are not hypotheses in the Holm batch. [B13]
- Card line: «Algorithm: variants — measurement — chosen — because». [B16]
- Report opens with a data sheet: source, symbols, bounds, gaps, checks; the raw series was looked at. [B23]
- Roles: the verifier is another model than the executor; deviations from the prereg are written, not silent. [X02, B09]

## 3. The run
- Fee: Bybit VIP 3 futures maker 1,4 / taker 3,5 bps per leg by order type, Binance too; VIP 0 = side row; spot per p12 until the owner speaks. [T01, C14]
- Window: all data for all participants (from 28.06.2025); shorter only with a named reason on top. Per year and per month; pooled = extra column. [T02, T03]
- Honest run: no look-ahead; engine fills (name the fill line); delay at 4 ms AND 200 ms; reconcile with the reference before numbers. [T08, T09]
- P&L in simple returns (short = 1 − c1/c0); every table opens with the unit it is in. [T14, T11]
- A rule is checked in three stages: alone on K0 and on the current base · + each lever · × lever combinations (trials counted, best-of-many flagged). [T17]
- An action is compared with the base on the AFFECTED setups vs a same-count month-stratified null (`tools/p42/affected.py`) and with its twin. [T16, T18]
- Pick on one year, check on the other, both ways; the unseen days after the pick decide; never a new rule from the same grid cells. [T06, T07, T29]
- Search mode: nearest-to-working first; a partial hit is developed, never closed; Holm and DSR are info columns. [V06, C5]
- Cause before verdict: mechanism by trades → 1–3 fixes → then compare. Bad trade: deviation → cut loss → turn positive; filters last. [V07, T25]
- Observation = a day; no t-statistic over trades; day-block bootstrap (7 days for П-42). [T20, C9]
- A change that only cuts drawdown or cost: lower bound of the day-difference ≥ −$X each month, X set before the run. [T22]
- Judge and improve each П-42 line on its own; a combination of lines is not the fix (a line is not a lever). [T27]
- One codebase: reuse the metrics and `affected.py` modules, no standalone copies; an analysis needed twice goes to `tools/`. [X04, X05]
- ML: all candidate events, every feature + rule parameters, no pre-filter; a claim = «из 100 сигналов верны N» + base rate, never AUC. [T28, P07]

## 4. The verdict
- Verdict rule written before the run and applied unchanged; a blind bar → «not distinguishable (sees ≥ X)» by amendment. [V01]
- Four cells: TP / FP / TN / FN, each with its checks; the 7 complaints of В-264 are the checklist. [V02]
- «Работает» for an action (В-267): both years affected Δ > 0 and > null p95; CI > 0 in one year; ≥ 50 % months ≥ 0; holds without best month and coin; перехай ≤ base × 1,25. [V13]
- Every «yes»: found on these data? best of how many? by construction? how few trades? unseen days? Stated as good + ONE caveat. [V09, P09]
- Every «no»: nearest-to-working variant, the opposite action counted, stops and small minuses separately, the list of what was NOT checked. [V08, F06]
- A skip filter by stop enrichment (stops cut % vs trades cut %), never «without N stops ≈ 0». [V10]
- Twin not beaten → «плюс, не отличим от волатильности»; bar «net > 0 in both years». After a run moves 5–7 give leads, not verdicts. [V11, V12]
- Words: stored (Chronicle) works / does not work / unclear / descriptive; class and cell in `--metric`: true plus = TP · true minus = TN · framed, lead, not distinguishable = unclear + class · «не посчитано» = unclear. [V14, C8]
- Any claim about a study → the critic first; never invent a child's rationale; read the card's Result before calling an item open. [V05, V18]

## 5. Reporting
- Line 1: its line in trading words + number (Да / Нет / Частично / Не посчитано); last line: the count that decides it and its cost. [F01, V15, P15]
- First number = перехай (max days to a new P&L high), axis named. Beside it: DD $ and %, WR, Sharpe, max stops and minuses in a row, n of each, R:R; against the base; p=1 too. [P02, C3, C10]
- Stops n·$ and small minuses n·$ as two lines, wins n·$, NET; by year and month. Avg win and avg loss each with its count; never a median or a mixed per-trade mean. [V04, P03]
- A group result = the trade-by-trade list + the sum without its top 3 (and without best month, best coin). [P03]
- Monthly table with WR, Sharpe, %, months ≥ 3 %; never a year total as a benchmark; equity 100 % compounding + % axis. [P05, T15]
- Numbers measured / model / guess; «найдено на этих данных» and «by construction» at first mention; drawdown = «one realization». [P01, P09, P08]
- Every claim: n vs the expected count; split chosen after outcomes?; splits looked at; what the sum rests on — else «фрейминг». [V03]
- Tables to the srv DB, run-keyed; Chronicle entry `chron.py add` with `--metric` + src; card holds «Weak points»; `chron.py check` before a merge. [P10, P11, P14]

## 6. Files
Stays: VESSELS.md (frame), CRITICAL-THINKING.md (moves + brief checklist), CHRONICLE.md (tool manual), skill references 01 03 04 05 07 08 10 (generic), scripts.
```

Replaced and rewritten (the rulebook becomes the one place; each file keeps a pointer line):

| file | what happens |
|---|---|
| `SKILL.md` | frontmatter kept, description rewritten (F14); body cut to ~30 lines: where things are, the five gates as a pointer to the rulebook; «Data contract», «Statistics», «Refusals», the two В-261 / п. 48 paragraphs move to the rulebook |
| `references/owner-rules.md` | archived (L07); every row is a rulebook line |
| `templates/protocol.md` | rewritten in place: §4 data table (Aug/Sep), §6 KPI wording, §8 day noise, §11 Steam Deck cost out; sections from the rulebook §2 in |
| `templates/review.md` | rewritten: the Judge → critic (protocol) and verifier (report); gate rows from rulebook §2–§4 |
| `templates/report.md` | rewritten: verdict words from §4, «confirmed / refuted» out |
| `references/01 05 07` | one Cyrillic footnote each (`*В alpha OOS = …*`, `*В alpha порога нет …*`) deleted or replaced by one line pointing at the rulebook (В-248: documents in English) |
| `VESSELS.md` § 2 | the ceiling gate stays here; the SK copy (F05) goes |
| `CRITICAL-THINKING.md` § 3 | stays; the rulebook has the same rule in one line (V15 = F01) |

## Hooks / checklist to add

Measured on the done task cards (370 cards, 350 done, 257 with a run word «Σ|P&L|Sharpe», **146 of them since 01.12**; word presence by regex, an upper bound of non-compliance, not a read of the cards): missing in those 146 — «in a row» 128 (88 %), a four-cell word 129 (88 %), «top 3» 123 (84 %), R:R 112 (77 %), fee / VIP 101 (69 %), «by month» 85 (58 %), p=1 84 (58 %), window 24 (16 %). The H2 gate checks six words (перехай, DD, WR, Sharpe, stops, small minuses) and none of these eight. TK-1006's rule: a pattern with > 3 % hits on ordinary messages is dropped; the numbers above are a share of cards, so the first step is a warning.

| id | what | where | check | risk and measure first |
|---|---|---|---|---|
| HR1 | run card names R:R, «in a row» (max stops / minuses), fee, window | `tools/kb.py` `CARD_METRICS` (H2) | add four regexes; same escape «Metrics: n/a — reason» | high block share (69–88 %); **warn two weeks, then block**; count with `tools/rules-validate.py` |
| HR2 | a run card with a verdict line names its cell | `tools/kb.py` card gate | `работает / не работает / не ясно` in a line starting «Verdict» and no `TP|FP|TN|FN|true plus|…` | 88 % lack the word today; warn first |
| HR3 | the Chronicle stores class and cell | `tools/chron.py add` (kind verdict) | require `--metric cell=…` and one of `--same-data` / `--unseen`; no schema change (C8) | old entries immutable: gate for new entries from a date |
| HR4 | critic / executor brief carries the checklist path | `alpha_hooks.py` spawn gate (H4 branch) | brief contains `CRITICAL-THINKING` unless «Row: n/a» | near zero; costs one path, not 350 tokens |
| HR5 | one metrics module and one day axis | `tools/check-sprawl.py` | a new file defining `sharpe`, `maxdd`, `rehigh`, `gap_longest`, `uw`, `underwater` or `sqrt(365)` outside `tools/compute/_lib/metrics.py` → warn | measured: **64** non-archive, non-test files annualise Sharpe with √365; **11** DD / re-high definitions in **10** files; fix C10 first |
| HR6 | the injected CHECK text gets three lines | `alpha_hooks.py` `CHECK` | add (6) money unit named (position / deposit / margin), (7) question answered = question asked, (8) what the bar could see | text only; no false positive |
| HR7 | «не работает: story» in a coordinator message | `alpha_hooks.py` Stop | measure only: `не работает` followed by `:` and no digit in the line, on the 1 493 base messages | add only if < 3 % and the true hits are real |
| HR8 | weekly validation gets three research counts | `tools/rules-validate.py` | share of new run cards with the words of HR1 · share of verdict entries with a cell · share of briefs with the checklist path | extends the TK-1006 section «Validation» |
| HR9 | citation sweep | one-off, not a hook | replace raw «В-109 / 115 / 116 / 120 / 129 / 93 / 68 / 39 / 213» in `.claude/skills/alpha-research/**` by `S-N` (C13) | grep; minutes |
| HR10 | `supersedes` lines | coordinator, one commit | S-115 and В-231 named in the card that replaced them (C2); В-274 and В-238 related (C4) | cards are the owner's decisions: only the `supersedes` field, no text |

Checklist addition for every critic brief (research): «the unit of every % (position / deposit / margin) and the fee line quoted; the run window quoted; the day axis of перехай named; the verdict word mapped to the four DB words».

Cannot be code (judgment, kept in the rulebook and the critic file): thesis quality (B01), data sees the object (B02), definitions «his / ours» (B04), the question answered (B05), cause before verdict (V07), nearest-to-working and opposite direction (V08), framing (V03), «found on these data» (P09, label presence is only partly checkable).

## Method

Algorithm: variants — (a) read every source and rewrite it as one text at once; (b) keep the TK-1006 table format, merge duplicates row by row, mark conflicts as they are found, then draft the rulebook from the rows; (c) a script that clusters sentences; measurement — the rows built by (b) showed the same rule in up to nine places (T04), four copies (V03), two (F05), and 16 conflicts between files, so a hand merge with the old ids was kept; clustering would have lost the dates; chosen — (b), because the rows keep the owner's date and the card, which is what «never drop an owner rule without the card that supersedes it» needs.

Weak points: (1) 440 of 477 decision cards were listed by title only; a research rule inside a card with an unrelated title is missed (the sweep used 40 Russian and English title words). (2) References 04, 05, 07, 08, 10 were read by headings, project footnotes and the gate lines, not in full; rules inside their bodies are carried as REF. (3) The card-gap counts are a regex proxy on 146 cards, not a read; «in a row» may be written as «streak» or a table header. (4) C10 (day axis) and the factor in C4 are named, not measured; C10's size is «не посчитано». (5) I could not test a hook: the HR rows are specifications, and HR1 / HR2 will block 58–88 % of new cards unless introduced as a warning. (6) 18 rows have no owner quote (the «—» list in § Counts); they stay as the coordinator's rules, unconfirmed. (7) The rulebook merges the rules of at least 6 authors and dates; a line may read stronger or weaker than its card (each carries `[id]` for checking). (8) The decision to put approval in the critic (C1) rests on В-165 and В-53, not on a recent owner sentence about protocol approval; he may want the old step for money-touching runs.
