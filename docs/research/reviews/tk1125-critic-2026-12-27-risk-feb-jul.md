# TK-1125 critic: the risk set on February - July 2026 (H-601)

Read: `kb/task/TK-1125/risk-set-feb-jul.md` @ 07a43b782 with its tables, `risk-set.md`, `flight-feb-jul.md`, `new-days-freeze.md` § 4, `spec-v8-draft.md`, `site-feb-jul.md`. Own count from the stored passes and walks. Days: 1 February - 31 July and 1 October - 18 December 2026, no other. All $ are a backtest on the fine step unless said, mean of four grids (nearly the same trades, not four proofs), one 500 $ deposit a grid. Bands 5 / 50 / 95 %, 3-day blocks, 4 000 draws, row and live drawn together.

**FIX, 9 texts. «ну так она же лучше всех сейчас» is right about risk and wrong about money. LST has the best pluses over minuses and the smallest five deepest falls of the eight rows on both stretches; live makes more $ on both. On the new days the fall is cut by the take, the ratio by the 1 s life; the size cut earns nothing there.**

L = order life 1 s, S = size by the $ behind the extreme, T = take of 2.5 % on half. LS = without the take, LST = all three («Меньше риска» on the site).

Scope vs owner words: «ну так она же лучше всех сейчас» and «хочу все знать о спеке вот этой "меньше риска"» - the page answers yes / yes by one ratio, he asks "best"; the $ he gives up and the part of each lever are missing (texts 1 - 4). «только если пробуешь не упарывайся жестко»: no new cell, no engine run asked here.
Speed first: stored passes and walks only, no engine, no lock; 8 lot files and 6 readings in about 25 min on 2 threads of a busy srv, then passes of 10 - 60 s.
Drop basis: 7 conditions, 4 checked as detectors (fine step - the other critic of 27.12; 60 s of quiet, 1 s of life, size border - here), 0 only label; the rest are LYNUSDT and the 500 $ deposit (his) and the BABYUSDT lot of 5 June (its loss is not known). The size border does not detect: lots it cuts earn 0.33 R, lots it leaves 0.40 R, +0.07 [-0.11 .. +0.25].
False positive: of LST's 1 990 $ the best month (April) holds 28 %, the last three months 58 %, the ten best lots 10 % (live 17 %); of its 323 $ over live at an equal fall about half is March (without March +162 $).
False negative: the take alone on live makes 2 245 $ at a fall of 58 $, the only row above live by $ there (+104, band -46 .. +254), and on the seen days 950 against 949 $ at 42 against 52 $; it was never put to him as a row of its own.

Axes: "less risk" = true plus, on both stretches. "Best of all" = true by risk, false by $. "The set of three" = two levers carry, one rides along. "The fall is halved" = a seen-days size.

## 1. «Best of all now»

| | live, Feb - Jul | LS | LST | live, Oct - Dec | LS | LST |
|---|---|---|---|---|---|---|
| $ | **2 141** | 1 930 | 1 990 | **954** | 924 | 912 |
| largest fall, $ | 68 | 72 | **53** | 52 | 32 | 32 |
| five deepest falls, $ | 60 | 53 | **37** | 40 | 26 | **21** |
| $ for 1 $ of the largest fall | 31.5 | 26.9 | **37.6** | 18.3 | 28.9 | 28.5 |
| live made smaller to that fall, $ | 2 141 | 2 256 | 1 667 | 954 | 582 | 582 |
| pluses over minuses | 1.82 | 2.18 | **2.58** | 1.95 | 2.54 | **3.07** |
| lots of 3 risks and more | 46 | 37 | 8 | 24 | 20 | 4 |

- **By $ - no.** LST less live: -151 $ [-398 .. +98] on the new days, -42 on the seen; LS less live -211 [-386 .. -35], that loss is shown. Nobody of the three beats live by $.
- **By $ for the fall - yes for LST, no for LS.** LST over live at an equal fall: +323 $ seen, draws +843 [+370 .. +1 267], every draw above zero. LS -326 $, draws +254 [-464 .. +753]: not told apart.
- **The price of the smaller fall is the big trade.** Lots over 10 $: live 2 611 $, LST 896 $; the best lot 90 -> 49 $.
- **How big is the smaller fall?** One path says 53 / 68 = 0.78. The draws say 0.53 [0.35 .. 0.74], 7-day blocks 0.63 [0.39 .. 0.79]. The gap has a name: live's 68 $ is a lucky order of days (middle draw 79), LST's 53 $ an unlucky one (middle 42). 42 of LST's 53 $ are five KOMAUSDT stops of one evening, 5 April; without the coin 38 against 68 $, 0.57. Tell him the 0.78.
- **What each stretch may say.** Seen days: the levers and the borders were picked there, so they say only which way. February - July: L, S, T and LST were frozen before the look, so LST is a clean yes. LS was added after the eight rows were read; its row is a reading beside. Three readings of one row changed the charge of lots without a book, not the row: ×1.39, ×1.41, ×1.42, all yes - no choice hides there.
- My model before this look: fall about 0.7 of live's [0.5 .. 1.0], $ 0.9 [0.7 .. 1.1], ratio ×1.25. Measured 0.78, 0.93, ×1.42.
- **Every contract** (BABYUSDT lot out): live 5 026 $ / fall 123, LST 4 474 / 57. The same sentence, stronger: +2 146 $ at an equal fall.

## 2. Which lever does it

February - July, 4 ms. L is the engine's own 1 s cell (gate: 2 047 $ / 74 / 820 trades, equal to `flight-feb-jul.md`); T, LT are the joined lots with the size cut undone. The seen-days column is the warm reading of `risk-set.md` (live 949 $; the table of item 1 has the page's 954).

| row | $ | to live, band | largest fall | five deepest | pluses over minuses, × live | $ for 1 $ of fall | seen days: $ / fall |
|---|---|---|---|---|---|---|---|
| live | 2 141 | | 68 | 60 | 1.82 | 31.5 | 949 / 52 |
| L | 2 047 | -94 [-248 .. +56] | 74 | 55 | ×1.17 [1.11 .. 1.24] | 27.5 | 884 / 42 |
| S | 2 011 | **-130 [-230 .. -35]** | 73 | 54 | ×1.02 [1.00 .. 1.05] | 27.7 | 986 / 50 |
| **T** | **2 245** | +104 [-46 .. +254] | 58 | 47 | ×1.13 [1.08 .. 1.19] | 38.4 | 950 / 42 |
| LS | 1 930 | -211 [-386 .. -35] | 72 | 53 | ×1.20 [1.13 .. 1.28] | 26.9 | 915 / 32 |
| **LT** | 2 110 | -31 [-249 .. +184] | 56 | 39 | ×1.37 [1.28 .. 1.49] | 37.9 | 891 / 34 |
| ST | 2 099 | -42 [-238 .. +162] | 56 | 46 | ×1.15 [1.09 .. 1.23] | 37.6 | 960 / 37 |
| LST | 1 990 | -151 [-398 .. +98] | 53 | 37 | ×1.42 [1.31 .. 1.55] | 37.6 | 905 / 32 |

- **The take cuts the fall.** Every row with it stands at 53 - 58 $, every row without it at 68 - 74 $. It turns 55 losers a grid (-210 -> +87 $), and takes 536 $ from 237 winners.
- **The life lifts the ratio,** by dropping 300 trades that earn 0.06 R each. On the fine step it does not cut the largest fall on the new days; on every contract it does and for nothing: 5 058 $ at 95 against 5 026 at 123.
- **The size does not carry.** Fine step: -130 $, no smaller fall. LT less LST: +119 $ [+34 .. +210] at a fall ×1.02 [1.00 .. 1.15]. On the seen days, where its borders were picked, it gave +38 $. On every contract it cuts the fall 123 -> 110 $ for 468 $; at an equal fall that is +60 $. It may still be right as an insurance against a thin book; then call it that, with its price.
- **On the seen days the parts stood the other way:** there life and size together cut the largest fall and the take added nothing to it. One lever of the fall that holds on both stretches: T (42 / 52 and 58 / 68).

**LS or LST, by the flight** (LST less LS, $; then largest fall, five deepest, ratio):

| flight | Feb - Jul: $ | fall LST / LS | five deepest | ratio LST / LS | Oct - Dec: $ | fall LST / LS | ratio LST / LS |
|---|---|---|---|---|---|---|---|
| 4 ms | +60 [-87 .. +209] | 53 / 72 | 37 / 53 | 2.58 / 2.18 | -10 | 32 / 32 | 3.05 / 2.52 |
| 5 ms | -23 [-167 .. +119] | 64 / 74 | 45 / 54 | 2.39 / 2.15 | -39 | 33 / 33 | 2.51 / 2.30 |
| 6 ms | -65 [-199 .. +71] | 58 / 67 | 38 / 49 | 2.34 / 2.14 | -44 | 35 / 36 | 2.27 / 2.11 |
| 8 ms | -22 [-158 .. +109] | 54 / 81 | 41 / 52 | 1.86 / 1.73 | -88 | 30 / 33 | 1.94 / 2.00 |

- **By $ the choice turns between 4 and 5 ms on the new days;** on the seen days LS is ahead from 4 ms on. No difference on the new days is told apart from zero. **By risk it does not turn** up to 8 ms on the new days; on the seen days it turns at 8.
- So for him: **LST, with LS as the switch he already has.** The seen-days rule "at 8 ms the set for a slower line is LS" is not repeated: at 8 ms LST gives up 22 $ of 1 193 and falls 54 against 81 $, ratio ×1.07 [1.01 .. 1.15]. At 8 ms the question is open, not closed for LS.

## 3. The two clocks («таймер мне совсем не нравится»)

**1 s of life is not a trait of the period.** Live's lots by the time from the first print of the stick to the fill:

| filled | Feb - Jul: lots, R, $ | Oct - Dec: lots, R, $ |
|---|---|---|
| to 50 ms | 626, **+0.62**, 1 940 | 213, **+0.72**, 766 |
| 50 ms - 1 s | 195, +0.11, 106 | 73, +0.33, 120 |
| later | 300, +0.06, 96 | 120, +0.11, 64 |
| to 50 ms less later than 50 ms | +0.54 [0.39 .. 0.68] | +0.53 [0.28 .. 0.82] |

- The edge stands at about 50 ms, not at 1 s; between 50 ms and 1 s any clock reads alike. 1 s was not fitted to a peak. **What the clock measures: was the limit taken by the same push that made the stick.**
- A shorter clock is not better money. S + T with 50 ms: 1 876 $ / fall 42 / ratio 3.24 (seen 804 / 30 / 3.76); against 1 s the ratio is ×1.26 [1.14 .. 1.39], $ -113 [-263 .. +24], $ for the fall ×0.99 [0.77 .. 1.66]. Read after the fact on both stretches.
- **The state in its place:** the order stands while the push that made the stick still prints and is taken back at its first pause. Its form is H-602's turn, known before the send; the size of the return was tried and does not tell (H-502).

**60 s of quiet guards a real thing, at a place nobody fitted.** Lots by the time since the previous order's stick on the same coin and side:

| | Feb - Jul | Oct - Dec |
|---|---|---|
| 60 - 300 s after | 154 lots, +0.14 R | 60 lots, +0.19 R |
| later | 966 lots, +0.42 R | 346 lots, +0.52 R |
| difference | -0.28 [-0.55 .. -0.02] | -0.33 [-0.57 .. -0.03] |

- The second stick of one wave pays a third of the first, on both stretches. But a longer timer is not the cure: 300 s gives 2 030 $ at a fall of 98 on the new days, 892 at 37 on the seen (lots dropped, freed places not refilled). The first is worse, the second better: that number would be a hack.
- The state is «the first stick of a wave on this side», not a number of seconds. Two states were tried on the seen days without a gain at an equal fall (`quiet-state.md`, `quiet-state-2.md`). So keep 60 s and call it a timer.
- A stick within 60 s after one on the other side: -0.14 R on the new days, +0.55 on the seen. That is a trait of a period; do not touch it.

## 4. Where a trader falls in

1. **The take's queue - the weakest place.** The model fills it by a print one step beyond, nobody ahead. If the price must go further than the take by 0.1 / 0.25 / 0.5 %, only 13 / 30 / 58 of 430 takes are lost, but $ for the fall against live goes ×1.19 -> 1.17 / **1.01** / 0.98; the ratio holds (×1.39 / 1.36 / 1.31), the five deepest 37 -> 37 / 39 / 41. The advantage in the largest fall hangs on 30 fills. The arrival ms paying nothing: 1 969 $, 56.
2. **One coin, one evening.** Five KOMAUSDT stops on 5 April are 42 of the 53 $ and hold the worst lot (-23.7 $ on 5 planned). None of the three levers touches it: nothing in the set counts tries on one coin.
3. **Past the stop.** 239 $ of LST's 1 261 $ of minuses lie past the plan (live 513 of 2 613).
4. **Empty book.** The BABYUSDT lot of 5 June, -9 373 $ by the walk, is in the set as in live. The size cut reads the book before the send, not at the exit. A 500 $ deposit could be gone with «Меньше риска» on.
5. **March.** LST less live is +119 $ in March and -270 $ in the other five months together. Without March: 1 833 against 2 103 $, fall 53 / 67, at an equal fall +162 $. The fall is not larger than live's in any of the six months.
6. **Not one coin, not one day in $:** without the three best coins 1 581 against 1 620 $ (at a fall 53 against 94), without the best five days 1 632 against 1 669.
7. **Shorts pay for it:** LST less live -169 $ [-323 .. -12] on shorts, +18 on longs. On the seen days it was the other way (shorts +87, longs -130). No side to be chosen by it.

## 5. What to say

May be said: «По риску да, по деньгам нет. Февраль - июль, мелкий шаг, бэктест: "Меньше риска" 1 990 $ при провале 53 $, "Сейчас" 2 141 $ при 68 $. Если "Сейчас" торговать меньшим объёмом до того же провала - 1 667 $. Октябрь - декабрь: 912 против 582 $.»

May not be said: «лучше всех» with no «по риску» beside it; «провал вдвое меньше» (seen days; on the new ones 53 against 68); «проверены все три рычага» (the size did not carry); «без тейка тоже прошло, провал меньше» (72 against 68).

**Next, the cheapest:** the take's place in the queue. For the 430 takes a grid on the new days: the $ standing at the take's price at its arrival and the $ traded there before the price leaves, from the stored books and tape by the stored Rust reader; no engine, no new day. Bar before the count: LST stays above live made smaller if a take fills only after all that stood ahead of it.

## FIX, texts

1. `risk-set-feb-jul.md:5` → put before «LS: yes, LST: yes»: "By $ live stays first: 2 141 against 1 990 (LST, -151 [-398 .. +98]) and 1 930 (LS, -211 [-386 .. -35])".
2. `risk-set-feb-jul.md:5` → "LS yes" is a yes of the ratio alone: at its own fall live makes 326 $ more; say it in the same line.
3. `risk-set-feb-jul.md:29` → add the table of the eight rows (item 2) and one line: "the take cuts the fall, the life the ratio, the size neither: -130 $ [-230 .. -35]".
4. `risk-set-feb-jul.md:26` → add the price: lots over 10 $ 2 611 -> 896 $, the best lot 90 -> 49 $.
5. `risk-set-feb-jul.md:38` → "just outside the band" needs its reason: live's 68 $ is under its middle draw (79), LST's 53 $ is 42 $ of one coin's evening; tell the owner 0.78, not the draws' 0.53.
6. `risk-set-feb-jul.md:102` → add: "LST less live: March +119, the other five months -270; at an equal fall +323, without March +162".
7. `risk-set-feb-jul.md:127` → add: "the set does not remove this lot; no lever of it guards the exit from an empty book".
8. `risk-set-feb-jul.md:164` → add the take's weak place: 0.25 % further and the $ for the fall equal live's (×1.01).
9. `risk-set.md`, «The take on a late clock» → beside the 8 ms rule: "February - July: LST less LS -22 $, fall 54 against 81, ratio ×1.07 [1.01 .. 1.15]; the rule is not repeated, the choice at 8 ms is open".

## Development

- **What works and why.** The take pays a part out while the bounce is still the answer to the push; it needs no forecast and lost no $ on live on either stretch. The life leaves only orders filled by that same push.
- **LT beside LST** (life and take, full size): 2 110 $ at 56 against 1 990 at 53. Seen days 891 at 34 against 905 at 32. A row to be written before the next new days, not a swap now: it was read after the fact.
- **T alone on live,** for the owner who will not give up $: the same money on both stretches at 0.81 and 0.86 of the fall.
- **The size as insurance on every contract only,** where thin books are; on the fine step leave it out or show its price.
- **Tries on one coin.** Five stops of one evening are the set's largest fall. A state («the last stick on this side was not bought back») belongs to new days; the seen days have had two such states.
- **H-602 in place of the 1 s,** read inside the set: does the turn at the send keep the +0.5 R that the 50 ms edge shows. If so the clock goes, as he wants.
- **Outsiders kept alive:** LS for a line of 8 ms and slower (seen days), a take closer than 2.5 % on a slow line, a life of 50 ms (the best ratio on both stretches, 3.24 and 3.76, for 6 - 11 % less $).

## Not checked

- T and LT are joined, not run by the engine; a freed deposit is dealt again, a freed order place is not refilled. L by the same way equals the engine's cell within 2 $.
- The previous stick in item 3 is a stick that got an order; one without a bounce is not seen.
- The size cut and the take on every contract by lever: only S, ST, LS, LST were read there.
- 39 of 2 260 coin-hours have no book at the vendor; those lots go uncut. For 5, 6, 8 ms 10 - 14 coin-hours were read from the vendor into memory, nothing was written to a shared store.

## Reproduce

srv `/data/tk1125/risk-set-critic/`: `run2.sh` (lots and readings, `alpha-wickentry` and `alpha-look` of `/data/tk1125/site-fj/bin/`), outputs `fj/`; `n.py 1` (rows and bands), `n4.py` parts 2 and 4 (months, coins, the life), `n.py 3` (take, size, sides), `p5.py` (flights), `q.py` (60 s and 50 ms, both stretches), `r.py` (a shorter life in the set), `w.py` (March, KOMAUSDT, LT); texts beside. Gate: 4 ms live 2 141.19 $ / 1 119.75 trades / 68.06, LS 1 929.86 / 71.71, LST 1 990.19 / 53.00 - equal to the page.
