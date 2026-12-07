## TK-950 prereg — A3: the trader's «минус 2 секунды» on the approach to L, three readings of «на 99», walk-forward, latency 0 / 4 / 10 / 50 / 200 ms

Written 07.12.2026 before any A3 count. Follows TK-943 (PS-1215, A2a fix PS-1221) and the critic TK-949 «Next» items 1–2.

**Owner / trader words (verbatim).** «я расставил метки на данных, где на 99 съедают ликву минус 2 секунды / и натренил модель / вот он и входит в точках, где разъедают последние остатки плотнях на 99». Owner 07.12 on «на 99»: «тут имеется в виду предиктовый рынок при 99% вероятности. Также съеддена плотность на 99% тоже может быть или процентиль тоже может». Owner 07.12 on latency: «почему ты говоришь про задержку 20мс если наша задержка 4 мс».

**Question.** Does a LightGBM model that labels the moment «2 s before the bid density at our level L is eaten» — with frames on the approach, before the price reaches L — give a short entry that beats the base K5N entry and a random approach entry, in both years, under a walk-forward (no future months in training)?

**Population and data (no download).** K5N setups (TK-943 `join.csv`, 571 setups, 2025-07…2026-12). Existing CHFT Binance L2 + tape windows ±60 s: `/data/tk943/win` (touch fills, 489 ok) and `/data/tk930/run` (base trade windows centred on the base entry, held touches; TK-937 zero-price filter on prints). Decision range of a setup: from the base entry (the setup is armed) to the exit of the trade part the entry would ride (touch part if the setup reached L, else the base trade), split between the two windows: the trade window up to the start of the touch window, then the touch window. The stretch between the two windows (base entry + 60 s … touch − 60 s, 40 % of setups) is unseen — its share is reported. Held touches: training only (they never traded).

**Frames.** Every 250 ms from the window start; the A2a eat rule (eat checked before the «went through L» stop): eaten at X when the bid $ at L ± 2 ticks ≤ X × its peak since the window start, taker sells at L in the last 10 s ≥ 0,5 × (peak − now), peak ≥ 1 × the normal 5-level $. Features — the TK-943 27 (López-normalised) with `since_arr` = 0 and a new flag `arrived` = 0 before the first print at L + 2,5 ticks, plus `dL_N` (best bid − L in bps ÷ NATR proxy, signed). Frames after the eat (for that X) are dropped; frames within 5,5 s of the window end without an eat are dropped from training (censored).

**Variants (the three readings of «на 99», owner 07.12).**
- **(a) the trader analog** — the density AT L (our «0,99 price»), eaten = ≤ 10 % of its peak (TK-943 definition).
- **(b) 99 % eaten** — the same density, eaten = ≤ 1 % of its peak.
- **(c) ≥ p99 density** — (a), with frames eligible only while the peak at L ≥ the 99th percentile of the coin's bid book: all 5-level bid $ sums within ± 3 % of L, sampled every 1 s from the window start up to the frame (no look-ahead). Training and firing only on eligible frames.

**Labels.** Main: **point T_eat − 2 s** — positive frames τ ∈ [T_eat − 2,5 s, T_eat − 1,5 s), frames in (T_eat − 1,5 s, T_eat) dropped from training, earlier frames negative. Sensitivity: windows «eat within the next H s», H = 1 / 2 / 5 s (positive τ < T_eat ≤ τ + H).

**Model.** LightGBM, TK-943 PARAMS, 100 trees fixed (no tuning); negatives sub-sampled 1 in 4 for training (deterministic), every frame scored. Threshold θ_q = the (1 − q) quantile of an inner model's predictions on the last 25 % (by time) of the training setups' decision frames, inner model trained on the first 75 %; q = 1 / 2 / 5 % (main 2 %).

**Walk-forward (only).** (W) expanding monthly: test month m predicted by a model trained on all setups / touches with day < first day of m − 1 day; first test month = the first with ≥ 20 eaten training events (expected 2025-09); 2025 = test months 09–12, 2026 = all 12. (F) frozen: trained on 2025, tested on all 2026. No model sees a later month.

**Entry and price.** The model enters a setup at its first decision frame with p ≥ θ_q: a market sell at F = τ + latency, latency **4 ms (main, owner)** / 0 / 10 / 50 / 200 ms (200 = the engine lat assumption, a conservative bound only). Fill(F) = min(replay best bid at F, the last taker-sell print in [F − 100 ms, F]) (book diffs lag the tape ≤ 100 ms, TK-943 amendment A). P&L proxy: the ridden part (touch part if the setup reached L and F < its exit, else the base trade if F < its exit) + 2 500 $ × (Fill(F) − Fill(part entry)) / Fill(part entry), Fill(part entry) by the same rule at the part's entry time (shift 0 at the part's own entry). Exits, the 2,5 % stop, fees — the part's (all taker). Money: 500 $ margin, lev 5, 2 500 $ position, simple P&L. No fire → no trade.

**Comparators (same test months).** Base K5N (every setup); the touch line; **random approach control** — n random setups of the decision pool, each entered at a uniformly random decision frame, same pricing, 2 000 draws → percentile; same setups at their touch fill (timing only).

**Metrics (В-263 / В-264).** Per year AND month: stops n · $, small minuses n · $, wins n · $ (separate lines), Σ $, new P&L highs n, longest days without a new high, max drawdown $ and % of 500 $; the trade list.

**Verdict rule (per variant, written now).** A look = variant × label × q × walk-forward mode at 4 ms. A look **passes** if in BOTH years (2025-09…12 and 2026) Σ model > Σ base over the same test months AND the random-control percentile ≥ 95. Variant **«работает»** = the main look (point label, q 2 %, W) passes AND q 1 % and 5 % have Σ − base of the same sign in both years; **«не ясно»** = only a sensitivity look passes (best of N flagged); **«не работает»** = no look passes, with the list of what was not checked. The 0 ms numbers are an unreachable upper bound and never decide.

**Descriptive first (no model).** Per variant: setups eaten / held, the touch line split by eaten / held, the time T_eat − arrival distribution; per year.

**Trial counter.** TK-943 60 + TK-949 24 = 84 before; this prereg: 3 variants × 4 labels × 3 q × 2 modes = 72 looks at 4 ms (latencies are views of the same fires, not new looks) → 156.
