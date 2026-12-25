# TK-1125 verifier: the mark in the open lot (H-572), `t3/tk1125-mark-open-lot` @ c00a9b7a0, 25.12.2026

**LAND. The losses of L1, L2, L3 and E2 are real, not ours: my own replay gives the same exits and the same sums, and even a row known one second before its stamp does not save L1 or L2. Two readings must change. L4's - 624 is the half size, not the mark: against half of live it is - 4 $ on the tape and + 49 $ by the book. And the row says nothing at all: leaving at the first row known, whatever it says, costs as much as L2.**

Scope vs owner words: «поискать выходы, входы или места, где можно срезать убыток с помощью Марка» - the exits are answered; entries are H-571's. «хотяб верхнюю/нижнюю треть четверть пятую» - the split by thirds is there, but it is hindsight (text 6).
Speed first: my replay of 1 625 lots, 26 ways out, about 80 s on 2 threads; four lots by hand from the public files, 1 min. No engine run.

Own code, nothing of the project's crates: srv `/data/tk1125/vq-ol/` (`src/main.rs`, `out.txt`, `lots.tsv`, `hand.py`). Fine step, $ a grid, tape = the first print of the exit's own side, unless said. Rows marked * are mine, made after looking: they attack, they are no result.

## 1. The replay

- 1 625 lots, all twelve ways out: 1 620 - 1 625 exits a way are equal in ms and price. The few others: my colour turns in another ms on 2 lots (CTUSDT).
- Sums on the lots both have: L1 + 396 on losers, - 849 on winners; L2 + 486 / - 1 000; L3 + 59 / - 167; L4 + 406 / - 1 064; E1 0 / - 13; E2 + 386 / - 857. The same as the page.
- **Which live.** - 408 / - 495 / - 109 / - 624 / - 13 / - 457 are differences from live by the **tape**, 1 310 $, not from 948.87. By the book, from 948.87: - 408 / - 477 / - 111 / - 392 / - 12 / - 440, controls - 398 / - 431 / - 437 / - 353 / - 8 / - 318.

**Four lots by hand**, prints from Binance's public daily files, not from the run's store:

| lot | what live did | what the rule did |
|---|---|---|
| MAGMAUSDT short, fill 1790956751532 at 0.35428 | **won**, colour, 0.3487, + 1.6 % | **L1 cut**: row + 1 468 ms, mark 1.07 % against, the futures in that second 0.66 % **for** us; out 0.35245, + 0.5 % |
| EVAAUSDT long, 1795532485144 at 2.2387 | won, 2.2819, + 1.9 % | L1 cut: row + 2 859 ms, mark 2.05 % against, the futures 0.23 % for us; out 2.259, + 0.9 % |
| GTCUSDT short, 1791799206034 at 0.19824 | stopped, 0.2092, - 5.5 % | L1 saved: row 34 ms before the fill, known 61 ms after; out 0.2042, - 3.0 % |
| IRYSUSDT long, 1792783641379 at 0.34033 | stopped, 0.33396, - 1.9 % | L4: stop touched at + 1 930 ms, left at + 2 719 on the row of + 2 621; out 0.336 |

Side, ms and price are the study's own (the study takes the run's slippage off the print).

## 2. The attack

- **Time of the row.** Used: stamp + 95 ms, then 4 ms of flight. Known later (250 ms) L1 is - 562 *. Known at its stamp - 216 [- 433; - 12] *. Known a whole second **before** its stamp - 177 [- 402; + 45] *, L2 - 287 [- 525; - 62] *. So lateness costs L1 about half, and the best forecast there could be still loses. The «no» is about the idea.
- **Direction.** Right: "against" = the mark's move against the lot. The opposite sign is no gain either: L1 - 16, L2 - 196 *.
- **Flight and price.** 4 ms, the first print of our own side, the lot's own slippage. By the book the losses are the same but for L4.
- **Does a cut free the coin?** The study keeps live's lots. A cut frees the coin for 7.6 s a lot. In all that time 9 blows of 5 % a grid begin for L1, 15 for L2, and the run already has orders at 7 - 8 of them: an open lot does not lock the coin. At live's 3.2 $ a lot this is under 50 $. The freed **deposit** is counted: + 45 $ of L1, + 19 of L2, + 34 of L4.
- **L4 at half size.** Paired with half of live on the same lots:

| | tape | book |
|---|---|---|
| L4 less half of live | - 4 [- 37; + 31] | + 49 [- 5; + 114] |
| its control less half of live | + 23 [- 22; + 72] | **+ 89 [+ 20; + 168]** |

  At live's fall L4 is 1 299 $ against 1 310 by the tape, 1 071 against 949 by the book. So L4 is not a loss of 624; it is about nothing by the tape and perhaps a little by the book, and the futures' move does it as well or better than the mark. One band off zero among some 50 looks: a lead, no result. The hard stop at two distances with no ask: 647 $, fall 25.5, against 655 and 16.1 for half of live *: worse.
- **L3** fires only after a capped row by its formula: it takes the index of the row before, and off the cap that gives the row before itself. It tests the cap, not a forecast. The first bullet does (perfect knowledge a second ahead): no gain.

## 3. Cell and control

Read rightly: the mark is not shown to tell more than the futures' own move. How far that goes:
- The two leave on the same lots: 78 of 100 (L1), 93 of 100 (L2). Lots where only the mark speaks: 24 a grid, - 40 $; only the futures: 39, - 28 $.
- Seen at 80 of 100 only from about 205 $ (L1) and 141 $ (L2) (the study's own `diffs.tsv`). A smaller edge is not excluded.
- **The harder control *:** leave at the first row known after the fill, whatever it says: - 511 [- 837; - 228]. L2 less this: - 3 [- 86; + 81]; L1 less this: + 58 [- 83; + 215]. The sign and size of the row are not seen to add anything. What costs is leaving 8 s early.
- E2 «worse than its control» (- 99 [- 184; - 12]) leans on lots the freed deposit lets in: on the lots of live - 68 [- 150; + 13].

## 4. CI

GC and Quality on c00a9b7a0: success, both.

## Texts, ready to paste (`mark-open-lot-result.md`)

1. **Bullet «L4 beside half of live by arithmetic»**, replace: "**L4's - 624 is the half size.** Against half of live on the same lots (verifier): tape - 4 $ [- 37; + 31], book + 49 [- 5; + 114]; its control + 23 [- 22; + 72] and + 89 [+ 20; + 168]. A lead for the futures' move, not for the mark."
2. **«Count»**, "the 500 $ deposit refuses 0 of them (179 of every contract)" -> "the 406 are the lots live's 500 $ let in; at least 27 of four grids more were refused and come in under the rules (+ 45 $ a grid of L1, + 34 $ of L4); of every contract 179 a grid are refused."
3. **«Every contract»**, "the futures' own move cuts it as much or more, except L4" -> "... except L2 (76.9 against 79.7)".
4. **«Why»**, add: "Leaving at the first row known, whatever it says, costs - 511 $ [- 837; - 228], L2 - 514 on the same lots: the row's sign adds nothing seen, the price is leaving about 8 s early. A row known a second before its stamp still loses: L1 - 177 [- 402; + 45], L2 - 287 [- 525; - 62] (verifier, after looking)."
5. **«What to try next»**, 2 and 3 are answered (verifier, after looking, tape): "2. The hard stop at two stops with no ask, half size: 647 $, fall 25.5, half of live 655 and 16.1: no. 3. L2 only while the lot is in minus: - 219 $ [- 375; - 82], the futures' control - 260: no."
6. **«Where in the stick»**, first line, add: "The tip is known only afterwards: the table says where the money goes, not which lot to cut."
7. **«Fine step»**, under the table: "Differences are from 1 310 $ (tape); from 949 $ (book): L1 - 408, L2 - 477, L3 - 111, L4 - 392, E1 - 12, E2 - 440."

LAND t3/tk1125-mark-open-lot c00a9b7a0a213a7c528d3667aa56242e0ba2a655
