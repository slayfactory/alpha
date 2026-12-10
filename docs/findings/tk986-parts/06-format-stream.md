## 2.2 FORMAT per stage and ONE ordered event stream per coin (cross-source) — TK-986 part 06

A MEASUREMENT of data; no price outcome of any trade or rule is read. Owner 11.12: «данные и формат данных». Labels: **measured** = a number of a probe (file named), **inferred** = a reading of measured numbers, **not measured** = a stated gap. Numbers of the per-source parts (§1, `02-book-l2.md`, `03-mark-oi-spot.md`, `04-tape-counts.md`, `05-ground-truth-fresh.md`) are cited, not recomputed. ONE new probe in this unit: `tools/p42/tk986/fmt_stream.py` (srv unit `tk986-fmtstream`, 1 core, Nice 10, MemoryMax 8G, one process per case, finished in < 2 min; log `/data/tk986/out/fmt_stream.log`, output `/data/tk986/out/fmt_stream.json`): vendor raw `trades` + `orderbook` messages + compact liquidation prints of ONE symbol-hour on the exchange-ms clock, counting same-ms ties across sources and trade / book inversions. Four hours (the 12th, 14:00 UTC, hours already on srv): BTC 2025-07-12 (book window 100 ms, old print regime), BTC 2025-12-12 (50 ms, old), BTC 2026-05-12 (25 ms, new print regime), ATOM 2026-05-12 (25 ms, new). Calm hours; the cascade hour was not probed again (its holes are measured in §1.7 / `02-book-l2.md`).

Ordering is the question of this section, so every verdict carries the 4-cell wording: **true+** = the stream puts the record where and when the exchange says; **false+** = called fit, but a rule acts on a wrong order or time; **true− / false−** = what is called «cannot be ordered» plus the untested variants.

### 2.2.1 What one record is, per source (measured / cited)

| source | one record = | own stamp and id | resolution of the record | order inside one ms |
|---|---|---|---|---|
| **tape** (our `.tk` v2 = data.binance.vision aggTrades) | an **aggregate**: fills of ONE taker side at ONE price within ≈ 100 ms | exchange ms, stamped at the FIRST fill of the bucket (last fill up to 100 ms later: inferred from print deltas, 98.6–100 % of prints have a same-side row ≤ 100 ms before T, §1.4); aggregate id exists in the zip, **not in `.tk`** | 1 ms; 54.1 % of rows share their ms with another row (month 44.9–65.6 %, `04`) | file order = aggregate id order, stable; id not kept, so the order cannot be audited afterwards |
| **raw trades** (vendor `trades`, not in our store) | ONE fill | `trade_time` T (engine ms), `event_time` E_t (stream emit), `trade_id`, `is_buyer_maker`, `order_type` (MARKET / INSURANCE_FUND / NA) | 1 ms; **76–90 % of rows share their ms** in the 4 probe hours (raw has more ties than the tape because nothing is aggregated) | **total order by `trade_id`**: T never decreases along trade_id (0 of 593 483 adjacent pairs in 4 hours); no trade_id hole in the 4 hours; E_t − T p50 0, p99 1–6, max 14 ms |
| **book** (vendor `orderbook`, not in our store except TK-955 windows) | one row per (message, level); a **message** = rows with equal `u` (a batch of engine updates; u − U p50 1 497–8 510 on BTC) | E_b (emit), TX (last engine transaction of the batch, TX ≤ E_b in 100 %), U / u / pu chain; one stamp per MESSAGE, none per level change | window 100 / 50 / 25 ms by era (`02` §2.1.2) | messages are strictly ordered: E_b and TX never decrease along u in 4 of 4 hours; **no two messages share a TX ms or an E_b ms** (BTC; ATOM 0.04 % share a TX ms); inside a message no order |
| **liquidation prints** (vendor `liquidations`; our compact file keeps USDT symbols) | ONE forced ORDER (the latest of a 1-s window; ≤ 1 per symbol per 1 000 ms) | T = last fill of the order, E (emit), side, qty, avg price; **no id** | 1 print per symbol-second at most | no same-symbol prints inside one ms by construction; against raw rows a print shares its T ms with p50 1, p95 2–28, max 127 raw rows (4 hours) |
| **mark / index** (vendor `mark_price`) | one value per symbol per second (a **state**, not an event) | E on a 1000 ± 10 ms grid, receive ns | 1 s; no finer series exists anywhere (the public 1-m kline equals the 1-Hz series) | one row per E |
| **open interest** (vendor `open_interest`, public `metrics`) | one 5-min snapshot (a state) | stamp = snapshot time (= public `create_time`, 36 of 36 bars), receive ns | 5 min | one bar per stamp |
| **spot tape** (our `.tk` v2, TK-907) | an aggregate, as the perpetual's | exchange time floored from µs to ms; spot aggregate id not kept | 1 ms | file order, as the perpetual's |

Probe numbers behind the raw-trade and book rows (measured, `fmt_stream.json`):

| item | BTC 2025-07-12 14 | BTC 2025-12-12 14 | BTC 2026-05-12 14 | ATOM 2026-05-12 14 |
|---|---|---|---|---|
| raw trade rows / distinct ms | 73 764 / 23 535 | 258 859 / 53 725 | 250 690 / 51 937 | 10 170 / 2 892 |
| rows sharing their ms with another raw row | 76.3 % | 90.2 % | 87.5 % | 84.7 % |
| rows per ms group p50 / p95 / p99 / max | 1 / 11 / 36 / 330 | 2 / 16 / 54 / 392 | 1 / 18 / 55 / 334 | 1 / 13 / 22 / 101 |
| ms groups holding BOTH taker sides | 0.5 % | 0.9 % | 1.1 % | 0.14 % |
| T decreasing along trade_id · trade_id holes in the hour | 0 · 0 | 0 · 0 | 0 · 0 | 0 · 0 |
| E_t − T p50 / p99 / max (ms) | 0 / 6 / 14 | 0 / 1 / 2 | 0 / 1 / 3 | 0 / 1 / 1 |
| book messages · TX or E_b decreasing along u | 35 191 · 0 | 68 863 · 0 | 135 358 · 0 | 66 703 · 0 |
| messages sharing a TX ms with another | 0 | 0 | 0 | 0.04 % |
| E_b − TX p50 / p95 / max (ms) | 1 / 8 / 100 | 1 / 3 / 36 | 1 / 4 / 6 | **17 / 27 / 28** |

Reading (inferred): inside ONE source the order is exact and deterministic in the vendor files (raw: trade_id; book: u). 99 % of ms groups are one-sided (both sides in 0.1–1.1 %), so a tie inside a ms is almost always a same-side sweep, not a buy-sell race. Our store keeps the row order but drops the id that proves it.

### 2.2.2 The chain exchange raw → vendor → our store → working table, and what is lost at each step

| source | exchange raw | vendor / public file | our store | working table |
|---|---|---|---|---|
| tape | engine fills → aggTrades (agg id, price, qty, first / last trade id, ms of the first fill, taker side) | data.binance.vision daily zip, CSV, 7 columns, D − 1 (7.6–7.7 h after the day end); complete (0 of 22.1 M ids missing on 06.12, TK-952; the CHD vendor aggTrades lose 60 % of BTC ids 21:00–21:30 on 10.10.2025) | `.tk` v2: price ×1e8 exact, ms offset (u32) + taker bit, qty exact; **drops agg id and first / last trade id**; 2.91 B per row, 28.55 G rows, 83.0 GB | `ev_tape` 1-s bars (OHLC, signed notional, count): drops order inside the second; `ev_counts` minute / 30-s arrays: drops everything inside the minute |
| raw trades | the fills themselves | CHD `trades` per symbol-hour by RECEIVE hour (receive ns); 119 MB an hour for all symbols; holes in stress (BTC 15 / 55 / 20 % of ids, hours 20 / 21 / 22 of 10.10.2025; calm 0 – 0.25 %, 0 in the 4 probe hours) | **none** (transient probe copies only) | none; matched ad hoc to prints and to book decreases |
| book | diff depth stream: U, u, pu, E, TX, (price, qty) per changed level | CHD `orderbook`: 13 columns, one row per (message, level), by receive hour, 1.17 GB an hour for all symbols (14.8 TB for 12 641 h); `order_count` null in 36 of 36 files | **none in the tick store**; TK-955 compact windows (±1.5 % of the mid, 2.2 MB per coin-hour): **drops TX, U / u / pu (chain → reset row), receive, message boundaries, snapshot identity, levels beyond ±1.5 %** | replay at E (`book_at`) or a per-event extractor |
| liquidations | `!forceOrder@arr`: the latest order of each 1-s window (trailing snapshot from 14.04.2026 03:32 UTC); the other orders of the second never leave the exchange | CHD `liquidations`, one object per symbol-hour by receive hour; 0.88 MB an hour for all symbols (≈ 11 GB for 12 641 h); **no print id → a vendor loss is undetectable** | compact hour file (`/data/tk931/liq/all`, `/data/liq-vendor/all`): `sym, side, trade_time, event_time, recv_ms, qty, avg_px, notional, status`, **USDT symbols only** (USDC-margined and dated contracts dropped) | cluster tables (`liq_fix_*`): sliding / chain definitions; drops nothing more, but no join to fills exists except by (T, side) |
| mark / index | markPrice@1s | CHD `mark_price` per symbol-hour (8 columns), 50 MB an hour for all symbols; stream gaps in stress (9 814 of 10 800 s, longest 113 s, all coins at once); 24 zero hours (04.2026 outage); public 1-m klines D − 1 are complete | **none** | built per case from the vendor hour or the 1-m kline (kline high / low / open / close = the 1-Hz series, 0.0 bps at p100) |
| open interest | REST history 5 m | CHD `open_interest` (5 columns; hours before 2026-10 are a back-fill written 2026-10-02); delivered p50 346–388 s after the stamp; public `metrics` = same series, D − 1 | **none** as a table (TK-894 zips for K5N days only) | built per case |
| spot | spot aggTrades daily zip (µs from 2025-01-01) | data.binance.vision, D − 1 (2.4–3.1 h after the day end); CHD `binance_spot` has trades / orderbook / ticker only | `.tk` v2: **µs floored to ms, agg id dropped**; 6.318 G rows, 19.74 GB for c539 pairs | two stores read by one decoder, 1-s grid built on the fly; no merged table |

Lost-at-each-step matrix for the six items of the question (K = kept, L = lost, – = does not exist; step = vendor / public file → our store):

| item | tape | raw trades | book | liquidations | mark | OI | spot |
|---|---|---|---|---|---|---|---|
| order inside a ms | K (agg id order) → K as row order, id L | K (trade_id) → not stored | K between messages (u), none inside a message → TK-955: row order only | n/a (≤ 1 per symbol-second) | n/a | n/a | K → K as row order |
| order ACROSS sources | none in any file; only the exchange ms (stamp up to 100 ms before the last fill) | T and E_t within 1–2 ms | TX vs trade T: ≤ 5 ms stamping difference (`02`) | T exact on raw fills, E regime (2.2.4) | E grid, lags the tape +2 s | stamp = snapshot, +6 min | µs floored to ms |
| aggressor side | K → K (bit) | K (`is_buyer_maker`) | **not in the book** (a decrease does not say who) | K (SELL = long liquidated) | – | – | K |
| update-id / aggregate-id continuity | agg id in the zip → **L in `.tk`** (row-level completeness unauditable; coin-day completeness = S3 listing, 99.984 % of the c539 span) | `trade_id` continuous (0 holes in 4 hours) | `pu = previous u`: breaks = holes (BTC 14 / 1 / 1 in 36 hours, 260 in the cascade hour) → TK-955: reset row | – (no id: loss undetectable) | – | – | agg id L |
| first / last trade id | zip → **L in `.tk`** | – (it is the fill) | – | – (no join to the fills of a print except by (T, side)) | – | – | L |
| order id / owner | never exists | `order_type` only | `order_count` null (36 of 36) | none | – | – | never exists |

### 2.2.3 ONE ordered stream per coin: clock, ranks, tie rule

**Common clock = exchange milliseconds** (int64 ms since the epoch; `.tk` gives the UTC-day base + u32 offset). No collector clock enters: the tape, the spot tape, raw trades, TX, T of prints are engine ms; `received_time` is the vendor collector's and is used only for `t_known`.

Every record carries **two** times, and a stream is sorted by one of them depending on the question:

| member | `t_event` (where it happened; research placement) | `t_known` − `t_event` (when a rule could hold it; measured) | id (third key) |
|---|---|---|---|
| tape row | stamp (first fill) | ≥ 0 – 100 ms (the aggregate is closed at its last fill: inferred); live collector lag p50 115–229 ms, p99 0.3 – 98 s (TK-952, not in the store) | row index in the file (agg id order) |
| raw fill (vendor, event windows only) | T | E_t − T ≤ 1 ms at p99 (BTC); receive − E p50 0.12–0.14 s calm | `trade_id` |
| book message | TX | E_b − TX p50 1 ms BTC, 17 (p95 27, max 28) ms ATOM; receive − E p50 0.12–0.14 s calm, 0.26–0.46 s cascade (p95 6–7 s) | `u` |
| liquidation print | T | **E − T**: old regime p50 3 ms; new regime (from 14.04.2026 03:32 UTC) p50 1 004–1 010 ms, 8–16 % < 900 ms, 0.2–15 % > 1 100 ms, max 20.8 s; receive − E p50 0.12–0.14 s calm, cascade p95 26–32 s | none (T, side, qty) |
| spot row | T | no receive clock in the store | row index |
| mark (state track) | E | the VALUE trails the tape by 2 s (peak lag +2 s in 9 of 9 cases); receive − E p50 0.19–0.40 s, cascade p95 18.8 s | – |
| OI (state track) | stamp (snapshot) | + 346–388 s p50 (66–677 s) | – |

**Rule: a research view sorts by `t_event`; a rule is fed in `t_known` order.** A `t_event` stream used for a rule is look-ahead by the column above (a print in the new regime is ≈ 1.0 s ahead of what a rule can hold, median 69 raw BTC trades in the 2026-05-12 hour).

**Tie rule: sort key (`t`, source rank, id).** Ranks: 0 trade (tape row OR raw fill, never both inside one window), 1 book message, 2 liquidation print, 3 spot row; mark and OI are state tracks read by an as-of lookup, not stream members. Why this order (measured): (a) book after trade: the book message that carries a trade's effect has E_b ≥ T + 1 ms in 100 % of the matched ATOM pairs (31 % of them tie with TX = T) and E_b ≤ T in ≤ 1.1 % of the unique BTC matches (2.2.5); (b) print after the raw rows of its ms: the print is the summary of the LAST fill of an order (raw same-side row at T for 100 % of the probe prints); (c) spot after the perpetual: spot–perp lead-lag peaks at 0 at both grids, the +10 ms bin of BTC is higher than the −10 ms bin on 4 of 4 days, i.e. the perpetual may lead by a few ms (inferred, inside one bin). The rank rule only decides ties; it carries no causality (2.2.4).

Two construction rules that follow from the formats: vendor hour files are bucketed by RECEIVE hour, so an event-time window needs files H and H + 1 (the last ≈ 0.12 s of E-time of hour H sits in H + 1; prints late by up to 26–32 s in a cascade), and the windows are cut after sorting; the book `u` chain stays in the stream as the id so a chain break is visible as «no data», not as «no change».

### 2.2.4 Measured ordering error per source pair

| pair | measured error (what the number is) | certain only if the two records are further apart than | source |
|---|---|---|---|
| raw fill ↔ raw fill | none: (T, trade_id) is a total order, 0 inversions in 593 483 adjacent pairs, 4 hours | 0 | `fmt_stream.json` |
| book msg ↔ book msg | none: TX and E_b non-decreasing along u in 4 of 4 hours | 0 | `fmt_stream.json` |
| raw fill → its book effect | TX − T unique match p5 / p50 / p95: 6 / 62 / 220 ms (100-ms window), 2 / 27 / 50 (50), 1 / 15 / 25 (25), ATOM 0 / 4 / 24; E_b − T p50 64 / 28 / 16 / 27 | one window: 100 / 50 / 25 ms (p95) | 2.2.5; `02` §2.1.2 |
| tape row ↔ raw fill (same engine clock) | stamp is 0–100 ms before the last fill of the aggregate | 100 ms | `04` §2.4.1 (inferred) |
| tape row ↔ book msg | the two above stack: ≤ 100 ms + 14–29 ms p50 / 51 p95 (50-ms era), 15 / 26 (25-ms era) | ≈ 130 ms (p50) … ≈ 700 ms (p99 calm); **in a cascade hour the book is a broken replay** (62–96 % phantom bids, 131 chain gaps) | `04`, `02` §2.1.3 |
| liquidation print ↔ raw fill | T = last fill, 0 ms on raw trades (calm hours 100 %; fills of a print in one ms 93–95 %); cascade: not checkable for 43 / 42 % of BTC / ETH prints (no raw row at T: vendor lost 52–55 % of ids in hour 21) | 0 on raw in calm, unknown in a cascade | §1.1, §1.4 |
| liquidation print ↔ tape row | same-side row at T for 58–67 % (cascade) / 82–88 % (calm); within 100 ms before T for 98.6–100 %; the right 1-s bar ≥ 99 % | 100 ms (1 s for the bar) | §1.4, `04` |
| print E ↔ anything (the causal clock) | new regime: E − T p50 1 004–1 010 ms; probe BTC 2026-05-12 (74 prints): p5 / p50 / p95 472 / 1 009 / 1 038, 13.5 % < 900 ms; ATOM (13 prints) p50 1 008; **raw BTC trades strictly between T and E: p5 / p50 / p95 / max 5 / 69 / 380 / 979 (same side 3 / 32 / 286 / 846), ATOM p50 16**; old regime: 0 trades at p50 (p95 2) | ≈ 1.0 s in forward data (p99 1–10 s) | `fmt_stream.json`, §1.2 |
| mark ↔ tape | mark trails the tape +2 s (9 of 9 cases); cascade first −100 bps second +2 … +105 s | ≈ 3 s | `03` §2.3.1 |
| OI ↔ anything | stamp = snapshot time; known p50 346–388 s later | ≈ 5 min + 11 min | `03` |
| spot ↔ perpetual tape | lead-lag peak 0 ms in 16 of 16 coin-days (100-ms grid), 4 of 4 BTC days at 10 ms; spot stamp convention (first fill of a ≤ 100-ms bucket?) not measured | 100 ms (BTC ≈ 10 ms) | `03` §2.3.1 |

### 2.2.5 The probe: ties across sources and trade / book inversions (measured, `fmt_stream.json`)

**Same-ms ties across sources** (share of events whose ms holds an event of the other source; «base» = the share expected if the two were independent = distinct ms with the other source ÷ ms in the hour):

| item | BTC 2025-07-12 (100 ms) | BTC 2025-12-12 (50 ms) | BTC 2026-05-12 (25 ms) | ATOM 2026-05-12 (25 ms) |
|---|---|---|---|---|
| random ms holds a book TX (base) | 0.98 % | 1.91 % | 3.76 % | 1.85 % |
| **trade ms holding a book TX** | 1.14 % | 2.05 % | 4.25 % | **14.32 %** |
| trade ms holding a book E_b | 0.96 % | 1.92 % | 3.70 % | 2.11 % |
| trade ROWS in a ms holding a book TX | 0.79 % | 1.88 % | 3.75 % | 6.82 % |
| random ms holds a raw trade (base) | 0.65 % | 1.49 % | 1.44 % | 0.08 % |
| book msgs whose TX ms holds a trade | 0.76 % | 1.60 % | 1.63 % | **0.62 %** |
| prints in the window (n) | 15 | 56 | 74 | 13 |
| print T ms holds a same-side raw row | 100 % | 100 % | 100 % | 100 % |
| print T ms also holds an opposite-side raw row | 13 % (2 of 15) | 1.8 % | 1.4 % | 0 % |
| print T ms holds a book TX / E_b | 0 / 0 % | 1.8 / 3.6 % | 4.1 / 8.1 % | 0 / 15 % (2 of 13) |
| raw rows in the print's T ms p50 / p95 / max | 1 / 12 / 12 | 1 / 2 / 127 | 1 / 25 / 92 | 3 / 28 / 62 |
| print E ms holds any raw row | 0 % | 5.4 % | 0 % | 0 % |
| E − T of the prints p50 / share < 900 ms | 3 ms / 100 % | 3 ms / 100 % | **1 009 ms / 13.5 %** | **1 008 ms / 0 %** |

Reading (inferred): for BTC a trade and a book message share a ms at the independence rate (2–4 % of trade ms; the excess over the base is 0.2–0.5 percentage points) because TX is the last transaction of a 25 / 50 / 100-ms batch with a phase unrelated to the trade. For the sparse coin the coupling is strong (14.3 % of trade ms hold a book TX against a base of 1.9 %, ×7.7; 0.62 % of book TX ms hold a trade against a base of 0.08 %, ×7.8): in a quiet batch TX is the trade's own time. The print shares its ms with up to 127 raw rows (p95 2–28), so the rank rule «print after the trades of its ms» places it after all of them, and a sort by E puts it after the fills of the next second in the new regime.

**Trade → book inversions** (isolated MARKET trade → the first level decrease of equal quantity at its (side, price) with TX in [T − 100, T + 1 500] ms; **the lower edge is −100 ms, `book_audit.delay` stopped at −5 ms and its p0 = −5 was the search limit**; «unique» = exactly one equal-quantity decrease in the window; «placebo» = share of sampled trades with an equal-quantity decrease in [T − 400, T − 100), a window in which no decrease can be the trade's effect):

| item | BTC 2025-07-12 | BTC 2025-12-12 | BTC 2026-05-12 | ATOM 2026-05-12 |
|---|---|---|---|---|
| sampled · matched first / unique | 15 443 · 11 020 / 10 190 | 20 000 · 16 572 / 15 709 | 20 000 · 16 716 / 14 736 | 1 196 · 924 / 920 |
| TX − T unique p5 / p50 / p95 (ms) | 6 / 62 / 220 | 2 / 27 / 50 | 1 / 15 / 25 | 0 / 4 / 24 |
| E_b − T unique p50 · E_b − E_t p50 | 64 · 63 | 28 · 28 | 16 · 15 | 27 · 26 |
| **TX == T** (same-ms tie, trade first is right) | 0.58 % | 1.11 % | 2.33 % | **31.2 %** |
| **TX < T**, unique match (of matched) | 0.49 % | 0.57 % | 1.13 % | 0 % |
| of them in [−5, 0) ms (trades) | 3 (0.03 %) | 1 (0.01 %) | 13 (0.09 %) | 0 |
| **E_b ≤ T**, unique | 0.49 % | 0.59 % | 1.13 % | 0 % |
| TX < T, first match | 2.1 % | 3.3 % | 7.7 % | 0 % |
| placebo (false-match floor over 300 ms) | 3.6 % | 3.4 % | 7.3 % | 0.08 % |

Reading (inferred): (1) **the book effect of a trade is not stamped before the trade by more than a few ms**: matches at TX < T − 5 ms (0.46 / 0.57 / 1.05 % of unique matches) sit at the false-match floor — the placebo window finds an equal-quantity decrease for 3.4–7.3 % of trades per 300 ms, which scales to 0.5–1.1 % per 95 ms; the only window where a real stamping difference could live, [−5, 0) ms (`02`: the two streams are stamped by different processes within ≈ 5 ms), holds 0.01–0.09 % of unique matches. So with the tie rule «trade before book» the pair is in the right order for ≥ 98.9 % of BTC matches (unique) and for 100 % of the ATOM matches; the inversion rate beyond −5 ms is not separable from false matches (**not measured** below that floor). (2) TX == T is 0.6–2.3 % of BTC pairs and 31 % of the sparse coin's: the tie rule decides a third of a thin coin's trade → book pairs and is right in all of them (E_b ≥ T + 1 ms for 100 % of matched ATOM pairs). (3) The trade stream's E_t and T are the same clock (E_t − T p99 1–6 ms), so a sort by E_t or T gives the same trade order; for the book, TX vs E_b differ by 1 ms p50 on BTC and by 17 ms p50 (up to 28) on ATOM — the book is sorted by TX for placement and by E_b for what a rule can hold. (4) The delay percentiles repeat `02` (p50 27 / 15 / 62 ms) with the wider lower edge, so the lower tail of `02` was not hiding inversions.

### 2.2.6 Which event types can be ordered at which resolution, and which cannot

| resolution of the order | pairs that reach it | events that live there | cannot |
|---|---|---|---|
| **exact (ids)** | fill ↔ fill (trade_id); message ↔ message (u); tape row ↔ tape row (file order, id gone) | tape-only events: stop-hunt spike, failed break, sweep (same-ms rows) | – |
| **≤ one book window (25 / 50 / 100 ms), calm hours** | raw fill → book effect (needs vendor raw trades, not our tape) | sweep on a thin book, absorption with a resting bid, book side of a stop-hunt / failed break | the same on our tape (stamp up to 100 ms before the last fill); any cascade hour (ids lost 15–55 %, 260 chain breaks, 62–96 % phantom bids) |
| **± 100 ms** | tape ↔ print (placement), tape ↔ spot (BTC ≈ 10 ms), tape ↔ book (stacked, certain only above ≈ 130 ms p50 … 700 ms p99) | liquidation placement on the tape, spot–perpetual gap on the tape clock | the ORDER of a tape row, a print, a spot row and a book change that fall inside 100 ms of each other: a sorted stream puts them in rank order, but the order carries no information |
| **≈ 1 s** | print E vs anything (new regime), vendor mark grid | liquidation cluster start / end on the CAUSAL clock; forward-data detection | a rule that needs the print before the next second's trades |
| **≈ 3 s** | mark vs tape | mark as confirmation only | mark as a wick / break detector (2 s lag, 1-s grid) |
| **≈ 5 min + 6–11 min** | OI vs anything | OI as a slow state | OI as a timer (§2.3) |

Cannot be ordered at all (each with its attack): (a) **the other orders of a liquidation second** (no id, throttle; attack: raw rows at E − 1 007 ms show the window's FIRST order for 90.6 % of prints with E − T < 900 ms (§1.3), but not the orders between the first and the printed one); (b) **a stop order vs the level it sits at** (not in any feed; attack: print T as the time proxy — untested for stops); (c) **a bid placed and pulled inside one window** (net zero in the message; `02`); (d) **order inside a message** (no stamp per level change); (e) **cascade hours for raw fill ↔ book** (attack: public `bookDepth` 30-s bands re-anchor — untested for the cascade, `02`); (f) **sub-ms order across sources** (the floor is 1 ms; spot µs floored).

### 2.2.7 Budget: storage and compute of the stream for 539 coins × 17 months (inferred from the sizes of the parts unless marked)

Disk now (measured `df`, srv 11.12 22:14 UTC): srv `/` 394 G, 338 G used, **41 G free (floor 20 → usable ≈ 21 GB)**; Storage Box `/box` 1.0 T, 190 G used, **835 G free** (mount seen by `df`, nothing listed or written; `.tk` must not live there, §2.4.5). c539 coin-days 28.06.2025 – 13.11.2026 = 244 698.

| member | full size for c539 × 17 months | already on disk | new bytes | decision |
|---|---|---|---|---|
| tape | 27.42 G rows, 79.2 GB (2.91 B / row; 112 k rows per coin-day) | yes (`.tk`) | 0 | **read-through** |
| spot (377 pairs, c539 part) | 6.318 G rows, 19.74 GB (3.12 B / row); the 377 perpetuals with a pair 52.4 + 19.7 = 72 GB | yes | 0 | **read-through** |
| liquidation prints | vendor ≈ 11 GB for 12 641 h (0.88 MB an hour); compact ≈ 0.6 GB; ≈ 29 M prints for all USDT perpetuals (2 287 an hour × 12 641 h) | partly (hour files of two dirs on srv; `tk986-liqrest` not touched by this unit) | ≈ 0.6 GB compact | **materialise** (compact table with T, E, regime flag, receive, side, qty, price) |
| open interest | 70.5 M coin-5-min rows (244 698 × 288); vendor ≈ 12 GB, public `metrics` ≈ 3 GB zips | no | ≈ 0.6–1.1 GB (8–16 B a row) | **materialise** as a state table with `known_at` |
| mark / index | 1 Hz: ≈ 19.7 G coin-seconds, vendor 50 MB an hour for all symbols (≈ 580 GB for 12.6 k h), compact ≈ 20–40 GB at 1–2 B a row (not measured); 1 m: 352 M coin-minutes, public zips ≈ 8 GB a kind, table ≈ 1.4 GB a kind at 4 B | no | ≈ 1.4 GB per kind (1-m) | **materialise 1-m**; **1 Hz only in event windows** (BTC 102 KB, ATOM 81 KB per symbol-hour) |
| L2 book | messages alone ≥ 1.3 × 10^11 (ATOM-like floor ≥ 22 449 messages an hour × 24 × 244 698 coin-days; BTC 19–38 a second) ≈ ≥ 0.5 TB at 4 B a header; vendor 14.8 TB; compact 4.1–12.9 TB | TK-955: 3 842 coin-hours | 0 | **event windows / per-event features only** |
| event index + per-event features | 2.1–3.7 M wick windows, 8.7–13.5 k break starts a day, … ≈ 100 B a row | no | ≈ 0.2–0.4 GB | **materialise** |

- **A materialised merged copy of tape + spot** would be ≥ 99 GB (79.2 + 19.7) plus the rank / `t_known` columns: it does not fit the 21 GB usable on srv; on the Storage Box it fits (835 G free) but `.tk` stores must not live there and the copy buys nothing the read-through does not give. **Not built.** Total NEW bytes of the recommended set ≈ 3–4 GB (prints 0.6, OI ≈ 1, mark 1-m ≈ 1.4 per kind, event index ≈ 0.3).
- **Compute** (the merge itself was not run). Event kernel on `.tk` costs 0.03–0.06 core-s per coin-day (`04`) = 1.9–3.7 M rows / s / core; a full read-through pass of tape + spot + prints = 33.8 G rows ≈ **2.5–5.0 core-hours, ≈ 5–10 core-hours with a k-way merge at twice that cost (inferred)**: a night on one core, `systemd-run`, ≤ 1–2 cores while srv is at load 8–10. L2 is the expensive side: TK-955 pace 23.7 coin-hours a minute on 4 cores ⇒ all 5.87 M c539 coin-hours = **172 days** (not feasible); 54 000 event windows with a 60-min warm-up ≈ 63 000 coin-hours ≈ 44 h on 4 cores, ≈ 120 GB of vendor files downloaded transiently (1.9 MB a coin-hour mean; BTC 29 MB) and deleted per batch (srv has 21 GB usable); 21 GB of stored windows = ≈ 57 000 windows at 0.37 MB, 835 GB = 2.2 M windows — the 2.1–3.7 M wick windows of the frequent definition do not fit even on the Box.
- **Recommendation (explicit).**
  1. **Read-through, never materialised:** tape ⊕ spot ⊕ prints, k-way merge on (`t`, rank, id), two views (`t_event` for research, `t_known` for rules), as-of lookups into the OI and mark tables.
  2. **Materialised (small):** the compact print table (with T, E, `E − T` regime flag, receive), the OI table with `known_at`, the 1-m mark / index tables, the event index with per-event features.
  3. **Event windows only (vendor raw trades + book messages + prints + mark 1 Hz, rare events):** liquidation clusters and TK-955-like set (2 015 setups); frequent events (wicks 4–7 k a day, sweeps 27–187 k a day, absorption windows 135–212 k a day) get a one-pass extractor that writes ≈ 100 B a row instead of a window.
  4. **Not stored at all:** L2 outside windows, mark 1 Hz outside windows, vendor raw trades outside windows.
  5. For forward dates (stage 7) the same members are rebuilt from the vendor hour files + D − 1 public files (lag 8–108 min vendor, 7.6–31.7 h public tape, `05`); our collector is not needed to FIT the format.

### 2.2.8 What an event rule cannot see inside a 1-s bar (measured, `04` §2.4.4 and §1.4; pooled 33 865 coin-days unless marked)

| blind spot of a 1-s bar (`ev_tape`: OHLC, signed notional, count) | number |
|---|---|
| seconds with ≥ 1 row | 31.3 % of 86 400 s a day (coin-day p5 / p50 / p95 8 / 24 / 81 %) |
| both taker sides inside the second (the net flow hides the fight) | 27.4 % of seconds with rows, **72.1 % of all rows** sit in such seconds (month 22.6–30.5 % of seconds, 66.7–76.8 % of rows) |
| rows sharing their ms with another row (order inside a ms; the bar keeps no groups) | 54.1 % of rows (month 44.9–65.6 %); same-ms ≥ 3-row groups = 11.2 % of ms groups with rows («a sweep» is the ordinary case) |
| seconds with range ≥ 10 bps (6.3 % of seconds) whose path is hidden (\|last − first\| < half the range: high before low unknown) | **30.1 %** (month 27.9–32.3 %) |
| first touch of a new 60-min extreme (4 days, 140 473 touches) | both sides present in 46 % (20 busiest coins 93 %), one row only 17.9 % (coins with ≥ 10-bp ticks 36 %), an opposite burst ≥ 50 % of the same-side notional in 5.4 % against 17.8 % of ordinary seconds, range ≥ 10 bps in 34.8 % of touch seconds with the path hidden in 29.1 % of them |
| the second of a liquidation print (113 608 prints) | holds both taker sides in 96.5–99.9 %, an opposite burst ≥ 50 % in 52–66 % — the same as an ordinary second of the coin (51–70 %); the 1-s bar of a print is the right one for ≥ 99 % (T), a 100-ms slot is not (tape stamp up to 100 ms before the last fill) → **a bar cannot tell a forced second from an ordinary one; the print stream is the only forced marker** |
| book inside a second | BTC has 19–38 messages in a second; the traded-through bid is still in the replayed book at T + 0 for 52–62 % of calm BTC sells and at T + 100 ms for 9–13 % (gone for 87–91 %); a bid placed and pulled inside one window is invisible; a 1-s book bar answers WHAT happened, not in which order |
| mark inside a second | nothing: 1 Hz series, +2 s lag; a wick shorter than ≈ 2 s is invisible, a tape wick shows at 73–90 % of its height |
| spot–perpetual gap on a 1-s grid | ≤ 10 s episodes are 74–87 % of the ended ones and sit on 1–10 grid points; sub-second episodes are not counted (ms-grid count **not run**) |
| absorption (30-s window, tape version) | fires in 12.8–16.9 % of evaluable windows: the bar has no resting bid to separate it from a window without follow-through |

### 2.2.9 Verdicts of the format, per event (rows in `rows-format-stream.md`; inferred from 2.2.1–2.2.8)

| event | format of the stream | what is rebuilt | cannot |
|---|---|---|---|
| stop-hunt spike | tape part fits; book side / forced flow need prints and an extractor | print table (T, E, regime), per-event book features | payer (stop orders not in any feed); order spike ↔ book inside 100 ms on our tape |
| liquidation cluster start / end | the print table is the stream; tape merge is a placement on T (≤ 100 ms, bar ≥ 99 %) | compact print table with `t_known`; for 2025 – 13.04.2026 data a forward-equivalent clock `E_old + ≈ 1 007 ms` | dropped orders, print ↔ fills beyond (T, side), vendor loss |
| failed break | tape fits; mark 1-m and spot as as-of tracks; ask wall by extractor | 1-m mark table, extractor | OI at 15 min (3 stamps, 6–11 min late) |
| sweep on a thin book | **needs a rebuild**: raw fills ⊕ book messages in event windows, order certain to one window only on vendor raw | extractor on vendor hours | the cascade hour; the order on our tape inside 100 ms |
| absorption with a resting bid | needs the same rebuild; level series ⊕ tape at the ms with a ±5 ms tie band | extractor; warm-up before 15.09.2026 | the owner of the bid (`order_count` null); a pulled bid at T |
| spot–perpetual gap closing | read-through k-way merge of two stores, key (ms, rank, id) | none beyond the merge; a ms-grid count | the 162 coins without a spot USDT pair; sub-100 ms order across venues |

### 2.2.10 Weak points

- The probe covers **4 symbol-hours** (3 BTC, 1 ATOM), calm, hour 14 UTC of the 12th; prints are few (15 / 56 / 74 / 13), so every print number is a sample, not a distribution; the cascade hour was not merged (its raw ids are missing 15–55 %, the book is chain-broken: a merge there is not defined).
- **The tape (aggTrades) was not one of the probe's sources**: tie shares of the tape are inferred from the raw rows (the tape aggregates same-price same-side fills within 100 ms, so its ms-sharing is 54.1 % pooled against 76–90 % raw) and from the stamp claim, which is still inferred (`04` §2.4.7: one join of vendor raw fills to a zip's first / last trade ids would measure it).
- The trade → book match is selective (66–84 % matched in BTC hours) and its lower tail below −5 ms is at the false-match floor (placebo 3.4–7.3 % per 300 ms): the inversion rate is bounded (≤ 0.09 % in [−5, 0)), not measured below that. One hour per case; the hour-to-hour spread inside a regime is large (`02`).
- The tie ranks are chosen from measured directions (book after trade, print after its ms, perpetual before spot) but the spot stamp convention is unmeasured and the print «is the last fill» is verified only as «a same-side raw row exists at T» (100 %), not as «the last row of the ms».
- Sizes of the merged members are products of per-row sizes of the parts (2.91 / 3.12 B a row measured; 4 B kline, 8–16 B OI, 1–2 B mark, 4 B book header and 100 B event row are assumptions); the merge throughput (1.9–3.7 M rows / s) is the event kernel's, not a measured k-way merge; the download time of newer days and the L2 compute for event windows are scaled from the TK-955 pace.
- Counts of hour files of prints on srv change while `tk986-liqrest` runs; not re-counted here.
- The 11.12 22:14 UTC `df` of `/` and `/box` is one reading on a host with load 8–10.
