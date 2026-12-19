# TK-1125 trend filter: cancel new entries while a trend regime holds — result of the full grid (PS-1424), the registered checks and the R4 reading (amendments A1 = PS-1425, A3 = PS-1427: one part per month)

Owner: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «у нас конвенция скорости» · the regime he wants to keep: «я вроде говорил что если идёт ровно и даёт пики это наше» (C8 / C8q).
Registered reading rule: `SPEC.md` v5 = prereg **PS-1424** (immutable); amendment A1 = **PS-1425** (registered before R4 ran, after the C4 numbers against R1 had been seen) adds the control R4 and a reading of the C tier beside it, the registered labels are not changed; amendment A2 = **PS-1426** (the by-chance count of the `L4` labels) was superseded before it was computed by A3 = **PS-1427** (registered before it ran: the one-part-per-month reading, section 12), because the 16-part z, the best-of-94 bars and the draw-grids assume independent parts. The labels are decided by code (`alpha-wick regimelabels`, `alpha-wick regimer4`), a direction not a verdict; the critic has not read this version («моё рассуждение, не вердикт»). Seen data only (12.12.2025 – 13.11.2026).
Status: **registered labels (R2 reading): T1 – T3 = 0 of 94 cells, TX 0, T0 14, TC 73, empty 7. Labels under R1 + R4 (`L4`): T0 73, TC 12, T1 2, empty 7; 63 of 94 cells change (61 TC → T0, 2 T0 → T1).** **`L4` T1 is an amendment reading, not a registered label: A1 was written after the C4 numbers against R1 were seen (z16 on R1 10.8 / 11.0; month B y90 above the R1 p95 in 8 of 8 parts); the registered label of both cells is T0.** The `L4` T1 is ONE C4 setting at two nested thresholds (concept C4 «junk trend», W = 240 min, qe = 0.50, qy = 0.90 and 0.80; y90's refused fills lie inside y80's), not two findings; 4 – 10 coins per month, month B carried by two coins (QUSDT and B2USDT, one episode each). **The 16-part z, the best-of-94 bars (3.03 / 3.35) and the «≥ 6 of 8 parts» counts assume 16 independent parts; the `r2` and `r3` parts of C4 hold the same fills (equal `m_p`), so they are inflated. One part per month (A3, section 12, измерено): both C4 cells are above both best-of-94 bars in 5 of 8 choices (needs 6): `r3` in all four phases and `r2`-ph500; `r2`-ph0 and ph250 below both bars, `r2`-ph750 above the R1 bar only; cells that hold (≥ 6 of 8): 0 of 87 usable; C4 is «not decided».** Checks E2 – E5, E7 and `r3-short` are run: no re-walk differs by a cent (E2 8 of 8 parts equal in both months, E3 and E4 0 over a cent), E5 604 of 2 040 834 verdicts differ at the decision second and the tiers of all ten picks are unchanged, `r3-short` 0 of 6 657 coin-parts short. Counts only below (В-322): every figure is a count of parts / coins / fills or a median with its min and max.

## Answer in counts

1. **C8 / C8q, «ровно и даёт пики»** (keep only the flat or quiet coin that gives spikes, cancel the rest; 60 – 97 % of fills cancelled): at W = 240, s = 1 (the two picks) the money change is above zero in 0 of 8 parts in both months and equals what a same-count skip gives (z16 on R1 −0.37 / +0.39, on R4 −0.29 / +0.31; below the R4 p5 in 0 of 8 parts in both months). The registered sentence «loses beyond chance in 16 of 16 / 15 of 16 cells» was an R2 size artefact (section 1). At W = 120 and at s = 3 (kept set 3 – 22 % of fills) the cells lose beyond R1 (z16 below −3.03 in 12 of 16 cells) and beyond R4 in 5 cell-months (A 1, B 4, all W = 120). Per fill the kept set is not consistently richer than the refused set (sections 4 and 6).
2. **`L4` T1 (an amendment reading; registered label T0): one C4 setting at two nested thresholds, not decided on one part per month (A3).** C4 at W = 240 refuses 39 – 134 fills per month (0.3 – 1.4 % of fills), the money change is above zero in 7 – 8 of 8 parts, above both size-matched bars in 6 of 8 parts in both months (16 parts that are not independent: the `r2` and `r3` parts of a phase give the same `m_p`); on one part per month it is above both best-of-94 bars in 5 of 8 choices (the four `r3` choices and `r2`-ph500; needs 6), by chance one cell above a bar occurs in 5 % of the draw-grids of a choice by the bar's construction (section 12); month B is 7 episodes on 6 coins for y90 (QUSDT and B2USDT one episode each, 2026-09-26 08:51 and 2026-09-23 09:29), month A 5 episodes on 4 coins (AINUSDT 2 within 5 s on 2026-10-26); the y80 month-A H1 is a knife edge on AINUSDT (+1.37 pp in 6 of 8 parts at y80, +0.94 pp and 0 parts ≥ +1 pp at y90); the 8 parts hold 4 (B) – 6 (A) distinct values; month B rests on QUSDT and B2USDT (two coins, 2 – 3 and 3 – 5 refused fills per part), month A on AINUSDT for y80 (one coin; y90 has no rise coin in A). Not separated from volatility (R3b 0 of 8 parts beaten in both months for the y90 pick). A pointer for the next months, not a rule (sections 2 and 3).
3. **Labels:** of the 73 registered TC cells 51 are `C` only against R2, 10 only against R1 (not decided), 12 against R4 too (section 1).
4. **Per fill, the 11 cells above the R1 bar, the by-chance count 0 / 0, the checks:** sections 5 – 8.

## What was run (measured)

| item | value |
|---|---|
| data | 16 parts = 2 months × 2 entry bases (`r2`, `r3`) × 4 grid phases; month A 14.10 – 13.11.2026 (57 coins, 11 987 fills summed over its 8 parts), month B 14.09 – 13.10.2026 (63 coins, 9 724 fills); base cell `ctrl-live` (one exit at the live centre, no time-out); the `r3` fills are all inside the `r2` fills (`common-A/B.csv`: 1.000 of `r3`, 0.89 – 0.92 of `r2`) |
| trials | **94 cells** (10 concepts) × 16 parts = 1 504 cell-walks; controls R1 + R2 × 500 draws × 94 cells × 16 parts = **1 504 000 part-draws**; comparators R3 10 cells × 16 parts = 160 walks, R3b 4 × 16 = 64 walks; E0 16 walks; 188 cell-month readings; **R4 (PS-1425): 500 draws × 94 cells × 16 parts = 752 000 part-draws** (thinned stored rows, no walk); checks: E2 16 walks, E3 144 part-draws, E4 160 cell-parts, E5 94 × 16 gate readings at the decision second |
| code | grid: branch `t3/tk1125-trend-filter-regime-grid` (merge of `t3/tk1125-trend-filter-rust-2` 9c2abf08a), `alpha-wickfit` md5 21d1c05d679eebffbee1776b44690fc0, `alpha-wick` md5 de0cdbf679d2dd86d5a72bff51f0dfdf, walker of the walks `/data/tk1125/one-position/bin/alpha-wick` md5 701b42cf31ef8bbed0fff95ae101ffc0; checks and R4: branch `t3/tk1125-trend-filter-regime-checks-2` (code commit 11d07c3b3: `regimechecks.rs`, `regimeshift.rs`, `regimer4.rs`), `alpha-wick-checks` md5 c3e9ce1804506cd2796be18260544caa, `alpha-wickfit-checks` md5 c3547c6298c6bfc088955a96c608e76a (`/data/tk1125/trend-filter/bin/`); glue `tools/p42/tk1125/run_trend_filter.sh`, `run_trend_checks.sh`, tables `trend_filter_tables.py`, `trend_filter_readme_tables.py`, `trend_filter_checks_tables.py`, `trend_filter_final_tables.py` (the fragments of this README: `run/readme-fragments.md`); raw outputs on srv `/data/tk1125/trend-filter/` |
| wall (measured) | grid pass 1: 1 504 cell-walks 759.4 s = **1.98 cell-walks/s** (base 1.40), null 78.8 s = 19 085 part-draws/s, unit 14 min 42 s; pass 2 (R3 / R3b, null again, E0) 5 min 50 s; **checks and R4 chain 495.4 s** (gate rerun 7.1 + 7.4 s, r3 gate check 12.6 s, E3 86.8 s, E4 81.7 s, per fill 31.1 s, E5 gate 3.4 s + 16 decision walks ~9 s each + null 36.0 s + labels 0.8 s, R4 draws 49.8 s = 15 100 part-draws/s, `regimer4` 2.5 s) and E2 rerun 54.0 s; E2 + E3 + E4 = 320 one-cell walks modelled 162 s, measured 222.5 s (1.4 × the model: E3 / E4 write and re-read thinned files). All under `/data/p42-engine.lock`, `MemoryMax 40G`. This README: read from stored outputs, no rerun |

## 1. Which labels changed between the R2 reading and R1 + R4, and why

R4 (PS-1425): per coin-part the cell's refused flags, laid out in the coin's entry-time order, are rotated circularly by a random shift (500 draws; the count `n_c` is kept exactly, the runs stay runs). It is the one control that is both size-matched and clustered. `L4` = the label of § 8 with `bar_p` = max(R1 p95, R4 p95), `dd_lo` = min(R1 p5, R4 p5), `C` = `m_p` below the R4 p5 in ≥ 6 of 8 parts, every part with a refusal counted (no part is «unmatched»). The support of a registered C month: «C-R4» (below the R4 p5 in ≥ 6 of 8 parts), «C-R1 only», «C-R2 only» (the registered C and neither of the two), «not C».

| concept | cells | registered T0 / TC / empty | under R1 + R4: T0 / TC / T1 / empty | support of the registered TC cells: C-R4 / C-R1 only / C-R2 only |
|---|---|---|---|---|
| C1 | 12 | 2 / 10 / 0 | 12 / 0 / 0 / 0 | 0 / 2 / 8 |
| C2 | 6 | 0 / 6 / 0 | 6 / 0 / 0 / 0 | 0 / 0 / 6 |
| C3 | 12 | 3 / 9 / 0 | 12 / 0 / 0 / 0 | 0 / 3 / 6 |
| C4 | 12 | 4 / 1 / 7 | 2 / 1 / 2 / 7 | 1 / 0 / 0 |
| C5 | 12 | 0 / 12 / 0 | 7 / 5 / 0 / 0 | 5 / 1 / 6 |
| C6 | 12 | 4 / 8 / 0 | 11 / 1 / 0 / 0 | 1 / 1 / 6 |
| C7 | 6 | 0 / 6 / 0 | 6 / 0 / 0 / 0 | 0 / 1 / 5 |
| C7c | 6 | 1 / 5 / 0 | 6 / 0 / 0 / 0 | 0 / 0 / 5 |
| C8 | 8 | 0 / 8 / 0 | 5 / 3 / 0 / 0 | 3 / 0 / 5 |
| C8q | 8 | 0 / 8 / 0 | 6 / 2 / 0 / 0 | 2 / 2 / 4 |
| all | 94 | 14 / 73 / 7 | 73 / 12 / 2 / 7 | 12 / 10 / 51 |

Cells whose label differs: 63 (T0 → T1: 2, TC → T0: 61).

**Why (the R2 size artefact, measured):** R2 re-places the cell's own regime runs at random; the runs that contain a refused print re-placed at random hit fewer fills than the cell did. Its refused-fill p50 is below half of the cell's count in 1 054 of the 1 414 cell-parts that refuse ≥ 1 fill (the other 90 of 1 504 refuse none), so an R2 draw loses less money than a skip of the cell's size and the cell looks «below the R2 p5»:

| control | cell-parts where R2's refused-fill p50 < half the cell's count | cell-parts with the control's p95 of m_p < 0 | cell-parts with m_p below the control's p5 |
|---|---|---|---|
| R2 (registered: the cell's own regime runs re-placed at random starts) | 1054 of 1414 | 339 of 1414 | 983 of 1414 |
| R1 (same count, fill by fill) | 0 (count kept) | 1001 of 1414 | 330 of 1414 |
| R4 (same count, circular shift in the coin's fill order) | 0 (count kept) | 833 of 1414 | 199 of 1414 |

A chance skip would put about 5 % of cell-parts (≈ 71 of 1 414, модель) below the p5 of its own control: R2 gives 983 (0.70), R1 330 (0.23), R4 199 (0.14). Under R1 the money goes with the count: in 1 001 of 1 414 cell-parts the R1 p95 of `m_p` is below zero (skipping the same number of random fills loses money), under R4 in 833. So the registered `TC` («the cell hurts beyond chance») reads for 51 of the 73 cells «not separated from cancelling fewer fills» (C-R2 only), for 10 «beyond a random skip of the same count, not beyond a clustered one: not decided» (C-R1 only), and for 12 «loses money beyond a clustered same-count skip in ≥ 6 of 8 parts of a month» (C-R4). Matched-only `C` (≥ 6 R2-matched parts and `m_p` below the R2 p5 in ≥ 6 of them, in a month): 23 cells, all in C5 (7), C8 (8), C8q (8), and even those are matched only at the cut-off of half the cell's count. The sentence of the first README «their `C` reading, which does not use `a_M`, stays valid» (C1, C2, C3, C6, C7, C7c) is withdrawn: for those concepts `C` stood on unmatched parts only.

The 12 cells that stay TC under R1 + R4 (each is C-R4 in one month only):

| cell | skip share A / B | z16 R1 / R4 | A: parts below R1 / R4 / R2 p5 | A support | B: parts below R1 / R4 / R2 p5 | B support |
|---|---|---|---|---|---|---|
| c4-w60-y90-e50 | 0.00 / 0.00 | -5.18 / -4.80 | 0 / 0 / 4 | notC | 6 / 6 / 8 | C-R4 |
| c5-l6-q80 | 0.51 / 0.48 | -9.07 / -5.91 | 8 / 8 / 8 | C-R4 | 3 / 1 / 4 | notC |
| c5-l6-q90 | 0.40 / 0.37 | -9.83 / -6.30 | 8 / 8 / 8 | C-R4 | 2 / 0 / 3 | notC |
| c5-l6-q95 | 0.32 / 0.29 | -7.62 / -4.83 | 8 / 8 / 8 | C-R4 | 1 / 0 / 2 | notC |
| c5-l12-q90 | 0.48 / 0.47 | -6.09 / -3.90 | 8 / 8 / 8 | C-R4 | 0 / 0 / 2 | notC |
| c5-l12-q95 | 0.38 / 0.36 | -4.44 / -2.97 | 8 / 6 / 8 | C-R4 | 0 / 0 / 1 | notC |
| c6-n4-k4 | 0.11 / 0.11 | -5.53 / -4.39 | 1 / 0 / 7 | C-R2only | 7 / 6 / 8 | C-R4 |
| c8-w120-q50-s1 | 0.89 / 0.92 | -12.45 / -9.03 | 8 / 8 / 8 | C-R4 | 8 / 5 / 8 | C-R1only |
| c8-w120-q70-s1 | 0.82 / 0.86 | -13.74 / -9.77 | 8 / 5 / 8 | C-R1only | 8 / 8 / 8 | C-R4 |
| c8-w120-q70-s3 | 0.96 / 0.95 | -10.74 / -7.02 | 0 / 0 / 8 | C-R2only | 8 / 7 / 8 | C-R4 |
| c8q-w120-q70-s1 | 0.78 / 0.80 | -6.58 / -4.77 | 1 / 0 / 7 | C-R2only | 8 / 6 / 8 | C-R4 |
| c8q-w120-q70-s3 | 0.95 / 0.94 | -8.32 / -5.40 | 3 / 0 / 8 | C-R2only | 6 / 6 / 8 | C-R4 |

By concept: C5 (higher-timeframe trend; L = 6 h q80 / q90 / q95 and L = 12 h q90 / q95, skip share 0.29 – 0.51) loses beyond R4 in 6 – 8 of 8 parts of month A and in 0 – 1 of 8 parts of month B; C8 / C8q only at W = 120 (A 1 cell, B 4 cells); C6 `n4-k4` and C4 `w60-y90-e50` in month B only. The two T1 cells are in section 2.

## 2. One C4 setting at two nested thresholds (`L4` T1, an amendment reading): what carries it

T1 (§ 8): H1 in either month, no H2; H1 = (`a_M` ≥ 6 or `b_M` ≥ 6) and rise coins > fall coins; `a_M` = parts with `m_p` above max(R1 p95, R4 p95). **The registered label of both cells is T0; `L4` T1 comes from amendment A1, written after the C4 z against R1 had been seen, so it is an amendment reading of a cell already seen.** Registered, both cells are T0 because every part of both cells is R2-unmatched (R2's refused-fill p50 is 0 in 16 of 16 parts for y90 and 8 of 16 for y80; the registered `a_M` drops unmatched parts), so `a_M` = 0; R4 counts every part and `a_M` = 6 in both months for both cells.

| cell | month | refused fills (sum of 8 parts) | skip share | coins touched | rise / fall / mixed coins | parts m_p > 0 | parts above R1 p95 | parts above R4 p95 | parts above both (a_M) | parts below R4 p5 | parts R2-unmatched | distinct m_p values in the 8 parts | m_p min / median / max (pp) | tier under R1 + R4 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| c4-w240-y90-e50 | A | 39 | 0.003 | 4 | 0 / 0 / 4 | 7 | 6 | 6 | 6 | 0 | 8 | 6 | -0.11 / +0.15 / +0.50 | H0 |
| c4-w240-y90-e50 | B | 100 | 0.010 | 6 | 2 / 0 / 4 | 8 | 8 | 6 | 6 | 0 | 8 | 4 | +0.86 / +1.21 / +1.31 | H1 |
| c4-w240-y80-e50 | A | 65 | 0.005 | 8 | 1 / 0 / 7 | 8 | 6 | 6 | 6 | 0 | 8 | 6 | +0.08 / +0.17 / +0.30 | H1 |
| c4-w240-y80-e50 | B | 134 | 0.014 | 10 | 2 / 0 / 8 | 8 | 8 | 6 | 6 | 0 | 8 | 4 | +0.74 / +0.85 / +1.00 | H1 |

| cell | label registered | label under R1 + R4 | z16 on R1 | z16 on R4 | best-of-94 bar R1 / R4 | R2's refused-fill p50 = 0 in parts | R2-unmatched parts |
|---|---|---|---|---|---|---|---|
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | T1 | 10.95 | 8.58 | 3.03 / 3.35 | 16 of 16 | 16 of 16 |
| c4-w240-y80-e50 | T0 grid-wide | T1 | 10.77 | 8.77 | 3.03 / 3.35 | 8 of 16 | 16 of 16 |

Reading: `a_M` = 6 of 8 in both months for both cells; `b_M` (drawdown below the nulls) 0. The money change is above zero in 7 – 8 of 8 parts, but the 8 parts are 4 (month B) or 6 (month A) distinct values: the `r2` and `r3` parts of the same phase refuse the same fills and give the same `m_p` (month B, all four phases: y90 +0.859, +1.311, +1.124, +1.302 pp in both bases; month A, y90, 2 of 4 phases), so each month is 4 – 6 observations of one fill set, not 8. The two cells are nested (same qe, higher qy: by construction the refused set of y90 lies inside y80's): one measure at two thresholds, not two findings. The same measure at W = 60 / 120 does not repeat it: of its 8 cells T0 2 (`c4-w120-y80-e50` z16 on R1 2.81 and on R4 2.31, below both bars; `c4-w60-y80-e50` 0.76), TC 1 (`c4-w60-y90-e50`, z16 −5.18), empty 5 (not read); the T1 is a W = 240 result.

**Per coin, in % of the coin's capital** (Δ net = the coin's net % with the cell minus the base's, per part; min / median / max over the 8 parts; «up» = ≥ +1 pp, «down» = ≤ −1 pp; Δ$ last, summed over the 8 parts):

Month A, `c4-w240-y90-e50`:

| coin | parts with a refusal | refused fills (sum of parts) | base net % (median of parts) | cell net % | Δ net pp min / median / max | parts up ≥ 1 pp / down ≤ −1 pp | class | Δ$ (sum of parts) |
|---|---|---|---|---|---|---|---|---|
| AINUSDT | 8 of 8 | 8 | +9.22 | +10.16 | +0.26 / +0.94 / +0.94 | 0 / 0 | mixed | +246 |
| BULLAUSDT | 3 of 8 | 3 | +11.48 | +11.43 | -0.10 / +0.00 / +0.00 | 0 / 0 | mixed | -11 |
| HOTUSDT | 8 of 8 | 18 | +1.79 | +1.58 | -0.25 / -0.20 / -0.20 | 0 / 0 | mixed | -43 |
| FOLKSUSDT | 5 of 8 | 10 | +0.89 | +0.34 | -0.56 / -0.56 / +0.00 | 0 / 0 | mixed | -83 |

Month B, `c4-w240-y90-e50`:

| coin | parts with a refusal | refused fills (sum of parts) | base net % (median of parts) | cell net % | Δ net pp min / median / max | parts up ≥ 1 pp / down ≤ −1 pp | class | Δ$ (sum of parts) |
|---|---|---|---|---|---|---|---|---|
| QUSDT | 8 of 8 | 18 | -3.54 | -0.83 | +2.05 / +2.23 / +3.37 | 8 / 0 | rise | +1 184 |
| B2USDT | 8 of 8 | 28 | +1.02 | +2.40 | +0.96 / +1.06 / +1.92 | 6 / 0 | rise | +300 |
| SOLVUSDT | 4 of 8 | 8 | +0.85 | +0.97 | +0.00 / +0.12 / +0.27 | 0 / 0 | mixed | +21 |
| FLOCKUSDT | 6 of 8 | 8 | +0.56 | +0.48 | -0.16 / +0.04 / +0.15 | 0 / 0 | mixed | +2 |
| ACEUSDT | 6 of 8 | 18 | +0.38 | +0.08 | -0.37 / -0.37 / +0.00 | 0 / 0 | mixed | -44 |
| HEMIUSDT | 8 of 8 | 20 | +1.41 | +1.15 | -0.30 / -0.25 / -0.18 | 0 / 0 | mixed | -49 |

Month A, `c4-w240-y80-e50`:

| coin | parts with a refusal | refused fills (sum of parts) | base net % (median of parts) | cell net % | Δ net pp min / median / max | parts up ≥ 1 pp / down ≤ −1 pp | class | Δ$ (sum of parts) |
|---|---|---|---|---|---|---|---|---|
| AINUSDT | 8 of 8 | 16 | +9.22 | +10.60 | +0.78 / +1.37 / +1.46 | 6 / 0 | rise | +398 |
| PTBUSDT | 2 of 8 | 2 | -11.17 | -11.17 | +0.00 / +0.00 / +0.28 | 0 / 0 | mixed | +14 |
| BTRUSDT | 2 of 8 | 2 | +4.72 | +4.76 | +0.00 / +0.00 / +0.07 | 0 / 0 | mixed | +3 |
| BUSDT | 2 of 6 | 2 | +0.47 | +0.47 | -0.14 / +0.00 / +0.00 | 0 / 0 | mixed | -4 |
| BULLAUSDT | 3 of 8 | 3 | +11.48 | +11.43 | -0.10 / +0.00 / +0.00 | 0 / 0 | mixed | -11 |
| HOTUSDT | 8 of 8 | 18 | +1.79 | +1.58 | -0.25 / -0.20 / -0.20 | 0 / 0 | mixed | -43 |
| IDOLUSDT | 6 of 8 | 12 | +7.65 | +7.52 | -0.26 / -0.26 / +0.00 | 0 / 0 | mixed | -70 |
| FOLKSUSDT | 5 of 8 | 10 | +0.89 | +0.34 | -0.56 / -0.56 / +0.00 | 0 / 0 | mixed | -83 |

Month B, `c4-w240-y80-e50`:

| coin | parts with a refusal | refused fills (sum of parts) | base net % (median of parts) | cell net % | Δ net pp min / median / max | parts up ≥ 1 pp / down ≤ −1 pp | class | Δ$ (sum of parts) |
|---|---|---|---|---|---|---|---|---|
| QUSDT | 8 of 8 | 18 | -3.54 | -0.83 | +2.05 / +2.23 / +3.37 | 8 / 0 | rise | +1 184 |
| B2USDT | 8 of 8 | 28 | +1.02 | +2.40 | +0.96 / +1.06 / +1.92 | 6 / 0 | rise | +300 |
| SOLVUSDT | 4 of 8 | 8 | +0.85 | +0.97 | +0.00 / +0.12 / +0.27 | 0 / 0 | mixed | +21 |
| FLOCKUSDT | 6 of 8 | 8 | +0.56 | +0.48 | -0.16 / +0.04 / +0.15 | 0 / 0 | mixed | +2 |
| SIRENUSDT | 4 of 8 | 4 | +0.18 | -0.03 | -0.42 / -0.19 / +0.00 | 0 / 0 | mixed | -8 |
| BTRUSDT | 2 of 8 | 2 | +0.42 | +0.13 | -0.58 / +0.00 / +0.00 | 0 / 0 | mixed | -12 |
| UBUSDT | 2 of 8 | 2 | +1.80 | +1.54 | -0.36 / +0.00 / +0.00 | 0 / 0 | mixed | -18 |
| MOVRUSDT | 8 of 8 | 22 | +2.67 | +2.71 | -0.29 / -0.03 / +0.06 | 0 / 0 | mixed | -18 |
| ACEUSDT | 8 of 8 | 22 | +0.38 | +0.32 | -0.49 / -0.37 / +0.54 | 0 / 0 | mixed | -27 |
| HEMIUSDT | 8 of 8 | 20 | +1.41 | +1.15 | -0.30 / -0.25 / -0.18 | 0 / 0 | mixed | -49 |

**How many coins carry each cell:**

| cell | month | coins touched | coins with Δ$ > 0 / < 0 / = 0 | Δ$ of the coins above zero / below zero | Δ$ all coins | the two largest coins | refused fills of the two largest / all (sum of 8 parts) |
|---|---|---|---|---|---|---|---|
| c4-w240-y90-e50 | A | 4 | 1 / 3 / 0 | +246 / -137 | +109 | AINUSDT, BULLAUSDT: +235 | 11 / 39 |
| c4-w240-y90-e50 | B | 6 | 4 / 2 / 0 | +1 507 / -93 | +1 414 | QUSDT, B2USDT: +1 484 | 46 / 100 |
| c4-w240-y80-e50 | A | 8 | 3 / 5 / 0 | +415 / -211 | +204 | AINUSDT, PTBUSDT: +412 | 18 / 65 |
| c4-w240-y80-e50 | B | 10 | 4 / 6 / 0 | +1 507 / -132 | +1 376 | QUSDT, B2USDT: +1 484 | 46 / 134 |

* Month B (both cells): two coins hold the plus: QUSDT (Δ net +2.23 pp median, 8 of 8 parts up, +1 184 $) and B2USDT (+1.06 pp, 6 of 8 parts up, +300 $) = +1 484 $ of +1 414 $ (y90) / +1 376 $ (y80) in all; the other 4 (y90) / 8 (y80) coins sum to −70 $ / −108 $. They are the only two «rise» coins (`r_B` = 2 against `f_B` = 0, fewer than 8 coins, so the sign p is «too few coins»): the H1 of month B stands on two coins.
* Month A: y90 has no rise coin (AINUSDT median +0.94 pp, 0 parts ≥ +1 pp, +246 $; the other 3 coins −137 $), so H0; y80 has one (AINUSDT +1.37 pp, 6 of 8 parts up, +398 $), the other 7 coins sum to −194 $; H1 stands on one coin.
* Positions: the gate files give per part QUSDT 2 – 3 and B2USDT 3 – 5 refused fills; the «18» and «28» of the sums are the same few wick events read at four ladder phases and two bases (the `r3` and `r2` parts of one phase refuse the same number of fills for both coins in all four phases):

| part | QUSDT fills / refused | B2USDT fills / refused |
|---|---|---|
| B-r3-ph0 | 94 / 2 | 12 / 3 |
| B-r3-ph250 | 108 / 3 | 10 / 3 |
| B-r3-ph500 | 99 / 2 | 14 / 3 |
| B-r3-ph750 | 112 / 2 | 16 / 5 |
| B-r2-ph0 | 122 / 2 | 13 / 3 |
| B-r2-ph250 | 131 / 3 | 12 / 3 |
| B-r2-ph500 | 122 / 2 | 16 / 3 |
| B-r2-ph750 | 138 / 2 | 17 / 5 |

QUSDT: 2 – 3 refused fills in each part, sum of the 8 parts 18, sum of the four R2-base phases 9 (the R3-base parts lie inside them, so at most 9 distinct fills); B2USDT: 3 – 5 per part, sum 28, at most 14 distinct. The same counts stand for y80 and y90 (`regime-B/<part>/gate-<cell>.csv` on srv).

* Against the comparators: the y90 pick is `vol-proxy`: R3 (volatility-matched) beaten in 0 of 8 parts in A and 4 of 8 in B, R3b (burst-matched) in 0 of 8 and 0 of 8; the y80 cell was not run against R3 / R3b (comparators only for the best cell of a concept).
* Skip share 0.003 – 0.014: 0.3 – 1.4 % of the base's fills (39 – 134 refused fills of the 8 parts' 11 987 / 9 724); the Δ$ of +109 $ (A, y90) and +1 414 $ (B, y90) are sums over the 8 parts.

## 3. C4 split pass (registered selection split)

The month-B pick of each concept is read in month A against the best-of-10 bar (`split.csv`). C4 passes, nothing else does:

| concept | pick (month B) | z_B R1 / R2 | z_A R1 / R2 | best-of-10 bar R1 / R2 | sign of m equal A and B | passes |
|---|---|---|---|---|---|---|
| C1 | c1-w240-q98 | 1.08 / -1.92 | -3.80 / -6.76 | 2.56 / 2.83 | True | False |
| C2 | c2-w60-lo85-hi95 | 2.07 / 0.39 | -2.93 / -29.22 | 2.56 / 2.83 | False | False |
| C3 | c3-w30-q95 | 6.03 / 2.08 | 3.68 / 0.66 | 2.56 / 2.83 | False | False |
| C4 | c4-w240-y90-e50 | 9.68 / 33.76 | 5.96 / 10.40 | 2.56 / 2.83 | True | True |
| C5 | c5-l12-q95 | 3.39 / 0.36 | -10.38 / -11.00 | 2.56 / 2.83 | True | False |
| C6 | c6-n1-k8 | 2.74 / 0.89 | -0.61 / -5.11 | 2.56 / 2.83 | False | False |
| C7 | c7-w240-q50 | -1.05 / -9.96 | 1.62 / -6.66 | 2.56 / 2.83 | True | False |
| C7c | c7c-w240-q30 | -0.24 / -2.23 | -2.02 / -8.58 | 2.56 / 2.83 | True | False |
| C8 | c8-w240-q70-s1 | -1.32 / -8.83 | 0.68 / -6.23 | 2.56 / 2.83 | True | False |
| C8q | c8q-w240-q70-s1 | 4.24 / -3.50 | -3.32 / -6.14 | 2.56 / 2.83 | True | False |

C4 passes with z_A on R1 5.96 (bar 2.56) and on R2 10.40 (bar 2.83), the sign of `m` equal in both months. Caveats (the critic's FP3): R2's refused-fill p50 is 0 in 16 of 16 parts of y90, so its sd is near 0 and its z (33.76 / 35.06) is degenerate; the pass rests on R1 alone, and the 8 parts per month are 4 – 6 distinct observations (section 2).

## 4. The owner's regime «ровно и даёт пики»: C8 / C8q against R1, R3, R3b, R4

C8 = keep only while the coin is flat (`Y_W`, `ER_W` at or below the coin's own quantile q) AND ≥ s spike bars in the window; C8q = the same with «ровно» as quiet (`Qt_W`); both cancel everything else. The 16 cells (the controls: R1 same count fill by fill, R4 same count clustered, R2 registered; R3 only for the pick; R3b only for C1 – C4, not run here):

| cell | skip share A / B | z16 R1 | z16 R4 | A: parts below R1 / R4 / R2 p5 | A support | B: parts below R1 / R4 / R2 p5 | B support | R2 matched parts A / B (of 8) | parts m_p > 0 A / B |
|---|---|---|---|---|---|---|---|---|---|
| c8-w120-q50-s1 | 0.89 / 0.92 | -12.45 | -9.03 | 8 / 8 / 8 | C-R4 | 8 / 5 / 8 | C-R1only | 0 / 8 | 0 / 0 |
| c8-w120-q50-s3 | 0.97 / 0.97 | -6.08 | -3.85 | 0 / 0 / 8 | C-R2only | 4 / 4 / 8 | C-R2only | 8 / 8 | 0 / 0 |
| c8-w120-q70-s1 | 0.82 / 0.86 | -13.74 | -9.77 | 8 / 5 / 8 | C-R1only | 8 / 8 / 8 | C-R4 | 0 / 7 | 0 / 0 |
| c8-w120-q70-s3 | 0.96 / 0.95 | -10.74 | -7.02 | 0 / 0 / 8 | C-R2only | 8 / 7 / 8 | C-R4 | 8 / 8 | 0 / 0 |
| c8-w240-q50-s1 | 0.81 / 0.84 | 0.22 | 0.19 | 0 / 0 / 8 | C-R2only | 0 / 0 / 6 | C-R2only | 0 / 8 | 0 / 0 |
| c8-w240-q50-s3 | 0.94 / 0.92 | -3.29 | -2.13 | 0 / 0 / 8 | C-R2only | 1 / 0 / 8 | C-R2only | 8 / 8 | 0 / 0 |
| c8-w240-q70-s1 | 0.71 / 0.75 | -0.37 | -0.29 | 0 / 0 / 7 | C-R2only | 1 / 0 / 7 | C-R2only | 0 / 8 | 0 / 0 |
| c8-w240-q70-s3 | 0.90 / 0.89 | -5.56 | -3.67 | 3 / 0 / 8 | C-R2only | 4 / 1 / 8 | C-R2only | 8 / 8 | 0 / 0 |
| c8q-w120-q50-s1 | 0.84 / 0.87 | -6.68 | -4.47 | 3 / 0 / 8 | C-R2only | 5 / 3 / 7 | C-R2only | 7 / 8 | 0 / 0 |
| c8q-w120-q50-s3 | 0.96 / 0.97 | -9.19 | -5.84 | 3 / 0 / 8 | C-R2only | 4 / 4 / 7 | C-R2only | 8 / 8 | 0 / 0 |
| c8q-w120-q70-s1 | 0.78 / 0.80 | -6.58 | -4.77 | 1 / 0 / 7 | C-R2only | 8 / 6 / 8 | C-R4 | 4 / 8 | 0 / 0 |
| c8q-w120-q70-s3 | 0.95 / 0.94 | -8.32 | -5.40 | 3 / 0 / 8 | C-R2only | 6 / 6 / 8 | C-R4 | 8 / 8 | 0 / 0 |
| c8q-w240-q50-s1 | 0.70 / 0.78 | -0.56 | -0.37 | 1 / 0 / 7 | C-R2only | 0 / 0 / 6 | C-R2only | 8 / 8 | 0 / 0 |
| c8q-w240-q50-s3 | 0.90 / 0.92 | -6.06 | -4.03 | 8 / 5 / 8 | C-R1only | 1 / 1 / 8 | C-R2only | 8 / 8 | 0 / 0 |
| c8q-w240-q70-s1 | 0.60 / 0.68 | 0.39 | 0.31 | 0 / 0 / 7 | C-R2only | 0 / 0 / 2 | notC | 8 / 8 | 0 / 0 |
| c8q-w240-q70-s3 | 0.86 / 0.87 | -5.04 | -3.44 | 7 / 3 / 8 | C-R1only | 1 / 0 / 7 | C-R2only | 8 / 8 | 0 / 0 |

Counts over the 16 cells: z16 on R1 below −3.03 in 12, on R4 below −3.35 in 11; cell-months C-R4: A 1, B 4; C-R1 only: A 3, B 1; C-R2 only: A 12, B 10; not C: A 0, B 1; cells with z16 on R1 inside ±1: 4.

The two picks (W = 240, q = 0.70, s = 1), counts of parts of 8:

| pick | z16 R1 / R4 | A: parts m_p > 0 / above both bars / below R4 p5 | A: R3 beaten | B: parts m_p > 0 / above both bars / below R4 p5 | B: R3 beaten |
|---|---|---|---|---|---|
| c8-w240-q70-s1 | -0.37 / -0.29 | 0 / 0 / 0 | 0 of 8 | 0 / 0 / 0 | 6 of 8 |
| c8q-w240-q70-s1 | 0.39 / 0.31 | 0 / 0 / 0 | 0 of 8 | 0 / 2 / 0 | 7 of 8 |

Reading: at the picks the money change is below zero in 16 of 16 parts and equals a same-count skip (z16 inside ±0.4; below the R4 p5 in 0 of 8 parts in both months): the money goes with the 60 – 76 % of fills cancelled, it is not a «wrong regime» effect. The wide cells lose beyond the controls: z16 on R1 below −3.03 in 12 of 16 cells (all W = 120 cells and the s = 3 cells of W = 240; the W = 240 q50 / q70 s = 1 cells sit inside ±1: 4 cells), cell-months C-R4: A 1, B 4, all at W = 120 (the 12 cells below −3.03 keep 3 – 22 % of fills). R3 (volatility-matched) is beaten by the picks in month B (c8 6 of 8, c8q 7 of 8 parts) and in 0 of 8 in month A. E7: in the picks' window (W = 240, s = 1) S_W ≥ 1 holds for 0.704 of fills (all 22 C7c / C8 / C8q cells, W = 60 – 240, s = 1 / 3: 0.446), so «gives spikes» alone does not cancel most fills; the flat or quiet condition does the cutting.

**Per fill (the direct question «это наше»; table in section 6):** net bps of the refused against the kept fills of the stored base rows, pooled over the 8 parts: C8 pick A refused +34.6 / kept +46.7 bps per fill (kept richer in 23 of the 38 coins that have both sets, median per coin +18.5 bps), B +28.6 / +17.4 (22 of 44, +0.8 bps); C8q pick A +39.8 / +35.6 (17 of 37, −8.4 bps), B +16.6 / +45.1 (22 of 41, +3.1 bps). The pooled sign flips between months and between the two cells and the per-coin medians lie between −8.4 and +18.5 bps: no consistent per-fill edge of the kept set. The first README's «tier C in 16 of 16 / 15 of 16 cells» is replaced by the sentences above.

## 5. The 11 cells above the R1 best-of-94 bar (3.03), with the R4 bar (3.35)

The registered rule cannot read them (R2-unmatched parts count toward neither `a_M` nor `b_M`); read by PS-1425 item 4, on the 16-part z, which assumes independent parts (the `r2` / `r3` parts of a phase hold the same fills: not decided; section 12 reads the same cells on one part per month and none of the 11 holds):

| cell | label registered | L4 | z16 R1 | z16 R4 | reading (PS-1425 item 4) | skip share A / B | refused fills A / B (sum of parts) | parts m_p > 0 A / B | m_p median A / B (pp) |
|---|---|---|---|---|---|---|---|---|---|
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | T1 | 10.95 | 8.58 | above both size-matched bars: a direction, not an effect | 0.003 / 0.010 | 39 / 100 | 7 / 8 | +0.15 / +1.21 |
| c4-w240-y80-e50 | T0 grid-wide | T1 | 10.77 | 8.77 | above both size-matched bars: a direction, not an effect | 0.005 / 0.014 | 65 / 134 | 8 / 8 | +0.17 / +0.85 |
| c2-w240-lo70-hi90 | TC (diagnostic band of C1) | T0 | 6.66 | 5.30 | above both size-matched bars: a direction, not an effect | 0.181 / 0.190 | 2174 / 1844 | 4 / 1 | -0.01 / -0.47 |
| c3-w30-q95 | T0 vol-proxy | T0 | 6.59 | 4.87 | above both size-matched bars: a direction, not an effect | 0.112 / 0.128 | 1338 / 1244 | 4 / 5 | -0.00 / +0.14 |
| c1-w30-q90 | TC | T0 | 5.76 | 4.21 | above both size-matched bars: a direction, not an effect | 0.171 / 0.186 | 2055 / 1807 | 3 / 1 | -0.06 / -0.32 |
| c3-w30-q85 | T0 | T0 | 5.38 | 3.97 | above both size-matched bars: a direction, not an effect | 0.171 / 0.194 | 2053 / 1886 | 1 / 1 | -0.13 / -0.20 |
| c3-w30-q70 | T0 | T0 | 5.19 | 3.91 | above both size-matched bars: a direction, not an effect | 0.203 / 0.210 | 2430 / 2046 | 1 / 1 | -0.21 / -0.23 |
| c1-w30-q98 | T0 | T0 | 4.24 | 3.37 | above both size-matched bars: a direction, not an effect | 0.057 / 0.078 | 688 / 758 | 8 / 2 | +0.37 / -0.25 |
| c5-l72-q80 | TC | T0 | 3.25 | 1.86 | not decided (above the R1 bar, not above the R4 bar) | 0.654 / 0.617 | 7838 / 6004 | 0 / 1 | -2.08 / -0.87 |
| c6-n1-k2 | T0 | T0 | 3.24 | 2.35 | not decided (above the R1 bar, not above the R4 bar) | 0.450 / 0.437 | 5395 / 4251 | 0 / 1 | -0.86 / -0.46 |
| c2-w60-lo70-hi90 | TC (diagnostic band of C1) | T0 | 3.18 | 2.80 | not decided (above the R1 bar, not above the R4 bar) | 0.165 / 0.168 | 1976 / 1633 | 0 / 3 | -0.58 / -0.12 |

Cells above the R1 bar 3.03: 11; above the R4 bar 3.35 as well: 8 (16-part z, independent-part assumption; model: with the `r2` = `r3` pairing only (k ≈ 8) the C4 cells and `c2-w240-lo70-hi90` stay above both bars, 2 – 3 of the 8 (the bound needs k > 6.4 for the latter); measured on one part per month: 0 of the 11 hold, C4 5 of 8, the others 0 above both, section 12).

Reading: on the 16-part z 8 of the 11 are above both size-matched bars and 3 are «not decided» (above R1, not R4); **the count 8 is not stated, it assumes independent parts**: on one part per month none of the 11 holds (section 12). «Above the bar» means the cell loses less than a same-count skip, not that it earns: only the two C4 cells (7 – 8 of 8 parts above zero in both months) and `c1-w30-q98` in month A (8 of 8; 2 of 8 in B) have `m_p` > 0 in ≥ 6 of 8 parts of a month. The C3 w30 cells (q70 / q85 / q95, three grid neighbours) refuse 11 – 21 % of fills: q95 costs about nothing (median +0.00 / +0.14 pp, A / B) while q70 / q85 lose 0.13 – 0.23 pp. Per fill, the C3 w30 q95 refused fills earn +0.6 bps (A) and −13.7 bps (B) against +42.8 / +31.6 bps for the kept ones; 1 021 of its 1 338 refused fills in A are against the trend (317 with it).

## 6. Per fill: the net of the refused against the kept fills (the ten picks, both months; spec § 7)

Stored base rows, bps of the position, pooled over the 8 parts of a month; «coins where kept is richer» counts the coins that have both sets (a coin's kept bps per fill minus its refused bps per fill above zero); the dollars last:

| month | cell | refused / kept fills (sum of 8 parts) | net bps per refused / kept fill | coins with both sets | coins where kept is richer | kept − refused per coin, median (bps) | net $ of the refused / kept fills |
|---|---|---|---|---|---|---|---|
| A | c1-w240-q98 | 1370 / 10617 | +63.4 / +34.9 | 26 | 9 of 26 | -26.2 | +4 345 / +18 505 |
| A | c2-w60-lo85-hi95 | 1273 / 10714 | +68.7 / +34.5 | 35 | 12 of 35 | -37.9 | +4 374 / +18 476 |
| A | c3-w30-q95 | 1338 / 10649 | +0.6 / +42.8 | 31 | 13 of 31 | -18.0 | +41 / +22 809 |
| A | c4-w240-y90-e50 | 39 / 11948 | -55.9 / +38.4 | 4 | 3 of 4 | +27.0 | -109 / +22 959 |
| A | c5-l12-q95 | 4557 / 7430 | +66.3 / +20.8 | 34 | 10 of 34 | -21.5 | +15 108 / +7 742 |
| A | c6-n1-k8 | 383 / 11604 | +44.2 / +37.9 | 20 | 13 of 20 | +17.4 | +846 / +22 004 |
| A | c7-w240-q50 | 7983 / 4004 | +36.0 / +42.4 | 41 | 18 of 41 | -9.5 | +14 352 / +8 498 |
| A | c7c-w240-q30 | 1211 / 10776 | +35.2 / +38.5 | 31 | 15 of 31 | -6.7 | +2 130 / +20 720 |
| A | c8-w240-q70-s1 | 8502 / 3485 | +34.6 / +46.7 | 38 | 23 of 38 | +18.5 | +14 719 / +8 131 |
| A | c8q-w240-q70-s1 | 7186 / 4801 | +39.8 / +35.6 | 37 | 17 of 37 | -8.4 | +14 294 / +8 556 |
| B | c1-w240-q98 | 1245 / 8479 | +19.1 / +26.8 | 33 | 12 of 33 | -25.4 | +1 187 / +11 369 |
| B | c2-w60-lo85-hi95 | 1074 / 8650 | -1.7 / +29.2 | 34 | 14 of 34 | -31.5 | -94 / +12 650 |
| B | c3-w30-q95 | 1244 / 8480 | -13.7 / +31.6 | 34 | 15 of 34 | -10.0 | -855 / +13 411 |
| B | c4-w240-y90-e50 | 100 / 9624 | -282.9 / +29.0 | 6 | 4 of 6 | +55.2 | -1 414 / +13 971 |
| B | c5-l12-q95 | 3535 / 6189 | +5.5 / +37.5 | 34 | 16 of 34 | -18.7 | +964 / +11 592 |
| B | c6-n1-k8 | 442 / 9282 | -20.1 / +28.0 | 17 | 6 of 17 | -56.7 | -444 / +13 000 |
| B | c7-w240-q50 | 6861 / 2863 | +31.4 / +12.5 | 43 | 21 of 43 | -8.5 | +10 766 / +1 790 |
| B | c7c-w240-q30 | 732 / 8992 | +11.1 / +27.0 | 22 | 14 of 22 | +8.3 | +405 / +12 151 |
| B | c8-w240-q70-s1 | 7339 / 2385 | +28.6 / +17.4 | 44 | 22 of 44 | +0.8 | +10 482 / +2 075 |
| B | c8q-w240-q70-s1 | 6581 / 3143 | +16.6 / +45.1 | 41 | 22 of 41 | +3.1 | +5 465 / +7 091 |

Reading by counts (the pooled per-fill figure is dominated by the coins with many fills, so the per-coin view is printed beside it): pooled, the kept fills earn more per fill than the refused ones in 5 of 10 picks in month A (C3, C4, C7, C7c, C8) and in 8 of 10 in month B (the refused are richer in C7 and C8 only); in both months the kept are richer for C3, C4, C7c, and the refused are richer in both months for none. Per coin, the median of (kept − refused) is above zero in both months for C4 and C8 only and below zero in both months for C1, C2, C3, C5, C7 (so for C3 the pooled and the per-coin views disagree: the pooled +42.8 / +31.6 bps of the kept fills against +0.6 / −13.7 of the refused sits on a few coins, the median coin has the refused richer by 18.0 / 10.0 bps). C4 is the one cell where both views agree and the refused fills are negative (−55.9 bps in A on 39 fills, −282.9 bps in B on 100 fills against +38.4 / +29.0), on 4 and 6 coins. For C8 / C8q see section 4.

## 7. What the by-chance label count 0 / 0 can and cannot see

Observed T1 – T3 = 0; in 500 R1 draw-grids and 500 R2 draw-grids the count of T1 – T3 is 0 in each (p95 0): «what chance gives», `chance.csv`. **It is vacuous** (the critic's FN4; PS-1425 item 5): H1 / H2 need `a_M` or `b_M` ≥ 6, and a part with R2 size-unmatched counts toward neither, so for the observed grid and for the draw-grids alike H1 / H2 are out of reach wherever R2 is unmatched (1 054 of 1 414 cell-parts; C1, C2, C3, C6, C7, C7c have no cell-month with ≥ 6 matched parts). «0 observed, 0 by chance» therefore reads «the registered rule could not see», not «chance gives no T1». It cannot see: any T1 under the R1 + R4 reading (2 observed, `L4`); the draw-grids were read under PS-1424 only, R4 draws are not added (PS-1425 item 5). **Not counted, and not planned from these draws: the by-chance count of `L4` T1 cells** (A2 = PS-1426, superseded by A3 before it was computed). The stored R1 and R4 draws are keyed by the part label, so the `r2` / `r3` parts and the four phases get independent draws while the observed parts hold the same fills; a draw-grid read with the `L4` rule would rarely put ≥ 6 of 8 parts above a p95 (model: ≈ 0.09 null T1 cell-months of 188 for independent parts, 9.4 for fully dependent ones, critic's FN1), so the count would be biased low and mislead. It needs a null that keeps the cross-part dependence (not registered, a development path: one calendar-time circular shift of the coin's gate-minute mask per (draw, coin, month) shared by the 8 parts, accepted when the refused count is within ±20 % of the cell's). What A3 gives instead is section 12: the bar's own 5 % per choice on one part per month. What it can see: the two C4 cells stand above the best-of-94 bars of both size-matched controls (z16 8.58 / 8.77 on R4 against the bar 3.35; 10.95 / 10.77 on R1 against 3.03).

## 8. Checks (spec § 9)

| check | result |
|---|---|
| E0 base with the gate off = stored | 16 of 16 parts equal (`rows.f64`, `m.f64`, `cells.txt`) |
| E1 causality | month A 231 gate minutes, month B 209: 0 features differ, 0 thresholds differ (`e1-A/B.txt`) |
| gate rerun with the checks binary | fills and gate files equal the stored ones in 1 504 of 1 504 files per month; comparator gates equal 80 / 80 and 32 / 32 per month |
| E6 skip share | 15 cells refuse > 80 % of fills in a month (C7 q30 and C8 / C8q wide cells: flagged in `curves.md`); 7 empty cells (C4 e25 ×6 and c4-w120-y90-e50), not read |
| E8 overlap | among the ten picks 17 pairs (month A) and 21 pairs (month B) of 45 share ≥ 70 % of the smaller refused set (`overlap-A/B.csv`): C7, C8 and C8q are ONE measure (Jaccard C7–C8 0.69 / 0.73, C8–C8q 0.70 / 0.68 in A / B); C1, C3, C4, C6, C7c refused sets lie 88 – 100 % inside C7 / C8 in month B; `spearman-A/B.csv` per coin and window. The ten concepts are not ten independent trials |
| E9 edge | 13 059 of 672 934 refused and 29 429 of 2 040 834 all fills lie in the first 1 s after a minute boundary; 1 509 verdicts flip when the previous minute's bars are used (0.07 % of fills, 0.22 % of refused) |
| E2 A | 8 parts: rows equal 8, cells equal 8, `m.f64` of the non-empty coins equal 8; 11987 fills, 2986 refused at the 25th-percentile `natf` floor |
| E2 B | 8 parts: rows equal 8, cells equal 8, `m.f64` of the non-empty coins equal 8; 9724 fills, 2419 refused at the 25th-percentile `natf` floor |
| E3 A | 72 part-draws (3 picks × 3 R1 draws × 8 parts), 3852 coin-parts, 43191 removed fills: money over a cent 0, drawdown over a cent 0 |
| E3 B | 72 part-draws (3 picks × 3 R1 draws × 8 parts), 4266 coin-parts, 36354 removed fills: money over a cent 0, drawdown over a cent 0 |
| E4 A | 80 cell-parts (10 picks × 8), 3725 coin-cells over a cent: 0 |
| E4 B | 80 cell-parts (10 picks × 8), 4146 coin-cells over a cent: 0 |
| E5 (both months) | 2040834 fill-readings (94 cells × 16 parts): refused at the print second 672934, at the decision second 672946, print only 296, decision only 308: differ 604 (0.00030); tiers of the picks equal in 10 of 10 |
| E7 (C7c / C8 / C8q picks, both months) | 65133 fill-readings: S_W = 0 in 19104 (0.293), S_W ≥ s in 45858 (0.704), between 0, unknown 171 (0.003) |
| E7 (all 22 C7c / C8 / C8q cells, both months) | 477642 cell-fill readings: S_W = 0 in 0.455, S_W ≥ s in 0.446, between 0.096, unknown 0.003 (the W = 240, s = 1 picks alone are in the row above) |
| r3-short | 6657 coin-parts with a refusal (r3 A 2589, B 2615; r3b A 710, B 743): short 0, missing fills 0 |

Not built from § 7: the per-coin Sharpe, MFE / MAE, best / worst position (the tables carry Δ net, Δ drawdown, refused counts, with / against-trend counts in `cells.csv`, the per-fill net); `by-coin` is one file per month with a `cell` column. Built since the first README: the net of the refused fills themselves (section 6).

## 9. The registered reading (PS-1424; R2-based), kept for the record

By concept (counts; the unit is the cell × month, the parts are a consistency check, not 8 samples). «below the R2 p5» is the registered `C` tier: read it with section 1 (R2 is size-unmatched in 1 054 of 1 414 cell-parts):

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

The ten registered best cells (the month-B pick of each concept; both months, counts of parts of 8; `parts above the bar (a)` is the registered one, which drops R2-unmatched parts; the R1 + R4 view is in sections 2 and 4):

**Month A**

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

**Month B**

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

Per coin in % of the coin's capital: files `by-coin-A.csv`, `by-coin-B.csv` (cell × coin: parts, refused fills, base and cell net %, Δ net pp min / median / max over the parts, parts up / down by ≥ 1 pp, Δ drawdown pp, `$` last) and `coin-classes-A/B.csv` (coins that rise / fall / mixed / untouched, the registered ≥ 6 of 8 rule): for the picks the coins that **fall** outnumber the coins that rise in every cell that touches more than 40 coins (C7 A 22 / 5, C8 A 22 / 4, C8q A 25 / 5, C5 A 22 / 2; B 16 / 2, 15 / 2, 14 / 5, 12 / 5). Drawdown: the worst coin's drawdown is below the base's in ≥ 6 of 8 parts in both months for 33 of 94 cells (C5 9, C8 8, C7 6, C8q 6), below the nulls' p5 (`b_M`) in ≥ 6 parts in both months for **0 of 94**: the drawdown falls no more than a random skip of the same count gives. R3 / R3b: every one of the ten picks carries the suffix `vol-proxy`; R3 is beaten in ≥ 6 of 8 parts only by c2 (A 6), c3 (B 7), c5 (B 8), c8 (B 6), c8q (B 7), each in one month (`r3.csv`); R3 ranks the month's fills by `natf` over the whole month (not causal), so «vol-proxy» reads «not separated from volatility», not «no trend effect».

## 10. The critic's items (`docs/research/reviews/tk1125-critic-2026-12-19-trend-filter-result.md`, FIX) → the line that answers each

| item | answered in |
|---|---|
| FP1 «C8 / C8q lose beyond the random controls in 16/16, 15/16» is an R2 size artefact | section 4 (z16 R1 −0.37 / +0.39 at the picks, 12 of 16 cells below −3.03, R4 below the p5 in 0 of 8 parts at the picks), section 1 (why); answer 1 |
| FP2 TC = «hurts beyond chance» for 51 of 74 cells only through unmatched parts; the sentence «`C` stays valid» is wrong | section 1: 51 C-R2 only, 10 C-R1 only, 12 C-R4; matched-only C 23; the sentence withdrawn |
| FP3 C4: one observation, two coins, degenerate R2, positions not fills | sections 2 and 3: 4 – 6 distinct `m_p` values per month, QUSDT / B2USDT / AINUSDT per coin, R2 median refused 0 in 16 of 16 parts (y90), refused fills per part and at most 9 / 14 distinct |
| FN1 the C4 selection split passes | section 3 (only C4 of 10 passes) |
| FN2 11 cells above the R1 bar, «not decided» | section 5, with the R4 z (8 above both, 3 not decided) |
| FN3 the per-fill answer to «это наше» not built | section 6 (the ten picks, both months) and the last paragraph of section 4 |
| FN4 the chance count 0 / 0 is vacuous | section 7 |
| Verdict 1 – 4 (README and Chronicle wording) | this README; Chronicle result entry **L-1028** (corrects the wording of L-1027, whose registered counts stand) |
| Verdict 5 the size-matched clustered control, registered | PS-1425, R4 (section 1); cost 49.8 s + 2.5 s measured |
| Verdict 6 the per-fill table | section 6 |
| Verdict 7 E2, E3, E4, E5, E7, `r3-short` run; SPEC header «v4» | section 8 (all run, nothing beyond a cent; labels no longer «provisional» on those checks); `SPEC.md` header corrected to v5 |
| Development paths (C3 w30 as a lever, direction-aware C3, C4 on the earlier months, C8a coin-absolute quietness) | the last section |

### Second reading (`docs/research/reviews/tk1125-critic-2026-12-19-trend-filter-result-2.md`, FIX) → the line that answers each

| item | answered in |
|---|---|
| FP1 z16 and the best-of-94 bars assume 16 independent parts; the `r2` / `r3` parts of C4 are equal | status line, answers 2, sections 5, 7, 11; measured on one part per month in section 12 (C4 5 of 8 choices, 0 of 87 cells hold) |
| FP1.2 «≥ 6 of 8 parts» is about «≥ 3 of 4» | status line and section 12 (the four `r2` choices carry the lower z; `r3` choices pass) |
| FP3 «two T1 cells» is one finding; the y80 month-A H1 is a knife edge | status line, answer 2, section 2, section 11: one C4 setting at two nested thresholds; AINUSDT +1.37 vs +0.94 pp |
| FN1 the `L4` by-chance count from the present draws would be biased low | section 7: not counted, not planned from these draws; A2 superseded by A3 |
| FN2 the reading on one part per month | section 12 (A3, PS-1427) |
| FIX 1 amendment before computing | A3 = PS-1427 registered before the run (A2 = PS-1426 never computed) |
| FIX 2 wording «`L4` T1, an amendment reading, registered label T0» | status line, answer 2, sections 2 and 11 |
| FIX 3 episodes, not fills | section 12 (episodes table): QUSDT, B2USDT 1 episode each in B; AINUSDT 2 within 5 s in A |
| FIX 4 section 7 and path (d) | section 7 and section 11 (d) |
| «8 of 11 above both bars» → 2 – 3 | section 5: not stated; model 2 – 3, measured 0 of 11 hold |

## 11. What works and why, caveat, what to try next (a direction, not a closure)

**What works (best variant first).** C4 at W = 240 (y90 / y80, e50; `L4` T1 as an amendment reading written after C4 was seen, registered label T0; not decided on one part per month): cancelling entries while the coin drifts a lot and the path is jagged cancels 0.3 – 1.4 % of fills, raises the money in 7 – 8 of 8 parts and is above both bars in 6 of 8 parts in each month (pooled z16 on R4 8.58 / 8.77, bar 3.35; on R1 10.95 / 10.77, bar 3.03; these 16 parts are not independent); on one part per month it is above both bars in 5 of 8 choices (z of the pair 3.67 – 6.48 against the bars 3.3 – 3.7 in the `r3` choices and `r2`-ph500, 1.96 – 4.01 in `r2`-ph0 / ph250 / ph750), needs 6, so «not decided» (section 12). The per-fill table says why in counts: the refused fills are negative (−55.9 bps A, −282.9 bps B) against +38.4 / +29.0 for the kept. Mechanism (догадка, not tested): fills that enter during a large drift on a jagged path lose per fill, and the cell cancels exactly those few. **The one caveat that changes the decision:** month B stands on two coins and two episodes (QUSDT 2026-09-26 08:51, B2USDT 2026-09-23 09:29: +1 484 $ of +1 414 $; y90 holds 7 episodes on 6 coins in B), month A on one coin (AINUSDT, two entries within 5 s on 2026-10-26; y90 5 episodes on 4 coins, y80 12 on 8), the y80 month-A H1 is a knife edge on AINUSDT (+1.37 vs +0.94 pp around the 1 pp line), the 8 parts are 4 – 6 distinct values, y90 does not beat the volatility-burst comparator R3b in any part (0 of 8 in both months), and the by-chance count of `L4` T1 cells is not computed (it needs a null that keeps the cross-part dependence, section 7). It is a pointer for two earlier months, not a rule.
**What does not work.** Cancelling while the coin trends or is flat in any of the ten ways lowers the money together with the count: of the 73 registered TC cells 61 are not shown to lose beyond a clustered same-count skip (51 not separated from fewer fills, 10 not decided), 12 do (C5 L = 6 / 12 h in A, C8 / C8q W = 120, C6 n4-k4, C4 w60-y90; each in one month). The owner's keep set at W = 240 loses what fewer fills lose and its refused fills earn about what the kept fills earn per fill. C3 w30 (skip short straight trends) is the gentlest cell above the bars: it cancels 11 – 21 % of fills, q95 at a median money change of −0.00 / +0.14 pp (A / B).
**To try next:** (a) C4 W = 240 on two earlier months (14.07 – 13.08, 14.08 – 13.09: the conditional step of the spec; the critic reads whether that use is allowed), counting events and coins, not fills; (b) C3 w30 q95 as a lever on capital or size, not on money (its refused fills earn +0.6 / −13.7 bps per fill, 11 – 13 % of fills, 76 % against the trend in A), and the direction-aware C3 cell (against-trend only, spec § 13 step 4); (c) C8a, the coin-absolute quietness named in spec § 3, since `Qt_W` is relative to the coin's recent past and may not be his «ровно»; (d) a null that keeps the cross-part dependence (one calendar-time circular shift of the coin's gate-minute mask per (draw, coin, month), shared by the 8 parts, size-matched within ±20 %), which serves the `L4` by-chance count and every later grid of this kind; the registered conditional step (C4 W = 240 on 14.07 – 13.08 and 14.08 – 13.09) covers the y90 pick only, y80 there needs its own registration; (e) the market-wide (BTC) trend concept; (f) the critic reads this README, `r4.csv` and `run/checks-tables.md` before any sentence goes to the owner.

## 12. One part per month (amendment A3 = PS-1427, registered before it ran; it supersedes A2 = PS-1426, which was never computed)

Why: the stored draws are keyed by the part label, the observed `r2` / `r3` parts of a phase hold the same fills (C4 month B: `m_p` identical in both bases in all four phases), so a 16-part z, the best-of-94 bars built on it and the «≥ 6 of 8 parts» counts treat near-copies as independent. A choice = (base, phase): the pair (`A-<base>-<phase>`, `B-<base>-<phase>`), one part per month, two parts that never share calendar time; 8 choices. Per choice and control (R1, R4): the z of the pair standardised on the cell's own draws of the pair, the best-of-94 bar of that statistic over the 87 usable cells (an independent permutation per cell, its own seed tag), «above both» = above in R1 and in R4, `n_both` = the number of choices above both, «holds» = `n_both` ≥ 6. The 8 choices share fills, so `n_both` is a robustness count, not a probability; the bar's own false-alarm rate is 5 % per choice. The 16-part bars are reproduced by the same code (R1 3.028, R4 3.346). Code `alpha-wick regimer4pair` (`src/wickwalk/regimer4pair.rs`), `regimecheck --check episodes`; binary md5 34c80dde10f62836cfa27af67d811675 (`/data/tk1125/trend-filter/bin/alpha-wick-a3`); outputs `run/a3/` (`r4-pair.csv`, `r4-pair-cells.csv`, `r4-pair-bars.csv`, `r4-pair.md`, `episodes-A/B.csv`, `episodes-A/B-runs.csv`); wall (измерено): pair reading 2.4 s, episodes 0.1 s, unit 2.55 s (one process).

Result (измерено): **no cell holds: 0 of 87 usable cells have `n_both` ≥ 6; the two C4 cells have `n_both` = 5 and every other cell 0** (only 4 of the 87 cells are above the R1 bar in any choice: the two C4 cells 6 of 8, `c3-w30-q95` 2, `c2-w240-lo70-hi90` 1; above the R4 bar only the two C4 cells, 5 of 8). By the registered reading of A3 item 7 («supported» ≥ 6, «not supported» ≤ 3, between = «not decided») C4 is **not decided**: five choices above both bars (z of the pair 3.67 – 6.48 against the bars 3.3 – 3.7), `r2`-ph0 and ph250 below both (z 1.96 – 3.06 against 3.4 – 3.8), `r2`-ph750 above the R1 bar and below the R4 bar. The R4 bars of the four `r2` choices (3.59 – 3.77) are higher than those of the four `r3` choices (3.31 – 3.58); the four `r3` choices are the same wick events at four grid phases, so «5 of 8» is not five independent passes.

By chance, per choice and control (the bar's construction): the share of draw-grids with ≥ 1 cell above the bar is 0.050 in all 16 rows, with ≥ 2 cells 0.000 – 0.004. Observed cells above the bar: 2 in 9 of the 16 rows (the two nested C4 cells), 3 in two R1 rows, 1 in one, 0 in four. The reading words of PS-1424 § 5 (5) are printed per row; because the p95 of an integer count with P(≥ 1) = 0.05 is interpolated to 0.05, an observed count of 1 reads «more than chance» only at the bar's own 5 % level, and the count 2 is the nested pair (one hit counted twice): no row says more than «a cell above a 5 % bar»; the count of 2 against the share ≥ 2 of 0.000 – 0.004 is the nested pair and is read as one hit.

**Bars and the cells above them, per choice and control** (one part per month; `bar` = best-of-94 of the pair z; «above» = observed cells; chance = draw-grids of the same 500 draws read through the same permutations):

| choice | control | bar | cells above (observed) | chance mean | share of draw-grids with ≥ 1 / ≥ 2 | reading (PS-1424 § 5 (5)) |
|---|---|---|---|---|---|---|
| r3-ph0 | R1 | 3.45 | 2 | 0.050 | 0.050 / 0.000 | more than chance |
| r3-ph0 | R4 | 3.58 | 2 | 0.054 | 0.050 / 0.004 | more than chance |
| r3-ph250 | R1 | 3.35 | 3 | 0.052 | 0.050 / 0.002 | more than chance |
| r3-ph250 | R4 | 3.33 | 2 | 0.050 | 0.050 / 0.000 | more than chance |
| r3-ph500 | R1 | 3.33 | 2 | 0.054 | 0.050 / 0.004 | more than chance |
| r3-ph500 | R4 | 3.37 | 2 | 0.050 | 0.050 / 0.000 | more than chance |
| r3-ph750 | R1 | 3.70 | 2 | 0.052 | 0.050 / 0.002 | more than chance |
| r3-ph750 | R4 | 3.31 | 2 | 0.050 | 0.050 / 0.000 | more than chance |
| r2-ph0 | R1 | 3.40 | 0 | 0.050 | 0.050 / 0.000 | what chance gives |
| r2-ph0 | R4 | 3.70 | 0 | 0.050 | 0.050 / 0.000 | what chance gives |
| r2-ph250 | R1 | 3.46 | 1 | 0.050 | 0.050 / 0.000 | more than chance |
| r2-ph250 | R4 | 3.77 | 0 | 0.050 | 0.050 / 0.000 | what chance gives |
| r2-ph500 | R1 | 3.49 | 2 | 0.052 | 0.050 / 0.002 | more than chance |
| r2-ph500 | R4 | 3.59 | 2 | 0.054 | 0.050 / 0.004 | more than chance |
| r2-ph750 | R1 | 3.41 | 3 | 0.050 | 0.050 / 0.000 | more than chance |
| r2-ph750 | R4 | 3.66 | 0 | 0.054 | 0.050 / 0.004 | what chance gives |

**The two C4 cells, per choice** (z of the pair of parts, A and B of one `<base>-<phase>`):

| cell | choice | z R1 | bar R1 | z R4 | bar R4 | above R1 | above R4 | above both |
|---|---|---|---|---|---|---|---|---|
| c4-w240-y80-e50 | r3-ph0 | 5.66 | 3.45 | 4.63 | 3.58 | true | true | true |
| c4-w240-y80-e50 | r3-ph250 | 4.55 | 3.35 | 3.67 | 3.33 | true | true | true |
| c4-w240-y80-e50 | r3-ph500 | 6.04 | 3.33 | 5.36 | 3.37 | true | true | true |
| c4-w240-y80-e50 | r3-ph750 | 6.06 | 3.70 | 4.54 | 3.31 | true | true | true |
| c4-w240-y80-e50 | r2-ph0 | 2.88 | 3.40 | 2.36 | 3.70 | false | false | false |
| c4-w240-y80-e50 | r2-ph250 | 3.04 | 3.46 | 2.05 | 3.77 | false | false | false |
| c4-w240-y80-e50 | r2-ph500 | 4.56 | 3.49 | 4.05 | 3.59 | true | true | true |
| c4-w240-y80-e50 | r2-ph750 | 3.89 | 3.41 | 2.91 | 3.66 | true | false | false |
| c4-w240-y90-e50 | r3-ph0 | 5.73 | 3.45 | 4.81 | 3.58 | true | true | true |
| c4-w240-y90-e50 | r3-ph250 | 5.08 | 3.35 | 3.84 | 3.33 | true | true | true |
| c4-w240-y90-e50 | r3-ph500 | 6.34 | 3.33 | 5.50 | 3.37 | true | true | true |
| c4-w240-y90-e50 | r3-ph750 | 6.48 | 3.70 | 4.66 | 3.31 | true | true | true |
| c4-w240-y90-e50 | r2-ph0 | 2.72 | 3.40 | 2.20 | 3.70 | false | false | false |
| c4-w240-y90-e50 | r2-ph250 | 3.06 | 3.46 | 1.96 | 3.77 | false | false | false |
| c4-w240-y90-e50 | r2-ph500 | 4.44 | 3.49 | 3.96 | 3.59 | true | true | true |
| c4-w240-y90-e50 | r2-ph750 | 4.01 | 3.41 | 2.89 | 3.66 | true | false | false |

**The 11 cells above the 16-part R1 bar, and the ten picks, by `n_both`** (choices of 8 above both bars; «holds» = ≥ 6):

| cell | z16 R1 | z16 R4 | choices above R1 | above R4 | above both (`n_both`) | holds |
|---|---|---|---|---|---|---|
| c1-w30-q90 | 5.76 | 4.21 | 0 | 0 | 0 | false |
| c1-w30-q98 | 4.24 | 3.37 | 0 | 0 | 0 | false |
| c2-w60-lo70-hi90 | 3.18 | 2.80 | 0 | 0 | 0 | false |
| c2-w240-lo70-hi90 | 6.66 | 5.30 | 1 | 0 | 0 | false |
| c3-w30-q70 | 5.19 | 3.91 | 0 | 0 | 0 | false |
| c3-w30-q85 | 5.38 | 3.97 | 0 | 0 | 0 | false |
| c3-w30-q95 (pick) | 6.59 | 4.87 | 2 | 0 | 0 | false |
| c4-w240-y80-e50 | 10.77 | 8.77 | 6 | 5 | 5 | false |
| c4-w240-y90-e50 (pick) | 10.95 | 8.58 | 6 | 5 | 5 | false |
| c5-l72-q80 | 3.25 | 1.86 | 0 | 0 | 0 | false |
| c6-n1-k2 | 3.24 | 2.35 | 0 | 0 | 0 | false |
| c1-w240-q98 (pick) | -1.51 | -1.12 | 0 | 0 | 0 | false |
| c2-w60-lo85-hi95 (pick) | -0.61 | -0.37 | 0 | 0 | 0 | false |
| c5-l12-q95 (pick) | -4.44 | -2.97 | 0 | 0 | 0 | false |
| c6-n1-k8 (pick) | 1.95 | 1.47 | 0 | 0 | 0 | false |
| c7-w240-q50 (pick) | 0.58 | 0.42 | 0 | 0 | 0 | false |
| c7c-w240-q30 (pick) | -1.69 | -1.23 | 0 | 0 | 0 | false |
| c8-w240-q70-s1 (pick) | -0.37 | -0.29 | 0 | 0 | 0 | false |
| c8q-w240-q70-s1 (pick) | 0.39 | 0.31 | 0 | 0 | 0 | false |

Cells with `n_both` ≥ 6: 0 of 87 usable cells; with `n_both` ≥ 1: 2.

**Episodes of the two C4 cells** (episode = a maximal run of consecutive refused fills of the coin in its entry-time order; distinct = the runs' [first, last] intervals of the 8 parts merged where they overlap; the span column is last − first refused entry over the 8 parts):

| month | cell | coins with a refusal | refused fills per part (min / median / max, summed over coins) | distinct episodes (sum over coins) | the coins of the largest money change |
|---|---|---|---|---|---|
| A | c4-w240-y90-e50 | 4 | 6 / 6 / 7 | 5 | see per-coin table |
| A | c4-w240-y80-e50 | 8 | 12 / 12 / 13 | 12 | see per-coin table |
| B | c4-w240-y90-e50 | 6 | 13 / 14 / 18 | 7 | see per-coin table |
| B | c4-w240-y80-e50 | 10 | 16 / 20 / 25 | 14 | see per-coin table |

| month | cell | coin | parts with a refusal | refused fills per part min / median / max | runs per part min / median / max | distinct episodes | first – last refused entry (UTC) |
|---|---|---|---|---|---|---|---|
| B | c4-w240-y80-e50 | B2USDT | 8 | 3 / 3 / 5 | 1 / 1 / 1 | 1 | 2026-09-23 09:29:01 – 2026-09-23 09:29:02 |
| B | c4-w240-y80-e50 | QUSDT | 8 | 2 / 2 / 3 | 1 / 1 / 1 | 1 | 2026-09-26 08:51:19 – 2026-09-26 08:51:19 |
| B | c4-w240-y90-e50 | B2USDT | 8 | 3 / 3 / 5 | 1 / 1 / 1 | 1 | 2026-09-23 09:29:01 – 2026-09-23 09:29:02 |
| B | c4-w240-y90-e50 | QUSDT | 8 | 2 / 2 / 3 | 1 / 1 / 1 | 1 | 2026-09-26 08:51:19 – 2026-09-26 08:51:19 |
| A | c4-w240-y80-e50 | AINUSDT | 8 | 2 / 2 / 2 | 2 / 2 / 2 | 5 | 2026-10-26 16:34:34 – 2026-11-01 21:12:23 |
| A | c4-w240-y90-e50 | AINUSDT | 8 | 1 / 1 / 1 | 1 / 1 / 1 | 2 | 2026-10-26 16:34:34 – 2026-10-26 16:34:39 |

Not done here: the by-chance count of the `L4` labels (a null that keeps the cross-part dependence is needed, section 7); the per-fill and per-coin tables were not repeated; the registered conditional step on the two earlier months is not run. A direction, not a verdict; the critic has not read this section («моё рассуждение, не вердикт»).

## Files

Chronicle: result entries **L-1028** (registered counts and wording of the first result: L-1027) and the A3 result entry **L-1029** (corrects the wording of L-1028), prereg PS-1424, amendment PS-1425 (A1), PS-1426 (A2, superseded, never computed), PS-1427 (A3).

`run/` (this directory): `labels.csv` (94 cells, registered tiers and labels), `r4.csv`, `r4-by-part.csv` (R4 reading: `L4`, the support words, z16 on R1 / R4, the bars), `by-part.csv` (cell × part: `m_p`, the bars, drawdowns, unmatched), `cells.csv`, `curves.md` (titration per concept), `chance.csv`, `split.csv`, `r3.csv`, `labels.md`, `by-coin-A/B.csv`, `coin-classes-A/B.csv`, `overlap-A/B.csv`, `spearman-A/B.csv`, `common-A/B.csv`, `e1-A/B.txt`, `wall-A/B.txt`; `checks/` (`e2` – `e5`, `e7`, `perfill`, `r3short`, `labels-dec*.csv`, `wall.txt`); `checks-tables.md` (the rendered check tables, the R4 tables, the list of the 63 changed labels); `readme-fragments.md` (the tables of this README, by `trend_filter_final_tables.py`); `t1-qusdt-b2usdt-by-part.csv` (refused fills per part of the two coins, from `regime-B/<part>/gate-<cell>.csv` on srv); `a3/` (A3: `r4-pair.csv`, `r4-pair-cells.csv`, `r4-pair-bars.csv`, `r4-pair.md`, `episodes-A/B.csv`, `episodes-A/B-runs.csv`, `readme-fragments.md`, `wall.txt`; the tables by `tools/p42/tk1125/trend_filter_a3_tables.py`).
