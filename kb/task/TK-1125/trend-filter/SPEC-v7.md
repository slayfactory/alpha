# TK-1125 trend filter v6: short windows (1 / 5 / 15 / 30 min) and two Kalman filters of the base — spec v7 (executor, 19.12.2026, decision В-344; v7 = v6 + the nine items of the critic's FIX; a NEW registration, PS-1424 / SPEC.md v5 and PS-1425 are not edited)

Status: **written, not registered, nothing run.** v7 applies the nine FIX items of the critic's record `docs/research/reviews/tk1125-critic-2026-12-19-trend-filter-spec-v6.md` (owner quote and scope § 1, final label § 7, 181-bar and its fallback § 6, v5 twins § 7, degenerate thresholds § 3 / § 7, EK1 / EK2 / EK4 § 8, cost § 10, stale read § 4 / § 11, timeframe reading § 1). Order of work: this spec → the critic reads it (the spec AND the new measures in `src/wickfit/regimek.rs`) → registration (`psec add --prereg`, one hypothesis row per concept) → the run on srv. Seen data only (12.12.2025 – 13.11.2026), so every result of this line is a direction, not a verdict. The v5 cells (94) and their results stand as they are; v6 adds cells, it does not re-run or re-read them.

Owner words (verbatim): «А проверяли по цене плбс калману или только по цене?» · «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим» (В-344): exactly TWO Kalman concepts, in this spec and grid. The order of the line (В-343): «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать». Also in force: «Центр, как сейчас» (one exit order at the live centre), «нужно четкое обоснование для таймаута» (no exit time-out), «все нужно в ПРОЦЕНТАХ!», «в среднем вообще нахуй забудь слово».

## 1. The answer to the first question, and what v6 adds

**Counted in SPEC.md v5 § 3 / § 4: only the price.** The ten concepts read the minute bars of the coin (close, high, low, the NATR of the 180 bars before a minute) at the windows 60 / 120 / 240 min (30 min for C1 and C3), and hours for C5 / C6. No concept read the Kalman centre of the base.

**Our reading of the second quote** (flagged: it is a reading; the owner's words stay in the quote): «минутное, 5 минутное, 15 минутное, 30 минутное» = the WINDOW over which the trend is measured, 1 / 5 / 15 / 30 minutes. The other reading (a trend measured on 5-, 15-, 30-minute candles, ER and NATR over many candles) is a DIFFERENT measure, not one window of minute bars; it is not built, and the choice between the two readings is the owner's (one line to ask).

What v6 adds, in two blocks:

* **Block P (price, short windows).** The price concepts C1, C2, C3, C4, C8, C8q at the windows 1 / 5 / 15 / 30 min that v5 lacks (formulas of v5 § 3 unchanged; only `W` changes).
* **Block K (the base's Kalman centre): exactly two concepts** (owner: «2 фильтра по калману»). Both read the centre of `grid_filter` (the filter of the base: the exit level of the live strategy, «Центр, как сейчас») at the windows 1 / 5 / 15 / 30 / 60 / 120 / 240 min: **K1** the slope of the centre over the window; **K2** the distance of the price from the centre over the window (the mean signed displacement in sigmas = the distance integrated over the time the price is away from the centre, per second). Our reading of «distance / time away» as ONE concept is recorded in В-344; a thresholded share of the seconds away (time only) and «price AND centre both trend» are named, not built.

**Scope vs owner words** («Добавь 2 фильтра по калману тоже виесте с этим»): 2 Kalman filters = K1 (the slope of the base's Kalman centre) and K2 (the distance of the price from the centre, taken over the time: one owner filter, one measure `Dk`). An earlier draft of v6 built four (K1 – K4: a split of the second filter into distance and time-share, and a «price AND centre» conjunction); those two extras are dropped, not kept as ours. Cells: 87 = 45 price (block P) + 21 (K1) + 21 (K2).

Why the centre can add something the price did not give: the centre moves by 5 % of the clamped innovation per second (memory ≈ 20 s, innovation clamp 4 sigma), so a one-second wick moves the price by tens of sigma and the centre by at most 0.2 sigma. A close-to-close price move over `W` minutes contains the wicks at the window's two ends; the centre's does not. A trend the centre follows is a drift of the level the strategy exits to; a price move the centre does not follow is a wick, which is what the base trades.

## 2. What exists (looked first; reused, nothing duplicated)

| need | what exists | use |
|---|---|---|
| the Kalman centre | `wickentry::filter::grid_filter` (the entry engine's filter, equal bit for bit to the walker's `wickwalk::kernel::grid_filter`, test `incremental_median_equals_the_selection`); constants `KG` 0.05, `CL` 4, `NW` 1800, `SMIN` 300 | the ONLY filter used; no second implementation of the recursion |
| the tick tape of a coin | `wickwalk::tape::CoinTape` (`/data/p42-tk599/tick-store`, days 12.12.2025 – 13.11.2026), `slice(a, b, need_a)` | input of the builder; the tape is read once per coin and range, never inside a grid run |
| the minute bars, NATR, features, thresholds, verdicts, file layer | `src/wickfit/regime.rs` (`CONSTS`, `GRID`, `Core`, `verdict`), `regime_run.rs` | extended, not copied: new `Kind`s K1, K2, new `Feat`s, a second table `GRID_V6`, a `--grid v6` switch; every v5 behaviour unchanged (the 94-cell grid and its tests stay) |
| controls and reading | `wickwalk::regimenull` (R1), `regimeshift` / `regimer4` (R4), R3 / R3b comparators, `regimelabels` | same mechanics; the reading of § 7 is new (the critic's record) |
| a one-second store | none: no second-resolution bar store exists (`/data/bars/m42` is one-minute bars); the tick store is the only second-level source | built here as a DERIVED per-minute store `k42` (§ 3), no copy of re-downloadable data (В-258) |

## 3. The Kalman state and the measures (exact, causal)

**The grid.** For a coin and a chunk of days, `grid_filter(t, p, w0, ns)` with `p = pe8 / 1e8` (`levers::px`): second `s` has `u_s = w0 + 1000 s`; `y_s` = the last print with `t < u_s` (the first print of the chunk's tape when none); `c_0 = y_0`; for `s ≥ 1`: `e = y_s − c_{s−1}`, the innovation `|e|` is stored; for `s ≥ 300` the scale `σ_s = max(1.4826 · median(|e|, last 1 800 seconds, re-read every 10 s), 2e-4 · c_{s−1})` and `e` is clamped to `±4 σ_s`; `c_s = c_{s−1} + 0.05 e`. So `y_s`, `c_s` and `σ_s` use prints BEFORE `u_s` only (the filter's own convention, `grid_filter` doc).

**Chunks.** The recursion starts at `w0` of a chunk. A chunk is 5 days of the range plus 1 day in front (the warm-up; its seconds are not used). The state forgets its start: the gain contracts the difference by 0.95 per second and `σ` reads 30 minutes, so after the warm-up day chunked and continuous runs agree (test on a synthetic 3-day tape: the centre and the displacement sum to 1e-9 relative, the counts exactly; check EK2 prints the count of differing bars on 3 real coins). A chunk with a day missing in its span (`slice.ok = false`) is not used: its minutes are unknown (counted, printed). Nothing in a chunk reads after its own last second.

**Per bar.** Position `i` = the minute being formed (`i = k + DM`, as `regime.rs`), `T_i = T0_MS + 60 000 k`, `s_i = (T_i − w0) / 1000`. The BOUNDARY state of bar `i` is `c_{s_i}`: the centre after `y_{s_i}`, the last print before `T_i`; so the state at the start of minute `i` contains exactly the prints of the bars `≤ i − 1`, the same convention as the price features (spec v5 § 2: «only minute bars with index ≤ m − 1»). The seconds of bar `j` are `s_j + 1 … s_j + 60` (the last of them, `u = T_{j+1}`, uses prints up to `T_{j+1}`). With `D_s = (y_s − c_s) / σ_s` (valid only when `σ_s` is finite and `> 0`, i.e. after 300 s of a chunk):

* `cb_j = c_{s_j}`; `n_j` = the valid seconds of bar `j`; `sd_j = Σ D_s` over them. These three numbers per bar are the DERIVED store `k42` (`/data/bars/k42/<SYM>.k42`, 17 bytes a minute; built by `alpha-wickfit kstore`). A grid run reads it and nothing else of the tape.


**The measures at position `i`, window `W` minutes** (bars `i − W … i − 1`; prefix sums of the five numbers; known only when all `60 W` seconds are valid, else NaN and the fill stays in, v5 § 2 «Unknown never refuses»):

* `Rk_W(i) = ln(cb_i / cb_{i−W})` (signed). **`Yk_W(i) = |Rk_W| / (N_{i−W} · √W)`**: the drift of the CENTRE in the units of C1 (`N` = the NATR of the 180 bars before the window starts, v5 § 3). Concept K1 = the same rule as C1 with the centre in place of the close. At `W = 1` it is the move of the centre over the last minute.
* **K2 `Dk_W(i) = |Σ sd_j| / (60 W)`** (signed `Dks`): the mean signed displacement of the price from the centre in sigmas over the window = the distance integrated over the time away, per second. A steady trend of drift `d` per second sits at `D ≈ 20 d / σ` (the steady lag of the gain 0.05), a wick-and-return gives a large `|D|` for seconds and a window mean near 0, a long one-sided stay away gives a large mean.

`σ` is the filter's own scale and inflates inside a long trend (its median reads the last 30 min of innovations), so `Dk` is read against the coin's own thresholds, not as absolute numbers; this is named, not corrected.

**Per-coin thresholds** `Q_f(q)` (exactly v5 § 3; **v7 adds the degenerate-threshold rule** below this paragraph): the order statistic `⌈q n⌉` of the finite values of `f` over EVERY minute of the 60 fit days before the month starts (the feature at minute `k` reads data `< T_k`), `n ≥ 20 000`, month A 15.08 – 13.10, month B 15.07 – 13.09 (features only). The k42 store covers 14.07 – 13.11.2026 (the 15.07 fit start, one warm-up day before it, to the month's end).

**Degenerate thresholds (v7).** A discrete feature can pile up at its smallest value (`Y_1` = 0 when a minute closes where the one before did; `ER_5` takes five-step levels; a centre that does not move). If `Q_f(q)` equals the minimum of the finite fit values of `f` for a coin, the rule `f ≥ Q` refuses every known minute of that coin (and a KEEP rule `f ≤ Q` keeps only the ties at the minimum). For every cell and coin the run prints the **tie mass at Q** (the share of the finite fit values equal to `Q`) and a flag `degenerate` (`Q` = the minimum); a cell is **degenerate** in a month when ≥ 10 % of its coins with a threshold are degenerate (the cut-off is fixed now, before any run). A degenerate cell (in either month) is listed, kept out of the best-of-N bar (the max over cells) and not labelled. The tie mass is printed for `Y_1` (C1s W = 1), `ER_5` (C3s), `Yk_1`, `Dk_1` and every other cell: `ties.tsv` of the gate (cell, coin, tie mass, degenerate) for every pair with a tie mass ≥ 5 % or a degenerate threshold.

**Fixed constants of v6** (added to `CONSTS`, listed so the critic can attack them): chunk 5 days, warm-up 1 day; the filter's constants as above. Nothing else is new.

## 4. Short windows on minute bars: what a window of 1 / 5 / 15 / 30 min means for each price measure

| measure | `W = 1` (one bar) | `W = 5` | `W = 15`, `30` |
|---|---|---|---|
| `Y_W` (drift over volatility) | `|r| / N`: the last completed minute's close-to-close move in NATR units; defined | defined | defined (`W = 30` is in v5 for C1, C3) |
| `ER_W` (efficiency) | `|r| / |r| = 1` whenever `r ≠ 0`: **no information, undefined as a concept** | five steps: values are coarse (few distinct levels); used by C3 only, not by C4 | defined |
| `S_W`, `Qt_W` (spikes, quietness) | one bar: not used (C8 / C8q start at 15) | not used | defined |

So at `W = 1` only `Y` concepts exist (C1; C2 is a diagnostic band of C1 and is not built at 1); ER-based concepts (C3, C4, C8) start at 5 (C3) and 15 (C4, C8, C8q). This is a property of the measure, named so the grid has no empty claim. **The gate reads completed minutes** (v5 § 2): a 1-min window is the last completed minute before the minute of the print, so the filter sees the minute that ended up to 60 s before the print and is blind to the print's own minute; the count of fills that could flip under a 1-s decision delay is printed (`edge_ref`, `edge_all`, check E9) as in v5. The reading «at the decision second» stays check E5.

**How the K features are read at `W = 1` and `W = 5` (v7).** `Yk` and `Dk` are taken at the MINUTE BOUNDARY (§ 3): a 1-minute window describes the previous minute, up to 60 s before the print, against a centre memory of ≈ 20 s; the value at the print's second is NOT read. So the reading of a K cell at `W ≤ 5` is a stale read by construction: **a `V0` at `W ≤ 5` reads «not seen at a 0 – 60 s stale read», never «no»**, and a cell at `W ≤ 5` that is `V1` is a finding about the stale read (it works although the read is old). The print-second value (the filter run over the seconds of the fills, `kstore --from-fills` already walks them) is the check that would settle it; it is named as the follow-up, not built in v7 (a text option chosen over a second gate; the owner may ask for the check).

## 5. The concepts and the grid (87 cells)

All thresholds are the coin's own quantiles of the fit period (v5 § 3). New cells only; the v5 grid is untouched.

| # | concept | skip while | grid (window × threshold) | cells |
|---|---|---|---|---|
| C1s | strong trend, short windows | `Y_W ≥ Q_{Y_W}(q)` | `W` 1 / 5 / 15 × `q` 0.90 / 0.95 / 0.98 | 9 |
| C2s | moderate band of C1 (diagnostic) | `Q_{Y_W}(lo) ≤ Y_W < Q_{Y_W}(hi)` | `W` 5 / 15 / 30 × (lo, hi) = (0.70, 0.90) / (0.85, 0.95) | 6 |
| C3s | plain straight trend | `ER_W ≥ Q_{ER_W}(q)` AND `Y_W ≥ 1` | `W` 5 / 15 × `q` 0.70 / 0.85 / 0.95 | 6 |
| C4s | junk trend (big drift, jagged path) | `Y_W ≥ Q_{Y_W}(qy)` AND `ER_W ≤ Q_{ER_W}(qe)` | `W` 15 / 30 × (qy, qe) = (0.80, 0.50) / (0.80, 0.25) / (0.90, 0.50) / (0.90, 0.25) | 8 |
| C8s | flat that gives spikes, KEEP set | refuse unless flat (`Y_W`, `ER_W` ≤ `Q(q)`) AND `S_W ≥ s` | `W` 15 / 30 × `q` 0.50 / 0.70 × `s` 1 / 3 | 8 |
| C8qs | quiet that gives spikes, KEEP set | refuse unless `Qt_W ≤ Q(q)` AND `S_W ≥ s` | `W` 15 / 30 × `q` 0.50 / 0.70 × `s` 1 / 3 | 8 |
| K1 | the centre drifts | `Yk_W ≥ Q_{Yk_W}(q)` | `W` 1 / 5 / 15 / 30 / 60 / 120 / 240 × `q` 0.90 / 0.95 / 0.98 | 21 |
| K2 | the price far from the centre over the window (distance × time away) | `Dk_W ≥ Q_{Dk_W}(q)` | same 21 | 21 |

Notes. (a) C5 / C6 (hours), C7 / C7c (flat sets) get no short windows: an hour-based measure has no minute window, and C7 / C7c are subsets of the C8 plane already counted. (b) The v5 concepts C1 – C4 at the windows of v5 are NOT re-run; K1 at `W` 60 / 120 / 240 is the centre-based twin of C1's price cells: check E8 prints their overlap (Jaccard of the refused-fill sets) instead of assuming it. (c) **Not direction-aware** (v5 § 4 d): every cell reads `|·|`; the with-trend / against-trend counts are printed from the signs `Rk` (K1) and `Dks` (K2). (d) The «divergence» concept (the price moves, the centre does not = a wick; a KEEP set) is named, not built. (e) `T` = 87 cells; with the 94 of v5 the line has tested 181 cells on this base (the secondary bar of § 6); the thresholded time-share away from the centre and the «price AND centre both trend» conjunction are named, not built (the owner asked for two Kalman filters): § 6 says how that is counted.

## 6. Trials and multiple testing (decided before the run)

* **T = 87 new cells**, each walked on the same 16 parts (2 entry bases `r2` / `r3` × 4 grid phases × 2 months: month A 14.10 – 13.11.2026, month B 14.09 – 13.10.2026; 21 711 fills of the base `ctrl-live`, one position per coin, ONE exit order at the live centre, no time-out; capital per coin = the stored one for every cell and draw). The cells share features (K1 against C1s on the same `Y` yardstick; C1s / C4s at one `W`), so the effective number of tests is far below 87.
* **Best-of-87 bar per control** (R1 and R4): see § 7; a cell is read only under BOTH.
* **The two grids together (the 181-bar).** The primary bar counts the 87 cells of v6. A stricter secondary bar over **181 cells** (94 of v5 + 87 of v6; the number 214 in the critic's record was for the 120-cell draft) is printed beside it: the max over the 181 cells of `z^R_{c,h}(π_c(d))`, the v5 cells' draws pooled with the v6 draws, the same independent permutation per cell. It reads the v5 per-(draw, part) money values `/data/tk1125/trend-filter/null/<part>/draws-<cell>-r1.f64` and `-r4.f64` (parts `A-r3-ph0` … ; the files were seen on srv, 19.12.2026: 284 files in `A-r3-ph0`); the per-choice pooling needs exactly these per-draw per-part numbers, not stored z. **Fallback:** if any of those files is missing for a cell, the 181-bar is not built and EVERY v7 `V1` carries «181-bar not checked» and is never read as «above the line». A cell that passes the 87-bar and not the 181-bar is read «not decided», never «above».
* **Not used** (the critic's record `tk1125-critic-2026-12-19-trend-filter-result-2.md`): R2 (size-unmatched: 51 of the 73 registered TC cells of v5 were `C` only against R2, README § 1); `z16` over the 16 parts and the best-of-N over 16 parts (the parts are not independent: FP1); the by-chance count of labels from draw-grids (biased low: FP2 / FN3, needs a null that keeps the dependence across parts).

## 7. Controls and the reading rule (written before the run; a label, no closure; decided by code)

**Controls (mechanics unchanged from v5 / A1).**
* **R1**: per coin-part the cell's refused count `n_c` fills drawn at random from the coin-part's stored rows, 500 draws, nested per (draw, coin, part).
* **R4** (PS-1425): per coin-part the cell's refused flags in the coin's entry-time order, rotated circularly by a random shift per (draw, coin, part), 500 draws; the count and the runs are kept (size-matched and clustered).
* **R3** (best cell of each concept): the same `n_c` fills with the highest `natf`; **R3b** (best cell of each concept): the same `n_c` fills with the highest `V_W = P_W / (N_{i−W} √W)` at the cell's own `W` (the burst of the price over the cell's window; a cell whose measure is not `Y`-based, K2, is compared with the same `V_W`, so «vol-proxy» means «not separated from a volatility burst at that window»). Both are month-wide ranks (not causal): rivals stronger than a tradable rule.
* The per-draw statistics, the money change in pp of capital `m_p` over the coins with ≥ 1 refused fill and the coin's maximum drawdown `dd_p`, are v5 § 8 unchanged.

**The reading rule: the dependent parts (the critic's FIX 1, registered here as the rule of v6).** The 8 parts of a month are 2 bases × 4 phases and are NOT 8 samples: `r2` and `r3` parts of one phase can carry the same refusals and equal money (for `c4-w240-y90-e50` they were identical). So there is no `z16`. The unit is the **choice** `h` = (base, phase): 8 choices, each with 2 parts, one per month (the months are disjoint dates; the draws of the two parts are independent).

1. For a cell `c` and a choice `h`: `m̃_{c,h}` = the money change pooled over the 2 parts of `h` (sum of the Δ$ of the coins with ≥ 1 refused fill ÷ sum of their capital × 100), and `z^{R}_{c,h} = (m̃_{c,h} − mean) / sd` with the mean and sd of the cell's own 500 draws of `m̃` for the control `R ∈ {R1, R4}` (draw `d` of part A plus draw `d` of part B of `h`).
2. **Bar of a choice** `bar^{R}_h` = the 95th percentile over `d` of `max over the non-degenerate cells of the 87 of z^R_{c,h}(π_c(d))` (§ 3: degenerate cells are not in the max), `π_c` an independent permutation of the draw indices per cell (seed in `CONSTS`), one bar per `R` and `h`. «The cell is above in `h`» = `z^{R1}_{c,h} > bar^{R1}_h` AND `z^{R4}_{c,h} > bar^{R4}_h`.
3. **Distinct choices.** Two choices are merged into one when, in both parts, the refused count and the money change (to 1e-6 pp) are equal. `k` = the number of distinct choices (printed per cell and month: `k ≤ 8`).
4. **Cell label.** `V1` = above in at least 75 % of the `k` distinct choices, `k ≥ 4`, AND the money change of the cell, pooled over the choice's parts of each month, has the same sign in both months in those choices; `VC` (loses beyond chance) = `z^{R4}_{c,h}` below the 5th percentile of `min over cells` in 75 % of the `k` choices; `V0` otherwise; `VU` (not decided: parts equal) when `k < 4`; «empty» (0 refused fills in ≥ 4 of the 8 parts of a month) is not read. Suffixes: «isolated» (no grid neighbour of the same concept, next window or next threshold, is `V1`), «vol-proxy» (the cell does not beat R3 AND R3b in `m_p` and `dd_p` in ≥ 75 % of the DISTINCT CHOICES, not of the parts; only for the best cell of each concept), «nested» (a cell whose refused set is contained in a `V1` neighbour's: the two count as one finding: the critic's FP3), «twin of v5 `<cell>`» (a K cell whose refused set has a Jaccard ≥ 0.8 (E8) with a v5 cell of the same `W` in the same month: a RE-READING of a seen cell, not a new finding; K1 at `W` 60 / 120 / 240 against C1's price cells and C4 at `W` 240, the one v5 cell that came near the bar; the cells stay in the grid and are marked). A degenerate cell (§ 3) takes no label and is not in the bars.
5. **Counts, never an average** (a label of the kind «V1» below always comes with these): every cell line carries `k`, the choices above, the refused fills and the refused SHARE per month and part, the coins touched, the coins that rise / fall / are mixed (v5 § 8: Δ ≥ +1 pp in ≥ 6 of the 8 parts / ≤ −1 pp), the number of distinct EPISODES (maximal runs of consecutive regime minutes holding a refused fill) and the coins behind them (the critic's FIX 3: «N episodes on K coins», not fills).
6. **Selection split** (v5 § 5 kept in form): the best cell of each concept is picked on month B ONLY (the largest min over `R` of the median over the distinct choices of `z^{B,R}`); month A reads only those ≤ 10 picks with a best-of-10 bar per choice (same construction, month A parts only); the money change of A must have the sign of B's. The nearest thing to a holdout the stored data allow.
6a. **The final label (v7; written now, the critic's FIX 2).** **Final `V1`** = step-4 `V1` AND (for a concept's pick) the step-6 month-A pass with B's sign. A step-4 `V1` of a cell that is not a pick reads **«V1, not split-checked»** and is never a finding by itself. A step-6 pass without step-4 `V1` is not a finding. A pick that is step-4 `V1` and fails step 6 reads **«V1, failed split»** (a direction only). Every `V1` is also «181-bar not checked» when the fallback of § 6 holds, and a «twin of v5 …» is a re-reading (step 4). `VC`, `V0`, `VU` are read from step 4 only.
7. **The conditional step** of v5 § 13 (months 14.07 – 13.08, 14.08 – 13.09) applies to the picks that are `V1` after step 4 and the split, if the per-coin run's fills and caches for those months exist on srv (not verified) and the critic accepts the use.
8. A coordinator states no verdict from these labels: they go to the critic first («моё рассуждение, не вердикт»).

## 8. Checks before any label is read

E0 – E9 of v5 § 9 unchanged in meaning (E0 base re-walk equals the stored base 16 / 16; E1 causality cut; E2 mechanism; E3 control mechanics 3 draws per part; E4 `onepos` twin for the ≤ 10 picks; E5 decision-second reading; E6 refused share per coin and part with empty / > 80 % flagged; E7 spike shares of the keep sets; E8 overlap of EVERY pair of v6 cells and of the K cells with the C cells at the same `W`; E9 edge count and actual flips). New:

* **EK1** causality of the builder AND of the gate: (a) the aggregates of every bar recomputed from a tape cut at that bar's start equal the stored ones (test on a synthetic tape; on 3 real coins × 2 days from the store); (b) **over the gate**: a fill's K features at its minute `m` recomputed from a store cut at `m` (`KMin::cut(i)` through `Core::with_kmin`, the E1 cut Cores of `regime_run.rs`) equal the full-store ones for every cell (test `every_k_feature_is_causal_a_cut_store_gives_the_same_bits`, and E1 of the run prints the count of fills tested and differing).
* **EK2** chunk equality: one coin's range built in 1 chunk and in 5-day chunks with a 1-day warm-up: the numbers per bar agree after the warm-up. **Pass criterion (real coins):** max |Δc| / c ≤ 1e-12 over all bars and equal `n` in ≥ 99.9 % of the bars, the count of differing bars printed; `sd` is checked to 1e-9 relative. (The unit test on a synthetic 3-day tape uses 1e-9; «bit for bit» is NOT the criterion: the contraction 0.95 / s does not force bit equality.)
* **EK3** coverage: per coin and month, the share of the gate minutes with an unknown K feature (missing day, warm-up, no tick store file) is printed; a coin with no k42 file is counted, not hidden.
* **EK4** the filter in the store is the filter of the base: for 3 windows of the stored base (a fills file's coin and window) the stored `c` at the window's decision seconds equals the `c` of the base's window cache (`WKC1`, `wickwalk::cache`; on srv, if the caches of the stored base are still there, not verified) from the second the cache's recursion has converged; the count of differing seconds is printed. (A window of the base starts its own grid at its own `w0`; the state converges, it is not equal from the first second.) **Fallback if the `WKC1` caches are gone:** rerun `grid_filter` at the window's own `w0` from the same tick tape for 3 windows of the stored base and compare the centres: that is the base's computation by definition (the tape is not a cache).

## 9. Rust (names; the code of this commit series)

* `src/wickfit/regimek.rs` (+ `regimek_tests.rs`): the per-bar aggregation from `y`, `c`, `σ` (`aggregate`), the chunked builder from the tape (`build_coin`), the `k42` file (write / read), `KMin` (prefix arrays, `window(i, W)`, `cut(i)` for E1).
* `src/wickfit/regime.rs`: `Kind::K1`, `Kind::K2`, `Feat::{Yk, Rk, Dk, Dks}`, `CONSTS` chunk constants, `GRID_V6` and `grid_v6()` (the cells of § 5), `Core::with_kmin`; `verdict` arms for K1 and K2. The 94-cell `grid()` and its tests are untouched.
* `src/wickfit/regime_run.rs` and `src/bin/alpha-wickfit.rs`: `--grid v5|v6`, `--k42 DIR`; the new command `alpha-wickfit kstore --syms A,B | --from-fills F --month FIRST:LAST [--month ...] --out DIR [--threads N]`.
* v7 addition: the tie mass at `Q` and the `degenerate` flag per (cell, coin) in the gate (`regime_run.rs`: `ties.tsv`, and the degenerate cells in `wall.txt`).
* Not in this series (after the critic's reading, as the run needs them): the grid parametrisation of `regimelabels` / `regimer4` (they iterate `grid()`), the per-choice `z` and the labels of § 7 (`regimechoice`), the episode count. Computing code, so Rust (В-339); glue (the `systemd-run` unit under `flock /data/p42-engine.lock`, `MemoryMax 40G`) only in `tools/p42/tk1125/`.

## 10. Cost (what exists § 2, what is new § 9, the cost here)

Walk speed, measured: **1 504 cell-walks in 759.4 s = 1.98 cell-walks/s** (the v5 grid pass, srv, 20.5-min chain; `README.md`); R4 draws 15 100 part-draws/s, the R1 + R2 null 19 085 part-draws/s (measured, v5).

| stage | count | wall | label |
|---|---|---|---|
| `k42` build (tick decode + 1-s filter over 123 days × 62 coins) | 62 × 123 × 86 400 s = **659 M filter steps**; once per coin | **не посчитано**: first `kstore --syms <one coin>` (one coin, all 123 days), read its wall from `kstore.tsv`, project × 62 / `--threads`, then the full run | не посчитано |
| gate (features from `k42`, thresholds, 87 filtered fills files × 16 parts, E8, E9) | 87 cells × 16 parts | v5 gate stage: 18.34 s wall for 94 cells, month A, 8 threads (`run/wall-A.txt`, измерено; month B 16.29 s); 87 cells ≈ 17 + 15 s = 32 s for both months | модель |
| walks of the cells in `ctrl-live` | 87 × 16 = 1 392, + E0 16 + E3 48 = **1 456** | 1 456 / 1.98 = 735 s = **12.3 min** | измерено rate × count |
| R3 (best cell of each concept) | ≤ 10 × 16 = 160 | 81 s = **1.3 min** | измерено rate × count |
| R3b (best cell of each concept) | ≤ 10 × 16 = 160 | 81 s = **1.3 min** | измерено rate × count |
| nulls R1 + R4 | 2 × 87 × 16 × 500 = **1 392 000 part-draws** | at 15 100/s 92 s; at 19 085/s 73 s = **1.2 – 1.5 min** | модель (two measured speeds) |
| E4 `onepos` twins | ≤ 10 cells × 16 parts = 160 cell-parts | v5: E4 **81.7 s** in the checks chain (160 cell-parts: 10 picks × 8 parts × 2 months, `README.md` wall row) = **1.4 min**; a later v5 E4 rerun of 320 one-cell walks measured 222.5 s = 3.7 min (E3 / E4 write and re-read thinned files) | измерено (v5), two runs |
| per-choice `z`, labels, episodes | 87 cells × 8 choices × 500 draws | seconds | модель |
| **all, without the `k42` build** | | 0.5 + 12.3 + 1.3 + 1.3 + 1.5 = **16.9 min** without E4; **18.3 min** with E4 at 1.4 min, 20.6 min with E4 at 3.7 min; **≈ 18 – 21 min**, one unit, engine lock. (An earlier draft's «21 – 22 min» omitted E4; the critic's 30.4 min = 0.7 + 16.7 + 1.3 + 1.3 + 2.1 + 8.3 was the 120-cell draft with the unsourced «3.1 s» per E4 walk, which is dropped.) | модель |

The `k42` build is the unknown: a tick decode of 123 days for each of 62 coins. **Lever, named (not coded): skip the walk of a cell-part whose refused set is bit-identical to one already walked** (nested q 0.95 / 0.98 often coincide on few-fill parts), copy the stored result and print the walk count; the saving is not counted until the gate prints the number of identical sets. The owner's PC runs nothing (В-103).

## 11. Weaknesses named before the critic reads

1. **Stale read at short windows** (§ 4): a 1-min window ends up to 60 s before the print and is blind to the print's own minute, while the centre's memory is ≈ 20 s; K features at `W ≤ 5` are read at the minute boundary, so a `V0` there is «not seen at a 0 – 60 s stale read», never «no». `edge_ref` / E9 count the fills that could flip. The print-second value (a check with both labels, as E5) is the follow-up, not built in v7.
2. **The centre is nearly the price at `W ≥ 5`.** Over a window of minutes the centre differs from the close only by the wicks at the window's two ends and the 20-s lag; K1 may be C1 with the wicks removed. That is the question asked; E8 prints how much the refused sets differ.
3. **`σ` inflates in a trend** (§ 3), so `Dk` is scale-dependent; read against the coin's own quantiles only.
4. **Thresholds are unconditional** (every minute of the coin, fills sit in fast minutes), so the refused share is far above `1 − q`; printed per cell (v5 § 12 (3)).
5. **Seen data, both months; no holdout**; the split of § 7 (6 / 6a) and the bars are the only protection against the best-of-87. 181 cells in the line (§ 6); the 181-bar needs the v5 draw files and has a stated fallback.
6. **The 8 parts are not 8 samples** (§ 7): the dependence is handled by counting distinct choices, not removed; a null that keeps the cross-part dependence (R5: one calendar-time circular shift of the coin's gate-minute mask per (draw, coin, month), shared by the parts; the critic's development path) is NOT built here.
7. **A refused rung is not re-armed; zero delay between a minute's close and the decision; queue position lost by a re-placed order** (v5 § 12 (1), (9)): unchanged, not counted.
8. **R3 / R3b are month-wide ranks** (not causal): «vol-proxy» = «not separated from volatility», not «no trend effect».
9. **`k42` coverage**: a missing tick day makes its chunk unknown (EK3 counts it); the tape runs only to 13.11.2026.

Questions for the critic: (1) the Kalman state read at the minute boundary, the 1-day warm-up and the 5-day chunks (§ 3, EK2); (2) `Dk` (the mean signed displacement in sigmas) as ONE reading of «distance / time of price away from the centre», with the unconditional quantile threshold; (3) the short-window table (§ 4): `Y_1` as a one-bar move, ER undefined at `W = 1`, ER_5 coarse; (4) the per-choice `z`, the distinct-choice rule and the 75 % / `k ≥ 4` cut-offs (§ 7); (5) the secondary best-of-181 bar and its fallback (§ 6), the final-label rule (§ 7 6a), the degenerate-threshold cut-off of 10 % of coins (§ 3); (6) the two Kalman concepts only: the missing time-share, conjunction and divergence concepts; (7) whether `k42` may be derived from the tick store only (EK4 against the base's own window cache).

## 12. Next

1. The critic reads v7 (the nine FIX items applied) and `src/wickfit/regimek.rs`; remaining FIX items are applied and the grid is registered in the same task (`chron.py psec add --prereg`, one hypothesis row per concept: eight rows C1s, C2s, C3s, C4s, C8s, C8qs, K1, K2). **No registration yet.**
2. `kstore` on srv for the 62 coins (the fills files' coins, 14.07 – 13.11.2026), print its wall; EK1 – EK4.
3. The grid on srv after the registration: gate → walks → E0 – E4, E8, E9 → nulls R1 + R4 → the per-choice reading (after its code lands) → R3 / R3b for the picks → tables → README; then the critic on the result.
4. After the labels: direction questions only (a direction-aware cell, the divergence KEEP set, a second-resolution gate, R5).
