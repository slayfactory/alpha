## (b) of 100 events N — descriptive, after the read (found on these data; the four primary tests are in `s1b.md`)

Primary line only (events with ≥ 1 matched quiet moment; 41 % of the start anchors — the mild flushes). + = price down after the anchor. **All slices below share the same control** (the matched quiet moments of `control_grid`, which drops a quiet moment when a liquidation print follows within 5 min — selected with look-ahead, critic round 22), so a slice is not an independent check of the effect. Base = of 100 events, N whose MATCHED MEAN (mean of ≤ 5 quiet moments of the same coin with the same prior move) is down. Effect = event return − its matched mean. Cost scale = 6.3 bps (round trip, taker, PS-1353 §2): a scale, not a net result (no slippage, no queue, no latency).

| t | h | events | coins | of 100 events: price down | of 100 matched: down (base) | of 100: effect > 0 | of 100: effect > 6,3 bps | mean effect bps | median effect bps | mean raw / mean matched bps | median raw bps | of 100: raw down > 6,3 / up > 6,3 bps |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| end | 300 s | 35619 | 444 | 49 | 30 | 58 | 53 | +16.3 | +10.5 | +0.9 / -15.4 | -1.2 | 43 / 45 |
| start | 300 s | 34303 | 428 | 47 | 27 | 58 | 53 | +18.8 | +10.5 | +0.5 / -18.3 | -2.6 | 42 / 47 |
| end | 60 s | 36448 | 456 | 49 | 36 | 56 | 45 | +5.1 | +3.1 | +0.2 / -4.9 | +0.0 | 38 / 38 |
| start | 60 s | 35247 | 440 | 46 | 34 | 54 | 44 | +6.6 | +2.7 | +0.4 / -6.2 | -1.6 | 36 / 42 |

### Slices — end anchor, h = 300 s, primary line

| slice | events | coins (≥ 3 ep.) | per-coin share > 0 | sign p (raw) | median per-coin bps | of 100 events: effect > 0 | of 100: effect > 6,3 bps | mean effect bps | mean raw bps | of 100: raw down > 6,3 / up > 6,3 bps |
|---|---|---|---|---|---|---|---|---|---|---|
| all | 35619 | 368 | 79 % | 5.8e-31 | +12.9 | 58 | 53 | +16.3 | +0.9 | 43 / 45 |
| in market minutes (>= 5 coins with the same kind of anchor in the minute) | 20749 | 336 | 71 % | 2.3e-15 | +10.8 | 57 | 52 | +12.6 | -1.0 | 42 / 46 |
| outside market minutes | 14870 | 258 | 84 % | 2.2e-29 | +20.5 | 60 | 55 | +21.4 | +3.4 | 45 / 45 |
| the 10 % of coins with the most episodes | 21414 | 54 | 98 % | 6.1e-15 | +15.4 | 60 | 54 | +17.7 | +1.1 | 43 / 44 |
| the other 90 % of coins | 14205 | 314 | 76 % | 4.3e-21 | +12.1 | 56 | 52 | +14.1 | +0.6 | 43 / 47 |
| days 1–7 of the month | 9637 | 245 | 78 % | 1.4e-18 | +14.4 | 60 | 54 | +17.0 | +1.8 | 45 / 44 |
| days 8–14 of the month | 9631 | 242 | 78 % | 4.3e-19 | +11.6 | 57 | 52 | +16.3 | +0.4 | 42 / 47 |
| days 15–21 of the month | 9662 | 237 | 70 % | 1.4e-09 | +9.4 | 58 | 54 | +14.7 | +0.1 | 43 / 45 |
| days 22–28 of the month | 5307 | 154 | 74 % | 2e-09 | +11.7 | 59 | 53 | +17.4 | +0.8 | 42 / 45 |
| days 29–30 of the month | 1382 | 75 | 77 % | 2.2e-06 | +14.1 | 59 | 52 | +18.3 | +3.6 | 41 / 44 |
| prior 1-min move down (r1 < 0) | 27592 | 364 | 80 % | 2.5e-31 | +14.4 | 59 | 54 | +18.0 | +1.2 | 43 / 46 |
| prior 1-min move up (r1 > 0) | 7660 | 230 | 66 % | 1.2e-06 | +6.8 | 57 | 52 | +10.3 | -0.3 | 44 / 43 |
| cluster of < 3 prints (below the median) | 3395 | 247 | 69 % | 1.4e-09 | +14.8 | 58 | 53 | +13.9 | -0.3 | 44 / 45 |
| cluster of >= 3 prints | 32224 | 348 | 76 % | 2.7e-23 | +13.1 | 59 | 53 | +16.6 | +1.0 | 43 / 45 |

### Slices — start anchor, h = 300 s, primary line

| slice | events | coins (≥ 3 ep.) | per-coin share > 0 | sign p (raw) | median per-coin bps | of 100 events: effect > 0 | of 100: effect > 6,3 bps | mean effect bps | mean raw bps | of 100: raw down > 6,3 / up > 6,3 bps |
|---|---|---|---|---|---|---|---|---|---|---|
| all | 34303 | 358 | 78 % | 2.1e-28 | +13.8 | 58 | 53 | +18.8 | +0.5 | 42 / 47 |
| in market minutes (>= 5 coins with the same kind of anchor in the minute) | 20053 | 327 | 75 % | 1.7e-20 | +13.7 | 58 | 53 | +16.4 | +0.8 | 42 / 46 |
| outside market minutes | 14250 | 260 | 75 % | 2.9e-16 | +19.7 | 59 | 54 | +22.2 | +0.1 | 42 / 48 |
| the 10 % of coins with the most episodes | 20567 | 54 | 98 % | 6.1e-15 | +20.0 | 60 | 55 | +20.0 | +1.1 | 42 / 45 |
| the other 90 % of coins | 13736 | 304 | 75 % | 8.4e-19 | +12.2 | 56 | 52 | +17.1 | -0.3 | 42 / 49 |
| days 1–7 of the month | 9381 | 244 | 77 % | 7.3e-18 | +20.0 | 60 | 55 | +20.8 | +3.8 | 45 / 44 |
| days 8–14 of the month | 9204 | 237 | 76 % | 1.5e-15 | +14.6 | 57 | 52 | +19.7 | +0.1 | 41 / 48 |
| days 15–21 of the month | 9355 | 227 | 73 % | 2.1e-12 | +10.1 | 58 | 54 | +16.8 | -1.8 | 42 / 47 |
| days 22–28 of the month | 5045 | 159 | 67 % | 1.5e-05 | +10.7 | 58 | 52 | +17.9 | +0.1 | 40 / 47 |
| days 29–30 of the month | 1318 | 68 | 69 % | 0.0022 | +6.9 | 58 | 51 | +16.8 | -1.4 | 37 / 47 |
| prior 1-min move down (r1 < 0) | 32482 | 357 | 78 % | 4.2e-27 | +13.7 | 58 | 53 | +19.1 | +0.2 | 42 / 47 |
| prior 1-min move up (r1 > 0) | 1746 | 115 | 64 % | 0.0027 | +9.4 | 60 | 53 | +12.9 | +5.0 | 49 / 38 |
| cluster of < 3 prints (below the median) | 3475 | 257 | 69 % | 1.4e-09 | +11.3 | 57 | 52 | +14.9 | -2.2 | 41 / 48 |
| cluster of >= 3 prints | 30828 | 330 | 78 % | 2.8e-26 | +15.0 | 59 | 53 | +19.3 | +0.8 | 42 / 46 |
