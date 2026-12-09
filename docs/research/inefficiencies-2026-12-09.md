# Inefficiency scout for H-362 — small move, high hit rate, increased size (09.12.2026)

Author: Fable 5.2 high, thread `thr_kkvtiqzqnv` (scout + critic), branch `bb/h-362-fable-v1-thr_kkvtiqzqnv`. Bank row H-362.

Owner 09.12 (verbatim): «нам надо в том числе искать такие "неэффективности" рынка, которые дают возможно немного, но с высоким шансом, и заливать туда повышенные бабки» · «раньше весь рынок абьюзил "гарантированные 0.3%" на биткоине … берешь любой крупный пробой биткоина, ставишь огромное плечо, ставишь лимитки на закрытие до 0.3» · «глобально в канве нашей стратегии» · «если находишь что то - не рубишь гипотезу а развиваешь. отменить гипотезу всегда успеем» · «не важно количество сделок в месяц, но чем больше тем лучше» · «если нет варианта с крупным объёмом - развиваем тему с масштабированием в количество сделок перо монета или на множестве монет» · «на неэффективности натрави фейбла да кажется он сможет помочь».

**What is measured here and what is not.** Section 2 holds event COUNTS only (how often each situation occurs); no return after any event was computed, no parameter was tuned. Every hit rate and move in section 3 is a PRIOR (mechanism, earlier Chronicle entries, market folklore) and is marked so. Nothing in this file is a trading conclusion; the three designs in section 5 are what turns a prior into a number.

## 1. Review of the TK-973 design (before its outcomes were read)

Reviewed: prereg + code on `bb/tk-973-0-3-btc-v1-thr_g2ea8kpg8g` @ db29dcc12 (`kb/task/TK-973.md`, `tools/p42/tk973/`). Sent to the executor `thr_g2ea8kpg8g` by `bb thread tell` at 18:25 UTC (+ one correction at 18:41 UTC). No outcome file was opened.

### What makes a false plus

| # | Problem in the design | Fix |
|---|---|---|
| F1 | **Win rate is not evidence.** A driftless walk takes T before S with probability S / (S + T): T 10 / S 100 → 91 %, T 30 / S 100 → 77 %, with zero edge. The H-362 sign «win rate ≥ 80–90 %» is met by any far stop. | Beside every cell: the walk baseline S / (S + T) and a placebo line (same coin, same grid, non-break minutes matched by hour of day and 60-min volatility tercile, same direction, ≥ 20 per event). Headline = net bps − placebo net bps, CI by bootstrap over event-days. «Every month positive» is read against the share of placebo lines with the same count of positive months. |
| F2 | **Entry at the break print** = a fill inside the sweep that defines the break (look-ahead of one print). A resting stop-market is queued behind the aggressor. | Main row = the worst print with t ≤ t_break + 5 ms; rows + 50 ms and + 250 ms. Side from the store: the tick store v2 keeps the buyer-maker bit (`(off − prev) << 1 \| bm`, `src/breakout/store.rs`); `tk973.py` drops it. A taker long fills on the first print with bm = 0 after the latency. |
| F3 | **Take can fill in the entry sweep**, and the fill-through rule is in float bps: when the limit is off the tick grid (almost always) the rule is «fill at touch». | Take fills only from prints later than entry + 5 ms. Limit = entry·(1 ± T) rounded away to the tick; fill on a print ≥ 1 tick beyond. Immaterial on BTC (tick 0,01 bps), material on coarse-tick coins (tick 1–5 bps against T 10). With quantities (block Q): report the $ traded beyond the limit. |
| F4 | **Stop and time exit fill at the trigger print.** One stop at S 100 costs 3–10 takes, so stop slippage decides the sign. | Stop fill = the worst print in [t_stop, t_stop + 250 ms] as a sensitivity row; book-walk slippage of 1,5 M$ at the stop too, not only at the entry. |
| F5 | **Capacity on the book before the break print** — that liquidity is what the forced flow eats. | Walk the book at the first update ≥ t_break + 5 ms and + 250 ms; report the spread there; state which CHFT timestamp is aligned to the aggTrades time. |
| F6 | **Fee tier.** Amendment A1 (VIP 9: taker 1,7 / maker 0) was added after an outcome was seen; 1,5 M$ per trade does not buy VIP 9 (30 trades × 2 × 1,5 M$ = 90 M$ of 30-day volume → VIP 2–3; the exact table must be taken from the exchange page). | Report gross bps per trade and the break-even round-trip fee per cell; the tier is the one implied by the line's own monthly turnover. Add funding when a hold crosses a stamp. |
| F7 | **Universe look-ahead**: top-10 / top-50 by turnover over the same tick era (and applied back to 2025) selects coins that trended. | Point-in-time rank: month M uses the turnover of the previous 90 days; delisted coins stay in. |
| F8 | **Trials**: 70 cells × 6 definitions × 3 directions × coins × 2 fee rows; «neighbours same sign» is weak because neighbours share the events. | Choose a cell on one era (2025 bars), read it once on the other (2026 prints); a cell picked on both is descriptive. |
| F9 | **Coins are one bet**: breaks cluster in the same minute across coins; H24 ⊂ H12 ⊂ H4 at the same print. | The «summed monthly % across coins» = a capital-constrained portfolio (max concurrent positions, equal notional), with the share of events within ± 1 min of a BTC event, the worst day, stops in one minute; nested definitions are not summed. |
| F10 | **Bar era is optimistic in the break minute** (take from the minute high, stop only on the close, entry exactly at the threshold). | Headline 2025 numbers = bar result × the calbar / tick ratio measured on the tick era, stated next to the number. |

### What makes a false minus

| # | Problem | Fix (pre-declared split, descriptive, not a filter) |
|---|---|---|
| N1 | The owner's «крупный пробой» is a multi-day level; the grid stops at 24 h. | N = 72 h, 168 h, 720 h and the all-time extreme of the loaded history. Counts: section 2 (`d3`, `d7`, `d30`). |
| N2 | HN mixes aged levels (stops accumulated) with trend ladders (threshold set a minute ago). | Split by the age of the broken extreme (< 15 min / 15–60 min / 1–4 h / > 4 h) and by touches (0 / 1 / ≥ 2 within 10 bps). |
| N3 | The forced piece lives in seconds; H = 15 / 60 min dilutes it. | H = 1 / 5 min, T = 5 bps; MFE at 1 s / 5 s = what a 5 ms entry can still take. |
| N4 | No time-of-day / context split. | UTC session (00–08 / 08–13 / 13–21 / 21–24), weekend, ± 10 min around the funding stamp, break through a round number, direction. |
| N5 | Only continuation is priced. The fade is free from the same paths and has a cheaper fee line. | Fade with MAKER entry (limit resting beyond the level before the break, 2 + 2 bps). This is candidate I-03 below. |
| N6 | L30 `born` may be the pivot minute instead of the confirmation minute. | Confirm in the card. |

## 2. Count-only feasibility (no outcomes)

Scripts `tools/p42/h362/count.py`, `liq_count.py`, `summ.py`; srv units `tk-fab-h362-count` (15 min CPU, 1 core, nice 15) and `tk-fab-h362-liq`; results srv `/data/tk-fab-h362/count.json`, `liq.json`. Source: the merged minute bars `/data/bars/m42` (639 coins, 12.12.2024 – 24.11.2026, coins that left the store included) and the TK-931 liquidation hours. Definitions are in the head of `count.py` and were fixed before the run. Columns: mean events per month, 2025 = Feb–Dec, 2026 = Jan–Oct. «Liquid» = coin-months whose previous month had a median daily turnover ≥ 20 M$ (point-in-time; 147 coins a month in 2025, 79 in 2026; all coins 483 / 523).

| Event (both sides summed) | all coins 2025 | all coins 2026 | liquid 2025 | liquid 2026 | BTC 2025 | BTC 2026 |
|---|---|---|---|---|---|---|
| `pdh` + `pdl` — first break of the previous day's high / low | 12 496 | 14 210 | 4 045 | 2 168 | 27,9 | 27,8 |
| `d3` — break of the 3-day extreme, 3-day cooldown | 4 156 | 4 801 | 1 343 | 731 | 9,6 | 9,4 |
| `d7` — break of the 7-day extreme | 1 816 | 2 095 | 587 | 313 | 3,9 | 4,1 |
| `d30` — break of the 30-day extreme | 376 | 506 | 121 | 74 | 1,0 | 1,0 |
| `hc` — hourly close beyond the 24-h extreme, 24-h cooldown | 9 968 | 11 039 | 3 269 | 1 708 | 22,0 | 22,2 |
| `ap` — entry into the 30 bps zone before a 24-h extreme ≥ 4 h old | 32 053 | 30 583 | 8 328 | 4 655 | 78,2 | 77,5 |
| `rn` — a round level not traded for 7 days enters the day's range | 1 384 | 1 327 | 463 | 213 | 0,8 | 1,5 |
| `burst` — minute with range ≥ 100 bps, volume ≥ 10 × normal and ≥ 50 k$ | 110 576 | 121 222 | 35 953 | 19 693 | 10,2 | 6,8 |

**Funding stamps.** The `.m42` funding block covers 12.2024 – 12.2025 and 09.2026 – 24.11.2026 (January – August 2026 is absent; 1 078 102 stamps, 4 coins without any). Over the 14 full covered months, stamps per month (min – max month):

| \|funding\| at the stamp | all coins | distinct coins | liquid coins |
|---|---|---|---|
| ≥ 30 bps | 488 (226 – 944) | — | — |
| ≥ 50 bps | 263 (131 – 465) | 52 (22 – 101) | 86 (24 – 204) |
| ≥ 100 bps | 98 (35 – 252) | — | 33 (7 – 99) |
| ≥ 200 bps | 28 (8 – 99) | — | — |

98 % of the stamps ≥ 50 bps are negative (shorts pay, longs receive). By interval (2025): 4 h 60 %, 1 h 32 %, 8 h 8 %. BTC: none.

**Liquidations** (TK-931 files: 2 033 hours of all coins between 29.06.2025 and 04.12.2026, chosen around P-42 trades — an active-hours sample, 16 % of the calendar; 14 031 M$ of liquidations). Burst = coin × side × calendar minute. The feed carries at most one liquidation per coin per second, so sums are a floor.

| Burst size | bursts in the sample | per sampled hour | floor per month (sample only) | BTC | sell side (longs liquidated) |
|---|---|---|---|---|---|
| ≥ 100 k$ | 16 985 | 8,35 | 980 | 4 003 | 68 % |
| ≥ 500 k$ | 2 584 | 1,27 | 150 | 866 | 71 % |
| ≥ 2 M$ | 514 | 0,25 | 30 | 222 | 80 % |

**CME weekend gap** (perp price at the Friday CME close against the Sunday reopen, US daylight time respected): 102 weekends; \|gap\| ≥ 50 bps — BTC 70, ETH 83; ≥ 100 bps — BTC 48, ETH 70. Per month: BTC 3,0 / 2,1, ETH 3,6 / 3,0.

**Listings**: coins whose first day in the store falls in a month — 9 – 32 a month in 2025, 2 – 14 in 2026. **Delistings cannot be counted from the store**: 99 coins end on the 2025 / 2026 seam of the store (universe change), not on a delisting.

**Other data on disk**: perp tick store 592 coins 12.12.2025 – 07.12.2026 (price, ms, buyer-maker bit, quantity); spot tick store 418 coins 28.06.2025 – 05.12.2026; open interest — not on disk (`/data/tk894/oi` is empty), Binance `metrics` must be downloaded; premium index — single days only; Bybit ticks — deleted 06.12.

## 3. Candidates

Fifteen candidates of the H-362 type inside the breakout canvas. For each: who is forced to trade · prior hit rate and move (NOT measured here) · data on disk · count from section 2 · how it scales. Fees: Binance USDT-M VIP 0, taker 5 / maker 2 bps (taker in + maker out = 7, maker + maker = 4, taker + taker = 10). Size class: L ≥ 500 k$ per trade (BTC / ETH book), M 50 – 500 k$, S 5 – 50 k$.

**I-01 · Approach leg: the last 30 bps before an aged level, exit resting AT the level.** Forced: stop and breakout orders behind the level are known in advance, makers pull quotes in front of it, so inside the zone price is drawn to the level; the exit limit sits where the forced flow arrives, so the exit fills in size as a maker. Prior: on the base-filtered P-42 approaches the level is reached within 60 s in 63 % of zone touches (L-688) and eventually in 92 % of base trades (L-687; with a 4 % stop the walk baseline is 93 %, so only the 60-s number carries information); move 25 – 30 bps, + 23 net on a hit, about − 25 on a miss at a 60-s time stop. Data: tick store, level dumps, TK-849 approach table — all on disk. Count: 4 655 – 8 328 a month on liquid coins (hourly proxy), 78 on BTC, 40 – 65 with the base filters. Scale: count across coins and both sides; entry size S – M (alt book), exit size is not the limit.

**I-02 · Funding stamp capture on extreme funding.** Forced: the paying side of a squeezed coin pays the stamp whatever the price; a position opened seconds before the stamp receives it. The open question is what share of the payment the price takes back right after the stamp. Prior: 30 – 60 % of the payment is kept, hit 65 – 75 %, net + 10 … + 30 bps at \|funding\| 50 – 100 bps against 10 bps of fees. Data: funding stamps with mark price in `.m42` (January – August 2026 to download, small), tick store around the stamps. Count: 263 stamps a month ≥ 50 bps on 52 coins (131 – 465), 98 a month ≥ 100 bps; 86 a month on liquid coins; 1-hour coins give series (32 % of the stamps). Scale: count; size S (squeezed coins), M on liquid ones. The 8 h → 1 h switch after a capped stamp is an exchange rule and marks the coins in advance.

**I-03 · Pre-stamp drift and post-stamp reversal.** Forced: payers close before the stamp, receivers enter before it and leave after it. Prior: hit 55 %, move 10 – 30 bps, net about + 2 bps. Same data and the same run as I-02 (the price path from − 30 min to + 30 min by funding bucket). Count: 488 a month ≥ 30 bps. Size S – M. Earlier: H-200 (± 30 min around funding as a pump signal) «не работает» — a different question; H-342 (funding clock for P-42 entries) postponed.

**I-04 · Liquidation cascade snap-back.** Forced: the liquidation engine sells at market regardless of price; when the prints stop, the overshoot has no seller behind it. Entry: after 2 – 5 s without a new liquidation print, or a maker limit resting below during the burst; exit maker. Prior: hit 55 – 65 %, move 15 – 40 bps, net about + 2 bps (wide). Data: CHFT liquidation hours (2 033 on disk, the rest of the tick era to download), tick store. Count: ≥ 980 bursts a month ≥ 100 k$, ≥ 150 ≥ 500 k$, ≥ 30 ≥ 2 M$ (BTC ≥ 13) — a floor from the sampled hours; bar proxy `burst` 19 693 – 35 953 a month on liquid coins. Scale: count, and size grows with the burst (M – L on BTC). Earlier: liquidation features as filters of other strategies failed (H-082, H-189, H-309, H-310); the stand-alone fade was never measured (H-077 dropped without a run).

**I-05 · Stop-run fade with maker entry.** Forced: stop buyers above a ceiling; once they are filled nobody is left to buy. A limit resting 10 – 20 bps beyond the level before the break sells into them; exit maker at the level. Prior: hit 55 – 60 %, move 10 – 20 bps, fees 4 bps, net about − 2 bps (− 5 … + 3) with a fat tail on real breaks. It is the mirror of TK-973 and is already asked there (N5). Count: the break events — 2 168 – 4 045 a month on liquid coins (`pdh` + `pdl`). Size S – M.

**I-06 · Retest after a break, maker entry.** Forced: old stops are gone, breakout buyers defend the level on the first return. Limit at the level, take + 10 … 20 bps. Prior: hit 55 – 60 %, fees 4 bps, net about 0 (− 4 … + 5). Count: a share of the break events (not counted — needs the path). The development path of TK-973 if the taker entry fails on fees. Size S – M.

**I-07 · Calendar levels: first break of the previous day's / 3-day / 7-day / 30-day extreme.** Forced: stops and breakout bots keyed to these levels. This is the count layer of TK-973 across coins (its N1). Prior: unknown; the gross edge should grow with the size of the level. Count: 2 168 – 4 045 a month on liquid coins for the previous day, 313 – 587 for 7 days, 74 – 121 for 30 days; BTC 28 / 4 / 1 a month. Size S – M on alts, L on BTC.

**I-08 · CME weekend gap on BTC / ETH.** Forced: funds and basis traders re-hedge at the Sunday reopen; the gap tends to close. Prior (market folklore, not measured here): closes within the week in 60 – 75 %, move 50 – 100 bps, adverse path unbounded without a stop, net about + 15 bps (− 20 … + 35). Data: minute bars on disk. Count: BTC 3,0 a month ≥ 50 bps, ETH 3,6. Scale: size only — class L, the one candidate that takes 1,5 M$ per trade; count cannot grow.

**I-09 · Round-number magnet and stop pool.** Forced: take-profits rest just before a round price, stops just beyond it. Prior: + 3 … 8 pp over the walk baseline, move 10 – 20 bps, net about + 1 bps. Count: 213 – 463 fresh round levels a month on liquid coins; BTC 1 – 1,5 on the coarse grid. Best used as a split of I-01 / TK-973 (N4), not as a line of its own. Earlier: H-199, H-237 «не работает» for other questions (pump signal, take targets).

**I-10 · Hour / 4-hour / day close beyond a level.** Forced: bots that act «on bar close» fire in the first seconds of the new bar. Prior: hit 52 – 55 %, move 3 – 10 bps, below the 7 bps of fees → net negative on majors. Count: 1 708 – 3 269 a month on liquid coins, BTC 22. Size M – L. Low.

**I-11 · Liquidation band after a leveraged break.** Forced: longs who bought the break with 20 – 50× are liquidated 2 – 5 % lower; a return into the band pushes through it. Prior: hit 55 – 60 %, move 30 – 100 bps. Data: open interest is NOT on disk. Count: not available. Same idea as H-352 (postponed) as a stand-alone small take. Low readiness.

**I-12 · Delisting notice.** Forced: every holder must be out by the settlement; makers leave. Prior: unknown; the measurable part (capped funding until settlement) is inside I-02. Announcement times are not on disk and the store cannot count delistings. Low readiness.

**I-13 · Spot leads the perp through the mark price.** Forced: liquidations and mark-triggered stops follow the index. Prior: the lead is milliseconds and about 1 bps (H-179: + 0,6 bps, below costs). Data on disk (418 coins in both stores). Low.

**I-14 · First hours of a new listing.** No forced side identified beyond the exchange price cap; H-191, H-259 «не работает». Count: 9 – 32 a month in 2025, 2 – 14 in 2026. Low.

**I-15 · Binance break leads the same level on Bybit.** Forced: Bybit stops behind the level fire after Binance's. Bybit ticks are not on srv. Prior: a speed game against co-located firms. Low.

## 4. Ranking

Key = the owner's «hit rate × move × trades per month after fees» with the losing side included: prior net bps per trade × trades per month (bps-trades a month, per unit of notional). All inputs except the counts are priors; the order is a queue for measurement, not a result.

| Rank | Candidate | Prior hit | Net on hit / on miss, bps | Prior net per trade, bps | Trades a month (count) | Key | Size | Ready on disk |
|---|---|---|---|---|---|---|---|---|
| 1 | I-01 approach leg | 63 % in 60 s | + 23 / − 25 | + 5 (− 5 … + 12) | 4 655 liquid · 40 – 65 with base filters | 23 000 · 200 – 330 | S – M | yes |
| 2 | I-02 funding stamp capture | 65 – 75 % | + 25 / − 25 | + 10 (0 … + 30) | 263 (≥ 50 bps) | 2 600 | S – M | yes (8 months of stamps to download) |
| 3 | I-04 liquidation snap-back | 55 – 65 % | + 20 / − 25 | + 2 (− 5 … + 10) | ≥ 980 | ≥ 2 000 | M – L | partly (hours to download) |
| 4 | I-03 pre-stamp drift | 55 % | + 15 / − 15 | + 2 (− 5 … + 8) | 488 | 1 000 | S – M | with I-02 |
| 5 | I-09 round-number magnet | walk + 3 … 8 pp | + 10 / − 15 | + 1 (− 3 … + 5) | 213 – 463 | 200 – 460 | M – L | as a split |
| 6 | I-08 CME weekend gap | 60 – 75 % | + 70 / − 100 | + 15 (− 20 … + 35) | 6,6 (BTC + ETH) | 100 | L | yes |
| 7 | I-06 retest, maker entry | 55 – 60 % | + 11 / − 14 | 0 (− 4 … + 5) | share of 2 168 – 4 045 | ≈ 0 | S – M | from TK-973 paths |
| 8 | I-05 stop-run fade | 55 – 60 % | + 11 / − 19 | − 2 (− 5 … + 3) | 2 168 – 4 045 | < 0 | S – M | asked in TK-973 (N5) |
| 9 | I-07 calendar-level break | — | — | unknown; TK-973 decides | 2 168 – 4 045 | — | S – L | asked in TK-973 (N1) |
| 10 | I-10 bar-close flow | 52 – 55 % | + 3 / − 12 | − 4 (− 6 … + 2) | 1 708 – 3 269 | < 0 | M – L | yes |
| 11 – 15 | I-11, I-12, I-13, I-14, I-15 | — | — | — | not countable or below costs | — | — | no |

Two notes on the order. I-08 is low by count but is the only one of class L: per trade it takes what 30 – 70 alt trades take. I-01 is first by count, but its prior edge is the thinnest of the top three and rests on in-sample numbers of the base — its measurement must carry the placebo from the first row.

## 5. Measurement designs for the top three (count-only until a prereg is filed)

**D-1 · I-01 approach leg.** Events: every first touch of the zone Z = 10 / 20 / 30 / 50 bps before a live level, both sides (floor → short, ceiling → long), two level definitions — the P-42 detector (`levels-dump`, the TK-973 keys) and the 24-h extreme ≥ 4 h old; universe = point-in-time top-50 by 90-day turnover plus the base-filtered coins as a separate line; tick era 12.12.2025 – 07.12.2026 on exact prints with the side bit, 2025 on minute bars as the second era. Entry: taker at the first own-side print ≥ 5 ms after the touch. Take: maker limit at the level + 0 / 2 / 5 / 10 bps beyond it, tick-rounded, filled only by a print ≥ 1 tick through; report the $ traded through it. Exits otherwise: time stop 30 / 60 / 120 / 300 s and a hard stop 20 / 30 / 50 / 100 bps, market, worst print in 250 ms. Placebo, mandatory: the same coin and minute-of-day pool, moments with the same 60-s move toward a virtual line Z away where no level exists (momentum-matched), ≥ 20 per event. Read: P(level reached within τ) minus placebo; net bps minus placebo net bps with a bootstrap over event-days; per-month table; walk baseline S / (S + T) beside each cell; the cell is chosen on one era and read on the other. Capacity: book walk of 50 / 250 / 1 500 k$ at the entry on a sample of 100 events (TK-973 `book.py` after its F5 fix). Known before the run: L-687, L-688.

**D-2 · I-02 funding stamp capture (carries I-03).** Events: every stamp with \|funding\| ≥ 30 bps from the `.m42` funding block (download the missing January – August 2026 rates first), buckets 30 – 50 / 50 – 100 / 100 – 200 / ≥ 200 bps × interval 1 h / 4 h / 8 h. Side = the receiver (long when funding is negative). Entry: taker at the first own-side print at T − 60 s / − 10 s / − 2 s. Exit: taker at T + 16 s / + 60 s / + 300 s, and a maker variant (limit at the entry price, else taker at the time stop); the exchange may book the stamp up to 15 s late, so exits before T + 16 s are a flagged row. Result per trade = funding received on the mark price + price move − fees (10 or 7 bps). Placebo: the same coin and the same clock offsets at T ± 30 min of the same day (no payment) — the stamp path minus the placebo path is the price give-back. Read: share of the payment kept, net bps and hit rate by bucket, bootstrap over coin-days, per-month table (every covered month), worst trade; I-03 from the same paths (− 30 min … − 5 s leg and the first 5 min after the stamp, no payment taken). Capacity: $ within 10 bps of the best price at T − 2 s for 100 sampled stamps (CHFT book). Trials = 3 entries × 3 exits × 2 exit kinds × 4 buckets = 72; choose on 2025 (bars, minute resolution: T − 1 min close → T + 1 min open) and read on the tick era.

**D-3 · I-04 liquidation snap-back.** Data first: download the CHFT liquidation hours for the whole tick era (the 2 033 hours on disk are a selected sample); causal clock = `recv_ms` + 5 ms (the feed arrives ≈ 130 ms after the trade). Events: coin × side × rolling 10 s with liquidated notional ≥ 100 k$ / 500 k$ / 2 M$ (a floor: one print per coin per second), split by «the burst started with a pierce of a level» (P-42 level or 24-h extreme — the canvas) against not. Direction: fade (buy after longs are liquidated). Entry: (a) taker at the first own-side print after 2 s / 5 s without a new liquidation print; (b) maker limit resting 0,25 / 0,5 of the burst range beyond the last print, cancelled after 10 s. Take: maker + 10 / 20 / 30 / 50 bps (tick rule as in D-1); stop 30 / 50 / 100 bps; time 1 / 5 / 15 min. Placebo, mandatory: `burst` minutes of the same coin with the same range and volume tercile and NO liquidation print — separates forced flow from plain volatility. Read: net bps minus placebo, bootstrap over event-days, per month, by burst size (does the edge grow with the forced $), worst trade, stops in one minute across coins (one market drop = one bet). Capacity: book walk at the entry for 100 sampled bursts per size class.

Common to the three: no engine run, one core, units `tk97x-*` of the executor; a prereg (`chron.py psec add --prereg`) before the first outcome; a critic before anything goes to the owner; the TK-973 fixes F1 – F10 apply as written.

## 6. Handoff

- Done: TK-973 design review sent and accepted by the executor (its card section «Critic FIX … accepted», commit 0a6f965cf on its branch); counts run; 15 candidates ranked; three designs; bank rows added (ids in the last line of this section).
- Disclosure: after the review was sent, one line of TK-973's pre-critic smoke run became visible in its card (BTC, old rules, upper bound: every cell negative at VIP 0, gross edge + 0,8 bps at H1 … + 5 bps at H24). It was not used in the review; it is the reason I-07 says «grows with the size of the level».
- Not done: no outcome of any candidate was measured; fee tiers above VIP 0 were not taken from the exchange page; delisting and open-interest candidates have no count.
- Next (coordinator): pick which of D-1 / D-2 / D-3 runs after TK-973 v2; D-2 is the cheapest (stamps and ticks on disk, one small download) and independent of TK-973; D-1 reuses TK-973's event and placebo code.
- Bank rows (status new, found by «Fable 09.12», children of H-362): H-363 = I-01 approach leg · H-364 = I-02 + I-03 funding stamp · H-365 = I-04 liquidation snap-back · H-366 = I-08 CME weekend gap.
- srv: `/data/tk-fab-h362/` (scripts, `count.json`, `liq.json`, logs); both units finished and collected; nothing left running.

