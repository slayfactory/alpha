# TK-1125 verifier: every sent order holds its room (`resting=on`)

Branch `t3/tk1125-robot-room` @ `4e9ce43fb149b9e9f4016b0b5ddb9215ec7593b1`, master `4d05fb006`, merges clean. 31.12.2026. GC and Quality: success on the head SHA.

**Verdict: RETURN.** The table of sent orders leaves out nearly all unfilled orders on **list** coins: 97 % of version 4's and 92 % of the list sticks' on 1 October - 18 December. The walk of the deposit is right; what is fed to it is not. With all orders in, C keeps **96.6 %** there (1 643 of 1 701 $), not 97.7 %; on the other ranges C moves by under half a point. The thesis stays false and rule (a) stays C's.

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

RETURN t3/tk1125-robot-room 4e9ce43fb149b9e9f4016b0b5ddb9215ec7593b1 — the sent-orders table drops the unfilled list orders whose wave ends later than 1 s (`rows.rs:341` through `sends.rs`)
