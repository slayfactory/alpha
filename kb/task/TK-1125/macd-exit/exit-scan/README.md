# TK-1125: exit scan - MACD variants, order flow, a synthetic continuation value (22.12.2026, descriptive, no critic record yet)

Owner words: «таймер мне совсем не нравится. лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику сам умную придумай / также бери идеи не только на основе данных которые существуют у меня но на основе любых вообще которые могут здесь помочь в том числе микроструктурных»

A fixed hold is a CONTROL here, never a proposal.

Material: cell 4034 (the site book), 4 phases, 8 308 positions, Oct 1 - Dec 18 2026. 0.25-s tape grid (`grid.py` -> srv `/data/tk1125/top-loss/grid.npy`), decision at a bar close, price +100 ms, taker fee and the book's own slippage per position. Dollars are per phase. Train = before 16.11 00:00 GMT+4, test = after.
Limits: exits counted from the LAST fill of the stored ladder; refills, later rungs and overlapping entries during a longer hold are not modelled; about 60 exits were read on seen data; the test half was looked at before in phase 0.

Run: `cat ex.py exN.py | ssh srv python -` (`ex.py` loads the grid and helpers).

| exit | net | train / test | loss | max dd | Oct / Nov / Dec |
|---|---|---|---|---|---|
| stored book | 2 278 | 967 / 1 312 | -11 705 | -716 | 414 / 556 / 1 308 |
| MACD P 6/52/21 (reproduction) | 2 550 | 1 204 / 1 345 | -11 876 | -764 | 674 / 636 / 1 240 |
| MACD P 12/104/42 | 4 968 | 2 706 / 2 262 | -13 089 | -560 | 1 870 / 1 416 / 1 682 |
| MACD P 12/104/42, no 0.1 % stop after 10 s | 6 530 | 4 325 / 2 206 | -12 120 | -555 | 3 445 / 1 407 / 1 678 |
| MACD P 20/170/70, no stop | 7 776 | 5 492 / 2 284 | -13 765 | -343 | 4 369 / 2 036 / 1 371 |
| 6/52/21, three weaker bars in a row | 4 646 | 2 352 / 2 293 | -12 017 | -717 | 1 614 / 1 223 / 1 808 |
| MACD of buy-minus-sell volume 16/64 P | 5 042 | 2 451 / 2 591 | -13 208 | -736 | 1 676 / 1 681 / 1 684 |
| burst energy EMA32 < 0.3 of its peak | 4 906 | 2 745 / 2 161 | -14 613 | -718 | 1 892 / 1 727 / 1 287 |
| volatility trail 6 sigma | 3 173 | 1 946 / 1 227 | -13 468 | -585 | 1 567 / 962 / 644 |
| continuation value, LightGBM, hold while > 0 | in-sample | - / 2 380 | - | - | - / - / 1 120 |
| continuation value, ridge, hold while > 2 bps | in-sample | - / 2 573 | - | - | - / - / 818 |

Calm hour + sharp impulse entries only (681 positions a phase):
| exit | net | train / test | loss | max dd | Oct / Nov / Dec |
|---|---|---|---|---|---|
| 6/52/21 P | 2 702 | 1 540 / 1 162 | -3 463 | -287 | 1 296 / 800 / 606 |
| 12/104/42 P | 3 443 | 1 961 / 1 482 | -4 058 | -420 | 1 527 / 1 214 / 702 |
| 12/104/42 P, no stop | 3 930 | 2 296 / 1 634 | -3 715 | -319 | 1 889 / 1 233 / 808 |
| flow MACD 16/64 P | 3 524 | 1 991 / 1 532 | -3 998 | -399 | 1 595 / 1 245 / 684 |
| LightGBM > 0 | in-sample | - / 1 891 | - | - | - / - / 819 |

Reading (coordinator's, not a verdict):
- On the test half every good exit lands at 2 000 - 2 600 $: wide MACD, flow MACD, burst energy and the learned exit are not told apart. No exit moves the worst 50 positions (about -5 600 ... -6 300); the entry filters do (-2 400 ... -2 900).
- The learned exit has one honest column, the test one. Out-of-sample correlation 0.05-0.06, only the top bucket of the prediction pays (+8 ... +13 bps over the next 5 s).
- Tight trails and the fast MACD (2/39/15) lose: they leave inside the noise of the bounce.
- The 0.1 % stop after 10 s costs money with a wide MACD: +1 562 $ without it for 12/104/42, of it Oct +1 575, Nov -9, Dec -4. October only.

Engine evidence (registered run, `../two-set/`): 12/104/42 alone +4 088 $ against +1 705 for 6/52/21; it beats its own hold by +4.2 bps [1.5 .. 7.1] (found after the look, critic record 1220ca006).

## Proposed registered engine run (before the critic)
Wide 12/104/42 alone, live: (a) stop after 10 s on / off x (b) entries all / calm hour (<= 3 % toward the wick, from -1 h to -10 s) / last 5 s >= 1.87 % / both, 4 phases, control 6/52/21 with the same entries and each cell's own hold shuffled. The engine models refills and overlaps, which this scan does not. The entry filters need new keys in `src/wickentry`. Flow MACD 16/64 as a second exit: needs signed volume in the bars.
