# TK-1125 MACD exit combos: amendment 1 to PS-1441 (owner-ordered tight stop levels; presentation columns) — registered 21.12.2026 BEFORE the second grid runs

Owner order (coordinator relay, 21.12.2026): «стопы добавляем также 0.1 - 0.3 - 0.5 - 0.7 - 1%». And, on the first grid's stops: «5% это не стоп это взлом систему с высокой вероятностью схватить ликвидацию или потерять очень много от депа» · «взлом системы надо искать не в расширении стопа».

**What is added.** Stop distances X ∈ {0.1, 0.3, 0.5, 0.7, 1.0} % (same definition as PS-1441 § 2: beyond the adverse extreme reached inside the position's grace window, `sr=w`, `sp=1`) × the registered G ∈ {10, 30, 60} s = 15 tails, for OFF + stop and for every combo (best / default × C1 - C4). A second grid of 144 rows a pass (OFF; 15 OFF + stop; per {best, default} × {C1..C4}: the no-stop twin and 15 stop rows), 8 passes (2 hosts × 4 phases), the same binary, cells and lock; OFF and the 8 no-stop twins repeat the first grid's rows (they must be byte-equal: a determinism check). The tables merge both grids: 252 rows a pass, 252 × 4 phases × 2 hosts = **2 016 cells** (the first grid's 117 rows share OFF and the 8 twins with the second: 9 repeats). Rule, axes B1 - B5, the band and the label text of PS-1441 § 5 are unchanged.

**Said plainly: post hoc.** This order came AFTER the first grid's results were read (the tables of the first grid, medians over the phases, both hosts, were printed and read by the executor before the order arrived). The levels are the owner's, not chosen from the results; the first grid's reading is not edited.

**Presentation additions (owner order, tables only, no cell moves):**
- for every stop tail: the worst loss of one lot and of one position in % of the margin at 2× / 3× / 5× / 10× (margin = notional / L; a lot's notional 500 $; a position = the coin's lots of one side in one job, notional = its lots × 500 $; a value above 100 % = the margin is gone), and the loss from entry to the exit of the lots stopped out (`how` 4) as % of the entry price (median, p90, max) with the stop-exit count;
- a flag on every tail whose worst position loss exceeds the margin at 5× or at 10×;
- the reading compares combos at the SAME (G, X) tail; a wider stop is never an improvement by itself: the «best tail by return / max drawdown» line is a print, not a finding.
