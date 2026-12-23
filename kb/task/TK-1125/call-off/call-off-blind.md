# TK-1125 / PS-1529: calling the scenario off - the blind step (no R, no $)

Reader `alpha book passport` (`src/wickentry/book/passport.rs`, tables `passport_tables.rs`), glue `tools/p42/tk1125/passport_fetch.sh`, `passport.sh`. Object: the stored run of the re-check map, cell 1504, LYNUSDT out, four grids / 4, 1 October - 18 December 2026; 1 317.75 lots a grid, 225 coins. Every lot is counted: the one-500 $-deposit filter is not applied here. No R, no $ and no exit price of a lot is printed; `memory` alone is made of earlier closed lots. Tables beside this file; one row a lot a grid stays on srv (`/data/tk1125/passport/out/passport-marks.tsv`).

**Look-ahead:** latest source time over the send = 0 violations for every mark and set (column `lookahead_violations`).

## What matters before any R

- **`load`: the side is nearly the lot's side.** On the fine step at 1.3 and more the long lots are 13 `with` / 105 `against`, the short lots 147 / 13. `with` less `against` is close to short less long there; the split must be read inside each side, where one group has 13 lots (2.8 SE about 1.4 R).
- Lots and coins over the border of `load` (with / against):

| set | 1.2 | 1.3 | 1.5 | 2.0 |
|---|---|---|---|---|
| fine | 293, 42 coins (166 / 127) | 278, 40 (160 / 118) | 236, 33 (137 / 99) | 165, 25 (100 / 65) |
| every | 807, 133 (419 / 388) | 711, 121 (375 / 336) | 572, 101 (306 / 266) | 403, 64 (227 / 177) |

The split by the price change alone (over the 14-day window, no open interest) is beside it in `passport-load-borders.tsv`.
- **`behind` leans on the depth:** rank correlation with the depth within 2 % is 0.53 on the fine step, 0.74 on every contract. The stop lies past 10 % of the best price for 35 fine lots (154 every), a group of their own; median age of the book 15 ms (longest 9 s fine, 17 min every).
- **B, the question on the blows:** the return of a coin's earlier blows orders the return of its next one, weakly: rank correlation inside the day **0.074**, band by coins [0.052 .. 0.098], 33 116 blows of 37 414 (5 and more earlier ones), 348 coins, 79 days. This is the tape, not our R.
- **D, the same days?** No. `load` against `stranger` by coin-day without POWERUSDT: rank correlation -0.04 (fine, 153 coin-days), inside coins -0.17; days with both (load 1.3+, upper third of `stranger`) 29, by chance 28. Every contract: -0.11, 66 against 80 by chance.
- **POWERUSDT 7 - 18 December** (`passport-power.tsv`): load 2.6 - 3.1 at every day's end with the price up since the low; its lots' `stranger` 0.53 - 1.11 (the whole table's median 0.93): it is loaded and it is not strange.

## The table (E)

| mark | lots | share | coins | between coins | 2.8 SE by lots / coin-days | rank: depth / step / day $ | first vs later (coins) |
|---|---|---|---|---|---|---|---|
| **fine** | | | | | | | |
| load | 411 | 1.00 | 53 | 0.81 | 0.58 / 0.82 | -0.02 / 0.18 / 0.26 | 0.68 (13) |
| behind | 376 | 0.91 | 51 | 0.34 | 0.60 / 0.79 | 0.53 / -0.25 / 0.30 | 0.57 (13) |
| return | 400 | 0.97 | 48 | 0.72 | 0.58 / 0.81 | -0.07 / -0.06 / -0.11 | 0.38 (13) |
| stranger | 388 | 0.94 | 39 | 0.28 | 0.59 / 0.76 | 0.06 / -0.07 / -0.12 | 0.36 (13) |
| crowd | 411 | 1.00 | 53 | 0.13 | 0.57 / 0.80 | 0.13 / -0.07 / 0.16 | 0.40 (13) |
| memory | 327 | 0.79 | 24 | 0.68 | 0.65 / 0.93 | 0.15 / -0.21 / -0.03 | - |
| storm | 413 | 1.00 | 53 | 0.28 | 0.55 / 0.72 | -0.19 / 0.03 / -0.09 | -0.12 (13) |
| hand | 357 | 0.86 | 41 | 0.32 | 0.65 / 0.92 | -0.09 / 0.00 / 0.08 | - (12) |
| age | 413 | 1.00 | 53 | 1.00 | 0.57 / 0.82 | -0.01 / -0.18 / -0.07 | - |
| heal | 282 | 0.68 | 27 | 0.89 | 0.83 / 1.37 | -0.05 / -0.00 / -0.41 | - (8) |
| **every** | | | | | | | |
| load | 1316 | 1.00 | 225 | 0.73 | 0.36 / 0.49 | 0.38 / -0.20 / 0.49 | 0.42 (43) |
| behind | 1162 | 0.88 | 219 | 0.57 | 0.34 / 0.45 | 0.74 / -0.52 / 0.54 | 0.44 (40) |
| return | 1184 | 0.90 | 174 | 0.58 | 0.34 / 0.48 | -0.09 / -0.01 / -0.18 | 0.20 (38) |
| stranger | 1112 | 0.84 | 144 | 0.44 | 0.35 / 0.44 | -0.05 / 0.08 / -0.15 | 0.40 (36) |
| crowd | 1316 | 1.00 | 225 | 0.10 | 0.32 / 0.43 | 0.09 / -0.09 / 0.10 | 0.42 (43) |
| memory | 852 | 0.65 | 70 | 0.74 | 0.40 / 0.58 | 0.22 / -0.39 / 0.14 | - |
| storm | 1318 | 1.00 | 225 | 0.49 | 0.27 / 0.36 | -0.46 / 0.28 / -0.32 | 0.13 (43) |
| hand | 989 | 0.75 | 142 | 0.22 | 0.41 / 0.55 | -0.06 / -0.02 / 0.07 | -0.04 (33) |
| age | 1318 | 1.00 | 225 | 1.00 | 0.32 / 0.46 | -0.11 / 0.16 / -0.26 | - |
| heal | 796 | 0.60 | 78 | 0.87 | 0.51 / 0.74 | -0.13 / 0.00 / -0.30 | 0.29 (25) |

`between coins` = share of the mark's spread that lies between coins. `first vs later` = rank correlation, over coins with 12 and more lot rows in each half, of the coin's median in its earlier and its later lots (`-` = a constant column). 2.8 SE takes the published spread of R, 1.7, and the groups of the mark's test (`load`: `with` / `against` at 1.3+; others: upper / lower third, ties never in both). Nothing is dropped by these numbers. Correlations among the marks: `passport-cross.tsv`; the only pair over 0.35 on the fine step is `load` / `memory`, -0.50.

## How each mark was made (choices the page does not fix)

- Send = the order's arrival less 4 ms. The millisecond of the send is read (the robot sends after it).
- `load`: open interest over its lowest of the 14 days before, both from snapshots at least 10 minutes old; side = the price (value / open interest) since that low. A snapshot's moment is taken from the stamp rule of `open-interest.md`, file by file: 7 411 files read, 140 stamped early, 61 do not tell and are not read. `crowd` uses the same 10 minutes: `-dir x ln(last ratio / 14-day median)`, above 0 = the blow runs against the crowd.
- `behind`: $ from the extreme (its level included) to the stop in the last book before the send, log10. 593 of the 914 book hours were not in the book store and were fetched into memory from the vendor.
- `return`: over 2.5 % blows of the slow list (`blow-elsewhere/blows.tsv`): the furthest print of the 10 s from the blow's moment, then the furthest print back after it, as a share of the way from the reference price. Earlier blows: 14 days, their 10 s ended before the send, 5 and more.
- `stranger`: |share in one ms - coin's median| and |ln(milliseconds with own prints) - median|, each over the median absolute deviation, their mean; earlier rows of `who-blow/marks25.tsv`, 14 days, 5 and more.
- `hand`: share of the blow's taker order sizes (the prints of one millisecond and side = one order) seen in the coin's blows of the 3 days before, over the same share of the busiest of the 60 minutes before the blow. It is 0 for more than half of the lots.
- `storm`: other contracts of the 1 s blow list in the 60 s before the send. `age`: days since listing. `memory`: mean R of the coin's lots of the same grid closed before the send, 3 and more; its level is not printed and it has no first-vs-later row.
- `heal`: stored books only (68 % of fine lots): median, over the coin's earlier blows, of the first sampled moment at which half of the eaten side's depth within 1 % stood again.

## Checked

Three lots a mark with raw inputs: `passport-hand.txt`. Recounted by hand: `load` (ratio and side), `behind` (log10), `crowd`, `age`, `heal` (median). `memory` is not recounted by hand (it would take reading R); a unit test holds its time filter. Data: metrics and 1-minute mark price, 225 coins, 7 486 coin-days, 245 MB; 89 mark-price days do not exist.
