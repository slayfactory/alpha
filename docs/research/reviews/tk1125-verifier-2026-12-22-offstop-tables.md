# TK-1125 verifier: PS-1450 A 6 (d), `offstop_tables.rs` and X; verdict on `t3/tk1125-offstop-lyn-run` @ 8d897e3b1 (22.12.2026)

Owner words: «лин не может быть в выборке. это неторгуемо» · «в процентах, просадке и перехаях речь тут».

**(d) closed.** X is computed as PS-1448 § 5 / § 6, as amended by PS-1450 A 2 / A 3, define it. The «pending (d)» mark on the labels can be dropped. No label or number moves.

## X in the code (`src/wickentry/retune/offstop_tables.rs`)

| registered | code | result |
|---|---|---|
| 2026-10-23 (day index 22) taken out of the day path of S and C alike, all phases, the rest chained on (`risk::compose_without`) | `day_index`, `without_day`; `cell_stats` and `pair` use the same index for every cell | matches |
| X = return / `dd_usd` per phase, median over the 4 phases | `x_calmar` = median of `cal(r, d)`, both in $ | matches |
| one drawdown, `dd_usd`; equal drawdown | `compose` rebuilds `dd_usd` from the day tuples; return / drawdown does not change with a linear lot scale, so it compares the two at equal drawdown | matches |
| `x_side` cell / ref / tie, 1e-9 | `side(cs.x_calmar, rs.x_calmar)` | matches |
| E without the day printed beside | `x_e_pt_pct`: per phase `eq_ret` on the dropped path, % of `D0`, then median | matches |
| «above» needs X on both hosts, a tie for neither | `offstop_read.py` `label`: `x_side` == "cell" (or "ref") on both hosts | matches |

Checks on the stored tables (measured here): acceptance (b), c0 `x_calmar` of the main set: OFF 6.5822 / 6.4083 (record 6.58 / 6.41), C2 best 7.2303 / 5.7076 (7.23 / 5.71), all within ±0.01. `x_side` recomputed from `x_calmar` over the 4 sets: 0 mismatches in 7 680 pairs; 0 `nan` in 1 184 cell rows. (a) and (c): `offstop.md` of the outside-day tables prints max |calmar − calmar_days| 0.0000 (nolyn, read), and the test asserts `x_calmar` = `calmar_days` for an outside day.

Not blocking:
- `offstop_tables_tests.rs:162-213`: no unit test asserts a finite `x_calmar`, `x_side` or `x_e_pt_pct` on a dropped day; acceptance (b) on real books covers the value.
- `cal` gives NaN without a drawdown and `med` drops NaN phases without a note; no cell row is NaN here.
- X is a point comparison without a band («all draws» in PS-1448 § 5); PS-1450 A 3 names the point value, and the label reads only the side.

## Branch

- Item 2, commit 8d897e3b1: F1 to F4 and the C4P wording taken (`README.md`, `readings-nolyn.md` § 7, `offstop_read.py:216`), consistent; text only, no table number or label changed.
- Item 3: `--lot-drop-file` is `Option`, default `None`; then no filter, no `lotdrop.tsv`, and `driver.rs` walks as before. `macd_pass.sh` adds the flag only when `LOT_DROP_DIR` is set. `offstop-tables` is a new subcommand. No old output changes with the options off.
- Item 4: primary 132 of 133 coins (LYNUSDT out), S-coin 131 (LYNUSDT, AKEUSDT out), S-part 132 (LYNUSDT out, then the thin lots); read in the three `run.log`, fills-equality lines 8 of 8 each. The set with LYNUSDT is printed only as the registered sample beside.
- CI on 8d897e3b18b6d02a845dfdb6122df6a8ee98ac30: GC success, Quality success (`gh run list`).

Not checked: the labels' recomputation (the critic did it, 0 of 128 differ), RULEBOOK § 4 / § 5 framing of the README, the passes themselves (no engine, no cargo).

Scope vs owner words: LYNUSDT is out of the primary and both sensitivity sets; the labels read %, drawdown and new highs; nothing beyond the registration and its named checks.
Speed first: n/a, read only, no run.
