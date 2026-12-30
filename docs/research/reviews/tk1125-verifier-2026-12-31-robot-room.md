# TK-1125 verifier: every sent order holds its room (`resting=on`)

Branch `t3/tk1125-robot-room` @ `4e9ce43fb149b9e9f4016b0b5ddb9215ec7593b1`, master `4d05fb006`, merges clean. 31.12.2026. GC and Quality: success on the head SHA.

**Second reading @ `1d43c3e5a5d3d56d61c51f4b06b1e91bdfedbd61`: LAND, at the end of this page.**

**Verdict of the first reading: RETURN.** The table of sent orders leaves out nearly all unfilled orders on **list** coins: 97 % of version 4's and 92 % of the list sticks' on 1 October - 18 December. The walk of the deposit is right; what is fed to it is not. With all orders in, C keeps **96.6 %** there (1 643 of 1 701 $), not 97.7 %; on the other ranges C moves by under half a point. The thesis stays false and rule (a) stays C's.

Scope vs owner words: «нужна максимальная правдоподобность движка» - the key exists to hold EVERY sent order, and it does not; «меня интересует всегда просадка и риск ревард» - fall and risk / reward stand in every row, and neither moves by more than 0.01 with all orders in.
Speed first: replay on stored lots and order lists, no engine pass, no build: 4 - 7 s a range for the orders, under 10 s for 80 rows (base 12 s).

## The finding

- `looks/src/assembly/rows/sticks/double/sends.rs` gives each order `wait = t_gone - arrive` and passes it through `prepare`. The row `third()` has `risk: true`, so `member` (`looks/src/assembly/rows.rs:341`) drops every list order with `wait` over 1 000 ms.
- For a filled lot that is the 1 s life. For an **unfilled** order `t_gone` is the end of its wave, so the order is dropped because its wave lived longer than 1 s. The list orders filled later than 1 s are dropped too; by the page's rule they hold 1 s (version 4) or 40 ms (stick).

Counted from the engine's lists (`blow-orders.tsv`, cells 8504 and 8704), orders a grid; "in" = what the branch's rule lets through:

| list coins | version 4 unfilled, in | version 4 filled after 1 s (none in) | stick unfilled, in | stick filled after 1 s (none in) |
|---|---|---|---|---|
| February - July | 1 102.75, 33.25 | 206.5 | 3 939, 335 | 464.75 |
| August - September | 474.25, 21 | 127.5 | 1 627.75, 119.75 | 238.75 |
| 1 October - 18 December | 407.75, 11.75 | 93.25 | 1 326.25, 102.75 | 161.75 |
| 19 - 29 December | 46.25, 1.25 | 6.5 | 154.25, 15.5 | 20.75 |

- The page shows it itself: «261 on still coins, 12 on list coins». Mine: 261.25 and 11.75 in the table, 407.75 sent.
- My sorting of the orders is checked on the filled ones: all lots of version 4 and of the list sticks on 1 October - 18 December are the stored table's, none more, none less (1 987 and 1 772 over four grids; still sticks 564).
- **Gate 1 cannot see it:** `check_sends` compares lots with filled orders. No line counts the unfilled ones.
- **«The bias moves nothing» follows from it:** `cut.sh` cut orders that were nearly all absent.

## The table replayed (items 3 and 4)

My own program over the stored 4 ms lots, launch brake, four grids / 4. "Branch's set" = the orders its rule lets through; "all" = every sent order. $ (share of `off`):

| row | February - July | 1 October - 18 December | 72 days | 1 February - 29 December |
|---|---|---|---|---|
| C off, page and mine | 8 170 | 1 701 | 1 997 | 11 862 |
| C (a), the page | 8 139 (99.6 %) | 1 663 (97.7 %) | 1 956 (97.95 %) | 11 752 (99.1 %) |
| C (a), mine, branch's set | 8 125 - 8 146 | 1 662.8 | 1 955.9 | 11 738 - 11 759 |
| **C (a), mine, all** | **8 129 - 8 151 (99.5 - 99.8 %)** | **1 642.8 (96.6 %)** | **1 950.0 (97.7 %)** | **11 717 - 11 738 (98.8 - 99.0 %)** |
| version 4 off, page and mine | 4 387 | 1 370 | 1 388 | 7 151 |
| version 4 (a), the page | 4 356 (99.3 %) | 1 328 (96.9 %) | 1 386 (99.8 %) | 7 070 (98.9 %) |
| version 4, mine, branch's set | 4 342 - 4 355 | 1 327.6 | 1 385.9 | 7 056 - 7 069 |
| **version 4, mine, all** | **4 346 - 4 359 (99.1 - 99.4 %)** | **1 316.7 (96.1 %)** | **1 403.7 (101.1 %)** | **7 068 - 7 081 (98.8 - 99.0 %)** |

- The two ends of a range: still-coin orders without stored bars, all held or none. No such order on 1 October - 18 December.
- Falls and risk / reward with all orders in: C 7.17 / 1.88, 5.88 / 2.04, 6.74 / 1.64, 7.27 / 1.84 - the page's own. Version 4 the same as the page's within 0.01.
- Refusals and signals on a resting stick with the branch's set are the page's (October - 18 December: 85 \| 166, 113 \| 34, 64; page 85 \| 167, 113 \| 34, 64). With all: **88 \| 201, 113 \| 111, 98**. On the 72 days 180 \| 534 - 537, 119 \| 104 - 106, 88 - 90.
- Months: both columns of the page add up to its totals (C 11 861 and 11 751 by rounded months, version 4 7 151 and 7 070).
- The size bias with all orders in: unfilled list orders at the book rule's mean cut give C 1 650 and version 4 1 324 on October - 18 December, **+7 $ each**. It moves something; the thesis stays false (97.0 %).
- Rule (a) costs C 0.2 - 0.5 % on February - July, so it is not over 1 % on both: (a) stays. Row (b) was not replayed.

**Against my earlier record** (19 \| 42 $, at most 52 \| 100 $ for February - July \| October - 18 December): now 19 - 41 \| 58 $. Inside its bound. The brief's «the count your own record gave» holds for the first range only.

## Item 1. The code against the rule on the page

Right in `looks/lots/src/{deal,measure,roads}.rs`: a stick arrival + 40 + 4 ms; version 4 on a list coin arrival + 1 000 + 4; on a still coin the wave's end + 4; coin and side as a lot of its stream; an order refused for room or coin holds nothing; the held $ are the order's at the brake's share of the send, under 300 $ for a stick and 500 $ a lot.

Under (b) a stick that fills within the cancel's way fills and version 4 is refused, as the page says. That refusal is decided by a fill up to 4 ms **after** version 4's send (`deal.rs:284`): a robot would have sent both. (b) is not C's rule, so no row of C rests on it; text 3.

## Item 2. Look-ahead

- Under (a) no decision at a send asks whether an order will fill: the same room and coin are held either way.
- **One is left, and the page gives it a wrong cause.** A filled lot holds the size after the cut by the prints of the second after its fill, while an unfilled one holds its full order. The page puts the whole gap between lot $ and order $ on the book rule. That rule is known at the send and works on list coins only; on still coins (0.977 and 0.994) the gap is the prints' cut, known a second later.
- Its size, filled lots holding their full order until 1 s after the fill, all orders in: C 8 138 \| 1 622 \| 1 962 $ against 8 151 \| 1 643 \| 1 950; version 4 4 357 \| 1 309 \| 1 383 against 4 359 \| 1 317 \| 1 404. This counts the book's cut as well, so it is the upper side: **at most 21 $ on October - 18 December (95.4 % kept)**.

## Item 4. The gate

- `resting` off byte-equal: not repeated, the binaries are gone from srv and no build was made. My `off` rows equal the page's in all eight cells, and the test `resting_off_reads_as_without_the_sent_orders` is green in CI.
- The two named differences: the LABUSDT stick is confirmed (one filled order without a lot in each of the four grids, no other on four ranges). The $ difference: item 2.
- The bias re-read: not true as written, see above.

## Item 5. Default off and the refusals

The refusal message (`spec.rs:373`) names every limit. A user who reads before he types does not find them: `USAGE` lists the keys without the default, the limits or the `sends-` table, and `fast-rows.md` does not name the keys. Text 4.

## Item 6. The small texts

Right: `bytes` has no use left in `looks`; the comments of `position.rs` and `warm.rs` say what is there.

## The repair

1. `sends.rs`: `wait: 0` for the orders. No order is judged by the 1 s life there; `measure::unfilled` already gives each its own end. By reading, `wait` has no other use on this road; I did not build it.
2. `report.rs:236`: version 4 on a list coin filled later than 1 s is then a sent order without a lot; count it as the late sticks are counted, else gate 1 stops.
3. Gate 1, one more count: unfilled orders a stream, list and still, against the raw `blow-orders.tsv`. Targets a grid, version 4 on list coins: 1 102.75, 474.25, 407.75, 46.25. A test with an unfilled list order whose wave ends after 1 s.
4. Read again: the table, the months, the refusals, `cut.sh`, the three tsv, the card line. Expected on 1 October - 18 December: C 1 643, version 4 1 317.

## Texts for the same pass

1. Page, "The failed thesis re-read": drop «**The bias moves nothing: the failure stands.**» and write what the new `cut.sh` gives (mine: +7 $ on October - 18 December for C and for version 4, the thesis stays false).
2. Page, gate 1, after the four shares: "On list coins the cut is the book's, known at the send; on still coins it is the prints' of the second after the fill, which a robot does not know at the send. A filled lot therefore holds less than its order here: at most 21 $ of C on 1 October - 18 December."
3. Page, rule (b), at the end: "The refusal is read from a fill up to 4 ms after version 4's send; a robot would have sent both."
4. `USAGE`, one line, and the same in `fast-rows.md`: "resting=on (default off): every sent order holds its room and coin; needs the sends- table of the flight, judge=send, apart=on, road=3|4|6|8, and no missed=, first=, cut= or blind=drop; rests=refuse (default) or cancel".
5. Page, "Where October's loss sits": «261 on still coins, 12 on list coins» becomes 261 and 408. The sentence about where the loss sits holds: with still coins' orders alone C is at 1 658 and version 4 at 1 328, with list orders alone at 1 686 and 1 359.

## Not checked

Rows of (b); `resting` off byte for byte; the repair as code; the still line of coins without stored bars (bounded above); the LABUSDT stick's book; how long a real order stays on the venue.

First reading: RETURN t3/tk1125-robot-room 4e9ce43fb149b9e9f4016b0b5ddb9215ec7593b1 — the sent-orders table drops the unfilled list orders whose wave ends later than 1 s (`rows.rs:341` through `sends.rs`)

# Second reading, `1d43c3e5a5d3d56d61c51f4b06b1e91bdfedbd61`

GC (ubuntu, windows, one worker) and Quality: success on the head SHA. Merges clean with master `4d05fb006`. 31.12.2026.

**Verdict: LAND.** Every sent order is in. All eight rows of the page come out of my replay to 0.1 $, lots a grid included. Two small texts for the page, none of them changes a number.

Scope vs owner words: «нужна максимальная правдоподобность движка» - every sent order now holds its room, unfilled ones too; «я сколько раз просил считать по вчера» - the last day in the rows is 29 December, the last one stored. Nothing beyond his words.
Speed first: the replay on stored tables 2 s, the order lists again 14 s; no engine pass, no build.

## 1. The repair and the count

- `sends.rs` now gives every order `wait: 0`, so the lots' 1 s life judges none. `wait` enters no other rule on this road (`Rule::LIVE` has `z: false`). The new test fails on the old line by reading: `member` returned none for a wait of 5 000.
- The count stops the program: `check` runs before the file is written and refuses a remainder of any stream and kind of coins, an order in the table that the list does not count, and a sent line that nobody counted. With the first head's rule it would have stopped.
- **It closes against the raw lists, counted by me:** sent lines of both cells 128 747, 49 370, 52 180, 22 194 (February - July, August - September, 1 October - 18 December, 19 - 29 December) = in the table + left out, to the line. Out of the range's days 17 471 and 1 February 1 504 are mine too.
- In the table, my own sorting: version 4 on list coins 9 545, 4 229, 3 526, 367 and list sticks 24 681, 10 358, 8 198, 955 - equal on all four ranges; still coins equal on August - September and 1 October - 18 December, and inside my two ends where minute bars are missing. Unfilled version 4 list orders: 1 102.75, 474.25, 407.75, 46.25 a grid, as asked.
- What the count cannot see: an order put into a wrong class. «neither a list nor a still coin» is over half of all sent lines and is a class, not a check. The comparison above is that check.

## 2. The rows

Fall % / risk-reward / $; the page and my replay agree in every cell:

| row | February - July | 1 October - 18 December | 72 days | 1 February - 29 December |
|---|---|---|---|---|
| C (a) | 7.17 / 1.88 / 8 143 | 5.88 / 2.04 / 1 643 | 6.74 / 1.64 / 1 950 | 7.27 / 1.84 / 11 731 |
| version 4 | 7.11 / 1.97 / 4 360 | 7.14 / 2.15 / 1 317 | 5.86 / 1.87 / 1 404 | 7.17 / 1.99 / 7 082 |

**Why version 4 stands at 7 082, over my 7 068 - 7 081: the corridor was mine and wrong as a corridor.** Its ends were "no bar-less still order held" and "all held"; I read them as limits. An order that is held can also raise the $, because it keeps a losing lot out. Turned on one by one (1 038 coin minutes), only four move the row of 1 February - 29 December by over 0.05 $:

| bar-less still order | version 4, $ | C, $ | held in the page's row |
|---|---|---|---|
| GHSTUSDT, February | -14.0 | -14.0 | no |
| NTRNUSDT, March | -10.4 | -10.4 | yes |
| FORTHUSDT, March | 0 | -8.4 | yes |
| SYSUSDT, May | +11.5 | +11.5 | yes |

- Version 4: 7 080.6 - 10.4 + 11.5 = **7 081.7**, the page's 7 081.7. C: 11 738.2 - 10.4 - 8.4 + 11.5 = **11 730.9**, the page's 11 730.9. The months say the same: February as with none held, March and May as with all held.
- The true limits: version 4 7 056 - 7 092, C 11 705 - 11 750. The same holds for February - July.
- That these three coins stood still and GHSTUSDT did not is the reader's own answer from the tick store. I did not read the store.
- Refusals: 1 October - 18 December equal (88 \| 201, 113 \| 111, 98); the 72 days 180 \| 536, 119 \| 106, 90 (page 91, a rounding of a half); the other two inside my two ends. The bias re-read: 1 650 and 1 324, equal.

**What the refusal costs by itself: nothing.** With a stick's unfilled order holding room but not stopping version 4, C makes the same 8 151 and 1 643 $ on February - July and 1 October - 18 December, and 0.7 $ less on the 72 days (bar-less orders not held). The whole 27 \| 58 $ is the room.

## 3. The texts, the diff, the gate

- My five texts stand, each in its place; `USAGE` and `fast-rows.md` say the default, the limits and the table needed. The small cleaning texts are unchanged since the first reading and right. The rest of the diff: `--sends` as a mode of its own, fewer threads in the glue, the day-29 bars for the last range. Nothing outside the task.
- **The gate is enough.** Between the two heads `looks/lots` changed in `main.rs` (the usage text), `report.rs` (`check_sends` only) and the tests. `deal.rs`, `measure.rs`, `roads.rs`, `spec.rs` and `table.rs` are the same files, so the program that was byte-equal to master's still computes the `off` rows. I compared the stored tables of both heads: without the resting rows they are identical (169, 41 and 85 lines with the head line).

Two texts for the page, no return for them:

1. «Falls and risk / reward barely move.» becomes: "C's falls and risk / reward barely move; version 4's fall on the 72 days goes from 6.38 to 5.86 %."
2. After «not over 1 % on both.»: "This is the cost of the room. The refusal itself costs 0 $ on both ranges (the verifier's replay)."

## 4. Sentences for `spec-v10.md` and `launch.md`

Written against `t3/tk1125-print-by-print` @ `387930a19fda4af89357b1a564b1b4fd123924c0`; each old piece stands there exactly once.

**`spec-v10.md`, section C**

S1, line 164, after «x 1.44, fall 6.73 against 6.38 %.»:
> With every sent order holding its room, as a robot must: 8 143 | 1 643 $, falls the same; 1 February - 29 December 11 731 $ against version 4's 7 082 (x 1.66), the 72 days 1 950 against 1 404 (x 1.39).

S2, line 180, the row `room`, whole:
> | room | both streams together hold **at most 500 $**, judged at the send. Every open lot counts, and **every order from its send until it is filled or gone**, at its $ after the brake and the ceiling. Gone: a stick 40 ms after its arrival, version 4 on a list coin 1 s after it, on a still coin at the end of its wave; plus 4 ms, the cancel's way. An order that does not fit is dropped whole and holds nothing. The figures above count filled orders only; `resting=on` counts all | `looks/lots/src/deal.rs`, `measure.rs` |

S3, line 181, the row `one lot a coin and side`: «version 4 is refused while a **stick** is out.» becomes:
> version 4 is refused while a **stick or a stick's order** is out.

S4, line 182, the row `both signals of one coin`: «Stick filled: version 4's later order is refused until the stick has left. Stick not filled: version 4 goes.» becomes:
> **Version 4 is refused while a stick's order rests** (rule (a)): from the stick's send until 44 ms after its arrival, and if it fills, until the stick has left. The refused order is dropped, not sent later; the stick is not cancelled for it. After that version 4 goes.

S5, line 203, the row «the room counts only orders that later fill», whole:
> | **the room of the figures above counts only orders that later fill**; a robot holds room for every order on its way | **for us: 27 \| 58 $**, 47 $ on the 72 days, 131 $ on 1 February - 29 December; C's fall and risk / reward move by 0.02 at most (`robot-room.md`, `resting=on`) |

S6, line 204, «not counted; the choice is not made» becomes:
> the choice is made: refused (rule (a)). The refusal itself costs 0 \| 0 $; what is lost is the room's, the row above

**`launch.md`, «What C needs beyond version 4»**

L1, line 126, «counting resting orders. To decide: version 4's signal while a stick rests.» becomes:
> counting every order from its send until it is filled or its cancel has landed. **Version 4 is refused while a stick's order rests on its coin and side** (spec «C», rule (a)): the order is dropped, not held back, and the stick is not cancelled for it. The refusal costs 0 $, the room 27 | 58 $ (`robot-room.md`).

**Beside the question: an old bound that no longer holds.** Three places say resting orders cost version 4 «-51 | -25 $ at the worst». With every sent order in the room it is **-27 | -54 $** (4 387 → 4 360 and 1 370 → 1 317, launch brake, judged at the send), so the second number is over its «worst».

- `spec-v10.md` line 104, «Resting orders hold nothing. A robot's resting order holds margin: counted from the send -51 | -25 $ at the worst.» becomes: "In these figures resting orders hold nothing. A robot's resting order holds margin: -27 | -54 $ for version 4 (`robot-room.md`)."
- `spec-v10.md` line 264, «for us, at most 51 \| 25 $» becomes: "for us: 27 \| 54 $ with every sent order in the room (`robot-room.md`)".
- `launch.md` line 115, «counted from the send, **-51 \| -25 $ at the worst** (`spec-v10.md` 13.1)» becomes: "with every sent order in the room **-27 \| -54 $** for version 4, -27 \| -58 $ for C (`robot-room.md`)".

## Not checked in the second reading

The still line of bar-less coins on the tape; the rows of (b); the program itself on srv (the executor's binaries are gone; my replay is another program); the long-wave test on the old line was read, not run. My sorting of the orders is a small Python script over the lists and minute bars; the replay is Rust.

LAND t3/tk1125-robot-room 1d43c3e5a5d3d56d61c51f4b06b1e91bdfedbd61
