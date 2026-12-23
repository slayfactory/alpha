# TK-1125 / H-511 (PS-1519 + PS-1520): the live rule on Bybit's own book - stage 2, 1 October - 18 December

Protocol: `bybit-venue-draft.md` (with Amendment 1). Cell 1504, four grids, sums / 4. Fine step unless said; $ a grid on one 500 $ deposit. Tables: `bybit-venue/stage2/`.

## The word: **not told apart** - mean R a lot **+0.152** [-0.001 .. +0.367], 296.50 lots a grid
- 3-day blocks from 1 October (27), 4 000 draws, seed 1, 95 %; all 79 days. The band holds zero by 0.0014 R.
- The 49 days beside November (the door was read on November): **+0.173 [+0.007 .. +0.429]**, 227.00 lots. It stands beside the word and is not the word.

Zero is on the edge: seeds 2 - 7 put the lower end at +0.001 .. +0.005. By coin [-0.07 .. +0.39]. BTWUSDT gives half of the $; without it +0.09 [-0.07 .. +0.30].

## Row 2 of the page: what Bybit adds to Binance (79 days)
Binance: `thin-window/run-db` at its own book's $, fine lots its deposit takes (406.25 a grid filled).

| book | | $ | % | drawdown % | Sharpe | worst day % | at Binance's drawdown: % | worst day % |
|---|---|---|---|---|---|---|---|---|
| fine | Binance alone, 500 $ | 1 001 | 200.1 | 10.5 | 10.5 | -7.1 | 200.1 | -7.1 |
| fine | Bybit alone, 500 $ | 226 | 45.2 | 17.5 | 3.4 | -10.2 | 27.1 | -6.1 |
| fine | 500 $ on each (% of 1 000 $) | 1 227 | 122.7 | 7.9 | 10.9 | -4.2 | **162.7** | **-5.6** |
| every | Binance alone | 1 334 | 266.9 | 31.2 | 10.0 | -12.2 | 266.9 | -12.2 |
| every | Bybit alone | 342 | 68.5 | 41.5 | 2.9 | -12.9 | 51.5 | -9.7 |
| every | 500 $ on each | 1 677 | 167.7 | 27.2 | 8.6 | -11.2 | 192.2 | -12.8 |

- At Binance's drawdown, half the money moved to Bybit gives **-37 points** against Binance alone (fine), Sharpe +0.4, worst day 1.5 points smaller.
- 250 $ on each at 2.5 $ a stop: the same % (sizes halve; the fill cap, which would not, is left out of this equality).
- Fine pairs (same coin and side within 60 s): 164.00 a grid; both lose 43 %, Bybit's lot loses 63 %, Binance's 56 %. Bybit's lots with a Binance lot: -0.16 R; without: +0.54 (below).

## Row 1: the owner's set, and the months
| set | lots | mean R [95 %] | $ | % of 500 | drawdown $ | Sharpe | won % | win / loss | worst $ | long / short $ |
|---|---|---|---|---|---|---|---|---|---|---|
| fine | 296.50 | +0.152 [-0.001 .. +0.367] | 226 | 45.2 | 87 | 3.4 | 47 | 1.42 | -24.54 | 145 / 81 |
| every contract | 833.00 | +0.063 [-0.042 .. +0.203] | 342 | 68.5 | 207 | 2.9 | 45 | 1.40 | -24.54 | 229 / 114 |
| coarse step | 536.50 | +0.014 [-0.113 .. +0.190] | 123 | 24.6 | 192 | 1.4 | 44 | 1.38 | -23.14 | 87 / 36 |
| October | 131.50 | +0.201 [-0.058 .. +0.649] | 132 | 26.5 | 87 | 4.0 | 48 | 1.40 | -24.54 | 160 / -27 |
| November | 69.50 | +0.086 [-0.201 .. +0.480] | 30 | 6.0 | 49 | 2.0 | 43 | 1.53 | -11.77 | -29 / 58 |
| December 1-18 | 95.50 | +0.134 [+0.011 .. +0.365] | 64 | 12.7 | 63 | 4.1 | 47 | 1.36 | -14.01 | 14 / 50 |
| 49 days beside November | 227.00 | +0.173 [+0.007 .. +0.429] | 196 | 39.2 | 87 | 4.1 | 48 | 1.39 | -24.54 | 173 / 23 |

- Median МПП / МПУ (fine): +2.70 % / -1.47 %. Profit factor 1.25. Trades = lots for fine (every contract: 798.50 of 833.00 taken by the deposit). Month rows: band over the month's own blocks.
- November here against stage 1: the same 68.50 lots with the same R each, plus one lot a grid (EVAAUSDT, 30 Nov 23:41 UTC, -2.35 R) that stage 1 dropped: its run ended with 30 November and the window's tail passes midnight: +0.121 -> +0.086.

## Rows 3, 4, 5 (no word each)
| set | lots | mean R [95 %] | $ | % of 500 | drawdown $ | Sharpe | won % | win / loss | worst $ | long / short $ |
|---|---|---|---|---|---|---|---|---|---|---|
| `both` | 258.50 | -0.015 [-0.172 .. +0.180] | -19 | -3.9 | 153 | -0.3 | 44 | 1.26 | -24.54 | 63 / -83 |
| `near` | 32.00 | +1.287 [+0.739 .. +1.784] | 206 | 41.2 | 11 | 6.8 | 72 | 2.66 | -7.14 | 34 / 172 |
| `own` | 6.00 | +1.309 [-1.091 .. +3.488] | 39 | 7.8 | 13 | 2.1 | 50 | 3.97 | -7.04 | 48 / -9 |
| with a Binance lot within 60 s | 164.00 | -0.161 [-0.364 .. +0.121] | -132 | -26.4 | 211 | -2.7 | 37 | 1.30 | -24.54 | 28 / -160 |
| without one | 132.50 | +0.540 [+0.297 .. +0.776] | 358 | 71.5 | 32 | 7.5 | 58 | 1.52 | -18.88 | 117 / 241 |
| before 12 Nov 08:20 UTC | 148.00 | +0.204 [-0.036 .. +0.616] | 151 | 30.2 | 87 | 2.8 | 49 | 1.41 | -24.54 | 150 / 1 |
| after it | 148.50 | +0.101 [-0.072 .. +0.299] | 75 | 14.9 | 63 | 1.9 | 45 | 1.43 | -14.01 | -5 / 80 |
| filled within 4 ms | 79.00 | -0.015 [-0.268 .. +0.281] | -6 | -1.1 | 66 | -0.2 | 41 | 1.44 | -24.54 | 16 / -21 |
| filled later | 217.50 | +0.213 [+0.030 .. +0.454] | 232 | 46.3 | 62 | 4.0 | 49 | 1.43 | -18.88 | 129 / 103 |
| size cut to the $ beyond our price within 4 ms | 296.50 | +0.174 [+0.024 .. +0.377] | 258 | 51.6 | 100 | 3.7 | 47 | 1.51 | -24.54 | 136 / 122 |
| 8 ms in the rush | 296.50 | +0.147 [-0.010 .. +0.366] | 218 | 43.7 | 95 | 3.2 | 46 | 1.43 | -24.54 | 145 / 74 |
| touch a holed minute | 5.00 | +1.022 [+0.273 .. +3.393] | 26 | 5.1 | 5 | 3.0 | 80 | 1.47 | -5.25 | 28 / -3 |
| under 1 M$ the day before | 35.50 | +0.396 [-0.216 .. +0.925] | 70 | 14.1 | 34 | 3.0 | 54 | 1.57 | -24.54 | 26 / 44 |

- Row 4: the lots filled within 4 ms carry -2.5 % of the fine R sum (Binance: 71 %). Size cut: 16.8 % of the lots, 10.1 % of the size.
- Row 5: rush = 1 000 prints and more of the coin in the 24 ms up to the blow: 8 blows, 8.00 fine lots a grid. Their lots are taken from a run with entry (`bf`) and exit (`ml`) at 8 ms, the others at 4 ms: -7 $ (226 -> 219), mean R 0.147.
- The whole book at 8 ms (entry and exit, every lot): 287.50 lots, +0.081 [-0.096 .. +0.314], 117 $, drawdown 20.5 %; both exchanges at Binance's drawdown 143.8 %. Row 5 is the price of 8 ms in 8 blows only.
- Row 3, AKEUSDT 13 November against the public file (`stage2/ake.tsv`): 32 lots of four grids, mean R -0.06; no fill on `RPI` prints alone; `RPI` carries 16.1 % of the $ beyond our price within 4 ms; 10 exit ms hold an `RPI` print, none only `RPI` (7.7 % of the day's rows).
- RPI rows cannot be told apart in the vendor's file (the page's own line).

## The price of the exit, four ways (and the model)
| fine step | mean R [95 %] | $ a grid |
|---|---|---|
| **worse of the two states (the headline)** | +0.152 [-0.001 .. +0.367] | 226 |
| last state at or before the arrival | +0.519 [+0.369 .. +0.746] | 770 |
| first state after it | +0.186 [+0.033 .. +0.402] | 276 |
| PS-1513's print rule | +0.320 [+0.142 .. +0.570] | 474 |
| the engine's model price | +0.469 [+0.306 .. +0.701] | 696 |

As in stage 1, the number hangs on which book state is taken: 10 ms (median) either side of the arrival.

## Gate, before any R (commit `6bc60ad08`; `stage2/gate.txt`)
- Tape: one pass over the three blocks, 26.3 GB, 4 223 days; holed minutes of blows 213 of 34 991 (0.60 %, bar 5 %). The same code first gave five November coins byte for byte (86 of 86 day files). Against stage 1's store: 1 141 November day files, 6 differ, all of 30 November (December's blows add hours), 4 new.
- Lots: 833.00 a grid, fine 296.50 (October 131.50, November 69.50, December 95.50); the page expected 220 - 330.
- Exits rebuilt: 3 332 of 3 332 (8 ms run: 3 188 of 3 188).
- Books: 0 missing at the vendor; lots without a book 0 of 1 186 fine, 9 of 3 332 all (depth 8, state after too late 1). Age of the last state median 10 ms, p90 19; wait for the first after median 11, p90 19.

## Speed (srv, 8 cores; steps over coins, at most 6 threads; every threaded output byte-equal to its one-thread one)
| step | before | after |
|---|---|---|
| blind counts, 79 days | 7 min 56 s (one core) | 39 s |
| money read, November | 32 s | 16 s |
| exit price, 79 days | per-arrival re-reading of the hour file, 576 s on 6 threads | 187 s with each hour file read once (6 threads) |
| books, 3.5 GB | stage 1: 755 s for 1.74 GB, one at a time | 545 s |

Fetch 4 506 s (bound by the venue's candle limit, not by cores); engine, four grids, 4 min 28 s.

## Departures from the brief and the page
- Nothing before 1 October is read, so the blows of 1 October take the own day's price step. The vendor's file of 19 December 00 h is opened for the late prints of 18 December; no print of the 19th is used.
- Bybit's candle service answered errors this day (10016, 10006): a request is now asked up to 12 times, and a throttle answer holds every thread a minute. The one-minute candle cache of the pass lived in `/dev/shm`.
- The vendor's connections were not doubled: the candles were the bound.
- A first 8 ms run moved only the exit's delay and printed a row 5 equal to the headline; it is replaced, the headline does not depend on it.

## How to repeat (stage 2)
```
BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/bybit-venue/alpha-wickentry
# on srv, each a systemd unit: bybit_venue.sh fetch | engine | engine 8 | lots | lots 8 | books | books 8 | price | price 8 | read
```
Code `src/wickentry/bybit/`; srv binaries: fetch and lots `3188d9d3`, engine `5d2d228b`, books, price and read `811a1a83` (the price of `bf334a65` is byte-equal); tables `/data/tk1125/bybit-venue/{tables2,run-all}`, tape and books in `/dev/shm` (lost on reboot).

---

# Stage 1: November alone, no word

Protocol: `bybit-venue-draft.md` (with Amendment 1). Prints and blows as in `bybit.md`; cell 1504, four grids, sums / 4.

## Stage 1: **+0.12 R a lot** [-0.13 .. +0.61], 68.50 lots a grid (fine step)
- At zero or more, so the page's door is open: October and 1 - 18 December are next. **Not fetched, not run.** No word is read on this.
- Band: 3-day blocks from 1 November (10 blocks), 4 000 draws, seed 1, 95 %. R = $ / 5.
- The deposit refuses no fine lot, so "all filled" and "the deposit's lots" are one set.
- **The number hangs on which book state is taken.** 10 ms (median) either side of the arrival the book moves against us:

| fine step, price of the exit | mean R [95 %] | $ a grid |
|---|---|---|
| **worse of the two states (the headline)** | **+0.12 [-0.13 .. +0.61]** | 42 |
| last state at or before the arrival | +0.50 [+0.34 .. +0.86] | 170 |
| first state after it | +0.16 [-0.10 .. +0.64] | 53 |
| PS-1513's print rule | +0.28 [+0.02 .. +0.75] | 94 |
| the engine's model price | +0.44 [+0.24 .. +0.83] | 152 |

## Gate (before any R; commit `f8440b1b74af5c3cbce482d6ea33c892aa6af11f`)
- Lots: 244.75 a grid, fine 68.50 (equal to the page). Filled within 4 ms of the order's arrival: fine 16.1 %, all 24.5 %.
- The exit's send is rebuilt from the tape (`book stophole`'s rule) for 979 of 979 lots of the four grids; arrival = send + 4 ms.
- Books: 168 coin-hours (46 fine first), 1.74 GB, 0 missing. Every arrival's hour starts with a snapshot, so no earlier hour was needed; where one does not, the code replays from the last hour that has one.
- Lots without a book: 0 of 274 fine, 0 of 979. No crossed state, no chain break (the vendor gives no previous id; the hand-dumped hours show no gap in `u`, not counted over all files).
- Age of the last state: median 10 ms, p90 18. Wait for the first after: median 10, p90 19 (fine) / 20 (all).
- The walker against a count by hand (awk, `bybit_venue_hand.awk`), 3 lots, both states each: the same book stamps and prices (`bybit-venue/hand.txt`). The walker spreads $ inside its bands; level by level differs by about 2 bps, both ways (2.2 at most on 8 lots).
- The vendor's Bybit book shows 50 levels a side.

## Rows (no word each), fine step unless said; $ a grid on one 500 $ deposit, November
| set | lots | mean R [95 %] | $ | % of 500 | drawdown $ | Sharpe | won % | win / loss | worst $ | long / short $ |
|---|---|---|---|---|---|---|---|---|---|---|
| fine | 68.50 | +0.12 [-0.13 .. +0.61] | 42 | 8.3 | 49 | 2.6 | 43 | 1.58 | -9.84 | -29 / 70 |
| every contract | 244.75 | +0.09 [-0.11 .. +0.36] | 108 | 21.6 | 125 | 3.3 | 46 | 1.35 | -16.86 | 35 / 73 |
| coarse step | 176.25 | +0.08 [-0.14 .. +0.41] | 66 | 13.3 | 140 | 2.3 | 47 | 1.27 | -16.86 | 63 / 3 |
| `both` | 52.50 | -0.17 [-0.47 .. +0.60] | -46 | -9.2 | 70 | -2.6 | 40 | 1.12 | -9.84 | -47 / 1 |
| `near` | 14.00 | +1.06 [-0.37 .. +1.84] | 74 | 14.9 | 11 | 5.6 | 57 | 3.84 | -5.82 | 6 / 69 |
| `own` | 2.00 | +1.31 [-0.93 .. +3.55] | 13 | 2.6 | 5 | 2.5 | 50 | 3.80 | -4.67 | 13 / 0 |
| with a Binance lot within 60 s | 31.75 | -0.34 [-0.57 .. +0.17] | -55 | -10.9 | 73 | -4.7 | 39 | 0.82 | -9.84 | -43 / -12 |
| without one | 36.75 | +0.52 [+0.02 .. +1.00] | 96 | 19.3 | 17 | 7.8 | 48 | 2.37 | -9.78 | 14 / 82 |
| before 12 Nov 08:20 UTC | 16.50 | +0.23 [-0.19 .. +2.40] | 19 | 3.8 | 16 | 2.8 | 50 | 1.52 | -7.07 | -10 / 29 |
| after it | 52.00 | +0.09 [-0.27 .. +0.73] | 23 | 4.5 | 49 | 1.6 | 41 | 1.62 | -9.84 | -19 / 41 |
| filled within 4 ms | 11.00 | -0.03 [-0.57 .. +0.74] | -2 | -0.3 | 18 | -0.3 | 36 | 1.65 | -6.45 | 4 / -6 |
| filled later | 57.50 | +0.15 [-0.18 .. +0.63] | 43 | 8.6 | 45 | 2.6 | 45 | 1.55 | -9.84 | -33 / 76 |
| size cut to the $ beyond our price within 4 ms | 68.50 | +0.17 [-0.08 .. +0.60] | 59 | 11.8 | 43 | 3.9 | 43 | 1.77 | -9.84 | -18 / 77 |
| touch a holed minute | 2.00 | +0.58 | 6 | 1.2 | 5 | 3.5 | 50 | 2.11 | -5.25 | 11 / -5 |
| under 1 M$ the day before | 12.50 | +0.51 [+0.10 .. +0.96] | 32 | 6.4 | 10 | 5.2 | 52 | 2.32 | -5.55 | 17 / 15 |

- Median МПП / МПУ (fine): +2.84 % / -1.46 %. Trades = lots (every contract: 240.75 of 244.75 taken). Profit factor, every row: `bybit-venue/rows.tsv`.
- The lots filled within 4 ms carry -0.3 of the 8.3 R of the fine step (Binance: 71 % of its R). Size cut: 22.6 % of the fine lots, 12.3 % of the size.
- Sharpe: $ of each of the 30 days (GMT+4 of the exit) / 500, x sqrt 365; drawdown by exit order; both the mean of the four grids.

## Row 2 of the page: what Bybit adds to Binance (November)
Binance: `thin-window/run-db` at its own book's $; fine lots filled 84.75 a grid (equal to the page), its deposit takes 84.00, +277 $.

| book | | $ | % | drawdown % | Sharpe | worst day $ | % at Binance's drawdown |
|---|---|---|---|---|---|---|---|
| fine | Binance alone, 500 $ | 277 | 55.5 | 8.2 | 8.9 | -20 | 55.5 |
| fine | Bybit alone, 500 $ | 42 | 8.3 | 9.8 | 2.6 | -27 | 7.0 |
| fine | 500 $ on each (% of 1 000 $) | 319 | 31.9 | 5.6 | 8.5 | -30 | 47.0 |
| every | Binance alone | 390 | 77.9 | 15.4 | 8.4 | -34 | 77.9 |
| every | Bybit alone | 108 | 21.6 | 25.0 | 3.3 | -36 | 13.3 |
| every | 500 $ on each | 498 | 49.8 | 13.0 | 7.6 | -38 | 59.2 |

- 250 $ on each at 2.5 $ a stop: the same % as 500 $ on each (all sizes halve; the fill cap, which would not, is left out of this equality).
- Fine pairs (same coin and side within 60 s): 31.75 a grid; both lose 39 %, Bybit's lot loses 61 %, Binance's 60 %.

## Not run, not modelled
- Page row 5 (8 ms in the rush) and row 3's AKEUSDT 13 November from the public file: not run.
- The page's "Not modelled" list stands (queue, refusal by the book, Bybit's lateness in a rush, price limit on the exit, size step).
- PS-1513's print row is taken at the same arrival as the books (send + 4 ms), not at the engine's fill time as `bybit price` does.

## How to repeat
```
BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/bybit-venue/alpha-wickentry
scp tools/p42/tk1125/bybit_venue.sh tools/p42/tk1125/bybit_venue_hand.awk srv:/data/tk1125/bybit-venue/
# on srv: systemd-run --unit=tk1125-byvenue-<step> --collect -p MemoryMax=12G -p CPUQuota=300% bash /data/tk1125/bybit-venue/bybit_venue.sh <step>
#   engine (under the lock; the blind stage's script had removed rr-lots.tsv; fills and orders byte-equal) | lots | books --fine-only | books | price | read
```
Code `src/wickentry/bybit/{venue,venue_read}.rs`; srv binary md5 `5acb1ccc`; books in `/dev/shm/tk1125-byvenue/raw` (lost on reboot), tables in `/data/tk1125/bybit-venue/`.
