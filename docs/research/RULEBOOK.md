# Research rulebook (alpha)

Orders above all: В-277 and В-278 — digest 1–2 (the standard `CRITICAL-THINKING.md`); not restated here. **В-282 (owner 12.12) over every line below: research is search — no result kills or crowns a variant, every result is a direction (§4, first line); only the measurement stays rigid.** Rules marked «digest n» have their one home in the memory digest (`~/.claude/projects/C--visual-projects-alpha/memory/MEMORY.md`), «hook» — in `.claude/hooks/alpha_hooks.py` / `tools/kb.py precommit`.
Authority: a later owner word beats an earlier one on the point it covers; the earlier stands for what the later does not touch. A file, script or hook is not an owner word: a tree-vs-card conflict is closed by the card (cases: `kb/task/TK-1008/decisions-in-force-2026-12-11.md` §6). A conflict the cards decide is closed by this line and not sent to him (owner 12.12: «на что мне нужно ответить? я чет не пойму все же есть в доке»); one with no deciding word on money, risk or the irreversible goes to him (digest 18). Old cards are cited S-N, new В-N (В-115 ≠ S-115).
Map: frame — `VESSELS.md` · thinking moves + brief checklist — `CRITICAL-THINKING.md` · procedure + method references — skill `alpha-research` · tool manual — `CHRONICLE.md` · `[F03]` = row ids of `kb/task/TK-1008/research-rules-audit-2026-12-11.md` · critic record `docs/research/reviews/tk1008-critic-2026-12-12.md`.

## 1. Frame
- Month % = wins n × W − small minuses n × S − stops n × L; size multiplies all three. Every result shows the four vessels and NET. [F03]
- A task is framed as one VESSELS row: vessel · reason (why money comes; who pays only where the feed shows it) · pp a month · COUNTED ceiling · opposite direction · data that sees the object. The row is guidance: it frames a task and goes into the brief, a missing row blocks nothing (В-282). [F04, F06]
- The counted ceiling (a count under an hour is always made) sizes the expectation and orders the queue: a ceiling < 0,2 pp a month is a small lever for the ledger, not a reason to refuse a task; an estimate orders nothing (В-282). [F05]
- Target = the next rung (digest 13) as the SUM of levers, never one task's bar; nothing above 5 for now (В-271). [F07, F08, C16]
- A level is quoted with its deposit, the order-book depth cost at that deposit and the fill line named (engine fills or book replay); a rung is not «reached» while the two fill lines disagree (В-271, В-274). [T11]
- A lever changes the size of trades the base takes, never which trades; each is measured alone, then enters the ledger with its overlaps. [F08, F09, В-259]
- A rule «in the moment» = «if X is seen in feed F, do Y»: what we see · how many of our trades it touches · its twin by price alone. A strategy that trades an event itself is a separate line, opened by his word. [F11, F12]
- Thought experiment first: budget from the target → hypothesis → tune; a benchmark is a plan row, not a gain. [F10]

## 2. Before a run
- Thesis in one line: what we see → what we do → why money comes (a reason, never a condition on who is forced or pays: В-273). No thesis, no run (В-272: the data and the trial counter need a named object); a grid only along the axes the thesis names (C7); the best cell of a grid is a direction, never the winner, and cuts none of its neighbours (В-282). [B01, B10]
- The data SEE the object at the decision moment (wall → book, not tape; liquidation → liquidation stream). A proxy is not run: «no data». Before «no data» on Binance book / liquidations / ticks: CryptoHFTData (key on srv). [B02, B19]
- His words (verbatim, digest 17) in two columns: his word | our definition | decides?; a condition he never said: the routing is `.claude/agents/critic.md` (framing check). Name the scope of an inherited conclusion; restate and credit his idea. [B04, L07]
- The comparison answers the question asked (both written). State the smallest effect the bar sees and a dumb rule beside it; blind → «expected unclear». [B05, B06]
- Plan numbers vs his design; unit cost × count; data sanity; a smoke slice. [B03]
- Prereg (immutable; amend, never edit): thesis · row · data · frozen set · variants table (columns in trade order, values from run arguments) · metric set (§5) · trial budget · reading rule (§4: what is counted, how the result is labelled — the record of the plan, not a guillotine) · falsifier with a number (what would show the idea wrong at THIS definition; a label, not a closure). [B07, B09, B11, B12]
- Approval = critic PASS on row + protocol, his design words checked; the protocol is not sent to him (В-165; who decides what: digest 18; launch at once: AGENTS Permission 27.11). [X01, B08, C1]
- Compute only the delta: «exists / new / cost» before a pass > 15 min; look up the cell store first; a byte-equal result is ready. [B14, B15]
- Data: Binance only for П-42 (aggTrades, bookDepth, exchangeInfo); event level, never per-second aggregates; windows 5–60 min; the exact exchange model first, simplify only if proven. [B17–B22]
- Trial counter starts now: every cell, discarded variant, chat sketch; methods are not hypotheses in the Holm batch. [B13]
- Card: the «Algorithm» line and «Weak points» are required by the card gate (hook). [B16]
- Report opens with a data sheet: source, symbols, bounds, gaps, checks; the raw series was looked at. [B23]
- Deviations from the prereg are written, never silent (the verifier is another model than the executor: `.claude/agents/verifier.md`). [X02, B09]

## 3. The run
- Fee: Bybit VIP 3 futures maker 1,4 / taker 3,5 bps per leg by order type, Binance too (В-269: «у нас по дефолту можно считать что комиссия вип 3 байбита. ну такая же на бинансе эквивалент»); the 10 % rebate stays where the engine applies it; VIP 0 = side row; every brief states the fee. Spot: В-269 names derivatives only, so В-47 stands (his account rate, maker 6,25 / taker 7,5 bps, minus the 10 % refund); no spot study runs now. [T01]
- Window: all data for all participants (history from 28.06.2025, В-266); shorter only with a named reason on top. Per year, per month, per coin and per side; pooled = an extra column (В-77, В-78). [T02, T03]
- Honest run: no look-ahead; engine fills (the fill line named); delay 4 ms as the headline (В-162, В-168), the delay curve (TK-831; В-245 «до 3-2 мс») a side row only, the headline is not reopened; reconcile with the reference before any number. [T08, T09]
- A speedup never skips a tick: every tick stays visible to the strategy (В-184). A speed comparison is before / after on the real runtime and real data, never a bench (В-20, В-21). [В-184]
- Binary: every NEW build before a production run is a PGO build (profile on real data) equal to the non-PGO build byte for byte; a production run on a non-PGO build is not started (В-32; owner 16.10: «А ну давай с пго хули там»). `breakout tick` has no PGO builder now (`tools/compute/build-pgo.sh` is calc-era); TK-738 practice — a plain binary gated byte for byte against a PGO one — breaches this line. `tools/build-release.sh` («PGO-сборки здесь нет», 10.10; it builds the removed `lob`) is older than the card and stale. [В-32]
- P&L in simple returns (short = 1 − c1/c0); every table opens with its unit. [T14, T11]
- A rule is checked in three stages: alone on K0 and on the current base · + each lever · × lever combinations (trials counted, best-of-many flagged). [T17]
- An action is compared with the base on the AFFECTED setups vs a same-count month-stratified null (400 draws, `tools/p42/affected.py`) and with its twin; rank by affected Δ − null p50, not raw $ (raw $ favours cells that act least or boost most); the ranking orders what to develop first and cuts nothing (В-282). [T16, T18]
- Read on one year, check on the other, both ways; no third month; no waiting for one. Unseen days are the honest check and are used up once read: a second rule checked on them is in-sample. A rule or cut found on cells already read is labelled «found after the look» and gets its own check on days not yet seen — it is developed, not discarded (В-282). [T06, T07, T29]
- Forward check = the same frozen engine and cells on the days after the freeze, run on his word, not by the calendar (В-185). A change of the headline reading after a count is his word, written as a deviation (В-157).
- Search mode: nearest-to-working first; a partial hit is developed, never closed; Holm and DSR are info columns, never the reason to drop. No hit on a wide fraction → narrow it first; a narrow one with no plateau is recorded as «no money at this definition» with the cells read, and the idea stays open for another definition (В-23, В-282). [V06, C5, В-23]
- Cause before verdict: mechanism by trades → 1–3 fixes → then compare. Bad trade: deviation from his rule → cut loss → turn positive; filters last. [V07, T25]
- Observation = a day; no t-statistic over trades; day-block bootstrap (7 days for П-42, ⌈n^{1/3}⌉ elsewhere). [T20, C9]
- A change that only cuts drawdown or cost: it is called «safe to adopt» when the lower bound of the day-difference ≥ −$X each month, X set before the run; short of it, it stays a direction. [T22]
- Judge and improve each П-42 line on its own; a combination of lines is not the fix. [T27]
- One codebase: reuse the metrics and `affected.py` modules, no standalone copies; an analysis needed twice goes to `tools/`. [X04, X05]
- Before any live contour (S-88, S-90, S-93): the candidate is checked at the real position size with real fills, under no deadline; lot sized from the worst case; a cap on the total exposure (the dollar number is his, not named yet); an emergency switch (BTC crash / daily loss); a stop on the exchange; wick-history and thin-book coins out; a stress test on the 10–11.10.2025 crash; a portfolio simulation (worst deposit day); a market exit that walks the book. No cap on the NUMBER of positions.
- ML: all candidate events, every feature + rule parameters, no pre-filter. A model claim = «из 100 сигналов верны N» + base rate, never AUC. [T28, P07]

## 4. The verdict = a reading, not a closure (В-282)
- **No result kills or crowns a variant.** «No money» is not a dead end; «cheaper» is not a win; «more expensive» is not trash. A better titration step is not the winner and does not cut the steps before it; an outsider stays alive so that it can be developed. Every result ends in development paths: what part works, why, the next variants to try (outsiders included). Rigid only the measurement: no look-ahead, fills, fees, latency, reconciliation, the trial counter.
- Reading rule written before the run, with its numbers: it says what is counted and how the result is labelled; the label applies as written, never relabelled «работает» to fit the look (a blind bar → «not distinguishable (sees ≥ X)» by amendment). What is seen after the look (a cut, a split, a better step) is «found after the look»: developed with its own prereg on days not yet seen, never discarded. [V01]
- Two axes, four cells TP / FP / TN / FN: the critic places the result and attacks the cell it claims; the 7 complaints of В-264 are the checklist. A cell is a label with its checks, never a closure. [V02]
- «Работает» for an action (В-267) = the bar for adopting it into the bot or the ledger sum, not for keeping the idea: both years affected Δ > 0 and > null p95; CI > 0 in one year; Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month and coin; перехай ≤ base × 1,25 and max stops in a row ≤ base + 1. [V13]
- «Кандидат» = Δ > 0 in both years, > p95 in one and > p50 in the other (→ forward days, not a decision). A variant below these bars stays a direction. «Мало сделок» = < 20 affected setups a year. n ≥ 100 trades is only the «we trade» gate, never an analysis filter (S-82). [V13]
- Every «yes»: found on these data? best of how many? by construction? how few trades? unseen days? Stated as good + ONE caveat (digest 3). [V09, P09]
- Every «no»: nearest-to-working variant, the opposite action counted, stops and small minuses separately, the list of what was NOT checked, and the paths to develop it. «No edge» = no money at the tested definition, size and data, said only after the method was audited against the source idea; never a one-line «не работает: <story>», never «dead end». [V08, F06]
- Cutting stops + small minuses is a result even if Σ $ stays flat; the trade-off is stated in counts, never dismissed (В-263). A skip filter is judged by stop enrichment (stops cut % vs trades cut %), never «without N stops ≈ 0». [V04, V10]
- Twin not beaten → «плюс, не отличим от волатильности»; bar «net > 0 in both years». [V11, V12]
- Words: stored (Chronicle) works / does not work / unclear / descriptive label the reading at its date and close nothing; class and cell in `--metric`: true plus = TP · true minus = TN · framed, lead, not distinguishable = unclear + class · «не посчитано» = unclear. The hypothesis row (`chron.py hyp`) keeps «next step»; `dropped` only on the owner's word (В-282). [V14, C8]
- Claims about a study go through the critic, cards are read before an item is called open: digest 6 and 9. The coordinator's side: preferences 49. [V05, V18]

## 5. Reporting
- Line 1: its line in trading words + number (digest 14; Да / Нет / Частично / Не посчитано); last line: the count that decides it and its cost. [F01, V15, P15]
- First number = перехай (max days to a new P&L high), its day axis named (C10: exit day vs entry day, not counted yet). Beside it: DD $ and %, WR, Sharpe, max stops and minuses in a row, n of each, R:R; against the base; a multi-place row only on request (Money units below). A verdict never rests on Σ $ alone or on перехай alone (C3). [P02, C10]
- Money units: digest 11 (hook: never bps). Each leverage row names its leverage (3 by В-274, 5 by В-255). Under В-274 the headline is one place on the whole deposit; a multi-place (p=3) row is a leverage row, shown on request with its leverage (В-243's p=1 column was a side column beside a p=3 base on $1,500 positions).
- Stops n·$ and small minuses n·$ as two lines, wins n·$, NET; by year and month. Avg win and avg loss each with its count; never a median or a mixed per-trade mean. [V04, P03]
- A group result = the trade-by-trade list + the sum without its top 3 (and without the best month and coin). [P03]
- Monthly table with WR, Sharpe, %, months ≥ 3 % (a year total is never a benchmark: digest 13); equity charts: `.claude/skills/poteto-mode/references/owner-rules.md`. [P05, T15]
- Labels measured / model / guess: digest 10. No number without its interval and trial count; «найдено на этих данных» and «by construction» at first mention; drawdown = «one realization». [P01, P09, P08]
- Every claim: n vs the expected count; split chosen after outcomes?; splits looked at; what the sum rests on — else «фрейминг». [V03]
- Tables to the srv DB, run-keyed; the Chronicle entry via `chron.py add` with `--metric` + src; the card holds «Weak points»; `chron.py check` before a merge. [P10, P11, P14]

## 6. Files
Stay: VESSELS.md · CRITICAL-THINKING.md · CHRONICLE.md · skill references 01 03 04 05 07 08 10 and `scripts/` (generic method). The skill body keeps the procedure only. Replaced and archived 12.12 (`docs/archive/alpha-research-2026-12-12/`): the old skill body («data contract», «statistics», «refusals», «roles»), `owner-rules.md`, the three old templates.
