# TK-1125: exit by the MACD histogram on 0.25-s bars (default 2 / 39 / 15) — attack of the idea and the pre-registration text, before any run (turbo-critic, 21.12.2026)

Owner words: «тут 2 39 15 действительно выглядит как невероятная имба и взлом рынка. везде ли так. надо проверять» · «давай внедрять выход по макди с периодом макди 0.25» · «с дефолтной настройкой 2 39 15» · «с перебором понятное дело этой настройки не только по заработку но и по виду гистограммы(виду ряда), потому что это тоже важно» · «отправь супер критику пусть пройдётся по этой идее» · earlier: «выход по первому грасному на гистаграме, либо при смене тренда на зеленых».

Object: the idea and the one-trade count of the coordinator's brief (NAORISUSDT short, wk-rh trade 1673, 18.12.2026 19:56:00.292 GMT+4), the tape `http://5.231.25.224:8090/data/book/NAORISUSDT-1797609360292.json` (5 010 prints, 19:51:00 – 20:09:14) and the overlays `…/runs/wk-rh/trades/1673.json`. Nothing was run in the engine. My counts are a Python analysis of that one tape (scratchpad, not in the repo); they are a reading aid, never a base of the run (В-339).

**Verdict: FIX the plan.** The idea runs, but not as «grid of settings → the most money». On the one trade the setting does not matter and the money comes from the fill, not from the histogram; the run must start with a baseline the histogram has to beat, and with a cost model that the one-trade count did not have. The pre-registration text is § 8.

Scope vs owner words: his order is to check «везде ли так» with the default 2 / 39 / 15 on 0.25-s bars, a grid of the setting, read by money AND by the look of the histogram; § 8 holds exactly that plus the baselines and costs without which the money cannot be read; no bar-length axis (0.25 is his number), no new entry lever.
Speed first: n/a — nothing ran in the engine; four local Python counts on one 56-KB tape, < 20 s each. For the run: stage A is one Rust pass per position with every exit variant evaluated together (§ 8.3), the engine is run only for ≤ 12 cells in stage B.
False positive: on the one trade 100 % of the «edge» is one position of one coin in one second of the tune block Dec 1 – 18; the leader 2 / 39 / 15 is one of 10 013 settings tied at the same exit price (of 20 539, 48.8 %), 79.8 % of the settings are ≥ +2.0 %, 0 are below 0; a plain time exit 0.25 – 2.7 s after the fill gives +1.66 … +2.13 % net. Month / quarter / top-10 shares: not counted — no book exists yet.
False negative: the base take earned +2.87 % on this trade against +2.13 … +2.28 % for the histogram exit, so on profitable trades the new exit is lower on money; what it may buy is inside the vessels the base book is weak in — the open tail (run H's best: marked drawdown 27.6 % of D0 against 12.3 % realised, the deepest position −199.5 % of notional, 64 end-of-tape lots −1 325 $) and the hold (1.7 s against 11.3 min here). Rule G and slower settings give less money on this trade (+1.70 … +1.99 %) and exit earlier (0.46 … 0.96 s); they stay in the grid.
Drop basis: 9 conditions, 0 checked as detectors, 9 only label (§ 8.7; an exit changes trades and removes none; no cell and no position is rejected by any condition of § 8).

## 1. What the tape of the one trade shows (measured)

| fact | count |
|---|---|
| the fill | one sweep: 0.01643 (−63 ms) → 0.01726 in 2 ms (ms 0 – 1 of the entry), +5.0 %; all three rungs (0.01692 / 0.01702 / 0.01723) filled inside it |
| the top rung | 0.01723 was passed by 3 ticks (highest print 0.01726); printed at or above the rung 116 389 coins ≈ 2 007 $, strictly above 78 263 coins ≈ 1 350 $ |
| 2 ms after the sweep | prints at 0.01663 – 0.01670; first 50 ms: 0.01663 – 0.01694, last 0.01677 |
| 0.25-s closes after the fill (bucket end, ms after entry) | +208: 0.01688 · +458: 0.01678 · +708: 0.01676 · +958: 0.01673 · +1 208: 0.01675 · +1 458: 0.01672 · +1 708: 0.01668 · +1 958: 0.01671 · +2 208: 0.01668 · +2 458: 0.01672 · +2 708: 0.01668 · **+2 958: 0.01712** (a second sweep to 0.01746 at +2.9 s) |
| the spread inside that plateau | sells print at 0.01668 – 0.01670, buys at 0.01671 – 0.01673: 3 – 5 ticks, 1 tick = 6 bps |
| empty 0.25-s buckets | 81.3 % of the 1 200 buckets of the 5 min before entry (224 hold a print); 57 % during the 11.3-min hold |

So the price was back 2.2 % below the average fill within 0.2 s and stayed in 0.01668 – 0.01678 until +2.7 s. **Every exit in that 2.5-s plateau is «the same trade».**

## 2. Item 1 — is 2 / 39 / 15 an artefact? Yes on this trade: it is one of 10 013 ties, and equal to a timer

- Grid of my own (fast 2 – 24, slow fast+1 – 60, signal 2 – 20 = 20 539 settings; avg entry 0.01707, exit at the bucket close as in the brief). Rule R: max +2.28 % (the brief's +2.26 % with its rounding), reached by **10 013 settings (48.8 %)**; quartiles +2.05 / +2.11 / +2.28 %; 86.4 % exit by +2.7 s; the lowest +0.18 %; 0 negative. 12 / 26 / 9 (the textbook setting) exits in the same bucket as 2 / 39 / 15. Rule G: all 20 539 settings in +1.70 … +1.99 %, 11 019 tied at the top.
- The grid maximum is decided by 1 tick (0.01668 against 0.01669 = 6 bps). The difference «R +2.26 % against G +1.95 %» is 5 ticks on one trade. No setting can be ranked from it.
- **The baseline it must beat: a timer.** Market exit k × 0.25 s after the end of the fill's bucket, next buyer-side print after +100 ms, taker fee 3.5 bps: k = 0 … 10 → +1.66 / 1.72 / 1.96 / 1.78 / 2.01 / 1.96 / **2.13** / – / 2.01 / – / 2.13 %; k = 12 (3.2 s) −0.45 %; 5 s −0.15 %; 10 s +0.90 %; 60 s −0.04 %. R at 2 / 39 / 15 under the same costs = +2.13 % = the timer at k = 6. Immediate exit (k = 0) already holds 1.66 of the 2.13.
- Why a timer: with forward-fill, after an up-jump followed by silence the histogram turns by itself — «shrinking green» after 2 bars (2 / 39 / 15), 4 (6 / 35 / 15 and 12 / 26 / 9), 5 (16 / 34 / 12); «red» after 12 bars (2 / 39 / 15), 14 (6 / 35 / 15 and 12 / 26 / 9), 18 (16 / 34 / 12) — with no print at all. On this tape 2 / 39 / 15 changes sign 18.6 times a minute before the entry and 31.7 times a minute during the hold; 27 % (pre) and 18 % (hold) of those changes fall in a bucket with no print (16 / 34 / 12: 52 % and 42 %). A red bar arrives every ~2 – 4 s whatever the market does.
- Reading (mine, not a verdict): on this trade the rule is «close within ~2 s of the fill». What earned is the fill at the top of a 2-ms sweep. The question the run has to answer is therefore two questions: (1) is the 0.25 – 5 s markout of the book's fills positive after taker costs on all positions, month by month; (2) does the histogram time the exit better than a clock with the same hold.

## 3. Item 2 — look-ahead and what 0.25 s costs

- **The brief's exit time is the bucket's OPEN.** «exit 19:56:01.75 at 0.01668»: 0.01668 is the last print of the bucket [01.750, 02.000) (prints at +1 800 ms). The close is known at 19:56:02.000. An exit stamped 01.75 at that price is 250 ms of look-ahead. Gate for the executor: on this trade the engine's R 2 / 39 / 15 decision time must be 19:56:02.000 (bucket phase +0), not 01.750.
- Cost on this trade, R 2 / 39 / 15: ideal close +2.28 % → next buyer-side print, fee: delay 0 ms +2.19 %, 50 – 100 ms +2.13 %, 250 ms +2.01 %. **15 – 27 bps per exit** (fee 3.5 + spread and delay 11 – 23), 2.5 – 4.5 ticks. The bucket closes at 0.01668 (+1 708, +2 208, +2 708 ms) are sell prints (the bid); a short buys back at the ask.
- 15 – 27 bps is 7 – 12 % of this trade. On a position whose fill is 30 – 50 bps from the price 1 s later it is half or all of it. How many of the 874 positions are such: not counted — the count that decides.
- The engine's order delay is 4 ms (`src/wickentry/run.rs:44`). § 8 keeps it as the primary and prints 100 ms and 250 ms beside it, plus +1 and +2 ticks of slippage; the store has no order book for these windows (`bk` is empty), so depth is not modelled, only labelled.
- **The 4 engine phases cannot see the bucket phase**: +0 / 250 / 500 / 750 ms are all 0 modulo 250 ms. Over 25 bucket offsets (0 … 240 ms) the R exit of this trade moves between +1 238 and +1 728 ms (net +2.01 … +2.19 %); here the plateau hides it, at +2.9 s it would not. § 8 pairs each engine phase with a bucket offset (0 / 62 / 125 / 187 ms).

## 4. Item 3 — warm-up, reset, gaps

- Warm-up: starting the EMAs 300 / 120 / 60 / 30 / 10 / 5 s before the entry gives the same R exit (+1 708 ms); 2 s before moves it to +2 208 ms. G at 6 / 35 / 15 moves at 5 s. A warm-up of 60 s is enough for slow ≤ 78 bars (19.5 s span); § 8: max(60 s, 6 × slow × 0.25 s), state carried through the window, never reset at the fill; a position entered earlier than that after the coin's first print of the window is labelled «cold» and stays.
- Gaps: 81 % empty buckets means the series he sees is mostly a decay curve. Two clocks are registered: **F** forward-fill as on his chart (the primary: it is what he looked at), **E** the same EMAs but an exit may fire only in a bucket that holds a print (a silent bucket still advances the EMAs). The share of exits fired in a silent bucket is printed for F.
- The bucket of the fill: its close holds prints after the fill; it may be used only from its end. «After entry» = the first bucket that STARTS after the first fill of the position.

## 5. Item 4 — mode and the mirror

- **Whichever first (W, primary):** the base maker limit at the live centre stays resting; the histogram signal closes the rest by market. **Instead (X):** no take, the signal only — a twin on the default cell and the finalists. Expectation to check, not a result: with ~20 – 30 sign changes a minute the take is first only in a small share of positions; the share is printed.
- His «либо» has two readings: two rules (R, G) or one rule «whichever first of the two». A red bar is almost always preceded by a shrinking green one (this trade: G at +458 … +958 ms, R at +1 708 ms), so «R or G» ≈ G. The grid runs R and G as two rules; «R or G» is one extra row on the default setting.
- **G is our formula for his words** «при смене тренда на зеленых»: the first bar after entry with histogram > 0 and lower than the bar before. One lower bar is a strict reading; G2 (two lower bars in a row) is a row on the default setting. Marked «ours» in § 8.7.
- Longs, mirrored: R′ = the first green bar after entry; G′ = the first red bar that is less negative than the bar before. Longs and shorts are printed apart and never summed before both are shown.
- A second position on the same coin: in the base book the slot is held 11.3 min; with the signal it is free after ~2 s and the engine will re-enter (here: re-armed at +3.7 s, the price went on to 0.01774). The exit therefore changes WHICH trades exist. § 8 separates the pure exit effect (frozen entries, stage A) from the book with the ledger live (stage B).

## 6. Item 5 — «вид гистограммы (вид ряда)»: four measurable shape metrics

All four are **ours** for his word «вид»; none was checked against his eye. Under В-350 they label, they do not select (§ 8.6, § 8.7).

| id | metric | unit | what a «good look» would be |
|---|---|---|---|
| M1 | sign changes of the histogram per minute over the armed seconds of the tune months, and the share of them in buckets with no print («silent flips») | 1 / min, % | few, and few silent ones |
| M2 | run length: median length of a same-sign run, and the share of 1-bar runs («saw») | bars, % | humps, not a saw |
| M3 | capture: (avg fill − exit) / (avg fill − the best print reached before the price first re-crosses the avg fill, capped at 60 s), per position, shorts mirrored for longs; the trade-by-trade list, plus the count of positions with capture < 0 | share of the first pullback, 0 … 1 | high, with few negatives |
| M4 | lag: time from the best print of that first pullback to the signal, signed (negative = exit before the extreme); and the hold from the first fill | s | small in absolute value |

M3 and M4 look at the future only as a measure, never in the decision. This trade (2 / 39 / 15, R): M1 31.7 / min in the hold, 18 % silent; hold 1.7 s.

**Read rule with money (not money alone):** the money rule (a) – (g) of § 8.5 gives the label word. Shape enters three ways: (1) every row of every table carries M1 – M4 beside the money; (2) a second list — the cells whose money is inside the larger 4-phase band of the best cell, ordered by M3 (capture), then M1 — is printed beside the money-ordered list; (3) a cell that is first on money but whose silent-flip share is above 50 % carries «clock-driven look» in its label. None of the three removes a cell. To let shape SELECT, it must first be checked as a detector: he marks ≥ 20 histograms of stored trades (settings hidden) as good / bad look, and a metric that agrees in ≥ 16 of 20 becomes a criterion by an amendment. That question goes to him through the coordinator only after stage A, with the tables.

## 7. Item 7 — where this is wrong in our favour

1. **The bar was set on the best-looking trade**: three rungs filled in a 2-ms sweep of +5.0 % that fell back 2.2 % in 0.2 s. Any exit in the next 2.7 s wins; a grid on it measures the trade, not the setting. The 14 812 × 2 looked-at variants go into the trial counter as prior looks.
2. **The trade is inside the tune block** (18.12 ∈ Dec 1 – 18). In-sample by construction; every label of § 8 ends with «3 tune months, 0 untuned days».
3. **+2.26 % is below the base +2.87 %** on this very trade. The histogram exit makes this profitable trade smaller; «имба» is the look (exit at once, no +4.85 % against), not the money. Whether the sum over 874 positions rises depends on the losers and the tail: not counted.
4. **The fill becomes the whole P&L.** With a 2-s hold the result is the markout of a maker fill at the print that swept it. The engine fills a resting limit from the tape; a real queue place, a sweep that stops one tick earlier, a limit re-pegged 1.29 s before (here it rested from 19:55:59.004) decide everything. § 8 prints every result three ways: all positions, positions whose top filled rung was passed by ≥ 2 ticks, and the rest — a label, no drop.
5. **Exit by market into a thin book**: in the plateau a 0.25-s bucket holds 1 – 20 prints, spread 3 – 5 ticks. Labelled: positions whose exit quantity exceeds the buyer-side quantity printed in the next 1 s.
6. **A bucket close used at the bucket's open** (§ 3) — the form in which the brief's number was written.
7. **Phase blindness** of the 4 engine phases to the 0.25-s grid (§ 3).
8. **Slot turnover counted as exit skill**: the live-ledger book takes more entries; its net against the base is not the exit's effect alone (stage A / stage B split).
9. **Python as the base**: the one-trade grid was a script. The run's histogram, signals and fills are Rust under `src/wickentry/` (В-339); the script only checks one trade against the engine.

## 8. Pre-registration text (to be entered by `chron.py psec add --prereg` before any cell is read)

**8.1 Scope.** TK-1125, exit of the wick-fade engine by the MACD histogram on 0.25-s bars. Tune months only: Oct 1 – 31, Nov 1 – 30, Dec 1 – 18 2026; Feb – Jul are not read; no stage 3; no verdict, labels only (В-282). Entries: the run-H-best book as stored in the layer `wk-rh` (874 positions on class i, net 9 853 $ at the median phase, 370 / 302 / 204 positions a month), the open window set beside class i as in PS-1434 (W). Read before this entry: one trade (wk-rh 1673) and a grid of 14 812 settings × 2 rules on it; nothing else.

**8.2 The series and the rules (all in Rust).** Bars of 0.25 s on the epoch grid shifted by the bucket offset; bar value = the last print price in the bar, forward-filled; a bar is usable from its END. EMA(n): α = 2 / (n + 1), seeded with the first print of the window; warm-up max(60 s, 6 × slow × 0.25 s); the state runs through the window and is never reset at a fill. Histogram = (EMA fast − EMA slow) − EMA signal of that difference. Short: R = the first bar that starts after the position's first fill with histogram < 0; G = the first such bar with histogram > 0 and below the bar before. Long: mirrored (R′ histogram > 0; G′ histogram < 0 and above the bar before). Clock F (forward-fill, primary) and clock E (an exit fires only in a bar with a print). Mode W (the base maker limit stays, whichever first, primary) and mode X (signal only).

**8.3 Fill of the signal exit.** Decision at the bar end t; the order arrives at t + L, L = 4 ms (the engine's `LAT`); it fills at the first print at or after t + L whose aggressor is on the order's side (a buyer-side print for a buy-back), at that print's price, taker 3.5 bps; entry maker 1.4 bps as the book has it. Cost rows on the default cell and the finalists: L = 100 ms, L = 250 ms, +1 tick, +2 ticks. No bar may be read before its end; unit test: changing every print at or after t leaves the decision at t unchanged; equality gate: on wk-rh 1673 (bucket offset 0, F, R, 2 / 39 / 15) the decision time is 19:56:02.000 GMT+4 and the bar close 0.01668.

**8.4 Cells.** Stage A — frozen entries, paired: for every position of the stored base book and each of the 4 phases, every exit variant is evaluated on the position's own tape in one pass (no ledger feedback; a lot filled after a variant's exit opens a new arm of the same rule). Engine phase j (+0 / 250 / 500 / 750 ms) is paired with bucket offset j × 62 ms (0 / 62 / 125 / 187 ms). Variants:
- base: the stored exit (1);
- baselines, 14: the timer T_k = market exit k × 0.25 s after the end of the first fill's bar, k = 0, 1, 2, 4, 6, 8, 12, 20, 40, 120, 240 (11); D = the first bar close below (short) / above (long) the close of the fill's bar (1); maker target at 1 % and 2 % from the average fill with the base exit behind it (2);
- the default 2 / 39 / 15: R and G on F / W (2), plus rows «R or G», G2, clock E × {R, G}, mode X × {R, G} (6);
- the grid: fast {2, 3, 4, 6, 8, 12, 16} × slow {13, 17, 26, 34, 39, 52, 78} × signal {5, 9, 12, 15, 20}, fast < slow: 48 pairs × 5 = 240 settings × {R, G} = **480 cells** on F / W (the default is one of them; 12 / 26 / 9 and 16 / 34 / 12 are in it).
Total 501 variants, one trial counter line: «best of 480 cells × 2 window sets, after 14 812 × 2 looks on one trade».
Stage B — the engine with the ledger live, ≤ 12 cells: the base, T_k at the k nearest to the default's median hold, the best baseline, the default R and G, the top 3 of stage A by Z and the top 3 of the second (shape) list, without repeats. One engine at a time on srv.

**8.5 Measures and the read rule.** Z of a cell = its net $ minus the base's on the same positions, per month and phase (stage A). Z′ = the same with month net / month drawdown, the drawdown floored as PS-1434 (iii′). Beside each: positions, win rate, the worst position, hold (median, p90), share closed by the take first, share of silent exits, the marked drawdown and the end-of-tape lots (the base's open tail), M1 – M4; longs and shorts apart; the three fill-depth parts (§ 8.7 L4); the trade-by-trade list of the default cell, no median as the headline (RULEBOOK § 5).
Noise: (i) the 4-phase band of a cell (max − min over phases of the 3-month Z); (ii) the hold re-deal: 1 000 seeded draws (splitmix64, seed 1125 xor draw), in each the hold times of a cell are permuted over its positions inside month × side and the money recomputed with the same fill rule; the null of a draw = the largest, over the 480 cells, of the median-phase Z.
A cell is labelled **«times the exit»** iff: (a) Z > 0 in each of the 4 phases; (b) its median-phase Z exceeds the re-deal maximum in ≥ 950 of 1 000; (c) it exceeds the best of the 14 baselines by more than the larger of the two 4-phase bands; (d) every one-step neighbour in fast, slow and signal has Z > 0; (e) leave one month out: the largest-Z cell of two months has Z > 0 in the third, 3 of 3; (f) its stage-B engine cell has net ≥ the base engine cell in 3 of 3 months; (g) (a) holds at L = 250 ms and at +1 tick. «Cuts the tail» = the same with Z′ and the marked drawdown below the base in 3 of 3 months. (a), (d), (e), (g) without (b) or (c) = **«a clock»**: the book earns from closing early, the histogram adds nothing measurable to the timer — then the timer rows are the result to develop. A label on shorts and not on longs (or the reverse) = «one side only». Otherwise «not distinguishable at this step». The default 2 / 39 / 15 is read by the same rule as a single pre-named cell: for it bar (b) is its own re-deal, ≥ 950 of 1 000, no maximum over the grid. No pass 2, no finer grid, no merge by this entry.

**8.6 Shape.** M1 – M4 of § 6 are printed for every cell; the second list (cells inside the larger phase band of the best, ordered by M3 then M1) is printed beside the money list; «clock-driven look» at a silent-flip share > 50 %. Shape selects nothing until an amendment after the owner's marking of ≥ 20 histograms (agreement ≥ 16 of 20).

**8.7 Drop basis.** An exit changes the trades of a book and removes none; no condition below rejects a position, a coin or a cell.

| id | condition | whose notion | formula | checked as a detector | removes |
|---|---|---|---|---|---|
| L1 | «cold» position | ours | first fill earlier than max(60 s, 6 × slow × 0.25 s) after the window's first print | not checked | 0; label |
| L2 | silent exit / silent flip | ours | the signal bar holds no print | not checked | 0; label |
| L3 | rule G | ours for «при смене тренда на зеленых» | histogram > 0 and below the bar before (G2: two bars) | not checked; R, G, G2, «R or G» all shown | 0 |
| L4 | fill depth | ours | the top filled rung passed by ≥ 2 ticks / by less | not checked | 0; result shown for both parts and the whole |
| L5 | thin exit | ours | exit quantity > same-side quantity printed in the next 1 s | not checked | 0; label |
| L6 | cost rows | ours | L = 100 / 250 ms, +1 / +2 ticks | n/a | 0; decides a label word (g) |
| L7 | shape M1 – M4, «clock-driven look» | ours for «вид гистограммы (вид ряда)» | § 6 | not checked; his marking of ≥ 20 histograms pending | 0; label |
| L8 | re-deal bar ≥ 950 of 1 000, baseline bar (c) | ours | § 8.5 | n/a | 0; decides a label word |
| L9 | phases, neighbours, leave one month out, engine sign | ours (the month reset is his) | § 8.5 (a), (d), (e), (f) | n/a | 0; decides a label word |

Stage B's cell list (≤ 12) is a cost limit of the engine run, not a rejection: every one of the 501 variants has its full stage-A row.

**8.8 Order and stop points.** (1) Unit tests and the equality gate of § 8.3. (2) Stage A, baselines and the default first; the timer table and the trade-by-trade list of the default cell are printed before the grid is read. (3) The grid and the re-deal. (4) Stage B. (5) The critic reads the tables before any sentence reaches the owner.

## 9. FIX list (plan)

1. Brief → the exit time of a bar is its END: 19:56:02.000, not 01.75 (§ 3); make it the engine's equality gate.
2. Plan → run the 14 baselines (timer T_k, first lower close, 1 % / 2 % target) before the grid; a setting is read against the best baseline, not against 0 and not against the take alone (§ 2).
3. Plan → taker exit at the first same-side print after the bar end + delay, fee 3.5 bps; cost rows 100 / 250 ms, +1 / +2 ticks (§ 3).
4. Plan → pair the 4 engine phases with bucket offsets 0 / 62 / 125 / 187 ms; multiples of 250 ms cannot see the bar phase (§ 3).
5. Plan → frozen-entry stage A before the live-ledger stage B, so slot turnover is not read as exit skill (§ 5).
6. Plan → the hold re-deal as the noise bar (a clock with the same holds), 1 000 draws, maximum over the 480 cells (§ 8.5).
7. Plan → shape metrics are labels until the owner's marking checks them (§ 6, В-350); G is «ours», shown with G2 and «R or G».
8. Plan → longs mirrored and printed apart; fill-depth and thin-exit labels on every table (§ 7 items 4 – 5).
9. Executor → no bar read before its end (unit test of § 8.3); warm-up max(60 s, 6 × slow bars), no reset at the fill; all computing in Rust.

## 10. Development

- **What part works, by my reading (not a verdict):** the fill. A resting limit swept in 2 ms was 2.2 % in the money 0.2 s later. If that markout is positive across the book after taker costs, closing early is a real second exit for the engine, and its natural strength is the base book's weak vessel — the open tail and the hold.
- **Why the histogram may still add something:** not on trades like this one (a plateau, any exit wins) but on fills that keep running against — there a rule that waits for the turn could do better than a clock, or worse. Only the paired stage A against the timer can show which.
- **Next variants, outsiders included:** (1) the timer ladder itself as an exit (the cheapest, zero parameters besides k); (2) a split exit: half by the signal, half by the base take — this trade would have had +2.13 % and +2.87 % on the halves; (3) the signal as a protective exit only (it fires only when the position is below a level), leaving the profitable positions to the take; (4) a maker exit at the bid / ask on the signal with a taker fallback after 0.25 – 1 s, saving 15 – 27 bps an exit; (5) the bar on an event clock (N prints) instead of 0.25 s, since 81 % of the bars before an entry are empty; (6) slower settings on rule G, which lose money here but exit in 0.5 – 1 s with the least exposure; (7) 8 / 17 / 6 on 0.5-s bars as the rescaled twin of 16 / 34 / 12 — a bar-length axis, only by his word.
- **Not checked here:** any second trade; the lot notional of wk-rh against the printed quantities; the executor's branch `t3/tk1125-macd-exit` (no diff read); the engine's rule for a limit touched but not passed.
