# TK-1125 critic: the price step the exchange changed (H-606)

Read: `kb/task/TK-1125/step-change.md` @ dbeb670eb, its tables, `looks/src/stepchange/steps.rs`. Own count from the stored lots of cell 3404, the day steps and minute bars; the page's books came out to the dollar (item 7). Stored lots only: no engine run, no day after 18 December, no closed month.

**FIX, 11 texts. The best working variant is K: a coin the exchange coarsened keeps its old step. February - July 2 563 $ at a fall of 71 against live's 2 141 at 68; October - December 1 074 at 47 against 954 at 52. At an equal fall K is above live on both ranges, by 326 $ and by 217 $.** Against live that reads the step at the send it is +347 and -49 (item 2). Why it pays: the exchange coarsens a coin that has just run up, and that coin goes on being pushed. The unit changed, the coin did not.

**What the page must not say with it:** that October - December «gives +120» for the memory. Half of it is a stale step corrected (+60); the memory itself is +59 [-82 .. 193], from two coins.

Scope vs owner words: «проверь не менялся ли он внутри наших монет или у тех кого отсеяли» is answered for the coins that left; for those that came in the page says 1, by lots it is 29 coins (item 5). «держим правило шага цены не двигаем верно?» - nothing here moves the list, this is a measurement.
Speed first: stored tables only, each pass under two minutes on at most 2 threads, no lock.
Drop basis: 5 conditions, 2 checked as detectors, 3 only label. Checked: the fine step (item 3) and the «false change» filter (item 1). Label: LYNUSDT and the 500 $ deposit (his), the BABYUSDT lot of 5 June (-9 373 $, in no book).
False positive: +422 is a number half seen before the rule was written (the script had shown +391.7 $ left out); April is 49 % of it; the top three coins are 54 % of the memory's $; on October - December AGTUSDT is 64.5 of 74.5 lots.
False negative: «refuted on October - December» stands on a comparison of R with the list, not on money; and on 4.5 $ of fall (item 2). Memory without its four best coins still gives +137 [21 .. 279] on February - July.

Axes: "K brings money on February - July" = holds. "K brings money on October - December" = not against, not shown. "The step is a stand-in for range or turnover" = no. "The memory needs no end" = up to 90 days no decay; past that 25 lots.

## 1. Look-ahead: none that carries the money

- The «false change» filter does read later days. It refused one change in both ranges, GUAUSDT's settlement on 17 December, and no lot of K hangs on it. No step returned within two days, so the blip rule never fired.
- K recounted with only the steps of earlier days:

| $ / fall | February - July | October - December |
|---|---|---|
| live as stored | 2 142 / 68 | 955 / 52 |
| K, the page's (step at the blow) | 2 564 / 71, **+422** | 1 074 / 47, **+120** |
| K, all known the evening before | 2 521 / 67, **+379** [98 .. 708] [95 .. 738] | 1 059 / 47, **+105** [10 .. 213] [-30 .. 339] |
| live as stored + memory known the evening before | 2 558 / 71, **+415** [161 .. 746] [132 .. 774] | 1 074 / 47, **+120** [36 .. 224] [-0 .. 319] |

- (first band by 3-day blocks, second by coins.) The 43 $ and 15 $ between the page's K and the evening's K are mostly listing days (BSBUSDT, STARUSDT, CTUSDT), where no step of yesterday exists.
- The page's K needs the exchange's step read at the send: changes come at 06 - 07 h UTC, inside the trading day. The last row needs nothing new but a memory.

## 2. Who carries the money

**February - July** (K less live with the step in force, on the deposit): ARIAUSDT +121 (45.8 lots a grid), GUAUSDT +63 (41.5), VELVETUSDT +57 (14), ESPORTSUSDT +51 (25), SIRENUSDT +43 (19), 币安人生USDT +28 (4), eleven more +81 together.

| K without the memory of | $ / fall | less live as stored | over live at that fall |
|---|---|---|---|
| nobody | 2 564 / 71 | +422 | +326 |
| ARIAUSDT | 2 443 / 71 | +300 [139 .. 501] | +204 |
| + GUAUSDT | 2 379 / 71 | +237 [78 .. 426] | +141 |
| + VELVETUSDT | 2 323 / 71 | +180 [36 .. 357] | +84 |
| + SIRENUSDT | 2 280 / 71 | +137 [21 .. 279] | +41 |

- **Months:** March -3, **April +206**, May +37, June +76, July +106. Without April's memory +216 [81 .. 385]. May's 50 lots paid only R 0.08.
- **Sides:** long +177 (118.5 lots, R 0.31), short +245 (77 lots, R 0.69).
- **Is it just more trades?** 300 draws of the same number of lots from random other coarse coins: +277 $ [50 .. 483] at a fall of 86. K's +444 at 71 is above 95 % of them in $ and 94 % in $ per fall.

**October - December: what the +120 says alone**

| step | $ / fall | gain |
|---|---|---|
| live as stored | 955 / 52 | |
| the step in force instead of yesterday's | 1 015 / 42 | **+60** [0 .. 176]: live had taken 9 lots, -33 $, on 22 - 29 October by a step that no longer stood |
| + the memory | 1 074 / 47 | **+59** [-82 .. 193] |

- The memory: AGTUSDT 64.5 lots, R 0.22; QUSDT 10 lots, R 0.31; one IRYSUSDT lot displaced, -27 $. Without AGTUSDT the memory gives +16 [-31 .. 60], without both 0.
- Months of the memory: October -51 $, November +100, December +11. Random coarse coins: +15 $ [-128 .. 180] at a fall of 61; K's +59 at 47 is above 73 % of them.
- **So alone it says «not against».** Two coins cannot say more; the unit here is a coarsened coin, and there are 27 coarsenings in all.
- «Short by 49 $ at K's fall» is a fall of 47.0 against 42.5: less than one stop. With the February - July coarsenings carried over (below) the sign turns.

**The hole the page names (coins coarsened before October) can be counted.** Nine coins coarsened in February - July still had the coarse step on 1 October. Remembered, they add 23 lots at R 0.44, 51 $, of which IRYSUSDT 16 lots. K becomes 1 108 $ / fall 43: **+153** [32 .. 311] [-14 .. 404] to live as stored, +93 [-3 .. 204] to the step in force, and 92 $ **over** it at an equal fall. Without IRYSUSDT +75 [-34 .. 194].

## 3. Is K just «coins that ran up and swing wide»

No. By range and turnover the memory's coins look like the list's, but these do not carry the money:

| day before, median | list | memory | coarse, never fine |
|---|---|---|---|
| February - July: range / turnover / over the 30-day low | 41 % / 90 M$ / ×2.6 | 49 % / 95 M$ / ×2.6 | 16 % / 8 M$ / ×1.4 |
| R a lot | 0.36 | 0.47 | 0.28 |
| October - December | 42 % / 141 M$ / ×2.5 | 48 % / 47 M$ / ×2.2 | 14 % / 4 M$ / ×1.2 |
| R a lot | 0.51 | 0.23 | 0.05 |

- **R does not grow with them.** Coarse lots in fifths by range: 0.33, 0.41, 0.25, 0.34, 0.27 and 0.06, 0.00, 0.34, -0.14, -0.04. By turnover 0.35, 0.35, 0.26, 0.24, 0.43 and -0.19, 0.15, 0.23, -0.08, 0.22: no steady slope.
- **Memory against never-fine coarse coins:** +0.19 [-0.02 .. 0.40] and +0.19 [0.04 .. 0.36]; at the same range and turnover +0.22 [-0.02 .. 0.49] and +0.16 [-0.15 .. 0.33]. The sign stays, the bands touch zero.
- **The list against all coarse at the same range and turnover:** +0.02 [-0.16 .. 0.18] and **+0.40** [0.15 .. 0.76]; at the same run-up +0.02 and +0.53. On October - December the step sees something the three measures do not. On February - July it does not sort by R at all.
- **Rules without a memory**, live plus coarse coins as active as the list's middle lot:

| added | February - July $ / fall, over live at that fall | October - December |
|---|---|---|
| **K** | 2 564 / 71, **+326** | 1 074 / 47, **+217** |
| range and turnover | 2 598 / 82, +22 | 987 / 99, -811 |
| range alone | 2 909 / 84, +249 | 972 / 102, -893 |
| turnover alone | 2 714 / 93, -236 | 1 013 / 104, -880 |

K is the only one of the four above live at an equal fall on both ranges. **What the step marks is not found:** it is not range, turnover or a 30-day run-up.

## 4. How long the memory lasts

| days since the coarsening | February - July: lots, R, $ | October - December |
|---|---|---|
| 0 - 1 | 3, 0.85, 13 | 4, -0.89, -18 |
| 1 - 7 | 45, 0.35, 78 | 13, 0.11, 7 |
| 7 - 30 | 57, **0.66**, 188 | 31.5, **0.55**, 86 |
| 30 - 60 | 65.5, 0.34, 112 | 26, 0.09, 11 |
| 60 - 90 | 23, 0.63, 72 | - |
| over 90 | 2, -1.48, -15 | carried from February - July: 23, 0.44, 51 |

| the memory ends after | 7 days | 30 | 60 | 90 | never |
|---|---|---|---|---|---|
| February - July, less live | +56 | +236 | +365 | **+437** | +422 |
| October - December, less live | +22 | +108 | +120 | +120 | +120 |

- No decay up to 90 days on February - July. Days 7 - 30 paid best on both ranges. A memory of a week keeps little of the gain.
- «Without an end» rests on 25 lots, 16 of them IRYSUSDT eight months after its change. Ninety days hold all of the $ that was counted.
- **An end by price costs:** 78.5 of the 195.8 memory lots (R 0.48, 187 $) come after the coin had already returned to the list by price and fallen out again (GUAUSDT, SIRENUSDT, VELVETUSDT). Stopping at the first return leaves +248 [35 .. 556] of +422.

## 5. The other way: a finer step does not let a coin in too early

- 247.8 of the 1 113.75 lots of February - July (29 coins) are in the list only because the exchange had made the step finer. They paid R 0.35, 430 $; the list 0.38.
- By days since the change: 0 - 7 days 15 lots R 0.64; 7 - 30 days 86 lots R 0.30; later 147 lots R 0.35. No early hole.
- Without them live falls to 1 677 $ / fall 57: -443 [-779 .. -174], and 112 $ under live at that fall.
- October - December: 32 lots, 4 coins, R 0.56, 90 $; without them -90 [-206 .. 6].
- The page's «brought one in: 1» counts only changes that crossed 0.01 % at the moment itself. The rest crossed later by price, on the new step.

## 6. For the owner

«Да, шаг держим. Но когда биржа сама укрупняет шаг после роста, монета вылетает из списка, а платит дальше.»

«Помнить её прежний шаг дало +422 $ за февраль - июль и +120 $ за октябрь - декабрь (бэктест); половина второй цифры - просто свежий шаг.»

## FIX (`kb/task/TK-1125/step-change.md`)

1. `:45` → open with K: 2 563 / 71 and 1 074 / 47, over live at an equal fall by 326 and 217 $. Then: «by the rule above» the thesis is not refuted on February - July and refuted on October - December by R a lot; February - July had been partly seen before the rule was written.
2. `:49` → add a row «known the evening before»: +379 [98 .. 708] and +105 [10 .. 213]; say that K as written needs the exchange's step read at the send.
3. `:50` → say that +120 = +60 (yesterday's step corrected, 9 lots) + 59 (the memory).
4. `:51` → add without the top two, three, four coins to live as stored: +237, +180, +137, all bands above zero; October - December without both coins 0.
5. `:52` → add that R 0.233 is AGTUSDT for 64.5 of 74.5 lots, and that the clause asks «as good as the list», not «pays».
6. `:57` → «short by 49 $» rests on 4.5 $ of fall, less than one stop; with the coarsenings of February - July remembered K is 92 $ over.
7. `:93` (the months) → add: April is 49 % of the gain; without April's memory +216 [81 .. 385].
8. `:149` → «brought one in 1» is at the moment of the change; by lots 247.8 (29 coins, R 0.35, 430 $) and 32 (4 coins, R 0.56, 90 $) are in the list by a finer step.
9. `:220` → add: R does not grow with range, turnover or run-up on either range; at equal range and turnover the list is +0.02 and +0.40 over coarse coins, so the step is not their stand-in.
10. `:224` → say that «out» is not what K adds: it stops at the first return by price. GUAUSDT 5 against 41.5 lots, VELVETUSDT 2 / 14, SIRENUSDT 0 / 20, LABUSDT 0 / 6; the other way DEXEUSDT 24.5 / 5.5, ESPORTSUSDT 47.8 / 28. And 23 exits are 22 coins (GWEIUSDT twice).
11. `:266` → replace the limit by the count (nine coins, 23 lots, R 0.44, +153 to live) and add the table of item 4: how long the memory lasts.

## Development

1. **The row for new days, written before them:** step in force + memory of 90 days, beside live, nothing else changed. It is judged by coarsened coins, not by days: 27 coarsenings gave 270 lots. The list itself moves only on the owner's word.
2. **Read the step at the send.** It is a correction, not a new rule: -22 $ and +60 $ on the two ranges, fall 68 → 68 and 52 → 42.
3. **What does the step mark?** A guess, not counted: how far the price has gone since the exchange last set the step. A fine step says «grown a lot since then», over months, which the 30-day run-up does not see. Count: price over the price at the last step change or listing, R by fifths, both ranges; day steps and bars are stored.
4. **The belt 0.01 - 0.02 %.** The December record found R 0.46 and 0.27 there against 0.24 and 0.09 further out. Is K's gain the belt's or the memory's: the same table with the memory's coins apart.
5. **The first week after a coarsening** paid like the list on February - July (48 lots R 0.38) and nothing on October - December (17 lots R -0.13); days 7 - 30 were the best on both (0.66, 0.55). A memory that starts after a week is a row for new days, not a rule: it was seen here.
6. **Range alone** beat live at an equal fall on February - July (+249) and lost on October - December (-893). Keep it as an outsider for a market where coarse coins pay.

## 7. Gate and what was not checked

- Gate: live 2 142 / 1 119.75 trades / 68 and 955 / 406.25 / 52; step in force 2 120 / 1 113.75 / 68 and 1 015 / 398.25 / 42; K 2 564 / 1 304.50 / 71 and 1 074 / 471.75 / 47; K less ARIAUSDT 2 443 / 71. All as on the page within 1 $.
- One lot decides the fall: ARIAUSDT went 0.1 s before its own step change. Counted as after it, the fall of the step-in-force book is 80, not 68. Falls here are good to about one lot (5 - 13 $).
- Item 3 used the lots with 30 days of bars behind them: 2 636 of 3 110 and 1 227 of 1 321. Its split was made with that one ARIAUSDT lot on the memory's side.
- Not checked: the fill of the robot at a coarser step beyond what the stored lots hold; 19 - 25 December (no stored day steps); why the exchange picks the coins it coarsens; the tests of the reader.

## Reproduce

srv `/data/tk1125/step-critic/ms/`: `sl.py` (loaders, deposit, K), `c1.py` (gate, evening before), `c2.py` (coins, months, memory length, finer step), `c3.py` (stand-in), `c4.py` (random coins, first return), `c5.py` (memory carried to October); outputs beside them, October - December of `c2` in `../c2.txt`.
