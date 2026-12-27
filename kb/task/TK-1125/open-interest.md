# TK-1125: the open interest over the blow (PS-1511 B) - MAIN B +0.05 R [-0.14..0.27]: **not told apart** (2.8 SE 0.29)
Positions are closed in 83 % of deep-book blows against 64 % of thin; at the same depth, a lot whose open interest fell is not told from the rest (the test sees 0.29 R, not less).

Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «рост со зверским импульсным подходом».
Base (cell 1504), seen days 1 Oct - 18 Dec 2026, four grids = one sample, R = 5 $, own side's price, 3-day blocks, 4 000 draws.
Level: 1 317.75 lots a grid, +0.22 R. Deep = 100 k$ and more within 2 % on the eaten side. No final word here: Holm over A and B is the coordinator's.

## The file's stamp is not one thing
- value / open interest = the mark price of the snapshot. 591 of 633 coin-day files: at the stamp (the END of the interval).
- **42 files, all of 30 Oct - 15 Nov, stamp 5 minutes early** (the START); on those dates some coins do and some do not. Read per file.
- Added 27.12 (H-618, `build-or-leave.md`): June and July 2026 have early files too (830 of 2 163 and 774 of 1 494 read; checked against mark files). February - May and December: none.
- In snapshot-stamped rows whose minute moved 0.5 % (2 071): nearer the minute's open than its close in 99.8 % (2 against 84 bps). Taken within seconds.
- 5 rows (coin, day, stamp UTC: value/OI against mark at stamp / +5 min): BOB 1 Oct 13:15 0.016747: **0.016748** / 0.016050;
  BOB 1 Oct 04:10 0.013243: **0.013263** / 0.014191; ACT 30 Oct 01:15 0.008149: 0.007874 / **0.008149**;
  ACT 30 Oct 02:30 0.008132: 0.008329 / **0.008139**; AGT 2 Nov 11:00 0.029241: 0.028420 / **0.029241**.
- Files: 633 needed, 202 stored, 431 fetched, none absent; no duplicate stamps, none off the 5-minute grid, 1 013 rows missing of 182 304.
- Mark price (only for the stamp): 621 daily files and 12 coin-days from the public REST (no daily file before mid-October).

## Blind (R not read): share of blows whose open interest fell, %
| | blows | all | deep | thin | fine deep / thin | long deep / thin | short deep / thin |
|---|---|---|---|---|---|---|---|
| read at the snapshot | 1 342 of 1 344 | 69 [65..73] | **83** | **64** | 88 / 70 | 89 / 72 | 78 / 56 |
| critic, repeated | 603 | 64 | 79 | 57 | 83 / 71 | 83 / 67 | 76 / 48 |
| his 603, at the snapshot | 603 | 69 | 87 | 61 | 90 / 75 | 91 / 71 | 84 / 50 |
- The critic's table comes out the same when the stamp is taken as the moment; the difference is the 5-minute-early files (his 603: falls 64 -> 69 %).
- Median change: -1.8 % deep, -0.8 % thin. The interval BEFORE: falls 43 % deep, 56 % thin (no excess).

## R
| slope of R on «fell», beside D unless said | lots a grid | R [95 %] |
|---|---|---|
| **MAIN B** (unknown 0.9 % of lots; one-sided p 0.34) | 1 306 | **+0.05 [-0.14..0.27]** |
| interval ends within 60 s after the entry / later | 232 / 1 074 | +0.18 [-0.22..0.67] / +0.02 [-0.19..0.23] |
| nothing beside | 1 306 | +0.09 [-0.11..0.36] |
| long / short | 657 / 650 | -0.07 [-0.40..0.33] / +0.12 [-0.10..0.34] |
| fine / coarse step | 409 / 897 | +0.18 [-0.11..0.56] / -0.06 [-0.27..0.20] |
| October / November - December | 493 / 814 | +0.01 [-0.20..0.20] / +0.04 [-0.21..0.42] |
Refuting needs the upper edge under 0.15 R; it is 0.27. D alone on the same lots: +0.22 R a tenfold [0.12..0.57].

## Attacks
- The mark shuffled within the day: mean +0.05, the real slope at the 51st percentile: nothing within a day.
- Without the coin that adds most (BULLAUSDT): +0.00 [-0.23..0.25].
- The interval before in place of its own (known at the send): -0.01 [-0.18..0.14]: nothing.

## Cells, labels: lots a grid · mean R [95 %]; one 500 $ deposit: $ / drawdown
| | fell | rose or flat |
|---|---|---|
| deep | 292 · **+0.60** [0.41..0.80]; 877 / 44 | 59 · +0.24 [-0.10..0.60]; 69 / 24 |
| thin | 612 · +0.09 [-0.02..0.23]; 305 / 74 | 344 · +0.15 [-0.05..0.31]; 190 / 174 |
| thin, a rise (we short) | 253 · +0.06 [-0.21..0.26]; 110 / 102 | 204 · +0.04 [-0.15..0.20]; 21 / 126 |
- A rise on a thin book with over 1 % new positions: 137 lots, +0.12 [-0.13..0.37], 82 $: not told from the rest.
- Thirds of the change: under -2.1 % **+0.07** [-0.07..0.23]; -2.1 to -0.16 % **+0.41** [0.25..0.64]; over -0.16 % +0.20 [0.01..0.36].
  The largest closings pay least, against «closing pays» in a straight form. A look after, about 60 differences already read on these days.

## Not checked
- No second path for R (the blind shares have one: the critic's). Exchange-side lag of the snapshot inside a minute: not measurable here.
- Blows 1 - 10 s after a 5-minute mark fall in 49 % against 63 - 78 % in other places (59 blows); cause unknown, funding time a guess.
- 1 013 missing rows leave 2 blows unknown. The stamp rule is told by the price, the exchange documents none.
- 7 blows change interval if a snapshot must be AT the blow or before, 173 if it could be 30 s late (R not re-read for either).

## Where it can go
1. What works on seen days: deep book AND positions closed: 292 lots, +0.60 R, 877 $, drawdown 44, of 1 306 and 1 361 $ on all.
   Against deep-and-rose (+0.24, 59 lots) the gap is not tested; the depth alone already separates most of it.
2. The open interest is known only minutes after the send: a mark of the reason, never a label for the robot.
3. The daily files stamped early (30 Oct - 15 Nov) touch every older reading that took `create_time` as the moment (`feat/deriv.rs`).

Tables: `open-interest/oi-{blind,stamps,stamp-rows,late,main,cells}.tsv`. Code: `src/wickentry/openint.rs`; run: `tools/p42/tk1125/open_int.sh need|fetch|all`
(binary of cc0d74804, output on srv `/data/tk1125/open-interest/out/`); stamp check: `tools/p42/tk1125/oi_stamp_check.py`.
