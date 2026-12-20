# TK-1125 turbo-critic, 20.12.2026 — run H: is the drawdown real, what inflates the result, the volatility cut-off study

Object: branch `t3/tk1125-retune-run-h` @ 9be1d4af7, `kb/task/TK-1125/retune/result/run-h/` (`run-h.md`, `top10.tsv`, `months-top10.tsv`, `labels-d-h-top10.tsv`, `calmonth-finalists-joint-controls.label.tsv`, `cells-joint.tsv`, `wall.txt`), `SPEC.md`, `book-schema.md`, `src/wickentry/{run,grid,filter,walk}.rs`, `src/wickentry/retune/book.rs`, `src/wickwalk/retunebook.rs`, `src/wickfit/{watch,natr}.rs`, `src/wickfit/events/{bars,tape}.rs`, `src/wickwin/windows.rs`. Nothing was run; check months Feb – Jul were not read. Labels: измерено = read from the files named; модель = my arithmetic on them; не посчитано = no file holds it.

Owner words: «а как так просадка такая небольшая. это реально? причем аж на 3х месяцах» · «почему реальная просадка не посчитана?) по нереализованной прибыли же можно смаржинколиться тоже» · «также нужно выяснить ан какой отсечке волатильности это все лучше работает» · «критика вруби супер» · «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки».

**Verdict: FIX (the reading, not the run).** 9.7 / 6.0 / 4.6 % is a true number of a narrow thing — the realised fall, the middle clock phase, each month from zero. For his question («реально?», «смаржинколиться») it is a floor, and the number that answers him does not exist yet: **не посчитано: the marked account drawdown of the best book, continuous Oct 1 – Dec 18, worst phase, and the worst adverse move of one position in % of its size.**

Best book = cell `edge:2`, base `r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10`.

## 1. The drawdown: every way it is understated, with counts

Per phase (измерено, `calmonth-finalists-joint-controls.label.tsv`, cell `edge:2`):

| phase, ms | net $ 79 d | Oct dd % | Nov dd % | Dec 1-18 dd % | worst position $ | end-of-tape lots, % of fills | peak open / D0 |
|---|---|---|---|---|---|---|---|
| 0 | 10 131 | 8.29 | 5.83 | 5.01 | −583 | 4.34 | 0.50 |
| 250 | 9 384 | 8.21 | 6.08 | 4.18 | −520 | 3.64 | 0.50 |
| 500 | 10 266 | 11.06 | 5.56 | 3.26 | −522 | 3.64 | 0.50 |
| 750 | 9 576 | 12.28 | 6.55 | 7.40 | −598 | 3.52 | 0.50 |
| reported (median) | 9 853 | 9.68 | 5.96 | 4.60 | — | 3.7 | 0.50 |

1. **Median of 4 phases, not the worst (измерено).** Worst phase 12.28 / 6.55 / 7.40 % against the reported 9.68 / 5.96 / 4.60: × 1.27 / 1.10 / 1.61. The four phases are the same tape with the 1-s grid shifted by 250 ms; a live bot lands on one of them, not on the median.
2. **Monthly reset (the exact number is не посчитано).** Each block starts at 0 (`src/wickentry/retune/book.rs:275`). The `all` row is not the continuous value: by its own comment it is «the larger of the largest block drawdown and the daily-close drawdown of the concatenation … LOWER bounds» (`src/wickwalk/retunebook.rs:728-730`), and it equals the October number in 4 of 4 phases. Bounds (модель): the continuous realised fall of the worst phase is between 12.28 % and 18.83 % of D0 (October's fall plus November's, phase 750). The exact value needs `eq_hi` / `eq_lo` of the book (`book-schema.md`, v2) — they are on srv, not in the result files.
3. **Realised only (не посчитано).** The fall is counted at exits, in exit order (`book.rs:302-314`). The strategy has no stop: a lot is held until the price comes back to the exit centre. Every loss that was open and later came back is invisible here. The card's own earlier number for the live cell on month A: marked drawdown 20.1 % (`SPEC.md:107`, capital base differs) against a realised 4.8 – 8.2 % of the live controls in run H — a prior of 2 – 4 ×, not a measurement of this book.
4. **End-of-tape exits = an undeclared time stop of ours (измерено).** A lot still open at window end + 600 s is closed at the last print (`src/wickentry/run.rs:32` `TIMEOUT`, `src/wickentry/walk.rs:52-56, 121-126`). The spec says «no stop, no take, no time-out» (`SPEC.md` § 0 item 2), so the book contains an exit the strategy does not have. Best book: 64 lots of 1 746 (3.7 %), −1 325 $ = 13.4 % of the net, −20.7 $ per 500 $ lot = −4.1 % at the forced close. What these lots did afterwards is unknown. Each further −4.1 % on them costs another 13.4 % of the net (модель). The count grows with the slow exit: K2 = 1 (centre) 0 lots; K2 = 0.25 (ranks 6 – 9) 12 – 16 lots, −545 … −647 $ (−35 … −48 $ a lot); K2 = 0.125 (ranks 1 – 5, 10) 56 – 76 lots, −1 153 … −1 663 $. The direction run H rewards (slower exit) is the direction whose tail the tape end cuts.
5. **Time in the market grew 8.7 × for 1.9 × the money (модель from измерено).** Net $ per 1 000 $ of mean open notional: best book 122 090, centre 559 243, live controls 210 354 – 219 277 (label (h)). The realised measure cannot see time under water; the marked one can.
6. **0.5 exposure = one coin at the cap, not a spread book (измерено).** Peak open is 0.50 of D0 = 5 000 $ = the cap of 10 lots on one coin (base field `:10:`; run G: `max lots of one coin` 10 for the same family). Worst single position −598 $ = 6.0 % of D0 = 49 % of the worst phase's whole October fall — realised at ≥ 12 % against a ≤ 5 000 $ position; its open trough is deeper or equal. On the capital the book really uses (5 000 – 5 500 $) every % doubles: the fall 19.4 % (median) / 24.6 % (worst phase), the return 190 % in 79 days.
7. **The 500 $ lot.** A scale, not a result (lot and D0 move together). What it hides: a taker close of up to 5 000 $ on a thin coin right after a wick is booked at the print with the fee only, no slippage; the count of taker exits (`how` 1 and 3 together) is не посчитано in the result files.
8. **Netting — pushes the other way.** 1.5 – 2.1 % of fills are closed by the one-position netting (`how21_share_pct`): an open loser is realised earlier at the opposite fill's price. It makes the realised number more honest, not less. Not a source of understatement.
9. **Is the realised number itself consistent? Yes (модель).** Win rate 76 %, mean win +30 $, mean loss −46 … −55 $, longest loss run 4 – 5, worst position −520 … −598 $: a realised fall of 829 – 1 228 $ is two worst positions in a row. No arithmetic reason to doubt it as a realised figure.

### What the margin-call measure must be (his notion: liquidation on unrealised loss)

- U(t) = Σ over open lots of side × (P(t) − entry) / entry × 500 $, with P(t) = the WORST print of the second for that side (`smin` / `smax` exist, `src/wickentry/grid.rs:11-15`), not the 1-s close: liquidation triggers inside the second.
- Eq(t) = D0 + realised(t) + U(t); marked drawdown = the largest fall of Eq from its running high, one clock from Oct 1 to Dec 18.
- Cross margin: the account dies when Eq(t) ≤ mmr × open notional(t). With D0 = 10 000 $ and ≤ 5 500 $ open it cannot die at 1 ×; the question he asks is therefore «how small a deposit survives»: D_min = max over t of [−U(t) + mmr × N(t)] (profits not counted as cushion), L_max = peak notional / D_min.
- Isolated margin: a position dies when its adverse move ≥ 1 / L − mmr; the deciding number is the worst adverse move of one position in % of its notional. The engine already computes it per lot (`mae`, bps of the entry, print level, `src/wickentry/walk.rs:20-21, 88-110`) and the retune book drops it (no `mae` in `src/wickentry/retune/*.rs`).

### The exact numbers run I must deliver (per phase × 4, worst phase named; best book, rank 7 (no labels), the centre, ctrl:0, ctrl:1)

| # | number | unit |
|---|---|---|
| D1 | marked drawdown, continuous 79 days, at 1-s closes AND at the worst print of the second | $ · % of D0 · % of the book's own peak open |
| D2 | realised drawdown, continuous (no reset), exact from `eq_hi` / `eq_lo` | $ · % of D0 |
| D3 | the worst instant: U_min, date and second, coins, lots open, open notional | $ · % of D0 · % of that notional |
| D4 | adverse move per position (from `mae`, weighted over its lots): p50 / p90 / p99 / max, and positions beyond −10 / −20 / −33 / −50 % of notional (= liquidated at isolated 10 × / 5 × / 3 × / 2 ×) | % of notional · count of 874 |
| D5 | D_min and L_max at mmr 1 % and 2.5 % | $ · × |
| D6 | end-of-tape lots: seconds from fill to the forced close (p50, min), marked loss at the close; the same book with `TIMEOUT` 3 600 s and 21 600 s: n_end, their net $, net $, D1 | count · $ |
| D7 | time under water: share of in-market time with U < −1 % / −5 % of D0 | % |

Read rule, written now: D1 worst phase ≤ 2 × D2 and D4 max better than −33 % → label «the small drawdown holds marked»; D1 > 2 × D2 or D4 max beyond −50 % or D6 shows n_end net falling by more than half of the book's edge over rank 7 (322 $ of 644 $) → label «the small drawdown is the realised measure's, the book carries an open tail». A label either way; no book is removed.

## 2. Other artefacts in the % of D0 (attacked both ways)

| candidate | finding | direction |
|---|---|---|
| denominator | D0 = 10 000 $ comes from the live controls' peak (9 000 $, `SPEC.md:292`); this book peaks at 5 000 – 5 500 $. % is simple, not compounded: 40.8 + 31.0 + 23.4 = 95.2 % in 79 days | UNDERSTATES the return (× 2 on its own capital) and understates the fall by the same × 2; the ratio is untouched |
| overlapping windows | `ovl_share_pct` = 0.000 in 16 of 16 rows of the best cell; positions booked once, by exit month (not recounted here) | not an inflator (измерено) |
| look-ahead | none found in the lines read: range of the PREVIOUS whole second, prints with t < u_s (`grid.rs:187`); σ from past innovations, refreshed every 10 s (`filter.rs:288-306`); NATR from the 180 candles strictly before the minute (`natr.rs:3`); windows from the strict build (6 known). Not re-audited: `hour_series` (the rank of hour h must use candles before the boundary) | none found; one line not opened |
| selection | best of 240 cells = 120 distinct books, on the SAME 79 days on which the reducer's pool already scored 45 039 cells (`wall.txt`) and run F chose the axes. Days this book has never been tuned on: 0 | inflates by an amount that is не посчитано: only the frozen book on Feb – Jul decides, once |
| selection, the other way | the weakest of the 240 (S 11.80) is above the centre (7.28): 240 of 240; ranks 1 – 5 lie within 2.69 S while the phase band of their lowest block is 3.9 – 6.4 pp — one region (E11 0, E1 120 – 180 s, K2 0.125 – 0.25, K3 1.5 – 2.5), not one cell. The gain is a direction, not a spike | the «best cell» is not a finding; the region is |
| edge | the best sits on the low edge of 3 of 4 live axes (E11, E1, K2; E12 is inert at E11 = 0): the optimum is not located | understates or overstates — unknown until run I |
| phase band | the same tape, grid shifted 250 ms: October 36.4 … 48.6 %, Dec 22.7 … 33.1 %. The median is reported; the low end is 36.4 / 29.2 / 22.7 = 88.3 % against 95.2 % | −7 % of the sum at the low phase |
| phase band, the other way | the book's LOWEST phase is above both controls' HIGHEST in 3 of 3 months (36.4 vs 35.8 · 29.2 vs 14.1 · 22.7 vs 17.5) | the gain over live survives the clock noise; October only by 0.6 pp |
| phase band as noise | 4 phases of one path are not 4 samples: the band is the clock noise only and understates the sample noise | the true band is wider, не посчитано |
| concentration | 3 best coins hold 37 % of the 79-day net (phase 0: 10 131 → 6 384 $) and 48 % of November's | moderate |
| October | lies inside the family's own tuning slices A and B (`SPEC.md:165-166`); it is also the best month | the oldest look |

False positive: best month October = 42.9 % of the three-month sum in 39.2 % of the days; the last block Dec 1 – 18 = 24.6 % in 22.8 % of the days (per 30 days 39.5 / 31.0 / 39.1 % — no single month carries it); 3 best coins 37 %; top-10 trades не посчитано (bound ≤ 33 % from the best position +331 $).
False negative: rank 7 (E1 180 s, K2 0.25, K3 2.5) earns 6.5 % less (9 209 $), carries no label, 16 end-of-tape lots instead of 64 (−565 $ instead of −1 325 $), 58 % more money per unit of time in the market (192 877 vs 122 090), November fall 4.66 vs 5.96 %; the centre earns 47 % less with falls 4.07 / 3.65 / 2.67 % and 0 end-of-tape lots.

## 3. Every volatility condition on the best book's code path

| # | condition | where | value in the best book (live) | what it removes | whose (В-350) | checked as a detector |
|---|---|---|---|---|---|---|
| V1 | catalogue wick: the coin's cross-section NATR rank ≥ 90 % (share of coins whose 180-candle NATR at that minute is lower) | `src/wickfit/events/tape.rs:20` `PRIMARY`; rank `src/wickfit/events/bars.rs:208`; `LOOK` 180 `src/wickfit/mod.rs:70` | 0.90, fixed, never an axis | every wick on the lower nine tenths of coins → no window from it; count in the card's 48-definition table (RANK 0 / 75 / 90 / 97.5), not re-read | ours («fixed before any count» by us) | partly: top tenth has 2.8 – 3.6 × the wicks per candle (card line 270) — a frequency check, not money |
| V2 | catalogue wick ≥ 5 typical candle ranges (z) | `tape.rs:20`; candidate `bars.rs:118` | 5.0 | shallow-for-the-coin wicks | ours | not checked |
| V3 | window builder: 72-h arm only in hours where the coin is in the top 20 by 3-h NATR, 24-h quote volume ≥ 1 000 000 $ | `src/wickwin/windows.rs:139` (20 hard-coded); `src/wickfit/watch.rs:65-88`; `VOL_MIN` `src/wickfit/mod.rs:75` | 20 | with the 1-wick rule it is class (ii) of run G: 6 455 of 12 712 open windows (50.8 %) | his: «мы можем взять топ 20 монет по волатильности за которыми следим» (В-331); the 3-h window and the volume bar ours | his notion; not checked as a detector |
| V4 | engine selector: hour rank ≤ N (E9) | `src/wickentry/grid.rs:359-366`; parse `run.rs:177` | 25 (20, `grid.rs:338`) | armed seconds of coins ranked below N; for this book не посчитано (live R3: «selector arms none» 6 of 4 186 windows, on windows the same selector built) | his notion, OUR value (25 ≠ his 20) | not checked |
| V5 | E10, the rank's NATR window H | `alpha-wickfit watch`; `src/wickfit/bars.rs:230` | 3 h, role LATER (`SPEC.md:79`), never an axis | changes which coins are top-N | ours | not checked (R6 1 / 3 / 6 h «not different») |
| V6 | E13, the 1-s range gate: a second is armed only if the previous second's print range ≥ rg × σ | `grid.rs:321-326`, range `grid.rs:187-188` | 1.75 σ (1.5, `run.rs:48`) | live R3 at 1.5: 18 313 511 of 19 137 495 print-holding selector seconds (95.7 %), but leaves a window with no armed second in only 35 of 4 186 (0.8 %); at 1.75 не посчитано | ours | not checked |
| V7 | K5, the σ floor | `src/wickentry/filter.rs:306` | 0.04 % of the price (0.02 %, `filter.rs:10`) | with V6 it is an absolute bar: 1-s range ≥ 1.75 × 0.04 % = 7 bps on a quiet coin; seconds bound by it не посчитано | ours | not checked |
| V8 | K3, the innovation clip | `filter.rs:308-313` | 2 σ (4, `filter.rs:6`) | nothing directly: limits how fast the entry centre follows, so which rungs are reached; the exit centre keeps clip 4 | ours | n/a |
| V9 | K4, the σ window; warm-up | `filter.rs:274, 296-298`; `SMIN` `filter.rs:8`; NaN → not armed `grid.rs:325` | 1 800 s; 300 s | the first 300 s of a tape slice (0 in practice: 2 h of warm tape precede a window) | ours | n/a |
| V10 | E2, the floor under the rungs | `run.rs:869` | 2.5 % of the price (live: the coin's own p15 depth in σ) | live: 8 509 066 of 15 502 095 rung-seconds with a print (54.9 %); a distance, volatility-scaled only in the live form | ours | not checked |
| V11 | E3, approach share = range of 20 s / range of 120 s ≥ th | `src/wickentry/cell.rs:8`; `engine.rs:432` | 0.275 at (20, 120) s | live R3 (0.33 at 10 / 60): 1 358 of 4 259 fill attempts (31.9 %); this book не посчитано | ours | not checked |
| V12 | E1 / E6, the ladder unit: rung distances = multiples × the coin's burst range over W × scale | `run.rs:40-45`; `grid.rs:205` | W 120 s, scale 0.5, rungs 3 – 12 of the list | nothing directly: sets the distances by the coin's own volatility | ours | n/a |
| V13 | NATR at the fill (`natf`) | `run.rs:992-998, 1140` | stored per fill | 0 — a label that already exists | — | — |
| V14 | NATR size (S3) | `kernel.rs` `P_NATRSZ` | off | 0 | — | — |

Reading: his «топ по волатильности» is in the path twice with two different numbers (V3 = 20, V4 = 25) and under a third, different notion upstream (V1 = top tenth of the cross-section). V6 is the largest remover by count and has never been read as money per level on this book.

## 4. The study «на какой отсечке волатильности это все лучше работает»

**The ambiguity.** «Отсечка волатильности» can mean (A) which coins are let in — his own «топ 20 монет по волатильности» and where to cut that list; (B) the moment trigger — how sharp the 1-s move must be (V6); (C) an absolute level — at what NATR % of a coin the strategy earns. **Default I would run: A and C together (the coin's rank and its NATR %), with B on the second axis of the same run**, because A is the only one that is his notion, C is A in units he can set on a screen, and B costs nothing extra and is the gate that refuses 95.7 % of seconds. The catalogue's 90 % (V1) is not in the default: loosening it needs a new window build per level; tightening it (97.5 %) is a free label.

**Design.**

| part | measure, unit | levels | how |
|---|---|---|---|
| S-A exact | hour rank N (top-N by 3-h NATR) | 5, 10, 15, 20, 25, 30, 40, 60, all (9) | axis `topn=` on the OPEN window set of run G, so that the builder's own top 20 does not pre-cut |
| S-B exact | 1-s range gate, in σ | off, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0 (9) | axis `rg=`, crossed with S-A: 81 cells a centre |
| S-K5 | σ floor, % of the price | 0.01, 0.02, 0.04, 0.08 (4) | one-axis profile a centre |
| S-C label | NATR at the fill, % of the price (180 one-minute candles) | deciles of the live control's fills, printed with their absolute edges | `natf`, no new cell; also the coin's rank at the fill in bands 1-5 / 6-10 / 11-15 / 16-20 / 21-25 / 26-40 / 41 + |
| S-V1 label | the cross-section rank of the wick that armed the window | 90 – 95 / 95 – 97.5 / 97.5 + % | from `candidates.tsv`, no new cell |

Centres (3): the best book (rank 1), rank 7 (no labels), live R2 (`ctrl:1`, untuned — so the cut-off is not read on a tuned book only). Cells: 3 × (81 + 4) = **255**.

**Each window class separately** (run G's classes, each run ALONE, as run G did): (i) kept by the stored rules, 4 190 windows; (ii) dropped by the selector only, 6 455; (iii) fewer than 6 known bursts, 2 067, split by 2 / 3 / 4 / 5 known; (iv) floor from 2 – 4 bursts, 1 303; and the open set, 12 712. Per class × calendar month × phase; and per coin as counts (В-334: «никаких средних или общих значений»): coins where the level earns more / less / the same than the widest level.

**Read rule, written before the numbers.**
1. The object is the curve along the axis (median over the other axis), not the best of 81.
2. A level is labelled «works better» only if, in 3 of 3 months, its LOWEST phase is above the neighbour level's HIGHEST phase, the curve is monotone or single-peaked there (a level between two lower neighbours on both sides by less than the band = «spike»), the same sign holds in ≥ 2 of 3 centres, and D1 (marked drawdown, once run I gives the code) is not worse.
3. Leave one month out: the level picked on two months stays in the best third of the levels on the third, 3 of 3 folds.
4. Otherwise: «not distinguishable at this step», the wider level stays.
5. For every level the table shows what it throws away against the widest level: trades, their net $, their win rate, their worst month.
6. No level is dropped and no trade is removed by this study. Only N of his own «топ 20» may become a rejecting condition, and only at a value he names after the table; V6, V7, the NATR % level and V1 stay labels (ours, unchecked).

**Overfit control.** 255 cells per window set join the trial counter (45 039 pooled + runs E – I); the band is min … max of the 4 phases; the months are the tune months only; the chosen level goes to Feb – Jul once, inside the frozen book.

**Cost (модель from `result/run-h/wall.txt`: 162.0 s for 241 cells × 4 phases × 3 months on class-i windows, 8 threads, + 31.1 s and 28.7 s reducers).** 255 cells: class i ≈ 170 s, ii ≈ 265 s, iii ≈ 85 s, iv ≈ 55 s, open ≈ 520 s (scaled by window counts) ≈ 18 min + reducers ≈ 5 min = **≈ 23 min**. Cells with the gate off or N = all arm up to 23 × more seconds (4.3 % → 100 % of print-holding seconds): budget × 3, **≤ 70 min**, one engine on srv.

## FIX list

1. `kb/task/TK-1125/retune/result/run-h/run-h.md:3, 39` → name the drawdown column «realised, median phase, each month from 0 — a floor»; print the worst phase (12.28 / 6.55 / 7.40) beside it.
2. `src/wickentry/retune/book.rs:275-314` → marked equity per second (worst print of the second) and the position's adverse move from `walk.rs:20` `mae`; deliver D1 – D7 (run I; not duplicated here).
3. `src/wickentry/run.rs:32` (`TIMEOUT` 600 s) → the forced close is an exit of ours the strategy does not have and that removes the tail of 64 lots (13.4 % of the net): rerun the top books at 3 600 s and 21 600 s, or make it a declared rule with the owner's word; until then every K2 < 0.25 cell carries «tail cut by the tape end».
4. `src/wickwalk/retunebook.rs:728-730` → the pooled drawdown is a lower bound; compute it exactly from `eq_hi` / `eq_lo`.
5. Report every % also on the book's own peak open notional (5 000 $), beside D0.
6. `cells-joint.tsv` cell 2 `topn=25` → his notion is «топ 20»; a value other than 20 is ours: show the N = 20 row beside every finalist (it is level 4 of S-A).
7. The volatility study labels; it rejects nothing (read rule 6).

## Record lines

Scope vs owner words: his three questions are answered as asked — «реально?» → a floor, with the 9 ways and their counts; «почему реальная просадка не посчитана» → it was deferred to «the finalists only» (`SPEC.md:279`) and never run in E – H, the exact list D1 – D7 is given; «на какой отсечке волатильности» → 14 conditions listed, one study proposed, minimal default named. Nothing beyond: no run, no code, no check month.
Speed first: n/a — read only, nothing ran; the study's wall is sized from the measured 162.0 s / 241 cells and kept to one srv engine ≤ 70 min.
Drop basis: 19 conditions, 1 checked as detectors, 5 only label (rejecting, unchecked or by his notion: V2 – V4, V6, V7, V9 – V11, ≥ 6 known bursts, the end-of-tape forced close = 10; checked: V1, as wick frequency only; cell bars (a), (e), (p) reject 0 of 240; labels: (b), (c), (d), (h), `natf`). New in this record: the end-of-tape close — ours, undeclared, never checked, 64 lots / 13.4 % of the net → FIX 3.
False positive: best month 42.9 % of the sum in 39.2 % of the days; last block 24.6 % in 22.8 %; 3 best coins 37 % (November 48 %); top-10 trades не посчитано (≤ 33 %); selection on 0 untuned days.
False negative: rank 7 loses 6.5 % of the money, has no label, 4 × fewer end-of-tape lots and 58 % more money per unit of time in the market; the centre loses 47 % with the lowest falls and 0 end-of-tape lots.

## Development

- **What works, and why.** Arming without a recent wick (E11 = 0) plus a slow exit centre lifts the whole grid above the centre (240 of 240) and above live at the low clock phase in 3 of 3 months: more positions (874 vs 607) and a farther target per position. That is a direction worth carrying, on a region, not on cell 2.
- **What it costs, unmeasured.** The same slow exit multiplies time in the market 8.7 × and end-of-tape lots 0 → 64. The next number is D1 – D7, not another grid.
- **Next variants.** (a) the tape extended (3 600 s, 21 600 s) — does the K2 edge survive when the tail is not cut; (b) K2 × a real, declared exit for the lots that do not come back: the rung stop `rgk` × ladder-off already in the walker took the live cell's marked drawdown 20.1 → 14.8 % at 90.9 % of the money (`SPEC.md:107`), or a time stop he names; (c) the deposit he would really post: D_min and L_max instead of D0 = 10 000 $; (d) the volatility study above, per class and per coin.
- **Outsiders kept alive.** Rank 7 / 8 (K2 0.25, no labels) — the steadier form of the same direction; the centre — the lowest falls and no tail question; live R2 — the untuned reference in every table.
- **Not closed.** The edge cells of run I; the frozen book on Feb – Jul, once, after D1 – D7 choose between rank 1 and rank 7.
