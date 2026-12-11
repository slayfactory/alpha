# TK-991 — stops as a capitulation at the local cancellation of the scenario: the ceiling count on the 616 stored trades (11.12.2026)

Owner 11.12: «а типа 1 - закололо предыдущий пивот развернулось 2 - закололо текущий пивот развернулось 3 - вошло в зону каскада(условно зона каскада это в пределах 0.1) и развернулось» · «нахуй нам вообще любой маломальсктй стоп если мы можем быстро капитулировать при локальной отмене сценария при сохранении идеи сетапа. с перезаходом например если сетап не кололся» · «такие стопы … нужно расставлять с учетом дребезга».

Count only, NO engine run: the 616 stored trades (K0N + e 0,25; 528 of them are K5N + e) + the 1-s tape of the tick store; code `tools/p42/tk991/`, plant tests `tools/p42/tests/test_tk991.py` (14 pass on srv); definitions v1 sent to the critic before any scenario count (card `kb/task/TK-991.md`); full tables [stops-scenario-cancel-tables-2026-12-11.md](stops-scenario-cancel-tables-2026-12-11.md) (A–N; M = the 42 stops one line each), the important ones below. Money = engine net × 5 on 2 500 $ (% of the deposit, position = deposit); pp a month = Σ ÷ 15,4 months. Rung gap to beat: K0N + e 0,74–0,82 pp a month, K5N + e 0,01–0,15.

## Answer

1. **The 42 stops contain no cancellation picture of the owner's kind.** K1 (stab of the previous pivot and return) and K2 (stab of the current pivot and return) fire on **0 of 42 stops**, at all 8 guard points (g 0 / 5 / 10 / 20 bps, 0 / 0,1 / 0,25 / 0,5 NATR). K3 (zone L + 10 bps, return, no stab of L) fires on 3 of 42 at g 5 bps (and g 0,1 NATR), 7 at g 0 (and 0 NATR), 0 at g ≥ 10 bps and ≥ 0,25 NATR. The reason is the trades, not the definitions: in 42 of 42 the price **never came within 1,7 bps of L** (median closest approach 16,8 bps ABOVE L; P_prev: closest 6,1 bps above). A stab needs a low under the line; no line a stop could stab (P_cur = L in 583 of 616, P_prev and the far pivot lower still) was ever reached. Not the 60 s return (the primary has no time limit), not the guard (g = 0 gives 7 K3 stops and still 0 K1 / K2).
2. **What the price did (table M below, one line per stop).** 34 of 42: A, the low never reached the zone edge; 8: B, entered the zone, never touched L; of those 8 only 3 went > 5 bps beyond the zone edge (K3 fired, 84–370 s after the entry), 5 stayed inside the 5 bps band. The path is a straight rise: MFE (best point for the short) median 3,0 bps, max 22 bps, 25 of 42 ≤ 5 bps, 19 never below the entry price; the best point is in the first 10 s in 26 of 42; from the low to the stop fill the rise is a median 245 bps; median hold 840 s. «Breakdown started and was cancelled» is a different population — the 117 smalls and the 209 wins that stabbed L beyond the guard (picture D), which the engine's `rt` return exit already takes.
3. **Money, K0N + e, primary g 5 bps, the capitulation always fires (best first):** K1 −0,20 · K2 −0,34 · K3 −0,80 · ANY −0,90 pp a month (K5N + e: −0,11 · −0,33 · −0,60 · −0,61). Ceiling (Σ of the positive Δ, a hindsight bound): ANY +1,32, K3 +0,62, K1 +0,67, K2 +0,57 — the ceiling clears the K0N gap, the net does not. The twin (a plain exit of the same shape from the ENTRY, no pivot): K1 −0,11, K2 −0,57, K3 −0,90, ANY −0,51; scenario minus twin K1 −0,09 · K2 +0,24 · K3 +0,10 · ANY −0,39 — the pivots add at most +0,24 over a pivot-free timer and every cell is negative in absolute terms. Best of 64 cells: **+0,01 pp a month** (3 fires).
4. **The capitulation does what a capitulation does:** it cuts the wins more than it saves. ANY: stops (3 showing) −8,24 → −0,34 % (+0,51 pp a month, all of it from 3 trades), smalls (128 showing) +10,36 % (+0,67), **wins (90 showing) −32,16 % (−2,08)**. The wins that stab L and come back (the scenario's own trigger) are the take trades with a retest.

## Lines of the engine, K0N + e (engine final, Σ % of the deposit)

| class | 2025 n · Σ % | 2026 n · Σ % | all n · Σ % |
|---|---|---|---|
| stops | 20 · −29,61 | 22 · −35,70 | 42 · −65,31 |
| small minuses (`rt`, scratches) | 99 · −12,54 | 140 · −16,98 | 239 · −29,52 |
| wins | 129 · +58,78 | 206 · +87,90 | 335 · +146,68 |

Per month (stops n · Σ, residual after the scenario): table H of `tables.md`; 39 of 42 stops keep the price stop (Σ −57,04 %, −3,69 pp a month), 3 are cut.

## The 42 stops: what the price did (table M, abridged by picture)

| picture | stops | median MFE bps | closest to L bps (+ above) | what the scenario sees |
|---|---|---|---|---|
| A never reached the zone edge L + 10 bps | 34 | −1,0 (max 9,4) | +18,1 (min +10,1) | nothing: no pivot, no zone entry |
| B entered the zone, never touched L | 8 | 14,5 (max 22,2) | +5,4 (min +1,7) | 3 K3 fires (low ≥ 5 bps under the edge), 5 inside the band |
| C touched L inside the 5 bps band / D stabbed beyond | 0 | — | — | (K1 / K2 / the engine return exit would need this) |

By class (table N, 508 trades with a window; 108 trades exit in the entry second or the next and have none: 43 small, 65 win): stops A/B/C/D 34/8/0/0; smalls 17/16/46/117; wins 40/16/5/209. Armed (stab of L × (1 − 5 bps)) within 60 s / 300 s / 900 s of the entry, of 100: smalls 35 / 46 / 54, wins 50 / 63 / 70, **stops 0 / 0 / 0**. So «no break of L yet» is the stop trades' signature, but also 30–65 % of the winners at the same moments — which is exactly the verdict of the no-touch timer TK-882 (tu 2 / 5 / 10 / 20 min fails in all 8 engine cells: stops saved, as many winners cut). Nothing new is offered here.

## Re-entry: the model failed its gate, so no re-entry money is printed

The gate (stated before the run): the first-passage model on the ORIGINAL entries must reproduce the engine's class counts within ± 25 % per class. Engine small 239 / win 335 / stop 42 · model 174 / 391 / 51: **failed**. Cross-tab, engine exit kind > model outcome: `rt` > take 260 (of 441), `rt` > return 161, `rt` > stop 14, `rt` > time 6; `trail` > take 131; stop > stop 37, stop > time 5. The model does not know the engine's `rt`: the engine return is a **maker limit at the level − the effective return depth `rt_d`** (`rt_thr`, `rk` sets it to 0 after the first take), tick-triggered, with exit latency and the marketable-order fallback (`sim.rs` 495–540, `pos.rs` 532–560); the model uses a 1-s close ≥ L × 1,002. Counts without money (descriptive): after K3 the engine's own entry again (R1) fills 65 of 83, 58,5 of 100 reach the take before the cancel; the second confirmed break (R2) after the plain `rt` exit fills 397 of 441, **46,9 of 100** reach the take (K0N + e) against the first entries 54,4 (engine, 335 of 616) / 63,5 (the model, gate failed). A re-entry is not a better trade than the first entry.

**What is needed to get re-entry money honestly:** (1) the second entry goes through the engine's own tick sim (`breakout::tick`, same entry, exits, latency, fees) as a second trade on the same level, on a branch run over a list (symbol, level, second-entry time) built from the tape — no model; or (2) the model is rebuilt on the engine's tick rules (the `rt_d` maker return, `rk`, latency) and passes the same ± 25 % gate on the original entries BEFORE its re-entry line is read. Neither is justified now: a re-entry only matters after a capitulation that pays, and none does (net negative in every cell).

## Weak points (В-264: the result is «не работает» — attack the false minus)

- **Definitions vs trades.** K1 / K2 / K3 are the owner's three pictures with one guard; they cannot fire on the 42 because the price never reached the pivots. What is NOT tested: micro-pivots between the entry and L (1-s / 1-min swing lows above L). The path says there is no room — MFE max 22 bps, 26 of 42 best points inside 10 s — but a micro-structure rule on the first minute is a different object and has no row yet (VESSELS § 2 first).
- **One side, one engine.** SHORT trades of the 616 only, 2025-08 … 2026-10, one run (TK-985 P3); both years show the same stops (20 / 22).
- **Selection by outcome.** The ceiling is Σ of the positive Δ — an upper bound, never a rate; the best of 64 cells is +0,01 pp (found on these data).
- **E8 at the fire-bar close + 4 ms, no slip** (1 / 5 bps columns in F: ANY −1,04 / −1,62); the 108 instant exits have no window; the fix «detectors start at the second AFTER the entry second» moved K3 on stops from 8 to 3 (5 of the pre-fix fires were at second 0 = the entry-second artifact; plant test `test_entry_second_is_skipped`).
- **Re-entry** not measured with money (gate failed); R1 / R2 counts only.
- **Trigger quality:** of 100 K3 firings 3,6 land on stop trades (ANY 1,4) against the random-timer base 26–31 of 100: the pivot triggers find stop trades LESS often than a random timer would, because the stops never produce the picture.

## Verdict (Chronicle): descriptive, ceiling count; no engine cell proposed — every net is below the gap (K0N + e best −0,20 vs 0,74–0,82; K5N + e best −0,11 vs 0,01–0,15).
