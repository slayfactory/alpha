# TK-1037 protocol DRAFT: event-driven retests (H-375 event part, H-401, the event sensors of the H-375 notes)

Status: **DRAFT, not frozen, not in the Chronicle** (no `psec add` yet). It becomes a prereg only after the critic reads it (RULEBOOK §2) and after the open items of §13 are closed. Language: English; the owner's words in Russian inside «…».
Family split (Split 2 of 2 by family): this file = the EVENT family (a sensor read on the tape at the retest decides). The FIXED family (distance % / NATR / time window; entries, adds, re-entries) is TK-1036 and is not written here. Both families run on the same 367 retests and the same arms, so the two are compared side by side («то есть разные»).
Labels: every count below is **measured, seen data** from the files named; nothing here is a model unless marked. No label of this draft was looked at together with a sensor value: the visibility probe (§5) wrote no outcome column, and the thresholds of §6 were fixed from the label-blind distributions of the sensors.

## 1. His words, our definitions (RULEBOOK §2)

| his word (verbatim) | our definition | decides? |
|---|---|---|
| «ретесты как раз надо посчитать не только фиксированные но и ивен дривен. то есть разные» (12.12) | two families on the same rows: fixed (TK-1036) and event-driven (this file); same 367 retests, same arms, same metric set | yes: the family split and the shared rows |
| «для ретестов на время можно выключить или ослабить выход по возврату за уровень» (12.12) | arm K = the return exit (rt, rf 0,2 / rk 1) off or loosened during the retest window. Here the sensor decides when it is off (a gate); the unconditional off / wider rf / longer rk variants are the fixed family's | yes for arm K; the sensor gate is my addition |
| «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков» (12.12) | the VESSELS row of §2: wins up, small minuses down | yes: the row |
| H-375 note (coordinator, 12.12): «taker-flow burst or fade, volume spike, book wall at the level, liquidation burst, cross-exchange spread collapse, alt-market move» | seven tape / stream sensors (§6) + the wall (needs data). «alt-market move» = BTCUSDT 5-minute move: **my definition, he did not say BTC**; «cross-exchange» = no other venue is stored, the spot-perp gap is the only seen proxy | partly mine |

## 2. VESSELS row (guidance, В-282)

| field | content |
|---|---|
| vessel | WIN (long profit) up, SM (small minuses) down; stops only as the price of a wrong «held» call |
| reason | the retest of a broken level shows on the tape whether buyers come back: where the taker flow into the band fades or sells hit it, the price falls again and the short kept or added there keeps the fall that the return exit cuts; where a buy burst, a short-liquidation print or a market bounce comes with it, the level is being taken back and the short stays out or exits |
| size of the move | **не посчитано** (pp a month needs the arm vectors of §10; the count is step 0 of the run, about 15 min on srv, model) |
| ceiling | **не посчитано**, counted pieces only: 367 retests of 615 base trades (held 334, failed 33); 72 retests start while our trade is open (68 held, 4 failed; exit kinds rt 27, trail 45), 295 after our exit (266 held, 29 failed); 117 last under 1 s (113 held, 4 failed). The never-errs ceiling of arms K / A is the first table of the run (`affected.py` style), before any sensor is read |
| opposite direction | every sensor is read both ways in the same pass: «fire = act» and «fire = stay out» (the ↑ and ↓ signs of §6; the complement set is counted too) |
| data that sees the object | taker side on the tape: seen (§5); coin liquidations: seen on 304 of 367; BTC tape: seen; the book wall: **not seen** (needs data, §5.2) |
| tail read | the keep / add arms keep the base 2,5 % stop; the tail that hurts is the failed class: r4_max of the 33 failed up to +27,9 % (3 of 33 ≥ +25 %, TK-1029); MFE / MAE of the arms at the stop distance are in the report (VESSELS §6, TK-1026) |

## 3. Question and decision

- The question: at the moment the price re-enters the band of a broken level, does the taker flow / volume / liquidation print / BTC move of the last 10–300 s separate the retests that hold (the price turns down) from the ones that fail, and the ones that go on to fall far, **better than the price-only twin of the same count**?
- If «yes» (a lead, §11): the flag becomes the gate of the keep (arm K) and add (arm A) actions of the fixed family; the next step is its own money read on days not yet seen.
- If «no» at this definition: «not distinguishable (sees ≥ X)» with the smallest visible effect of §9; the nearest sensor and the sensors that need other data (§5.2) are developed next.
- If «unclear»: the data that would make it clear is named (§5.2, the L2 wall, the 63 missing liquidation hours). Nothing closes (В-282).

## 4. Thesis and refutation

- Thesis (one line): **we see the taker-flow, volume, liquidation and BTC state in the 10–300 s up to the band entry of a retest → we keep or add the short when the flag says «held-likely» and stay out when it says «failed-warning» → money comes from the long profit the return exit cuts (TK-1029: after an rt exit followed by a held retest the 24 h minimum from our exit fill was −14,9 / −9,3 / −5,8 % at p25 / median / p75) without paying the failed tail.**
- H1: at least one sensor, at its frozen threshold, moves the failed share (or the FALL4 share) of its flagged set beyond the shuffle noise of §10 in the pre-registered direction, in both years, and beyond its price-only twin of the same count.
- Shown wrong **at this definition** by (a label of the reading, not a closure): no sensor reaches p ≤ 0,20 in its direction on either label, or every sensor that does is matched by its twin at the same count. The size the bar can see is in §9; below it the label is «not distinguishable», not «no effect».
- The time-in-band reference of TK-1029 (not causal at t_in, so it is a yardstick, not a competitor): a 60 s cutoff loses 21 held for 9 failed caught (2,3 : 1), 30 s loses 59 for 14 (4,2 : 1); a random flag loses about 10 held for 1 failed caught (334 : 33).

## 5. Data

**Sheet.** Tick store (the proven store, `ev_tape.Store.span`, no `--store-verify`, no zip check; days ≥ 14.11.2026 never opened): 2025 `/data/tk904/w/ticks`, 2026 `/data/p42-tk599/tick-store`; liquidations `/data/tk931/liq/all` (2 033 hour files of CHD, event clock E; from 14.04.2026 E = T + 1,0 s median); spot `/data/spot/tick-store` (map `/data/spot/list/map.tsv`). Retests: `kb/task/TK-1029/retests.csv`, 615 base trades (TK-1024 cell `x_e25_cn`), 367 retests with `t_in` from 01.08.2025 13:57 UTC to 13.11.2026 10:53 UTC; 210 coins (most: 4USDT 9, PIPPINUSDT 8), 252 days (most 5 in a day); 2025: 124 held + 16 failed = 140, 2026: 210 held + 17 failed = 227; failed on 31 coins (4USDT 3). Per month 8–44 retests. The probe: `kb/task/TK-1037/visibility.csv` (367 rows, **no outcome column**), one srv process, 71 s, 1,8 GB RAM peak (first probe); code `/data/tk1037/code/probe1037b.py` (one-off, not in the branch; the run script of §10 re-derives every column and must reproduce the counts below).
Raw series looked at: last-10-s prints per retest min 8 / median 178 (11 retests under 20 prints, flow share on them is noisy), last-60-s min ≥ 20; BTC 5-min prints median 4 201.

### 5.1 What our data SEE at the 367 retest moments (measured)

| sensor | feed | seen on | what the count says |
|---|---|---|---|
| taker-flow burst / fade, volume spike, wave fade | aggTrades with taker side (`taker_buy = is_buyer_maker == 0`), ms stamps (up to 100 ms before the last fill, so no claim inside 100 ms; windows here ≥ 10 s) | **367 / 367** (tape ok every retest, hour baseline from 2 664 prints up) | seen |
| liquidation burst (coin) | CHD liquidation prints, E clock, hour files in the store | **304 / 367** (2025: 119 of 140, 2026: 185 of 227); 63 retests have an hour file missing (the store holds the hours of the base windows only) | seen on 304; 63 need hour files (§5.2) |
| alt-market move (BTCUSDT) | BTC tape | **367 / 367** tape; 357 values at the probe window (10 empty first seconds, fixed at the run) | seen |
| spot-perp gap (the only seen proxy of «spread collapse») | spot tape + perp tape | spot pair for **141 / 367** coins; a spot print inside 10 s before `t_in` for 117; the basis at `t_in` and 60 s earlier for 114 | **seen thin**: 114 retests, about 10 of the 33 failed expected; descriptive column only, not in the grid |
| book wall at the level | L2 | **0 / 367** stored: `/data/book-keep` = best bid / ask only, ±60 s around paper-bot events, days 05, 06, 09.12.2026, after every retest (last 13.11.2026) | **not seen** (§5.2) |
| open interest as a timer | 5-min grid, delivered 346–388 s after its stamp (TK-986) | the newest OI bar delivered at `t_in` is 6–11 min old; 300 of 367 retests start within 360 s of the break, so for them it predates the break itself | **not seen** at the needed time (§5.2) |
| other exchange, order stops, per-order queue | nothing stored | 0 | not seen |

### 5.2 «Needs data» list (not in the grid)

| sensor | what is missing | cost to get it (model unless marked) |
|---|---|---|
| **ask wall at the level (T8)**; H-401 stop behind an ask wall | L2 book. Vendor CryptoHFTData diff replay, warm from t − 90 min, extractor `tools/p42/tk930/extract.py` + `l2.Book` (29 / 29 checkpoints exact, TK-930), key file on srv. From 28.06.2025; the retests start 01.08.2025, Aug 2025 → May 2026 usable (a broken hour = one 60–120 s reconnect), Jun → Dec 2026 clean (TK-952) | TK-930 spent 22,5 GB raw for 1 734 events = **≈ 13 MB an event** (measured there; all raw deleted after extraction). T8 = 367 events ≈ 4,8 GB; H-401's first count = 42 stops + 239 small minuses (rt exits at a loss; TK-1029 exit kinds) = 281 events ≈ 3,7 GB; union ≈ 650 events ≈ 8,4 GB transient. srv free 50 GB today (`df`, measured). About 5 % of events lost to chain gaps / provider 404 (TK-930: 91 of 1 825). **Wall time per event is not in the TK-930 card: measure on 20 events before the batch** (open item). No purchase; a per-event definition for an ASK wall at L .. L × 1,005 (TK-930 was a bid wall at L) is new code |
| liquidation burst on the 63 missing retests | the CHD hour files of those retests (≤ 2 per retest) | ≤ 126 files × 2–3 MB ≤ 0,4 GB (sizes: TK-986); key on srv. After it the population is 367 and T7 is re-counted |
| spot-perp gap on 253 retests | 226 retests are on coins with no spot pair (162 of 539 coins have none, TK-986); of the 141 with a pair, 27 lack a two-time basis (no spot print in the last 60 s) | cannot be bought: no spot pair exists. For the 141 with a pair: nothing to get, the count is thin by itself |
| open interest at retest speed | a live OI stream (forward only; collectors stopped 09.12) | not buyable for history; forward-only collector restart (owner's word, `systemctl start collect-binance`) |
| other exchange / cross-exchange spread | any second venue's tape | not stored; Binance-only for П-42 (RULEBOOK §2); a purchase is the owner's decision (not proposed here) |

## 6. What is frozen

**Retest and label (TK-1029 definitions, unchanged, `tools/p42/tk1029/retests.py`).** Break = first tick ≤ L × 0,99 within 60 min of the lot-0 fill; band = [L × 0,997 ; L × 1,005]; **retest moment `t_in`** = first later tick ≥ L × 0,997 within the same 60 min; held = the price falls 0,3 % below the running peak before it goes above L × 1,005; failed = above L × 1,005 first. Population = 334 held + 33 failed = **367**; the 248 others (176 no break, 72 break without return) are not retests.
**Primary label FAILED:** 33 / 367 = 9,0 %. **Secondary label FALL4** (fixed here from the marginal count, blind to every sensor): the minimum price in the 4 h after the retest peak is ≤ −5 % of the peak (`r4_min` of `retests.csv`): **159 / 367 = 43,3 %**. The mechanism fixes the FALL4 direction as the mirror of the FAILED direction (a held-likely flag raises FALL4, a failed-warning flag lowers it). FALL4 is a window extreme, not path-aware (it ignores a stop hit on the way); the money stage is path-aware.
**Causality.** Every window ends at `t_in` inclusive (the band-entry print); nothing after `t_in` enters a sensor, because the class is decided after it. Retests that last under 1 s (117) cannot be acted on in the moment; the arms see them through the 4 ms delay (§7) and they are a separate column.

**Sensors (the variants table, columns in trade order: sensor · feed · window · threshold · direction · flagged n of 367 · twin).** Taker buy = `is_buyer_maker == 0`; notional = price × quantity; N10 = notional in (t_in − 10 s, t_in]; b_pre = mean notional per 10 s in [t_break − 3 600 s, t_break − 60 s] (the coin's normal before the break wave, not before the retest, because the break itself is in the hour before the retest); wave peak = the largest 10-s bin of notional in [t_break − 60 s, t_in], bins aligned at t_break − 60 s.

| id | sensor | window | threshold (round number from the label-blind distribution) | direction (mechanism, fixed before the run) | flagged n (2025 / 2026) | twin of the same count |
|---|---|---|---|---|---|---|
| T1 | volume spike | last 10 s | N10 / b_pre ≥ 20 | **two-sided, no sign from mechanism**: 32 of its 66 also have sell-dominated flow (T4), so a spike here is mostly a sell flood | 66 (24 / 42) | top-n by pre-break 1-h range `range_pre_bps` (coin volatility) |
| T2 | retest fades against the break wave | last 10 s | N10 / wave peak ≤ 0,10 | failed ↓, FALL4 ↑ (the retest has no volume next to the break) | 93 (36 / 57) | bottom-n by `ret10` (the 10-s price change into the band) |
| T3 | taker-buy burst | last 10 s | buy share of N10 ≥ 0,85 | failed ↑, FALL4 ↓ (buyers lift the offers into the broken level) | 83 (31 / 52) | top-n by `ret10` |
| T4 | taker-sell fade (the buyers dry up, sellers hit the bids) | last 10 s | buy share of N10 ≤ 0,25 | failed ↓, FALL4 ↑ | 70 (20 / 50) | bottom-n by `ret10` |
| T5 | market up | 5 min | BTCUSDT price change over 300 s up to `t_in` ≥ +10 bps | failed ↑, FALL4 ↓ | 55 (23 / 32) | top-n by `ret10` |
| T6 | market down | 5 min | BTCUSDT change ≤ −10 bps | failed ↓, FALL4 ↑ | 85 (34 / 51) | bottom-n by `ret10` |
| T7 | short-liquidation print on the coin (forced buy: side BUY) | 300 s | ≥ 1 print with E in (t_in − 300 s, t_in]; population = retests with both hour files present | failed ↑, FALL4 ↓ | 70 of 304 (34 / 36 at the probe: 2025 and 2026 of the stored hours) | top-n by `ret10` inside the 304 |

Flag counts overlap: T1 ∩ T4 = 32, T2 ∩ T3 = 40, T3 ∩ T4 = 0, T5 ∩ T6 = 0, T1 ∩ T2 = 0 (`visibility.csv`); rank correlations: volume ratio vs wave ratio 0,79, volume ratio vs buy share −0,62, buy share vs `ret10` 0,66, BTC move vs the rest ≤ 0,15. The sensors are therefore **not independent**: T1–T4 are about two features (how much and who), read as separate trials; a pair or a stack of sensors is not a variant (RULEBOOK §3, T27).
**Price-only twins** (RULEBOOK §1: «its twin by price alone»): `ret10` = price change over the last 10 s up to `t_in` (the rise into the band); `range_pre_bps` = the coin's pre-break 1-h high-low range. A sensor is read against its twin at the same n.
**Thresholds are fixed once, here, from the label-blind distributions** (quantile of the sensor over the 367, rounded: volume ratio N10 / b_pre q50 4,6 / q80 18,4 / q90 28,3 (threshold 20 = q82); buy share q80 0,86 (0,85 ≈ q78); wave ratio q25 0,10). No neighbour is run unless a sensor reaches «partial» or better (§11); then loose / strict neighbours (flagged ≈ 30 % / ≈ 12 %) are read and counted.
**Arms (interface with TK-1036).** The flags are columns appended to the retest table. Money stage: arm K (keep the short through the return exit; the 72 retests that start while the trade is open) and arm A (enter or add a short at the retest; the 295 that come after our exit); P&L vectors per retest are produced by the fixed family with the engine fills, the 2,5 % base stop, the base trail and ladder. **The arm definitions are TK-1036's; names and exit rules are reconciled at the critic step (§13 item 1); a conflict is an amendment, not a silent change.** This draft pre-registers only the flag side and the reading.

## 7. Metrics

Stage A (label separation): counts only: n flagged, failed in flagged, held lost, failed caught, ratio held lost : failed caught beside the time-cutoff yardstick, FALL4 count, per year, shuffle p, twin count; windows means (r4_min / r24_min / r4_max) as descriptive columns with the sum without the top 3. No median, no mixed mean.
Stage B (money): fee Bybit VIP 3 futures maker 1,4 / taker 3,5 bps per leg by order type, the 10 % rebate where the engine applies it; slip 1 bp, delay 4 ms headline; deposit $500, position = deposit, no leverage (to confirm with TK-1036); P&L in simple returns (short = 1 − c1/c0). Window: all retests 01.08.2025–13.11.2026, per year and per month, pooled as an extra column. First number **перехай** (max days to a new P&L high; day axis = exit day, named) of the base **plus** the arm set against the base; beside it DD $ and %, WR, Sharpe, max stops and minuses in a row, n of each, R:R, stops n·$, small minuses n·$, wins n·$, NET, avg win / avg loss each with its count, the sum without the top 3 / best month / best coin; monthly table with months ≥ 3 %; a skip filter judged by stop enrichment (stops cut % against trades cut %). Money headline = month % of the whole deposit; leverage rows only on request.

## 8. Trial budget

Counted from now: 8 flags (T1 twice, one per sign, T2–T7 once) × 2 labels (FAILED, FALL4) = **16 stage-A readings**; stage B = 8 flags × 2 arms = **16 readings**; neighbours of a partial-or-better sensor ≤ 2 each = ≤ 16. **Maximum 48 cells.** The counter is printed beside every table; Holm and DSR are printed as info columns over the 16 + 16 readings, never as the reason to drop (В-282). Discarded variants and chat sketches count: none so far except the two probe versions (the first used a baseline that contained the break wave; the second moved it before the break; no label was read in either).

## 9. What the bar can see (written before the run)

Day noise: the unit is a day for money (day-block bootstrap, 7 days); for the labels the unit is the retest and the bar is the shuffle below. Exact one-sided 5 % counts (hypergeometric on the 367 with 33 failed / 159 FALL4; the stratified shuffle of §10 gives nearly the same):

| sensor (n flagged) | expected failed | failed count the bar needs, in the pre-registered direction | FALL4 expected | FALL4 count needed |
|---|---|---|---|---|
| T1 (66, two-sided 2,5 % each way) | 5,9 | ≥ 11 (17 %, lift 1,85) or ≤ 1 | 28,6 | ≥ 37 or ≤ 21 |
| T2 (93) ↓ | 8,4 | ≤ 4 (4 %) | 40,3 | ≥ 48 (52 %) |
| T3 (83) ↑ | 7,5 | ≥ 12 (14 %, lift 1,61) | 36,0 | ≤ 28 (34 %) |
| T4 (70) ↓ | 6,3 | ≤ 2 (3 %) | 30,3 | ≥ 37 (53 %) |
| T5 (55) ↑ | 4,9 | ≥ 9 (16 %, lift 1,82) | 23,8 | ≤ 17 (31 %) |
| T6 (85) ↓ | 7,6 | ≤ 3 (4 %) | 36,8 | ≥ 44 (52 %) |
| T7 (70 of 304, 29 failed) ↑ | 6,7 | ≥ 11 (16 %, lift 1,65) | not computed (FALL4 count of the 304 not read) | at the run |

Per year the bar needs lift ≈ 2–2,7 (2025: 16 failed, a 30-retest flag needs ≥ 7 of 16; 2026: 17 failed, ≥ 6). Arm K has 72 retests with **4 failed**: the failed label sees nothing there (the lower tail cannot reach 5 %); arm K is read by money only. Arm A: 295 with 29 failed, a flag of 88 needs ≥ 14.
**Expected unclear, written before the run:** the failed label sees only ↑ lifts ≥ 1,6–1,9 and ↓ cuts of 60–70 % of the failed in the flag; the ↓ sensors (T2, T4, T6) are close to blind on FAILED and are read mainly on FALL4 (bar ≈ 9–12 points of 43 %) and on money. A smaller effect than these is invisible to this draft, not absent.
**Dumb rules beside:** a random flag of the same n (the shuffle null); the price-only twin of the same n; «act on every retest» (base rate 9,0 % failed, 43,3 % FALL4); the time-in-band cutoff yardstick (§4).

## 10. Analysis plan

0. **Gate 0 (before any sensor is read):** reproduce `retests.csv` from the store: 334 held / 33 failed / `t_in` equal for all 367 (reconciliation with the reference, RULEBOOK §3); reproduce the flag counts of §6 (±3 on T5 / T6 because the BTC window is widened to t_in − 330 s; every other count equal); a smoke slice on two months (2025-10, 2026-03) first. Then the ceiling table of arms K / A (`affected.py` style): the never-errs gain of each arm per retest, per year, per month.
1. **Stage A, label separation (all 367, no engine).** Per sensor and label: counts of §7, direction as frozen, the **shuffle noise bar**: permute the sensor flag over the retests **within month strata** (16 months; the flagged count per month is kept, so volatility regimes and 10.10.2025-like days stay inside their month), 10 000 shuffles; statistic = failed count (FALL4 count) in the flagged set; p one-sided in the frozen direction (T1 two-sided); the shuffle 5 / 50 / 95 % are printed. Then the twin at the same n, then year-by-year sign, then the sum without the most frequent coin and the best month.
2. **Stage B, money (flags × arms).** For each flag and arm: the action set (↓ sensors: flagged; ↑ sensors: not flagged = «skip the flagged»; T1: both) against (a) the same-count month-stratified null, 400 draws, `tools/p42/affected.py` (import, never copy), (b) the twin's action set, (c) «act on all». Rank by affected Δ − null p50, not raw $; read on 2025, check on 2026, and the reverse; «мало сделок» = < 20 affected setups a year (arm K will be pooled by years because of it). Three stages of a rule (RULEBOOK §3): alone on the base, then + each lever of the ledger (far take, insurance stop), then combinations only if a sensor reached «partial» or better (trials counted).
3. **Info columns:** Holm and DSR over 16 + 16; Wilson intervals on shares; day-block bootstrap (7 days) on stage B money.
4. **Unseen days:** days ≥ 14.11.2026 stay closed for this task: at 367 retests in 16 months a 27-day window holds about 21 retests and about 2 failed (model), so it cannot see anything on the failed label; it is kept for the forward check on the owner's word (RULEBOOK §3), after the flags are frozen. The honest check inside the seen days is the year pair (read one, check the other, both ways) with thresholds that were never fitted.

## 11. Reading rule (written before the run; the record of the plan, not a guillotine)

Labels apply as written to each sensor × label cell; none is relabelled «works» to fit the look; a blind cell is amended to «not distinguishable (sees ≥ X)» only by amendment.

- **lead (separates)**: the count is on the pre-registered side of the shuffle at p ≤ 0,05 (counts of §9; T1 at 0,025 per side), the same side in both years, **and** beyond its twin at the same n, **and** the same side without the most frequent coin and without the best month.
- **partial**: p ≤ 0,20 on the frozen side with both years on the same side; or p ≤ 0,05 but the twin matches it → written «плюс, не отличим от импульса / волатильности» (RULEBOOK §4), a direction.
- **not distinguishable (sees ≥ the lift of §9)**: everything else, including the cells that are blind by §9. **Opposite side** at p ≤ 0,05 = «reversed sign», counted and developed (the opposite action is a variant of the same pass).
- **Money (stage B).** «Кандидат» = affected Δ > 0 in both years, above the null p95 in one year and above p50 in the other (→ forward days, not a decision). «Работает» = the В-267 adoption bar (both years Δ > 0 and > null p95; CI > 0 in one year; Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month and coin; перехай ≤ base × 1,25 and max stops in a row ≤ base + 1). Everything below stays a direction. «Safe to adopt» for a pure drawdown or cost cut only against X set before the run (X not set in this draft: §13 item 3).
- Two axes, four cells TP / FP / TN / FN: placed by the critic. Every «yes»: found on these data, best of how many (the counter of §8), by construction, how few trades, unseen days. Every «no»: the nearest sensor, the opposite action counted, stops and small minuses apart, what was not checked (§5.2 list), the next paths.
- A split looked at after the outcomes (a better threshold, a pair of sensors, time-in-band + flow) is «found after the look» and gets its own prereg on days not yet seen.

## 12. Unit cost × count

| step | count × unit | cost |
|---|---|---|
| visibility probe (done) | 367 retests × (coin 1 h + BTC 5 min + liq 2 hours + spot 2 min) | 71 s, one srv process, 1,8 GB (measured, twice) |
| Gate 0 + flags + stage A | 367 retests; 8 flags × 2 labels × 10 000 shuffles; twins | < 10 min, one process (model: probe cost + seconds of shuffling) |
| liquidation hour files for the 63 | ≤ 126 files × 2–3 MB | ≤ 0,4 GB, minutes (model) |
| arm vectors K / A (if not delivered by TK-1036) | 367 retests × ≤ 25 h path (2 day files each) | ≤ 15 min, one process (model: day-file decoding dominates in the probe) |
| stage B money | 16 readings × (400-draw null, twin, base) | seconds after the vectors |
| L2 wall (T8) + H-401 first count | ≈ 650 events × ≈ 13 MB raw (TK-930 per-event, measured there) | ≈ 8,4 GB transient download + replay; wall time per event **not recorded**; measure on 20 events first |
| owner's PC | nothing runs on it | 0 |

## 13. Open items for the critic / coordinator

1. **Arm definitions with TK-1036** (names K / A, rt-off window, stop at the band top or the base 2,5 % stop, add size). This file does not define arm P&L; the flags are valid for any arm table on the same 367 rows.
2. **Blind failed label**: 33 failed (4 in arm K) give a bar of lift ≈ 1,6–1,9; the thesis sentence «separates held from failed» is testable only for strong sensors. Is FALL4 (43 %, a window extreme) an accepted second label, or should the primary be the path-aware money of stage B?
3. «Safe to adopt» X for the drawdown reading is not set; the critic names it before freeze.
4. Thresholds were fixed after seeing the label-blind distributions of the same 367 rows (never the outcomes). The critic decides whether that counts as pre-registered or as «fixed after a blind look»; a fresh set (days ≥ 14.11.2026) cannot check it at this base rate (§10.4).
5. T1 has no sign from mechanism (read two-sided); T5 / T6 «alt-market» is my BTC definition, not his word; a market-breadth version (how many coins broke at the same time) is a different sensor and is not in the grid.
6. Wall time of the L2 replay is unknown; H-401's first count (281 events) and T8 (367 events) share one batch.

## 14. Development paths (before any result)

- Nearest to working: T3 / T4 (taker flow into the band) and T7 (liquidation): the mechanism is direct, the data are seen, the flags are 19–23 % of the retests.
- After a stage-A lead: the flag as a gate for the fixed family's best cell; **survivor re-read** (retests still in the band at 5 / 15 / 30 s carry 23 / 15 / 14 failed of 33 and 172 / 112 / 59 held, so a flow re-read at `t_in + w` is the only way to use the 60 s lead of TK-1029 with a flow sensor; it is blind at these counts and goes to a later prereg).
- The wall (T8, H-401) is the part with the most direct reason (an ask wall stops the retest, a stop behind it is placed by a fact) and the only one needing new data: the L2 batch of §5.2 is the first purchase of data in this family (no money, ≈ 8,4 GB of srv disk).
- Outsiders kept: spot-perp gap (114 seen), open interest on a forward collector, a second venue.
