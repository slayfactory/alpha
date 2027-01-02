# TK-1129 critic: the stop further out (H-662), the year's base, the crowd's wait (2.01.2027)
Read: `t3/tk1129-maker-exit` @ f9947dddc, live record to 10:14 UTC. Owner: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил» · «меня интересует всегда просадка и риск ревард».
Cells: fall % / risk-reward / $, one 500 $ deposit, 1.02 - 31.12.2026, **model** unless live. Their lot tables were gone from srv, so I rebuilt their rule from the older tables (`.rows.tsv`, `.py.txt` beside).

**Best working variant: C, half size in the crowd, our own sale at the level, no stop near it on the exchange: 8.35 / 1.71 / 6 233.** C with the stop at its level (10.84 / 1.70 / 5 879) is behind it on fall, risk-reward and $ on the year, February - July (7.22 / 1.69 / 4 936 against 8.65 / 1.65 / 4 855) and October - 18 December (7.66 / 1.85 / 529 against 10.54 / 1.69 / 345); its fall is smaller in 10 of 11 months.

## 1. The base
- **They are right on both points, I was wrong.** A touched stop that stands sells at its level also where both sales met one print (their 295 lots), and «touched before it stands» is the touch's ms, not the exit's.
- My rebuild of their rule: 10.57 / 1.84 / 3 059 and 13.44 / 1.71 / 5 907. The $ agree within 5 %, the fall does not: one rule dealt three ways gives 10.5 - 11.7 (v4) and 10.8 - 13.4 (C). **A fall difference under about 1.5 points says nothing.**
- **One base: theirs, v4 2 900 ± 300 $, C 5 900 ± 500 $, fall 11 ± 1.5 %** (one error, by days), at 11 ms in the crowd. The stop standing from 5 or 16 ms moves v4 by 130 $ at most, C by -550 at 5.
- Small fault, `late.rs:284,392`: the exact 11 ms lots carry send = signal + 3, so their stop stands from 12 ms, not 9.
## 2. H-662
- By its registered rule the cell fails, rightly read. **«So the stop stays at its level» does not follow**: the row without a stop near the level makes 3 484 | 6 594 $ against 2 904 | 5 879 at no larger fall. By days, raw: +585 ± 135 (v4), +1 193 ± 185 (C); October - December +26 ± 51, +77 ± 76.
- Any stop from 0.25 to 1 % out costs 430 - 620 $ against none, at every distance alike: it sells into the wick. My ceiling of +320 | +680 was for none; the far stop keeps a quarter of it.
- The worse risk-reward is mostly more small wins. v4: 56.5 % won by our own sale, 50.7 % by the stop at its level; won per $ lost 2.12 against 1.89. Show the share won beside R:R.
- Lost in the reader: the far stop sells the whole lot even if our limit has sold a part (against the far stop, size not counted). October - 18 December decides nothing: +123 $ for v4, -13 for C, which holds the same lots.
## 3. The dead line
- The stop at its level buys the tail: worst lot -21 $ for -58 on time, -43 for -63 at 10 s of silence; lots under -20 $ 11 for 78; fall 11.5 for 16.2 %. At 0.5 % out: -63, 15 lots, fall 19.5.
- **The price is above the loss insured**: with every touch of the year silent for 10 s, no stop still makes 3 072 | 7 321 $, more than the level on time. Live, 7 of 944 minutes had prints over 100 ms late. The spare stop 10 % out caps a longer silence near 50 $ a lot.
- «$ rise with silence» is the tape's bounce, not the reader's gift: the prints at +1 s are real, and the engine's correction on stops (about -22 bps) is the right size for a late sale. It peaks between 4 ms and 10 s (3 484, 4 090, 3 072). For the stop at its level it rests on few lots (about 60 touched early in my rebuild).
## 4. The crowd's wait
- Crowd waits 4 | 7 | 11 | 22 ms: v4 5 525 | 4 268 | 3 059 | 2 675 $, C 9 970 | 8 241 | 5 907 at 4 | 7 | 11. One ms is about 350 | 580 $, so ±15 % is ±2 ms.
- **Live, 37 dummies over 294 prints: middle 5 ms, 90 of 100 within 9, mean 6.6 ± 0.9.** Dealt with those waits: v4 4 590 - 4 960 $ (six draws), C 8 790 and 8 950 (two). So 11 ms is too harsh **if a real order waits like a dummy**.
- **Real orders look slower**: entries 6, at most 10, 8 - 13 and 9 - 17 ms; our two sales 8 and 9 ms after the cause. At those waits v4 is about 3 600 $, C 6 900 (a guess from six orders).
- To fix the year to ±15 %: about 45 dummies (37 are in) **and about 20 real crowd orders with the exchange's own stamp, each beside a dummy of the same moment**. The stamp of a resting entry is not written today; that is the first thing to add.
## 5. Development, best first
1. **The crowd's wait** (+1 700 | +2 900 $ if real orders wait like dummies): the stamp above, a few lines in the bot, no pass.
2. **No near stop, our own sale, the spare stop 10 % out** (+580 | +715 $): nothing left to count, a setting. The stop on the exchange is the owner's own order (В-410): his word, with the tail of item 3.
3. **Wick against run at the touch** (ceiling with perfect sight +1 030 | +1 170 $ over our own sale: 8.23 / 1.92 / 4 514, 9.28 / 1.73 / 7 767): prints and crowd of the touching ms against what followed, one pass over the stored touches, about 6 min.
4. **Our sale waits 0.1 - 1 s after the touch, a stop 2 - 3 % out behind it** (+606 | +1 148 $ at 1 s, on both spans; R:R falls to 1.19 | 1.14): one scenario, about 6 min, judged with the share won.
5. **Only calm sends: the largest cut of the fall** (own sale 7.39 / 1.89 / 2 800, 8.07 / 1.67 / 5 608 with half the lots); loses its sense if item 1 says 6 ms. **Stop ahead of the entry: no $ in it** (standing from 5 ms is 130 | 550 $ worse); my earlier path 3 falls.
## Record lines
- Scope vs owner words: fall, risk-reward and $ beside every row; «сколько реально очередь» is answered for dummies, not yet for real orders.
- Speed first: no tape pass, 26 deals in 2 - 3 processes of one thread at `nice 15`.
- Drop basis: 1 conditions, 1 checked as detectors, 0 only label (PS-1583's «R:R no worse»: ours, rejects the cell, punishes small wins). Fix: show it with the share won.
- False positive: the best variant has 10 % of its $ in the last quarter, 21 % in June; top-10 not counted (tables gone).
- False negative: v4 calm only, 1.89 and 7.39 %, costs 684 $ against all its sends.
