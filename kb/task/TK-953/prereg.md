## TK-953 prereg — the second part at the fire: lot 2 at the TK-950 model fire / the top eat triggers, and an add-on lot at the fire, on top of the base K5N entry (engine key `x2`), causal random-time null

Written 07.12.2026 before any engine count of the cells below (the engine keys and tests are built; no variant has run). Follows TK-951 (PS-1228, L-825…L-828): entering the WHOLE stake at the model fire cut stops 28 → 5 / 19 → 1 but lost half the wins (2025 +229 $, 2026 −135 $ vs the tradeable base). Coordinator's idea (told to the owner): keep the base entry (the wins) and put the second part at the fire (it enters only where the break is happening). Owner: «наша задержка 4 мс».

**Question.** With honest exits (each lot's own 2,5 % stop, return exit and K5N takes from its own fill, as the base lot 2), does moving lot 2 of K5N to the model fire / an eat trigger, or adding an extra lot at that moment, beat the tradeable base K5N (all setups, same months) and a causal random lot-2 moment in the same setups, in both years?

**Engine (binary `alpha-tk953.b5556b30`, commit b5556b30e).** Key `x2=<cell>` of the file `P42_XE` (the TK-951 file `/data/tk951/x/xe.csv`, unchanged: cells 3 / 4 model fires w2 / pt2, 11…61 eat triggers, 101…140 causal delay nulls). The lot-2 order arrives at the row's t + lat while lot 1 is open (not before lot 1's entry, before its exit); lot 2 exits as the base lot 2 (`LevelCtx.lot2`, own stop from own fill). Modes `x2m`: 0 — lot 2 only at the row (no row → no lot 2, the `e2` limit not placed); 1 — the row replaces the limit, no row → the limit (LOOK-AHEAD: «no row» is known later; diagnostic only); 2 — the first of the limit and the row (causal); 3 — add-on: lots 1 and 2 as base + an extra lot of `x2f` % of lot 1 at the row (50 % → 625 $ position, margin used 625 $; 100 % → 1 250 $, margin 750 $; base 2 500 $ position, 500 $ margin). Fill `x2q` 0 (main) — the first entry-side print at or after the arrival within 1 s, else the last within 1 s before (fixes the TK-951 stale last-print fill); `x2q 1` — the TK-951 rule, run beside to measure the stale-fill effect. Off → byte-equal.

**Gates (batch void if failed).** c5n `short-trades.csv` equal to `/data/tk951/y25|y26/<w>/c5n` in every window; `g1` (x2 = 999 no row, x2m 1) and `g3` (x2 = 999, x2m 3, x2f 100) equal to c5n byte for byte in every window.

**Population and months.** The 571 K5N setups of TK-943 `join.csv`; 2025 = Aug–Dec (the model's walk-forward test months; the same months for every look and for the base), 2026 = Jan–Dec 4 (m01…n1 + fwd). Base = c5n trade of every setup in those months.

**Looks (12 cells).** Model: 3 (w2), 4 (pt2). Eat (TK-951 top 5 each year, fixed): 2025 picks 27 speed rp2.0-p70, 46 accel k1.5-X0, 47 accel k1.5-X30, 50 accel k2.0-X0, 51 accel k2.0-X30; 2026 picks 23 speed rp1.0-p80, 25 rp1.0-p95, 24 rp1.0-p90, 48 accel k1.5-X50, 36 speed ru1.0-p50.

**Variants (one engine batch, lat 4 ms main).** c5n, g1, g3; for each of the 12 cells: m0, m1, m2, m3 f50, m3 f100 at x2q 0 (60); m0 and m3 f100 at x2q 1 (24, fill diagnostic); m0 and m3 f100 at lat 200 ms (24, beside); nulls: cells 101…140 × m0, m2, m3 f100 at x2q 0 (120).

**Lines (per year AND month).** Trade level: stops n · $ (trade kind stop), small minuses n · $ (non-stop ≤ 0), wins n · $; Σ $; new P&L highs; longest days without a new high; max drawdown $ and % of the margin used. Lot level (microscope): lot 2 (m0 / m2) and the add-on lot (m3) by their own exit — stops, small minuses, wins n · $. Add-on also beside the same-margin base (base × 1,25 / × 1,5).

**Null N1 (D, main).** For a look L and mode m in a year: for every setup with a row of L, the trade of a random delay cell k (uniform of the family's 20: model 101…120, eat 121…140) in the same mode; every other setup keeps the look's trade (identical by construction); 200 draws → the percentile of the look's Σ.

**Verdict rules (written now).**
- A causal variant (m0, m2, m3 f50, m3 f100; 12 cells × 4 = 48) **passes** in a year if Σ > Σ base (same months) AND N1 percentile ≥ 95.
- **Pick → check, both directions:** within each family — A (model cells 3, 4 × m0, m2: 4), B (eat 10 cells × m0, m2: 20), C (add-on: 12 cells × f50, f100: 24) — the best Σ − base on 2025 is checked on 2026 and the best on 2026 is checked on 2025. Family «работает» = a pick passes in its check year AND in its pick year; «не ясно» = a pick passes only in the check year, or a non-picked variant passes both years (best of N flagged); «не работает» = nothing passes in a check year, with the list of what was not checked.
- **Cost cutter (В-263):** a variant that cuts stops $ AND small minuses $ vs base in both years with Σ ≥ base − 5 % of |base| is reported as a cost cutter whatever its Σ verdict.
- 200 ms is beside, never decides; m1 (look-ahead) never decides; x2q 1 only measures the stale-fill effect.

**Trial counter.** 289 (TK-951) + 48 causal variants = 337 (+ 12 m1, 24 x2q 1, 24 lat 200 beside).
