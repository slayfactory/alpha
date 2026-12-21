# TK-1125 critic: reading of retune runs K and L (limit-ladder titration, impulse-extreme stop)

Critic, 21.12.2026. Read: branch `t3/tk1125-run-l-2` @ c702ead2c — `kb/task/TK-1125.md` «Retune run K» / «Retune run L», `kb/task/TK-1125/retune/SPEC.md` (S, band, window build), `result/run-k/{levels,bars,stops,stop-pairs,fills-rung}.tsv`, `result/run-l/{run-l.md,levels.tsv,months-top.tsv}`, `src/wickentry/{run.rs,scan.rs}` (ladder geometry, stop gate). Nothing re-run; every number below is read from those files (измерено) unless marked модель.

**Scope vs owner words:** «я думаю что надо протитровать сетку лимиток» — runs K + L do titrate the ladder (scale, inner start, count, spacing, cap; 2 991 + 491 cells); in scope. «стоп за импульсный хай от которого лимитки … за 0.1% или 0.2% чекнуть» — run K checked a stop 0.1 / 0.2 % beyond the pre-entry extreme, which every rung already lies beyond (Q3): the levels asked for were run, but in a geometry where the stop sits inside the ladder; whether that is the owner's stop is an open reading, not settled by the run.

**Speed first:** this review ran nothing. The runs: engine K 2 572.6 s = 0.860 s per cell, L 359.9 s = 0.733 s per cell (CPU 93.1 % of 8 threads). Run M below at ≈ 260 cells ≈ 190 s engine (модель: 0.733 s × 260).

**False positive:** «run L improves on run K» — 2 of 313 eligible cells clear the phase band 4.26; on S_own the gain is +0.99 (66.97 vs 65.98) and +4.05 < bar 4.73 for 373: a likely false positive of rule 2 (Q1).
**False negative:** the impulse stop — 0 of 1 994 stop cells eligible by construction (stop inside the ladder, Q3), and the `lr` 1.1 cells (S 71 – 81) dropped by bar (e) with no notional-binding cap tried: two possible real effects the runs could not see.
**Drop basis:** 7 conditions (rejecting (a), (e), (p); labels (b), (c), (d), (h)), 0 checked as detectors, 4 only label. Bar (e) is a capital limit (D0 = 10 000 $), not a detector; (a) and (p) were not checked against a known-good set either. (d) and (h) flag 491 of 491 cells in run L, so as labels they carry no information there.

## Definitions the reading rests on (SPEC / README)

- S = median over the 4 grid phases (+0 / 250 / 500 / 750 ms) of the minimum month % of D0 per 30 days, minus ½ the phase band. The «band» = min … max over the 4 phases of ONE cell: it measures the 250-ms phase jitter only, not cell-to-cell or month sampling noise, and carries no best-of-N term.
- S_own = S ÷ (peak open ÷ D0) (checked: 62.62 / 0.95 = 65.92; 81.04 / 1.55 = 52.28).
- Geometric ladder (`run.rs` `ladder()`): rung i = `LAD_WIDE[lk]` × `ls` × `lr`^i, i < `ln`. With `lr` > 0, `lk` only picks the first multiple (0.5 / 1.0 / 1.5 / 2.0); `lk` and `ls` are aliases of one quantity, the first-rung distance d1 = `LAD_WIDE[lk]` × `ls` (in units).

## Q1. «A wider ladder improves S» — FIX

- Best-of-N against a one-cell band: cell 373 is the best of 313 eligible cells (run K's 2874 the best of 696). Of 313, 8 beat 55.69 at all and 2 (373: 62.62, 183: 60.58) beat it by more than the band 4.26. A max of 313 draws compared with a phase-only band is the selection the rule does not correct.
- The surface is far rougher than the band: the one-step neighbours of 373 move by 13 points on `ls` (68.3 / 54.7) and 13 – 20 on `lr` (49.4 / 42.2), against band 2.45 — the band understates the cell-to-cell spread ≈ 5×.
- Level medians fall as `ls` widens: median S of eligible cells by `ls` 0.3 / 0.35 / 0.4 / 0.45 / 0.5 / 0.6 / 0.7 = 46.2 / 45.3 / 42.7 / 42.1 / 40.3 / **28.2** / 18.6; median S_own 54.9 / 56.5 / 54.0 / 49.7 / 48.1 / 43.3 / 29.0. The best at `ls` 0.6 is 34 points above its level's median.
- In geometry, the «edge break» is a relabel: d1 of 373 = 1.0 × 0.6 = **0.60** units vs 2874 = 1.5 × 0.35 = **0.525**; deepest rung 0.6 × 1.2^10 = 3.72 vs 0.525 × 1.25^9 = 3.91 units. The top-5 eligible all have d1 0.60 – 0.70 (373, 183, 63: 0.60; 242: 0.675; 122: 0.70). `ls` rose because `lk` fell; the ladder itself barely moved. d1 = 0.6 was reachable in run K (`lk` 3 × `ls` 0.3).
- The S gain splits: peak open 0.90 → 0.95 of D0 (+5.6 %) and S_own 61.87 → 65.92 (+4.05, bar 4.73: does not hold). On S_own the best of L vs the best of K: 66.97 vs 65.98 = **+0.99**.
- Reading that survives: «a first rung near 0.6 units, ratio ≈ 1.2, ≈ 10 – 11 rungs, no cap» holds S 55 – 63 on the three tune months; «wider is better» is not shown.

## Q2. Edges — FIX

- Best 373 sits on three edges: `lk` 1 (low), `ln` 11 (= 12 − `lk`, the clip), cap none (low). `ls` 0.6 and `lr` 1.2 are interior only because bar (e) cuts the neighbours with higher S (64 – 81 at peak 1.05 – 1.85 of D0).
- Bar (e) pins the optimum to the constraint: the top-20 eligible all hold peak 0.80 – 1.00 of D0, 18 of them 0.90 – 1.00 (peak is in 500 $ steps). Under the bar, best-by-S ≈ the cell whose notional lands just under D0; the S axis readings are partly readings of the notional budget.
- The `ln` clip is an artefact in geometric mode: `lk` + `ln` ≤ 12 comes from the stored list length (`run.rs` line ~368), but the geometric ladder never indexes `LAD_WIDE` past `lk`. Lifting it is a validation change (check the fixed 12-rung columns `rung0 … rung11` of the fill tables).
- `lk` 0 in run K (median S_elig 10.5, best 38.33) was tried only at `ls` ≤ 0.35, i.e. d1 ≤ 0.175: it says nothing about d1 ≈ 0.6.

## Q3. Impulse stop «0 eligible cells» — FIX (artefact of the stop's definition, not a result on the owner's stop)

- `scan.rs`: every rung sits d units BEYOND the pre-entry running extreme (`lbase`); the stop is `ihs` % beyond the SAME extreme; the gate drops any rung at or beyond its stop. So with `ihs` 0.1 / 0.2 % the stop lies inside the ladder, and only rungs shallower than 0.1 – 0.2 % of price survive.
- Measured: at the shallowest scale (`ls` 0.15) lots per phase 6 351.5 → 8.0 (`ihs` 0.1) / 237.0 (0.2), of which 100 % / 96.2 % stopped; at the run-J centre 4 057.5 → 1.0 / 14.8; median gated share 39 %; 0 of 997 + 997 eligible; median ΔS not defined (no eligible pair).
- What the 0 means: «a stop shallower than the ladder deletes the ladder» — true by construction for any rung distance above 0.1 – 0.2 %. It does not test a stop beyond the ladder (beyond the deepest rung, or beyond the wick's own extreme after the fill). Report it as «not tested in a working geometry», never as «the impulse stop does not work».
- Which extreme the owner meant («импульсный хай от которого лимитки») is a reading for the coordinator / owner; the run used ours.

## Q4. Look-ahead, months, coins — PASS on look-ahead; FIX on the reading

- Look-ahead: none found in the read code. The rung base and the stop use `lbase` of the decision second; the windows are the strict build (`--strict-known true`, SPEC § 3). Bar (e) and S_own use the whole-run peak: a selection filter, not a decision input.
- Months (cell 373, % of D0, median phase): Oct 76.1, Nov 63.9, Dec 1 – 18 47.7 (= 79.4 per 30 days); min phase 41.85 (Dec). No month negative. But the lowest block is **November in all 20 top eligible cells**: S ranks the cells by November alone; and selection and reading are on the same three months (Feb – Jul unread). In-sample only.
- Coins: bar (c) «net without the 3 best coins < 0» flags 0 of 491 — sign only. The top-3-coin share of net for 373 / 183 / 245: не посчитано.
- Risk not read: realised drawdown 21.3 % of D0 in October (worst phase 24.3 %) at peak 0.95 D0; marked drawdown and margin of 373 not read (`marks.tsv`, `margin.tsv` exist).

## Run M grid (recommended)

Parameterise the ladder by what it is, read on the notional-normalised measure:

| axis | levels | note |
|---|---|---|
| d1 = first rung, units (`lk` 1, `ls` = d1) | 0.45, 0.525, 0.6, 0.7, 0.8 | `lk` fixed at 1, so `ls` carries d1; `lk` 0 / 2 / 3 add nothing in geometric mode |
| `lr` | 1.1, 1.15, 1.2, 1.25 | |
| `ln` | 9, 11, 13, 15 | code: drop `lk` + `ln` ≤ 12 when `lr` > 0; check the 12 fixed rung columns |
| cap | none, 8, 12 | cap that binds on notional, so dense ladders (`lr` 1.1) can pass bar (e) |

= 5 × 4 × 4 × 3 = 240 cells + references (373, 183, 2874, 245, 371, centre) ≈ 246; trials 48 595 + ≈ 240.

Stop, re-specified (separate block, top 5 cells by S_own × `ihs` 0.1, 0.2, 0.5 % measured beyond the DEEPEST rung, or beyond the wick extreme at the fill — one definition, registered before the run) ≈ 15 cells.

Reading rules to register with it: (1) primary measure S_own (or S at a size scaled to peak = D0), S as a label; (2) «improves» needs the gain above a best-of-N yardstick, e.g. the spread of S over the cell's one-step neighbours, not the phase band alone; (3) report d1 / deepest rung for every top cell; (4) per month and top-3-coin share for the top 5; (5) marks / margin for the top 3.
