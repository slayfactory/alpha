# TK-1125 Step 0: the wick setups on history, per coin (seen data 12.12.2025 – 13.11.2026, Binance futures, descriptive)

Nothing here is a trial, a strategy or a verdict: it is a catalogue of events on seen data (the days of the tick store up to 13.11.2026; 14.11 – 13.12 and later never read). Definitions are ours (the owner named none, the header of `tools/p42/tk1125/setups.py` has them, written before the counts). Times are GMT+4.

## 1. The definition and how many were tried

- Candle = the 1-min bar of the merged Binance futures minute store (`/data/bars/m42`), 592 of the 593 coins of the tick store have bars in the window; the tape of the same coin-day is decoded for every event.
- NATR(m) = mean over the 180 candles BEFORE m of max(h − l, |h − c₋₁|, |l − c₋₁|) / c₋₁ (the last 3 hours); rank(m) = the share of the coins whose NATR at m is below this coin's.
- Down wick (price spiked down, the buy side of the earlier passes): depth = (min(o,c) − l) / min(o,c); up wick: depth = (h − max(o,c)) / max(o,c); share = wick / (h − l); z = wick / (NATR × c₋₁).
- Event = depth ≥ DEPTH and z ≥ Z and share ≥ 0.6 and wick ≥ 2 × body and rank ≥ RANK. **48 definitions counted** (DEPTH 1 / 2 / 4 / 8 %, Z 3 / 5 / 8, RANK 0 / 75 / 90 / 97.5 %, both sides; table in section 2), **one catalogued, fixed before any count: DEPTH 2 %, Z 5, RANK 90 %** (a wick of at least 2 % and 5 typical candle-ranges on a coin in the top tenth of the cross-section by NATR). No definition was chosen by an outcome; the tape columns were not read before the definition was fixed.
- The tape side (stage B): the centre = the causal EMA of the last price on a 100-ms grid, half-life 30 s (the centre of `wick_sample.py`), read at the bin before the previous one of the extreme print and frozen there; depth_c = (centre − extreme) / centre; the return = the first print at 50 % / 100 % of (centre − extreme) recovered, within 600 s after the extreme print; the tape columns are windows that END at fixed instants after the extreme print (notional, prints a second, with-us taker share, repeat and decay ratios).

## 2. Counts of the 48 definitions (events, coins, coin-days; counts only)

| side | depth >= | z >= | rank >= | events | coins | coin-days |
|---|---|---|---|---|---|---|
| down | 1 % | 3 | 0 % | 44530 | 538 | 23140 |
| down | 1 % | 3 | 75 % | 16919 | 459 | 11963 |
| down | 1 % | 3 | 90 % | 9815 | 444 | 6971 |
| down | 1 % | 3 | 97.5 % | 2153 | 291 | 1611 |
| down | 1 % | 5 | 0 % | 32962 | 538 | 16228 |
| down | 1 % | 5 | 75 % | 6430 | 448 | 5505 |
| down | 1 % | 5 | 90 % | 2391 | 364 | 2084 |
| down | 1 % | 5 | 97.5 % | 387 | 140 | 343 |
| down | 1 % | 8 | 0 % | 25613 | 536 | 10436 |
| down | 1 % | 8 | 75 % | 1896 | 371 | 1751 |
| down | 1 % | 8 | 90 % | 602 | 217 | 556 |
| down | 1 % | 8 | 97.5 % | 73 | 48 | 64 |
| down | 2 % | 3 | 0 % | 10156 | 521 | 6979 |
| down | 2 % | 3 | 75 % | 5283 | 409 | 4046 |
| down | 2 % | 3 | 90 % | 4076 | 365 | 3046 |
| down | 2 % | 3 | 97.5 % | 1861 | 257 | 1402 |
| down | 2 % | 5 | 0 % | 7825 | 516 | 5511 |
| down | 2 % | 5 | 75 % | 2975 | 388 | 2580 |
| down | 2 % | 5 | 90 % | 1825 | 324 | 1581 |
| down | 2 % | 5 | 97.5 % | 386 | 140 | 342 |
| down | 2 % | 8 | 0 % | 6217 | 504 | 4231 |
| down | 2 % | 8 | 75 % | 1494 | 338 | 1386 |
| down | 2 % | 8 | 90 % | 589 | 213 | 545 |
| down | 2 % | 8 | 97.5 % | 73 | 48 | 64 |
| down | 4 % | 3 | 0 % | 2029 | 398 | 1672 |
| down | 4 % | 3 | 75 % | 1173 | 262 | 989 |
| down | 4 % | 3 | 90 % | 940 | 211 | 767 |
| down | 4 % | 3 | 97.5 % | 626 | 150 | 496 |
| down | 4 % | 5 | 0 % | 1670 | 393 | 1422 |
| down | 4 % | 5 | 75 % | 814 | 251 | 739 |
| down | 4 % | 5 | 90 % | 581 | 188 | 517 |
| down | 4 % | 5 | 97.5 % | 272 | 106 | 237 |
| down | 4 % | 8 | 0 % | 1402 | 384 | 1199 |
| down | 4 % | 8 | 75 % | 546 | 228 | 514 |
| down | 4 % | 8 | 90 % | 318 | 155 | 294 |
| down | 4 % | 8 | 97.5 % | 72 | 48 | 63 |
| down | 8 % | 3 | 0 % | 313 | 164 | 274 |
| down | 8 % | 3 | 75 % | 179 | 91 | 155 |
| down | 8 % | 3 | 90 % | 146 | 74 | 123 |
| down | 8 % | 3 | 97.5 % | 93 | 46 | 73 |
| down | 8 % | 5 | 0 % | 282 | 159 | 254 |
| down | 8 % | 5 | 75 % | 148 | 86 | 135 |
| down | 8 % | 5 | 90 % | 115 | 67 | 103 |
| down | 8 % | 5 | 97.5 % | 62 | 37 | 52 |
| down | 8 % | 8 | 0 % | 255 | 152 | 232 |
| down | 8 % | 8 | 75 % | 121 | 79 | 113 |
| down | 8 % | 8 | 90 % | 88 | 59 | 81 |
| down | 8 % | 8 | 97.5 % | 35 | 24 | 30 |
| up | 1 % | 3 | 0 % | 39396 | 534 | 20540 |
| up | 1 % | 3 | 75 % | 16473 | 452 | 11550 |
| up | 1 % | 3 | 90 % | 9733 | 429 | 6841 |
| up | 1 % | 3 | 97.5 % | 2144 | 283 | 1561 |
| up | 1 % | 5 | 0 % | 29205 | 531 | 14642 |
| up | 1 % | 5 | 75 % | 6866 | 432 | 5815 |
| up | 1 % | 5 | 90 % | 2622 | 362 | 2264 |
| up | 1 % | 5 | 97.5 % | 424 | 147 | 372 |
| up | 1 % | 8 | 0 % | 22554 | 523 | 9396 |
| up | 1 % | 8 | 75 % | 2142 | 358 | 1962 |
| up | 1 % | 8 | 90 % | 683 | 218 | 622 |
| up | 1 % | 8 | 97.5 % | 107 | 58 | 97 |
| up | 2 % | 3 | 0 % | 9422 | 499 | 6490 |
| up | 2 % | 3 | 75 % | 5324 | 396 | 4081 |
| up | 2 % | 3 | 90 % | 4132 | 362 | 3102 |
| up | 2 % | 3 | 97.5 % | 1870 | 259 | 1373 |
| up | 2 % | 5 | 0 % | 7182 | 490 | 5107 |
| up | 2 % | 5 | 75 % | 3114 | 374 | 2709 |
| up | 2 % | 5 | 90 % | 1954 | 321 | 1704 |
| up | 2 % | 5 | 97.5 % | 422 | 146 | 370 |
| up | 2 % | 8 | 0 % | 5680 | 468 | 3903 |
| up | 2 % | 8 | 75 % | 1653 | 322 | 1512 |
| up | 2 % | 8 | 90 % | 669 | 213 | 610 |
| up | 2 % | 8 | 97.5 % | 107 | 58 | 97 |
| up | 4 % | 3 | 0 % | 1820 | 345 | 1465 |
| up | 4 % | 3 | 75 % | 1146 | 232 | 931 |
| up | 4 % | 3 | 90 % | 959 | 209 | 759 |
| up | 4 % | 3 | 97.5 % | 666 | 160 | 509 |
| up | 4 % | 5 | 0 % | 1443 | 327 | 1220 |
| up | 4 % | 5 | 75 % | 769 | 208 | 686 |
| up | 4 % | 5 | 90 % | 582 | 178 | 513 |
| up | 4 % | 5 | 97.5 % | 295 | 115 | 259 |
| up | 4 % | 8 | 0 % | 1205 | 311 | 1022 |
| up | 4 % | 8 | 75 % | 532 | 181 | 488 |
| up | 4 % | 8 | 90 % | 349 | 140 | 317 |
| up | 4 % | 8 | 97.5 % | 105 | 57 | 96 |
| up | 8 % | 3 | 0 % | 307 | 134 | 260 |
| up | 8 % | 3 | 75 % | 194 | 88 | 159 |
| up | 8 % | 3 | 90 % | 176 | 79 | 142 |
| up | 8 % | 3 | 97.5 % | 131 | 54 | 98 |
| up | 8 % | 5 | 0 % | 268 | 128 | 238 |
| up | 8 % | 5 | 75 % | 155 | 81 | 137 |
| up | 8 % | 5 | 90 % | 137 | 72 | 120 |
| up | 8 % | 5 | 97.5 % | 92 | 47 | 75 |
| up | 8 % | 8 | 0 % | 228 | 120 | 208 |
| up | 8 % | 8 | 75 % | 115 | 68 | 107 |
| up | 8 % | 8 | 90 % | 97 | 59 | 90 |
| up | 8 % | 8 | 97.5 % | 53 | 35 | 46 |


## 3. The catalogued set

- **3779 events on 377 coins, 3008 coin-days, 3575 bursts** (a burst = events of one coin and side within 10 min of each other); down 1825, up 1954. Unreadable tape days: 0 of 3 008 coin-days. Tape extreme = bar extreme on 3778 of 3778 events with a tape print in the candle's minute (1 event without a print in that minute: a gap of the tape, kept in the counts; the reconciliation of the two sources); 115 events in the first 10 min of a UTC day, 16 with a 600-s return window cut by midnight, 29 with the lagging centre not beyond the extreme (kept in the counts, left out of the centre columns).
- Coins with at least N events (both sides): N=1: 377, N=2: 315, N=3: 259, N=5: 187, N=10: 108, N=20: 51, N=50: 11 (of the 592 coins with bars; 377 have at least 1).
- down wicks only: N=1: 324, N=3: 180, N=5: 118, N=10: 53, N=20: 20.
- up wicks only: N=1: 321, N=3: 176, N=5: 110, N=10: 59, N=20: 26.
- Coins with at least N bursts (independent shocks, the unit of the drawing test): N=1: 377, N=3: 254, N=5: 182, N=10: 103, N=20: 50.
- Dates: 337 UTC dates carry events; the 10 busiest hold 8 % of the events (2026-08-22 57 ev / 42 coins, 2026-10-07 33 ev / 31 coins, 2026-10-30 32 ev / 21 coins, 2026-09-23 31 ev / 24 coins, 2026-10-08 30 ev / 23 coins …); dates with at least 20 coins with an event: 7, holding 6 % of the events; dates with at most 3 coins: 22, holding 2 %.
- Concentration: the coin with the most events has 117 (AGTUSDT), the 10 coins with the most hold 18 % of the events; coins with a single event: 62.

Distribution over the events (percentiles 10 / 50 / 90 — a description of the set, not a headline):

| column | n | p10 | p50 | p90 |
|---|---|---|---|---|
| depth from the bar, % | 3779 | 2.18 | 3.15 | 6.65 |
| depth from the centre, % | 3749 | 2.22 | 3.76 | 8.10 |
| depth in MAD deviations | 3670 | 1.8 | 12.4 | 46.8 |
| trailing NATR (3 h), % a candle | 3779 | 0.30 | 0.43 | 0.80 |
| cross-section rank | 3779 | 0.912 | 0.952 | 0.986 |
| fall from the half level to the extreme, s | 3747 | 0.000 | 0.059 | 6.236 |
| time to half, s (within 600 s) | 3747 | 0.000 | 0.985 | 12.319 |
| time to the centre, s (within 600 s) | 2789 | 1.49 | 25.44 | 229.90 |
| width of the wick at half depth, s | 3747 | 0.001 | 1.954 | 17.793 |
| notional inside the wick, USDT | 3747 | 5 712 | 52 788 | 541 991 |
| prints inside the wick | 3747 | 19 | 240 | 2 530 |
| notional 0.5 s before the extreme, USDT | 3749 | 4 322 | 39 837 | 295 643 |
| notional 0.5 s after, USDT | 3749 | 2 249 | 20 531 | 141 558 |
| repeat = 0.5 s after / 0.5 s before | 3749 | 0.18 | 0.51 | 1.42 |
| decay = (s 1 – 2 after, per 500 ms) / peak bucket | 3749 | 0.02 | 0.10 | 0.47 |
| prints in the 1 s after | 3749 | 31 | 185 | 967 |
| with-us taker share, 1 s after | 3741 | 0.48 | 0.65 | 0.86 |
| with-us share, last 1 s before the half return | 3747 | 0.00 | 0.51 | 0.96 |
| bar close recovered at the end of the candle (share of centre − extreme) | 3749 | 0.68 | 0.85 | 1.37 |
| deeper extreme after, in depths | 3749 | 0.00 | 0.00 | 0.85 |
| max recovered within 600 s, share | 3749 | 0.87 | 1.27 | 2.97 |
| where the price settles, 5 – 10 s after (share of centre − extreme) | 3734 | 0.31 | 0.64 | 0.97 |
| where it settles, 30 – 60 s after | 3746 | 0.61 | 0.84 | 1.44 |

Return, from the extreme print (all events, nothing excluded): to the centre within 600 s on 2789 (74 %), to half only on 958, no half return on 32 (1 %); time to half ≤ 1 s on 1878, ≤ 10 s on 3244, ≤ 60 s on 3741; a deeper extreme than this one by more than one depth later within 600 s on 330.

## 3b. Does a high trailing NATR carry more wicks? (events per million coin-minutes by the rank band before the candle; DEPTH 2 % and Z 5 fixed, rank free)

| rank band (share of coin-minutes) | down events | down per M | up events | up per M | down, depth ≥ 4 % | per M | up, depth ≥ 4 % | per M |
|---|---|---|---|---|---|---|---|---|
| 0 – 75 % (75 %) | 4850 | 25.7 | 4068 | 21.6 | 856 | 4.5 | 674 | 3.6 |
| 75 – 90 % (15 %) | 1150 | 30.5 | 1160 | 30.7 | 233 | 6.2 | 187 | 5.0 |
| 90 – 97.5 % (7.5 %) | 1439 | 76.3 | 1532 | 81.2 | 309 | 16.4 | 287 | 15.2 |
| 97.5 – 100 % (2.5 %) | 386 | 61.4 | 422 | 67.1 | 272 | 43.3 | 295 | 46.9 |

The rank is a share of the coins below this coin's NATR at the minute, so a band's share of the coin-minutes is fixed (the denominators above are those shares of the 251.6 M coin-minutes with a NATR in the window). Z is measured in the coin's own NATR, so a high-NATR coin needs a wider wick to count.

Events by month (UTC): 2025-12 147 ev / 77 coins; 2026-01 249 ev / 106 coins; 2026-02 213 ev / 110 coins; 2026-03 278 ev / 105 coins; 2026-04 404 ev / 132 coins; 2026-05 329 ev / 112 coins; 2026-06 397 ev / 130 coins; 2026-07 354 ev / 129 coins; 2026-08 405 ev / 148 coins; 2026-09 422 ev / 156 coins; 2026-10 438 ev / 165 coins; 2026-11 143 ev / 62 coins.

## 4. Per coin (the coins with at least 20 events; the whole table, every coin with an event, is `per-coin.csv`, the events `events.csv`)

`half ≤ 1 s / 10 s / 60 s / any` = events whose price came back to half the way to the centre within that time; `centre ≤ 60 s / any` = back to the centre; `repeat`, `decay`, `with-us` = medians of the tape columns of the events of the coin.

| coin | events ↓ / ↑ | days | bursts | NATR % (med) | depth from centre % med [max] | half ≤1 / ≤10 / ≤60 / any s | centre ≤60 / any | median time to half s | width s | repeat | decay | with-us 1 s | deeper > 1 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGTUSDT | 117 (36 / 81) | 77 | 108 | 0.42 | 4.3 [18.1] | 92 / 109 / 116 / 116 | 48 / 70 | 0.00 | 0.00 | 0.50 | 0.06 | 0.65 | 3 |
| AKEUSDT | 77 (42 / 35) | 48 | 67 | 0.51 | 4.5 [27.4] | 25 / 62 / 77 / 77 | 53 / 67 | 3.83 | 6.44 | 0.60 | 0.16 | 0.65 | 11 |
| BULLAUSDT | 74 (33 / 41) | 55 | 73 | 0.48 | 4.4 [25.5] | 47 / 68 / 74 / 74 | 34 / 52 | 0.04 | 0.04 | 0.45 | 0.07 | 0.68 | 5 |
| AINUSDT | 72 (27 / 45) | 50 | 66 | 0.45 | 3.9 [25.7] | 37 / 65 / 72 / 72 | 36 / 53 | 0.78 | 1.10 | 0.43 | 0.08 | 0.66 | 7 |
| UAIUSDT | 64 (35 / 29) | 48 | 64 | 0.45 | 4.9 [22.5] | 43 / 56 / 63 / 63 | 19 / 33 | 0.01 | 0.01 | 0.51 | 0.07 | 0.59 | 0 |
| PLAYUSDT | 62 (29 / 33) | 55 | 62 | 0.40 | 3.8 [12.3] | 35 / 52 / 60 / 61 | 23 / 33 | 0.43 | 0.46 | 0.48 | 0.07 | 0.66 | 4 |
| ESPORTSUSDT | 61 (42 / 19) | 43 | 59 | 0.55 | 4.5 [21.5] | 37 / 56 / 60 / 60 | 29 / 40 | 0.32 | 0.55 | 0.45 | 0.08 | 0.65 | 7 |
| BLUAIUSDT | 58 (29 / 29) | 45 | 50 | 0.46 | 3.9 [18.6] | 29 / 49 / 56 / 57 | 29 / 44 | 0.98 | 1.69 | 0.46 | 0.05 | 0.67 | 11 |
| BRUSDT | 58 (20 / 38) | 44 | 56 | 0.51 | 4.2 [14.5] | 35 / 52 / 58 / 58 | 28 / 41 | 0.05 | 0.26 | 0.57 | 0.07 | 0.63 | 4 |
| SIRENUSDT | 54 (22 / 32) | 41 | 51 | 0.46 | 4.1 [38.6] | 21 / 51 / 54 / 54 | 32 / 44 | 1.90 | 4.77 | 0.48 | 0.12 | 0.64 | 4 |
| EVAAUSDT | 53 (26 / 27) | 35 | 45 | 0.45 | 3.9 [13.9] | 33 / 50 / 53 / 53 | 27 / 43 | 0.12 | 0.30 | 0.48 | 0.08 | 0.68 | 3 |
| LABUSDT | 49 (30 / 19) | 37 | 46 | 0.48 | 5.3 [15.4] | 20 / 45 / 49 / 49 | 29 / 40 | 2.53 | 3.64 | 0.45 | 0.12 | 0.59 | 5 |
| QUSDT | 47 (23 / 24) | 33 | 47 | 0.44 | 3.9 [22.2] | 23 / 39 / 47 / 47 | 27 / 37 | 1.80 | 2.72 | 0.47 | 0.07 | 0.71 | 2 |
| VELVETUSDT | 45 (30 / 15) | 35 | 44 | 0.55 | 4.7 [21.5] | 27 / 42 / 45 / 45 | 22 / 34 | 0.39 | 0.72 | 0.40 | 0.09 | 0.62 | 4 |
| BTRUSDT | 42 (15 / 27) | 34 | 41 | 0.41 | 3.2 [25.9] | 19 / 33 / 42 / 42 | 24 / 34 | 2.16 | 3.46 | 0.63 | 0.09 | 0.74 | 6 |
| PTBUSDT | 42 (22 / 20) | 30 | 37 | 0.45 | 4.0 [17.9] | 19 / 32 / 42 / 42 | 20 / 29 | 2.23 | 4.25 | 0.51 | 0.06 | 0.74 | 5 |
| CLOUSDT | 41 (12 / 29) | 32 | 38 | 0.45 | 4.1 [14.0] | 22 / 34 / 41 / 41 | 18 / 30 | 0.76 | 1.63 | 0.62 | 0.08 | 0.61 | 1 |
| SKYAIUSDT | 41 (14 / 27) | 26 | 38 | 0.47 | 4.1 [20.0] | 18 / 35 / 41 / 41 | 23 / 31 | 2.29 | 3.49 | 0.66 | 0.10 | 0.63 | 3 |
| NAORISUSDT | 39 (13 / 26) | 32 | 38 | 0.41 | 4.1 [10.2] | 27 / 36 / 38 / 38 | 12 / 28 | 0.00 | 0.00 | 0.46 | 0.03 | 0.66 | 1 |
| TRADOORUSDT | 39 (19 / 20) | 25 | 36 | 0.50 | 4.4 [21.2] | 21 / 28 / 39 / 39 | 21 / 29 | 0.88 | 1.86 | 0.41 | 0.11 | 0.71 | 0 |
| HUSDT | 38 (15 / 23) | 29 | 35 | 0.40 | 4.5 [39.6] | 31 / 37 / 38 / 38 | 12 / 22 | 0.01 | 0.01 | 0.70 | 0.06 | 0.62 | 2 |
| JCTUSDT | 38 (20 / 18) | 32 | 38 | 0.45 | 3.7 [7.8] | 23 / 30 / 36 / 36 | 20 / 27 | 0.06 | 0.07 | 0.64 | 0.05 | 0.67 | 1 |
| ZEREBROUSDT | 38 (18 / 20) | 29 | 37 | 0.47 | 4.5 [29.3] | 24 / 31 / 38 / 38 | 12 / 25 | 0.00 | 0.00 | 0.66 | 0.09 | 0.63 | 1 |
| AIOTUSDT | 37 (22 / 15) | 28 | 35 | 0.45 | 4.0 [26.8] | 17 / 34 / 37 / 37 | 22 / 28 | 1.17 | 1.36 | 0.38 | 0.04 | 0.69 | 1 |
| TAUSDT | 37 (21 / 16) | 26 | 34 | 0.40 | 3.7 [7.0] | 23 / 32 / 36 / 36 | 19 / 27 | 0.11 | 0.11 | 0.44 | 0.07 | 0.69 | 4 |
| TACUSDT | 36 (16 / 20) | 27 | 33 | 0.46 | 4.9 [16.8] | 16 / 29 / 35 / 35 | 15 / 24 | 1.22 | 1.93 | 0.51 | 0.16 | 0.61 | 2 |
| MYXUSDT | 35 (28 / 7) | 30 | 33 | 0.41 | 3.7 [13.5] | 27 / 30 / 34 / 34 | 4 / 12 | 0.01 | 0.01 | 0.41 | 0.05 | 0.63 | 1 |
| 4USDT | 34 (18 / 16) | 29 | 33 | 0.43 | 3.4 [12.6] | 21 / 30 / 34 / 34 | 16 / 25 | 0.08 | 0.09 | 0.59 | 0.08 | 0.71 | 1 |
| BEATUSDT | 34 (23 / 11) | 31 | 34 | 0.42 | 4.1 [25.3] | 18 / 29 / 34 / 34 | 12 / 17 | 0.93 | 1.51 | 0.46 | 0.10 | 0.57 | 0 |
| BUSDT | 34 (19 / 15) | 28 | 32 | 0.41 | 4.2 [15.9] | 19 / 28 / 33 / 34 | 16 / 25 | 0.36 | 0.67 | 0.40 | 0.08 | 0.63 | 2 |
| HANAUSDT | 34 (10 / 24) | 24 | 30 | 0.39 | 3.8 [14.9] | 24 / 33 / 34 / 34 | 15 / 22 | 0.00 | 0.00 | 0.53 | 0.04 | 0.66 | 1 |
| TAKEUSDT | 34 (12 / 22) | 26 | 32 | 0.46 | 3.5 [18.8] | 13 / 27 / 33 / 33 | 16 / 28 | 2.41 | 3.53 | 0.51 | 0.07 | 0.77 | 2 |
| BASUSDT | 33 (8 / 25) | 25 | 30 | 0.39 | 3.9 [15.7] | 19 / 28 / 33 / 33 | 15 / 25 | 0.04 | 1.11 | 0.61 | 0.05 | 0.65 | 1 |
| XNYUSDT | 33 (11 / 22) | 28 | 32 | 0.44 | 3.9 [15.6] | 16 / 25 / 33 / 33 | 21 / 24 | 1.54 | 5.26 | 0.65 | 0.06 | 0.67 | 3 |
| PIPPINUSDT | 32 (12 / 20) | 27 | 31 | 0.53 | 3.9 [18.1] | 17 / 27 / 32 / 32 | 14 / 25 | 0.72 | 0.83 | 0.49 | 0.19 | 0.55 | 1 |
| 币安人生USDT | 30 (19 / 11) | 22 | 28 | 0.44 | 4.2 [11.5] | 20 / 28 / 30 / 30 | 13 / 20 | 0.01 | 0.02 | 0.48 | 0.05 | 0.61 | 2 |
| BROCCOLIF3BUSDT | 29 (14 / 15) | 23 | 29 | 0.42 | 4.8 [21.0] | 23 / 27 / 29 / 29 | 12 / 19 | 0.01 | 0.01 | 0.35 | 0.05 | 0.67 | 0 |
| IDOLUSDT | 28 (12 / 16) | 17 | 27 | 0.55 | 4.4 [11.1] | 8 / 22 / 27 / 27 | 14 / 19 | 2.87 | 6.28 | 0.34 | 0.18 | 0.71 | 5 |
| HEIUSDT | 27 (12 / 15) | 22 | 26 | 0.38 | 4.0 [5.8] | 19 / 23 / 27 / 27 | 13 / 20 | 0.00 | 0.00 | 0.61 | 0.04 | 0.65 | 2 |
| KOMAUSDT | 27 (13 / 14) | 25 | 27 | 0.42 | 4.0 [16.2] | 21 / 23 / 25 / 25 | 7 / 13 | 0.00 | 0.00 | 0.41 | 0.07 | 0.66 | 1 |
| APRUSDT | 26 (12 / 14) | 22 | 24 | 0.43 | 3.3 [4.9] | 9 / 20 / 26 / 26 | 15 / 19 | 2.64 | 5.07 | 0.65 | 0.11 | 0.64 | 4 |
| FHEUSDT | 26 (6 / 20) | 22 | 26 | 0.47 | 4.6 [29.8] | 20 / 24 / 26 / 26 | 8 / 13 | 0.00 | 0.00 | 0.58 | 0.08 | 0.63 | 1 |
| MITOUSDT | 26 (17 / 9) | 18 | 20 | 0.42 | 4.6 [19.4] | 14 / 24 / 26 / 26 | 19 / 20 | 0.33 | 1.60 | 0.50 | 0.07 | 0.66 | 7 |
| IRYSUSDT | 23 (6 / 17) | 18 | 22 | 0.39 | 3.9 [13.2] | 17 / 22 / 23 / 23 | 7 / 14 | 0.01 | 0.03 | 0.80 | 0.10 | 0.65 | 1 |
| SYNUSDT | 23 (13 / 10) | 20 | 23 | 0.41 | 4.0 [38.4] | 11 / 20 / 23 / 23 | 9 / 15 | 1.58 | 1.58 | 0.42 | 0.08 | 0.69 | 1 |
| LYNUSDT | 22 (14 / 8) | 19 | 21 | 0.42 | 4.2 [14.2] | 6 / 14 / 22 / 22 | 9 / 16 | 7.19 | 9.50 | 0.63 | 0.11 | 0.58 | 2 |
| MUSDT | 22 (8 / 14) | 17 | 21 | 0.41 | 4.5 [29.6] | 10 / 19 / 22 / 22 | 11 / 18 | 2.39 | 4.03 | 0.58 | 0.09 | 0.61 | 1 |
| POWERUSDT | 22 (12 / 10) | 16 | 21 | 0.51 | 4.1 [45.1] | 13 / 17 / 22 / 22 | 5 / 12 | 0.48 | 0.54 | 0.47 | 0.11 | 0.56 | 3 |
| VICUSDT | 22 (12 / 10) | 16 | 21 | 0.49 | 3.6 [7.9] | 13 / 19 / 22 / 22 | 16 / 18 | 0.22 | 0.52 | 0.45 | 0.10 | 0.72 | 2 |
| ARCUSDT | 21 (12 / 9) | 12 | 20 | 0.41 | 3.9 [13.5] | 9 / 17 / 21 / 21 | 10 / 15 | 1.09 | 3.94 | 0.82 | 0.11 | 0.62 | 2 |
| PORTALUSDT | 21 (15 / 6) | 13 | 18 | 0.40 | 2.8 [12.8] | 8 / 20 / 20 / 20 | 16 / 17 | 1.61 | 3.08 | 0.60 | 0.15 | 0.70 | 1 |

51 coins with at least 20 events hold 2057 of 3779 events (54 %); coins with 5 – 9 events: 79, with 2 – 4: 128, with one: 62.

## 5. Does a coin repeat its own drawing? (units = coin × side with at least 5 bursts; one row per burst, the median of its events)

Three columns of a drawing: the depth from the centre, the time to half (600 s when none), the repeat ratio (each in log, standardised over all bursts). A unit's spread = the median absolute deviation of its bursts, averaged over the three columns. Null: the same count of bursts drawn at random from all bursts (a pooled shuffle, 4000 draws; p = share of draws with a spread at or below the observed one). Expected by chance: 5 % of the units at p ≤ 0.05.

- Units tested: 215 (129 coins, 2722 of 3549 bursts). **Units with p ≤ 0.05: 26 (chance expects 10.8; P(≥ 26 | chance) = 0.000); p ≤ 0.01: 7 (chance expects 2.1).**
- Each column alone (the same shuffles): units with p ≤ 0.05 on depth_c: 9, half_s: 29, repeat: 19 (chance expects 10.8 each); units whose median time to half is under 50 ms: 57 of 215 (the pin that is back at once: that column is floored, so a unit of pins has no spread in it).
- Persistence: units with at least 6 bursts (178), the first half of the bursts in time against the second half, medians of the standardised column, Spearman across units: depth_c rho 0.05 (permutation p 0.478); half_s rho 0.25 (permutation p 0.001); repeat rho 0.12 (permutation p 0.117).

Units with p ≤ 0.05 (the spread below a random draw; the list is a count of what repeats, no coin is picked from it):

| unit | bursts | events | spread | p | depth from centre % (median of bursts) | time to half s (median) | repeat (median) | first half → second half medians (depth / half / repeat, standardised) |
|---|---|---|---|---|---|---|---|---|
| HANAUSDT ↑ | 20 | 24 | 0.21 | 0.0005 | 3.9 | 0.00 | 0.57 | +0.1 / -1.2 / -0.1 → -0.3 / -1.2 / +0.2 |
| TLMUSDT ↑ | 5 | 5 | 0.06 | 0.0022 | 3.2 | 0.00 | 0.68 | -0.3 / -0.4 / -1.2 → -0.4 / -1.2 / +0.3 |
| AGTUSDT ↓ | 34 | 36 | 0.29 | 0.0025 | 4.2 | 0.00 | 0.50 | +0.1 / -1.2 / +0.1 → -0.0 / -1.2 / -0.1 |
| AGTUSDT ↑ | 73 | 80 | 0.37 | 0.0037 | 4.4 | 0.00 | 0.50 | +0.3 / -1.2 / +0.3 → +0.2 / -1.2 / -0.5 |
| TRUTHUSDT ↑ | 11 | 11 | 0.19 | 0.0040 | 3.7 | 0.00 | 0.92 | -0.3 / -1.2 / +0.7 → +0.0 / -1.2 / +0.5 |
| NAORISUSDT ↑ | 24 | 25 | 0.27 | 0.0057 | 3.8 | 0.00 | 0.54 | +0.1 / -1.2 / +0.1 → -0.3 / -1.2 / -0.1 |
| AIOTUSDT ↑ | 14 | 15 | 0.23 | 0.0065 | 3.6 | 0.00 | 0.51 | -0.1 / -1.2 / +0.2 → -0.2 / +0.2 / -0.1 |
| JCTUSDT ↑ | 18 | 18 | 0.27 | 0.0102 | 3.7 | 0.01 | 0.71 | -0.0 / -1.2 / +0.7 → -0.3 / -0.6 / +0.3 |
| HEIUSDT ↓ | 11 | 12 | 0.20 | 0.0107 | 4.0 | 0.00 | 0.60 | -0.0 / -1.1 / +0.2 → -0.1 / -1.2 / -0.2 |
| HUSDT ↑ | 21 | 23 | 0.28 | 0.0115 | 4.6 | 0.00 | 0.70 | +0.4 / -1.0 / +0.1 → -0.1 / -1.1 / +0.4 |
| PUMPBTCUSDT ↓ | 5 | 6 | 0.11 | 0.0125 | 4.8 | 0.01 | 0.69 | +0.6 / -1.0 / +0.4 → +0.2 / -1.1 / +0.3 |
| FHEUSDT ↑ | 20 | 20 | 0.31 | 0.0177 | 4.9 | 0.00 | 0.67 | +0.5 / -1.2 / +0.2 → +0.3 / -1.1 / +0.5 |
| BRUSDT ↑ | 36 | 38 | 0.38 | 0.0192 | 4.5 | 0.01 | 0.57 | -0.1 / -1.1 / +0.1 → +0.6 / -0.6 / +0.1 |
| MYXUSDT ↓ | 25 | 27 | 0.31 | 0.0195 | 3.7 | 0.02 | 0.43 | -0.2 / -1.1 / -0.2 → -0.0 / -1.0 / -0.2 |
| JELLYJELLYUSDT ↓ | 5 | 5 | 0.14 | 0.0235 | 6.7 | 0.00 | 0.76 | +1.1 / -1.2 / +0.5 → +0.0 / -1.0 / +0.3 |
| CLOUSDT ↑ | 26 | 29 | 0.34 | 0.0242 | 3.8 | 0.00 | 0.77 | -0.2 / -0.6 / +0.5 → +0.2 / -1.2 / +0.4 |
| BULLAUSDT ↑ | 40 | 41 | 0.39 | 0.0252 | 4.1 | 0.02 | 0.51 | -0.1 / -1.1 / -0.1 → +0.1 / -0.0 / +0.0 |
| UAIUSDT ↑ | 28 | 28 | 0.34 | 0.0252 | 4.8 | 0.00 | 0.59 | +0.4 / +0.1 / -0.6 → +0.2 / -1.2 / +0.2 |
| HEMIUSDT ↓ | 7 | 7 | 0.19 | 0.0257 | 3.2 | 0.00 | 0.50 | +0.0 / -1.2 / +0.2 → -0.5 / -0.4 / -0.3 |
| KOMAUSDT ↑ | 14 | 14 | 0.29 | 0.0302 | 3.7 | 0.00 | 0.65 | +0.6 / -1.2 / +0.2 → -0.4 / -1.2 / +0.2 |
| INITUSDT ↑ | 6 | 6 | 0.20 | 0.0332 | 3.1 | 3.46 | 0.41 | -0.3 / +0.6 / -0.1 → -0.6 / +0.8 / -0.4 |
| 币安人生USDT ↑ | 11 | 11 | 0.25 | 0.0337 | 4.1 | 0.00 | 0.43 | +0.8 / -1.1 / -0.3 → -0.0 / -1.2 / -0.1 |
| AINUSDT ↑ | 41 | 45 | 0.42 | 0.0370 | 3.9 | 0.03 | 0.43 | -0.2 / -1.1 / +0.4 → +0.6 / +0.6 / -0.6 |
| BASUSDT ↑ | 23 | 25 | 0.35 | 0.0417 | 3.9 | 0.00 | 0.61 | -0.0 / -1.2 / +0.6 → +0.0 / -1.0 / -0.1 |
| AKEUSDT ↓ | 36 | 42 | 0.42 | 0.0422 | 4.5 | 4.18 | 0.53 | -0.1 / +0.6 / +0.0 → +0.3 / +0.9 / +0.0 |
| IRYSUSDT ↑ | 17 | 17 | 0.32 | 0.0440 | 3.9 | 0.00 | 0.85 | +0.2 / -1.2 / +0.6 → -0.2 / -0.6 / -0.4 |

## 6. Nine examples (chosen by the rules in the second column, written in the code before the rows were read; pictures `examples-1.png` … `examples-3.png`, three examples each)

| # | rule | coin, side | time of the extreme print, GMT+4 | depth from the centre / from the bar, % (MAD units) | back to half: % / s | back to the centre: % / s | best return in 600 s, % | notional 0.5 s before → after, USDT (repeat) | with-us share and prints in the 1 s before the half return | wick width at half depth, s |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | typical event of AGTUSDT, one of the 3 coins with the most bursts (the event nearest to the coin's own median depth and time to half) | AGTUSDT down | 07.05.2026 19:10:47.072 | 4.3 / 4.3 (25.3) | 2.25 / 0.000 | 4.50 / 2.60 | 5.36 | 20 649 → 25 654 (1.24) | 0.06, 165 prints, 21 094 USDT | 0.001 |
| 2 | typical event of BULLAUSDT, one of the 3 coins with the most bursts (the event nearest to the coin's own median depth and time to half) | BULLAUSDT down | 16.04.2026 13:54:08.912 | 4.5 / 3.8 (13.9) | 2.36 / 0.028 | 4.71 / none | 4.09 | 63 353 → 21 390 (0.34) | 0.03, 395 prints, 65 332 USDT | 0.035 |
| 3 | typical event of AKEUSDT, one of the 3 coins with the most bursts (the event nearest to the coin's own median depth and time to half) | AKEUSDT up | 08.10.2026 14:07:15.056 | 4.5 / 3.5 (2.5) | 2.16 / 3.650 | 4.33 / 430.92 | 8.32 | 87 279 → 30 445 (0.35) | 0.56, 272 prints, 16 814 USDT | 5.045 |
| 4 | the deepest event that came back to half within 600 s | SOONUSDT up | 17.04.2026 09:00:03.048 | 138.4 / 78.6 (1 282) | 29.03 / 0.000 | 58.05 / none | 51.79 | 872 148 → 163 995 (0.19) | 0.21, 796 prints, 872 156 USDT | 0.000 |
| 5 | the deepest event with no half return within 600 s | KOMAUSDT down | 15.06.2026 16:33:02.270 | 16.2 / 5.6 (9.9) | 9.68 / none | 19.35 / none | 9.20 | 59 968 → 8 644 (0.14) | –, – prints, – USDT | – |
| 6 | a second, deeper leg: the event whose later extreme is nearest to two more depths | RAREUSDT up | 18.01.2026 00:37:12.152 | 3.1 / 2.7 (1.7) | 1.51 / 0.378 | 3.02 / 5.56 | 3.95 | 2 851 → 43 827 (15.37) | 0.97, 70 prints, 40 503 USDT | 2.111 |
| 7 | the deepest one-print wick (width at half depth ≤ 10 ms) not taken above | 1000000BOBUSDT up | 05.10.2026 11:04:09.014 | 23.7 / 19.7 (53.3) | 9.58 / 0.000 | 19.17 / 54.27 | 22.83 | 1 200 240 → 393 573 (0.33) | 0.10, 2 059 prints, 1 200 848 USDT | 0.000 |
| 8 | the unit with the smallest spread p (HANAUSDT up, p = 0.0005): the burst nearest to its median | HANAUSDT up | 26.08.2026 04:19:03.829 | 3.8 / 2.2 (29.8) | 1.82 / 0.001 | 3.65 / none | 2.87 | 50 675 → 25 849 (0.51) | 0.00, 63 prints, 51 341 USDT | 0.001 |
| 9 | the deepest event of the busiest date (2026-08-22, 57 events) not taken above | HUSDT up | 22.08.2026 09:15:04.039 | 26.4 / 18.7 (2.6) | 10.46 / 4.978 | 20.91 / 142.05 | 25.41 | 47 422 → 10 289 (0.22) | 0.44, 71 prints, 3 773 USDT | 5.068 |

Pictures: top row = the price per second from 120 s before to 300 s after the extreme print (blue band = lowest to highest price of the second, grey = the centre, dashed = the centre frozen at the extreme, dotted = half way, red = the extreme print); middle row = the same 3 s before to 10 s after in 100-ms bins; bottom row = the notional by taker side per 100 ms (green taker buy up, purple taker sell down).


