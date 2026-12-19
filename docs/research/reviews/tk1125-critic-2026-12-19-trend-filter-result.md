# TK-1125 critic: trend filter result (PS-1424, L-1027) — FIX

Read: branch `t3/tk1125-trend-filter-regime-grid` @ e136e9901 (git show, no checkout): `kb/task/TK-1125/trend-filter/README.md`, `SPEC.md` (= PS-1424 text), `run/labels.csv`, `by-part.csv`, `split.csv`, `by-coin-A/B.csv`, Chronicle L-1027, `src/wickfit/regime.rs`, `regime_run.rs`, `src/wickwalk/regimelabels.rs`. Counts below are recomputed from the run's CSVs (measured).

Owner words: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «я вроде говорил что если идёт ровно и даёт пики это наше» · «пусть критик посмотрит … и на новые все штуки проверит».

**Scope vs owner words:** in scope. 10 concepts × 94 cells titrated (his «несколько концепций … протитровать»); his keep regime tested as C8 / C8q. One sentence about his regime is wrong (FP1); the direct answer to «это наше» (money per kept fill against money per refused fill) was not built (FN3).

**Speed first:** the run took 20.5 min (measured), under the 38 – 51 min model; grid 1.98 cell-walks/s, null 19 085 part-draws/s. The fix of item 5 only thins stored rows (no walks): 94 × 16 × 500 = 752 000 part-draws, ≈ 40 s at the measured null speed (модель).

## What holds

* **Labels = the registered rule.** `month_tier` (regimelabels.rs:94–131) is § 8 word for word: `a_M` and `b_M` skip size-unmatched parts, `C` = `m_p` < R2 p5 in ≥ 6 of 8 parts over ALL parts, `TX` needs H1 / H2, so TX = 0 and T1–T3 = 0 follow mechanically from the unmatched counts. Recounted: 74 cells reach `C` in some month (73 TC + `c4-w120-y90-e50` shown as empty).
* **No look-ahead in the gate.** `gate_pos` (regime_run.rs:150) takes `m = floor((t_in − 4 ms − T0) / 60 000)`; `feat_at(i)` reads bars `< i` only (`window`: `R = ln(c[i−1]/c[lo−1])`, `P = Σ_{lo}^{i−1}|r|`, `N = natr[lo]`; `hour`: last complete hour `m/60 − 1`; `sliding_extreme`: window `[j−len, j−1]`). Thresholds are taken from `[fit_lo, fit_hi)`, where the last minute reads bars before the month starts. E1 found 0 differences. E9: 1 509 verdicts flip with a one-minute delay (0.22 % of refused fills).
* **Formulas, two concepts spot-checked against § 3–4.** C4: `ge(Y, Q_qy) ∧ le(ER, Q_qe)`. C8q: `¬(le(Qt, Q_q) ∧ S ≥ s)`. The median runs over the W true ranges `[i−W, i−1]` divided by `natr[i−W]`. Under the unknown rule a fill is refused only when a conjunct is known false (Tri `and` F-dominant, `negate(U) = U`). C7c: `flat ∧ S = 0`. All match.
* **Money goes with the count.** In 1 001 of 1 504 cell-parts the R1 p95 is below 0: skipping the same number of random fills loses money. This supports the README's mechanism (labelled догадка).

## False positive

1. **«C8 / C8q lose money beyond the random controls in 16/16 (A) and 15/16 (B)» is mostly a control artefact.** R2 removes about half the cell's fills: its median refused count is 430 – 544 against the cell's 845 – 1 157 at the C8 pick. Eight C8 / C8q cell-months count as «matched» only because the cut-off is 0.5. Against the size-matched R1, the two picks lose what a random skip of the same count loses: z16 −0.37 (C8) and +0.39 (C8q). Against R1, 12 of 16 C8 / C8q cells are below −3.03 (all w120, plus w240 s3). But R1 is too narrow for a rule whose fills come in clusters (spec § 6), so these z values are inflated in both directions: across the 87 non-empty cells, mean −1.99 and sd 4.67. The correct sentence: keeping only «ровно и даёт пики» loses money because it trades 60 – 97 % fewer fills (0 of 8 parts above zero at the picks). Per fill, the kept set is no richer than a random set of the same size at W = 240. At W = 120 it may be poorer, but that is not decided by a narrow control.
2. **TC as «the cell hurts beyond chance».** 51 of the 74 C-tier cells are C only through size-unmatched parts. Counting `C` on matched parts only leaves 23 cells, all in C5 / C8 / C8q, and even those are matched at about half size. The rule drops unmatched parts from `a_M` / `b_M` but keeps them in `C`. That asymmetry pushes the reading towards «hurts». The README sentence «their `C` reading, which does not use `a_M`, stays valid» is wrong for C1, C2, C3, C6, C7, C7c.
3. **C4 «money change > 0 in 7 and 8 of 8 parts, above the bar in 6 and 8».** At C4 the r2 and r3 bases give identical `m_p` (B: 0.859267, 1.310570, 1.124185, 1.301733 in both bases). The 8 parts are at most 4 distinct values from one fill set, so this is one observation. Month B is QUSDT (18 refused fills over 8 parts, +2.23 pp, +1 184 $) and B2USDT (28 fills, +1.06 pp, +300 $): a few positions. Month A: 4 coins, all mixed, +109 $. R2 refuses a median of 0 fills in 16 of 16 parts, so its sd is near 0 and its z (33.8 / 35.1) is degenerate. The «grid-wide» label and the split pass rest on R1 alone.

## False negative

1. **The registered selection split passes for C4** (`split.csv`: `c4-w240-y90-e50 passes=true`, z_A R1 5.96 > 2.56, R2 10.40 > 2.83, sign agrees). Neither the README nor L-1027 states it. It must be stated, with the caveat of FP3.
2. **The upside under the size-matched control is not reported.** 11 non-empty cells exceed the R1 best-of-94 bar of 3.03: C3 w30 q70 / q85 / q95 (5.19 / 5.38 / 6.59, three grid neighbours), C1 w30 q90 / q98 (5.76 / 4.24), C2 w240 lo70 (6.66), C2 w60 lo70 (3.18), C4 w240 ×2 (10.8 / 11.0), C5 l72 q80 (3.25), C6 n1 k2 (3.24). The registered rule cannot read them, and R1 is narrow for clustered rules, so the honest word is «not decided», not «no effect». C3 w30 q95 refuses 11 – 13 % of fills, and its money change is −0.00 / +0.14 pp (median, A / B). Its refused fills earn about zero while a random skip of that size costs money. 1 021 of its 1 338 refused fills in A are against the trend.
3. **The per-fill answer to «это наше» is not built.** Spec § 7 asks for «the net % of the REFUSED fills» (the money per refused fill against the money per kept fill, per coin). This is the direct test of whether the flat-with-spikes fills earn more than the rest. The run printed only Δ net.
4. **The chance count 0 / 0 is vacuous.** H1 / H2 are out of reach for most cells in the observed grid and in the draw-grids alike, so «what chance gives» carries no information. The reading should say «the registered rule could not see».

## Per coin, % of the coin's capital (Δ net, median over parts; coins with ≥ 1 refused fill)

| cell | month | coins | Δ net pp min / p25 / median / p75 / max | rise / fall / mixed | Δ $ |
|---|---|---|---|---|---|
| c8-w240-q70-s1 | A | 55 | −15.05 / −2.84 / −0.85 / −0.09 / +8.95 | 4 / 22 / 29 | −14 719 |
| c8-w240-q70-s1 | B | 59 | −10.33 / −1.28 / −0.58 / +0.16 / +1.74 | 2 / 15 / 42 | −10 482 |
| c8q-w240-q70-s1 | A | 52 | −12.15 / −2.86 / −1.05 / −0.14 / +9.72 | 5 / 25 / 22 | −14 294 |
| c8q-w240-q70-s1 | B | 60 | −7.86 / −1.28 / −0.53 / +0.12 / +3.75 | 5 / 14 / 41 | −5 465 |
| c3-w30-q95 | A | 33 | −3.33 / −1.21 / −0.36 / −0.01 / +9.08 | 2 / 7 / 24 | −41 |
| c3-w30-q95 | B | 35 | −3.89 / −0.59 / −0.11 / +0.03 / +7.44 | 4 / 5 / 26 | +855 |
| c4-w240-y90-e50 | A | 4 | −0.56 / −0.56 / −0.20 / 0.00 / +0.94 | 0 / 0 / 4 | +109 |
| c4-w240-y90-e50 | B | 6 | −0.37 / −0.25 / +0.04 / +0.12 / +2.23 | 2 / 0 / 4 | +1 414 |

## Verdict: FIX

1. README and L-1027: replace «C8 / C8q lose beyond the random controls» with the size-matched sentence of FP1, giving the R1 z of the picks (−0.37 / +0.39) and of the 16 cells (12 below −3.03, R1 narrow for clustered rules).
2. README: TC = «loses money; for 51 of 74 cells not separated from "fewer fills"»; remove «their `C` reading … stays valid»; give the matched-only C count (23 cells, C5 / C8 / C8q).
3. README and L-1027: state the C4 split pass, the degenerate R2 (median refused 0, z 33 – 35), the identical r2 / r3 parts (one observation), and the count of positions (not fills) that QUSDT and B2USDT carry.
4. README: list the 11 cells above the R1 bar as «not decided»; add «vacuous» to the chance count.
5. Before any sentence to the owner about a single concept: a size-matched clustered control, registered as an amendment (`psec add --prereg`). One option: per coin-part, a circular shift of the cell's refused-fill mask in fill-time order, which keeps the exact count and the runs. The other: R2 blocks re-drawn until the refused count is within ±10 % of `n_c`. Then re-read `C` and `a_M` against it; cost ≈ 40 s (thinning, модель).
6. Build the per-fill table (§ 7: net % per refused fill against per kept fill, per coin, picks of C3, C4, C7, C8, C8q). It is cheap, from the stored rows, and it is the owner's question.
7. Known and pending: E2, E3, E4, E5, E7, `r3-short`. Every label stays provisional until they run. SPEC.md's header still says «v4» while PS-1424 is v5 (text only).

## Development paths (a direction, not a closure)

* Best working variant: C3 w30, which skips short straight trends. It refuses 11 – 13 % of fills at about zero money cost, beats R1 on three neighbouring thresholds, and 76 % of its refused fills in A are against the trend. Try it as a lever on size or capital, not on money (it frees capital at no cost). Also try the direction-aware cell (C3 against-trend only, spec § 13 step 4).
* C4 w240: re-read it on months 14.07 – 13.09 (the conditional step), counting positions, not fills.
* The owner's regime: the per-fill table (item 6). Then C8a, the coin-absolute quietness named in spec § 3, since `Qt_W` is relative to the coin's recent past and may not be his «ровно».
