# TK-1125 retune: the account book — output schema of `alpha-wickentry retune run` (v3, 20.12.2026: v2 + the refusal counters; v2 = 0852aed70, the stages ctrl / s1b of run A; v1 = 283ed1f60, stage 1 of run A)

Written BEFORE the driver so that the reducer (`alpha-wick retune-report`, branch `t3/tk1125-retune-report`) reads it. SPEC v4 `SPEC.md` § 4.4 item 3, § 5. Rust writes it; nothing here is a number of the run.

## Files of one stage (`--out DIR`)

| file | one row per | what |
|---|---|---|
| `cells.tsv` | cell | the cell list the driver ran (input of `retune run`, output of `retune gen`) |
| `book.tsv` | cell × part × block | the account book, columns below; **the one TSV of the stage** |
| `coin3.tsv` | cell × part × span | v2: the per-coin nets: `cell part span coins c1_sym c1_net c2_sym c2_net c3_sym c3_net`; `span` = `tune` (all blocks together) or a block key; the three best coins by net (ties: the lower symbol), a missing 2nd / 3rd coin is `-` with 0; `coins` = coins with a position in the span |
| `run.json` | run | stage wall, threads, per context: windows, statuses, decode / filter / cell thread-seconds, RSS peak, cells·months/s; the tape guard result |

## `cells.tsv` (tab-separated, header line, `#` lines are comments)

`cell` (int, unique in the stage) · `group` (v2, stage-qualified: `s1` · `ctrl` · `prof:<stage>:<centre id>` · `s2:<region>` · `ring:<stage>:<candidate id>` · `s3:<region>` · `s3:cal`; `<stage>` = the `stage=` of the book that holds the centre, `ctrl` for a control) · `base` (the base string `parse_base` reads, always with `;np=1`) · `canon` (the canonical string: an R3 cell drops E1 / E2 / E4; equal `canon` = the same trial) · `ep` (entry point index, −1 outside the crossed design) · `fpt` (filter point index, −1 outside) · `name` (v2: the control's name `live-r3` / `live-r2` / `best-r2-w60`, empty on every other cell) ·
then for each of the 20 axes **two columns**: `L_<axis>` (level index, `-1` = inert on this cell, e.g. E1 / E2 / E4 on an R3 cell) and `V_<axis>` (the value as the base string carries it; empty when inert). **v2, stage 2:** `L_` is the nearest stage-1 level and `V_` is the FINER value (the half-step lattice, `stages.rs`); `V_` is numeric on every numeric axis so that the reducer's dense rank of `V_` in a region is the coordinate 0 … 4. Axis order: `B0 E1 E2 E3 E4 E5 E6 E7 E8 E9 E11 E12 E13 E14 E16 K1 K2 K3 K4 K5` (levels: `axes.tsv`). Controls and any cell off the grid (the live R2 floor p15, the R2 best W60) carry `-2` in the `L_` columns they do not hold on a level.

## `book.tsv` (header line; first line `# d0=<D0 in $> blocks=<key,key,…> phases=<ms,…> stage=<name> schema=<1|2|3>`)

**Rows** are (cell, part, block): `part` = the grid phase in ms (0 / 250 / 500 / 750), `block` = a calendar block key (`2026-10`, `2026-11`, `2026-12`, … = the `--blocks` keys; the Dec block is Dec 1–18, `days` says so). **A position belongs to the block of its EXIT** (`t_close` = the last exit of its fills, the calendar table's rule; SPEC § 5 block rule); lots (fills) by their exit print; instants (open notional) by the instant. Every number is the one `wickwalk::calmonth::span_row` gives for the same positions and lots (the control parts are compared with `calmonth.tsv`, README). All `$` are net of fees (maker 1.4 bps, taker 3.5 bps in the engine's exits) on a 500 $ lot. `nan` = undefined.

| column | meaning |
|---|---|
| `cell`, `part`, `block`, `days` | key; `days` = calendar days of the block |
| `n_pos` | positions (the `onepos` unit: one coin, one window, flat to flat) with `t_close` in the block |
| `n_fills` | fills (lots) whose exit print is in the block |
| `coins` | coins with a position in the block |
| `net` | Σ net $ of the block's positions (by exit) |
| `net_pct30` | `100 · net · 30 / days / D0` — % of the deposit per 30 days (SPEC § 6.2 m(p, b); the per-day normalisation of H6) |
| `dd`, `dd_pct` | the largest fall of the REALISED equity, positions in exit order, the block's start = 0, exits of one second together; `dd_pct` = `100 dd / D0` |
| `n_win`, `usd_win`, `n_loss`, `usd_loss` | positions with net > 0 and their Σ; with net < 0 and their Σ |
| `avg_win`, `avg_loss`, `rr` | the means (`avg_loss` < 0); `rr` = `avg_win / −avg_loss` (G6), `nan` without a loss |
| `wr` | `100 · n_win / n_pos` |
| `best`, `worst` | the best / worst position net $ |
| `loss_run` | the longest run of positions with net < 0 in exit order |
| `sharpe` | daily net $ (UTC day of the exit, every day of the block, zero days included): mean / sample sd · √365; `nan` when sd = 0 or `days` = 1 |
| `perehai`, `perehai_open` | the most days between a daily-close P&L high and the next one inside the block (start = the high 0 at day −1); `perehai_open` = 1 when the open stretch to the block's end is the longest |
| `recov`, `recov_open` | days from the trough of the deepest realised drawdown (day of the exit that set it) to the day of the next new realised high; `recov_open` = 1 when none inside the block (`recov` = days to the block's end then) |
| `best_coin` | the coin with the largest net in the block |
| `no_best`, `no_top3` | `net` without the best coin / without the three best coins (G6, SPEC § 5) |
| `ties` | v2: lots whose exit print equals the next fill's print (counted as open by the one-position rule; the SPEC's «ties counted»), by the fill's exit block |
| `eq_hi`, `eq_lo` | v2: the highest / lowest REALISED equity of the block relative to its start (steps of one second, the start 0 included): the pooled drawdown over consecutive blocks is `max(dd_a, dd_b, P_a − (E_a + eq_lo_b))` with `P` the running high and `E` the running net |
| `lr_head`, `lr_tail` | v2: the losing positions (net < 0) in a row at the block's start / end; the loss run across a boundary is `lr_tail_a + lr_head_b` (the whole block when `lr_head = n_pos`) |
| `best_day`, `no_best_day` | the best exit day's net $ and `net` without it |
| `peak_open` | the peak of Σ lots' notional open at one instant (all coins, exits before entries at one ms, lots clipped to the block's `[00:00 first day, 00:00 day after the last)`) — admission (e) is `peak_open ≤ D0` |
| `mean_open` | time average of the open notional over the block (idle time included) |
| `p99_open` | the 99th percentile of the open notional over the block's TIME (the level not exceeded 99 % of the time; 0 when the cell is in the market less than 1 % of the time) |
| `p99_inmkt` | the same percentile over the time with at least one lot open |
| `inmkt` | the share of the block's time with at least one lot open |
| `net_per_k` | `net / (mean_open / 1000)` — net $ per 1 000 $ of MEAN open notional (H3); `nan` when `mean_open` = 0 |
| `net_bps_fill` | the mean net bps per fill: `1e4 · Σ lot net $ / (500 · n_fills)` over the fills of the block |
| `max_lots`, `max_lots_coin` | the most lots of ONE coin open at one instant (× 500 $ = that coin's size), and the coin (first by name on ties) |
| `n_end`, `end_net` | fills with `how` = 3 (end of tape) and their Σ net $ (F10: share of fills = `n_end / n_fills`; share of |net| = `|end_net| / |net|` at the stage / cell level) |
| `n_netted`, `netted_net` | fills with `how` = 21 (the one-position netting: the oldest open lot closed at the opposite fill's price, ties counted as open) and their Σ net $ (G7) |
| `n_ov` | fills that lie in a window overlapping another window of the same coin in the same context (F11: `n_ov / n_fills` > 0.02 marks «windows not joined») |
| `fp_in` | 16 hex digits: the order-independent fingerprint of the ENTRY side of the block's fills (coin, window D, src, `ie`, side, level bits, rung) — equal `fp_in` over every block of a part = the same fill set (the distinct-fill-set count of SPEC § 2) |
| `fp_all` | the same plus the exit side of each fill (`t_out`, `how`, net bits) — equal = the same book |
| `daily` | the block's daily net $ by exit day, `days` values, comma-separated, 4 decimals — the reducer builds перехай / Sharpe / DD across consecutive blocks from them; Σ `daily` = `net` |

**v3 appends 31 columns `d_*` after `daily`** (the refusal counters, next section; the first v3 books, of `f865c2ca8` and `b23d7a10f`, have the first 26: the five of the print-holding funnel and `d_rs_none` were appended at the end so that the first 26 keep their places, and a reducer reads a book with fewer than all 31 as v2). The 54 columns of v2 keep their names, places and bytes: the first 54 tab-separated fields of a v3 line equal the v2 line of the same run, except the last digits of `net_bps_fill` (a derived float; relative difference ≤ 1e-15, also seen between two runs of the same v2 binary); the equality check of the counters' commit: `cut -f1-54` of the controls' v3 book against the stored v2 book, 36 rows, 53 of 54 columns byte-equal, `net_bps_fill` last-digit noise, and `compare_controls.py` 552 values, 0 differences. A reader that finds a `d_*` column set incomplete reads the book as v2.

Rows are written in the order cell → part → block. A cell with no position in a block still gets its row (`n_pos` 0, `net` 0, `nan` where undefined). The `part` column is the clock phase, not a trial (SPEC § 2): the reducer reads the min / median over phases.

## Refusal counters (v3, the columns `d_*`)

Owner: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки». The code audit (`docs/research/reviews/tk1125-turbo-critic-2026-12-20-code-drop-audit.md` § 3, the row ids below are its rows) found places where a trade or a cell disappears with no count in any output; each gets an integer counter, added on the branch that already refuses. `src/wickentry/drops.rs` is the one list (the struct, the column names, the order); the reducer's `DROP_COLS` is held equal by a test. Counters change no decision (test: the fills of the counted and the plain scan are equal on random tapes). All are additive integers; no bar of SPEC § 6 reads them.

**Block rule.** A counter belongs to the block of the window's CONTEXT (the month whose `ctx` ran the window), not to the block of the exit as the money does. A window that straddles two months is in both contexts and counts in both (audit R2 note); so `d_acc` (fills accepted, by the window's block) and `n_fills` (lots, by the exit's block) differ and are never subtracted. **Units.** A *call* = one window run through one cell and phase. A *second* = one second of the window's 1-s grid; a second **holds a print** when at least one print falls in it (the seconds of the scan: `[w0 + s·1000 + lat, w0 + (s+1)·1000 + lat)`). The `d_*_s` second counters count EVERY second of the grid, a print or not; only a second that holds a print can ever host an entry, so read a share of seconds as a share of trades only through the `d_*_pr` counters, which count the same seconds restricted to those that hold a print. A *rung-second* = one visit of a rung scan to an armed second that holds at least one print (the scan never looks at a second without a print; a rung restarted inside a second by an exit in that second visits it again).

| column | audit row | counts |
|---|---|---|
| `d_calls` | R4, R5 | windows run through the cell and phase |
| `d_st5_sel`, `d_st5_rg`, `d_st5_sh` | R3 | calls with status 5 (no armed second), by the reason: the selector arms none · the 1-s range gate leaves none · the R2 share mask leaves none |
| `d_st6` | R4 | calls with status 6 (arrays disagree, a table missing); expected 0 |
| `d_sel_s` | F1, F2 | seconds the cell's selector arms, a print or not (the base of the three lines below) |
| `d_rg_s` | F3 | of the `d_sel_s` seconds, those refused by the range gate `range ≥ k σ` (σ unknown counts as refused); share of ALL selector seconds, whether they hold a print or not |
| `d_sh_s` | F4 | of the seconds the range gate left, those refused by the R2 approach-share mask `R_short / R_long ≥ th` (a zero long range counts as refused); R3 cells: 0; all seconds, a print or not |
| `d_arm_s` | | seconds left armed, a print or not |
| `d_sel_pr`, `d_rg_pr`, `d_sh_pr`, `d_arm_pr` | F3, F4 | the same four counts restricted to the seconds that HOLD a print: the selector's seconds with a print · those the range gate refuses · those the share mask refuses of the rest · those left armed. These are the seconds in which an entry could have happened; `d_rg_pr / d_sel_pr` is the share of the entry-capable seconds the range gate removes, `d_rg_s / d_sel_s` the share of all seconds. Appended after `d_spent` |
| `d_rs_unit` | G1 | rung-seconds with no unit / base / σ (thin tape) |
| `d_rs_floor` | G2 | rung shallower than the coin's floor from the live centre (R3: the p15 floor, fixed) |
| `d_rs_depth` | G3 | rung beyond the depth gate dmax |
| `d_rs_thru` | G4 | the last print before the second is already at or through the level |
| `d_rs_touch` | G5 | the second's extreme print touches the level within half a tick but none is through it |
| `d_rs_far` | | no print of the second reaches the level (the rest of the not-through seconds) |
| `d_rs_none` | | rung visits that pass every gate (armed, unit, floor, depth, not through, the second reaches the level) and find no print through the level: the rung was restarted inside a second by an exit in that second, or the scan started inside it, and its through print is before the start (or beyond the end of the piece). Appended after `d_spent` |
| `d_att` | R5 | fill attempts (entry prints the scans returned; one per rung-second that held a through print and was reached) |
| `d_rej_target`, `d_rej_gate`, `d_rej_price`, `d_rej_cap` | R5, H1 – H4 | the engine's `Rej`, now exported: target guard · approach-share gate at the fill (R3 only) · one order per price · same-side cap |
| `d_noexit` | H6 | the fill could not be walked to an exit, the rung is closed; expected 0 |
| `d_acc` | | accepted fills |
| `d_dead_gate` | H2 | rungs killed by a gate refusal (not re-armed until the window piece ends) |
| `d_dead_cap` | H4 | rungs killed by a cap refusal with cap mode 0 |
| `d_dead_s` | H2 | grid seconds from such a refusal to the window's last print: how long the dead rungs stay closed |
| `d_spent` | H5 | filled rungs not re-armed (E16 off, or the exit was not at the centre) |

**Identities** (the tests hold them; a break is a code error, not a result): `d_sel_s = d_rg_s + d_sh_s + d_arm_s` and `d_sel_pr = d_rg_pr + d_sh_pr + d_arm_pr` when `d_st6 = 0` · `d_*_pr ≤ d_*_s` · `d_calls = d_st5_* + d_st6 + the calls that ran` · `d_att = d_rej_* + d_noexit + d_acc` · rung-seconds with a print = `d_rs_*` + `d_rs_none` + `d_att` · `d_dead_gate = d_rej_gate` · `d_dead_cap = d_rej_cap` when cap mode is 0, else 0 · R2 cells: `d_rej_gate = 0` (their share is a mask, F4) · R3 cells: `d_sh_s = 0` · without re-entry `d_spent = d_acc`. **Not counted here** (other modules): the events and windows (A2, A3, B1, C1, D1, D2, D4, D7, D8: the window builder's own counters), the fills cut at the block end and the lots whose exit falls in no block (R2), the counterfactual of a dead rung (what a re-armed rung would have filled: `d_dead_s` is its time, not its fills).

**The reducer** prints, for each finalist beside its calendar-month table, the counters of the median phase per tune block and pooled, with the share of the base named on each line (`retune-report.md` § 2 and § 8).

## `run.json` keys the reducer and the critic read

`stage`, `cells`, `distinct_canon`, `distinct_fp` (distinct `fp_in` tuples over all blocks of a part, counted per cell-part and per cell), `phases`, `threads`, `wall_s`, `cells_months_per_s` (cells × blocks / wall), `rss_peak_gb`, `contexts[]` = `{block, windows, status{0,1,2,4,5,6}, decode_s, filter_s, arrays_s, cell_s, wall_s}`, `guard` = `{last_readable_day, max_window_day, decode_zero, status1}`.

## Stages, labels and the generators (v2)

The stage label (`--stage`, the `stage=` of the book's first line, which the reducer prefixes to the cell ids) is `s1`, `ctrl`, `s1b`, `s2`, `s3`. The cell files are written by `alpha-wickentry retune gen`: `stage1`, `pilot`, `controls` (group `ctrl`, ids 0 / 1 / 2 = `live-r3`, `live-r2`, `best-r2-w60`), `profile` (centre `ctrl-r3` / `ctrl-r2` / `ctrl-r2best` or `<cells.tsv>:<id>`; group `prof:<centre-stage>:<id>`), `region` (stage 2: `--centre <s1 cells.tsv>:<id> --vary <six axes> --region <label>`), `ring` (`--centre <s2 cells.tsv>:<candidate id> --vary <the region's six axes>`; group `ring:<stage>:<id>`), `neigh` (stage 3: the 3^k block of the region grid around a centre), `subset` (the ids of the calibration sample, group `s3:cal`). The reducer's picks (centre cell, six axes, candidates, ids) are inputs of the generators.
