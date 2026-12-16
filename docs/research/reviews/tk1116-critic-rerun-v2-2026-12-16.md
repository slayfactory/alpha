# TK-1116 · critic · re-run estimate v2 (branch `t3/tk1116-rerun-estimate-v2` @ b11755728) · 16.12.2026

Owner words: «Ок через 50 минут жду во что упирается перепрогон всего» · «Мы все делаем чтобы ускориться кратно в наш ботлнек?»

Read: card `kb/task/TK-1116.md` (v2 section), `kb/task/TK-1116/rerun-everything-v2-2026-12-16.md`, `tools/p42/tk1116/rerun_estimate_v2.py` (re-run here: output equal to `rerun-v2-model-output.txt`, 7.97 / 8.33 h), the items CSV, `rehearsal-2026-12-16.md`, `src/breakout/grid.rs`, `kb/task/TK-790.md`.

## Verdict: FIX (direction holds, size and fast edge do not)

The direction holds and gets stronger under attack: the re-run hits **the number of full engine builds, one per tried value of a level or entry key**. 5.15 h / 65 % is a **floor**, not a central value, and the fast edge 4.8 h contains a lever that has no code yet.

## 1. Is the 65 % built from measured walls?

Partly. EW 5.15 h = three parts with different labels:

| part | hours | what is measured | label |
|---|---|---|---|
| 79 key-value builds | 3.47 | the clock: 3 builds on u16, 163–199 s, master before today's landings (rehearsal); the count 79 is read from record texts, 2 items (L-69, TK-655) «не посчитано» and charged 1 each | модель (measured clock × read count) |
| TK-790 / TK-792 by `breakout grid` | 1.59 | November walls on the grid's own 2 windows, old binary, old base; × 4.2 to 16 months is an assumed scale (window count would give × 8 = 3.0 h) | модель with a guessed factor |
| 2 base sets | 0.09 | rehearsal clock | модель |

So the 65 % is «модель»; only the per-build clock is a measurement (n = 3).

## 2. Are the 79 builds separate engine passes?

Yes, nearly all. Reading the 15 titles: L-70 (44, «свежий уровень», fh / fk / fm / fb), L-65 (pk / b0pk), L-71, TK-744 (fh = 0), TK-863 (tf 60 vs 30) are phase-1 level keys: new signals, so the list row cache (keyed by list rows) and xgrid (exit × portfolio over a fixed entry table) cannot replace them. TK-660 / TK-655 (E(k)), TK-851 / TK-879 (zone e) are entry-fill keys: a new table per value, also outside xgrid. Covered without a build: TK-928 (e 0.25 without November 2025 = a month mask on TK-879's e 0.25 table, 1 build) and duplicate e values between TK-851 / TK-879 (up to about 6). Overlap ≤ 8 builds ≈ 0.35 h (догадка). The 79 is not inflated.

## 3. What the estimate left out (the bigger finding)

- **The three first-generation grids L-129 / L-130 / TK-493 are charged one build each.** They hold 398 variants; v1 itself put their level-key share at +37 h on old clocks. At today's 158 s a build: **+17 h of EW (модель), total ≈ 26 h, EW ≈ 86 %**. The edges 4.8–14.6 h move clocks only, never counts, so this sits outside the stated range.
- **TK-790 / TK-792 on today's base are not 1.59 h until `breakout grid` takes that base.** `grid.rs` has no `--ftab` (TK-886 ran K0N cells with `--ftab @hot`; whether K0N itself needs a feature table: не проверено), its e axis is hardcoded to 0.05…0.3, and it bails on reentry / zn / sre / pr / pw / keep_orders. If it cannot take K0N, the 480 level sets (384 + 96) by engine builds are ≈ 21 h before the e × e2 cells (модель); so it is code first, not hours.
- **«All 239» is 133 items in the hours**: 67 plane N are not charged, 39 row 10 are not in any hour (19 need order-book / liquidation code and data, days each). In calendar time the re-run of «всего» hits that code, not srv.
- Not counted anywhere: executor time to write the 85 old axes as features, plans and readings of 133 answers.

## 4. Fast edge mixes a lever into a clock (FIX)

`rerun_estimate_v2.py:101`: the fast edge of row 8 charges 51 s for every value after the first (the batch lever). The batch was measured once (3 values) and **has no consumer**: the rehearsal says a many-config table gives «no answer yet». Without it the fast edge is **6.7 h now, 6.1 h with the tail** (измерено here: the same script with that line replaced), not 4.8 / 4.5. The range is then 6.1–14.5 h.

## 5. Is the split by step sound?

Yes for the decision. EW as «one build» (tables 119–147 s + native columns 35–43 s) is the honest unit: the window profile (bar load 19–34 %, phase 1 19–30 %, phase 2 32–55 %) and two caches with 0 s on the wall show no single term to cut several-fold. XG / OT use the row-1 stage shares on every lane call (модель, fine at 12 % + 4 %). The slow edge of FP (2.6 h, 85 axes × 97 s) is a догадка and is the only place another step could compete.

## 6. Lever 1 (entry-grid pass, 10×) — real?

The compute speed is real: TK-790 ran 384 level sets × 19 200 cells × 2 windows in 407 s, **≈ 0.5 s a level set a window** (измерено, November binary); today a value costs ≈ 10 s a window (158 s / 16). So 10–20× per value is plausible (модель from two measured walls on different binaries). What it changes in code and what limits it:
- add `--ftab` / the K0N line to `breakout grid`, make the e / e2 axes a parameter (TK-851 needs 0.40 / 0.35), pass the fresh-level keys through the level-set line (they reach `parse_variant_on`, honoured by `build_levels_far`: не проверено);
- the gate exists: `--dump` → `trades.csv` byte-equal to `breakout tick` (`tk790_gate.py`), so equality is one cheap check;
- **the output is a cell summary (N, Σ, peak / trough / drawdown per segment), not the per-signal table** the lane, nulls and xgrid exits read. So the grid is a **screen**: all values through the grid, table builds only for the top few.

## The bottleneck in plain words

Every tried value of a level or entry setting costs one full engine build of 16 windows, ≈ 2.6 min each; there are 79 of them now (L-70 alone 44) and up to ≈ 470 if the first-generation grids are counted by variant. Share: **65 % of 8.0 h (модель), ≈ 86 % of ≈ 26 h with the first-generation grids by variant (модель)**. Today's landings cut 8 % of the total (row 9 lists) and 0 s of this share; the drop from 20 h is 89 % a measurement correction. So «ускориться кратно в наш ботлнек» — no landing so far aimed at it.

**The lever that cuts the largest share several-fold: the entry-grid pass as a screen** (all key values through `breakout grid` at ≈ 0.5–1 s a value a window, table builds only for the top 5–10): row-8 EW 3.47 h → ≈ 0.5–0.7 h, and the first-generation grids +17 h → ≈ 1 h (догадка; condition: grid takes the K0N line and passes the gate). Batching values (2.2×, модель on n = 3) is the second lever and needs the many-config consumer first.

## FIX list

- `kb/task/TK-1116/rerun-everything-v2-2026-12-16.md` «Answer» → state 5.15 h / 65 % as the floor; add the first-generation grids by variant: ≈ 26 h, EW ≈ 86 % (модель).
- `tools/p42/tk1116/rerun_estimate_v2.py:101` → fast edge without the batch lever (6.7 / 6.1 h); keep the batch as a lever row only.
- same doc §1 / §3 → TK-790 / 792 1.59 h conditional on `breakout grid` taking K0N (no `--ftab`, hardcoded e axis); × 4.2 scale labelled догадка (× 8 by window count = 3.0 h).
- card + doc → «239 items» → «133 items in the hours; 67 N not charged; 39 row 10 outside»; lever 1 described as a screen (summary output, no per-signal table).

## Two axes

The cell of the claim «EW is the bottleneck»: true+ (robust: the share only grows when the left-out counts are added). The cell of «8.3 h»: false− on the total (hours understated, up to ≈ 26 h by count).

False positive: n/a — a tool-time estimate, no trading result and no variants to compare.
False negative: n/a — a tool-time estimate, no dropped variants.

Scope vs owner words: the v2 answers «во что упирается» (one step, one share, levers) — minimal and on target; the overreach is «all 239» for 133 charged items.
Speed first: n/a — nothing ran; the estimate is arithmetic, the script runs in under 1 s.

## Development

- **What works and why.** The per-build clock (n = 3) and the step split are sound; the bottleneck is the count of builds, not the speed of a window, and the doc already says the window has no lever left.
- **Next, in order.** (1) Gate `breakout grid` on today's K0N line for one level set (one `--dump` vs `breakout tick`): decides whether lever 1 and TK-790 / 792 are hours or code. (2) Read the 398 variants of L-129 / L-130 / TK-493 by key: how many are phase-1 values (the +17 h is the upper case). (3) The many-config table consumer for the lane (lever 2, measured 1.9× on 3 values; check memory at 44 values before L-70). (4) Two-run sharing (5.3 h) once `/data` has 1 GB more free.
- **Outsiders kept alive.** Lever 2 alone, without grid code: 3.47 → 1.57 h; a resident engine for the per-window floor; the FP slow edge (85 axes by native pass) if the axes cannot be written as features.
