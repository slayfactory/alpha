# TK-1125 verifier, H-606: the price step the exchange changed

`t3/tk1125-step-change` @ c153d4fd9af0b61f7413bd841f933677abd46dc1, page `kb/task/TK-1125/step-change.md`, reader `looks/src/stepchange/`.

**Verdict: RETURN, for the merge and texts. The numbers are right:** K, the evening-before row, the memory alone, the carried-over row and the 23 and 3 exits all come out of my own count. The eleven texts are in. Nothing says the list is changed.

Scope vs owner words: «проверь не менялся ли он внутри наших монет или у тех кого отсеяли» is answered both ways (coins that left, coins that came in by a finer step); «в общем держим правило шага цены не двигаем верно?» is answered by «the coin list is not changed», but his question itself is not on the page.
Speed first: stored lots and the tick store, 16 s on two threads; no engine, no lock.

## To repair

1. **It does not merge with master d8be84288.** One conflict, `looks/src/main.rs`, the arms of `main`: master has `Cmd::December(a)`, this branch `Cmd::StepChange(a)` in the same place. Keep both lines; the card and the rest merge by themselves. The new head needs GC and Quality.
2. **326 $ is 324.** The reader's own exact table says 2 562.9 against 2 239.3 = 323.6, and 217.4 on October - December; mine the same. The page calls that row «rounded» and leads with the critic's 326. Lead with 324 and 217, on the page and in the card. The card also says «above live at live's fall»: it is live made larger to K's fall.
3. **The carried-over K stands on one coin.** Without IRYSUSDT's memory of February it is 1 062 $ / fall 47: +108 to live, under K's own +120, and 60 $ under the step in force at an equal fall. So «1 108 at a fall of 43» and «92 $ over» are IRYSUSDT's 16 lots. Say it beside both. The «+75» there has no base named: it is against the step in force, with the coin out of both books.
4. **The owner's second question** goes into the owner line, with one plain line under it: the rule stays as it is; K is a measurement beside it.
5. **Two bands for one number:** the memory's +59 has [-82 .. 193] in the text and [-92 .. 214] in the table (mine [-89 .. 192]). Keep one.
6. **«That K adds», by coin,** are lots before the deposit: ESPORTSUSDT 28 and SIRENUSDT 20; on the deposit 25 and 19.

## My count against the page

Own charge from cell 1504, own deposit and fall, the engine's day steps, the moment of each change by my own split of the prints. $ / fall / trades, mean of four grids; bands by 3-day blocks, 10 000 draws.

| | mine | page |
|---|---|---|
| February - July: live as stored | 2 141.2 / 68.1 / 1 119.75 | 2 141 / 68 / 1 119.75 |
| K | 2 562.9 / 71.2 / 1 304.50, **+421.7** [175 .. 713] | 2 563 / 71 / 1 304.50, +422 [167 .. 722] |
| K, all known the evening before | 2 519.8 / 67.2, **+378.6** [113 .. 685] | +379 [98 .. 708] |
| October - December: live as stored | 954.2 / 52.4 / 406.25 | 954 / 52 / 406.25 |
| K | 1 073.7 / 47.0 / 471.75, **+119.5** [35 .. 220] | 1 074 / 47 / 471.75, +120 [26 .. 243] |
| K, all known the evening before | 1 058.9 / 47.0, **+104.7** [13 .. 210] | +105 [10 .. 213] |
| the step in force, then the memory alone | +60.0, then **+59.5** [-89 .. 192] | +60, +59 |
| K with the first range's coarsenings | **1 107.5 / 42.9**, +153.3 [28 .. 307]; over the step in force at that fall 84 | 1 108 / 43, +153 [32 .. 311]; 92 |
| coins / changed / changes; finer / coarser | 573 / 169 / 183; 159 / 24 and 526 / 54 / 54; 51 / 3 | the same |
| out of the list by the exchange | **23** (22 coins) and **3** | 23 and 3 |

- The same coins and dates; the moments agree to seconds but for SIRENUSDT, VELVETUSDT and QUSDT (1 - 3 minutes), and no lot stands between.
- Without the top one / two / three / four coins: +300 / +237 / +180 / +137, as on the page; without April +216; without both coins of October - December 0.
- The memory's length: +56 / +236 / +364 / +437 for 7 / 30 / 60 / 90 days, +22 / +108 / +120 / +120; the table by days since the coarsening is equal row by row.
- Ending at the first return by price: +258 and 81.5 lots after it (page +248 and 78.5; the day of the return is read a little differently). In the list by a finer step: 246.75 lots, 29 coins, 0.35 R, 435 $ (247.8, 430 $), and 32 lots, 4 coins, 90 $.

So the critic's numbers on the page, which came from Python on srv, now have a count in Rust behind them: `kb/task/TK-1125/step-change-verify/kk.rs`. Not recounted: 300 draws of random coins, the thirds by range and turnover, 19 - 25 December.

## The eleven texts

1 K first, then the rule's reading and «partly seen before» - in. 2 evening-before row, the step read at the send - in. 3 +60 and +59 - in. 4 without two, three, four coins - in. 5 AGTUSDT 64.5 of 74.5, what the clause asks - in. 6 the 49 $ on 4.5 $ of fall - in. 7 April 49 % - in. 8 finer step by lots - in. 9 no stand-in for range or turnover - in. 10 «out» against what K adds, 22 coins - in (point 6 above). 11 nine coins counted, the memory's length - in.
The rules above the results are as pushed before the numbers.

## The diff

Its own files only: `looks/src/stepchange/`, four lines of `looks/src/main.rs`, the page, tables, the card; no shared code touched, so no other reader's number can move. GC and Quality green on the head. No Python. Five tests: the blip, the settlement day, a mixed day, K's memory over coarsenings in a row, the moment both ways. K asks only for changes stamped at or before the blow.
One thing to know: the bars of 31 January and 30 September are opened for the day-before range of the first day's lots; no lot and no result of a closed day is read.

RETURN t3/tk1125-step-change c153d4fd9af0b61f7413bd841f933677abd46dc1

## Second look, the delta @ 036c12104fcdf76a467c8c191071d27cbbcb4a5c

**Verdict: LAND.** Only what changed since c153d4fd9 was read.

Scope vs owner words: «в общем держим правило шага цены не двигаем верно?» is now in the owner line and answered in the next one: yes, the 0.01 % rule stays, K is a measurement beside it.
Speed first: git and the page only, nothing run on srv.

- **Merge:** master d8be84288 is inside the head, so it lands without a conflict. `looks/src/main.rs` differs from master by this branch's four lines alone; `Cmd::December` and `Cmd::StepChange` both stand. Against master no file is deleted and no line removed.
- **The reader and its tables** are byte for byte those of c153d4fd9, so the numbers checked above hold. GC and Quality green on this head.
- **The texts:** 324 and 217 $ on the page and in the card, with «live made larger to K's fall»; the carried-over K on IRYSUSDT (1 062 / 47, +108, 60 $ under the step in force) in all three places of the page and in the card; the base of +75 named; one band for +59; lots before the deposit against 25 and 19 on it.
- `kb.py check`: 0 errors. The list is not changed, K into the spec is not decided: both said.

LAND t3/tk1125-step-change 036c12104fcdf76a467c8c191071d27cbbcb4a5c
