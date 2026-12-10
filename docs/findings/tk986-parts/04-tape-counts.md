## 2.4 Tape (our tick store, data.binance.vision aggTrades) and event counts — TK-986 part 04

A MEASUREMENT of data; no price outcome of any trade or rule is read (the failed-break share and the wick counts below are path counts of the tape itself, not outcomes of a rule). Owner 11.12: «данные тоже надо проверять» · «данные и формат данных». Labels: **measured** = a number of a probe (file named, srv `/data/tk986/out/` unless stated), **inferred** = a reading of measured numbers, **not measured** = a stated gap. Probes: `tools/p42/tk986/store_scan.py`, `ev_counts.py`, `ev_counts_report.py` (executor), `tape_blind.py` (this part, the ONE new probe, unit `tk986-blind`, 1 core, Nice 10, ≈ 5 min, log `blind.log`), `tape_agg.py` (PC-side tables from the srv outputs). Isolation: no tape day >= 2026-11-14 was listed by content or opened (`store_scan.py` skips by file name, `ev_tape.LAST_MS` guards the readers).

### 2.4.1 Clock of the tape (measured + inferred)

| item | value | label |
|---|---|---|
| record | Binance USD-M `aggTrades`: `agg_trade_id, price, quantity, first_trade_id, last_trade_id, transact_time (ms), is_buyer_maker`; one row = fills of ONE taker side at ONE price that the exchange aggregates (the exchange's public rule: the same price and taking side within 100 ms; not re-read in this task) | source: `src/breakout/tick/src.rs` `parse_rows`, header of `src/breakout/store.rs` |
| clock | exchange matching-engine ms (not a receive time): no collector latency, no offset to correct. `.tk` keeps the ms offset inside the UTC day (u32) | measured (format) |
| resolution | 1 ms. Rows sharing their ms with another row: 54.1 % pooled (month 44.9 – 65.6 %; coin-day p5 / p50 / p95 = 2.4 / 23.9 / 66.3 %); rows in one ms per coin-day p50 27, p95 146, p99 236, max 521 (SIRENUSDT 2026-03-22) | measured (`ev_counts.csv`, 33 865 coin-days) |
| order inside a ms | the file order (aggregate id ascending, stable); `.tk` keeps the row order, NOT the id | measured (format) |
| stamp of an aggregate | the FIRST fill of its bucket (the aggregate's last fill is up to 100 ms later) | **inferred** from the print deltas below + the documented 100-ms rule; not measured directly (needs vendor raw fills joined to `first_trade_id / last_trade_id` of a zip — not done) |
| regime check | no step in the share of rows sharing their ms at 2026-04-14 (0.582 / 0.615 / 0.548 in 03 / 04 / 05.2026): the liquidation clock regime of §1.2 has no visible twin on the tape; this is not a test of the stamp | measured (`ev_counts.csv`), weak |

**Tape against a liquidation print** (print T = ms of the LAST raw fill, §1.1). On our tape (measured, `liq_fix_tape_*.json`, §1.4): a same-side row at ms T for 58–67 % of cascade prints and 82–88 % of calm prints; a same-side row within the 100 ms before T for 98.6–100 %; none within 5 s: 0 %. The 1-s bar that holds T is the bar of the latest same-side row at or before T for 99.8 % (calm) / 99.3 % (cascade) of 113 608 prints (`tape_blind_liq.json`, field `bar_shift` 0.19 % old regime, 0.21 % new, 0.73 % cascade; busiest-15-coins-per-hour sample) → **placing a print into a 1-s bar by T is safe to ≈ 99 %; placing it into a 100-ms slot is not** (the rows stamped in (T − 100, T] on the print's side belong to an unknown mix of the forced order and other takers: the tape cannot say which; this is why r in §1.4 has median 0.03).

**Tape against book updates** (numbers of the book part, not recomputed): trade → book (`transaction_time − trade T`) p50 14–29 ms, p95 25–71 ms, p99 94–596 ms calm / 942 ms in the cascade hour; a traded-through bid is still in the replayed BTC book at T + 0 / 25 / 50 / 100 ms for 52–62 / 8–42 / 7–17 / 9–13 % of sampled sells. With a stamp up to 100 ms before the last fill and a book delay of 14–29 ms (p50) the order of a tape row and a book update is decided only for gaps above ≈ 130 ms (p50) … ≈ 700 ms (p99 calm); inside that window an ordered stream may break ties (T, source rank, row index) but the tie says nothing about causality (inferred).

**Against mark / index (1 Hz) and the liquidation E clock**: tape resolution 1 ms, mark grid 1000 ± 10 ms with receive lag p50 0.19–0.40 s; cascade first-second offsets (§1.8): vendor tape −4…0 s, mark +2…+19 s (SOL +105 s), index +2…+23 s. Our tape is complete in the cascade (vendor aggTrades lose 60 % of BTC ids in 21:00–21:30); **the tape is data.binance.vision only**.

### 2.4.2 Coverage (measured, `store_scan.csv`, `tape_agg.py store_*`)

The scan lists 272 801 rows; **10 664 of them are the same file reachable from two roots** (`/data/tk904/w/ticks` is the 2025 view with links, `/data/p42-tk599/tick-store` holds 2025-12-12 → 2026-11-13; identical rows and bytes for all 10 664). **Unique coin-days: 262 137** (624 coins, 2025-06-28 → 2026-11-13), all readable (flags 0, rows > 0, magic / version 2, `usable` = 1 for 100 %); 28.55 G rows, 83.0 GB, 2.908 B per row. The correction replaces the "272 801 coin-days" of the card.

| month | days | coin-days in store | c539 coin-days | c539 share of 539 × days | coins in store | non-c539 coins | non-c539 share of coin-days | rows G | GB |
|---|---|---|---|---|---|---|---|---|---|
| 2025-06 (3 d) | 3 | 1 323 | 1 107 | 0.685 | 441 | 72 | 0.163 | 0.09 | 0.3 |
| 2025-07 | 31 | 13 982 | 11 732 | 0.702 | 464 | 75 | 0.161 | 1.61 | 5.2 |
| 2025-08 | 31 | 14 605 | 12 300 | 0.736 | 482 | 77 | 0.158 | 1.58 | 4.9 |
| 2025-09 | 30 | 14 762 | 12 598 | 0.779 | 512 | 76 | 0.147 | 1.94 | 5.6 |
| 2025-10 | 31 | 16 070 | 13 974 | 0.836 | 534 | 72 | 0.130 | 2.55 | 7.2 |
| 2025-11 | 30 | 16 066 | 14 106 | 0.872 | 544 | 70 | 0.122 | 2.19 | 6.3 |
| 2025-12 | 31 | 16 521 | 14 837 | 0.888 | 549 | 63 | 0.102 | 1.69 | 4.9 |
| 2026-01 | 31 | 16 769 | 15 195 | 0.909 | 553 | 53 | 0.094 | 1.63 | 4.8 |
| 2026-02 | 28 | 15 173 | 14 070 | 0.932 | 549 | 44 | 0.073 | 1.54 | 4.5 |
| 2026-03 | 31 | 16 841 | 15 778 | 0.944 | 550 | 37 | 0.063 | 1.46 | 4.2 |
| 2026-04 | 30 | 16 128 | 15 461 | 0.956 | 546 | 28 | 0.041 | 1.85 | 5.1 |
| 2026-05 | 31 | 16 385 | 16 123 | 0.965 | 532 | 10 | 0.016 | 1.69 | 4.8 |
| 2026-06 | 30 | 15 871 | 15 776 | 0.976 | 535 | 6 | 0.006 | 1.94 | 5.2 |
| 2026-07 | 31 | 16 422 | 16 422 | 0.983 | 532 | 0 | 0 | 1.34 | 3.9 |
| 2026-08 | 31 | 16 342 | 16 342 | 0.978 | 532 | 0 | 0 | 1.54 | 4.6 |
| 2026-09 | 30 | 15 824 | 15 824 | 0.979 | 528 | 0 | 0 | 1.75 | 5.1 |
| 2026-10 | 31 | 16 267 | 16 267 | 0.974 | 529 | 0 | 0 | 1.59 | 4.8 |
| 2026-11 (to the 13th) | 13 | 6 786 | 6 786 | 0.968 | 522 | 0 | 0 | 0.57 | 1.8 |

- **Share of 539 × days is a listing curve, not a loss**: 170 of the 539 coins have their first file after 28.06.2025 (new listings per month 20 / 16 / 31 / 26 / 12 / 12 / 14 / 5 / 8 / 5 / 4 / 7 / 3 / 2 / 3 / 2 from 07.2025 to 10.2026); the first file day = the exchangeInfo `onboard_date` for 169 of the 170 (lag 0 days; the 170th trades 124 days before its onboard date), the last file = `last_agg_day` for all 539 (`contracts.csv`). Inside its own span a c539 coin is present on 244 698 of 244 737 days = **99.984 %**; the only hole is **AIAUSDT, 39 consecutive days 2025-12-12 → 2026-01-19** (no file; cause not established: exchange suspension or vendor gap).
- **Store = the S3 listing** (cross-check, measured): store coin-days minus the TK-947 audit `honest_coin_days` (S3 listing of 07.12, `kb/task/TK-947/data/audit/windows.tsv`) = 62 / 68 / 60 / 62 / 60 / 62 / 62 / 56 / 62 / 60 / 62 / 60 for 07.2025 … 06.2026 = the index contracts (ALLUSDT, BTCDOMUSDT, DEFIUSDT; 2 × days), zero otherwise; for c539 in 2026-06-17 → 11-13 the store has 79 023 coin-days = the 79 023 `agg_days` of `contracts.csv`. **No coin-day the exchange archive lists is missing from the store.**
- **Survivor bias of c539 in 2025** (measured): the store holds 85 coins outside c539 (delisted before 01.07.2026: last file per month 07.2025 1, 08 2, 09 7, 10 3, 11 9, 12 10, 01.2026 9, 02 7, 03 9, 04 18, 05 4, 06 6); they carry 16.1 % of the store's coin-days in 07.2025 (13.5 % of 539 × days; the card says 14 %), 12.2 % in 11.2025, 6.3 % in 03.2026, 0 from 07.2026 (17 439 coin-days, 3.8 GB, 1.13 G rows). **All counts in 2.4.3 are c539 only** (the readable coins per sampled day are 378 → 530), so 2025 counts miss the delisted coins (12–16 % of the coin-days in 07–11.2025) and the 2025 months need the TK-947 «tape in the month» list (359 → 547 coins). Event rates of the delisted coins: **not measured** (`ev_counts.py` ran on c539; a re-run on the month list costs ≈ 17 min on 2 cores for the same 71 days).
- **«No data» vs «zero events»** (measured): «no data» = no file for that coin-day (not listed yet / delisted / AIA's 39 days); a file always has rows (min rows of a c539 coin-day 1 731; coin-days with < 5 000 rows 0.0–2.3 % a month, with < 10 000 rows 1.4–19.8 % a month, the peak in 07.2026). «Zero events» = a readable coin-day with 0 counts: wicks 1.9 % of 33 865 coin-days (median 21 781 rows that day, p95 248 k: busy days, real zeros), break starts 0.4 %, ≥ 20-bps sweeps 6.1 % (median 35 089 rows), ≥ 3-row same-ms groups 1.0 % (median 11 949 rows). A thin coin-day (< 10 000 rows ≈ 7 rows a minute) cannot show a 1-min or 30-s event reliably: share of such coin-days 1.4–19.8 % a month (the minute coverage per coin-day is **not measured**).
- **Isolation line**: the store is read to 2026-11-13 only; days >= 2026-11-14 are not opened by any probe of this task (the scan stops by file name).
- **Fetch cost of newer days** (data.binance.vision, D−1; the TK-947 listing of 07.12 ended 2026-12-06 = D−1, measured): the zip of one coin-day is 1.29 MB on average over the 539 coins in 2026-06-17 → 11-13 (`contracts.csv` `agg_gb / agg_days`: 101.9 GB over 79 023 coin-days; per coin p5 / p50 / p95 / max 0.21 / 0.63 / 4.87 / 21.3 MB; BTC 14.5, ETH 14.9, SOL 3.7, DOGE 2.3, ATOM 0.53 MB) → **≈ 0.68 GB of zip a day for ≈ 525 live coins**; the `.tk` made from it is 4.6× smaller: all c539 coins 115 / 150 / 191 MB a day (p5 / p50 / p95, 10–11.2026), 456 MB on the cascade day 10.10.2025 (all 513 coins). Download + conversion time: **not measured**.

### 2.4.3 Event counts per month (measured, `ev_counts.csv` / `ev_counts.md`; 71 days = 25.10–30.11.2025 all days + 2 days in every other month; c539 coin-days; no outcome)

Definitions are fixed in the docstring of `ev_counts.py` (prices from the tape rows, minutes = UTC minute of the trade ms): **wick** = a 1-min high >= 1.001 × the highest high of the 60 minutes before it and the minute closes below that level (mirror for lows); **break start** = a minute closes >= 1.001 × the prior-60-min high while the minute before did not (mirror); **failed** = a later close inside the next 15 minutes is back below the level; **sweep** = >= 3 rows of ONE ms and ONE taker side whose price range is >= 20 bps; **absorption** (V5 E1 tape version) = a 30-s window with taker-sell notional >= 2 × the median of the 60 windows before it and a window low not lower than the previous low by more than 1 bp; **BTC 3σ** = a BTCUSDT 1-min log return beyond ±3 σ of the previous day.

| month | sampled days | coins / day | wicks / day | break starts / day | failed within 15 min | sweeps (20 bps) / day | same-ms >= 3-row groups / day | absorption windows / day (share of evaluable) | BTC >= 3σ minutes / day |
|---|---|---|---|---|---|---|---|---|---|
| 2025-07 | 2 | 378 | 6 510 | 11 640 | 0.612 | 49 258 | 3.42 M | 135 001 (0.128) | 24.0 |
| 2025-08 | 2 | 396 | 4 536 | 10 516 | 0.602 | 26 975 | 2.92 M | 155 325 (0.141) | 21.5 |
| 2025-09 | 2 | 421 | 4 152 | 8 681 | 0.614 | 121 001 | 5.17 M | 159 247 (0.138) | 165.5 |
| 2025-10 | 11 | 456 | 6 694 | 12 310 | 0.641 | 187 328 | 5.14 M | 176 845 (0.143) | 35.0 |
| 2025-11 | 30 | 470 | 7 243 | 13 536 | 0.645 | 93 237 | 4.53 M | 183 241 (0.144) | 30.6 |
| 2025-12 | 2 | 480 | 5 114 | 10 639 | 0.592 | 46 878 | 4.03 M | 195 296 (0.160) | 56.5 |
| 2026-01 | 2 | 490 | 5 292 | 11 073 | 0.629 | 54 249 | 3.10 M | 199 858 (0.155) | 92.0 |
| 2026-02 | 2 | 504 | 5 185 | 11 649 | 0.581 | 54 230 | 2.75 M | 211 090 (0.166) | 11.5 |
| 2026-03 | 2 | 509 | 4 840 | 10 286 | 0.625 | 124 599 | 3.54 M | 212 172 (0.165) | 42.5 |
| 2026-04 | 2 | 516 | 5 890 | 10 966 | 0.570 | 110 987 | 4.28 M | 209 286 (0.164) | 39.0 |
| 2026-05 | 2 | 520 | 6 898 | 11 316 | 0.624 | 71 953 | 3.77 M | 209 998 (0.152) | 12.5 |
| 2026-06 | 2 | 526 | 6 369 | 11 942 | 0.624 | 102 426 | 4.88 M | 206 060 (0.153) | 48.5 |
| 2026-07 | 2 | 530 | 4 159 | 9 361 | 0.574 | 73 861 | 2.70 M | 198 070 (0.169) | 21.5 |
| 2026-08 | 2 | 527 | 7 294 | 12 303 | 0.591 | 173 471 | 4.10 M | 196 911 (0.145) | 20.0 |
| 2026-09 | 2 | 528 | 5 886 | 10 368 | 0.631 | 70 737 | 3.78 M | 199 312 (0.152) | 2.0 |
| 2026-10 | 2 | 524 | 5 581 | 11 852 | 0.620 | 65 805 | 3.20 M | 193 453 (0.137) | 68.0 |
| 2026-11 | 2 | 522 | 4 822 | 10 440 | 0.619 | 54 744 | 2.74 M | 201 729 (0.148) | 90.0 |

**Months total (inferred = mean of the sampled days × days in the month; full months only)**: wicks 125 k (09.2025 [3 566–4 738 a sampled day]) to 226 k (08.2026 [5 490–9 099]); break starts 260 k (09.2025) to 406 k (11.2025), of them failed within 15 min 159 k to 260 k; 2025-11 (30 days sampled): 217 k wicks, 406 k break starts, 260 k failed. Months with 2 sampled days carry a day-to-day spread of up to ×1.7 (08.2026 5 490 vs 9 099; 02.2026 3 897 vs 6 473) → their monthly totals are ± 25–30 % and readable as orders of magnitude only.

**Scarcity and range verdict per definition (measured; pooled 33 865 coin-days)**

| event (tape version) | per coin-day p5 / p50 / p95 / p99 (mean) | coin-days with 0 | share of windows | verdict (rule: an event that fires in > 10 % of windows is «not an event» — V3) |
|---|---|---|---|---|
| stop-hunt wick (±10 bps beyond the 60-min extreme, close back inside) | 2 / 11 / 34 / 48 (13.5) | 1.9 % | 0.98 % of minutes | **not scarce**: one per ≈ 100 minutes on every coin (98 % of coin-days have ≥ 1), i.e. the 10-bp band is crossed routinely (inferred; the coin's own 1-min volatility is not measured here); per-coin means p5 / p50 / p95 6.8 / 13.4 / 28.6 → no coin-specific rarity |
| break start (close ±10 bps beyond the 60-min extreme) | 9 / 25 / 44 / 51 (25.6) | 0.4 % | 1.9 % of minutes | **not scarce** (≈ 25 a coin-day) |
| failed break (back inside within 15 min) | 4 / 16 / 29 / 35 (16.0) | 0.7 % | share of evaluable starts per coin-day p5 / p50 / p95 = 0.40 / 0.62 / 0.81 | **base case**: the MAJORITY outcome of a 10-bp close beyond a 60-min extreme; no random-walk null is computed here (it would be a path property of the same tape: untested), so «failed» is not shown to be anything but the usual |
| sweep ≥ 3 same-ms rows, range ≥ 20 bps | 0 / 22 / 755 / 3 451 (214) | 6.1 % | 0.27 % of the 2.69 G ms-groups with rows | **not scarce and concentrated**: top 10 coins = 27.6 % and the top 10 % of coins (47) = 60.1 % of the pilot's sweeps (MMT, AIA, UAI, SOON, PIPPIN, GIGGLE, TNSR, TRUST, SAPIEN, 币安人生: thin new listings); BTC / ETH / SOL / DOGE / ATOM on 2025-11-05: 0 / 0 / 0 / 1 / 1, **on the cascade day 10.10.2025: 1 712 / 8 603 / 8 854 / 9 460 / 1 398** |
| same-ms ≥ 3-row group (no range) | 11 / 859 / 32 900 / 166 922 (8 892) | 1.0 % | **11.2 % of the ms-groups with rows** | **«not an event»** by the > 10 % rule (BTC 164 243 on 2025-11-05): one market order taking ≥ 3 price levels is the ordinary case |
| absorption window (V5 E1 tape) | share of evaluable 30-s windows per coin-day 0.080 / 0.145 / 0.244 | 0 | **12.8 – 16.9 % of evaluable windows by month**; 85.2 % of coin-days above 10 % | **«not an event»** by the > 10 % rule (V3): fires in every seventh window |
| BTC ≥ 3σ minute | pilot days (37): p50 25, min 0 (5 days), max 172 | 5 of 37 days | — | the only scarce tape count, but σ of the PREVIOUS day: a quiet day followed by a normal day produces many; cascade day 149 (68 up, 81 down) vs 13 on 2025-11-05 |

**Sweep needs a coin-own unit, neither bps nor ticks is one** (measured, probe `tape_blind.py` part A, 4 days × 446–528 coins = 1 946 coin-days: 2025-10-10, 2025-11-05, 2026-03-12, 2026-09-12; `tape_blind_days.csv`; the kernel reproduces the `ev_counts.csv` numbers for grp3 and the 20-bps sweep on 4 coins of 2025-11-05). Tick = GCD of the day's price steps (or a multiple on a thin day): p5 / p50 / p95 / max 0.29 / 2.43 / 12.6 / 59.9 bps on 2025-11-05; BTC 0.0098 bps (0.1 USD), ETH 0.03, SOL 0.064, DOGE 0.61, ATOM 3.87 bps.

| tick class (bps) | coin-days | ≥ 3 same-ms rows | ≥ 20 bps: mean (zero) | ≥ 3 ticks | ≥ 5 ticks | ≥ 10 ticks |
|---|---|---|---|---|---|---|
| < 0.5 | 181 | 63 261 | 1 869 (0.144) | 54 206 (0.000) | 41 500 (0.006) | 27 068 (0.011) |
| 0.5 – 1 | 215 | 34 443 | 1 405 (0.037) | 25 739 (0.000) | 15 685 (0.000) | 6 514 (0.005) |
| 1 – 2 | 458 | 6 434 | 524 (0.059) | 4 062 (0.000) | 2 086 (0.000) | 799 (0.011) |
| 2 – 5 | 583 | 2 923 | 582 (0.033) | 1 734 (0.000) | 887 (0.012) | 374 (0.134) |
| 5 – 10 | 371 | 942 | 486 (0.035) | 545 (0.013) | 285 (0.156) | 123 (0.464) |
| ≥ 10 | 138 | 442 | 416 (0.116) | 260 (0.297) | 139 (0.493) | 53 (0.667) |
| all | 1 946 | 12 290 | 749 (0.056) | 9 483 (0.024) | 6 414 (0.069) | 3 565 (0.180) |

(mean counts per coin-day, share of coin-days with zero in brackets.) A fixed 20-bps range is scarce only for the most liquid coins (BTC / ETH 0 on a calm day); a fixed range in ticks is scarce only for coins with ≥ 5-bp ticks (BTC: 143 116 groups of ≥ 5 ticks on 2025-11-05, 0.05 bps wide). **The tape-only sweep is a count of levels taken in one ms; whether the book was thin needs L2 depth before it (book part)**; a threshold in the coin's own units (an own-distribution quantile of the same-ms range, or the own typical 1-s range) is **untested**.

**Power of a market-wide study (measured on the pilot window 25.10–30.11.2025 = 37 consecutive days; inferred for other months)**: units are days and episodes, not events — a wick count of 125–226 k a month is not 125 k independent observations (the market moves together). Per-day wick totals: p50 6 972, min 4 133, max 11 317 (2025-11-21, ×1.62), CV 0.26; the top 3 days hold 12.7 % of the wicks (an equal share would be 8.1 %), 6 of 37 days are above ×1.25 the median, 2 above ×1.5; break starts CV 0.20, top 3 days 11.8 %; sweeps CV 0.58, top 3 days 20.4 %, max 241 848 a day against p50 69 649; BTC 3σ minutes: 5 zero days, 14 days with ≥ 30, top 3 days 29.2 %. Correlation of per-day wicks with per-day BTC 3σ minutes 0.42 (n = 37). **Cascade day 10.10.2025 against the pilot medians**: wicks 9 002 (×1.29 — the wick count does NOT separate the cascade), break starts 13 878 (×1.09), sweeps 1.17 M (×16.8 of p50, ×4.8 of the pilot maximum), BTC 3σ 149 (×6.0): the cascade shows in sweeps and BTC minutes, not in 1-min wicks. BTC alone on the cascade day: wicks 5, break starts 16 (11 failed), sweeps 1 712, absorption 299 of 2 820 windows (10.6 %) against 4 / 11 (6) / 0 / 235 of 2 820 (8.3 %) on 2025-11-05. Per-coin concentration (pilot): wicks top 10 coins 4.5 %, top 10 % of coins 18.2 % (near-uniform), break starts 2.9 % / 12.9 %, sweeps 27.6 % / 60.1 %. Cluster-day concentration of LIQUIDATION clusters: **not measured here** (hour files cover ≈ 207 of 720 hours of 11.2025). Within-day clustering of wicks across coins (minute × coin): **not measured** (`ev_counts.py` keeps day totals; one more run of the same kernel with a minute output would give it).

### 2.4.4 What a 1-s bar cannot see inside a second (measured)

| month | seconds with both taker sides (of seconds with rows) | rows in such seconds | seconds with range ≥ 10 bps | of those: path hidden (\|last − first\| < half the range) | rows sharing their ms with another row |
|---|---|---|---|---|---|
| 2025-07 | 0.284 | 0.671 | 0.0398 | 0.289 | 0.482 |
| 2025-08 | 0.273 | 0.667 | 0.0309 | 0.279 | 0.449 |
| 2025-09 | 0.276 | 0.734 | 0.0485 | 0.319 | 0.562 |
| 2025-10 | 0.305 | 0.738 | 0.0783 | 0.312 | 0.552 |
| 2025-11 | 0.280 | 0.726 | 0.0633 | 0.292 | 0.532 |
| 2025-12 | 0.271 | 0.744 | 0.0583 | 0.301 | 0.560 |
| 2026-01 | 0.241 | 0.677 | 0.0456 | 0.290 | 0.517 |
| 2026-02 | 0.234 | 0.672 | 0.0585 | 0.283 | 0.507 |
| 2026-03 | 0.226 | 0.720 | 0.0576 | 0.300 | 0.582 |
| 2026-04 | 0.246 | 0.748 | 0.0760 | 0.323 | 0.615 |
| 2026-05 | 0.255 | 0.696 | 0.0566 | 0.312 | 0.548 |
| 2026-06 | 0.253 | 0.768 | 0.0791 | 0.313 | 0.656 |
| 2026-07 | 0.232 | 0.694 | 0.0648 | 0.306 | 0.549 |
| 2026-08 | 0.258 | 0.693 | 0.0661 | 0.302 | 0.504 |
| 2026-09 | 0.257 | 0.708 | 0.0613 | 0.302 | 0.579 |
| 2026-10 | 0.253 | 0.677 | 0.0448 | 0.312 | 0.523 |
| 2026-11 | 0.237 | 0.674 | 0.0530 | 0.319 | 0.514 |

Pooled over the 33 865 coin-days (`ev_counts.csv`): seconds with ≥ 1 row are 31.3 % of the 86 400 seconds a day (coin-day p5 / p50 / p95 8.0 / 23.7 / 80.6 %; 11.2 % of coin-days have a row in fewer than 10 % of the seconds), 27.4 % of those seconds hold both taker sides and **72.1 % of all rows sit in such seconds**; 6.3 % of seconds have a range ≥ 10 bps and **30.1 % of those hide the path** (a 1-s bar shows OHLC but not whether the high came before the low); per coin-day the mixed-second share is p5 / p50 / p95 5.1 / 12.3 / 50.3 % and the hidden-path share p5 / p50 / p95 9.5 / 20.4 / 37.0 % (coin-days with ≥ 20 such seconds) → the pooled numbers are the busy coins'; the thin coin is mostly empty seconds and a single row.

**Two direct measurements of this part** (probe `tape_blind.py`; `opposite burst` = ≥ 3 rows of the opposite taker side in the second AND opposite notional ≥ 25 / 50 / 100 % of the same-side notional of that second; `control` = the same test on every second that has ≥ 1 row of the same side):

(a) **First touch of a NEW 60-min extreme** (the same level as the wick / break counts; NOT the engine's level — a new 60-min extreme happens 72 times a coin-day, p50 73, p95 92 — `tape_blind_days.csv`, 1 946 coin-days, 140 473 touch seconds): first-touch second = the second of the first trade of the minute beyond the extreme.

| group | touch seconds | both sides present: touch / control | opposite burst ≥ 25 %: touch / control | ≥ 50 %: touch / control | ≥ 100 %: touch / control | one row only | range ≥ 10 bps | of those path hidden |
|---|---|---|---|---|---|---|---|---|
| all 4 days | 140 473 | 0.463 / 0.469 | 0.096 / 0.203 | 0.054 / 0.178 | 0.030 / 0.146 | 0.179 | 0.348 | 0.291 |
| 2025-10-10 (cascade) | 33 811 | 0.524 / 0.583 | 0.120 / 0.285 | 0.070 / 0.249 | 0.038 / 0.201 | 0.159 | 0.352 | 0.355 |
| 2025-11-05 | 36 571 | 0.404 / 0.455 | 0.080 / 0.190 | 0.047 / 0.168 | 0.026 / 0.139 | 0.214 | 0.290 | 0.260 |
| 2026-03-12 | 33 841 | 0.460 / 0.371 | 0.097 / 0.130 | 0.052 / 0.115 | 0.028 / 0.097 | 0.190 | 0.371 | 0.279 |
| 2026-09-12 | 36 250 | 0.468 / 0.359 | 0.088 / 0.130 | 0.048 / 0.115 | 0.027 / 0.096 | 0.153 | 0.380 | 0.268 |
| 20 busiest coins (each day) | 6 023 | 0.927 / 0.823 | 0.357 / 0.505 | 0.148 / 0.435 | 0.055 / 0.345 | 0.005 | 0.615 | 0.373 |
| other coins | 134 450 | 0.442 / 0.407 | 0.084 / 0.150 | 0.050 / 0.133 | 0.029 / 0.111 | 0.187 | 0.336 | 0.284 |
| tick < 0.5 bps | 13 827 | 0.652 / 0.648 | 0.188 / 0.347 | 0.098 / 0.303 | 0.048 / 0.247 | 0.050 | 0.353 | 0.360 |
| tick ≥ 10 bps | 7 797 | 0.409 / 0.346 | 0.053 / 0.074 | 0.034 / 0.066 | 0.019 / 0.055 | 0.360 | 0.519 | 0.287 |

Reading (inferred): the touch second is **more one-sided than an ordinary second** (opposite burst ≥ 50 %: 5.4 % against 17.8 %), as a new extreme is made by one side; both sides are still in 46 % of the touch seconds (93 % on the 20 busiest coins), 18 % of them are one row (36 % on coins with ≥ 10-bp ticks), and in 35 % of touch seconds the range is ≥ 10 bps, **29 % of those hide the path** → a 1-s net-flow bar at the touch is a clean one-sided read for the typical thin coin and a mixed read for the busy coins.

(b) **The second of a liquidation print** (print second = the 1-s bar holding T; same side = the print's side; 113 608 prints: 85 036 old regime + 22 721 new regime from 100 random compact hour files of `/data/tk931/liq/all` ∪ `/data/liq-vendor/all` (seed 1; the 15 coins with the most prints in each hour, so the majors dominate) + 5 851 prints of the cascade hours 20–22 of 10.10.2025 (BTC / ETH / SOL / DOGE / ATOM, raw vendor files); `tape_blind_liq.json`; `control` = a random same-side second of the same coin-hour).

| group | prints | no same-side row in the second | both sides present: print / control | opposite burst ≥ 25 %: print / control | ≥ 50 %: print / control | ≥ 100 %: print / control | 1-s bar of the print ≠ bar of its last same-side row |
|---|---|---|---|---|---|---|---|
| old regime, all | 85 036 | 0.0001 | 0.966 / 0.899 | 0.694 / 0.598 | 0.522 / 0.510 | 0.318 / 0.392 | 0.0019 |
| old, ≥ 100 k$ | 239 | 0 | 1.000 / 0.963 | 0.519 / 0.645 | 0.318 / 0.551 | 0.126 / 0.431 | 0.0042 |
| new regime, all | 22 721 | 0.0001 | 0.965 / 0.902 | 0.718 / 0.611 | 0.552 / 0.519 | 0.338 / 0.393 | 0.0021 |
| new, ≥ 100 k$ | 425 | 0 | 1.000 / 0.950 | 0.588 / 0.606 | 0.313 / 0.523 | 0.085 / 0.425 | 0.0000 |
| cascade 10.10.2025, all | 5 851 | 0 | 0.999 / 0.984 | 0.835 / 0.826 | 0.656 / 0.699 | 0.386 / 0.470 | 0.0073 |
| cascade, ≥ 100 k$ | 264 | 0 | 1.000 / 0.997 | 0.746 / 0.879 | 0.500 / 0.749 | 0.242 / 0.496 | 0.0000 |

Reading (inferred): **the second of a print holds both taker sides in 96.5–99.9 % of cases and an opposite burst ≥ 50 % of the same-side notional in 52–66 %, no different from an ordinary second of the same coin (51–70 %)**; only the big prints (≥ 100 k$) sit in more one-sided seconds (31–32 % old / new, 50 % cascade, against 52–75 % of controls). → **a net signed-flow reading of a 1-s bar cannot tell a forced second from an ordinary one on the busy coins; the liquidation stream itself is the only forced marker, the tape places it in time (to ±100 ms, to the right 1-s bar in ≥ 99 %) but cannot size it** (consistent with §1.4: Σ print ÷ Σ same-side tape 1.6 – 14.7 %). The thin coins are not in this sample (they have few prints): **not measured**.

### 2.4.5 FORMAT: exchange → vendor → our store → working table (what is lost at each step)

| step | record | clock | kept | lost | measured effect |
|---|---|---|---|---|---|
| exchange engine → aggTrades | one aggregate = fills of ONE taker side at ONE price within ≈ 100 ms | ms; stamp = the first fill (inferred) | agg id, price, qty, first / last trade id, ms, taker side | the individual fills, their number, their times (the last fill up to 100 ms after the stamp), their maker orders | prints: stamp 0 ms before the last fill for 58–88 %, ≤ 100 ms for 98.6–100 % |
| data.binance.vision daily zip (CSV, one file per coin-day, D−1) | the same 7 columns | ms | all | nothing known; complete in the cascade (the CHD vendor aggTrades are not: 60 % of BTC ids missing 21:00–21:30 on 10.10.2025) | tape = this source only |
| our store `.tk` v2 (TK-607 / TK-609, one file per coin-day) | header 96 B; block A = zstd(first price, GCD of price steps, per row zigzag((price − prev) / GCD) and (ms offset delta << 1 \| taker-sell bit)); block Q = zstd(qty / step) | ms offset in the UTC day | price ×1e8 exact (flag if > 8 digits), qty exact in 10^-qty_dec, taker side bit, row order (stable sort only if the zip was unsorted) | **agg id, first / last trade id** (→ fills per aggregate, the join to vendor raw fills and to forced orders), anything finer than 1 ms (the futures zip has none; spot µs are cut to ms) | all 262 137 coin-days flags 0, rows > 0; 2.908 B per row; 54 % of rows share their ms |
| working table 1: `ev_tape` 1-s bars (`tools/p42/tk985/ev_tape.py`, copy `tk986/ev_tape.py`) | per second hi, lo, first, last, taker-buy / sell notional, qty, count; `xp / xt` = the first trade strictly after the boundary + 4 ms | 1 s grid | OHLC and signed notional of a second | order of rows inside the second (high before low?), per-ms groups, opposite bursts | both sides in 27.4 % of seconds with rows (72.1 % of rows); path hidden in 30.1 % of ≥ 10-bps seconds |
| working table 2: `ev_counts` minute and 30-s arrays (numba on `.tk`) | per minute hi / lo / close; per 30 s sell notional / low | 1 min / 30 s | the counts of 2.4.3 | everything inside the minute | counts only, no path |

What the store can and cannot be rebuilt into (inferred from the format): **rebuilds that need nothing new** — any bar width, per-ms groups (sweeps), volume / trade-count bars, event-time bars (the order inside a ms is the row order); **cannot be rebuilt from the store** — the aggregate id and first / last trade id, hence the number of fills in an aggregate, the join to the forced order's fills (vendor raw `trades` carry trade ids; a join needs the zip's first / last id) and any ordering finer than the row order inside a ms; **rebuild from the zip** (re-fetch, 0.68 GB a day, 4.6 × the `.tk`) if ids are wanted. One ordered stream per coin: common clock = exchange ms, tie rule (T, source rank, row index), measured errors: tape stamp ≤ 100 ms before the last fill (98.6–100 %), print T exact on raw trades and ± 100 ms on the tape, E − T per regime (§1.2), trade → book p50 14–29 ms, mark 1 Hz ± 10 ms.

**Budget of the tape member of the stream** (measured, `store_scan.csv`, `contracts.csv`; compute from `evc.log` / `blind.log` wall times, inferred per coin-day):

| item | value |
|---|---|
| store now | 262 137 coin-days, 624 coins, 28.55 G rows, 83.0 GB (c539: 244 698 coin-days, 27.42 G rows, 79.2 GB; the 85 non-c539 coins: 17 439 coin-days, 3.8 GB); lives on srv NVMe (`/data/tk901/tick-store`, `/data/p42-tk599/tick-store`; `/data/tk904/w/ticks` = links) |
| per month | 3.9 – 7.2 GB (2025: 4.9 – 7.2, 2026: 3.9 – 5.2) |
| per day | all c539 coins 115 / 150 / 191 MB (p5 / p50 / p95, 10–11.2026); store-wide p5 / p50 / p95 / max 112 / 159 / 240 / 456 MB (501 days; the maximum is 10.10.2025) |
| per coin | top 10 coins 11.9 % of the bytes (ETH 1.95 GB, BTC 1.32 GB, ZEC 1.26 GB, 1000PEPE 1.00 GB over 17 months), top 10 % of coins (62) 34.8 %, top half 80.5 % |
| srv free disk | 41 GB free of 394 GB (floor 20 GB): the store fits **because it is already there**; a second copy (83 GB) or a merged stream with book (14.8 TB for 12.6 k hours), mark (≈ 50 MB an hour) and liquidations (≈ 11 GB vendor) does NOT fit (numbers of the other parts) → event windows only, the tape read in place from `.tk` |
| growth | ≈ 0.15 GB a day of new `.tk` (c539: 3.9 / 4.6 / 5.1 / 4.8 GB in 07 / 08 / 09 / 10.2026); the 21 GB above the floor last ≈ 140 days of D−1 tape; the zips (0.68 GB a day) are transient and re-fetchable |
| what stays on the Storage Box | **no tape**: `.tk` must never live on `/box` (srv card: tick stores, window caches, engine inputs); the public zips were deleted from the box on 06.12 (TK-900, В-258) and are re-fetchable from data.binance.vision |
| compute | an event kernel on `.tk` costs ≈ 0.03 core-s per coin-day (`tape_blind.py` part A: 1 946 coin-days in < 60 s on 1 core, numba compile included) to ≈ 0.06 (`ev_counts.py`: 33 865 coin-days in 17 min on 2 cores, srv at load 8–9) → a full pass over the 262 137 coin-days ≈ 2.2 – 4.4 core-hours |

### 2.4.6 What follows for the five events (inferred; the rows are in `rows-tape-counts.md`)

- **Stop-hunt spike through a level** and **failed break**: the tape shows price and time to the ms exactly and completely (store = archive listing); the 10-bp / 60-min definitions are **not scarce** (13.5 wicks and 25.6 break starts per coin-day, 62 % of breaks «fail») — the data fit, the definition is not an event yet; the level must be the engine's level and the excursion a multiple of the coin's own volatility (untested).
- **Sweep on a thin book**: tape side = rows at one ms and one side (levels taken); background without a range (11.2 % of the ms-groups), concentrated with a 20-bps range (median 22 a coin-day, 60 % of them on 10 % of the coins; scarce only on BTC / ETH on calm days), background with a tick range on the liquid coins; **thinness is not on the tape** → needs L2.
- **Absorption with a visible resting bid**: the tape-only version fires in 12.8–16.9 % of windows → «not an event»; the resting bid is not on the tape → needs L2.
- **Liquidation cluster, tape placement**: placement by T to the right 1-s bar for ≥ 99 % and ± 100 ms; the forced flow is not recoverable from the tape (the print's second holds both sides in 96–100 %).

### 2.4.7 Weak points

- The stamp semantics («first fill of the bucket») is inferred from print deltas and the documented 100-ms rule, not measured on aggregates with their first / last trade ids (one cheap check named: join one calm coin-hour of vendor raw fills to the zip's `first_trade_id / last_trade_id`).
- Counts are on 71 sampled days (2 days in 15 of 17 months), c539 only: 2025 months lack the delisted coins; monthly totals of the 2-day months are ± 30 %; the per-minute clustering across coins and the event rates of delisted coins are not measured.
- The 60-min extreme of the counts is not the engine's level (P-42 hourly levels); «first touch» here is a new 60-min extreme, 72 times a coin-day.
- The probe of 2.4.4 (b) covers the 15 busiest coins of each hour (majors) and 100 hours with 26 of them in 07.2025; thin-coin prints are not in it; the opposite-burst test (≥ 3 rows and ≥ 25 / 50 / 100 % notional) is one fixed definition, not a tuned one.
- Tick = GCD of the day's price steps is the tick or a multiple of it on a thin day (an upper bound of the tick).
- The ≈ 100 ms stamp, the ms ties and the missing ids bound ordering against the book; the book part's numbers are cited, not recomputed here.
- Download + conversion time of newer days is not measured; the isolation line (>= 2026-11-14) was kept, so the zip sizes of D−1 are extrapolated from 2026-06-17 → 11-13 (1.29 MB per coin-day on average).
