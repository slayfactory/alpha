# TK-1125 critic: trend filter spec v1 (`kb/task/TK-1125/trend-filter/SPEC.md`, branch `t3/tk1125-trend-filter-spec` @ c88e5a130, decision В-343) — 19.12.2026

Owner words: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «типа сильный тренд / умеренный / просто тренд / хуенд / какой то еще тренд / флет» · «ну я так для примера накидал» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит» · earlier «я вроде говорил что если идёт ровно и даёт пики это наше».

Read: SPEC.md (143 lines), `kb/decision/В-343.md`, the TK-1125 card section (diff `master...c88e5a130`); checked against code at c88e5a130: `src/wickfit/bars.rs` (`natr_one` :183, `natr_window` :211), `src/wickwalk/coin.rs` (`CoinGate::verdict` reads `t_ms − lat`, floors at the decision second, blocks kinds 1–3), `src/wickwalk/blocknull.rs` (active time, wrap, one pattern per draw, «size unmatched» rule), `src/wickwalk/selnull.rs`, `src/wickwalk/run.rs:31` `LAT = 4`; every module the spec names in § 1 exists. Speed source: card line 760 on `e8911eb38` («wall 669.2 s for 808 cell-walks»).

**Verdict: FIX** (text and ≤ 30 added cells / one comparator; no blocker to the design). Nothing ran; this is a protocol reading, a label, not a closure.

Scope vs owner words: the six example names are all present (C1 «сильный», C2 «умеренный», C3 «просто тренд», C4 «хуенд», C5 / C6 «какой то еще тренд», C7 «флет») plus the keep set C8 for «идёт ровно и даёт пики»; extras (C6, C8) sit inside «ну я так для примера накидал». Two gaps against his words: «флет» stands in his list of regimes to CANCEL trading in, the spec only keeps flat (F1); «ровно» (even, small bars) is not measured by any feature (F2). 80 cells is a titration, not a fan-out: in scope.
Speed first: n/a for this review (nothing ran). The spec's own speed plan holds: measured walk rate 1.207 cell-walks/s (808 in 669.2 s, same walker, same parts; filtered files are smaller, so an upper bound), blocknull 2 050 / 881 part-draws/s measured; first per-coin tables after ≈ 21 min before any null; arithmetic re-done: 1 344 / 1.207 = 1 113 s = 18.6 min, 1 280 000 / 2 050 = 624 s, / 881 = 1 453 s, total 37.6 – 51.4 min — believable (модель for the gate stage, see F8 for C6).
False positive: n/a — no result yet. Protocol-level: a T1 label needs only H1 in ONE month (a ≥ 6 OR b ≥ 6 of 8 strongly dependent parts, r > f); over 80 cells the by-chance count of T1 / T2 labels is not counted anywhere and «grid-wide» is only a suffix (F6) — the main false-positive door of this spec.
False negative: n/a — no variants run. Protocol-level: a vol-matched comparator is missing, so a real trend effect and a plain «skip fast minutes» effect cannot be told apart either way (F4); an «empty» C4 cell is left unread although its dd path b_M could still show a steadier coin (acceptable, it is counted in T).

## 1. Concepts: coverage and distinctness

* Coverage by name: yes, six of six plus the keep set. Coverage by direction: no — see F1.
* **8 names, ≈ 4 measures.** C1, C2, C3, C4, C7 (and the flat part of C8) are regions of ONE plane (`Y_W`, `ER_W`) at the same windows: C1 = high Y, C2 = a band of Y, C3 = high ER with Y ≥ 1, C4 = high Y with low ER, C7 = low Y with low ER. Also `Y_W = ER_W · P_W / (N · √W)`, so Y and ER are tied through the path-volatility ratio. Independent measures are: the minute (Y, ER) plane, the hour drift `YH_L` (C5), the new-extreme run `X_N` (C6), the spike count `S_W` (C8). The spec states the collinearity for C4 only (note b); it computes no overlap between concepts. → F3.
* «хуенд» read as a big drift with a jagged path (C4): a fair reading, flagged as ours in the spec and in В-343; keep.
* C2 (a band without the strong tail) is a decomposition of C1's curve, not a rule anyone would run alone; keep it as a diagnostic, say so in the label (F9 text).
* «ровно» in «идёт ровно и даёт пики»: the spec's flat = low drift (Y) AND low efficiency (ER). Low ER does not separate a quiet flat with small bars from a wide jagged chop: both have small net move over a long path. «ровно» is about the size of the ordinary bars; no feature measures it. → F2.

## 2. Causality

* Features: every formula reads bars `≤ m − 1` (`R_W`, `P_W`, `N_{m−W}` = NATR of the 180 bars before the window start, hour `J = floor(m/60) − 1` complete, C6 extremes over `[k − 60N, k − 1]` for `k ≤ m − 1`). Thresholds: fit = the 60 days before the month (A: 15.08 – 13.10, B: 15.07 – 13.09), fixed through the month. No leak found. E1 (truncated store) is the right mechanical test.
* **The print-time gate is not look-ahead** for a resting order: a cancel / re-place loop at each minute boundary knows bars `≤ m − 1` at the boundary, and `g = t_in − LAT` makes the cancel (or the re-place) arrive by the print — the same convention as `CoinGate::verdict` (`self.apply(t_ms − lat)`). Two assumptions it carries, not counted: (a) zero delay between the minute close and the decision (kline delivery + compute); (b) a refused-then-re-placed order is assumed to fill as the stored fill did (queue position lost on re-place). Both are small for a wick that trades through the level; print the count (F10).
* The fill's existence is the entry engine's, a function of later prices by nature of a limit fill, not of the filter: fine.

## 3. Titration and multiple testing

* Best-of-80 with independent per-cell draws is on the strict side (stated, correct). But a T-label does not need it: «grid-wide» is a suffix only. T1 = H1 in either month; with per-part p95 bars and 8 parts that are 2 bases × 4 phases (strongly dependent), P(H1 | null) per month is not small, and over 80 cells several T1 labels by chance are expected. → F6.
* **R1 (random skip, same count per coin)** answers «more than skipping fewer trades». **R2 (re-placed regime runs)** answers «more than any clustered block of the same shape». Neither answers «more than skipping the fast minutes»: a trend feature is high where NATR and TR are high, i.e. exactly where wicks, big wins and big losses sit; a vol-proxy filter lowers drawdown by construction and beats R2 on `dd_p`. → F4.
* R2 refused count: runs re-placed at random in the coin's active time hit fewer fills than runs that by construction contain a refused print (the spec keeps only runs with ≥ 1 refused print). blocknull already has the «size unmatched» rule (null p50 < half the cell's refused fills → the part does not count); the spec does not carry it. → F5.
* No holdout: the substitute (two-month agreement + best-of-80) uses both months for selection and for reading. A selection-only split is free: choose each concept's best cell on month B, read only those 8 on month A with a best-of-8 bar. → F7.

## 4. New things: reuse vs duplicate, cost

* `src/wickfit/regime.rs`: new features on the existing `Minutes` / `natr` (reuse, no duplicate found: no efficiency-ratio code in `src/wickfit` / `src/wickwalk`; `src/breakout/*` has unrelated regime code on another engine). File-level drop instead of a regime lever inside `CoinGate`: acceptable (walker untouched); E2 proves the drop convention on `floor_natf` (`coin.rs:230`). Alternative noted under Development.
* `blocknull --pattern scatter` for R1: `selnull.rs` refuses random fills and re-walks; the scatter mode thins stored rows instead (faster, same convention as R2); not a duplicate as long as E3 holds. But blocknull's per-draw statistics are the coin-lever thesis (`Eval`: «money ≥ 90 %», carrying coins…), not § 8's `m_p`, `dd_p` and the 16-part pooled sum for `z`: a new statistic is needed and is not named. → F8.
* `regimelabels.rs`: new label rule, pattern of `reading.rs` / `sizelabels.rs`; fine.
* Cost: see Speed first. One real risk: C6 needs a sliding max / min over `60 N` bars per minute; a naive scan at N = 24 h is ≈ 1 440 ops × ≈ 129 600 minutes (fit + month) × 62 coins × 2 months ≈ 2.3·10¹⁰ per N — monotone deque makes it linear. → F8.

## 5. Owner rules

* % of coin capital with the metric set, dollars last (§ 7): yes (В-337). Capital fixed per coin for base, cells and draws: yes.
* Parts with counts, no bare average (§ 7, § 8): yes; `m_p` is a ratio of sums printed beside its counts — acceptable. Wording: the 8 parts are NOT «the same fills»: `r2` and `r3` are different entry bases (F9).
* No exit time-out (§ 2, В-333): yes; the regime is never an exit rule.
* No message counting (§ 2, В-342): yes.
* Reading rule T0 – T3 / TX written before any number, decided by code, «моё рассуждение, не вердикт» to the critic: yes, a label not a closure.

## FIX (numbered; `file:line → change`)

1. `SPEC.md:57` (C7) and `В-343.md` summary 3 → «флет» is in the owner's list of regimes to cancel; add the cancel direction: C7c «skip while flat AND `S_W = 0`» (a dead flat, no spikes), `W` 60 / 120 / 240 × `q` 0.30 / 0.50 = 6 cells; keep C7 / C8 as keep sets.
2. `SPEC.md:36–41, 58` → add quietness `Qt_W(m)` = median of `TR_k / N_{m−W}` over `[m−W, m−1]` (the ordinary bar, spikes do not move a median) and C8q «refuse unless `Qt_W ≤ Q(q)` AND `S_W ≥ s`», `W` 120 / 240 × `q` 0.50 / 0.70 × `s` 1 / 3 = 8 cells; current C8 kept.
3. `SPEC.md:60, 94–101` → add E8: per month, the Jaccard of refused-fill sets for every pair of cells (from the gate output, no walk) and per coin the Spearman of `Y_W` vs `ER_W` on the fit period; the README names concept pairs whose best cells share ≥ 70 % of refused fills as one measure.
4. `SPEC.md:68–73` → add comparator R3 (vol-matched): per coin-part refuse the same `n_c` fills with the highest `natf` (ties by time), walk it; a cell is read as a TREND filter only when it beats R3 in `m_p` and `dd_p` on ≥ 6 of 8 parts; R3 for the best cell of each concept: ≤ 10 × 16 = 160 walks ≈ 2.2 min at 1.207/s (модель).
5. `SPEC.md:72` → carry blocknull's «size unmatched» rule into R2 and print R2's refused-fill p5 / p50 / p95 beside the cell's count per part.
6. `SPEC.md:65, 89` → run `regimelabels` on 500 R2 draws treated as cells and print the by-chance count of T1 / T2 / T3 labels over the grid beside the observed counts; any sentence about ONE best cell needs «grid-wide».
7. `SPEC.md:66` → register a selection split: each concept's best cell is chosen on month B only (largest `z` on its 8 parts), month A reads those ≤ 10 cells only with a best-of-10 bar; the two-month T-labels stay as the titration map.
8. `SPEC.md:105–106` → name the new per-draw statistic of blocknull (`m_p`, `dd_p` per part, the 16-part pooled sum for `z`); in `regime.rs` C6 extremes by a monotone deque; the gate stage prints its wall.
9. `SPEC.md:79, 130` → the 8 parts are 2 entry bases (different fill sets, print the share of fills common to `r2` and `r3`) × 4 phases; C2 labelled «diagnostic band of C1».
10. `SPEC.md:27, 131` → print per cell the count of refused / allowed fills whose `g` lies within the first 1 s after a minute boundary (flip under a 1-s decision delay), and name the re-place queue loss as not counted.

Cell count after F1, F2 (+ F4 comparator): 80 + 6 + 8 = 94 cells; walks 94 × 16 + 64 = 1 568 ≈ 21.7 min, nulls 1 504 000 part-draws ≈ 12.2 – 28.5 min, E4 6.6 min, gate ≤ 2 min, R3 ≈ 2.2 min; all ≈ 45 – 61 min on srv (модель, the spec's measured rates).

## Development (relay uncut)

* Works as designed: the causal frame (bars ≤ m − 1, thresholds from the 60 days before), the print-time gate equal to the walker's convention, the two controls and the reading rule written first.
* Next to try, in order of chance × cost: (1) direction-aware C1 / C3 — refuse only fills AGAINST the trend (a buy under a fall in a downtrend), +24 cells ≈ 5 min, if the descriptive with / against split of § 4 d shows the refused against-trend fills carry the loss; (2) the market-wide BTC concept (the same formula on BTCUSDT bars, 12 cells); (3) a regime lever inside `CoinGate` (a per-coin regime-minute bitmap) instead of 1 280 filtered fills files, if the gate stage or the disk is the bottleneck; (4) the per-coin choice of the cell by the per-coin protocol after the labels.
