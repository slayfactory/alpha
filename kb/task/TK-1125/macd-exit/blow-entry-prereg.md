# TK-1125: one limit after a blow and a bounce, no ladder; and «plus → three weaker bars» on the ladder with the stop awake - pre-registration after the critic's 12 fixes (22.12.2026)

Not run. Critic: FIX, 12 items, all taken with the critic's text: `docs/research/reviews/tk1125-critic-2026-12-22-blow-entry-prereg.md`. **The critic replayed every cell before the run on the days the run will read: the run adds no evidence, it checks the engine.** Keys: `t3/tk1125-blow-entry` (`kb/task/TK-1125/blow-entry-keys.md`) + the five of § 6. Source: critic round 3, «Development» (`docs/research/reviews/tk1125-critic-2026-12-22-hypothesis-bank-3.md`), bank § 2.5, § 7.1, § 7.2, § 8.1.

**Owner words.** «агрегируй банк гипотез. я пошел. не скупись на гипотезы и тесты» · «нет тут надо конкретно разобраться как убрать лавины» · «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA» · «короче покрути по всякому необязательно заходить прям на сведующей свече где все уже кончилось можно на этой заходить когда откат пошел» · «таймер мне совсем не нравится» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «500 одна лимитка» · «слушай пока не поздно, мне кажется лонги надо отделить от шортов и пустить двумя стратегиями» · «почему депозит 8000 если депозит 500?» · «с реинвестом» · on % stops: «попытка хакнуть систему через очко».

## 1. Thesis
Money sits in the return after a fast move of 5 % and more. One limit goes to the extreme only after the price has turned by 2 %; it is filled by the second prick. This is a book of its own, not the ladder repaired: in the scan the site ladder traded 74 of these 366 blows (E1 −4 $, the ladder −2 113 $ there); the +720 $ are on the 292 blows it did not trade. The run prints, for every E1 trade, whether 4034 and 4030 had a lot from 2 s before the blow to 2 s after our fill, and if not, which rule kept the ladder out.
Against: the real-book band of E1 is below 0; or E1 earns no more a trade than E6 below 4 % (size); or no more than E13, 4 % within 10 s that was never 4 % within 1 s (speed). A band across 0 is «not visible».

## 2. What was seen (all on these days: 1 October – 18 December, read hundreds of times)
- Scan (`react9r`, critic's replay equal), one 500 $ limit, order life = the 6/52/21 wave, stop 5 % from the entry awake at once: 364 trades. Exit 12/104/42 +1 110 $ [607..1 692], real book +918 [479..1 420]; exit 6/52/21 +742 [340..1 207]. 54 trades end at the stop (−1 267 $). Median hold 9 s, 95 % 15 s.
- The band widened over the 160 printed cells of that scan: [+274..+1 947] for exit 12/104/42. For exit 6/52/21 not counted.
- The critic's replay of the cells on four grids (366 trades; model / real book): E1 +716 [304..1 192] / **+531 [141..962]**, widened **[−135..+1 197]**, months +168 +240 +124, L +231 [−60..561], S +300 [4..614]. E2 − E1 +125 [−1..269] / +130 [2..280]. E3 real +904 [502..1 335]. 200 ms of flight, real +481 [60..938].
- **The stop (real book): 2 % +121 [−352..555] · 3 % +236 [−166..650] (L +7, S +229) · 5 % +531 · 8 % +603 [146..1 084] · none +700 [247..1 174] (L +242, S +459).** Without a stop the worst move of 1 / 5 / 10 / 25 / 50 % of the trades is −13.1 / −7.2 / −5.3 / −3.1 / −1.5 %, the best move of 50 / 25 / 10 / 5 % is 2.1 / 3.4 / 4.9 / 6.1 %; 102 trades reached −3 %, 26 % of them end in plus.
- One 500 $ order at a time, real book: E1 +557 [159..1 000] on 363 trades, the site ladder 4034 +301 [−229..828] on 2 049, 4030 +299; E1 minus 4034 +258 [−403..923]: not told apart. Both on one deposit +588.
- Ladder, sleeping stop, engine: B3 − B1 = +717 [345..1 076] through the real book. The site ladder (4034) with the 5 % stop awake at once, replay: +2 023 in the model, −190 [−2 484..1 980] through the real book.
The run checks the engine's own path (arming, coin list, netting, delay, cap) on seen days; it is no proof of an edge. Days not yet read stay closed (В-358).

## 3. Cells
**The order (group E, no ladder, `ba=1`).** Blow: a print X % or more beyond the last print one second earlier, first of the coin and side in 60 s, coin armed by the engine's list. Bounce: a print Z % back from the running extreme. The order goes to the extreme and is in the book F ms after that print; a deeper print before that moves the extreme and asks for a new bounce. It is filled by a print strictly beyond its price. It is taken away at the close of the bar where a position opened at the last extreme would leave by 6/52/21 (rule P), and stays fillable F ms after that close. 500 $, the ladder's cap by traded volume (E1c = E1 without the cap, for gate (a)). Stop 5 % from the entry, awake at once. Exit orders +100 ms, taker, 2 ticks. LYNUSDT out (his).

| cell | blow, bounce, F | life | exit | question |
|---|---|---|---|---|
| **E1** | 4 %, 2 %, 50 ms | wave | 6/52/21 | MAIN 1: does the entry earn |
| **E2** | same | wave | minus leaves, plus → three weaker bars | MAIN 2: E2 − E1 |
| E2z | same | wave | E2, and a led position leaves at its first bar close in minus | waiting in minus |
| E3 | same | wave | 12/104/42 for all | reference and gate, never a proposal |
| E2a, E2b | same | wave | two / four weaker bars | neighbours of E2 |
| E4, E5 | 4 %, bounce 1 / 3 % | wave | 6/52/21 | neighbours |
| E6 | blow 3 % | wave | 6/52/21 | control of the size: its trades below 4 % |
| E7 | blow 5 % | wave | 6/52/21 | neighbour |
| E8, E9 | 4 %, 2 %, 100 / 200 ms | wave | 6/52/21 | delay |
| E10 | 4 %, 2 %, 50 ms | clock 5.3 s | 6/52/21 | control of the wave |
| E11, E12 | E1 with stop 3 / 8 % | wave | 6/52/21 | whether the result rests on the stop |
| E13 | blow 4 % within 10 s (`bw=10000`), read on trades never 4 % within 1 s | wave | 6/52/21 | control of the speed |
| E14 | E1 without a stop | wave | 6/52/21 | his objection to a % stop |
| E15 | E1 with 15 s of quiet (`bq=15000`) | wave | 6/52/21 | the minute |

**The ladder (group S, live book of cell 4030: re-entry only on a new impulse, В-361), stop 5 % from the average awake at once in place of the sleeping one.** S1 6/52/21 · **S2 minus leaves, plus → three weaker bars (MAIN 3: S2 − S1)** · S2a, S2b two / four bars · S2z leaves at the first bar close in minus · S3 the flow exit B2z of the last run. The stored B1, B3, B2z (sleeping stop) stand beside, not run again.

19 + 6 = 25 cells × 4 bar grids (0 / 250 / 500 / 750 ms). E2a, E2b, S2a, S2b and E10 cannot be told from their neighbours on these days (steps of 18–60 $ against 170–410 visible): a plateau, never a choice.

**Gates before any number is read.** (a) E3 at grid 500 **without the volume cap** against `react9ra.pkl` (12/104/42, life e6, bounce 2 %, one lot): ≥ 97 % of both lists paired by coin, side and fill within 100 ms, dollars within 2 %. Known in advance: about 4 more trades from the F ms after the close. Then the cap is switched on and its price is printed (scan: −8 %). Before it the 12 gate cells of `blow-entry-keys.md` have passed. (b) S1 with the sleeping stop back = stored 4030 lot for lot. (c) E1 with the state key «leave at once» = E1. A failed gate = no reading.

## 4. Reading, written before the run
- **Unit.** One 500 $ order; dollars a phase = the sum of the four grids / 4. The four grids are the same blows with other bars, not four samples. Band: 3-day blocks, all grids inside, 4 000 draws.
- **The price of the exit.** The main number is through the vendor's real book at the engine's own exit moments (the walk the critic passed in round 3); the model number stands beside it. Moments without a book ≤ 5 %, they take the model price and are counted.
- **MAIN 1, E1.** 2.8 SE = 600 $ through the real book (the four grids are one sample); the critic's replay has +531 [141..962] there, +716 in the model. By side 494 / 439 against +320 / +396: a single side is «not visible» in advance. Labels: above 0 → **«the engine repeats the scan»**; the word «earns» is not used, the days are the ones the cell was chosen on; across 0 → «not visible»; below 0 → «loses». The widened band (sup-t over the 160 scan cells, the 57 cells of the critic's replay and this run) stands in the same line and decides whether the owner hears «above 0» or «above 0 only as a chosen cell»; in the replay it is [−135..+1 197] real, [−4..+1 435] in the model. A difference of more than 10 % from the replay is split into arming, netting, cap, delay.
- **The thesis' controls,** each with its own band of E1 minus it, dollars a trade. Size: trades of E6 whose move stayed below 4 % from the reference print to the order's extreme (replay −1.35 $ each on 156). Speed: E13 (replay +0.99 $ each on 304; E1 minus it +0.97 [−0.43..2.33]; shorts −17 $, longs +317). The move in % from the reference print is printed as an axis: 4–5 % made 0.32 $ a trade, above 5 % 2.75; found after the look, not a filter.
- **MAIN 2, E2 − E1,** same trades; 2.8 SE = 192 $, the scan's point on E1's own trades +125 [−1..269] (real +130 [2..280]; the +169 is of the 624 clocked trades): this run can miss it. Said before the run.
- **MAIN 3, S2 − S1,** real book, difference split into same lots and lots of one book only. 2.8 SE = 520–560 $, the stored lots of 4030 with this stop +702 [323..1 103] in the model, L +475 S +227. The level of S1 through the real book is printed first; 4034 with this stop was −190 [−2 484..1 980].
- Three main questions: Holm over the three p-values printed beside, decides nothing.
- **Longs and shorts are two strategies:** labels are given to each side, the sum is a reference line. A side whose band crosses 0 is «not visible for this side», not dropped.
- **Sitting through a loss (В-363).** For E2 and S2: count and dollars of led positions that close a bar in minus, seconds in minus (median, 95 %, longest), new low. Money of waiting = E2 − E2z, S2 − S2z; every gain is printed with and without it. More than half of the gain from waiting: the exit is not a proposal.
- **The stop.** E1 at 3 / 5 / 8 % and without one, by side, in one line. If a side is not above 0 at 3 %, the first sentence about this side says «lives on the room of 3–5 %» (replay, real book: longs +7 at 3 %, +231 at 5 %; both sides +236 [−166..650] at 3 %). Beside it: trades that stood 3–5 % against us and were not stopped, count and dollars; the worst trade against the stop's nominal 25 $ (scan: −107).
- **МПП / МПУ** of every cell: mean, worst 5 % and 1 %, share of МПП taken, worst trade.
- **Months, best 3 coins out, best 10 trades out, worst day**: printed, decide nothing.
- **Deposit 500 $ (В-364).** E1 and E2: one order at a time, first come first served; the resting order holds the deposit from the moment it is sent. The engine writes every order sent (coin, side, sent, gone, filled or not); without that file the reading is «a fill holds the deposit» and says so. Beside it, on the same rule and through the real book: the site ladder 4034 and 4030 on one 500 $ order. Fixed 500 $: dollars and % by month, drawdown, trades taken of offered. With reinvesting: all four grids side by side, they are one sample; drawdown; without the best 10 trades. Not modelled and said there: the queue in front of the order, our own print on the thin book, the robot's real delay.
No verdict on the strategy follows from this run.

## 5. After it
Whatever the label, the trades go to the site as a book of their own when he asks for it. E2 or E1: MAIN 2 is blind here, so the choice is not made by its band; both stay, E2 with the waiting money printed (scan +37 of +125). «Not visible» → the split by arming / netting / cap is the next step, no new setting is tried on these days in its place. S2 above 0 → «the gain does not need the sleeping stop», nothing about the MACD as such. Whatever the result: the queue and the real delay are measured before dollars are promised.
Question to him before a stop is chosen: «Стоп 5 % — наш. Без стопа вход даёт +700 вместо +531 по реальному стакану, но 1 % сделок уходит дальше −13 %. Оставить стоп как страховку или убрать?»

## 6. Keys still missing
1. `bl=w`: the order's life = the wave (rule P read for a virtual fill at the last extreme on the cell's own bars), + F.
2. `bf`: flight F ms (now the constant 50), applied to placing and taking away.
3. `fc` with `be`: the ladder's volume cap for the blow order.
4. In the fill row: the time of the blow, of the bounce, of the order in the book, the blow in %, so that a chart can show them.
5. The list of all orders sent, filled or not, with the reason gone and the largest move within 1 s.

## 7. Cost
25 cells × 4 grids, 36 s + 0.75 s a cell a grid = 55 s, about 4 min. The vendor's book again for every new moment: 215 coin-hours for blow 4 % and bounce 2 %, about 1 s each at 7 processes, more for the other cells and S1 – S3 (`obq.py` keeps only the answers, not the hours). The walk is Python (`obq.py`, `bookpx.py`): a deviation from В-339, ported before the number is used beyond a scan.

## 8. Drop basis (В-350)
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT out | his | coin | — | one coin |
| no ladder | his doubt («наивной сетке»), our form | `ba=1` | — | the ladder's lots; group S keeps them |
| blow ≥ 4 % in 1 s | ours, a ruler | print against the print 1 s earlier | not checked on his episodes | 3–4 %: 774 clocked trades, +36 $; run as E6 |
| bounce ≥ 2 % | his idea («когда откат пошел»), our number | print against the running extreme | not checked | 1 %: 215 more trades; run as E4 |
| coin armed, hour rank 1–25 | ours | the engine's list | — | 1 719 clocked trades, +898 $, December −256 |
| one blow a minute | ours, a clock | 60 s of quiet | not checked | 795 further bursts after 359 of 1 634 blows, 318 of them after our trade had left; run as E15 |
| the order taken away by the wave | ours | 6/52/21 breaks | not checked | 1 039 of 1 407 orders sent |
| volume cap | ours | traded volume of the second | fill-cap record | shrinks, −8 % |
| netting, one price, same-side cap | ours | `np=1`, engine | — | 0 in the scan, printed by the run |
| stop 5 % | ours, he objects | from the entry | not checked | 39 trades, −959 $; E11, E12, E14 |
| one order at a time (500 $ reading) | his; first come is ours | — | — | 14 of 364 trades in the scan |

Trials so far: about 3 700 printed cells on these three months (bank § 10). A band from these days is not a test.
