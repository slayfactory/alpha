# TK-1037 PREREGISTRATION (draft v3 + Gate 0 note): event-driven retests (H-375 event part, H-401, the event sensors of the H-375 notes)

Status: **v3 after the critic verdict FIX (10 items, SHA 520b584a8) and the re-check FIX (3 items, SHA 126f9dfb2); critic PASS on v3 (SHA 6d1b97e2a); written into the Chronicle as a prereg on 13.12.2026 BEFORE any sensor was joined to a label; §16 = the Gate 0 note and the exact stage-A procedure.** Critic record: `docs/research/reviews/tk1037-critic-protocol-2026-12-13.md`. The stage-B scope note of §16 (arm vectors pending) replaces the «TK-1036 beside it» condition. Language: English; the owner's words in Russian inside «…».
Family split (Split 2 of 2 by family): this file = the EVENT family (a sensor read on the tape decides). The FIXED family (distance % / NATR / time window; entries, adds, re-entries) is TK-1036 and is not written here. Both run on the same retests and the same arms, so the two are compared side by side («то есть разные»).
Labels: every count is **measured, seen data** from the files named. No outcome was joined with a sensor value: the sensor probe wrote no outcome column; the label marginals of §6 were computed in a separate run keyed by row id and never joined.

## 0. Critic fix log (what changed, and what it did to the trial count)

| fix | change | where | trial count |
|---|---|---|---|
| 1 | arm K′ = every rt exit (441), sensors read at the rt trigger, beside arm K (72); rule: no stage-A label is joined before both preregs are in the Chronicle | §6 arms, §10 | **+8** (8 flags × K′) |
| 2 | in-the-moment variants (В-273): exit at the first fire of T3 / T7 (K′), stop moved to L × 1,005 (A); money only | §6, §10 | **+4** |
| 3 | FALL4 anchored at the decision price and time; path-aware FP4 replaces it as the second label | §6 | 0 (FP4 takes FALL4's 8 cells) |
| 4 | FALL4 / FP4 direction is ours, read two-sided at equal weight; FAILED = the stop of an add at the band top, not the short's money | §6, §11 | 0 |
| 5 | wave-peak bin cut at the decision time; unit check at Gate 0 | §6, §10 | 0 |
| 6 | one BTC definition (last ≤ D against last ≤ D − 300 s); T6 re-counted 85 → 88 | §6 | 0 |
| 7 | decision time: A = `t_in`; K = min(`t_in`, rt trigger); K′ = rt trigger (9 of the 27 arm-K rt fills come ≤ 4 ms after `t_in`) | §6 | 0 |
| 8 | probe committed `tools/p42/tk1037/probe.py`, sha256 of outputs, thresholds into the Chronicle before any join | §6, §10 | 0 |
| 9 | volatility twin for every sensor on the second label; T5 / T6 twin = the coin's own 300-s return | §6 | 0 (controls, not counted) |
| 10 | «not distinguishable» X = the effect at 80 % power; null-expected number of partials printed; «safe to adopt» X set; window means split by class | §9, §11 | 0 |
Re-check of v2 (3 items, trial count unchanged):

| fix | change | where |
|---|---|---|
| R1 | `labels()` read the span from D − 1 ms, so a decision price with no print in that millisecond gave p0 = 0 and forced «+2,5 % first»; now the span starts at D − 900 s, `p0 > 0` is asserted, the age of the last print before D is printed. **Corrected FP4: retests 112 / 367 (unchanged), K 29 / 72, K′ 119 / 441 (v2 said 64 / 441: an artefact)** | §2, §6, §9, §10 |
| R2 | the falsifier could not fire (P ≈ 0,9997 over 28 cells): rewritten against the null-expected counts; the null-expected number of «кандидат» (≈ 1,4 of 28) is printed for stage B as the partials are for stage A | §4, §9, §11 |
| R3 | the 8 arm-K cells rest on 27 affected rows (below «мало сделок» in both years): counted, printed with «мало сделок», blind, no reading | §9, §11 |
Gate 0 (13.12, before the prereg; trial count unchanged):

| item | change | where |
|---|---|---|
| G0b | the true rt trigger = `aux_ms` of the rt fill in the engine order log (441 of 441 present): `ext` − 4 ms was later than the trigger on 315 rows (median 6 ms, p90 595 ms, max 22,6 s) and 219 rows had prints in (trigger, `ext` − 4 ms]; K / K′ sensors and labels recomputed at the true trigger (K′ FP4 now 120 / 441) | §6, §16 |
| G0e | the 79 missing liquidation hour files fetched (76 written; 3 have no rows: the vendor outage 24.04.2026 05–07 UTC); T7 re-counted on 366 (87 flagged) | §5, §6, §16 |
Maximum cells: **48 → 60** (stage A 16 + stage B 24 + in-the-moment 4 + neighbours ≤ 16); unchanged by R1–R3 and Gate 0.

## 1. His words, our definitions (RULEBOOK §2)

| his word (verbatim) | our definition | decides? |
|---|---|---|
| «ретесты как раз надо посчитать не только фиксированные но и ивен дривен. то есть разные» (12.12) | two families on the same rows: fixed (TK-1036) and event-driven (this file); same arms, same metric set | yes: the family split and the shared rows |
| «для ретестов на время можно выключить или ослабить выход по возврату за уровень» (12.12) | his object = the return exit (rt, rf 0,2 / rk 1) of every trade: **arm K′ = all 441 rt exits** (his reading, a variant; 230 of them fire before the TK-1029 retest starts, 27 inside the 72). Arm K = the 72 retests that start while the trade is open (our reading; 27 rt + 45 trail). Here the sensor decides when the exit is off; unconditional off / wider rf / longer rk is the fixed family's | yes for K′; K is ours |
| «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков» (12.12) | the VESSELS row of §2 | yes |
| «в моменте менять стоп и его длину … объём, ведение позиции, вход выход» (10.12, В-273, frame of the whole family) | in-the-moment variants of stage B: the sensor is read on every print of the band episode and the trade is exited or the stop moved at the first fire | yes: the variant set of §6 |
| H-375 note (coordinator): «taker-flow burst or fade, volume spike, book wall at the level, liquidation burst, cross-exchange spread collapse, alt-market move» | seven sensors (§6) + the wall (needs data). «alt-market move» = BTCUSDT 300-s move: **my definition, he did not say BTC**; market breadth is a different sensor, kept as an outsider | partly mine |

## 2. VESSELS row (guidance, В-282)

| field | content |
|---|---|
| vessel | WIN (long profit) up, SM (small minuses) down; stops only as the price of a wrong «held» call |
| reason | where the taker flow into the band fades or sells hit it, the price falls again and the short kept through the return exit or added at the retest keeps the fall; where a buy burst, a short-liquidation print or a market bounce comes with it, the level is being taken back and the short exits or the add stays out |
| size of the move | **не посчитано** (pp a month needs the arm vectors; the count is step 0 of the run, about 20 min on srv, model) |
| ceiling | **не посчитано**; counted pieces: 441 rt exits (202 with P&L > 0, 239 < 0) = K′; 367 retests (held 334, failed 33): 72 start while the trade is open (68 held, 4 failed; rt 27, trail 45) = K, 295 after our exit (266 held, 29 failed) = A; 117 last under 1 s |
| opposite direction | every flag is read both ways in the same pass («fire = act» and «fire = stay out») and its reversed sign on the second label at equal weight |
| data that sees the object | taker side: seen; coin liquidations: seen on 366 of 367 (3 vendor-outage hours 24.04.2026 05–07 UTC have no rows); BTC tape: seen; the book wall: **not seen** (§5.2) |
| tail read | the base stop 2,5 % stays on every arm. Measured from the true rt trigger (K′, 441; Gate 0 b): −5 % first in **120 (27,2 %)**, the price reaches +2,5 % (the base stop) first in **244 (55,3 %)**, neither within 4 h in 77 (17,5 %); arm K (72): −5 % first 29 (40,3 %), +2,5 % first 36, neither 7; the retests (367) from `t_in`: −5 % first 112 (30,5 %), +2,5 % first 201 (54,8 %), neither 54. More than half of the return exits are followed by the stop distance first, which is why the exit exists, and a gate on K′ must pick the 120. The failed class r4_max reaches +27,9 % (3 of 33 ≥ +25 %, TK-1029); MFE / MAE at the stop distance in the report (VESSELS §6, TK-1026) |

## 3. Question and decision

- The question: does the taker flow / volume / liquidation print / BTC move of the last 10–300 s, read at the decision time, (a) separate the retests that hold from the ones that fail and the ones that go on to fall 5 % before the base stop from the rest, **better than the price-only twins of the same count**, and (b) pay as a gate on keeping the short through the return exit (K′, K) and on adding at the retest (A)?
- If «yes» (a lead, §11): the flag becomes the gate of the fixed family's best cell; next its own money read on days not yet seen. If «no» at this definition: «not distinguishable (sees ≥ X at 80 % power)» with X of §9; the nearest sensor and the needs-data list (§5.2) are developed next. If «unclear»: the data that would clear it is named. Nothing closes (В-282).

## 4. Thesis and refutation

- Thesis (one line): **we see the taker-flow, volume, liquidation and BTC state in the 10–300 s up to the decision time → we keep the short through the return exit or add at the retest when the flag says «held-likely», and exit or stay out when it says «failed-warning» → money comes from the long profit the return exit cuts (TK-1029: after an rt exit followed by a held retest the 24 h minimum from our exit fill was −14,9 / −9,3 / −5,8 % at p25 / median / p75) without paying the tail.**
- H1: at least one sensor, at its frozen threshold, moves the share of its flagged set on FAILED or FP4 beyond the shuffle noise of §10, in both years, beyond its price-only twins; or pays on stage B against the same-count null.
- Shown wrong **at this definition** by (a label, not a closure; the earlier clause «no stage-B cell above the null p50 in both years» was dropped: it holds with P ≈ 0,9997 over 28 cells and refutes nothing): **(stage A)** no cell reaches «lead», and the observed number of «partial» cells is not above its null-expected count (≈ 2 of 16, printed from the same shuffles); **(stage B)** no cell reaches «кандидат», or the observed number of «кандидат» cells is not above its null-expected count (≈ 1,4 of 28, ≈ 1,0 of the 20 non-K cells, printed from the same 400 draws); or every cell that reaches either is matched by its twin at the same count. Below the effect of §9 the label is «not distinguishable», not «no effect».
- Yardstick (not causal at `t_in`, so not a competitor): the TK-1029 time-in-band cutoff at 60 s loses 21 held for 9 failed caught (2,3 : 1), at 30 s 59 for 14 (4,2 : 1); a random flag loses about 10 held per failed caught (334 : 33).

## 5. Data

**Sheet.** Tick store (the proven store, `ev_tape.Store.span`, no `--store-verify`, no zip check; days ≥ 14.11.2026 never opened): 2025 `/data/tk904/w/ticks`, 2026 `/data/p42-tk599/tick-store`; liquidations `/data/tk931/liq/all` (2 033 CHD hour files, event clock E; from 14.04.2026 E = T + 1,0 s median); spot `/data/spot/tick-store`. Rows: `kb/task/TK-1029/retests.csv` (615 base trades, TK-1024 cell `x_e25_cn`): 367 retests (`t_in` 01.08.2025 13:57 UTC – 13.11.2026 10:53 UTC; 210 coins, most 4USDT 9; 252 days, most 5 a day; 2025 140 = 124 held + 16 failed, 2026 227 = 210 + 17; failed on 31 coins), 72 of them arm K, 441 rt exits arm K′.
**Probe (committed): `tools/p42/tk1037/probe.py`** (modes `rows`, `sensors`, `labels`; sha256 `6f76f284a9661ee1d679da09e4fb28a566b290d68d95a7c668bfd2f64935094b`; the sensor files below were written by the previous revision `69807996…`, whose `sensors` function is byte-identical to the current one: only `labels` changed, R1); outputs in this directory: `sensors_retest.csv` (367 rows, sha256 `c8f9bc2ae4ecf2ba1cf47db9355d5c548f07b1083ddfa9cbccb0df15d45a77e0`), `sensors_K.csv` (72, `736fce58003e52bd2066e60939189e4e4e5c8762575ef56de981df76946e5eab`), `sensors_Kprime.csv` (441, `f9de93ba25ac3abcaec7a4917c7a17e01a3aa67895294b1df777513d2a4a3c8c`); none holds an outcome column (the sha256 values are of the bytes as written on srv, CRLF line ends; git stores LF, so hash after `unix2dos` or against `/data/tk1037/out/` on srv). The label file stays on srv (`/data/tk1037/out/labels_*.csv`) and is not committed. One srv process, about 5 min for all five passes (measured), 1,8 GB. An earlier probe version (baseline with the break wave; BTC window of the first second) was replaced before any label was read.
Raw series looked at: last-10-s prints per retest min 8 / 11 under 20; at the K′ rt triggers 8 rows under 20 and some with none (T3 / T4 are not flagged without a print); BTC prints in 300 s median 4 201.

### 5.1 What our data SEE at the retest moments (measured)

| sensor | feed | seen on | note |
|---|---|---|---|
| taker-flow burst / fade, volume spike, wave fade | aggTrades with taker side (`is_buyer_maker == 0` = taker buy), ms stamps (up to 100 ms before the last fill, so no claim inside 100 ms; windows ≥ 10 s) | **367 / 367**, K 72 / 72, K′ 441 / 441 | seen |
| liquidation burst of the coin | CHD prints, E clock | **366 / 367** (2025 140 of 140, 2026 226 of 227; the one miss sits in the vendor outage 24.04.2026 05–07 UTC); K 72 / 72; K′ 439 / 441 | seen (the missing hour files were fetched at Gate 0 (e), §5.2) |
| alt-market move (BTCUSDT 300 s) | BTC tape | **367 / 367** (0 empty windows with the one definition of §6) | seen |
| spot-perp gap (the only seen proxy of «spread collapse») | spot + perp tape | spot pair for 141 retests, two-time basis for 114 | **seen thin**, descriptive column only |
| book wall at the level | L2 | **0 / 367**: `/data/book-keep` = best bid / ask only, days 05, 06, 09.12.2026, after the last retest (13.11.2026) | **not seen** (§5.2) |
| open interest as a timer | 5-min grid delivered 346–388 s after its stamp (TK-986) | the newest bar at `t_in` is 6–11 min old; 300 of 367 retests start within 360 s of the break | **not seen** at the needed time |
| other exchange, order stops, per-order queue | nothing stored | 0 | not seen |

### 5.2 «Needs data» list (not in the grid)

| sensor | what is missing | cost to get it (model unless marked) |
|---|---|---|
| **ask wall at the level (T8)**; H-401 stop behind an ask wall | L2: vendor CryptoHFTData diff replay, warm from t − 90 min, `tools/p42/tk930/extract.py` + `l2.Book` (29 / 29 checkpoints exact, TK-930), key on srv; retests start 01.08.2025 (Aug 2025 → May 2026 usable, a broken hour = one 60–120 s reconnect; Jun → Dec 2026 clean, TK-952) | TK-930: 22,5 GB raw for 1 734 events = **≈ 13 MB an event** (measured there; raw deleted after extraction). T8 = 367 events ≈ 4,8 GB; H-401's first count = 42 stops + 239 small minuses = 281 events ≈ 3,7 GB; union ≈ 650 events ≈ 8,4 GB transient; srv free 50 GB (measured). About 5 % of events lost (TK-930: 91 of 1 825). **Wall time per event is not in the card: measure on 20 events first.** No purchase; an ASK-wall definition at L .. L × 1,005 is new code (TK-930 was a bid wall) |
| liquidation burst on the 63 retests with missing hours (**done at Gate 0 (e)**) | 79 CHD hour files planned (every hour of the (D − 300 s, D] windows of the 880 rows that was not in the store); 76 written, 3 with no rows (24.04.2026 05–07 UTC, the known vendor outage) | measured: about 6 MB, one srv unit, 2 min (`/data/tk1037/liq/`, log `liq/log.csv`: 79 × ok); T7 re-counted on 366 |
| spot-perp gap on 253 retests | 226 retests are on coins with no spot pair (162 of 539 coins have none, TK-986); of the 141 with a pair, 27 lack a two-time basis | cannot be bought for the no-pair coins |
| open interest at retest speed | a live OI stream (forward only; collectors stopped 09.12) | not buyable for history; forward collector restart is the owner's word (`systemctl start collect-binance`) |
| other exchange | any second venue's tape | not stored; Binance only for П-42 (RULEBOOK §2); a purchase is the owner's decision (not proposed here) |

## 6. What is frozen

**Retest and the first label (TK-1029 definitions, unchanged, `tools/p42/tk1029/retests.py`).** Break = first tick ≤ L × 0,99 within 60 min of the lot-0 fill; band = [L × 0,997 ; L × 1,005]; `t_in` = first later tick ≥ L × 0,997 within the same 60 min; held = the price falls 0,3 % below the running peak before it goes above L × 1,005; failed = above L × 1,005 first. Population 334 + 33 = **367**; the other 248 are not retests.
**FAILED (33 / 367 = 9,0 %) = the band top is breached first, i.e. the stop of an add at L × 1,005; it is not the short's money.**
**Second label FP4 (replaces FALL4, fix 3): from the decision price p_D (last print ≤ D) and time D, within 4 h, the price reaches −5 % (≤ p_D × 0,95) before +2,5 % (≥ p_D × 1,025, the base stop).** Path-aware and anchored at the decision, not at a future peak. Marginals measured blind by `probe.py labels` (no join with any sensor), **corrected after R1** (the span now starts at D − 900 s, `p0 > 0` asserted; age of the last print before D: retests and K 0 ms, K′ median 2 ms, p90 267 ms, max 11,6 s, 14 rows over 1 s): retests **112 / 367 = 30,5 %**, +2,5 % first 201 (54,8 %), neither 54 (14,7 %); arm K **29 / 72 = 40,3 %**, +2,5 % first 36, neither 7; K′ (D = the true rt trigger, Gate 0 b) **120 / 441 = 27,2 %**, +2,5 % first 244 (55,3 %), neither 77 (17,5 %). The v2 values for K′ (64, 349, 28) came from p0 = 0 on rows with no print in the last millisecond and are void. Descriptive marginals, not cells: the minimum in 4 h ≤ −5 % without a barrier 150 / 367 (40,9 %), 35 / 72 (48,6 %), 163 / 441 (37,0 %). Gate 0 asserts these counts exactly.
**Direction of FP4 is ours** (fix 4): FAILED and the old FALL4 are close to independent (13 of 33 failed also fall ≥ 5 % in 4 h, 146 of 334 held do; critic, label-only count), so no mirror is assumed: FP4 is read **two-sided at equal weight** (2,5 % per side); each sensor's frozen FAILED direction below is the only pre-registered sign.

**Decision time D (fix 7).** Arm A and stage A: D = `t_in`. Arm K′ (every rt exit): D = the true rt trigger = `aux_ms` of the rt fill in the engine order log (`src/breakout/tick/pos.rs`: `aux` = the trigger when it differs from the fill moment; present on 441 of 441; the v2 / v3 proxy `ext` − 4 ms was wrong, §16). Arm K: D = min(`t_in`, rt trigger) for the 27 rt rows (in about 9 of them the fill comes 1–4 ms after `t_in`, so the trigger was before the band entry; the decision to keep must be taken at the trigger), D = `t_in` for the 45 trail rows (no return exit to switch off: a control group, 0 affected setups). **Every window ends at D inclusive; no print with T > D enters any window; the last 10-s bin of the wave peak is cut at D** (the span is read to D + 1 ms; Gate 0 asserts it on 5 retests). Reference time R: `t_break` for the retests and arm K, `ent` (lot-0 fill) for K′ (a rt exit may have no break).

**Sensors (variants table, columns in trade order: sensor · feed · window · threshold · FAILED direction · flagged n of the 367 (2025 / 2026) · flagged n in K (72) / K′ (441) · twin).** Taker buy = `is_buyer_maker == 0`; notional = price × quantity; N10 = notional in (D − 10 s, D]; b_pre = mean notional per 10 s in [R − 3 600 s, R − 60 s]; wave peak = the largest 10-s bin of notional in [R − 60 s, D], bins aligned at R − 60 s.

| id | sensor | window | threshold (round number, label-blind marginal) | FAILED direction (mechanism) | flagged n of 367 (25 / 26) | K / K′ | twins (same n) |
|---|---|---|---|---|---|---|---|
| T1 | volume spike | last 10 s | N10 / b_pre ≥ 20 (q82) | **two-sided, no sign from mechanism** (32 of its 66 are also sell-dominated: a sell flood) | 66 (24 / 42) | 21 / 44 | volatility: top-n `range_pre_bps` |
| T2 | retest fades against the break wave | last 10 s | N10 / wave peak ≤ 0,10 (q25) | failed ↓ | 93 (36 / 57) | 5 / 29 | momentum: bottom-n `ret10_bps` |
| T3 | taker-buy burst | last 10 s | buy share of N10 ≥ 0,85 (q78) | failed ↑ | 83 (31 / 52) | 5 / 30 | momentum: top-n `ret10_bps` |
| T4 | taker-sell fade | last 10 s | buy share ≤ 0,25 (q19) | failed ↓ | 70 (20 / 50) | 32 / 184 | momentum: bottom-n `ret10_bps` |
| T5 | market up | 300 s | BTCUSDT last price ≤ D against last ≤ D − 300 s: ≥ +10 bps (q85) | failed ↑ | 55 (23 / 32) | 8 / 47 | own: top-n coin's own 300-s return `own_ret300_bps` |
| T6 | market down | 300 s | ≤ −10 bps (q24) | failed ↓ | 88 (34 / 54) | 14 / 119 | own: bottom-n `own_ret300_bps` |
| T7 | short-liquidation print of the coin (forced buy, side BUY) | 300 s | ≥ 1 print with E in (D − 300 s, D]; population = rows with every hour file present and non-empty (366 of 367) | failed ↑ | 87 of 366 (44 / 43) | 12 of 72 / 73 of 439 | momentum: top-n `ret10_bps` inside the population |

For the **second label every sensor also gets the volatility twin** (top-n `range_pre_bps`, same n) beside its momentum / own-return twin (fix 9); T5 / T6 are not compared with `ret10` (a 10-s price change) but with the coin's own 300-s return, the same window as the BTC move. One BTC definition (fix 6): the last BTC print at or before D against the last at or before D − 300 s (900 s read); a row with no print on either end is missing (0 of 367 in the probe). At K′ the flag rates differ from the retests (T4 184 of 441 = 42 %, T1 46, T3 32) because the context is the return exit, not the band entry; the thresholds are **not refit**.
Flags overlap (367): T1 ∩ T4 32, T2 ∩ T3 40, T3 ∩ T4 0, T5 ∩ T6 0, T1 ∩ T2 0; rank correlations: volume ratio vs wave ratio 0,79, volume ratio vs buy share −0,62, buy share vs `ret10` 0,66, BTC move vs the rest ≤ 0,15. T1–T4 are about two features (how much, who), read as separate trials; a pair or a stack of sensors is not a variant (RULEBOOK §3).
**Thresholds: frozen from the label-blind marginals of the same rows (clean, critic §3).** About one degree of freedom per sensor, no outcome used. Conditions (fix 8): probe committed (§5), sha256 of the outputs recorded, the thresholds and flag counts go into the Chronicle with `psec add --prereg` **before any script joins a sensor to a label**; Gate 0 asserts the counts above exactly (T7 after the fetch of the missing hour files: 87 on 366; every count is in §16). No neighbour is run unless a cell reaches «partial» or better (§11); then loose / strict neighbours (flagged ≈ 30 % / ≈ 12 %) are read and counted.

**Arms and actions (interface with TK-1036; flag side only).** The flags are columns appended to the retest / rt-exit table. Money stage: **arm A** (enter or add a short at `t_in`; the 295 retests after our exit), **arm K** (keep through the return exit; the 27 rt rows of the 72, trail 45 = control), **arm K′** (keep through the return exit; all 441 rt exits, his literal object). P&L vectors per row come from the fixed family with the engine fills, the 2,5 % base stop, the base trail and ladder; **the arm definitions are TK-1036's; names and exit rules are reconciled at the critic step (§13 item 1); a conflict is an amendment, not a silent change.** **In-the-moment variants (fix 2, В-273):** the sensor is evaluated on every print from D until the band episode ends (the 0,3 % turn or the breach of L × 1,005); at the first fire of T3 or T7 (window ending at that print, execution + 4 ms) the trade is exited (K′) or the stop is moved to L × 1,005 (A). Money only, path-aware: T3, T7 × {K′ exit, A stop move} = 4 readings. The survivor re-read at `t_in` + 5 / 15 / 30 s is the label-side follow-up (§14).
**Rule (fix 1): no stage-A label is joined to a sensor before both the TK-1036 and the TK-1037 preregs are in the Chronicle; neither is run before.**

## 7. Metrics

Stage A (label separation, the 367): counts: n flagged, failed (FP4) in flagged, held lost, failed caught, the ratio held lost : failed caught beside the yardstick, per year, shuffle p, twin counts. Window means (r4_min / r24_min / r4_max) are descriptive columns **split by class (held n, failed n), each with the sum without the top 3**, never a pooled mean (fix 10, RULEBOOK §5).
Stage B (money): fee Bybit VIP 3 futures maker 1,4 / taker 3,5 bps per leg by order type, the 10 % rebate where the engine applies it; slip 1 bp, delay 4 ms headline; deposit $500, position = deposit, no leverage (to confirm with TK-1036); P&L in simple returns (short = 1 − c1/c0). Window: 01.08.2025–13.11.2026, per year and month, pooled as an extra column. First number **перехай** (max days to a new P&L high, day axis = exit day, named) of the base **plus** the arm set against the base; beside it DD $ and %, WR, Sharpe, max stops and minuses in a row, n of each, R:R, stops n·$, small minuses n·$, wins n·$, NET, avg win / avg loss each with its count, the sum without the top 3 / best month / best coin; monthly table with months ≥ 3 %; a skip filter judged by stop enrichment (stops cut % against trades cut %). Headline = month % of the whole deposit; leverage rows only on request.

## 8. Trial budget

Counted from now: stage A = 8 flags (T1 twice, one per sign, T2–T7 once) × 2 labels (FAILED, FP4) = **16**; stage B = 8 flags × 3 arms (A, K, K′) = **24**; in-the-moment = **4**; neighbours of a partial-or-better cell ≤ 2 each = **≤ 16**. **Maximum 60 cells** (was 48 before the critic: +8 for K′, +4 in the moment, FALL4 → FP4 swaps cells one for one). Twins are controls, printed beside every cell, not counted as variants. The counter is printed beside every table; Holm and DSR are info columns over stage A (16) and stage B (28) separately, never the reason to drop (В-282). Discarded so far: two earlier probe versions (no label read in either) and the FALL4 definition (replaced before any join).

## 9. What the bar can see (written before the run; power, not only the critical count)

The unit for labels is the retest (the bar is the within-month shuffle, close to the hypergeometric counts below); for money it is a day (day-block bootstrap, 7 days). **FAILED label (33 of 367; T7 33 of 366), one-sided 5 % (T1 2,5 % per side); power by the binomial approximation, pooled, before the year / twin / coin conditions of «lead»:**

| sensor (n flagged) | expected failed | critical count | power at lift 1,5 / 2,0 (↑) or cut 50 % / 70 % (↓) | effect at 80 % power |
|---|---|---|---|---|
| T1 (66) ↑ | 5,9 | ≥ 11 | 0,27 / 0,66 | lift 2,25 |
| T1 (66) ↓ | 5,9 | ≤ 1 | 0,20 / 0,47 | not reached (cut 87 %) |
| T2 (93) ↓ | 8,4 | ≤ 4 | 0,59 / 0,89 | cut 65 % |
| T3 (83) ↑ | 7,5 | ≥ 12 | 0,45 / 0,84 | lift 1,95 |
| T4 (70) ↓ | 6,3 | ≤ 2 | 0,39 / 0,71 | cut 78 % |
| T5 (55) ↑ | 4,9 | ≥ 9 | 0,32 / 0,68 | lift 2,25 |
| T6 (88) ↓ | 7,9 | ≤ 3 | 0,44 / 0,79 | cut 73 % |
| T7 (87 of 366) ↑ | 7,8 | ≥ 13 | 0,40 / 0,81 | lift 2,0 |

**FP4 label (112 of 367 = 30,5 %), two-sided 2,5 % per side:** critical counts up / down T1 ≥ 28 / ≤ 13, T2 ≥ 37 / ≤ 20, T3 ≥ 34 / ≤ 17, T4 ≥ 29 / ≤ 14, T5 ≥ 24 / ≤ 10, T6 ≥ 35 / ≤ 19, T7 ≥ 35 / ≤ 18 (366 rows, 112 FP4); effect at 80 % power: **lift 1,45–1,6 (a flagged share of 44–49 % against 30,5 %) or a cut of 40–52 %** by sensor. Arm K has 4 failed in 72: FAILED sees nothing there; K and K′ are read by money. Arm A: 295 with 29 failed, a flag of 88 needs ≥ 14. For K′ the FP4 base is 120 of 441 (27,2 %) and for K 29 of 72: neither is a stage-A cell; the money bar is the day-block bootstrap, sized at the run.
**Expected unclear, written before the run (fix 10):** «not distinguishable (sees ≥ X at 80 % power)» with X = the effect of the last column (lift ≈ 2,0–2,25 on FAILED for ↑, cut ≈ 65–78 % for ↓, T1 ↓ not visible; lift ≈ 1,45–1,6 or cut ≈ 40–52 % on FP4), recomputed by the shuffle at Gate 0. Writing the critical lift (1,6–1,9) would overstate what the label excludes. The ↓ sensors are close to blind on FAILED and are read mainly on FP4 and on money.
**Partial gate near noise:** under the null about 16 × 0,20 × 0,6 ≈ 2 of the 16 stage-A cells reach «partial» (cells are correlated, so the count spreads); **the null-expected number of partials is printed from the same shuffles beside the observed one**, and partials are read as a group, not one by one.
**Stage B null-expected count (R2):** «кандидат» under the null (above p95 in one year, above p50 in the other) has a rate of about 2 × 0,05 × 0,5 ≈ 0,05 a cell, so **≈ 1,4 of the 28 cells by chance (≈ 1,0 of the 20 non-K cells)**; the run prints the count from the same 400 draws beside the observed one, and reads the cells as a group (they are correlated: T1–T4 are about two features, K ⊂ K′ on 27 rows, so the effective count is below 60).
**Arm-K cells are blind (R3):** the 8 arm-K cells rest on 27 affected rows (the 45 trail rows are a control with 0 affected), below «мало сделок» (< 20 a year) in both years. They stay in the counter and are printed with «мало сделок»; they carry no reading.
**Dumb rules beside:** a random flag of the same n (the shuffle null); the twins; «act on every row» (FAILED 9,0 %, FP4 30,5 % on the retests; 27,2 % on K′); the time-in-band yardstick (§4).

## 10. Analysis plan

0. **Gate 0 (before any sensor × label join):** (a) reproduce `retests.csv` from the store: 334 held / 33 failed, `t_in` equal for all 367; (b) **done 13.12:** the rt trigger read from the engine order log (§16); (c) assert the flag counts of §6 exactly and the label marginals of §6 (FP4 112 / 367, 29 / 72, 120 / 441; descriptive 150, 35, 163), with `p0 > 0` asserted on every row; (d) unit check on 5 retests that no print with T > D enters any window; (e) **done 13.12:** the missing liquidation hour files fetched, T7 re-counted (§16); (f) a smoke slice on two months (2025-10, 2026-03); (g) the ceiling table of arms A / K / K′ (`affected.py` style). Then `psec add --prereg` for both families, then the join.
1. **Stage A, label separation (the 367, no engine).** Per sensor and label: counts of §7, the frozen direction, the **shuffle noise bar**: permute the flag over the retests **within month strata** (16 months; the flagged count per month is kept), 10 000 shuffles; statistic = failed (FP4) count in the flagged set; p in the frozen direction (T1 and FP4 two-sided); shuffle 5 / 50 / 95 % printed; the number of partials in the null printed. Then both twins at the same n, the year-by-year sign, the sum without the most frequent coin and the best month. A day-block variant for T5 / T6 is an info column.
2. **Stage B, money (flags × arms A / K / K′ + the 4 in-the-moment readings).** For each flag and arm: the action set (↓ sensors: flagged; ↑ sensors: not flagged = «skip the flagged»; T1 both; the opposite set is printed in the same pass) against (a) the same-count month-stratified null, 400 draws, `tools/p42/affected.py` (import, never copy), (b) the twin's action set, (c) «act on all». Rank by affected Δ − null p50, not raw $. Read on 2025 and check on 2026 and the reverse. «Мало сделок» = < 20 affected setups a year (arm K is pooled by year because of it; the 45 trail rows are a control with 0 affected). Three stages of a rule (RULEBOOK §3): alone on the base, then + each lever of the ledger (far take, insurance stop), then combinations only if a cell reached «partial» or better.
3. **Info columns:** Holm and DSR (16 + 28); Wilson intervals on shares; day-block bootstrap (7 days) on stage B money.
4. **Unseen days:** days ≥ 14.11.2026 stay closed: at 367 retests in 16 months a 27-day window holds about 21 retests and about 2 failed (model), so it cannot see anything on FAILED; it is kept for the forward check on the owner's word, after the flags are frozen. The honest check inside the seen days is the year pair; the thresholds use no label, so the pair is fair. Caveat kept: the base cell (TK-1024) and the retest definition (TK-1029, the 60 s cutoff found after the look) were chosen on these same days, so «base + arm» inherits an in-sample base; this does not touch the flag-versus-twin reading.

## 11. Reading rule (written before the run; the record of the plan, not a guillotine)

Labels apply as written to each sensor × label cell; none is relabelled «works» to fit the look; a blind cell is amended to «not distinguishable (sees ≥ X)» only by amendment.

- **lead (separates)**: the count is on the pre-registered side of the shuffle at p ≤ 0,05 (T1 and FP4 at 0,025 per side), the same side in both years, **and** beyond both twins at the same n, **and** the same side without the most frequent coin and without the best month.
- **partial**: p ≤ 0,20 on the frozen side with both years on the same side; or p ≤ 0,05 but a twin matches it → «плюс, не отличим от импульса / волатильности» (RULEBOOK §4), a direction. The observed number of partials is read against the null-expected number of §9.
- **not distinguishable (sees ≥ X at 80 % power)**: everything else, X = the last column of §9 recomputed by the shuffle at Gate 0 (not the critical lift). **Reversed sign** at p ≤ 0,05 (or at 0,025 on FP4) = «reversed sign», counted and developed; on FP4 it carries the weight of the frozen side.
- **Money (stage B).** The observed number of «кандидат» cells is read against the null-expected count of §9 (≈ 1,4 of 28); **an arm-K cell is labelled «мало сделок» whatever its Δ, is not counted among the observed «кандидат» cells and carries no reading (27 rows).** «Кандидат» = affected Δ > 0 in both years, above the null p95 in one year and above p50 in the other (→ forward days, not a decision). «Работает» = the В-267 adoption bar (both years Δ > 0 and > null p95; CI > 0 in one year; Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month and coin; перехай ≤ base × 1,25 and max stops in a row ≤ base + 1). Below these a cell stays a direction. **«Safe to adopt» (a drawdown or cost cut) X = $2,50 a month on the $500 deposit (0,5 pp a month): the lower bound of the 7-day block bootstrap of the day-difference, every month** (the critic's choice, ours, a model).
- Two axes, four cells TP / FP / TN / FN (pre-placement in §15). Every «yes»: found on these data, best of how many (the counter of §8), by construction, how few trades, unseen days. Every «no»: the nearest sensor, the opposite action counted, stops and small minuses apart, what was not checked (§5.2), the next paths.
- A split looked at after the outcomes (a better threshold, a pair of sensors, time-in-band + flow) is «found after the look» and gets its own prereg on days not yet seen.

## 12. Unit cost × count

| step | count × unit | cost |
|---|---|---|
| sensor and label probes (done) | 367 + 72 + 441 sensor rows (coin 1 h + BTC 15 min + liq 2 hours; spot on the 367) + 880 label paths of 4 h (367 + 72 + 441) | about 5 min, one srv process, 1,8 GB (measured) |
| liquidation hour files for the 63 (done) | 79 files | about 6 MB, 2 min (measured) |
| Gate 0 + stage A | 367 retests; 16 cells × 10 000 shuffles; twins | < 10 min, one process (model: probe cost + seconds of shuffling) |
| arm vectors A / K / K′ (if not delivered by TK-1036) | 295 + 72 + 441 rows × ≤ 25 h path | ≤ 20 min, one process (model: day-file decoding dominates) |
| stage B + in-the-moment | 24 + 4 readings × (400-draw null, twin, base); the band-episode scan for 4 readings | seconds after the vectors; the scan minutes (model) |
| L2 wall (T8) + H-401 first count | ≈ 650 events × ≈ 13 MB raw (TK-930, measured there) | ≈ 8,4 GB transient; wall time per event **not recorded**; measure on 20 events first |
| owner's PC | nothing runs on it | 0 |

## 13. Open items for the critic / coordinator

1. **Arm definitions with TK-1036** (names A / K / K′, rt-off window, stop at the band top or the base 2,5 % stop, add size). This file defines only the flags and the readings; the flags are valid for any arm table on the same rows. Neither prereg runs before both are in the Chronicle.
2. Closed by the critic: second label = FP4 (path-aware, anchored at the decision); thresholds = frozen from label-blind marginals (clean); «safe to adopt» X set (§11).
3. Closed at Gate 0 (b): the rt trigger was read from the engine order log; K / K′ flags and labels recomputed at it (§16). R = `ent` for K′ stays.
4. T1 has no sign from mechanism (read two-sided); «alt-market» = BTC is my definition; breadth is an outsider.
5. The L2 wall time per event is unknown; H-401's first count (281 events) and T8 (367 events) share one batch.
6. The 8 arm-K cells are blind (27 affected rows); the critic accepts them as counted. K ⊂ K′ on the 27 rt rows: K′ carries the reading.
7. The in-the-moment variants need the engine's band-episode definition for K′ (after the rt trigger, the price may sit outside the band); to be set with TK-1036.

## 14. Development paths (kept from the critic record)

- **What works already:** the sensors are seen on all 367 (tape, BTC) and on 366 (liquidations); thresholds are blind, the trial counter is honest, the bar is written before the run: a clean base for the first event read on retests.
- **K′ label base (R1, Gate 0 b):** 120 of 441 rows (27,2 %) fall 5 % before the base stop from the rt trigger; the earlier 14,5 % was the p0 artefact. A K′ label read is possible but is not one of the 16 stage-A cells.
- **Why it may carry money:** among the after-rt held retests the 24 h minimum falls −9,3 % at the median (TK-1029). An event gate need not classify failed retests well; it must only keep the short more often on the rows that go on to fall far: a money question on arms K′ / A, so FP4 and stage B are the primary readings and FAILED is a side label.
- **Next variants, nearest first:** (1) arm K′ (rt exits, sensors at the rt trigger): his literal object, the largest population (441); (2) T3 / T7 in the moment (exit or stop move at the first fire); (3) T4 sell-fade as the «keep» gate (its K′ flag is 42 % of rows); (4) the survivor re-read at `t_in` + 5 / 15 / 30 s (23 / 15 / 14 failed of 33 and 172 / 112 / 59 held still in the band), by money, not by label.
- **Outsiders kept alive:** the ask wall T8 and H-401 (L2, ≈ 8,4 GB transient, 20-event timing test first); market breadth as the other «alt-market» reading; the spot-perp gap on the 114; OI on a forward collector; the reversed-sign actions of every flag, counted in the same pass.
- **What the protocol cannot see:** the book wall (0 / 367), queue and icebergs, another venue, OI at retest speed, and liquidations on the one retest inside the vendor outage hours.

## 15. Two axes: pre-placement for the run (no result exists; no cell is claimed)

- A stage-A «no» on FAILED will most likely be a **false-minus risk** (power 0,3–0,5 at lift 1,5): write it as «not distinguishable (sees ≥ X at 80 %)», never as «true minus».
- A stage-A «yes» on T3 / T4 carries a **false-plus risk** from impulse (buy share vs `ret10` ρ 0,66): the twin may match it («плюс, не отличим от импульса»). Partials carry a false-plus risk from the gate (≈ 2 null partials expected).
- The only place where a true plus can be read with money is stage B on arms K′ / A, which is path-aware and not limited by the 33 failed.

## 16. Gate 0 note, exact stage-A procedure, stage-B scope (13.12.2026, written before any sensor × label join; part of the prereg)

### 16.1 Gate 0 results (sensor and label files only; no sensor was joined to a label)

- **(a)** The TK-1029 classification is taken as the verified artifact (`retests.csv`: 334 held / 33 failed). A light check runs inside the stage-A script: for every one of the 367 rows the last print at or before `t_in` equals `p_in` of the csv and is ≥ L × 0,997, and the class counts are 334 / 33; the full re-scan of the TK-1029 classification is not repeated (deviation, stated here).
- **(b)** The true rt trigger = `aux_ms` of the rt fill, read for 441 of 441 rt exits (`tools/p42/tk1037/gate0b.py`): trigger before `ext` − 4 ms on 315 rows (`ext` − 4 ms minus trigger: median 6 ms, p90 595 ms, max 22 591 ms; 0 rows with the trigger after it); **219 rows had prints in (trigger, `ext` − 4 ms]** (their v3 sensor windows ran past the decision). K and K′ sensors and labels recomputed at the true trigger (last print at D: age 0 on all rows).
- **(c) Frozen counts (the stage-A script asserts them exactly).** Flags T1 / T2 / T3 / T4 / T5 / T6 / T7: retests (367; T7 of 366) 66 (24 / 42), 93 (36 / 57), 83 (31 / 52), 70 (20 / 50), 55 (23 / 32), 88 (34 / 54), **87** (44 / 43); arm K (72; T7 of 72) 21, 5, 5, 32, 8, 14, **12**; arm K′ (441; T7 of 439) **44, 29, 30**, 184, **47**, 119, **73**. Label marginals: retests FP4 112, +2,5 % first 201, neither 54, minimum ≤ −5 % 150; K 29, 36, 7, 35; K′ **120**, 244, 77, **163**.
- **(d)** every window is read with `span(…, D + 1)`: no print with T > D can enter (asserted in `probe.py`: the span end is D + 1 ms; the last wave bin is cut at D).
- **(e)** the 79 missing hours were fetched (`/data/tk1037/liq/log.csv`: 79 × ok, 76 files written, 3 empty = the vendor outage 24.04.2026 05–07 UTC); T7 on 366 retests (33 failed, 112 FP4), 439 of 441 K′ rows.
- **(f)** no smoke slice: the whole stage A costs minutes. **(g)** the ceiling table needs arm vectors (§16.3).
- Files (sha256 of the bytes written on srv, CRLF): `sensors_retest.csv` `57f0e705ef8a11f8749004f9f09593f65603c6cdc68ccac968428e5fbb3d38ac`, `sensors_K.csv` `eb24e80078bb29337cdb998a31ae8aeba2251b268a35c9b754141d82065ebacb`, `sensors_Kprime.csv` `59aef18c61653cf2206e82bd22ddaa9d92c07a35213d9c6c3e2984ed94e6af85`; `probe.py` `44cbd6bbfec2427116921b8adb367fbaafb06d4bb7043fccaab9679bac769f9c` (adds the second liquidation root), `gate0b.py` `c4c54ae4cbccee070532f99be26881136a96fc1bd1750aba5d60380d233bab70`. The label files stay on srv.

### 16.2 Stage A, exact procedure (script `tools/p42/tk1037/stage_a.py`, one srv process, nice 19; nothing else is read)

- Population: the 367 retests (T7: the 366 with liquidation hours). Labels: FAILED = `cls == failed`; FP4 from `labels_retest.csv`. Strata = the UTC calendar month of `t_in` (16). Flags = the thresholds of §6.
- **Shuffle:** 10 000 permutations of the flag vector within the month strata, seed 1037; statistic X = the label count in the flagged set; `p_up = (1 + #{X_b ≥ x}) / (1 + B)`, `p_dn = (1 + #{X_b ≤ x}) / (1 + B)`; shuffle 5 / 50 / 95 % printed.
- **Frozen sides:** FAILED: T1 two-sided, T2 ↓, T3 ↑, T4 ↓, T5 ↑, T6 ↓, T7 ↑; FP4: every cell two-sided at equal weight. «p on the frozen side» = `p_up` for ↑, `p_dn` for ↓; for a two-sided cell `min(p_up, p_dn)` against half the level.
- **Twins** (count-matched, ties by row id): momentum / own-return twin of §6 (top-n or bottom-n by `ret10_bps` / `own_ret300_bps` / `range_pre_bps` as the table says) and, on FP4, also the volatility twin (top-n `range_pre_bps`). «Beyond a twin» = the sensor's count lies farther from its expected count than the twin's count, on the same side.
- **lead:** the p on the frozen side ≤ 0,05 (two-sided cells ≤ 0,025); the flagged share on the same side of the year's base share in 2025 and in 2026; beyond both twins; the same side without the most frequent flagged coin and without the best month (the month contributing most of the flagged excess). **partial:** p ≤ 0,20 on the frozen side (two-sided cells ≤ 0,10) with both years on the same side; or the p-condition of «lead» met but a twin matches it → «плюс, не отличим от импульса / волатильности». **reversed sign:** the opposite-side p ≤ 0,05 (two-sided cells ≤ 0,025). **not distinguishable (sees ≥ X at 80 % power):** everything else; X by simulation: for lift ℓ in steps of 0,05 (↑) or cut in steps of 0,025 (↓), X_b ~ Binomial(n flagged, min(1, ℓ · base)) against the critical count of the shuffle; X = the smallest effect with power ≥ 0,8 (FAILED and FP4 each).
- **Null-expected partials:** 2 000 permutations of both label vectors within the month strata with the flags fixed; in each, every one of the 16 cells gets its exact hypergeometric p and the partial rule above; the mean and the 5 / 95 % of the number of partial-or-better cells is printed beside the observed number.
- **Printed per cell:** n flagged (2025 / 2026), label count (by year), expected, shuffle 5 / 50 / 95 %, `p_up` / `p_dn`, both twin counts, held lost : failed caught beside the yardstick 21 : 9 (60 s) and 59 : 14 (30 s), window means r4_min / r24_min / r4_max split by class with n and the sum without the top 3, the label, the trial counter. Neighbours (loose ≈ 30 % / strict ≈ 12 % of rows by the sensor's own rank; T7 strict only: ≥ 2 prints in 300 s) are read only for a cell that reached «partial» or better and are counted. Falsifier evaluated as in §4.

### 16.3 Stage B scope in this pass

Stage B (8 flags × arms A / K / K′ = 24 cells) and the in-the-moment readings (4) need per-row P&L vectors of arms A / K / K′ with engine fills and the base exits. TK-1036 has delivered none, no engine cell with the return exit off exists in `/data/tk1024/run` (99 cells: stop / take / size variants only), and a second breakout engine run is not allowed while the TK-1036 runs go on (coordinator, 13.12). **Stage B and the in-the-moment variants are therefore not run in this pass:** they stay in the counter (60) with the status «pending arm vectors», no money number is claimed, and the ceiling table (§10.0 g) is not made. In their place only counting is done, no outcome: the action-set size per flag × arm × year (flagged n, affected rows, «мало сделок» marks below 20 a year). When the vectors exist, the frozen flag files above are applied by `tools/p42/affected.py` unchanged (no flag, threshold or twin is refit) and §10.2 / §11 apply as written.
