# Research rulebook (alpha)

Orders above all: В-277 and В-278 — digest 1–2 (the standard `CRITICAL-THINKING.md`); not restated here. Rules marked «digest n» have their one home in the memory digest (`~/.claude/projects/C--visual-projects-alpha/memory/MEMORY.md`), «hook» — in `.claude/hooks/alpha_hooks.py` / `tools/kb.py precommit`.
Authority: a later owner word beats an earlier one it replaces or contradicts (where it leaves the earlier one standing, §0 applies); a file, script or hook is not an owner word (a tree-vs-card conflict goes to him; cases: `kb/task/TK-1008/decisions-in-force-2026-12-11.md` §6). Old cards are cited S-N, new В-N (В-115 ≠ S-115).
Map: frame — `VESSELS.md` · thinking moves + brief checklist — `CRITICAL-THINKING.md` · procedure + method references — skill `alpha-research` · tool manual — `CHRONICLE.md` · `[F03]` = row ids of `kb/task/TK-1008/research-rules-audit-2026-12-11.md` · critic record `docs/research/reviews/tk1008-critic-2026-12-12.md`.

## 0. Owner decisions pending (the later card does not say it replaces the earlier, so by the line above both stay and both are printed until he answers)
- **C4 · headline money unit — owner decision pending.** A: В-274 (10.12): headline = month % of the whole deposit, no size cut, no leverage, deposit named; leverage only as a separate row on request. B: В-238 (01.12) + В-243 (02.12): position $1,500 = margin $500 × 3, $ on the position, % of $500, the p=1 column in every report. Until then both are printed and every number names its unit (position / deposit / margin).
- **C14 · spot fee — owner decision pending (dormant: no spot study runs).** A: В-47 (20.10), В-71 (30.10): spot maker 6,25 / taker 7,5 bps at his account rate, minus the 10 % refund. B: В-269 (10.12): the Bybit VIP 3 grid for every P&L, which names derivatives only. Until then futures follow §3; a spot study asks first.
- **C17 · latency — settled by the critic's reading (a research fork, В-165), no owner needed.** 20.11 В-162 / В-168: 4 ms, not emulated. 02.12 В-245 (his «а почему ты кстати не сделал тест на уменьшение задержки. до 3-2 мс?») reopened a curve. Rule: headline 4 ms; the 0–200 ms curve (TK-831; the 200 ms is the audit's wording, not his) is a side row only.
- **C18 · page leverage — owner decision pending.** A: В-238 (01.12): position $1,500 = margin $500 × 3, $ on the position, % of $500. B: В-255 (04.12): page money at leverage 5 = $2,500 on $500 margin, base stop 2,5 %; В-255 says it replaces only the 4 % stop of В-254, not В-238. Until then every number names the position size and the leverage.

## 1. Frame
- Month % = wins n × W − small minuses n × S − stops n × L; size multiplies all three. Every result shows the four vessels and NET. [F03]
- A task = one VESSELS row: vessel · reason (who pays) · pp a month · COUNTED ceiling · opposite direction · data that sees the object. No row, no task. [F04, F06]
- Not started only if the counted ceiling < 0,2 pp a month; an estimate stops nothing; a count under an hour is always made. [F05]
- Target = the next rung (digest 13) as the SUM of levers, never one task's bar; nothing above 5 for now (В-271). [F07, F08, C16]
- A level is quoted with its deposit, the order-book depth cost at that deposit and the fill line named (engine fills or book replay); a rung is not «reached» while the two fill lines disagree (В-271, В-274). [T11]
- A lever changes the size of trades the base takes, never which trades; each is measured alone, then enters the ledger with its overlaps. [F08, F09, В-259]
- A rule «in the moment» = «if X is seen in feed F, do Y»: what we see · how many of our trades it touches · its twin by price alone. A strategy that trades an event itself is a separate line, opened by his word. [F11, F12]
- Thought experiment first: budget from the target → hypothesis → tune; a benchmark is a plan row, not a gain. [F10]

## 2. Before a run
- Thesis in one line: payer → event → reaction. No thesis, no run, no recut, no grid; a grid winner is not a setup. A grid only along the axes the thesis names (C7). [B01, B10]
- The data SEE the object at the decision moment (wall → book, not tape; liquidation → liquidation stream). A proxy is not run: «no data». Before «no data» on Binance book / liquidations / ticks: CryptoHFTData (key on srv). [B02, B19]
- His words (verbatim, digest 17) in two columns: his word | our definition | decides?; a condition he never said goes to the coordinator first. Name the scope of an inherited conclusion; restate and credit his idea. [B04, L07]
- The comparison answers the question asked (both written). State the smallest effect the bar sees and a dumb rule beside it; blind → «expected unclear». [B05, B06]
- Plan numbers vs his design; unit cost × count; data sanity; a smoke slice. [B03]
- Prereg (immutable; amend, never edit): thesis · row · data · frozen set · variants table (columns in trade order, values from run arguments) · metric set (§5) · trial budget · verdict rule (§4) · falsifier with a number. [B07, B09, B11, B12]
- Approval = critic PASS on row + protocol, his design words checked; the protocol is not sent to him (В-165; who decides what: digest 18; launch at once: AGENTS Permission 27.11). [X01, B08, C1]
- Compute only the delta: «exists / new / cost» before a pass > 15 min; look up the cell store first; a byte-equal result is ready. [B14, B15]
- Data: Binance only for П-42 (aggTrades, bookDepth, exchangeInfo); event level, never per-second aggregates; windows 5–60 min; the exact exchange model first, simplify only if proven. [B17–B22]
- Trial counter starts now: every cell, discarded variant, chat sketch; methods are not hypotheses in the Holm batch. [B13]
- Card: the «Algorithm» line and «Weak points» are required by the card gate (hook). [B16]
- Report opens with a data sheet: source, symbols, bounds, gaps, checks; the raw series was looked at. [B23]
- Deviations from the prereg are written, never silent (the verifier is another model than the executor: `.claude/agents/verifier.md`). [X02, B09]

## 3. The run
- Fee: Bybit VIP 3 futures maker 1,4 / taker 3,5 bps per leg by order type, Binance too; the 10 % rebate stays where the engine applies it; VIP 0 = side row; every brief states the fee. Spot: §0 C14. [T01]
- Window: all data for all participants (history from 28.06.2025, В-266); shorter only with a named reason on top. Per year, per month, per coin and per side; pooled = an extra column (В-77, В-78). [T02, T03]
- Honest run: no look-ahead; engine fills (the fill line named); delay 4 ms as the headline (В-162, В-168), the curve 0–200 ms a side row (§0 C17); reconcile with the reference before any number. [T08, T09]
- A speedup never skips a tick: every tick stays visible to the strategy (В-184). A speed comparison is before / after on the real runtime and real data, never a bench (В-20, В-21). [В-184]
- P&L in simple returns (short = 1 − c1/c0); every table opens with its unit. [T14, T11]
- A rule is checked in three stages: alone on K0 and on the current base · + each lever · × lever combinations (trials counted, best-of-many flagged). [T17]
- An action is compared with the base on the AFFECTED setups vs a same-count month-stratified null (400 draws, `tools/p42/affected.py`) and with its twin; pick by affected Δ − null p50, not raw $ (raw $ favours cells that act least or boost most). [T16, T18]
- Pick on one year, check on the other, both ways; no third month; no waiting for one. Unseen days decide and are used up once read: a second rule checked on them is in-sample. Never a new rule from the same grid cells. [T06, T07, T29]
- Forward check = the same frozen engine and cells on the days after the freeze, run on his word, not by the calendar (В-185). A change of the headline reading after a count is his word, written as a deviation (В-157).
- Search mode: nearest-to-working first; a partial hit is developed, never closed; Holm and DSR are info columns, never the reason to drop. No hit on a wide fraction → narrow it first; reject only when the narrow one shows no plateau either (В-23). [V06, C5, В-23]
- Cause before verdict: mechanism by trades → 1–3 fixes → then compare. Bad trade: deviation from his rule → cut loss → turn positive; filters last. [V07, T25]
- Observation = a day; no t-statistic over trades; day-block bootstrap (7 days for П-42, ⌈n^{1/3}⌉ elsewhere). [T20, C9]
- A change that only cuts drawdown or cost: lower bound of the day-difference ≥ −$X each month, X set before the run. [T22]
- Judge and improve each П-42 line on its own; a combination of lines is not the fix. [T27]
- One codebase: reuse the metrics and `affected.py` modules, no standalone copies; an analysis needed twice goes to `tools/`. [X04, X05]
- Before any live contour (S-88, S-90, S-93): the candidate is checked at the real position size with real fills, under no deadline; lot sized from the worst case; a cap on the total exposure (the dollar number is his, not named yet); an emergency switch (BTC crash / daily loss); a stop on the exchange; wick-history and thin-book coins out; a stress test on the 10–11.10.2025 crash; a portfolio simulation (worst deposit day); a market exit that walks the book. No cap on the NUMBER of positions.
- ML: all candidate events, every feature + rule parameters, no pre-filter. A model claim = «из 100 сигналов верны N» + base rate, never AUC. [T28, P07]

## 4. The verdict
- Verdict rule written before the run and applied unchanged; a blind bar → «not distinguishable (sees ≥ X)» by amendment, never a flip. [V01]
- Four cells TP / FP / TN / FN, each with its checks; the 7 complaints of В-264 are the checklist. [V02]
- «Работает» for an action (В-267): both years affected Δ > 0 and > null p95; CI > 0 in one year; Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month and coin; перехай ≤ base × 1,25 and max stops in a row ≤ base + 1. [V13]
- «Кандидат» = Δ > 0 in both years, > p95 in one and > p50 in the other (→ forward days, not a decision). «Мало сделок» = < 20 affected setups a year. n ≥ 100 trades is only the «we trade» gate, never an analysis filter (S-82). [V13]
- Every «yes»: found on these data? best of how many? by construction? how few trades? unseen days? Stated as good + ONE caveat (digest 3). [V09, P09]
- Every «no»: nearest-to-working variant, the opposite action counted, stops and small minuses separately, the list of what was NOT checked. «No edge» only after the method was audited against the source idea; never a one-line «не работает: <story>». [V08, F06]
- Cutting stops + small minuses is a result even if Σ $ stays flat; the trade-off is stated in counts, never dismissed (В-263). A skip filter is judged by stop enrichment (stops cut % vs trades cut %), never «without N stops ≈ 0». [V04, V10]
- Twin not beaten → «плюс, не отличим от волатильности»; bar «net > 0 in both years». After a run, moves 5–7 give leads, not verdicts. [V11, V12]
- Words: stored (Chronicle) works / does not work / unclear / descriptive; class and cell in `--metric`: true plus = TP · true minus = TN · framed, lead, not distinguishable = unclear + class · «не посчитано» = unclear. [V14, C8]
- Claims about a study go through the critic, cards are read before an item is called open: digest 6 and 9. [V05, V18]

## 5. Reporting
- Line 1: its line in trading words + number (digest 14; Да / Нет / Частично / Не посчитано); last line: the count that decides it and its cost. [F01, V15, P15]
- First number = перехай (max days to a new P&L high), its day axis named (C10: exit day vs entry day, not counted yet). Beside it: DD $ and %, WR, Sharpe, max stops and minuses in a row, n of each, R:R; against the base; p=1 too. A verdict never rests on Σ $ alone or on перехай alone (C3). [P02, C10]
- Money units: digest 11 (hook: never bps); while §0 C4 is pending every number names its unit.
- Stops n·$ and small minuses n·$ as two lines, wins n·$, NET; by year and month. Avg win and avg loss each with its count; never a median or a mixed per-trade mean. [V04, P03]
- A group result = the trade-by-trade list + the sum without its top 3 (and without the best month and coin). [P03]
- Monthly table with WR, Sharpe, %, months ≥ 3 % (a year total is never a benchmark: digest 13); equity charts: `.claude/skills/poteto-mode/references/owner-rules.md`. [P05, T15]
- Labels measured / model / guess: digest 10. No number without its interval and trial count; «найдено на этих данных» and «by construction» at first mention; drawdown = «one realization». [P01, P09, P08]
- Every claim: n vs the expected count; split chosen after outcomes?; splits looked at; what the sum rests on — else «фрейминг». [V03]
- Tables to the srv DB, run-keyed; the Chronicle entry via `chron.py add` with `--metric` + src; the card holds «Weak points»; `chron.py check` before a merge. [P10, P11, P14]

## 6. Files
Stay: VESSELS.md · CRITICAL-THINKING.md · CHRONICLE.md · skill references 01 03 04 05 07 08 10 and `scripts/` (generic method). The skill body keeps the procedure only. Replaced and archived 12.12 (`docs/archive/alpha-research-2026-12-12/`): the old skill body («data contract», «statistics», «refusals», «roles»), `owner-rules.md`, the three old templates.
