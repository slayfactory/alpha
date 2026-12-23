# TK-1125 verifier: t3/tk1125-quiet-state-2 @ c5d4f0f3beacda4e063804065aca7d16d32a25fb (cell S2 = 1952, PS-1524)

23.12.2026. Verdict: LAND. The key does what the page says, every number of the note stands, no number a decision rests on is wrong. By the page's own two marks S2 fails, and the note does not say so in words: exact texts in section 6. Read: the diff against 525804e78dd99246f5fc534123daeb3617d7cb85, the page @ e616219497e22d760c9d3c77ff3aa84cebbdd631, the runs in srv `/data/tk1125/quiet2/`. All counts below are by my own readers from the logs, the tape and the walk; no engine run.

## 1. The key: right
- `engine.rs`: only `how == HOW_STOP` with `bh=2` asks for the turn; every other end stays exit + 4 ms (803 of 803 on grid 0, all 3 212 on the four grids).
- The turn is the cell's own exit MACD (12/104/42, closed bars of 0.25 s, the grid's own offset), rule P from the bar of the fill, no stop. My reader uses only bars closed by the end of the hold, so nothing from after the decision is needed.
- 5 % from the first print after the hold: grid 0, all 4 554 orders of the cell: the reference print is the one I find (4 554 of 4 554). Of 1 165 blows under 60 s after an end 1 162 are the first move of 5 % after it. The other three, and one move with no order after it, are moves of exactly 5 % (0.0104 to 0.00988), which the code reads as 0.04999999999999993. Known from S1 and the same in 1504; a slip.
- The seven tests are the seven of the page. The test's own MACD is written apart from the engine's.

## 2. Byte equality and the holds: right
- 1504 and 1951 against S1's stored run (`fills`, `blow-orders`, `rr-lots`) and 1504 against `thin-window/run-db`: my own md5, four grids, 28 of 28 the same.
- 20 holds drawn from the tape, 5 a grid: 20 of 20 to the millisecond. Then every stopped lot of grid 0: 947 of 947. The cross stood before the stop in 13 of them.

## 3. Blind first: yes; 558 / 119 against 517 / 114: explained
- The blind commit was on GitHub at 13:17:52 UTC (its CI run), the money unit started at 13:17:57, its tables are of 13:21:18. No $ in the blind commit.
- My own laying of S2 over S1's log by one step gives the page's expectation again: 518.5 / 114.5 blows, 341.75 / 84 lots a grid. The engine refuses 558: 509 of the same, 49 more, and takes 9.5 the laying refuses. Of the 49, 38 stand right behind an order S2 took and S1 did not. So the difference is what follows the first step, no error of the code.
- Where the 558 stand: 465 inside the hold after a stop, 56 after it with the 5 % measured anew, 26.5 while a lot of S2 is open, 10 the rest.

## 4. The money: every row stands
| set, coins | 1504 $ | S1 at its drawdown | S2 at its drawdown (size x) | S2 less 1504 | S2 less S1 |
|---|---|---|---|---|---|
| fine, all | 1 000 | 994 | 1 034 (0.874) | +34 [-210 .. +423] | +40 [-74 .. +155] |
| fine, without IRYSUSDT | 926 | 578 | 693 (0.774) | -234 [-345 .. -134] | +115 [+14 .. +221] |
| every, all | 1 333 | 450 | 625 (0.493) | -708 [-1 113 .. -354] | +175 [+65 .. +294] |
| every, without IRYSUSDT | 1 212 | 313 | 472 (0.493) | -740 [-1 137 .. -397] | +160 [+49 .. +280] |

- The size cut is the one of S1's note: drawdown of 1504 over that of the cell, mean of four grids, held fixed in the bands; without the coin the drawdown of 1504 is taken without it too (41.2 $).
- Smaller lots sent through the deposit once more (it frees places): fine 1 085 $, without the coin 694; every contract 755 and 571. The same answer.
- Mark (a): 1.03 with IRYSUSDT, 0.75 without. Over draws of days (size fixed) 0.77 .. 1.40 with it, 0.65 .. 0.82 without: the miss without the coin is no accident of the draw, the pass with it is open.
- Mark (b): worst -6.9 R, 0.5 falls a grid. **It is one fall of one coin**: IRYSUSDT short, 23 October 19:19:31 - 19:28:59. By grid S2 has 16 / 17 / 18 / 17 lots and -5.7 / -1.3 / +4.0 / -6.9 R (grids 0, 250, 500, 750); S1 25 - 26 lots and +15.6 .. +23.7 R; 1504 6 lots and -0.3 .. -0.7 R. The same fall passes or misses the bar by the shift of the bars alone.
- The deepest drawdown of S2 on three grids of four is the night after that fall (23.10 19:55 - 24.10 01:30).
- Refused lots of S1 on the deposit: 66.5, +82.9 R; without IRYSUSDT 40 lots, +40.0 R [+6.7 .. +80.8]. S2 refuses lots that earned on these days.
- Falls, kept / new / lost, held seconds, months, sides, top coins, won, worst lot: equal to the tables. One rounding slip: won 57.0 %, not 57.1, for 1504 on the fine step (927 of 1 625; the table holds 0.5705).

## 5. CI and merge
GC and Quality: success on c5d4f0f3beacda4e063804065aca7d16d32a25fb, read, not rerun. No conflict with the present master. New computing code is Rust, the two scripts are glue. No secret value; the key's file is only named.

## 6. Texts for the note (none stops the landing)
1. Under the table «The page's two marks», add:
   "**By the page S2 fails**: (a) does not hold without IRYSUSDT, (b) does not hold. The 60 s stay and are called a timer. The miss of (a) is every other coin together (0.65 .. 0.82 over draws of days). The miss of (b) is one fall of one coin, IRYSUSDT short, 23 October 19:19 - 19:29: by grid -5.7 / -1.3 / +4.0 / -6.9 R with 16 - 18 lots (S1 +15.6 .. +23.7 R with 25 - 26, 1504 -0.3 .. -0.7 R with 6)."
2. Head, "Rows without a word: not verified, no critic read these numbers." becomes:
   "Rows without a word: verified (`docs/research/reviews/tk1125-verifier-2026-12-23-quiet-state-2.md`), no critic read these numbers."
3. Under the blind table, "The expectation laid S2 over S1's log one step; the engine also takes what follows. No count is far from it." becomes:
   "The expectation laid S2 over S1's log one step (counted again by the verifier: 518.5 / 114.5 blows, 341.75 / 84 lots). The engine refuses 49 blows more a grid, 38 of them right behind an order S1 does not have, and takes 9.5 the laying refuses."
4. Under «The first row», add:
   "Smaller lots sent through the deposit again: fine 1 085 $, without IRYSUSDT 694; every contract 755 and 571."
5. Rows at full size, fine 1504, won: "57.1 %" becomes "57.0 %" (the same slip stands in `quiet-state.md`).

Scope vs owner words: «таймер мне совсем не нравится» and «лучше макди покрути или еще какие такие идеи индикаторные» - the cell is exactly that, our own exit MACD in place of the clock, no new number. «ты куда то не туда свернул. опять взлом системы за счет риска» - met: the rows at 1504's drawdown come first; only the outcome in words is missing (text 1).
Speed first: nine readers of 3 - 115 s, no engine run.
Not checked: days not yet seen; the walk through the book was not walked again (same tool and rule as S1's, there equal); holds of grids 250, 500 and 750 beyond the 15 drawn. srv `/` stood at 15 GB free when I ended, 17 before; my files (removed) were a few MB.

LAND t3/tk1125-quiet-state-2 c5d4f0f3beacda4e063804065aca7d16d32a25fb
