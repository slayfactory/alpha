# TK-1125 / H-511 (PS-1519 + PS-1520): the live rule on Bybit's own book - stage 1, November, no word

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
