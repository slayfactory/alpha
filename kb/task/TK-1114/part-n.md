# TK-1114 part N — repairs of the signal null (F1–F4 of the turbo-critic record)

Row: n/a — a tool, no trading claim. Owner words (15.12.2026): «а можно сделать ультра турбо движок в который если докидывать тоже будет турбо?» · «турбо критика ебанми и пусть он скажет делай». Record: `docs/research/reviews/tk1112-turbo-critic-next-2026-12-15.md` (copied unchanged, commit `18afb62e0`). Card: `kb/task/TK-1114.md`. Labels: измерено unless marked.

Files: `src/breakout/xgrid/signull.rs` (the null), `signull_tests.rs`, `mask/tests.rs` (e2e), `src/breakout/cli.rs` (`--signal-null-sample`, `--signal-null-ident`), `src/breakout/xgrid.rs` (writes `signull-ident.csv`), `tools/p42/tk1112/signull_reference.py` (independent generator, rewritten for the shared numbers), `tools/p42/tk1114/` (`signull_n_check.sh`, `walls_pair.sh`, `pools_check.sh`, `pools_vs_engine.py`). `kernel.rs`, `blk.rs`, `eval.rs`, `walk.rs` not touched; a run without the null is master's path (top.csv and dump digests equal, below).

## What changed (algorithm)

1. **Numbers.** `number(base, row)` = the row-th splitmix64 output of a stream that starts at `base = draw_seed(seed, draw, window)` (one extra mix). A draw takes per (window × month stratum) the `need` items with the smallest `(number, id)` (`select_nth_unstable`); the numbers of one (draw, window) are computed once and read by every cell. A rule action is keyed `Act::Rule{rule, donor, list, shape}`; `shape` = the first cell with the same exit config but the rule, so cells that differ in portfolio keys only share pools and drawn columns. Nested pools (a smaller `need` or a pool that is a subset) therefore nest in their draws.
2. **Blocks.** `plan_blocks` splits the actions into memory-bounded blocks (`--signal-null-mem-mb`); pools are built per block (parallel over actions), draws in chunks, the drawn columns in parallel over draws. The result does not depend on the blocks or on the threads (tests `the_signal_null_does_not_depend_on_the_blocks`, `numbers_lookup_equals_stream_draw`).
3. **Labels (F1).** `CellRes::label()` = `ok` / `short N` (the sum of `need − taken` over strata) / `degenerate` (in every stratum the draw takes none or the whole pool) / `short N, degenerate`; run status `done, k of n cells short, j degenerate`; text `[label]` beside p; JSON `label`, `action_key`, `cells_short`, `cells_degenerate`; the best-of line prints the short and degenerate counts.
4. **Sample (F3).** `--signal-null-sample K` (default 0 = the top-K path of part D): `strata_of` makes the strata (rule column × entry mask) of the population of cells with an action, `allocate` splits K by largest remainder, `floyd` draws without replacement by the seed and the sweep alone; the score is never read before the sample is fixed (test `a_blind_sample_depends_on_the_seed_and_the_sweep_alone`). The real best of the sample is read against the draws' best of the same sample.
5. **Identity (F4).** `--signal-null-ident` writes `signull-ident.csv` (`key, window, kind (need | pool), sym, level, sig_ms`): the rows of `need` and of the pool of every action, row by row (test `the_identity_of_the_pools_is_written_row_by_row`).

## Proof (измерено)

- Tests: `CHECK_HOST=srv bash tools/vps-check.sh "$PWD" test xgrid` → 150 passed, 0 failed, 2 ignored; new unit tests for: seeds and numbers, labels (one per label), degenerate, stat → label, shared numbers of nested pools, best-of-8 shared against independent (0.4–0.7 against > 0.95), allocation, Floyd, blocks, numbers lookup; e2e: blocks, shapes shared, blind sample (rule cells and filter cells), panel = smallest numbers of every stratum, identity rows. clippy `-D warnings --all-targets`: clean. fmt: clean.
- Python reference (`signull_reference.py`, a sort-based implementation written from the stored panel, not from the Rust code): rule cells that change part of the signals K = 8: 2 000 (draw, key, window) subsets 0 differences, 12 000 shared-number checks; K = 32: 8 000 subsets 0 differences, 211 200 checks; mask K = 8: 250 subsets 0 differences; all-timer K = 8 (draw = the whole pool): 0 differences. Negative control (`--negative`, a wrong seed or an unshared number): 1 984 / 7 936 / 250 differences found; for the all-timer run NOT FOUND, as it must be (no freedom in the draw).
- Real windows (y08 m03 wa n1 fwd, 5 184 exit configs, 400 draws, `n1-summary.txt`, `walls.tsv`): top.csv md5 and sorted-dump digest equal with the null off and on and equal to the old binary: rule rows `a7dcee54…` / `1e060c44…`, mask `5b5384f2…` / `b212b68a…`, sample `01c17c10…` / `180fba6e…`.

| run (5 windows, 400 draws) | cells | new status | best-of p new | best-of p old (part D) |
|---|---|---|---|---|
| rule, part of the signals | 1 | done, 0 of 1 short, 0 degenerate | per-cell p as old | per-cell as new |
| rule, part of the signals | 8 | done, 0 of 8 short, 0 degenerate | 0.5486 | 0.985 |
| rule, part of the signals | 32 | done, 0 of 32 short, 0 degenerate | 0.8703 | 1.0000 |
| all-timer rules | 8 | 8 of 8 degenerate | 1.0000 [degenerate] | «done» |
| filter (`from=`) | 8 | done, 0 of 8 short, 0 degenerate | 0.187 | 0.1796 |
| blind sample | 8 | done, 0 of 8 short, 2 degenerate | 0.995 | n/a |
| blind sample | 32 | done, 0 of 32 short, 2 degenerate | 0.9975 (seed 2: 0.9277) | n/a |
| blind sample | 256 | done, 0 of 256 short, 12 degenerate | 0.5511 | n/a |

The filter row moves 0.1796 → 0.187 because the numbers are not the same draws as before (the per-cell p values 0.142–0.170): the generator changed, the object did not.

## F4 — the pools against the engine (измерено, `pools_check.sh`, srv, binary `/data/tk1114/alpha-xgrid-n3`)

Rule half (`rule-report-summary.tsv`, `rule-report-cells.tsv`, `map.tsv`): the 14 rule cells of the TK-1108 rule parity (`x_cells_rule_grid.txt`, entry `x_e25_cn`) on the 16 windows of run7; the grid ran with `--signal-null-ident`; the engine ran once per window (`breakout tick`, `P42_XTABLE`, `P42_XE` the rule columns; cells: the twin `rl_none`, the 14 rule cells, 6 donor timers) and wrote the per-trade files. A trade is keyed (sym, level, sig_ms). CHANGED = the same key in both runs with another exit_ms, takes or net; LABEL-ONLY = the same exit_ms, takes and net with another `kind`.

| quantity | value |
|---|---|
| cell-windows | 224 |
| grid `need ∩ twin trades` = engine CHANGED | 224 of 224 equal (3 356 = 3 356) |
| donor `pool ∩ twin trades` = donor CHANGED | 224 of 224 equal (3 878 = 3 878) |
| LABEL-ONLY trades (`rt` → `tx`, equal money) | 9 (not counted as changed) |
| only in the run with the rule / only in the twin | 0 / 0 |
| `need` signals the twin never trades | 3 774 of 7 130 (53 %) |
| listed cell-windows | 0 |

The first reading of this comparison counted the 9 label-only trades as changed and listed 21 cell-windows (215 and 212 of 224); in each the engine had one extra «changed» trade whose only difference was `kind` rt → tx with the same exit_ms, takes, gross, fees and net, in SKYAIUSDT (m05, m06), PEOPLEUSDT (wa, wb), RVVUSDT (y10, y11), NAORISUSDT (m04). The money outcome of a signal is what `Wo` holds (exit_all, net, stop, unres), so those are not changed signals; the table keeps them in its own column so the difference stays visible.

Labels on the same cells (`label` column): `ok` 6, `short 27 / 41 / 57 / 60 / 75 / 79` 6 (bc5m, bc30m, bc1h, btc_bounce, absorb_a2, dies), `short 2, degenerate` 1 (`timer_sig_60s`), `degenerate` 1 (`timer_ent_60s`). The pool of a `short` cell is smaller than `need` in a month stratum; its draw is smaller than the real action, and the p is labelled so.

Mask half (`mask-report-cells.tsv`): the four `from=` filter entries of the part B proof (`dyh1 dyh0 dzl1 dzl0`, atr and flow filters, `fu` 1 and 0) on y08 m03 wa n1 fwd; the engine ran the unfiltered config `a` and each filtered config as its own table build (`--ftab` csv of the window from the part B proof: `/data/tk1112/vf/<w>/ftab/ftab-<w>.csv`; the engine's cross-reference writer refuses a cell that leaves the table's entry config, so one build per config). Result: `need` (rows the filter drops, 366 over the 20 entry-windows) ∩ the unfiltered run's trades = the engine's trades only in the unfiltered run: **20 of 20 equal** (242 = 242); need never traded by the unfiltered run 124; changed 0; trades only in the filtered run 5 (dyh0: m03 1, wa 2, y08 1; dzl0: wa 1 — the position freed by a dropped signal is taken by a later one; counted, listed in the cells table, not folded into a total).

## Wall (измерено, srv shared, load 6–9; `walls.tsv`, `pair-wp.tsv`, `pair-wp2.tsv`, `walls_pair.sh`)

| | old (part D) | new (this part) |
|---|---|---|
| null instructions, one thread, 32 cells (G) | 9.50 | 9.9 (+4 %) |
| null wall, 8 threads, 32 cells, alternating runs (s) | 1.31 / 1.83 / 1.36 (wp), 2.37 / 1.81 / 1.92 / 1.94 (wp2) | 1.24 / 1.54 / 1.10 (n2), 2.09 / 1.61 / 1.62 / 1.99 (n3) |
| null wall, one thread (s) | 3.96–4.14 | 3.63–4.60 |
| 8 threads split (s), new | | drawn columns 0.22–0.37, pools 0.08–0.11, twin 0.015, verify 0.07–0.14, walks 1.03–1.44 |

The target ≤ 1.3 s for 32 cells is met in quiet moments only (1.10–1.27 s); 2.1 s at the worst, below 2× the base of 1.3 s. The cost that remains is the evaluator's walks (the same walks with or without the shared numbers); no part of this file touches them.

## Reproduce

- Tests: `CHECK_HOST=srv bash tools/vps-check.sh "$PWD" test xgrid`.
- Check run (srv, binary built by `tools/vps-check.sh … binrel`, `BIN_OUT`, `ALPHA_COMMIT`): `STEPS="rp ro mask ref sample walls" bash tools/p42/tk1114/signull_n_check.sh <new bin> <old bin> <out>`; paired walls: `tools/p42/tk1114/walls_pair.sh`.
- F4: `systemd-run --unit=tk1114-f4 --collect -p MemoryMax=40G -p Nice=10 bash tools/p42/tk1114/pools_check.sh <bin> <out dir>` (STEPS `rule rulecmp mask maskcmp`); one engine run at a time, the engine lock is taken for each run; `pools_vs_engine.py prep | rule | mask` does the comparison.
- Artifacts on srv: `/data/tk1114/n1`, `/data/tk1114/wp`, `/data/tk1114/wp2`, `/data/tk1114/f4`; binaries `/data/tk1114/alpha-xgrid-n1|n2|n3` (n3 = the code of the commit), the old part-D binary `/data/tk1112/alpha-xgrid-sn4`.

## Deviations from the record

- Two new options (`--signal-null-sample`, `--signal-null-ident`) instead of one: the identity file is needed by F4 and costs memory, so it is off by default.
- F4 «in one engine run» holds for the rule half (one `breakout tick` call per window with the twin, the 14 cells and the donors). The mask half is one engine build per filtered config (5 configs × 5 windows) because the engine's cross-reference writer refuses a cell that leaves the table's entry config.
- F4 compares sets of signals (`need` and `pool` against the engine's changed trades), not the money of the changed trades.
