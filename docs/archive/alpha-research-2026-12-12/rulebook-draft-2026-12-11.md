# Research rulebook — draft of 11.12.2026 (archived; replaced by docs/research/RULEBOOK.md on 12.12)

Source: `kb/task/TK-1008/research-rules-audit-2026-12-11.md`, section «Research rulebook draft». The draft is kept as written; the critic fixes A-1 … A-9 are in the live file.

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
