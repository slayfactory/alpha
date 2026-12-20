# TK-1125 month C windows and context, v2 (the verifier's look-ahead fix) — executor 3, 20.12.2026, branch `t3/tk1125-month-c-windows-context`

Status: **descriptive, measured; data only — month C inputs, nothing read or labelled.** Supersedes the month-C counts of the card section «Month C windows and context through 13.12 and 18.12.2026» (those windows still hold the look-ahead below; the dirs `ctx-c`, `ctx-c18`, `out-c`, `out-c18` are the leaky ones, do not walk them).
Owner words: «а че ноябрь есть декабря нет» · «ну и несколько месяцев точно нужно. декабрь по вчера» · «прогоняй на скорость надо быстро чтобы». Brief `Type: run`, `Split: none`. All numbers measured on srv, 20.12.2026.

## 1. The finding, reproduced

`levers.stage_run` keeps a coin with `MINKNOWN + 1 = 6` bursts over the WHOLE run, while an armed window needs `MINKNOWN = 5` bursts known at `D` (`levers.py:911`, `coin_job`; the Rust port `src/wickwin/windows.rs`): a window with exactly 5 known at `D` exists only because a later burst made the coin count. Counted on the old outputs (`monthc_lookahead.py`, month-C windows D ≥ 14.11.2026, `nk` = bursts with `t_last + 20 min <= D`):

| run | frozen nk = 5 | skipped nk = 5 | together | 6th burst starts after D |
|---|---|---|---|---|
| old through 13.12 (`out-c`) | 19 of 571 | 31 of 1 009 | 50 | 40 |
| old through 18.12 (`out-c18`) | 21 of 696 | 33 of 1 219 | **54** | **41** |

The verifier's 54 / 21 + 33 / 41 are reproduced exactly. In the stored A / B run the same rule leaves 691 windows with 5 known (frozen 261, skipped 430; by month of D: 2025-12 26, 01 28, 02 61, 03 98, 04 124, 05 27, 06 68, 07 94, 08 86, 09 56, 10 21, 11 2); month A (D 14.10 – 13.11) holds 706 frozen with 0 of them below 6 and 1 125 skipped with 8.

## 2. The fix

`windows::Span.min_known` (new field): the number of bursts an armed window needs known at `D`. `Span::new(day1)` sets it to **6 when `day1` is past 13.11.2026** and to 5 for the stored A / B run; `Span::new_with(day1, strict)` and the CLI flag `alpha-wickwin build --strict-known true|false` override it either way. The rule is a filter of the armed rows (`coin_job`: `it.fam == 1 && nk < span.min_known` → no row); the burst windows (fam 0), the stand-aside pool (the coin's own earlier burst windows) and the context exporter are untouched. The coin list and the shard order still follow the whole-run burst count (`w` is a row index only; a window with 6 known at `D` implies 6 over the run). Unit tests: `wickwin::tests::a_run_past_13_11_needs_six_bursts_known_at_d` (the default follows the last day; the strict rows = the loose rows minus the armed rows with fewer than 6 known, on a fixture that has a 5-known piece); `test wickwin` 21 of 21; `clippy -D warnings` 0 warnings; lint gate 8 of 8. Binary `/data/tk1125/win/bin/alpha-wickwin5` (md5 `43e4c567920ed889f78ea1041db38fab`).

## 3. A / B gate (default rule at day1 = 13.11.2026, `monthc_v2.sh`)

**0 diffs.** `out-ab3` against the gated `out-ab2`: `windows.tsv` (36 169 rows), `frozen.tsv` (5 713), `skipped.tsv` (5 976), `bf.tsv` (8 533) byte-identical (`cmp`); `wickwin_inputs.py npz` against the stored `frozen.npz` / `skipped.npz`: frozen `Wf` 5 713 rows, skipped `Wf` 5 976 + `why`, `Bf` 8 533 fills, differing rows 0; `windows` against the stored shards: 0 diffs; the A and B contexts (`ctx_gate.sh`): A 71 coins 1 835 windows, B 86 coins 1 291 windows, `windows.tsv tk.tsv rank.tsv` byte-identical, `natr/` 71 + 86 files equal. Walls: A / B build 221.0 s (srv busy; 146.2 s base of the first run), ctx 1.9 s and 2.4 s.
The same A / B inputs under `--strict-known true` (`out-ab-strict`, 145.0 s): frozen 5 452 (−261), skipped 5 546 (−430): the strict rule is a subset of the stored one (only-in-v2 windows: 0).

## 4. Month C v2: new dirs, the rule is the default

| | through 13.12 (`out-c-v2`, `ctx-c-v2`) | through 18.12 (`out-c18-v2`, `ctx-c18-v2`) |
|---|---|---|
| coins / window rows (whole run) | 168 / 38 916 | 172 / 39 812 |
| frozen / skipped (whole run) | 6 004 / 6 524 | 6 127 / 6 732 |
| window rows D ≥ 14.11 | 4 811 (hist 0: 328, armed 0: 4 363, −2: 120) | 5 690 (hist 0: 399, armed 0: 5 125, −2: 133, tape missing 1: 15, tape short 2: 18) |
| frozen / skipped D ≥ 14.11 | 552 / 978 (why 0: 978) | 675 / 1 186 (why 0: 1 183, why 1: 3) |
| coins with a window D ≥ 14.11 | 91 | 102 |
| **context**: coins / windows | **91 / 1 532** | **102 / 1 863** |
| context files | 91 `natr/*.f32` of 367 days | 102 of 372 days |
| old (leaky) context | 92 / 1 582 | 103 / 1 917 |
| build wall / ctx wall | 130.8 s / 2.5 s | 147.0 s / 2.6 s |

**Look-ahead count after the fix: 0 windows with fewer than 6 known at D in every set (frozen 552 + skipped 978; frozen 675 + skipped 1 186), 0 with the 6th burst starting after D.** The removed windows are exactly the nk = 5 ones (571 − 19 = 552, 1 009 − 31 = 978; 696 − 21 = 675, 1 219 − 33 = 1 186). Against the stored A / B run: every v2 window through 13.11 is a stored window (only-in-v2: 0; the stored ones missing from v2: 261 frozen + 430 skipped = the 691 of § 1, all with 5 known); the 6 coins that the old run added after 13.11 through the 6-burst bar are gone with their windows. The tape-status 1 / 2 windows (33 on 14 – 18.12, 11 coins) are data state of the tick store, unchanged.

## 5. Next

1. Walks use `/data/tk1125/win/ctx-c-v2` (to 13.12) and `/data/tk1125/win/ctx-c18-v2` (to 18.12); windows, frozen and skipped lists in `out-c-v2`, `out-c18-v2`. The `natr/*.f32` files are longer than the A / B ones (367 / 372 days): the walk must index minutes by time.
2. One command for any later last day (strict by default past 13.11): `tools/p42/tk1125/monthc_chain.sh` (watch → `rs2inputs` → build → ctx, new paths only) or the pieces `run_wickwin.sh` + `monthc_ctx.sh`; the whole of this README's run: `tools/p42/tk1125/monthc_v2.sh`.
3. The stored A / B windows keep the rule of 5 known (691 windows with 5); whether the A / B walks should be redone under the strict rule is the coordinator's decision (month A is untouched: 0 frozen below 6).

## Part 2 — TK-1125 month C one-position walks and the calendar-month table (executor, 20.12.2026, branch `t3/tk1125-month-c-calendar-walks`)

Owner words: «а че ноябрь есть декабря нет» · «декабрь по вчера» · «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ» · «прогоняй на скорость надо быстро чтобы». Brief `Type: run`. Thesis: the base cell `ctrl-live-onepos` is unchanged on 14.11 – 18.12; this is data and a descriptive table, no trial, no parameter chosen on it. Everything below is **measured** (srv, 20.12.2026) unless it says otherwise; no reading of the money is made here.

## What ran

Input: `/data/tk1125/win/ctx-c18-v2` (windows v2, the verifier-fixed rule «6 known bursts at D»): 1 863 windows, 102 coins, through 18.12. The v1 context `ctx-c18` was NOT used for any number.

1. **`alpha-wickentry` on month C.** `natr_at` indexes the minute by time (`(t - T0_MS) / 60 000`, `.get`, NaN past the end) and `sel_mask` indexes `tk` by time and the hour rank by hour with `.get`: no assert on the NATR file length (367 / 372 days work). **One real blocker was found and fixed:** the tape reader refused every day after 13.11.2026 (`wickwalk::tape::DAY1`, «the day after is never read»), so no window of month C could be sliced. Fix (`src/wickwalk/tape.rs`): the last readable day follows the month, `max(DAY1, last day of the month)` (`last_day_for`, `extend_last_day_to_month`), called by `alpha-wickentry run` (from `--month`) and `alpha-wick cache` (from the fills file's `ms1`); A (ends 13.11) and B (ends 13.10) read exactly what they read before (test `last_day_follows_the_month_but_never_below_the_old_bound`; gate below). Recipe = month B's (`run_wick_r7b.sh`): entries pass 1 → capital (from the month's own `ctrl-live` exits, before any $ is read) → entries pass 2 (`--caps`, the two passes equal outside the `cap` column: no `PASS DIFF`) → tape cache → 8 walks of the A / B cells (`cells2.tsv`, md5 41601057…, `ctrl-live` + `ctrl-live-onepos`, nothing changed) → `equity`. Script `tools/p42/tk1125/monthc_walks.sh`; out `/data/tk1125/month-c/` (`run/`, `cache/`, `walk/C-*`, `equity/C-onepos`).
2. **Equity and reconciliation** (`data/checks.txt`): 16 part-cells, max |Σ coins − tables money_all| = 0.000000000 $, 1 072 coin-cells final equity = Σ rows to 0.000000000 $, trades = stored `n_fills` 1 072 of 1 072, realised dd = stored 1 072 of 1 072; fills 20 768 = positions 11 276 (both cells, 8 parts). Shown part r0-ph0, `ctrl-live-onepos`: **1 201 fills = 644 positions, 65 coins, Σ 655.2105 $** (`ctrl-live` the same 655.2105 $ in 642 stacks).
3. **Calendar table** (`alpha-wick calmonth`, new Rust, `src/wickwalk/calmonth.rs`, 5 tests): the three slices B (14.09 – 13.10), A (14.10 – 13.11), C (14.11 – 18.12) of the shown part joined and re-cut by the calendar month, В-347. Σ net $ of the table 4 789.5438 = B 1 602.5476 + A 2 531.7857 + C 655.2105 (2 036 positions, all inside a row).
4. **Layer `wk-pc`** («одна позиция · 14.11 – 18.12.2026») exported into a PRIVATE page dir `/data/tk1125/month-c/page` (`data/runs/wk-pc/trades`, 1 076 tick files in `data/book`, 52 s wall); NOT published, `/data/pages/ml` untouched: 1 201 fills (591 long, 610 short), 644 episodes, 65 coins, page $ = `equity.json` $ to 4.9e-7, usd-to-the-cent / tape print at entry and exit / centre at fill equal to stored: 1 201 of 1 201 each. Code: layer `pc` in `wick_trades_export.py` (month C, run group `C-onepos`) and its Python tape bound lifted to 31.12.2026 (`LAST_DAY`; `coin_fit.DAY1` is 13.11). Still to do at the site step: the dropdown row in `trades-app/src/App.tsx` (`TR_RUNS` / `CUR_RUNS`: `['wk-pc', 'одна позиция · 14.11 – 18.12.2026']`), then `publish.sh --no-restart` from the private page dir's `wk-pc` + new `book` files.

## Calendar table (measured; UTC; position = month of its exit; v3 of `calmonth`, 20.12.2026 after the verifier's RETURN)

**One fixed deposit for every row: 9 000 $ = the run's peak open notional over all 97 days** (the month's own peak stays as an extra column); month % and DD % are taken on it. Same numbers as before for $, DD $, WR, Sharpe, positions, coins, add-on depth, перехай; only the % columns moved (October 44.20 → 29.46 %, November 12.12 → 6.73 %, December 5.80 → 3.86 %, DD % likewise).

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| September 13–30 | 18 | 9000 | 9000 | 13.16% | 1184.33 | 222.02 | 2.47% | 71.9 | 12.71 | 4 | 431 | 40 | ×8 (BULLAUSDT) | 3 |
| October | 31 | 9000 | 6000 | 29.46% | 2651.75 | 541.06 | 6.01% | 73.6 | 9.65 | 7 | 594 | 52 | ×9 (AINUSDT) | 9 |
| November | 30 | 9000 | 5000 | 6.73% | 605.75 | 731.69 | 8.13% | 70.2 | 2.78 | 4 | 675 | 51 | ×8 (ACEUSDT) | 7 (open at the end) |
| December 1–18 | 18 | 9000 | 6000 | 3.86% | 347.70 | 1013.72 | 11.26% | 71.1 | 1.58 | 4 | 336 | 42 | ×9 (POWERUSDT) | 14 |
| all days | 97 | 9000 | 9000 | 53.22% | 4789.54 | 1223.23 | 13.59% | 71.7 | 5.74 | 7 | 2036 | 108 | ×9 (AINUSDT) | 25 (open at the end) |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| September 13–30 | 100.07 | -213.61 | 310, 3246.58 | 121, -2062.25 | 10.47 | -17.04 | 0.61 | 738.92 (8.21%) | 290.94 (3.23%) | BRUSDT |
| October | 106.85 | -257.63 | 437, 5411.08 | 157, -2759.32 | 12.38 | -17.58 | 0.70 | 2181.46 (24.24%) | 1417.32 (15.75%) | AGTUSDT |
| November | 98.29 | -331.33 | 474, 4248.95 | 201, -3643.20 | 8.96 | -18.13 | 0.49 | 382.86 (4.25%) | 91.67 (1.02%) | BULLAUSDT |
| December 1–18 | 184.65 | -575.41 | 239, 3246.34 | 97, -2898.64 | 13.58 | -29.88 | 0.45 | -188.85 (-2.10%) | -470.85 (-5.23%) | LYNUSDT |
| all days | 184.65 | -575.41 | 1460, 16152.95 | 576, -11363.40 | 11.06 | -19.73 | 0.56 | 3896.20 (43.29%) | 2517.16 (27.97%) | BULLAUSDT |

months ≥ 3 % of deposit: 4 of 4

Definitions (`calmonth.rs` header; `data/calmonth.md` / `.tsv` are the files): deposit = fixed, the most $ of lots open at one instant over the whole run (lot = 500 $ × mult, entry print to exit print), no leverage; DD = the fall of the REALISED equity at exits (not mark-to-market: the 1-s marks are stored per coin, not per month), in $ and in % of the deposit; Sharpe = daily net $ (zero days in) mean / sample sd × √365 as `equity`; перехай = the longest stretch of days between daily-close P&L highs (the month starts at the high 0; a stretch still open at the month's end counts and is marked); wins / losses = positions with net $ > 0 / < 0 (wins + losses = positions in every row), average win / loss in $, R:R = average win / |average loss|; «without the best coin» / «without the top 3 coins» = the month's net minus the net of its best coin / its three best coins by net $ in that month (December has only the one-sided reading: it is negative without its best coin LYN); add-on depth = the most lots of one coin open at once (×1 = the first lot only; ×9 = 4 500 $ on one coin on the first lot's 500 $). **Months ≥ 3 % of the 9 000 $ deposit: 4 of 4 calendar rows** (December 1–18 is the closest, 3.86 %).
**Readings of the owner's words that are OURS:** (a) «сентябрь 13–30»: B holds one position that exits on 13.09 (POWERUSDT, −55.83 $; its window opened before the slice start, the fills file keeps it), so the table starts on 13.09 and the September row is 18 days; (b) the position is dated by its EXIT (realised $), the slices cut by ENTRY; (c) «add-on depth shown as leverage» is read as ×lots on the first lot; (d) October = B 1–13 + A 14–31, November = A 1–13 + C 14–30, i.e. a calendar month is built from two slices, positions entered in one and exited in the next are in the exit month.

## Checks (all measured, `data/checks.txt`, `data/gate-ab-unchanged.txt`)

- **A and B unchanged by the two code changes** (new binaries, srv): A entries 16 of 16 files equal (body), B entries 16 of 16 whole files equal; walk of A r3-ph0 on the stored cache 7 of 8 files byte-equal and `size-coin.tsv` equal after sort (its rows are written in thread order); the tape cache built by the new binary has other BYTES than the stored one (same size; the coin blocks are written in thread order) but the walk on it equals the stored walk, 8 of 8 files (sorted `size-coin.tsv`).
- **Causality of `tk.tsv` / `natr` / `rank.tsv`** (the verifier's caveat: they span the whole run in ctx-c18-v2): the entry engine reads them by time only (`tk` ≤ the decision second, NATR by the decision minute, rank by the decision hour). Test `monthc_cut.sh`: a copy of the context CUT at 01.12.2026 00:00 UTC (wick times 2 606 → 2 361, NATR minutes after T dropped, rank hours after T dropped) → every fill whose window ends before T is byte-equal to the full-context run: **4 559 of 4 559**; control, windows from T on: 53 of 5 825 equal (the cut bites).
- Tests / clippy / fmt on srv (`vps-check.sh . all`, final tree after the RETURN fixes): 1 564 lib tests passed, 0 failed, 7 ignored; clippy `-D warnings` and `rustfmt --check` exit 0.

## Wall (measured, srv, engine lock)

Chain 145.1 s = entries pass 1 16.6 + capital 0.1 + entries pass 2 19.5 + 8 tape caches 77.5 + 8 walks 31.1 + equity 0.3; `wk-pc` export 52 s; `calmonth` 0.1 s. Base (card, one month): 340 s tape cache + ≈ 50 s walks (half of 99 s) + 109 s equity + export ≈ 499 s → 197 s for the chain with the export, 2.5× under the base (the base's 340 s was the whole armed-episode cache; this recipe caches only the windows of the 8 parts). Elapsed for the task was longer (≈ 1 h 40 min): two release builds and the tests waited in the srv build queue behind other sessions' builds (3 – 10 min each under load) — Slow: queue, not the chain.

## State, rerun, next

- Binaries on srv: `/data/tk1125/month-c/bin/alpha-wickentry` (md5 e4248701…), `alpha-wick` (dc167508…, chain), `alpha-wick.v2` (51addd33…, with the 13.09 fix of `calmonth`), `alpha-wick.v3` (the table of this section: fixed deposit, position stats, `--deposit`). Rerun: `flock /data/p42-engine.lock systemd-run --unit=tk1125-monthc-walks --collect --wait -p MemoryMax=40G -p Nice=19 -E BE=… -E BW=… -E CTX=/data/tk1125/win/ctx-c18-v2 bash tools/p42/tk1125/monthc_walks.sh all`; table: `alpha-wick calmonth --group B=/data/tk1125/equity/out/B-onepos --group A=…/A-onepos --group C=/data/tk1125/month-c/equity/C-onepos --out DIR`.
- Scripts in `tools/p42/tk1125/`: `monthc_walks.sh`, `monthc_gate.sh`, `monthc_gate2.sh`, `monthc_cut.sh`.
- Not done / open: (1) none of the brief; (2) the site step (dropdown row, publish) is the coordinator's after the re-tune; (3) the table is realised-DD only, no mark-to-market per calendar month.
