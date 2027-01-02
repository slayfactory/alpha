# TK-1129 critic: the exit gap, the double count and the honest year (2.01.2027)

Read: `t3/tk1129-maker-exit` @ 0296d204a (`exit-gap.md`, `xdoor/{anchor,late,gap,money}.rs`, the rows), `spec.md` v14 9A / 11.4, `mechanics.md`, `queue-exact.md`, the drills' output on srv (read only).
Owner: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил» · «нужна максимальная правдоподобность движка» · «надо доебаться».

Recounts: stored lot tables and gap rows only, no tape pass. The page's rows come back to the dollar from my own anchor (version 4: 4 615 | 5 289 | 4 367 $; C: 9 466 | 8 015 $).
Cells: fall % / risk-reward / $, one 500 $ deposit, 1.02 - 31.12.2026. All **model** unless marked live. Rows: `tk1129-critic-2027-01-02-exit-gap.rows.tsv`; scripts: `.py.txt` beside it.

## Verdicts

| item | verdict | the count behind it |
|---|---|---|
| 1. double count of 674 $ | **not real**; the repair adds an error | the reader's `own` arm already holds the 9A limit; ten of ten deciding lots get a bounce their stop had already sold through |
| 2. the skip (156 lots) | **does not hold** | in 144 of 156 the reader's price is above the stop's own level; against the level the engine's -956 $ is +2 |
| 3. first or last print of the ms | **about the middle**, and little rests on it | 110 - 210 $ a year for version 4, not 1 440 |
| 4. honest year | **version 4 about 3 200 $, C about 5 900 $** with the stop that stands live | edges 2 950 - 3 860 and 5 570 - 7 370 |
| 5. H-661, halves | **no bot code now** | 0.07 $ a lot at full size; halves 0 |

## Item 1: the 674 $ was not counted twice

- `gap.rs` and `money.rs` call the `own` arm (`ctl-walk`) «our own market sale». The code does not: `late.rs` `own_stop` calls `stop()`, which sells at once only two steps above the level, else rests a limit at the level for 100 ms. That is 9A, the engine's own rule, sent by us.
- So engine minus `own` compares one rule with itself. The old base, `lim` + (engine - `own`), is the engine's exit plus what a stop on the exchange changes. Nothing is in it twice.
- The new base, `lim` + (engine - `lim`), **is the engine's own-sent exit** wherever the skip does not act, and the exchange's stop where it does. It takes the better of two stops lot by lot; no robot can.
- My sum of new minus old over all lots: **674.2 $** (the page's 674). By the engine's kind, `lim` minus `own`: stop sold at market at once -599 $, limit +176 $, colour 0; the rest of the 674 is the skip taking other lots.
- The ten largest (119 $), all «stop: market at once»: the exchange's stop sold 290 - 1 104 bps lower than our later sale; the page then adds +278 … +807 bps and hands the bounce back.

| lot | $ | `lim` - `own`, bps | added by the old base | by the new |
|---|---|---|---|---|
| BTWUSDT long 11.10 | 14.8 | -436 | -20 | +416 |
| BTWUSDT long 25.09 | 14.5 | -460 | -54 | +406 |
| HOOKUSDT long 24.03 | 12.8 | -371 | -19 | +352 |
| POWERUSDT short 16.12 | 12.1 | -363 | -77 | +286 |
| BTWUSDT short 19.08 | 11.8 | -409 | -98 | +311 |
| DUSDT short 5.04 | 11.4 | -1 104 | 0 (skip) | +807 |
| AGTUSDT short 27.04 | 10.8 | -335 | -19 | +316 |
| VELVETUSDT long 15.08 | 10.6 | -290 | -12 | +278 |
| TOWNSUSDT long 27.04 | 10.5 | -413 | +17 | +430 |
| SIRENUSDT short 24.03 | 10.3 | -353 | -28 | +325 |

- A plain sign: the page's 5 289 $ is above the reader's own-sent year (5 065 $), though the engine sells worse than the reader in every kind of exit.
- The parts table carries the same mistake. «Other print» -1 285 $ and «limit, engine's rule against the reader's» +1 278 $ for the stops set the engine's bare market price against a limit sale; they cancel. Only the colour column is a clean split.

## Item 2: the skip keeps a price the stop could not have

- **Measured live (probe and drill, calm):** the exchange's stop triggers and matches 0 - 1 ms after the touching print (probe 3 of 3, `live-door.md` n = 4). Right after a print at or through the level the bid is at the level or under it. A limit at the level then sells there, or rests and is taken at the level on the way back. It does not get the bounce.
- **The reader** prices it at the first seller's print from +1 ms. If that print is two steps above the level, the lot gets the bounce for nothing.

| lots of version 4 the exchange's stop closes (4 ms, raw $) | lots | level - reader | engine - level |
|---|---|---|---|
| skipped, reader above the level | 144 | **-979** | +128 |
| skipped, reader at the level / below | 12 | +20 | -125 |
| not skipped, reader above the level | 343 | -833 | +824 |
| not skipped, at the level / below | 285 | +85 | +406 |

- Top twenty of the skip (-298 $): 18 above the level by 36 - 556 bps, 2 at it. In 11 of the 20 the engine's price is the level to the basis point: there the engine is right and the reader too good. In 7 the engine is 132 - 1 381 bps under the level: there a stop on the exchange does save.
- **Pushed the other way:** the 824 + 505 $ of the rows not skipped are bounces our own later sale does catch. They belong to our own sale, not to a stop on the exchange. Live lot 1 is such a one: touched at 3.29395, our sale got 3.34131; a stop on the exchange would have given about 3.29404, 142 bps less.
- What stays unfilled is small: 46 of 693 lots end under the level.
- Not every stop stands in time: live `NEW` stamps come 5 - 53 ms after the signal, middle about 9. With the stop standing from +9 ms, 54 lots of version 4 fall back to our own sale (+219 $). This is in the central row.
- **H-648 changes sign on this reading.** Same reader, no engine: our own sale 5 065 $, the exchange's stop as counted 5 517, **paid at its level 3 860** (3 537 if it always stands).

## Item 3: which print

- A market order lands at a random place among the ms's prints, so it expects about the middle of first and last. The engine's last print is the harsh end, the reader's first the kind end.
- In 59 % of the colour lots the ms has one price, so nothing is at stake. Over all lots half the difference is 2.2 bps a colour exit and 10 bps a stop sold at market.
- Dealt again with half given back: version 4 by our own sale 3 481 -> 3 690 $, by the exchange's stop 3 164 -> 3 275; C 6 592 -> 7 059 and 5 908 -> 6 094.
- The live sales do not decide. Lot 1 sits 0.38 of the way from first to last, but it was held 6 ms and matched in another ms than either rule reads. Lot 2 matched at 877, before the print both readers take at 890; it says 1.3 bps against both.
- The engine's other part, the book under the print (colour -6.3 bps a lot), is the same for a 25 $ order, so it is not our size. It may be the coarse 14-distance book. Not counted.

## Item 4: the line for the owner

**Version 4: about 3 200 $ a year at a 10.5 % fall, risk-reward 1.81 (edges 2 950 - 3 860 $). C: about 5 900 $, 11.8 %, 1.68 (edges 5 570 - 7 370 $). Model. The 5 289 and 9 466 $ do not stand.**

| base | version 4 | C | C half in the crowd |
|---|---|---|---|
| the page, «repaired» | 7.39 / 1.87 / 5 289 | 8.65 / 1.74 / 9 466 | 6.77 / 1.85 / 8 188 |
| **stop on the exchange at its level, standing from +9 ms (as live now)** | **10.46 / 1.81 / 3 164** | **11.75 / 1.68 / 5 908** | **10.34 / 1.82 / 5 621** |
| lower edge: it stands at once | 10.56 / 1.80 / 2 946 | 12.70 / 1.74 / 5 567 | 11.19 / 1.87 / 5 309 |
| upper edge: it acts 1 ms later, at the next print | 11.58 / 1.70 / 3 861 | 13.66 / 1.62 / 7 365 | 11.71 / 1.76 / 6 770 |
| our own sale at the level, no stop on the exchange | 10.86 / 1.63 / 3 481 | 10.59 / 1.60 / 6 592 | 8.35 / 1.71 / 6 234 |
| central row, February - July | 10.46 / 1.80 / 2 235 | 8.06 / 1.63 / 4 777 | 7.49 / 1.78 / 4 528 |
| central row, 1 October - 18 December | 7.69 / 1.87 / 417 | 8.28 / 1.82 / 437 | 7.03 / 2.05 / 512 |
| our own sale, the two spans, $ | 2 540; 299 | 5 256; 480 | 4 936; 529 |

- The order C, C half, version 4 in $ holds on every base over the year. In October - December C and version 4 are equal on the central row (437 and 417).
- The stop on the exchange (В-410, his order) costs about 320 $ of version 4's year and 680 of C's, and gives risk-reward 1.81 for 1.63. It also sells when our line is dead, which no row counts. Not a reason to switch it off today; a reason to read its first fills.
- Weak spot: for 483 of the 824 stick stops the level is guessed inside the 3 - 5 % blow's band (0.75 - 1.25 %), so C's edges are softer than version 4's.

**What decides it live**

| count | tells apart | how many | reading |
|---|---|---|---|
| fired stops on the exchange: matched price against the level and against the first seller's print from +1 ms | 3 164 from 3 861 $ | **10 fired**, of them about 6 with that print over the level (62 % in the count, middle 103 bps) | 4 of 6 within two steps of the level = the level holds |
| the same in a crowd (over 294 prints) | whether the fired stop waits like our orders (6 ms on lot 1) | 5 | over 3 ms in 3 of 5 = towards the upper edge |
| colour exits: our price against both readers | the engine from the reader (-13.5 bps, spread 38) | **about 30** | middle of the two = half the print comes back |

The count has about 2 such stops a day for version 4; live has had 2 filled lots in 2 days, so 10 fired stops are 1 - 3 weeks (a guess).

## Item 5

- **H-661: not now.** +74 … +117 $ is +13 dealt and the rest added by hand as raw $ of parts that are themselves doubtful (the print, the coarse book). It is 0.07 $ a lot at full size, about 2.5 bps against a spread of 38: near 900 exits to see it. It costs three orders in 75 % of exits beside a live stop. Keep it as a dummy: one post-only order at a colour exit shows the fill share (28 % in the count) without touching the sale.
- **Two halves: no.** -4 | +18 $; the size bound is 3 $. It can return when the order is several times larger.

## FIX

1. `looks/src/bin/xdoor/anchor.rs:162` `ctl-lim-c` -> back to `ctl-walk-c`; `anchor.rs:25` drop the `LATE_STOP` skip.
2. `looks/src/bin/xdoor/late.rs:211` `stop()` for the stop on the exchange -> pay the level when the print from +1 ms is above it, never that print.
3. `gap.rs:134`, `money.rs:322` «our own market sale» -> «our own sale by 9A»; split stops limit against limit.
4. `exit-gap.md`, `TK-1129.md` «Exit gap», `queue-exact.md` round 3: the 674 $, 5 289 | 9 466 $ and the stop's +472 $ -> the rows above.
5. My money-by-ms record of 2.01 kept the same skip: its 4 615 | 8 334 | 7 390 $ are too high for the same reason.

## Development

1. **Stop on the exchange only for what it saves (strongest).** It saves when the price runs on and loses when the print was a wick. A level set further out on the exchange, with our own sale first at the true level, keeps the protection and catches the bounce: up to 320 | 680 $ a year and risk-reward to gain. Cheapest check: one arm in `xdoor money`, exchange stop 0.3 / 0.5 / 1 % beyond the level plus our own 9A sale.
2. **Which touches are wicks.** 62 % of version 4's stops see a print over the level right after the touch, middle 103 bps. Prints in the touching ms, or the crowd at the touch, may tell them apart before our sale goes. Stored rows first.
3. **The early touch.** 54 lots are touched before the stop stands. Sending the stop ahead of the entry by the 5 ms the two roads differ closes the gap; measured by the live `own-stops` file as it grows.
4. **The maker's price on wicks, not on colour.** After a wick the price comes back through the level; a post-only order there earns the bounce H-661 does not find on the colour exit.

## Record lines

- Scope vs owner words: «максимальная правдоподобность движка» is met by pricing the live stop where it was measured to sell; «максимальный профил» stays with C in $.
- Speed first: no tape pass; 29 bases dealt by three processes at low priority, about 10 s a deal, under 2 minutes a round.
- Drop basis: 1 conditions, 1 checked as detectors, 0 only label (the over 1 % skip, ours: 156 lots, 956 $ of cost dropped; 144 of them fail the check; it rejects, so it goes).
- False positive: the page's 5 289 $ is **false+** by about 2 100 $. In the central row 16 % of the $ sit in the last quarter, 19 % in the best month (May), 9 % in the top-10 sends.
- False negative: our own sale at the level, set aside by H-648, makes 320 | 680 $ more than the stop on the exchange at a risk-reward 0.18 | 0.08 lower; C half keeps risk-reward 1.82 for 290 $ less than C.
