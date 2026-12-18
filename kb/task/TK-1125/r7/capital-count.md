# TK-1125 R7 — the capital count in Rust (`alpha-wick capital`) and its check on the base month (executor, 18.12.2026)

Owner words: «всё в раст» · «зачем ждать моего да?» (on the second month) · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». Label: измерено (counts on stored files; nothing run on month B).

## The command (`src/wickwalk/capital.rs`, branch `t3/tk1125-r7-rust-capital-count`)
`alpha-wick capital --runs RUNS.tsv --out DIR [--ctrl ctrl-live] [--windows WINDOWS.tsv] [--against capitals.csv]`; `RUNS.tsv` = the lines of `alpha-wick tables` (`label base phase_ms fills_path run_dir`).
* One capital per coin = the maximum over the parts of the most `ctrl-live` positions open at one instant × 500 $ (open = `t_in` ≤ t < exit time; an exit at the instant of an entry is closed first; a position that exits at its own entry instant is never open) — the prereg's G1 rule, the port of `wick_e1_metrics.max_concurrent`.
* Exit time from `run_dir` = a walker run dir (the `ctrl-live` rows of `rows.f64`, column X1; every fill must have exactly one row, joined by (coin, D, src, ie), entry time = the fill's `t_in`), or from `run_dir` = `-`: the fills file's own `t_out0` column (the entry engine's base exit; no walker run, no cache: the first pass of the two-pass entry run).
* Output: `capitals.csv` (`coin,capital,max_open,<one column per part>`), `no-capital.txt` (coins of `--windows` or of a part with no open position in any part; their count is in the JSON line `coins_no_capital`), `against.csv` with `--against`.
* The walker's `walk` output is unchanged (a new subcommand; `FillRow` got the fields `t_in`, `t_out0` that no walker code reads).

## Check 1 — the base month's 8 stored `ctrl-live` runs (R0 gate cell `r3`, W10s10 `r2`; ph 0 / 250 / 500 / 750; 11 987 fills) against `r7-capitals.csv` (62 coins, md5 5b40064cf5201f2ee225d44a79281f29)
Binary md5 `fda6852b0e02b681fafea3fdc16074ba` (srv, release); files `capital-base-month/walker-rows/`. 57 coins get a capital, 14 of the 71 coins with windows get none (ACT AIOT AVA BEAT CLO DUSK HMSTR LAB NOM PLAY SOLV SOPH VELVET ZIL).
| against the 62 | coins |
|---|---|
| same capital | **29** (28 of the 56 E1-base coins + BUSDT of the 6 `own`) |
| rule higher | 17 (14 by one position, 3 by three) |
| rule lower | 11 (1 by one, 4 by two, 4 by three, 1 by four, 1 by six: SIREN 10 → 4, UAI 10 → 6, KOMA 9 → 6, AIN 8 → 6 ...) |
| only in the stored list | 5 (BEAT DUSK HMSTR PLAY SOPH: no fill in any of the 8 runs) |
| only in the rule | 0 |
**Why they differ: the stored capitals are the E1 composed base's, not these 8 runs'.** `r7-capitals.csv` = `base-per-coin.csv` of E1 (56 coins, 1 998 fills of one composed base: a different candidate set, one order per price, no 4 phases) + 6 `own` coins; the 8 runs are two other bases at four phases (5 678 + 6 309 = 11 987 fills). The same count over different fills gives different maxima; the rule itself is not the cause (Check 2). Higher = another phase or base holds more at one instant (the per-part columns of `against.csv`: e.g. DODOX 3 / 6 / 4 / 3 per phase); lower = the E1 base held more at one instant than any of the 8 runs (SIREN, UAI: the composed base had 10 open).

## Check 2 — the rule on the SAME fills: E1's 1 998 stored fills (glue `tools/p42/tk1125/r7_capital_e1_fills.py` rewrites `fills-base.csv.gz` into the walker's format, `t_out0` = the stored exit)
`capital-base-month/e1-composed/`: **56 of 56 coins equal** the Python capitals of `base-per-coin.csv` (0 higher, 0 lower). The Rust count equals the Python count where the fills are the same.

## Check 3 — the two exit-time sources agree
The walker's `ctrl-live` rows (source A) and the engine's `t_out0` (source B, `wick-entries/out7`) give the byte-identical `capitals.csv` over the 8 runs (md5 `daec9956a026cec7c8c88420a3cf7d5e` both).

## Speed (measured, srv, shared: load 5–8)
`alpha-wick capital` over the 8 runs: source A (reads 8 × 14 MB `rows.f64`) **0.89 s**, source B (`t_out0`) **0.11 s**; the walker month run it follows is 40 s (one run: 0.11 s = 0.3 %, under the 5 % lever). Unit tests: `cargo test wickwalk` 28 passed (4 new, `src/wickwalk/tests.rs`).

## For the run brief
The two-pass entry run of B: pass 1 with a placeholder `cap` → `alpha-wick capital --runs <8 lines with run_dir ->` `--windows <B ctx windows.tsv>` → `capitals.csv` → the real capitals into the `cap` column. The count needs `t_out0` in the fills file (the entry engine writes it).
