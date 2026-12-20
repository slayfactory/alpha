# TK-1125 volatility cut-off study (executor 3, 20.12.2026): RESULTS AND STATE

Owner words: «пр отсечку по волатильности имел в виду какой натр лучше работает … или И меньше И больше, если в диапазоне натра будут лучшие варики» · «нельзя делать процентили» · «не мы пока считаем по месяцам. с обнулением». Branch `t3/tk1125-vol-cut`; protocol Chronicle PS-1433 + amendment PS-1434 (registered before any NATR money was read); step 0 L-1052. Tune months only: Oct 1-31, Nov 1-30, Dec 1-18 2026; Feb - Jul NOT read. No trade is dropped by this study; every word below is a label, not a verdict (no critic record on the result yet).

## STATE AFTER THE TURBO-CRITIC OF STEP 0 (executor 3 stopped at context 265k; resume from this block)
Record `docs/research/reviews/tk1125-turbo-critic-2026-12-20-natr-step0.md` (copied here): L-1052 stays as measured, nothing is a wrong number; FIX is about moments and wording. Owner's relay to this executor: (1) positions are binned at the decision second of the first fill, windows at arming, and 31 / 26 / 26 % of positions sit one bin higher: print BOTH tables at ONE moment, the decision second of the first fill, keep arming as a second column; (2) repeats inflate the bin above 2 %: 3 coin-days hold 24 of 69 positions: print positions per coin-day and the top-3 coin-days per bin; (3) the header «at arming» of the position table is wrong. Also: the skew of the low bins comes from the run-H 2.5 % entry floor (`r2:120:2.5:...`, E2, OURS: 8 ordinary minutes of range at NATR 0.3 %), next to the empty bins say so beside Table 1 (the catalogue and the top-25 hour list are the other two causes, counts in § 2 of the record).
Done in this commit: (3) / X2 the header of the position table in `volcut_labels.py` line 110 and in the generated tables now reads «NATR at the entry = the decision second of the first fill»; the record is copied into `docs/research/reviews/`.
NOT done (resume here, no engine rerun needed for 2 - 5; the dumps are on srv `/data/tk1125/vol-cut/l-<class>/positions.tsv` and `windows-nat.tsv`):
- X1 / (1): the armed-window share table needs the NATR at the first fill: join `windows-nat.tsv` (cell, phase, block, coin, D = window start, wend, fills) with `positions.tsv` (coin, t_in, natr3_pct) by coin and t_in inside [D, wend); print positions and armed windows per bin at that one moment, arming NATR as a second column; the sentence «share of positions against share of windows» must name the moment of each (the Headline items 4 and Table 2 note in this README use the arming share: rewrite).
- X3: every «above X» sentence carries three months and the phase spread, never October alone (Headline items 2 - 4).
- X4: the explanation of the empty low bins names the three causes of § 2 of the record with their counts, and says the 2.5 % entry floor is ours (Headline item 4).
- X5: beside positions print windows with >= 1 position and the top coin-day share per bin (repeats: 35 - 47 % of the bin above 2 % in 3 coin-days); positions per coin-day and the top-3 coin-days per bin, in Table 2 (glue only, from the dumps).
- X6: show him money: Table 1 of PS-1433 on his four edges with the control book (`ctrl:1`) beside run-H best: already in Table 1 above; put the six numbers per month in the report.
Tables to regenerate after the glue change: `tables-label/` (run `run_volcut.sh tables` on srv with the new `volcut_labels.py`; copy `code/` first), then `tables-natr/table2`; do not touch `scan/` or any engine result.
Not done by me: re-running `wickentry::retune` tests on the final code (queued on srv, log `%TEMP%/vc/test4.log`, result unread); the earlier run on 008e2e4aa passed 94 and clippy `-D warnings` rc 0 on 1e585d836.

## Headline (read first)

1. **No NATR cut saves money in all three months.** On class i and on the whole open set, in each of the three centres (run-H best, run-H rank 7, live R2 `ctrl:1`), 0 of the 44 forms has Z > 0 (Z = the money the cut saves in its worst month) in the 4 phases; the best Z is 0.00 (the forms «>0.18» and «>0.25» throw nothing), then −0.3 … −1.5 % of D0 per 30 days («>0.25» and «>0.35»). Every form: «not distinguishable at this step» (loss and drawdown labels). The re-deal null (1 000 draws, one permutation shared by the 4 phases) is 0.00 at its median, 95th percentile and maximum, so the bar is Z > 0 and no form reaches it.
2. **His four edges, per month** (run-H best, class i, S = net $ the cut saves per 30 days, % of D0 = 10 000 $; negative = the cut loses money): «>0.5» (throws NATR ≤ 0.5): −3.8 / −1.4 / +0.6 (Oct / Nov / Dec 1-18); «>1»: −26.3 / −9.6 / −8.1; «>1.5»: −32.7 / −27.3 / −22.7; «>2»: −41.6 / −30.9 / −31.1; «<0.5»: −35.3 / −29.7 / −43.4; «<1»: −12.9 / −21.9 / −33.5; band «0.5-2»: −3.2 / −2.4 / −11.2. Whole open set, run-H best: «>0.5» −4.2 / −2.3 / +0.1; «0.5-2» +12.8 / −2.3 / −12.3. Table 1 below has positions, net $, win rate and month drawdown.
3. **The only cuts that save money in two months** belong to the live R2 control `ctrl:1`: «>0.5» +6.2 (Nov) and +6.3 (Dec), but −3.9 (Oct); band «0.5-2» +4.4 / +4.0 and −13.3 (class i). Forms with S > 0 in 2 of 3 months: class i 6 / 1 / 0 of 44, open set 4 / 3 / 0 (ctrl:1 / run-H best / run-H rank 7); in 3 of 3 months: 0 everywhere. The sign of October flips them: not a stable cut.
4. **Why (my mechanism, not tested further):** the relative filters (catalogue rank >= 90 %, top 20 / 25 by hour rank) already leave no calm coin: the lowest NATR3 of an armed window is 0.22 - 0.27 % in every month and centre, so the bins (0, 0.18] and (0.18, 0.25] hold 0 positions, and (0.25, 0.35] holds 1 - 5 positions a month for run-H best. The money of run-H best sits at NATR 0.5 - 2 % (Table 2); what is thrown below 0.5 is 16 - 39 positions a month with net +397 / +140 / −35 $, too few and too sign-unstable to save money in all months.
5. **The sigma-floor, rank and gate profiles** (S-A top N, S-B 1-s range gate, S-K5 sigma floor; 3 centres, 5 window sets): every axis «not distinguishable at this step, the widest level stays»; on S-A and S-B the widest level carries the most money in the three tune months (run-H best, open set: top-N all 12 763 $ against top-25 11 478 $; gate off 28 581 $ from 5 393 positions against the live gate 1.75 11 478 $ from 1 419, month drawdown 2 861 / 2 200 / 1 160 $ against 2 201 / 748 / 519 $), the sigma floor is flat (11 591 / 11 480 / 11 478 / 11 330 $). A level that earns more because it takes more positions is not a better filter; no level is proposed.
6. **Open for him** («твой NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?»): our ruler is the mean true range of the last 180 one-minute candles (3 h) at the decision second; the 24-h column (1 440 candles) is a second label column in the files. If he reads NATR on another candle (5-minute) or period, the edges are the same numbers on another ruler.

## Stage log (newest first)
- **Stage 5 done:** README results (this page); tables in `tables-natr/`, `tables-label/`, `tables-prof/`, `scan/`; Chronicle result entry L-1053 (descriptive, no verdict).
- **Stage 4 done:** 60 profile cells (57 new base strings + 3 centres) on i, ii, iii, iv, open: engine wall 139.8 / 145.5 / 47.9 / 31.8 / 318.0 s, rc 0; `tables-prof/`.
- **Stage 3 done:** 135 form cells on i, ii, iii, iv, open (engine wall 134.7 / 133.1 / 45.8 / 30.3 / 299.2 s, rc 0; class-i base of the brief 162.0 s for 241 cells = 0.67 s a cell, here 1.0 s a cell); `retune natr-scan` for the 5 window sets, 1 000 re-deals a centre, seed 1125 (8.0 / 2.2 / 1.5 / 0.8 / 11.3 s); engine-cell comparison in `scan/engine-<class>.tsv`.

- **Stage 2 done (step 0, no money read, Chronicle L-1052):** label dumps on 9 classes rc 0; ruler guard s = 0.0910 (open, 4 662 positions) / 0.0921 (class i, 3 434), threshold 0.41 not reached: no edge flagged, 135 cells a window set (`cells-natr.tsv` sha256 a012ff35...). The relative filters leave NATR3 >= 0.22 % (lowest armed window 0.221 - 0.270 % by month and centre), so the bins (0, 0.18] and (0.18, 0.25] hold 0 positions in every month; (0.25, 0.35] holds 1 - 5 positions a month (run-H best, class i). Counts: `step0/step0-counts.md`; measure `step0/step0-measure.md`. Note: run G's contexts had dangling `natr` links, so a first label run with NATR3 = NaN was stopped unread and redone with a fresh 3-h series (180 candles) and 24-h series (1 440 candles) from `alpha-wickwin ctx`. Binaries built on srv from 008e2e4aa (md5 alpha-wickentry bd9e7d56, alpha-wickwin f6b55c13).
- **Stage 1 done (executor 3):** the critic FIX of PS-1433 Part 2 (`docs/research/reviews/tk1125-critic-2026-12-20-ps1433-part2.md`: (iii) (iv) (ix) + window sets) is registered as **PS-1434** (`--prereg`, amends PS-1433, body `prereg-amendment-2.md`) BEFORE any NATR money was read, and is in the code (`natr.rs`): drawdown floor in Z' = the worst single position of the whole book (centre, phase, month; >= 1 $), one re-deal permutation per draw shared by the 4 phases, the ruler guard only labels («below ruler resolution», nothing dropped, 135 cells a window set), label words on class i and open only (bar 975 of 1 000), classes ii / iii / iv tables only. Compile clean; `cargo test wickentry::` 94 passed, `wickfit::tests::natr_window_look` 1 passed. Part 2 critic verdict was read: FIX, applied; no other reading changed.

## Units and method in words
% of D0 = 10 000 $ (the book's start capital); S(R, m) = − (net $ of the positions the form throws in month m) × 30 / days of the month, in % of D0: the money the cut saves per 30 days (negative = the cut costs money); Z = the lowest of the three months of S (median of the 4 phases for a form, per phase in rule (a)). Month figures start from 0 at each calendar month (Oct 31 days, Nov 30, Dec 1-18 = 18 days); the drawdown is realised, in exit order, exits of one second together. «>e» keeps NATR3 strictly above e and throws the rest; «<e» keeps strictly below e; bands keep (e1, e2) strictly. NATR3 = mean true range of the 180 one-minute candles before the decision second of the position's first fill, in % of the price. Units of the table cells are in the header of each table. The control that the Python realised drawdown of all positions equals the engine book's `dd`: 324 of 324 (cell, phase, month) rows equal (`tables-label/label-control.txt`).

## Table 1: his four edges 0.5 / 1 / 1.5 / 2 % of the price (always printed; per month, month drawdown from 0)

Each cell is `Oct . Nov . Dec 1-18`; «kept» = the positions inside the form, «thrown» = outside; positions are those of the no-cut cell, median of the 4 phases. The full per-phase rows: `scan/forms-detail-<class>.tsv`; the same for classes ii, iii, iv: `tables-natr/summary-<class>.md`.
### Window set i (class i: 4 190 windows kept by the stored rules)

#### centre ctrl1, window set i

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 544 / 100 . 593 / 159 . 343 / 52 | 2841 / 406 . 1111 / -621 . 1609 / -375 | 76 / 72 . 71 / 64 . 73 / 69 | 488 / 465 . 824 / 627 . 553 / 313 | -3.93 . 6.21 . 6.26 |
| >1 | 236 / 411 . 196 / 557 . 134 / 264 | 1380 / 1672 . 575 / 37 . 1154 / -64 | 76 / 74 . 68 / 70 . 75 / 72 | 488 / 586 . 824 / 234 . 553 / 318 | -16.18 . -0.37 . 1.06 |
| >1.5 | 118 / 527 . 79 / 671 . 55 / 344 | 1664 / 1611 . 178 / 386 . 421 / 727 | 84 / 73 . 68 / 69 . 70 / 73 | 488 / 167 . 824 / 176 . 553 / 434 | -15.59 . -3.86 . -12.12 |
| >2 | 54 / 592 . 32 / 718 . 30 / 369 | 960 / 2307 . 166 / 407 . 255 / 921 | 89 / 73 . 69 / 69 . 63 / 73 | 488 / 82 . 824 / 98 . 553 / 384 | -22.33 . -4.07 . -15.35 |
| <0.5 | 100 / 544 . 159 / 593 . 52 / 343 | 406 / 2841 . -621 / 1111 . -375 / 1609 | 72 / 76 . 64 / 71 . 69 / 73 | 488 / 90 . 824 / 855 . 553 / 533 | -27.49 . -11.11 . -26.82 |
| <1 | 411 / 236 . 557 / 196 . 264 / 134 | 1672 / 1380 . 37 / 575 . -64 / 1154 | 74 / 76 . 70 / 68 . 72 / 75 | 488 / 217 . 824 / 763 . 553 / 878 | -13.35 . -5.75 . -19.24 |
| <1.5 | 527 / 118 . 671 / 79 . 344 / 55 | 1611 / 1664 . 386 / 178 . 727 / 421 | 73 / 84 . 69 / 68 . 73 / 70 | 488 / 497 . 824 / 866 . 553 / 604 | -16.11 . -1.78 . -7.02 |
| <2 | 592 / 54 . 718 / 32 . 369 / 30 | 2307 / 960 . 407 / 166 . 921 / 255 | 73 / 89 . 69 / 69 . 73 / 63 | 488 / 524 . 824 / 878 . 553 / 532 | -9.29 . -1.66 . -4.24 |
| 0.5-1 | 308 / 336 . 399 / 356 . 210 / 186 | 1305 / 1786 . 545 / 11 . 403 / 743 | 75 / 74 . 72 / 66 . 72 / 74 | 488 / 211 . 824 / 534 . 553 / 378 | -17.28 . -0.11 . -12.39 |
| 0.5-1.5 | 427 / 218 . 512 / 240 . 290 / 106 | 1206 / 2069 . 1009 / -384 . 1184 / -47 | 73 / 78 . 71 / 65 . 73 / 69 | 488 / 486 . 824 / 601 . 553 / 282 | -20.02 . 3.84 . 0.79 |
| 0.5-2 | 492 / 156 . 560 / 192 . 316 / 81 | 1936 / 1375 . 1013 / -442 . 1296 / -241 | 74 / 78 . 71 / 65 . 74 / 68 | 488 / 502 . 824 / 602 . 553 / 263 | -13.30 . 4.42 . 4.02 |
| 1-1.5 | 119 / 529 . 116 / 636 . 80 / 316 | -255 / 3367 . 423 / 216 . 720 / 264 | 69 / 76 . 67 / 69 . 80 / 72 | 488 / 723 . 824 / 269 . 553 / 81 | -32.58 . -2.16 . -4.41 |
| 1-2 | 182 / 465 . 164 / 589 . 105 / 292 | 476 / 2706 . 481 / 214 . 985 / 125 | 73 / 76 . 68 / 70 . 80 / 71 | 488 / 628 . 824 / 220 . 553 / 133 | -26.18 . -2.14 . -2.08 |
| 1.5-2 | 64 / 582 . 48 / 704 . 26 / 372 | 678 / 2516 . 50 / 584 . 167 / 906 | 80 / 74 . 70 / 69 . 74 / 72 | 488 / 142 . 824 / 136 . 553 / 141 | -24.35 . -5.84 . -15.10 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 36 / 2 / 6 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.00 (re-deals beaten 0 of 1000); >0.35 -0.69 (re-deals beaten 0 of 1000); >0.5 -3.93 (re-deals beaten 0 of 1000); <2 -9.29 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

#### centre hbest, window set i

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 341 / 28 . 262 / 39 . 187 / 16 | 3644 / 397 . 2972 / 140 . 2603 / -35 | 76 / 84 . 76 / 64 . 78 / 70 | 968 / 972 . 596 / 689 . 460 / 421 | -3.84 . -1.40 . 0.59 |
| >1 | 208 / 162 . 134 / 160 . 106 / 100 | 1338 / 2715 . 2192 / 964 . 2013 / 485 | 74 / 80 . 80 / 71 . 82 / 72 | 968 / 1073 . 596 / 412 . 460 / 384 | -26.27 . -9.64 . -8.08 |
| >1.5 | 125 / 240 . 62 / 234 . 58 / 146 | 840 / 3374 . 380 / 2732 . 1273 / 1361 | 78 / 76 . 80 / 73 . 81 / 76 | 968 / 944 . 596 / 412 . 460 / 394 | -32.65 . -27.32 . -22.68 |
| >2 | 64 / 304 . 28 / 272 . 29 / 174 | -58 / 4293 . 30 / 3092 . 759 / 1867 | 73 / 78 . 85 / 73 . 81 / 77 | 968 / 808 . 596 / 462 . 460 / 367 | -41.55 . -30.92 . -31.12 |
| <0.5 | 28 / 341 . 39 / 262 . 16 / 187 | 397 / 3644 . 140 / 2972 . -35 / 2603 | 84 / 76 . 64 / 76 . 70 / 78 | 968 / 122 . 596 / 287 . 460 / 375 | -35.27 . -29.72 . -43.39 |
| <1 | 162 / 208 . 160 / 134 . 100 / 106 | 2715 / 1338 . 964 / 2192 . 485 / 2013 | 80 / 74 . 71 / 80 . 72 / 82 | 968 / 367 . 596 / 664 . 460 / 461 | -12.94 . -21.92 . -33.54 |
| <1.5 | 240 / 125 . 234 / 62 . 146 / 58 | 3374 / 840 . 2732 / 380 . 1361 / 1273 | 76 / 78 . 73 / 80 . 76 / 81 | 968 / 445 . 596 / 663 . 460 / 426 | -8.13 . -3.80 . -21.22 |
| <2 | 304 / 64 . 272 / 28 . 174 / 29 | 4293 / -58 . 3092 / 30 . 1867 / 759 | 78 / 73 . 73 / 85 . 77 / 81 | 968 / 478 . 596 / 617 . 460 / 423 | 0.56 . -0.30 . -12.64 |
| 0.5-1 | 134 / 236 . 124 / 174 . 82 / 122 | 2280 / 1775 . 824 / 2332 . 591 / 1823 | 79 / 76 . 72 / 76 . 72 / 80 | 968 / 367 . 596 / 723 . 460 / 181 | -17.18 . -23.32 . -30.39 |
| 0.5-1.5 | 214 / 154 . 198 / 101 . 130 / 74 | 2939 / 1233 . 2636 / 520 . 1409 / 1157 | 75 / 79 . 75 / 75 . 76 / 79 | 968 / 437 . 596 / 778 . 460 / 244 | -11.93 . -5.20 . -19.28 |
| 0.5-2 | 276 / 93 . 235 / 67 . 156 / 46 | 3856 / 335 . 3008 / 240 . 1912 / 673 | 77 / 76 . 75 / 72 . 77 / 77 | 968 / 424 . 596 / 689 . 460 / 275 | -3.24 . -2.40 . -11.22 |
| 1-1.5 | 82 / 287 . 73 / 228 . 48 / 157 | 474 / 3521 . 1790 / 1313 . 801 / 1676 | 69 / 79 . 79 / 73 . 84 / 75 | 968 / 399 . 596 / 92 . 460 / 200 | -34.07 . -13.13 . -27.94 |
| 1-2 | 143 / 228 . 106 / 190 . 76 / 130 | 1549 / 2623 . 2140 / 930 . 1296 / 1193 | 76 / 78 . 79 / 73 . 83 / 73 | 968 / 601 . 596 / 137 . 460 / 227 | -25.38 . -9.30 . -19.88 |
| 1.5-2 | 60 / 308 . 34 / 264 . 29 / 177 | 898 / 3197 . 380 / 2785 . 497 / 1859 | 83 / 76 . 76 / 74 . 81 / 76 | 968 / 280 . 596 / 171 . 460 / 131 | -30.94 . -27.85 . -30.99 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 39 / 4 / 1 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.00 (re-deals beaten 0 of 1000); >0.35 -1.49 (re-deals beaten 0 of 1000); >0.5 -3.84 (re-deals beaten 0 of 1000); 0.5-2 -11.22 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

#### centre hr7, window set i

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 326 / 25 . 250 / 36 . 176 / 17 | 3633 / 397 . 2988 / 80 . 2152 / -89 | 77 / 85 . 77 / 70 . 79 / 68 | 1096 / 1100 . 466 / 498 . 421 / 421 | -3.84 . -0.80 . 1.48 |
| >1 | 192 / 160 . 127 / 154 . 100 / 93 | 1222 / 2771 . 1876 / 912 . 1754 / 308 | 75 / 80 . 77 / 75 . 82 / 73 | 1096 / 1236 . 466 / 233 . 421 / 374 | -26.82 . -9.12 . -5.14 |
| >1.5 | 118 / 234 . 58 / 224 . 54 / 140 | 618 / 3410 . 582 / 2310 . 1019 / 1060 | 78 / 77 . 76 / 76 . 85 / 75 | 1096 / 1189 . 466 / 238 . 421 / 374 | -33.00 . -23.10 . -17.66 |
| >2 | 64 / 287 . 28 / 258 . 27 / 166 | 54 / 3929 . 316 / 2776 . 444 / 1619 | 78 / 77 . 77 / 76 . 85 / 77 | 1096 / 1074 . 466 / 197 . 421 / 359 | -38.03 . -27.76 . -26.98 |
| <0.5 | 25 / 326 . 36 / 250 . 17 / 176 | 397 / 3633 . 80 / 2988 . -89 / 2152 | 85 / 77 . 70 / 77 . 68 / 79 | 1096 / 107 . 466 / 300 . 421 / 369 | -35.16 . -29.88 . -35.86 |
| <1 | 160 / 192 . 154 / 127 . 93 / 100 | 2771 / 1222 . 912 / 1876 . 308 / 1754 | 80 / 75 . 75 / 77 . 73 / 82 | 1096 / 148 . 466 / 479 . 421 / 523 | -11.83 . -18.76 . -29.24 |
| <1.5 | 234 / 118 . 224 / 58 . 140 / 54 | 3410 / 618 . 2310 / 582 . 1060 / 1019 | 77 / 78 . 76 / 76 . 75 / 85 | 1096 / 280 . 466 / 428 . 421 / 451 | -5.98 . -5.82 . -16.99 |
| <2 | 287 / 64 . 258 / 28 . 166 / 27 | 3929 / 54 . 2776 / 316 . 1619 / 444 | 77 / 78 . 76 / 77 . 77 / 85 | 1096 / 561 . 466 / 440 . 421 / 430 | -0.52 . -3.16 . -7.39 |
| 0.5-1 | 136 / 218 . 118 / 164 . 75 / 118 | 2401 / 1643 . 900 / 1914 . 397 / 1665 | 79 / 76 . 77 / 75 . 74 / 80 | 1096 / 114 . 466 / 389 . 421 / 187 | -15.90 . -19.14 . -27.75 |
| 0.5-1.5 | 208 / 144 . 189 / 94 . 122 / 71 | 2994 / 1039 . 2362 / 606 . 1241 / 930 | 76 / 79 . 77 / 74 . 76 / 80 | 1096 / 283 . 466 / 423 . 421 / 216 | -10.05 . -6.06 . -15.51 |
| 0.5-2 | 262 / 90 . 222 / 64 . 148 / 44 | 3509 / 429 . 2828 / 342 . 1774 / 355 | 76 / 80 . 77 / 73 . 78 / 77 | 1096 / 561 . 466 / 417 . 421 / 226 | -4.15 . -3.42 . -5.91 |
| 1-1.5 | 74 / 279 . 68 / 218 . 46 / 146 | 605 / 3330 . 1327 / 1633 . 861 / 1328 | 72 / 79 . 77 / 75 . 80 / 78 | 1096 / 326 . 466 / 118 . 421 / 128 | -32.23 . -16.33 . -22.13 |
| 1-2 | 128 / 224 . 100 / 183 . 74 / 120 | 1098 / 2765 . 1748 / 1212 . 1393 / 752 | 74 / 79 . 77 / 75 . 83 / 76 | 1096 / 791 . 466 / 173 . 421 / 136 | -26.76 . -12.12 . -12.53 |
| 1.5-2 | 54 / 298 . 30 / 254 . 28 / 166 | 493 / 3381 . 421 / 2539 . 576 / 1487 | 78 / 77 . 76 / 76 . 87 / 77 | 1096 / 615 . 466 / 162 . 421 / 34 | -32.72 . -25.39 . -24.78 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 42 / 2 / 0 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.00 (re-deals beaten 0 of 1000); >0.35 -1.26 (re-deals beaten 0 of 1000); >0.5 -3.84 (re-deals beaten 0 of 1000); 0.5-2 -5.96 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

### Window set open (the whole open set: 12 712 windows)

#### centre ctrl1, window set open

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 644 / 121 . 617 / 176 . 374 / 57 | 2548 / 482 . 1252 / -596 . 1726 / -373 | 74 / 72 . 71 / 65 . 73 / 70 | 488 / 495 . 773 / 602 . 550 / 309 | -4.66 . 5.96 . 6.22 |
| >1 | 271 / 490 . 200 / 590 . 148 / 286 | 1434 / 1426 . 628 / 145 . 1232 / -67 | 76 / 73 . 68 / 71 . 76 / 72 | 488 / 579 . 773 / 223 . 550 / 313 | -13.80 . -1.45 . 1.11 |
| >1.5 | 138 / 626 . 81 / 710 . 62 / 372 | 1737 / 1318 . 217 / 502 . 488 / 767 | 83 / 72 . 69 / 70 . 71 / 73 | 488 / 164 . 773 / 176 . 550 / 434 | -12.75 . -5.02 . -12.78 |
| >2 | 65 / 700 . 32 / 759 . 34 / 400 | 984 / 2090 . 166 / 586 . 294 / 994 | 88 / 72 . 69 / 70 . 66 / 73 | 488 / 75 . 773 / 98 . 550 / 384 | -20.23 . -5.86 . -16.56 |
| <0.5 | 121 / 644 . 176 / 617 . 57 / 374 | 482 / 2548 . -596 / 1252 . -373 / 1726 | 72 / 74 . 65 / 71 . 70 / 73 | 488 / 75 . 773 / 841 . 550 / 531 | -24.66 . -12.52 . -28.77 |
| <1 | 490 / 271 . 590 / 200 . 286 / 148 | 1426 / 1434 . 145 / 628 . -67 / 1232 | 73 / 76 . 71 / 68 . 72 / 76 | 488 / 371 . 773 / 744 . 550 / 879 | -13.88 . -6.28 . -20.53 |
| <1.5 | 626 / 138 . 710 / 81 . 372 / 62 | 1318 / 1737 . 502 / 217 . 767 / 488 | 72 / 83 . 70 / 69 . 73 / 71 | 488 / 574 . 773 / 826 . 550 / 569 | -16.81 . -2.17 . -8.13 |
| <2 | 700 / 65 . 759 / 32 . 400 / 34 | 2090 / 984 . 586 / 166 . 994 / 294 | 72 / 88 . 70 / 69 . 73 / 66 | 488 / 560 . 773 / 827 . 550 / 502 | -9.52 . -1.66 . -4.91 |
| 0.5-1 | 368 / 392 . 418 / 378 . 229 / 203 | 927 / 1950 . 626 / 102 . 430 / 857 | 72 / 75 . 72 / 67 . 72 / 75 | 488 / 408 . 773 / 534 . 550 / 378 | -18.87 . -1.02 . -14.28 |
| 0.5-1.5 | 503 / 260 . 534 / 258 . 315 / 117 | 846 / 2218 . 1084 / -310 . 1226 / 24 | 71 / 78 . 72 / 66 . 73 / 71 | 488 / 612 . 773 / 586 . 550 / 278 | -21.47 . 3.10 . -0.39 |
| 0.5-2 | 578 / 188 . 584 / 209 . 344 / 89 | 1608 / 1504 . 1131 / -413 . 1367 / -204 | 72 / 78 . 71 / 66 . 74 / 69 | 488 / 572 . 773 / 576 . 550 / 263 | -14.55 . 4.13 . 3.39 |
| 1-1.5 | 132 / 629 . 118 / 674 . 86 / 346 | -268 / 3229 . 437 / 373 . 751 / 330 | 68 / 75 . 67 / 70 . 80 / 72 | 488 / 753 . 773 / 269 . 550 / 71 | -31.25 . -3.73 . -5.50 |
| 1-2 | 204 / 556 . 168 / 624 . 114 / 317 | 521 / 2499 . 540 / 320 . 1057 / 197 | 72 / 75 . 68 / 70 . 80 / 72 | 488 / 629 . 773 / 217 . 550 / 133 | -24.19 . -3.20 . -3.28 |
| 1.5-2 | 73 / 690 . 50 / 743 . 30 / 403 | 719 / 2231 . 88 / 700 . 211 / 1005 | 78 / 73 . 71 / 70 . 76 / 72 | 488 / 142 . 773 / 134 . 550 / 141 | -21.59 . -7.00 . -16.76 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 36 / 4 / 4 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.00 (re-deals beaten 0 of 1000); >0.35 -0.76 (re-deals beaten 0 of 1000); >0.5 -4.66 (re-deals beaten 0 of 1000); >0.71 -7.60 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

#### centre hbest, window set open

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 544 / 47 . 476 / 59 . 270 / 23 | 3535 / 434 . 4314 / 231 . 2927 / -5 | 75 / 74 . 74 / 66 . 74 / 71 | 2201 / 2208 . 748 / 836 . 519 / 522 | -4.20 . -2.31 . 0.08 |
| >1 | 306 / 285 . 242 / 292 . 152 / 146 | 25 / 3892 . 2382 / 2150 . 2334 / 682 | 73 / 77 . 75 / 72 . 78 / 70 | 2201 / 2921 . 748 / 835 . 519 / 442 | -37.66 . -21.50 . -11.37 |
| >1.5 | 178 / 414 . 114 / 420 . 78 / 216 | -553 / 4430 . 119 / 4438 . 1224 / 1867 | 77 / 74 . 72 / 74 . 75 / 74 | 2201 / 2705 . 748 / 904 . 519 / 466 | -42.87 . -44.38 . -31.12 |
| >2 | 96 / 496 . 50 / 482 . 36 / 256 | -1710 / 5493 . -43 / 4450 . 791 / 2394 | 75 / 75 . 76 / 74 . 83 / 73 | 2201 / 2807 . 748 / 605 . 519 / 425 | -53.16 . -44.50 . -39.89 |
| <0.5 | 47 / 544 . 59 / 476 . 23 / 270 | 434 / 3535 . 231 / 4314 . -5 / 2927 | 74 / 75 . 66 / 74 . 71 / 74 | 2201 / 122 . 748 / 243 . 519 / 407 | -34.21 . -43.14 . -48.79 |
| <1 | 285 / 306 . 292 / 242 . 146 / 152 | 3892 / 25 . 2150 / 2382 . 682 / 2334 | 77 / 73 . 72 / 75 . 70 / 78 | 2201 / 398 . 748 / 782 . 519 / 405 | -0.24 . -23.82 . -38.89 |
| <1.5 | 414 / 178 . 420 / 114 . 216 / 78 | 4430 / -553 . 4438 / 119 . 1867 / 1224 | 74 / 77 . 74 / 72 . 74 / 75 | 2201 / 503 . 748 / 762 . 519 / 365 | 5.35 . -1.19 . -20.41 |
| <2 | 496 / 96 . 482 / 50 . 256 / 36 | 5493 / -1710 . 4450 / -43 . 2394 / 791 | 75 / 75 . 74 / 76 . 73 / 83 | 2201 / 619 . 748 / 639 . 519 / 397 | 16.55 . 0.43 . -13.19 |
| 0.5-1 | 238 / 354 . 230 / 304 . 124 / 174 | 3433 / 439 . 1912 / 2653 . 726 / 2305 | 77 / 73 . 74 / 74 . 70 / 77 | 2201 / 368 . 748 / 733 . 519 / 327 | -4.25 . -26.53 . -38.42 |
| 0.5-1.5 | 367 / 224 . 359 / 176 . 194 / 100 | 4015 / -161 . 4195 / 390 . 1896 / 1189 | 74 / 77 . 74 / 71 . 74 / 74 | 2201 / 512 . 748 / 840 . 519 / 305 | 1.55 . -3.90 . -19.81 |
| 0.5-2 | 448 / 143 . 427 / 106 . 233 / 60 | 5079 / -1318 . 4255 / 225 . 2422 / 737 | 75 / 74 . 74 / 70 . 73 / 78 | 2201 / 588 . 748 / 680 . 519 / 391 | 12.75 . -2.25 . -12.28 |
| 1-1.5 | 129 / 464 . 128 / 406 . 74 / 222 | 601 / 3541 . 2263 / 2321 . 1243 / 1859 | 66 / 77 . 76 / 73 . 82 / 72 | 2201 / 564 . 748 / 188 . 519 / 212 | -34.27 . -23.21 . -30.99 |
| 1-2 | 210 / 384 . 194 / 341 . 114 / 183 | 1735 / 2420 . 2356 / 2156 . 1826 / 1408 | 73 / 76 . 75 / 72 . 78 / 73 | 2201 / 882 . 748 / 673 . 519 / 263 | -23.42 . -21.56 . -23.46 |
| 1.5-2 | 86 / 510 . 65 / 470 . 40 / 253 | 1052 / 2974 . 130 / 4420 . 526 / 2372 | 80 / 74 . 71 / 74 . 70 / 75 | 2201 / 430 . 748 / 677 . 519 / 135 | -28.78 . -44.20 . -39.54 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 33 / 8 / 3 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.39 (re-deals beaten 0 of 1000); >0.35 -1.41 (re-deals beaten 0 of 1000); >0.5 -4.34 (re-deals beaten 0 of 1000); 0.5-2 -12.28 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

#### centre hr7, window set open

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 518 / 44 . 450 / 56 . 252 / 24 | 2942 / 473 . 5159 / 307 . 2886 / -16 | 76 / 78 . 76 / 72 . 78 / 69 | 2276 / 2343 . 475 / 484 . 438 / 438 | -4.58 . -3.07 . 0.27 |
| >1 | 284 / 279 . 234 / 280 . 138 / 141 | -518 / 3920 . 3048 / 2272 . 2142 / 728 | 73 / 79 . 76 / 75 . 81 / 73 | 2276 / 3477 . 475 / 238 . 438 / 385 | -37.93 . -22.71 . -12.14 |
| >1.5 | 173 / 394 . 111 / 401 . 66 / 210 | -1263 / 4587 . 1399 / 3984 . 974 / 1896 | 76 / 76 . 75 / 75 . 84 / 75 | 2276 / 3575 . 475 / 252 . 438 / 394 | -44.39 . -39.84 . -31.61 |
| >2 | 92 / 473 . 52 / 460 . 32 / 244 | -1868 / 5242 . 369 / 5026 . 415 / 2455 | 77 / 76 . 72 / 76 . 86 / 77 | 2276 / 3179 . 475 / 267 . 438 / 430 | -50.73 . -50.26 . -40.91 |
| <0.5 | 44 / 518 . 56 / 450 . 24 / 252 | 473 / 2942 . 307 / 5159 . -16 / 2886 | 78 / 76 . 72 / 76 . 69 / 78 | 2276 / 107 . 475 / 264 . 438 / 362 | -28.47 . -51.59 . -48.10 |
| <1 | 279 / 284 . 280 / 234 . 141 / 138 | 3920 / -518 . 2272 / 3048 . 728 / 2142 | 79 / 73 . 75 / 76 . 73 / 81 | 2276 / 187 . 475 / 376 . 438 / 413 | 5.01 . -30.48 . -35.69 |
| <1.5 | 394 / 173 . 401 / 111 . 210 / 66 | 4587 / -1263 . 3984 / 1399 . 1896 / 974 | 76 / 76 . 75 / 75 . 75 / 84 | 2276 / 353 . 475 / 338 . 438 / 401 | 12.22 . -13.99 . -16.23 |
| <2 | 473 / 92 . 460 / 52 . 244 / 32 | 5242 / -1868 . 5026 / 369 . 2455 / 415 | 76 / 77 . 76 / 72 . 77 / 86 | 2276 / 665 . 475 / 346 . 438 / 424 | 18.08 . -3.69 . -6.92 |
| 0.5-1 | 234 / 330 . 218 / 290 . 118 / 160 | 3458 / -58 . 2076 / 3333 . 745 / 2125 | 80 / 74 . 76 / 75 . 74 / 79 | 2276 / 187 . 475 / 378 . 438 / 241 | 0.56 . -33.33 . -35.42 |
| 0.5-1.5 | 348 / 218 . 340 / 170 . 188 / 90 | 4114 / -774 . 3760 / 1646 . 1959 / 957 | 76 / 77 . 76 / 74 . 76 / 80 | 2276 / 357 . 475 / 428 . 438 / 256 | 7.49 . -16.46 . -15.96 |
| 0.5-2 | 428 / 138 . 399 / 106 . 220 / 56 | 4763 / -1389 . 4802 / 762 . 2471 / 399 | 76 / 77 . 76 / 72 . 78 / 78 | 2276 / 705 . 475 / 391 . 438 / 319 | 13.44 . -7.62 . -6.65 |
| 1-1.5 | 114 / 454 . 118 / 390 . 72 / 208 | 757 / 2601 . 1665 / 3678 . 1355 / 1702 | 68 / 78 . 76 / 75 . 80 / 77 | 2276 / 476 . 475 / 211 . 438 / 129 | -25.17 . -36.78 . -28.37 |
| 1-2 | 192 / 372 . 182 / 329 . 108 / 174 | 1449 / 1925 . 2690 / 2638 . 1745 / 1144 | 71 / 79 . 77 / 75 . 81 / 75 | 2276 / 1051 . 475 / 207 . 438 / 261 | -18.63 . -26.38 . -19.06 |
| 1.5-2 | 81 / 486 . 62 / 452 . 35 / 242 | 692 / 2752 . 1041 / 4407 . 540 / 2312 | 75 / 76 . 78 / 75 . 84 / 77 | 2276 / 795 . 475 / 173 . 438 / 254 | -26.63 . -44.07 . -38.53 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 26 / 18 / 0 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.33 (re-deals beaten 0 of 1000); >0.35 -1.29 (re-deals beaten 0 of 1000); >0.5 -4.58 (re-deals beaten 0 of 1000); <2 -6.93 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

## Table 2: the 9 fixed NATR3 bins (his 4 edges plus 0.18 / 0.25 / 0.35 / 0.71)

#### Table 2, the 9 bins, run-H best (cell 1000), class i, NATR3 at the first fill

Cell = positions | net $ | win rate % | realised drawdown $ of the bin's own positions in exit order (month starts at 0); median of the 4 phases; D0 = 10 000 $; a bin is (lower edge, upper edge].

| NATR at the entry = the decision second of the first fill (% of the price) | Oct | Nov | Dec 1-18 |
|---|---|---|---|
| (0, 0.18] | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |
| (0.18, 0.25] | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |
| (0.25, 0.35] | 4.5 \| 154 \| 100.0 \| 0 | 5 \| -6 \| 55.0 \| 42 | 1 \| -2 \| 66.7 \| 5 |
| (0.35, 0.5] | 24 \| 252 \| 81.3 \| 122 | 33.5 \| 157 \| 64.2 \| 276 | 15 \| -43 \| 73.2 \| 369 |
| (0.5, 0.71] | 52.5 \| 1054 \| 76.2 \| 84 | 53 \| 117 \| 67.9 \| 838 | 37.5 \| 461 \| 73.6 \| 112 |
| (0.71, 1] | 81.5 \| 1273 \| 80.1 \| 386 | 72.5 \| 794 \| 75.2 \| 303 | 45 \| 155 \| 69.5 \| 163 |
| (1, 1.5] | 82 \| 474 \| 69.4 \| 399 | 73 \| 1790 \| 78.8 \| 92 | 47.5 \| 801 \| 84.2 \| 200 |
| (1.5, 2] | 60.5 \| 898 \| 82.9 \| 280 | 33.5 \| 380 \| 75.8 \| 171 | 29 \| 497 \| 81.4 \| 131 |
| > 2 | 64.5 \| -58 \| 73.0 \| 808 | 28.5 \| 30 \| 84.8 \| 462 | 29 \| 759 \| 81.0 \| 367 |
| unknown | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |

#### Table 2, the 9 bins, run-H best (cell 1000), the whole open set, NATR3 at the first fill

Cell = positions | net $ | win rate % | realised drawdown $ of the bin's own positions in exit order (month starts at 0); median of the 4 phases; D0 = 10 000 $; a bin is (lower edge, upper edge].

| NATR at the entry = the decision second of the first fill (% of the price) | Oct | Nov | Dec 1-18 |
|---|---|---|---|
| (0, 0.18] | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |
| (0.18, 0.25] | 0 \| 0 \|  \| 0 | 1 \| 39 \| 100.0 \| 0 | 0 \| 0 \|  \| 0 |
| (0.25, 0.35] | 6 \| 146 \| 83.3 \| 13 | 7.5 \| 40 \| 70.8 \| 42 | 2 \| 13 \| 75.0 \| 5 |
| (0.35, 0.5] | 40.5 \| 292 \| 72.3 \| 122 | 50.5 \| 165 \| 64.4 \| 296 | 20 \| -22 \| 70.8 \| 397 |
| (0.5, 0.71] | 102.5 \| 1549 \| 76.6 \| 142 | 108 \| 664 \| 71.1 \| 837 | 59 \| 313 \| 68.9 \| 223 |
| (0.71, 1] | 135.5 \| 1943 \| 78.1 \| 386 | 122 \| 1235 \| 75.3 \| 335 | 66.5 \| 395 \| 69.9 \| 178 |
| (1, 1.5] | 129 \| 601 \| 66.4 \| 564 | 128.5 \| 2263 \| 75.9 \| 188 | 74 \| 1243 \| 82.5 \| 212 |
| (1.5, 2] | 85.5 \| 1052 \| 79.9 \| 430 | 65 \| 130 \| 71.2 \| 677 | 40.5 \| 526 \| 69.6 \| 135 |
| > 2 | 96 \| -1710 \| 74.7 \| 2807 | 49.5 \| -43 \| 75.8 \| 605 | 36 \| 791 \| 83.2 \| 425 |
| unknown | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |

The same for run-H rank 7 and `ctrl:1`, the nine classes and the 24-h column: `tables-label/label-<class>-3h.md`, `-24h.md`; the share of the month's armed windows per bin: `tables-label/armed-<class>-3h.md` (run-H best, class i, share of the month's armed windows Oct / Nov / Dec: (0.25, 0.35] 5.0 / 5.9 / 2.6 %, (0.35, 0.5] 21.8 / 24.4 / 15.1 %, (0.5, 0.71] 29.0 / 28.2 / 28.9 %, (0.71, 1] 21.9 / 20.8 / 23.9 %, (1, 1.5] 12.9 / 11.8 / 16.9 %, (1.5, 2] 5.0 / 5.5 / 8.0 %, above 2 4.2 / 3.4 / 4.6 %; bins up to 0.25 hold 0.1 %).

## Table 3: the 44 forms
Per centre, class i and open: Z per phase, Z median, Z', the re-deal count, the neighbours, rules a - f and the label words: `tables-natr/table3-i.md`, `table3-open.md` (classes ii, iii, iv: the same tables without a label word, PS-1434 W). Counts: forms with Z > 0 in the 4 phases: 0 of 44 in all 6 (centre, window set) pairs; forms with median Z' > 0 (net / drawdown ratio above the whole book's in all 3 months): 0 of 44; re-deals beaten by the best real form: 0 of 1 000. The month floor of the drawdown in Z' (the worst single position of the whole book of the month; PS-1434 iii'): run-H best, class i, phase 0: 583 / 344 / 448 $; open set 1 910 / 430 / 448 $ (`scan/floor-<class>.tsv`). Caveat that changes how to read the null: the two forms «>0.18» and «>0.25» throw (almost) nothing and equal the no-cut book, so Z = 0 in every real and every re-dealt dataset; the null's largest Z is therefore 0.00 and the bar of rule (b) is Z > 0 plus beating 0 of 1 000: «no form beats the re-deals» and «no form has Z > 0» are the same fact here.

## Profiles (S-A / S-B / S-K5; label only; D1 of run I pending)
Read rule of PS-1433 Part 3 (a level «beats» a neighbour when in 3 of 3 months its lowest phase is above the neighbour's highest phase; «works better» needs single-peaked curve, 2 of 3 centres and 3 of 3 leave-one-month-out folds): all 15 (class × axis) cells «not distinguishable at this step; the widest level stays» (`tables-prof/profile-labels.tsv`; S-B level 0 passes in 1 of 3 centres on class i and on the open set). All five classes, three centres, all months and phases: `tables-prof/profile-<class>-<axis>.md`, `profiles.tsv`.

#### Profiles, centre run-H best (cell 1000), class i (kept by the stored rules)

Units: m = % of D0 = 10 000 $ per 30 days (months start at 0; lowest … highest of the 4 phases); net $ = the sum of the three tune months, median phase; Δ = the widest level minus this level, what this level throws away (a difference of two books: the books do not nest).


**S-A hour-rank top N (1000 = all, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 5 | 16.8 … 23.6 | 16.6 … 21.3 | 28.6 … 38.2 | 16.6 | 504 | 5839 | 434 | 4368 |
| 10 | 27.2 … 39.2 | 20.6 … 26.4 | 30.3 … 40.5 | 20.6 | 686 | 7724 | 250 | 2483 |
| 15 | 30.9 … 42.4 | 25.5 … 28.5 | 38.0 … 47.9 | 25.5 | 794 | 8867 | 144 | 1340 |
| 20 | 32.8 … 44.5 | 28.5 … 33.0 | 38.1 … 55.3 | 28.5 | 854 | 9236 | 82 | 972 |
| 25 | 35.3 … 47.0 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 875 | 9521 | 62 | 686 |
| 30 | 35.9 … 47.4 | 30.4 … 34.9 | 38.2 … 53.9 | 30.4 | 890 | 9774 | 48 | 434 |
| 40 | 36.4 … 47.7 | 31.1 … 35.0 | 41.5 … 55.9 | 31.1 | 907 | 10104 | 30 | 104 |
| 60 | 39.8 … 51.1 | 25.4 … 30.1 | 41.5 … 56.2 | 25.4 | 916 | 10100 | 20 | 108 |
| 1000 | 42.7 … 51.9 | 23.9 … 28.4 | 39.9 … 58.2 | 23.9 | 937 | 10208 | 0 | 0 |

**S-B 1-s range gate in sigma (0 = gate off, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 0 | 59.0 … 67.5 | 62.5 … 72.2 | 132.5 … 139.8 | 58.9 | 3342 | 21707 | 0 | 0 |
| 1 | 47.4 … 54.5 | 45.6 … 58.0 | 61.1 … 72.1 | 45.6 | 1562 | 14640 | 1779 | 7067 |
| 1.25 | 41.5 … 52.8 | 33.9 … 48.0 | 43.3 … 58.7 | 33.9 | 1269 | 12327 | 2072 | 9379 |
| 1.5 | 42.1 … 45.1 | 28.6 … 39.8 | 46.9 … 51.8 | 28.6 | 1044 | 10853 | 2298 | 10854 |
| 1.75 | 35.3 … 47.0 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 875 | 9521 | 2466 | 12185 |
| 2 | 35.1 … 47.3 | 22.8 … 35.0 | 28.6 … 54.0 | 22.8 | 750 | 9345 | 2592 | 12362 |
| 2.5 | 30.7 … 43.3 | 22.7 … 33.0 | 20.3 … 46.0 | 20.3 | 552 | 8546 | 2789 | 13160 |
| 3 | 24.0 … 35.9 | 23.5 … 33.2 | 16.6 … 28.7 | 16.6 | 420 | 7105 | 2922 | 14602 |
| 4 | 24.3 … 27.1 | 17.9 … 23.3 | -1.7 … 17.9 | -1.7 | 273 | 5451 | 3068 | 16256 |

**S-K5 sigma floor as a share of the price (0.0001 = 0.01 %, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 0.0001 | 35.4 … 47.9 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 876 | 9606 | 0 | 0 |
| 0.0002 | 35.3 … 47.1 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 875 | 9526 | 1 | 79 |
| 0.0004 | 35.3 … 47.0 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 875 | 9521 | 1 | 84 |
| 0.0008 | 34.9 … 46.7 | 29.0 … 32.9 | 38.0 … 55.3 | 29.0 | 874 | 9475 | 2 | 130 |

#### Profiles, centre run-H best (cell 1000), the whole open set

Units: m = % of D0 = 10 000 $ per 30 days (months start at 0; lowest … highest of the 4 phases); net $ = the sum of the three tune months, median phase; Δ = the widest level minus this level, what this level throws away (a difference of two books: the books do not nest).


**S-A hour-rank top N (1000 = all, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 5 | 2.1 … 8.9 | 17.3 … 26.4 | 34.4 … 49.9 | 2.1 | 787 | 5614 | 784 | 7149 |
| 10 | 25.3 … 32.0 | 28.1 … 38.1 | 35.3 … 55.7 | 25.3 | 1106 | 9093 | 466 | 3670 |
| 15 | 28.3 … 37.7 | 32.8 … 42.7 | 44.6 … 65.0 | 28.3 | 1282 | 10725 | 288 | 2039 |
| 20 | 30.9 … 40.4 | 33.2 … 47.1 | 40.3 … 70.9 | 30.9 | 1386 | 10975 | 184 | 1788 |
| 25 | 32.8 … 43.0 | 36.3 … 50.2 | 39.6 … 70.8 | 32.8 | 1418 | 11478 | 152 | 1285 |
| 30 | 35.0 … 43.1 | 36.7 … 51.1 | 41.1 … 70.4 | 35.0 | 1447 | 11714 | 124 | 1049 |
| 40 | 36.8 … 44.7 | 37.3 … 51.5 | 49.1 … 73.6 | 36.8 | 1483 | 12235 | 88 | 528 |
| 60 | 42.1 … 49.9 | 34.7 … 45.9 | 48.3 … 75.9 | 34.7 | 1514 | 12369 | 56 | 395 |
| 1000 | 41.7 … 51.5 | 31.5 … 45.2 | 45.4 … 72.2 | 31.5 | 1571 | 12763 | 0 | 0 |

**S-B 1-s range gate in sigma (0 = gate off, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 0 | 74.3 … 86.4 | 94.6 … 108.5 | 165.3 … 173.2 | 74.4 | 5392 | 28581 | 0 | 0 |
| 1 | 47.5 … 64.8 | 67.5 … 87.3 | 75.2 … 94.7 | 47.5 | 2571 | 18326 | 2822 | 10255 |
| 1.25 | 40.2 … 49.2 | 45.9 … 76.0 | 48.7 … 76.2 | 40.2 | 2081 | 15284 | 3312 | 13297 |
| 1.5 | 42.0 … 47.4 | 42.0 … 61.4 | 53.9 … 65.0 | 42.0 | 1704 | 12839 | 3688 | 15742 |
| 1.75 | 32.8 … 43.0 | 36.3 … 50.2 | 39.6 … 70.8 | 32.8 | 1418 | 11478 | 3974 | 17103 |
| 2 | 36.9 … 44.1 | 34.2 … 50.4 | 35.6 … 64.3 | 34.2 | 1207 | 10477 | 4186 | 18104 |
| 2.5 | 25.6 … 38.3 | 35.9 … 42.1 | 21.2 … 52.4 | 21.3 | 882 | 9040 | 4510 | 19541 |
| 3 | 18.3 … 28.9 | 30.4 … 41.9 | 16.6 … 33.1 | 16.6 | 662 | 7011 | 4731 | 21570 |
| 4 | 11.6 … 17.3 | 20.9 … 30.1 | -0.4 … 20.6 | -0.4 | 420 | 4695 | 4973 | 23886 |

**S-K5 sigma floor as a share of the price (0.0001 = 0.01 %, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 0.0001 | 34.4 … 44.8 | 36.3 … 50.2 | 39.6 … 70.8 | 34.4 | 1421 | 11591 | 0 | 0 |
| 0.0002 | 33.6 … 44.0 | 36.3 … 50.2 | 39.6 … 70.8 | 33.6 | 1420 | 11480 | 2 | 111 |
| 0.0004 | 32.8 … 43.0 | 36.3 … 50.2 | 39.6 … 70.8 | 32.8 | 1418 | 11478 | 2 | 114 |
| 0.0008 | 32.4 … 43.1 | 36.1 … 50.2 | 39.8 … 71.0 | 32.4 | 1416 | 11330 | 4 | 261 |

## Cells, trials, speed
- Cells run: 3 no-cut label cells × 9 classes (`--dump-pos`); 135 form cells (3 centres × (44 forms + the no-cut cell)) × 5 window sets; 60 profile cells × 5 window sets. Distinct base strings added to the trial counter: 57 (profiles) + 132 (forms) = 189 (nothing dropped), on top of 45 077 (L-1045) and the 37 of run I (L-1047). Every label reads «best of 44 forms × 3 centres × 2 window sets, 3 tune months, 0 untuned days» (PS-1434 W), and there is none.
- Wall: label dumps 9 classes 275 s; form cells 5 sets 643 s; profile cells 5 sets 683 s; scan 24 s; guard 20 s (engine units `tk1125-vol-cut-*` on srv under `/data/p42-engine.lock`, 8 threads, `MemoryMax 40G`); wall log `wall.txt`. Lever used: one driver pass per window class with all cells (form cells 1.0 s a cell on class i against the base 0.67 s: inside 2× of the base).
- Binaries: alpha-wickentry md5 bd9e7d56 and alpha-wickwin md5 f6b55c13 built on srv from commit 008e2e4aa (the clippy fixes of 1e585d836 change no behaviour); cell files sha256: label 65c21899..., profiles 4e465a38..., levels d90591d1..., forms a012ff35... (`cells.sha256`).

## Deviations to carry into the report
1. The critic's FIX of PS-1433 Part 2 (floor (iii'), shared re-deal (iv'), guard labels (ix'), window sets (W), engine column (viii')) was registered as PS-1434 and run under the amended rules; (i), (ii), (v) - (viii) of the executor's readings were PASS and unchanged. The guard never reached its threshold (s 0.09 against 0.41), so (ix') changed nothing in the numbers.
2. Run G's contexts had dangling `natr` links: the first label run carried NATR3 = NaN everywhere; it was stopped unread and redone after the 3-h series was cut fresh (`run_volcut.sh ctx24` now writes both series). Its outputs were deleted.
3. The release binaries were first built on Sofia by default (`binrel` goes to Sofia unless `CHECK_HOST=srv`) and rebuilt on srv; my two files on Sofia were removed (nothing was run there).
4. The profile run went straight to the full run (no `pilot` pass): class i took 139.8 s, no cell blew up.
5. Not checked: the 24-h column in the form scan (label table only); the engine-cell comparison of rule (f) was computed for every form (`scan/engine-<class>.tsv`, columns «engine minus kept, net count» and net $, PS-1434 viii') but no form reached rule (a), so (f) decides nothing.

## Next
1. Coordinator: critic on this result page (the numbers above are mine; counts and files are in the tables).
2. To the owner via the coordinator (not blocking): «твой NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?» If his NATR is another candle or period, the same forms can be re-cut on that ruler (one `alpha-wickwin ctx` series and one scan, about 5 min of engine).
3. Not done by this study: Feb - Jul (frozen), a cut as a rejecting condition (needs a value he names after Table 1), D1 of run I for the marked drawdown.

## Predecessor state (executor 2, stopped at context 265k; the paragraphs below are history, the stage log above is current)

Branch `t3/tk1125-vol-cut` (the same commits are on `t3/tk1125-volatility-cutoff-grid`). Tune months only (Oct 1-31, Nov 1-30, Dec 1-18 2026); Feb - Jul NOT read. Owner words: «также нужно выяснить ан какой отсечке волатильности это все лучше работает» · «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки» · «не мы пока считаем по месяцам. с обнулением» · «нельзя делать процентили. потому что если рынок тихий мы берем верх процентиля и все равно это ТИХО».

## What is settled (read these, do not re-derive)
- **Pre-registration: Chronicle PS-1433** (amendment to PS-1432, `--prereg`, immutable): Part 1 = the § 4 spec text of `docs/research/reviews/tk1125-turbo-critic-2026-12-20-natr-grid.md` verbatim (8 fixed edges 0.18 0.25 0.35 0.5 0.71 1.0 1.5 2.0 % of the price, ruler NATR3 at the decision second of the first fill, 9 bins, 44 forms, Z / Z', 1 000-draw re-deal on coin x UTC day, read rule (a) - (f), table 1 of his four edges, no merge, no pass 2); Part 2 = window sets, run order, the choices the spec left open (i - ix), cell hashes, trials; Part 3 = the one-axis profiles S-A / S-B / S-K5 (levels, read rule, Drop basis rows P1 - P3). Body: `prereg-amendment.md` in this directory. The x1.5 ladder, the merge-at-30 rule, pass 2 and the eta-squared choice of the ruler are CANCELLED (the older text of this card is replaced).
- Cell files (generated on srv by `tools/p42/tk1125/volcut/run_volcut.sh cells`, sha256 in the amendment): `/data/tk1125/vol-cut/{cells-label.tsv (3 rows: 1000 = run-H best, 2000 = run-H rank 7, 3000 = live R2 ctrl:1), cells-prof.tsv (60 rows = 57 new + 3 centres), levels.tsv}`. The form cells file `cells-natr.tsv` is made by `run_volcut.sh natrcells` AFTER the ruler guard (135 rows; 63 if the guard drops 0.18 / 0.35 / 0.71).
- Facts of the predecessor still true: class contexts of run G on srv `/data/tk1125/run-g/ctx-cls/<class>/<ym>/` (read only; classes i ii iii iii-nk2..nk5 iv open); the engine lock `/data/p42-engine.lock` was free at 21:10 20.12 (run I may hold it: wait, never kill, no pkill); `retune run --dump-pos` writes `positions.tsv` and `windows-nat.tsv`; the driver groups cells by filter setting (the sf profile makes 4 groups per centre), cells with the gate off or N = all arm up to 23 x more seconds: do `run_volcut.sh prof pilot` first.

## Code in this branch (commit after 38a45cd7a)
- `src/wickentry/retune/natr.rs` (NEW, Rust, В-339): `retune natr-cells` (form cells from the no-cut rows), `retune natr-guard` (ruler guard, step 0 iii: odd against even minutes of the 180 candles at every phase-0 position's first fill, `--cell 0` = all cells of the file; s = rms relative difference; s > 0.41 drops 0.18 / 0.35 / 0.71), `retune natr-scan` (bins x month x phase x 3 h / 24 h, 44 forms, S, Z, Z', seeded re-deal, leave one month out, labels (a) - (f), engine-cell comparison; writes `bins-<class>.tsv forms-detail-<class>.tsv forms-<class>.tsv null-<class>.tsv lomo-<class>.tsv engine-<class>.tsv`); tests `natr_tests.rs` (44 / 20 forms, edge ties, neighbours, date arithmetic, a planted loss that must be labelled and become «slot-driven» when the engine disagrees, shuffled NATR in <= 3 of 24 datasets). Wired in `src/bin/alpha-wickentry.rs`. **NEVER COMPILED CLEAN YET:** the first compile found one format-string error (fixed), the closure annotation of `parse_centres` was added blind; expect 1 - 3 more compile / clippy errors (lint-gate: no indexing, unwrap, `as` casts, float `==`; they count against the budget).
- Two red tests of the predecessor fixed (my cause: `0.01f32` widened to f64 is 0.00999999977, so «< 1 %» was true on the tie): `extras_tests.rs natr_band_mask_...` and `retune/tests.rs the_natr_bounds_arm_only_seconds_inside_the_band` now use powers of two (0.78125 / 1.5625 / 3.125 %). Result of the other 83 `wickentry::` tests in that run: passed. Not yet rerun after the fix: `wickentry::`, `wickfit::tests::natr_window_look`, `wickwin::tests_ctx`.
- Glue (`tools/p42/tk1125/volcut/`): `volcut_cells.py` (cells), `run_volcut.sh` (modes `cells ctx24 label prof [pilot] guard natrcells natr scan tables`), `volcut_labels.py` (md tables of positions by bin + armed-window share per bin by month + a control that the Python realised drawdown of ALL positions equals the engine book's `dd`), `volcut_profiles.py` (curves, what each level throws away against the widest, read rule for profiles). Files written on Windows must be LF (`sed -i 's/\r$//'`) before `scp` to srv.

## Brief items, honest account
1 tests: NOT done (compile error found and fixed once; rerun the three filters). 2 pre-registration: done, PS-1433. 3 label table: NOT done (code and glue written, nothing run). 4 profiles: NOT done. 5 report, trial counter: NOT done (trials in PS-1433: 57 + 132 distinct base strings, 117 if edges are dropped). «NATR: done» NOT done.

## Next (in order)
1. Run the three test filters (`CHECK_HOST=srv bash tools/vps-check.sh . test <filter>` > file, in a plain background command, never an inner `&`: it dies with the shell; retry on rc 127 / ssh banner timeout), then `vps-check . clippy` and `cargo fmt --check`; fix the code (the cause is ours).
2. Build on srv: `ALPHA_COMMIT=<sha> BIN_NAME=alpha-wickentry BIN_OUT=/data/tk1125/vol-cut/bin/alpha-wickentry bash tools/vps-check.sh . binrel`, same for `alpha-wickwin`; copy `tools/p42/tk1125/volcut/*` to `/data/tk1125/vol-cut/code/`.
3. Under `flock /data/p42-engine.lock systemd-run --unit=tk1125-vol-cut-<x> --collect --wait --pipe -p MemoryMax=40G -p Nice=19 -E BW=.. -E BE=.. bash run_volcut.sh <mode>`: `ctx24` (24-h series + class contexts), `label` (positions dumps, 9 classes), then `guard` (class open and i) — decide DROP from s > 0.41; the counts of step 0 (positions, coin-days per bin, armed-window share, lowest NATR3 that passed the relative filters per month) go into a `chron add` measure entry BEFORE money is read; `natrcells`, `natr` (135 cells x 5 classes ≈ 12 min model), `prof pilot` then `prof`, `scan` (`DROP=..`), `tables`.
4. README: label table (his four edges first, table 1), the 44 forms with Z / Z' / re-deal count / label per centre and class, the armed-window share by bin and month, the profiles (curve per month and class, what each level throws away against the widest: trades, net $, win rate, worst month), units in words (% of D0 = 10 000 $), month drawdown with reset, trial counter; report «NATR: done <SHA>»; commit, push `t3/tk1125-vol-cut`.
5. To the owner via the coordinator (not blocking): «твой NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?».

## Deviations to carry into the report
The choices (i) - (ix) of PS-1433 Part 2 are mine where the spec was silent (ties on an edge, ratio floor of 1 $, the re-deal null as the maximum over forms of the median-phase Z, rule (d) / (e) / (f) readings); the critic should settle them. Nothing of this study has run: no money read, no label.
