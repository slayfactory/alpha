# TK-1116 · `breakout grid` as a screen on the K0N + e base (16.12.2026)

Owner words: «Мы все делаем чтобы ускориться кратно в наш ботлнек?» · «Ок через 50 минут жду во что упирается перепрогон всего».

Thesis: `breakout grid` can screen level / entry values on the K0N + e base with cell summaries equal to the engine's, so the 79 per-value engine builds of the re-run shrink to a screen plus a few table builds.
Labels: «измерено» = a count or a byte comparison in a committed log; «модель» = arithmetic over measured numbers; «догадка» = a reason not tested. Trading numbers: none read or claimed (the gate compares the instrument with the engine, cell by cell).

## 1. What `grid` lacked for K0N + e (read from `src/breakout/grid.rs` @ master 349505701, the engine path `tick_cli/compute.rs`, `tick/sigs.rs`, `tick/run.rs`)

K0N + e = the lane base line `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1` (`tools/p42/tk1115/sets/u16.base.txt` + the night skip). Every cell key but `e` already sits on the grid's axes (e2 0.05, natr_min 0.4, t1h 0.6, t24 20, fw 30, fx 240; `s = 2.5` is an exit key). What was missing:

| # | gap | what the engine does | what `grid` did |
|---|---|---|---|
| 1 | feature filter `fa / fo / fv / fu` and `--ftab` | `skip_set` over the signals of phase 1; `fu = 1`: a dropped candidate stays in the stream, passes the portfolio checks and, if it would have traded, uses up its level (`run_tick_skip`) | the keys were parsed and never read: the night skip was absent |
| 2 | `nc24 = 190000` | `signals_for_coin` drops a candidate whose coin had fewer trades in the 1 440 closed minutes before it; the level state does not depend on it | not applied (`candidates_group` does not read it) |
| 3 | e axis | any `e` | hardcoded `E = 0.05 … 0.3`; K0N + e sits on 0.25, TK-851 needs 0.35 / 0.40 |
| 4 | (found by the gate) one slot per tick shared by the e steps | `TSig::zone` is the step's own zone; the entry rule `ez` and the stuck rule `sk` read it | the step with the larger zone took the slot, with the zone, of the smaller step. The base graph has `ez = 2`: one entry of 144 cells differed (n1, CYBERUSDT: engine entry +4 ms, grid +1 076 ms). Latent since TK-790 (its gate drew 40 cells a set) |
| 5 | (found by the gate) fresh-level keys `fh / fm` | `fh > 0` needs `fw = 0` | the exit lines `<id> <keys> e2=…` carried the graph's `fw = 30` and refused the set |

Not lacking for K0N, still unsupported (the grid bails or ignores, the gate shows no effect on K0N): portfolio keys `reentry / zn / sre / pr / pw`, `keep_orders` (bail); zone by volatility `ev`, line entries `pl = 3`, born levels `swb`, `ap` (ignored by `coin_rows`; `pl`, `swb`, `ap` are not in the K0N line). A level-key value that switches one of them is not screened by this grid.

## 2. What was added (branch `t3/tk1116-grid-screen`)

- `breakout grid --ftab <csv | @hot>`: `FeatTab::parse` / `FeatTab::live_cols` + `skip_set` over the slot signals of each level set; `Ent::drop` per table record; `fu = 0` removes the record from the pass list, `fu = 1` keeps it and `run_pass` spends the level when `Outcome::would` (the two conditions of `run_tick_skip`: exit units exist, entry decision not `Reject`) — no place, no coin, no pause.
- `nc24` as a candidate condition in `coin_rows` (`nc24_count`, the previous day's trades read once a day).
- `breakout grid --e-axis 0.05,0.1,0.15,0.25,0.3` (1–5 ascending values; default the old axis); `axes.json` beside `cells.bin` (e, e2, natr_min, t1h, t24, windows, segments, level ids).
- Slots are shared by the e steps only when the outcome is zone-blind (`ez = 0` and `sk = 0` of every exit line); otherwise by (tick, zone) — correct, up to 5× more outcomes to compute on a base with `ez` (the K0N base has `ez = 2`).
- Exit lines get `fw = 0 fx = 0 ft = 1 fc = 1` (the exit and the portfolio do not read the window).
- Tests (`src/breakout/grid/tests.rs`, 15 pass; `grid-test-4.log`): dropped entry spends the level only when it would trade, takes no place / coin; slot sharing by tick and zone; e axis validation; `cell_keys_on`.
- Tool: `tools/p42/tk1116/grid_gate.py`, `run_grid_gate.sh` (below).

## 3. Gate: grid cells against the engine, 4 windows (y08, n1, wb, fwd), 8 level sets, 768 cells

Binary: master + this branch, plain release built on srv (`grid-binrel-4.log`, md5 `8981d8e207808e300e4b19265e62301d`); the code of the binary is the committed `src/`. Engine lock: exclusive (a shared take was not tried: `engine_lock.py status` showed `/data` free 13.2 GiB under the 15 GiB floor, i.e. a refusal; the runs waited for the other executor's speed jobs, then ran alone; MemoryMax 20G, `systemd-run`, no pkill; units `tk1116-gate-4w2`, `-4w3`). Evidence: `grid-gate-final.log` (gate lines + the grid's own per-set lines), the tool `tools/p42/tk1116/grid_gate.py` + `run_grid_gate.sh`.

**What is compared.** Per window the same 192 cells (24 a level set) go through `breakout grid --ftab @hot --e-axis 0.05,0.1,0.15,0.25,0.3 --dump` and through `breakout tick --ftab @hot` as full K0N variant lines (`... nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1 e=… e2=… natr_min=… t1h=… t24=… fw=… fx=…`). The reference is **the engine's own portfolio run for the variant** (`short-trades.csv`) — the run whose per-signal table the lane builds; it is not an `xtable.bin` replayed by `xgrid`. (a) `short-trades.csv` of the grid dump against the engine's, byte for byte; (b) the cell summary of `cells.bin` (2 entry-day segments a window: N, N target = trades with a take, Σ net, peak, trough, drawdown of the exit-ordered curve, Σ net²) against the same summary recomputed from the engine's trades.

| window | cells | cells with trades | trades | csv byte-equal | segment records with N and N target exact | max abs diff of Σ / peak / trough / dd / Σ net² |
|---|---|---|---|---|---|---|
| y08 (08.2025) | 192 | 192 | 22 072 | 192 / 192 | 384 of 384 | 9.3e-05 |
| n1 (11.2026) | 192 | 174 | 4 239 | 192 / 192 | 384 of 384 | 1.4e-05 |
| wb (08–09.2026) | 192 | 192 | 19 349 | 192 / 192 | 384 of 384 | 4.6e-05 |
| fwd (11–12.2026) | 192 | 185 | 5 528 | 192 / 192 | 384 of 384 | 6.5e-05 |

All 768 cells equal: 51 188 trades, no difference (измерено). A cell with no trade has two header-only files.

**What cannot be bit-equal, and why.** Σ net, peak, trough, drawdown, Σ net²: the engine's csv prints `net` with 6 decimals, the grid sums the unrounded `f64`; the difference is bounded by 5e-7 a trade (Σ net² by 1e-6 × Σ|net|) and the gate's tolerance is exactly that. The trades themselves are compared byte for byte, so the differences are print rounding, not a different trade. Counts (N, N target) are exact.

**Values covered.** Level values: tf 30 → 60 (L1), d 0.8 → 0.5 (L2), k 2 → 3 (L3), n_bounce 3 with lz 0 (L7), the fresh-level pair `fh=4 fm=50` (L6, window variant 0 only: `fh` needs `fw = 0`), the base L0. Entry values: the e axis 0.05 / 0.1 / 0.15 / 0.25 / 0.3 at the base cell of every set, e2 0 / 0.03 / 0.05 / 0.1, the first and the last window variant, and ≈ 14 random cells of all axes a set. Filter paths: `fu=1` (L0–L3, L6, L7), `fu=0` (L4), no engine filter and no `nc24` (L5).

**What the gate found (two defects in `grid`, fixed before the final run; two bad gate sets, not grid):**
1. n1, first run, binary before the zone fix: 144 cells, 135 equal on the first look, one trade differed — `L5_200001`, CYBERUSDT level 18: engine entry 4 ms after the signal at 20 587 941 (take 1), grid 1 076 ms after at 20 577 942 (no take). Cause: slot shared by the e steps carried the zone of the smaller step; `ez = 2` re-reads the zone at the entry price. Fixed (section 2), unit test added.
2. First 4-window run (y08, n1): `L6` (`fh=4 fm=50`) refused by the grid's exit-line parse, which carried the graph's `fw = 30` (`fw > 0` needs `fh = 0`). Fixed in the grid (exit lines `fw = 0 …`); the gate draws only window-variant-0 cells for `fh` sets, since the engine refuses `fh` with `fw > 0` too.
3. Not grid: `pk = 1` is refused on the graph 0221 (`lm = 1` excludes `pk`) by the engine as well, so the L-65 `pk` values cannot be built or screened on this base by either path; the gate's `L7` became `n_bounce = 3`.
4. First tolerance of the gate script was too tight for Σ net² (the csv print): widened to the bound above, then 768 / 768.

**Speed seen in the gate runs (наблюдение, not a timing: correctness runs, one repeat, no paired run; nothing else ran an engine; load average 4–6, its source not examined).** `breakout grid` with 8 level sets, 153 600 cells a window: y08 68.3 s, n1 16.8 s, wb 102.4 s, fwd 19.5 s (window load 2–4 s and the cold tick reads of the first set included). After the first set a K0N level set took 0.9–8.0 s (y08), 0.3–1.0 s (n1), 1.5–13.3 s (wb), 0.2–1.1 s (fwd); the unfiltered L5 (3.5× the slots, no `nc24`) 3.5–22.2 s. The K0N base has `ez = 2`, so a level set computes up to 25 k outcomes on y08 and wb over all 19 200 cells. Against the critic's average base (≈ 10 s a level set a window as an engine build: 158 s / 16; the engine cost of these four windows apart was not measured here: не посчитано): n1 and fwd ≈ 10–50× (0.2–1.1 s), y08 ≈ 1.2–11× (0.9–8.0 s), wb 0.75–6.7× (1.5–13.3 s; the slowest set is slower than the average build) — модель over these logs. **The ≈ 0.5 s of TK-790 holds for the small windows only; the monthly windows take 1–13 s a set because the pass computes every cell.**

## 4. Not checked / limits

- Windows: 4 of 16 gated (y08, n1, wb, fwd); the other 12 (y09 … m06, wa, wc) not run.
- Cells: 192 a window of 19 200 × 8 sets; the cells were drawn (seed 1116) over all axes, not all compared.
- The reference is the engine's portfolio run (`breakout tick` trades), not the lane table `xtable.bin` evaluated by `xgrid`; whether `xgrid` summaries of a lane table equal these cells was not run.
- `--ftab` paths: only `@hot` with `s0004` (no trade-day read). The csv path (`FeatTab::parse`) and the tape columns (`h3`, `h3n`: `live_cols` with `tape = true`) are the engine's own code, called but not exercised here.
- Level keys the grid still ignores or bails on: `ev`, `pl = 3`, `swb`, `ap`; `reentry / zn / sre / pr / pw`, `keep_orders`. None is in the K0N line; a screen value that switches one is not covered.
- e values 0.35 / 0.40 (TK-851) were not run; the axis accepts them (five values at most, ascending); the equality was shown at 0.05, 0.1, 0.15, 0.25, 0.3.
- The screen's output is a cell summary, not the per-signal table: a value that passes the screen still needs its table build (`build_set.sh`) for the lane, nulls and xgrid exits.
- Speed: no timing run (the task forbids it); the walls above are observations.
- The TK-790 / TK-792 grids ran on the graph 0221 (`ez = 2`); the slot fix of the gate (section 3, defect 1) changes their cells by an unmeasured amount: their old cell summaries are not comparable with a screen on this binary until a rerun (verifier caveat, added by TK-1116 `grid-cell-list`).
- The 398 variants of L-129 / L-130 / TK-493 and the key-by-key count of the 79 builds: not read here.

## 5. Development

**What works and why.** `breakout grid` now takes the K0N + e line: the night skip (`fa / fu`), `nc24` and the e axis are in, and 768 of 768 cells on 4 windows equal the engine's trades byte for byte, 51 188 trades, including a fix of a defect the TK-790 gate could not see (the zone slot). So the per-value engine build can be replaced by a screen for any level or entry value that stays inside the supported keys.

**Caveat that changes the decision.** The pass computes all 19 200 cells of a level set; on monthly windows (30 k records, `ez = 2` → slots per tick and zone) that is 1–13 s a set, not 0.5 s. Against the average engine build (≈ 10 s) that is ≈ 10–50× on the small windows and 0.75–11× on the monthly ones as the code stands (модель).

**Next, in order.**
1. A cell list for the pass (`--cells`, the format of `--dump`: the base cell, its e / e2 neighbours): only the outcomes that enter a listed cell are computed; the same gate script checks it. Cost of the screen then follows the cells asked, not 19 200. Not built, not measured.
2. A screen driver: one `breakout grid` call per window with the value lines, `decode_cells` (already in `grid_gate.py`) → a table value × window of the base cell; the top values go to `build_set.sh`.
3. Gate the other 12 windows once (the same script, ≈ 1–2 min a window) before the lane relies on the screen.
4. The L-70 values (44 of the 79 builds): on the K0N + e base (`fw = 30`) the engine refuses `fh` («fw > 0 требует fh = 0»); how the re-run builds them is not read here — the grid screens them only with the window variant 0.

**Outsiders kept alive.** The batch table (lever 2: 51 s an extra value inside a batch) for the values the screen cannot take (keys the grid ignores); the resident engine for the per-window floor.

