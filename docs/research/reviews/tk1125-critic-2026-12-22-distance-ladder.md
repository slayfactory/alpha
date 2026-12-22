# TK-1125 critic: a limit that keeps its distance (bank § 7.3) — FIX, 11 items; the difference holds as a look, the engine decides

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/hypothesis-bank.md` § 7.3 at c49a29a25; line numbers below are those of master (ab9f87501, where three sentences were already corrected). Days 1 Oct – 18 Dec 2026, LYN out, all of them seen. $ a phase = the four bar grids / 4, one limit 500 $, exit 6/52/21, stop 5 % awake, exits through the vendor's real book unless «model» is said. Bands 95 %, 3-day blocks, 27 blocks, 4 000 draws.

**Status of every number (В-339, owner 22.12: «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что»).** Every number of § 7.3 and every number of this record is a **Python look, not evidence**, until the Rust engine repeats it. I began a forward replay in Python before that order arrived, stopped it unfinished, and quote nothing from it. One Python pass had finished: the price 50 ms … 60 s before each stored fill (`dist.pkl`). All the rest is small scripts over stored tables, srv `/data/tk1125/critic-dist/`. **Items 1, 2 and 8 are therefore reasoning plus stored tables; the Rust gate has not answered them** (`/data/tk1125/keep-distance/gate.log`: runs a, b0, b500 ended rc=2 with no fills when I looked, 04:30 UTC).

## The sentence for the owner now

«Частично: лимитка, которая стоит только пока цена не ближе 1 %, с одной заявкой 500 $ дала +798 $ за 1.10–18.12 против −111 $ у обычной. Это прикидка на Python по уже виденным дням, движок её ещё не повторил. Лавины она не убирает: АКЕ 28.11 −379 → −327 $.»

## The attacks

**1. Look-ahead: none found by construction; one sentence is wrong.** The rule reads the price of t − 200 ms and the level of the current second, which is built from prints before that second. Both are known at t. A stored fill is the first print through its level in its second, so the case «crossed while pulled, then put back into a crossed market» cannot sit among the kept lots. What is not true is «Nothing has to be faster than W»: the level is new every second and is assumed to stand 4 ms after the edge. **588 of 2 603 kept lots (23 %, +706 of +3 241 $ stored, model) fill within 200 ms of the edge**, on a level younger than the price the rule reads. A machine that is 200 ms late in everything was not simulated.

**2. Lots the filter cannot see.** 2 308 lots a phase are refused, in 1 303 positions; 834 positions disappear. In the engine a refused rung stays armed and is priced again next second from the new extreme.
- Direction: such a lot fills only on a fresh fast stroke, the kind that pays in the stored table. Against it: rungs not spent on the slow way down are still there for the main blow, so the largest avalanches can get larger. The sign is open.
- Size: to erase the +1 828 $ the added lots must lose 0.79 $ each if all 2 308 come back; the refused lots themselves lost 0.36 $ each (stored exits, model).

**3. Not «fewer lots», only partly «deeper», and not E1.** Same number of first limits (821 a phase), one limit:

| what is kept | $ a phase |
|---|---|
| **price 200 ms ago ≥ 1 % away** | **+575 [229..946]** |
| **the same distance read once, at the second's edge** | **+486 [173..813]** |
| 50 ms · 1 s · 3 s · 10 s · 60 s ago | +516 · +407 · +432 · +347 · +175 |
| depth from the centre · deeper rung | +78 [−227..410] · +16 |
| random, same month and side | −69, 99.9 % of draws below +173 |

- By lots (stored exits, model, 2 603 lots): distance +3 241, edge +3 216, depth from the centre +2 482, random +1 289 (99.9 %: +1 707). Inside each band of depth up to 10 % from the centre the far lots pay and the near ones lose.
- **E1: 103 of the 1 230 one-order trades stand within −5 … +60 s of an E1 fill and lose −590 $.** A 4 % / 1 s blow already running at the fill: 93 trades, +163 $ [41..289]. So the money is not E1's, and «the same thing as § 2.5» is refuted.
- The distance has an upper side: beyond 3 % the ladder loses −380 $ on 70 positions a phase.

**4. The price of entry and exit: PASS.** My own walk gives the same dollars in every cell; 99.7 % of the exits known. A fill at the limit's price is conservative when the print goes through it: 109 of 821 first limits were passed by 0.5 % and more and make −171 $, so the gain does not sit there. The volume cap cuts 2.2 % of the lots (2.7 % of first lots), mean grant 0.99. A fill needs a print beyond the level, so the queue is covered.

**5. The deposit.** `dep()` lets only a fill hold the 500 $. That costs 12 of 1 242 trades. The resting limits of all coins are free in it; with 500 $ and no leverage only one can stand. How often two coins want one at once is not in the stored tables.

**6. Search and bands: the difference holds, the level barely.** 456 cells are in the file.

| | 95 % | widened over the scan |
|---|---|---|
| ladder, difference | +1 828 [912..2 683] | [+362..+3 294] |
| ladder, level | +1 638 [−285..3 398] | [−1 136..+4 412] |
| one order, difference | +908 [623..1 197] | [+426..+1 391] |
| one order, level | +798 [329..1 270] | [+84..+1 511] |

- X picked on two months, read on the third: 1 / 1 / 1.5 %, sum of the differences +830 $ (one limit); 1 / 1.5 / 1.5 %, +1 771 $ (ladder). In 4220 +571 / +923.
- The widening covers this scan only; thousands of cells came before it on the same days.
- One order: without the best 3 coins +516, without the best 10 trades +473. Ladder: +697 / +880.
- **Longs and shorts, one order: L +510 [158..852], widened [−11..+1 031]; S +287 [−177..726].** The rule improves shorts more (+621 [372..909]) than longs (+287 [112..446]); shorts are still not above 0.

**7. В-363: no waiting in minus, but a deeper worst move.** Same exit, mean hold 4.8 → 4.9 s. МПП / МПУ, one limit: 1.22 / −1.18 → 1.64 / −1.37 %; worst 5 % −4.12 → −5.00 (the stop); stops 3.4 → 5.1 % of trades. Ladder 1.33 / −0.95 → 1.75 / −1.11. § 7.3 does not show them, and he asked for them. In its favour: drawdown of one order 438 → 143 $, longest stretch without a new high 76 → 20 days.

**8. Messages: not counted, and the new key cannot answer it.** Binance allows 300 orders in 10 s and 1 200 a minute per account. `keep.tsv` sums pulls and puts by day and coin; the limit is about the busiest 10 s of all coins together. Earlier ladders already peaked at 319–378 in 10 s and 1 405–1 593 a minute without any distance key (`kb/task/TK-1125/latency-msgs/data/h2/h2-tables.md:8-15`, other settings). The edge variant adds no message inside the second.

**Avalanches.** «нет тут надо конкретно разобраться как убрать лавины» is not answered by this rule: his AKE keeps 8 of 9 lots, −379 → −327 $; his POWER 9 of 10, −228 → −198 $ (grid 0).

## Which numbers of the Rust gate decide

| question | number to print | refutes the claim | what is expected |
|---|---|---|---|
| 1 same fills | share of the scan's lots found (same ms, same level): 2 530 on grid 0, 2 666 on grid 500 | below 90 %: the scan is not this rule | ≥ 97 %; the rest named (rung busy, cap, netting) |
| 2 lots not seen | engine-only lots: count, $ real book, by size of position | engine kd=1 minus kd=0 ≤ 0 | above +946 (ladder), +623 (one order); below that «weaker than the look» |
| 2 avalanches | positions with 6+ lots and their $, kd=0 against kd=1 | more of them, or a larger loss than at kd=0 | about 2/3 of the loss left |
| 1 late in everything | a cell where the level is also `kw` late | less than half of the difference left | about 3/4 or more left |
| 8 messages | peak of all coins in 10 s and 60 s: place + move + pull + put | over 300 / 1 200 with one limit a coin and side | unknown |
| 5 deposit | share of one-order fills at whose moment another coin's limit was already resting | one-order dollars with one resting limit at or below +301 $ (the base −111 plus the 412 these days can see) | unknown |

## FIX list (`bank` = `kb/task/TK-1125/macd-exit/hypothesis-bank.md`, master)

1. `bank:337` title → «### 7.3 A limit that keeps its distance: far limits pay, near ones lose (`react10`, `creep2`; critic: FIX, applied; **a Python look, no figure here is a result before the engine repeats it**)».
2. `bank:341` «Nothing has to be faster than W, so it is no race» → «The pull and the put arrive W ms late. The level itself is new every second and is taken to stand 4 ms after the edge: 23 % of the kept lots fill within 200 ms of it. Late in everything is not counted.»
3. `bank:345-352` → add the columns МПП / МПУ and stops: X 0 1.33 / −0.95, 45; 0.75 % 1.59 / −1.06, 41; 1 % 1.75 / −1.11, 40; 1.5 % 2.14 / −1.26, 34. Under the table: «Same exit, hold 4.9 → 5.0 s: nothing is waited out (В-363).»
4. `bank:347` → add «widened over the 456 cells: difference [+362..+3 294], level [−1 136..+4 412]».
5. `bank:358-361` → add L / S (4034 1 %: L +510 [158..852], S +287 [−177..726]; 4220: L +440 [113..749], S +216 [−164..573]), the difference +908 [623..1 197], the widened level [+84..+1 511], and «only a fill holds the deposit; resting limits are free here».
6. `bank:363` → add «X picked on two months and read on the third: +830 $ for one limit, +1 771 $ for the ladder, against the standing one.»
7. `bank:365` → add «His AKE of 28.11: −379 → −327 $, POWER of 12.12: −228 → −198 $.» and strike «lets the strokes pay for the avalanches»: beyond 3 % the ladder loses −380 $.
8. `bank:366` → «**Not § 2.5 again:** 103 of the 1 230 one-order trades stand beside an E1 fill and lose −590 $; the money is on the others. Same number of limits: distance +575, depth from the centre +78, random −69 $.»
9. `bank:367` → strike «the queue; the fill cap» (a fill needs a print beyond the level; the cap cuts 2.2 % of the lots); add «about 2 300 refused lots a phase can be priced again and filled; direction not known».
10. `/data/tk1125/keep-distance/mk.py` → gate b has only the row with `kd=1`. Add its twin `kd=0` with the same `ihs=5;sr=a;sg=0`: the stored 4034 has the sleeping stop and is no base for the difference.
11. `src/wickentry/keep.rs`, `HEAD` and `messages` (branch `t3/tk1125-keep-distance`) → beside the day sums print the account's peak in 10 s and 60 s over all coins and both sides, moves of the level and first placements included; now a first placement is not counted.

## Draft of the registered run

Thesis: «A limit the price creeps up to is filled by a move that goes on; a limit far from the price is filled by a stroke that returns. So a limit stands only while the price is 1 % away.» Against: engine kd=1 minus kd=0 is not above 0, or the edge control does the same as depth.

| cell | base 4034, exit 6/52/21, stop 5 % from the average awake | question |
|---|---|---|
| D0 | `kd=0` | base |
| **D1** | `kd=1;kw=200` | MAIN |
| D2, D3 | `kd=0.75`, `kd=1.5` | neighbours |
| D4, D5 | `kw=50`, `kw=500` | delay |
| **D6** | distance read once, at the edge (new key) | the rule without messages |
| D7 | D1 with the level `kw` late too (new key) | late in everything |
| D8 | `kd=0`, floor 4 % from the centre instead of 2.5 % | control: depth |
| D9, D10 | D1 with a stop of 3 % and 8 % | does it rest on the stop |
| D11, D12 | D0, D1 with `rn=1` (4220) | re-entry on a new impulse (В-361) |
| D13 | D1 and D6 with one resting limit on the whole account | his 500 $ |

Grids 0 and 500 only: the four are the same trades. 48 cells took 62 s of compute a grid, so this is about a minute; the book of the new exits is the long part and only moments not stored are fetched.

**Gates.** (a) `kd=0` = the stored fills lot for lot. (b) table above, row 1. (c) D0 equals the scan's X 0 within 2 % of the lots. A failed gate = no reading.

**Reading, before the run.** Unit: one 500 $ order at a time, real book, longs and shorts apart, the sum as a reference line; МПП / МПУ, stops, drawdown and days to a new high beside it.
- MAIN 1, D1 − D0: 2.8 SE = 412 $ (L 236, S 386); the look has +908. Above 0 → «the engine repeats the scan». Across 0 → «not visible». Never «earns»: the days are seen.
- MAIN 2, level of D1: 2.8 SE = 683 $ against +798; a single side is not expected to be visible (L 498, S 644).
- D6 − D1 inside ±412 → D6 is carried beside D1, as the one that needs no extra messages. D8 − D0 as large as D1 − D0 → the effect is depth, not distance.
- Hold and time in minus printed for every pair; a gain made on a longer hold is said first (В-363).
- The widened band stands in the same line.

## Record lines

- Scope vs owner words: «возможно кстати причина в наивности выставления лимиток» is met: which limits stand decides the sign on these days. «500 одна лимитка» is met except for the margin of resting limits. «лонги надо отделить от шортов» and «используй мпп и мпу тоже» are missing in the one-order table and given here. «как убрать лавины» is not met.
- Speed first: stored tables only, each count under a minute; the Python replay was stopped on the owner's order; the decisive count is one Rust run of about a minute.
- Drop basis: 4 conditions, 1 checked as detectors, 1 only label; 2 reject. Distance ≥ 1 % (ours; 2 299 of 4 881 lots, 834 of 2 076 positions; checked by money in nine bands on two books, not on his episodes; the row without it stands beside) · a book older than 2 s keeps the model price (ours, label, 0.3 %) · LYN out (his) · overlapping later positions (ours, about 1 a phase).
- False positive: one order +798: last quarter 46 %, best month 47 % (December), top 10 trades 41 %, best 3 coins 35 %. Ladder +1 638: 40 %, 44 %, 46 %, 57 %.
- False negative: the edge variant loses 89 $ of 575 (15 %) at even months (+135 +216 +135) and needs no extra message; 0.75 % loses 242 $ of 798 and keeps 266 more trades.
- Cell: the difference is a true plus as a look (widened band above 0, holds on the month left out, beats random and depth); the level is a lead; the reason given in the text («§ 2.5 again») a false plus.
- Stability (VESSELS § 7): by month the one-order difference is +432 +352 +124, three of three; the ladder's is +1 143 +763 −78, two of three.

## Development

**What works and why.** A limit placed where the price already is gets filled by a drift that goes on; a limit 1 % away gets filled only by a stroke, and strokes come back. It shows at every look-back from 50 ms to 10 s, in both books, on both sides.

1. **The distance read once a second, when the ladder is priced anyway (D6).** 85 % of the gain, no pulls, no 200 ms, one line in the engine. First to build.
2. **The rule and E1 on one 500 $ deposit:** different trades. +1 144 $ [479..1 780], +343 +363 +438, L +698 / S +447; against the rule alone +347 [−81..825].
3. **Two strategies:** longs carry the level, shorts gain more from the rule. X for each side by itself.
4. **The upper side:** beyond 3 % the ladder loses. One limit only there, or the rest after a bounce (§ 7.1). Found after the look.
5. **Avalanches:** the rule beside «at most 3 rungs» (+1 418 [248..2 686] in the bank's print) and beside bounce lots.
6. **A longer memory:** 1–3 s ago gives +407 / +432, less exact but slower and cheaper to follow.
7. Outsiders that stay: 0.75 %, 1.5 % (best a trade), depth from the centre as a second axis (by lots +2 482 against +1 289 at random), the 4220 twin.

Not checked: the forward path, messages, margin of resting limits, stops of 3 and 8 %, months outside October – December.
