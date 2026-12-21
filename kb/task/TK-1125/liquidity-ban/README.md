# TK-1125 liquidity ban of a coin for a block (В-352, В-352 titration): Rust table, engine key, tables of the four MACD books

Branch `t3/tk1125-liquidity-coin-ban-rust` (from master 9faf0e5d3 + `t3/tk1125-liquidity-coin-ban` 60e915ea4, the turbo-critic's design `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-coin-ban.md`). Card [[В-352]]; the main task card [[TK-1125]] is untouched.

Owner words: «ненене. есть монеты в которые в целом нелльзхя заливаться потому что есть риски огромных проскальзываний и неоткрытий и незакрытий по тем ценам по которым нам надо» · «просто ну потому что там мало крутится» · «вот такие монеты мы не торгуем LYNUSDT посмотри они не двигаются там буквально не будет косаря или двух косарей объёма» · titration (21.12, passed on by the coordinator): «Над протитровать как лучше почасовой блок или на основе суточного» (appended to the В-352 card).

## What was built

- `src/wickentry/coinban.rs` — a RULE = (cadence `h` hour | `d` UTC day, lookback `<n>m|h|d`, bar $, optional wake $), written `name=d:7d:2000[:wake]`; `median_usd` (numpy's median of the minutes strictly before the block start; a window the store does not fully hold is NaN = banned), `ban_blocks`, `coin_rows`, `table_text` / `read_table` (`ban.tsv`: line 1 `#rules<TAB>spec...`, then one row per coin and UTC hour: `coin hour utc have med_<L>... prev_hour prev_day <flag per rule>`; a daily rule holds its flag for the 24 hours of its day), `BanCodes::banned(ms, cb)` (an hour outside the table or a coin without a row = banned), `ban_sel` (removes the banned hours' seconds from the arming mask), `cmd_coin_ban` (`alpha-wickentry retune coin-ban --from --to --rules --coins-from`).
- Engine: the cell key `cb` (`Extras.cb`, `src/wickentry/run.rs`; 0 = off, byte-equal by construction: the key is not printed when 0, the arming mask is the shared one) = the k-th rule of the table; `retune run --coin-ban-file ban.tsv` (`retune/driver.rs`: `ArmKey.cb`, `arm_build` applies `ban_sel` right after `sel_mask`, before the range gate, so `sel_s = rg_s + sh_s + arm_s` holds). The old entry engine (`run.rs` `run_inner`) refuses a base with `cb` != 0. Not done: the counters `coin_ban_days` / `coin_ban_seconds` of the critic's § 7 item 6 (they would add book columns and break byte-equality; the refused seconds are returned by `ban_sel` but not yet written anywhere).
- `src/wickentry/coinban_tables.rs` — `alpha-wickentry retune coin-ban-tables --dir <dump> --ban ban.tsv --out`: per book and rule lots, net $, DD $ (the worst month of the book's realised `dd` and of the marked `dd_mtm_close_usd`), lots and net by month, LYN / AKE rows, removed coins, the gate (expected removals by the fill hour against the lots missing in the banned book; every difference its own row); states the number of rows tried.
- Tests: `src/wickentry/coinban_tests.rs` (hand tapes: median, daily and hourly rules, the wake, ex-ante, the table round trip, the store reader, the gate) and `retune/tests.rs::coinban_off_is_bit_equal_and_a_banned_block_arms_nothing` (cb off = the stored cell bit for bit under any table; a rule on a free block = the same fills and counters; a banned block or a coin without a row = no armed second).
- Glue: `tools/p42/tk1125/coin_ban.sh` (build | table | cells | run | tables | cross | equal | fetch), `tools/p42/tk1125/coin_ban_cross.py` (independent numpy recount of every number in `ban.tsv`).

## The rows tried (trials)

17 rules, each on the 4 books (`off` cell 0, `stop` 1001, `c2` 26, `c4` 52): the critic's P `d:7d:2000`, S1 `d:7d:1000`, S2 `d:7d:2000:2000` and the titration cadence {d, h} x lookback {1h, 6h, 24h, 7d} x bar {1000, 2000} without the two that are P and S1 (14 more, named `<cad><lookback>@<bar>`). = 17 rows tried. The reading (better / worse) is the critic's, not this card's.

## Result (21.12, counts only; the reading — which block / lookback is better — is the critic's)

Code head `78cf5978d` (the binary was built from 6a44edbec: the same code, only the two `is_multiple_of` lint fixes differ), binary `alpha-wickentry.6e7f7d6a` on srv (`/data/tk1125/coin-ban-rust/bin`), table `/data/tk1125/coin-ban-rust/table/ban.tsv` (133 coins x 2 088 UTC hours = 277 704 rows, 17 rules; 39 MB, not in git), dump `/data/tk1125/coin-ban-rust/dump` (72 cells, 263 590 lots). Files here: `tables.md` (all 4 books x 18 rows, LYN / AKE, gate), `books.tsv`, `coins.tsv`, `removed.tsv`, `removed-lists.txt`, `gate.tsv`, `gate-diff.tsv`, `summary.txt` (numpy cross).

**Rows tried: 17 rules x 4 books = 68 ban rows (+ 4 no-ban rows).** The 17 rules: P, S1, S2 and cadence {d, h} x lookback {1h, 6h, 24h, 7d} x bar {1 000, 2 000 $} without the two that are P and S1.

1. Tests: CI run 50830800075 (head 6a44edbec): all 12 coinban tests ok, lib 1 794 passed / 0 failed; the one failing test of the srv run (my `cb=4` must-fail line, valid since 32 rules) fixed.
2. Byte-equal: the no-ban cells 0 / 1001 / 26 / 52 of the new dump = the stored site dump, md5 of the rows equal: 4 006 + 3 797 + 4 935 + 4 919 = 17 657 lots.
3. Engine pass: 1 pass, 72 cells, rc 0, wall 58 s (base 26 s for 4 cells; 18x the cells, 2.2x the wall).
4. Cross-check: numpy recount of every number of `ban.tsv` (4 medians, prev hour, prev day, 17 flags per row), 277 704 rows: **0 mismatches**. 210 coin-days have < 7 prior days in the store; the table bans them (critic pools them); his pooled median for none of them is >= 2 000 $. The critic's Python lots / net of P and S1 by book and month (`/data/tk1125/liq-coin-ban/out/detail.tsv`): 32 of 32 cells equal (kept lots, kept net, banned lots, banned net). His S2 (design record): lots removed `off` 816 = 816, `c2` 968 = 968, `c4` 959 = 959; `stop` 770 vs 769 here (one lot is armed on one side of midnight and filled on the other: the gate row `stop S2` "extra in ruled" 1), net removed +3 597 vs +3 571.
5. Gate: `gate.tsv` = lots of the unbanned book whose fill day / hour is banned (the critic's count) against the lots missing in the banned book. P: removed 1 637 / 1 734 / 2 147 / 2 135 (`stop` / `off` / `c2` / `c4`) = the critic's counts. 62 differences in `gate-diff.tsv` (one row each): "missing, not expected" 1 (`stop h1h@1000`), "kept, though expected" 0, "extra in ruled" 61 = 56 on the hourly rules (the ban moves the arming that follows) + 5 on the daily rules, all in the `stop` book (S2, d1h@2000, d6h@1000, d6h@2000, d24h@2000, 1 lot each); every other daily rule x book: 0.

Reference row P (`d:7d:2000`) and the best / worst rows by net $ kept (lots removed in brackets):

| book | none (lots / net $) | P (lots removed, net $ kept, DD real $) | best row | worst row |
|---|---|---|---|---|
| off | 4 006 / 15 338.29 | 1 734, 8 620.31, 1 243.98 (none 2 094.36) | h1h@1000 14 332.91 (37) | P 8 620.31 |
| stop | 3 797 / 9 800.15 | 1 637, 5 220.09, 612.84 (none 661.31) | h1h@1000 8 884.74 (31) | h7d@2000 5 175.80 (1 551) |
| c2 | 4 935 / 5 963.90 | 2 147, 2 979.61, 502.23 (none 690.75) | h1h@2000 5 471.72 (106) | P 2 979.61 |
| c4 | 4 919 / 5 607.58 | 2 135, 3 006.53, 595.01 (none 637.15) | h1h@2000 5 513.35 (100) | P 3 006.53 |

P by month, lots kept Oct / Nov / Dec (none): `off` 822 / 1 095 / 355 (1 695 / 1 411 / 900); `stop` 756 / 1 064 / 340 (1 587 / 1 365 / 845); `c2` 1 002 / 1 363 / 423 (2 132 / 1 739 / 1 064); `c4` 997 / 1 360 / 427 (2 121 / 1 731 / 1 067). Coins removed (touched / removed whole) for P: 79 / 55 on every book; hourly h1h@1000 5 / 0, h6h@1000 26 / 1, h24h@1000 45 / 14, h7d@2000 76 / 52 (`removed.tsv`).

LYN (`off`, none 113 lots, +1 399.09 net; Oct 31 / Nov 24 / Dec 58 lots, Dec +1 474.72): P keeps 55 lots, -75.64 (Dec 0 lots); S1 59, -6.76 (Dec 4); S2 73, -42.19 (Dec 18); h24h@1000 80, +23.24 (Dec 25 lots, +98.88); d24h@1000 103, +1 399.09 -> +1 380.14 (Dec 1 455.78 net kept). October / November LYN lots are untouched by every rule except d1h@2000 (Oct 17 of 31, Nov 20 of 24), d6h@2000 (Nov 16 of 24) and h24h@2000 (Nov 20 of 24); `c4`: d1h@2000 Oct 30 of 51 / Nov 28 of 39, d6h@2000 Nov 22 of 39, h24h@2000 Nov 33 of 39. AKE: the same row in all 18 rows of a book (`off` 189 lots +199.50, `stop` 181 +426.17, `c2` 259 -128.94, `c4` 260 -469.02): no rule bans AKE.

Not done: the counters `coin_ban_days` / `coin_ban_seconds` (critic § 7 item 6) - they would add book columns and break byte-equality; the removed lots per rule are counted in `tables.md` from the two dumps instead.

## Next

1. Critic on the reading: which block (hour / day) and which lookback is better, the "caveat that changes the decision" of the design (53 % of P's lots are in coins whose day before was >= 2 000 $), what the h-rules (5 – 76 coins touched) and the d-rules (52 – 79) say apart. Not the executor's call.
2. Land: this branch is on master 9faf0e5d3 (+ the design record); master moved (fill-realism fix, macd site, tools/land.sh) - merge master first (the no-ban cells must stay equal to the new master's books; the `equal` step compares to `/data/tk1125/retune-site-macd/dump`).
