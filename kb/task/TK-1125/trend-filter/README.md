# TK-1125 trend filter: cancel new entries while a trend regime holds — result of the full grid (PS-1424)

Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости» · the regime he wants to keep: «если идёт ровно и даёт пики это наше».
Registered reading rule: `SPEC.md` v5 = prereg **PS-1424** (immutable); the labels are decided by code (`alpha-wick regimelabels`), a direction not a verdict; the critic reads this before any sentence goes to the owner («моё рассуждение, не вердикт»).
Status: **T1 / T2 / T3 = 0 of 94 cells, TX = 0** (T0 14, TC 73, empty 7); by-chance label count: mean 0, p95 0 (500 R1 and 500 R2 draw-grids), reading «what chance gives». Checks E2, E3, E4, E5, E7 are NOT run (below), so every label is provisional.

## What was run (measured)

| item | value |
|---|---|
| data | 16 parts = 2 months × 2 entry bases (`r2`, `r3`) × 4 grid phases; month A 14.10 – 13.11.2026 (57 coins, 11 987 fills summed over its 8 parts), month B 14.09 – 13.10.2026 (63 coins, 9 724 fills); base cell `ctrl-live` (one exit at the live centre, no time-out); the `r3` fills are all inside the `r2` fills (`common-A/B.csv`: 1.000 of `r3`, 0.89 – 0.92 of `r2`) |
| trials | **94 cells** (10 concepts) × 16 parts = 1 504 cell-walks; controls R1 + R2 × 500 draws × 94 cells × 16 parts = **1 504 000 part-draws**; comparators R3 10 cells × 16 parts = 160 walks, R3b 4 × 16 = 64 walks; E0 16 walks; 188 cell-month readings; the best-of-94 bar and the best-of-10 split bar are in `labels.md` / `split.csv` |
| code | branch `t3/tk1125-trend-filter-regime-grid` (merge of `t3/tk1125-trend-filter-rust-2` 9c2abf08a), `alpha-wickfit` md5 21d1c05d679eebffbee1776b44690fc0, `alpha-wick` md5 de0cdbf679d2dd86d5a72bff51f0dfdf, walker of the walks `/data/tk1125/one-position/bin/alpha-wick` md5 701b42cf31ef8bbed0fff95ae101ffc0; glue `tools/p42/tk1125/run_trend_filter.sh` (stages gate, walk, null, labels, r3, second, e0), tables `trend_filter_tables.py`, `trend_filter_readme_tables.py`; raw outputs on srv `/data/tk1125/trend-filter/` |
| wall (measured) | pass 1 (gate A 19.2 s + B 17.2 s, 1 504 cell-walks 759.4 s = **1.98 cell-walks/s**, null 78.8 s = 19 085 part-draws/s on 4 processes × 2 threads, labels 6.8 s): unit `tk1125-trend` 14 min 42 s, memory peak 11.3 G; pass 2 (R3 / R3b gate 3.4 + 3.2 + 2.6 + 2.7 s, 224 comparator walks, null again 79.6 s, labels 5.1 s, E0): unit `tk1125-trend-r3` 5 min 50 s, peak 8 G; both under `/data/p42-engine.lock`, `MemoryMax 40G`. Base 1.40 cell-walks/s (smoke, 94 in 67.0 s on one part): the grid ran at 1.41 × the base; the null at 9.3 × the 2 050 part-draws/s of `blocknull`; the registered model was 38 – 51 min, the run took 20.5 min |

## Result by concept (counts; the unit is the cell × month, the parts are a consistency check, not 8 samples)

| concept | cells | empty | T0 | TC | T1–T3 / TX | cells with the money change below the R2 p5 in ≥ 6 of 8 parts, A / B | cells with the money change > 0 in ≥ 6 of 8 parts, A / B | cells with all 8 parts R2-size-matched, A / B | skip share of fills, min – max over cells, A / B |
|---|---|---|---|---|---|---|---|---|---|
| c1 | 12 | 0 | 2 | 10 | 0 | 3 / 8 | 1 / 0 | 0 / 0 | 0.057 – 0.240 / 0.061 – 0.254 |
| c2 | 6 | 0 | 0 | 6 | 0 | 5 / 3 | 0 / 0 | 0 / 0 | 0.099 – 0.181 / 0.110 – 0.190 |
| c3 | 12 | 0 | 3 | 9 | 0 | 6 / 8 | 0 / 0 | 0 / 0 | 0.112 – 0.268 / 0.113 – 0.276 |
| c4 | 12 | 7 | 4 | 1 | 0 | 0 / 2 | 3 / 3 | 5 / 5 | 0.000 – 0.005 / 0.000 – 0.014 |
| c5 | 12 | 0 | 0 | 12 | 0 | 12 / 0 | 0 / 0 | 5 / 9 | 0.323 – 0.654 / 0.287 – 0.647 |
| c6 | 12 | 0 | 4 | 8 | 0 | 7 / 3 | 1 / 3 | 0 / 0 | 0.009 – 0.450 / 0.014 – 0.437 |
| c7 | 6 | 0 | 0 | 6 | 0 | 6 / 6 | 0 / 0 | 0 / 0 | 0.592 – 0.791 / 0.639 – 0.850 |
| c7c | 6 | 0 | 1 | 5 | 0 | 5 / 4 | 0 / 0 | 0 / 0 | 0.101 – 0.341 / 0.075 – 0.315 |
| c8 | 8 | 0 | 0 | 8 | 0 | 8 / 8 | 0 / 0 | 4 / 7 | 0.709 – 0.972 / 0.755 – 0.970 |
| c8q | 8 | 0 | 0 | 8 | 0 | 8 / 7 | 0 / 0 | 6 / 8 | 0.600 – 0.960 / 0.677 – 0.968 |
| all | 94 | 7 | 14 | 73 | 0 | 60 / 49 | 5 / 6 | 20 / 29 | |

Reading: «money change» is `m_p` = the pooled change of the coins the cell refused a fill of, in pp of their own capital (В-337), over the 8 parts of the month; «below the R2 p5» is the registered `C` tier (the cell hurts beyond chance). C2 is a diagnostic band of C1.

## The ten registered best cells (the month-B pick of each concept; both months, counts of parts of 8)

**Month A** (8 parts; counts of parts of 8)

| cell | label | refused fills (sum of parts) | skip share | parts m_p > 0 | parts above the bar (a) | parts below R2 p5 | parts size-unmatched | parts drawdown < base | parts drawdown < nulls' p5 (b) | m_p min / median / max (pp) | rise / fall coins | with / against trend refused | R3 parts beaten | R3b parts beaten |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| c1-w240-q98 | TC vol-proxy | 1370 | 0.114 | 0 | 0 | 6 | 8 | 1 | 0 | -1.05 / -0.83 / -0.38 | 1 / 7 | 700 / 670 | 4 | 2 |
| c2-w60-lo85-hi95 | TC vol-proxy (diagnostic band of C1) | 1273 | 0.106 | 0 | 0 | 8 | 8 | 3 | 0 | -0.79 / -0.69 / -0.58 | 0 / 8 | 469 / 804 | 6 | 0 |
| c3-w30-q95 | T0 vol-proxy | 1338 | 0.112 | 4 | 1 | 1 | 8 | 2 | 0 | -0.31 / -0.00 / 0.35 | 2 / 7 | 317 / 1021 | 2 | 1 |
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | 39 | 0.003 | 7 | 6 | 1 | 8 | 0 | 0 | -0.11 / 0.15 / 0.50 | 0 / 0 | 31 / 8 | 0 | 0 |
| c5-l12-q95 | TC vol-proxy | 4557 | 0.380 | 0 | 0 | 8 | 8 | 3 | 0 | -2.24 / -2.02 / -1.34 | 2 / 22 | 2525 / 2032 | 0 | – |
| c6-n1-k8 | TC vol-proxy | 383 | 0.032 | 0 | 0 | 6 | 8 | 0 | 0 | -0.31 / -0.22 / -0.11 | 0 / 3 | 179 / 204 | 5 | – |
| c7-w240-q50 | TC vol-proxy | 7983 | 0.666 | 0 | 0 | 8 | 8 | 8 | 0 | -1.79 / -1.58 / -1.31 | 5 / 22 | 3808 / 4175 | 2 | – |
| c7c-w240-q30 | TC vol-proxy | 1211 | 0.101 | 0 | 0 | 6 | 8 | 1 | 0 | -0.53 / -0.40 / -0.22 | 1 / 3 | 652 / 559 | 5 | – |
| c8-w240-q70-s1 | TC vol-proxy | 8502 | 0.709 | 0 | 0 | 7 | 8 | 8 | 0 | -1.85 / -1.59 / -1.33 | 4 / 22 | 4124 / 4378 | 0 | – |
| c8q-w240-q70-s1 | TC vol-proxy | 7186 | 0.600 | 0 | 0 | 7 | 0 | 8 | 0 | -1.84 / -1.64 / -1.34 | 5 / 25 | 3727 / 3413 | 0 | – |

**Month B** (8 parts; counts of parts of 8)

| cell | label | refused fills (sum of parts) | skip share | parts m_p > 0 | parts above the bar (a) | parts below R2 p5 | parts size-unmatched | parts drawdown < base | parts drawdown < nulls' p5 (b) | m_p min / median / max (pp) | rise / fall coins | with / against trend refused | R3 parts beaten | R3b parts beaten |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| c1-w240-q98 | TC vol-proxy | 1245 | 0.128 | 2 | 0 | 3 | 8 | 7 | 1 | -0.52 / -0.17 / 0.30 | 2 / 5 | 688 / 557 | 4 | 3 |
| c2-w60-lo85-hi95 | TC vol-proxy (diagnostic band of C1) | 1074 | 0.110 | 4 | 2 | 4 | 8 | 7 | 3 | -0.38 / -0.03 / 0.57 | 1 / 3 | 563 / 511 | 3 | 5 |
| c3-w30-q95 | T0 vol-proxy | 1244 | 0.128 | 5 | 1 | 3 | 8 | 8 | 4 | -0.28 / 0.14 / 0.88 | 4 / 5 | 434 / 810 | 7 | 5 |
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | 100 | 0.010 | 8 | 8 | 0 | 8 | 4 | 1 | 0.86 / 1.21 / 1.31 | 2 / 0 | 58 / 42 | 4 | 0 |
| c5-l12-q95 | TC vol-proxy | 3535 | 0.363 | 3 | 2 | 1 | 0 | 8 | 1 | -0.72 / -0.19 / 0.68 | 5 / 12 | 1941 / 1594 | 8 | – |
| c6-n1-k8 | TC vol-proxy | 442 | 0.045 | 7 | 0 | 0 | 8 | 7 | 1 | -0.09 / 0.17 / 0.29 | 2 / 1 | 284 / 158 | 5 | – |
| c7-w240-q50 | TC vol-proxy | 6861 | 0.706 | 0 | 0 | 8 | 8 | 8 | 0 | -1.72 / -1.25 / -0.30 | 2 / 16 | 3197 / 3664 | 4 | – |
| c7c-w240-q30 | TC vol-proxy | 732 | 0.075 | 0 | 0 | 1 | 8 | 1 | 0 | -0.20 / -0.08 / -0.07 | 1 / 2 | 261 / 467 | 0 | – |
| c8-w240-q70-s1 | TC vol-proxy | 7339 | 0.755 | 0 | 0 | 7 | 0 | 8 | 0 | -1.67 / -1.13 / -0.33 | 2 / 15 | 3274 / 4061 | 6 | – |
| c8q-w240-q70-s1 | TC vol-proxy | 6581 | 0.677 | 0 | 0 | 2 | 0 | 8 | 0 | -0.78 / -0.63 / -0.20 | 5 / 14 | 3058 / 3517 | 7 | – |

Per coin in % of the coin's capital, files `by-coin-A.csv`, `by-coin-B.csv` (cell × coin: parts, refused fills, base and cell net %, Δ net pp min / median / max over the parts, parts up / down by ≥ 1 pp, Δ drawdown pp, `$` last) and `coin-classes-A/B.csv` (coins that rise / fall / mixed / untouched, the registered ≥ 6 of 8 rule): for the picks the coins that **fall** outnumber the coins that rise in every cell that touches more than 40 coins (C7 A 22 / 5, C8 A 22 / 4, C8q A 25 / 5, C5 A 22 / 2; B 16 / 2, 15 / 2, 14 / 5, 12 / 5). C4 pick: 4 coins touched in A (0 rise, 0 fall, 4 mixed), 6 in B (2 rise, 0 fall, 4 mixed); the plus of month B is two coins, QUSDT +2.23 pp (+1 184 $, 8 of 8 parts up, 18 refused fills) and B2USDT +1.06 pp (+300 $, 6 of 8 parts up, 28 fills) of +1 414 $ in all; month A: AINUSDT +0.94 pp (+246 $) of +109 $ net.

## What the registered reading could see

* **R2 size-unmatched:** R2's refused-fill p50 is below half of the cell's count in **1 054 of 1 504 cell-parts**; in 126 of 188 cell-months all 8 parts are unmatched (`by-part.csv`, column `unmatched`) and such a part counts toward neither `a_M` nor `b_M`. C1, C2, C3, C6, C7, C7c have no cell-month with even 6 matched parts, so for them H1 / H2 (which need `a_M` or `b_M` ≥ 6) cannot be reached by the registered rule (their `C` reading, which does not use `a_M`, stays valid). Cell-months with ≥ 6 matched parts: 23 of 94 in month A, 32 in B, 22 in both (C4 5 / 6 cells, C5 7 / 10, C8 4 / 8, C8q 7 / 8 in A / B).
* **Drawdown:** the worst coin's drawdown is below the base's in ≥ 6 of 8 parts in both months for 33 of 94 cells (C5 9, C8 8, C7 6, C8q 6), but below the nulls' p5 (`b_M`) in ≥ 6 parts in both months for **0 of 94**: the drawdown falls no more than a random skip of the same count gives.
* **Descriptive view, NOT the registered reading** (R1 is size-matched by construction): cells whose `m_p` is above the R1 p95 in ≥ 6 of 8 parts: month A 5, month B 2, both 2 (c4-w240-y80-e50, c4-w240-y90-e50, 39 – 134 refused fills in 8 parts).
* **R3 / R3b:** every one of the ten picks carries the suffix `vol-proxy` (not separated from volatility); R3 is beaten in ≥ 6 of 8 parts only by c2 (A 6), c3 (B 7), c5 (B 8), c8 (B 6), c8q (B 7), each in one month (`r3.csv`).
* **Overlap (E8):** among the ten picks 17 pairs (month A) and 21 pairs (month B) of 45 share ≥ 70 % of the smaller refused set (`overlap-A/B.csv`): C7, C8 and C8q are ONE measure (Jaccard C7–C8 0.69 / 0.73, C8–C8q 0.70 / 0.68 in A / B; 76 – 90 % of the smaller set shared); C1, C3, C4, C6, C7c refused sets lie 88 – 100 % inside C7 / C8 in month B. The ten concepts are not ten independent trials.

## Checks (spec § 9)

| check | result |
|---|---|
| E0 base with the gate off = stored | 16 of 16 parts equal (`rows.f64`, `m.f64`, `cells.txt`) |
| E1 causality | month A 231 gate minutes, month B 209: 0 features differ, 0 thresholds differ (`e1-A/B.txt`) |
| E6 skip share | 15 cells refuse > 80 % of fills in a month (C7 q30 and C8 / C8q wide cells: flagged in `curves.md`); 7 empty cells (C4 e25 ×6 and c4-w120-y90-e50), not read |
| E8 overlap | above; `spearman-A/B.csv` per coin and window |
| E9 edge | 13 059 of 672 934 refused and 29 429 of 2 040 834 all fills (over 94 cells × 16 parts) lie in the first 1 s after a minute boundary; 1 509 verdicts actually flip when the previous minute's bars are used (0.07 % of fills, 0.22 % of refused) |
| E2, E3, E4, E5, E7 | **not run** (no code written for them: lever-vs-file-drop equality, 3 re-walked draws per part, `onepos` twin of the picks, decision-second reading, spike shares of C7c / C8 / C8q); the `r3-short` count is not printed by the run |

Not built from § 7: the per-coin Sharpe, MFE / MAE, best / worst position and the net % of the refused fills themselves (the tables carry Δ net, Δ drawdown, refused counts, with / against-trend counts in `cells.csv`); `by-coin` is one file per month with a `cell` column, not one per cell.

## What works and why, caveat, what to try next (a direction, not a closure)

What the grid shows: skipping new entries while the coin is in any of the ten trend or flat regimes did not raise the coin's result beyond the controls in any cell (0 of 94 at T1 – T3; 60 / 49 of 94 cells in months A / B lose money beyond the R2 draws in ≥ 6 of 8 parts). The owner's keep set («если идёт ровно и даёт пики это наше», C8 / C8q: keep only the flat that gives spikes, cancel the rest, 60 – 97 % of fills cancelled) loses money beyond the R2 draws in ≥ 6 of 8 parts in 16 of its 16 cells in month A and 15 of 16 in month B (tier `C`), and at the two picks the money change is above zero in 0 of 8 parts in both months; the refused fills are split with-trend / against-trend about evenly (C8 pick A 4 124 / 4 378). Mechanism (догадка): the base earns on wicks and wicks come in every regime, so a regime cut removes fills that earn about what the rest earn, and the money goes with the count.
The best working variant is C4, the junk trend («хуенд»: big drift, jagged path) at W = 240: 39 (A) and 100 (B) refused fills, the money change above zero in 7 and 8 of 8 parts, above the bar in 6 and 8 parts, label `T0 grid-wide vol-proxy`. **The one caveat that changes the decision:** it is 4 – 6 coins and two coins carry month B, it is size-unmatched in 16 of 16 parts so the registered tier cannot read it, and it does not beat the volatility-matched R3 in month A (0 of 8 parts); it is a pointer for the next month, not a rule.
To try next: (a) the conditional step of the spec on two earlier months (14.07 – 13.08, 14.08 – 13.09) for the ten picks if the critic accepts that use, where C4 gets more fills; (b) an amendment that reads `a_M` / `b_M` against R1 only for size-unmatched parts (the registered rule is untouched; this needs its own pre-registration); (c) a direction-aware cell (C3 against-trend: 1 021 of 1 338 refused fills in A are against-trend, its money change is 0.00 / +0.14 pp median in A / B); (d) E2 – E5 and E7 code, then the critic's reading of `labels.csv`; (e) the market-wide (BTC) trend concept.

## Files

`run/` (this directory): `labels.csv` (94 cells, tiers, labels), `by-part.csv` (cell × part: `m_p`, the bars, drawdowns, unmatched), `cells.csv`, `curves.md` (titration per concept), `chance.csv`, `split.csv`, `r3.csv`, `labels.md`, `by-coin-A/B.csv`, `coin-classes-A/B.csv`, `overlap-A/B.csv`, `spearman-A/B.csv`, `common-A/B.csv`, `e1-A/B.txt`, `wall-A/B.txt`.
