# TK-1125 critic: the quiet long line and the assembly (H-610, H-611)

Read: `kb/task/TK-1125/long-line.md` @ b1f3c3f39 with its tables, `looks/src/longline/`. Own count from the stored lots of cell 3404, orders, walked exits and minute bars. No engine run, no day after 18 December, no closed month.

**FIX, 11 texts. The best working variant is the page's line with one word changed: a long outside the list on a coin that stood still not «the day before» but in the last 4 hours before the stick (minute closes within 10 %).** Beside live in one 500 $ deposit, without the half:

| $ / fall | February - July | October - 18 December |
|---|---|---|
| live | 2 142 / 68 | 955 / 52 |
| + quiet the day before (the page) | 3 349 / 84 | 1 065 / 63 |
| **+ still in the last 4 hours** | **3 341 / 64** | **1 242 / 54** |
| less live | +1 199 [853 .. 1 566] | **+288 [88 .. 502]** |

Why it pays: the coin has just left a standstill in one second, nobody has pushed it before, and the price comes back. After hours of swinging the same stick is one of many and does not pay. The page's T+Q (3 368 / 63 and 1 108 / 43) holds on February - July and is not told from zero on October - December.
**The caveat that decides:** I found the 4 hours after seeing both ranges, among 60 rules. It passes the drawn labels (item 1), but only new days can say it.

Scope vs owner words: «развести лонг и шорт» is done, on their own coins. «держим правило шага цены не двигаем верно?» - the list stays as it is; still, the line puts money on coins his step rule leaves out, so it needs his word (item 6). «сниженная позиция» at a 5 % stop holds: every lot is sized to 5 $ at its stop.
Speed first: stored tables and minute bars, nine passes, each under two minutes on 2 threads, no lock.
Drop basis: 7 conditions, 4 checked as detectors, 3 only label. Checked: the 20 % border and the side (item 1), coins without minute bars (item 3), the 500 $ deposit (refused quiet lots: 15 at R 0.22 and 53 at R 0.25). Label: LYNUSDT, the BABYUSDT lot, the list's step.
False positive: +154 on October - December: the half was chosen there, and a lucky pick of the group alone shows 115 $. 80 of its 246 lots are one day, 4 December UTC (the evening of 5 December, his time).
False negative: «October - December does not survive twice the exit cost» is true of «quiet the day before» and false of «still in the last 4 hours»: +236 $ at twice, +80 $ at five times.

Axes: "the long line brings money on February - July" = holds. "Quiet the day before is why" = not shown (p 0.22). "The money of the thin coin is not real" = not found.

## 1. What is left when nothing is judged where it was picked

| lever | picked on | judged on | $ |
|---|---|---|---|
| T alone | October - December | February - July | +109, fall 68 → 58 |
| T on top of Q | the same | the same | **+25**, fall 84 → 63 |
| Q, the border by R a lot | October - December (under 10 %) | February - July | +739, fall 77 |
| Q, the border by $ at an equal fall | October - December (under 40 %) | February - July | +1 510, fall 87 |
| Q, the border by R a lot | February - July (under 5 %) | October - December | +85, fall 52 |
| Q, by $ | February - July (every long outside) | October - December | +291, fall 85: 310 $ **under** live at that fall |

- **Drawn labels** (side and range move between coin-days, the best of 30 rules taken each time, 1 500 draws). Quiet long against the mean lot outside the list: z 1.94 and 0.69, both ranges p **0.22**. The best drawn rule shows 154 $ and 115 $ over the mean by luck alone.
- **So of +1 227 about +1 070 is left, of +154 about +40.** February - July is money (z 5.2 against zero by days), but «any long outside the list» makes most of it: R 0.35 for all of them, 0.48 for the quiet.
- K is not in T+Q. Judged on October - December it adds 100 $ to it (Kc, 1 108 → 1 208).
- **«Still in the last N hours»** by the same test, 60 rules (5 borders, 6 windows, 2 sides): 4 hours under 10 % z 4.73 and 2.65, both 5.22 against 2.55 for the 95 % of the drawn best; none of 2 000 draws reached it.
- 21 of the 30 long rules are above live at an equal fall on both ranges, 0 of the 30 short ones. Picked on October - December the rule is this one: +1 306 over live at the fall on February - July. Picked on February - July it is «60 minutes under 15 %»: +158 $ on October - December, 65 $ under live at that fall.

| closes' range before the stick, long outside: lots, R | 0 - 5 % | 5 - 10 | 10 - 20 | 20 - 40 | over 40 |
|---|---|---|---|---|---|
| last 4 hours, February - July | 154, **0.87** | 174, **0.62** | 223, 0.26 | 203, 0.27 | 284, 0.00 |
| last 4 hours, October - December | 48, **0.97** | 53, **0.35** | 118, -0.24 | 116, 0.15 | 169, 0.07 |

- The page's quiet lots split by it: still 4 hours R 0.80 and 0.69 (227 and 68 lots), not still 0.22 and **-0.05** (282 and 178 lots).

## 2. Is the money real

- **One step past our price.** Lots whose worst price in their whole life was one step past the entry: 15 of 508, 144 $ (12 % of the line), and 5.5 of 246, 57 $ (30 %). A print one step past means the whole level at our price was taken, ours with it, if the order stood in time. The queue is not the risk; the moment of arrival is.
- **The arrival.** February - July: 299 of 508 lots filled within 10 ms of the order's arrival made 1 179 of 1 217 $. October - December: 54 lots, 59 of 189 $.

| 8 ms instead of 4 | February - July | October - December |
|---|---|---|
| live's list | 2 147 → 1 412 $ (-34 %) | 1 015 → 585 (-42 %) |
| quiet the day before | 1 217 → **561** (-54 %) | 189 → 187 |
| still 4 hours | 1 206 → 641 (-47 %) | 328 → 345 |

- (no deposit; about 1 % and 6 % of the 8 ms lots have no 4 ms stick beside them and are left out of the last row.)
- **Size.** 100 $ a lot: the page's line +435 and +35 $, still 4 hours +423 and +98. Our lot is 2.5 - 3.4 % of the money within 1 % at the exit; nothing to add.
- **The exit cost is measured, not assumed:** October - December 983 of 983 lots by the stored book (4 on a frozen one), February - July 1 998 of 2 034, 36 charged. The median lot pays 0 - 1 bps; the mean of 18 and 33 is a tail: 5 % of lots hold 75 % and 57 % of it, nearly all stops.
- «Twice» is a stress, not a price. The page's line dies on October - December at 1.7 times the measured cost, on February - July at 6 times. Still 4 hours dies at 6.5 and 10 times.
- Without the first-ms fills: page's line +927 and +37, still 4 hours +1 000 and +217.

## 3. The day before

- It is a finished UTC day, known at the stick. No quiet lot had a part day; 15 of 508 lots are within 30 days of the first bar, none on a listing day; 1 and 8 lots are in a coin's last week.
- **A hole:** 167 outside longs of February - July (37 coins: ZKJUSDT, DEGOUSDT, DAMUSDT ...) have no day before, their minute bars end on 11 December 2025. They are in no quiet or loud row, while the list takes such coins (78 lots, R 0.56). They paid R 0.17: all of them in the line would add about 140 $ and bring R from 0.48 to about 0.40. A robot will meet such coins.
- The reader asks the bars from two days before the range: 31 January, a closed day, gave the class of 8 loud lots of 1 February. No quiet lot, no $ of the line.

## 4. Why the long and not the short

- **The refuting count** is long less short on the same quiet coins: +0.29 [0.05 .. 0.54] and +0.19 [-0.13 .. 0.50]. Not refuted, October - December not shown. Still 4 hours under 5 %: +0.57 [0.18 .. 0.98] and **+1.51 [0.88 .. 2.19]**.
- **«Quiet» as a state, the same coins:** quiet day before less loud day before +0.21 [0.03 .. 0.40] and -0.18 [-0.46 .. 0.07]. The day before does not carry over to October - December.
- **«The coin falls alone» is not the reason.** October - December: alone (the median coin within 0.2 % in that minute) 126 lots R 0.07, with the market down 110 lots R 0.22. February - July 472 lots R 0.46 and 27 lots R 0.54.
- The bounce is not bigger (the page has it). The difference is how often the stop is hit and what the rest earns: February - July stopped 46 % against 50 % of the loud longs, the rest R 1.66 against 1.40.
- **Not a few coins, a month, an hour or funding** on February - July: 102 coins up and 62 down, without the ten best 682 $; six months up; every four hours of the day R 0.30 - 0.61; within a minute of a funding stamp 16 lots, R -0.07. **On October - December a few coins:** 68 up, 73 down, without the ten best -89 $ (still 4 hours: +68).

## 5. The half on Q's own lots, and the risk

- **The half hurts them on February - July:** the line's part goes from 1 196 to 1 118 $ (`assembly.tsv`). October - December 122 → 174 on the deposit, but on the 188 lots whose half is stored, dealt or not, -31 $: +93 on those that ended stopped, -124 on the rest. What it buys is a smaller fall: 84 → 63, 63 → 43.
- Beside still 4 hours on October - December: no half 1 242 / 54, on all about 1 186 / 45, on the list alone about **1 219 / 44** (the half of a quarter of the line's lots is not stored, counted without it). February - July not counted lot by lot.
- **Worst lot** -21.6 $ (HEIUSDT, filled in the first ms, closed 13 ms later) and -18.2; the list has -23.7 and -17.4. Loss over 7.5 $: 6 % and 8 % of the line's lots, the list 5 % and 8 %. The half does not touch the worst lot. Still 4 hours: 3 % and 7 %.
- **Several at once:** at most 2 and 3 lots are open in a grid, the deposit of 500 $ at 316 $ a lot is the cap. Worst hour -52 against live's -37, and -24 against -24.
- **The market falling:** minutes when the median coin lost 0.5 % and more: 11 lots R 0.33, 98 lots R 0.19. 25 May 19 lots, 3 coins, -19 $; the evening of 5 December 67 coins, 46 lots dealt, +40 $. It did not hurt; such days are few, 6 and 8, and most of the lots are one evening.

## 6. For the owner

«Лучше всего рядом с живой стратегией работает лонг на монете вне списка, которая последние 4 часа стояла: +1 199 $ за февраль - июль и +288 $ за октябрь - декабрь, провал почти тот же (бэктест, 500 $).»

«Список по шагу цены не трогаем, это вторая строка рядом. Правило найдено задним числом, проверять на новых днях.»

I agree that Q does not move the list. But it trades coins the list was made to leave out, so the line starts on his word, not as a detail of the assembly.

## FIX (`kb/task/TK-1125/long-line.md`)

1. `:32` → T+Q is the best row of the page; October - December is not told from zero. Beside it the row «still in the last 4 hours», marked as found after the fact among 60 rules.
2. `:48` → after paying for the pick about +1 070 and +40; the quiet group against the best of 30 drawn ones p 0.22.
3. `:48` → the half was chosen on October - December; judged on February - July it adds 25 $ to Q and takes the fall from 84 to 63.
4. `:50` → «stood still the day before» → «stood still before the stick»: by the day before the same coins give +0.21 and -0.18; still 4 hours 0.80 / 0.69, not still 0.22 / -0.05.
5. `:50` → the half costs the line 78 $ on February - July; it pays by the fall alone.
6. `:11` → say that 167 lots of 37 coins have no minute bars in 2026 and are in no class, R 0.17.
7. `:74` → 80 of the 246 lots of October - December are that one evening.
8. `:86` → add: fills within 10 ms of the arrival made 97 % of the line's $ on February - July; at 8 ms the line loses 54 %, live's list 34 %.
9. `:89` → the exit cost is measured (983 of 983 lots by the book); the line dies on October - December at 1.7 times it.
10. `:104` → «the coin falls alone» is not why: October - December alone R 0.07, with the market down 0.22.
11. `:155` → 31 January, a closed day, was read for the day-before class of 8 loud lots; move the first day or drop them.

## Development

1. **Write the row before new days:** live + long outside the list, closes of the last 4 hours within 10 %, no half and half on the list alone. 101 lots in 79 days were offered: about nine a week. Everything else as live.
2. **The windows are a slope, not a number:** 60 minutes, 4, 8 and 24 hours, today: 21 of 30 rules agree. Take one now and do not tune the border on the seen days.
3. **The same stillness inside the list** sorts on February - July (long 0.99 under 5 %, 0.16 over 40 %) and less on October - December (0.67, 0.48). Not a filter; a candidate for size: a full lot on a still coin, less on one that swings.
4. **The short of a still coin does not pay** (0.29 and -0.54). The short earned outside the list where the coin had swung over 40 % in 4 hours on February - July (248 lots, R 0.37), not on October - December (-0.02). Keep it as an outsider.
5. **Speed:** on February - July fills within 10 ms made 97 % of the page's line and 88 % of still 4 hours; on October - December 31 % and 28 %. The 1 s life of the order beside this line is the next cheap row; stored lots exist.
6. **The 37 coins without bars:** the reader can take the range from the tick store instead; then the line is whole.

## 7. Gate and what was not checked

- Gate: live 2 142 / 68 / 1 119.75 and 955 / 52 / 406.25; live + quiet 3 349 / 84 and 1 065 / 63 (the page 3 343, 1 064); quiet lots 508.50 and 245.75; its mean cost 18 and 33 bps.
- The half: exact on October - December from stored takes. For February - July only the page's sums are used: by the best price of a lot I get 200 $ too much, takes in the first 8 ms are not real.
- Not checked: our place in the queue on a live book, the coins without bars by their own ticks, 19 - 25 December, the assembly's Z rows, the reader's tests.

## Reproduce

srv `/data/tk1125/long-critic/`: `bars.py`, `roll.py` (minute bars), `q.py` (lots, orders, costs, deposit), `g1.py` (gate), `c1.py` (picks, drawn labels), `c2.py` (cost, arrival, day before), `c3.py` (why), `c4.py` (risk, 8 ms), `c5.py`, `c6.py` (still hours), `c7.py`, `c8.py` (cost border, the half); outputs beside them.
