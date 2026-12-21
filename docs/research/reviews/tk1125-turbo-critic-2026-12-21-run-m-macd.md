# TK-1125 run M-MACD: turbo-critic record on the reading (21.12.2026)

Object: the executor's reading of run M-MACD, branch `t3/tk1125-macd-ladder-retune-run-m` / `t3/macd-ladder-retune-run-m` @ fc88de7cc, card `kb/task/TK-1125.md` (sections «Retune run M-MACD»), `kb/task/TK-1125/retune/result/run-m-macd/result.md` + `tables/`, Chronicle L-1067, L-1068, PS-1443 – PS-1446.
Owner words: «я думаю что надо протитровать сетку лимиток»; В-353: «в процентах, просадке и перехаях речь тут»; new: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».

**Verdict: FIX (text only; the numbers check out).** The registered label is right for its own question and must not reach the owner alone: against the run J ladder the same rule reads «partly» in 20 of 20 slices.

Scope vs owner words: the owner asked to titrate against the run J ladder in %, DD and new highs; the registered label answers only «beyond run L's ladder» — FIX 1 adds the R2 row; the LYN / AKE row is estimated (§ 3), marked DD open.
Speed first: n/a — a reading; the load changed walls only (equality 4 of 4 phases), my R2 re-read 12 s.
False positive: the «1.4 – 1.6× vs run J» read as a titration gain — R1 alone gives 36.7 – 41.5 % at R2's DD; best beyond R1 0 of 20 slices separable (5 % ends −0.04 … −0.58).
False negative: «not on these axes» read as «the ladder does not matter» — vs R2 27 – 75 of 84 hosts beat it, R2 rank 74 – 84 of 84 (0 family-wise).
Drop basis: n/a — no condition is dropped in this reading; the LYN / AKE exclusion is an estimate row, not a filter.

## Scope vs owner words
The owner asked to titrate the limit ladder (against what he trades now, the run J ladder R2), in %, drawdown and new highs. The registered label (PS-1443 § 4) answers a narrower question: does a cell beyond run L's ladder R1 (host 111) beat R1. Both readings are needed; the result text gives R2 only as columns, not as a label. The LYNUSDT / AKEUSDT row he asked for is not built (estimate below).

## Speed first
Not a speed task. Passes ran under srv load 3 – 13 on 8 cores; this changes walls only: the engine reads event time, and the equality before the reading (OFF rows 252 of 252 books = run M's, host 0 159 of 159 books and 53 of 53 risk rows = the combos grid's, all 4 phases) was computed on rows run at other times and loads. **Effect of the load on results: none (measured by the equality).** My R2 re-read: 12 s on srv.

## 1. «Not on these axes / 20 of 20 no» vs «1.5× return at equal DD» — consistent, but answers a different question
- The label compares with R1. R1 at R2's DD already returns 36.7 / 37.5 / 39.9 / 41.5 % vs R2's 25.0 / 28.8 / 25.2 / 28.4 % (C1 – C4): the 1.4 – 1.6× is run L's ladder, not the titration beyond it. Gains of the best over R1 are +0.11 … +0.56 `calmar` with 5 % ends −0.04 … −0.58: noise. «No» is correct for that question.
- **Re-read against R2 (measured; exploratory, NOT registered: same binary `alpha-wickentry-t`, same rule, draws 1000, block 5 days, seed 1 125 021, `--r1 0 --r2 111`; srv `/data/tk1125/retune-macd/m-macd/tables-crit-r2/mm-slices.md`):** 20 of 20 slices «partly», thesis «partly». Beaters of R2 (paired 5 % end > 0): C1 53, C2 27, C3 75, C4 61 – 63 of 84 (chance 4.2). R2's rank of 84: 82 / 74 / 80 / 84 (near the bottom). Best host gain over R2 (5 % end): C1 +1.29 (+0.50), C2 +0.69 (+0.01), C3 +1.67 (+0.56), C4 +1.53 (+0.45). **Family-wise: 0** in every slice (the max over 84 hosts of a 79-day block bootstrap of `calmar` is wide). «Partly» fails on family-wise in all, plus C3 «does not hold outside November».
- Reading I can defend: **the whole deep geometric family (ls 0.6 – 0.7, ln 9 – 15, lr 1.1 – 1.25, no cap) beats the run J ladder broadly (27 – 75 of 84 hosts), but no single cell is separable from the 84-host maximum, and nothing beyond run L's ladder is.** Most of the run J → run L gain is a population shift, not a picked cell — that part is less exposed to selection than the best row.
- Trial count / what the bar could see: 2 407 new trials, family 51 230. The per-host band corrects nothing; the family band covers the 84 hosts of a slice only, not the 51 230. All hosts sit around R1, which run L chose on the same Oct – Dec 2026 window (79 days, one window; Feb – Jul not read): R1 vs R2 is in-sample on the months (out-of-exit only). The window outside Oct – Dec in the executor's Next is the decisive check.
- Confound: R2 has `cap 10`, the hosts have no cap; the gap mixes ladder shape and the cap.

## 2. Equal-DD scaling
`at_r2 = ret × dd_usd(R2) / dd_usd(row)` (`ladder_mm_out.rs:372`): linear in size, exact in the simulation for fixed 500 $ lots (no compounding, `compose` uses $ from D0). The scale factor is ≤ 1 in all four combos (C1 ≈ 0.96, C2 ≈ 1.0, C3 ≈ 0.67, C4 ≈ 0.81; from `ret / calmar` of the medians): the best row is shrunk, never enlarged, so no volume extrapolation hides in this column. Small mismatch (median of ratios vs ratio of medians: 38.6 vs 37.2 for C1) — immaterial.
Nit (FIX): the column «return / max DD» is `calmar` = return $ / max DD $ on D0, while «max DD %» is % of the running peak; 38.7 / 7.4 = 5.2 ≠ 3.94. Name the column `calmar` ($ / $) so the owner does not divide the two columns.

## 3. LYNUSDT / AKEUSDT (owner: no volume there) — estimate from `positions.tsv` (measured, realized curve, NOT the marked one)
Per closed position net `usd`, the 12 cost rows (top / R1 / R2 per combo), 4 phases, medians; UTC close-day realized curve; srv `M<chunk>-p<phase>/out/positions.tsv`.

| combo | row | net $ all / ex | realized max DD $ all / ex | net / rDD all / ex | new-high days all / ex |
|---|---|---|---|---|---|
| C1 | top 136 | 3 870 / 3 899 | 807 / 438 | 4.84 / 9.01 | 42 / 44 |
| C1 | R2 0 | 2 500 / 2 460 | 880 / 630 | 2.89 / 3.91 | 29 / 33 |
| C2 | top 100 | 3 644 / 3 532 | 824 / 611 | 3.95 / 5.59 | 35 / 40 |
| C2 | R2 0 | 2 878 / 2 680 | 953 / 592 | 3.23 / 4.76 | 23 / 30 |
| C3 | top 169 | 6 034 / 5 930 | 1 318 / 862 | 4.83 / 6.91 | 39 / 41 |
| C3 | R2 0 | 2 519 / 2 758 | 890 / 614 | 3.01 / 4.48 | 32 / 38 |
| C4 | top 145 | 5 902 / 5 791 | 1 142 / 788 | 4.99 / 7.38 | 35 / 38 |
| C4 | R2 0 | 2 840 / 2 963 | 947 / 568 | 2.76 / 5.14 | 26 / 32 |

- The gap best − R2 (median net $) with / without the two coins: C1 1 158 / 1 248, C2 599 / 695, C3 3 411 / 3 187, C4 3 061 / 2 828 → **LYN + AKE carry −16 … +8 % of the gap: the gap does not rest on them.** C2 is the thin one (p500 gap 258 → 43 $ without them).
- LYN: +402 … +1 142 $ at phase 500 in all 12 rows, −145 … +369 at the other phases: one phase-dependent event, the owner's «самая большая прибыль». AKE: a loss in 48 of 48 row-phases (−26 … −707 $), one of the larger loss sources. Without both the realized DD falls 26 – 46 % in every row.
- Direction against the gain (the owner's volume point): the titrated ladders hold bigger positions on these coins — max lots per position 8 – 13 (C3 top 13 = 6 500 $) vs R2 5 – 10. If depth caps fills, the deep ladders lose more than R2. **Open hole:** fill participation (our lots vs traded volume, per coin, all coins) — a separate executor measures it; the marked DD / new highs without the two coins need the engine's coin filter (16 passes ≈ 1.8 h) or the marks.

## 4. 23 Oct
Day 22 carries 27 – 39 % of the best rows' max DD and 36 – 47 % of R2's; without it `calmar` best / R2: 3.98 / 2.73, 3.44 / 2.93, 4.42 / 2.82, 3.92 / 2.51 — the gap holds (1.17 – 1.56×), the day is not the reason.

## 5. What was not checked
The cost pass (`mt` ticks → bps per coin, a linear break-even model); the stop rows beyond the counts (C1 / C3 identical at every X is consistent with 99.96 % of lots closed before the stop arms); the marked (not realized) DD without LYN / AKE.

## FIX list (text, before the owner)
1. `result.md` / L-1068 / card: add the R2 label row next to the registered one, marked «exploratory, not registered»: 20 of 20 «partly», 27 – 75 of 84 hosts beat R2, R2 rank 74 – 84 of 84, 0 family-wise.
2. Rename «return / max DD» to `calmar` ($ / $ on D0).
3. Add the LYN / AKE realized row (§ 3) labelled «realized curve», with the open hole: fill participation and the marked DD.
