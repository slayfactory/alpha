TK-939 prereg — forward check of the TK-938 book combo «S2 & not S7 & S9» on the paper bot's trades; written 07.12.2026 ≈ 16:50 GMT+4, BEFORE any forward trade's flags are computed. Definition frozen = TK-938 (L-803, PS-1208 / PS-1209), no change.

Flags (tools/p42/tk935/shapes.py `flags`, TK-935 L-798 / L-799 definitions, R = the signal ms):
- S2 bid wall under the price above L: one bid level between L + 3 ticks and the best bid ≥ 5 × its distance-matched normal level (TK-930 norm1), within 15 bps under the best bid, at R; None if Zbr_t has no normal.
- S7 taker-sell burst: taker sells in [R − 10 s, R) ≥ 3 × the mean 10-s sells of [R − 60 s, R − 10 s) AND ≥ 2 × taker buys of [R − 10 s, R) AND > 0.
- S9 blinking bids: blink cycles on bids (near + at L + under L) ÷ all update rows in [R − 30 s, R) ≥ 0.035693822210801675 — the TK-935 / TK-938 quartile cut, FROZEN (computed once over /data/tk935/out/measures.csv, md5 4405af11…, 1 627 events; never recomputed on new trades).
- combo = S2 = 1 AND S7 = 0 AND S9 = 1; a flag with no data = not matched (combo 0), as in TK-938.

Data (TK-930 pipeline, tools/p42/tk930/extract.py `one_event`, unchanged): CryptoHFTData Binance USDT-M hourly orderbook + trades; warm replay from R − 90 min (checkpoints reset); normal every 2 s over [R − 60 min, R − 60 s] (≥ 300 samples for the zone normals); window = book at R − 60 s within ±3 % of L + every diff row and trade in ±60 s; the provider's zero-price / zero-size trade rows dropped (TK-937). Status ok only; gap / nohour / notrades = «no data», listed, never counted as hit or miss.

Trades: the paper bot p42-fwdbot, variant f190c (K5N, the traded line), /data/tk855/bot/run/f190c/short-trades.csv (read only); closed trades (kind ≠ forced); key = (coin, signal ms = P42_T0 + sig_ms); L = the level price of short-setup.csv; $ = net × 5 (500 $ margin, lev 5, simple); outcome: stop (kind stop) · win (net > 0) · small minus (else). Each daily pass refreshes outcome / $ (the bot recomputes its window); flags are computed once per trade.

Counted forward set: signal ≥ 2026-12-07 00:00 UTC, status ok, not in TK-938's 575 trades. Backfill (bot trades with signal 05.11 … 06.12.2026) is reported separately, labelled; trades inside TK-938's sample (same coin + signal ms) are marked and never counted.

Report per pass (status line + table): forward trades n, combo hits n; hits three lines (stops / small minuses / wins, n · $); skip value V = −Σ $ of hits; stop share among hits vs among non-hits.

Verdict rule (forward set): fewer than 8 combo hits → «collecting n of 8» (TK-938 rate 32 / 575 = 5,6 % → ≈ 1 hit per 18 trades). At ≥ 8 hits: «работает» if V > 0 AND stop share of hits ≥ 2 × the stop share of non-hits; «не работает» if V ≤ 0; otherwise «не ясно». Same rule re-read at every pass; the first pass reaching 8 hits is the verdict.

Power: 8 hits at the TK-938 stop share (25 %) expect 2 stops vs ≈ 0,7 at the base rate (8,7 %); one stop more or less moves the verdict — a forward «не работает» at 8 hits rules out only a large effect.
