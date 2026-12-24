# TK-1125 / H-534 point 0 (PS-1542): the wall of the second

Page: `bound-order-draft.md` (branch `t3/tk1125-records-5`). Wall = mark x (1 -+ `marketTakeBound` of 22.12) of the last row of the vendor's one-second mark stream: by its stamp + 0 ms (the exchange's own wall) and + 90 ms (the wall we could know). A count: no order, no fill, no fee. No reading here.

Code: `alpha new-highs wall-fetch` / `new-highs wall` (`src/wickentry/newhighs/wall*.rs`), run `tools/p42/tk1125/wall/run.sh` on srv. Tables: `wall/`.

## Data and the gate
- Hours fetched: 10 942 coin-hours, **0 missing** (September 1, October 4 358, November 3 475, December 3 108); 109 s of fetch, the count 247 s; 0.9 GB of compact files in `/dev/shm/tk1125-mark`.
- `received_time - event_time` of the vendor's recorder: median 205 ms, p99 245 ms (its own, not our wall).
- Gate, 20 coin-days (28 800 minutes): the stream's last row of the minute equals the public minute close in 99.976 %; 4 minutes off by over 0.01 %, 1 by over 0.1 % (max 0.107 %). Gaps over 1.5 s between rows: 0.003 % of 39.4 M, longest 403 s.
- Blows: 20 417 of 2.5 % (471 coins, LYNUSDT out), 779 of 8 % and more, all with the full extreme; no wall under 4 of them (none of the 779).

## Prints beyond the wall, 779 blows (window: blow to full extreme, at least 1 s)

| | wall of stamp + 0 | wall of stamp + 90 ms |
|---|---|---|
| blows that came within 0.1 % of the wall or past it | 75 | 75 |
| of them with prints over 0.1 % past it | 5 (6.7 %) | 15 (20 %) |
| over 0.25 % / over 1 % | 4 / 3 | 13 / 6 |
| excess, median / largest, % | 1.42 / 4.04 | 0.69 / 4.81 |
| age of the row under the furthest print, median ms | 42 | 1 062 |
| long side / short side (over 0.1 %) | 0 / 5 | 3 / 12 |

The five at + 0: NILUSDT 4.04 % past (189 prints), IOTXUSDT 2.56 %, HAEDALUSDT 1.42 %, 1000000BOBUSDT 0.41 %, POWERUSDT 0.12 %; all rises, rows 2 - 53 ms old. Not checked: whether their bound on the day was the bound of 22.12.

The page's own line: the thesis is wrong if more than one in ten of the blows at the wall print beyond it by over 0.1 %. Counted: 6.7 % on the exchange's wall, 20 % on the wall we could know.

## The crowd of H-503 with the wall of the second (full extreme within 0.25 % of the wall against beside it)

| centre | ratio, + 0 | p | ratio, + 90 ms | p |
|---|---|---|---|---|
| the coin's own bound | 7.1 | 0.0001 | 6.6 | 0.0001 |
| placebo: a wall 10 % on the 15 % coins | 1.04 | 0.44 | 1.01 | 0.50 |
| placebo: 12.5 % on all | 0.76 | 0.90 | 0.74 | 0.91 |

Long 5.4 (+ 0), short 8.4. All sides and bounds: `wall/wall-crowd.tsv`.

All 48 blows beside lie before the wall, none behind it (1 of 49 at + 90 ms): behind it nothing trades. Against the side before alone the ratio is 3.6 (+ 0) and 3.4 (+ 90 ms).

## Levels against the wall: reached, then 1 % further on (wall + 90 ms; plus = beyond)

| level, % | 779: long reached / on | 779: short reached / on | 20 417: long | 20 417: short |
|---|---|---|---|---|
| -3 | 70 / 77 % | 112 / 79 % | 94 / 74 % | 169 / 74 % |
| -2 | 55 / 84 % | 86 / 86 % | 71 / 76 % | 123 / 85 % |
| -1 | 45 / 11 % | 73 / 44 % | 54 / 17 % | 102 / 41 % |
| 0 | 4 / 25 % | 15 / 60 % | 8 / 50 % | 18 / 50 % |
| +1 | 1 / 0 % | 5 / 100 % | 3 / 67 % | 5 / 100 % |

By bound, and the + 0 wall: `wall/wall-levels.tsv`.

## A limit resting at a level of the known wall, touched by ANY print
Held hours only: 10 941 coin-hours, 1.1 % of the 539 coins x 1 896 h, and they are the hours of a listed blow (and the gate's days): a selection. November by public minute candles: 3 - 11 touches at -1 % outside the held hours against 34 inside. 94 - 98 % of the touches up to -0.5 % have a 1 % jump in 1 s within the 10 s before them. One touch a level and side in 60 s. Result = last print after 1 / 10 / 60 s against the level, plus = our way; a touch is not a fill. At -1 % 245 of the 249 print a full step beyond the level within 1 s. At our own side's first print 4 ms later: 2.73 / 2.37 / 3.12 %. The worst tenth: -14 % after 10 s, -25 % after 60 s. 132 of the 249 print 0.5 % behind the wall of the touch within 60 s (109 within 10 s): the mark walks on.

| level | touches (coin-days) | mean 1 s [band] | mean 10 s [band] | mean 60 s [band] | median 1 / 10 / 60 s | after the 2.5 % signal: met in < 4 ms, median ms |
|---|---|---|---|---|---|---|
| -3 | 412 (251) | 1.73 [1.25; 2.25] | 1.70 [0.90; 2.56] | 2.94 [1.73; 4.15] | 0.48 / 1.46 / 3.64 | 26 %, 101 |
| -2 | 323 (201) | 2.38 [1.79; 3.05] | 2.27 [1.26; 3.35] | 3.35 [1.97; 4.63] | 0.85 / 2.17 / 4.37 | 23 %, 75 |
| -1.5 | 297 (187) | 2.71 [2.03; 3.53] | 2.70 [1.61; 3.96] | 3.80 [2.31; 5.26] | 1.02 / 2.90 / 4.86 | 24 %, 48 |
| -1 | 249 (164) | 3.22 [2.40; 4.27] | 2.60 [1.55; 3.81] | 3.59 [2.02; 5.09] | 1.03 / 2.55 / 5.11 | 25 %, 41 |
| -0.5 | 219 (145) | 3.23 [2.48; 4.06] | 2.50 [1.45; 3.52] | 3.57 [1.75; 5.23] | 1.17 / 2.66 / 5.32 | 23 %, 58 |
| 0 | 81 (54) | 0.33 [-0.40; 0.92] | -1.28 [-3.37; 0.39] | -0.32 [-3.46; 3.21] | -0.03 / 0.74 / 1.01 | 0 %, 1 993 |
| +0.5 | 43 (34) | -0.79 [-1.52; -0.09] | -4.48 [-7.35; -1.80] | -2.72 [-8.28; 2.49] | -1.32 / -2.98 / -1.14 | 0 %, 2 377 |
| +1 | 31 (26) | -1.08 [-1.82; -0.38] | -4.91 [-8.43; -1.68] | -3.47 [-10.03; 2.44] | -1.02 / -4.04 / -2.91 | 0 %, 2 093 |

Falls (our long side) and rises apart, at -1 %: 106 touches, 4.17 / 3.72 / 6.11 % (1 / 10 / 60 s), met in < 4 ms after 2.5 %: 23 %; rises 143 touches, 2.51 / 1.76 / 1.73 %, 27 %. Rises of the 10 % coins at -1 %: 8 touches, 88 % met in under 4 ms. The 1 % signal: < 4 ms in 0 - 21 % (all bounds), median 0.9 - 3.4 s. Every bound, side and signal: `wall/wall-touch.tsv`.

## The mark's walk after a blow (medians; part of the futures' way to its full extreme)

| list, side | mark after 1 / 2 / 5 / 10 s | index after 1 / 2 / 5 / 10 s |
|---|---|---|
| 779, falls (367) | 0.00 / 0.10 / 0.46 / 0.61 | 0.00 / 0.09 / 0.44 / 0.56 |
| 779, rises (412) | 0.00 / 0.08 / 0.39 / 0.59 | 0.00 / 0.08 / 0.38 / 0.51 |
| 20 417, falls (10 776) | 0.03 / 0.22 / 0.44 / 0.51 | 0.00 / 0.19 / 0.41 / 0.48 |
| 20 417, rises (9 636) | 0.02 / 0.21 / 0.41 / 0.49 | 0.00 / 0.18 / 0.38 / 0.47 |

Table: `wall/wall-walk.tsv`.
