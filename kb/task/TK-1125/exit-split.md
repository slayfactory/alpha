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
