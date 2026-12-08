# TK-965 market labels and market models: sanity (amendment 8 / PS-1258 §1–§2, §9)

Code: `src/pump/mlabel.rs` (labels, `alpha pump mlabels`), `tools/pump/tk965_mfit.py` (19 quantile LightGBM models + 19 placebo twins),
`tools/pump/tk965_msanity.py` (this table). Binary on srv `/data/tk965/alpha-ml1` (md5 `18398b890784969f2b5cb54f54f07cf9`, built from
`d026791bf`, `LADDER_USD` = 9000). Python on srv: `/data/tk965/venv/bin/python` (lightgbm 4.7.0), code copy `/data/tk965/mcode/`.

## Layouts (little-endian)

- `mlabels.bin` (`pump mlabels` also writes `decisions.bin`): `MLB1`, u32 0, u64 n_dec, u64 n_labels (= 11), then `close` i64[11][n] (ns,
  i64::MAX = censored), `val` f32[11][n] (sigma5 units, NaN = censored), `flags` u8[n] (bit 0: p0 = last trade because the book was
  unverified, bit 1: no trade before the next decision, bit 2: no price). Label order: U_5m, D_5m, U_60m, D_60m, U_nd, D_nd, R_5m,
  R_60m, S_1, S_2, S_4. Header 24 bytes, so every block is aligned to its element size.
- `mpreds.bin`, `mpreds_placebo.bin`: f32 [n_dec][19] row-major, no header, NaN = no fit before t. Column order: U_5m, D_5m, U_60m, D_60m
  (each q 0.1, 0.5, 0.9), U_nd q50, U_nd q90, D_nd q50, D_nd q90, S_1 q50, S_2 q50, S_4 q50. Sidecar `mpreds.json` (names, q, params, fit
  counts, fit seconds per model and twin), `mfits.csv` (one row per scheduled fit: T, rows, predicted decision range, seconds).

## Definitions as implemented (where the text left a choice)

- p0 = mid of the exact book at t (ladder after the last book message with exchange time <= t; the first ask and first bid level); the
  last trade price before t when the book is unverified or one-sided. sigma = max(sigma5, 20 bps), NaN sigma5 -> 20 bps (the same floor
  as the old R). Prices in the ladder are f32 e8: relative error 6e-8, far below a basis point.
- Windows are (t, t + h] on trade prints (a trade at exactly t is not in); U and D are not clamped at 0 (a window whose prints all sit
  below the mid gives a small negative U). No print in (t, t_next] gives U_nd = D_nd = 0 and flag bit 1 (smoke 0, FIGHT 46 decisions).
- Swing S_k: the direction is the side that first moves k * sigma * p0 away from p0; its running extreme is followed until the price
  reverses by k * sigma * p0 from it; label = (extreme / p0 - 1) / sigma, close = the reversal print, so |S_k| >= k always. The literal
  symmetric reading ("either side's running extreme, reversed by k sigma") returns 0 for every clean breakout (the running extreme of the
  other side is p0 itself); the chosen reading is the zig-zag from p0 with threshold k sigma.
- Censored: a label whose close is after the horizon (W end, or the last trade) is NaN with close i64::MAX; a swing not started or not
  reversed by the horizon likewise. `mlabel::usable(close, T)` = close < T; the fit asserts it for every row of every fit set.
- Exact at trade level: whole seconds inside a window or swing path come from the per-second sparse tables, the partial seconds at both
  edges and the second of any possible swing trigger are scanned print by print. Unit tests (`src/pump/tests.rs`, `test pump` green on srv,
  clippy and fmt clean): hand-made swing path up / down / censored, edge-second extremes (maximum right after t, minimum right before the
  close, print exactly at the close inside, print one nanosecond later outside), 360 random decisions on 6 random markets equal to a
  print-by-print reference for all 11 labels, random ranges equal to a scan, close after the horizon unusable, noise after the close
  time changes no label (every label of 40 random decisions, all prints after its close replaced), file layout.

## Fit scheme as implemented

- Per model: first fit when 200 labels have closed, refit at >= 200 newly closed AND >= 30 min of clock since the last fit; every fit =
  all rows with close < T_r from scratch, 150 trees, weight 1 (asserted: close < T_r and decision time < T_r). A decision is predicted by the
  latest fit with T_r < t (asserted). Bins: every fit set on its own rows. The convention of `tk965_fit.py` (bin edges of the first fit set,
  i.e. of the first 200 closed rows, reused through a reference Dataset; `--first-bins`) was NOT used for the FIGHT fit: on FIGHT the first 200
  closed rows span the first 170 min and have a constant value in features 29 (liquidations 1 min), 31 (liquidations 5 min) and 35 (funding rate)
  (S models: 28, 29, 31), which LightGBM then treats as trivial for the whole run, so those features could never be used by any model. Deviation from
  the brief ("reuse the bin edges if exact": the first-set bins are not the bins of a scratch fit). A first FIGHT fit with first-set bins was
  stopped at 20 % and discarded (`/data/tk965/mfit-firstbins-aborted/`). Tests (`test_tk965_mfit.py`, 6 tests, srv): with `--first-bins` the
  subset path gives predictions identical (`array_equal`) to a fresh `Dataset(X[rows], reference=first)` per fit; for both bin modes the
  predictions up to a cut are identical when everything after the cut (features, labels) is replaced.
- Placebo twin: same schedule and rows, labels permuted inside the fit set, `default_rng([965, model, fit])`.
- Parallel: 7 processes over 38 jobs (model x twin), longest first, one result file per job in `parts/` (`--resume`). Finite asserts: from
  the first fit on every decision has a finite prediction, none before.

## Smoke (29.11 16:00–20:00, 4,901 decisions)

Labels 0.2 s after a 41 s pass; all 19 models x 2 twins: 268 trained fits, **24 s wall with first-set bins, 33 s with own bins** (7 processes, srv
load 10–24, CPUWeight 1000), 0.55 s per fit on average, s = 0.20 + 1.34e-4 * rows (single thread, loaded box, first-set bins). The tables below are
the default (own bins) fit, run later with 2 processes at low weight beside the FIGHT fit (so its seconds per fit are not representative);
first-set-bin results are in `/data/tk965/smoke/m_firstbins/`. Tables from `tk965_msanity.py /data/tk965/smoke/m`:

Decisions 4901; first 1795968000036000001 last 1795982397031000001 (ns); flags: p0 from last trade 0, no trade before the next decision 0, no price 0.

#### Labels (sigma5 units)

| label | n | censored | censored % | p5 | p50 | p95 | mean | min | max | close checks |
|---|---|---|---|---|---|---|---|---|---|---|
| U_5m | 4901 | 34 | 0.7 | 0.08 | 0.76 | 3.63 | 1.129 | -0.23 | 10.81 | close > t; close = t + 5 min |
| D_5m | 4901 | 34 | 0.7 | 0.05 | 0.49 | 1.53 | 0.611 | -0.12 | 3.72 | close > t; close = t + 5 min |
| U_60m | 4901 | 935 | 19.1 | 0.61 | 3.57 | 28.49 | 7.239 | 0.00 | 78.35 | close > t; close = t + 60 min |
| D_60m | 4901 | 935 | 19.1 | 0.09 | 0.86 | 2.54 | 0.994 | -0.12 | 4.78 | close > t; close = t + 60 min |
| U_nd | 4901 | 1 | 0.0 | -0.02 | 0.05 | 0.24 | 0.072 | -0.36 | 1.34 | close > t; close = t_next |
| D_nd | 4901 | 1 | 0.0 | -0.02 | 0.04 | 0.23 | 0.069 | -0.18 | 1.02 | close > t; close = t_next |
| R_5m | 4901 | 34 | 0.7 | -1.11 | 0.14 | 2.70 | 0.367 | -3.17 | 7.27 | close > t; close = t + 5 min |
| R_60m | 4901 | 935 | 19.1 | -0.55 | 1.25 | 22.20 | 4.939 | -3.01 | 72.40 | close > t; close = t + 60 min |
| S_1 | 4901 | 143 | 2.9 | -2.10 | 1.21 | 4.09 | 0.896 | -3.72 | 7.62 | close > t; min |S| 1.00 >= 1; up 3196 / down 1562 |
| S_2 | 4901 | 813 | 16.6 | -3.46 | 3.07 | 8.18 | 2.966 | -4.82 | 10.83 | close > t; min |S| 2.00 >= 2; up 3348 / down 740 |
| S_4 | 4901 | 3203 | 65.4 | 4.19 | 8.99 | 19.72 | 9.379 | -4.78 | 25.15 | close > t; min |S| 4.00 >= 4; up 1684 / down 14 |

#### Market models (quantile LightGBM; coverage = share of realised labels <= prediction, target = q)

| model | fits | s / fit (real) | s / fit (placebo) | predicted n | coverage | cov 1st half | cov 2nd half | placebo coverage | pinball real / placebo |
|---|---|---|---|---|---|---|---|---|---|
| U_5m_q10 (q 0.1) | 8 | 1.485 | 2.151 | 4614 | 0.290 | 0.160 | 0.419 | 0.190 | 1.846 |
| U_5m_q50 (q 0.5) | 8 | 1.913 | 1.921 | 4614 | 0.510 | 0.310 | 0.709 | 0.661 | 1.438 |
| U_5m_q90 (q 0.9) | 8 | 1.567 | 1.828 | 4614 | 0.860 | 0.801 | 0.920 | 0.971 | 0.829 |
| D_5m_q10 (q 0.1) | 8 | 1.904 | 1.859 | 4614 | 0.422 | 0.522 | 0.323 | 0.190 | 2.433 |
| D_5m_q50 (q 0.5) | 8 | 1.786 | 1.999 | 4614 | 0.678 | 0.756 | 0.600 | 0.529 | 1.066 |
| D_5m_q90 (q 0.9) | 8 | 2.111 | 2.549 | 4614 | 0.811 | 0.863 | 0.759 | 0.870 | 1.028 |
| U_60m_q10 (q 0.1) | 6 | 1.48 | 2.493 | 1703 | 0.804 | 1.000 | 0.609 | 0.732 | 1.491 |
| U_60m_q50 (q 0.5) | 6 | 1.477 | 1.611 | 1703 | 1.000 | 1.000 | 1.000 | 0.964 | 0.927 |
| U_60m_q90 (q 0.9) | 6 | 1.152 | 1.667 | 1703 | 1.000 | 1.000 | 1.000 | 1.000 | 0.833 |
| D_60m_q10 (q 0.1) | 6 | 1.466 | 1.238 | 1703 | 0.334 | 0.652 | 0.015 | 0.058 | 1.634 |
| D_60m_q50 (q 0.5) | 6 | 1.827 | 1.329 | 1703 | 0.440 | 0.806 | 0.074 | 0.557 | 0.699 |
| D_60m_q90 (q 0.9) | 6 | 1.214 | 1.202 | 1703 | 0.584 | 0.981 | 0.187 | 0.690 | 0.965 |
| U_nd_q50 (q 0.5) | 8 | 3.291 | 2.137 | 4699 | 0.561 | 0.566 | 0.556 | 0.595 | 0.889 |
| U_nd_q90 (q 0.9) | 8 | 2.895 | 2.57 | 4699 | 0.915 | 0.931 | 0.899 | 0.898 | 0.845 |
| D_nd_q50 (q 0.5) | 8 | 2.549 | 1.974 | 4699 | 0.608 | 0.685 | 0.530 | 0.517 | 1.009 |
| D_nd_q90 (q 0.9) | 8 | 2.109 | 2.246 | 4699 | 0.895 | 0.925 | 0.866 | 0.895 | 0.787 |
| S_1_q50 (q 0.5) | 8 | 2.045 | 1.744 | 4494 | 0.591 | 0.557 | 0.624 | 0.653 | 1.031 |
| S_2_q50 (q 0.5) | 5 | 1.61 | 1.353 | 3628 | 0.639 | 0.462 | 0.817 | 0.722 | 0.945 |
| S_4_q50 (q 0.5) | 5 | 1.125 | 1.074 | 560 | 1.000 | 1.000 | 1.000 | 1.000 | 0.863 |

Quantile crossings U_5m (q10 > q50 or q50 > q90): 7.9 % of 4648 decisions.

Quantile crossings D_5m (q10 > q50 or q50 > q90): 5.0 % of 4648 decisions.

Quantile crossings U_60m (q10 > q50 or q50 > q90): 29.0 % of 2638 decisions.

Quantile crossings D_60m (q10 > q50 or q50 > q90): 11.5 % of 2638 decisions.

Quantile crossings U_nd (q50 > q90): 0.0 % of 4700 decisions.

Quantile crossings D_nd (q50 > q90): 0.3 % of 4700 decisions.

Finite check: every model has finite predictions from its first fit on and none before (asserted at write time in tk965_mfit.py).

Reading (not a verdict): the slice is one 4-hour ramp, so the models extrapolate from the first hour; the coverage of the 60-min models drifts
strongly between the halves, and the fits have up to 4.8k rows and 47 features. A/B of the bin convention on this slice, real pinball loss / placebo
pinball loss over the 19 models: first-set bins — real below placebo in 7 of 19, mean log ratio +0.19, median ratio 1.08; own bins — 10 of 19,
+0.07, median 0.97.

## FIGHT (28.11 22:00 – 03.12 08:00, 90,781 decisions, pass cache `/data/tk965/stream/pass-5b479579805044c0.bin`, 9.7 GB)

Pass 237 s (cold, 997.7 M ladder entries), labels 6.2 s, `/data/tk965/mfit/{decisions,mlabels}.bin`. Label table
(`tk965_msanity.py /data/tk965/mfit`; the model table is appended by the same command after the fit):

Labels (sigma5 units)

| label | n | censored | censored % | p5 | p50 | p95 | mean | min | max | close checks |
|---|---|---|---|---|---|---|---|---|---|---|
| U_5m | 90781 | 18 | 0.0 | 0.06 | 0.70 | 2.84 | 0.993 | -0.82 | 14.39 | close > t; close = t + 5 min |
| D_5m | 90781 | 18 | 0.0 | 0.06 | 0.62 | 2.28 | 0.822 | -1.00 | 7.32 | close > t; close = t + 5 min |
| U_60m | 90781 | 362 | 0.4 | 0.37 | 2.61 | 11.24 | 3.773 | -0.82 | 78.35 | close > t; close = t + 60 min |
| D_60m | 90781 | 362 | 0.4 | 0.17 | 1.95 | 5.62 | 2.277 | -0.51 | 13.06 | close > t; close = t + 60 min |
| U_nd | 90781 | 1 | 0.0 | -0.01 | 0.05 | 0.27 | 0.079 | -1.10 | 5.79 | close > t; close = t_next |
| D_nd | 90781 | 1 | 0.0 | -0.01 | 0.05 | 0.26 | 0.077 | -1.00 | 5.12 | close > t; close = t_next |
| R_5m | 90781 | 18 | 0.0 | -1.53 | 0.01 | 1.81 | 0.079 | -6.37 | 12.30 | close > t; close = t + 5 min |
| R_60m | 90781 | 362 | 0.4 | -3.46 | 0.59 | 8.00 | 1.202 | -11.24 | 72.40 | close > t; close = t + 60 min |
| S_1 | 90781 | 48 | 0.1 | -2.76 | 1.15 | 3.14 | 0.353 | -6.60 | 7.62 | close > t; min |S| 1.00 >= 1; up 52882 / down 37851 |
| S_2 | 90781 | 189 | 0.2 | -4.52 | 2.27 | 7.55 | 0.984 | -8.64 | 14.87 | close > t; min |S| 2.00 >= 2; up 51779 / down 38813 |
| S_4 | 90781 | 1575 | 1.7 | -9.75 | 5.29 | 14.33 | 3.208 | -15.46 | 25.15 | close > t; min |S| 4.00 >= 4; up 57386 / down 31820 |

Fit unit `tk965-mfit` (CPUQuota 700 %, CPUWeight 1000, MemoryMax 40G; own bins): 38 jobs, about 6,300 scheduled fits (170–172 per model for
the 5 m / 60 m / nd / S_1 models, 150 for S_2, 105 for S_4), total fit work 2.98e8 rows; progress lines in `/data/tk965/mfit/mfit.log`
(5 % steps, ETA by the share of fitted rows); outputs in `/data/tk965/mfit/` (`mpreds.bin`, `mpreds_placebo.bin`, `mpreds.json`, `mfits.csv`).
Result: the 19 models + 19 placebo twins finished in **3,511 s** wall (17:26 UTC; 5 % of the work after 261 s, 10 % after 455 s with ETA 4,085 s, so the
ETA was 29 % high (4,540 s predicted, 3,511 s actual)), `exit 0`, finite / count asserts passed. Seconds per fit 2.9–4.8 s (up to 90k rows, one thread each, loaded box). The first
fit run with first-set bins had reached 10 % after 280 s and was discarded. Model table (`tk965_msanity.py /data/tk965/mfit`; coverage = share of
the realised labels <= the prediction over all decisions the model predicted, target = q; halves = first / second half of those decisions):

| model | fits | s / fit (real) | s / fit (placebo) | predicted n | coverage | cov 1st half | cov 2nd half | placebo coverage | pinball real / placebo |
|---|---|---|---|---|---|---|---|---|---|
| U_5m_q10 (q 0.1) | 172 | 4.585 | 4.187 | 90558 | 0.176 | 0.200 | 0.152 | 0.113 | 1.126 |
| U_5m_q50 (q 0.5) | 172 | 4.774 | 4.487 | 90558 | 0.571 | 0.591 | 0.551 | 0.516 | 1.120 |
| U_5m_q90 (q 0.9) | 172 | 4.645 | 4.235 | 90558 | 0.852 | 0.839 | 0.865 | 0.915 | 1.077 |
| D_5m_q10 (q 0.1) | 172 | 4.55 | 3.481 | 90558 | 0.195 | 0.250 | 0.141 | 0.103 | 1.240 |
| D_5m_q50 (q 0.5) | 172 | 4.009 | 3.461 | 90558 | 0.580 | 0.619 | 0.542 | 0.483 | 1.080 |
| D_5m_q90 (q 0.9) | 172 | 3.742 | 3.332 | 90558 | 0.848 | 0.837 | 0.860 | 0.889 | 1.043 |
| U_60m_q10 (q 0.1) | 170 | 3.723 | 3.162 | 90159 | 0.253 | 0.298 | 0.208 | 0.125 | 1.414 |
| U_60m_q50 (q 0.5) | 170 | 3.995 | 3.349 | 90159 | 0.620 | 0.613 | 0.627 | 0.540 | 1.307 |
| U_60m_q90 (q 0.9) | 170 | 3.604 | 3.108 | 90159 | 0.786 | 0.807 | 0.765 | 0.895 | 1.205 |
| D_60m_q10 (q 0.1) | 170 | 3.645 | 2.994 | 90159 | 0.333 | 0.445 | 0.220 | 0.099 | 1.840 |
| D_60m_q50 (q 0.5) | 170 | 3.765 | 3.144 | 90159 | 0.587 | 0.591 | 0.582 | 0.440 | 1.155 |
| D_60m_q90 (q 0.9) | 170 | 3.725 | 3.057 | 90159 | 0.770 | 0.728 | 0.812 | 0.873 | 1.238 |
| U_nd_q50 (q 0.5) | 172 | 4.349 | 3.463 | 90579 | 0.528 | 0.539 | 0.517 | 0.530 | 0.887 |
| U_nd_q90 (q 0.9) | 172 | 4.065 | 3.19 | 90579 | 0.908 | 0.906 | 0.909 | 0.914 | 0.746 |
| D_nd_q50 (q 0.5) | 172 | 4.265 | 3.333 | 90579 | 0.523 | 0.527 | 0.519 | 0.522 | 0.893 |
| D_nd_q90 (q 0.9) | 172 | 4.05 | 3.246 | 90579 | 0.907 | 0.902 | 0.911 | 0.910 | 0.732 |
| S_1_q50 (q 0.5) | 171 | 3.872 | 3.476 | 90522 | 0.467 | 0.455 | 0.480 | 0.510 | 1.073 |
| S_2_q50 (q 0.5) | 150 | 3.769 | 3.061 | 90309 | 0.502 | 0.472 | 0.532 | 0.545 | 1.058 |
| S_4_q50 (q 0.5) | 105 | 3.5 | 2.88 | 88554 | 0.456 | 0.547 | 0.365 | 0.536 | 1.025 |

Quantile crossings U_5m (q10 > q50 or q50 > q90): 1.8 % of 90576 decisions.

Quantile crossings D_5m (q10 > q50 or q50 > q90): 1.6 % of 90576 decisions.

Quantile crossings U_60m (q10 > q50 or q50 > q90): 4.8 % of 90521 decisions.

Quantile crossings D_60m (q10 > q50 or q50 > q90): 8.6 % of 90521 decisions.

Quantile crossings U_nd (q50 > q90): 0.0 % of 90580 decisions.

Quantile crossings D_nd (q50 > q90): 0.0 % of 90580 decisions.

Reading (numbers, not a verdict): on FIGHT the real model has a LOWER pinball loss than its placebo twin only for U_nd, D_nd (ratios 0.73–0.89, 4 of 19);
for the other 15 the real pinball is above the placebo's (1.03–1.84, the worst: D_60m_q10 1.84, U_60m_q10 1.41, D_5m_q10 1.24, D_60m_q90 1.24).
The q10 models are too high (coverage 0.18–0.33 against 0.1, the placebo 0.10–0.13) and the q90 60-min models too low (0.77–0.79 against 0.9). So the
conditional models of the 5 min / 60 min extremes and swings carry no out-of-sample skill over the marginal quantile of the closed history on this pump
by pinball loss, at the fixed hyper-parameters; the short-range (next-decision) range models do.

## R_60m q0.5 (amendment 9 §6, PS-1259: greedy-median only, not a policy input)

`tk965_mfit.py /data/tk965/mfit --extra R_60m:0.5 --tag r60 --procs 2` (unit `tk965-mfit-r60`, own bins, same schedule and parameters; the real
twin is bit-identical to the same model inside a 19-run, checked on smoke with U_60m_q50): 170 fits of 170, real 638 s, placebo 536 s wall
(2 processes in parallel, 3.7 s / 3.1 s per fit), 18:27 UTC. Files `/data/tk965/mfit/mpreds_r60.bin`, `mpreds_r60_placebo.bin` (raw f32
[90,781][1], NaN before the first fit), `mpreds_r60.json`, `mfits_r60.csv`; `mpreds.bin` / `mpreds_placebo.bin` unchanged (md5 checked).
Table from `tk965_msanity.py /data/tk965/mfit r60`:

| model | fits | s / fit (real) | s / fit (placebo) | predicted n | coverage | cov 1st half | cov 2nd half | placebo coverage | pinball real / placebo |
|---|---|---|---|---|---|---|---|---|---|
| R_60m_q50 (q 0.5) | 170 | 3.747 | 3.141 | 90159 | 0.524 | 0.520 | 0.529 | 0.558 | 1.190 |

Coverage on the next interval 0.524 (halves 0.520 / 0.529; placebo 0.558), pinball real / placebo 1.19: calibrated at the median, but no pinball gain over the placebo.
