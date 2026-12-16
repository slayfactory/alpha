# TK-1116 · plan: a several-fold faster re-run of everything П-42 tried (16.12.2026)

Owner words: «понял тогда вруби супер критика пусть сформирует план для этого для охуитительного ускорения» · «Мы все делаем чтобы ускориться кратно в наш ботлнек?» · «скорость аксиома» · «не только одного а все сразу если. возьми 5 минут посмотри че куда уходит».

Type: a plan, nothing was run. Every number is taken from a committed card, log or protocol text named beside it. Labels: «измерено» = a printed wall or count; «модель» = arithmetic over measured inputs; «догадка» = no measured input; «не посчитано». Metrics: n/a — tool time, no trading result. Base: the landed estimate `rerun-everything-v2-2026-12-16.md` (v3), 26.10 h central by count. Critic record: `docs/research/reviews/tk1116-turbo-critic-speed-plan-2026-12-16.md`.

## 0. Where the 26.1 h go (the whole re-run, summed over the 133 charged items)

Model output `rerun-v2-model-output.txt` (stage «now + tail», central) × the measured stage split of one build (`rehearsal-rows89-2026-12-16.tsv`: batches 132.8 s + native columns 39.7 s, mean of 3) × the measured phase split of a window (branch `t3/tk1115-engine-window-profile`, `windows-report.md`, 4 windows, mean share of the wall: load 29 %, phase 1 26 %, phase 2 40 %, exit 6 %). All rows «модель» (measured shares × counts read from records).

| stage | hours | share | depends on the tried value? |
|---|---|---|---|
| engine builds, 474 × 158 s (76 key values + 398 first-generation variants) | **20.82** | **79.8 %** | |
| · minute-bar load, one process a window | 4.63 | 17.7 % | no: the same bars 474 × 16 times |
| · phase 1, signals | 4.11 | 15.7 % | partly: about half is per-coin series and tick decode (perf: 12.4 % + ≈ 6 % of all samples) |
| · phase 2, lot tables | 6.36 | 24.4 % | yes, per signal row |
| · process exit (teardown, 1 thread) | 0.93 | 3.6 % | no |
| · native columns (three families) | 4.79 | 18.4 % | per signal row; whether the answer reads them: не проверено |
| `breakout grid` items TK-790 / TK-792 (conditional) | 1.59 | 6.1 % | 480 level sets |
| 2 base sets | 0.09 | 0.3 % | |
| xgrid evaluation (sweeps, nulls, lane calls) | 1.51 | 5.8 % | |
| list builds, 51 lists × 85 s | 1.18 | 4.5 % | |
| call overhead | 0.58 | 2.2 % | |
| feature producer | 0.33 | 1.3 % | |
| **total** | **26.10** | 100 % | |

By row of the lane table: 8* (the 3 first-generation grids) 18.27 h · 8 (key values) 5.08 · 9 (lists) 1.29 · 7 0.43 · shared 0.35 · 1 0.25 · 5 0.17 · 3 0.14 · 4 0.10 · 2 + 6 0.03.

Three readings of the table that the estimate did not state:

1. **70 % of a build does not depend on the value.** One value costs 172.8 s, an extra value inside one pass ≈ 51 s (измерено once: 3 values in 273.9 s). So ≈ 122 s of every build — bar load, per-coin series, process start and exit, the fixed part of the columns — is paid again 474 times: ≈ 14.6 h of the 20.8 h.
2. **The box is 42 % idle during the builds.** A key-value build runs ONE window at a time (`build_set.sh`: `WIN_PAR` default 4 in list mode, **1 otherwise**) at 3.7–5.6 busy cores of 8 (измерено, 4 windows). The list lane already runs 4 windows at once.
3. **The count 398 is not a count of engine builds.** 17.48 h of the 26.1 h (67 %) are the three first-generation grids charged as «every variant a phase-1 key» (upper case). Their own axis tables say otherwise (section 2, lever A).

## 1. The order of steps and the target

| step | what | code | total after it (central) | label |
|---|---|---|---|---|
| start | landed estimate | — | 26.1 h | модель |
| 0 | count the 398 by key (A) + `WIN_PAR=4` on key-value builds (B) | none | **≈ 12 h** (2.1×) | модель |
| 1 | grid screen, **every level set of every item in ONE grid pass a window** (C, in flight) + tables only for the picks, batched (D, in flight) | landing the two branches + one driver | **≈ 6.8 h** (3.8×); the build share 20.8 → ≈ 1.0–1.2 h (17–21×) | догадка (two walls on different binaries) |
| 2 | the tail that is left: lane calls in batches of 20, the 51 lists as one union list on the warm row cache | scripts | **≈ 4 h** (6.5×; range 3–6 h) | модель |
| 3 | only if tables are needed for EVERY value: one resident pass with rows shared between values (E → G) | days | builds of all values ≈ 1.3 h if rows overlap, 9 h if they do not | модель; the overlap не посчитано |

**Target: ≈ 4 h for the whole re-run (26.1 → 3–6 h), 6.5×; the bottleneck itself (474 builds) 17–21× with tables for the picks, 37–74× as summaries only. 10× on the whole needs ≤ 2.6 h; 100× is not reachable on 8 cores (section 4).**

Parallel on srv, gates:
- Step 0, three things at once: (0a) **reader, no machine**: the 398 variants by key (level-set line / grid cell axis / exit or portfolio key / feature; long or short; keys the grid bails on; exit keys xgrid does not have). (0b) **srv, phase 1 only, shared lock mode**: `dump_lists.sh` for L-70's 44 values on 2 windows → unique rows ÷ rows (the overlap that decides E and the disk of G). (0c) **srv, exclusive, after 0b**: one key-value set at `WIN_PAR=1` and `WIN_PAR=4` in phase-1 mode: md5 of the 6 files a window equal + the two walls. Gate of step 0: 0c equal 16 of 16.
- Step 1: gate (a) on its branch (`--dump` byte-equal to `breakout tick`) must cover **one level set of every key family present in the pass** (tf, k, d, n_bounce, tau, fresh-level keys, `nc24`, `--ftab`), not one set in all, plus 2 negative controls (a changed key must change the dump). Then ONE variants file with all level-set lines (76 + the level-set part of the 398 + the 480 of TK-790 / TK-792), e / e2 / natr_min / t1h / t24 as cell axes. The pick rule for tables is written BEFORE the screen is read (section 3, lever C).
- Step 2 runs beside step 1's table builds (different work: Python lane, no engine windows).
- Timing pairs stay exclusive; everything else may share the lock. `WIN_PAR` and «two runs share srv» use the same idle cores: count one of them, never both.

## 2. The levers, ranked by hours removed from the 26.1 h (each applied alone)

| # | lever | mechanism | removes (alone) | factor on its share | label | cost | risk | what proves equality |
|---|---|---|---|---|---|---|---|---|
| C | **grid screen, all level sets in one pass** (in flight (a)) | `breakout grid` computes levels and candidate minutes once per level set and each signal's outcome once (a real `run_tick` on one signal); a cell is a filter + a portfolio pass | **18.5–19.4 h** (20.82 → 1.4–2.3 h with 10 table builds) | 9–15× (37–74× without tables) | догадка: 0.5 s (November binary, 384 sets in one process) vs 10 s a level set a window | in flight + a driver | output is a cell summary; picks by sum lose steady variants; bails on reentry / zn / sre / pr / pw / keep_orders | `--dump` → `trades.csv` byte-equal, per key family |
| D | **batched values** (in flight (b)) | several values in one engine pass a window share load, series, decode | **≈ 13.6 h** if every item is batched (474 × 51 s + 15 × 122 s = 7.2 h) | 2.2× at 3 values, 3.2× at 44, limit 3.4× | модель, one measured 3-value batch | in flight + the many-config consumer | memory at 44 + values не посчитано (3 values: union 5 324 rows) | split tables md5-equal to single-value builds |
| E | **rows shared between values** (the list row cache on the key-value path) | a new value changes the list, not every row: phase 1 only → list → `SIGLIST=` on the warm cache | **≈ 11.7–13.6 h** at 89 % row hits (a value ≈ 60–75 s) | 2.3–2.9× on level keys, 1× on entry-fill keys | модель on one measured changed list (89 % hits, 45.7 s vs 92.3 s cold); the overlap between values **не посчитано** | none for the first try (`dump_lists.sh` + the list lane exist) | the row key must hold every key that changes a row (`d` changed the table with the same rows) | `P42_ROWCACHE_VERIFY=1`: every hit recomputed |
| A | **count the 398 by key** | most of them are stop / exit / portfolio / feature variants = an xgrid sweep or a mask over ONE table, not a build | **≈ 10.7 h** (range 7.4–12.5): 398 → ≈ 141 phase-1 values, of them ≈ 52 level-set lines | 2.6× on row 8* | модель from the protocol axis tables (below); per-variant read не посчитано | a reader, no machine | old exit keys absent in xgrid become builds; the long side | n/a (a count) |
| B | **`WIN_PAR=4` on key-value builds** | the flag exists; builds use 4.6 of 8 cores | **≈ 6.9 h** (20.82 → 13.9 h) | 1.5× (CPU bound ≤ 1.8×: 757 CPU-s ÷ 8 cores) | модель: same windows on the list lane 181.1 → 117.2 s | none | 20.3 GB peak (измерено); the signal cache written by 4 windows at once | md5 of the set, 16 of 16, as the list lane did |
| F | native columns only when the answer reads them | 39.7 s of 172.8 s a build | ≤ 4.8 h | ≤ 1.3× | догадка | one lane call on a set without them | the base line's own feature filter may need them | lane answer byte-equal with and without |
| G | **all at once: one resident pass a window** (C + D + E in one process) | load once; per level set one candidates pass; per UNIQUE signal row one table row; a value = an index list over the union | ceiling design, section 3 | builds ≈ 16–100× by overlap | модель | days of engine code | disk and memory, section 3 | per-value tables md5-equal to single builds on a sample |

The removals do not add: C, D, E and G attack the same 20.8 h. Chain in section 1.

**Lever A, the count (read from the archived protocol, `docs/archive/chronicle-2026-11-20/P-42-level-breakout.md`):**
- TK-493 (246 variants; §13.24, line 751): long 54 cells a pass = stop 14 + exits 7 + entry 6 (`e`, `e2`) + breakeven / trail 6 + takes and pool 12 (of them `natr_min` 4, `t1h` 2, `t24` 2) + features 9; short 58 = 14 + 6 + 5 + 6 + 12 + 15. Phase-1 keys: 14 of 54 and 13 of 58 = **24 %**; **none of them is a level-set line** — `e`, `e2`, `natr_min`, `t1h`, `t24` are all cell axes of `breakout grid` (`cell_keys(ei, e2i, ni, ti, t24i, wi)`).
- L-129 (97 variants; §5.2, line 48): ≈ 70 one-at-a-time values: level and entry 24 (level timeframe, pivot k and d, bounces, tolerance, window, tracking, entry E, candle colour, false breakout) · pool 14 · exits and stop 18 · portfolio 14 → **54 % phase-1, 34 % level-set lines**. L-130 (55) is the same protocol, not read: assumed as L-129.
- So ≈ 141 of 398 are phase-1 values (59 + 52 + 30) and ≈ 52 are level-set lines; 257 are sweeps over one table (≤ 8 s each as single lane calls = 0.57 h, less in batches).
- Not checked: whether the stop ladders (`ns`: `sn` / `sg` / `sb` / `sr` / `sd`), `tx`, `rr`, `tj` are xgrid axes today; each that is not is a build. The three grids ran long AND short; the long side is outside today's hours (the estimate's own weak point).

## 3. «Все сразу»: one shared pass for every value and every hypothesis

**What is shared and what is per value (per window):**

| part | today (a build a value) | all at once |
|---|---|---|
| minute bars, graph, process start / exit | 474 × | once a window |
| per-coin series (natr, bars, volume), tick decode of a coin-day | 474 × | once a coin-day |
| levels + candidate minutes | once a value | once a LEVEL SET (tf, k, d, n_bounce, tau, fresh-level keys); pool thresholds, zone e, e2 and the window are filters over it |
| outcome / table row of a signal | once a value a signal | once a UNIQUE signal row (coin, tick, level, zone, entry line) |
| portfolio, exits, nulls, features | per answer | per answer (xgrid: already 8.4e7 variants/s where portfolio keys do not bind) |

`breakout grid` already is this pass for summaries (its header: one wide candidates job a level set, one `run_tick` a signal, cells without allocation); the row cache already is the «once a unique row» half for tables across processes (измерено: 89 % hits on a changed list, every verified hit equal). Lever G joins them in one process.

**Cost model of G:** 16 windows × ≈ 3 s load + level sets × 16 × ≈ 0.5 s + unique rows × 0.24 CPU-s ÷ 6.6 cores (0.24 = (606 − 149) CPU-s ÷ 1 914 cold rows, измерено on the list lane). For ≈ 130 level sets: 0.3 h + rows. Rows: 10 base sets' worth (19 440 unique rows) → + 0.2 h; no overlap at all (474 × 1 900 = 900 000 rows) → + 9 h. **The overlap is the number that decides; it is not counted** (step 0b counts it in minutes).

**Limits on srv (62 GB RAM, `/data` 14 GB free):**
- Disk: a row record is ≈ 0.87 MB a signal row (1.7 GB for the 1 944 rows of u16, измерено); 14 GB holds ≈ 16 000 unique rows ≈ 8 sets. Tables for all 474 values without overlap would be ≈ 780 GB (модель). So **tables for every value cannot exist at the same time on this box**: the pass must be window-major and consume-then-drop (a window's union table → every value's answer for that window → delete), or keep summaries for all and tables for the picks (step 1). `/data` is also under the 15 GB floor of the shared lock mode now. The cube `/data/tk1116/cube/u16` is 11.46 GB and rebuildable by one command (card TK-1116): removing it is the coordinator's call, not taken here.
- Memory: 4 windows at once peaked at 20.3 GB (измерено); a union table in tmpfs counts against the same 40 G unit. A grid pass with 600 level sets in memory: не посчитано (TK-790 held 384 sets × 19 200 cells on the November binary).
- The lane reads a whole 16-window set today; a window-major answer needs the lane to add per-window results (N and sums add; the nulls are per window) — code, part of G.

**Rank against the per-build levers:** «all at once» is not a rival of C / D / E — it is their common end. The cheap 80 % of it is step 1 (one grid pass for all level sets: summaries for everything, tables for the picks); the full form (tables for every value) is step 3 and is worth its days only if the screen's summaries prove not enough.

**Lever C attacked:**
- Does it hit the 86 %? Yes: it replaces the build itself, and TK-790 / TK-792's 480 level sets ride in the same pass.
- Can it change results? Not the numbers of a cell (byte gate). It changes **which results exist**: a variant that is not picked has a summary (N, sum, peak / trough / drawdown by segment) and no table, so no nulls and no exit sweep for it. «Top 5–10 by sum» is our rule, not the owner's, and selects on outcome. Fix: the pick rule is written before the screen is read and takes, per item: the base value, the best by sum, the steadiest by drawdown and by worst segment, and the value the old record itself named; an old «no» that the screen turns into a «yes» is always picked.
- The 0.5 s a level set a window was measured with 384 sets in one process on the November binary. At 2–4 values an item the fixed load dominates and the factor falls to ≈ 5×; hence ONE pass for all items, not a pass an item. Today's wall on the branch: use the gate's own timing, not the November one.
- Items with reentry / zn / sre / pr / pw / keep_orders stay on builds (count: не посчитано, step 0a counts it); those go through D + B.

**Levers D / E attacked:** D's 2.2× is one batch of 3 fresh values with windows one after another; with `WIN_PAR=4` both draw on the same idle cores, so D × B is less than 3.3×. E gives nothing for entry-fill keys (every row changes) and its 89 % is a synthetic changed list, not two values of one key. Neither changes results: both are gated by md5 against single builds.

## 4. The ceiling and what limits it

- **Amdahl on the whole re-run:** with every build at zero the other steps stay: 3.60 h (xgrid 1.51, lists 1.18, calls 0.58, features 0.33) + the grid items 1.59 h → 5.2 h, **5.0×**. Past that only step 2 helps (lane calls batched: 8.4 s single against 1.2 s an idea in a batch of 20, измерено) → ≈ 4 h; with the grid items deduplicated into the same pass and the lists warm ≈ 3 h (8.7×). **10× (2.6 h) is at the edge, by the tail, not by the engine.**
- **100× (16 min) is not reachable on 8 cores:** ≈ 610 level sets × 16 windows × 0.5 s = 1.4 h of candidates passes alone (модель on the November wall), and every unique row is 0.24 CPU-s of tick walk. Cell axes (e, e2, pool thresholds) are nearly free (19 200 cells inside the 0.5 s); level-set lines are not.
- **The physical bound is CPU-seconds of tick walk on 8 cores**, not I/O and not one stage: two caches that cut a stage's CPU moved the wall by 0 s. More cores scale the rest linearly — money, the owner's decision, not proposed here.

## 5. What NOT to do

- A faster single window: minute-bar cache, plain tick cache, restricted `--symbols`, the phase-2 tail on the list lane — measured, 0 s on the wall.
- Tables for all 474 values on disk at once: ≈ 780 GB against 14 GB free.
- A grid pass per item: the fixed load eats the factor at 2–4 values.
- «Two runs share srv» counted on top of `WIN_PAR=4` or batching: the same idle cores (and `/data` is under the floor).
- Picks by sum only, or a pick rule written after reading the screen.
- A screen gate on one level set: one set per key family.
- Reading the 26.1 h as the size of the job before step 0a: 67 % of it rests on a count nobody read.
- Engine code for G before 0b: without the row overlap its gain is between 16× and 2×.

## Weak points

- The stage split of the 20.8 h applies shares of 3 builds and 4 windows to 474 builds; the profile windows are 4.8–10.3 s a window and the batch windows 8.3 s — the same engine, not the same run.
- Lever A is my reading of two axis tables, not of the variant lists; L-130 is assumed equal to L-129; passes and joint grids of TK-493 are assumed to keep the per-pass mix.
- Every factor of C rests on a November wall; the in-flight branch's own timing replaces it when its gate is done.
- The whole plan re-runs old axes on today's base and windows; the old items ran on their own (minute bars, 227–566 coins, long and short). That is ours, not the owner's words; a faithful re-run of the first protocol is a different job and is not priced here.
- Step 2's 4 h assumes the lane-call batch rate of row 1 holds for exit and portfolio sweeps where portfolio keys bind (TK-1108: 1.5e4–1.7e5 variants/s there).

## Development

- **Works and why:** the estimate's direction holds — the hours are builds, and no stage of a window is worth more work. What moves it several-fold is not building: 70 % of a build is value-independent, most of the 398 are not builds, and the grid already shares what the builds repeat.
- **Next:** step 0 (three parallel counts, no code) → land (a) and (b) → one screen pass for everything with a pre-written pick rule → batched tail → decide G by the overlap count.
- **Outsiders kept alive:** E alone (no engine code, tables for every value, 2.3–2.9× if rows overlap); F (native columns on demand); a resident lane process for the 6–9 s answer floor; more cores; the faithful first-protocol re-run; the long side.
