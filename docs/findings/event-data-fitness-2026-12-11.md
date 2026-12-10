# Event-driven plan, stage 1: data and format fitness (TK-986) — 11.12.2026

Status: PART 1 of 2 (liquidations, written first because stage 1b waits for it). Parts «book», «tape», «mark / index», «open interest», «spot», «format», «counts», «vendor freshness» and the ONE final table follow in the next commit (marked `PENDING`). Card: `kb/task/TK-986.md`. Probes: `tools/p42/tk986/` (copies on srv `/data/tk986/code/`, outputs `/data/tk986/out/`).

A MEASUREMENT of data. No price outcome of any trade or rule is read. Owner 11.12: «нужно же не только чтоб событийные штуки подходили но и чтобы данные подходили под событийность верно? данные тоже надо проверять» · «данные и формат данных».

Labels: «measured» = a number computed by a probe in this task (file named); «inferred» = a reading of measured numbers; «not measured» = stated as a gap. Every verdict carries a 4-cell self-check (true+ / false+ / true− / false−, В-264).

## 1. Liquidations (CHD = CryptoHFTData Binance futures `liquidations`)

### 1.1 What one record is (measured)

- One print = one forced ORDER of one symbol: quantity, average price, side, `T` = ms of the LAST fill of that order. Not one fill, not one exchange event per fill. Matched prints against the raw `trades` rows: `T` − last fill = 0 ms.
- At most one print per symbol per 1000 ms: of 5 554 295 same-symbol gaps in 2 429 hours, **0 are < 1000 ms** (`liq_months.md`). Gaps at the throttle edge (1000–1100 ms): 7.0 % of all gaps; 36–39 % in the 10.10.2025 cascade hours (BTC / ETH / SOL / DOGE / ATOM); 11–12 % in Oct–Dec 2026 (the edge share rises with the market state, so the throttle is binding exactly in forced-flow bursts).
- Hence a print is an aggregate of one trailing 1-s window (the latest order of the window), not the stream of forced orders. Orders inside the same second other than the latest one are lost at the source (cannot be rebuilt from anything we store).

### 1.2 Clock (measured, `liq_hours.csv`, `lc_calm.json`)

| period | event time E − T (p50) | meaning |
|---|---|---|
| until 13.04.2026 | +2…+3 ms | E ≈ T: print is stamped at the order's last fill |
| from 14.04.2026 | **+1007 ms** (calm check 2026-09-15: 993–1009 ms) | E = the snapshot second that carries the latest order of the window; E is one second after T |

- The regime switch lies between hour files 2026-04-13 19 and 2026-04-14 07 (no hour file between them on srv; exact switch not pinned — gap in our data, not in the vendor's).
- Consequence: placing the print on our tape by `T` is exact in both regimes (T = the last fill's ms). A **causal** detector (what a live rule can know at the time) must use `E`, which is `T` + 1 s in all forward data (after 14.04.2026) — a rule of any reaction time < 1 s cannot use the print, and a backtest that places the print on `T` and acts at `T` has look-ahead of 1 s from 14.04.2026.
- Receive time − E: p50 0.12–0.13 s calm (p95 0.3–0.4 s); in the 10.10.2025 cascade p50 1.6–8.9 s, p95 26–32 s, max 84–106 s. Vendor hour files are bucketed by RECEIVE hour (late prints sit in the next hour's file). Per month (hour medians): receive lag p50 0.1 s in every month; p95 of hour p95 0.1–0.5 s outside the Oct–Nov 2025 stress (4.6 / 12.2 s).

### 1.3 How much of the forced flow a print shows (measured, `vis_cascade.json`, `vis_calm.json`)

Visible share r = print notional ÷ same-side tape notional of the trailing second (our tick store).

| sample | Σ print ÷ Σ same-side tape | median r | prints with r < 0.5 | prints with r ≥ 0.9 |
|---|---|---|---|---|
| cascade 10.10.2025 hour 21, BTC | 3.4 % | — | — | — |
| ETH / SOL / DOGE / ATOM | 5.0 / 14.7 / 9.6 / 12.8 % | — | — | — |
| calm: 80 random hours × 15 coins (seed 1), 76 679 prints | 2.7 % | 0.03 | 88 % | 5 % |
| cascade, prints ≥ 100 k$ (4.5 % of prints) | 49 % | — | — | — |

- INSURANCE_FUND marker rows of the raw `trades` (price 0, qty 0; timing only): 3 167 – 24 111 per coin in the 3 cascade hours against 512 – 1 555 prints. Marker-only seconds (a marker second with NO print in that second) = 3.7 / 5.0 / 14.4 / 14.9 / 19.9 % of forced seconds (BTC / ETH / SOL / DOGE / ATOM) = a lower bound of forced seconds the print stream misses entirely.
- Reading (inferred): the share of forced volume inside the print is bounded by r, but r includes the voluntary flow of the same second, so «forced volume ≤ r × tape» is a vacuous bound. **The size of the forced flow is not recoverable** from this source; only the timing and the count of prints are.

### 1.4 Clusters and what is left after detection (measured, `liq_clusters.md`, 2 485 hours on srv, 542 281 clusters)

Definition (one fixed, shared with stage 1b): ≥ 3 prints of one coin within 60 s (event clock E), runs joined by gaps ≤ 30 s; end anchor = last print + 30 s. Detection = the 3rd print.

- Market-wide 140–330 clusters per available hour (month means 134–327), 444–688 coins with ≥ 1 cluster per month; BTCUSDT 19–3 818 clusters per month in the available hours (3 818 = November 2025 with 540 hours present).
- First print → detection p50 11–13 s (the cluster needs 3 prints, ≥ 2 s because of the throttle). Detection → last print p25 / p50 / p75 = 0–1 / 6–10 / 23–32 s; **41–49 % of clusters have < 5 s left after the detection second**; ≥ 300 s long: 0.00 share in every month.
- Prints per cluster p50 4–5 (the cluster is mostly 3–5 prints: 3 prints = threshold; a «cluster size» axis has almost no range at p50).
- Top-3-day share of a month's clusters 0.22–0.51 (0.96 in the partial 2026-12): the month's count is dominated by a few days (an event study on this definition has few independent days per month).
- Hours present are NOT a random sample (pilot hours of earlier tasks + hours around old trades). Counts per hour are comparable; month totals are not. Both runs (`liq_months`: 2 429 h, `liq_clusters`: 2 485 h) are to be re-run after the two downloaders (`/data/liq-vendor`, `/data/tk985/s1b/liq`) finish.

### 1.5 Coverage and freshness (measured: `vendor_cov.py`, `vendor_fresh.py`, `fresh.csv`, `coverage.csv`)

- The vendor status API lists objects per hour (TK-931 `coverage.csv` 28.06.2025 05 → 06.12.2026 23 = 12 641 hours; later hours up to 10.12.2026 19 in `fresh.csv`, `vendor_cov.md`): liquidations have ≥ 1 object in 12 618 of them; **23 hours with 0 objects (2026-04-23 18 → 04-24 16: one vendor outage shared with mark price (24 h) and ticker)**; by the TK-931 «dead» rule (objects < 10 % of the same hour's trades objects) 49 dead hours in 24 runs, mostly single hours in May 2026 (a liquidation object exists only for a coin with ≥ 1 print, so a low count alone is not a gap). One object per symbol with ≥ 1 print (126–643 per hour); 0.26–2.8 MB per hour for all symbols, mean 0.88 MB over 18 sampled hours (`vendor_sizes.csv`) → ≈ 11 GB for all 12 641 hours (inferred). Orderbook objects are partial for a day around 2026-04-09 16 → 04-10 (229 of 569 symbols) and 2026-12-09 19 is a partial hour for all types (149–180 of ~825 objects).
- On srv at the first run: 2 429 hours (≈ 19 % of the vendor's). The rest is being fetched (unit `tk986-liqrest`, waits for the TK-985 downloader, stops at free disk < 25 GB; download ≈ 12.5 hours per minute).
- Vendor publication lag after the hour end p50 6–25 min (p100 ≤ 25 min); last complete hour at the probe (10.12.2026 21:24 UTC): liquidations 2026-12-10 18 (lag 2.4 h), other types 2026-12-10 19 (lag 1.4 h). «No data» vs «zero events»: the vendor writes an object only for a symbol with ≥ 1 print, so a symbol-hour without an object is «no print» and cannot be told from «not recorded» (not measured: the vendor gives no per-hour symbol manifest).
- Vendor open interest before 2026-10 is a back-fill written 2026-10-02 (not live); this is not about liquidations but matters for stage 1 «open interest» (PENDING part).

### 1.6 Ground truth: the cascade of 10.10.2025 (measured, `cascade_common.md`)

First second of «price fall ≥ 100 bps / 60 s» (our tape = 0 reference), per coin BTC / ETH / SOL / DOGE / ATOM:

| source | offset vs our tape (s) |
|---|---|
| our tick store (data.binance.vision aggTrades) | 0 |
| vendor aggTrades | −4 / 0 / 0 / 0 / 0 (vendor has holes — see below) |
| mark price (vendor, 1 Hz, E clock) | +4 / +19 / +105 / +2 / +2 |
| index price (vendor, 1 Hz) | +6 / +19 / +105 / +4 / +2 |
| liquidation cluster rule (≥ 3 prints / 60 s) | −362 / −340 / −254 / −243 / −94 |
| INSURANCE_FUND markers (≥ 3 rows / 60 s) | −5 / +1 / +115 / +118 / +118 |
| L2 row-rate rule (≥ 10 × baseline rows / 60 s) | did not fire (rows per message grow, message rate capped at ≤ 20 / s) |

- The liquidation cluster fired 1.5–6 min BEFORE the price rule (a different quantity: forced selling began long before the −100 bps move; not a lag). Event clock vs receive clock: +1 s.
- Vendor aggTrades holes in the cascade: aggregate ids missing 21:00–21:30: BTC 567 897 of 949 645 (60 %), ETH 721 655 of 1 271 765, SOL 54 095 of 423 542, DOGE 26 700 of 418 104, ATOM 9 397 of 41 037; calm days 0–0.25 %. **Our tick store (data.binance.vision) is complete there; the vendor tape must NOT be used as the tape.**
- Vendor L2 in the cascade hour (BTC hour 21): 260 chain breaks, max gap 22.9 s; calm hour 2025-11-05 14: 0 breaks.

### 1.7 Verdicts for liquidation events (inferred from 1.1–1.6; what follows from the numbers)

| item | verdict | numbers | 4-cell self-check |
|---|---|---|---|
| count of prints per coin per window; cluster START by ≥ 3 prints | **fit with a stated bound** | timing ±1 ms on `T`; causal detection at `E` = `T` + 1.007 s from 14.04.2026 (+ receive lag p50 0.12 s calm, p95 26–32 s in a cascade hour); 11–13 s from first print to detection | true+: cluster fired before price in all 5 cascade coins. false+: a cluster is 3 prints in 60 s — may be a single large position (3 prints = 3 seconds of one order's partial fills), not 3 participants; prints per cluster p50 4–5 (not measured: share of clusters made by one order). true−/false−: marker-only seconds (3.7–19.9 % of forced seconds) are forced seconds the rule cannot see → the start is late for them (false−) |
| cluster END | **do not fit** (as an observable event) / fit only as a post-hoc label | end = last print + 30 s: known 30 s after, so a rule reads it at the earliest at end; detection → last print p50 6–10 s, 41–49 % of clusters have < 5 s left | false−: other vendor field — no; other source — INSURANCE_FUND markers (timing only, lag +5…+118 s vs price); coarser definition — «no print for 60 s» is fit at ≥ 60 s resolution, a reaction scale of 5–60 s is below it |
| forced volume / notional threshold / size decay as an end | **do not fit** | Σ print ÷ Σ tape 2.7 % calm, 3.4–14.7 % cascade; 88 % of calm prints have r < 0.5 | false−: other source — signed tape imbalance of the same second is NOT forced-specific; the whole-book data (L2) shows the depth consumed but not who; no vendor field carries the forced quantity of the dropped fills. Coarser definition that stands: count of prints (not size) |
| BTC cluster start / end (coin = BTCUSDT) | same as coin; BTC: Σ print ÷ Σ tape only 3.4 % in the cascade (lowest of five) → size even less recoverable | cluster fired 362 s before the −100 bps price rule on BTC | false+: BTC forced prints are huge and the 1-s throttle hides most of them (3.4 %) — the cluster of BTC means «at least 3 seconds with a forced order», not «a flush» |

Definitions that STAND (liquidation part): count of prints per coin per second / minute; cluster start by ≥ 3 prints (tape placement by `T`, causal detection by `E` = +1 s after 14.04.2026); an hour / day count of clusters. Definitions that DO NOT stand: any threshold on print notional or on «forced volume»; «share of forced volume»; cluster END below ~1–2 s resolution or by size decay (the throttle makes the last-print time one-second-quantised and the 30 s quiet rule is look-ahead for trading); distinguishing «one big liquidation» from «many small» by print size.

### 1.8 Weak points of this part

- The visible-share bound is vacuous by construction (r includes voluntary flow); the marker-only bound covers only fills that hit the insurance fund.
- The clock regime of prints is read from hour-file medians (E − T); the exact switch moment between 13.04 19:xx and 14.04 07:xx is not pinned (no hour file there on srv).
- Cluster counts are for the hours on srv, not a random sample of months; the ≥ 3 / 60 s / 30 s parameters are one fixed definition, not tuned.
- «Cluster of one order» (share of clusters whose ≥ 3 prints are partial fills of one order) is not measured: the prints carry no order id.

## 2. PENDING (next commit)

Book (L2 cadence 51 vs 100 ms by month, chain breaks, trade → book delay, staleness), tape (store scan, coverage, budget), mark / index, open interest, spot, event counts per month, FORMAT per stage, vendor freshness for forward dates, the ONE table.
