# TK-1125: 31 December 2026, and room on srv

Owner words (31.12.2026 / 01.01.2027): «почему по 18 декабря?) ты даун? я сколько раз просил считать по вчера» · «надо догрузить по вчера» · «меня интересует всегда просадка и риск ревард».

Branch `t3/tk1125-dec31`. Nothing is chosen on the new day.

## Room on srv: 13 GB -> 53 GB free

Moved (not deleted) to `box:offload-srv-2027-01-01/tk1125/<path>`, one row each in `/data/tk1125/MOVED.tsv`: `retune-macd/m-macd` 11.1 GB, `retune-macd/stageb` 3.7, `retune-k/dump` 10.2, `g128m` 4.6, `g7-rank` 2.2, `critic-bank3` 2.8, `r7-month-b/run/cache` 7 files 8.1. Before: 3.4 M symlinks of `/data /dev/shm /tmp /root` read, none into them; no open file; no script of `tools/` or `kb/runbook` reads them.

Stays, read by a script: `retune-v3/ctx` (the chain), `wickwalk/cache` (`run_wick_g56.sh`), `r7-month-b/run/cache/r3-ph0.bin` (`monthc_gate.sh`), `retune-macd/combos-grid*`, `offstop*`, `bar100`.

## `/dev/shm`: dead by links and open files, not removed (31.12 23:00 UTC)

No link from outside and no open file; study outputs, last write in brackets: `tk1125-tardis` 4.7 GiB (26.12), `tk1125-dfast` 3.7 (31.12), `tk1125-mark` 1.4 (24.12), `tk1128-gate` 1.4 (30.12), `tk1125-dec30` 1.0 (31.12, the build of 30.12), `tk1125-forced` 0.8 (25.12), `tk1125-critic-w` 0.7, `tk1125-dd` 0.7 (30.12), `tk1125-rows` 0.7 (30.12), `tk1125-dset` 0.6 (30.12), `tk1125-mev-mark` 0.4, `tk1125-tardis-x` 0.4 (26.12), `tk1125-d25` 0.3, `tk1125-mark-in-live` 0.3, `tk1125-sv` 0.3, `tk1125-critic-who` 0.2. Held: `tk1125-day29` 1.3 (links of `dfast`, `d25`, `/tmp/tk1125-dd`), `tk1125-assembly` (`/data/tk1125/forward`).

## The dates

- `new-day/days.sh`: a run takes 26.12.2026 ... yesterday UTC (so no day of 12.12.2025 ... 31.01.2026 and none before 2026); `TODAY=` makes a date for a dry call. Unit cases `bash days_test.sh` (2027-01-01 among them): all pass.
- Programs: `book walk`, `bounce-grid`, `assembly` read to yesterday; `dec28` takes days from 19.12 on over the turn of the year; the page's month number goes on (13 = January 2027), so a lot of 31.12 after 20:00 UTC (January GMT+4) is not counted as February - July.
- `run.sh`: one block a month from December on; `double-days/engine.sh` the same.
- Dry call over 30.12 with the made date 31.12: `run.sh ... gate` EQUAL on the four grids; with the made date 30.12 and with 31.12 on 31.12: refused.
- The new build on 30.12's files: `alpha-rows` rows equal the stored `day.tsv`, `dec28 book` / `sticks` files equal. CI green on `6a460dd1e`.
- Not proven: a run with a January day (no such data yet): `blow-list` with `--ids-ctx` for a 2027-01 block, the exporter's January.
- `alpha-rows --trades` lists a row's lots one by one; `rows.sh` asks it for the last day.

## The day

Unit `tk1125-day31` (`/dev/shm/tk1125-dec31/day31.sh`): from 00:05 UTC 01.01 `wait.sh` -> `day.sh` (to the staged site) -> `rows.sh` -> `page.py`. 6 of 8 cores (`AllowedCPUs=0-5`); run dir `/dev/shm/tk1125-day31`, base `/dev/shm/tk1125-day30`.

## The load of 31 December: time and gates

The archive was complete at 07:23 UTC, the site was staged at 08:24 (61 min): data 137 s, list 212, engine 511, bars 38, walk 144, count 1 930, read 39, export 626, stage 54. Base: 2 h 18 min for 30.12 from data to export; this day 1 h 0 min (count and export ran once each). The rows beside the versions took until 09:49 (85 min more: the stick cells' engine pass, `alpha-rows`, `dec28 year`).

- Engine gate EQUAL, no new row under the cut; walk gate 12 546 rows before, 0 gone, 414 new; the quotes' walk equal to the pass's; rows gate EQUAL.
- Vendor quotes of 31.12: 51 coins with an order or a lot, 0 hours missing.
- The page's counter against the reader: 7 722 rows, 0 different (versions 1 - 4, month 13 among them).
- Older days: 6 170 / 6 665 / 6 665 / 6 665 feed lines before the cut, 13 / 14 / 14 / 14 changed, the same lots (key columns equal), only the $ column (and one more of version 4), all of 1.10 - 20.12; $ +0.22 / +0.22 / +0.24 / +0.07. The same kind as on 30.12 (lots without an exit book pay the mean of the worst quarter of the range, and the range grew a day).

## The site: published on 1.01.2027, 10:41 UTC

After the verifier's record (`docs/research/reviews/tk1125-verifier-2027-01-01-dec31.md`): the trades and sums right, the chart of «январь» was a false straight line (four hours rounded to no day), three places of `index.html` repaired. Way back: `new-day/back.sh 2026-12-31 2026-12-31`. Versions 1 - 4 through 31.12 by the page's setting fixed 500 $, 1x, 100 % of the prints, no brake, grid 0: $3 727.84 / $4 792.45 / $7 243.72 / $7 813.05 (before, published through 30.12: 3 725.31 / 4 777.17 / 7 205.97 / 7 731.39).

- One difference the reader will see: a lot of 31.12 after 20:00 UTC is January by the page's GMT+4 clock, so the month picker and the month table have «январь» (a few hours). The look is otherwise the same.
- `index.html` was changed after the chain's export and copied over the staged one (`exp/page` too, which `publish.sh` takes).
- `months.js` on the staged page (Sofia, headless Chrome): 288 month comparisons 0 different, 27 clicks 0 wrong, 160 random settings 0 different; the only errors are the 404 of the plain `.json` tick file before the page takes the `.json.gz` (old February lots too).

## The table for the owner

500 $ fixed at 1x, road 4 ms, launch brake, four grids / 4, 1 February - 31 December. Cells: **largest fall % of 500 $ / risk-reward / $ / trades**. «v1 - v4» = the page's counter (holds no sent order). «room held» = `alpha-rows`, every sent order holds its room and coin; C = sticks 3 - 5 %, order <= 300 $.

How to read the edges:
- the page counter's December and «31.12 alone» go by GMT+4 days: December takes the January GMT+4 hours too, and «31.12 alone» starts at 30.12 20:00 UTC;
- the «room held» «31.12 alone» is the UTC day, its December is December GMT+4 alone, January GMT+4 is its own row;
- so in the rows «12» and «31.12 alone» the page's columns and the last two cover different hours: do not read them across;
- «—» in risk-reward: no losing trade;
- 7.74 and 7.17 % are both with the brake on, from two counters; why they differ is not checked again (`spec.md` 8.3 names a stop of TACUSDT on 7 July);
- corrected on 1.01: «v4, room held» was counted with unfilled orders holding nothing (`rows.sh` lacked `resting=on`): 7 227 $, now 7 158 $, fall and risk-reward of the whole unchanged.

### all

| period | v1 | v2 | v3 | v4 | v4, room held | C, room held |
|---|---|---|---|---|---|---|
| 1.02 - 31.12 | 10.31 / 1.49 / 2 420 / 2211 | 10.30 / 1.59 / 3 567 / 2390 | 10.39 / 1.63 / 5 812 / 3055 | 7.74 / 2.00 / 7 205 / 2648 | 7.17 / 2.01 / 7 158 / 2612 | 7.27 / 1.85 / 11 910 / 5433 |
| 02 | 8.06 / 1.01 / 11 / 80 | 7.22 / 1.50 / 124 / 87 | 7.22 / 1.49 / 209 / 111 | 4.86 / 1.75 / 271 / 96 | 4.80 / 1.72 / 276 / 95 | 4.64 / 1.64 / 361 / 193 |
| 03 | 5.95 / 0.98 / 5 / 112 | 8.23 / 1.03 / 18 / 121 | 7.96 / 1.24 / 244 / 180 | 5.08 / 2.16 / 490 / 157 | 5.08 / 2.14 / 475 / 156 | 5.43 / 1.98 / 683 / 322 |
| 04 | 7.44 / 1.44 / 408 / 384 | 7.04 / 1.58 / 719 / 418 | 7.43 / 1.62 / 1 026 / 522 | 5.51 / 1.85 / 1 190 / 449 | 5.86 / 1.84 / 1 201 / 449 | 6.99 / 1.75 / 1 993 / 928 |
| 05 | 4.35 / 1.72 / 433 / 120 | 3.91 / 1.80 / 589 / 138 | 5.80 / 1.58 / 877 / 213 | 4.54 / 1.84 / 824 / 189 | 4.54 / 1.85 / 831 / 187 | 3.46 / 1.92 / 1 645 / 480 |
| 06 | 6.32 / 1.45 / 409 / 272 | 5.64 / 1.52 / 743 / 317 | 5.71 / 1.60 / 999 / 402 | 4.64 / 2.06 / 1 057 / 366 | 4.64 / 2.06 / 1 043 / 364 | 3.56 / 2.06 / 2 302 / 820 |
| 07 | 8.09 / 1.74 / 224 / 181 | 8.45 / 1.78 / 245 / 193 | 7.78 / 1.93 / 484 / 262 | 7.74 / 2.09 / 506 / 226 | 7.11 / 2.12 / 523 / 226 | 7.17 / 1.89 / 1 147 / 545 |
| 08 | 8.10 / 1.44 / 188 / 260 | 7.72 / 1.47 / 276 / 280 | 7.61 / 1.61 / 614 / 350 | 5.71 / 1.90 / 726 / 326 | 5.71 / 1.94 / 740 / 315 | 5.91 / 1.68 / 1 262 / 642 |
| 09 | 10.28 / 1.44 / 106 / 274 | 10.18 / 1.44 / 140 / 289 | 8.52 / 1.56 / 348 / 344 | 5.43 / 1.81 / 534 / 270 | 5.57 / 1.80 / 516 / 264 | 6.74 / 1.61 / 500 / 467 |
| 10 | 9.87 / 1.58 / 334 / 248 | 10.01 / 1.58 / 426 / 257 | 10.23 / 1.63 / 599 / 296 | 5.68 / 2.38 / 796 / 243 | 5.68 / 2.39 / 754 / 239 | 5.84 / 2.20 / 904 / 424 |
| 11 | 6.16 / 1.53 / 215 / 94 | 5.91 / 1.69 / 213 / 97 | 7.91 / 1.52 / 275 / 125 | 3.57 / 2.56 / 417 / 100 | 3.57 / 2.56 / 410 / 99 | 4.16 / 2.17 / 426 / 217 |
| 12 | 8.63 / 1.23 / 87 / 187 | 8.99 / 1.22 / 74 / 192 | 8.78 / 1.41 / 137 / 250 | 7.14 / 1.85 / 392 / 226 | 7.14 / 1.84 / 365 / 210 | 5.80 / 1.76 / 657 / 382 |
| 01.27 (GMT+4) | — | — | — | — | 1.30 / 3.08 / 25 / 9 | 1.71 / 3.20 / 31 / 12 |
| **31.12 alone** | 1.96 / 1.19 / -0 / 18 | 2.17 / 1.24 / 3 / 19 | 2.13 / 1.40 / 9 / 31 | 3.36 / 2.83 / 78 / 30 | 3.36 / 2.79 / 81 / 29 | 2.63 / 2.91 / 130 / 50 |

### long

| period | v1 | v2 | v3 | v4 | v4, room held | C, room held |
|---|---|---|---|---|---|---|
| 1.02 - 31.12 | 11.49 / 1.57 / 1 227 / 1044 | 10.19 / 1.64 / 1 665 / 1112 | 10.08 / 1.68 / 3 806 / 1791 | 7.49 / 2.01 / 4 736 / 1588 | 6.96 / 2.02 / 4 704 / 1558 | 7.16 / 1.85 / 8 264 / 3453 |
| 02 | 2.49 / 0.87 / -0 / 30 | 2.34 / 1.74 / 54 / 34 | 2.53 / 1.67 / 141 / 58 | 1.97 / 1.80 / 182 / 50 | 1.97 / 1.78 / 188 / 49 | 2.24 / 1.79 / 262 / 115 |
| 03 | 5.07 / 0.85 / -19 / 35 | 7.03 / 0.84 / -24 / 38 | 6.51 / 1.31 / 177 / 97 | 3.68 / 2.20 / 325 / 88 | 3.68 / 2.16 / 310 / 87 | 4.74 / 1.92 / 425 / 195 |
| 04 | 6.66 / 1.32 / 200 / 205 | 8.59 / 1.38 / 256 / 216 | 6.28 / 1.48 / 525 / 320 | 5.77 / 1.86 / 720 / 278 | 6.12 / 1.85 / 730 / 278 | 4.68 / 1.74 / 1 404 / 619 |
| 05 | 3.35 / 2.07 / 257 / 56 | 3.24 / 2.07 / 316 / 61 | 5.89 / 1.57 / 642 / 136 | 3.25 / 1.88 / 630 / 126 | 3.25 / 1.90 / 637 / 124 | 4.48 / 1.98 / 1 292 / 356 |
| 06 | 9.91 / 1.62 / 234 / 125 | 8.83 / 1.58 / 352 / 144 | 10.08 / 1.70 / 618 / 229 | 5.62 / 2.02 / 686 / 212 | 5.62 / 2.02 / 672 / 210 | 3.73 / 2.12 / 1 592 / 515 |
| 07 | 5.97 / 1.52 / 74 / 84 | 8.81 / 1.60 / 99 / 91 | 6.36 / 1.91 / 329 / 160 | 7.49 / 1.92 / 346 / 146 | 6.96 / 1.95 / 359 / 146 | 7.16 / 1.76 / 897 / 378 |
| 08 | 8.51 / 1.47 / 88 / 138 | 8.59 / 1.69 / 169 / 148 | 5.75 / 1.79 / 503 / 227 | 4.70 / 2.02 / 565 / 216 | 4.31 / 2.11 / 580 / 206 | 4.95 / 1.67 / 923 / 432 |
| 09 | 11.49 / 1.60 / 64 / 152 | 9.56 / 1.57 / 78 / 158 | 6.03 / 1.65 / 240 / 216 | 4.96 / 1.69 / 325 / 174 | 5.19 / 1.66 / 303 / 170 | 6.40 / 1.48 / 254 / 298 |
| 10 | 6.36 / 1.73 / 226 / 107 | 6.83 / 1.75 / 285 / 110 | 7.49 / 1.62 / 394 / 150 | 6.26 / 2.62 / 506 / 123 | 6.35 / 2.68 / 481 / 120 | 3.99 / 2.45 / 627 / 233 |
| 11 | 6.21 / 1.42 / 45 / 34 | 5.49 / 1.64 / 43 / 34 | 6.64 / 1.57 / 123 / 62 | 1.98 / 2.35 / 211 / 50 | 1.98 / 2.34 / 211 / 50 | 4.02 / 1.88 / 180 / 102 |
| 12 | 8.02 / 1.51 / 58 / 78 | 7.68 / 1.38 / 36 / 78 | 7.46 / 1.69 / 114 / 137 | 5.50 / 2.02 / 240 / 126 | 5.50 / 2.02 / 224 / 110 | 6.09 / 1.88 / 392 / 199 |
| 01.27 (GMT+4) | — | — | — | — | 2.12 / 2.60 / 10 / 8 | 2.85 / 2.86 / 15 / 11 |
| **31.12 alone** | 2.02 / 1.29 / -2 / 15 | 2.23 / 1.18 / -4 / 15 | 2.19 / 1.37 / 2 / 27 | 3.36 / 2.90 / 56 / 27 | 3.36 / 2.78 / 53 / 26 | 2.85 / 2.86 / 111 / 41 |

### short

| period | v1 | v2 | v3 | v4 | v4, room held | C, room held |
|---|---|---|---|---|---|---|
| 1.02 - 31.12 | 15.61 / 1.43 / 1 193 / 1167 | 14.66 / 1.54 / 1 902 / 1278 | 13.08 / 1.55 / 2 006 / 1264 | 6.56 / 1.97 / 2 469 / 1059 | 7.08 / 1.96 / 2 454 / 1054 | 8.16 / 1.84 / 3 647 / 1980 |
| 02 | 6.81 / 1.08 / 11 / 50 | 6.13 / 1.41 / 70 / 53 | 6.13 / 1.40 / 68 / 53 | 4.45 / 1.70 / 89 / 46 | 4.70 / 1.67 / 88 / 46 | 5.50 / 1.49 / 99 / 78 |
| 03 | 2.33 / 1.08 / 24 / 78 | 3.30 / 1.15 / 42 / 83 | 5.91 / 1.15 / 67 / 83 | 5.02 / 2.07 / 165 / 69 | 5.02 / 2.07 / 165 / 69 | 4.78 / 2.06 / 259 / 127 |
| 04 | 7.11 / 1.58 / 208 / 179 | 4.78 / 1.82 / 462 / 203 | 4.88 / 1.86 / 501 / 202 | 4.22 / 1.83 / 471 / 171 | 4.22 / 1.83 / 470 / 171 | 6.98 / 1.74 / 589 / 309 |
| 05 | 4.33 / 1.50 / 176 / 64 | 4.07 / 1.64 / 274 / 78 | 4.06 / 1.55 / 235 / 78 | 2.96 / 1.66 / 194 / 63 | 2.96 / 1.66 / 194 / 63 | 2.64 / 1.74 / 353 / 125 |
| 06 | 10.70 / 1.31 / 174 / 147 | 4.52 / 1.47 / 391 / 173 | 4.49 / 1.48 / 381 / 173 | 3.22 / 2.11 / 371 / 154 | 3.22 / 2.11 / 370 / 154 | 2.87 / 1.94 / 711 / 306 |
| 07 | 8.33 / 1.97 / 150 / 97 | 9.92 / 1.97 / 146 / 102 | 11.53 / 1.96 / 155 / 102 | 6.56 / 2.55 / 160 / 80 | 6.57 / 2.58 / 164 / 80 | 4.14 / 2.12 / 250 / 167 |
| 08 | 5.34 / 1.43 / 100 / 121 | 4.02 / 1.26 / 107 / 132 | 4.74 / 1.29 / 111 / 124 | 3.33 / 1.61 / 161 / 110 | 3.33 / 1.57 / 160 / 109 | 3.70 / 1.68 / 338 / 209 |
| 09 | 5.88 / 1.27 / 42 / 122 | 6.69 / 1.31 / 62 / 131 | 7.91 / 1.44 / 108 / 128 | 4.32 / 2.07 / 209 / 96 | 4.30 / 2.09 / 213 / 94 | 8.16 / 1.90 / 245 / 169 |
| 10 | 15.61 / 1.44 / 108 / 142 | 14.66 / 1.40 / 141 / 146 | 12.92 / 1.59 / 205 / 146 | 5.23 / 2.11 / 291 / 120 | 6.99 / 2.07 / 273 / 119 | 5.98 / 1.90 / 276 / 191 |
| 11 | 4.06 / 1.55 / 170 / 60 | 4.19 / 1.66 / 170 / 63 | 6.10 / 1.51 / 152 / 63 | 2.76 / 2.79 / 206 / 50 | 2.76 / 2.80 / 199 / 49 | 3.71 / 2.48 / 246 / 115 |
| 12 | 10.47 / 1.05 / 30 / 108 | 10.12 / 1.12 / 38 / 114 | 7.88 / 1.07 / 23 / 113 | 3.28 / 1.69 / 152 / 101 | 3.28 / 1.66 / 141 / 100 | 3.77 / 1.64 / 265 / 183 |
| 01.27 (GMT+4) | — | — | — | — | 0.00 / — / 16 / 1 | 0.00 / — / 16 / 1 |
| **31.12 alone** | 0.25 / 1.14 / 2 / 3 | 0.26 / 1.91 / 7 / 4 | 0.26 / 1.91 / 7 / 4 | 0.00 / — / 22 / 3 | 0.00 / — / 28 / 3 | 0.95 / 3.13 / 19 / 9 |

### Trades of 31.12: version 4, room held (29 lines, sum 81.4 $; the row says 81.4 $)

| coin | side | time GMT+4 | grid lots | $ |
|---|---|---|---|---|
| TURBO | long | 31.12 08:28:02 | 4 | -4.11 |
| MAGMA | short | 31.12 08:55:01 | 4 | +6.09 |
| FLUX | long | 31.12 11:00:00 | 4 | -4.96 |
| 我踏马来了 | long | 31.12 12:58:09 | 4 | -2.10 |
| MAGMA | long | 31.12 14:46:06 | 4 | -4.92 |
| MAGMA | long | 31.12 14:47:50 | 4 | +7.95 |
| KOMA | long | 31.12 16:48:56 | 4 | +4.55 |
| MAGMA | short | 31.12 18:28:15 | 4 | +6.94 |
| MAGMA | long | 31.12 18:37:33 | 4 | -0.73 |
| MAGMA | long | 31.12 18:42:23 | 4 | +7.63 |
| JELLYJELLY | long | 31.12 18:55:42 | 4 | +12.37 |
| MAGMA | long | 31.12 19:04:26 | 4 | -4.92 |
| MAGMA | long | 31.12 19:20:36 | 4 | -4.93 |
| MAGMA | long | 31.12 19:39:53 | 4 | -4.93 |
| MAGMA | long | 31.12 19:44:07 | 4 | -0.77 |
| MAGMA | long | 31.12 19:51:02 | 4 | -1.25 |
| MAGMA | long | 31.12 20:54:11 | 4 | +6.03 |
| WAXP | long | 31.12 21:57:52 | 4 | +16.32 |
| MAGMA | long | 31.12 23:37:51 | 4 | +11.29 |
| MAGMA | long | 31.12 23:49:17 | 4 | +10.74 |
| DRIFT | long | 01.01 00:55:59 | 4 | +10.46 |
| C98 | long | 01.01 01:15:05 | 4 | -4.92 |
| COOKIE | long | 01.01 01:43:04 | 4 | -0.77 |
| SUN | short | 01.01 01:47:27 | 4 | +15.51 |
| SONIC | long | 01.01 01:48:26 | 4 | -4.92 |
| ANIME | long | 01.01 01:48:33 | 4 | +1.39 |
| SKL | long | 01.01 01:50:39 | 4 | +14.86 |
| ASR | long | 01.01 01:52:06 | 4 | -4.92 |
| MAGMA | long | 01.01 02:17:52 | 4 | -1.57 |

### Trades of 31.12: C, room held (46 lines, sum 130.3 $; the row says 130.4 $)

| coin | side | time GMT+4 | grid lots | $ |
|---|---|---|---|---|
| MAGMA | long | 31.12 08:09:44 | 4 | +7.29 |
| TURBO | long | 31.12 08:28:02 | 4 | -4.11 |
| MAGMA | short | 31.12 08:55:01 | 8 | +3.44 |
| FLUX | long | 31.12 11:00:00 | 4 | -4.96 |
| MAGMA | long | 31.12 11:40:13 | 4 | +6.85 |
| 我踏马来了 | long | 31.12 12:58:09 | 4 | -2.10 |
| MAGMA | long | 31.12 14:46:06 | 4 | -3.50 |
| MAGMA | long | 31.12 14:47:50 | 4 | -1.10 |
| KOMA | long | 31.12 16:48:56 | 4 | -0.77 |
| MAGMA | short | 31.12 18:28:15 | 8 | +4.27 |
| MAGMA | long | 31.12 18:37:33 | 4 | -0.73 |
| MAGMA | long | 31.12 18:42:23 | 4 | +7.63 |
| MAGMA | short | 31.12 18:46:10 | 4 | -2.64 |
| JELLYJELLY | long | 31.12 18:55:42 | 4 | +12.37 |
| MAGMA | long | 31.12 19:04:26 | 4 | +1.78 |
| MAGMA | long | 31.12 19:15:55 | 4 | +0.83 |
| MAGMA | long | 31.12 19:17:06 | 4 | +7.77 |
| MAGMA | long | 31.12 19:20:36 | 4 | -4.93 |
| MAGMA | short | 31.12 19:33:12 | 4 | -2.10 |
| MAGMA | long | 31.12 19:39:53 | 4 | -4.93 |
| MAGMA | long | 31.12 19:44:07 | 4 | -0.77 |
| MAGMA | long | 31.12 19:51:02 | 4 | -0.41 |
| MAGMA | long | 31.12 19:53:26 | 4 | +6.78 |
| MAGMA | short | 31.12 19:55:13 | 4 | +3.41 |
| MAGMA | long | 31.12 20:00:53 | 4 | +1.83 |
| MAGMA | long | 31.12 20:03:20 | 4 | +1.18 |
| MAGMA | long | 31.12 20:54:11 | 4 | +6.03 |
| WAXP | long | 31.12 21:57:52 | 4 | +16.32 |
| WAXP | long | 31.12 22:01:36 | 4 | +10.11 |
| MAGMA | long | 31.12 22:02:55 | 4 | +9.72 |
| MAGMA | short | 31.12 22:57:31 | 4 | -2.70 |
| MAGMA | long | 31.12 23:37:51 | 8 | +8.50 |
| MAGMA | long | 31.12 23:49:17 | 8 | +10.09 |
| MAGMA | long | 31.12 23:51:48 | 4 | +9.22 |
| DRIFT | long | 01.01 00:55:59 | 4 | +10.46 |
| C98 | long | 01.01 01:15:05 | 4 | -4.92 |
| COOKIE | long | 01.01 01:43:04 | 4 | -0.77 |
| SUN | short | 01.01 01:47:27 | 4 | +15.51 |
| SONIC | long | 01.01 01:48:26 | 4 | -4.92 |
| ANIME | long | 01.01 01:48:33 | 4 | -3.65 |
| SKR | long | 01.01 01:49:07 | 4 | +3.16 |
| WAXP | long | 01.01 01:49:31 | 4 | -1.64 |
| SKL | long | 01.01 01:50:39 | 4 | +14.86 |
| DOLO | long | 01.01 01:51:07 | 4 | +10.59 |
| ASR | long | 01.01 01:52:06 | 4 | -4.92 |
| MAGMA | long | 01.01 02:17:52 | 4 | -3.08 |

The maker of the tables: `tools/p42/tk1125/new-day/table.py <run>/rows/held`. Five one-off scripts of 18.12 on srv (`gs2-ab.sh`, `nes-ab.sh`, `nes-eq-final.sh`, `wm-ab.sh`, `wm-eq-final.sh`) still name the moved `g7-rank`; nothing runs them.
