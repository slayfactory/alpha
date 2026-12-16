# TK-1116 · turbo-critic · plan for a several-fold faster re-run of everything П-42 tried · 16.12.2026

Owner words: «понял тогда вруби супер критика пусть сформирует план для этого для охуитительного ускорения» · «Мы все делаем чтобы ускориться кратно в наш ботлнек?» · «скорость аксиома» · «не только одного а все сразу если. возьми 5 минут посмотри че куда уходит».

Read: `kb/task/TK-1116/rerun-everything-v2-2026-12-16.md` (v3), `rerun-v2-model-output.txt`, `rehearsal-2026-12-16.md` §5 and `rehearsal-rows89-2026-12-16.tsv`, `docs/research/reviews/tk1116-critic-rerun-v2-2026-12-16.md`, `kb/task/TK-1115/list-speed.md`, `tools/p42/tk1115/build_set.sh`, the window profile `kb/task/TK-1115/window-profile/windows-report.md` (branch `t3/tk1115-engine-window-profile`), `src/breakout/grid.rs` header on `t3/tk1116-grid-screen` @ cc078c531, the Chronicle entries L-129, L-130, L-207 and the archived protocol §5.2 and §13.24. Nothing was run. The plan: `kb/task/TK-1116/rerun-speed-plan.md`.

## Verdict: FIX on the landed picture, PASS on the direction

The direction of the v3 estimate holds (the hours are engine builds; no stage of a window is worth more work). Three of its sentences do not survive the seven moves, and each of them hides a lever.

## Findings

1. **«One full engine build per tried value» — the object is narrower than the sentence (open the sum).** One value costs 172.8 s, an extra value in the same pass ≈ 51 s (измерено once, 3 values, 273.9 s). So ≈ 122 s of a build, 70 %, does not depend on the value: bar load, per-coin series, process start and exit, the fixed part of the columns. Summed over 474 builds: ≈ 14.6 h of the 20.8 h are the same work repeated.
2. **«The window has no lever left» is true for a stage, false for the box.** A key-value build runs one window at a time: `build_set.sh` line 33 sets `WIN_PAR` to 4 only in list mode. The profile shows 3.7–5.6 busy cores of 8. The list lane took 181.1 → 117.2 s on the same windows from 4 windows at once (no cache). Free, today: ≈ 1.5× on every remaining build (модель; CPU bound ≤ 1.8×).
3. **The 17.48 h of the first-generation grids (67 % of the 26.1 h) is a count nobody read (what the bar could see).** The protocol's own axis tables: TK-493 has 54 / 58 cells a pass, of which 14 / 13 are phase-1 keys and none is a level-set line (`e`, `e2`, `natr_min`, `t1h`, `t24` are cell axes of `breakout grid`); the other ≈ 76 % are stop / exit / breakeven / feature cells — a sweep or a mask over one table. L-129 §5.2: ≈ 54 % phase-1, 34 % level-set lines. Estimate: ≈ 141 of 398 phase-1 values, ≈ 52 level-set lines; removes ≈ 10.7 h (7.4–12.5) with no code (модель from the axis tables; the per-variant read is не посчитано).
4. **«The list row cache does not help because a new value changes the signal list» (the brief's sentence) — a changed list is not changed rows.** Measured on the list lane: a list with 10 % of rows dropped and 10 % moved hit 89 % and cost 45.7 s against 92.3 s cold, every verified hit equal. For keys that select among the same levels (fresh-level keys: 44 values of L-70; pool thresholds) the rows of the values are near-subsets. The overlap between values of one key is не посчитано; the cheapest measurement: `dump_lists.sh` for L-70's 44 values on 2 windows, unique rows ÷ rows. Entry-fill keys get nothing from it.
5. **The screen (lever 1 of the estimate) changes which results exist, not their values (whose words are in the measure).** «Table builds only for the top 5–10» by sum is ours and selects on outcome. FIX: the pick rule before the screen is read; per item the base value, the best by sum, the steadiest by drawdown and worst segment, the value the old record named, and every old «no» that turns «yes».
6. **The 0.5 s a level set a window is an amortised number** (384 sets in one process, November binary). At 2–4 values an item the fixed load dominates (≈ 5×). Hence the owner's «все сразу» is also the right engineering: one grid pass a window for all level sets of all items.
7. **«Two runs share srv» (15.9 h) and `WIN_PAR`, and batching, draw on the same idle cores:** they do not multiply. `/data` at 14 GB free is under the shared-mode floor anyway.
8. **All values' tables at once do not fit:** 0.87 MB a signal row on disk (измерено, 1.7 GB for u16) → ≈ 780 GB for 474 values without overlap against 14 GB free. An «all at once» pass must be window-major with consume-then-drop, or summaries for all and tables for the picks.

## Framing check (his / ours)

| condition | whose | effect |
|---|---|---|
| «все гипотезы» | his | 133 of 239 items are in the hours (ours: 67 plane N not charged, 39 row 10 outside) |
| re-run the old axes on today's base (K0N + e) and today's 16 windows | **ours** | the old grids ran on minute bars, 227–566 coins, long and short; a faithful first-protocol re-run is a different job, not priced. Changes the object: the coordinator should say it to the owner in one line; both readings stay alive |
| tables only for the top 5–10 by sum | **ours** | selection on outcome; the pick rule above replaces it |
| «все сразу» | his | met by the one-pass screen (step 1) and, for tables, by lever G (step 3) |
| long side | his items had it | outside today's hours; не посчитано |

## Does each lever hit the 86 %, can it change results

| lever | hits the build share? | can change results? |
|---|---|---|
| A count by key | yes, the largest single part (17.48 h) | no (a count); risk: exit keys absent in xgrid return as builds |
| B `WIN_PAR=4` on builds | yes, every build | no: a table does not depend on thread count or order (16 of 16 md5-equal on the list lane); phase-1 mode to be gated once (signal cache written by 4 windows) |
| C grid screen, one pass | yes, replaces the build | cell numbers no (byte gate per key family); the set of results yes (finding 5) |
| D batched values | yes | no (md5 against single builds); memory at 44 + values не посчитано |
| E rows shared | level keys only | only if the row key misses a content key (`d` changed a table with the same rows): `P42_ROWCACHE_VERIFY=1` |
| F columns on demand | 18 % of the build share | не проверено: the base line's own feature filter may read them |
| G one resident pass | yes | gated as D |

## Totals (the plan's chain, central)

26.1 h → **≈ 12 h** with no code (A + B) → **≈ 6.8 h** with the one-pass screen and batched tables for the picks → **≈ 4 h** with the tail batched (range 3–6 h; 6.5×). The build share alone: 20.8 → ≈ 1.0–1.2 h (17–21×) with tables for the picks; 37–74× as summaries only (128 level-set lines after the count of A, 8–16 s each). Ceiling: 5.0× on the whole from the builds alone (the other steps are 5.2 h), ≈ 8.7× with the tail; 10× is at the edge and is decided by the tail; 100× needs more than 8 cores (≈ 610 level sets × 16 windows × 0.5 s = 1.4 h of candidates passes alone).

Weak points of my own numbers: the stage split applies shares of 3 builds and 4 windows to 474 builds; lever A is a reading of two axis tables (L-130 assumed as L-129); every factor of C rests on a November wall on another binary; step 2 assumes the batch rate of filter ideas for exit and portfolio sweeps.

## FIX list

- `kb/task/TK-1116/rerun-everything-v2-2026-12-16.md:11` → «one full engine build per tried value» + «of which ≈ 122 s (70 %) is value-independent (one measured 3-value batch)».
- `kb/task/TK-1116/rerun-everything-v2-2026-12-16.md:62` → «the window has no lever left» → «no stage lever; builds run one window at a time at 4.6 of 8 cores (`WIN_PAR=1` outside list mode)».
- `kb/task/TK-1116/rerun-everything-v2-2026-12-16.md:92` → add the read of the axis tables: ≈ 141 of 398 phase-1 values, ≈ 52 level-set lines (модель), until the per-variant count replaces it.
- `kb/task/TK-1116/rerun-everything-v2-2026-12-16.md:55` → the pick rule for table builds written before the screen (not «top 5–10»); the screen as ONE pass for all items.
- `tools/p42/tk1115/build_set.sh:33` → after the md5 gate in phase-1 mode: `WIN_PAR` default 4 for key-value builds too.

## Two axes

The claim «the re-run hits the number of builds»: true+ (it survives every attack here). The claim «≈ 26 h»: false+ on size (an upper case on an unread count; ≈ 15 h by the axis tables before any lever). The claim «the list row cache cannot help a new value»: likely false− (a lever dropped at first look; measured 89 % hits on a changed list).

False positive: n/a — a tool-time plan, no trading result and no variants compared.
False negative: n/a — a tool-time plan; the dropped lever (rows shared between values) is kept alive as lever E with its deciding count named.

Scope vs owner words: the plan answers both orders — where the time of the whole re-run goes (table at the top, from existing timers, nothing run) and one shared pass for everything (section 3, ranked against the per-build levers); no code, no runs, no page.
Speed first: n/a — nothing ran; the plan's own first steps are the three no-code counts, parallel, minutes each.

## Development

- **What works and why.** The estimate's unit (a build a value) is right as accounting and wrong as a design: 70 % of the unit is shared work, two thirds of the count are not builds, and the engine already has both halves of the shared pass (the grid's one candidates pass a level set; the row cache's one walk a unique row).
- **Next, in order.** (1) Three parallel counts with no code: the 398 by key (reader), the row overlap of L-70's 44 values (phase 1 only), `WIN_PAR=4` on one key-value set (md5 + wall). (2) Land the two in-flight branches; one screen pass for all level sets with the pick rule written first. (3) Batch the tail (lane calls by 20, the 51 lists as one union list). (4) Decide the resident pass (tables for every value) by the overlap count.
- **Outsiders kept alive.** Lever E alone — tables for every value with no engine code if rows overlap; native columns on demand; a resident lane process for the 6–9 s answer floor; more cores (the owner's money decision); the faithful first-protocol re-run; the long side; the 19 row-10 items that need order-book or liquidation code.
