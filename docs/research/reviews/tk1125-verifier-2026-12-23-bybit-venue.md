# TK-1125 verifier: the live rule on Bybit's own book, stage 1, November (H-511, PS-1519 + PS-1520), 23.12.2026

Object: `t3/tk1125-bybit-venue` @ ffceb75b2783accdec7276301fdf32b9b465a7c4 (19 files). Page: `bybit-venue-draft.md` with Amendment 1.
**Verdict: LAND.** Every number I recounted is the note's. One word to change (section 5); no decision rests on it.
Scope vs owner words: «опять взлом системы за счет риска» - row 2 is told at Binance's drawdown, as he asked; «историю воспринимать так как ты считаешь очевидно нельзя» - the days before and after Bybit's move stand as two rows. One month, one door, no word: the page and no more.
Speed first: no fetch and no engine; the stored lots and books only. The tables in seconds, the five books in 42 s on 1.5 cores.
CI of the head SHA: GC success, Quality success.

## 1. The headline and the prices of the exit
Own script from `lots.tsv` and `prices.tsv` (979 lots, four grids): $ = size x (our side's move from the fill to the price, less 0.049 %), R = $ / 5. $ and the step class are equal to `lots-read.tsv` on 979 of 979; the price is the worse of the two states on 979 of 979. Bands by my own draws (another generator, 4 000, the same ten 3-day blocks).

| fine step, 68.50 lots a grid | the note | mine |
|---|---|---|
| worse of the two states | +0.12 [-0.13 .. +0.61], 42 $ | +0.121 [-0.13 .. +0.64], 41.6 $ |
| last state at or before the arrival | +0.50 [+0.34 .. +0.86], 170 $ | +0.497 [+0.34 .. +0.89], 170.2 $ |
| first state after it | +0.16 [-0.10 .. +0.64], 53 $ | +0.156 [-0.10 .. +0.66], 53.4 $ |
| PS-1513's print rule | +0.28 [+0.02 .. +0.75], 94 $ | +0.275 [+0.03 .. +0.79], 94.3 $ |
| the engine's model | +0.44 [+0.24 .. +0.83], 152 $ | +0.444 [+0.24 .. +0.85], 152.1 $ |
| every contract (244.75) / coarse step (176.25) | +0.09 / +0.08 | +0.092 / +0.081 |

The most held at once by the fine lots is 480 $ a grid, so «the deposit refuses no fine lot» is right.

## 2. Row 2 and the pairs
Binance's lots read by my own code from `thin-window` (`run-db`, `all-deposit-lots.tsv`), own deposit (500 $, first come first served, a grid), own drawdown and Sharpe:

| | $ | % | drawdown % | Sharpe | worst day $ | % at Binance's drawdown |
|---|---|---|---|---|---|---|
| fine: Binance / Bybit / both | 277.4 / 41.6 / 319.0 | 55.5 / 8.3 / 31.9 | 8.23 / 9.84 / 5.59 | 8.9 / 2.6 / 8.5 | -20.0 / -26.7 / -29.8 | 55.5 / 7.0 / **47.0** |
| every: Binance / Bybit / both | 389.7 / 107.8 / 497.5 | 77.9 / 21.6 / 49.8 | 15.44 / 24.98 / 12.98 | 8.4 / 3.3 / 7.6 | -34.2 / -36.2 / -37.6 | 77.9 / 13.3 / 59.2 |

All equal to the note. 47.0 against 55.5: in November Bybit's half of the money lowered the result at the same risk.
Pairs within 60 s: 31.75 a grid, both lose 39.4 %, Bybit's lot 61.4 %, Binance's 59.8 %; equal. If the two were independent, both would lose in 36.8 %. Bybit's lots with a pair -0.34 [-0.57 .. +0.18], without one +0.52 [+0.01 .. +1.04]; the paired lots on Binance +0.005 R.

## 3. Five exits by hand from the raw books
Own replay (snapshot, changes, size 0 removes a level), whole order through our side, level by level:

| exit | age / wait, ms | last state: mine / stored | first after: mine / stored |
|---|---|---|---|
| FIGHTUSDT short, 1796045194629 | 3 / 17 | 0.02061655 / 0.02061464 | 0.02063116 / 0.02062759 |
| ARIAUSDT long, 1793676143941 | 15 / 5 | 0.1047890 / 0.1047785 | 0.1048394 / 0.1048338 |
| AKEUSDT short, 1794585894754 | 5 / 15 | 0.01182189 / 0.01181939 | 0.01183085 / 0.01182823 |
| JCTUSDT long, 1794144731581 | 2 / 18 | 0.01091782 / 0.01091918 | 0.01092613 / 0.01092610 |
| TAUSDT long, 1794534155425 (the widest gap left) | 16 / 4 | 0.1069000 / 0.1068846 | 0.1009218 / 0.1009392 |

Stamps, best bid and ask are equal on all five; no gap in the update id. The prices differ by at most 2.2 hundredths of a per cent, both ways: the walker spreads the $ inside its bands. On a 300 $ lot that is 0.07 $, 0.013 R.

## 4. Order and code
- `prices.tsv` is the same file (md5 278381ae) in f8440b1b7, in the head and on srv. That commit has no `venue_read.rs`; GitHub started its CI at 12:12:37 UTC, the read was written at 12:15:33 UTC. The prices were pushed before any R.
- `venue.rs`: the send of the exit from the tape, + 4 ms, last state at or before and first after it, over 100 ms or too little depth = no book (none). `venue_read.rs`: fees 0.014 % in and 0.035 % out, 3-day blocks from 1 November, one deposit a grid. As the page has it. The changes in `blind.rs`, `mod.rs`, `stophole.rs` only open existing functions.

## 5. Text
In «Gate», replace «level by level differs by up to 2 bps» by «level by level differs by about 2 bps, both ways (2.2 at most on 8 lots)».

## Not checked
The engine's fills and stops themselves; the fills within 4 ms, the size cut and the kinds `both` / `near` / `own` (tape rows); stage 2.
