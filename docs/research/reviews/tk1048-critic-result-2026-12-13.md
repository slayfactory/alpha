# TK-1048 — critic of the RESULT (PS-1387, L-952 prereg, L-957 result), 13.12.2026

**Verdict: FIX (text only, 6 lines; no rerun, no label moves, no owner question).** The run follows PS-1387; the ladder is applied as written; every label stands («seen only, found after the look»). Three readings in the card overreach (the look-null «above», the MAD mechanism, the forward cells) and one decisive fact is missing (what drives перехай). Object read: `kb/task/TK-1048.md` (SHA 0f8506e44), `kb/task/TK-1048/data/report48.md`, `trades48.csv`, `coins48.md`, `protocol-draft.md` §12, `tools/p42/tk1048/read48.py` (T-persist, union and look-null draws), `tools/p42/tk1040/read40.py` (`persist_u`, `lists_from_u`, `run_cell`), srv `robust40.py` (перехай definition). Run by the critic (srv, idle, one python process, seconds): the base L1 first-come rows (`ev_tape.load_cell`, 615 trades, Σ +50.47 %, 42 stops — G0 reproduced) minus the affected rows of `trades48.csv` → daily equity of cells 4 / 13 / 18 / 19, the перехай stretch with dates, the dropped part inside it, calm-weight blends. Cells 4 / 18 reproduce to the reported sums (kept +43.14 / +44.30 % = +2.70 / +2.77 pp a month, перехай 97 d); 13 / 19 within 0.4 % (their 4 knock-on rows not added). Script: srv `/tmp/crit48.py` (copy in the critic's scratchpad).

## 0. My reading of the owner's words (before the card's)

- «Нет, рискованные монеты Давай пробовать» → trade the risky coins, the keep side (after TK-1040's stop-list lost money).
- «Не понимаю, что значит рискованный там, где что много натра, большой ход за какой период?» → risk in plain market numbers, period stated: NATR and «большой ход». Met: NATR30h / BIG60 with windows stated, twins NATR14d / NATR5m.
- «какой смысл доволять рискованность как часто уходит против нас?» → no risk score from adverse-move frequency. Met for the headlines; cell 16 (the C composite with S2 / S3 = exactly that form) stays a comparison row — correct, and it must not be relabelled «his best» later although it is the most stable list.
- «Мад толькл сразу делай оптимизированным» → MAD as a counted cell, optimized. Met (cell 20, partition select, exact).
- В-299 «меня слабо интересуют метрики авг меня интересуют устойчивость стратегии и помесячные метрики» → monthly table + robustness block. Met; averages appear only as the ladder's pooled Δ.
- Ours, unchanged from the protocol record: «∪ Y60», the 20 / 40 / 60 cuts, X = 0.5, the 30 / 60-day windows. His reading (N20 + U, B20 + U) ran beside ours as co-headlines: the framing held.

## 1. Gates, past-only, deviations

- **Past-only:** G1 masked rebuild byte-identical (9 968 rows); windows d0−60 … d0−1, list by SIGNAL month, table by entry month; age at the signal; U = no valid score at the month start, which a live rule can apply to a coin that appears mid-month (159 such coin-months). No look-ahead found. The inherited one is the pool: `P42_SYMS` c539 is a list fixed at one date (17 delisted contracts outside) — see §3 (5).
- **Deviations — none changes a label:**
  1. T-persist / ladder readings: «above the T-persist p95 = above BOTH ρ=1 and ρ-matched» is the strict side for labels 4–6; the falsifier reads «Δ ≤ either p95», the easy side for «wrong». Both directions are conservative for the hypothesis. Moot for labels: every headline fails the stability bar (перехай ≤ 61 d) whatever the T-persist reading. One disclosure the card lacks: the protocol wrote the falsifier bar as «≈ −0.44 for a 390-trade list»; the measured ρ=1 p95 is −0.26 / −0.27. Against the pre-written −0.44, cell 18 (Δ −0.39) would NOT be falsified; against the measured band it is. The measured band is the defined quantity, so the reading is right, but cell 18's «wrong» hangs on a band tighter than the protocol expected → FIX 6.
  2. 7 extra real lists: the real counterpart of «best of 3 cuts» inside the look-null; priced by the look-null itself. Not forking.
  3. Seeded `xk` rows, THREADS = 8, window order: gated by G2 (14 / 14 byte-equal) and G3 (per trade identical, 0 engine trades on a skipped signal). Not forking.
  4. 8 score shards: G1 byte-identical. Not forking.
  5. G6 two coins (AIAUSDT, PUMPUSDT, first bar 89–124 d before `onboardDate`): 0 base trades → no cell moves. 5 trades on coins outside the month's pool → U by construction (kept by `+U` / Y); consistent with the U reading.
  6. DSR on the cell's own series: info only.

## 2. The attack

### (a) Why the opened-sum «promise» did not «carry» — it did carry; the test cannot show a gain

- TK-1040's opened sum said: the riskiest fifth and the new coins hold most of the money. The run confirms it exactly: by NATR quintile of the 615 base trades, Q5 287 trades +31.6 %, unscored (new) 125 trades +14.0 %, Q1–Q4 203 trades +4.9 % (sum +50.5 %, reconciles). C20 ∪ Y60 keeps +47.0 of +50.5 %, N20 + U keeps +44.3 % on 413 of 615 trades.
- A skip-only list on this engine cannot add money: one slot (`run_cell`, `busy = ext`), knock-on 0–4 rows a cell, 0 engine trades on a skipped signal (G3) — the freed slot is almost never used. So every keep-list's month % = base − the dropped part's sum, and the dropped calm part is positive (+6.16 % on 202 trades for cell 18 = −0.39 pp a month). The «promise» was concentration, and concentration is what was measured; «holds within 0.5 pp» was the right test, and the interval (±0.85) is too wide to prove it either way.

### (b) Open the sum: what the calm coins do (the перехай driver — missing from the card)

Cell 18's dropped part (202 trades, 11 stops, 37 long wins), by entry month, n · stops · Σ %:

| month | 25-08 | 25-09 | 25-10 | 25-11 | 25-12 | 26-01 | 26-02 | 26-03 | 26-04 | 26-05 | 26-06 | 26-07 | 26-08 | 26-09 | 26-10 | 26-11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| n · stops | 8·0 | 5·1 | 16·2 | 22·0 | 10·0 | 9·1 | 12·1 | 8·0 | 12·2 | 15·0 | 19·1 | 11·0 | 16·2 | 17·0 | 21·1 | 1·0 |
| Σ % | +1.12 | −2.71 | −1.22 | +1.77 | +1.75 | −0.62 | −1.70 | −0.10 | +0.29 | +1.71 | +2.41 | +2.06 | −1.31 | +4.21 | −1.72 | +0.21 |

- The calm part pays in 9 of 16 months and costs in 7; its Σ +6.16 % ($30.8 on $500) is ≈ nothing without its top 5 trades (−0.95 %).
- **перехай driver (measured):** cell 18's 97-day stretch is **19.06 → 24.09.2026**; inside it the kept part earns **+0.95 %**, the dropped calm part **+7.30 %**, the base +8.24 %. The calm part outside that stretch: −1.14 % over the other ≈ 13 months. The base's own 49-day stretch (13.02 → 03.04.2026) is the opposite: there the calm part costs −2.46 %. Cells 13 / 19: 162-day stretch 02.06 → 11.11.2026, kept +1.61 %, dropped +9.31 %.
- Reading: the calm coins earn ≈ 0 in money but are **out of phase** with the volatile ones — they paid through summer 2026 when the volatile coins stalled, and they made the base's worst stretch in Feb–Apr 2026. перехай is set by whichever of three stretches is longest (window start Aug–Oct 2025, Feb–Apr 2026, Jun–Sep 2026); a skip removes one counterweight and the summer stretch wins. On L1 the skip form lengthens перехай in 19 of 19 cells (62–178 d against 49): a structural fact of skipping a positive, out-of-phase part, not a property of NATR.

### (c) Push the other way: a SIZE tilt instead of a skip (critic's look, not a trial)

Calm coins kept at a smaller size (position < deposit on them, no leverage); daily path, seen data, 3 weights looked at by the critic after everything was seen — **these are 3 new looks; if any is adopted it is counted (43 → 46) and runs forward only:**

| calm weight (cell 18's dropped coins) | pp a month ($ on $500) | перехай d (stretch) | max DD % |
|---|---|---|---|
| 0 (= cell 18, skip) | +2.77 (+13.8) | 97 (19.06–24.09.2026) | 5.3 |
| 0.25 | +2.87 (+14.4) | 93 (01.08–01.11.2025, window start) | 4.4 |
| 0.5 | +2.96 (+14.8) | 56 (01.08–25.09.2025, window start) | 5.5 |
| 0.75 | +3.06 (+15.3) | 48 (13.02–02.04.2026) | 6.7 |
| 1 (= base) | +3.15 (+15.8) | 49 (13.02–03.04.2026) | 8.0 |

- Month % is linear in the weight (Δ = −0.39 × (1 − w)); max DD falls monotonically; перехай is NOT monotone (97 → 93 → 56 → 48 → 49) because it jumps between the three stretches; at w ≤ 0.5 it is the window-start stretch, which depends on where the stored rows begin (01.08.2025) — a boundary number. One realization each.
- Size-up on the kept set instead (×1.139 to the base month %, = leverage 1.14, owner question В-274): перехай stays 97 d (перехай is scale-invariant — size never moves it), max DD 6.05 % against 7.98 %. TK-1040 already showed the risky-coin size-up is mostly exposure (C U: +0.79 against +0.59 for a uniform scale). So the owner's first number (перехай) can only be moved by **timing / mix**, not by size on the risky coins.

### (d) MAD vs NATR vs V30 — which ranks better, and why

| score | 20 % alone (kept trades · Σ %) | ∪ Y60 at 20 / 40 / 60 % | + U at 20 % | T-match position (+U / ∪Y60 cell) |
|---|---|---|---|---|
| NATR30h | 288 · +30.2 | −0.46 / −0.42 / −0.44 | −0.39 | 91 (cell 18) |
| NATR5m | 287 | −0.54 / −0.53 / −0.53 | — | — |
| NATR14d | 242 | −0.53 / −0.21 / −0.55 | — | — |
| V30 | 278 | −0.70 / −0.63 / −0.44 | — | — |
| MAD | 244 · +24.3 | −0.79 / −0.31 / −0.69 | −0.72 | 88 (cell 20) |
| BIG60 | 247 · +19.5 | −0.54 / −0.37 / — | −0.47 | 94 (cell 19) |

- At 20 % NATR30h leads; at 40 % MAD (−0.31) and NATR14d (−0.21) beat NATR30h (−0.42); at 60 % NATR again. The order flips with the cut; the gaps (0.1–0.3 pp) are a third of the interval half-width (≈ 0.85). **No score ranks distinguishably.** M20's larger loss at 20 % is mostly the size of the cut: it keeps 44 fewer trades (244 against 288) and its kept Σ per kept trade is the same as N20's (+24.3 % on 244, +30.2 % on 288). At matched trades (T-match) the two sit at the 88th and 91st percentile.
- The card's mechanism «the money is in the spikes, which NATR counts and MAD removes» is a guess stated as a finding → FIX 2. What the data do say: every volatility measure (range, true range on any bar, MAD, BIG) finds the same 70–96 % of coins; the engine already trades mostly there (NATR Q5 holds 287 of the 490 scored trades); the jumpiness ratio NATR ÷ MAD is the only one that separates something new (Q5 200 trades +25.9 %, 9 stops; Q4 117 trades, 12 stops) — descriptive, one look.

### (e) The look-null «above» for N20 + U is mostly trade count

`draw_union` (T-persist∪ / +U) and `look_null` cut random lists by **coin count** (`kS`, `klist`), not by trades. NATR's top fifth holds 288 trades; a random fifth of the same coin count holds ≈ 98 (model: 20 % of 490 scored trades). So «Δ − T-persist+U p50 = +1.48 above the look-null-U p95 +1.14» measures mostly «NATR picks the coins the engine trades on» — mechanical, not a risk ranking. At matched trades (T-match / T-persist ρ=1 / ρ-matched, which ARE trade-matched in this run) cell 18 sits at 91 / 91 / 95. The pre-registered statistic is as written (no relabel); the card must say what it measures → FIX 1.

### (f) Forward cells see no new listings

- Forward runs on c539, a closed list: the pool is 539 from 2026-09 on; young pool coins 15 / 8 / 7 / 4 in 2026-08 … 11; unscored coins 7 / 7 / 3 / 2. Coins listed after the list date never enter the engine. So from D0 the `+U` / `∪ Y60` part of cells 4 / 13 / 18 / 19 is empty **by construction, not by regime**: forward cells 4 / 18 ≈ cell 1 (N20 alone: label 2 on seen, Δ 2026 −1.12), 13 / 19 ≈ cell 12 (B20 alone: label 2, Δ 2026 −1.65). Seen Q3-26: cell 18 −5.0 against N20 alone −5.5; Q4-26 identical. The forward window cannot see the object «new listings» (В-272). The card says «on forward days the ∪ Y60 cells are the score cells» but not why, and not what that means for the forward label → FIX 3.
- The new-listing part is also the most survivorship-exposed part of the seen result: a coin listed in 2025 is in c539 only if it lived to the list date (17 delisted contracts are outside); the U part's +14.0 % on 125 trades is measured on survivors. Sign not counted → FIX 4.
- Status: D0 = 14.12.2026, 0 forward days read, 11.12–13.12 unused; label at ≥ 120 days AND ≥ 150 base setups (≈ 2027-04).

## 3. Two axes (a label each, not a closure)

| result | the card claims | my cell | the check behind it |
|---|---|---|---|
| keep-list N20 + U / N20 ∪ Y60 holds the month % (H1u / H1 first half) | − at this definition (Δ ≤ T-persist p95), label 7 | **true − for «adds money or beats random lists»** (a skip cannot add: knock-on 0, Δ < 0 both years); **unclear, not −, for «holds within 0.5 pp»** (interval [−1.24, +0.47]; the «wrong» rests on a measured band −0.26 tighter than the pre-written −0.44) | §1 dev. 1, §2 (a) |
| перехай lower (second half) | − at this definition | **true −** for the skip form: 19 of 19 L1 cells longer; mechanism measured (calm part +7.30 % inside the 97-day stretch, kept +0.95 %) | §2 (b) |
| what lifts the list = the new-listing part (2025) | + | **true + on seen 2025, forward-blind** (c539 closed: the forward cannot test it), survivorship-exposed | §2 (f) |
| MAD worse than NATR because «money is in the spikes» | + (mechanism) | **false +** for the mechanism (order flips at 40 %; per kept trade equal at 20 %); true for «M20 + U costs more at 20 %» by cut size | §2 (d) |
| N20 + U above the look-null-U p95 | + (info) | **false + risk**: coin-count-matched statistic, mostly trade count; trade-matched 91–95th | §2 (e) |
| calm coins earn little, not zero | + | **true +, incomplete**: ≈ 0 money (−0.95 % without its top 5 trades) but the out-of-phase counterweight that sets перехай | §2 (b) |
| A8 side line (cell 17) | label 7 | unclear; regime line (TK-1036), 2025 −1.26 / 2026 +0.01; перехай 51 against 56 is the only L-line cell where a skip shortens перехай | table |

Attack on the − cells: is «keep-lists do not work» a false −? For money, no (structurally a skip cannot add). For stability, the − is real for the SKIP form only; the same coins at a smaller calm weight (§2 c) is the form the − does not cover.

## 4. FIX list (card text; the coordinator applies; Chronicle amendment to L-957 with FIX 1–3)

1. `kb/task/TK-1048.md:21` → after «the best real + U list +1.48 (N20 + U) against p95 +1.14 (above)» add «— coin-count matched: NATR's top fifth holds 288 trades against ≈ 98 for a random fifth (model), so the margin is mostly the trade count; at matched trades (T-match / T-persist ρ=1 / ρ-matched) cell 18 is at 91 / 91 / 95».
2. `kb/task/TK-1048.md:25` → replace «the money is in the spikes, which NATR counts and MAD removes» with «at 20 % M20 keeps 44 fewer trades than N20 (244 · +24.3 % against 288 · +30.2 %): the gap is the cut size; at 40 % MAD ∪ Y60 −0.31 beats N40 ∪ Y60 −0.42, at 60 % NATR leads again (−0.44 against −0.69): no score ranks distinguishably (gaps 0.1–0.3 against a half-width ≈ 0.85); the spike mechanism is a guess».
3. `kb/task/TK-1048.md:15` and `:120` → «the forward runs on c539, a closed list (pool 539 since 2026-09, young pool coins 4 in 2026-11): coins listed after the list date never enter, so the + U / ∪ Y60 part of cells 4 / 13 / 18 / 19 is empty forward by construction; forward cells 4 / 18 ≈ cell 1 (N20 alone, label 2 on seen), 13 / 19 ≈ cell 12; the new-listing lever is not tested by this forward».
4. `kb/task/TK-1048.md:123` → add «the young part (U: +14.0 % on 125 trades) is the most survivorship-exposed component: c539 holds only coins alive at its date (17 delisted contracts outside); sign not counted».
5. `kb/task/TK-1048.md:23` → add «the calm part's Σ +6.2 % (cell 18's 202 dropped trades) is +7.3 % inside 19.06–24.09.2026 and −1.1 % outside it (−0.95 % without its top 5 trades); cell 18's 97-day перехай stretch = 19.06–24.09.2026 with the kept part +0.95 %; the base's 49-day stretch 13.02–03.04.2026 has the calm part at −2.46 %: the calm coins are an out-of-phase counterweight, this is the перехай driver (critic record §2 b)».
6. `kb/task/TK-1048.md:20` → after «at or below the T-persist ρ=1 p95 (−0.27 / −0.26)» add «(the protocol pre-wrote this bar as ≈ −0.44; against −0.44 cell 18 would not be falsified: the «wrong» rests on the measured band)».

## 5. Development (relayed uncut)

- **What works:** the machinery (score table in 45 s, one reader, `xk` reproduces keep-lists per trade, the null set); the owner's plain definitions with periods stated; the concentration is real — the volatile fifth + new coins hold +44.3 of +50.5 % on 413 of 615 trades, max DD 5.3 % against 8.0 %, months ≥ 0 13 against 12, 11 fewer stops.
- **Why it does not lift the month %:** a skip on a one-slot engine that rarely binds cannot add; the calm coins are ≈ 0 money but out of phase with the volatile ones (they carried summer 2026), so skipping them costs перехай, not money.
- **Nearest to working:** his N20 + U (cell 18) as the risk-reduction form (DD −2.7 pp for −0.39 pp a month); cell 16 (C20 ∪ Y60) is the most stable list but uses the adverse-move scores he rejected — comparison only.
- **Next, in order of cost:**
  1. **Calm-weight tilt as a counted forward row** (calm coins at 0.5–0.75 of the position, no leverage): seen-data look +2.96 / +3.06 pp a month, перехай 56 / 48 d, max DD 5.5 / 6.7 % (critic's look, 3 weights → counter 46). Cheapest: one post-hoc weight on the forward rows; the engine has no size key, so it stays post-hoc until a `NOTIONAL_U` key exists.
  2. **Forward cells from D0 as frozen, read with FIX 3:** what they test is N20 / B20 alone on c539, not the new-listing part.
  3. **A forward row that SEES new listings:** the base on a symbol list refreshed with new Binance listings (a different base; its own row, its own counter), the only out-of-sample check of the strongest seen part (U +14.0 % on 125 trades).
  4. **Trade-matched look-null** (random persistent scores cut at the real list's trade count): seconds on srv; it answers «does NATR rank risk or only find where the engine trades».
  5. **Phase as the object:** a per-month or rolling regime split «volatile coins stall / calm coins pay» (summer 2026 against Feb–Apr 2026) — a regime-conditional weight, counted, forward only.
  6. Jumpiness NATR ÷ MAD as its own score (his «разъебёт»), forward only, counted.
  7. A8-line protocol for the keep-list (the only line where the skip shortened перехай: 51 against 56).
- **Outsiders kept alive:** the stop-list form on plain scores (drop N20 only), absolute-threshold lists frozen on pre-window tape, sector lists, his hand list, MAD on 5-minute bars as primary for thin coins, an entry-time state splitting «through the stop» from «after our exit», the post-small-loss pause, ML on all candidate events, size-up on the risky set (leverage, owner question В-274; it never moves перехай).
