# TK-1125 H-603: where the first part leaves, and how much of it

Owner: «попробуй потестить разные места / допустим первый выход там где 0 по гистограмме / также разные сплиты объёма где первый выход на треть, твой вариант и мой / еще какие нибудь варианты. посмори» · «середина это 0 да. смена цвета» · «таймер мне совсем не нравится» · «желатеьно соотношение 1к1.5 или 1к2 или даже 1к3».

## Plan (written and pushed before any number, 27.12)

**Names.** h = the histogram of MACD 12 / 104 / 42 on 250 ms bars of the lot's grid (the engine's `MacdState`, bars and warm-up of `src/wickentry/macd.rs`; the grid offsets of cell 1504: 125 / 187 / 0 / 62 ms for grids 0 / 250 / 500 / 750). Z1 = the first bar from the fill's bar on at which h crosses zero to our side; W = the first bar after it that is weaker than the bar before (today's exit); Z2 = the first bar after Z1 at which h is back at or over zero. A part that leaves at a bar leaves at the bar's close + 4 ms, taker, at our own side's print with the engine's 2 ticks against. No clock anywhere.

**Thesis.** A lot that dies flashes back 1 - 3 % first, and a part sold there pays for the stop. The histogram's zero comes when the flash has become a wave, so a part sold there costs less of the big winners and saves fewer quick deaths than a fixed per cent.

**Lots and bases (added 27.12, before any number of this page).** The whole surface is read on two bases: the live book (cell 3404's lots, one clock 4 / 4, no size rule) and LS (the 1 s life with the size by the book). Fine step, 500 $ a grid, mean of the four grids (the same lots), 1.02 - 31.07 and 1.10 - 18.12 apart. All exits at the raw print's price (the engine's). One row of the live base was already seen: the verifier of the risk row read the take alone at 2.5 % on half (2 250 $, fall 58 $ against live's 2 141 / 68 on February - July; 954 $ and 42 against 954 / 52 on the seen days).

**Rows.**
1. The first part's place: a limit at 2 / 2.5 / 3 %; at a third and at a half of the stick's largest 1 s move; at 1 / 1.5 / 2 R (R = the lot's stop distance); Z1; Z1 only when the price there is in plus after fees. The rest leaves at W.
2. The first part's share: 1/3, 1/2, 2/3, all.
3. After the first part: the stop stays, or goes to the entry price plus fees from two flights after the part's first fill.
4. Half at W and the rest at Z2; thirds 2.5 % / Z1 / W; thirds Z1 / W / Z2. A rest that waits for Z2 keeps its stop; how long it waits is printed.
No other rows. The limit is the existing take: sent at the news of the fill, filled only by a taker's print a whole price step past it, no more than the printed $, maker fee.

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

93 rows and 6 long/short mixes read, each on 2 books, 2 stretches, and (rows) 3 deposits. Picks are candidates on seen days. Tables: `exit-split/` (`feb-jul-4ms.tsv`, `oct-dec-4ms.tsv`, `feb-jul-6ms.tsv`, `feb-jul-8ms.tsv`).

Cells below: $ / largest fall $, 500 $ a grid. «Today» = the whole lot on the colour. Live book, 4 ms, print price.

| deposit | exit | Feb - Jul | Oct - Dec |
|---|---|---|---|
| long | today | 1 350 / 36 | 671 / 29 |
| long | **half at 1.5 R, rest on the colour** | 1 306 / 27 | 557 / 23 |
| short | today | 1 597 / 48 | 688 / 44 |
| short | **two thirds at 2.5 %, rest on the colour** | 1 618 / 33 | 689 / 35 |
| short | all at 2 R | 1 737 / 33 | 671 / 38 |
| both | today | 2 958 / 52 | 1 310 / 34 |
| both | half at 2.5 % (LST's take, no size) | 2 900 / 38 | 1 237 / 32 |
| both | **long half 1.5 R + short two thirds 2.5 %** | 2 917 / 37 | 1 228 / 30 |

- Short: more $ and a smaller fall than today's exit on both stretches. Long: a smaller fall, $ -3 % and -17 % (the second is told apart: -114 $, band -205 .. -42).
- Both in one deposit: splitting long and short adds little over one half at 2.5 % (+17 / -9 $, fall -1 / -2).
- **Why it pays** (mix, Feb - Jul): the first part fills on 50 % of lots and takes +2.4 % of the move (2 365 $ of 2 917); the rest on the colour catches +0.23 % on what is left (552 $). Oct - Dec: 954 $ at +2.45 %, 274 $ at +0.33 %. Today's exit catches +0.87 % / +1.08 % on the whole lot.
- **Third against half** (2.5 %): a third 2 912 / 42 and 1 257 / 32; a half 2 900 / 38 and 1 237 / 32. A third keeps a little more $, a half cuts more fall on Feb - Jul.
- **Zero (Z1)** does not cut the fall (52 and 32 - 33): at the zero the price stands already +1.7 % from the entry at the median (quartiles 0.0 .. 3.2), and a lot that dies is gone before it. Half W and rest Z2 the same (52 and 39; median wait 12 - 17 s).
- **Stop moved to the entry** after the first part: no smaller fall, fewer $ (half at 2.5 %: 2 819 / 37 and 1 167 / 35).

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

At 8 ms the cut of the live book's fall is gone (50 - 58 against 53; LS: 30 - 32 against 42, still cut). Oct - Dec at 6 / 8 ms was not run: the seen days' runs at those flights were not kept.

### The exit walked through the vendor's book

The project's own method: the book at the print's ms, never better than our side's print (a stale level cannot pay what the tape no longer does). Days before 15.09 have no snapshot: their books were warmed from 90 min of changes (exit moments on a warm-up with a break: 14 %). No book: 2 % of February - July orders, 0.2 % of October - December. The order's arrival instead of the print changes about 2 % at most.

| live, both | Feb - Jul: $ / fall / mean of 5 deepest | Oct - Dec |
|---|---|---|
| today, print | 2 958 / 52 / 44 | 1 310 / 34 / 30 |
| today, walked | 2 643 / 54 / 48 | 1 202 / 37 / 32 |
| mix, print | 2 917 / 37 / 33 | 1 228 / 30 / 26 |
| mix, walked | 2 696 / 54 / 39 | 1 146 / 36 / 29 |

**The caveat.** Walked, the $ are 6 - 11 % lower, and on the live book in February - July the largest fall no longer differs between the rows (53 - 57; a lot of -30.8 $ whose first part never filled is in each). Partial exits still make the five deepest falls smaller (39 against 48, 29 against 32), and by less than at the print's price. LS walked keeps the cut of the largest fall on February - July (30 against 45), not on October - December (19 against 20).

## Counts and how

Reader `alpha-look risk-set --stage split` (`looks/src/riskset/split.rs`, `exitwalk.rs`); the engine's histogram and bars (`macd.rs`). Stored runs of the one-clock cells, no engine turn. Walk past 500 price steps: 5 % of orders, the rest at the last level. Server glue `/data/tk1125/exit-split/` (`run.sh`, `run-6.sh`, `run-8.sh`, `run-w.sh`). Not read by a verifier or a critic.
