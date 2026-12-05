# BTC / ETH drawdowns and correlation vs the base trades (TK-864, 05.12.2026) — descriptive, no rule run

Owner 05.12 (verbatim): «так а что по поводу просадок по биткоину/эфиру и корреляции?». Owner rule: no BTC hedge leg (caps, sizing, skip/pause on our own coins only).
Base: В-254 keys + `s=2.5` (В-255), lev 5 (2 500 $ position; % = $ / 500 $ margin). Page tab «База 2,5 % · плечо 5»: 436 trades 01.01–04.12 (engine pnl × 5 = +763,12 $; own recomputation on these 436: Sharpe 2,40 on calendar days, max DD −111,7 $ = −22,3 % of the 500 $ margin (−15,3 % of 500 $ + peak equity, the earlier label), longest re-high 67 d, mean 3,8 d).
Data: Binance BTCUSDT / ETHUSDT 1m klines (data.binance.vision monthly/daily zips + REST for the unpublished 04–05.12) and the tick store (422 of 436 trades; 14 trades 25.11–04.12 have no BTC/ETH ticks → 1m open→close interpolation). All tables: `docs/findings/btc-eth-drawdown-corr-tk864-2026-12-05/` (CSV + logs). Code: `tools/p42/tk864/`.

## Answer first

- **Our P&L is not a function of BTC/ETH.** Per day (UTC, 239 trading days): Pearson +0,02 (BTC) / +0,02 (ETH), Spearman +0,01 / +0,01; GMT+4 days −0,01 / −0,03; per month (n = 12): +0,28 / +0,09 (CI covers 0). The day-level check sees |ρ| ≥ 0,15.
- **Per trade (during the trade, descriptive):** Pearson −0,084 BTC / −0,083 ETH (n = 436), Spearman −0,056 / −0,114; beta −5,1 $ per +1 % BTC move (−1,0 % of margin), day-bootstrap CI [−15,3; −0,5] $. Median trade lasts 51 s, so most trades see a BTC move below the noise.
- **Drawdown and pump days are not the problem.** BTC day ≤ −3 %: 24 d, 53 trades, +63,8 $ (stops 4·−130,9); ≤ −5 %: 8 d, 25 trades, −5,9 $ (stops 3·−97,9). BTC day ≥ +3 %: 12 d, 22 trades, +83,3 $; ≥ +5 %: 7 d, 12 trades, +119,2 $, no stop. Stop share on those days 4/53, 2/22 vs 8,0 % overall.
- **Stops coincide weakly with a BTC/ETH tick up, not with spikes.** BTC 5-min return at the stop: +0,050 % (other exits −0,080 %, 1-min σ of the baseline 0,144 %); 5 of 35 stops above the 90th percentile (3,5 expected). Same-duration comparison: BTC +0,21 pp, p 0,008 (Holm over 8 variables ≈ 0,06). The four biggest stops (−76, −68, −64, −64 $) had BTC +0,12 / +0,40 / +0,11 / +0,04 % — coin-specific pumps.
- **No separating mechanism survives.** 4 hypotheses (+2 rejected), all found on these data; the best (skip after ETH −1 % in 60 min, Δ +122 $) rests on four stops and turns negative after the 3 worst skipped trades are removed.

## 1. Features per trade (`trades_features.csv`, 436 rows × 61 columns)

For BTC and ETH: return over the trade (tick price at entry → exit), peak up-move and down-move during the trade, minute returns at the exit (exit minute, last 5 / 15 closed minutes + exit minute, last 60 s / 300 s exact), return over the 15 / 60 / 240 closed minutes before the entry minute, distance from the rolling 24 h and 7 d high and 24 h low (closed minutes only, last closed minute = entry minute − 1), source (`tick` / `kline`). Plus `usd` (lev 5), `pct` (% margin), `dur_s`, simultaneous open positions at entry (`conc`). Fields before the entry (`*_pre*`, `*_dd*`, `*_up24`) are look-ahead-safe; `*_tr*`, `*_x*`, `*_xs*` are descriptive only.
Tick vs kline check at the entry: |Δ| median 0,011 %, p99 0,25 %, max 0,75 % (n = 844), so the 14 kline-only trades are a minute-level approximation.

## 2. Correlation (Pearson [CI], Spearman, n) — `correlations.json`

| level | BTC | ETH |
|---|---|---|
| trade, $ vs return during the trade, all 436 | −0,084 [−0,19; −0,01] · −0,056 | −0,083 [−0,18; −0,00] · −0,114 |
| trade, duration ≥ 60 s (n 210) | −0,115 · −0,091 | −0,108 · −0,144 |
| trade, duration ≥ 300 s (n 119) | −0,131 · −0,107 | −0,110 · −0,110 |
| trade, duration ≥ 1800 s (n 25) | −0,273 · −0,200 | −0,180 · −0,143 |
| trade, kline version (open of entry minute → close of exit minute) | −0,065 | −0,053 |
| trade, coin return vs BTC / ETH return (same window) | +0,103 [+0,02; +0,23] | +0,104 |
| trade, $ vs signal-time features (pre60 / pre240 / dd24 / dd7) | +0,06 / +0,05 / +0,05 / +0,02 | +0,08 / +0,08 / +0,04 / +0,00 |
| day UTC, trading days (n 239) | +0,023 · +0,010 | +0,018 · +0,007 |
| day UTC, all calendar days (n 338, zeros included) | +0,012 · −0,020 | +0,005 · −0,032 |
| day UTC, days with ≥ 3 trades (n 51) | −0,004 | +0,049 |
| day GMT+4, trading days (n 239) / all (339) | −0,008 / −0,016 | −0,025 / −0,031 |
| day, max intraday drawdown (H→L) / run-up (L→H) | +0,05 / −0,04 | +0,03 / −0,02 |
| month (n 12; Dec = 4 days) | +0,281 [−0,35; +0,74] · +0,308 | +0,086 [−0,51; +0,63] · +0,140 |

Days are attributed by entry day (2 trades cross midnight). The peak up-move during the trade correlates −0,22 with $ (p 5e-6) only through duration: stratified by duration the stop-vs-rest difference of the peak is +0,03 pp (p 0,32). BTC–ETH daily ρ = +0,90.

Months (Σ $ · BTC / ETH month return %): Jan +43,8 (−10,2 / −17,5), Feb +106,4 (−15,0 / −19,9), Mar +14,1 (+1,9 / +7,2), Apr +45,2 (+11,8 / +7,2), May +188,2 (−3,5 / −11,1), Jun +38,6 (−20,4 / −21,7), Jul +43,2 (+7,3 / +18,5), Aug +94,6 (+25,0 / +32,5), Sep +126,7 (+6,4 / +8,8), Oct +25,2 (−7,2 / −16,0), Nov +81,7 (−23,1 / −26,2), Dec (01–04) −44,6 (−24,4 / −14,5). BTC down months: 7, Σ +439,3 $; up months: 5, Σ +323,8 $. 11 of 12 months positive.

Day buckets by BTC day return (`e1_day_buckets.csv`; Σ of trades entered that day, positive / negative days): ≤ −5 %: 8 d, −5,9 $ (2 / 6); −5…−3: 16 trading d, +69,7 (13 / 3); −3…0: 110 d, +489,9 (66 / 44); 0…+3: 93 d, +126,0 (51 / 42); +3…+5: 5 d, −35,9 (2 / 3); ≥ +5: 7 d, +119,2 (5 / 2). Not monotonic.

## 3. Stops in the same minutes (`stops_vs_btc_eth.csv`, `stops_list.csv`, `e2_stops_duration_strata.csv`)

| 35 stops vs 401 other exits | stops mean | other mean | baseline mean ± σ | stops > 90th pct | MW p |
|---|---|---|---|---|---|
| BTC, exit minute (1 m) | +0,003 % | −0,026 % | 0 ± 0,066 | 5 | 0,20 |
| BTC, last 5 closed min + exit minute | +0,050 % | −0,080 % | −0,001 ± 0,144 | 5 | 0,004 |
| BTC, last 15 min | −0,041 % | −0,141 % | −0,002 ± 0,246 | 4 | 0,20 |
| ETH, exit minute / 5 min / 15 min | +0,007 / +0,052 / −0,026 | −0,047 / −0,108 / −0,170 | σ 0,085 / 0,187 / 0,321 | 5 / 5 / 4 | 0,21 / 0,009 / 0,18 |

Stops lasted longer (23 of 35 last ≥ 10 min vs 48 of 401 other exits), so raw comparisons are confounded by duration. Within five duration strata (permutation): BTC return over the trade, stop − other = +0,21 pp (p 0,008); ETH +0,20 pp (p 0,033); BTC 5-min +0,11 pp (0,012); ETH 5-min +0,13 pp (0,028); BTC 5-min exact +0,10 pp (0,020); ETH +0,14 pp (0,040). BTC was up over the trade in 22 of 35 stops. Peak up-move: no difference (+0,03 pp, p 0,32). Reading: when a coin runs into its stop the market is slightly up, but the effect is ≈ 0,2 pp against a 2,5 % stop — the stop is a coin event.

## 4. Regimes (`regimes.csv`, 66 rows; each row has Δ mean vs the rest with a day-bootstrap CI and per-month sign counts)

Format: n · Σ $ · mean $/trade · wins n·avg · non-stop losses n·avg · stops n·Σ · Σ without the best trade · months +/− .

| regime | n | Σ $ | mean | wins | losses | stops | w/o best | months |
|---|---|---|---|---|---|---|---|---|
| ALL | 436 | +763,1 | +1,75 | 246·+10,06 | 155·−2,80 | 35·−1277,1 | +680,6 | +11/−1 |
| BTC day ≤ −3 % (24 d) | 53 | +63,8 | +1,20 | 30·+8,36 | 19·−2,95 | 4·−130,9 | +28,1 | +6/−3 |
| BTC day ≤ −5 % (8 d) | 25 | −5,9 | −0,24 | 10·+12,74 | 12·−2,95 | 3·−97,9 | −41,7 | +2/−3 |
| BTC day ≥ +3 % (12 d) | 22 | +83,3 | +3,79 | 12·+13,80 | 8·−2,04 | 2·−66,0 | +21,3 | +5/−2 |
| BTC day ≥ +5 % (7 d) | 12 | +119,2 | +9,94 | 7·+18,87 | 5·−2,56 | 0 | +57,2 | +5/−0 |
| ETH day ≤ −3 % (39 d) | 82 | +93,7 | +1,14 | 49·+8,39 | 27·−2,88 | 6·−239,5 | +52,2 | +9/−3 |
| ETH day ≤ −5 % (13 d) | 32 | +31,0 | +0,97 | 15·+9,46 | 15·−3,04 | 2·−65,2 | −4,7 | +3/−3 |
| ETH day ≥ +3 % (22 d) | 37 | +222,0 | +6,00 | 21·+15,20 | 14·−2,22 | 2·−66,0 | +143,3 | +7/−1 |
| ETH day ≥ +5 % (11 d) | 21 | −3,9 | −0,19 | 10·+8,80 | 9·−2,88 | 2·−66,0 | −43,2 | +3/−3 |
| BTC 24 h drawdown at entry ≥ 5 % | 35 | −31,9 | −0,91 | 15·+7,41 | 17·−2,72 | 3·−96,8 | −67,7 | +4/−2 |
| BTC 24 h drawdown at entry ≥ 10 % | 8 | +22,9 | +2,86 | 3·+9,90 | 5·−1,37 | 0 | −3,0 | +2/−0 |
| ETH 24 h drawdown at entry ≥ 5 % | 50 | +18,4 | +0,37 | 21·+9,59 | 26·−3,31 | 3·−96,8 | −23,0 | +5/−5 |
| ETH 24 h drawdown at entry ≥ 10 % | 10 | −7,9 | −0,79 | 4·+1,34 | 6·−2,21 | 0 | −11,5 | +1/−3 |
| BTC 7 d drawdown at entry ≥ 10 % | 53 | +160,7 | +3,03 | 30·+8,45 | 22·−2,78 | 1·−31,7 | +119,2 | +2/−3 |
| BTC within 1 % of its 24 h high | 153 | +463,5 | +3,03 | 92·+10,62 | 49·−2,60 | 12·−386,6 | +380,9 | +10/−2 |
| BTC up during the trade ≥ +0,1 % (descriptive) | 40 | −413,0 | −10,33 | 12·+8,94 | 15·−2,33 | 13·−485,3 | −442,0 | +3/−9 |
| BTC up during the trade ≥ +0,3 % | 13 | −261,6 | −20,13 | 2·+2,82 | 4·−1,49 | 7·−261,3 | −265,2 | +2/−7 |
| ETH up during the trade ≥ +0,3 % | 23 | −234,6 | −10,20 | 4·+13,83 | 12·−2,39 | 7·−261,3 | −263,6 | +2/−8 |
| BTC down during the trade ≤ −0,1 % | 54 | +123,1 | +2,28 | 26·+14,85 | 23·−2,54 | 5·−204,7 | +76,1 | +4/−7 |
| BTC 60-min return before entry ≤ −1 % | 37 | −75,0 | −2,03 | 13·+8,74 | 21·−2,66 | 3·−132,7 | −128,2 | +3/−8 |
| ETH 60-min return before entry ≤ −1 % | 44 | −122,2 | −2,78 | 16·+7,67 | 24·−3,19 | 4·−168,3 | −175,5 | +3/−8 |
| BTC 60-min return before entry ≥ +1 % | 8 | +75,0 | +9,38 | 7·+10,87 | 1·−1,05 | 0 | +50,4 | +3/−0 |
| ETH 60-min return before entry ≥ +1 % | 15 | +161,6 | +10,77 | 13·+12,73 | 2·−1,92 | 0 | +122,3 | +8/−0 |

Reading. (a) Day-return regimes do not separate: Δ mean vs the rest (day-bootstrap CI) covers 0 in all eight BTC/ETH day cells (BTC ≤ −3 % −0,6 [−4,0; +3,0]; ≤ −5 % −2,1 [−7,5; +4,1]; ≥ +3 % +2,1 [−5,8; +10,8]; ≥ +5 % +8,4 [−0,5; +23,8]; ETH ≤ −3 % −0,7 [−4,5; +2,9]; ≤ −5 % −0,8 [−3,9; +3,8]; ≥ +3 % +4,6 [−1,5; +12,2]; ≥ +5 % −2,0 [−9,0; +3,3]). (b) The "BTC up during the trade" rows are the stops themselves: 13 of 40 trades in the +0,1 % row are stops, and the row is built on a variable that duration and the stop both create; it is not usable at the signal. (c) The signal-time rows with the most contrast are the 60-min return before the entry: after a fast BTC/ETH fall (≤ −1 %) the win rate drops to 36 % (16 of 44) from 59 %, winners shrink (+7,67 vs +10,22), the stop rate does not (4 of 44 = 9 % vs 8 %); after a 60-min rise (≥ +1 %) 13 of 15 win. Mechanism guess (not tested): coins breaking a level right after a market flush bounce back to the level (return-to-level exits, `rt`, 38 of 44), while a break in a rising market is coin-specific weakness.

## 5. Concentration and worst days (`conc_days.csv`, `e4_*.csv`, `worst_days.csv`, `best_days.csv`)

- **Simultaneous open shorts:** 432 of 436 trades enter alone; 4 enter with one position open; max 2, on 3 days (8 trades, +36,2 $; BTC up on 2 of them, −36,7 $). Days with ≥ 3 simultaneous: none. A cap on simultaneous positions never binds.
- **Trades per day:** 1: 115 d +394,5 $; 2: 73 d +208,4; 3: 37 d +137,4; 4: 8 d −56,6 (BTC up 1 d −12,8, down 7 d −43,8); 5+: 6 d +79,5 (all BTC-down days). Days with ≥ 4 trades are almost all BTC-down days (13 of 14).
- **Chains of entries** (gap ≤ 240 min between consecutive entries, ≥ 3 entries): 17 chains, 53 trades, −101,4 $, 7 stops −271,7; BTC up over the chain: 7 chains −84,7 $; BTC down / flat: 10 chains −16,7 $; no chain with BTC ≥ +0,5 %; largest BTC up-move inside a chain +2,02 %. A cap ("skip if ≥ 2 entries in the previous 240 min") cuts 11 trades and costs −26,7 $ → rejected.
- **Worst 10 days (Σ −77,4 … −32,8 $):** every one holds a stop (11 stops, mostly a single stop per day). BTC day return: −2,4 / −0,4 / −2,9 / +1,4 / −4,1 / +1,1 / +0,4 / −10,3 / −0,3 / +0,9 % (mean −1,66 %; ETH −1,39 %). Best 10 days: BTC mean −0,44 %, ETH −0,51 %. 6 of the 10 worst days are BTC-down days (4 of them by ≥ 2,4 %), 4 are up days — no clear link to the day's BTC direction.
- **Last two days (live):** 03.12 BTC −10,3 % (high→low −14,8 %): 2 trades, −33,6 $ (one stop); 04.12 BTC −13,9 % (ETH −12,4 %): 5 trades, −5,8 $. −39,4 $ over the two crash days (−7,9 % of margin).

## 6. Hypotheses (signal-time only; static Δ$ on the 436 trades; all found on these data) — `e5_hypotheses.csv`

Features use only closed minutes before the entry minute (return = close of minute m−1 / close of minute m−61 − 1). Money lev 5. Base: Σ +763,1, Sharpe 2,40, max DD −111,7 $ (−22,3 % of the 500 $ margin), longest re-high 67 d, mean 3,8 d.

| id | rule | cut n (days) | cut Σ | Δ$ | winners / losses / stops cut | Jan–Jun / Jul–Dec | months helped/hurt | Σ · Sharpe · DD · longest re-high |
|---|---|---|---|---|---|---|---|---|
| H1 | skip if ETH 60-min return ≤ −1 % | 44 (35) | −122,2 | +122,2 | 16·+122,7 / 24·−76,7 / 4·−168,3 | +36,9 / +85,3 | 8 / 3 | 885,3 · 2,97 · −101,7 (−20,3 %) · 51 d |
| H2 | skip if BTC or ETH 60-min return ≤ −1 % | 48 (36) | −129,7 | +129,7 | 16·+122,7 / 28·−84,2 / 4·−168,3 | +41,1 / +88,6 | 8 / 3 | 892,8 · 2,98 · −101,7 · 51 d |
| H3 | half size under the H1 condition | 44 (35) | −122,2 | +61,1 | same as H1 (×0,5) | +18,5 / +42,6 | 8 / 3 | 824,2 · 2,71 · −106,2 · 58 d |
| H5 | size ×1,5 if ETH 60-min return ≥ +1 % | 15 (12) | +161,6 | +80,8 | 13·+165,4 / 2·−3,8 / 0 | +72,1 / +8,7 | 8 / 0 | 843,9 · 2,59 · −95,1 (−19,0 %) · 36 d |
| rejected | skip if ≥ 2 entries in the previous 240 min (cap) | 11 | +26,7 | −26,7 | 7·+39,1 / 4·−12,4 / 0 | −20,5 / −6,2 | 2 / 3 | 736,5 · 2,31 |
| rejected | skip if BTC 24 h drawdown ≥ 5 % | 35 (18) | −31,9 | +31,9 | 15·+111,1 / 17·−46,3 / 3·−96,8 | +8,0 / +23,9 | 2 / 4 | 795,0 · 2,53 (Δ without the worst skipped −0,7) |

What each rule must not cut: H1/H2 cut 16 winners (+122,7 $, avg +7,67 vs +10,22 base); H5 changes nothing but size. H1 is the only rule with a plausible mechanism (above) and it is fragile:
- **Four stops carry it.** Cut stops 4·−168,3 (NEIRO −68,3, RIF −35,6, BILL −32,7, USELESS −31,7); the other 40 trades of the cut net +46,0 $ (16·+122,7 and 24·−76,7). Δ without the worst skipped trade +53,9; without the 2 worst +18,4; without the 3 worst −14,3.
- **No plateau.** ETH 60-min ≤ −0,5 / −0,75 / −1,0 / −1,25 / −1,5 / −2,0 %: Δ +19,6 / +11,9 / +122,2 / +78,6 / +51,3 / +29,9; BTC ≤ −0,5 / −0,75 / −1,0 / −1,25 / −1,5 / −2,0 %: +93,9 / +112,3 / +75,0 / −2,3 / −5,0 / +19,5. The Jan–Jun Δ ranges −71 … +37 $ across the neighbour thresholds.
- **H5** (n = 15, 12 days): 13 of 15 win, no stop; Jul–Dec only +8,7 $; neighbours ≥ +0,5 / +0,75 / +1,5 %: Δ +55,6 / +76,2 / +36,1. It raises size where nothing was lost in-sample; the worst base stop (−76,2 $) at ×1,5 is −114 $ (−22,9 % of margin).
- The critic must also see: the 60-min feature uses minutes closed before the entry fill; the order is built earlier (at the level touch), so the real signal time is earlier than `entry_ms` by the fill delay (not measured here).

## Weak points

- Median trade lasts 51 s, mean |BTC move| over a trade 0,09 %: a per-trade correlation is dominated by noise by construction; a per-trade ρ of −0,08 is the size the check can see, the BTC effect on a typical trade is not measurable. Longer trades (≥ 30 min, n = 25) show −0,27 (CI [−0,50; 0,00]).
- 281 cells looked at in parts 1–2 (151 + 130; part 3 adds 64: 345 in total; `trials.json`, `trials_extra.json`); no Holm over them; day-bootstrap CIs are unadjusted; with 5 % per cell about 14 false hits are expected. Cells with < 20 trades or < 10 days (BTC ≥ +5 %, BTC dd24 ≥ 10 %, ETH pre60 ≥ +1 %) are not evidence.
- Regimes by day use UTC days and the entry day; GMT+4 only in the day correlations. Day regimes and the "during the trade" rows use information from after the signal (descriptive); hypotheses H1–H5 use only closed minutes before the entry minute.
- Thresholds (±1 %, ±3 %, ±5 %) are round numbers from the owner's brief, but the hypothesis thresholds (−1 % for 60 min, ≥ 2 entries per 240 min) were picked after looking at the descriptive tables ("found on these data"); the Jan–Jun / Jul–Dec split is a look at the same data, not an out-of-sample check.
- 14 trades (25.11–04.12) have 1m-interpolated BTC/ETH paths; 5 trades are live bot trades (04.12).
- Month level has 12 points (Dec = 4 days): ρ CI [−0,35; +0,74] cannot exclude a month-level beta of either sign.
- Not examined: market breadth (the share of the 539 coins moving), BTC/ETH realised volatility, funding, time of day, coin beta to BTC per symbol, the fill delay between the signal and `entry_ms`, a second market proxy (total market return), the engine under H1/H2 (static Δ ignores that a skipped entry frees the slot — max 2 positions open, so effect small).

## Reproduce

`tools/p42/tk864/fetch_rest.py` (tail klines), `tk864_btc_eth.py` (features, correlations, regimes, days), `tk864_extra.py` (strata, profiles, concentration, hypotheses); on srv in `/data/tk864/` (klines `kl/`, outputs `out/`), units `tk864-dl`, `tk864-an2`, `tk864-ex2`. The page index is read from `/data/pages/ml/data/trades-b25/index.json`; the engine was not run, no `/data/p42-engine.lock` needed.

## 7. Minute- and second-level correlation (added 05.12; owner: «поминутно считал корреляцию?»)

Earlier sections correlate at the level of a trade, a day and a month. This section pairs the mark-to-market P&L change of the open position with BTC / ETH returns of the same minute (and second). Code `tools/p42/tk864/tk864_minute.py`; tables `minute_second_corr.csv`, `minute_second_meta.json`, `run-part3-minute.log` in the directory of this report.

- **Path.** The 436 trades are rebuilt from the engine run (`/data/tk861/b25`: same items as the page, 436 of 436 matched), fills with sizes per lot, coin tick prices (tick store; window trees for the forward days). Gross P&L path `V(t)` = realised + Σ open size × (1 − price / lot entry), engine $ at the 500 $ position, × 5 = lev 5. Path end vs engine gross: max |Δ| 5e-7 $ (0 bad paths, 0 empty). Fees and funding are not in the path (Σ path = +1 284,1 $ gross vs +763,1 $ net).
- **Steps.** ΔP&L of a minute = V(end of minute) − V(end of previous minute), so the entry and exit minutes are partial minutes of the trade against a full BTC / ETH minute (kline open→close). Seconds: tick price at the end of the previous second → end of this second. Lag L pairs ΔP&L of step s with the BTC / ETH return of step s + L: L < 0 = the market move came before our step (BTC leads), L > 0 = after (BTC lags).
- **Samples.** A: calendar minutes with ≥ 1 open position (n = 3 197, positions overlap in 7 minutes). B: trade-minute panel, every minute of every trade, aligned on the entry minute k = 0, 1, 2, … (n = 3 204; B2 = k ≥ 1). C: every calendar minute from the first to the last trade, 0 when flat (n = 486 463). D: per-second for the 263 trades shorter than 120 s that have BTC / ETH ticks (5 tail trades have none; n = 6 271 s; ΔP&L ≠ 0 in 81 % of the seconds, BTC return ≠ 0 in 64 %). CI: bootstrap of clusters (A by day, B / D by trade, 400 resamples); C has no CI (n large; naive p < 0,001 at lag 0).

Pearson · Spearman (CI of Pearson); beta = $ per +1 % BTC / ETH move of the step (lev 5):

| sample | n | BTC lag −5 | −1 | **0** | +1 | +5 | BTC beta at 0 |
|---|---|---|---|---|---|---|---|
| A portfolio, open minutes | 3 197 | +0,001 | +0,028 | **−0,151 · −0,156** [−0,23; −0,06] | +0,032 | −0,001 | −10,1 $ |
| B panel, all trade-minutes | 3 204 | +0,002 | +0,028 | **−0,142 · −0,155** [−0,22; −0,06] | +0,029 | −0,001 | −8,9 $ |
| B2 panel, k ≥ 1 | 2 768 | −0,010 | +0,034 | **−0,210 · −0,171** [−0,30; −0,12] | +0,056 [+0,02; +0,10] | +0,004 | −13,0 $ |
| C all calendar minutes (zeros) | 486 463 | −0,000 | +0,003 | **−0,020 · −0,011** | +0,004 | −0,000 | −0,18 $ |
| D per second, trades < 120 s | 6 271 | +0,014 | −0,001 | **−0,041 · −0,089** [−0,07; −0,02] | −0,002 | −0,003 | −9,7 $ |

ETH, lag 0: A −0,136 · −0,163 [−0,24; −0,06] (beta −6,6 $); B −0,121 · −0,163; B2 −0,227 · −0,185 [−0,32; −0,13] (beta −12,1 $); C −0,019; D −0,048 · −0,085 [−0,08; −0,03]. ETH lags −5 / −1 / +1 / +5 are within ±0,03 (B2 at +1: +0,044 [+0,00; +0,08]); D at ±1 s and ±5 s within ±0,014.

By minute of the trade (panel B, lag 0; k = minutes since the entry minute):

| k | n | BTC Pearson · Spearman [CI] | beta $ per +1 % | ETH Pearson · Spearman |
|---|---|---|---|---|
| 0 (entry minute) | 436 | −0,023 · −0,081 [−0,10; +0,02] | −1,5 | −0,011 · −0,062 |
| 1 | 246 | −0,060 · −0,026 [−0,23; +0,10] | −5,8 | −0,132 · −0,106 |
| 2–4 | 477 | −0,114 · −0,080 [−0,19; −0,02] | −9,5 | −0,103 · −0,118 |
| 5–14 | 833 | −0,226 · −0,168 [−0,31; −0,14] | −12,4 | −0,233 · −0,175 |
| ≥ 15 | 1 212 | −0,353 · −0,255 [−0,51; −0,18] | −16,4 | −0,376 · −0,247 |

Reading.
- **Yes: inside a trade the correlation is there and it is negative.** While a short is open, ΔP&L moves against a BTC / ETH up-minute: ρ ≈ −0,15 (A) and −0,21 once the partial entry minute is dropped (B2); −0,35 for minutes 15+ into the trade; per-second for the fast trades −0,04 / −0,09 (Spearman). BTC explains about 2 % of the minute variance of our open P&L (ρ² of A), 4 % at k ≥ 1, 12 % at k ≥ 15. Beta ≈ −10 $ per +1 % BTC minute move (−2 % of margin).
- **It is synchronous, not a lead or a lag.** Lags ±1 and ±5 min and ±1 and ±5 s are within ±0,03 of zero; the nominal exceptions (B2, BTC / ETH at +1 min: +0,056 / +0,044, CI just off 0) are a small positive correlation with the minute after, among 64 cells.
- **Why the day, month and per-trade numbers (−0,08, +0,02) look weaker.** The minute correlation is the coin–BTC co-movement of the traded alt coin (measured over the trades: coin return on BTC return, beta +0,36 [+0,07; +1,12], section 2) and it grows with the time in the trade; whole-trade and whole-day P&L is dominated by the discrete exit events (stop, trail, return to the level), which are coin events, and by trades lasting 51 s (median) that are mostly inside one BTC minute. The -0,084 per-trade ρ (section 2) and the beta −5,1 $ per +1 % BTC over a whole trade are the same exposure integrated over the trade.
- No BTC hedge is implied (owner rule); the number says only that BTC up-minutes reduce the open P&L with ρ −0,15…−0,35, but only 2–12 % of the minute variance.

Weak points of this section. (1) The entry minute is partial and the exit minute is partial against a full BTC minute (dilutes k = 0, and pairs P&L of a few seconds with a whole-minute return). (2) Minutes inside one trade are autocorrelated; the bootstrap resamples whole trades (B, D) or days (A), not minutes; C has only the naive p. (3) ΔP&L is gross (no fees / funding) and marks lots at the last print, not at the fill price; the path ends at the engine gross within 5e-7 $. (4) The per-second sample has no trades ≥ 120 s and no tail trades without BTC / ETH ticks (5); in 19 % of the seconds nothing moves in the coin. (5) Contemporaneous correlation of a short with BTC is the alt-coin beta, not evidence of a tradable lead; no lead was found at 1 and 5 min / s, finer lags (< 1 s, 2–4 min) and the sign of the BTC return at large moves were not examined. (6) 64 more cells: 345 in total (151 + 130 + 64).
