# TK-1129: the EXACT entry 11 ms / exit 8 ms, by engine pass (1.01.2027) - partial

## Round 2 (1.01.2027): how far back to send at 11 ms, and the stop on the exchange - partial: February - April and October

**Keep version 4's 2 % back: at 11 ms it pays most in both periods (637 $ on February - April, 243 $ in October); sending earlier loses.
A stop standing on the exchange adds money on the same days: 439 $ -> 583 $ limit / 618 $ market (March - April), 243 $ -> 334 $ / 278 $
(October).** Backtest, one 500 $ deposit, mean of four grids, launch brake; cells are fall % / R:R / $ / lots. **11 / 8 ms is ONE trade
in a rush; calm is 0 - 2 ms**, so these are the bad-moment figures, not the average day. May - July, November and 1 - 18 December are
**not counted**: October is a third of the period that was to be read once.

- Money falls with less back: 637 -> 356 -> 144 $ (2, 1.5, 1 %, February - April), lots rise 539 -> 622 -> 730. The first print at
  2 % back: 412 $. Largest fall is the smallest for version 4 in both periods.
- Flying fills (after the fill the price goes over 1 % past ours before turning 2 % back, 60 s at most; share of filled orders, four
  grids): February - April 38.5 % version 4, 40.9 first print, 41.7 at 1.5 %, 45.6 at 1 %; October 36.9 / 39.6 / 39.4 / 42.1.
- The exchange's stop: its level was already printed before our order arrived in 11 - 20 % of filled orders; there it is rejected and
  the bot's own sale stays. With it standing only from send + 11 every such case is gone: the limit stop still pays over our sale (608
  against 439 $, 341 against 243 $), the market stop only on March - April (503 $; October 244 $ = our sale).
- **It does not survive a slow exchange as a market stop in October**: acting 6 / 8 ms late gives 207 / 202 $ against 243 $; March -
  April stays above (463 / 482 against 439). The limit stop 6 ms late stays above in both (557, 265 $).
- Control: the exchange-stop chain fed our own clock returns version 4's row to the dollar (limit, 8 ms).

### Entries

| entry (Feb - Apr, then October) | all | long | short | Oct all | Oct long | Oct short |
|---|---|---|---|---|---|---|
| **2 % back, whole ms (version 4)** | 10.42 / 1.56 / 637 / 539 | 7.07 / 1.41 / 347 / 311 | 7.24 / 1.81 / 290 / 228 | 6.95 / 2.08 / 243 / 181 | 8.48 / 2.33 / 172 / 94 | 6.06 / 1.80 / 72 / 87 |
| 2 % back, at the first print | 11.33 / 1.38 / 412 / 600 | 13.00 / 1.26 / 197 / 347 | 7.09 / 1.58 / 215 / 253 | 7.45 / 1.53 / 122 / 244 | 4.79 / 1.74 / 144 / 135 | 9.95 / 1.34 / -22 / 109 |
| 1.5 % back, whole ms | 11.16 / 1.48 / 356 / 622 | 8.32 / 1.28 / 167 / 370 | 6.16 / 1.87 / 188 / 252 | 7.12 / 2.06 / 217 / 215 | 4.45 / 2.34 / 186 / 111 | 8.27 / 1.79 / 31 / 104 |
| 1 % back, whole ms | 11.02 / 1.33 / 144 / 730 | 9.27 / 1.18 / 71 / 440 | 6.08 / 1.62 / 72 / 290 | 8.02 / 1.97 / 200 / 244 | 4.91 / 2.14 / 188 / 129 | 8.10 / 1.70 / 12 / 115 |

| month of exit | version 4 | first print | 1.5 % | 1 % |
|---|---|---|---|---|
| 02 | 6.04 / 1.69 / 198 / 86 | 7.86 / 1.42 / 97 / 96 | 8.26 / 1.62 / 76 / 101 | 8.64 / 1.70 / 69 / 123 |
| 03 | 7.26 / 1.66 / 90 / 113 | 6.55 / 1.36 / 96 / 130 | 7.10 / 1.59 / 47 / 127 | 6.13 / 1.32 / 11 / 159 |
| 04 | 10.42 / 1.46 / 354 / 339 | 11.33 / 1.37 / 225 / 374 | 11.16 / 1.42 / 237 / 393 | 11.02 / 1.23 / 66 / 446 |
| 10 | 6.95 / 2.10 / 242 / 180 | 7.45 / 1.53 / 124 / 243 | 7.12 / 2.08 / 216 / 214 | 8.02 / 1.99 / 199 / 243 |

### The stop

| the stop (Mar - Apr, then October) | all | long | short | Oct all | Oct long | Oct short |
|---|---|---|---|---|---|---|
| our own sale, 8 ms | 10.42 / 1.50 / 439 / 453 | 7.07 / 1.33 / 229 / 268 | 7.24 / 1.81 / 210 / 185 | 6.95 / 2.08 / 243 / 181 | 8.48 / 2.33 / 172 / 94 | 6.06 / 1.80 / 72 / 87 |
| limit stop there, acts in the print's ms | 10.35 / 1.68 / 583 / 451 | 7.22 / 1.50 / 323 / 267 | 5.38 / 2.00 / 260 / 184 | 6.54 / 2.43 / 334 / 181 | 8.55 / 2.91 / 241 / 94 | 5.31 / 1.94 / 92 / 87 |
| limit, stands from send + 11 | 9.78 / 1.73 / 608 / 451 | 7.12 / 1.55 / 341 / 267 | 5.38 / 2.06 / 267 / 184 | 6.56 / 2.47 / 341 / 181 | 8.42 / 2.94 / 244 / 94 | 5.26 / 1.98 / 97 / 87 |
| limit, acts + 6 ms | 10.33 / 1.64 / 556 / 452 | 6.85 / 1.43 / 285 / 268 | 5.38 / 2.00 / 271 / 184 | 6.97 / 2.18 / 265 / 181 | 8.44 / 2.51 / 186 / 94 | 6.30 / 1.85 / 79 / 87 |
| market stop there, acts in the print's ms | 9.50 / 1.66 / 618 / 452 | 8.31 / 1.44 / 315 / 267 | 6.56 / 2.13 / 303 / 185 | 6.91 / 2.19 / 278 / 181 | 6.47 / 2.60 / 215 / 94 | 7.15 / 1.74 / 62 / 87 |
| market, stands from send + 11 | 9.11 / 1.46 / 503 / 453 | 7.63 / 1.29 / 264 / 268 | 6.54 / 1.83 / 239 / 185 | 8.14 / 2.10 / 244 / 181 | 6.51 / 2.34 / 183 / 94 | 7.48 / 1.79 / 61 / 87 |
| market, acts + 6 ms | 9.96 / 1.54 / 463 / 453 | 7.41 / 1.32 / 238 / 268 | 6.42 / 1.98 / 224 / 185 | 7.75 / 2.05 / 207 / 181 | 4.88 / 2.50 / 167 / 94 | 8.87 / 1.58 / 39 / 87 |
| market, acts + 8 ms | 9.89 / 1.59 / 482 / 453 | 7.16 / 1.47 / 283 / 268 | 9.53 / 1.80 / 199 / 185 | 7.16 / 2.00 / 202 / 181 | 6.54 / 2.27 / 154 / 94 | 7.42 / 1.66 / 47 / 87 |

### What is in it and what is not

- Left out before the start: five cells a month (3511, 3811, 3111, 3211, and 3911 for H-653); left out: the control
cell 3504, C, the 16 ms and 6 ms rows; August, September and 19 - 31 December run only after February - July and 1 October -
18 December are tabled.
- H-653 (stop from the extreme known at the fill, cell 3911): February only, 6.21 / 1.61 / 189 / 86 against 6.04 / 1.69 / 198 / 86 - no
  gain there; it needs a pass cell, not a walk, so it was dropped after February.
- The stop rows have no February (that month's walk was not kept).
- Judge: April keeps 180 sends beyond a print without a book picture even after the warm (counted as resting), February 12, October 0.
- Month by month with long and short: `queue-exact/r2-entries-*.tsv`, `r2-xstop-*.tsv`; flying: `r2-flying-*.tsv`.
- Chain: `queue-exact-r2.sh` (one month a unit), `-r2-rows.sh`, `-r2-xstop.sh`, `-look.sh`; `looks/src/bin/xq.rs` `xstop` / `flying`.
  Server `/root/tk1129-xq2/r2` (`keep/<month>` = tables, walk, blow orders). The unit `tk1129-xq2-r2` runs on: November, December,
  May - July, August, September, 19 - 31 December, about 30 min a month; then
  `queue-exact-r2-rows.sh od oct-2026-10 oct-2026-11 oct-2026-12` and `... fj fj-2026-02 ... fj-2026-07`.

# Round 1: the exact (11,8) on four months

**Row, version 4, February + March + October + 1 - 18 December 2026 (backtest, one 500 $ deposit, mean of four grids, launch
brake): fall 7.27 % / risk-reward 1.73 / 620 $ (498 lots a grid), against 1 688 $ at (4,4) on the same days.** Measured on the
backtest; April - September, November and 19 - 31 December are **not counted**.

**What it means for the money:** on these days an order that acts 11 ms after the signal keeps **37 %** of the 4 ms money
(620 of 1 688 $). It sits near the LOW bound of the previous page (552 $), not near the high one (812 $ = the (8,8) row): the
late fills the order still gets (498 lots against the low bound's 294) bring little (+68 $ over the low bound).

## Rows (fall % / R:R / $ / lots); every set dealt the same way over the same days

| (E,X) | all | long | short |
|---|---|---|---|
| (4,4) | 7.14 / 2.01 / 1 688 / 628 | 6.35 / 2.08 / 1 083 / 319 | 5.26 / 1.88 / 605 / 309 |
| (11,8) low bound | 6.60 / 1.83 / 552 / 294 | 5.24 / 2.06 / 452 / 168 | 8.01 / 1.46 / 100 / 126 |
| **(11,8) EXACT** | **7.27 / 1.73 / 620 / 498** | **8.35 / 1.88 / 452 / 252** | **10.32 / 1.55 / 168 / 247** |
| (8,8) = high bound | 7.19 / 1.81 / 812 / 528 | 7.18 / 2.01 / 595 / 268 | 9.81 / 1.60 / 216 / 261 |

| month | (4,4) | (11,8) low | (11,8) EXACT | (8,8) |
|---|---|---|---|---|
| 02 | 4.86 / 1.75 / 271 | 3.13 / 1.82 / 160 | **6.04 / 1.69 / 197** | 6.32 / 1.71 / 166 |
| 03 | 5.08 / 2.15 / 485 | 6.60 / 1.62 / 53 | **7.26 / 1.66 / 90** | 7.19 / 1.94 / 201 |
| 10 | 5.68 / 2.38 / 775 | 5.02 / 2.04 / 253 | **7.07 / 2.02 / 206** | 6.34 / 2.18 / 339 |
| 12 (1 - 18) | 7.14 / 1.39 / 157 | 6.32 / 1.50 / 85 | **6.07 / 1.37 / 124** | 6.04 / 1.32 / 102 |

The "low bound" was not a floor: in October the exact row (206 $) is under it (253 $) - an order that misses the first fill can
fill later at a worse moment, which the bound did not have. Four months give no year figure; the year's (11,8) stays between the
old bounds' 2 042 and 3 628 $ only as a **guess** for the months not counted.

## Control (4 ms, before any 11 ms number)

- Engine: cell 3504 here equals the stored 4 ms lots **lot by lot**, every column, on every month passed and each grid (`gate ...
  EQUAL`), both with the stored binary and with this branch's (key `xf`).
- Money, February: the same lots sold at 8 ms through this chain = **272.6 $ / 5.28 % / 1.72 / 96.8 lots**, equal to the stored
  (4,8) lots of February dealt alone, to the dollar. The stored month line says 262.2 $: it is by exit month, one lot of 28.02
  leaves in March. A (4,4) dump of one month is refused by the reader's own full-range check, so the money control is at (4,8).
  The lot tables differ from the stored ones only in the depth curve at sizes above the lot's.

## Missing (not counted)

- April - September, November, 19 - 31 December of the exact row (so no year row); C (its sticks were passed, not walked).
- H-653 (stop from the extreme known at the fill): the engine key `xf=1` is built (`src/wickentry/blow.rs` `move_at_fill`) and
  cells 3904 / 3911 ran in the passes, but no walk and no table: **not counted**.
- The stop on the exchange (stands from send + 4 ms, acts at D = 0 / 6, market and limit): `xq standing limit|market` is written,
  not run: **not counted** (needs walks at 0 / 6 / 100 / 106 and dumps).
- Item 4 (send at the first print 2 % back, cell 3811) passed on some months, not tabled; 16 ms and 6 ms: **not counted**.

## How

srv `/root/tk1129-xq2`. Engine `alpha-wickentry` of H-633 and this branch's build (`queue-exact-build.sh`), cells 35FF / 37FF
with `bf=ml=FF`, month by month, the context cut to the windows that hold a blow (43 % of them); the post-only filter of 6.3 at
the arrival judged on the stored books, then a second pass on the coins with a new refusal, spliced in (a third pass is not due:
October pass 2 left 11 new of 305). Exits at 8 ms by the stored walk's way (`book stop-news`, `book walk`), the charge pool's
rows (cell 1504) taken from the stored walk. Glue `tools/p42/tk1129/queue-exact*.sh`: `.sh` (a month's chain), `-year.sh`,
`-post.sh`, `-rows.sh`, `-compare.sh` (the tables above). Output of the table: srv `cmp/four.txt`.

Twice my units ran the server out of memory (the kernel killed my own processes and one session helper; `tk1129-dry` and the bot
page stayed up); the year did not fit the time after that.

## State and Next

Passes done and tabled: 2026-02, 03, 10, 12 (1 - 18). Next: `queue-exact.sh` for the other seven months (one month at a time,
about 10 minutes each on a free server), then `queue-exact-compare.sh year 2026-02 ... 2026-12`; then walks of 3511 / 3711 /
3904 / 3911 for C and H-653.
