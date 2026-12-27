# TK-1125 critic: what regime December 2026 is (H-604)

Read: `kb/task/TK-1125/december-regime.md` @ 09a7f5afe with its tables, the reader's output `/data/tk1125/december/out`, `week-dec25.md`, `step-change.md`. Own count from the stored orders, lots, price steps and minute bars. Days: 1 February - 31 July and 1 October - 25 December 2026, no other. Fine step ("the list") unless said, mean of four grids, $ = one 500 $ deposit a grid, a backtest. Gate: sticks 1 322 / 982 / 1 336 / 176, listed coins 97.5 / 64.8 / 48.5 / 48.7 a day, coins of 10 % and more 147 / 147 / 190 / 110 a day - equal to the page.

**FIX, 10 texts. The numbers of the page are right, its main sentence is not. «December 1 - 25» is three different markets in one mean: a crash (3 - 6), a middle carried by one coin (7 - 18) and a silent week (19 - 25). Few trades is not a December trait before the 19th: 1 - 18 December traded 39.7 a week against 41.2 on all other days.**

Scope vs owner words: «я не понимаю почему именно сделок нет по простому мне напиши» asks for the trades; the page answers with what a trade pays. The chain is in its table, the plain sentence is missing. «выяснить что  за режим такой в декабре» - a description, nothing more is proposed here.
Speed first: stored tables and minute bars only, no engine, no lock; ten passes of 10 - 60 s on at most 2 threads.
Drop basis: 4 conditions, 1 checked as detectors (the list by the price step, item 3), 0 only label; the rest are LYNUSDT and the 500 $ deposit (his) and the BABYUSDT lot of 5 June (its loss is not known).
False positive: «more volatile coins than usual» is one day: on 4 December 515 of 521 coins moved 10 % and more. «A trade pays half»: 51 % of the 102 trades are POWERUSDT, and 0.14 of the 0.20 R lost is three big lots a grid.
False negative: «биткоин в даунтренде … not shown to matter»: the median coin lost 47 % since 1 October and that alone took the list from 114 to 53 coins; 38 weeks can show only a rank correlation of about 0.32 and more, so a silent table is not a "no".

Axes: "the list halved" = true. "The list explains the missing trades" = partly. "R is what December lost" = not told apart from chance. "His guess 1 is wrong" = wrong for our list and for the last week.

## 1. Why there are few trades

| a grid | October | November | 1 - 18 December | 19 - 25 December |
|---|---|---|---|---|
| sticks on all coins | 1 322 (299 a week) | 982 (229) | 1 336 (520) | 176 (176) |
| coins in the list, a day | **97** | 65 | **49** | 49 |
| sticks in the list | 523 (118) | 217 (51) | 212 (82) | **19** |
| per 100 listed coins a week | 121 | 78 | 170 | **39** |
| orders sent | 482 | 200 | 198 | 16 |
| filled | 224 (46 %) | 85 (42 %) | 104 (53 %) | **2 (12 %)** |
| trades | 220 (50 a week) | 84 (20) | 102 (40) | 2 |

**Which link broke, against October**
- **November:** two links equally. List ×0.66, sticks of a listed coin ×0.65. Orders and fills as always.
- **1 - 18 December:** the list, ×0.50. The rest was hidden by one coin: POWERUSDT gave 105 of the 212 listed sticks and 52 of the 102 trades. Without it 42 sticks and 20 trades a week - November's level.
- **19 - 25 December:** three links at once. List ×0.50, sticks of a listed coin ×0.32, fills 2 of 16 (the usual share would give 7). POWERUSDT went from 104 sticks in twelve days to 5 in seven. The second push failed outside the list too: 26 % filled against 40 %. No other 7-day window of 248 has under 5 trades.

**Is it only the list?** No. The 96 coins that were the list in October, wherever they stand later:

| sticks a week | October | November | 1 - 18 December, without the 4th | 7 - 18 December | 19 - 25 December |
|---|---|---|---|---|---|
| all sticks of these coins | 92 | 71 | 71 | 52 | 36 |
| of them still in the list | 85 | 16 | 12 | 8 | 12 |

- The coins became quieter: ×0.77 in November, ×0.57 in the middle of December, ×0.39 in the last week. But the larger loss is the exit from the list: of the 69 listed sticks a week lost by November about 48 left with their coins, 21 did not come.
- **Those that left are the ones that move.** A fallen-out October coin gives 144 sticks per 100 coin-weeks, one that stayed 28 (November).
- **«The price, not the exchange» holds by coins, not by sticks.** Of 55 coins 52 left by price. But the three whose step the exchange made coarser in October (AGTUSDT 23 - 24.10, BRUSDT 24.10, QUSDT 30.10; AGTUSDT had risen from 0.026 to 0.088) hold 21 of the 50 fallen-out sticks a week in November and 35 of 79 on 1 - 18 December: 42 - 44 %.

## 2. Why a trade pays half

- **The reference is the two best.** 0.22 R stands against 0.51 and 0.65, but against all other days 0.42, against February - July 0.38. The gap to explain is 0.20 R, not half of 0.51.
- **Not the stops:** at the stop 30 % of trades against 33, won 56 % against 54.
- **Big lots are missing.** Three risks and more: 2.0 % against 4.7 %, that is 2 a grid where 4.8 are due; so few or fewer happen in 14 of 100 (model). They are -0.14 of the -0.20 R. Slip past the stop adds -0.04 (10 % of lots worse than -1.5 R against 6), smaller wins -0.03.
- **One coin:** POWERUSDT 52 trades at 0.14 R, the other twenty coins 0.32 R. December has 3.5 effective coins, the other months 5 - 16. The top coin paid less than the rest in February, March, April and October too.
- **Long 0.55 / short 0.08 is not a side.** 30 and 72 trades. Shorts: BTWUSDT 5 trades at +2.38, POWERUSDT 43 at -0.02, the rest 23 at -0.21. Long less short +0.45 R, by coins [-0.55 .. +1.13]; on all other days +0.03.
- **Told apart from chance? No.** December less all other days, R a trade: -0.20, drawn by coins [-0.51 .. +0.35], by coin-days [-0.46 .. +0.08], by days [-0.43 .. 0.00]. Among the 208 windows of 18 days outside December 16 % pay as little a trade, **32 % make as few $** (they overlap: about 13 separate ones). The page's 13 - 15 of 100 stands beside it as the stricter count. The band by 3-day blocks (-0.32 .. -0.07) has six blocks in it and is not to be used.

## 3. The sticks outside the list

Every contract, no deposit limit, R of a filled lot (95 %, 3-day blocks):

| | fills a week | in the list | fell out of it in the last 30 days, by price | never in it for 30 days | all outside |
|---|---|---|---|---|---|
| February - July | 44 / 77 outside | 0.38 | 0.40 [0.22 .. 0.61] | 0.26 [0.18 .. 0.34] | **0.30** [0.22 .. 0.38] |
| 1 October - 18 December | 37 / 80 | 0.49 | 0.18 [-0.12 .. 0.36] | 0.03 [-0.08 .. 0.14] | **0.08** [-0.05 .. 0.18] |
| 1 - 18 December | 40 / 159 | 0.26 | 0.40 [-0.22 .. 0.74] | 0.02 [-0.20 .. 0.17] | **0.09** [-0.20 .. 0.20] |
| 19 - 25 December | 2 / 35 | - | - | - | 0.07 [-0.50 .. 0.84] |

- **What the 358 outside sticks a week paid: about nothing, but for one night.** 4 December, mostly 22 - 24 h UTC: 426 sticks, 199 fills, +0.24 R. The other 17 days: 210 fills, **-0.05 R**. 190 of these fills came inside two hours; what a 500 $ deposit takes of them was not counted.
- **The step is a mark on both ranges, of different strength.** List less coins never in it: +0.12 R [0.00 .. 0.25] in February - July, +0.46 [0.28 .. 0.65] in October - 18 December. It does not have an edge at 0.01 %: 0.01 - 0.02 % pays 0.46 and 0.27 R, 0.02 - 0.05 % 0.24 and 0.09.
- **Does the list make the strategy die when the market falls? It thins it, it does not kill it.**
  - October - December: median coin -47 %, list 114 -> 53. February - July: median coin -35 %, list 70 -> 54, and the trades did not fall: 44 a week in the first three months, 43 in the last three, R 0.29 -> 0.47.
  - Over the 37 weeks the size of the list carries 7 % of the spread of the listed sticks (in logs), the sticks of a listed coin 93 %. List size with the week's $: 0.35, sticks with $: 0.60.
  - What the exits cost: the October coins, had they been kept, add 18.6 fills a week in November and December at 0.32 R (by coins [0.14 .. 0.66]; the list itself 0.44), two coins hold 64 % of them. The February coins add 16.0 a week at 0.20 R [0.02 .. 0.30] (the list 0.39). Above zero, under the list, on both ranges. A number, not advice: he keeps the list.
  - The arithmetic ahead: from the prices of 25 December the list of 53 becomes 29 if all coins fall 30 %, 75 if they rise 20 %, 121 if they rise 50 % (same steps).

## 4. The weakest claim, and his three guesses

**Weakest:** line 56, "December 1 - 25 earns less because a lot pays less". It joins 102 trades at a normal pace with a week of two trades, and names as the cause the one part that chance can make.

**Second:** line 102, «the opposite». Coins of 20 % and more: 55 a day in the mean; 490 of them stood on 4 December (BTC -10, -14 and -5 % on 3 - 5 December).

| December in pieces | coins ≥ 10 % / ≥ 20 % a day | median day range | alt turnover, $bn | listed sticks a week (without POWERUSDT) | trades, R, $ |
|---|---|---|---|---|---|
| 3 - 6, the crash | 434 / 175 | 17.9 % | 22.3 | 89 (87) | 20, 0.36, 36 |
| 7 - 18 | 126 / 37 | 6.8 % | 11.2 | 85 (24) | 76, 0.18, 68 |
| 19 - 25 | 110 / 26 | 6.4 % | 11.0 | 19 (14) | 2, 1.27, 13 |
| October / November, mean | 147 / 33 | 7.1 / 7.4 % | 16.1 / 13.1 | 118 / 51 | 220 / 84 |

| his guess | page | should be |
|---|---|---|
| «нет монет волатильных» | no, the opposite | **half yes.** In the whole market as usual on 7 - 18 December (31 and 63 % of 12-day windows lower), fewer from the 19th (16 and 5 % of 7-day windows lower). In our list the fewest of all: 19 and 17 a day against 26 |
| «рынок тихий» | half | **yes from 7 December by money:** turnover under 91 - 92 % of the windows. By swings only the last week is a little quiet (30 %). 3 - 6 December was the loudest of all days |
| «биткоин в даунтренде» | so, not shown to matter | **yes, and it reaches us through the list:** cheaper coins, the step too coarse, the list halved. On the number of sticks over the weeks its part is small and not shown |

**Say:** «Монеты с октября подешевели почти вдвое, шаг цены стал для них крупным, и в списке осталось 49 монет из 97. До 18 декабря дыру закрывала одна POWERUSDT: половина всех сделок. С 19-го она замолчала и рынок затих: 19 палок за неделю против 118 в октябре, заявок налило 2 из 16.»

And on the pay: «Сделка заплатила вдвое меньше, чем в октябре: не хватило трёх крупных. На 102 сделках это не отличить от случая.»

**Do not say:** «волатильных монет в декабре больше» (one day); «декабрь теряет на шортах»; «биткоин ни при чём»; «шаг менял не биржа» (three coins, 42 - 44 % of the sticks that left).

## FIX, texts

1. `december-regime.md:56` → "Three markets in one month: a crash 3 - 6, one coin 7 - 18, silence 19 - 25. Trades 1 - 18 December 39.7 a week against 41.2 on the other days; from the 19th two."
2. `december-regime.md:72` → add rows 3 - 6 and 7 - 18 December and a column "without the top coin"; the row 1 - 25 describes none of the pieces.
3. `december-regime.md:74` → "R ×0.48 of October, ×0.53 of all other days; -0.14 of the -0.20 R is three big lots a grid; half of the trades are POWERUSDT". "More fine sticks than November" is that coin.
4. `december-regime.md:76` → "long less short is not told apart (by coins -0.55 .. +1.13)".
5. `december-regime.md:92` → "by coins the price; by sticks 42 - 44 % of what left are three coins whose step the exchange made coarser in October".
6. `december-regime.md:102` → guess 1: half yes, with the median day (134 / 37 on 1 - 18 December, 95 / 25 on 19 - 25; October 103 / 29).
7. `december-regime.md:103 - 104` → guesses 2 and 3 as in item 4.
8. `december-regime.md:108` → add "38 weeks show |rho| of about 0.32 and more only; a week holds 8 - 110 trades".
9. `december-regime.md:125` → add "32 % of the 18-day windows made as few $, 16 % paid as little a trade".
10. `kb/task/TK-1125.md:19` (branch) → the same first sentence as text 1; "19 of 19 lost since November by price alone" with text 5 beside it.

## Next, by rank

1. **H-606 read on the three coins** (AGTUSDT, BRUSDT, QUSDT): what they paid after the exchange changed the step. Stored lots, already under way, no engine. It is the only part of the lost list that is not the market.
2. **The evening count, cleaned.** The page's 0.49 between last week's listed sticks and next week's $: does it hold without the top coin and inside a month? Stored tables, a minute. If it holds, he sees one line on the site: coins in the list, listed sticks of 7 days, share of the top coin. A gauge, no filter.
3. **Storm nights as their own object.** 4 December, 14 April, 23 October, 10 February: what the list and the outside paid, how many orders want the deposit in one hour. Stored lots; it answers what the 500 $ can hold.
4. **Leave R of December alone.** 57 tests are spent; another column on the same 38 weeks finds chance. New days answer it: at 100 trades chance alone moves R by ±0.33, at 300 by ±0.19 (drawn by coin-days), so a gap of 0.20 needs about 300 trades.

## Development

- **What works and why:** the per-coin rate. The money follows the few coins that keep pushing (0.60 of rank with the week's $); the list only sets how many such coins may be seen. The list keeps its worth in both ranges.
- **Kept alive:** the coin that left by price still pushes and pays above zero (0.40 R in February - July, 0.18 in October - December); the 0.01 - 0.02 % belt beside the border (0.46 and 0.27 R). Both wait: the owner has said the list stays.
- **One coin at a time:** in five of the nine periods the top coin holds 20 % and more of the trades, and in five it pays less than the rest. How much of a deposit one coin may take in a day is a question of risk, not of the list.
- **What brings trades back** is seen before they come: prices up, or the exchange making steps finer (34 coins since October, too little so far: 53 coins with the new steps, 52 with those of 1 October).

## Not checked

- Funding, open interest, liquidations: as on the page. The new-day evening count of rank 2.
- Lots outside the list have no deposit limit here, so their $ cannot be added to the list's.
- A coin is "in the list" by the step of the day before and the day's close (the page's rule) for coin-days, by the stick's own price for sticks; they differ by a few sticks a week.
- Windows overlap; the bands by coins and by days treat the four grids as one.

## Reproduce

srv `/data/tk1125/december-critic/`: `px.py` (daily bars out of the minute store), `dl.py` (loaders), `a1.py` (gate, orders), `a2.py` (list, October coins), `a3.py`, `a4.py` (R, chance), `a5.py` (outside the list, the list against the market), `a6.py` (who left, weeks, guesses), `a7.py` (three coins, POWERUSDT, prices), `a8.py` (4 December), `a9.py` (December in pieces); texts beside.
