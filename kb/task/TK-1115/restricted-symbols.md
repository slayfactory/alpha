# TK-1115 part RS — the restricted universe for the list build (`RESTRICT_SYMS=1`, opt-in, default off)

Owner words: «сперва мы прокачиваем движок сильно» · «нужно не в секундах а в пропускной способности» · «нагружай сервер по максимуму чтобы ускориться».
Type: run (speed + equality; nothing here is a trading reading). Branch `t3/list-build-restricted-symbols`. Binary for every pass: `/data/tk1115/alpha-ls2-plain` md5 `34fa7b07…` (tree of 06749105f = master's batch / xcols / tick code; master HEAD differs only in `xgrid/signull.rs`, `xgrid.rs`, `cli.rs`, which `batch` and `xcols` do not use). Files: `kb/task/TK-1115/restricted-symbols/`.

## Answer (измерено, srv, 16 windows, one command list → tables → native columns → answer, engine lock held, run alone, 3 paired runs a cell)

Thesis «restricting `--symbols` cuts a list build by about 40 %» is **not confirmed on current master**: the −55…−65 % per window of the window profile was the lean bars (`P42_LEAN_BARS`, default on in `batch_bench.sh` since part LS), which already landed. On top of them the restriction gives **cold: −8 % median of 3 pairs (+0.6 % in one of them, and +5.9 % in the one pair without a row cache: 84.4 s master, 89.4 s restricted, `equiv-run.log`) = not distinguishable from noise; warm: ±0 %; a changed list: +36 % (worse, 3 of 3 pairs)**.

| cell | master walls s (median) | restricted walls s (median) | r/m per run, median | lists/hour m → r | CPU s median m → r |
|---|---|---|---|---|---|
| cold row cache | 94.0 88.5 91.7 (**91.7**) | 84.8 89.0 84.7 (**84.8**) | 0.902 1.006 0.924 → **0.924** | 39.3 → 42.5 | 669 → 614 (−8 %) |
| warm, same list | 33.0 46.1 36.2 (**36.2**) | 34.4 36.8 38.7 (**36.8**) | 1.042 0.798 1.069 → 1.042 | 99.4 → 97.8 | 167 → 166 |
| warm, CHANGED list (`lists-mod`: 10 % rows dropped, 10 % levels moved) | 52.9 45.4 42.6 (**45.4**) | 62.7 64.8 58.1 (**62.7**) | 1.185 1.427 1.364 → **1.364** | 79.3 → 57.4 | 242 → 408 (+69 %) |

Every pass: foreign CPU 0.0 s (alone), rc 0, /data free 14 G before and after. Per pair, 9 of 9: **16 of 16 windows equal by coin name, answer md5 equal** (`timing-paired.log`). Warm-cell spread is large (master 33.0–46.1 s at equal CPU of 153–207 s: noise of the tmpfs / page-cache state, not a foreign load), so «±0 %» is the honest reading, not a gain or a loss.

## Why the model (−42 %) was wrong and why the changed list gets slower

1. **The model was built on the pre-lean state.** One-window builds (`quick-window-timing.txt`, y08 and wb, row cache off, 3 reps): lean off 9.1–10.7 s (y08), 9.8–11.8 s (wb) → restricted 2.3–2.7 s / 3.9–4.4 s (the profile's −55…−65 %), but master's own default (lean on) is already 2.8–4.4 s / 5.4–6.6 s, and restricted + lean is 3.2–3.6 s / 4.5–5.6 s. The two levers do the same thing (bars of the list's coins only); lean keeps the coin index, the restriction removes the other coins' empty places (`Sym::bare`) too, which is worth about 0.5 s a window at most (not separable from noise in an unpaired order, see weak points).
2. **A restricted `--symbols` changes the coin index** (the position in the shorter list). The row cache's key holds (a) the stamp of every `.b42` of the job (`bars_stamp(&files)`: names and mtimes of the RESTRICTED list) and (b) `{sg:?}` of the signal, which prints the `sym` index. A changed list brings another coin set, so the stamp and the index of every later coin change and **every row misses**: counters of `mod_r1` row hit 0 of 1 719, ext hit 0 of 1 746 (master `mod_m1`: row hit 1 532, ext hit 1 556); only `cols` (xcols' own key, no universe) still hit 1 237. Same list again (warm) is unaffected: its coin set is the same.
3. So with the row cache the lean bars (full index space) are the right mechanism; a restricted universe would need the stamp over the whole cache directory and the index out of the key (a Rust change on the cache-key path) to stop paying for a changed list, for a gain of 8 % cold. Not done: the payoff does not cover the risk to the key.

## Equality (измерено)

- Tables by coin name: per window `cmp_bynames.py` — `xbatch.json` / `xtable.json` equal but their `syms` list, `xmask.bin`, `xcols.bin`, `xcols.json` md5-equal, `xtable.bin` md5-equal **after** `sym` of every SIG row is rewritten to the position of the same name in the full list (LOT / TICK / FUND sections byte-equal as they are), the restricted `syms` is a subsequence of the full one (same relative order, so every tie between two coins is the same). The files that differ before the remap differ ONLY there (y08: `sym` of 86 / 86 rows, the `syms` list). The pass keeps only these digests (`manifest`), the set is deleted at once (3 GB of tmpfs a pass count against the unit; the first attempt was OOM-killed at 20 G with sets kept).
- The lane's answer (`answer.txt` + `xgrid/signal_null.txt`, the sweep wall and the set name removed): md5 equal in 9 of 9 pairs (cold `df2e394ab86d`, `2d05b768ca01` ×2 by the run's seed state; changed list `f96b5332a8e5`).
- Reference coins: the engine reads BTCUSDT by name in `tick_cli.rs` (the lean keep list) and nowhere else in the batch / tick path; `xcols` reads BTCUSDT's 1-minute closes from the tick roots (`Cache::day("BTCUSDT")`), not from `--symbols`; `f12` (`alpha-feat`, REFS BTCUSDT, ETHUSDT) is another binary. `RESTRICT_EXTRA` (default `BTCUSDT,ETHUSDT`) keeps both in the universe.
- Formal gate `guard.py equiv` (private ledger `/dev/shm/tk1115rs/equiv/reg`, scope `list-restrict-syms`, `equiv-cold1.json`): 96 files (6 × 16 windows; the three index-carrying files of the restricted run in canonical form: `sym` remapped, `syms` block replaced), all md5-equal, **digest `e3a9679be8a904bebb0df7d2e62d7b0f`**. One pass of its own without a row cache (the tmpfs of two kept sets does not leave room for two caches); `new` and `old` are the same binary because the change is in scripts. `xtable.xm` (a derived copy whose header holds the mtime) is not paired.

## Weak points (what was not checked)

- Quick window timings are unpaired and in a fixed order A B C D; D (restricted, lean off) ran faster than B (restricted, lean on) by 0.7 s on y08, which should be equal by construction: an order or page-cache effect, not resolved. They only show the size of the effect; the claims above rest on the 16-window pairs.
- One list (phase 1's own stream, 1 944 rows) and its changed copy; a real new-level list has other coins and more of them. A list of more coins shrinks the restriction's gain further.
- The binary is the part-LS tree, not master HEAD (no Rust file on the path differs). Walls are of a shared VM (foreign CPU 0.0 s in every pass, but the hypervisor is unseen); warm cell spread 33–46 s.
- Row cache and sets on tmpfs; the real lane reads tables from /data (page-cache cold) — not measured.
- Only a restricted universe from the rows of the list was tried; a restriction that keeps the index (the lean bars) is what master already does.

## Development paths (a direction, no closure)

What works: the lean bars already collect the whole bar-load gain of the profile (window 9–11 s → 3–6 s) with the full index space, byte-equal tables and the cache intact; the opt-in `RESTRICT_SYMS=1` is a correct tool for a cold one-off build (−8 % wall / CPU), with the by-name comparator and the paired script now in the tree. Try next, by size: (1) the cold build is now CPU-bound (610–680 CPU-s of 8 × 85–92 s): the tick walk (49 %) and the tick decode (19.5 % + 65 % of xcols' CPU) are what is left — the decoded-columns lever of part LS; (2) if the restriction is wanted for the cold case, make the row key universe-independent first (the stamp over the cache directory, the index out of `{sg:?}`), then a changed list stops paying for it; (3) run the quick window pairs in a randomised order to settle the 0.5–0.7 s of D against B.

## Repro (srv)

`RESTRICT_SYMS=1 SIGLIST=<list dir> bash tools/p42/tk1115/idea.sh <feature>` (the flag goes through `build_set.sh` → `batch_bench.sh batch-ext` → `siglist.py split --restrict-out`). Paired timing + equality: `systemd-run --unit=tk1115rs-timing --collect -p MemoryMax=20G --setenv=CODE_M=<git archive master tools/p42 tree> --setenv=UNIT=tk1115rs-timing.service bash tools/p42/tk1115/rs_timing.sh`; by-name comparator `python3 tools/p42/tk1115/cmp_bynames.py <full set> <restricted set> [--canon dir]`; tests `tools/p42/tk1115/test_cmp_bynames.py`, `test_siglist.py`.
