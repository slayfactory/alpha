# Event-driven plan, stage 1: data and format fitness (TK-986) — 11.12.2026

Status: PART 1 of 2, REWRITTEN after critic round 1 (liquidations; 13 items + 2 small, record `docs/research/reviews/tk986-critic-2026-12-11.md` on `bb/tk-984-985-v1-thr_ze86mztkv6`). Parts «book», «tape», «mark / index», «open interest», «spot», «counts», «format», «vendor freshness» and the ONE final table follow in later commits (§2 `PENDING`). Card: `kb/task/TK-986.md`. Probes: `tools/p42/tk986/` (copies on srv `/data/tk986/code/`, outputs `/data/tk986/out/`).

A MEASUREMENT of data. No price outcome of any trade or rule is read. Owner 11.12: «нужно же не только чтоб событийные штуки подходили но и чтобы данные подходили под событийность верно? данные тоже надо проверять» · «данные и формат данных».

Labels: «measured» = a number computed by a probe of this task (file named); «inferred» = a reading of measured numbers; «not measured» = a stated gap. Every verdict carries the 4-cell self-check for a DATA audit (В-264, wording of the critic): **true+** = the record is where and when the exchange says (how it was checked); **false+** = called fit, but a rule would act on a wrong time or size (T instead of E, old regime, notional across 14.04.2026, r > 1); **true− / false−** = what is called «do not fit» together with the variants not yet tested.

## 1. Liquidations (CHD = CryptoHFTData Binance futures `liquidations`)

### 1.1 What one record is (measured)

- One print = ONE forced ORDER of one symbol: quantity, average price, side, `T` = ms of the LAST fill of that order (`liq_fix_fills.json`, calm hours of 06–11.2026: matched on the vendor RAW trades, T − last fill = 0 at every percentile, the matched fills of a print sit in one ms for 93–95 %; **in the cascade the check is not possible for 43 / 42 % of the BTC / ETH prints: no raw row at T, the vendor lost 52–55 % of the trade ids in hour 21**, `liq_fix_casc2.json`). The other orders of the same second are not in the stream (cannot be rebuilt from anything we store).
- At most one print per symbol per 1000 ms of event time: 0 of 9 617 503 same-symbol gaps in 4 638 hour files are < 1000 ms (`liq_months_f.md`, final run). Gaps at the throttle edge (1000–1100 ms): 6.8 % of all gaps (5.3–7.2 % per month to 09.2026), **36–39 % in the 10.10.2025 cascade hours** (BTC / ETH / SOL / DOGE / ATOM), 11.0 / 11.5 / 17.3 % in 10 / 11 / 12.2026 (partial) → the throttle binds in bursts; at 36–39 % edge share about 4–5 forced orders a second happen against 1 shown (a model, Poisson inside the burst; not measured).
- Hour files of the vendor are bucketed by RECEIVE hour; late prints sit in the next hour's file.

### 1.2 Clock: two regimes, neither a constant (measured, `liq_fix_clock_f.md` — final run over 4 638 hour files —, `liq_fix_base.json`)

E = the print's event time, T = its last fill. Regime switch **pinned**: hour file 2026-04-14_03 has median E − T 165 ms (hour 02: 2 ms; hour 04: 1 008 ms), first print with E − T > 900 ms at 03:32:47 → the exchange changed at **≈ 2026-04-14 03:32 UTC** (hours are receive hours).

| months | prints | E − T p5 / p50 / p95 / p99 (ms) | share < 900 ms | share > 1100 ms |
|---|---|---|---|---|
| 2025-06 (28–30.06, 67 hours) | 94 680 | 3 / 5 / 16 / 116 | 1.000 | 0.000 |
| 2025-07 | 1 707 215 | 2 / 4 / 8 / 59 | 1.000 | 0.000 |
| 2025-08 | 504 682 | 2 / 3 / 6 / 53 | 1.000 | 0.000 |
| 2025-09 | 535 534 | 2 / 3 / 7 / **1 360** | 0.982 | **0.018** |
| 2025-10 … 2026-03 (six months) | 269 046 – 2 099 215 | 1 / 3 / 4–5 / 5–297 | ≥ 0.9995 | 0.000 |
| 2026-04 (whole month; new regime from the 14th 03:32) | 368 122 | 2 / **1 004** / 1 011 / 1 015 | 0.409 (part of the month is old regime) | 0.001 |
| 2026-05 | 413 053 | 495 / 1 008 / 1 157 / 4 883 | **0.144** | **0.053** |
| 2026-06 | 423 845 | 529 / 1 009 / 8 367 / 14 650 | 0.125 | **0.176** |
| 2026-07 | 276 325 | 450 / 1 009 / 1 015 / 1 018 | 0.157 | 0.007 |
| 2026-08 | 303 439 | 486 / 1 010 / 2 213 / 3 020 | 0.141 | 0.096 |
| 2026-09 | 319 050 | 521 / 1 009 / 1 016 / 1 476 | 0.108 | 0.016 |
| 2026-10 | 391 515 | 745 / 1 005 / 1 999 / 4 133 | 0.078 | 0.097 |
| 2026-11 | 257 403 | 423 / 1 005 / 1 037 / 2 202 | 0.088 | 0.041 |
| 2026-12 (partial, 42 hours) | 183 218 | 83 / 1 004 / 1 010 / 1 025 | 0.128 | 0.003 |

- **Old regime (until 14.04.2026 03:32): E ≈ T** (p50 2–5 ms), not pure: 09.2025 has 1.8 % of prints with E − T > 1 100 ms (p99 1 360). **New regime (05.2026 on): E − T = 1 004–1 010 ms at p50, p25 998–1 006, 8–16 % of prints < 900 ms (down to 0), 0.3–17.6 % > 1 100 ms** (max 20.8 s). Not a constant; «E = T + 1007» is the median only.
- Mechanism (inferred, consistent with §1.3): from 14.04.2026 the exchange pushes a trailing snapshot of the LATEST order of each 1-s window; the window opens at the first order, the print shows the last.
- **The vendor is not the cause**: receive − E p50 0.12–0.14 s in BOTH regimes (`recv-E` column of `liq_fix_clock_f.md`: 123–142 ms in every month). E and T are exchange fields.
- Receive lag p95 by month (vendor collector; ours is unknown): 0.13–0.35 s in calm months, 09.2025 1.4 s, 10.2025 1.0 s, 11.2025 1.6 s, 12.2025 1.0 s, 01.2026 0.35 s. 10.10.2025 cascade hours: receive − E p50 1.6–8.9 s, p95 26–32 s, max 84–106 s.
- **Rule: the causal clock is the print's own E (+ receive), never `T + 1007`.** Look-ahead of a rule that acts at T = E − T in the new regime: median 1.0 s, p99 1.0–14.6 s by month, max 20.8 s.
- **Two consumers, two clocks.** (a) Old-regime data (pilot month 11.2025, arm 3 on 2025 and on 2026 until 13.04) place the detection at E ≈ T; a forward rule is never that early: **forward-equivalent clock of old data = E_old + ≈ 1 007 ms** (the content also differs, §1.3), so a backtest on old data reacts ≈ 1 s earlier than any forward rule can. (b) New-regime data: a causal rule uses E; tape PLACEMENT of the forced fill uses T (§1.4).

### 1.3 The content of a print changed on 14.04.2026 (measured, `liq_fix_clock_f.md`, `liq_fix_fills.json`)

- Per month all prints, mean notional 1.5–2.2 k$ (07.2025–03.2026) → 3.4–6.9 k$ (05.2026 on; 2.2 k$ in the mixed 04.2026); BTC p50 1.0–1.25 k$ → 2.3–4.2 k$. **Isolated prints** (no print of the coin within 10 s on both sides) are unchanged: p50 108–170 $ before, 104–150 $ after. In the new regime prints with E − T < 900 ms have p50 1.1–1.6 k$, prints with E − T ≥ 1 000 ms p50 141–213 $.
- Raw check (24 symbol-hours 06–11.2026, 2 328 prints): of prints with E − T < 900 ms, **90.6 % have a same-side raw trade row at E − 1 007 ± 5 ms**; placebo offsets E − 1 507 ms 27 %, E − 1 257 ms 24 %. A same-side raw row at T exists for 100 % (qty at T = printed qty for 84–94 %). Prints with E − T 900–1 100 ms: no earlier row. → the window OPENS with an order at ≈ E − 1007 ms and the printed order is the LAST of the window.
- Consequences: **no notional statistic (mean, percentile, threshold share) may span 14.04.2026**; in forward data **E − T < ≈ 900 ms flags a window with ≥ 2 forced orders** (a measured lower bound of dropped orders: 8–16 % of new-regime prints); the first forced order of such a window is at ≈ E − 1 007 ms.

### 1.4 What a print shows on OUR tape (measured, `liq_fix_tape_casc.json`, `liq_fix_tape_calm.json`, `liq_fix_casc.json`, `vis_cascade.json`, `vis_calm.json`)

r = print notional ÷ same-side tape notional of the trailing second (our tick store = data.binance.vision aggTrades). **r is a printed order against a second of flow, not a share of the forced flow** (nothing here measures the hidden forced part).

- Tape placement. On OUR tape a print has a same-side row at ms T for 58–67 % (cascade) / 82–88 % (calm, new regime 88 %), within the 100 ms before T for 98.6–100 % (aggTrades rows are stamped at the first fill of a ≤ 100-ms bucket) → «exact» holds on the vendor RAW trades in calm hours only (T = last fill, 100 %; cascade: not checkable for 43 / 42 % of BTC / ETH prints, see §1.4 table); **on our tape the placement is ± 100 ms**.
- Σ print ÷ Σ same-side tape of the second: cascade 10.10.2025 hour 21 BTC 3.4 %, ETH 5.0, SOL 14.7, DOGE 9.6, ATOM 12.8 % (all pooled 5.5 %); calm 80 hours × 15 coins (76 679 prints): **old regime 1.6 %, new regime 5.8 %** (the pooled 2.7 % mixed the regimes). Median r 0.03, 88 % of calm prints r < 0.5.
- **r > 1 exists**: cascade prints ≥ 100 k$ 14 % (p90 1.81, p99 14.4); < 10 k$ 0.1 %; 10–100 k$ 1 %; calm ≥ 100 k$ new / old 0 / 0.6 %. The r > 1 groups are small in n (cascade hours 20–22, prints with a same-side tape row in their second): BTC 0, ETH 5, SOL 19, DOGE 12, ATOM 14 prints.
- **Prints that traded only as `INSURANCE_FUND` rows (measured directly on the vendor raw trades at ms T, `liq_fix_casc2.json`, hours 20–22 of 10.10.2025; r > 1 is NOT the same set).** «No raw row at T» = unknown (vendor id holes), not counted as either:

| coin | prints n / printed M$ | only INSURANCE_FUND rows at T: n · % of prints · % of notional | no raw row at T (unknown): n · % · % of notional | r > 1: n / of them only-IF / no raw row |
|---|---|---|---|---|
| BTC | 1 339 / 170.5 | 38 · 2.8 % · 2.6 % | 578 · 43.2 % · 52.7 % | 0 |
| ETH | 1 555 / 244.4 | 90 · 5.8 % · 7.0 % | 649 · 41.7 % · 33.7 % | 5 / 2 / 3 |
| SOL | 1 301 / 176.7 | 326 · 25.1 % · 41.3 % | 100 · 7.7 % · 14.6 % | 19 / 11 / 5 |
| DOGE | 1 144 / 40.5 | 313 · 27.4 % · 76.8 % | 43 · 3.8 % · 1.0 % | 12 / 12 / 0 |
| ATOM | 512 / 2.0 | 162 · 31.6 % · 42.2 % | 115 · 22.5 % · 30.2 % | 14 / 9 / 5 |

  Reading: in the cascade a part of the printed forced notional (SOL 41 %, DOGE 77 %, ATOM 42 %, ETH 7 %, BTC 2.6 %; a LOWER bound where the unknown share is large) has no taker row at T on the tape — only `INSURANCE_FUND` rows (price 0, qty 0), i.e. it did not trade as ordinary flow; among r ≤ 1 prints 24.6 % (SOL) / 5.7 % (ETH) / 2.8 % (BTC) also have only such rows. So **r > 1 is one symptom, not the measure**; this share is the measure (with n beside it).
- INSURANCE_FUND marker rows: 3 167–24 111 per coin in the 3 cascade hours against 512–1 555 prints; marker-only seconds (no print that second) = 3.7 / 5.0 / 14.4 / 14.9 / 19.9 % of forced seconds (BTC / ETH / SOL / DOGE / ATOM). **What a marker is: not established** (a row with price 0 and qty 0 of order type INSURANCE_FUND); in the cascade the markers start at 20:56:12–24 in 4 of 5 coins at once (market-wide moment); marker-only seconds are a lower bound only if the markers are forced fills.

### 1.5 What stands for size (measured + inferred)

- A print ≥ X $ is a forced order ≥ X $: **a one-sided exact lower bound in BOTH regimes** (never fires falsely; it may miss orders). What does not compare across 14.04.2026 is the RATE of «print ≥ X» (the printed order differs, §1.3). In a cascade the forced order may not trade in the book at all (insurance-fund rows, §1.4): the bound then counts an order the tape never saw.
- What does NOT stand: sums, means, percentiles of print notional as «forced volume»; comparisons across saturation (edge share 36–39 % in a cascade = ≈ 1 order shown in 4–5) and across 14.04.2026; any «share of forced volume» (r includes voluntary flow; the bound 1 − r is vacuous).
- Untested variants (each can turn «volume not recoverable» into «bounded»): (a) intensity from the waiting time (gap − 1 000 ms; the next order after the silent second); (b) the new-regime flag E − T < 900 ms (≥ 2 orders; 8–16 % of prints); (c) isolated prints as the whole forced flow of their window (isolated p50 100–170 $, unchanged across regimes). Not measured: the number of forced orders per second.

### 1.6 Clusters, start and end (measured, `liq_clusters.md`, `liq_fix_cluster.md`, `liq_fix_base.json`)

Two definitions in use, both shown. **Sliding**: ≥ 3 prints of one coin within 60 s (E clock; PS-1354 wording), start = the 3rd print. **Chain**: runs of prints joined by gaps ≤ 30 s with ≥ 3 prints (`liq_clusters.py`). Counts below are on the available hours (**4 638 distinct hour files at the final run** over five srv directories, deduplicated by hour = 37 % of the vendor's 12 641 hours; the download `tk986-liqrest` continues past this run; `liq_final.sh`).

| coin class | chain clusters per symbol-hour | sliding starts per symbol-hour | share of symbol-minutes in a cluster state | prints per symbol-hour |
|---|---|---|---|---|
| **BTCUSDT** | **5.18** | 4.78 | **7.9 %** | 55.5 |
| top 20 | 2.30 | 2.22 | 3.4 % | 24.5 |
| rest (854 symbols) | 0.33 | 0.34 | 0.46 % | 4.0 |

BTC 09.2026: 4.55 / 4.32 / 6.6 %; TOP20 1.17 / 1.20 / 1.6 %. → **for BTC and the majors «≥ 3 prints in 60 s» is the background (≈ 5 starts an hour on BTC), not a cascade; a BTC definition needs an intensity threshold from BTC's own distribution.** Market-wide 128–255 chain clusters per available hour in full months (108 in the 3-day 06.2025 stub, 335 in the partial 12.2026; USDT perpetuals only, §1.7); BTCUSDT 667–5 009 chain clusters a month in the hours present (5 009 = 11.2025, 720 hours, 7.0 an hour).

**START (verdict: fit with a stated bound).** First print → detection p50 11–13 s (3 prints, ≥ 2 s by the throttle). Detection → last print p25 / p50 / p75 = 0–1 / 6–8 / 24–29 s (full months): **43–47 % of chain clusters have < 5 s left after the detection second**, i.e. the start is known when about half of the runs are over. Prints per cluster p50 4–5. Sliding vs chain differ: a sliding «start» = entry of a coin into the state «≥ 3 prints in the last 60 s» (states closer than 60 s merge into one start — hence sliding starts < chain clusters on BTC); prints at 0 / 35 / 55 s are a cluster for the SLIDING rule (3 within 60 s) and none for the CHAIN rule (gap 35 s > 30 s); counts per class above carry both.

**END (verdict: fit with a bound; replaces «do not fit»).** The quiet rule «no print for q s» is causal by definition: known q s + E-lag after the last print. The measured quantity is its **false-end rate** — an end declared at E + q followed by another print of the coin within W s (all hours, n = ends declared):

| class | q = 10 s: W 30 / 60 | q = 30 s: W 30 / 60 | q = 60 s: W 30 / 60 | q = 120 s: W 30 / 60 |
|---|---|---|---|---|
| BTC (n 41 k / 24 k / 16 k / 9.5 k) | 50 / 65 % | 33 / 50 % | 25 / 41 % | 17 / 30 % |
| top 20 | 51 / 66 % | 34 / 50 % | 25 / 40 % | 17 / 29 % |
| rest | 47 / 61 % | 30 / 45 % | 21 / 33 % | 13 / 22 % |
| BTC 09.2026 | 49 / 64 % | 32 / 47 % | 22 / 36 % | 11 / 23 % |

(q = 5 s: BTC 60 / 73 %.) So **after a 30-s pause the flow of the coin resumes within a minute in 45–50 %** (35 / 29 % within 30 s in the critic's probe, 11.2025 / 09.2026); an end is half «during». Receive clock in stress: vendor lag p95 26–32 s in the cascade, so a LIVE 30-s quiet rule on receive time is not the rule on E. Untested end variant: intensity decay from the waiting times (not measured).

### 1.7 Coverage and freshness (measured: `vendor_cov.md`, `fresh.csv`, `coverage.csv`, `vendor_sizes.csv`)

- Vendor status API: TK-931 `coverage.csv` 28.06.2025 05 → 06.12.2026 23 = 12 641 hours; liquidations have ≥ 1 object in 12 618; **23 hours with 0 objects (2026-04-23 17/18 → 04-24 16, one vendor outage shared with mark price and ticker)**. TK-931 «dead» rule: 49 dead hours in 24 runs, mostly single hours in May 2026. One object per symbol with ≥ 1 print (126–643 per hour), mean 0.88 MB per hour for all symbols → ≈ 11 GB for all hours. 2026-12-09 19 is partial for all types; last complete hour at the probe (10.12.2026 21:24 UTC): liquidations 2026-12-10 18 (lag 2.4 h), other types 19 (lag 1.4 h); vendor publication lag p50 6–25 min.
- On srv at the final run: **4 638 distinct hour files** (37 % of the vendor's 12 641; earlier tasks 3 252 hours + `tk986-liqrest` 785 hours in `/data/liq-vendor/all` at that moment; the downloader continues, plan 10 047 hours, will not finish). All tables of §1 are the final run (`liq_final.sh`, 5 directories deduplicated by hour).
- **«No data» vs «zero events»**: a symbol-hour without an object = «no print» and cannot be told from «not recorded» (no per-hour symbol manifest at the vendor; not measured).
- **Compact hour files keep only symbols ending in USDT** (`extract.py` filter): symbols in file = vendor USDT objects (282 / 282, 447 / 448, 193 / 193, 493 / 496, 237 / 239 in 5 sampled hours) while all objects 295 / 475 / 204 / 522 / 251; the «fewer symbols» in the file than at the vendor (99.3 % of hours) = the USDC-margined and dated contracts dropped. **«Market-wide» counts here are USDT perpetuals.** 06.2025 = 6 hours of 100 coins.
- **Vendor loss of PRINTS is undetectable**: prints carry no sequence id; the throttle and a vendor loss are not separable. Vendor raw trades (aggTrades ids) have holes in the cascade: missing ids BTC 15 / 55 / 20 % in hours 20 / 21 / 22, ETH 10 / 52 / 21, SOL 0 / 9 / 0, DOGE 0 / 3.5 / 0, ATOM 1 / 18 / 0.1 %; per-minute prints 21:00–21:30 against the per-minute missing-id share: Spearman +0.70 … +0.84 (both rise with stress: not separable). «an object in every hour» (23 outage hours aside) does not mean «0 lost prints». **Our tick store (data.binance.vision) is complete there; the vendor tape must NOT be used as the tape.**
- Open interest of the vendor before 2026-10 is a back-fill written 2026-10-02 (not live) — see the open-interest part (§2).

### 1.8 Ground truth: the cascade of 10.10.2025 (measured, `cascade_common.md`)

First second of «price fall ≥ 100 bps within 60 s» (our tape = 0), per coin BTC / ETH / SOL / DOGE / ATOM:

| source | offset vs our tape (s) |
|---|---|
| our tick store (data.binance.vision aggTrades) | 0 |
| vendor aggTrades | −4 / 0 / 0 / 0 / 0 (vendor has holes, §1.7) |
| mark price (vendor, 1 Hz, E clock) | +4 / +19 / +105 / +2 / +2 |
| index price (vendor, 1 Hz) | +6 / +19 / +105 / +4 / +2 |
| liquidation cluster (≥ 3 prints / 60 s) vs the −100 bps price rule | −362 / −340 / −254 / −243 / −94 (cluster earlier; a different quantity, not a lag) |
| **plain taker-sell burst (≥ 10 × baseline notional / 60 s, tape only)** | BTC 20:50:15 = the cluster second; ETH 20:50:17 (cluster 20:46:53, before the news: an ordinary cluster); SOL 20:50:22 (cluster 7 s earlier); DOGE 20:32:30 (noise); ATOM 20:50:11 (**cluster 159 s later**, 20:52:50) |
| INSURANCE_FUND markers (≥ 3 rows / 60 s) | −5 / +1 / +115 / +118 / +118 |
| L2 row-rate rule (≥ 10 × baseline rows / 60 s) | did not fire (rows per message grow, message rate capped) |

- «The cluster fired before price in all 5 coins» is true+ **against the −100 bps rule only**; against a plain sell burst the cluster offset is 0 / −7 s / +159 s on BTC / SOL / ATOM (− = cluster earlier; ETH and DOGE not comparable). The 20:30–20:50 baseline: BTC 8 prints / 1 chain cluster, ETH 10 / 1, SOL 1 / 0, DOGE 1 / 0, ATOM 0 / 0; the cascade 20-min windows have BTC 232 / 570 / 244 prints but 3 / 3 / 3 chain clusters (the chain rule merges a burst into few runs). Event clock vs receive clock: +1 s.
- Vendor L2, cascade hour (BTC hour 21): 260 chain breaks, max gap 22.9 s; calm 2025-11-05 14: 0.

### 1.9 Verdicts for liquidation events (inferred from 1.1–1.8)

| item | verdict | numbers | 4-cell self-check (data audit) |
|---|---|---|---|
| count of prints per coin per second / minute / hour | **fit** (a lower bound of forced orders; one regime) | ≥ 1 forced order behind every print; ≤ 1 print / s / coin; a vendor loss in stress is undetectable | true+: print = last fill on RAW trades (calm 100 %; cascade not checkable for 43 / 42 % of BTC / ETH prints), ± 100 ms on our tape. false+: counts compared across 14.04.2026 (isolated prints unchanged, bursts not) or across saturation (edge share 36–39 % in a cascade). true−/false−: an hour with a low count may be the vendor's loss (not separable) |
| cluster START (≥ 3 prints / 60 s, E clock) | **fit with a stated bound** | detection 11–13 s after the first print, 43–47 % of runs have < 5 s left; causal clock E (+ receive p50 0.12 s calm, p95 26–32 s cascade); old data react ≈ 1 s earlier than forward | true+: record at the exchange time (E, T as in §1.2 / §1.4). false+: against a plain sell burst the cluster is 0 s / 7 s earlier / 159 s LATER (BTC / SOL / ATOM); 3 prints = 3 seconds of ONE order's partial fills are possible (not measured: no order id). true−/false−: if a marker is a forced fill (not established, §1.4), the marker-only seconds (3.7–19.9 % of forced seconds) are invisible → the start is late for them |
| BTC cluster (coin = BTCUSDT) | **do not fit as «≥ 3 prints / 60 s»** (background: 5 starts an hour, 8 % of minutes in cluster state) | fit as a count; a BTC event needs an intensity threshold from BTC's own distribution | false−: other definition — intensity (prints per 5 min vs own baseline), not tested; cascade: BTC 232 / 570 / 244 prints in 20 min against 8 in the baseline 20 min — the intensity separates, the 3-in-60-s rule does not |
| cluster END (quiet rule, q s) | **fit with a bound** (known q s + E-lag after the last print) | false end after ANY print in cluster state, q = 30 s: 30–34 % at W = 30 s, 45–50 % at W = 60 s; q = 120 s: 13–17 % / 22–30 % | true+: the rule is causal. false+: «after the end» is half «during» (35 % within 30 s). true−/false−: end by intensity decay not tested |
| any threshold on print notional | **one-sided fit**: print ≥ X = a forced order ≥ X; not as volume | r: median 0.03, 88 % < 0.5; r > 1 for 14 % of the cascade prints ≥ 100 k$ (insurance-fund rows); Σ print ÷ Σ tape 1.6 % old, 5.8 % new, 3.4–14.7 % cascade | false+: a notional sum / percentile across 14.04.2026 or across saturation. false−: waiting-time intensity, the new-regime flag, isolated prints — untested |
| forced-volume share, size decay as an end | **do not fit** | Σ print ÷ Σ tape 1.6–14.7 %; 1 − r vacuous | false−: other source — signed tape imbalance is not forced-specific; L2 shows depth consumed, not who; no vendor field carries the dropped orders' quantity |

**Definitions that STAND:** count of prints per coin per second / minute / hour; cluster start by ≥ 3 prints in 60 s (tape placement by `T`, causal detection by `E` = ≈ +1 s in the new regime); a print ≥ X $ as a forced order ≥ X $ inside one regime; the quiet rule at any q with its false-end rate printed beside it (stage 1b keeps its registered 30 s); the new-regime flag `E − T < 900 ms` = ≥ 2 forced orders; hour / day counts of clusters (USDT perpetuals). **Definitions that DO NOT stand:** any notional sum / mean / percentile as forced volume; any notional statistic across 14.04.2026; «forced-volume share»; «cluster end» = the last print; END by size decay; BTC «≥ 3 in 60 s» as a cascade; `T` as a causal clock; distinguishing «one big liquidation» from «many small» by print size.

### 1.10 Consequences for TK-985 stage 1b (PS-1353 / PS-1354, arm 3)

- Pilot month 11.2025 is the old regime: the detection second on E is ≈ 1 s earlier than a forward rule gets; part (b) prints a second line «detection + 1 s» (the 5-s and 15-s horizons carry it).
- End anchor t₁ + 30 s: beside every end-anchored horizon print the share of anchors followed by a new print of the coin inside that horizon (11.2025: 35 % within 30 s, 51 % within 60 s; §1.6) — otherwise «after the end» is half «during».
- Notional clause of the cluster (95th percentile of non-zero minute notional, 7 days): fine inside 11.2025; never across 14.04.2026. Arm 3 on 2026: E5 / E8 liquidation reads are split at 14.04.2026 03:32 UTC (print size × 2, another order of the burst).
- Arm-3 liquidation rules after 14.04.2026: on T they look ahead by E − T (median 1.0 s, p99 1.0–14.6 s by month, max 20.8 s); the clock is E.

### 1.11 Weak points of this part

- Hour files on srv are not a random sample of months (pilot hours + hours around old trades + the partial vendor download): per-hour counts compare, month totals and top-day shares do not (the top-3-day share 0.22–0.51 is by construction, no reading until the full download).
- The mechanism of the 14.04.2026 change (§1.2) is inferred from 2 328 prints in 24 symbol-hours (06–11.2026).
- The marker type (`INSURANCE_FUND` rows, §1.4) and the share of «clusters of one order» are not established.
- The false-end table is for hours present on srv; q ≤ 120 s, W ≤ 60 s only.
- Cluster / false-end counts are USDT perpetuals; the filter is the compact file's, not the vendor's.

## 2. PENDING (next commits, one source per unit)

Book (L2 cadence by month, chain breaks, trade → book delay, staleness), tape (store scan, universe, delisted, storage), mark / index / open interest, spot (coverage, lead-lag, gap episodes), event counts per month, FORMAT per stage, vendor freshness for forward dates, the ONE table.
