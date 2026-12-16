# TK-1116 · re-run of everything П-42 tried, v3 (v2 + the critic's FIXes): what the hours are made of (16.12.2026, after today's landings)

Owner words: «Если все гипотезы теперь что у нас есть запустить через два часа то сколько времени займет» · «Ок через 50 минут жду во что упирается перепрогон всего».

Type: an estimate, nothing was run (arithmetic over the table of v1, 239 items of which 133 are charged in the hours — the other 106 are listed below, `rerun-everything-2026-12-16-items.csv`, plus the clocks named below). Labels: «измерено» = a wall or count printed by a committed log or card named here; «модель» = counted from measured inputs; «догадка» = a number with no measured input; «не посчитано». Metrics: n/a — a tool-time estimate, no trading result. Code: `tools/p42/tk1116/rerun_estimate_v2.py` (every clock a named constant); output `rerun-v2-model-output.txt`, steps by row `rerun-v2-steps.csv`.

## Answer

- **≈ 26 h now + tail («модель», the 3 first-generation grids counted by their 398 variants — an upper case); 8.0 h is the floor, not the centre.** 8.0 h (v2) charged L-129 / L-130 / TK-493 one build each; counted by variants they add 17.5 h of engine windows. Edges (clocks only, never counts): floor 6.1–14.5 h, by count 21.1–51.1 h.
- **It hits the engine window: ≈ 86 % of ≈ 26 h (22.5 h of 26.1 h, «модель»).** Floor reading: 5.15 h = 65 % of 8.0 h — 65 % is a **floor**: the share only grows as the left-out counts are added. Parts of the 22.5 h: 76 key-value builds of 12 items (3.34 h, 158 s each; L-70 alone 44 values, 1.9 h) + 398 first-generation variants (17.5 h, upper case: every variant a phase-1 key) + TK-790 / TK-792 (1.59 h, conditional, see §3) + 2 base sets (0.09 h).
- The unit is **one full engine build per tried value of a level or entry key** (16 windows, ≈ 2.6 min), not the speed of a window.
- Rest (central): list build 1.18 h (5 %), xgrid evaluation 1.51 h (6 %), call overhead 0.58 h (2 %), feature producer 0.33 h (1 %).
- **Top lever: the entry-grid pass as a SCREEN** (all values through `breakout grid`, table builds only for the top 5–10): 76 builds 3.34 → ≈ 0.2–0.3 h + 0.5 h, first-generation 17.5 → ≈ 0.9–1.8 h + 0.5 h («догадка»; **condition: `breakout grid` takes the K0N line and passes the byte gate**; its output is a cell summary, not the per-signal table that the lane, nulls and xgrid exits read). Second: batching values of one item in a table pass, 2.2× on the 76 (−1.9 h, «модель», one measured 3-value batch) — **no consumer yet**, so it is in no edge. The window itself has no measured lever left: bar cache and plain tick cache moved the wall by 0 s.
- **Items: «239» = 133 in the hours + 67 plane N (same study as a charged item, not charged) + 39 row 10 (not in any hour: 19 need order-book / liquidation code and data, days each; 19 have a `Params` name, 0.06 h if the switch fits; 1 other project).** In calendar time the re-run of «всего» also hits that code, not srv.
- If two runs share srv: 15.9 h («модель»; 13.1–26.1 h). Shared mode is refused today: `/data` 14 GB free, floor 15 GB.

## 1. Chain of totals (hours; fast / central / slow edge)

| step of the chain | fast | central | slow | what moved it |
|---|---|---|---|---|
| v1 clocks (scope table: 8.5 min a list, 338.8 s a build, 10 s a call) | 20.0 | **20.0** | 20.0 | v1 said 20.1; recomputed 19.96 (the 3 first-generation grids at 1 build each) |
| rehearsal clocks, before today's landings (floor) | 8.4 | **9.3** | 15.2 | the measured rehearsal (master `490bd7f0e`): list 141–181 s, build 163–199 s, call 6.8–8.4 s. **−10.7 h (89 % of the drop): a measurement, not a speedup**. The fast edge has no batch lever (v2 had 6.4 h with it) |
| now: list row cache + lean bars + windows at once (floor) | 6.7 | **8.3** | 14.6 | −1.0 h (8 %): row 9 only, 161 → 92 s a list cold (измерено, `TK-1115/list-speed.md` pass 4, srv alone) |
| now + phase-2 tail (floor) | 6.1 | **8.0** | 14.5 | −0.36 h (3 %): −0.3…−1.6 s a window (the brief's model), 16 windows |
| **the 3 first-generation grids by their 398 variants, now + tail** | 21.1 | **26.1** | 51.1 | +18.1 h (модель, upper case: L-129 97 + L-130 55 + TK-493 246 variants, one build each, 158 s; the share of phase-1 keys among them is **не посчитано**) |
| two runs share srv, balanced queues | 13.1 | **15.9** | 26.1 | see section 4 |

The edges move clocks only, never counts; the two readings (floor / by count) differ by counts. «Floor» = 1 build for each of the 3 grids (the v2 reading).

Landings of today that change **nothing** in the total: restricted symbols (tables equal, cold 91.7 → 84.8 s inside noise, opt-in, default off), engine lock shared mode (throughput of parallel correctness runs, not a wall), the unlanded minute-bar cache and plain tick cache (wall 0 ± 1 s, measured on their branches).

## 2. The bottleneck: hours by step (stage «now + tail», central; floor and by count)

Steps: **LB** list build (list lane: tables + native columns of a signal list) · **EW** engine window (phase 1 + phase 2 + native columns of a key-value build, the grid engine, base sets) · **FP** feature producer (the feature stage of a call, the row-7 family pass, the cube passes) · **XG** xgrid evaluation (sweep + nulls, the lane call) · **OT** other fixed call overhead (setup, import, plan, answer).

| step | floor h · share | by count h · share | slow edge (by count) | label |
|---|---|---|---|---|
| **EW engine window** | 5.15 · 64.6 % | **22.50 · 86.2 %** | 44.76 h · 87.6 % | модель from measured walls (build 180.8 s mean of 3, n = 3; the count of builds read from the records: 76 + 398 variants) |
| LB list build | 1.18 · 14.9 % | 1.18 · 4.5 % | 1.55 h | модель; 51 lists × 85 s (cold cache) |
| XG xgrid evaluation | 0.99 · 12.5 % | 1.51 · 5.8 % | 1.57 h | модель; the sweep stage of a call 2.9–5.5 s (измерено), 7.5 s lane call per build |
| FP feature producer | 0.33 · 4.1 % | 0.33 · 1.3 % | **2.64 h · 5 %** | модель; slow edge = the 85 old filter axes through the 97 s native pass (**догадка**) |
| OT call overhead | 0.31 · 3.9 % | 0.58 · 2.2 % | 0.56 h | модель |
| **total** | **7.97** | **26.10** | 51.09 h | |

Fast edge of the floor 6.07 h (EW 3.9 h), by count 21.10 h (EW 88.9 %). The 65 % is a floor.

By row (central, by count, hours): row 8* 18.27 (the 3 first-generation grids, EW 17.48; the floor charged 0.14) · row 8 5.08 (EW 4.93, of it TK-790 / 792 1.59) · row 9 1.29 (LB 1.18) · row 7 0.43 (FP 0.24) · shared 0.35 · row 1 0.25 · row 5 0.17 · row 3 0.14 · row 4 0.10 · row 2, 6 0.03. Biggest items: L-70 2.0 h, TK-792 1.0 h, TK-790 0.6 h, TK-1037 0.4 h, TK-863 and TK-851 0.3 h each.

**Inside the engine window** (measured on 4 windows, branch `t3/tk1115-engine-window-profile`, share of a window's wall): minute-bar load 19–34 %, phase 1 (signals) 19–30 %, phase 2 table 32–55 %, exit 4–7 %; the box is 3.7–5.6 cores of 8 busy. Window walls 4.8 / 5.5 / 6.9 / 10.3 s (n1 / y08 / fwd / wb).

## 3. Levers on the engine-window share (what would cut it several-fold)

| # | lever | EW hours | factor | label | condition |
|---|---|---|---|---|---|
| 1 | **Entry-grid pass as a SCREEN** (`breakout grid`): every value of a level / entry key through the grid at 0.5–1 s a window (8–16 s a value; TK-790 measured ≈ 0.5 s a level set a window on the November binary, today a build costs ≈ 10 s a window), table builds only for the top 5–10 | 76 builds 3.34 → 0.17–0.34 + 0.50; first-generation 17.48 → 0.88–1.77 + 0.50 | **≈ 4.0–5.0× on the 76 builds** (3.34 → 0.67–0.84 h with the top-10 builds), **7.7–12.6× on the 398 first-generation variants** (17.48 → 1.39–2.27 h) | **догадка** from two measured walls on different binaries; equal-to-today's-engine **не проверено** | the grid takes the K0N line (`--ftab`: whether K0N itself needs a feature table — не проверено; e axis hardcoded 0.05…0.3, TK-851 needs 0.40 / 0.35); fresh-level keys reach `parse_variant_on` (не проверено); the gate exists: `--dump` → `trades.csv` byte-equal to `breakout tick` (`tk790_gate.py`). **Output is a cell summary (N, Σ, peak / trough / drawdown per segment), not the per-signal table** the lane, nulls and xgrid exits read, hence a screen, not a replacement |
| 2 | **Batch the values** of one item into one table pass | 3.34 → 1.5 (−1.9 h on the 76 builds) | **2.2×** | модель from one measured batch: 3 values in 273.9 s = 39 values/h against 20 (extra value ≈ 51 s, `rehearsal-2026-12-16.md` row 8) | **no consumer yet** (a many-config table gives «no answer yet» in the rehearsal), so it is a lever row only and not in the fast edge; any key; the first values still cost 158 s each |
| — | tail of phase 2 (not landed) | −0.34 (16 windows × 0.95 s a build) | 1.07× | модель | already in the «now + tail» rows |
| — | minute-bar cache, plain tick cache | 0 | 1× | измерено on their branches: wall −0.6…+1.0 s, inside noise | do not help the wall |

**TK-790 / TK-792 (1.59 h in the EW share) are conditional.** The number is the November walls on the grid's own 2 windows (521 s / 840 s) × 4.2 to 16 months — a **догадка** scale (by window count the factor is 8: 3.0 h). `breakout grid` today has no `--ftab`, its e axis is hardcoded 0.05…0.3, and it bails on reentry / zn / sre / pr / pw / keep_orders; so these hours hold only if the grid takes the K0N line on today's base. If it cannot, the 480 level sets (384 + 96) by engine builds are ≈ 21 h before the e × e2 cells (модель). Until then it is code first, not hours.

Why the window has no lever left: its wall is spread over four terms of 20–55 % each and two caches that cut a term's CPU by 1.2–2× did not move the wall; so the several-fold gain is in building fewer windows (levers 1, 2), not in a faster window; lever 1 is a screen over the many values, with a table build only for the few that pass.

## 4. Two runs share srv (engine lock shared mode)

Speedup of a step = min(2, 8 cores ÷ cores busy in one run): EW 1.74× (4.6 cores, measured, 4 windows), LB 1.21× (6.6 cores: 606 CPU-s in 92.3 s, measured), FP / XG / OT 1.19× (8 threads, idle share 8–25 %, измерено rehearsal) → **26.1 → 15.9 h («модель», by count; floor 7.97 → 5.3 h)**; edges: 26.1 h if the box is CPU-bound (no gain), 13.1 h at the 2× cap. Assumes the work splits into two balanced queues (L-70 alone is 2.0 h; the three first-generation grids split by variant).

Conditions (`TK-1115.md` part LK, admission under `flock`): ≤ 2 runs · MemoryMax ≤ 20 G each (a 16-window list build at `WIN_PAR=4` peaked at 20.3 GB: use `WIN_PAR` 3) · summed ≤ 48 GiB · `/data` free ≥ 15 GiB: **14 GB free at the probe (the brief, card TK-1115 line 70), so the take is refused now, loudly, until about 1 GB is freed.** Shared mode is meant for correctness runs; a re-run of the old items is a results run whose wall nobody times, so it qualifies; a timing pair must stay exclusive.

## 5. Row 10 — the 39 items counted

Counted by what the engine has today (a name match in `src/breakout/params.rs`, 16.12 — **не проверено** that the field does what the old item needed):

| group | items | what it costs |
|---|---|---|
| no mechanism in the engine: order book 17, liquidations 2 | **19** | code + data, days each; no machine count |
| a Params name exists: limit/maker 5, ladder 4, trail 2, second leg 2, NATR stop 2 (one with long), long 1, entry / exit latency 2, third lot 1 | **19** | 363 213 variants in the records, 19 calls: **0.06 h** (модель, at the row-1 rate; TK-692 «long» is 361 509 of them) if the switch is the one the title needs; otherwise days |
| other project (G-016, DEX → CEX) | 1 | not this engine |

What decides the 19 with a name: per shape, whether the key exists and reproduces the old rule byte for byte (read `Params` + one run). The 19 without: whether the order-book / liquidation data is stored beside the tick store. Not in any hour above.

## Algorithm

Per item of the v1 table (plane, variants, base): seconds by step under a stage (v1 clocks → rehearsal clocks → + list row cache, lean bars, windows at once on the list builds → + tail on the table stage of the engine windows) and an edge (fast / central / slow); sum by step, by row. The tail is charged 16 windows × Δ on a build (1 window at a time) and 16 × Δ ÷ 4 on a list build (4 at once; low edge 0 because the list build is CPU-bound, 6.6 of 8 cores). v3 (critic FIXes, `docs/research/reviews/tk1116-critic-rerun-v2-2026-12-16.md`): the items of plane 8* (L-129, L-130, TK-493) are charged by their variants (`FG`), the floor (1 build each) is printed beside; the fast edge no longer has the batch lever. A landing is applied only to the step it touches: list row cache + lean bars + windows at once → LB (row 9); tail → EW and LB; none → FP, XG, OT.

## Weak points

- **Row 8 clock = 3 builds of the u16 set** (16 windows, 1 944 signals; 163–199 s, mean 180.8). A full K0N / K5N set may be bigger (the scope table said 328.8 s): that is the slow edge, and it moves the EW share by only 3 points.
- **76 builds in 12 items (+3 first-generation grids charged 1 each = the 79 of the floor), the variants the records name** (44 in L-70; the critic read the titles: L-70, L-65, L-71, TK-744, TK-863 are phase-1 level keys, TK-660 / TK-655 / TK-851 / TK-879 entry-fill keys; overlap ≤ 8 builds ≈ 0.35 h, догадка). If a variant is a post-phase-1 key it costs less (lower edge); the plane of an item is my reading of its title (v1 weak point, unchanged).
- **Row 9 «now» = the walls of the 1 944-row old stream on a cold cache for 51 lists of unknown size**; a family whose lists share rows would sit nearer the warm 46 s (fast edge) — **не посчитано**: rows per list and overlap between lists.
- **Rows 1–7 (1.1 h, 14 %) keep the v1 rate models**; only the single-call wall is the rehearsal's (8.4 / 6.8 / 7.4 s). The 85 old axes (0.2 h) assume each can be written as an `idea.sh` feature; writing is executor time, not counted. If they need the old 97 s native pass: 2.3 h and the FP share becomes 18 %, EW 62 %.
- **The 398 first-generation variants are the upper case**: each is charged one full build of 158 s (v1 itself put their level-key share at +37 h on the old clocks); how many are phase-1 values is **не посчитано** (read the 398 by key). The 3 grids are mixed grids of the first protocol, plane split not recorded.
- **The EW clock is n = 3** (builds of one set); the 65 % floor and the 86 % by count both rest on it and on read counts, not on a measured count of builds.
- Not counted anywhere: executor time to write the 85 old axes as features, plans and readings of 133 answers.
- The tail is a model (−0.3…−1.6 s a window); not landed. Walls on a shared server moved 1.5–2× between sessions.
- Not in the hours: writing new feature code, the lock wait (28.8 s measured when another executor holds the engine), a cold page cache, the long side, Chronicle items after the v1 export (TK-1115…1121 are tool work, not tried hypotheses; not recounted).

## Development

- **Works:** the clocks and the step split are sound; the re-run is ≥ 8 h of machine time and ≈ 26 h by count; 89 % of the drop from 20 h is v1's unmeasured clocks (8.5 min a list, 339 s a build). The list lane (row 9) is 1.2 h and no longer the question; the bottleneck is the **number of engine builds**, and no landing so far aimed at it.
- **Next, in order:** (1) gate `breakout grid` on today's K0N line for one level set (one `--dump` vs `breakout tick`): decides whether lever 1 and TK-790 / 792 are hours or code; (2) read the 398 variants of L-129 / L-130 / TK-493 by key: how many are phase-1 values (the 17.5 h is the upper case); (3) the many-config table consumer for the lane (lever 2, measured 1.9× on 3 values; check memory at 44 values before L-70); (4) two-run sharing (15.9 h) once `/data` has 1 GB more free.
- **Outsiders kept:** lever 2 alone without grid code (3.34 → 1.5 h); a resident engine for the per-window floor; the FP slow edge (85 axes by native pass) if the axes cannot be written as features; the 85 never-run bank rows and the 140 older-era rows join the same planes; row 10's 19 mechanism-less items stay a code queue.
