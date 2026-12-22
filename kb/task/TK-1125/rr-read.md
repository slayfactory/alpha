# TK-1125: the risk run through the real book (`book walk` / `book read`) - task for a fresh executor

Not started (22.12). The executor of the book reader ended at 362k context and wrote this instead. Branch `t3/tk1125-rr-read`, from `3e7a7eb4c` (head of `t3/tk1125-book-rust`: CI green; without flags `walk`, `moments`, their summary and the 9 `read` files are byte-equal to the previous binary on the distance run). Type: edit. Split: none, one module (`src/wickentry/book`). Speed: base 6.0 s the distance walk (measured); lever: the walk is made once, all tables from it.

Owner words: «соответствующий риску профит должен быть» · «чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток» · «лонги надо отделить от шортов» · «все долэно быть на раст за исключением мелких скриптов который не влияют ни на что» · «сразу для стаканов супер турбо ускорение иначе нет смысла никакого».

## Items (coordinator, 22.12)

1. Verifier's record on the risk-reward keys: (a) exits with `how` 34 (`HOW_RR_TGT`, the resting target) are resting exits like 0 and 21: maker fee, filled by the queue rule of the ladder's take, never a taker walk; (b) the halves of the forms `h` and `rp` are exits of their own: own time, price, size, fee; the lot's R = sum of its parts; (c) hand cases for both: a target reached -> maker price and fee; half at the target + rest at the stop -> two exits, R by hand. Check on `/data/tk1125/risk-reward/out-gate` (cell `blow-t-s1-k2-q1`; a new gate output with a new binary replaces it later, same columns). Report: the number of `how` 34 exits read as resting and how many of them the book would NOT have filled at that price. Position size = 500 $ x 1 % / (stop + both fees) (about 477 $ at a 1 % stop): take it from the lots table, never compute it again.
2. The protocol is `kb/task/TK-1125/macd-exit/risk-reward-prereg.md` § 3 - § 5 (master), keys `kb/task/TK-1125/risk-reward-keys.md` (`t3/tk1125-risk-reward`); 304 cells x 4 grids; tables `rr-positions.tsv`, `rr-lots.tsv`, `rr-cells.tsv`, fills with sizes. Look first what is there already. Accounts `planned` and `capped` at real prices: one deposit of 500 $, positions in time order take the planned size or what is left, refused and cut ones counted (the engine's rule, `src/wickentry/riskexit.rs`); the same choice of positions as the engine's `capped`, with a test.
3. R of a position = $ / its planned loss; mean win / mean loss in $ and in R; share of wins; losers at -1 R or worse / -1 ... -0.5 / better; winners 0-1 / 1-2 / 2-3 / 3-5 / above 5; loss at the stop in % of the deposit, mean and worst, model and real (gate (d)).
4. Paired differences of two cells on the `planned` account (`s - b`): $ with band and 2.8 SE, the number of trades that differ, the four lines of MAIN 1 (stops at -1 R that became smaller; breaks in plus below +1 R that `s` holds; winners of 1 R and more shaken out; the rest). Trades >= 3 R in `b` cut below 1 R by `s`: count and $.
5. MAIN 3: wins against the share needed, (1 + a) / (3 + a - w), a and w measured.
6. Band: 3-day blocks, four grids inside a block, 4 000 draws; widened band by sup-t over all cells and sides (`--sup-t`).
7. Months GMT+4; without the best 3 coins; the ten best as a share and the rest without them; drawdown; МПП / МПУ in R; seconds in minus if the engine's tables carry them (say if not).
8. Output `.tsv` plus one `read.md`; longs, shorts, all in every table. Gate: at model prices `planned` and `capped` sums equal the engine's `rr-cells.tsv` for the cells of `/data/tk1125/risk-reward/out-gate/`. No dollar of the registered run is needed. Final report at most 5 lines by number.

## What is there

- Code: `walk.rs` (lots from a fills table, exit walk, `--entry taker`, `--risk`, `--exit-deeper`), `read.rs` (trades = positions and first lots, one 500 $ deposit, bands `boot` / `sup_t`, months, tails), `taker.rs`; card `kb/task/TK-1125/book-reader.md`. `Lot::maker_exit()` is the one place that says which `how` is resting (0, and 21 without taker entries): item 1a starts there. A lot's size is read from a column `size_usd`.
- `rr-lots.tsv` columns: `cell phase job coin pos sd rung t_in_ms t_out_ms end r_pct size_usd net_pct net_r mfe_r mae_r net_usd` (no `lot`, `how`, `p_in`, `p_out`: the fills table has them). `rr-positions.tsv` adds `side, lots, loss_at_stop_dep_pct, granted, t_m1_ms ... t_p3_ms`.
- Build: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/book-rust/alpha-wickentry build` (srv; no Rust build on the PC). Store `/data/tk1125/book-store` (13 GB, keep under 15, at least 20 GB free). Key: environment only (`set -a; . /root/.chft.env`), never printed. No `pkill`; delete only own files.

## Walk (`book walk` on the exits tied to the risk, branch `t3/tk1125-rr-walk`, 22.12)

Code: `src/wickentry/book/walk.rs`, `moments.rs`, tests `walk_rr_tests.rs`. Binary srv `/data/tk1125/rr-walk/alpha-wickentry`, md5 987a1a13b2791984609257d59246e415 (code of 584fd83a4; later commits touch tests and this card).

**Gap, to close before the registered run: the engine writes no parts.** `fills.tsv` keeps a half (`h`, `rp`) or a target split by the volume cap as ONE row: `p_out` and `net_bps` are the blend, `how` and `t_out` the last piece's. A maker part and a taker part cannot be separated from that row (one equation, two prices, no time of the first part). Such a lot is seen by its fee (strictly between 2 x 1.4 and 1.4 + 3.5 bps, in a cell with a `how` 34 .. 39), gets status `mixed`, has no real price, is counted as an unknown exit. The summary line names both parts (`exits through the book N, no known book M (x %): a no book, b left in parts`), and «NO real-book result for this cell» is printed only above 5 % unknown, mixed included (below it, the count). So today the `h` and `rp` cells have no real-book number, and a `t` / `m` cell with a capped target that then stopped has `mixed` lots (3 of 397 in the trial). A split with both pieces resting is exact as it is (both maker).

What the engine has to write (`riskexit::walk` must keep the half's print, `engine.rs::cap_exit` its pieces, `retune/driver.rs::write_dump` the file): `fills-parts.tsv` beside `fills.tsv`, the same key and columns it reads (`cell phase job coin pos lot sd rung t_in_ms p_in t_out_ms p_out how net_bps net_usd`) plus `size_usd`, one row per part (`net_bps` with both fees), for every lot that left in more than one. `book walk` reads it by itself: the parts replace the lot's row. The run stops (rc 1) if the file has no `size_usd` column, or if the parts do not make up the lot's size, $ or blended `p_out` (size-weighted, relative 1e-9). The new engine's other files stay as they are.

**`how` of the risk forms**

| `how` | exit | end |
|---|---|---|
| 34 | target (also the resting half) | resting: maker 1.4, `p_out`, never walked |
| 35 | target already through when its order arrived | taker |
| 36 / 37 / 38 | MACD break in minus / after the touch / weak bars | taker |
| 30 | `b`: break in plus | taker |
| 4 / 39 | stop / moved stop (breakeven, step) | taker |
| 3 | end of tape | taker |

**Output.** One row per lot, or per part; the parts of a lot come together by `(file, cell, phase, job, coin, pos, lot)` and the lot's $ is the sum over its rows (`real_net_usd` where `walked`, `net_usd` where `maker`). Size is the table's (`size_usd` of a part; else `net_usd / net_bps`), never computed again: run without `--risk`. In a pass with risk codes two columns are appended: `tgt_rest_bps` (best price of the side the target rests on, ask for a long, beyond the target; negative = short of it) and `tgt_take_bps` (the other side). No result changes by them.

**Item 4, read with care.** The book at the fill's millisecond mostly has not yet received the sweep that filled the target (depth messages are batched). Trial, cell 9012, targets with the resting side short of the price (by more than 1e-6 bps): 132 of 147 at the fill ms, 65 at +100 ms, 60 at +1 s; `tgt_rest_bps` p10 / p50 / p90 = -115 / -22 / -0.3. Neither count proves a target unfilled: the engine fills by a print strictly beyond the level.

**Byte equality** (keys without the new codes): `book walk --fills <keep-distance/prereg/p{0,250,500,750}/fills.tsv> --cells 6100,…,6113 --store /data/tk1125/book-store` gives md5 c8da088de35e09a97b872cd88aa00cf8, equal to the stored `keep-distance/read/walk.tsv`; wall 5.7 s (base 6.0 s). The printed summary differs by one line: the count of lots priced after a chain break is now printed always, 0 included.

**Trial** on `/data/tk1125/risk-reward/out-gate` (new-binary output, `fills.tsv` md5 fcd54095f140a17ab46e7e046809ebd0), cells 9008 - 9013 (`-p-` / `-q-` of `s2-s1-w0-n0-p0`, `b2-s1`, `t-s1-k2-q1`): 2 382 lots, 628 exit moments, 0.7 s. `how` 34 read as resting: 147 in 9012 and 147 in 9013. Exits with no known book: 1.8 % (9008 / 9009), 2.0 % (9010 / 9011), 2.8 % (9012 / 9013), all frozen feeds. No `h` cell in the gate output: not tried. No sum of this trial is a result.

**Full run** (after the four engine grids; store 13 GB before it, keep under 15):

```
set -a; . /root/.chft.env; set +a
R=/data/tk1125/risk-reward/run
/data/tk1125/rr-walk/alpha-wickentry book walk --fills $R/p0/fills.tsv $R/p250/fills.tsv $R/p500/fills.tsv $R/p750/fills.tsv --store /data/tk1125/book-store --out /data/tk1125/rr-walk/walk-rr.tsv
```

**Store (the verifier's R4).** The full walk of the four grids needs about 1 000 new coin-hours; the store limit is raised on purpose from 15 to **20 GB**, with 20 GB of disk free or more.

Binary with the verifier's R2, R3, R5, R6 (branch `t3/tk1125-rr-walk-2`): srv `/data/tk1125/rr-walk/alpha-wickentry-2`, md5 cc6b5d7455d38a584bfab3564f370dfc. Distance walk byte-equal (md5 c8da088de35e09a97b872cd88aa00cf8, 8.3 s on 2 threads beside the registered run). On `run/p0`: cell 19 (MAIN 3) 147 targets, 132 short at the fill, unknown 4.00 %; cell 3 (`blow-t-s1-k1-q1`) unknown 5.21 %, both equal to the verifier's counts.
