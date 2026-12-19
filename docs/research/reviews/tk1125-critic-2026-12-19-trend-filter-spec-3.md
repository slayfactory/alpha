# TK-1125 critic, third reading: trend filter spec v3 (`kb/task/TK-1125/trend-filter/SPEC.md`, branch `t3/tk1125-trend-filter-rust` @ 27335efb3, decision В-343) — 19.12.2026

Owner words: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит».

Read: SPEC.md v3 (192 lines, `git show 27335efb3`), the v2 → v3 diff of the spec, my second record (`t3/tk1125-trend-filter-spec-review` @ fb2fd56d3). The Rust in the same diff (`regime.rs`, `regime_run.rs`) was not read: out of scope of this reading.

**Verdict: FIX** (4 items; text plus one zero-cost rule in `regimelabels`; no walk, no run). The six items of the second record are in the text; F1 – F6 closed except one side effect of my own F3 (nesting the R1 draws makes the R1 best-of-94 bar LENIENT, item 1) and two text contradictions (items 2, 4). Nothing new looks ahead. A label, not a closure.

Scope vs owner words: ten concepts, 94 cells, all of his six example names, «ровно и даёт пики» measured twice (C8, C8q); v3 adds no concept and no cell (R3b is a control, 64 walks): a titration of his list, in scope.
Speed first: n/a for this review (nothing ran). Cost re-checked: 21.7 (walks) + 8.3 (E4) + 2.2 (R3) + 0.9 (R3b) + 12.2 – 28.5 (nulls) + ≤ 2 (gate) = 47.3 – 63.6 min (модель on measured rates) = the spec's 47 – 64 min; item 1's fix costs 0 (a re-pairing of existing draws).
False positive: n/a — no result yet. Protocol-level: the R1 best-of-94 / best-of-10 bar from NESTED draws (item 1) is too low, so a cell can pass «grid-wide» or the selection split under R1 by the dependence of the null, not by its money; the R2 bar alone does not save it, because `z^R2` is the size-unmatched statistic F1 was meant to correct.
False negative: n/a — no variants run. Protocol-level: none new; the «vol-proxy» suffix now needs R3 AND R3b beaten, read as «not separated from volatility» (stated in § 6, § 12 (10)), so it cannot be read as «no trend effect».

## 1. The six items of the second record

| F | item | v3 | state |
|---|---|---|---|
| 1 | `z`, best-of-94, split, `b_M` also against R1; chance count on R1 draws, the larger | § 5 (2), (5), split; § 8 `z^{M,R1}`, `z^{M,R2}`, `b_M` under `min(R1 p5, R2 p5)`; pick = largest `min(z^{B,R1}, z^{B,R2})` | closed; side effect through F3 → item 1; § 6 vs § 8 on «size unmatched» → item 2 |
| 2 | R3b burst-matched comparator | § 6: highest `V_W = P_W / (N_{m−W} · √W)` at the cell's `W`, best cell of C1 – C4, 64 walks; «vol-proxy» unless R3 AND R3b beaten; § 10 `--r3b`; § 11 0.9 min | closed in § 6; § 8 suffix, § 10 `regimelabels`, § 13 step 3 still name R3 only → item 4 |
| 3 | nested R1 draws; registered chance-count reading; p95 named a lower bound | § 6 R1 seeded by (draw, coin, part), first `n_c` rows; § 5 (5) the three-way reading registered | reading closed; «lower bound» no longer true for the nested R1 count, and «larger» is undefined for (mean, p95) → item 3 |
| 4 | «beats R3» = `m_p` AND `dd_p` at the same part, ≥ 6 of 8; R3 not causal | § 6, § 12 (10) | closed |
| 5 | unknown rule for C7 / C8 / C8q; what `Qt_W` measures; C8a named | § 2: refuse only when a conjunct is KNOWN false; C7c only when both KNOWN true; § 3 `Qt_W` paragraph | closed |
| 6 | text: E8 month-B picks, E3 drawdown, «≤ 10», «could flip» + actual flips | § 9 E3, E4, E5, E8, E9 (`flip` = bars `≤ m − 2`), § 2 | closed |

## 2. Look-ahead and degrees of freedom of the new items

* R3b's `V_W` at the print's gate minute: bars `≤ m − 1`, causal per fill; the month-wide rank is a control's choice, named as not causal (§ 6, § 12 (10)). No leak into a cell.
* E9 flips with bars `≤ m − 2` and unchanged thresholds: descriptive, no label reads it. No leak.
* Pick on month B by `min(z^{B,R1}, z^{B,R2})`: fixed in advance, one rule. No leak (month A's fit 15.08 – 13.10 reads features only).
* New unregistered freedom: (a) the R1 bar's dependence structure (item 1); (b) whether a «size unmatched» part counts in `b_M` under R1 (item 2); (c) which «larger» chance count (item 3); (d) two definitions of «isolated» (item 4, pre-existing since v1, found now).

## 3. Why nesting breaks the R1 bar (item 1)

* With R1 nested, two cells with the same `n_c` at a coin-part refuse the SAME rows in draw `d`; their real refused sets differ. So the R1 draws of the 94 cells are MORE dependent than the 94 real cells (C1 q0.90 / C3 / C5 / C6 at one coin-part often have close `n_c`).
* The best-of-94 bar is the p95 of `max_c z_c(d)`. The more the cells move together inside a draw, the closer the max is to one cell's `z`: in the limit of equal `n_c` everywhere, the bar falls to the one-cell p95 (≈ 1.65) instead of the best-of-94 one (≈ 3 for independent cells, модель). The spec's sentence «treats them as independent … strict side» (`SPEC.md:68`) is no longer true for R1.
* Nesting is right for the CHANCE COUNT (F3: the count's spread needs dependence) and harmless for the per-part `bar_p` (marginal per cell). It is wrong only for the max over cells.
* Zero-cost fix: for the two max-bars, pair cell `c` with draw `π_c(d)`, `π_c` an independent permutation of the 500 draw indices seeded by the cell; the cells become independent inside a «draw», the bar is the strict one again, no new draw.

## FIX (numbered; `file:line → change`)

1. `SPEC.md:68, 69 (2), 70` → the R1 best-of-94 bar and the R1 best-of-10 bar of the split are the p95 over `d` of `max_c z^{R1}_c(π_c(d))`, `π_c` an independent permutation of the draw indices per cell (seed fixed in `CONSTS`); the nested draws stay for `bar_p`, `b_M`, `z` of a cell and the chance count. Do the same for R2 if its draws share a seed across cells. Keep «strict side» only after this.
2. `SPEC.md:77` vs `:99` → one rule: a «size unmatched» part counts toward NEITHER `a_M` NOR `b_M` (as § 6 says); delete «does not count in the R2 reading; R1 is size-matched by construction» from § 8 or replace it by this sentence.
3. `SPEC.md:69 (5)` → the chance count = the larger MEAN of the two controls and, separately, the larger p95 (element-wise); the reading compares the observed count with those two numbers. Replace «the p95 … is a LOWER BOUND» by: the R2 p95 (independent cells) is narrower than the true spread, the nested R1 p95 may be wider (its cells move together more than the real ones); the larger of the two is used, so «above the chance p95» is neither proven strict nor lenient — say so.
4. Text: `SPEC.md:102` «vol-proxy» suffix → «when R3 (and, for C1 – C4, R3b) was run for the cell and it does not beat BOTH on ≥ 6 of 8 parts in a month»; `:123` `regimelabels` «the R3 and R3b reading»; `:161` step 3 «R3 for the ≤ 10 cells, R3b for the ≤ 4 Y-cells»; `:78 – 79` a coin-part where fewer than `n_c` fills have a finite `natf` / `V_W` refuses fewer, and the count of such coin-parts is printed; `:69 (4)` vs `:102` «isolated»: one definition (recommend § 8's: no grid neighbour `T1` or better), § 5 (4) points to it; `:152 – 153` item 10 before 9 (order).

Cell count unchanged (94); walks unchanged (1 568 + 160 + 160 + 64); all ≈ 47 – 64 min on srv (модель).

## Development (relay uncut)

* Works as designed: all sixteen items of the two earlier records have a home in the text; every feature is causal; the pick-on-B / read-on-A split and the two-control `z` are fixed before the run; the cost is measured-rate × count.
* The one real defect is mine: F3 asked for nested R1 draws for the chance count, and v3 applied the nesting everywhere, which lowers the max-bar. Item 1 keeps both uses apart at zero cost.
* Next, by chance × cost: (1) items 1 – 4 (text + a draw re-pairing in `regimelabels`), then the coordinator may register without a fourth reading if the diff touches only these lines; (2) E1 / E2 tests in `regime_tests.rs` before the run; (3) as before: if «vol-proxy» dominates, R3 vs R3b says level or burst, and a vol-burst cancel rule is the cheaper next concept.
