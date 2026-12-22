# TK-1125: the late entry order at the real book (PS-1482 MAIN 1), no engine run

Owner: «пока продолжай покать перекапывать» · «перепроверь спеку заодно» · «все долэно быть на раст за исключением мелких скриптов который не влияют ни на что» · «сразу для стаканов супер турбо ускорение иначе нет смысла никакого».

Tables only, no verdict; not read by the critic or the verifier. Code `src/wickentry/book/late.rs` (`alpha-wickentry book late`), table `macd-exit/line-late-res.tsv`, srv `/data/tk1125/line-late/` (`run.sh`, `out/`).

## Rules
- M = `q-be5-w1000-bb2` (cell 61), L5 = `q-be4-w1000` (cell 12) with a blow of 5 % and more at the bounce print. Four grids of `blow-map`, days to 18 Dec 2026, LYNUSDT out; $ = sum of the grids / 4, one deposit of 500 $ a grid.
- N = 50 / 100 / 250 / 500 / 1 000 ms after the bounce print. Not touched before N: unchanged. Touched: the book at bounce + N; the other side at our price or better = filled through the book, taker fee, never worse than the limit; else it rests and is given twice (`as_base`, `as_0`). Closed by the base before N: 0 in both.
- `touch`: `at` = a print at or beyond our price (the task's words); `beyond` = strictly beyond (the engine's own fill rule).
- Exit time and price are the base's. An exit without a book: model less the mean of the worst quarter of the gaps of its volume band (band of the coin's $ of the day before).
- Bands: 3-day blocks, common draw; 2.8 SE of the difference printed before it.

## Gates
- The base as `book rings` reads it (its fixed gap): M +338.3843 $ on 267.25 trades, L5 +363.0337 $ on 226 trades: equal to the stored rows of PS-1476 (`map.tsv`, `five.tsv`) to 4 decimals. With the worst-quarter charge and the deposit over the set's own lots: M 337.46 $ (267.25), L5 351.16 $ (227).
- N = 50, `beyond`: every row equals the base. N = 50, `at`: `as_base` equals the base; `as_0` does not (41.5 trades a grid rest, +41.2 $ [-26.5..110.5]): a print exactly at our price before arrival does not fill the base either, so zeroing these trades is not a bound of anything. The gate passes under `beyond` only.
- Lots whose exit, put back at our own price, does not give the stored result: 0. Book moments 436, without an answer 0, nothing fetched. Replay of the bounce: 0 filled orders with another bounce than the log's.

## Result at 250 ms, longs and shorts together ($; difference to the base of the same set)
| set | touch | bound | 2.8 SE | diff [band] | $ | trades | changed: crossed / resting / closed before |
|---|---|---|---|---|---|---|---|
| M | beyond | as_base | 27.6 | +15.8 [-1.0 .. 37.5] | 353.2 | 266.25 | 40: 10 / 29 / 1 |
| M | beyond | as_0 | 97.1 | -19.5 [-87.9 .. 48.0] | 317.9 | 237.25 | 40: 10 / 29 / 1 |
| M | at | as_base | 27.6 | +15.8 [-1.0 .. 37.5] | 353.2 | 266.25 | 77.5: 10 / 66.5 / 1 |
| M | at | as_0 | 159.5 | +12.0 [-84.0 .. 137.7] | 349.5 | 201.75 | 77.5: 10 / 66.5 / 1 |
| L5 | beyond | as_base | 24.5 | +15.0 [2.3 .. 34.2] | 366.2 | 227 | 37: 9 / 28 / 0 |
| L5 | beyond | as_0 | 118.3 | -59.0 [-148.9 .. 14.7] | 292.1 | 199 | 37: 9 / 28 / 0 |
| L5 | at | as_base | 24.5 | +15.0 [2.3 .. 34.2] | 366.2 | 227 | 71.5: 9 / 62.5 / 0 |
| L5 | at | as_0 | 71.4 | -27.6 [-80.1 .. 19.2] | 323.5 | 166.5 | 71.5: 9 / 62.5 / 0 |

Registered sentence (both bounds below zero with their bands, else «не видно»), M and L5, both touch rules: **«не видно»**.
Crossing at 250 ms: median price better by 0.44 % (M), taker fee added 0.59 $ a grid. Longs, shorts, wins, worst trade, drawdown and months: the table.

## Other delays (`beyond`, M, difference $)
| N | as_base | as_0 |
|---|---|---|
| 100 | +0.3 [0.0 .. 0.8] | +13.2 [-25.5 .. 76.1] |
| 250 | +15.8 [-1.0 .. 37.5] | -19.5 [-87.9 .. 48.0] |
| 500 | +63.7 [19.0 .. 125.3] | -63.9 [-192.6 .. 25.6] |
| 1 000 | +165.6 [89.4 .. 266.3] | -155.6 [-358.3 .. 4.1] |

## What these rows do not hold: the orders the engine took back
Counts a grid from the tape (replay of the bounce on every order of the set, `out/taken-back.tsv`; a print beyond the extreme inside the engine's 50 ms after a bounce). An order = one blow of `blow-orders.tsv`.

| set | orders | taken back at least once | never filled in the engine | print ≥ 1 ms after the bounce (never filled) | ≥ 10 ms (never filled) |
|---|---|---|---|---|---|
| M | 903 | 556 | 372.5 | 409.25 (278.5) | 31.25 (22) |
| L5 | 812 | 546.25 | 372.25 | 454.25 (314) | 35.25 (24) |

The median first take-back is in the same millisecond as the bounce print (0 ms), where a robot may see the new extreme before it sends. So the orders a robot would really have out and the base never had are between about 22 and 279 a grid on M (by how fast it sends), beside 267 stored trades; the tape does not say which. The counts are the same at every N: beyond 50 ms the engine does not take an order back, it fills it, and that fill is a stored trade.

A robot cannot take back what it has sent. These orders have no stored trade, so no $ is invented and neither bound holds them: the two bounds are over the stored trades only. The base row itself (50 ms) rests on the same take-back.

## State / next

MAIN 1 is computed; not reviewed. Next: verifier on branch `t3/tk1125-line-late`; the extra orders of the section above need an engine row without the take-back (`blow.rs` `bounce_fill`) to have a price.

## The order in flight (PS-1486), model price

$ of one 500 $ deposit (mean of four grids), band by 3-day blocks; 1 Oct – 18 Dec, seen days, no verdict. Full table:
`macd-exit/line-flight-model.tsv`. Engine `bx` / `br` keys; the `bx=0` cells equal the stored ones row for row (4 / 4: 201, 206; 50 / 100: 61, 12).

| delay entry / exit, ms | rule | M | L (5 % and more) |
|---|---|---|---|
| 4 / 4 | bx0 | 768 [421..1180] | 709 [410..1069] |
| 4 / 4 | bx1-first | 563 [49..1163] | 97 [-120..345] |
| 4 / 4 | bx2-first | 578 [178..1030] | 360 [128..640] |
| 4 / 4 | bx2-whole | 847 [491..1271] | 580 [330..871] |
| 4 / 4 | bx3-first | 586 [280..958] | 569 [300..874] |
| 4 / 4 | bx3-whole | 727 [379..1158] | 551 [288..844] |
| 2 / 2 | bx0 | 1388 [833..2045] | 998 [546..1576] |
| 2 / 2 | bx2-first | 1436 [813..2156] | 831 [381..1403] |
| 2 / 2 | bx2-whole | 1427 [845..2120] | 1017 [595..1532] |
| 5 / 4 | bx0 | 623 [311..1002] | 656 [341..1039] |
| 5 / 4 | bx2-first | 731 [319..1226] | 346 [108..644] |
| 5 / 4 | bx2-whole | 915 [512..1439] | 653 [374..996] |
| 8 / 4 | bx0 | 490 [231..799] | 517 [246..853] |
| 8 / 4 | bx2-first | 495 [166..843] | 122 [-31..288] |
| 8 / 4 | bx2-whole | 730 [343..1206] | 439 [194..726] |
| 50 / 100 | bx0 | 377 [123..674] | 388 [139..686] |
| 50 / 100 | bx2-first | 293 [-25..669] | 134 [-10..302] |
| 50 / 100 | bx2-whole | 363 [-1..822] | 165 [-44..390] |

`bx0` = the engine's rule (takes the order back in flight). `first` sends at the first print 2 % back, `whole` after the whole ms.

## The repaired walk: the tape caps a taking exit (PS-1486)

**The real prices of the walk before this were an artefact at short delays.** A book 13 ms old (p50; p95 26) stood above the
tape and paid a stop from before the fall: `M 4 / 4 bx2` old walk beat the tape on 221 of 422 lots a grid, $1 073 (stops $1 060);
`bx0` 4 / 4 $459 (M), $347 (L); at 50 / 100 $21 (M), $15 (L). `book walk` now caps by default (`--no-cap-tape` = the old walk,
`walk.tsv` byte-equal, md5 both sets). Beside it `cut_own` (the cap at the last print of our own side newer than the book, without
one the last print; `--cap-own` makes it the walk's price) and `after_book` (the first book stamped strictly after the exit, nothing
removed). **The depth under the print is overstated 2 – 3 times in a crash, no matter for a lot of about 330 $; a larger size may not
be read from this walk** (verifier § 3, `docs/research/reviews/tk1125-verifier-2026-12-22-stale-book.md`).

$ of one 500 $ deposit, 1 Oct – 18 Dec, mean of four grids, band by 3-day blocks. Full: `macd-exit/line-flight-real.tsv`
(model, real, fill rule, after-book, old walk; long / short, months, drawdown, Sharpe, worst, MFE, MAE, without ten best),
`line-flight-kinds.tsv`.

| cell (4 / 4 unless said) | model | real (cut) | band | own side [band] | after-book | fill rule | trades / wins | dd mean | Sharpe | without ten best |
|---|---|---|---|---|---|---|---|---|---|---|
| M bx0 (engine's rule) | 768 | 662 | 361..1004 | 614 [320..950] | 639 | 650 | 329 / 170 | 36 | 8.7 | 402 |
| M bx2 first | 578 | 377 | -8..780 | 255 [-116..626] | 335 | 370 | 418 / 191 | 80 | 4.0 | 120 |
| M bx3 first | 586 | 451 | 177..757 | 423 [154..726] | 427 | 441 | 319 / 156 | 44 | 6.3 | 198 |
| L bx0 (engine's rule) | 709 | 636 | 366..946 | 592 [331..899] | 621 | 627 | 274 / 150 | 31 | 9.7 | 404 |
| **L bx2 first (MAIN)** | 360 | **251** | 48..501 | 201 [7..437] | 243 | 243 | 254 / 121 | 65 | 4.0 | 47 |
| L bx3 first | 569 | 474 | 230..748 | 460 [219..731] | 473 | 464 | 254 / 137 | 36 | 7.5 | 277 |
| L bx3 whole | - | 408 | 180..665 | 366 [140..621] | 427 | - | 263 / 138 | 39 | 6.8 | 215 |
| L bx2 first, 2 / 2 | 831 | 648 | 247..1160 | 570 [176..1053] | 585 | 632 | 296 / 171 | 41 | 7.3 | 445 |
| M bx0, 50 / 100 | 377 | 307 | 76..568 | 305 [75..565] | 357 | 299 | 267 / 130 | 49 | 4.7 | 62 |
| L bx0, 50 / 100 | 388 | 330 | 106..591 | 329 [105..589] | 355 | 322 | 227 / 118 | 42 | 5.4 | 111 |
| L bx2 first, 50 / 100 | 134 | 78 | -52..223 | 76 [-54..222] | 110 | 73 | 211 / 96 | 54 | 1.7 | -99 |

- **Label of PS-1486.** MAIN (L, `bx2 first`, 4 / 4, real): **«Holds in part»** - above zero by its band, 251 $ under half of the
  engine's rule at 4 / 4 (318 of 636); against it -385 [-668..-153]. `bx3` (descriptive): first 474, whole 408, both above half and above zero by the band. This is no proven gain of the cancel: on the robot with the border at 5 % it is +63 $ [-242..362], with the cancel 1 ms behind the order -53 $ [-253..142]; 129 of the +220 $ on L are the 5 % cut (critic, `docs/research/reviews/tk1125-critic-2026-12-22-order-in-flight.md` § 1).
- The numbers told before at 50 / 100 rest on the old walk: M 333 → 307 (diff -26 [-44..-12]), L 348 → 330 (-18 [-28..-10]).
- The arrival decided by the tape differs from the book-only rule on 1 - 2 lots a grid.
- Unknown exits (about 1.5 % of lots, frozen book) are charged the worst quarter of the gaps: 76 bps (was 24 before the cap).
- Against the critic's replay (post-only, 4 / 4, blow by blow, `cmp.py` on srv): the same blows (1 637 L, 903 M); every
  difference without a rejection is the order's life (the replay ends at the stored order's end, the engine at the wave of the
  extreme sent for). After a rejection the replay sends from a print the robot had already passed; the engine sends when it
  learns of the rejection (arrival + delay).
- Not read: taker entries and resting targets are not capped (no cell here has them).

### Against the verifier's § 4 (rows that differ by more than 5 $)

The model column is equal in all ten rows.

| cell | cut: here / his | after-book: here / his (differs > 5 $ only) |
|---|---|---|
| M 4 / 4 `bx0` | 662 / 671 | - |
| M 4 / 4 `bx2` first | 377 / 406 | 335 / 346 |
| M 4 / 4 `bx2` whole | 660 / 673 | - |
| M 50 / 100 `bx0` | 307 / 315 | 357 / 351 |
| M 50 / 100 `bx2` first | 171 / 179 | - |
| L 4 / 4 `bx0` | 636 / 643 | - |
| L 4 / 4 `bx2` first (MAIN) | 251 / 274 [70..494] | - |
| L 4 / 4 `bx2` whole | 446 / 459 | - |
| L 50 / 100 `bx0` | 330 / 337 | 355 / 348 |
| L 50 / 100 `bx2` first | 78 / 85 | - |

- Parts of the gap found: the exits without a book are charged 76 bps here, which takes 4 - 8 $ a grid from these rows; in M `bx2`
  first the tape's arrival rule also drops one post-only lot (10.8 $ model); he names his walk level-by-level, and gives
  -1 / +13 / +18 $ a grid between it and the repair's band arithmetic (his § 3.5). The rest is not reconciled.
- No label moves: MAIN stays «Holds in part» by all three prices (251 / 201 / 243, each above zero by its band).

### Stored fills of the other runs, walked again (no engine)

`$` of the same readers as before, told (no cap) → cut → own side. Walks: srv `/data/tk1125/line-flight/cap/{line,newlist,elsewhere}-{head,own}`;
tables `macd-exit/line-cap-*.tsv`, all rows side by side `line-cap-summary.txt`.

| line | told | cut | own side |
|---|---|---|---|
| M0 / L0 (50 / 100) | 337 / 354 | 310 / 336 | 308 / 334 |
| M0 long, short; L0 long, short | 244, 93; 145, 209 | 228, 82; 135, 200 | 227, 81; 134, 200 |
| M0 months (Oct, Nov, Dec) | 222, 51, 63 | 206, 46, 59 | 204, 46, 59 |
| L0 months | 236, 56, 62 | 227, 50, 59 | 226, 50, 58 |
| S1 `ml` 50, S2 250, S3 500 | 320, 407, 430 | 291, 374, 392 | 288, 373, 390 |
| Q1 quiet 15 s, Q2 5 s, Q3 1 s | 291, 689, 581 | 248, 634, 508 | 245, 628, 503 |
| W1 order's life; R1, R2, R3 stop 0.20 / 0.30 / 0.35 | 291; 321, 333, 298 | 259; 276, 309, 280 | 257; 273, 307, 279 |
| B1 bounce 1 %, B2 3 %; LQ3 (L quiet 1 s) | 292, 255; 835 | 237, 239; 776 | 233, 237; 771 |
| Q3 - M0, Q2 - M0, Q1 - M0 | +244, +352, -46 | +198, +323, -63 | +194, +320, -63 |
| MAIN 2 (S2 - M0): by the MACD / by the stop | -2 / +72 [39..109] | -4 [-11..3] / +68 [34..106] | -4 / +69 [36..108] |
| new list, X3 added / `a` added (fill rule) | 190 / 201 | 145 / 150 | 145 / 148 |
| new list, X3 old / `a` old | 299 / 316 | 281 / 268 | 280 / 265 |
| without ten best: X3 added, `a` added; old | +34, -110; +100, -25 | -10, -160; +84, -72 | -10, -162; +82, -74 |
| real less model, $ a trade: X3 added, `a` added | -0.24, -0.62 | -0.43, -0.83 | - |
| real less model, $ a trade: X3 old, `a` old | -0.19, -0.25 | -0.27, -0.45 | - |
| new list A / B, X3 (`a`) | 364 / 165 (405 / 178) | 339 / 128 (345 / 139) | 337 / 128 (341 / 139) |
| blow-elsewhere MAIN 2 (exit + 0.15 s less the exit), group O: `q` / `a` | -36 / +94 | +100 [-163..395] / +145 [-205..540] | +104 / +143 |
| blow-elsewhere, the stopped lots, $ a grid: cell 12 / 40 | -4 149 / -6 640 | -4 391 / -6 868 | -4 417 / -6 899 |

- At 50 / 100 the fifteen cells stand within 3 $ of the verifier's § 5. Words: Q1 «не стоит» → «не видно»; the other words stay.
- New list: the cut here is lower than his § 6 for the added list (X3 145 against 150, `a` 150 against 164). Both added sums stay above
  zero, the bands cross it (X3 [-34..327]); without the ten best nothing is left.
- blow-elsewhere: the cap takes 242 / 228 $ a grid from the stopped lots (his § 7: 185 / 163; not reconciled). MAIN 2 was open in sign:
  now plus, bands across zero.
