# Two settings of the MACD exit (H-465): amendment 1, before any run and before registration (22.12.2026)

What was seen: after the protocol was written, one pass of phase 0 compared the plain exits at equal costs (stop, +100 ms, 2 ticks, `fc=100`, no LYNUSDT; card В-362): P 6/52/21 on 0.25-s bars +2 140 $, P 2/39/15 on 0.1-s bars +222 $, T 6/52/21 +4 222 $. No rule-Z cell has been run. So this change is made WITH knowledge of the baselines, not of the second setting.

Owner: «выходить должны были на сломе тренда красной зоны» on a trade drawn with 6 / 52 / 21 on 0.25-s bars; the site shows this set. «до середины макди - одни настройки а после середины … чуть пошире».

1. MAIN block = the set the owner looks at: first set 6 / 52 / 21, bars 0.25 s (`mo=125`). Second sets x1.5 = 9 / 78 / 32, x2 = 12 / 104 / 42, x2.5 = 15 / 130 / 53. The same 19 cells as § 3: plain P (1), Z (3), each second set alone (3), timers (5), live book with the new-impulse re-entry (4), the zero-line break (3).
2. Timers for this block: 21, 26, 32, 40, 48 bars from the fill (5.25 – 12 s). Plain P holds 5.3 s in the median, 4.2 – 6.5 s in the middle half, 7.8 s at 90 % (measured, 4 767 lots of phase 0).
3. The stored 0.1-s block with 2 / 39 / 15 (§ 3) stays as written and becomes SECOND: it decides nothing alone; its labels are printed beside. «Supports» of the main block that the second block contradicts («against») is printed as «one bar size only».
4. The stop may act here: 86 of 4 767 plain-P lots live past the 10 s of grace. Exits by the stop are counted per cell; the statistic of § 4 is unchanged.
5. Rule T is the reference of money, not a comparison arm: T 6/52/21 is printed beside, because the plain P earns half of it on phase 0. A second setting that beats plain P and stays below T is reported as such in the same line.
6. OPEN with the owner: what is a «слом», one weaker bar or a turn of the hump. This protocol reads one weaker bar. His other answer = a new rule and a new protocol, not a re-reading of this run.
7. Cost: 38 + 1 cells × 4 phases, about 65 s a pass, 4.5 min in all (model).
