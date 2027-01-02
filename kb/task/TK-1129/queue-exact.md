# TK-1129: the EXACT entry 11 ms / exit 8 ms, by engine pass (1.01.2027) - partial

## Round 3 (2.01.2027, H-648): the stop standing on the exchange, over the whole seen year, every order waiting by the crowd

**Replaced (2.01): the +472 $ for the stop on the exchange was the bounce the reader gave it. Paid at its level it costs: 2 904 $ against 3 484 of our own sale (v4, 1.02 - 31.12, engine's exits), risk/reward 1.75 against 1.63 ([stop-further.md](stop-further.md)).**

**The verifier's reading** (`docs/research/reviews/tk1129-verifier-2027-01-02-queue-exact.md`): the numbers repeat; the smaller fall is the
firmer half (sends that lose over 10 $: 34 -> 10), the gain in $ is not separable from zero (raw +170 $ [-67; +408] a year, the brake makes
most of the 472 $), and all of it comes from 692 lots whose level is touched under 3 ms after the entry's arrival, a case no live stop has met.
Where rounds 1 and 2 below say «runs on», «not counted» or «Next: the other seven months», this round has counted them.

**A limit stop on the exchange that acts 1 ms after the touching print makes 5 537 $ at a 7.29 % largest fall (risk / reward 1.97)
against 5 065 $ at 8.93 % (1.82) of our own sale (today's bot), 1 February - 31 December 2026.** By month of exit it pays more in 9
of 11 months (June: 775 against 802 $; September: 233 against 242) and its fall is smaller in all 11. Backtest, one 500 $ deposit
with its growth, mean of four grids, launch brake; cells are **fall % / R:R / $ / lots**. Thesis «the losing lots shrink, the winners
stay»: the lots are the same (2 129 against 2 136), the money and the fall both move our way.

| exit of the stop | all | long | short |
|---|---|---|---|
| own sale (today's bot) | 8.93 / 1.82 / 5 065 / 2 136 | 7.29 / 1.91 / 3 669 / 1 310 | 7.40 / 1.64 / 1 396 / 826 |
| limit stop, +1 ms | 7.29 / 1.97 / 5 537 / 2 129 | 6.49 / 2.09 / 4 009 / 1 304 | 6.76 / 1.74 / 1 528 / 825 |
| limit stop, +9 ms | 7.83 / 1.87 / 5 238 / 2 126 | 6.80 / 1.93 / 3 738 / 1 303 | 7.97 / 1.72 / 1 500 / 824 |
| limit + STOP_MARKET 0.1 % beyond | 8.41 / 1.74 / 4 931 / 2 138 | 7.45 / 1.81 / 3 570 / 1 312 | 7.57 / 1.59 / 1 361 / 826 |
| limit + STOP_MARKET 0.2 % | 8.47 / 1.75 / 4 967 / 2 136 | 7.57 / 1.81 / 3 602 / 1 309 | 7.47 / 1.61 / 1 365 / 826 |
| limit + STOP_MARKET 0.3 % | 8.17 / 1.75 / 4 980 / 2 135 | 7.22 / 1.81 / 3 611 / 1 309 | 7.21 / 1.61 / 1 369 / 826 |
| market stop, +1 ms | 8.39 / 1.75 / 4 956 / 2 138 | 8.41 / 1.82 / 3 586 / 1 312 | 7.75 / 1.60 / 1 370 / 826 |
| limit +1 ms with the code's rules | 7.39 / 1.97 / 5 517 / 2 130 | 6.49 / 2.09 / 3 984 / 1 305 | 6.76 / 1.74 / 1 534 / 825 |
| bound: no stop ever fires | 10.13 / 1.54 / 4 910 / 2 132 | 8.40 / 1.59 / 3 598 / 1 309 | 9.24 / 1.41 / 1 312 / 823 |

**February - July (the second leg is chosen here)**

| exit of the stop | all | long | short |
|---|---|---|---|
| own sale (today's bot) | 8.77 / 1.82 / 3 272 / 1 274 | 7.19 / 1.86 / 2 352 / 793 | 7.40 / 1.71 / 920 / 481 |
| limit stop, +1 ms | 7.25 / 1.95 / 3 476 / 1 272 | 6.49 / 2.04 / 2 536 / 791 | 6.76 / 1.76 / 940 / 481 |
| limit stop, +9 ms | 7.83 / 1.85 / 3 258 / 1 274 | 6.80 / 1.86 / 2 326 / 792 | 7.97 / 1.77 / 932 / 481 |
| limit + STOP_MARKET 0.1 % beyond | 7.36 / 1.72 / 3 151 / 1 274 | 7.05 / 1.77 / 2 291 / 793 | 7.39 / 1.60 / 860 / 481 |
| limit + STOP_MARKET 0.2 % | 7.47 / 1.72 / 3 146 / 1 274 | 7.12 / 1.76 / 2 285 / 793 | 7.47 / 1.61 / 861 / 481 |
| limit + STOP_MARKET 0.3 % | 7.50 / 1.72 / 3 150 / 1 274 | 6.98 / 1.75 / 2 286 / 793 | 7.21 / 1.63 / 864 / 481 |
| market stop, +1 ms | 7.48 / 1.72 / 3 158 / 1 274 | 8.28 / 1.77 / 2 291 / 793 | 7.41 / 1.61 / 867 / 481 |
| limit +1 ms with the code's rules | 7.25 / 1.95 / 3 462 / 1 272 | 6.49 / 2.03 / 2 522 / 791 | 6.76 / 1.76 / 940 / 481 |
| bound: no stop ever fires | 10.13 / 1.59 / 3 252 / 1 274 | 7.78 / 1.62 / 2 389 / 791 | 9.24 / 1.47 / 863 / 482 |

**1 October - 18 December (read once)**

| exit of the stop | all | long | short |
|---|---|---|---|
| own sale (today's bot) | 8.87 / 1.90 / 738 / 359 | 7.29 / 2.09 / 483 / 176 | 4.65 / 1.67 / 256 / 183 |
| limit stop, +1 ms | 5.70 / 2.08 / 990 / 359 | 5.05 / 2.47 / 677 / 176 | 5.19 / 1.72 / 312 / 183 |
| limit stop, +9 ms | 5.75 / 2.16 / 905 / 355 | 5.82 / 2.43 / 595 / 173 | 6.41 / 1.86 / 311 / 182 |
| limit + STOP_MARKET 0.1 % beyond | 6.54 / 1.74 / 850 / 360 | 5.91 / 1.96 / 585 / 177 | 7.22 / 1.50 / 266 / 183 |
| limit + STOP_MARKET 0.2 % | 6.54 / 1.77 / 855 / 360 | 5.91 / 1.97 / 587 / 177 | 6.24 / 1.54 / 268 / 183 |
| limit + STOP_MARKET 0.3 % | 6.54 / 1.77 / 856 / 360 | 5.91 / 1.98 / 590 / 177 | 6.26 / 1.54 / 266 / 183 |
| market stop, +1 ms | 6.58 / 1.74 / 842 / 360 | 5.91 / 1.96 / 584 / 177 | 7.46 / 1.50 / 258 / 183 |
| limit +1 ms with the code's rules | 5.70 / 2.08 / 982 / 359 | 5.05 / 2.46 / 670 / 176 | 5.19 / 1.72 / 312 / 183 |
| bound: no stop ever fires | 8.18 / 1.44 / 645 / 356 | 8.40 / 1.50 / 418 / 174 | 8.28 / 1.34 / 227 / 181 |

- **No second leg.** The three distances differ by 5 $ on February - July (3 151 / 3 146 / 3 150); 0.1 % is the best of them and
  still loses to our market sale of the rest after 100 ms (3 476 $) and to our own sale (3 272 $). Read once: 850 $ against 990 $
  (limit +1) and 738 $ (own sale).
- **The gain needs a fast exchange.** Acting +9 ms the limit stop gives 5 238 $ on the year (own 5 065) and nothing on February -
  July (3 258 against 3 272). How many ms a touched stop takes in a crowd is not measured yet.
- **A market stop +1 ms does not pay on the year**: 4 956 against 5 065 $ (fall 8.39 against 8.93 %); it pays on 1.10 - 18.12
  (842 against 738 $).
- **With the code's rules** (stop sent behind the entry, rejected if the level is touched before the fill, then our sale; 144 of
  9 154 lots): 5 517 $ / 7.39 % / 1.97. «Stands and does not fire: our sale waits 60 ms» needs a print the exchange does not act on;
  the tape has none, so the row cannot price it. The bound where **no** stop ever fires: 4 910 $ / 10.13 % / 1.54.

### By month of exit (all; long and short of every span in `queue-exact/r3-rows.tsv`)

| month of exit | own sale | limit +1 | limit +9 | + market 0.1 % | market +1 | with the rules |
|---|---|---|---|---|---|---|
| 02 | 5.91 / 1.93 / 224 / 87 | 5.25 / 1.90 / 264 / 87 | 5.88 / 1.80 / 210 / 87 | 6.67 / 1.55 / 215 / 87 | 6.49 / 1.54 / 214 / 87 | 5.25 / 1.88 / 270 / 87 |
| 03 | 6.55 / 2.10 / 276 / 125 | 4.69 / 2.07 / 298 / 125 | 6.32 / 1.97 / 286 / 125 | 6.60 / 1.60 / 242 / 125 | 5.46 / 1.64 / 253 / 125 | 4.69 / 2.10 / 300 / 125 |
| 04 | 8.77 / 1.83 / 892 / 384 | 7.25 / 1.85 / 946 / 382 | 7.83 / 1.94 / 882 / 383 | 6.80 / 1.77 / 917 / 384 | 6.50 / 1.78 / 930 / 384 | 7.25 / 1.83 / 924 / 382 |
| 05 | 4.55 / 1.60 / 686 / 160 | 3.11 / 2.11 / 723 / 160 | 6.09 / 1.46 / 677 / 160 | 5.14 / 1.73 / 656 / 160 | 5.14 / 1.68 / 650 / 160 | 3.11 / 2.11 / 723 / 160 |
| 06 | 6.62 / 1.67 / 802 / 320 | 5.52 / 1.78 / 775 / 320 | 5.78 / 1.68 / 830 / 320 | 5.37 / 1.56 / 692 / 320 | 5.39 / 1.55 / 681 / 320 | 5.52 / 1.78 / 775 / 320 |
| 07 | 7.10 / 1.86 / 392 / 198 | 6.59 / 2.20 / 470 / 198 | 7.13 / 2.03 / 372 / 198 | 6.57 / 1.98 / 430 / 198 | 6.58 / 1.98 / 430 / 198 | 6.59 / 2.20 / 470 / 198 |
| 08 | 5.94 / 1.75 / 626 / 256 | 5.88 / 1.72 / 628 / 256 | 5.88 / 1.65 / 592 / 256 | 5.53 / 1.63 / 596 / 256 | 5.49 / 1.67 / 626 / 256 | 5.88 / 1.74 / 634 / 256 |
| 09 | 8.16 / 1.57 / 242 / 194 | 6.96 / 1.95 / 233 / 189 | 7.07 / 1.65 / 304 / 190 | 8.41 / 1.61 / 135 / 195 | 8.18 / 1.59 / 132 / 195 | 7.08 / 1.95 / 229 / 191 |
| 10 | 8.87 / 2.41 / 431 / 182 | 5.70 / 2.52 / 510 / 182 | 5.75 / 2.37 / 462 / 178 | 6.39 / 2.21 / 451 / 182 | 6.38 / 2.20 / 448 / 182 | 5.70 / 2.52 / 519 / 182 |
| 11 | 3.62 / 1.76 / 142 / 68 | 3.18 / 2.00 / 207 / 68 | 2.66 / 2.28 / 218 / 68 | 6.54 / 1.59 / 164 / 69 | 6.58 / 1.58 / 163 / 69 | 3.18 / 1.91 / 194 / 68 |
| 12 | 5.87 / 1.64 / 352 / 162 | 3.83 / 1.78 / 484 / 161 | 6.03 / 1.98 / 404 / 162 | 4.52 / 1.51 / 434 / 162 | 4.53 / 1.52 / 429 / 162 | 3.83 / 1.82 / 480 / 161 |

### The ten lots that make most of the difference

Raw lot $ (the size as sent, mean of four grids, **no deposit growth and no brake**, so not the $ of the tables). Limit +1 minus own
sale over the year: **+170 $** on 2 301 sends; the ten largest differences of both signs give +28 $, **without them +142 $**; the ten best for the stop alone
give +180 $, more than the whole. By span (all / the ten
/ without): February - July +91 / +30 / +61; August - September **-51** / -8 / -43; 1.10 - 18.12 +128 / +93 / +35; after 18.12 +2 /
+4 / -1.

| send (date, coin, side) | own sale, $ | limit +1, $ | difference, $ |
|---|---|---|---|
| 2026-09-02 AKEUSDT long | 37.30 | -0.40 | -37.70 |
| 2026-10-29 IDOLUSDT long | -27.03 | -0.39 | 26.64 |
| 2026-04-05 KOMAUSDT long | -23.56 | 1.56 | 25.12 |
| 2026-04-05 DUSDT short | 19.60 | -3.26 | -22.86 |
| 2026-10-11 BTWUSDT long | 14.49 | -4.93 | -19.42 |
| 2026-07-01 ESPORTSUSDT long | -15.15 | 3.41 | 18.57 |
| 2026-09-13 LSKUSDT short | -23.36 | -4.93 | 18.43 |
| 2026-12-14 FIGHTUSDT short | -23.24 | -4.92 | 18.31 |
| 2026-12-10 POWERUSDT long | -17.07 | 0.20 | 17.28 |
| 2026-06-29 THEUSDT long | 11.53 | -4.93 | -16.45 |

### Doors, entries and checks

- Door: 4 ms while the coin has at most 294 prints in (t - 10, t], 11 ms above; taken at every send (entry, our sale, the limit's
  rest, the cancel). 37 % of the signals (2 482 of 6 776) are crowded.
- Entry: a calm signal takes the engine's stored 4 ms fill; a crowded one the engine's 11 ms fill of the exact pass (February -
  July, October, November, 1 - 18 December), in August, September and after 18 December the fill of the prints model sent 11 ms (as
  the critic took them). **Check of that stand-in** on the nine exact months:

| stand-in check, February - July + 1.10 - 18.12 | own sale | limit +1 | limit +9 | market +1 | with the rules |
|---|---|---|---|---|---|
| engine fills, 11 ms by the exact pass | 8.93 / 1.84 / 4 011 / 1 634 | 7.25 / 1.98 / 4 466 / 1 632 | 7.83 / 1.91 / 4 164 / 1 628 | 7.48 / 1.72 / 4 001 / 1 635 | 7.25 / 1.97 / 4 444 / 1 632 |
| engine calm fills, 11 ms by the model | 8.87 / 1.84 / 3 940 / 1 477 | 6.98 / 2.01 / 4 409 / 1 481 | 7.78 / 1.85 / 3 900 / 1 476 | 7.52 / 1.76 / 3 956 / 1 484 | 7.90 / 1.94 / 4 196 / 1 481 |

  The stand-in moves the $ by 1 - 6 % and limit +1 minus own sale by 14 $ (469 against 455). The prints model alone over the year
  gives the same sign (own 4 877, limit +1 5 253 $; `r3-rows.tsv`, set `m`).
- Controls: at 4 and 11 ms entry and a fixed 8 ms exit the reader's lots equal `xstop s1`'s stored tables line for line (all months
  to 18 December); its own-sale code at a fixed 8 ms equals the shared exits on all 15 910 lots. Every engine lot found its stick;
  the stop share taken from the order's price is within 2 % of the engine's on 11 115 of 11 119 lots.
- What is model here: a market sale takes the first taker print from its arrival (no book walk); the exchange's stop fires on the
  touching print of the tape and stands from the fill (rules row: from the entry's arrival); one closing order a lot, not the code's
  two; the limit at the level is filled by prints a whole step past it. Nothing of the own stop's money has run on the exchange.
- Not counted: how often a storm of tonight's kind stood in the year (not asked); the run on real fills.
- Reader `looks/src/bin/xdoor.rs`, chain `tools/p42/tk1129/queue-exact-door.sh`, server `/root/tk1129-xq2/door`.

## Round 2 (1.01.2027): how far back to send at 11 ms, and the stop on the exchange - partial: February - April and October

**Keep version 4's 2 % back: at 11 ms it pays most in both periods (637 $ on February - April, 243 $ in October); sending earlier loses.
A stop standing on the exchange adds money on the same days: 439 $ -> 583 $ limit / 618 $ market (March - April), 243 $ -> 334 $ / 278 $
(October).** Backtest, one 500 $ deposit, mean of four grids, launch brake; cells are fall % / R:R / $ / lots. **11 / 8 ms is ONE trade
in a rush; calm is 0 - 2 ms**, so these are the bad-moment figures, not the average day. May - July, November and 1 - 18 December are
**not counted**: October is a third of the period that was to be read once.

- Money falls with less back: 637 -> 356 -> 144 $ (2, 1.5, 1 %, February - April), lots rise 539 -> 622 -> 730. The first print at
  2 % back: 412 $. Largest fall is the smallest for version 4 in both periods.
- Flying fills (after the fill the price goes over 1 % past ours before turning 2 % back, 60 s at most; share of filled orders, four
  grids): February - April 38.5 % version 4, 40.9 first print, 41.7 at 1.5 %, 45.6 at 1 %; October 36.9 / 39.6 / 39.4 / 42.1.
- The exchange's stop: its level was already printed before our order arrived in 11 - 20 % of filled orders; there it is rejected and
  the bot's own sale stays. With it standing only from send + 11 every such case is gone: the limit stop still pays over our sale (608
  against 439 $, 341 against 243 $), the market stop only on March - April (503 $; October 244 $ = our sale).
- **It does not survive a slow exchange as a market stop in October**: acting 6 / 8 ms late gives 207 / 202 $ against 243 $; March -
  April stays above (463 / 482 against 439). The limit stop 6 ms late stays above in both (557, 265 $).
- Control: the exchange-stop chain fed our own clock returns version 4's row to the dollar (limit, 8 ms).

### Entries

| entry (Feb - Apr, then October) | all | long | short | Oct all | Oct long | Oct short |
|---|---|---|---|---|---|---|
| **2 % back, whole ms (version 4)** | 10.42 / 1.56 / 637 / 539 | 7.07 / 1.41 / 347 / 311 | 7.24 / 1.81 / 290 / 228 | 6.95 / 2.08 / 243 / 181 | 8.48 / 2.33 / 172 / 94 | 6.06 / 1.80 / 72 / 87 |
| 2 % back, at the first print | 11.33 / 1.38 / 412 / 600 | 13.00 / 1.26 / 197 / 347 | 7.09 / 1.58 / 215 / 253 | 7.45 / 1.53 / 122 / 244 | 4.79 / 1.74 / 144 / 135 | 9.95 / 1.34 / -22 / 109 |
| 1.5 % back, whole ms | 11.16 / 1.48 / 356 / 622 | 8.32 / 1.28 / 167 / 370 | 6.16 / 1.87 / 188 / 252 | 7.12 / 2.06 / 217 / 215 | 4.45 / 2.34 / 186 / 111 | 8.27 / 1.79 / 31 / 104 |
| 1 % back, whole ms | 11.02 / 1.33 / 144 / 730 | 9.27 / 1.18 / 71 / 440 | 6.08 / 1.62 / 72 / 290 | 8.02 / 1.97 / 200 / 244 | 4.91 / 2.14 / 188 / 129 | 8.10 / 1.70 / 12 / 115 |

| month of exit | version 4 | first print | 1.5 % | 1 % |
|---|---|---|---|---|
| 02 | 6.04 / 1.69 / 198 / 86 | 7.86 / 1.42 / 97 / 96 | 8.26 / 1.62 / 76 / 101 | 8.64 / 1.70 / 69 / 123 |
| 03 | 7.26 / 1.66 / 90 / 113 | 6.55 / 1.36 / 96 / 130 | 7.10 / 1.59 / 47 / 127 | 6.13 / 1.32 / 11 / 159 |
| 04 | 10.42 / 1.46 / 354 / 339 | 11.33 / 1.37 / 225 / 374 | 11.16 / 1.42 / 237 / 393 | 11.02 / 1.23 / 66 / 446 |
| 10 | 6.95 / 2.10 / 242 / 180 | 7.45 / 1.53 / 124 / 243 | 7.12 / 2.08 / 216 / 214 | 8.02 / 1.99 / 199 / 243 |

### The stop

| the stop (Mar - Apr, then October) | all | long | short | Oct all | Oct long | Oct short |
|---|---|---|---|---|---|---|
| our own sale, 8 ms | 10.42 / 1.50 / 439 / 453 | 7.07 / 1.33 / 229 / 268 | 7.24 / 1.81 / 210 / 185 | 6.95 / 2.08 / 243 / 181 | 8.48 / 2.33 / 172 / 94 | 6.06 / 1.80 / 72 / 87 |
| limit stop there, acts in the print's ms | 10.35 / 1.68 / 583 / 451 | 7.22 / 1.50 / 323 / 267 | 5.38 / 2.00 / 260 / 184 | 6.54 / 2.43 / 334 / 181 | 8.55 / 2.91 / 241 / 94 | 5.31 / 1.94 / 92 / 87 |
| limit, stands from send + 11 | 9.78 / 1.73 / 608 / 451 | 7.12 / 1.55 / 341 / 267 | 5.38 / 2.06 / 267 / 184 | 6.56 / 2.47 / 341 / 181 | 8.42 / 2.94 / 244 / 94 | 5.26 / 1.98 / 97 / 87 |
| limit, acts + 6 ms | 10.33 / 1.64 / 556 / 452 | 6.85 / 1.43 / 285 / 268 | 5.38 / 2.00 / 271 / 184 | 6.97 / 2.18 / 265 / 181 | 8.44 / 2.51 / 186 / 94 | 6.30 / 1.85 / 79 / 87 |
| market stop there, acts in the print's ms | 9.50 / 1.66 / 618 / 452 | 8.31 / 1.44 / 315 / 267 | 6.56 / 2.13 / 303 / 185 | 6.91 / 2.19 / 278 / 181 | 6.47 / 2.60 / 215 / 94 | 7.15 / 1.74 / 62 / 87 |
| market, stands from send + 11 | 9.11 / 1.46 / 503 / 453 | 7.63 / 1.29 / 264 / 268 | 6.54 / 1.83 / 239 / 185 | 8.14 / 2.10 / 244 / 181 | 6.51 / 2.34 / 183 / 94 | 7.48 / 1.79 / 61 / 87 |
| market, acts + 6 ms | 9.96 / 1.54 / 463 / 453 | 7.41 / 1.32 / 238 / 268 | 6.42 / 1.98 / 224 / 185 | 7.75 / 2.05 / 207 / 181 | 4.88 / 2.50 / 167 / 94 | 8.87 / 1.58 / 39 / 87 |
| market, acts + 8 ms | 9.89 / 1.59 / 482 / 453 | 7.16 / 1.47 / 283 / 268 | 9.53 / 1.80 / 199 / 185 | 7.16 / 2.00 / 202 / 181 | 6.54 / 2.27 / 154 / 94 | 7.42 / 1.66 / 47 / 87 |

### What is in it and what is not

- Left out before the start: five cells a month (3511, 3811, 3111, 3211, and 3911 for H-653); left out: the control
cell 3504, C, the 16 ms and 6 ms rows; August, September and 19 - 31 December run only after February - July and 1 October -
18 December are tabled.
- H-653 (stop from the extreme known at the fill, cell 3911): February only, 6.21 / 1.61 / 189 / 86 against 6.04 / 1.69 / 198 / 86 - no
  gain there; it needs a pass cell, not a walk, so it was dropped after February.
- The stop rows have no February (that month's walk was not kept).
- Judge: April keeps 180 sends beyond a print without a book picture even after the warm (counted as resting), February 12, October 0.
- Month by month with long and short: `queue-exact/r2-entries-*.tsv`, `r2-xstop-*.tsv`; flying: `r2-flying-*.tsv`.
- Chain: `queue-exact-r2.sh` (one month a unit), `-r2-rows.sh`, `-r2-xstop.sh`, `-look.sh`; `looks/src/bin/xq.rs` `xstop` / `flying`.
  Server `/root/tk1129-xq2/r2` (`keep/<month>` = tables, walk, blow orders). The unit `tk1129-xq2-r2` runs on: November, December,
  May - July, August, September, 19 - 31 December, about 30 min a month; then
  `queue-exact-r2-rows.sh od oct-2026-10 oct-2026-11 oct-2026-12` and `... fj fj-2026-02 ... fj-2026-07`.

# Round 1: the exact (11,8) on four months

**Row, version 4, February + March + October + 1 - 18 December 2026 (backtest, one 500 $ deposit, mean of four grids, launch
brake): fall 7.27 % / risk-reward 1.73 / 620 $ (498 lots a grid), against 1 688 $ at (4,4) on the same days.** Measured on the
backtest; April - September, November and 19 - 31 December are **not counted**.

**What it means for the money:** on these days an order that acts 11 ms after the signal keeps **37 %** of the 4 ms money
(620 of 1 688 $). It sits near the LOW bound of the previous page (552 $), not near the high one (812 $ = the (8,8) row): the
late fills the order still gets (498 lots against the low bound's 294) bring little (+68 $ over the low bound).

## Rows (fall % / R:R / $ / lots); every set dealt the same way over the same days

| (E,X) | all | long | short |
|---|---|---|---|
| (4,4) | 7.14 / 2.01 / 1 688 / 628 | 6.35 / 2.08 / 1 083 / 319 | 5.26 / 1.88 / 605 / 309 |
| (11,8) low bound | 6.60 / 1.83 / 552 / 294 | 5.24 / 2.06 / 452 / 168 | 8.01 / 1.46 / 100 / 126 |
| **(11,8) EXACT** | **7.27 / 1.73 / 620 / 498** | **8.35 / 1.88 / 452 / 252** | **10.32 / 1.55 / 168 / 247** |
| (8,8) = high bound | 7.19 / 1.81 / 812 / 528 | 7.18 / 2.01 / 595 / 268 | 9.81 / 1.60 / 216 / 261 |

| month | (4,4) | (11,8) low | (11,8) EXACT | (8,8) |
|---|---|---|---|---|
| 02 | 4.86 / 1.75 / 271 | 3.13 / 1.82 / 160 | **6.04 / 1.69 / 197** | 6.32 / 1.71 / 166 |
| 03 | 5.08 / 2.15 / 485 | 6.60 / 1.62 / 53 | **7.26 / 1.66 / 90** | 7.19 / 1.94 / 201 |
| 10 | 5.68 / 2.38 / 775 | 5.02 / 2.04 / 253 | **7.07 / 2.02 / 206** | 6.34 / 2.18 / 339 |
| 12 (1 - 18) | 7.14 / 1.39 / 157 | 6.32 / 1.50 / 85 | **6.07 / 1.37 / 124** | 6.04 / 1.32 / 102 |

The "low bound" was not a floor: in October the exact row (206 $) is under it (253 $) - an order that misses the first fill can
fill later at a worse moment, which the bound did not have. Four months give no year figure; the year's (11,8) stays between the
old bounds' 2 042 and 3 628 $ only as a **guess** for the months not counted.

## Control (4 ms, before any 11 ms number)

- Engine: cell 3504 here equals the stored 4 ms lots **lot by lot**, every column, on every month passed and each grid (`gate ...
  EQUAL`), both with the stored binary and with this branch's (key `xf`).
- Money, February: the same lots sold at 8 ms through this chain = **272.6 $ / 5.28 % / 1.72 / 96.8 lots**, equal to the stored
  (4,8) lots of February dealt alone, to the dollar. The stored month line says 262.2 $: it is by exit month, one lot of 28.02
  leaves in March. A (4,4) dump of one month is refused by the reader's own full-range check, so the money control is at (4,8).
  The lot tables differ from the stored ones only in the depth curve at sizes above the lot's.

## Missing (not counted)

- April - September, November, 19 - 31 December of the exact row (so no year row); C (its sticks were passed, not walked).
- H-653 (stop from the extreme known at the fill): the engine key `xf=1` is built (`src/wickentry/blow.rs` `move_at_fill`) and
  cells 3904 / 3911 ran in the passes, but no walk and no table: **not counted**.
- The stop on the exchange (stands from send + 4 ms, acts at D = 0 / 6, market and limit): `xq standing limit|market` is written,
  not run: **not counted** (needs walks at 0 / 6 / 100 / 106 and dumps).
- Item 4 (send at the first print 2 % back, cell 3811) passed on some months, not tabled; 16 ms and 6 ms: **not counted**.

## How

srv `/root/tk1129-xq2`. Engine `alpha-wickentry` of H-633 and this branch's build (`queue-exact-build.sh`), cells 35FF / 37FF
with `bf=ml=FF`, month by month, the context cut to the windows that hold a blow (43 % of them); the post-only filter of 6.3 at
the arrival judged on the stored books, then a second pass on the coins with a new refusal, spliced in (a third pass is not due:
October pass 2 left 11 new of 305). Exits at 8 ms by the stored walk's way (`book stop-news`, `book walk`), the charge pool's
rows (cell 1504) taken from the stored walk. Glue `tools/p42/tk1129/queue-exact*.sh`: `.sh` (a month's chain), `-year.sh`,
`-post.sh`, `-rows.sh`, `-compare.sh` (the tables above). Output of the table: srv `cmp/four.txt`.

Twice my units ran the server out of memory (the kernel killed my own processes and one session helper; `tk1129-dry` and the bot
page stayed up); the year did not fit the time after that.

## State and Next

Passes done and tabled: 2026-02, 03, 10, 12 (1 - 18). Next: `queue-exact.sh` for the other seven months (one month at a time,
about 10 minutes each on a free server), then `queue-exact-compare.sh year 2026-02 ... 2026-12`; then walks of 3511 / 3711 /
3904 / 3911 for C and H-653.
