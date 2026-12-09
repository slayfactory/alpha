# TK-968 PS-1275 (В-267 re-read) + shared module tools/p42/affected.py (b1f2ab0d1) — critic review (09.12.2026)

Verdict: (a) PS-1275 **FIX 2** (as amendment 4, before the null engine runs); (b) module **FIX 5** before it lands on master.

## (a) PS-1275 vs В-267

Matches:
- affected = the engine diff by setup, incl. knock-on trades;
- placement by the base entry day;
- pick on one year → test on the other, both directions;
- the null: 400 draws, month-stratified, through the engine where slots change, delays from the cell's own rows, the engine's eligibility;
- per year and month splits, CI, month share, drop-best, guards, the 4 verdicts, equal-risk side lines.

Item 6 (family P(pass) not recomputed) is OK as a stated side-line gap.

FIX:
1. **Whole stake at the eat fire — the wrong base for «affected».** The cell runs on K1 and the base is c5n (K5N), so every trade is «affected» and the stops / small / wins split mixes the K1-vs-K5N change with the action. The null (also K1) keeps the p95 test fair, but the split lines are not the action's. Use the base **K1 run** (`k5n1`, already in the null batch) for affected / split / months / guards of this family. The c5n-vs-K1 difference is one side line.
2. **Base-state strata for entry actions** (Deck critic). For lot 2 at the fire and the whole stake, the cell also acts on setups where the base did NOT fill (no-fill → fill), but the null pool holds base trades only and the acting count drops those rows. The null then lacks the no-fill → fill switches the cell has: a mismatch, risk either way. The strata are (month × base state: traded / no-fill / held touch). The acting counts per stratum include the cell's rows on non-traded setups, and the null draws the same count per stratum through the engine at a random delay.

## (b) tools/p42/affected.py

Correct as read:
- affected = presence / entry / exit / $ differ (`_same`);
- Δ, the removed / added split by class, by month / coin;
- day-block bootstrap (7 d, 2 000 draws);
- перехай / stops-in-a-row / Sharpe on the full line;
- equal risk (dd and SD scalings, compounding, side);
- the verdict logic = В-267;
- the synthetic test passes the planted cases.

FIX:
1. **Duplicate setup keys are lost silently.** `load_trades` writes `out[(sym, sig)]`, so a second row with the same key overwrites the first. The identity check cannot catch it: `check_identity` sums the same dicts, so «affected Δ = full-line Δ» is circular. Fix: assert the row count == dict size per variant, and check the identity against Σ net × mult read straight from the csv rows of that year.
2. **A short null must not pass.** `stratified_draw` returns `short` (months where the eligible pool < count), but nothing carries it to the verdict, and q3b discards it for the boost null. A short draw makes the null quieter than the action (false+). Fix: `year_read` takes the number of short draws, and `verdict` returns «нулевая неполная» (no «работает» / «кандидат») if any draw is short or `null_n` < `NULL_DRAWS`.
3. **Generic strata.** Document `pool_by_month` / `count_by_month` keys as any stratum (e.g. (month, base state)). Add a helper `base_state(k, base, setups)` = traded / no-fill / held / absent. `setups` (all signals incl. non-trades) is an optional input, so TK-956 can use it for entry actions.
4. **The month check passes vacuously.** `months` = True when no month has ≥ 3 affected setups (`n_months == 0`). With 20 affected over 12 months this is possible. Fix: fewer than 2 eligible months → the month check fails (consistency cannot be shown).
5. **Test additions:**
   - a duplicate key → assert error;
   - a short null → no «работает»;
   - `null_n` < 400 → no «работает»;
   - (month, state) strata draw counts;
   - the vacuous-month case;
   - an identity mismatch from a raw-csv sum.

After FIX 1–5 + green test the module may land on master. No new review: the executor posts the test output.

## Re-check: amendment 4 PS-1277 (0d721e113) + module on master 7c3ab58bf

**PASS**, with one read-time check. The module FIX 1–5 are present on master; I ran `test_affected.py` and it is green. Amendment 4 items 1–5 close (a) FIX 1–2.
- K1 base for the whole stake, with the c5n assert on setups.
- Strata are month × traded / no-fill / held.
- A short draw or < 400 draws → «нулевая неполная», incl. boost.
- The null batch's own c5n / k5n1 runs = the Q3 runs.

Read-time check (no rerun needed): the null's eligibility (base entry ≤ signal + delay + 4 ms < base exit) must mirror the fires the engine actually acts on. That matters most for entry timing, where a fire BEFORE the base fill is the interesting case. Per family × test year, report the picked cell's acting count (rows passing the eligibility) vs its affected traded setups (outcome changed), with a one-line note on what the engine does with a fire before the base entry. A gap > 10 % that the engine rule does not explain → the null mirrors the wrong fires → stop the read for that family.
