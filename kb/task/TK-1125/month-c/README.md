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
