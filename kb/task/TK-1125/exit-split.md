# TK-1125 H-603: where the first part leaves, and how much of it

Owner: «попробуй потестить разные места / допустим первый выход там где 0 по гистограмме / также разные сплиты объёма где первый выход на треть, твой вариант и мой / еще какие нибудь варианты. посмори» · «середина это 0 да. смена цвета» · «таймер мне совсем не нравится» · «желатеьно соотношение 1к1.5 или 1к2 или даже 1к3».

## Best working variant

**Every $ on this page stands on the engine's old post-only rule: it refuses a send by the last print, an exchange by the quote (H-621 repairs it, `kb/task/TK-1125/post-only.md`, branch `t3/tk1125-post-only`). The $ of every row will move; the order of the rows is not recounted.**

**The long sells half at 1.5 R and the short two thirds at 2.5 %, the rest on the colour: 2 300 / 50 against today's 2 141 / 68 (February - July) and 962 / 40 against 954 / 52 (October - December), $ / largest fall, 500 $ a grid.** In the set (1 s life, size by the book, limit at the stop, the still line whole): 3 360 / 46 and 1 300 / 30. These are the critic's count (`exit-split-critic/`, record `docs/research/reviews/tk1125-critic-2026-12-27-exit-split.md`), on stored lots, days already seen; the row is a pick among 93, the side (short) is the finding.

Why: one dying lot in five first gives 2.5 %, and what is sold there the stop no longer sells into a thin book. Caveat: the part must stand 8 ms after the fill (at 16 ms the half at 2.5 % makes 2 101 / 67 and 881 / 41). Next: a sign that is in time for the dying lot (`early-sign.md`, H-617).

## Plan (written and pushed before any number, 27.12)

**Names.** h = the histogram of MACD 12 / 104 / 42 on 250 ms bars of the lot's grid (the engine's `MacdState`, bars and warm-up of `src/wickentry/macd.rs`; the grid offsets of cell 1504: 125 / 187 / 0 / 62 ms for grids 0 / 250 / 500 / 750). Z1 = the first bar from the fill's bar on at which h crosses zero to our side; W = the first bar after it that is weaker than the bar before (today's exit); Z2 = the first bar after Z1 at which h is back at or over zero. A part that leaves at a bar leaves at the bar's close + 4 ms, taker, at our own side's print with the engine's 2 ticks against. No clock anywhere.

**Thesis.** A lot that dies flashes back 1 - 3 % first, and a part sold there pays for the stop. The histogram's zero comes when the flash has become a wave, so a part sold there costs less of the big winners and saves fewer quick deaths than a fixed per cent.

**Lots and bases (added 27.12, before any number of this page).** The whole surface is read on two bases: the live book (cell 3404's lots, one clock 4 / 4, no size rule) and LS (the 1 s life with the size by the book). Fine step, 500 $ a grid, mean of the four grids (the same lots), 1.02 - 31.07 and 1.10 - 18.12 apart. All exits at the raw print's price (the engine's). One row of the live base was already seen: the verifier of the risk row read the take alone at 2.5 % on half (2 250 $, fall 58 $ against live's 2 141 / 68 on February - July; 954 $ and 42 against 954 / 52 on the seen days).

**Rows.**
1. The first part's place: a limit at 2 / 2.5 / 3 %; at a third and at a half of the stick's largest 1 s move; at 1 / 1.5 / 2 R (R = the lot's stop distance); Z1; Z1 only when the price there is in plus after fees. The rest leaves at W.
2. The first part's share: 1/3, 1/2, 2/3, all.
3. After the first part: the stop stays, or goes to the entry price plus fees from two flights after the part's first fill.
4. Half at W and the rest at Z2; thirds 2.5 % / Z1 / W; thirds Z1 / W / Z2. A rest that waits for Z2 keeps its stop; how long it waits is printed.
No other rows. The limit is the existing take: sent at the news of the fill (it stands from the fill + 8 ms; at + 16 ms the half at 2.5 % makes 2 101 / 67 and 881 / 41 on the usual ruler), filled only by a taker's print a whole price step past it, no more than the printed $, maker fee.

**Gate.** No first part, and half at 2.5 % with the stop staying, equal the stored LS and LST at the raw print's price lot by lot on both stretches.

**Columns.** $, % of 500 $, largest fall, mean of the five deepest, minuses, pluses over minuses, mean win over mean loss, won %, worst lot, lots over 10 $, long / short, how often each part filled, h at Z1 as per cent from the entry.

**Reading.** A surface, not a winner. A row chosen on one stretch is read on the other, both ways, with paired 3-day bands against no first part and against half at 2.5 % of the same base; the number of rows looked at is said. «Better» = fall and minuses no worse than half at 2.5 %'s and $ above it, on the same base, on both stretches; else what each place buys and what it costs.

**After the surface.** For the best place of each kind (per cent, share of the stick, R, zero) only: flights of 6 and 8 ms, and the exit walked through the vendor's book.

## Added 27.12, after the first read of the 87 rows, before the numbers of these

Owner: «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «я думаю что можно попробовать развести лонг и шорт».

- Long alone and short alone are read each with a 500 $ deposit of its own; «all» is the two in one deposit.
- Six rows one step beyond the edges where the surface was best (the first part; stop stays; rest at W):
  - 3R, all the lot: past 2R, where short took the most $.
  - 3R, a half: the same place with a rest.
  - 1.5 %, all the lot: nearer than 2 %, where short had the most $ per $ of fall.
  - 1.5 %, a half: the same place with a rest.
  - The stick's whole largest 1 s move, all the lot: past a half of it.
  - The stick's whole largest 1 s move, a half: the same place with a rest.
- Mixed rows (longs by one plan, shorts by another, one deposit): long 1.5R 1/2 or 2/3 with short 2.5 % 2/3, 2R all, stick/3 2/3, 3R all, 1.5 % 1/2. The pick is a candidate on seen days; every row and mix read is counted.

## Results (27.12, a backtest)

Gate: no first part, and half at 2.5 %, equal the stored LS and live lot by lot on both stretches (0 lots apart; also at 6 and 8 ms). The first build had the bar offsets of grids 250 and 500 swapped; the gate caught it.

93 rows and 3 long/short mixes read (those of the tables: long 1.5 R half with short 2.5 % two thirds, long 1.5 R half or two thirds with short all at 2 R; the plan's mixes with short stick/3 two thirds, 3 R all and 1.5 % half were not computed), each on 2 books, 2 stretches, and (rows) 3 deposits. Picks are candidates on seen days. Tables: `exit-split/` (`feb-jul-4ms.tsv`, `oct-dec-4ms.tsv`, `feb-jul-6ms.tsv`, `feb-jul-8ms.tsv`).

Cells: $ / largest fall $, 500 $ a grid, live book, 4 ms. **Three prices of the same exit** (the critic's count, `exit-split-critic/r2.txt`): the **usual ruler** (never better than the last print of our side in that ms: the floor, the base every other page reads on); **by the order's arrival** (the fair reading: our order was there before the print's ms or came inside it); the **page's walk** (never better than the exit's own print: the ceiling). The «print» tables of `exit-split/` are the engine's price and 2 ticks, higher still.

| both sides | usual Feb - Jul | usual Oct - Dec | by arrival F - J | by arrival O - D | page's walk F - J | page's walk O - D | ratio mean plus / mean minus, usual |
|---|---|---|---|---|---|---|---|
| today | 2 141 / 68 | 954 / 52 | 2 281 / 67 | 998 / 51 | 2 737 / 53 | 1 225 / 36 | 1.57 / 1.53 |
| third at 2.5 % | 2 207 / 61 | 950 / 42 | 2 325 / 59 | 986 / 39 | 2 729 / 42 | 1 181 / 36 | |
| half at 2.5 % | 2 250 / 58 | 954 / 42 | 2 357 / 57 | 986 / 39 | 2 736 / 38 | 1 166 / 36 | |
| two thirds at 2.5 % | 2 294 / 53 | 950 / 42 | 2 390 / 52 | 978 / 39 | 2 743 / 38 | 1 143 / 36 | |
| **long half 1.5 R + short two thirds 2.5 %** | 2 300 / 50 | 962 / 40 | 2 399 / 49 | 991 / 36 | 2 766 / 37 | 1 159 / 34 | 1.29 / 1.19 |
| all at 2 R | 2 551 / 49 | 915 / 54 | 2 640 / 48 | 952 / 53 | 2 957 / 39 | 1 111 / 36 | |
| a third at the zero | 2 118 / 67 | 914 / 52 | 2 255 / 66 | 959 / 51 | 2 715 / 53 | 1 187 / 35 | |

A part's $ counted at its own ms (critic's count): every October - December fall of a row with a part is 1 - 2 $ higher than the table shows (a third 42, a half 42, two thirds 42; the long/short row 40).

(The page's walk here is its cap on the project's books; on the vendor's levels today reads 2 643 / 54 and 1 202 / 37, section «walked» below.) A third at 2 R keeps today's ratio (1.58 and 1.55) with a smaller fall: 2 268 / 60 and 940 / 45.

| one side alone, own deposit, usual ruler | Feb - Jul | Oct - Dec |
|---|---|---|
| short today | 1 192 / 57 | 429 / 68 |
| short two thirds at 2.5 % | 1 306 / 45 | 501 / 49 |
| short all at 2.5 % | 1 348 / 47 | 537 / 46 |
| long today | 933 / 80 | 572 / 33 |
| long half at 1.5 R | 999 / 41 | 478 / 29 |

- **Short:** 41 of 91 rows are better than today in $ and in fall on both ranges; long alone and both together none. The row itself is by chance in 11 and 7 % of redraws, the best of all rows in 48 and 54 %: the side is the finding, the exact row a pick. Short keeps its cut at any delay (a part standing at + 16 ms or at + 1 s).
- **Long** pays for its part in October - December: -94 $ (-192 .. -13), the fall 33 to 29; in February - July it halves the fall (80 to 41).
- **The mix over the half at 2.5 %** (usual ruler): +50 $ (-16 .. +116) and +8 (-22 .. +38), fall -9 and -2 $; beside the set +53 (+1 .. +105) and +16 (-11 .. +44). Its cost: the ratio falls from 1.57 and 1.53 to 1.29 and 1.19.
- **Why it pays** (print price, mix, Feb - Jul): the first part fills on 50 % of lots and takes +2.4 % of the move (2 365 $ of 2 917); the rest on the colour catches +0.23 % on what is left (552 $). Oct - Dec: 954 $ at +2.45 %, 274 $ at +0.33 %. Today's exit catches +0.87 % / +1.08 % on the whole lot.
- **Third against half** (2.5 %, print): a third 2 912 / 42 and 1 257 / 32; a half 2 900 / 38 and 1 237 / 32.
- **Zero (Z1)** is too late for the lots that die: 1.2 and 1.5 % of the stopped lots live to see it (they live 0.4 - 0.5 s at the median, the zero comes after 8 s). The +1.7 % median price at the zero of the tables counts lots stopped before it; of the lots still open it is +2.6 and +2.7 %. The `z1_share` (1.000) and `h_z1_*` columns of `exit-split/` count every lot for the same reason; the reader now counts open lots only. Half W and rest Z2 the same (median wait 12 - 17 s).
- **Stop moved to the entry** after the first part: no smaller fall, fewer $ (half at 2.5 %, print: 2 819 / 37 and 1 167 / 35).

### Best place of each kind, against half at 2.5 % of the same base ($ / fall / minuses)

| row | live Feb - Jul | live Oct - Dec | LS Feb - Jul | LS Oct - Dec |
|---|---|---|---|---|
| half at 2.5 % (the reference) | 2 900 / 38 / -1 729 | 1 237 / 32 / -647 | 2 476 / 30 / -971 | 1 146 / 19 / -312 |
| per cent: 2/3 at 2.5 % | 2 890 / 38 / -1 719 | 1 209 / 32 / -646 | 2 444 / 30 / -961 | 1 124 / 19 / -310 |
| share of the stick: 2/3 at a third | 2 805 / 31 / -1 541 | 1 133 / 30 / -604 | 2 387 / 25 / -846 | 1 079 / 15 / -282 |
| R: 2/3 at 1.5 R | 2 894 / 37 / -1 667 | 1 171 / 28 / -653 | 2 452 / 25 / -927 | 1 105 / 15 / -314 |
| zero: 1/3 at Z1 | 2 921 / 52 / -2 085 | 1 272 / 33 / -760 | 2 527 / 44 / -1 238 | 1 186 / 19 / -408 |

«Better» by the rule above (fall and minuses no worse, $ above, both stretches): none on live «both»; live short 2/3 at 2.5 %; LS both: 1/3 at a third of the stick; LS long 1/3 at 2 %; LS short all or 2/3 at 2.5 %.

### Chosen on one stretch, read on the other (most $ per $ of fall; live)

| deposit | chosen on Feb - Jul -> Oct - Dec (today; half) | chosen on Oct - Dec -> Feb - Jul (today; half) |
|---|---|---|
| both | 2/3 third of stick: 1 133 / 30 (1 310 / 34; 1 237 / 32) | 2/3 at 1.5 R: 2 894 / 37 (2 958 / 52; 2 900 / 38) |
| long | all at 1.5 R: 444 / 18 (671 / 29; 570 / 29) | 1/3 at 1.5 R, stop to entry: 1 271 / 29 (1 350 / 36; 1 296 / 30) |
| short | all at a third of stick: 639 / 41 (688 / 44; 689 / 35) | 2/3 at 2.5 %: 1 618 / 33 (1 597 / 48; 1 603 / 33) |

Paired 3-day bands (live, $): mix against today -41 (-208 .. 132) and -82 (-193 .. 13); against half +17 (-33 .. 68) and -9 (-31 .. 13). Short 2/3 at 2.5 % against today +21 (-113 .. 153) and 0 (-61 .. 67).

### Six rows past the edges

3R, 1.5 % and the stick's whole move, half and all. None wins on both stretches: 3R all gives more $ on Feb - Jul (3 218 / 52) and fewer on Oct - Dec (1 240 / 34); 1.5 % gives fewer $ on both. The surface ends inside its first edges.

### A slower line (February - July; live, both)

| exit | 4 ms | 6 ms | 8 ms |
|---|---|---|---|
| today | 2 958 / 52 | 2 904 / 56 | 2 110 / 53 |
| half at 2.5 % | 2 900 / 38 | 2 725 / 47 | 2 010 / 56 |
| mix (long 1.5 R, short 2.5 %) | 2 917 / 37 | 2 688 / 47 | 1 989 / 58 |
| 2/3 at a third of stick | 2 805 / 31 | 2 620 / 46 | 1 979 / 50 |

At 8 ms (print price, both sides together) the cut of the live book's fall is gone (50 - 58 against 53; LS: 30 - 32 against 42, still cut); the short alone keeps its cut with the part standing at + 16 ms and at + 1 s (4 ms exits). Oct - Dec at 6 / 8 ms was not run: the seen days' runs at those flights were not kept.

### The exit walked through the vendor's book

The book at the print's ms, never better than the exit's own print (a stale level cannot pay what the tape no longer does). This is not the project's cap, which is the last print of our side in that ms: the page's walk is the ceiling, the usual ruler (2 141 / 68 and 954 / 52) the floor, by the order's arrival 2 281 / 67 and 998 / 51 between. Days before 15.09 have no snapshot: their books were warmed from 90 min of changes (exit moments on a warm-up with a break: 14 %). No book: 2 % of February - July orders, 0.2 % of October - December. The order's arrival instead of the print changes about 2 % at most.

| live, both | Feb - Jul: $ / fall / mean of 5 deepest | Oct - Dec |
|---|---|---|
| today, print | 2 958 / 52 / 44 | 1 310 / 34 / 30 |
| today, walked | 2 643 / 54 / 48 | 1 202 / 37 / 32 |
| mix, print | 2 917 / 37 / 33 | 1 228 / 30 / 26 |
| mix, walked | 2 696 / 54 / 39 | 1 146 / 36 / 29 |

**The walked caveat.** Walked, the $ are 6 - 11 % lower, and on the live book in February - July the largest fall no longer differs between the rows (53 - 57). That rests on one short of -30.8 $ whose first part never filled, in each row. The lot is not named: the page keeps no lots and its warmed books are gone from the server; on the project's books no short of these rows loses more than 20 $ (POWERUSDT, 26.02 12:22, a 342 $ lot, -20.0 $). On the usual ruler the mix cuts the fall from 68 to 50 and from 52 to 40. Partial exits still make the five deepest falls smaller (39 against 48, 29 against 32), and by less than at the print's price. LS walked keeps the cut of the largest fall on February - July (30 against 45), not on October - December (19 against 20).

## Counts and how

Reader `alpha-look risk-set --stage split` (`looks/src/riskset/split.rs`, `exitwalk.rs`); the engine's histogram and bars (`macd.rs`). Stored runs of the one-clock cells, no engine turn. Walk past 500 price steps: 5 % of orders, the rest at the last level. Server glue `/data/tk1125/exit-split/` (`run.sh`, `run-6.sh`, `run-8.sh`, `run-w.sh`). Read by a critic (27.12, FIX, 9 texts, applied above); and by a verifier (RETURN for texts, repaired: `docs/research/reviews/tk1125-verifier-2026-12-27-exit-split.md`).
