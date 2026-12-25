# TK-1125 verifier: the next wall (H-543 T5, H-551), `t3/tk1125-next-wall` @ a72bd9d17 - RETURN

25.12.2026. Asked for ce1de8f78; the head moved to a72bd9d17 (one lint line in `after.rs`), that one is judged. Owner words: «как взять палку ближе к ее концу, иссяканию ее инерции» · «возможно ускорение марк прайса это и есть наш взлом?» · «поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование».

**RETURN: texts, no run.** Every count reproduces and **«too rare» is no false no**: with the fair count it is 15 coin-days in the whole store. But the note's reading, «a capped row is the sign that the price is behind the wall», is wrong for the sticks that do stand at the wall: there it is the sign that **the stick goes on**. That is the part the owner asked for.

**CI:** ce1de8f78 red (GC: an explicit lifetime, `after.rs:68`; Quality: the same lint, 9 against a budget of 8). a72bd9d17 mends it; running when this was written: read it before the merge. **Merge** with master eabc8696c: clean, items 42, 45, 46 stand in order.

**How.** Own Rust reader (`kb/task/TK-1125/next-wall-verify/nwv.rs`, no crate of the project; outputs `e.txt`, `c.txt`): raw prints, mark rows, the venues' spot tapes. Bands: the wider of coin-days and 3-day blocks, 2 000 draws. Measured unless marked.

Scope vs owner words: answers «ближе к ее концу» for one way only, an order at the exchange's next wall; the end of a stick by other signs is not touched.
Speed first: stored rows and tapes, two passes, 31 + 17 s on 3 threads. No engine run.

| claim | verdict |
|---|---|
| 160 events, 142 coin-days; known at the first touch 0 | exact; nothing left out changes it (§ 1) |
| 17 at the rows after it, 17 of 17 came, 2 at the known wall in 1 s | exact |
| without the 2 % turn 108 coin-days, 116 of 119, 7 at the wall | exact |
| the fair count: price at the wall when the row arrives | **15 coin-days within 2 %, 9 within 1 %: too rare stands** |
| «a capped row is the sign that the price is behind the wall» | **not at the wall: there the stick goes on** |
| H-551: 75 of 100, median 5.00; 69 without two coins | exact |

## 1. The zero at the touch

What he does not read, counted:
- **The row stamped and not yet received:** there in 18 of 160, held at 3 % in none. With no delay at all the zero stays zero.
- **The index of the last rows:** it moved 0.5 %+ the stick's way in 10 of 160 (last row), 15 (any of three); 5.000 in none.
- **The venues' spot at the touch** (the note reads it only for the later rows; tapes on 83 of 160, no delay taken off): says 0.5 %+ in 54; the next row then moves 0.5 %+ in 22 - 24 of 100, as every event does (26). The row carries prices 1 - 2 s old: it is made before the stick.
- **The 30 s mean of the gap** (goes on by itself with the index held): the same, 27 of 100.
- **The row after the next is told:** spot of 1 %+ at the touch: 44 events, 42 coin-days, it moves 0.5 %+ in 89 of 100 [77; 98] (every event 70), about 1.3 s ahead. No use for an order: the price comes to that wall within 1 s in 1 of 44, it stands 5.7 % short.

## 2. The fair count

Sticks whose last print stands near the present wall when a row held at 3 % arrives (0.5 %+ to come), whatever they did before; a stick votes once. Beside them the same places at a row that is not held.

| within 10 s of the touch | price within 2 %: held | not held | within 1 %: held | not held |
|---|---|---|---|---|
| sticks / coin-days | 13 / 13 | 48 / 45 | 9 / 9 | 36 / 34 |
| the next row moves 0.5 %+ | 13 of 13 | 56 of 100 | 9 of 9 | 67 of 100 |
| come to the next wall in 1 s of its row | **5 of 13**, 38 [8; 73] | 10 [2; 20] | 5 of 9 | 14 [3; 26] |
| 3 % past the present wall in 10 s | **10 of 13** | 38 [24; 52] | 9 of 9 | 39 [23; 56] |
| 10 s later, from the next wall (not held: from the 3 % line), median | **+4.4 %** | -4.5 % | +7.8 % | -4.2 % |

- **In the whole store** (82.8 M rows, 523 coins, any blow or none): 2 237 held rows with 0.5 %+ to come; the price within 2 % of the wall in **15 sticks, 15 coin-days**, within 1 % in 9. 40 would take 7 months, or 12 (model). The word stands.
- **What the 15 do:** 14 come to the known wall within 10 s, 5 of them in the first second. They run 7.9 % past it (median) and 11 stand past it 10 s later. An order there would be filled and run over: the middle of a stick, not its end.
- Held against not held, the 3 % line: 10 of 13 and 18 of 48, chance 1 - 2 of 100; within 1 % 9 of 9 and 14 of 36, under 1 of 100. Seen after the look, 13 sticks, one autumn: **a lead, no word**.
- Why (a reading): a held row means the other venues went too; a row that stands still means our futures went alone.
- Over all held rows of the store the told step comes in 86 of 100 [82; 91], not 97 - 100: that is near the wall only.

## 3. H-551

- 1 689 rows, 111 coins, 236 coin-days, 75 [71; 78]; not told by the cap 1 301, 30 coins, 76. PUMPBTC and GUA hold 1 247 of 1 689.
- **Not told by the cap and without the two coins: 121 rows, 28 coins, 40 coin-days:** the next index step the same way 67 [59; 80], median 1.31, the next mark row 0.5 %+ in 50.
- **Near a blow (within a minute of 5 %+), not told: 53 rows, 18 coins, 25 coin-days:** index 72 [59; 81], mark 0.5 %+ in 64 [52; 80]. So there are such rows. The price then stands **16 % short of the wall** (median); within 2 % of it in 6 rows on 3 coins, none came to the next wall. Nothing for this order.

## 4. Texts to paste

1. `next-wall.md`, the line «So a capped row is the sign that the price is **behind** the wall, not waiting at it: the twin comes to the next wall oftener» → "Mostly the price has left the wall by the time a capped row comes. **Where it still stands within 2 % of it, the capped row is the sign that the stick goes on** (verifier, `docs/research/reviews/tk1125-verifier-2026-12-25-next-wall.md`): 13 sticks, 10 go 3 % past the wall within 10 s against 38 of 100 [24; 52] at rows that are not capped; 10 s later they stand 4.4 % past the known wall, the others 4.5 % short of the 3 % line. A lead, seen after the look."
2. `next-wall.md`, «Next» → "The sticks still at the wall when the row arrives are counted (verifier): 15 coin-days within 2 %, 9 within 1 %, in every stored row; too rare. 14 of 15 come to the known wall in 10 s and run 7.9 % past it: an order there is run over. Try: a capped row at the wall as the sign not to stand against the stick; the same sign (the index goes too, or our futures alone) on all blows, where it is not rare."
3. `next-wall.md`, first «Not checked»: drop «The second decision moment» (it is counted below); add "the spot sum at the first touch: it tells nothing of the next row (22 - 24 of 100 against 26), and the row after it in 89 of 100, with the price 5.7 % short of that wall (verifier)."
4. `next-wall.md`, «What works» → "a capped row foretells its successor about 900 ms ahead: 97 of 100 after a touch, 86 [82; 91] over every capped row stored (verifier)."
5. H-551, add: "Not told by the cap and near a blow: 53 rows, 18 coins; the next mark row moves 0.5 %+ in 64 of 100, the price is 16 % short of the wall (verifier)."
6. Card item 45, add at the end of its first paragraph: "Verifier: the price at the wall at such a row in 15 coin-days of the whole store; there the stick goes on (10 of 13 go 3 % past it in 10 s, 38 of 100 at other rows): a lead."
7. `mark-study.md`: the ledger row is only in the note, it has no number there: add it under the next free number with "15 coin-days with the price at the wall; there the stick goes on". The line of T5 («page written, waits») → "counted blind, too rare (`next-wall.md`)".
8. CI of a72bd9d17 or later green. `t3/tk1125-mark-fade-trade` conflicts with this branch in the card, `mark-study.md` and `main.rs`, `t3/tk1125-mark-who-run` in `main.rs`: whoever lands second merges.

**The one sentence for the owner:** «Следующую стену биржи на касании узнать нельзя (0 из 160), а когда она уже известна, цена почти всегда ушла; из 15 случаев за 2,6 месяца, когда цена ещё стояла у стены, в 14 палка дошла и до новой, обычно на 8% дальше неё: это похоже на знак не вставать, а не на место для заявки.»

## Not checked

- Money, fills, queue. The (c) row and (d) of the later rows, his bands of the 0.3 / 1 / 2 % sizes, the executor's tests beyond CI.
- Rows outside the stored hours. The wall's bound is of 22 December (held in 74 of 75, `tk1125-verifier-2026-12-25-wall-five.md`).
- The lead of § 2 on days not seen; whether it is the capped row or only a bigger move of the index.

**Delta 25.12, @ 4d7439def: LAND.** The 8 texts stand in the note, card item 45, row 16 and the line of T5; code and tables unchanged since a72bd9d17; GC and Quality success; master eabc8696c merges clean. His new line («reached» is strict, a price held at the wall stands a tick inside it) is exact by `moments.tsv`: within 0.1 % the known wall 4 of 17 and 10 of 119, the next row's own 4 and 9, the twin 11 of 21, 4 of 10, 2 of 8. **It takes back one row of my § 2:** «come to the next wall in 1 s, 5 of 13 against 10 of 100» was strict too; within 0.1 % (own side's last print, sticks within 2 %) it is 8 of 14 against 22 of 49, not told apart. The lead rests on the 10 s alone (3 % past, where the price stands); the note quotes only that.
