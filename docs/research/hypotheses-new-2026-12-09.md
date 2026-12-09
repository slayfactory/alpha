# P-42 — new hypotheses for LightGBM, levers / coin pools, and bolder ideas (09.12.2026)

One-time generator-critic pass (Fable 5.2 high). Owner 09.12 (verbatim): «попроси нагенерить новых гипотез для лайта и в целом которые будут прикольны и в тему». Earlier the same day: «а мы добавляли лайту историю с оптимизацией пулов? ну например либо шорт лист на какой то основе либо блеклист на какой то основе либо динамическое ценообразование в духе баф/дебаф с переносом объёмов».

**Count: 32 hypotheses — A (LightGBM) 10 · B (rules / levers / pools) 12 · C (bolder) 10.** Nothing here is a result: no outcome ($, stop, win) was read for any idea. Every idea is a hypothesis until a prereg and a live critic.

## Answer to the owner's question about pools

No. A coin-pool history was never a model feature: no gradient-boosting task used per-coin past outcomes, a ranking target or a budget-neutral size map (TK-828, 846, 943, 950, 954, 956, 968). Pools were tested only as hand rules: stop list / cooldown (TK-917, 0 of 19), coin «character» (TK-944, 84 measures), the hand size score (TK-896), short list «by past $» (TK-945, the only short list ever tried). A1, A2, B9 and B10 below are that work.

## What the finished work says about where to look

1. **At the signal the book does not separate stops** (TK-968 Q1: AUC 0,40–0,55; in 2025 the check is blind — 3 of 883 windows have a snapshot-anchored book). Book ideas are ranked low: 2025 cannot confirm them.
2. **A coin's past $ does not persist** (TK-945: coins with Σ 2025 < 0 earned more in 2026). Pools need a basis other than past profit.
3. **The 2025 ↔ 2026 gap is the stop rate only** (TK-964: 11–12 % vs 6–8 %). A dial across time may matter more than a choice across coins.
4. **After the entry only the price path separates** (TK-968: adverse-move AUC 0,69 / 0,74).
5. **Never fed to any model:** cross-coin breadth, sector, positioning (long / short account ratios), funding clock, calendar, premium / funding / OI / spot (rules only), MFE / MAE targets, ranking, uplift labels.
6. **The one fact that held in both years:** after a stop the coin's next trade is almost never a stop (TK-917 / 945: 0 of 64 on K0, 1 of 37 on K5N).

## Feasibility checks done (count-only; srv units `tk-fab-cnt`, `tk-fab-cnt2`, 1 core, nice 15, < 1 s each)

Source: `/data/tk917/out/rows-{2025,2026}.csv` (base rows; entry times only, `pnl` / `kind` not read per group).

| count (K5N; 2025 n 450 / 2026 n 334) | 2025 | 2026 | expected if uniform |
|---|---|---|---|
| signal in second 0–1 of a minute | 38 (8,4 %) | 35 (10,5 %) | 3,3 % |
| signal in second 0–9 of a minute | 127 (28,2 %) | 86 (25,7 %) | 16,7 % |
| of the second 0–1 signals: on a 30-min boundary | 6 | 3 | – |
| entry ≤ 30 min after a 00 / 08 / 16 UTC stamp | 56 (12,4 %) | 39 (11,7 %) | 6,25 % |
| entry ≤ 30 min before such a stamp | 18 | 10 | 6,25 % |
| weekend (Sat–Sun UTC) | 97 | 80 | 28,6 % |
| another K5N entry in the previous 60 min | 36 | 13 | – |

- Signals bunch at the top of the minute (2,5–3 × the uniform share), and it is not the 30-min candle boundary. Either the engine releases candidates on closed minutes or the market does it (scheduled sellers). This is a count, not an effect → B5.
- Trade-based breadth is «мало сделок» in 2026 (13 trades). Breadth must be built from all coins' bars, not from our trades → A3.
- Data on disk: 5-min Binance `metrics` zips (`/data/tk894/oi`, 397 coins, trade days of 2026) carry OI **and** three long / short ratios never used. Funding history of 634 coins: `/data/tk946/fund`. Minute bars of 639 coins: `/data/bars/m42`. Liquidations of all coins by hour: `/data/tk931/liq/all` (2 033 hourly files = partial coverage, the hours around trades). TK-944 features: `/data/tk944/out` (1 842 trades × 84).
- Not checked: whether `/data/bars/m42` still covers 01.01–27.06.2025 after В-266. Tick data before 28.06.2025 is deleted on srv, so tick-based ideas cover 2025-H2 + 2026 only.

## Fields

Trading words · mechanism · causal at the signal · data · cheapest test (В-213: rows on disk first) · cost line (stops / small minuses / wins) · overlap · effort (оценка, agent pace) · status («new» / «variant of TK-NNN»).

Verdict rule for every test: В-267 (affected setups, same-count month-stratified null, both years), В-261 stages (alone on K0 + K5N first), stops and small minuses as two lines (В-263), key metrics per year and month, 4 cells (В-264). Size ideas are levers (В-259), never entry rules.

---

## A — LightGBM: features, labels, sample framings

**A1. Rank the setups, then move size from the weak to the strong at fixed total exposure.** — new (ranking: only top-K by Huber score in TK-846, its shuffle gate failed).
- Mechanism: the hand size score (TK-896) used thresholds picked in-sample. A ranking objective learns order only, and order is what a size transfer needs.
- Target: LambdaRank, query = calendar month of the training window, grade 0 stop / 1 small minus / 2 win / 3 win above the month's median win. Size map fixed before the run: score percentile against the trailing 90 days → bottom third ×0,5, middle ×1, top third ×1,5 (mean exactly 1).
- Causal: yes (trailing percentiles, walk-forward by month). Data: on disk (rows + TK-956 step-3 features + TK-944 table).
- Test: no engine; size is linear on the trade list. Null = permuted multipliers within the month.
- Cost line: stop $ (halved on the weak third) and win $ (×1,5 on the strong third). Overlap: TK-896, TK-956 C5. Effort: 60 min.

**A2. Coin-pool history as model features.** — variant of TK-917 / TK-944 / TK-945 (rules only; never in a model).
- Mechanism: single coin-history rules flip, but the model can use them jointly with the setup. The post-stop fact (point 6) is the strongest one.
- Features, all time-ordered: days since the coin's last stop / small minus / win; last outcome kind; count of raw level breaks on the coin in 7 / 30 / 90 d, traded or not; shadow outcome of skipped signals; coin target encoding shrunk to the pool mean (out-of-time only); the coin's rank in the pool by those values on that day.
- Causal: yes. Data: rows on disk; shadow history of skipped signals from the engine candidate lists.
- Test: add the block to the TK-956 step-3 set, walk-forward by month; headline = Δ AUC per month vs the same model without the block, separately for the stop head and the small-minus head.
- Cost line: stops (post-stop state), small minuses (post-small-minus state, 2025). Overlap: high with TK-945 — report as its model form. Effort: 60–90 min.

**A3. Cross-coin context at the signal: is the whole market breaking, or only this coin?** — new (breadth appears in no card; TK-864 and TK-909 list it as «not examined»).
- Mechanism: a short squeezed by a market-wide bounce is a different stop from a coin-only pump. A lone breakdown has no forced sellers elsewhere; a broad one has.
- Features from the minute bars of all 639 coins: share of coins at a new 24-h low in the last 15 / 60 min; share at a new 24-h high; the coin's 1-h and 24-h return rank in the universe; cross-coin dispersion of 1-h returns; count of raw level breaks in the universe in the last 15 / 60 min; the same shares inside the coin's own cluster (B3).
- Causal: yes (closed minutes before the signal). Data: on disk.
- Test: one pass over the bars → per-trade table → (i) model block as in A2, (ii) one hand rule (see top 7).
- Cost line: stops first. Overlap: BTC / ETH features are dead (TK-864 / 866); `btc24`, `btc_hot` sit in TK-956. Breadth is a different measure (alts vs alts). Effort: 60 min.

**A4. Exit-free labels on every raw break: two heads for the two cost lines.** — new (MFE / MAE never a target; every model so far learned trade outcomes that include our exits).
- Mechanism: the trade label mixes the market with our exit rules, and there are only ≈ 800 trades. Every raw level break (traded or filtered) gives a market label: head S = «+2,5 % came before −1 NATR within 60 min» (squeeze → stops), head R = «price back above L within 60 s / 5 min» (failed break → small minuses), head F = fall reached at 5 / 15 / 30 / 60 min in NATR (owner horizons).
- Causal: features at the signal; labels are future by design. Data: bars / tick store; raw break list from the engine with filters off (K0z-style).
- Test: build labels for all raw breaks (several × more rows than trades), fit, then score K5N trades and read money by В-267.
- Cost line: S → stops, R → small minuses, F → wins. Overlap: TK-956 step 3 (trade labels on K0z). Effort: 2–3 h.

**A5. Learn where a lever helps: the label is the engine's own difference «with the action − without».** — new (uplift labels never used).
- Mechanism: the engine gives both outcomes for the same setup, so the per-setup effect of an action is known exactly. Levers like e 0,25 or lot 2 share 30 % help in some setups and hurt in others; the average hides it.
- Label: Δ $ per setup between two existing engine runs (e 0,25 vs 0,30 — TK-961; w2 30 vs 50 — TK-903; lot-2 stop 2 %). Apply the action only where predicted Δ > 0.
- Causal: yes. Data: both runs on disk for those levers.
- Test: no new engine run for the fit; one engine run for the mixed line.
- Cost line: depends on the lever (e 0,25 cuts stops and adds small minuses — the model should keep the first and drop the second). Overlap: none as a method; TK-961 as a lever. Effort: 90 min.

**A6. A thermometer of the squeeze regime from ALL raw breaks, as a model feature and a size dial.** — variant of Г-150 (pause after a cluster of our own stops, forward-only); TK-946 found no market flag.
- Mechanism: the year gap is the stop rate (point 3), and stops cluster in time (Г-150: 32 stops in 55 days vs ≈ 23 expected). Our own trades are too few to see a regime in time; the shadow outcome of every raw break in the universe is a much larger sample.
- Feature: share of raw breaks in the last 3 / 7 / 14 days where +2,5 % came before −1 NATR, price only, each break counted when its 60 min have passed.
- Causal: yes. Data: bars / tick store + raw break list (same as A4).
- Test: see top 7. Cost line: stops (the 2025 flat). Overlap: TK-906 / 909 (market heat on hot-coin counts), TK-960. Effort: 90 min after the A4 table.

**A7. Keep only what points the same way in every half-year.** — new (method).
- Mechanism: 1 of 21 «работает» survived the other year. The filter is applied before the fit: a feature stays only if its one-feature direction agrees in every 6-month block of the training window; LightGBM monotone constraints fix that direction; older months get smaller weights.
- Causal: yes. Data: any table above.
- Test: the same walk-forward twice, with and without the filter; headline = the gap between in-window and next-month AUC, and the count of months where the model beats the base.
- Cost line: both (fewer false «работает»). Overlap: none. Effort: 45 min on an existing table.

**A8. Positioning as a feature family: who is already short.** — new («toptrader»: no card; TK-894 used only the OI column of the same files).
- Features (5-min, last value before the signal and its 1-h / 24-h change): account long / short ratio, top-trader account ratio, top-trader position ratio, taker buy / sell volume ratio; each also as a percentile of the coin's own 30 days.
- Mechanism and rule: B1. Causal: yes, if the file's publication lag is respected (check `create_time` against the live API once). Data: 2026 on disk; 2025 = one small file per coin-day.
- Cost line: stops. Overlap: OI (TK-894), premium (TK-905). Effort: 60 min + download.

**A9. Label the stops by kind before predicting them.** — new as a label; the stops were looked at one by one in TK-858 / TK-935 but never classed for a model.
- Mechanism: a stop 2 min after the entry (a squeeze of the breakout crowd) and a stop 45 min later (the market turned) have different causes; one head for both blurs them. Classes fixed before any fit: time to stop (≤ 5 min / 5–30 / > 30) × driver (market-wide bounce by A3 breadth / coin-only with OI up / coin-only with OI down).
- Causal: features at the signal; class from the future. Data: rows + bars + metrics.
- Test: class table by year first (п. 43: causes). If 2025 has one class in excess, that class names the 2025 problem.
- Cost line: stops. Overlap: TK-964 (the gap is the stop rate, cause open). Effort: 60 min.

**A10. Coin types instead of single coins.** — variant of TK-944 (coin from its own price past) and TK-912 (perp / spot).
- Mechanism: one coin has 1–3 trades a year, so nothing can be learned per coin. Types can: cluster coins with no P&L in sight by tick in bps, spread, turnover, mean print size, perp / spot volume, OI / turnover, age; then give the model the type and the type's past outcomes (coin → type → pool shrinkage).
- Causal: yes (types from the trailing 30 days). Data: on disk except depth (skip depth).
- Test: block as in A2. Cost line: both. Overlap: medium (TK-944 best measures were chance-level). Effort: 90 min.

---

## B — rules, levers, coin pools

**B1. Do not lean on a short that everyone already holds; lean on the one where the crowd is long.** — new.
- Mechanism: when most accounts are long and the level breaks, their stops and liquidations are the fuel. When accounts are already net short, there is no fuel and any bounce forces them to buy back.
- Rule: account long / short ratio in the bottom quarter of the coin's own 30 days → ×0,5; in the top quarter → ×1,5 (budget-neutral pair). The top-trader ratio as a second, separate cell.
- Causal: yes (A8 lag check). Data: 2026 on disk, 2025 small download.
- Test: per-trade join → derived cells on the trade lists; 2 cells.
- Cost line: stops (crowded short), wins (crowded long). Overlap: TK-905 found «crowded short by premium runs, does not stop» — this may flip the direction; the prereg fixes one direction and reports the opposite cell as the false− check. Effort: 60 min.

**B2. Coins where positions are large against daily turnover.** — variant of TK-894 (OI change) / TK-912 (perp vs spot); the ratio itself is new.
- Mechanism: OI $ / 24-h $ volume = days needed to leave. A high ratio means holders cannot leave quickly, so a break turns into a run; a low ratio means day traders who are flat in minutes.
- Rule: the ratio's top third of the universe that day → ×1,5; bottom third → ×0,5.
- Causal: yes. Data: on disk for 2026 trade days. Test: derived cells.
- Cost line: wins, small minuses. Overlap: O3 flips by year — the ratio may share it. Effort: 45 min.

**B3. Sector by behaviour: does the coin break alone or with its group; first or last.** — new («sector»: no card).
- Mechanism: coins move in groups. A break with the group already falling has sellers behind it; a lone breaker inside a strong group is bought back. Order matters too: the first breaker carries the news, the last one is late.
- Groups without labels: clusters of 1-h returns over the trailing 30 days (fixed count, causal). Measures at the signal: share of the group below its own 24-h low; the coin's order among the group's breakers in the last 6 h.
- Causal: yes. Data: on disk. Test: with the A3 pass.
- Cost line: stops (lone breaker), small minuses (late breaker). Overlap: none. Effort: 90 min.

**B4. The funding clock.** — new (TK-905 tested the funding level, never the time to the stamp).
- Mechanism: shorts who pay funding buy back before the stamp; after the stamp the pressure is gone. Entries bunch after the 00 / 08 / 16 UTC stamps (1,9 × the uniform share in both years, count only).
- Cells: (a) entry ≤ 30 min after a stamp vs the rest; (b) entry ≤ 60 min before a stamp with negative funding → ×0,5. Cell (b) has 18 / 10 trades at 30 min — «мало сделок» unless coins with 1-h / 4-h funding add stamps (count first).
- Causal: yes. Data: on disk. Test: derived cells, minutes.
- Cost line: stops (b), unknown sign (a). Overlap: 00:00 UTC is also the daily open and the end of the night skip — the prereg splits the 00 stamp from 08 / 16. Effort: 30 min.

**B5. Entries at the top of the minute are a separate population.** — new (count above).
- Mechanism, two readings to tell apart before any money: (i) the engine releases a candidate when a closed-minute key (prints per hour, activity) flips — then the price is already through the level and we enter late; (ii) scheduled sellers act on the minute. The entry's distance below L at the signal separates them.
- Cells: second 0–1 and second 0–9 vs the rest: skip, ×0,5, ×1,5 (direction not known — both reported).
- Causal: yes. Data: rows on disk. Test: minutes.
- Cost line: unknown until the dissection; a late entry would show in small minuses. Overlap: none. Effort: 30 min.

**B6. Weekend pool.** — new (only the hour of day was tested: night skip).
- Mechanism: no US session, thinner books, fewer real sellers; a breakdown has less follow-through and a squeeze costs less.
- Cells: Sat–Sun UTC → ×0,5 or skip (97 / 80 trades: enough).
- Causal: yes. Data: rows. Test: minutes. Cost line: stops. Overlap: none. Effort: 20 min with B5.

**B7. How much money it takes to push the price to our stop.** — variant of TK-927 / TK-935 (bids at the event; TK-927 lists «asks» as untested).
- Mechanism: $ of asks between the entry and +1,5 % divided by the coin's usual strong minute of taker buys = minutes of buying needed for a squeeze. A cheap squeeze gets ×0,5.
- Causal: yes. Data: TK-955 windows (±1,5 %; the stop at 2,5 % is outside).
- Test: per-setup pass over the windows. Cost line: stops.
- Overlap / weak point: 2025 books are blind (point 1) → no both-year verdict possible now. Effort: 2 h. Low rank.

**B8. Blacklist of churn coins.** — new basis («wash», «churn»: no card); overlap TK-874 ($ turnover does not select).
- Mechanism: the base asks for ≥ 190 000 prints in 24 h. A bot trading with itself passes that filter with no real participant behind it. Measures: mean $ per print far below the universe, share of volume in back-and-forth prints of equal size, flat hourly profile.
- Rule: churn index in the top tenth → skip (candidate consumes its level).
- Causal: yes (previous 24 h). Data: aggTrades (2025-H2 + 2026).
- Test: cheap proxy first — nc24 against 24-h $ volume from the existing liquidity keys. Cost line: small minuses. Effort: 60 min proxy; 3 h full.

**B9. The owner's transfer of volume, in its strict form.** — variant of TK-896 (hand score, in-sample thresholds).
- Rule: each month's exposure is fixed. ONE sign at a time ranks the setups against the trailing 90 days; top third ×1,5, bottom third ×0,5. Signs, each alone (В-261): days since the coin's last stop, 3-day rise, premium, A3 breadth, B1 positioning. Then the A1 model score as the last row.
- Mechanism: every multiplier pair is budget-neutral by construction, so a gain cannot come from more size — the «by construction» objection to S1 / R30 does not apply.
- Causal: yes. Data: rows. Test: derived cells; null = permuted multipliers within the month.
- Cost line: stop $ and win $. Overlap: TK-896, TK-922. Effort: 45 min.

**B10. A coin that was just squeezed is a better short — counted from the price, not from our trades.** — variant of TK-945 / TK-946 («stop on the coin ≤ 90 d → ×1,5», 19–59 boosted trades per base-year).
- Mechanism: a squeeze clears the shorts and their stops above; the next break meets no crowd. The lead holds in both years but on few trades, because it needs our own stop.
- Rule: a shadow stop (any raw break of the coin followed by +2,5 % before −1 NATR, traded or not) in the last 90 d → ×1,5.
- Causal: yes. Data: raw break list + bars (the A4 / A6 table).
- Test: count boosted trades first (target ≥ 2 × TK-945), then derived cells.
- Cost line: stops on the boosted set (expected below base rate), wins. Overlap: R30 / S1 (В-261 stage 2). Effort: 45 min after A4.

**B11. Coins the exchange itself has flagged.** — new («funding interval»: only as text in other cards).
- Mechanism: Binance shortens a coin's funding interval (8 h → 4 h → 1 h) and widens the cap when funding is extreme. That flag marks a coin in a squeeze regime.
- Rule: interval changed in the last 7 / 30 days → skip or ×0,5. Causal: yes (the change is seen at its first stamp). Data: `/data/tk946/fund`.
- Test: count flagged trades first (may be «мало сделок»). Cost line: stops. Overlap: overheated skip, premium. Effort: 30 min.

**B12. What lies under the level: a shelf or air.** — new measure (H16 nested setup was blind: 8 / 5 trades; this gives every trade a value).
- Mechanism: where a lot traded in the last 7–30 days, holders defend their price; where little traded, nothing stops the fall. Measure: share of the coin's 7-d volume in the band [L − 2 NATR, L] vs the same-width band above L.
- Rule: thin below → ×1,5; thick → ×0,5. Causal: yes. Data: minute bars (proxy: minute volume at the minute's typical price).
- Test: per-trade pass over the bars. Cost line: small minuses (shelf), wins (air). Overlap: level-quality family TK-863 («не ясно»). Effort: 60 min.

---

## C — bolder, on-topic

**C1. Has the mark price broken the level too?** — new.
- Mechanism: liquidations fire on the mark price (index-based), not on the last trade. A break printed only by the futures tape, with the mark still above L, has no forced sellers yet — the return is likely. When the mark crosses, the cascade can start.
- At the signal: (mark − L) in bps. After the entry: seconds until the mark crosses L (management, В-267 with the action's own delay).
- Causal: yes. Data: 1-min premium klines on trade days (coarse); 1-s mark only from our collector's months — check first.
- Cost line: small minuses. Overlap: TK-905 premium level; SP11 basis. Effort: 2 h incl. data check.

**C2. A map of where the longs die and where the shorts die.** — variant of TK-931 (observed liquidation prints: 36 of 36 splits fail); the map of bands ahead is new.
- Mechanism: OI added while the price sat in a band, times the common leverage steps, gives bands of liquidation prices. A dense long band just below L = cascade fuel. A dense short band inside our 2,5 % = a magnet for the squeeze.
- Causal: yes. Data: 5-min OI needs the level's whole life (up to 7 d) — download beyond trade days.
- Test: build for 30 trades by hand first. Cost line: stops (short band above), wins (long band below). Effort: 4 h. High fitting risk (leverage steps are knobs).

**C3. Footprint of one big seller working an order.** — new («TWAP», «metaorder»: no card).
- Mechanism: a fund selling a large position slices it: equal clips at regular intervals. Such a seller is still there 5–60 min after the break — our horizon. A break without it is a poke.
- Measures over the last 3–10 min: share of sell volume in the most common clip size; regularity of intervals between sells; sell share of the seconds 0–1 of each minute (ties to B5).
- Causal: yes. Data: TK-955 windows (−3 min, all setups) and the tick store.
- Cost line: small minuses, wins. Overlap: TK-872 (burst size, not regularity). Effort: 2 h.

**C4. Who traded the break: new shorts or leaving longs.** — new (TK-894: OI before the signal only).
- Mechanism: the first OI print after the break tells it. OI up = new shorts piling in with stops right above L — squeeze fuel. OI down = longs leaving — a real exit.
- Action at the first OI print after the entry (≤ 5 min): OI up → half exit; OI down → hold. Only trades still open then are affected — count first (median trade is short).
- Causal: yes, with the publication lag. Data: 2026 on disk. Cost line: stops. Overlap: TK-968 P-3. Effort: 90 min.

**C5. Market-wide liquidation thermometer.** — variant of TK-931 (own-coin liquidations; its open item is market liquidations).
- Mechanism: after a market-wide flush of longs the weak hands are out, and breaks that follow are late. A quiet tape with no flush for days and OI building = fuel intact.
- Feature: long- and short-liquidation $ of all coins in the last 1 h / 24 h vs the 30-day norm.
- Causal: yes. Data: `/data/tk931/liq/all` holds 2 033 hourly files (hours around trades); the 24-h window and the 30-day norm need more hours from CHFT (from 28.06.2025; June–July 2025 broken).
- Cost line: stops (short-liquidation waves = squeezes running). Overlap: A6 (price-based) — run as one regime family. Effort: 60 min on the 1-h window; 3 h with the extra download.

**C6. Which exchange broke first.** — new for P-42.
- Mechanism: Binance normally leads alts. When Bybit breaks the same level first with heavy selling, the seller is not a Binance breakout crowd — a different, perhaps better, kind of break.
- Causal: yes (ms clocks of both feeds). Data: absent — Bybit public trades for ≈ 800 coin-days (free).
- Cost line: small minuses. Overlap: SP2 (spot leads, «фрейминг»). Effort: 3 h. Weak point: clock alignment across venues.

**C7. The listing wave as a dial for the whole line.** — variant of TK-957 (flag G3b «≥ 15 listings in 30 d», used only as a switch for the young-coin skip).
- Mechanism: 2025 had a dense listing flow, 2026 has 0–8 a month — the same split as the stop-rate gap. Fresh listings pull money and squeezes across all small coins.
- Rule: listings in the last 30 days as a global ×0,75 / ×1 dial, and as a model feature next to A6.
- Causal: yes. Data: onboard dates on disk. Test: minutes.
- Weak point: one regime change in two years = one observation; forward months or 2024 needed. Cost line: stops. Effort: 30 min.

**C8. A break into price discovery: nobody below has ever bought.** — new («all-time low»: no card).
- Mechanism: when L is the coin's lowest price on the contract, no old buyer defends a level below and every holder is at a loss. Mirror of «a new high has no sellers».
- Measure: L vs the contract's all-time low (at / within 2 NATR / far). Causal: yes. Data: bars from listing.
- Cost line: wins, small minuses. Overlap: coin age (young coins sit near their lows) — age control in the prereg; TK-908 previous-day low. Effort: 45 min.

**C9. A failed high first, then the break of the low.** — variant of S1 (3-day rise, TK-881).
- Mechanism: the price takes the range high, fails, and then breaks the low — buyers of the false high are trapped and sell into the break. A slow bleed into the level has no trapped buyers.
- Measure: a new 24-h / 3-day high in the last 1–12 h before the signal. Causal: yes. Data: bars.
- Cost line: wins. Overlap: S1 may be this effect measured loosely — the test tells them apart. Effort: 45 min.

**C10. Fuel built while the level was alive.** — variant of TK-894 (fixed 24-h OI window).
- Mechanism: OI that grew between the level's first pivot and the signal was opened above L. After the break all those longs are at a loss together.
- Measure: OI change over the level's life, and the same per unit of volume. Causal: yes. Data: OI for the level's life — download beyond trade days.
- Cost line: wins; stops by the opposite sign. Overlap: O3 flips by year. Effort: 2 h.

---

## Top 7 — ranked by expected effect × cheapness × novelty, with test designs for the live critic

**1. Cross-coin breadth at the signal (A3 + B3).** Never measured in any card, all data on disk, and it aims at the stop line and the open cause of the year gap. Design: one pass over `/data/bars/m42` builds, for every K0 / K5N setup of 2025 and 2026 (incl. no-fills), the A3 measures on closed minutes before the signal. Stage 0 (no money): distribution of each measure by year, and a look-ahead test (measures recomputed with the bars cut at the signal must be equal). Stage 1, two cells fixed before any outcome: «share of coins at a new 24-h high in the last 60 min is in the top fifth of the trailing 90 days → ×0,5» (market bouncing) and «share at a new 24-h low in the top fifth → ×1,5» (market breaking). Verdict by В-267 on K0 and K5N, stops and small minuses as separate lines per year and month; null = the same multipliers permuted within the month, 400 draws. The model block (A3 into the TK-956 step-3 set, Δ AUC per month, stop head and small-minus head) is read only after the two cells. Trials: 2 cells × 2 bases; B3 cluster measures go into a second prereg section.

**2. Squeeze thermometer from all raw breaks (A6, with the A4 table).** It targets the one measured difference between the years, on a sample several times our trade count. Design: engine candidate list with the filters off gives every raw level break; a price-only label per break («+2,5 % before −1 NATR within 60 min») from bars / ticks, each known only 60 min after its break. Gate before any money: the label on the traded subset must reproduce the engine's stops (report the match rate; < 90 % → stop and fix). Thermometer = share of squeezed breaks in the last 7 days (3 and 14 as neighbours, plateau required). Stage 0: does the thermometer of week N predict the trade stop rate of week N + 1 in 2025 and in 2026 separately (rank correlation with a week-block bootstrap)? Only if both years agree — stage 1: top fifth of the trailing 180 days → all sizes ×0,5, В-267 with a null of same-count randomly halved weeks. The time-budget form (halved weeks pay for ×1,25 in the calmest fifth) is a second cell. Weak point named in advance: weeks are few — the check may be blind; power stated before the run.

**3. The clock family: top of the minute, funding stamp, weekend (B5 + B4 + B6).** Almost free: the rows are on disk and the counts are known. Design: first a dissection without money for B5 — entry distance below L at the signal and signal-to-entry delay, second 0–9 vs the rest; if the bunching is engine-made (late release on a closed-minute key), the finding goes to the engine owner as a possible defect before any cell. Then exactly five cells, fixed now: second 0–9 → ×0,5; second 0–9 → skip; entry ≤ 30 min after a 08 / 16 UTC stamp → ×0,5 (the 00 stamp reported separately); weekend → ×0,5; weekend → skip. Each has its opposite (×1,5) as the false− line. В-267 on K0 and K5N; skip = list removal with the level consumed (engine = removal, TK-957); nulls month-stratified. Family size 5 cells × 2 bases stated; P(pass by chance) for the family reported.

**4. Rank target with a strict volume transfer (A1 + B9) — the owner's «баф / дебаф с переносом объёмов».** Design: B9 first — each sign alone (days since the coin's last stop; 3-day rise; 60-min premium), percentile against the trailing 90 days, thirds ×0,5 / ×1 / ×1,5; the month's Σ multiplier is checked equal to the trade count ± 1 %. Then A1: LambdaRank by month queries on the TK-956 step-3 features + the A2 pool-history block, walk-forward by month with the embargo of TK-846, plant gate and shuffle gate before any reading. The model's size map is the same thirds. Verdict by В-267 with the permuted-multiplier null. Headline comparison is three-way: the model's transfer vs the best single sign vs TK-896's hand score — so «the model adds nothing over one sign» is a possible, reportable outcome. No engine run (size is linear). Stops $ and small-minus $ per third are the microscope lines.

**5. Squeezed-out coin → ×1,5 from the price alone (B10).** It widens the only lead that held in both years. Design: on the item-2 table mark each coin's shadow stops; a K0 / K5N trade is boosted if the coin had one in the last 90 days (30 and 180 as neighbours). Stage 0: boosted n per base-year must be ≥ 2 × TK-945 (59 / 37 · 38 / 19), else «мало сделок». Stage 1: ×1,5, В-267, null = same-count random ×1,5 within the month; stops among the boosted vs the base rate as the main count; without the trades that TK-945 already boosted (does the widening add anything new?). Stage 2 only on a pass: with S1 and R30 one by one (В-261). The dd weak point of TK-945 (boosted stops in one drawdown) is reported as max stops in a row and перехай.

**6. Positioning: who is already short (B1 + A8).** A new data family with a clear mechanism, already on disk for 2026. Design: step 0 — publication-lag check of the `metrics` rows against the live API on 20 timestamps; the join uses only rows published before the signal. Step 1 — download 2025 trade-day files (K0 ∪ K5N coins, one zip per coin-day). Step 2 — two budget-neutral cells fixed now: account long / short ratio in the bottom quarter of the coin's own trailing 30 days → ×0,5 and top quarter → ×1,5; the same for the top-trader ratio. The reverse direction is the false− line (TK-905 found that a crowded short side by premium runs). В-267, both bases, both years. Coins without 30 days of history are dropped and counted.

**7. Exit-free two-line labels on every raw break (A4).** The largest change for LightGBM: several times more rows, and labels free of our exits. Design: labels S / R / F as defined in A4, for all raw breaks of 28.06.2025–04.12.2026 (the book era) and, if the bars allow, all of 2025. Features = the TK-956 step-3 set + A3 breadth + A2 pool history (no book). Walk-forward by month, embargo, plant and shuffle gates. Reading 1 (no money): AUC of head S and head R per month vs a one-feature baseline (NATR), on raw breaks and on the K5N subset separately — the model must hold on the traded subset. Reading 2 (money): head S top tenth → ×0,5 and head R top tenth → ×0,5 as two separate cells, В-267. Named in advance: if S and R both stay near 0,5 on the traded subset, the verdict is «at the signal not separable with these families» — a true− with the list of families used.

**Next in line (8–10):** A9 stop taxonomy (a 60-min dissection that feeds items 1 and 2), C3 seller footprint, C8 break into price discovery.

## Not proposed — already tested (В-213)

Liquidation prints around the trade (TK-931 / 934); premium and funding level (TK-905); OI change (TK-894 / 946); spot pair, spot level, leverage coin, spot pierce (TK-911 / 912 / 932 / 933); coin age (TK-957); tick size (TK-869); BTC / ETH (TK-864 / 866); stop list and cooldown by our own outcomes (TK-917 / 919); wall and book shapes at the signal (TK-927 / 930 / 935 / 938 / 940 / 954 / 968); no-progress and breakeven exits (TK-871 / 873 / 914); limit entry ladder (TK-936); add-on lot (TK-953); small-loss cutters (TK-948 / 963).

## Weak points of this list

- Novelty was checked by `kb.py find` on keywords plus a title scan of TK-860…969 by a reader, not by a full-text read of every card. «new» means «no card found».
- TK-956 and TK-968 are still running on their branches; their final feature sets may come to include an idea named here.
- No effect size is claimed anywhere. The ranking is a judgement (оценка), not a measurement.
- 32 ideas at once is a large family. Each test above fixes its cells in advance; the Chronicle should count them as one family per item.
- The count-only checks used entry and signal times of the K5N rows. The bunching at the top of the minute is a fact about timing, not evidence that those trades are better or worse.

## Handoff

- State: document complete; no kb card edited; no run started; srv units `tk-fab-cnt*` finished (transient, nothing left; temp scripts removed).
- For the coordinator: items 1, 3 and 4 need no new data and no engine run (derived cells on trade lists + one pass over minute bars). Items 2, 5 and 7 share one table (raw breaks + price-only labels) — build it once. Item 6 needs a small download for 2025.
- Open checks before any prereg: `/data/bars/m42` coverage for 01.01–27.06.2025; publication lag of the `metrics` files; whether the engine can list raw breaks with all filters off in one run.
