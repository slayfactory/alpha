# TK-1125 verifier: the order short of the extreme (PS-1515, H-508), 23.12.2026

Branch `t3/short-of-extreme-limit` @ `836e8af9b9e84e6a4c773376e9b6f0231cc936d7`. **Verdict: RETURN for one wrong number in the note (the 4 ms line).** The code, the blind gate, D and the word «not told apart» stand: every table I recounted is equal. No new run is needed.

Scope vs owner words: «500 одна лимитка» - one deposit of 500 $, one order, recounted by my own code; «проверь еще с ебаным шагом цены монеты» - fine and coarse steps apart; «запрещено пользоваться пересидкой как взломом системы» - stop and exit as in the base, checked on the tape; «пока продолжай покать перекапывать» - one more row, no change of the frozen book.
Speed first: stored lots, orders and prints only; 8 scripts of 2 - 36 s, two or three processes on srv, no engine, no lock.

## To fix (text only)
**The note: «Filled within 4 ms: 10 lots, +7.5 R (base +12.2)».** This is the table's row «4» = a wait of exactly 4 ms. Within 4 ms, fine step:

| | lots a grid | R | share of all R |
|---|---|---|---|
| base | 184 | +150.7 | 71 % |
| 0.1 % | 194 | +151.8 | 67 % |

Every contract: base 386 lots, +147.7 R; cell 423 lots, +179.5 R. The true line says the opposite of the written one: two thirds of the money come from fills in the first 4 ms after the arrival. The part over 20 ms is right.

Slips, in the same edit:
1. «1.4 % of the 0.1 % lots have no book» is the coarse set; every contract 1.3 %, fine 1.0 %.
2. The base here is 1 000.45 $, not 1 000.70: the walked rows of 1504 are equal to the thin-window ones (5 283 of 5 283), the 0.25 $ is the charge for lots without a book, now taken from cell 1504.
3. The cut to the $ printed beyond our price is given for the fine step only; the protocol asks for every contract too (numbers in item 4).

## 1. The code
- **Price.** `order_price` takes `bo` under zero, rounded to the extreme's side. All 13 244 live orders of 1731 (also 1732 - 1734) equal my own formula with the step of the day before; none is a full step short of X; 249.25 a grid do not move, fine none.
- Three orders a grid stand 0.02 - 0.17 % BEYOND the extreme: DOSUSDT twice, HUSDT once. That day the coin already traded on a finer step than the day before. None was filled. No effect.
- **Post-only.** No live order of 1504, 1731, 1732 arrives with the last print beyond its price. Refused sends 117 -> 255 a grid (fine), equal.
- **Fill.** The first print of the other side beyond our price is the fill in 5 283 of 5 283 (1504) and 5 724 of 5 724 (1731) lots; no unfilled order has such a print. In 1732 two distinct orders fill on a print of the other aggressor with a matching print AT our price in the same ms: the engine's old rule, untouched here.
- **Stop.** A quarter of the blow measured to the extreme, laid off from OUR price; size as in the base. The exit is the first print of our side 4 ms after the level is touched: 718 of 718 distinct stops (1731), 762 of 762 (1732). Other exits never touched the level before.
- **Cell 1504** is byte for byte equal on 4 of 4 grids in fills, orders and lots (my own compare). The 14 556 blows (four grids) are the same in all five cells; 12 164 of 12 164 first sends have the same time, extreme and blow.
- **Nothing else moved:** the engine's diff is this function, the key's reader, its refusal with `bs=f` and the name. `recheck.rs` gets the base cell as a parameter, 1700 stays for the map. Tests cover the protocol's three tapes, long and short, plus a step wider than X.

## 2. The order of events
PS-1515 is stored at 05:20 UTC; code 05:30; engine 05:45 - 05:50; blind tables 05:51:04; blind commit 05:51:46, on GitHub at 05:52:06 at the latest. The walk with the $ began at 05:52:13 (its end less 226 s), the $ tables are of 05:57:25. So the order holds, by 7 seconds. The blind code reads no money column. All blind counts are equal to mine; the gate (25.75 >= 10, 50 >= 31) is right.

## 3. The word
Own pricing, own deposit, own blocks, 4 000 draws, seed 1 (another generator, so bands differ by a few $):

| D, $ | mine | the note |
|---|---|---|
| fine 0.1 | +61.1 [-39..165], 1.17 SE | +61 [-45..165], 1.1 SE |
| fine 0.3 / 0.5 / 1.0 | -96 / -349 / -707 | equal |
| every contract 0.1 | +263.4 [64..445], 2.7 SE | +263 [64..449] |
| coarser steps 0.1 | +243.9 [74..408], 2.9 SE | +244 [80..412] |

By the letter: the fine band holds zero, so «not told apart». Every contract and coarse steps are under the bar of 3.2 SE. Months, kept / new / lost, stops between the levels, Sharpe, the best coin: equal. D over every contract is up in 18 of 27 blocks, the best block gives 39 $.

## 4. The row «two steps and 0.02 % beyond»
Recounted: base 1 333 -> 994, cell 1 596 -> 1 530, D = +536 [319..777].

**It is not a reading of the queue, and it leans to the cell by construction.** A print beyond our price by the other side's market order already means that the whole level, queue included, was eaten; what stays open is only our own size, and that is the cut row: D +105 [-167..347] in the ms of the fill, +255 [18..472] in 100 ms (fine +16 and +60). The two-step row instead drops lots by what the price did AFTER the fill, and the ones it drops are the best: those that never went two steps on before the exit made +2.6 R each in the base (30 lots a grid) and +1.4 R in the cell. On one and the same path the nearer price passes more easily: 53.5 pairs a grid pass for the cell only, and there both earn the same (304 and 308 $); so 304 $ leave the base and stay in the cell. With these episodes taken out of both, D is +338 [170..505] and not +536 (fine +56 [-40..153] and not +103): 198 of the 272 $ it adds are the construction. The other window lengths (0 ms to the exit) and 3 - 4 steps give D from +338 to +556, all with the same lean. **So this row should not make the cell a row of the look on new days.** By the letter only a candidate gets one. If the coordinator still wants to watch it, the ground is the +263 $ (2.7 SE, under the bar), in its own registration, on coarse steps, with the cut row beside it. What the row does show is about the base: on coarse steps 333 $ fall to 69 $ without 44 lots a grid that did not go two steps beyond our price in 100 ms. That is a matter for Test 0.

## 5. The wall figures
Nothing is wrong. Grids 73 / 69 / 67 / 71 s = 280 s, the stamps say 05:45:52 - 05:50:32. Five cells take about the time of one (72 / 69 / 74 / 74 s in thin-window) because the prints are read once: 123 against 51 thread-seconds in the cells on grid 0. The rest is a lighter machine (load 6.0 against 10.8), so «five for one» is true to about 13 %. The walk's 226 s hold at least 158 s of fetching 800 hours from the vendor. The script removes its overlay at the end, so a second walk of these cells would fetch them again.

## CI
GC and Quality are a success on the head SHA. Master `063ac39d3` is inside, the merge is clean, 22 files, no Python, two `# Glue` scripts. The eleven files in git have the md5 of srv.

Not checked: the column of the worst price, the daily-SD bands, the vendor's fetched hours.

RETURN t3/short-of-extreme-limit 836e8af9b9e84e6a4c773376e9b6f0231cc936d7
