TK-935 prereg (descriptive, no rule): the book shapes seen on the microscope pictures, defined mechanically and counted over every ok TK-930 window (1 734 events) by outcome vs expected. Venue Binance USDT-M only (CryptoHFTData L2 replay of TK-930, windows srv /data/tk930/run/w).

Order, honestly: (1) 160 events picked by a fixed rule (seed 935: all 50 stops, the 10 biggest wins + 40 random wins, 30 random small minuses, 30 random held touches); one picture each + a numeric line. (2) The pictures were described BLIND (no coin, date, outcome, event kind; shuffled ids, seed 9351) by four lookers, 40 each, who also listed recurring shapes. (3) I then read the descriptions joined with the outcomes (160 events, both directions), so the shape list below is informed by those 160 outcomes — the counts on the other 1 574 events are the out-of-sample part; the counts on all 1 734 include the 160. (4) These definitions are written before any count over the 1 734 events; the per-event measures (`shapes.py measure`) are outcome-blind. Data defect found while looking: 12 876 zero-price / zero-size trade rows in 462 of 1 734 windows (provider artefact); they set TK-930's «arrival at L» in 273 events (touch 176, win 60, loss 29, stop 8) — removed here (`micro.clean`).

Reference moment R: trades — the signal t (price at E ≈ L + 10…30 bps); held touches — the first trade <= the nominal entry L · (1 + 25,6 bps) (median trade entry distance) inside [t − 60 s, t]; none -> no data. Everything «before» uses data < R only. Units: zone $ ÷ the distance-matched normal (TK-930 norm1, the coin's median $ per tick distance from the best price over [t − 60 min, t − 60 s]); flows in normal levels nl (mean norm1 of the first 20 tick distances of that side).

Shapes (signs before R):
- S1 thick bids between the price and L: bids from L + 3 ticks up to the best bid >= 2 × normal at R.
- S2 bid wall under the price above L («parked on a bid wall»): a single bid level between L + 3 ticks and the best bid >= 5 × its normal level, within 15 bps under the best bid, at R.
- S3 asks stacking onto the price: asks from the best ask to +50 bps at R >= 1,5 × their $ at R − 30 s AND >= 1,5 × normal.
- S4 thin gap under L to the take: bids from L − 3 ticks down to the first take <= 0,5 × normal at R.
- S5 ask wall above the entry: a single ask level within 1 % of the best ask >= 10 × its normal level AND <= 100 bps above E, at R.
- S6 bids under L pulled before R: bids L − 3 ticks … take at R <= 0,5 × at R − 30 s.
- S7 taker-sell burst into R: taker sells in [R − 10 s, R) >= 3 × the mean 10-s sells of [R − 60 s, R − 10 s) AND >= 2 × taker buys of [R − 10 s, R).
- S8 sells absorbed: in [R − 10 s, R) >= 70 % of taker sell $ printed in seconds whose best bid did not move down, and sells >= buys.
- S9 / S10 blinking («моргание») bids / asks: blink cycles (an add >= 1 nl at a price, cancelled >= 50 % within 3 s with no fill there) ÷ all update rows in [R − 30 s, R) in the top 25 % over all events (cut computed outcome-blind); bids = near (best bid … −20 bps), at L, under L; asks = best ask … +50 bps.
- S11 / S12 iceberg refill on bids (near + at L) / asks (near): size re-added within 1 s at a level that was just filled >= 50 % of the filled size in [R − 30 s, R).
- S13 / S14 ask / bid ladder (layering): >= 3 levels within 10 ticks each added >= 2 nl within 5 s, at least once in [R − 30 s, R).
- S15 update-rate surge (quote stuffing): update rows per second in [R − 10 s, R) >= 3 × that of [R − 60 s, R − 30 s).
- S16 / S17 ask-heavy / bid-heavy top of book: mean (best-bid $ − best-ask $) ÷ (sum) over 1-s samples of [R − 10 s, R) <= −0,5 / >= +0,5.
- S18 quiet tape: taker $ (buys + sells) in [R − 60 s, R) in the bottom 25 % over all events (nl).
- S19 bids near the price pulled more than added: cancels >= 1,2 × adds on bids near + at L in [R − 30 s, R).
After R (descriptive — they describe the outcome, not a sign): A1 the low of [R, R + 60 s] is above L + 3 ticks and the bids within ±2 ticks of the low are >= 3 × normal (stopped on a bid wall); A2 low above L, no such wall; A3 taker buys >= sells in [R, R + 10 s).
Already counted in TK-930 (not recomputed): wall at L at arrival / a minute before; wall pulled before arrival (spoof).

Count: per shape — n with the shape among events with data; trades: wins / small minuses / stops n (expected = shape total × outcome share among trades) · $ (engine net × 5); held touches n (expected among all four); stops cut % vs trades cut % (stop enrichment). Second view: 2025 / 2026. 19 + 3 shapes = 22 splits looked at, all reported. A shape «separates» only if its stop count differs from expected in the same direction in both years; anything else = фрейминг. No thresholds tuned after the count.
