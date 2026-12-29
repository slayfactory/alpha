# TK-1125 verifier: H-635, the brake on the size - LAND with texts

Branch `t3/tk1125-brake` @ 8af5b9f095074e255aeeacc96f72708112f1473a against `origin/master` 49d9c7a52. Seen days only, LYNUSDT out, no engine run.

Scope vs owner words: «меня интересует всегда просадка и риск ревард» -> every row is fall / risk-reward / $; «13% просадка мне не нравится» -> the brake cuts the fall and nothing else is built in; the switch-off line answers «думать над запуском в прод». No page or site change.
Speed first: stored feeds and one small Rust program of mine (srv `/tmp/tk1125-vbr`, deleted), at most 3 threads beside another run; launch rows 38 s, the line 4 s, the gate 86 s; `alpha-look` was not rebuilt (25 min).

Measured here unless a line says otherwise. Mine = my own queue of events (closes, sends, fills in time order: a send can only read what has closed), with the brake written again from the page's words.

## 1. The shared function

- 450 000 random closes on changing deposits, a tenth of them round shares that stand on the marks, a restart from the four stored values at every 20th on average: **0 sizes differ** from the page's words. All nine moves between full, half and a quarter occur (full straight to a quarter 917 times; a quarter to half 4 100, to full in one close 2 411).
- **No look-ahead.** On the real lots the question cannot be seen: 32 | 34 | 20 | 22 lots (four grids) have a close between their send and their fill, and reading at the fill changes no size. So it was made visible:
  - 400 made-up histories with hours from the send to the fill: the branch's `deal` = my queue in 400 of 400; a reading at the fill would differ in 384.
  - The size plan with every send moved 6 h earlier: branch 5 309 | 2 228 | 2 846 | 741 $, mine the same four; a reading at the fill would give 5 298 | 2 223 | 2 974 | 743.
- A close heard one flight later (4 / 8 ms) changes no row.

## 2. The launch row

| fall / R / $ (bad case) | 4 ms, Feb - Jul | 4 ms, Oct - Dec | 8 ms, Feb - Jul | 8 ms, Oct - Dec |
|---|---|---|---|---|
| page | 7.1 / 1.98 / 4 366 (7.3) | 7.1 / 2.15 / 1 372 (7.5) | 10.1 / 1.75 / 2 348 (11.4) | 6.4 / 1.85 / 694 (7.8) |
| mine, the critic's lots (R and bad case not counted) | 7.1 / 4 385 | 7.1 / 1 370 | 10.2 / 2 330 | 6.4 / 692 |
| mine, the counter's lots (`sitefeed 3`, in master) | **7.7** / 1.97 / 4 338 (7.9) | 7.1 / 2.15 / 1 372 (7.5) | 10.1 / 1.75 / 2 347 (11.3) | 6.4 / 1.85 / 694 (7.8) |

- Critic's row to the dollar. The branch's `deal` equals my queue on the same lots in 32 of 32 grid paths.
- One cell moves with the lot table: February - July at 4 ms the fall is 7.7, not 7.1 (33 lots at a quarter, not 20.5). Version 4 is 9.8 there against 10.1. Against the critic's lots 16 stops of grid 0 are priced otherwise (HUSDT, 8 June 21:08 UTC: -14.3 against -5.0 $); against the page's own lots I did not list them. Not a wrong number: another lot table.
- My count drops the lot of the last evening (12 $), which the page keeps: with it 4 350 $.

## 3. The money plan (all profit back, 0.5 % of the book; % of the deposit's peak)

Own brake, own draws (1 600 a cell, 3-day blocks from any day), `sitefeed 3`:

| fall / bad case / $ | 4 ms, Feb - Jul | 4 ms, Oct - Dec | 8 ms, Feb - Jul | 8 ms, Oct - Dec |
|---|---|---|---|---|
| 0.7x | 4.6 / 6.0 / 4 724 | 4.9 / 6.8 / 1 644 | 8.1 / 11.4 / 2 793 | 6.3 / 9.2 / 541 |
| 1x, brake | 5.4 / 5.9 / 5 298 | 5.1 / 6.4 / 2 223 | 7.0 / 8.1 / 2 974 | 5.9 / 7.6 / 743 |
| redraws where 1x with the brake falls less, % | 15 | 20 | 78 | 39 |

- All four cells recounted; they are `plan-sitefeed3.tsv` to the dollar, and `plan.tsv` within the page's 11 $.
- Same redraws for both rows: yes (the seed is the grid and the draw's number, not the plan). The brake is replayed inside each redraw: yes (a fresh state a draw, times moved with the lots).
- Gate on the old lots, the head's own counter: **4 475 / 4.6 | 1 473 / 6.1**, holds.
- The deposit an order is sized from is taken at the fill, not at the send (H-624's counter, not this branch). Taken at the send: at most 1 $ on any row.

## 4. Units, words, readers

Chosen on seen days: said twice. % of 500 $ and % of the peak: kept apart, each table names its own. Tables in git = the srv outputs, byte for byte (7 of 7 compared).

## 5. Nothing moved with the brake off

- `count.rs`, `feed.rs`, `book.rs`, `cap.rs`, `wasm.rs`: no diff. Opening view by the head's counter: **13 894 / 343 / 1.44**, 2 713 lots.
- Version 4: 4 607.77 | 1 476.59 $ on the merged reader (`/tmp/tk1125-site5/v4`, the executor's run, read not rerun).
- GC (ubuntu, windows, one worker) and Quality: success on 8af5b9f09, read by me. Master is an ancestor of the head, so the merge is the tree CI built.

## Texts (none blocks)

1. **`brake.md`, switch-off line, before the launch page uses it.** «One sound robot in 20 is called within 300 lots» holds on the critic's lots (mine: 4.5 %). On the counter's lots now in master it is **13.6 %**: falls stand just over the line (over 7.2 % in 12.6 % of the draws, over 7.5 % in 3.3 %). Add both numbers; a line near 7.5 % is one in 20 there.
2. The line has no end, but it was set for the first 300 lots. Over 1 500 lots it calls a sound robot in 18 % (critic's lots) or 51 % (counter's lots). As lived, on the counter's lots it stops the backtest itself in February - July after lot ~1 359 of 1 483 in all four grids (7 July), and in one grid of four in October - December. Say what replaces it after lot 300.
3. For the programmer: «won» = the lot's closed result with fees above 0; lots and won lots are counted from the robot's start and stored on disk with the four values. The first wording leaves open whether the fall is read before the 20th lot; the later one says from the 20th.
4. The form's row: add that on the counter's lots February - July at 4 ms reads 7.7 / 1.97 / 4 350.
5. The plan: 1x with the brake wins the one-in-20 case, not the usual one: at 4 ms its fall is the larger in 80 - 85 % of the same redraws. February - July at 4 ms (5.9 against 6.0) is a tie.
6. Name the reader for `brake-rows`, `launch-rows`, `lines`: the assembly reader before `sitefeed 3` was merged. The page says it only for the plan's tables.

## Not checked

The a1 - a4 table, random cuts, best stretches, the one-look lines and the detection table (`lines.tsv`, `detect.tsv`), the queue robots; the H-634 tests in the same diff were read, not recounted. `alpha-look assembly --brake` was not rerun on the merged head.

LAND t3/tk1125-brake 8af5b9f095074e255aeeacc96f72708112f1473a
