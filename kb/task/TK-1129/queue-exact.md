# TK-1129: the EXACT entry 11 ms / exit 8 ms, by engine pass (1.01.2027) - partial: four months of eleven

**Row, version 4, February + March + October + 1 - 18 December 2026 (backtest, one 500 $ deposit, mean of four grids, launch
brake): fall 7.27 % / risk-reward 1.73 / 620 $ (498 lots a grid), against 1 688 $ at (4,4) on the same days.** Measured on the
backtest; April - September, November and 19 - 31 December are **not counted**.

**What it means for the money:** on these days an order that acts 11 ms after the signal keeps **37 %** of the 4 ms money
(620 of 1 688 $). It sits near the LOW bound of the previous page (552 $), not near the high one (812 $ = the (8,8) row): the
late fills the order still gets (498 lots against the low bound's 294) bring little (+68 $ over the low bound).

**Round 2 (1.01, before the start):** five cells a month (3511, 3811, 3111, 3211, and 3911 for H-653); left out: the control
cell 3504, C, the 16 ms and 6 ms rows; August, September and 19 - 31 December run only after February - July and 1 October -
18 December are tabled.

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
