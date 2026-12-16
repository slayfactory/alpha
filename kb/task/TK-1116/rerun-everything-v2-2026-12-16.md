# TK-1116 · re-run of everything П-42 tried, v2: what the 8 hours are made of (16.12.2026, after today's landings)

Owner words: «Если все гипотезы теперь что у нас есть запустить через два часа то сколько времени займет» · «Ок через 50 минут жду во что упирается перепрогон всего».

Type: an estimate, nothing was run (arithmetic over the 239-item table of v1, `rerun-everything-2026-12-16-items.csv`, plus the clocks named below). Labels: «измерено» = a wall or count printed by a committed log or card named here; «модель» = counted from measured inputs; «догадка» = a number with no measured input; «не посчитано». Metrics: n/a — a tool-time estimate, no trading result. Code: `tools/p42/tk1116/rerun_estimate_v2.py` (every clock a named constant); output `rerun-v2-model-output.txt`, steps by row `rerun-v2-steps.csv`.

## Answer

- **Now (landed code): 8.3 h («модель»; edges 4.8–14.6 h). With the phase-2 tail (not landed, «модель»): 8.0 h (4.5–14.5 h).** Edges move every row together (all fast / all slow); they are not an interval.
- **It hits the engine window: 5.15 h = 65 % of 8.0 h** (62–69 % over the edges). It is 79 key-value builds of row 8 (3.47 h, 158 s each) + the two entry-grid items TK-790 / TK-792 (1.59 h) + 2 base sets (0.09 h). One item, L-70 (44 values), is 1.9 h of it.
- Rest: list build 1.18 h (15 %), xgrid evaluation 0.99 h (12 %), feature producer 0.33 h (4 %), fixed call overhead 0.31 h (4 %).
- **Top levers on that share:** (1) entry-grid pass instead of one build per level-key value, 3.47 → 0.35 h, 10× («догадка»); (2) several values of one item in one table pass, 3.47 → 1.57 h, 2.2× («модель», one measured 3-value batch). The window itself has no measured lever left: bar cache and plain tick cache moved the wall by 0 s.
- If two runs share srv: 5.3 h («модель»; 4.0–8.0 h). Shared mode is refused today: `/data` 14 GB free, floor 15 GB.

## 1. Chain of totals (hours; fast / central / slow edge)

| step of the chain | fast | central | slow | what moved it |
|---|---|---|---|---|
| v1 clocks (scope table: 8.5 min a list, 338.8 s a build, 10 s a call) | 20.0 | **20.0** | 20.0 | v1 said 20.1; recomputed 19.96 |
| rehearsal clocks, before today's landings | 6.4 | **9.3** | 15.2 | the measured rehearsal (master `490bd7f0e`): list 141–181 s, build 163–199 s, call 6.8–8.4 s. **−10.7 h (89 % of the drop): a measurement, not a speedup** |
| now: list row cache + lean bars + windows at once | 4.8 | **8.3** | 14.6 | −1.0 h (8 %): row 9 only, 161 → 92 s a list cold (измерено, `TK-1115/list-speed.md` pass 4, srv alone) |
| now + phase-2 tail | 4.5 | **8.0** | 14.5 | −0.36 h (3 %): −0.3…−1.6 s a window (the brief's model), 16 windows |
| two runs share srv, balanced queues | 4.0 | **5.3** | 8.0 | see section 4 |

Landings of today that change **nothing** in the total: restricted symbols (tables equal, cold 91.7 → 84.8 s inside noise, opt-in, default off), engine lock shared mode (throughput of parallel correctness runs, not a wall), the unlanded minute-bar cache and plain tick cache (wall 0 ± 1 s, measured on their branches).

## 2. The bottleneck: hours by step (stage «now + tail», central)

Steps: **LB** list build (list lane: tables + native columns of a signal list) · **EW** engine window (phase 1 + phase 2 + native columns of a key-value build, the grid engine, base sets) · **FP** feature producer (the feature stage of a call, the row-7 family pass, the cube passes) · **XG** xgrid evaluation (sweep + nulls, the lane call) · **OT** other fixed call overhead (setup, import, plan, answer).

| step | hours | share | fast edge | slow edge | label |
|---|---|---|---|---|---|
| **EW engine window** | **5.15** | **64.6 %** | 3.11 h · 68.5 % | 8.94 h · 61.7 % | модель from measured walls (build 180.8 s mean of 3; count of builds read from the records) |
| LB list build | 1.18 | 14.9 % | 0.45 h | 1.55 h | модель; 51 lists × 85 s (cold cache) |
| XG xgrid evaluation | 0.99 | 12.5 % | 0.56 h | 1.05 h | модель; the sweep stage of a call 2.9–5.5 s (измерено), 7.5 s lane call |
| FP feature producer | 0.33 | 4.1 % | 0.29 h | **2.64 h · 18 %** | модель; slow edge = the 85 old filter axes through the 97 s native pass (**догадка**) |
| OT call overhead | 0.31 | 3.9 % | 0.13 h | 0.29 h | модель |
| **total** | **7.97** | 100 % | 4.54 h | 14.48 h | |

By row (central, hours): row 8 5.08 (EW 4.93) · row 9 1.29 (LB 1.18) · row 7 0.43 (FP 0.24) · shared 0.35 · row 1 0.25 · row 5 0.17 · row 8* 0.14 · row 3 0.14 · row 4 0.10 · row 2, 6 0.03. Biggest items: L-70 2.0 h, TK-792 1.0 h, TK-790 0.6 h, TK-1037 0.4 h, TK-863 and TK-851 0.3 h each.

**Inside the engine window** (measured on 4 windows, branch `t3/tk1115-engine-window-profile`, share of a window's wall): minute-bar load 19–34 %, phase 1 (signals) 19–30 %, phase 2 table 32–55 %, exit 4–7 %; the box is 3.7–5.6 cores of 8 busy. Window walls 4.8 / 5.5 / 6.9 / 10.3 s (n1 / y08 / fwd / wb).

## 3. Levers on the engine-window share (what would cut it several-fold)

| # | lever | EW hours | factor | label | condition |
|---|---|---|---|---|---|
| 1 | **Entry-grid pass** (`breakout grid`) for the level-key families: one pass a value set, not one engine build a value | 3.47 → 0.35 | **10×** | **догадка**: 1 s a window a level set on TK-790's own base × 16 windows = 16 s a value; equal-to-today's-engine **не проверено**; the share of the 79 values that are entry keys (not phase-1 keys): **не посчитано** | only for keys the grid engine knows; phase-1 keys change the signals |
| 2 | **Batch the values** of one item into one table pass | 3.47 → 1.57 | **2.2×** (−1.9 h, −24 % of the total) | модель from one measured batch: 3 values in 273.9 s = 39 values/h against 20 (extra value ≈ 51 s, `rehearsal-2026-12-16.md` row 8) | works for any key; 15 first values still cost 158 s each |
| — | tail of phase 2 (not landed) | −0.34 (16 windows × 0.95 s a build) | 1.07× | модель | already in the 8.0 h |
| — | minute-bar cache, plain tick cache | 0 | 1× | измерено on their branches: wall −0.6…+1.0 s, inside noise | do not help the wall |

Why the window has no lever left: its wall is spread over four terms of 20–55 % each and two caches that cut a term's CPU by 1.2–2× did not move the wall; so the several-fold gain is in building fewer windows (levers 1, 2), not in a faster window.

## 4. Two runs share srv (engine lock shared mode)

Speedup of a step = min(2, 8 cores ÷ cores busy in one run): EW 1.74× (4.6 cores, measured, 4 windows), LB 1.21× (6.6 cores: 606 CPU-s in 92.3 s, measured), FP / XG / OT 1.19× (8 threads, idle share 8–25 %, измерено rehearsal) → **7.97 → 5.3 h («модель»)**; edges: 8.0 h if the box is CPU-bound (no gain), 4.0 h at the 2× cap. Assumes the work splits into two balanced queues (row 8 = 5.1 h splits by item; L-70 alone is 2.0 h).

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

Per item of the v1 table (plane, variants, base): seconds by step under a stage (v1 clocks → rehearsal clocks → + list row cache, lean bars, windows at once on the list builds → + tail on the table stage of the engine windows) and an edge (fast / central / slow); sum by step, by row. The tail is charged 16 windows × Δ on a build (1 window at a time) and 16 × Δ ÷ 4 on a list build (4 at once; low edge 0 because the list build is CPU-bound, 6.6 of 8 cores). A landing is applied only to the step it touches: list row cache + lean bars + windows at once → LB (row 9); tail → EW and LB; none → FP, XG, OT.

## Weak points

- **Row 8 clock = 3 builds of the u16 set** (16 windows, 1 944 signals; 163–199 s, mean 180.8). A full K0N / K5N set may be bigger (the scope table said 328.8 s): that is the slow edge, and it moves the EW share by only 3 points.
- **79 builds = the variants the records name for 15 items** (44 in L-70). If a variant is a post-phase-1 key it costs less (lower edge); the plane of an item is my reading of its title (v1 weak point, unchanged).
- **Row 9 «now» = the walls of the 1 944-row old stream on a cold cache for 51 lists of unknown size**; a family whose lists share rows would sit nearer the warm 46 s (fast edge) — **не посчитано**: rows per list and overlap between lists.
- **Rows 1–7 (1.1 h, 14 %) keep the v1 rate models**; only the single-call wall is the rehearsal's (8.4 / 6.8 / 7.4 s). The 85 old axes (0.2 h) assume each can be written as an `idea.sh` feature; writing is executor time, not counted. If they need the old 97 s native pass: 2.3 h and the FP share becomes 18 %, EW 62 %.
- The tail is a model (−0.3…−1.6 s a window); not landed. Walls on a shared server moved 1.5–2× between sessions.
- Not in the hours: writing new feature code, the lock wait (28.8 s measured when another executor holds the engine), a cold page cache, the long side, Chronicle items after the v1 export (TK-1115…1121 are tool work, not tried hypotheses; not recounted).

## Development

- **Works:** the re-run is 8 h of machine time, not 20; 89 % of the drop is that v1 used the unmeasured clocks (8.5 min a list, 339 s a build). The list lane (row 9) is now 1.2 h and no longer the question.
- **Next:** (1) batch the key values of L-70 / TK-851 / TK-863 / TK-660 / TK-879 in one table pass: measure 8 values against 8 builds, then the 2.2× is measured; (2) check whether the entry-key families (TK-790 / 792 / 851) are byte-equal through `breakout grid` on today's engine: that decides the 10×; (3) read which of the 79 values are phase-1 keys.
- **Outsiders kept:** the 85 never-run bank rows and the 140 older-era rows join the same planes; row 10's 19 mechanism-less items stay a code queue.
