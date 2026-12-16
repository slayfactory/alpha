# TK-1116 · plan: a several-fold faster re-run of everything П-42 tried (16.12.2026; v4 numbers 17.12.2026: the 398 counted by build key)

Owner words: «понял тогда вруби супер критика пусть сформирует план для этого для охуитительного ускорения» · «Мы все делаем чтобы ускориться кратно в наш ботлнек?» · «скорость аксиома» · «не только одного а все сразу если. возьми 5 минут посмотри че куда уходит».

Type: a plan; nothing was run. v4 adds one count over the records (`tools/p42/tk1116/count_build_keys.py`, no engine run). Every number is taken from a committed card, log or protocol text named beside it. Labels: «измерено» = a printed wall or count; «модель» = arithmetic over measured inputs; «догадка» = no measured input; «не посчитано». Metrics: n/a — tool time, no trading result. Base: the estimate `rerun-everything-v2-2026-12-16.md` **v4: 13.34 h central, the 398 first-generation variants counted by build key** (the v3 upper case was 26.10 h, the base this plan was first written on; every number below is recomputed on 13.34 h). Critic record: `docs/research/reviews/tk1116-turbo-critic-speed-plan-2026-12-16.md`.

## 0. Where the 13.3 h go (the whole re-run, summed over the 133 charged items; v3: 26.1 h)

Model output `rerun-v2-model-output.txt` (reading C, pooled, stage «now + tail», central) × the measured stage split of one build (`rehearsal-rows89-2026-12-16.tsv`: batches 132.8 s + native columns 39.7 s, mean of 3) × the measured phase split of a window (branch `t3/tk1115-engine-window-profile`, `windows-report.md`, 4 windows, mean share of the wall: load 29 %, phase 1 26 %, phase 2 40 %, exit 6 %). All rows «модель» (measured shares × counts read from records).

| stage | hours | share | depends on the tried value? |
|---|---|---|---|
| engine builds, 184 × 158 s (76 key values + 108 first-generation builds: 105 distinct build keys + 3 base builds) | **8.08** | **60.6 %** | |
| · minute-bar load, one process a window | 1.80 | 13.5 % | no: the same bars 184 × 16 times |
| · phase 1, signals | 1.60 | 12.0 % | partly: about half is per-coin series and tick decode (perf: 12.4 % + ≈ 6 % of all samples) |
| · phase 2, lot tables | 2.47 | 18.5 % | yes, per signal row |
| · process exit (teardown, 1 thread) | 0.36 | 2.7 % | no |
| · native columns (three families) | 1.86 | 13.9 % | per signal row; whether the answer reads them: не проверено |
| `breakout grid` items TK-790 / TK-792 (conditional) | 1.59 | 11.9 % | 480 level sets |
| 2 base sets | 0.09 | 0.7 % | |
| xgrid evaluation (sweeps, nulls, lane calls) | 1.36 | 10.2 % | |
| list builds, 51 lists × 85 s | 1.18 | 8.8 % | |
| call overhead | 0.49 | 3.7 % | |
| feature producer | 0.55 | 4.1 % | |
| **total** | **13.34** | 100 % | |

By row of the lane table: 8* (the 3 first-generation grids) 5.51 h (v3: 18.27) · 8 (key values) 5.08 · 9 (lists) 1.29 · 7 0.43 · shared 0.35 · 1 0.25 · 5 0.17 · 3 0.14 · 4 0.10 · 2 + 6 0.03. The stage split of the build row applies the shares of the v3 table (load 22.2 %, phase 1 19.7 %, phase 2 30.6 %, exit 4.5 %, native 23.0 % of a build) to 184 builds.

Three readings of the table that the estimate did not state:

1. **70 % of a build does not depend on the value.** One value costs 172.8 s, an extra value inside one pass ≈ 51 s (измерено once: 3 values in 273.9 s). So ≈ 122 s of every build — bar load, per-coin series, process start and exit, the fixed part of the columns — is paid again 184 times: ≈ 6.2 h of the 8.1 h (v3: 474 times, 14.6 h of 20.8 h).
2. **The box is 42 % idle during the builds.** A key-value build runs ONE window at a time (`build_set.sh`: `WIN_PAR` default 4 in list mode, **1 otherwise**) at 3.7–5.6 busy cores of 8 (измерено, 4 windows). The list lane already runs 4 windows at once.
3. **The count 398 was not a count of engine builds (counted in v4).** 17.48 h of the 26.1 h (67 %) were the three first-generation grids charged as «every variant a phase-1 key» (upper case). Read by key: 105 distinct build keys + 3 base builds = 108 builds, 4.74 h (section 2, lever A); the 26.1 h is 13.3 h.

## 1. The order of steps and the target

| step | what | code | total after it (central) | label |
|---|---|---|---|---|
| start | landed estimate v4 (the v3 upper case was 26.1 h) | — | 13.3 h | модель |
| 0 | count the 398 by key (A, **done: 26.1 → 13.3 h**) + `WIN_PAR=4` on the 184 builds (B) | none | **≈ 10.6 h** (1.25× on 13.3 h; 2.5× on the v3 26.1 h) | модель |
| 1 | grid screen, **every level set of every item in ONE grid pass a window** (C, in flight) + tables only for the picks, batched (D, in flight) | landing the two branches + one driver | **≈ 6.8–7.1 h** (1.9×; 3.8× on the v3 26.1 h); the build share 8.08 → ≈ 1.5–1.85 h (4.4–5.4×; the 30 kept builds are 1.17 h of it) | догадка (two walls on different binaries) |
| 2 | the tail that is left: lane calls in batches of 20, the 51 lists as one union list on the warm row cache | scripts | **≈ 4.5 h** (3.0×; 5.8× on the v3 26.1 h; range 3.5–6 h) | модель: step 1 minus the lane calls ÷ 7 (8.4 s → 1.2 s a call in a batch of 20) and the lists −75 % |
| 3 | only if tables are needed for EVERY value: one resident pass with rows shared between values (E → G) | days | builds of all 184 values ≈ 0.4 h if rows overlap, 3.8 h if they do not | модель; the overlap не посчитано |

**Target: ≈ 4.5 h for the whole re-run (13.3 → 3.5–6 h), 3.0× on v4 (5.8× on the v3 26.1 h); the bottleneck itself (184 builds, 8.1 h) 4.4–5.4× with tables for the picks and the 30 kept builds, 4.0–4.9× as summaries only. 10× on the whole needs ≤ 1.3 h, below the 5.3 h that no build touches: out of reach by the engine; 100× is not reachable on 8 cores (section 4).**

Parallel on srv, gates:
- Step 0, three things at once: (0a) **done in v4 (reader, no machine)**: the 398 variants by key, `count_build_keys.py` → `build-keys-398.tsv`: 105 distinct build keys (78 phase-1 values, 20 of them level-set lines; 27 table rebuilds on exit keys xgrid does not have), 78 sweeps, 24 feature cells; not read: the long side, keys the grid bails on. (0b) **srv, phase 1 only, shared lock mode**: `dump_lists.sh` for L-70's 44 values on 2 windows → unique rows ÷ rows (the overlap that decides E and the disk of G). (0c) **srv, exclusive, after 0b**: one key-value set at `WIN_PAR=1` and `WIN_PAR=4` in phase-1 mode: md5 of the 6 files a window equal + the two walls. Gate of step 0: 0c equal 16 of 16.
- Step 1: gate (a) on its branch (`--dump` byte-equal to `breakout tick`) must cover **one level set of every key family present in the pass** (tf, k, d, n_bounce, tau, fresh-level keys, `nc24`, `--ftab`), not one set in all, plus 2 negative controls (a changed key must change the dump). Then ONE variants file with all level-set lines (76 + the 78 phase-1 values of the first-generation grids, 20 of them level-set lines + the 480 of TK-790 / TK-792), e / e2 / natr_min / t1h / t24 as cell axes. The pick rule for tables is written BEFORE the screen is read (section 3, lever C).
- Step 2 runs beside step 1's table builds (different work: Python lane, no engine windows).
- Timing pairs stay exclusive; everything else may share the lock. `WIN_PAR` and «two runs share srv» use the same idle cores: count one of them, never both.

## 2. The levers, ranked by hours removed from the 8.1 h of builds in the 13.3 h (v4; each applied alone)

| # | lever | mechanism | removes (alone) | factor on its share | label | cost | risk | what proves equality |
|---|---|---|---|---|---|---|---|---|
| C | **grid screen, all level sets in one pass** (in flight (a)) | `breakout grid` computes levels and candidate minutes once per level set and each signal's outcome once (a real `run_tick` on one signal); a cell is a filter + a portfolio pass | **5.6–6.0 h** (8.08 → 2.10–2.44 h with 10 picks, the 27 B2 rebuilds and 3 base builds kept) | 3.3–3.8× (4.0–4.9× on summaries only: 154 values × 8–16 s + the 30 kept builds) | догадка: 0.5 s (November binary, 384 sets in one process) vs 10 s a level set a window | in flight + a driver | output is a cell summary; picks by sum lose steady variants; bails on reentry / zn / sre / pr / pw / keep_orders | `--dump` → `trades.csv` byte-equal, per key family |
| D | **batched values** (in flight (b)) | several values in one engine pass a window share load, series, decode | **≈ 5.0 h** if every item is batched (184 × 51 s + 15 × 107 s = 3.05 h) | 2.2× at 3 values, 3.2× at 44, limit 3.4× | модель, one measured 3-value batch | in flight + the many-config consumer | memory at 44 + values не посчитано (3 values: union 5 324 rows) | split tables md5-equal to single-value builds |
| E | **rows shared between values** (the list row cache on the key-value path) | a new value changes the list, not every row: phase 1 only → list → `SIGLIST=` on the warm cache | **≈ 4.2–5.0 h** at 89 % row hits (a value ≈ 60–75 s) | 2.3–2.9× on level keys, 1× on entry-fill keys | модель on one measured changed list (89 % hits, 45.7 s vs 92.3 s cold); the overlap between values **не посчитано** | none for the first try (`dump_lists.sh` + the list lane exist) | the row key must hold every key that changes a row (`d` changed the table with the same rows) | `P42_ROWCACHE_VERIFY=1`: every hit recomputed |
| A | **count the 398 by key** (**done, v4**) | most of them are exit / portfolio / feature variants = an xgrid sweep or a mask over ONE table, not a build | **12.8 h** (26.1 → 13.3 h): 398 → 105 distinct build keys + 3 base builds, of them 78 phase-1 values (20 level-set lines) and 27 table rebuilds | 3.7× on row 8* (EW 17.5 → 4.7 h) | **count** read from the variant lists (L-129 `axes.py` + report tables; TK-493 `tk599-grids.json`), hours модель | a reader, no machine | exit keys outside xgrid (`ls sn sg sb sr sd tt tb rs tj natr_exit_p`) are builds (27); L-130 pooled with L-129; the long side | n/a (a count) |
| B | **`WIN_PAR=4` on key-value builds** | the flag exists; builds use 4.6 of 8 cores | **≈ 2.7 h** (8.08 → 5.39 h) | 1.5× (CPU bound ≤ 1.8×: 757 CPU-s ÷ 8 cores) | модель: same windows on the list lane 181.1 → 117.2 s | none | 20.3 GB peak (измерено); the signal cache written by 4 windows at once | md5 of the set, 16 of 16, as the list lane did |
| F | native columns only when the answer reads them | 39.7 s of 172.8 s a build | ≤ 1.9 h | ≤ 1.3× | догадка | one lane call on a set without them | the base line's own feature filter may need them | lane answer byte-equal with and without |
| G | **all at once: one resident pass a window** (C + D + E in one process) | load once; per level set one candidates pass; per UNIQUE signal row one table row; a value = an index list over the union | ceiling design, section 3 | builds ≈ 2–19× by overlap (8.08 → 0.4–3.8 h) | модель | days of engine code | disk and memory, section 3 | per-value tables md5-equal to single builds on a sample |

The removals do not add: C, D, E and G attack the same 8.1 h. Chain in section 1.

**Lever A, the count (done in v4; `tools/p42/tk1116/count_build_keys.py` → `build-keys-398.tsv` / `.json` / `-summary.txt`):**
- The class of a key is read from code, not from a title: **X** (an xgrid sweep or a mask over one table) = the fields `check_supported` copies from the table's base in `src/breakout/xgrid/spec.rs` (stop `s`, ladder `n_tp t_low t_high q tpg tpk`, `be bm tr a rr rf rk w2`, portfolio `c m mm s_glob w ww p busy reentry`, `fu`; the script checks its sets against the source); **F** = a feature filter (`fa fo fv`, a mask over the signal table, no engine build); **B2** = an exit key outside that set (`ls sn sg sb sr sd tt tb rs tj natr_exit_p`): a table rebuild on the same signals; **B1** = a signal key: level-set line (engine block `levels`: `tf k d n_bounce tau l_days`), entry / pool cell key (`e e2 natr_min t1h t24`, the cell axes of `breakout grid`), other signal key (`natr_p color f r ban`); **V** = `track` (byte-equal to the base, report «Ось слежение D»).
- L-129 (97 configurations = 70 stage-1 values from `tools/p42/axes.py` + 26 edge extensions read off the report's two axis tables + the base): X 42, V 2, B2 2, B1 50 (level-set lines 20, cell keys 20, other signal keys 10) → 52 distinct build keys.
- TK-493 (record: `m` = 108 / 118 trials = two passes of 54 / 59 cells; pass 2 repeats pass 1, no step accepted: «Конфигурация после прохода 1: база», the joint grid not built, forward folds slice the same runs): 113 distinct cells = X 36, F 24, B2 25, B1 28 (all cell keys: **no level-set line**) → 53 distinct build keys.
- L-130 (55 in the estimate): not reproducible from its record; its step A is the 97-configuration grid again on 566 coins (protocol 13.1, report v2 line 23) → pooled with L-129: 0 new builds on today's base (unpooled: 29).
- **398 → 105 distinct build keys + 3 base builds = 108 builds** (L-129 52 + 1, TK-493 53 + 2); the other cells cost one lane call (97 / 55 / 113 calls) and TK-493's feature passes (8 families). The model before the count (≈ 141 phase-1, ≈ 52 level-set lines, −10.7 h) is replaced: 78 phase-1 + 27 rebuilds, 20 level-set lines, **−12.8 h**.
- Not counted: L-129's joint cells and candidates (≤ 13 builds, all with level-set keys), L-130's step B and re-entry variants, the 20 trials of TK-493 that its record does not explain (246 − 226); B2 rebuilds are charged as full builds. If `e e2 natr_min t1h t24` ride as masks of one superset table (xgrid `en`), builds fall to 57: a lever, not the reading.

## 3. «Все сразу»: one shared pass for every value and every hypothesis

**What is shared and what is per value (per window):**

| part | today (a build a value) | all at once |
|---|---|---|
| minute bars, graph, process start / exit | 184 × | once a window |
| per-coin series (natr, bars, volume), tick decode of a coin-day | 184 × | once a coin-day |
| levels + candidate minutes | once a value | once a LEVEL SET (tf, k, d, n_bounce, tau, fresh-level keys); pool thresholds, zone e, e2 and the window are filters over it |
| outcome / table row of a signal | once a value a signal | once a UNIQUE signal row (coin, tick, level, zone, entry line) |
| portfolio, exits, nulls, features | per answer | per answer (xgrid: already 8.4e7 variants/s where portfolio keys do not bind) |

`breakout grid` already is this pass for summaries (its header: one wide candidates job a level set, one `run_tick` a signal, cells without allocation); the row cache already is the «once a unique row» half for tables across processes (измерено: 89 % hits on a changed list, every verified hit equal). Lever G joins them in one process.

**Cost model of G:** 16 windows × ≈ 3 s load + level sets × 16 × ≈ 0.5 s + unique rows × 0.24 CPU-s ÷ 6.6 cores (0.24 = (606 − 149) CPU-s ÷ 1 914 cold rows, измерено on the list lane). For ≈ 96 level sets (76 + L-129's 20): 0.2 h + rows. Rows: 10 base sets' worth (19 440 unique rows) → + 0.2 h; no overlap at all (184 × 1 900 = 349 600 rows) → + 3.5 h. **The overlap is the number that decides; it is not counted** (step 0b counts it in minutes).

**Limits on srv (62 GB RAM, `/data` 14 GB free):**
- Disk: a row record is ≈ 0.87 MB a signal row (1.7 GB for the 1 944 rows of u16, измерено); 14 GB holds ≈ 16 000 unique rows ≈ 8 sets. Tables for all 184 values without overlap would be ≈ 300 GB (модель). So **tables for every value cannot exist at the same time on this box**: the pass must be window-major and consume-then-drop (a window's union table → every value's answer for that window → delete), or keep summaries for all and tables for the picks (step 1). `/data` is also under the 15 GB floor of the shared lock mode now. The cube `/data/tk1116/cube/u16` is 11.46 GB and rebuildable by one command (card TK-1116): removing it is the coordinator's call, not taken here.
- Memory: 4 windows at once peaked at 20.3 GB (измерено); a union table in tmpfs counts against the same 40 G unit. A grid pass with 600 level sets in memory: не посчитано (TK-790 held 384 sets × 19 200 cells on the November binary).
- The lane reads a whole 16-window set today; a window-major answer needs the lane to add per-window results (N and sums add; the nulls are per window) — code, part of G.

**Rank against the per-build levers:** «all at once» is not a rival of C / D / E — it is their common end. The cheap 80 % of it is step 1 (one grid pass for all level sets: summaries for everything, tables for the picks); the full form (tables for every value) is step 3 and is worth its days only if the screen's summaries prove not enough.

**Lever C attacked:**
- Does it hit the 73 % (builds + the grid items in the 13.3 h)? Yes: it replaces the build itself, and TK-790 / TK-792's 480 level sets ride in the same pass.
- Can it change results? Not the numbers of a cell (byte gate). It changes **which results exist**: a variant that is not picked has a summary (N, sum, peak / trough / drawdown by segment) and no table, so no nulls and no exit sweep for it. «Top 5–10 by sum» is our rule, not the owner's, and selects on outcome. Fix: the pick rule is written before the screen is read and takes, per item: the base value, the best by sum, the steadiest by drawdown and by worst segment, and the value the old record itself named; an old «no» that the screen turns into a «yes» is always picked.
- The 0.5 s a level set a window was measured with 384 sets in one process on the November binary. At 2–4 values an item the fixed load dominates and the factor falls to ≈ 5×; hence ONE pass for all items, not a pass an item. Today's wall on the branch: use the gate's own timing, not the November one.
- Items with reentry / zn / sre / pr / pw / keep_orders stay on builds (the first-generation grids change none of them as a key, read in v4; the 76 key-value items: не посчитано); those go through D + B.

**Levers D / E attacked:** D's 2.2× is one batch of 3 fresh values with windows one after another; with `WIN_PAR=4` both draw on the same idle cores, so D × B is less than 3.3×. E gives nothing for entry-fill keys (every row changes) and its 89 % is a synthetic changed list, not two values of one key. Neither changes results: both are gated by md5 against single builds.

## 4. The ceiling and what limits it

- **Amdahl on the whole re-run:** with every build at zero the other steps stay: 3.58 h (xgrid 1.36, lists 1.18, calls 0.49, features 0.55) + the grid items 1.59 h + the base sets 0.09 h → 5.26 h, **2.5×** on 13.3 h. Past that only step 2 helps (lane calls batched: 8.4 s single against 1.2 s an idea in a batch of 20, измерено; lists on the warm cache) → ≈ 2.8 h (4.8×); with the grid items deduplicated into the same pass ≈ 2 h (≈ 6.5×, догадка). **10× (1.3 h) is below even that: out of reach.**
- **100× (8 min on 13.3 h) is not reachable on 8 cores:** ≈ 580 level sets (96 + the 480 of TK-790 / TK-792) × 16 windows × 0.5 s = 1.3 h of candidates passes alone (модель on the November wall), and every unique row is 0.24 CPU-s of tick walk. Cell axes (e, e2, pool thresholds) are nearly free (19 200 cells inside the 0.5 s); level-set lines are not.
- **The physical bound is CPU-seconds of tick walk on 8 cores**, not I/O and not one stage: two caches that cut a stage's CPU moved the wall by 0 s. More cores scale the rest linearly — money, the owner's decision, not proposed here.

## 5. What NOT to do

- A faster single window: minute-bar cache, plain tick cache, restricted `--symbols`, the phase-2 tail on the list lane — measured, 0 s on the wall.
- Tables for all 184 values on disk at once: ≈ 300 GB against 14 GB free.
- A grid pass per item: the fixed load eats the factor at 2–4 values.
- «Two runs share srv» counted on top of `WIN_PAR=4` or batching: the same idle cores (and `/data` is under the floor).
- Picks by sum only, or a pick rule written after reading the screen.
- A screen gate on one level set: one set per key family.
- Reading the 26.1 h as the size of the job: 67 % of it rested on a count nobody had read (counted in v4: 13.3 h).
- Engine code for G before 0b: without the row overlap its gain is between 19× and 2×.

## Weak points

- The stage split of the 8.1 h applies shares of 3 builds and 4 windows to 184 builds; the profile windows are 4.8–10.3 s a window and the batch windows 8.3 s — the same engine, not the same run.
- Lever A is a count over the variant lists (v4), but: L-130 is pooled with L-129 (its 55 does not reproduce); the class of a key follows `check_supported` of today's xgrid, B2 rebuilds are charged as full builds (up to a quarter of a build less if the signal list is reused); `e2` is counted as a cell key; the joint cells, candidates and step-B variants are not in the 398.
- Every factor of C rests on a November wall; the in-flight branch's own timing replaces it when its gate is done.
- The whole plan re-runs old axes on today's base and windows; the old items ran on their own (minute bars, 227–566 coins, long and short). That is ours, not the owner's words; a faithful re-run of the first protocol is a different job and is not priced here.
- Step 2's 4 h assumes the lane-call batch rate of row 1 holds for exit and portfolio sweeps where portfolio keys bind (TK-1108: 1.5e4–1.7e5 variants/s there).

## Development

- **Works and why:** the estimate's direction holds — the hours are still the builds (8.1 of 13.3 h), and no stage of a window is worth more work. What moves them is not building: 70 % of a build is value-independent, 290 of the 398 were not builds (counted: 108 are), and the grid already shares what the builds repeat. The count also shrank the job itself, 26.1 → 13.3 h, and with it the ceiling: 10× is out of reach.
- **Next:** step 0 (0a done in v4; 0b and 0c on srv) → land (a) and (b) → one screen pass for everything with a pre-written pick rule → batched tail → decide G by the overlap count.
- **Outsiders kept alive:** E alone (no engine code, tables for every value, 2.3–2.9× if rows overlap); F (native columns on demand); a resident lane process for the 6–9 s answer floor; more cores; the faithful first-protocol re-run; the long side.
