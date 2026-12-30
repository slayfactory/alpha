# TK-1125: the doubling on 29 June - 11 December 2025, beside PS-1575 (the second registration)

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «чистый форвард это любой ансин разве нет? хоть в прошлое хоть в будущее».

**Not ordered. The owner has not given his word.** No print, bar, book or price of these days was read for this page or for its glue; the glue was proven on 19 - 29 December 2026 only.

PS-1575 (version 4 and its sets on the same days, `clean-2025.md`) is immutable and stands. This page adds one row on top of it, so that one pass answers both. Everything not said here is `clean-2025.md`'s: days, contracts, list, blow, order, fill, stop, exit, fees, deposit, the 4 ms road, 28.06 warms only, the 1 860 s tail, the empty-book rule, lots open after 11 December, one reading.

## The one row: C

`d4 life=40 caps=300 room=500` (`alpha-rows`); the critic's frozen cell (`docs/research/reviews/tk1125-critic-2026-12-30-double-2.md`, on `t3/tk1125-double-critic`), on seen days judged at the fill x 1.98 on February - July and x 1.38 on October - December (`double-set.md`); judged at the send x 1.86 and x 1.24, 8 170 | 1 701 $ at a fall of 7.17 | 5.88 % (the frozen program; why the send: `tk1125-verifier-2026-12-30-double-join.md` on `t3/tk1125-double-join-verify`, section 1).

| part | what |
|---|---|
| base | version 4 under the launch brake, the same lots as PS-1575's column G |
| sticks, S | list coins, both sides: a blow of 3 - 5 % at the send, all other rules of version 4 (engine cells `be=3`) |
| sticks, C | coins off the list whose 240-minute range is under 10 % ("still"), longs only, the same blow |
| stick's order | version 4's size, **at most 300 $**; it lives **40 ms** after its arrival (a fill later does not happen) |
| room | never more than **500 $** out at a time per grid, version 4 and sticks together |
| one lot a coin and side between the streams | a lot is skipped while a stick's lot of its coin and side is open; a stick's is skipped also while a version 4 lot is; version 4 against itself is as before |
| brake | the launch brake on the deposit's closed pieces, all lots |
| **when judged** | the room and «one lot a coin and side» at the **send** (`judge=send`), for version 4 and C alike: what a robot knows when it sends; the same rows judged at the fill stand beside as a label (`fill`), no word |

**Files** (`pins.md5`): the engine of the 29.12 day run (9a4c420b; PS-1575's own does not walk the books past 25.12, so the dry proof could not run on it), the reader `alpha-look` (256e1b5c) and `alpha-rows` (f59ab84c: the send-judging program of 93ef1d7aa plus `cut=` and the mark lines) of this branch, `srv.sh`, `rows.txt`. PS-1575's files are its own, unchanged.

**Engine cells** (row 1504 of `all-coins/run`, post-only `bo=-0.05`, `bx=4`): 3503 / 3504 / 3506 / 3508 = version 4 at 3 / 4 / 6 / 8 ms; 3703 / 3704 / 3706 / 3708 = the same with `be=3`. Cell 3504 is the gate: lot by lot equal to PS-1575's 9101 (another engine's lots), or the run stops.

**Their crossed list** starts as PS-1575's last pass's list; the sends of the new cells the best quote crosses at the arrival are judged and added (third pass only if the second adds more than a tenth of the first list), as PS-1575 does for its own.

**Lot tables.** `alpha-look assembly --sticks double-dump` writes every lot once, both readings of the stop, at 3 / 4 / 6 / 8 ms; `alpha-rows` replays the rows from them. PS-1575's empty-book rule (a sale at more than twice or under half the exit's print costs the whole lot if against us, else the exit print) and its open-lot rule (sold at the last print, taker fee) are applied to these lots by the same code. If any lot met an empty book, a second table set holds them at their exit's print and the marks are printed on it too.

## Marks, written before the word

Only C is marked; D4 (`d4`, no 300 $ ceiling, 20 ms, 1 000 $ room) is printed beside it, no word. Read at 4 ms, both rows judged at the send, against version 4 of the same tables, $ and the largest fall in % of 500 $ (mean of the four grids), 166 days.

| word | mark |
|---|---|
| **no** | under x 1.1 of version 4, or a fall over 11 % |
| **keep** | at least x 1.2 and + 350 $ over version 4, fall 11 % or less |
| **near** | keep, and at least x 1.7 |
| **twice** | keep, and at least x 2.0 |
| too few days | between |

- Version 4 under 300 $ on these days: the ratio is not read; + 350 $ and fall 11 % or less = keep.
- **With and without 10 - 11 October** (lots filled those UTC days left out, the deposit dealt again): a keep or better must hold both ways (the weaker word is taken); a no or a too-few is read with them in.
- A word that differs between the empty-book lots charged and at their print is «too few days».
- **The hard row:** as in life, news + 3 ms for the order (`road=life:3`): C above version 4 in $, or not; both ways of October. It is said, it does not change the word.
- Expected on seen days, the critic's draws judged at the fill (model, not a forecast): C's fall in 1 of 20 histories of 166 days is over 9.2 %; if its sticks keep all of their edge: keep 99 %, near or better 43 % (February - July's draws); if half: keep 92 % | 0 %; if none: no (critic, section 6).

## What is printed

`tools/p42/tk1125/double-2025/rows.txt` (C, version 4, D4; each also `cut` = without 10 - 11 October):

- every row judged at the send; version 4, C and D4 at 4 ms and at `life:3` also at the fill, a label;
- roads: 4 ms (the word), 3 ms, as in life with the order's way 0.6 / 1.5 / 3 ms; stresses: half of the won fast fills missed, the first-ms fills missed, every stop at the market at once;
- each row: the whole range and by month; all / long / short; largest fall ($ and %), bad case %, risk / reward, $, % of 500 $, lots, won %; the worst five lots;
- `mark`, `word` and `hard` lines; faults (empty-book and open lots) as counts before the read, by name in `dump.log` after it.

## One reading

`tools/p42/tk1125/double-2025/srv.sh 2025-06-28 2025-12-11 <work under /tmp> /data/tk901/tick-store inputs|read <В-NNN> "<owner word>"`:

1. `inputs`: PS-1575's inputs by its own pinned script if not sealed; then the sticks' passes, news, books, walk, quotes, tables, seal, health counts, STOP. No $ is printed. The health counts of both are pushed, then `health.pushed` written.
2. `read`: PS-1575's reading (its own marker) if not made; then C's, once: the marker `/root/tk1125-double-2025/read.started` refuses any second start.
3. PS-1575's 7 ms hard row is its own separate call, unchanged; the doubling has no 7 ms row (its hard row is `life:3`).

**What stops the pass:** no card or (2025) no word; a binary, script or rows file that is not `pins.md5`'s; a day outside the one range; cell 3504 not equal to 9101 lot by lot; the quotes' walk not equal to the walk; a FAULT line of the health counts (sends without a book over 5 % of those whose hour the vendor holds; stops without a print over 1 % of a grid's) - as PS-1575, the run stops for a look, no day is read again; under 1 500 MB free on the work disk.

## Dry proof (19 - 29 December 2026)

`srv.sh 2026-12-19 2026-12-29 /dev/shm/tk1125-d25/w /dev/shm/tk1125-day29/store inputs|read В-402` with `DAY29` = the day run of 29.12 (context, crossed list, stored lots, books). Files: `double-2025/dry/` (health, gate, walls, rows).

| check | result |
|---|---|
| gate: cell 3504 = the stored 9101 lot by lot, passes 1 and 2 | equal (104 / 101 / 103 / 102 lots by grid) |
| quotes' walk = the walk | equal, 33 759 quotes |
| lot tables at 3 / 4 / 6 / 8 ms against `double-days`' stored ones, sorted lines | **0 lines differ** (491 / 471 / 411 / 383) |
| lots changed by the empty-book or open-lot rule | 0 |
| version 4 / D4 at 4 ms, at the fill | 135.7 $, 5.59 % / 304.2 $, 4.36 % (`double-days`: 136, 5.6 / 304, 4.4) |

So `double-days`' rows on these days are these tables' rows, $ and falls alike. **Judged at the send** (the frozen program's rule, `alpha-rows.93ef1d7aa`): the pinned `alpha-rows` gives byte for byte the same output as it on February - July and October - 18 December (C 8 170 | 1 701 $, fall 7.17 | 5.88 %; at the fill 8 621 | 1 888 $). On 19 - 29 December at the send: version 4 135.7 $ / 5.59 %, C 235.0 $ / 4.47 %, D4 287.4 $ / 4.52 %. The word there is `between` (99 $ over): 11 days, not a reading.

## Cost

| stage, 11 days, 3 threads beside two other runs | s |
|---|---|
| engine pass 1 / 2 (8 cells) | 577 / 320 |
| judge 1 / 2, news | 66 / 72, 29 |
| books (cold, first run) | 488 |
| gaps, walk, quotes | 86, 576, 160 |
| lot tables | 1 366 (bars past 25.12 are read from ticks here) |
| read | 24 |

- **Wall for 166 days (model, from August - September's measured walls, 61 days):** the doubling 7 - 10 h (2 - 3 engine passes of about 1.5 h, judges and books 2 h, walk, quotes and tables 2 h), beside PS-1575's own inputs (its page: about 3 h a road); lock waits come on top.
- **Disk:** the doubling under 4 GB in the work dir (model: passes 0.5 GB each, news and walk 1.2 GB, new books about 1 GB), PS-1575 under 4 GB; `/tmp` had 11 GB free on 30.12. `/` holds the three binaries only (in `/root/tk1125-double-2025/bin`).
- **RAM:** peak 6.6 GB with the page cache on 11 days (the reader 2 GB); the unit asks `MemoryMax=20G` and each stage waits for 8 GB free.
