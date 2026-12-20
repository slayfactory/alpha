# TK-1125 retune: the account book — output schema of `alpha-wickentry retune run` (v2, 20.12.2026; v1 = 283ed1f60, stage 1 of run A is v1)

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

## `book.tsv` (header line; first line `# d0=<D0 in $> blocks=<key,key,…> phases=<ms,…> stage=<name>`)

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

Rows are written in the order cell → part → block. A cell with no position in a block still gets its row (`n_pos` 0, `net` 0, `nan` where undefined). The `part` column is the clock phase, not a trial (SPEC § 2): the reducer reads the min / median over phases.

## `run.json` keys the reducer and the critic read

`stage`, `cells`, `distinct_canon`, `distinct_fp` (distinct `fp_in` tuples over all blocks of a part, counted per cell-part and per cell), `phases`, `threads`, `wall_s`, `cells_months_per_s` (cells × blocks / wall), `rss_peak_gb`, `contexts[]` = `{block, windows, status{0,1,2,4,5,6}, decode_s, filter_s, arrays_s, cell_s, wall_s}`, `guard` = `{last_readable_day, max_window_day, decode_zero, status1}`.

## Stages, labels and the generators (v2)

The stage label (`--stage`, the `stage=` of the book's first line, which the reducer prefixes to the cell ids) is `s1`, `ctrl`, `s1b`, `s2`, `s3`. The cell files are written by `alpha-wickentry retune gen`: `stage1`, `pilot`, `controls` (group `ctrl`, ids 0 / 1 / 2 = `live-r3`, `live-r2`, `best-r2-w60`), `profile` (centre `ctrl-r3` / `ctrl-r2` / `ctrl-r2best` or `<cells.tsv>:<id>`; group `prof:<centre-stage>:<id>`), `region` (stage 2: `--centre <s1 cells.tsv>:<id> --vary <six axes> --region <label>`), `ring` (`--centre <s2 cells.tsv>:<candidate id> --vary <the region's six axes>`; group `ring:<stage>:<id>`), `neigh` (stage 3: the 3^k block of the region grid around a centre), `subset` (the ids of the calibration sample, group `s3:cal`). The reducer's picks (centre cell, six axes, candidates, ids) are inputs of the generators.
