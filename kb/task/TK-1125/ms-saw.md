# TK-1125 H-613 / H-612: the saw in milliseconds

Owner: «причем здесь час? вот внутри наших сделок как будто напил какой-то» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «где купить в конце палки так чтобы ебало себе не сломать если что» · «либо где огромный винрейт типа 90%+»

Inside a stick the prints jump between two edges: one side sweeps an emptied book and the quotes come back. Stored lots of live (cell 3404, one clock, 4 ms), the tick store read only around our sends, no engine run. Backtest, not live fills. $ and %, hours GMT+4.

## What came out (27.12; repaired after the critic: every take stands at fill + 8 ms)

**The take at the saw's own edge pays on February - July; on October - December it is not shown.** On a sawed stick (4+ turns) a limit for the whole lot at the lowest print back known at the send (a long: the highest), standing from fill + 8 ms as live's own exit does: **2 523 $ / fall 54** against live's 2 141 / 68, and 909 / 45 against 954 / 52 on 1 October - 18 December. Scaled to live's fall: 3 045 and 1 051 $. The row was named before the numbers. The best variant of the whole study is not a take: the limit at the stop on the risk set, `stop-slip.md`.

**Why.** After the fill the price comes back to the near edge of the saw; live leaves at the MACD colour, later, and often gives the move back.

**The caveat:** how much the take earns depends on our ms. Raw, fine step, mean of four grids, $ / largest fall:

| take stands at fill + | live | 4 ms (a faster line) | **8 ms** | 9 | 10 | 16 |
|---|---|---|---|---|---|---|
| edge, 4+ turns, Feb - Jul | 2 141 / 68 | 2 664 / 53 | **2 523 / 54** | 2 514 / 63 | 2 511 / 67 | 2 421 / 67 |
| edge, Oct - Dec | 954 / 52 | 1 014 / 45 | **909 / 45** | 866 / 45 | 866 / 45 | 847 / 45 |
| half way, all lots, Feb - Jul | 2 141 / 68 | 2 923 / 31 | **2 324 / 46** | 2 259 / 46 | 2 128 / 52 | 1 998 / 52 |
| half way, all lots, Oct - Dec | 954 / 52 | 950 / 41 | **675 / 41** | 665 / 41 | 640 / 41 | 528 / 41 |

**Edge at + 8 less live:**

| | Feb - Jul | Oct - Dec |
|---|---|---|
| as is, 3-day blocks; coins | +382 [151; 613]; [85; 709] | **-45 [-171; 88]** |
| at live's fall | +904 [605; 1 199]; [549; 1 315] | +97 [-40; 248] |
| without its 3 best coins, as is | +169 [-18; 353] | -80 [-177; 11] |

- **3 045 at live's fall is one path**: at fill + 9 it is 2 700, at + 10 2 559 (the same $, a fall of 67).
- Feb - Jul ahead of live in all six months; Oct +17, Nov -53, Dec -9 $. Long and short: new 1 057 / 55 against 945 / 76 and 1 467 / 45 against 1 197 / 57; seen 501 / 37 against 525 / 33 and 408 / 38 against 429 / 68.
- Every contract: new 5 507 / 105 against 5 026 / 123; seen 1 134 / 148 against 1 262 / 143 (below).
- **Does the price really come back?** At + 8 the edge is touched before the exit in 38 and 36 % of sawed lots, half way in 62 and 62 % of all lots. A price with no memory of the extreme would touch the edge before the stop in 34 and 33 %, half way in 49 and 50 % (critic).
- **Half way** (all lots): 42 and 47 % of its touches after the fill are in ms 4 - 7 (critic); at + 8 it is -279 $ [-537; -33] below live on October - December.
- **The 8 ms line, by live's own 8 ms lots** (critic's count, not recounted here; the take stands at fill + 16): edge, 4+ turns, 1 808 / 84 against live's 1 411 / 82 (Feb - Jul) and 487 / 54 against 528 / 52 (Oct - Dec).
- A fill model: the other side's takers a full step beyond the price, no more coins than printed; no engine run, no queue, no post-only reject.

### The high share of won, at fill + 8

Half way, the whole lot; the rest of live's rules as they are. Feb - Jul, then Oct - Dec. «Needed» = the share of won at which wins and losses cancel.

| lots, order's life | trades | won % | needed % | $ / fall | win / loss $ | worst $ | losing sticks in a row | $ without 3 best coins |
|---|---|---|---|---|---|---|---|---|
| all, live's | 1 127, 411 | 71, 70 | 50, 54 | 2 324 / 46, 675 / 41 | 4.9 / 5.0, 4.7 / 5.6 | -24, -17 | 7, 4 | 1 886, 401 |
| all, 250 ms | 758, 249 | 76, 78 | 49, 53 | 2 132 / 46, 686 / 28 | 5.3 / 5.0, 5.1 / 5.8 | -24, -17 | 5, 3 | 1 752, 431 |
| all, 50 ms | 674, 223 | 77, 78 | 47, 53 | 2 067 / 46, 637 / 28 | 5.5 / 4.8, 5.3 / 6.0 | -24, -17 | 5, 3 | 1 688, 403 |
| 20+ turns, 50 ms | 367, 184 | 78, 80 | 49, 55 | 1 034 / 40, 546 / 28 | 4.9 / 4.8, 5.2 / 6.3 | -24, -15 | 4, 4 | 850, 352 |
| 20+ turns, 10 ms | 317, 171 | 79, 83 | 50, 54 | 922 / 38, 559 / 31 | 5.0 / 5.0, 5.3 / 6.1 | -24, -15 | 4, 3 | 747, 365 |

- **An honest high share:** a loss is 1.0 - 1.2 wins, not five.
- **No cell of 840 holds 80 % on both ranges at + 8.** At + 4 eighteen do (the best 89 and 91 %); with turns, life and bounce drawn again between lots the best cell at + 4 still shows 77 % against 89 % real (critic).
- Over the risk set with the limit at the stop: 74 and 74 %, 2 099 / 48 and 747 / 24.

### The near parts (the rows written after the critic)

A part of the lot taken near at + 8, the rest as its base leaves. P1 a third at half way; P2 a third half way + a third at the edge; P3 a quarter at half way. Fine step; $ / fall / won % / mean win : loss $.

| all lots | Feb - Jul | Oct - Dec |
|---|---|---|
| live, P0 (no part) | 2 141 / 68 / 54 / 7.9 : 5.0 | 954 / 52 / 56 / 8.6 : 5.6 |
| P1 | 2 203 / 53 / 56 / 6.7 : 4.1 | 865 / 43 / 58 / 7.1 : 4.7 |
| P2 | 2 357 / 47 / 61 / 6.2 : 4.3 | 847 / 41 / 61 / 6.5 : 4.9 |
| P3 | 2 190 / 57 / 55 / 7.0 : 4.3 | 891 / 45 / 58 / 7.5 : 5.0 |
| order 1 s, P0 | 2 060 / 81 / 56 | 881 / 46 / 59 |
| P1 | 2 117 / 58 / 59 | 820 / 35 / 60 |
| P2 | 2 243 / 50 / 63 | 810 / 35 / 63 |
| P3 | 2 105 / 62 / 58 | 836 / 36 / 60 |
| risk set + limit, P0 | 2 054 / 50 / 63 | 959 / 22 / 67 |
| P1 | 2 091 / 46 / 66 | 892 / 19 / 69 |
| P2 | 2 163 / 46 / 66 | 879 / 19 / 69 |
| P3 | 2 082 / 46 / 65 | 910 / 19 / 69 |

| 20+ turns apart | Feb - Jul | Oct - Dec |
|---|---|---|
| live, P0 / P2 | 925 / 52 / 54 -> 1 088 / 40 / 63 | 784 / 55 / 59 -> 680 / 31 / 63 |
| order 1 s, P0 / P2 | 942 / 45 / 55 -> 1 076 / 40 / 64 | 767 / 25 / 62 -> 685 / 21 / 67 |
| risk set + limit, P0 / P2 | 1 006 / 41 / 63 -> 1 101 / 41 / 67 | 811 / 17 / 70 -> 729 / 18 / 74 |

- **By the rule written before: no part row does better than its base.** Feb - Jul every one earns no less and wins oftener; Oct - Dec every one earns 45 - 108 $ less (it wins oftener and falls less).
- P2 less live, as is: Feb - Jul +216 [23; 404] by blocks, [-22; 483] by coins; Oct - Dec -108 [-245; 25].
- P2 long and short: new 1 033 / 40 and 1 324 / 42 (live 945 / 76, 1 197 / 57); seen 432 / 33 and 415 / 39 (live 525 / 33, 429 / 68). Months, P2 against live: new 155 / 147 / 673 / 450 / 569 / 363 against 127 / 38 / 653 / 461 / 520 / 343; seen 479 / 233 / 134 against 569 / 271 / 114.
- Worst lot -24 $ (seen -17) in every row; losing sticks in a row 5 - 9 new, 3 - 10 seen, never longer than the base's.

**Control: the same parts at another stick's distance** (200 draws, 5 - 95 %), live's order life:

| | real won / $ | drawn won / $ |
|---|---|---|
| Feb - Jul, P1 | 56.2 / 2 203 | 55.7 - 56.2 / 2 029 - 2 073 |
| Feb - Jul, P2 | 60.6 / 2 357 | 60.6 - 61.4 / 2 097 - 2 168 |
| Feb - Jul, P3 | 55.3 / 2 190 | 55.0 - 55.4 / 2 059 - 2 092 |
| Oct - Dec, P1 | 57.9 / 865 | 57.6 - 58.3 / 855 - 888 |
| Oct - Dec, P2 | 61.0 / 847 | 61.9 - 63.2 / 835 - 882 |
| Oct - Dec, P3 | 57.6 / 891 | 57.0 - 57.5 / 881 - 901 |

- **The high share of won does not come from this stick's extreme**: a price at another stick's distance wins as often or oftener, and prints in 60 % of trades against 62 %. It comes from taking near. The thesis is not confirmed for the share.
- **The $ do, on February - July only** (above the drawn 95 % in all three rows); October - December inside the band.

### The clean stick (H-613)

**It pays more on February - July; 1 October - 18 December has too few of them to check.** Turns 0.5 % in 100 ms, fine step, the live book split:

| turns | Feb - Jul trades / $ a trade / won | Oct - Dec trades / $ a trade / won |
|---|---|---|
| 0 | 129 / 0.42 / 47 | 44 / 1.38 / 50 |
| **1** | **149 / 4.07 / 69** | **7 / 6.35 / 69** |
| 2 - 3 | 159 / 1.91 / 56 | 24 / 0.57 / 54 |
| 4 - 7 | 98 / 1.34 / 41 | 29 / -0.12 / 45 |
| 8 - 19 | 123 / 1.01 / 46 | 37 / 1.46 / 49 |
| 20+ | 463 / 1.99 / 54 | 266 / 2.95 / 59 |

- Clean less the rest, $ a trade: new +2.48 [1.25; 3.82] by 3-day blocks, [0.86; 4.11] by coins, without three coins +1.53 [0.35; 2.76]. Seen +4.08 [-5.19; 16.02]: **not told apart** (7 trades a grid). All nine size x window readings on the new days: 2.87 - 4.07 against live's 1.91; on the seen days 0.84 - 6.91.
- Every contract, seen (70 clean trades a grid): +1.18 [-0.63; 5.17].
- Clean and filled within 50 ms of the send: new 90 trades, 5.44 $, won 80 % (seen: 3 trades).

**Sizing, one 500 $ deposit, $ at live's fall** (live 2 141 / 954):

| row | Feb - Jul | Oct - Dec |
|---|---|---|
| clean sticks only | 1 081 | 79 |
| 2x risk on clean sticks | 2 553 (+19 %) | 987 (+3 %) |
| 3x on clean | 2 618 | 987 |
| 0.5x on 4+ turns | 1 987 | 865 |
| **named: 2x clean + 0.5x on 4+** | 2 420 (+13 %) | **871 (-9 %): does not pay** |
| rule Z | 2 440 | 993 |
| **rule Z + 2x clean** | **2 710 (+27 %)** | **1 024 (+7 %)** |
| Z + 2x clean + 0.5x | 3 077 | 802 |

- 2x on clean sticks alone: difference at live's fall +412 [261; 588] new, +33 [-5; 98] seen. Z + 2x clean is picked after the numbers: a candidate.
- On top of Z, inside its fast sticks: the clean ones make 4.15 $ a trade against 2.43 (new, 128 against 625 trades a grid); seen 4 trades.
- **On an 8 ms line the mark is gone**: with the prints known 4 ms earlier one turn pays 1.10 $ a trade (new).

### What the turns are (the attack's finding)

**Most turns of 0.5 % live inside one millisecond.** With each millisecond reduced to its first, last or furthest print, «20+ turns» falls from 463 to 3 - 18 trades a grid (new) and from 266 to 0 - 6 (seen): buys and sells of one stamp at the two sides of an emptied book. Their order between feeds is unknown. The clean mark under the last / furthest print: new 2.93 / 2.87 $ a trade against live's 1.91, seen 2.23 / 2.42 against 2.35. The take does not use the order of prints.

### Not done, not checked

Item 4 (the saw's anatomy) and the picture csv were dropped on the owner's word (В-385). No engine run; no day outside 1.02 - 31.07 and 1.10 - 18.12; 1 October - 18 December has been read many times by other questions.

**Rows read:** every table of `*/count.txt`, both ranges. Gates reproduced before any table: new 2 141.19 $ / 1 119.75 / 68.06, seen 954.16 / 406.25 / 52.41; the risk set with the limit 2 054 / 50 and 959 / 22 as on `stop-slip.md`. Reader `alpha-look fast-turn --saw` (`looks/src/fastturn/saw/`), binary ba33ebf3 on srv built from 0e1a08486; `tools/p42/tk1125/ms-saw/run.sh seen`, then `new` (needs the walk of `stop-slip/run.sh`). Tables `ms-saw/seen/`, `ms-saw/new/` (`parts.tsv`, `parts-control.tsv`, `takes.tsv`, `late-exits.tsv`).

## Written after the critic, before any number of these rows (27.12)

**The stand of every take is fill + 8 ms** (live's own exit cannot act earlier on a 4 ms line); + 4 beside it as a faster line, + 9, + 10, + 16 after it.

**Thesis.** The pull back is real only near the extreme (half way is touched 12 - 13 points oftener than a price without memory), so a small part taken near and the rest left to the colour keeps the high share of won and the large wins.

**Rows** (parts of the lot, the rest by live's colour or stop):
- **P1**: a third at half way.
- **P2**: a third at half way and a third at the edge.
- **P3**: a quarter at half way.
- **P0**: no near part - the same book, the ruler of its base.

**Bases.** (a) live's exit, on the order life as live's and on 1 s; (b) the risk set (life 1 s, size by the book, half at 2.5 %) with the limit at the stop (100 ms, then market): the near parts come out of the lot first, the 2.5 % take gets what is left up to a half.
**Lots.** All; 20 turns and more (0.5 %, the last 100 ms) apart. A lot with no half way or edge known has no such part.
**Fill of a part.** The other side's taker a price step beyond the part's price, for our coins, before the stored exit.
**Control, a price without memory of the extreme.** Each lot's distance from the fill to its half way and edge is swapped for another lot's of the same lot set (one donor for both), 200 draws: mean and 5 - 95 %.
**Reading.** A part row does better than its base when its $ at one size are not lower and its share of won is higher on both ranges; the extreme matters when the real share and $ lie above the control's 95 %. A trade is won if the sum of its parts is above 0.

## Written before any new number

**Thesis.** See: inside a stick the prints jump between two edges. Do: (a) more size on the stick that flew without a step back (one turn); (b) on a sawed stick take the money at the saw's other edge. Why: a stick without a step back is one forced order that is finished; a sawed one is a chain of orders that may go on, but its price visits the other edge within ms. **False if** the one-turn sticks pay no more on 1 October - 18 December, and the other edge is not reached often enough to pay for the stops.

**Not blind on February - July**: a quick count of one grid of the site's book (about 50 cells) is where the idea came from (0 / 1 / 2-3 / 4-7 / 8-19 / 20+ turns: $ a trade 0.51 / 4.06 / 1.94 / 1.42 / 0.94 / 2.14). **1 October - 18 December is the check** (itself seen many times by other questions).

**Turn.** Zigzag over every print (both takers) stamped in the window, the bounce print's millisecond included (all known when the order is sent). A turn = the price goes back by the turn size or more from the zigzag's last extreme; the first leg is not a turn. Turn size 0.3 / **0.5** / 1.0 %; window 30 ms / **100 ms** / since the first 5 % print. Groups 0, 1, 2-3, 4-7, 8-19, 20+. **Clean** = exactly 1. **Sawed** = 4 and more. Bold = the main reading; the other eight are beside and cannot take its place after the numbers.

**Money.** Four grids / 4, one 500 $ deposit a grid; LYNUSDT out; the BABYUSDT lot out of every row, shown apart. Fine step and every contract; long / short / all. Gates before any table: new 2 141.19 $ / 1 119.75 trades / fall 68.06; seen 954.20 / 406.25 / 52.41 (exits without a book charged from cell 1504).

**Lever rows (item 3).**
- only clean sticks; the same, the order taken back 50 ms after the send (a fill up to send + 54 ms stays);
- live with 1.5x / 2x / 3x the risk on clean sticks; live with 0.5x on 4+ turns; both together (**named: 2x and 0.5x**). A lot is at most 500 $. Each row also **at live's fall**: every size of the row times one factor, the deposit dealt again, until the fall is live's;
- with rule Z (bounce within 10 ms, else the order lives 10 ms): Z, Z with clean sizing, Z's fast sticks split clean / not clean;
- high share of won: every cell of turns x order's life (10 / 50 / 100 / 250 / 1 000 ms / none) x bounce fast / any x exit (live, take at the edge whole / half), those with 70 / 80 % won on both ranges listed with trades and $.

**Take at the other edge (item 5, H-612).** The edge = the furthest print back, from the blow's running extreme to the end of the send's millisecond (for a short: the bounce's low); «half» = half way from our price to it. A limit there stands from the fill + 4 ms; it is filled only by the other side's taker strictly beyond it, for no more coins than printed; whole lot or half; the stop and the live exit take the rest (the stored exit). Maker fee 0.014 %. **Named: sawed lots, the edge, whole lot.** Beside: half way, half lot, fill + 8 ms (the news of the fill and the order's flight), and the same take on the clean and on all lots as the control (is it the saw, or just a near take).

**Anatomy (item 4) - dropped on the owner's word before any number** (В-385: «в общем ладно этот якобы шош это я просто доебался»; the text below was planned, not read). Over distinct sticks (one a coin, side and blow) that are sawed. From the first 5 % print less 100 ms: the zigzag at 0.5 %, the saw ends at the first 100 ms without a turn (or 2 s after the send). A tooth = from one sweep's end to the next; its width = the sweep's end against the return's end, %; its length in ms; the share of the taker $ on the stick's side; the number of teeth. By coin, SIRENUSDT, AGTUSDT, HUSDT, RAVEUSDT beside all.

**Attack (item 6).** 95 % bands by 3-day blocks and by coins; without the three best coins; without 23.10 19:55 - 24.10 01:30 and 5 December; turns known 4 ms earlier (an 8 ms line) and lots filled within 4 ms of the arrival gone; each millisecond reduced to its first / its last / its furthest-in-the-blow's-direction print (the order of prints of one millisecond between feeds is unknown).

**Reading rule.** A lever or the take **pays** when at live's fall its $ are above live's on both ranges, fine step, all sides. The clean stick **is a mark** when its $ a trade are above the others' on both ranges.

**Prediction (a guess).** Clean sticks earn more a trade on both ranges, the gap smaller on the seen days; 2x clean + 0.5x on 4+ beats live at live's fall on February - July by 10 - 25 %, on the seen days not told apart. The full-edge take on sawed sticks raises the share of won and lowers the $ (it cuts the large winners); half way lowers the $ more.
