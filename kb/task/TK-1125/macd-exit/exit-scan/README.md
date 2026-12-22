# TK-1125: exit scan - MACD variants, order flow, a synthetic continuation value (22.12.2026, descriptive, critic FIX applied as notes: `docs/research/reviews/tk1125-critic-2026-12-22-exit-scan.md`)

> **Corrections after the critic (read before the tables below).** The stop in `ex.py` is not the book's (it stands at the average entry, the book's at the wick's extreme), so every «stop» row of ex1 - ex6 is too low and the «no stop» gain is +189 $, not +1 562 $. 178 rows were printed, not «about 60». `exw.py` has the right stop; ex7 and ex8 use it.
> ex7 (positions in minus leave at the 6/52/21 break): now 2 717 (855 / 604 / 1 259); plus -> flow MACD 16/64/21 4 026 (1 323 / 1 293 / 1 410), train / test 2 001 / 2 025; plus -> wide 3 846; plus -> trades faded 3 479. Ten rules that leave a losing position earlier all give less than today (-356 ... 2 693): the new low is where the bounce starts. МПУ / МПП of the handover: `ex8.out`. Deposit counts: `dep*.py`.


Owner words: «таймер мне совсем не нравится. лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику сам умную придумай / также бери идеи не только на основе данных которые существуют у меня но на основе любых вообще которые могут здесь помочь в том числе микроструктурных»

A fixed hold is a CONTROL here, never a proposal.

Material: cell 4034 (the site book), 4 phases, 8 308 positions, Oct 1 - Dec 18 2026. 0.25-s tape grid (`grid.py`, git tag `archive/tk1125-python-scans-20261222`, srv `/data/tk1125/top-loss/` -> srv `/data/tk1125/top-loss/grid.npy`), decision at a bar close, price +100 ms, taker fee and the book's own slippage per position. Dollars are per phase. Train = before 16.11 00:00 GMT+4, test = after.
Limits: exits counted from the LAST fill of the stored ladder; refills, later rungs and overlapping entries during a longer hold are not modelled; about 60 exits were read on seen data; the test half was looked at before in phase 0.

The scripts (`ex.py`, `ex1.py` - `ex8.py`, `exw.py`) are Python passes against В-339, out of this branch: git tag `archive/tk1125-python-scans-20261222`; the prints stay here. Run: `cat ex.py exN.py | ssh srv python -` (`ex.py` loads the grid and helpers).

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

## After В-363: no sitting through a loss (ex4 - ex6, coordinator's counts, critic pending)
Owner: «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «что угодно кроме можешь юзать как взлом системы но не просадку»

Gain over 6/52/21 P split by the state of the position at the 6/52/21 break, $ per phase:
| exit | gain | from minus (sitting) | from plus | МПУ mean / worst 5 %, bps | share of МПП taken |
|---|---|---|---|---|---|
| 6/52/21 P | 0 | 0 | 0 | -140 / -322 | 12 % |
| 12/104/42 P | +2 418 | +1 603 | +815 | -157 / -393 | 16 % |
| 12/104/42 P no stop (out) | +3 980 | +2 890 | +1 091 | -168 / -434 | 20 % |
| 20/170/70 P | +2 812 | +1 921 | +891 | -161 / -399 | 16 % |
| flow MACD 16/64 P | +2 470 | +1 814 | +655 | -150 / -365 | 17 % |

**Candidate «two sets by state»:** at the 6/52/21 break a position in minus leaves; one in plus is handed to the wide set. 12/104/42: +3 833 (1 278 / 1 186 / 1 368), train / test 2 010 / 1 822, against 2 550 (674 / 636 / 1 240), 1 204 / 1 345; above it in all four phases; loss -12 765 against -11 876. With an exit when a handed-over position is back at zero: +3 636, loss -12 174. On calm + impulse entries: +2 914 ... +2 987 against +2 702, test 1 200 against 1 162: little left.
«From plus» differs from the candidate's gain because a position in minus also leaves at the wide break if that comes first.
- Stops from МПУ (0.1 - 0.8 of the 5-s move below the last fill): all worse, 0.8 gives 1 994. Winners go below their last fill too (median 0.23 of the move, losers 0.52): МПУ overlaps, a price stop cannot tell them apart.
- A resting take (maker) at 0.75 / 0.5 of the 5-s move: +3 054 / +2 768; at 0.1 - 0.3 worse. Test 1 198 / 1 084, below the plain exit.
- Self-slowing MACD (activity clock): 4 752 at best, +0.5 bps over its own hold; no more than a longer hold. Break with weight: the same.

## Proposed registered engine run (before the critic)
Wide 12/104/42 alone, live: (a) stop after 10 s ON everywhere (В-363); 12/104/42 for all / «two sets by state» without and with the zero exit x (b) entries all / calm hour (<= 3 % toward the wick, from -1 h to -10 s) / last 5 s >= 1.87 % / both, 4 phases, control 6/52/21 with the same entries and each cell's own hold shuffled. The engine models refills and overlaps, which this scan does not. The entry filters need new keys in `src/wickentry`. Flow MACD 16/64 as a second exit: needs signed volume in the bars.
