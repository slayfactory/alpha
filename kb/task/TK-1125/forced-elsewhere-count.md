# TK-1125, H-566: forced closing on the other exchanges beside the stick, the count

Law: `forced-elsewhere.md` (not edited). Reader: `looks/src/forced/` (`alpha-look forced --stage fetch | blind | read`). Server tables: `/data/tk1125/forced-elsewhere`.

## Result

**The word «forced closing on OKX feeds the stick» is not shown: +2.7 points of 8 asked, band −7.4 … +14.7 (measured).** With an OKX row 124 blows, 41.1 % go on; without 305, 38.7 %. The difference seen at 80 of 100 is 11.4 points, above the 8 asked: **this is not a «no»**, the data could not show 8 reliably, and a gain up to +14 is not excluded. 33 of the 124 with-blows are one coin (IRYSUSDT), 35 one day (23 October); without that day +4.7 (−9.4 … +19.7), without that coin +3.2 (−11.2 … +17.9).

**The end of the stick:** "no forced row anywhere for 0.5 s" says nothing about the end. Moments up to the extreme: extreme not passed 34.6 %, the same as at any moment (34.6 %).

A verdict on the study is the critic's; no critic has read this.

## Rows without a word

Difference of the share that goes on, with a row against without, at equal size × push, points (band 95 %). Full table with shares, top day and coin: `forced-elsewhere-count/read.txt`.

| row | blows with / without | go on % with / without | difference (band) | seen at 80 of 100 |
|---|---|---|---|---|
| Bybit | 266 / 1 019 | 41.4 / 35.1 | +1.2 (−5.0 … +7.0) | 7.3 |
| Bitget | 156 / 1 038 | 39.7 / 35.4 | −3.5 (−11.0 … +5.2) | 13.2 |
| any of the three | 337 / 1 065 | 40.1 / 34.6 | +1.5 (−3.9 … +7.3) | 7.5 |
| Binance's own | 421 / 1 389 | 36.8 / 34.7 | +1.6 (−3.1 … +6.4) | 7.4 |
| $ of the three, top third (≥ 3 800 $) | 112 / 1 065 | 45.5 / 34.6 | +4.8 (−2.9 … +13.2) | 10.5 |
| $ middle third | 112 / 1 065 | 39.3 / 34.6 | −1.8 (−10.4 … +7.4) | 11.8 |
| $ low third | 113 / 1 065 | 35.4 / 34.6 | +0.3 (−9.3 … +7.3) | 12.4 |
| last row under 0.5 s against 0.5 – 5 s | 168 / 169 | 41.1 / 39.1 | +0.8 (−7.4 … +15.3) | 13.9 |
| live list (step < 0.01 %), OKX | 43 / 85 | 34.9 / 36.5 | +7.6 (−9.1 … +28.2) | 23.1 |
| live list, any of the three | 168 / 425 | 37.5 / 30.1 | −2.3 (−8.9 … +6.2) | 15.0 |
| rises, OKX | 55 / 148 | 32.7 / 42.6 | −6.3 (−19.1 … +6.3) | 19.1 |
| falls, OKX | 69 / 157 | 47.8 / 35.0 | +11.0 (−0.8 … +24.5) | 16.4 |
| rises, any | 146 / 549 | 39.0 / 35.7 | −1.3 (−9.1 … +7.7) | 9.6 |
| falls, any | 191 / 516 | 40.8 / 33.5 | +1.9 (−4.8 … +9.1) | 11.6 |

## Attack

| attack | OKX | any of the three | Binance's own |
|---|---|---|---|
| cells none / 2×2 / 5×5 / size 10×push 3 | +2.4 / +1.3 / +1.4 / +1.6 | +5.4 / +2.3 / −0.6 / +1.9 | +2.1 / +1.8 / +0.2 / +2.0 |
| time to 5 % (known at t) in place of the final size | −3.3 (−14.6 … +8.8) | −3.8 (−11.9 … +2.4) | −5.6 (−11.3 … 0.0) |
| rows older than 0 ms / 200 ms (page: 60) | +3.0 / +3.6 | +2.0 / +1.2 | +0.8 / +1.5 |
| rows the vendor had received 60 ms before t | +0.3 (70 with) | −0.7 (272) | +0.8 (348) |
| without the largest day / coin | +4.7 / +3.2 | +2.4 / +2.1 | +0.7 / +1.4 |
| no-row only where the venue's rows of the coin were ever seen | +3.3 | +1.3 | +1.4 |
| only blows with a row of the coin of either side in the window | +1.5 | +0.5 | +0.6 |
| sticks that took 1 s and more to 5 % | +2.1 (80 / 103) | −5.3 (236 / 252) | −3.5 (253 / 330) |

**The stick's shadow** (rows before and after their own venue had moved 1 %): at size × push the "after" rows look like a gain (any +8.1, band +1.5 … +15.2; Binance +10.1, +3.0 … +17.8). **It is the speed of the stick, not the row:** such rows exist mostly in slow sticks, and at equal speed × push it is +0.8 (any) and −1.6 (Binance).

**A trap of the page's own cells:** «the size of the blow» is known only when the stick has ended, so it takes part of the label inside the cell. The word was read as written; with the time to 5 % (known at t) it is −3.3.

**The page's object at t:** 987 of 1 810 blows reach 5 % within 100 ms of `t0`. For them a row "before t − 60 ms" is older than the stick: it cannot be the stick's own forced closing.

## What works in part (found after looking, not pre-registered: a lead, not a result)

1. **The time to 5 % says more than any row.** Under 100 ms from `t0`: 987 blows, 24.4 % go on; 100 ms and more: 823 blows, 48.1 %. At equal push +23.5 points (+17.1 … +29.2). By month: October 21.7 / 48.4, November 27.1 / 47.9, 1 – 18 December 28.2 / 47.6. **Why (guess):** a sweep through an empty book overshoots and comes back; a travelled 5 % has sellers or buyers still arriving. **Not checked:** against the speed labels already in the project; whether the live detector marks the same `t0`; no money.
2. **Forced rows only before the stick: it goes on less.** All rows of the stick's side in the 5 s older than `t0`, none after: any of the three 72 blows, 18.1 % against 34.6 %; at speed × push −10.7 (−24.3 … −0.7). Binance's own, 173 blows: −6.1 (−12.0 … −0.3). Among sweeps under 100 ms only: any 8.3 % against 25.3 % (60 blows), Binance 12.0 % against 26.2 % (125). **Why (guess):** the second push after a wave of closings finds the holders already closed. **Not checked:** by receipt time (Binance shows its row 1.1 s late), against the wave index of `marks25.tsv`, the shut half.
3. **Silence of Binance's own prints for 0.5 s** (the row's control): extreme not passed 90.0 % against 71.6 % at any moment; up to the extreme only 79.6 % against 34.6 %, **but that is 14 blows**. The forced-row silence is worse than it at an equal way travelled: −10.6 points (−22.3 … −2.7).

## What to try next

1. Lead 2 as its own page on the shut half: forced rows of Binance before `t0`, counted by receipt time, within speed cells.
2. Lead 1 against what the project already has on speed, then the live lots split by the time to 5 % (money, not the share that goes on).
3. More OKX contracts than the vendor carries (only a collector of ours would give them; collectors are stopped on the owner's word). Without them the OKX word cannot reach the 8 points it asks.

## Not checked

- The shut half (rows counted only). Days outside 1 October – 18 December.
- The 176 blows under the ban were not fetched, so the result with them is not run.
- That the vendor's stream was complete inside an hour: an absent file is read as "no liquidation" wherever the venue's trades file of the coin exists.
- OKX's "one row a second" rule; the vendor's collector's place (its receipt time is not ours).
- $ of OKX contracts no longer in the public list (their rows count, their $ do not).
- No critic, no verifier. No money anywhere.

## Drop basis

| removed | count | notion | with / without |
|---|---|---|---|
| under the exchange's ban | 176 blows of 3 970 | the page (`ban.rs`) | without only |
| LYNUSDT | 0 blows of 5 % in `marks25.tsv` | the page | nothing removed |
| shut half | 1 968 blows | the mark study's cut | not read |
| no print 5 % away on the tick store | 16 open blows | ours (no `t` to ask at) | without only |
| venue does not trade the coin that day (its daily candle) | open: OKX 80, Bybit 25, Bitget 7 | the page | no rows to read |
| vendor has no trades file of the coin-hour | open blows on traded coins: OKX 1 317, Bybit 516, Bitget 625 (with the 16 above) | ours (absent file ≠ no liquidation) | the row "venue's rows ever seen" above is the nearest check |

Tries: 1 word, 8 rows, 1 row of its own as the page says; the attack and the three leads are beyond it (about 40 further comparisons, all in `read.txt`).

## Run

Fetch: 24 497 files asked, 1 835 absent, 6.3 GB downloaded, 858 MB kept in `/dev/shm/tk1125-forced`, no refusal (measured). `blind` 25 s, `read` 72 s, 4 threads, peak 7.7 GB. Binance's rows come from the vendor's per-coin files (`/data/liq-vendor/all` ends on 10 December). Public lists and daily candles: `tools/p42/tk1125/forced_lists.py`.

## Counted first (blind: committed before the label was joined)

Full table: `forced-elsewhere-count/blind.txt` (measured).

- Blows of 5 %: 3 970, under the ban 176, left 3 794: open half 1 826, shut half 1 968. 16 open blows have no print 5 % away on the tick store.
- Shut half, rows counted only: Binance 30 467, OKX 7 196, Bybit 48 478, Bitget 4 703.
- Side: on all four venues the file's `side` is the side of the **forced order** (rise BUY, fall SELL). No flip. Six rows checked against the venue's own public 1-minute candle: all six agree.
- Vendor's Binance files per coin equal `/data/liq-vendor/all` (400 of 400 coin-hours, 25 895 rows).

| venue | open blows, coin trades that day | vendor has the hours | row of the stick's side in (t-5 s, t-60 ms] | none | same window 60 s earlier |
|---|---|---|---|---|---|
| Binance | 1 826 | 1 810 | 421 | 1 389 | 179 |
| OKX | 1 746 | **429** | 124 | 305 | 35 |
| Bybit | 1 801 | 1 285 | 266 | 1 019 | 93 |
| Bitget | 1 819 | 1 194 | 156 | 1 038 | 45 |

- **The gate of 100 / 100 holds, barely:** OKX 124 with a row, 305 without.
- **Holes:** the vendor does not carry most OKX contracts: 939 of 1 252 OKX coin-hours asked have no trades file and none of them a liquidation file (Bybit 330 of 1 266, Bitget 420 of 1 280). A missing liquidation file alone cannot mean "no liquidation": the vendor writes none for an empty hour. A blow counts on a venue only where the venue's trades file of the coin exists. Doubled rows: 3 (Bybit).
- **Clock. The page says the delay from the closing to the news cannot be seen in these files. It can:** each row has the vendor's receipt time.

| venue | receipt − own time, median | p90 | p99 | received within 2 s |
|---|---|---|---|---|
| Binance | 1.12 s | 1.14 s | 2.55 s | 98 % |
| OKX | 1.65 s | 400 s | 3 247 s | 54 % |
| Bybit | 0.35 s | 0.55 s | 0.61 s | 100 % |
| Bitget | 1.32 s | 6.8 s | 61 s | 76 % |

So a count by the exchange's own time (the page's rule) reads rows that a machine could not have known, on OKX often by minutes. The row "received 60 ms before t" is in the attack.

- Rows of 100 000 $ and more with their price inside the venue's own prints of ±30 s: Binance 37 of 46, OKX 2 of 2, Bybit 16 of 17, Bitget none that large.
