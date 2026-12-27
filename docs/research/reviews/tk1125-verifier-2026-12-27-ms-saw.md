# TK-1125 verifier, H-613 / H-612 / H-609 and the late stop

`t3/tk1125-ms-saw` @ a9d16455257263e072ed929b4d87904cf6625b2d, pages `ms-saw.md`, `stop-slip.md`, `stood-stop.md`, key `sb=1`.

**Verdict: LAND. With `sb` off the engine is master's to the bit, and every number of the brief but one comes out of my own count to the dollar.** The one is the critic's row the owner was told: 3 307 / 46 leaves out 37 coins; by the landed rule of the line it is 3 437 / 48. Four text repairs and one engine repair before `sb=1` is ever run.

Scope vs owner words: «то есть почему вышли где то в очке вообще» is answered and priced; «а реально че стоп то выше» by the limit at the stop; «просто поищи как бороться с такими пидорасами как сирен» by the risk set with the limit (SIRENUSDT +6 / fall 79 to +83 / 29); «либо где огромный винрейт типа 90%+» honestly by 79 and 83 %, the 89 and 91 % need a faster line.
Speed first: stored lots, walks and the tick store on two threads, 1.5 and 5 min; the engine's check 8 s; no engine run, no lock.

## The row the owner was told

Risk set, limit at the stop, the still line beside, its stops by the limit too. $ / fall, bands of the difference to live by 3-day blocks.

| | February - July | less live, 95 % | October - 18 December | less live, 95 % |
|---|---|---|---|---|
| the page (the critic) | 3 307 / 46 | +1 166 [841; 1 497] | 1 284 / 29 | +330 [115; 571] |
| mine, coins with minute bars alone | 3 321 / 46 | +1 180 [783; 1 576] | 1 284 / 29 | +330 [63; 624] |
| **mine, the line as it landed, every coin** | **3 437 / 48** | +1 296 [906; 1 700] | **1 284 / 29** | +330 [63; 624] |
| the same, lots of 1 February out | 3 407 / 48 | +1 265 [859; 1 676] | the same | |

- The critic's line has no coin without minute bars. The landed page (`long-line.md`) reads those from the tick store. So the owner heard 130 $ too little and 2 $ of fall too little.
- The other 14 $ are most likely the edge of the critic's window (not looked into); mine gives the landed page's rows of the line to the dollar.
- **The critic's bands are 90 %, the page's own are 95 %**, side by side and not said. At 95 % the row still beats live on both ranges.

## Text repairs

1. The row above: name which coins the line holds and give 3 437 / 48; the card quotes the same 3 307 / 46.
2. `stop-slip.md`: the critic's bands are 5 - 95 %. Say so, or put the 95 % ones.
3. **The late stop, lots without a known book.** The page says they are charged kinder in the last bullet under the table, with no number. It is 45 of the 129 moved grid lots on February - July and 7 of 156 on October - December; on the fine step of February - July 2 of 3 a grid. With the charge every stored lot of that kind pays:

| live | page | with the charge |
|---|---|---|
| fine step, February - July | 2 141 → 2 137 | 2 141 → 2 133 |
| every contract, February - July | 5 026 / 123 → 4 976 / 121 | 5 026 / 123 → 4 951 / 125 |
| every contract, October - December | 1 262 → 1 217 | 1 262 → 1 211 |
| fine step, October - December | 954 → 955 | the same |

   The loss of selling at once is then 75 $ on February - July, not 50. The reading does not turn.
4. `macd_ref.rs` sets `sb` and never reads it: the print-by-print copy gives the old stop with the key on. Say it there, or teach it. The random test never turns the key on.

## Before `sb=1` is run

**The exit is stamped before the order arrives.** The stop is sent at fill + 4 and arrives at + 8, but the lot's exit is the last print of our side at or before that. On all 285 moved grid lots of both ranges that print is earlier than the arrival. The key's line says so; `stood-stop.md` does not. In a run it would mean: `book walk` prices the sale in a book up to 8 ms too early, the deposit is freed and the rung armed again before the sale. The price itself is not too kind: 40 and 4 $ a grid below the book's at + 8. Stamp the exit with the arrival first. Nothing stored is touched: the key is off and no range was run with it.

## 1. The engine

- **Off = master.** 400 000 random walks through master's and the branch's `walk.rs`, both sides, with and without aggressor flags, delay, grace window and part fills: equal bit for bit, 50 691 of them stops. In the race with the colour the new branch gives `None` first; the random test against the old print-by-print copy is green in CI. The key is not printed when it is off, so stored names stay.
- **On.** 27 828 walks with the price beyond the stop at the arming: all fired then, at the print my own rule names. 372 172 with nothing standing: the stored walk. Prints after the arrival changed at will: same exit, no look-ahead.
- **Speed.** Off: one test a walk, 0 - 18 ns of 280, nothing a print, no allocation. On: two binary searches a walk.
- `sb` is refused with `rx` and without a stop. The memo's key holds it.

## 2 - 4. My count against the pages

$ / fall, fine step, mean of four grids. Where one number stands, mine and the page's are the same after rounding.

| | February - July | October - 18 December |
|---|---|---|
| live | 2 141.2 / 68.1 | 954.2 / 52.4 |
| live, the market at the news | 2 137.3 / 67.2 | 954.5 / 52.4 |
| every contract, live → the market at the news | 5 025.9 → 4 975.9 | 1 261.8 → 1 217.5 |
| risk set; with the limit | 2 011.8 / 53.0; 2 053.6 / 50.2 | 904.9 / 25.0; 958.9 / 22.3 |
| live with the limit | 2 196.2 / 60.6 | 1 037.4 / 53.4 |
| the limit less live, 95 % | +55 [-31; 145] | +83 [43; 126] |
| risk set with the limit at 1.36 times the size | 2 787 / 68 (page 2 784) | 1 293 / 30 (page 1 289) |
| edge, 4+ turns, at + 4; + 8 | 2 664 / 53; 2 523 / 54 | 1 014 / 45; 909 / 45 |
| edge at + 8 less live, 95 % | +382 [158; 614] | -45 [-172; 85] |
| half way, all, at + 4; + 8 | 2 923 / 31; 2 324 / 46 | 950 / 41; 675 / 41 |
| half way, 20+ turns, 10 ms, at + 8 | 922 / 38, won 79 % | 559 / 31, won 83 % |

- **The late stop:** the standing lots are the page's to the lot (404 and 281 grid lots; its list has BABYUSDT's four more). Those already gone at + 8 walk back to the stored net exactly, 12 without a book aside.
- **The near parts:** all 9 part rows on 3 bases agree. Each earns more than its base on February - July and less on October - December: none beats it on both.
- **The control:** own 200 draws agree, with the donor sticks of every contract as on the page and with the fine step's alone. On February - July the share of won is inside or under the drawn band in all 9 rows (8 of 9 with the fine step's donors) and the $ are above it in all 9. On October - December the $ are inside the band for live.
- Not recounted: the split of the slip, the eight marks, the resting stop, the spread rule, the clean stick, the 840 cells, every number marked as the critic's but the row above.

## 5. The critic's thirteen texts

All done: 1 the take at + 8, the + 4 row beside · 2 October - December «not shown», with both bands · 3 3 045 is one path, 2 700 and 2 559 beside · 4 the 8 ms line by live's own lots · 5 what a price without memory does · 6 half way: 42 and 47 % of the touches in ms 4 - 7, -279 $ · 7 the high share at + 8 with win, loss and the share needed · 8 drawn labels 77 against 89 %, no cell over 80 % on both · 9 February - July pays by the fall alone, 2 112 $ asked the hard way · 10 1.12 and 1.17 times with their bands · 11 the calibration is of the price, not the moment; A2ZUSDT 24 of 55 $ · 12 the size beside «at live's fall» and the row at one size · 13 the card.

## 6. Diff, gate, merge

- GC and Quality are green on a9d164552. The branch holds master 00d687f7d, the merge is clean. `kb.py check`: 0 errors. No Python.
- **Other readers' numbers did not move:** the branch's binary gives `fast-turn` on October - December 23 of 23 tables byte for byte. `riskset/money.rs` is the old take with a price and a share as arguments; the rest of the change there is new functions.
- Closed days, by reading the code: the tape is read only around the lots of 1 February - 31 July and 1 October - 18 December.
- Own code and outputs: `kb/task/TK-1125/ms-saw-verify/`.

LAND t3/tk1125-ms-saw a9d16455257263e072ed929b4d87904cf6625b2d
