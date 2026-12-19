# TK-1125 trend filter: cancel new entries while a trend regime holds — spec v1 (executor, 19.12.2026, decision В-343)

Status: **spec only. Nothing run, nothing registered, no module written.** Order of work: this spec → the critic reads it and every new item in it → amend → register (Chronicle `psec add --prereg`, one hypothesis row per concept) → Rust → run. Seen data only (12.12.2025 – 13.11.2026), so every result of this line is a direction, not a verdict.

Owner words (verbatim):
«как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «типа сильный тренд / умеренный / просто тренд / хуенд / какой то еще тренд / флет» · «ну я так для примера накидал» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит». Earlier, the regime to KEEP: «я вроде говорил что если идёт ровно и даёт пики это наше». Also in force: «Центр, как сейчас» (one exit order for the whole position at the live centre), «нужно четкое обоснование для таймаута» (no exit time-out), «все нужно в ПРОЦЕНТАХ!», «в среднем вообще нахуй забудь слово».

## 1. What exists (looked first; reused, nothing duplicated)

| need | what exists | use |
|---|---|---|
| minute bars of a coin, NATR over the 180 bars before a minute | `src/wickfit/bars.rs` (`Minutes` o/h/l/c/q, `read_minutes`, `natr_one`, `natr_window`), `src/wickfit/natr.rs`; store `/data/bars/m42/<SYM>.m42` | all features below are functions of these bars; the `natf` column of the fills file is the same NATR |
| a fills file in, a changed fills file out | `alpha-wickfit natf` (`src/wickfit/io.rs`: read fills, recompute a column, write the file, every other byte kept) | the gate is the same shape: fills file in, one filtered fills file per cell out |
| a causal gate that DROPS a fill, with its blocks | `src/wickwalk/coin.rs` (`CoinGate`, floors read at a decision second, `blocks.f64` kinds 1 pause / 2 bar / 3 refused coin-hours) | convention copied: a refused fill is dropped (its row leaves the walk); kind 4 = regime run added to the blocks format |
| block null (random coin-periods of the lever's own shape, thinned stored rows, one pattern per draw for all parts of a month) | `src/wickwalk/blocknull.rs`, 2 050 part-draws/s measured | control R2 (§ 6) |
| selection null (refuse n random fills of the base cell) | `src/wickwalk/selnull.rs` | control R1 (§ 6), per coin |
| per-coin tables in % of capital, drawdown at 1-s marks, equity | `alpha-wick agg` / `tables` / `equity`; capital per coin `kb/task/TK-1125/r7-capitals.csv` (62 coins, `cap` column of the fills files) | output (§ 7); the capital of the base is kept for every cell and draw (no moving denominator: turbo-critic record of the spec v2) |
| position unit (a trade = one position episode) | `src/wickwalk/position.rs` (`onepos`), `episodes.rs`; E0: `onepos` money = `ctrl-live` to the cent, 21 711 / 21 711 rows | positions counted per window stack from the `ctrl-live` rows (identity on 16 parts); `onepos` twin only as check E4 (`position.rs` has no gate path) |
| label decided by code, rule written first | `src/wickwalk/reading.rs`, `sizelabels.rs` | pattern for `regimelabels` (§ 8) |

Earlier notes on regimes (related, none is this test): card section «Coin mode: the coin's own trailing fill count as the switch» (a switch on the coin's own fill count, not a trend; raw count 1 of 15 rows holds, a shuffle of the column gives 0.76 by luck); pass 3 «in-state coin-days» (the trailing 60-min range ≥ 10 % state of the first idea, an arming state, not a cancel rule); bank rows H-258 (coin character from its own past → skip / size, TK-944, «не ясно»), H-251 (BTC / ETH regime filter on the breakout engine, «не работает»), H-146 (switch off when BTC trends down 24 h, «кандидат»), H-167 (regime at the touch, breakout, «dropped»), H-388 (take width by regime, SRC-002, new). **No bank row tests «no new wick entries while the coin trends» on this base**; new rows C1 – C8 are added at registration (not now: nothing is registered here).

## 2. The base, the unit, the action

* **Base** = the stored current base: `ctrl-live` walked as one position per coin with ONE exit order at the live centre (В-341 addendum, «Центр, как сейчас»), the two live entry bases (`r2` = W10s10 `r2:10:p15:a0.33@1`, `r3` = R0 gate cell `r3:0.33:0:1:0`) × 4 grid phases (0 / 250 / 500 / 750 ms) × 2 months = **16 parts**, 21 711 fills, 902 coin-parts (counts of `one-position/README.md`): month A = 14.10 – 13.11.2026 (11 987 fills), month B = 14.09 – 13.10.2026 (9 724 fills). Capital per coin = the stored one (max positions open at one instant over the parts × 500 $), the same for the base, every cell and every null draw.
* **Action.** While the regime holds at the print of a fill, that fill is refused: it is dropped from the fills file before the walk (the convention of the coin gate). An add to an open position is a new entry and is refused too. Open positions are managed exactly as now: the one exit order at the live centre, no time-out (В-333), no stop, no early exit because of the regime. The regime is never an exit rule.
* **Gate time (primary).** The order rests from the decision second and a cancel while the regime holds, re-placed when it ends, makes a fill allowed iff the regime is off at the instant of its print. So `g = t_in − LAT` (`t_in` = the entry print's time of the fills file, `LAT` = 4 ms, `wickwalk::run::LAT`), `m = floor((g − T0_MS) / 60 000)`, and ONLY minute bars with index ≤ `m − 1` are read (the bars completed before the minute of the print; the same convention as `natr[m]`). A one-second wick inside minute `m` is invisible to the filter by construction; a one-way move over several completed minutes is visible. The reading «at the decision second» (`w0 + sec × 1000`, the instant the A2 / NATR floors read) is check E5, not a second grid.
* **Unknown never refuses.** A feature that is NaN (missing bars, a window with a bad close, no threshold for the coin) leaves the fill in. For the two keep-set concepts (C7, C8) a fill is refused only when the coin's flat state is KNOWN to be false. Every cell prints its count of unknown fills.
* **Not counted here** (В-342): no exit or entry message counting, no Binance limit columns; no `--exit-msgs` in any walk of this spec.
* **Per coin** (В-331, В-334): every threshold is the coin's own (below); results are per coin. A per-coin choice of the cell (each coin picks its window and threshold from its earlier months, as the per-coin protocol does) is the step AFTER this titration, not part of it.

## 3. Causal inputs (one definition each; nothing is chosen by a result)

For a coin and a gate minute `m` (bars `≤ m − 1` only; `k` = minute index from `T0_MS`, bar `k` = [T0 + 60 000 k, +60 000)):

* `r_k = ln(c_k / c_{k−1})`; NaN if either close is missing or ≤ 0. `TR_k = max(h_k − l_k, |h_k − c_{k−1}|, |l_k − c_{k−1}|) / c_{k−1}`. `N_k` = `natr[k]` of `wickfit::natr` (mean TR of the 180 bars before bar `k`, a fraction of the price; NaN when fewer than 180 clean bars).
* **Move and path over `W` minutes:** `R_W(m) = ln(c_{m−1} / c_{m−1−W})`, `P_W(m) = Σ_{k=m−W}^{m−1} |r_k|`, **efficiency** `ER_W(m) = |R_W| / P_W` (0 = pure chop, 1 = straight line; NaN if `P_W = 0`).
* **Drift over volatility** (the coin's own unit): `Y_W(m) = |R_W(m)| / ( N_{m−W} · √W )`. The denominator is the NATR of the 180 bars BEFORE the window starts, so a burst inside the window does not inflate its own yardstick.
* **Higher timeframe:** hour `j` = minutes `60 j … 60 j + 59` (T0 is 00:00 UTC); close `C_j = c_{60 j + 59}`; the last completed hour at `m` is `J = floor(m / 60) − 1`. `RH_L = ln(C_J / C_{J−L})`, `u_j = ln(C_j / C_{j−1})`, `σ_H` = population sd of `u_j` for `j ∈ [J−L−335, J−L]` (336 hours ending where the window starts; needs ≥ 200 finite), `YH_L(m) = |RH_L| / ( σ_H · √L )`.
* **New-extreme run:** bar `k` is «up» if `c_k > max_{j ∈ [k−60 N, k−1]} h_j`, «down» if `c_k < min l_j` over the same range (`N` hours back). `X_N(m) = | #up − #down |` over `k ∈ [m−60, m−1]`.
* **Spike bar:** `TR_k ≥ 5 · N_k`. `S_W(m)` = the count of spike bars in `[m−W, m−1]`.
* **Per-coin threshold** `Q_f(q)`: the order statistic `⌈q · n⌉` of the sorted finite values of feature `f` over EVERY minute of the coin's fit period = the 60 days before the part's month starts (the feature at minute `k` reads bars `≤ k−1`); `n ≥ 20 000` finite minutes, else the coin has no threshold in that month and is never refused by that cell (count printed). No fill, no money and no result enters a threshold. Month A thresholds use 15.08 – 13.10, month B 15.07 – 13.09 (features only; month B's days inside month A's fit period leak no result).
* Fixed constants (not titrated, listed so the critic can attack them): LOOK 180, fit period 60 d, `n_min` 20 000, hour-sd window 336 h (min 200), run window 60 min, spike multiple 5, drift floor `Y ≥ 1` in C3.

## 4. The concepts (8) and their grids

The owner's list is an example, not a closed set: «ну я так для примера накидал». Column 2 is the word he used where he used one; the rest are ours. «хуенд» is read as a poor-quality, choppy trend (a drift with a jagged path): a reading, flagged for the critic.

| # | concept | skip while (causal formula, § 3) | grid (window × threshold) | cells |
|---|---|---|---|---|
| C1 | strong trend: «сильный тренд» | `Y_W ≥ Q_{Y_W}(q)` | `W` 30 / 60 / 120 / 240 min × `q` 0.90 / 0.95 / 0.98 | 12 |
| C2 | moderate trend: «умеренный» | `Q_{Y_W}(lo) ≤ Y_W < Q_{Y_W}(hi)` (the strong tail is NOT skipped) | `W` 60 / 120 / 240 × (lo, hi) = (0.70, 0.90) / (0.85, 0.95) | 6 |
| C3 | plain trend, any size, straight: «просто тренд» | `ER_W ≥ Q_{ER_W}(q)` AND `Y_W ≥ 1` | `W` 30 / 60 / 120 / 240 × `q` 0.70 / 0.85 / 0.95 | 12 |
| C4 | junk trend: «хуенд» (reading: big drift, jagged path) | `Y_W ≥ Q_{Y_W}(qy)` AND `ER_W ≤ Q_{ER_W}(qe)` | `W` 60 / 120 / 240 × (qy, qe) = (0.80, 0.50) / (0.80, 0.25) / (0.90, 0.50) / (0.90, 0.25) | 12 |
| C5 | higher-timeframe trend (hours to days): «какой то еще тренд» | `YH_L ≥ Q_{YH_L}(q)` | `L` 6 / 12 / 24 / 72 h × `q` 0.80 / 0.90 / 0.95 | 12 |
| C6 | new-extreme run (the coin keeps printing N-hour highs or lows one way) | `X_N ≥ k` | `N` 1 / 4 / 12 / 24 h × `k` 2 / 4 / 8 (no quantile: the coin's own extremes) | 12 |
| C7 | flat: «флет» (a KEEP set) | refuse unless flat, flat = `Y_W ≤ Q_{Y_W}(q)` AND `ER_W ≤ Q_{ER_W}(q)` | `W` 60 / 120 / 240 × `q` 0.30 / 0.50 | 6 |
| C8 | flat that gives spikes: «если идёт ровно и даёт пики это наше» (the KEEP set the owner wants) | refuse unless flat (as C7) AND `S_W ≥ s` | `W` 120 / 240 × `q` 0.50 / 0.70 × `s` 1 / 3 | 8 |

Notes. (a) C7 and C8 test what the owner says is ours by keeping only it and cancelling the rest; their skip share is large by construction and is printed. (b) `Y` and `ER` are close to collinear when volatility is steady inside a window, so C4's joint tail can be nearly empty: an empty cell (0 refused fills in ≥ 4 of 8 parts) stays in the trial count and is not read. (c) A market-wide trend (BTC drift applied to every coin) is NOT in this set: it is not per coin; H-146 / H-251 exist; it is the cheapest next concept (the same formula on the BTCUSDT bars). (d) Not direction-aware: all cells are `|·|`. The tables split every refused fill into with-trend / against-trend (the sign of `R_W` against the fill's side `sd`) as a count and a net %, descriptive, no new trial; a direction-aware cell is the follow-up if against-trend fills carry the effect.

## 5. Trials and multiple testing

* **T = 80 cells** (12 + 6 + 12 + 12 + 12 + 12 + 6 + 8), each walked on 16 parts. Neighbouring cells and the cells of C1 / C3 / C4 share features, so the cells are strongly dependent: the effective number of independent tests is below 80, and the grid-wide bar below treats them as independent (the max of dependent draws is smaller than of independent ones, so this bar is on the strict side).
* **Handling, all four fixed before the run:** (1) two controls per cell (§ 6); (2) the BEST-OF-80 bar: for every cell `c` and draw `d` the statistic `z_c(d) = (m̃_c(d) − mean_c) / sd_c` with `m̃_c` = the pooled money change summed over the 16 parts (§ 8) and `mean_c`, `sd_c` of the cell's own R2 draws; the bar = the 95th percentile over draws of `max_c z_c(d)`; a cell passes the grid-wide bar when its observed `z_c` exceeds it; (3) both months must agree in sign; (4) a titration reading: a cell counts only if a grid neighbour (the next window or the next threshold of the same concept) is not contrary, else the label carries «isolated».
* **No holdout exists in the stored data.** Months A and B are the last two stored months and both are seen; the collectors stopped (tape ends 13.11.2026). A conditional step 3 (§ 12) re-reads the registered best cells on months 14.07 – 13.08 and 14.08 – 13.09 if the per-coin run's fills and caches for them exist on srv (named in the per-coin section of the card; not verified here) and the critic accepts the use. Until then the result is a direction on seen data.

## 6. Controls

* **Base unchanged (B).** The base re-walked from its stored fills with the gate off equals the stored rows and `m.f64` bit for bit on all 16 parts (E0 below).
* **R1: random skip at the same rate per coin** (the brief): for every part and coin the cell refuses `n_c` fills; the control refuses `n_c` fills drawn uniformly without replacement from the same coin-part's stored rows (seeded by draw, coin, part), 500 draws.
* **R2: random blocks of the same shape** (ours): the regime runs the cell fired on (blocks kind 4: a maximal run of consecutive regime minutes that contains ≥ 1 refused print; start, length) are re-placed at uniform random starts in the coin's ACTIVE time of the part, wrapping at the month's end; the fills of the base that enter inside a re-placed block are refused; one pattern per draw for all parts of the month (the `blocknull` rule), 500 draws. Why R2 as well: a regime is persistent in time and losses cluster in time, so a fill-by-fill random skip has a variance a clustered rule does not share; R1 alone would let any clustered rule beat it. **The bar of a cell is the larger of the two p95**; both are printed.
* Both controls thin the STORED rows (`blocknull` convention); the cell re-walks. E3 counts how far a re-walk of a thinned file differs from the thinned stored rows (expected 0 under `ctrl-live`).

## 7. Output (per coin, in % of the coin's capital, dollars last; no bare average)

For every cell, month and coin: `trades` (positions), net %, gross profit % / gross loss %, max drawdown % (realised and at 1-s marks), Sharpe (daily returns of the coin's equity), best / worst position %, max losses in a row, win rate %, MFE / MAE % (median and worst), then **against the base**: Δ net (pp of the coin's capital), Δ max drawdown (pp), the refused share of the coin's fills, the net % of the REFUSED fills (what the filter gave up or avoided), with-trend / against-trend counts and net of the refused fills, the unknown count, and `$` last. Per part: the same for the part's coin set with the counts below. Files `kb/task/TK-1125/trend-filter/run/`: `by-coin-<cell>-<month>.csv`, `by-part.csv`, `labels.csv`, `curves.md` (per concept: the skip share and Δ against the threshold at each window, the titration curve), README.

**Counts, never a bare average.** The 8 parts of a month are 2 bases × 4 grid phases of the same fills: a consistency check, not 8 samples. The sample is the coin × month. Every summary line carries: the parts passing (of 8), the coins that rise / fall / are mixed / are untouched, the refused-fill count, and the unknown count.

## 8. Reading rule (written now; a label, no closure; decided by code `regimelabels`)

Per cell `c`, month `M` (8 parts `p`, coins with ≥ 1 refused fill in the part):

* `m_p` = Σ over coins of (kept net $ − base net $) ÷ Σ of the coins' capitals × 100 (pp of capital, pooled; printed only beside its counts). `bar_p` = max(R1 p95, R2 p95) of `m` at that part. `a_M` = parts with `m_p > bar_p`.
* `dd_p` = the worst coin's MTM max drawdown ex-UAIUSDT (% of its capital). `b_M` = parts with `dd_p` < the base's AND < the R2 p5 of the same statistic.
* A coin **rises** in month `M` if Δ net ≥ +1 pp in ≥ 6 of the 8 parts, **falls** if ≤ −1 pp in ≥ 6 of 8, else mixed. `r_M`, `f_M` = the counts; exact two-sided sign p on (`r_M`, `f_M`) when `r_M + f_M ≥ 8`, else «too few coins».
* **Month tier.** `H2` = `a_M ≥ 6` AND `b_M ≥ 6` AND `r_M ≥ 2 f_M` with sign p ≤ 0.05. `H1` = (`a_M ≥ 6` OR `b_M ≥ 6`) AND `r_M > f_M`. `C` = `m_p` below the R2 p5 in ≥ 6 of 8 parts (the cell hurts beyond chance). Else `H0`.
* **Cell label.** `T3` = `H2` in both months. `T2` = `H2` in one month, `H1` or `H0` in the other. `T1` = `H1` in either month, no `H2`. `T0` = `H0` in both. `TX` = `H2` or `H1` in one month and `C` in the other. Suffix «isolated» when no grid neighbour is `T1` or better; suffix «grid-wide» when `z_c` passes the best-of-80 bar (§ 5); suffix «empty» for a cell with 0 refused fills in ≥ 4 of 8 parts of a month (not read).
* The coordinator states no verdict from these labels: they go to the critic first («моё рассуждение, не вердикт»).

## 9. Checks before any label is read (each prints pass / fail with the counts)

* **E0** base re-walked with the gate off = stored: `rows.f64`, `m.f64`, `cells.txt` equal, 16 / 16 parts.
* **E1** causality cut: for every fill of two parts and every cell, the regime recomputed with the store truncated to bars `≤ m − 1` (all later bars set to NaN) equals the full-store regime; thresholds recomputed from a store cut at the month start equal the run's. Expected 0 differences.
* **E2** mechanism: the existing `floor_natf` lever cell walked by the walker's gate equals the same fills dropped at file level by `natf < floor` and walked plain: rows bit-equal, 8 / 8 parts of one month.
* **E3** control mechanics: 3 random-skip draws per part re-walked equal the thinned stored rows' money to the cent on every coin-part (count the coin-parts that differ).
* **E4** unit: the best cell of each concept (≤ 8), gated fills walked as `ctrl-live` and as its `onepos` twin: money equal to the cent on 16 / 16 parts.
* **E5** decision-second reading (`w0 + sec × 1000`) against the print reading: for the same ≤ 8 cells, the count of fills whose verdict differs, and the labels under both.
* **E6** every cell's refused share by coin and part; empty cells and cells that refuse > 80 % of fills are flagged, not hidden.
* **E7** C8: the share of fills with `S_W ≥ s`, to see that «spikes in the window» is not true of every armed fill (the arming itself needs a recent wick).

## 10. Rust to add (names only; not written; rule В-339, Python is glue)

* `src/wickfit/regime.rs` (+ `regime_tests.rs`): cell parse, the features of § 3 from `Minutes` by prefix sums (`R`, `P`, `r²` free), per-coin thresholds from the fit period, the verdict at a print, the regime runs for kind-4 blocks; CLI `alpha-wickfit regime --fills F.tsv --cells REGIME_CELLS.tsv --m42 DIR --month FIRST:LAST --out DIR [--threads N]` → per cell `fills-<cell>.tsv`, `gate-<cell>.csv` (per coin: fills, refused, unknown, with / against trend), `blocks-<cell>.f64` (kind 4). Tests: E1 on a synthetic store, the formulas on hand-computed bars.
* `src/wickwalk/blocknull.rs`: read kind-4 blocks from the regime output; add `--pattern block|scatter` (R2 and R1; R1 = thin `n_c` random rows per coin-part).
* `src/wickwalk/regimelabels.rs`: the tier and the label of § 8 by code, `alpha-wick regimelabels`; the best-of-80 bar from the draws.
* Glue only: `tools/p42/tk1125/run_trend_filter.sh` (stages gate / walk / null / labels / tables), one `systemd-run` unit under `flock /data/p42-engine.lock`, `MemoryMax 40G`.

## 11. Cost (a pass over 15 min: what exists § 1, what is new § 10, the cost here)

Walk speed, measured: **808 cell-walks in 669.2 s = 1.207 cell-walks/s** (per-coin run, srv; the coin-levers run gave 1.23); `blocknull` 2 050 part-draws/s (12 cells × 8 parts × 1 000 draws in 46.8 s, 3 threads) and 881 part-draws/s (synthetic blocks, PS-1420 timing); `onepos` walks with position marks 99.3 s for 32 cell-walks = 3.1 s each.

| stage | count | wall | label |
|---|---|---|---|
| gate (features, thresholds, 80 filtered fills files) | 80 cells × 16 parts | ≤ 2 min; not measured, the module is not written, the first run prints it | модель |
| walks of the cells in `ctrl-live` | 80 × 16 = 1 280, plus E0 16, plus E3 48 = **1 344 cell-walks** | 1 344 / 1.207 = 1 113 s = **18.6 min** | измерено rate × count |
| E4 `onepos` twins | ≤ 8 cells × 16 parts = 128 cell-walks | 128 × 3.1 s = 397 s = 6.6 min (upper bound) | измерено rate × count |
| nulls R1 + R2 | 2 patterns × 80 cells × 16 parts × 500 draws = **1 280 000 part-draws** | at 2 050/s 624 s = **10.4 min**; at 881/s 1 453 s = **24.2 min** | модель (two measured speeds) |
| **all** | | **≈ 38 – 51 min** on srv, one unit, engine lock | модель |

First numbers come early: the gate and the walks (≈ 21 min) give every per-coin table and skip share before any null runs. No cell is dropped before the nulls (the best-of-80 bar needs all 80). The owner's PC runs nothing (heavy compute on srv, В-103).

## 12. Weaknesses named before the critic reads (what could make a label wrong)

1. **A refused rung is not re-armed.** The fills file is what the entry engine produced assuming every fill happened (one order per price across windows, the engine's own re-arm rules). A real cancel leaves the rung available when the regime ends, so a real run could fill the same rung again later, which this file-level drop cannot add. The cells UNDER-count the filtered strategy's trades (the same convention as the coin gate's dropped fills). Size of the effect: not counted.
2. **Volatility proxy.** High `Y` and high NATR go together with where the wicks are; the filter may remove the best coins' fills. R1 and R2 keep each coin's refused count, so the coin mix is controlled, but the per-coin tables are the place to see it.
3. **Thresholds are unconditional** (every minute of the coin), fills sit in fast minutes, so the refused share of fills is far above `1 − q`; printed per cell, not assumed.
4. **Seen data both months; no holdout** (§ 5). The grid-wide bar and the sign agreement are the only protection against the best-of-80.
5. **The 8 parts are not 8 samples** (§ 7); the coin count is the sample, and it is about 56 coins a part.
6. **Gate time.** The print reading (primary) lets a fill through if the regime ended between the decision and the print; the decision reading refuses more. E5 shows the difference; no second grid.
7. **C4 may be empty** (collinearity); C6 with `N = 1 h`, `k = 2` may refuse most fills (E6 flags).
8. **No direction in the cells** (§ 4 d) and **no market-wide trend** (§ 4 c).

Questions for the critic (the new items, in order): (1) the print-time gate and the file-level drop against the walker's gate (E2); (2) per-coin quantile thresholds from the 60 days before the month: any leak, any place a fit minute sees a later bar; (3) the best-of-80 bar with independent draws (strict side) and the studentised `z`; (4) R2's regime-run blocks re-placed in the coin's active time; (5) the two-month, 16-part reading rule and the 6-of-8 / 1 pp / 2:1 cut-offs; (6) the reading of «хуенд» (C4) and whether C2's band without the tail is a rule anyone would run; (7) the flat KEEP sets C7 / C8: are `Y`, `ER` low and `S_W` the owner's «ровно и даёт пики».

## 13. Next

1. The critic reads this spec and the eight concepts (record `docs/research/reviews/tk1125-critic-<date>-trend-filter-spec.md`, Scope vs owner words and Speed first included).
2. Amend the text, register: Chronicle `psec add --prereg` (the protocol of this file), one hypothesis row per concept C1 – C8 (`chron.py hyp add`), then the module of § 10, tests E1 / E2 in `regime_tests.rs`, build and `vps-check` on srv.
3. Run on srv: gate → walks → E0 – E4 → nulls → `regimelabels` → tables → README; then the critic on the result, then a conditional step on months 14.07 – 13.08 and 14.08 – 13.09 for the registered best cell of each concept (≈ 8 cells × 16 parts = 128 cell-walks ≈ 106 s at 1.207/s, модель) if the critic accepts that use.
4. After the labels: the owner's direction questions only (money, direction, risk): a direction-aware cell, a market-wide (BTC) trend concept, a per-coin choice of the cell by the per-coin protocol.
