# TK-1125 H-613 / H-612: the saw in milliseconds

Owner: «причем здесь час? вот внутри наших сделок как будто напил какой-то» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «где купить в конце палки так чтобы ебало себе не сломать если что» · «либо где огромный винрейт типа 90%+»

Inside a stick the prints jump between two edges: one side sweeps an emptied book and the quotes come back. Stored lots of live (cell 3404, one clock, 4 ms), the tick store read only around our sends, no engine run. Backtest, not live fills. $ and %, hours GMT+4.

## What came out (27.12, read after the plan below was pushed)

**The best working variant: on a sawed stick (4+ turns) a limit for the whole lot at the saw's own edge - the lowest print back known at the send (a long: the highest) - standing 4 ms after the fill. At live's fall it makes 3 396 against 2 141 $ on February - July (+59 %) and 1 173 against 954 $ on 1 October - 18 December (+23 %). This row was named before the numbers.** Raw, fine step, mean of four grids:

| fine step | $ | largest fall $ | trades | won % | $ at live's fall |
|---|---|---|---|---|---|
| Feb - Jul, live | 2 141 | 68 | 1 120 | 54 | 2 141 |
| Feb - Jul, take at the edge | **2 664** | **53** | 1 126 | 58 | **3 396** |
| Oct - Dec, live | 954 | 52 | 406 | 56 | 954 |
| Oct - Dec, take at the edge | **1 014** | **45** | 406 | 61 | **1 173** |

**Why it pays.** Inside the stick the price keeps visiting the other edge: after the fill it comes back to it before the exit in 39 % of sawed lots (half way: 75 %). Live leaves at the MACD colour, later, and often gives the move back; the limit takes it at the edge, 2.9 % away at the median.

**Held against it:**
- 3-day-block band of the $ at live's fall less live: Feb - Jul +1 255 [930; 1 578], coins [808; 1 804]; Oct - Dec +219 [68; 384], coins [46; 424]. Raw $ (not scaled): +523 [275; 769] and **+60 [-71; 203], not told apart on the seen days**.
- Without the three coins that carry it: +904 [632; 1 175] new, **+85 [-24; 191] seen**. Without 23-24.10 and 5 December: +199 [56; 356].
- Standing at fill + 8 ms instead of 4: at live's fall 3 045 (+42 %) and 1 051 (+10 %). On an 8 ms line (turns known 4 ms earlier, lots filled within 4 ms gone): 1 306 against live's 927 $, fall 72 against 137 (new); 295 against 247, fall 59 and 59 (seen).
- Months: ahead of live in all six of February - July; October +87, November -32, December +6 $.
- Long and short both on the new days (long 1 118 / fall 45 against 945 / 76; short 1 546 / 45 against 1 197 / 57). Seen: long 526 / 37 against 525 / 33, short 488 / 37 against 429 / 68.
- Every contract: new 5 784 / 105 against 5 026 / 123; seen 1 341 / 137 against 1 262 / 143 (at fill + 8 ms 1 134 / 148, below live).
- A fill model: the limit is filled only by the other side's takers a full step beyond it, for no more coins than printed; no engine run, no queue, no post-only reject.

**Half way to the edge** is bigger on February - July (2 824 $ / fall 37 / won 70 %; at live's fall 4 705), the same at fill + 4 ms on the seen days (1 018 / 45 / 72 %; +233 [-45; 525], not told apart) and **below live on the seen days at fill + 8 ms** (768 / 45, 892 at live's fall).

### The high share of won

`*/cells.tsv` (840 cells a range), `new/won.tsv` (the 84 cells with 70 % and more on both ranges, 10+ trades a grid). All at fill + 4 ms.

| turns, order's life, exit | Feb - Jul trades / won / $ | Oct - Dec trades / won / $ |
|---|---|---|
| all lots, half way, whole (no other rule) | 1 127 / 75 % / 2 923 | 411 / 75 % / 950 |
| all, order lives 250 ms, half way | 758 / 81 % / 2 714 | 249 / 85 % / 934 |
| all, 50 ms, half way | 674 / 83 % / 2 643 | 223 / 86 % / 879 |
| 20+ turns, 50 ms, half way | 367 / 88 % / 1 427 | 184 / 89 % / 777 |
| 20+ turns, 10 ms, half way | 317 / 89 % / 1 296 | 171 / **91 %** / 789 |

Cells picked from 840 on both ranges: candidates, not proofs. At fill + 8 ms the first row is 71 % / 2 324 $ and 70 % / 675 $ (below live on the seen days).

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

**Rows read:** 3 444 a range and the 84 joined cells (`*/count.txt`). Gates reproduced before any table: new 2 141.19 $ / 1 119.75 / 68.06, seen 954.16 / 406.25 / 52.41. Reader `alpha-look fast-turn --saw` (`looks/src/fastturn/saw/`), binary 1b82dabc on srv built from ae2c76b83; `tools/p42/tk1125/ms-saw/run.sh seen`, then `new`. Tables `ms-saw/seen/`, `ms-saw/new/`; lots with their turns and edges: srv `/data/tk1125/ms-saw/*/lots.tsv`.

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
