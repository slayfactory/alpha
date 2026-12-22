# TK-1125: one limit after a blow and a bounce, no ladder; and «plus → three weaker bars» on the ladder with the stop awake - pre-registration, draft for the critic (22.12.2026)

Not run. Keys: `t3/tk1125-blow-entry` (`kb/task/TK-1125/blow-entry-keys.md`) + the four of § 6. Source: critic round 3, «Development» (`docs/research/reviews/tk1125-critic-2026-12-22-hypothesis-bank-3.md`), bank § 2.5, § 7.1, § 7.2, § 8.1.

**Owner words.** «агрегируй банк гипотез. я пошел. не скупись на гипотезы и тесты» · «нет тут надо конкретно разобраться как убрать лавины» · «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA» · «короче покрути по всякому необязательно заходить прям на сведующей свече где все уже кончилось можно на этой заходить когда откат пошел» · «таймер мне совсем не нравится» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «500 одна лимитка» · «слушай пока не поздно, мне кажется лонги надо отделить от шортов и пустить двумя стратегиями» · «с реинвестом».

## 1. Thesis
Money sits in the return after a blow, not in the number of limits. A ladder that stands beforehand is filled within 5–50 ms of an avalanche and cannot be taken away (§ 7.2: 53 % of its later lots are filled 5 ms after the second one). One limit placed only after the price has turned by 2 % is filled by the second prick to the same extreme; it cannot be an avalanche by construction.
Against: the upper end of the band of E1 through the real book is below 0, or E1 earns no more than the same order on quiet blows (the 3–4 % trades of E6). A band across 0 is «not visible», not «wrong».

## 2. What was seen (all on these days: 1 October – 18 December, read hundreds of times)
- Scan (`react9r`, critic's replay equal), one 500 $ limit, order life = the 6/52/21 wave, stop 5 % from the entry awake at once: 364 trades. Exit 12/104/42 +1 110 $ [607..1 692], real book +918 [479..1 420]; exit 6/52/21 +742 [340..1 207], real book not counted. 54 trades end at the stop (−1 267 $). Median hold 9 s, 95 % 15 s.
- The band widened over the 160 printed cells of that scan: [+274..+1 947] for exit 12/104/42. For exit 6/52/21 not counted.
- State exit on the 624 trades of the clocked entry: «plus → three weaker bars» minus 6/52/21 = +169 [32..305].
- Ladder, sleeping stop, engine: B3 − B1 = +717 [345..1 076] through the real book. The site ladder (4034) with the 5 % stop awake at once, replay: +2 023 in the model, −190 [−2 484..1 980] through the real book.
The run checks the engine's own path (arming, coin list, netting, delay, cap) on seen days; it is no proof of an edge. Days not yet read stay closed (В-358).

## 3. Cells
**The order (group E, no ladder, `ba=1`).** Blow: a print X % or more beyond the last print one second earlier, first of the coin and side in 60 s, coin armed by the engine's list. Bounce: a print Z % back from the running extreme. The order goes to the extreme and is in the book F ms after that print; a deeper print before that moves the extreme and asks for a new bounce. It is filled by a print strictly beyond its price. It is taken away at the close of the bar where a position opened at the last extreme would leave by 6/52/21 (rule P), and stays fillable F ms after that close. 500 $, the ladder's cap by traded volume. Stop 5 % from the entry, awake at once. Exit orders +100 ms, taker, 2 ticks. LYNUSDT out (his).

| cell | blow, bounce, F | life | exit | question |
|---|---|---|---|---|
| **E1** | 4 %, 2 %, 50 ms | wave | 6/52/21 | MAIN 1: does the entry earn |
| **E2** | same | wave | minus leaves, plus → three weaker bars | MAIN 2: E2 − E1 |
| E2z | same | wave | E2, and a led position leaves at its first bar close in minus | waiting in minus |
| E3 | same | wave | 12/104/42 for all | reference and gate, never a proposal |
| E2a, E2b | same | wave | two / four weaker bars | neighbours of E2 |
| E4, E5 | 4 %, bounce 1 / 3 % | wave | 6/52/21 | neighbours |
| E6, E7 | blow 3 / 5 %, 2 % | wave | 6/52/21 | E6 holds the 3–4 % blows, the control of the thesis; E7 neighbour |
| E8, E9 | 4 %, 2 %, 100 / 200 ms | wave | 6/52/21 | delay |
| E10 | 4 %, 2 %, 50 ms | clock 5.3 s | 6/52/21 | control of the wave |
| E11, E12 | E1 with stop 3 / 8 % | wave | 6/52/21 | whether the stop is a crutch |

**The ladder (group S, live book of cell 4030: re-entry only on a new impulse, В-361), stop 5 % from the average awake at once in place of the sleeping one.** S1 6/52/21 · **S2 minus leaves, plus → three weaker bars (MAIN 3: S2 − S1)** · S2a, S2b two / four bars · S2z leaves at the first bar close in minus · S3 the flow exit B2z of the last run. The stored B1, B3, B2z (sleeping stop) stand beside, not run again.

15 + 6 = 21 cells × 4 bar grids (0 / 250 / 500 / 750 ms).

**Gates before any number is read.** (a) E3 at grid 500 (its bar offset is 0, as in the scan) against `react9ra.pkl`, life e6, bounce 2 %: pairs by coin, side and fill within 100 ms; ≥ 97 % of both lists paired, dollars of the pairs within 2 %; every unpaired trade named by its cause. (b) S1 with the sleeping stop back = stored 4030 lot for lot. (c) E1 with the state key «leave at once» = E1. A failed gate = no reading.

## 4. Reading, written before the run
- **Unit.** One 500 $ order; dollars a phase = the sum of the four grids / 4. The four grids are the same blows with other bars, not four samples. Band: 3-day blocks, all grids inside, 4 000 draws.
- **The price of the exit.** The main number is through the vendor's real book at the engine's own exit moments (the walk the critic passed in round 3); the model number stands beside it. Moments without a book ≤ 5 %, they take the model price and are counted.
- **MAIN 1, E1.** Smallest effect the days can show: 2.8 SE = about 600 $ (the scan's SE 221 $); the scan's point is 742 $ in the model. Label by the real-book band: above 0 → «repeats on seen days»; across 0 → «not visible»; below 0 → «loses». The band widened over the 160 scan cells + 15 is printed in the same line. The engine against the scan: a difference of more than 10 % is split into arming, netting, cap, delay.
- **The thesis' control.** Trades of E6 whose move stayed below 4 % from the reference print to the order's extreme, dollars a trade against E1's, its own band (E6 is not a superset of E1: its blow starts earlier and holds the minute).
- **MAIN 2, E2 − E1,** same trades; 2.8 SE = about 195 $, the scan's point is +169: this run can miss it, «not visible» is the likely word even if the effect is real. Said before the run.
- **MAIN 3, S2 − S1,** real book, difference split into same lots and lots of one book only.
- Three main questions: Holm over the three p-values printed beside, decides nothing.
- **Longs and shorts are two ledgers:** every row above as three lines (long, short, all), each with its band. A side whose band crosses 0 is «not visible for this side», not dropped.
- **Sitting through a loss (В-363).** For E2 and S2: count and dollars of led positions that close a bar in minus, seconds in minus (median, 95 %, longest), new low. Money of waiting = E2 − E2z, S2 − S2z; every gain is printed with and without it. More than half of the gain from waiting: the exit is not a proposal.
- **The stop.** Count and dollars of trades that left by the stop in E1, E11, E12, S1; what the same trades would have made without it is NOT printed as a gain. If E1 is above 0 only with 5 % and E11 and E12 are not, the stop carries the result: said in the first line.
- **МПП / МПУ** of every cell: mean, worst 5 % and 1 %, share of МПП taken, worst trade.
- **Months, best 3 coins out, best 10 trades out, worst day**: printed, decide nothing.
- **Deposit 500 $ (В-364).** E1 and E2: one order at a time, first come first served. The resting order holds the deposit from the moment it is sent. Fixed 500 $: dollars and % by month, drawdown, trades taken of offered. With reinvesting: all four grids side by side, never one alone; drawdown; without the best 10 trades. Not modelled and said there: the queue in front of the order, our own print on the thin book, the robot's real delay.
No verdict on the strategy follows from this run.

## 5. After it
E1 «repeats» → it goes to the site as a fourth book, with its own MACD panel, so that the owner can validate the trades by eye; E2 in its place only if MAIN 2 is above 0 through the real book. «Not visible» → the split by arming / netting / cap is the next step, no new setting is tried on these days. S2 above 0 → the exit is a property of the MACD and not of the sleeping stop. Whatever the result: the queue and the real delay are measured before dollars are promised.

## 6. Keys still missing
1. `bl=w`: the order's life = the wave (rule P read for a virtual fill at the last extreme on the cell's own bars), + F.
2. `bf`: flight F ms (now the constant 50), applied to placing and taking away.
3. `fc` with `be`: the ladder's volume cap for the blow order.
4. In the fill row: the time of the blow, of the bounce, of the order in the book, the blow in %, so that a chart can show them.

## 7. Cost
21 cells × 4 grids, 36 s + 0.75 s a cell a grid = 52 s, about 3.5 min; vendor books for about 6 cells × 364 + the ladder's exits: hours of the already fetched coin-hours are reused.

## 8. Drop basis (В-350)
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT out | his | coin | — | one coin |
| no ladder | his doubt («наивной сетке»), our form | `ba=1` | — | the ladder's lots; group S keeps them |
| blow ≥ 4 % in 1 s | ours, a ruler | print against the print 1 s earlier | not checked on his episodes | 3–4 %: 774 clocked trades, +36 $; run as E6 |
| bounce ≥ 2 % | his idea («когда откат пошел»), our number | print against the running extreme | not checked | 1 %: 215 more trades; run as E4 |
| coin armed, hour rank 1–25 | ours | the engine's list | — | 1 719 clocked trades, +898 $, December −256 |
| one blow a minute | ours, a clock | 60 s of quiet | not checked | not counted; the run prints the count |
| one order at a time (500 $ reading) | his; first come is ours | — | — | 14 of 364 trades in the scan |

Trials so far: about 3 700 printed cells on these three months (bank § 10). A band from these days is not a test.
