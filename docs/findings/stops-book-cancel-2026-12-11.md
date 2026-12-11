# Stops by local cancellation of the scenario — what the ORDER BOOK sees in the seconds after our fill (11.12.2026)

Owner: «закололо … развернулось» · «нахуй нам большой стоп … быстро капитулировать при локальной отмене сценария при сохранении идеи сетапа» · «такие стопы … нужно расставлять с учетом дребезга» · «Больше всего интересуют выходы по стопам при отмене которые я писал».

**Result: the gate written before the run fails on both definitions, in count and in money (critic record, 11.12: Def A −0,41 pp a month, Def B −0,23, price alone on the same trades −1,90). The two pre-registered snapshot definitions (resting bid notional in a 10-bps band, exit second against fill) do not separate our stops from the other trades by more than price alone does; orders put back after the sells hit were not read. The executor ran no money step; the money lines are the critic's.** Count only (258 stored trades, 38 of 42 stops readable), no engine run. Pre-registration PS-1366 (`kb/task/TK-996/prereg.md`, filed before any book number was read); the rule «N ≥ 24 of 100 at recall ≥ 0,5 in BOTH years» is applied as written, no new definitions. The coin-days missing at the first read (43) were extracted by the same extractor; two of them have no book at the vendor (3 trades, no stops).

## Nearest to working (critic record, line 5): «stuck 60 s + busy coin» → exit

The short is stuck for 60 s (never 10 bps our way, level untouched) and the coin keeps trading at its usual pace or faster → exit. All 182 S60 trades, tape model (1 bp a leg, position = deposit), found on seen data: sizes, not proofs.

| What | Number |
|---|---|
| exits that land on a stop | 27 of 100 (127 fires = 51 wins · 42 small minuses · 34 stops); the quiet side 4 stops of 55 = 7 of 100 (an ordinary trade), both years, p 0,002 |
| big stops caught | **34 of 42** (2026: 18 of 20); big stops 42 → 8 (3 more exits still lose ≥ 1 %), at most 2 a month instead of 7 |
| money, pp a month: no re-entry / one re-entry / re-entry and the rule once more | **−0,22 / −0,07 / +0,02** (2025 +0,05 … +0,54, 2026 −0,18 … −0,35: minus in 3 of 3) |
| paid by (no re-entry) | 51 wins −35,6 % and 42 small minuses −6,3 % pay for 34 stops +38,5 % |
| worst month | −2,14 → **−0,72 %** (one re-entry; −0,99 without a re-entry); month mean 3,24 → 3,03 / 3,17 / 3,26 %; wins 335 → 284 |
| flag | a busy coin: the buy-side flag catches 38 of 38 stuck stops (quiet side 21 trades, 0 stops); «more selling than buying» does not separate (19 against 22 of 100) |
| the bar | 27–28 of 100 (saved 1,13 % a stop against 0,45 % a wrong exit), not 24 — the cell sits on it |

It is a real change of the stop vessel (a big stop of −1,62 % becomes −0,49 %) at a zero price in money: «нахуй нам большой стоп» at ≈ 0 pp a month. Not a plus in money, so no ledger row. Next: one pre-registered run of exactly this rule on the engine, then forward months. Source: `docs/research/reviews/tk996-critic-2026-12-11.md` (owner table line 5, key lines; `docs/research/reviews/tk996-critic-2026-12-11/critic-count.txt`, `critic-month.txt`).

## Owner table (the exit as asked: «cancel the scenario in the first seconds after the fill»)

N = how many of 100 exits land on a stop (we need ≥ 24: the break-even at the zone edge + 20 bps) · recall = how many of the readable stops the rule catches (we need ≥ ½). Every row is counted on the same trades, **wins · small minuses · stops** inside the firing set; «base» = the same population with the rule always firing (price alone).

| # | What the rule says (plain words) | Where | Fires on (w·s·st) | N of 100 [95 %] | Stops caught | 2025: N · caught | 2026: N · caught | Reading |
|---|---|---|---|---|---|---|---|---|
| 1 | **Nearest to working.** After 60 s stuck (never 10 bps our way, level untouched) the coin keeps trading at its usual 30-min pace or faster (a busy coin; the buy-side flag catches 38 of 38 stops) | S60 · 170 trades, base 20,6 (all 182: 127 = 51·42·34, N 26,8, quiet side 55 trades with 4 stops = 7,3, 2026 catches 18 of 20) | 123 = 50·40·33 | 26,8 [19,8; 35,3] | 33 of 35 (0,94) | 31,4 · 16 of 18 | **23,6** · 17 of 17 | **found on these data**; the bar of this cell is 27–28 of 100, not 24 (saved 1,13 % a stop against 0,45 % a wrong exit): it sits on it; **money −0,22 / −0,07 / +0,02 pp a month** (no re-entry / one re-entry / re-entry and the rule once more), 2026 minus in 3 of 3: an exit at 60 s that removes 34 of 42 big stops for ≈ 0 pp a month; a tape clause, not book depth |
| 2 | The standing bids at the price level are not thinner than at the fill, plus the selling above | S60 · Def B | 57 = 20·20·17 | 29,8 [19,5; 42,7] | 17 of 35 (0,49) | **40,0** · 12 of 18 | 18,5 · 5 of 17 | **reverses**: 2025 only (twin p 0,008), 2026 recall 0,29; best of 3 × 2 looked at |
| 3 | **The pre-registered design (Def A):** the bids under the level (10 bps) are not thinner than at the fill, plus the selling | P258 · 241 trades, base 15,8 | 102 = 51·31·20 | 19,6 [13,1; 28,4] | 20 of 38 (0,53) | 19,2 · 10 of 20 | 20,0 · 10 of 18 | **gate fails on N** (both years 4–5 under 24); recall 0,50 / 0,56 passes; p vs random thinning 0,111 |
| 4 | **The one alternative (Def B):** the bids at the price touch, plus the selling | P258 | 61 = 28·22·11 | 18,0 [10,4; 29,5] | 11 of 38 (0,29) | 31,8 · 7 of 20 | 10,3 · 4 of 18 | **gate fails**: recall 0,35 / 0,22; 2025 and 2026 point opposite ways |
| 5 | The selling alone (taker-sell since the fill ≥ the 30-min median) | P258 | 205 = 99·69·37 | 18,0 [13,4; 23,9] | 37 of 38 (0,97) | 21,3 · 20 of 20 | 15,3 · 17 of 18 | fires on 85 % of the trades; only its false side (36 trades, 1 stop) is a signal |
| 6 | The depth alone under the level (Def A without the selling) | P258 | 121 = 61·39·21 | 17,4 [11,6; 25,1] | 21 of 38 (0,55) | 16,7 · 10 of 20 | 18,0 · 11 of 18 | = base within noise (p 0,308) |
| 7 | Both defs on the long stall (300 s, never 10 bps our way) | S300 · 93, base 32,3 | A 25 = 12·6·7 · B 20 = 6·7·7 | 28,0 · 35,0 | 7 of 30 each (0,23) | 38,5 · 44,4 | 16,7 · 27,3 | recall 0,23: catches a quarter of the stops |

**The twin (the same exit by price alone, all 616 trades; the first rows of the book must be read against it):** +20 / 30 / 50 / 75 / 100 bps against the entry → N 14,4 / 17,5 / 23,1 / 30,7 / 37,2 of 100 at recall **42 of 42** (every stop passes each line); «open ≥ 300 s and ≥ 100 bps against» → 36 = 10·6·20, N 55,6, recall 20 of 42. Def A at N 19,6 catches 20 of 38; price alone at the nearly equal N (+30 … +50 bps: 17,5 … 23,1) catches all 42. The populations differ (616 trades against the 241 valid of P258), so the like-for-like number is the P258 base: Def A 19,6 against 15,8 with the rule always firing (+3,8 points, p 0,11) at half the recall. **The two pre-registered snapshot definitions (resting bid notional in a 10-bps band, exit second against fill) add nothing to price at the same adverse move** — they let half of the stops through; in money Def A −0,41 / Def B −0,23 pp a month (2025 −0,85 / +0,68 · 2026 −0,20 / −0,67), price alone −1,90 (critic record `docs/research/reviews/tk996-critic-2026-12-11.md`, line 1–3).

## The gate as pre-registered (P258, Def A or Def B, both years)

| Def | 2025 N · recall (n firing, stops) | 2026 N · recall | Gate |
|---|---|---|---|
| A | 19,2 · 0,50 (52, 10) | 20,0 · 0,56 (50, 10) | **fail** (N < 24 in both years; on all 42 stops recall 0,50 / 0,45) |
| B | 31,8 · 0,35 (22, 7) | 10,3 · 0,22 (39, 4) | **fail** (recall < ½ in both years, N < 24 in 2026) |

«Best of 2»: neither passes, so the flag is moot. The Wilson intervals (Def A 2025 [10,8; 31,9], 2026 [11,2; 33,0]; 38 stops, 20 / 18 a year) contain 24: **the data cannot show that Def A is below 24, it fails the written gate and has no better twin p than 0,11**. Step 2 (9 + 2 cells, re-entry, twins in money, opposite direction) was not run — the rule said only if the gate passes.

## What was counted (coverage first)

| Population | All | Valid (books at fill and fire, no unverified span) | Valid by year 2025 \| 2026 | Dropped |
|---|---|---|---|---|
| P258 (zone exit at E + 20 bps held 1 s) | 258 = 126·90·42 | **241 = 118·85·38** | 52·37·20 \| 66·48·18 | 17: unverified 5, far from the anchor 8, no book at fire 1, no store 3 (RVV 27.10.2025, «币安人生» 31.10.2025: no book at the vendor; wins / smalls only) |
| S60 (open 60 s, never 10 bps our way) | 182 = 84·60·38 | 170 = 79·56·35 | 33·25·18 \| 46·31·17 | 12 |
| S300 | 101 = 35·33·33 | 93 = 33·30·30 | 17·14·14 \| 16·16·16 | 8 |

The 4 dropped P258 stops are all 2026 (3 with the book too far from the anchor: SPACE 07.03, EDGE 13.06, ARX 28.06; BEAT 20.03 unverified span). The plant check of the replay kernel (3 stores × 40 taus, 0 mismatches) is in the card. The depth tie (fire == fill) is rare: 1 of 241; the clause is a plain «not thinner» comparison, true on 121 of 241 trades (21 of 38 stops, 0,55 against 0,50 of the trades): a coin flip, as the pre-registration warned.

## By vessel (the exit set of Def A, P258, no money yet)

| Class | 2025 firing | 2026 firing | all firing | the same class of all valid |
|---|---|---|---|---|
| stops | 10 | 10 | **20** | 38 |
| small minuses | 15 | 16 | **31** | 85 |
| wins | 27 | 24 | **51** | 118 |

Def A would cut 51 wins and 31 small minuses to catch 20 stops of 38 (82 non-stops against 20 stops). The break-even written in the pre-registration is N 24; at 19,6 the cut sits below it by the count, not by money. The false side holds 18 stops of 139 (12,9 of 100; 2025 17,5 / 2026 9,8). Per-month lines belong to the money step, which did not run.

## Checks before «closed» (В-264)

- **Cell class:** the pre-registered cells (rows 3 and 4) are a minus for the two definitions, in count and in money; Def A reads a band that no sell of the window reaches (45–55 bps under the price at the exit second); orders put back after the sells were not read; rows 1 and 2 are positive-looking cells found on these data (row 1 is zero in money, row 2 a one-year plus).
- **False plus on rows 1 – 2.** Row 2 reverses in 2026 (recall 0,29) and is the best of 3 populations × 2 definitions × 5 conditions × 3 year-rows = 45 rows looked at (15 whole-sample cells); row 1's «2026» N 23,6 and the lower interval bound 15,3 do not clear 24. In S60 the selling clause is not an «almost always true» clause (MED > 0 in all 170; 123 of 170 fire); but it is the **activity** of the coin in the first minute, not the book — the volatility cells V1 / V2 of the step-2 design and the NATR split were not run, so «flow ≥ the 30-min median» may be volatility in other words. The false side is the same fact: on all 182 trades the quiet side is 55 trades with 4 stops (7,3 of 100), an ordinary trade — a hold is today's trade, it carries no money.
- **False minus on rows 3 – 4 (untested, not pre-registered, not run):** other depth bands and ratios (≥ 1,5 × the fill value instead of ≥ 1,0; 5 / 20 bps bands), the imbalance of bid and ask depth, the ask-side pull, persistence over several seconds instead of one fire read, the flow clause stricter than the median (≥ 2 ×), the stalled state at other ages (the book at S60 is the closest to working, 20 / 120 s are not read), the K5N-only subset, the volatility of the coin. The book at the first price touch of the level cannot be tested: in 42 of 42 stops the price never touched the level (the 11.12 count). One-line story against the verdict (a hypothesis, not tested): the stop is a short squeeze that comes from the buy side of the book and the print tape, while the readable bids under our level are far from the price (20 – 45 bps under it: Def A reads standing orders that the sells before the fire never reach).
- **Old engine / seen data:** the 258 trades and the 42 stops are the stored K0N + e set seen in the earlier counts; the 44 price cells that define P258 are seen data; the book numbers are new.
- **Warm 2025 books:** the vendor hours of 2025 carry no provider snapshot; a trade is valid only if both books are in the band and the span [fill, fire] is verified — 17 of 258 were dropped by that.

## What follows

The row «stops» in `docs/research/VESSELS.md` § 2 stays at its ceiling, +3,4 pp a month, uncollected: the two pre-registered snapshot definitions (resting bid notional in a 10-bps band, exit second against fill) do not separate the stops from the others by more than price does (money −0,41 / −0,23). The only lead that is both new and inside the owner's wording is row 1: an exit at 60 s that removes 34 of 42 big stops for ≈ 0 pp a month; the flag is a busy coin (the buy-side flag catches 38 of 38). One pre-registered run of exactly this rule on the engine, then forward months, is the next step (critic record); the protocol is written before any run. No further run is started from this thread.

Reproduction: `tools/p42/tk996/` (`pop.py`, `states.py`, `bookcond.py` + `plant.py`, `run.py`, `report.py`, `twin.py`); per-pair records `kb/task/TK-996/data/eval2.json`, the printed tables `kb/task/TK-996/data/report.txt` (incl. the 38 stops one line each), the twin `kb/task/TK-996/data/twin.txt`; card `kb/task/TK-996.md`.
