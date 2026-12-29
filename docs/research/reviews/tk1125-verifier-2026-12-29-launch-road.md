# TK-1125 verifier: the launch page at the measured road (4 ms) - LAND with texts

Branch `t3/tk1125-launch-road` @ 89417b66f1c6eae530761f3e8f7d07daa37f0f94. Read: its own diff against `origin/t3/tk1125-three-tops` @ 9c4dbb17b (`launch.md`, one card bullet). The commits under it are another verifier's; a landing of this branch carries them, so **it lands after the LAND of `t3/tk1125-three-tops`**. Step (b) at 4 ms and the page's meaning are the critic's.

Scope vs owner words: «все будем думать над запуском в прод» -> one page, no run, no order; «ну давай сдеаем задержку 3 мс» -> the 3 ms row stands beside 4 ms, marked under check; «меня интересует всегда просадка и риск ревард» -> every road and guard row is fall / risk-reward / $. No more than asked.
Speed first: n/a - the page runs nothing; mine: reading, plus one look at stored lots on srv (seconds, read only).

## 1. The numbers: hold, but one

Compared cell by cell with the named source: the table of roads (7 rows, both ranges) and its 30-day arithmetic, the road's legs, 1 - 28 December, the unseen days, the guard table, §3's counts, §4's rows and totals, the calls table, the half-filled robot, steps (b). All equal, on the right road, range, brake and size.

- **Wrong: «at 20 $ the worst lot above is about 6 $».** It takes the 155 $ lot for a 500 $ one. No lot of version 4 is that large: the stop is at least 1.25 %, so the largest is 385 $ (cell 7101, grid 0, 3 502 | 1 482 lots, srv). 155 x 20 / 385 = **8 $ at least**. The conclusion (no guard needed at step (b), 100 $ on the account) stands. Text 1.

## 2. The guard table: as counted

All cells are `delay-tail.md`'s 4 ms tables («Silent robot (4 ms lots ...)», «Far stop at the exchange»), with the brake; the 7 ms figure (37.8 | 16.0) is named as such. Two things the page does not say:
- The watcher's row is the «1 s silence» row read as a watcher. No watcher was counted: not its own road, not a false alarm on a sound robot. Text 2.
- Steps (c) and (d) demand a far stop, and the plan row does not hold its cost (3 - 14 % of the $). Text 3.

## 3. The switch-off line at 4 ms: read right, the conclusion half shown

- `brake/road-called.tsv`, 300 lots, fall alone: sound 0.0, half fakes 2.6 (2.6 | 1.9). Equal.
- «The fall line almost never calls a half-filled robot»: shown.
- «The live count (b) is what sees missing fills»: **not in these tables, and at 4 ms not counted** (the page says so itself lower down). It is counted at 6 ms (96 of 100 half fakes fail). What the tables do show at 4 ms is the won line, kept in the log: half fakes 28.9 % (19.7 | 67.3), sound 0.2 %. Text 4.
- «At 6 ms October - December it is called at lot 163»: that is the **won** part. The fall of that path is 7.9 - 8.1 %, under 8.6, so the fall alone never calls it (`road-path.tsv`). Text 4.
- The old page's «the count goes on at every later size» is lost for step (d). With a fall line that is blind to missing fills, nothing would see them there. Text 5.

## 4. Code pointers and modules

Every named file and line opened on this tree: all name the right function, and the line counts are equal. `src/` and `looks/` differ from master only by the brake-cell key of `three-tops`.

- `spec 9.5` does not exist in v10: it is **9A**. Text 6.
- M3 names no code of the colour rule itself (cross, then the first weaker bar): `E:macd.rs:762` and `:890`. Text 7.
- **The order is true for M2, M3, M5, M7** (each can be tested on the engine's stored files). Two waits are missing: M4 needs M2 (step for the price, listed for the 1 s) and the refusals (M7 or the list); M8 needs M5 (it compares sizes). Text 8.
- **In no module:** the loop itself (one order of prints and clock events over all coins, the books of orders and lots, warm-up); spec 7.2 (one lot a price, at most 10 a side); spec 15 (the launch rule). Text 9.
- **An exit without a book cannot be exact:** 11.4 charges it from the gaps of cell 1504 over the whole range, which the simulator does not have (47 | 4 lots, 180 | 20 $). It is not among the named differences. Text 10.

## 5. What the cut lost

| lost | stands elsewhere | |
|---|---|---|
| **a coin with no D-1: «not traded, or gets a rule»**, now «takes its own day» | only in the verifier's record of 28.12 | the page now tells the robot to do what only the backtest can: at the day's start its prints do not exist. Text 11 |
| no futures documentation of raw `@trade` was found: the robot's one stream is undocumented | the record of 28.12 | Text 12 |
| the top leverage of our small coins is not known (brackets by contract) | the record of 28.12 | Text 13 |
| `В-378`: «у меня нет авс», «я заблокирован там» beside the ask for an AWS machine | the card | he decides on §6. Text 14 |
| what a ratio ban does (10 in 24 h: 2 h; 10 symbols: the account; 50 contracts open: reduce-only) | the exchange's page, linked | not needed at 15 of 156 |
| the 0.575 and 0.495 lines, how the line was drawn, the ratio table | `brake/road-*.tsv`, records of 29.12 | nothing lost |

## 6. Gate

CI on 89417b66f: GC (52586908760) and Quality (52586908460) completed with success, read by me. `python tools/kb.py check`: 0 errors, 5 old warnings of `PLAN.md`.

## Texts (exact; 1, 4, 5, 8 - 11 first)

1. Guard, «By step». Old: «at 20 $ the worst lot above is about 6 $ (arithmetic)». New: «at 20 $ the worst lot above is 8 $ or more (155 $ on a lot of at most 385 $; arithmetic)».
2. Guard table, the watcher's row. Old: «sells after 1 s of silence». New: «sells after 1 s of silence (the row of 1 s above; its own road and a false alarm are not counted)».
3. Guard, the end of «By step». Old: «and none is chosen here.» New: «and none is chosen here. The plan row does not hold this cost: 7 \| 3 % of the $ at 3 distances.»
4. §5, first bullet. Old: «the live count (b) is what sees missing fills.** On the stored 4 ms path of either range the line calls no grid (`brake/road-path.tsv`); at 6 ms October - December it is called at lot 163, and by range a sound robot within 300 lots 3.0 | 25.3 % (two-part form).» New: «missing fills are for the live count (b), counted at 6 ms only.** In the log the won line sees them at 4 ms in 28.9 % of histories within 300 lots (19.7 | 67.3 by range), a sound robot in 0.2 %. On the stored 4 ms path neither part calls a grid (`brake/road-path.tsv`). At 6 ms October - December the won part calls at lot 163, the fall alone never (8.1 % at most); within 300 lots a sound robot is called in 3.0 | 25.3 % by both parts, 2.4 | 0.4 % by the fall alone.»
5. Steps, (d), «goes on». Old: «while the line is not crossed; watcher and far stop». New: «while the line is not crossed; the last 30 promised fast won lots at 19 or more; watcher and far stop».
6. The first step. Old: «(spec 6, 7, 9.4, 9.5, 10.2, 11.4)». New: «(spec 6, 7, 9.4, 9A, 10.2, 11.4)».
7. M3, reuses. Old: «`E:macd.rs:92` `WARM_MULT`». New: «`E:macd.rs:92` `WARM_MULT`, `:762` (the cross), `:890` (the first weaker bar)».
8. Order. Old: «M4 waits for M3 (order life) and M1;». New: «M4 waits for M2 (step, listed), M3 (order life) and the refusals (M7, or the engine's list);». Old: «runs last, after M4, M6 and M7.» New: «runs last, after M4, M5, M6 and M7.»
9. After «Order», a new line: «**In no module yet:** the loop that joins them (prints and clock events of all coins in one order, the books of open orders and lots, the warm-up), one lot a price and at most 10 a side (spec 7.2), the launch rule (spec 15). The loop and 7.2 go to one executor after M6; spec 15 is not needed for the comparison.»
10. Named allowed differences, after (7). Old: «and off-grid prices (R2). Anything else». New: «and off-grid prices (R2); (8) an exit without a book is charged from the gaps of the whole range (spec 11.4): compare its ms and coins, not its price. Anything else».
11. §2, price step. Old: «once a day over D-1; a coin with no D-1 takes its own day». New: «once a day over D-1. A coin with no D-1: the backtest takes that same day, a look at later data; the robot does not trade it that day, or gets a rule (not decided)».
12. §2, live trades. Old: «take the probe's». New: «take the probe's. No futures documentation of raw `@trade` was found».
13. §3, leverage. Old: «at 1 000 $ positions twice that». New: «at 1 000 $ positions twice that. The top leverage of our small coins is not known (brackets by contract)».
14. §6, the machine. Old: «the robot's machine in AWS Tokyo». New: «the robot's machine in AWS Tokyo (`В-378`: «я заблокирован там»; the timing of 29.12 ran on one there; whether the robot may live on it is his word)».

None blocks: no road, $, fall or code line that a writer would build on is wrong; 9.5 -> 9A is found at once, and text 11 is caught by the page's own difference (5). They go in before the modules are handed out.

## Not checked

The rows of 2 and 3 ms beyond their copy (the other verifier's). The «critic's model» behind the plan row. Which lot loses the 155 $ (the bound of 385 $ does not need it). Links to the exchange's pages were not opened.

# Second part: the page with both records' texts @ d3ac0f2d052e76f63484674c1c8b859c172c803e - LAND with texts

Diff since 89417b66f: `kb/task/` and `docs/research/reviews/` only. The merge b6b723247 is the plain merge of `e4b41fd5f` (tree equal to git's own, nothing added by hand); against `e4b41fd5f` the branch holds six files, none outside those two folders. It still lands after the LAND of `t3/tk1125-three-tops`.

Scope vs owner words: «все будем думать над запуском в прод» -> the page now says what the first 20 $ order needs and what waits; «меня интересует всегда просадка и риск ревард» -> every refusal and guard stands as fall / risk-reward / $.
Speed first: n/a - a text diff; the critic's own prints on srv were read, nothing was run.

## 1. The 25 texts: all in

- Mine 1 - 14: all in. 4 was rightly changed («counted at 4 ms by the critic», not «at 6 ms only»); 5 became 25 of 40; 9 became module M9 and spec 15 in M5; 3 and the critic's T9 are one sentence with both facts (7 \| 3 % and 3 720 \| 1 130 $).
- The critic's T1 - T11: all in. Where both of us touched a line both facts stand: the drill's loss is «8 $ or more» (mine) in place of «up to about 6 $» (the critic took it from the old page).
- **Half applied: one.** The drill's row (a2) still asks for the far stop and the watcher, and «all as written» to go on to (b), while the paragraph below moves both to before (c). Text 16.

## 2. The critic's figures: equal, but the pair is not in its tsv

- In the tsv and equal: 25 of 40 (8.7 \| 0.9 stopped, 5.0 \| 4.6 pass), and the line over 180 days (0.0 \| 1.1, 1.2 \| 0.4, 6.6 \| 13.3, lot 109 \| 98, -50 \| -55, 2 371 \| 1 499 against 4 387 \| 3 213).
- **Not in the tsv:** the pair of step (b), the days, the $ at 20 $, the rows of the first ms, the jump, the fall one time in twenty (7.4 | 8.2). I read them in the critic's prints on srv (`/dev/shm/tk1125-critic-road/`, memory, gone at a reboot). Equal to the page:

| print | February - July | October - December |
|---|---|---|
| pair 14 of 20 and 20 of 30, stopped: sound / 5 000 $ ahead / the same with 3 ms for the order | 0.0 / 8.2 / 16.1 | 0.0 / 3.8 / 14.7 |
| pair, passed: half of the fast / half of the fast won / half of the first ms / all of it | 1.1 / 37.9 / 4.6 / 0.0 | 1.5 / 51.0 / 3.4 / 0.0 |
| pair, days at 50 / 90 / most | 10.9 / 20.9 / 32.4 | 8.0 / 18.4 / 20.8 |
| 40 fast won, days | 13.3 / 26.2 / 36.6 | 18.0 / 29.6 / 32.5 |
| 20 $ flat: worst lot / largest fall / 14 days mean | -1.25 / 4.09 / 27.7 | -1.35 / 4.22 / 18.5 |
| first ms refused, lost | 7.6 / 1.97 / 3 443 | 5.0 / 2.14 / 708 |
| first ms refused, waits | 7.3 / 1.97 / 4 002 | 7.6 / 2.28 / 1 208 |

- The pair stops more than its two counts add up to in the tsv (8.2 against 3.0 + 1.4). Not an error: the pair is started on every day, the single counts at every lot. So the 9 \| 1 of step (c) and the 8 \| 4 of step (b) are not on one scale. Text 19.
- The $ at 20 $ are of lots with the full exits; at (b) the lot leaves by market, without the take and the 100 ms limit. Text 18.

## 3. The executor's two moves

- **The far stop and the watcher before (c): right.** The critic contradicts itself here (T5 puts both into the drill, T10 says neither is needed before (c)); the move follows T10. No step is left without its guard: (b) needs none by the page's rule, (c) and (d) ask for both, and the cases run before (c). Only the row must say it (text 16).
- **(d) with 25 of 40: no contradiction.** The bar is the critic's, a sound robot is stopped in 0.0 of 100 counts, and the page says that the rolling form is not counted. But the cell «stops» of (d) does not say what happens under 25. Text 17.

## 4. The five lines, the modules, the first order

- Lines 1, 2, 3 and 5 agree with the body (620 \| 430 $ = 3 720 x 30 / 181 \| 1 130 x 30 / 79). Line 2 is silent on the 0.86 of October - December, which the body has. Text 20.
- **Line 4 and «What the first real order needs» are shorter than the module table.** Both name M1 - M4; the table marks «before (b)» also M9 (the loop), the stop and colour exits of M6, the fills of M7 and the sends and fills of M8. By the short list a lot is opened with no loop and no exit. The live `@trade` feed (§2: the collector has the wrong stream) and the start's history are in neither. Text 15.
- Every part of the spec has a module now: 7.2 and the warm-up in M9, 13 - 15 in M5, 16 a parameter of M7.
- Enough to send and close a 20 $ order: with text 15, yes. One gap is left between a dead robot and its restart: up to 16 resting orders can fill with nobody to close them. The loss is held by the 100 $ of the account; `countdownCancelAll` (§3) closes the gap for one call. In text 15.
- M8 compares what the loop writes, so it runs after M9, not only after M4 - M7. Text 21.

## 5. Gate

CI on d3ac0f2d0: GC (52590255049) and Quality (52590254830) completed with success, read by me. `python tools/kb.py check`: 0 errors, the same 5 old warnings.

## Texts (exact; 15 - 17 first)

15. `launch.md:9`. Old: «needs the core's M1 - M4, signed orders,». New: «needs the core's M1 - M4 and M9, the market exits of M6, the fills of M7 and M8, the live `@trade` feed, signed orders,». `:179`. Old: «**What the first real order needs:** M1 - M4, signed orders, the account stream, cancel-all and close-all at a restart,». New: «**What the first real order needs:** M1 - M4, M9 (the loop), the stop and colour exits of M6, the fills of M7, the sends and fills of M8, the live `@trade` feed and the start's history, signed orders, the account stream, `countdownCancelAll` (a dead robot's resting orders), cancel-all and close-all at a restart,».
16. (a2). Old: «a far stop set, moved and cancelled; the robot killed with a lot open and started again, the watcher closes it; own lots». New: «the robot killed with a lot open and started again, close-all closes it; own lots»; and after «made-up messages to the core»: «. **Before (c), the same drill:** a far stop set, moved and cancelled; the robot killed again, the watcher closes the lot».
17. (d), «stops». Old: «| the switch-off line |» at the end of the row (d). New: «| the switch-off line; under 25: the size does not grow until the cause is found |».
18. (b), size. Old: «stored 4 ms lots at 20 $: worst lot». New: «stored 4 ms lots at 20 $ (with the take and the 100 ms limit; by market alone not counted): worst lot».
19. (c). Old: «(of 100: 9 \| 1 stopped behind 5 000 $,». New: «(of 100, started at every lot, while (b) is started on every day: 9 \| 1 stopped behind 5 000 $,».
20. `launch.md:7`. Old: «with the far stop of steps (c) and (d) about 620 | 430.» New: «with the far stop of steps (c) and (d) about 620 | 430; October - December not yet cut for the choice made on it (about 0.86, model).»
21. Order. Old: «and runs last, after M4, M5, M6 and M7.» New: «and runs last, after M9; for step (a) without M5.»

None blocks: no number is wrong, and both rules that read two ways are settled by the page itself (the paragraph under the steps, the module table).

## Not checked

The critic's draws were read, not drawn again. The 0.86 (the three-tops records). What M9 costs to write.
