# TK-1129: exits on late news (2.01.2027)

**With the limit stop on the exchange, late news on the exits costs nothing in a storm: 65 ms late in busy minutes makes 5 540 $ at a
7.30 % fall against 5 517 $ / 7.39 % on time. Even with every exit late all year, 65 ms costs nothing (5 533 $ / 6.97 %); 250 ms costs
179 $ and lifts the fall to 9.26 %.** Today's own sale is hurt at once: 65 ms always = 10.23 % / 4 723 $ against 8.93 % / 5 065 $.
Backtest, version 4, crowd's door 4 / 11 ms, 1.02 - 31.12.2026, one 500 $ deposit, mean of four grids, launch brake.
Lateness is a set value, not the measured spread. Busy minute = sends on 5 coins and more: **17 minutes in the year**.

Cells: largest fall % / risk-reward / $ / lots. `b` = late in busy minutes only, `a` = late always.

| news late | exchange stop: Feb - Jul | 1.10 - 18.12 | year | own sale (today): year |
|---|---|---|---|---|
| on time | 7.25 / 1.95 / 3462 / 1272 | 5.70 / 2.08 / 982 / 359 | **7.39 / 1.97 / 5517 / 2130** | 8.93 / 1.82 / 5065 / 2136 |
| 16 b | 7.25 / 1.95 / 3462 / 1272 | 5.70 / 2.07 / 978 / 359 | 7.36 / 1.97 / 5530 / 2130 | 8.94 / 1.83 / 5058 / 2134 |
| 65 b | 7.25 / 1.95 / 3462 / 1272 | 5.70 / 2.08 / 984 / 359 | 7.30 / 1.97 / 5540 / 2130 | 8.93 / 1.81 / 5069 / 2132 |
| 250 b | 7.25 / 1.95 / 3462 / 1272 | 5.70 / 2.08 / 985 / 359 | 7.28 / 1.97 / 5556 / 2130 | 8.93 / 1.82 / 5081 / 2130 |
| 1000 b | 7.25 / 1.95 / 3462 / 1272 | 5.70 / 2.10 / 990 / 358 | 7.60 / 1.98 / 5484 / 2130 | 9.88 / 1.83 / 5090 / 2130 |
| 16 a | 7.16 / 1.91 / 3407 / 1272 | 5.70 / 2.04 / 988 / 359 | 7.25 / 1.94 / 5487 / 2130 | 9.31 / 1.71 / 4743 / 2143 |
| 65 a | 6.77 / 1.95 / 3472 / 1272 | 5.78 / 2.08 / 996 / 359 | 6.97 / 1.96 / 5533 / 2128 | 10.23 / 1.53 / 4723 / 2137 |
| 250 a | 9.26 / 1.86 / 3225 / 1272 | 5.80 / 2.10 / 1007 / 359 | 9.26 / 1.90 / 5338 / 2130 | 10.57 / 1.42 / 5155 / 2136 |
| 1000 a | 9.56 / 1.85 / 3159 / 1272 | 5.81 / 2.03 / 970 / 358 | 9.56 / 1.88 / 5167 / 2131 | 10.15 / 1.30 / 5288 / 2138 |

Long | short, year, exchange stop: on time 6.49 / 2.09 / 3984 | 6.76 / 1.74 / 1534; 65 a 6.68 / 2.07 / 4005 | 6.92 / 1.75 / 1529;
250 a 8.27 / 1.99 / 3855 | 6.96 / 1.72 / 1483.

By month of exit (fall % / R:R / $):

| month | on time | 65 b | 65 a | 250 a | own sale, on time | own sale, 65 a |
|---|---|---|---|---|---|---|
| 02 | 5.25 / 1.88 / 270 | 5.25 / 1.88 / 270 | 5.23 / 1.97 / 269 | 5.28 / 1.88 / 270 | 5.91 / 1.93 / 224 | 7.08 / 1.54 / 118 |
| 03 | 4.69 / 2.10 / 300 | 4.69 / 2.10 / 300 | 4.76 / 2.07 / 306 | 4.89 / 1.98 / 300 | 6.55 / 2.10 / 276 | 7.42 / 1.64 / 275 |
| 04 | 7.25 / 1.83 / 924 | 7.25 / 1.83 / 924 | 6.77 / 1.95 / 983 | 7.25 / 1.86 / 915 | 8.77 / 1.83 / 892 | 10.23 / 1.57 / 882 |
| 05 | 3.11 / 2.11 / 723 | 3.11 / 2.11 / 723 | 5.95 / 1.87 / 683 | 9.26 / 1.60 / 583 | 4.55 / 1.60 / 686 | 5.95 / 1.32 / 679 |
| 06 | 5.52 / 1.78 / 775 | 5.52 / 1.78 / 775 | 5.73 / 1.77 / 771 | 6.23 / 1.80 / 743 | 6.62 / 1.67 / 802 | 5.99 / 1.51 / 800 |
| 07 | 6.59 / 2.20 / 470 | 6.59 / 2.20 / 470 | 6.39 / 2.12 / 460 | 7.46 / 2.03 / 415 | 7.10 / 1.86 / 392 | 6.10 / 1.68 / 408 |
| 08 | 5.88 / 1.74 / 634 | 5.88 / 1.74 / 635 | 5.69 / 1.72 / 609 | 5.86 / 1.71 / 631 | 5.94 / 1.75 / 626 | 7.94 / 1.45 / 517 |
| 09 | 7.08 / 1.95 / 229 | 6.82 / 1.99 / 247 | 6.81 / 1.92 / 242 | 6.75 / 1.81 / 256 | 8.16 / 1.57 / 242 | 8.32 / 1.36 / 232 |
| 10 | 5.70 / 2.52 / 519 | 5.70 / 2.52 / 520 | 5.78 / 2.53 / 525 | 5.80 / 2.54 / 521 | 8.87 / 2.41 / 431 | 7.85 / 1.72 / 348 |
| 11 | 3.18 / 1.91 / 194 | 3.18 / 1.91 / 194 | 3.17 / 1.98 / 200 | 3.13 / 1.99 / 212 | 3.62 / 1.76 / 142 | 3.26 / 1.38 / 166 |
| 12 | 3.83 / 1.82 / 480 | 3.83 / 1.82 / 481 | 3.65 / 1.78 / 486 | 3.62 / 1.82 / 493 | 5.87 / 1.64 / 352 | 8.83 / 1.35 / 297 |

**Stop that did not stand or did not fill** (lots a year; raw lot $, no growth, no brake): exchange stop, 65 a: touched before it stood
36 lots, -69 $; limit not filled 76 lots, -456 $ (the same lots on time -466); worst lot -25 $ (on time -19; 250 a -41; 1000 a -40).
Own sale, 65 a: rest sold by market 247 lots, -2 225 $ (the same lots on time -1 465), worst -29 $.

**Cures, busy minutes, exchange stop: none holds.** Sell the lot at once is best on Feb - Jul (65 ms: 3 496 against 3 462 $) and loses
the one reading of 1.10 - 18.12 (922 against 984 $). The MACD sale as a resting limit changes nothing on Feb - Jul. No entry in a busy
minute: 5 201 $ against 5 540 $ a year; entries sent 16 / 65 / 250 / 1000 ms late (prints model) make 5 532 / 5 432 / 5 339 / 5 355 $,
and on Feb - Jul refusing and entering late differ by 12 $ at most except 1000 ms (17 $). The bot's refusal over 16 ms is not shown to help.

Checked: at zero lateness the reader's lots equal round 3's `own` and `rules` line for line in all 12 months. Model: a market sale takes
the first taker print from its arrival; fills as round 3. Not counted: lateness as it really spreads; 3+ coin minutes.
How: `xdoor late` (`looks/src/bin/xdoor/late.rs`, 7 tape tests), `tools/p42/tk1129/late-exits.sh run | rows`, srv `/root/tk1129-xq2/late`;
all rows `late-exits/rows.tsv`, the stop's classes and worst lots `late-exits/worst.tsv`.
