# TK-1125 / H-539: quick fills at a smaller blow — the reading

**Word, fine step, days seen: «no», not a candidate.** Both readings are missed, and not in the same way. The book at 4 ms: better than live at an equal drawdown in **0.88** of the draws (needed 0.9), than 5 % / 20 ms in 0.85 (needed 0.8, passes): «not shown», not «worse». The network: at 8 ms better than live at 8 ms in **0.01** of the draws, -382 $ (3-day blocks [-682; -70]): worse. Mean win / mean loss 1.54 (passes). Page: `quick-small-draft.md` (33840cfc4).

Rows read: 4 ms after `book stop-news` (one clock). 8 ms rows: the engine as is (refusal news = `bf` = 8, fill instant), like 1808. Binary of the engine: H-536's, unchanged. Gates: 1504 = stored and 3300 = stored (422 of 422 lots) on all four grids. Blind: the main has 341 lots a grid on the fine step, exactly the critic's count; 98 lots of 5 % / 20 ms are not the same fill in the main (56 with a main lot within 60 s); small lots beside a 5 % lot 48, on their own blow 187.

## The set, % of 500 $ (fine step; 1 Oct – 18 Dec)

| row | $ | % | drawdown $ | % | Sharpe | lots | won | plus / minus | worst $ | МПП R | МПУ R | Oct / Nov / Dec $ | long / short $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| main 3 % / 20 ms, 4 ms | 1 128 | 226 | 44 | 8.7 | 13.1 | 341 | 63 % | 1.54 | −18.4 | 2.71 | −1.03 | 572 / 368 / 188 | 487 / 641 |
| 5 % / 20 ms, 4 ms | 695 | 139 | 35 | 7.0 | 10.2 | 191 | 64 % | 1.52 | −16.8 | 2.61 | −0.87 | 380 / 250 / 65 | 314 / 381 |
| live 5 % MACD, 4 ms | 954 | 191 | 52 | 10.5 | 9.9 | 406 | 56 % | 1.53 | −17.4 | 2.09 | −0.87 | 569 / 271 / 114 | 525 / 429 |
| main, 8 ms | 192 | 38 | 129 | 25.8 | 2.5 | 240 | 49 % | 1.32 | −24.0 | 2.19 | −1.43 | 264 / −101 / 29 | 124 / 68 |
| live, 8 ms | 575 | 115 | 50 | 10.0 | 6.7 | 363 | 52 % | 1.48 | −16.6 | 1.81 | −1.00 | 360 / 127 / 88 | 319 / 256 |

At live's drawdown (52 $) the main makes 1 359 $ against 954; at 5 % / 20 ms's drawdown (35 $) 909 $ against 695.

## Every contract (beside; the word does not name it)

| row | $ | % | drawdown $ | Sharpe | lots | won | plus / minus | worst $ |
|---|---|---|---|---|---|---|---|---|
| main, 4 ms | 1 151 | 230 | 172 | 8.6 | 735 | 54 % | 1.36 | −40.4 (HANAUSDT) |
| 5 % / 20 ms, 4 ms | 835 | 167 | 76 | 9.4 | 410 | 55 % | 1.49 | −26.2 |
| live, 4 ms | 1 262 | 252 | 143 | 8.4 | 1 142 | 49 % | 1.48 | −26.2 |
| main, 8 ms | −103 | −21 | 248 | −1.0 | 511 | 45 % | 1.14 | −61.0 |
| live, 8 ms | 835 | 167 | 154 | 6.1 | 1 072 | 47 % | 1.42 | −61.0 |

The main beats live at an equal drawdown in 0.31 of the draws.

## Paired $, fine step (band of coin-days)

| pair | $ | band | without the largest coin | without the largest day |
|---|---|---|---|---|
| main − live | +174 | −238 .. +562 | +6 (QUSDT) | +85 |
| main − 5 % / 20 ms | +433 | +110 .. +780 | +296 (−8 .. +602) | +361 |
| main 8 ms − live 8 ms | −382 | −768 .. +19 | −533 | −315 |
| 5 % / 20 ms − live | −259 | −515 .. −26 | −198 | −190 |

The 0.88 is taken at the mended exit price. At the first book after it is 0.81 (against 5 % / 20 ms 0.71), at the worse of the two 0.67 (0.60), at the tape's price 0.46 (0.45). Without QUSDT 0.69 (0.70) (verifier).

## The small lots

Small = blow under 5 %; «beside» = a lot of 5 % / 20 ms on the coin and side within 60 s (known only afterwards; a label).

| small lots | lots a grid | R | R a lot | won | $ | $, exit at the first book after | worst $ |
|---|---|---|---|---|---|---|---|
| fine, beside | 48 | −9.9 | −0.21 | 42 % | −49 | −107 | −15.5 |
| fine, on their own blow | 187 | +151.6 | +0.81 | 68 % | 758 | 827 | −18.4 |
| every contract, beside | 81 | −62.7 | −0.77 | 30 % | −313 | −479 | −40.4 |
| every contract, own | 398 | +204.9 | +0.51 | 59 % | 1 025 | 1 189 | −28.6 |

| blow | lots a grid | R a lot | $ | filled ≤ 1 ms / ≤ 4 ms after the arrival | stopped (within 1 s) |
|---|---|---|---|---|---|
| 3 – 4 % | 141 | 0.53 | 375 | 86 / 130 | 71 (62) |
| 4 – 5 % | 94 | 0.71 | 334 | 61 / 82 | 51 (44) |
| 5 % and more | 106 | 0.79 | 419 | 74 / 99 | 41 (32) |
| all | 341 | 0.66 | 1 128 | 221 / 311 | 163 (138) |

- **8 ms:** the order stands as long as at 4 ms (median 18 ms), only 4 ms later, because the taking back flies too. 177 of the 341 fills are lost (-687 $), 137 change (-440), 76 are new (+187), 27 stay (+3). The dearest: 92 lots of +1.39 R whose price had been there and did not come back. By tape prices $ fall evenly with the flight, 1 880 at 3 ms, 1 447 at 4, 1 243 at 5, 786 at 6, 418 at 8; live 1 477, 1 321, 1 029, 924, 714. From 6 ms on live makes more (verifier). Like for like live goes 1 009 -> 575 $, the main 1 081 -> 192.
- **Crowding** (prints in 24 ms around the send, median): 3 – 5 % 1 308, 5 % and more 1 384; class of 1 000 and more 0.77 and 0.82. Small blows are no less crowded. Every contract: 903 and 1 034.
- **Exit at the first book after**, fine step: main 1 178 $ (mended 1 128), 5 % / 20 ms 756 (695), live 998 (954), main 8 ms 308 (192).

## Sizes and stopped losses (fine step)

Size = 5 $ / (stop + 4.9 bps of fees), at most 500 $ and never more than was filled.

| main 3 % / 20 ms | lots | size p25 / p50 / p75 $ | at the 500 $ limit | less than planned (fills) | loss of a stopped lot, R: median / 90th / worst |
|---|---|---|---|---|---|
| blow 3 – 5 % | 235 | 438 / 500 / 500 | 119 | 5 | 0.71 / 1.83 / 3.67 |
| 5 % and more | 106 | 258 / 309 / 348 | 0 | 5 | 0.99 / 1.79 / 3.36 |
| all | 341 | 354 / 445 / 500 | 119 | 10 | 0.85 / 1.83 / 3.67 |

Beside it: 5 % / 20 ms 191 lots, size 323 $ median, 7 short of the plan, stopped loss 0.99 / 2.18 / 3.36; live 406 lots, 317 $, 12, 1.02 / 2.02 / 3.47.

## Worst lots of the main

Fine step: AINUSDT 9 Nov −18.4 $ (−3.7 R), KOMAUSDT 13 Oct −16.8, QUSDT 26 Oct −15.5, FIGHTUSDT 11 Dec −15.0, IDOLUSDT 29 Oct −14.6. Every contract: HANAUSDT 13 Oct −40.4 (−8.1 R), STARUSDT 13 Oct −35.7, TRIAUSDT 4 Dec −28.6, GUAUSDT 16 Dec −26.2, LIGHTUSDT 1 Dec −25.6.

## Five small-blow fills beside the tape

`quick-small/quick-hand.tsv` (grid 0: AGTUSDT, BRUSDT, SYNUSDT, AKEUSDT, BLESSUSDT). In all five the last print at the arrival leaves the order resting (none refused), and the fill is the first millisecond after the arrival with a print through the price, 1 – 4 ms later. No mismatch.

## What it does not say

- One look at about 40 classes and 18 cells of the critic on these same days, then 2 cells: nothing here is more than a candidate, and it is not one.
- The fill rests on the 4 ms and on the refusal model: 221 of 341 lots fill in the first ms the order is there, and each ms of flight costs about 290 $ between 3 and 8 ms (verifier, tape prices).
- No other border and no other life was run.

Run: `tools/p42/tk1125/quick-small/run.sh`, `read.sh`; reader `src/wickentry/book/hold_quick.rs`, `hold_news.rs` (`news-equal.tsv`). Tables: `quick-small/`.
