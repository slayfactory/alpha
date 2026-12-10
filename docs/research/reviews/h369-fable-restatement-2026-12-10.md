# H-369 — validation and re-statement by the Fable critic, 2026-12-10

Status: **design only.** No prereg outcome was read. One descriptive pass over existing outputs (TK-977 fills × TK-956 wall frames) and a store probe were run; both are flagged where quoted. Hypothesis H-369, coordinator `thr_ty6ae9r46y`.

Owner (verbatim, 10.12.2026): «можно эти все сигналы разметить и протестить в лайте вместе со стеной?» · «я думаю что что то конкретное может увеличить процент угадывания и/или деньги. пусть задачу провалидирует и перепоставит фейл как дойдёт».

## Answer first

1. **Can it be labelled and tested — yes.** The wall stores keep every per-level book row and every trade, so blinking, iceberg refill, layering and pulls can be computed at any wall. No re-extraction from raw data; one more replay pass over the stores (§ 3). ≈ 8 h 40 min from the go to the critic's read (estimate, § 4).
2. **«Все 181 вместе» — no, 3 named groups (≈ 15 features).** 28 of the 181 are the wall model itself; the park's depth / queue / tape (the only park families with a positive lift in TK-954) are already in the wall model; 24 shapes are thresholds of the same measures; liquidations are not in the stores and were fitted noise. What the wall model does not have is the per-level view: real size, fake size, who pushes (§ 1.2).
3. **Hit share alone has no money.** With foresight of the wall's fate — eaten, pulled or held — a market trade keeps at most a few bps after 7 bps of fees (§ 1.1). A better «съедят» forecast is measurable and will be reported as «из 100 сигналов верны N», but it cannot pay by itself.
4. **Best candidate for the hit share:** fake size at the wall — cancels / blinking on the wall's own levels. On the 2026 signals a wall with no cancels in the last 10 s is eaten in 57 of 100 against 21–22 with cancels (42 against 29–33 on the uncovered set); 2025 shows nothing (14 against 8–13). The wall model sees this only netted over 5 levels at ≥ 250 ms.
5. **Best candidate for the money:** an old big wall that is hit and still stands (age + size + absorption / refill), read on the never-wrong line: it is the only cell above zero — +1,2…+3,6 bps after fees in 2026 on walls older than ≈ 1 min or above ≈ 28 000 $ (2025: +0,3…+1,1 on the uncovered set, −2,1…−2,6 on the covered one), against −4,0 / −2,0 on all walls ≥ 12 500 $. To turn it into money the model must be right in ≈ 70–90 of 100 there; today it is right in 13–14 (2025) and 35–38 (2026).
6. **The bounce has no candidate.** No bin of any of the 16 proxies brings the bounce trade closer than 9 bps to zero (best −9,8, typical −15…−25); the always-filled maker bound adds ≈ +9…+13 → ≈ zero at the very best. Resting orders at walls stay «не проверено» only for a queue model on a named subset, and no subset is named by this pass.
7. **Target worth a run:** one cheap run with three reads (§ 4) — hit share with vs without the named groups; money of the named subsets on the existing TK-977 entries; the «old big wall» cell at strict thresholds. A fail of all three closes the park at walls with a short not-tested list. Breakout setups are not repeated (TK-968 already ran exactly «park + wall» there); H-368 takes the same per-level features as inputs, on its own population.

## 1. Which concrete signal, on which target

### 1.1 The ceiling that binds every target (measured, TK-977 review 5 + this pass)

| what is known in advance (look-ahead) | the market trade | net after 7,0 bps, 2025 / 2026 | source |
|---|---|---|---|
| the wall is eaten within 2 s | with the eaters, 2 s | −4,3 / −2,3 (covered); −0,9 / +0,2 (uncovered, per signal) | TK-977 row K; this pass |
| the same, walls ≥ 50 000 $ | with the eaters | −1,8 / +1,8 (covered); +1,2 / +6,0 (uncovered) | review 5 |
| the wall is pulled within 2 s | with the eaters, 2 s | −8,5 / −10,9 | TK-977 cells |
| the wall still stands at the exit | bounce, 5 min | −7,8 / −5,8 | TK-977 cells |
| the wall still stands at the exit | bounce, 30 min | −11,6 / −2,8 | TK-977 cells |

- Gross of the best line (never-wrong eat) is +2,7 / +4,7 bps, +5…+13 on walls ≥ 50 000 $. Fee sets at Bybit VIP 3: taker + taker 7,0; maker + taker 4,9; maker + maker 2,8.
- Consequence: a signal that only improves the forecast of the fate is bounded by this table. A signal can pay only if it predicts the **size** of the move (a money label), or if it lifts the hit share on the one positive cell (big old walls) to ≈ 70–90 of 100. Break-even there: a right signal keeps ≈ +2 (taker exit) … +6 (maker-exit bound), a wrong one costs ≈ −14…−21 (TK-977 «held» cell) → 70–91 right of 100.

### 1.2 The 181 features against the wall model (why 3 groups, not a dump)

| block | n | where it is today | H-369 |
|---|---|---|---|
| TK-950 | 28 | = family `tk950` of the wall model (same features, side-normalised) | in the base set W |
| park: walls, depth, queue, tape | 12 + 10 + 6 + 14 | side-normalised twins in W (`depth` 7, `queue` 3, `tape` 7, `context` 8); TK-954: depth +0,025 and tape +0,028 Δ AUC, the rest ≤ +0,003 | in W |
| park: flow add / cancel / fill by zone | 30 | W has it at the wall only (`wallflow` 6), netted over the 5 wall levels on a ≥ 250 ms grid | per level, zones around the wall → G1 – G3 |
| park: iceberg refill + absorb | 12 + 1 | not in W | **G1 real size** |
| park: blink + spoof pulls | 14 + 10 | not in W (only the netted cancel) | **G2 fake size** |
| park: layering ladders | 4 | not in W | **G3 who pushes** |
| park: stuffing | 2 | `rows3_rel` in W | keep W's, no new feature |
| park: combo | 4 | products wall × blink | dropped: a tree builds products itself |
| park: liquidations | 10 | not in the stores (TK-931 files, partial hours); TK-954: 33–42 % of the gain at Δ AUC ≤ 0 = fitted noise | dropped |
| TK-935 shapes | 24 | S1–S19 = thresholds of the measures above; A1–A3 describe the outcome after the entry | dropped: thresholds are the tree's job |

Why not all 181: in TK-954 the same model with the park added fell from 35,5 to 22,4 right of 100 (2025) — overfit on 157 columns, train AUC up, test AUC down. On breakout setups «park + wall» is already measured: TK-968 set A = TK-950 28 + park 129 + 24 shapes — at the signal true−, after the entry = the price, eat forecast 7–18 % against 26,5 % of the simple rule.

### 1.3 Candidates, best first (mechanism = who pays us)

| # | group (features per level, side-normalised to the wall) | mechanism | target | prior from data |
|---|---|---|---|---|
| 1 | **G2 fake size**: blink cycles and $ on the wall's levels c ± 2 (10 s / 30 s, ÷ the coin's own trailing rate); cancelled-without-fill share at the wall; same-side big levels pulled within 1 % (30 s); the wall re-posted further from the price as it approaches | a wall that is cancelled and re-posted is not a commitment: it is pulled or steps away instead of being eaten; the payer is whoever traded on the displayed size | hit share of «съедят» (fewer false alarms: the «pulled» cell is 14 / 5 of 100 E trades) | this pass, E signals: no cancels in 10 s → eaten 57 of 100 vs 21–22 (2026 covered), 42 vs 29–33 (2026 uncovered), 14 vs 8–13 (2025) — one year only; money flat (−11…−18 in every bin) |
| 2 | **G1 real size**: refill after a fill at the same level within 1 s (÷ P, 10 s / 30 s); refill ÷ fill; taker flow absorbed while the wall stays ≥ 0,8 · P; share of the flow in seconds when the near best did not move; with W's `age_s`, wall $ | a wall that is hit and refilled is a real buyer / seller with more behind it; takers who cross into hidden size pay. If it holds → bounce; if such a wall is finally eaten → a real stop-run (the only positive never-wrong cell) | money: the «old big wall» cell on the eat side; the bounce only as a bound | this pass: never-wrong eat by wall age top tercile −2,1 / +1,2 (covered), +1,1 / +2,4 (uncovered); by wall $ top tercile −2,6 / +1,7 and +0,3 / +3,6. Bounce by the refill proxy: flat among positive values (−14,7…−16,3 / −18,9…−20,7). TK-935 on our level: iceberg refill 20 stops vs 23,5 expected — nothing, at 50 stops |
| 3 | **G3 who pushes**: ladders (≥ 3 levels within 10 ticks added in 5 s) on the side that pushes the price into the wall; that side's depth now ÷ 30 s ago; its blink and pulls; depth between the price and the wall now ÷ 10 s ago | real pressure (ladders that stay, stacking) → the wall is eaten; fake pressure (blinking, pulled) → the push ends at the wall | hit share of «съедят» | W's opposite-side proxies (`opp10_norm`, `oppwall50_r`) give AUC 0,44–0,49 inside the signals — weak; TK-935: layering fires on 80–94 % of events at 100 ms granularity → needs a size cut |

Honest size of the expectation (a guess, not a number for decisions): the hit share may move by a few of 100, mostly in 2026; money above zero is unlikely on any read. The run is still the best-powered test these signals will get: 10⁴–10⁵ wall events against 50 stops in TK-935 and 20–28 stops a year on the setups.

### 1.4 Targets that were asked about

- **Walls ≥ 50 000 $ (≥ 28 000 $ here).** The only positive ceiling. Kept as read R3 (§ 4). Count in the TK-977 sample: 2 068 + 3 503 signals in 2025, 198 + 685 in 2026 at ≥ 50 000 $.
- **Resting order / maker.** Entry with the eaters by a resting order does not exist (review 5). Bounce with resting orders: bound = taker result + ≈ 9…13 bps (fees 4,2 back, two spreads 1,7 / 3,1, depth) with an always-filled order and no adverse selection — labelled «модель, на допущении: заявка всегда исполнена». Applied to the best proxy bins of this pass (−9,8…−15,8) it gives ≈ −7…+3. It is carried in R2 as a bound that can only close the question; a queue-model replay is a next step only if the bound is above zero in both years on a named subset.
- **Breakout setups of P-42.** Not repeated: TK-968 (set A, full windows) and TK-956 step 2b (wall score at L, 83–87 % of the signal frames outside the model's domain) are this test. The only lead stays H-361 (wall at L after +3 min, 0,61–0,66 against the price 0,60).
- **H-368 (level + wall on a volatile coin).** A different population: a wall at a pivot in a momentum regime; «no continuation after the eat» of TK-977 is an average over all K = 3 walls. H-368 gets its own re-statement; G1 / G2 from this run enter it as ready features (same kernel, same stores for the coin-days that overlap; book data at H-368 moments exist for 6 of 735 trades — an extraction is part of H-368, not of H-369).

### 1.5 The descriptive pass (existing outputs; not a prereg read)

`tools/p42/h369/desc_proxy.py`, srv `/data/h369/out/proxy.md` (copy: `docs/research/reviews/h369-fable-proxy-table-2026-12-10.md`). 99 455 TK-977 entries with the wall left ≥ 12 500 $ at the decision (rows E, bounce held to H, never-wrong K), per signal, no one-position filter, 4 ms, 2 500 $, taker + taker; 16 proxies read from the wall frame (W's own features and 3 combinations), bins = zero / terciles pooled over both years; covered and uncovered apart. Looks: 16 proxies × 4 blocks × 2 coverage sets = 128, all in the table. Check against TK-977: E covered n 14 156 / 1 529, net −12,2 / −16,0 (reader: 14 156 / 1 529, −12,2 / −16,3 with the one-position filter).

| block (covered; uncovered in brackets) | base 2025 / 2026 | range over all bins with n ≥ 100 | what moves it |
|---|---|---|---|
| E, right of 100 (eaten ≤ 2 s) | 13 / 38 (14 / 35) | 5…27 / 18…57 | `fill10_P` top tercile 24 / 49 (25 / 45), `tow_burst` top 18 / 48 — both already in W; no cancels at the wall 14 / 57 (15 / 42) |
| E, net bps at 2 s | −12,2 / −16,0 (−14,0 / −17,3) | −9,2…−19,1 | nothing: every bin loses ≥ 9 bps |
| K never-wrong, net bps at 2 s | −4,0 / −2,0 (−0,9 / +0,2) | −5,9…+4,2 | wall age top tercile −2,1 / +1,2 (+1,1 / +2,4); wall $ top tercile −2,6 / +1,7 (+0,3 / +3,6) |
| bounce 5 min, net bps | −16,2 / −24,3 (−18,6 / −19,9) | −9,8…−70 | covered: add / cancel activity at the wall top tercile −13,5 / −15,8 vs none −21,7 / −40,3; **not repeated on the uncovered set** (−18,6 / −22,4 vs −16,3 / −18,8) |
| bounce 5 min, wall standing at the exit, of 100 | 16 / 21 (9 / 11) | 2…31 | wall age top tercile 19 / 31 (11 / 18) |

Reading: (i) inside the signals the hit share is driven by «the wall is already being hit», which W has; the new handle is cancels at the wall, in 2026 only; (ii) no proxy separates money on the E trade or on the bounce by the ≥ 12–16 bps needed; (iii) age and size of the wall lift the never-wrong line to about zero and slightly above. The per-level features must add what these coarse proxies do not show. The cuts of read R3 come from this pass → «найдено на этих данных».

## 2. Thesis (before the run)

**At a wall the money is not in the wall's fate (foresight ≤ fees) — if the park adds anything, it is by telling real size from fake size per level: an old big wall that is hit and refilled (real) against a wall that blinks or is pulled (fake). It must show as ≥ +5 right of 100 at the same number of signals, or as a named subset with net money > 0 in both years, or as ≥ 70 right of 100 on old big walls; if none — the park is closed at walls.**

## 3. Feasibility — the TK-956 wall stores

Format (`tools/p42/tk956/extract.py`, `pack.py`, `book.py`): per coin-day `[day − 1 h, day + 24 h)`, **every book update row within R ± 1,8 %** (`b_t` ms, `b_k` tick, `b_q` absolute size of the level, `b_bid`, `b_f`: 0 update / 1 provider snapshot / 2 level entering the band), resets `rs_*`, band anchors `an_*`, **every trade** (`tr_t`, `tr_k`, `tr_q`, `tr_bm` taker side, `tr_id`). Exact within ± 1,5 % of mid. This is the same information TK-935 `pressure.py` used (absolute level sizes + trades), so its accounting applies unchanged: Δ size < 0 → fill (up to the prints at that price) + cancel; Δ > 0 → add, refill if the level traded within 1 s; blink = add then cancel ≥ 0,5 of it at the same price within 3 s with no fill; ladder = ≥ 3 adds within 10 ticks in 5 s.

Store probe (`tools/p42/h369/store_probe.py`, srv `/data/h369/out/probe.jsonl`; one pass of that accounting over the whole band, adds / cancels ≥ 2 500 $, no outcome read):

| coin-day | tick, bps | book rows | batch gap p50 / p90, ms | trades | adds / cancels | fills | refills | blinks | first-seen adds, % of add $ | pure-python s |
|---|---|---|---|---|---|---|---|---|---|---|
| TWT 2025-09-07 | 1,4 | 554 389 | 119 / 895 | 23 778 | 2 147 / 1 895 | 7 622 | 1 863 | 74 | 1,4 | 1,3 |
| TWT 2026-08-03 | 2,7 | 295 425 | 154 / 1 466 | 22 674 | 2 401 / 1 861 | 7 416 | 1 560 | 193 | 2,0 | 1,0 |
| 2Z 2025-10-04 | 0,2 | 21 842 817 | 53 / 111 | 1 432 362 | 433 376 / 429 209 | 604 638 | 263 148 | 295 150 | 0,1 | 56,9 |
| FIDA 2026-03-21 | 6,8 | 320 082 | 164 / 1 646 | 23 545 | 463 / 557 | 8 506 | 1 696 | 27 | 1,7 | 0,8 |
| LRC 2025-11-26 | 1,8 | 1 440 968 | 83 / 518 | 45 443 | 2 868 / 2 661 | 19 519 | 3 427 | 108 | 2,0 | 3,1 |

- **Verdict: the stores carry what G1 – G3 need.** No replay of raw CHFT, no new downloads. One more pass over the 2 436 scored coin-days read in place from `/box/alpha/tk956/store` (as TK-977 did).
- Cost: the accounting is 0,8–3,1 s per ordinary coin-day in pure python, 57 s on a 21,8 M-row day; as a numba kernel next to the wall replay it is the size of the TK-977 fill pass (21 min on 7 cores) — batch estimate ≤ 75 min with the features. Features are written only for frames of walls with ≥ 12 500 $ left (srv `/data` has 14 GB free — outputs ≤ 3 GB, counted on the smoke).
- Limits to write into the prereg: (1) rows are net per provider batch (p50 53–164 ms): a blink inside one batch and an add + cancel at one price inside one batch are invisible — the TK-935 limit; (2) L2 has no order ids: «refill» is an add after a fill at the same price, fills are matched by price; (3) snapshot rows (`b_f` 1), entering rows (`b_f` 2) and the first row of a level after a book clear are not flow (first-seen adds are 0,1–2 % of the add $ after the warm-up hour — small); (4) blink is a coin label unless divided by the coin's own rate: 295 150 cycles a day on a 0,2-bps tick against 27–193 on 1,4–6,8 bps; (5) the liquidation group cannot be built from the stores; (6) 2025 books have no snapshots and 47 % of the 2025 episodes follow an unrepaired gap (PS-1284) → every line also on the gap-clean subset; (7) `tools/p42/tk954/park.py` is written around the level L of a short setup — the wall version is the same accounting with zones around the wall centre c (at c ± 2; between the price and the wall; beyond the wall to 60 bps; the opposite side within 20 / 50 bps).

## 4. Re-stated task

**Question.** Do per-level «real size / fake size / who pushes» signals, added to the wall model on walls with ≥ 12 500 $ left, lift the share of right «съедят» signals and / or give a named subset with money after fees?

**Data.** The 2 436 scored coin-days of TK-956 / TK-977 (100 coins, random days, test months 2025-09 … 2026-11), walk-forward by month (train on earlier months), frames of TK-956 restricted to a wall with ≥ 12 500 $ left at the frame; stratum ≥ 28 000 $ and age ≥ 84 s beside (R3). Full set and gap-clean subset. Fills = TK-977's (`tools/p42/tk977/book_q.py`, 4 ms, 2 500 $, book walk; 200 ms and 500 $ beside).

**Feature sets (same rows, same months, same LightGBM parameters as PS-1240).** W = the 59 wall features; W + G1; W + G2; W + G3; W + G1–G3 (≈ 15 new). Beside: W as fitted in TK-956 (existing scores) and W + 15 columns shuffled within the coin-day — the chance line for «more columns»; train-vs-test gap per set (the TK-954 overfit check).

**Three reads.**

| read | target | comparison | reading | passes when |
|---|---|---|---|---|
| R1 hit share | «съедят» = eaten within 2 s (TK-956 label w2) | W + group vs W at the same number of signals per month (top-k by score, k = W's count at its walk-forward threshold); first signal of a wall | «из 100 сигналов верны N», base rate beside («из 100 случайных кадров съедают M»), per year and month | ΔN ≥ +5 of 100 in both years, paired calendar-day-block interval above 0 at 1 − 0,05 / 4, same sign in ≥ 2 of 3 months of each year, above the shuffled-columns line, full and gap-clean agree |
| R2 money of named subsets | net $ and bps of the TK-977 trades (E with the eaters at 2 s and 10 s; bounce at 5 min and 30 min) on the existing entries, no new fills | a subset by one named feature (≤ 2 per group, tercile cut taken on the other year, both ways) vs all entries and vs a same-size W-score subset | net per trade taker + taker 7,0 bps; beside maker-exit 4,9 and the always-filled maker bound 2,8 (bound, can only close); wins n · $, **stops n · $** (< −15 bps), **small minuses n · $** (−15…0) as separate lines, per year and month; max stops / minuses in a row per coin | TK-977 rule: net > 0 in both years and in ≥ 2 of 3 months of each, interval excludes 0 on the confirming year, still > 0 without the top 3 coins and top 3 days, 200 ms same sign |
| R3 old big walls | «съедят» on walls ≥ 28 000 $ and older than 84 s (cuts from § 1.5, «найдено на этих данных») | W + G1–G3 vs W, precision at the top 1 / 0,5 / 0,1 % of frames | right of 100 and signals n per year and month; money of those signals with new fills only if the gate holds | ≥ 70 right of 100 at some rate with ≥ 100 signals in each year → fills (`run.py fill`, 21 min) → money by the R2 rule |

- Trials: R1 4 sets; R2 6 features × 2 directions × 4 trade lines = 48; R3 3 rates × 2 sets = 6; total 58, stated in the report. Wall-size and side splits are descriptive.
- Power: an R2 subset of a third of the E entries is ≈ 4 000–4 700 trades in 2025 and ≈ 400–500 in 2026; with ≈ 25 bps spread of a trade's result an effect of the size needed to cross zero (12–16 bps) cannot be missed; an effect below 5 bps can, and would not reach zero anyway.
- No account curve, перехай or Sharpe on this sample (random days) — money per trade and per month, as in TK-977; continuous days only if a read passes.
- Position 2 500 $ (the TK-977 fills), 500 $ beside; not the 1 500 $ of the breakout position — the entries and the book walk are TK-977's.
- **Verdict.** Any read passes → «кандидат» with its next step (R1 → R2 on the new model's signals with new fills; R2 maker bound > 0 → queue-model replay, own prereg; R3 → continuous days). None passes → H-369 «не работает», true negative for the park at walls with market orders and by the maker bound. Not tested, to be listed: per-order data (L3), blinks faster than a provider batch, K > 3, other exchanges, walls at a level (H-368).

**Steps and time (agent pace, estimate; sequential).**

| step | min |
|---|---|
| prereg section from this document (`chron.py psec add --prereg`) + critic | 40 |
| flow kernel (numba, per-level accounting inside the wall replay, zones around c) + features G1 – G3 | 150 |
| identity check vs the pure-python accounting on 3 coin-days (one of them a 20 M-row day) | 30 |
| smoke: 3 coin-days, seconds and GB, restricted-frame count | 20 |
| batch on srv, 7 cores, MemoryMax as TK-977 | 75 |
| fits: 6 sets × 15 months on the restricted pool | 60 |
| readers R1 – R3 (reuse `tools/p42/tk977/read.py` blocks) + run | 105 |
| critic on the one read | 40 |
| **total** | **520 = 8 h 40 min** |

## Weak points of this re-statement

- The proxies of § 1.5 are W's own coarse features; «no money gradient» there does not prove the per-level versions have none — it sets the bar (≥ 12–16 bps on the E trade, ≥ 10 on the bounce).
- § 1.5 is per signal, without the one-position filter and without intervals; the covered and uncovered sets disagree on the bounce gradient, so it is not a finding.
- The 2026 signals sit in few coins (TK-977: two coins = 84 % of the 2026 signals): the 2026-only cancel effect may be a coin effect; R1 needs the top-3-coins line.
- The R3 cuts were chosen after looking at outcomes on the same sample; a pass there needs continuous days before any money claim.
- The maker bound assumes a fill at the touch with no adverse selection; it can close the bounce, it cannot open it.
- G2 and G3 are limited by the batch cadence (53–164 ms): fast spoofing is invisible in this data at any cost.
