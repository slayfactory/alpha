# TK-1125: the next extreme as an engine key (`wx`), PS-1495

Executor notes. Gate 2 was 'not passed' by its PS-1495 text. PS-1503 has two halves: 470 of 471 second orders no flight rule acted on, and 30 orders replayed by the verifier. **The second half was passed on 23.12 by the verifier's record (30 of 30), after the money was read** (`docs/research/reviews/tk1125-verifier-2026-12-23-next-extreme.md`). Label by the rule only, no verdict.

## Code

- Key `wx` (`src/wickentry/blow.rs`, `engine.rs`, `run.rs`): absent / 1 = today; 2 = the next extreme alone; 12 = both in turn. Refused unless `bx=2`, against the move, no `b2`, or on another value.
- `wx=12`: the second lots are a set of their own (ledger, average stop, fill cap), taken after the first lots' exits are final; size never above the first lot's; rung 102 in `fills.tsv`.
- `blow-orders.tsv` of a plan with a `wx` cell: `gone` = `passed` / `new blow`, columns `wx_blow_pct`, `wx_way_pct`.
- Tests: hand tapes in `blow_tests.rs` (`wx_*`, `the_key_wx_*`).

## Choices where the text left room

- «A new counted blow» = the quiet-minute rule, armed or not.
- The stop's size formula is that of the engine (`rq=1`: 5 $ / (distance + both fees), at most 500 $).
- `wx=12` second lots do not pool with first lots: else a later wave's first lot would change and gate 1 could not hold.
- Netting (`np=1`) does nothing in these cells: exits tied to the risk are not netted (engine as it is).

## Runs (srv, `/data/tk1125/next-extreme/`)

| script | what |
|---|---|
| `gate.sh` | cells 401 / 421 + `wx=1` against `line-flight/run`, engine's coin list |
| `run.sh` | 6 cells x 4 grids, 538 coins, `blow-elsewhere/ctx`, `topn=0` |
| `walk.sh` | `book walk --cap-own --discard` (tape cap on by default), 5 % then 4 % |
| `tables.sh` | `book flight` over the four grids, output `out/table.tsv`, unread |
| `gate2.py`, `gate2sub.py` | gate 2, order columns only |

Scripts: `tools/p42/tk1125/next-extreme/`. Build: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/next-extreme/alpha-wickentry build`. First run: binary md5 `ac95a0f7` (commit `082802e7e`); re-run `8d332bbe` (`7704838bc`, the log fix): `fills.tsv` byte-equal on the four grids.

- Byte gate: `fills.tsv` and `blow-orders.tsv` of `wx=1` equal cells 401 and 421 on all four grids (`gate.log`).
- Run: 101-108 s a grid. Walk: 312 s (5 %, 16 210 lots), 564 s (4 %). Reader pass for gate 2: about 6 min.

## Gate 1: passed

The first lots of `wx=12` are those of `wx=1` in every field on the four grids and both sources (0 lines on either side). Only the running numbers `ep` / `pos` / `lot` and the order of equal rows differ.

## Gate 2 by the PS-1495 text: not passed (97 % asked); by PS-1503 passed in both halves (the second after the money)

Reader: binary `new-highs/bin/alpha-wickentry.a7f45be3` run by me into `next-extreme/reader/` (its branch was not pushed; its source was read in its worktree). Grid 0, source 5 %, (coin, side, ms of arrival, price). Table `macd-exit/next-extreme-gate2.tsv`.

- All: 726 of our 1 404 sent second orders = 51.7 %; 64.5 % of the reader's 1 125.
- Where no order of ours met a flight rule (no resting order of an older extreme, no rejection): 470 of 471 = 99.8 %.
- Cause: the reader's order is the old rule (`bounce_fill`: taken back on a new extreme in flight). The cell (`bx=2`) is post-only and rests at the old extreme. PS-1495 point 1 says «as in the cell».
- Check on the cell itself (no `wx`): the reader's E0 equals the order of cell 401 in 1 787 of 3 328 = 53.7 %; where the cell's order is plain, 1 684 of 1 709 = 98.5 %.

## Counts

`macd-exit/next-extreme-counts.tsv`: lots per grid and cell, second lots, share of second lots where the way (not the blow) sets the stop.

## Money

`book flight --next-events reader/events.tsv --next-ctx ../blow-elsewhere/ctx` (`tools/p42/tk1125/next-extreme/money.sh`; `book/next.rs`; binary of 649c14252), labels carry `bx2`, so the post-only arrival rule of the site books applies. Tables: `macd-exit/next-extreme-money-{next,deposit,table,kinds}.tsv` (`s5` / `s4` = source 5 % / 4 %). All numbers: a grid's (sum of four grids / 4), measured. Prices: `own print` (the column / row `tape_cap` of the tsv files), `own_cap` (the walk capped at our own side's print), `after_book` (first book after the exit); `model` = the engine's. Worst of those = `own_cap` or `after_book`.

**`own print` is not the walk capped at the tape.** The walk ran with `--cap-own`, so `tape_px` is the last print of our own side itself: one print, no size walked (on `wx2` 29 bps above the price the book gives, the verifier's count). It is a ceiling, not a price of a 500 $ exit: **550, 778, 1 395, 1 530 and 495 $ are a ceiling, not money.** The walk capped at the last print, the first of the three prices of PS-1495 point 6, **was not counted** for these cells. The word does not hang on it (cell 401, 1 669 lots with both: the capped walk is better than the own-side one on 230, equal on 1 435, worse on 4; the verifier's count).

No row of side all / long / short over all lots is above the model. 94 sub-cuts are (book price better than the engine's exit on part of the lots: at the own print on 87 of 112, 791 of 1 492, 820 of 1 127 lots of cell 1401 by exit kind, 7-12 bps mean).

### Source 5 %, every lot taken ($; R = mean a lot; 2.8 SE by coin-day bootstrap, 5 000 draws)

| set, side | lots | model | own print (ceiling) | own_cap | after_book | R at worst (2.8 SE) |
|---|---|---|---|---|---|---|
| wx2 all | 683 | 1085 | 778 | 427 | 451 | 0.146 (0.200) |
| wx2 short (rises) | 362 | 741 | 550 | 393 | 428 | 0.243 (0.239), p 0.0014 |
| wx2 long (falls) | 321 | 344 | 228 | 34 | 24 | 0.028 (0.302) |
| wx12 second all | 322 | 489 | 342 | 176 | 158 | 0.089 (0.308) |
| wx12 second short | 159 | 342 | 272 | 214 | 206 | 0.271 (0.405), p 0.033 |
| wx12 second long | 164 | 147 | 70 | -38 | -49 | -0.087 (0.434) |

- `own_cap`, wx2 shorts: 172 wins of 362, win / loss 1.55, $1.09 a lot, worst -16.4 $. Months Oct / Nov / Dec: +117 / +150 / +126. Without the best coin (BTWUSDT) 263, without ten best 149 (R 0.11, p 0.07), without site waves 353.
- wx2 longs: months +113 / -46 / -33; without ten best -182; worst -30.8 $.
- Second shorts, `after_book`: months +110 / +43 / +53; without ten best -10. Second longs: months +73 / +21 / -143.
- Price step, wx2 all, `own_cap`: <0.01 % 324 $, 0.01-0.03 % 63, 0.03-0.1 % 16, >=0.1 % 23; shorts 299 / 122 / -54 / 26.
- **MAIN** (wx2 on rises, source 5 %): R 0.243 at the worst price, 2.8 SE 0.239 (below 0.4 R), p 0.0014 (passes Holm over two: below 0.025), same sign Oct, Nov, Dec, without the best coin and without the site waves: label by the rule = **candidate** (seen days).

### One 500 $ deposit a grid ($, max drawdown worst of grids, annualised Sharpe), source 5 %

| price | wx1 alone | wx12 (first + second) | wx2 alone | first lots pushed out by the second ones |
|---|---|---|---|---|
| own print (ceiling) | 1395, 131, 7.9 | 1530, 183, 8.3 | 495, 121, 5.3 | 17 lots, +72 $ |
| own_cap | 911, 149, 5.7 | 944, 277, 5.2 | 260, 156, 2.8 | 17 lots, +55 $ |
| after_book | 984, 151, 6.0 | 992, 268, 5.3 | 282, 171, 3.0 | 17 lots, +62 $ |

`own_cap` by side of the same deposit: shorts 411 -> 503, longs 500 -> 441. Source 4 %, `own_cap`: wx1 460 (485), wx12 697 (481), wx2 632 (207); pushed out 44 lots, -19 $.

**PS-1495 point 7, «The second try helps»: not said.** The second lots alone are not above zero by their band: +0.09 R (2.8 SE 0.31) at the worst price, shorts +0.27 (0.40), longs -0.09 (0.43).

**`wx=12` less `wx=1` on one deposit** (own side): +32 $ [-559 .. 528] (the verifier's record; `diff_base` of `next-extreme-money-table.tsv`, row `cut_own`: +33 $ [-573 .. 549]), drawdown 149 -> 277 $: no gain is seen and the drawdown nearly doubles.

PS-1503: the second shorts are above zero at the worst price (206 $), so the `br=w` run it names is due; not started.

### Classes and waves, source 5 %, `own_cap` (R a lot)

| set | ordinary | strong | wild | wild+strong | wave 0 | 1 | 2 | 3+ |
|---|---|---|---|---|---|---|---|---|
| wx2 all | 0.21 | 0.19 | -0.02 | -0.12 | 0.25 | -0.07 | 0.06 | -0.04 |
| wx2 short | 0.33 | 0.17 | -0.20 | 0.11 | 0.28 | 0.10 | 0.17 | 0.20 |
| wx2 long | 0.05 | 0.22 | 0.06 | -0.25 | 0.20 | -0.23 | -0.07 | -0.22 |

Outside `ordinary` and `wave 0` every band is wider than 0.4 R (not decidable).

### Source 4 %, every lot taken

| set, side | lots | own print (ceiling) | own_cap | after_book | R own_cap (2.8 SE) |
|---|---|---|---|---|---|
| wx2 all | 942 | 1495 | 998 | 1070 | 0.240 (0.212) |
| wx2 short | 459 | 687 | 477 | 549 | 0.225 (0.272), p 0.0098 |
| wx2 long | 483 | 808 | 521 | 521 | 0.254 (0.286) |
| wx12 second | 479 | 571 | 386 | 387 | 0.165 (0.294) |

## Not done

PS-1495's `wx=12` by wave (one wave = one trade), waves with both lots stopped, the worst wave, the longest chain of stopped lots, the longest hold, the armed-hours rows. E3 (the other member of the Holm family) is not this task.

## After the merge of master 1cf78b57c

One change in the engine beside the merge: the second order of `wx` starts with no dropped sends of the let-go one (`BlowOrder::drops`, the column `dropped` of master; test `wx_2_the_second_order_does_not_carry_the_dropped_sends_of_the_let_go_one`). Byte gate and the rerun of `wx` 1 / 2 / 12: `tools/p42/tk1125/next-extreme/merged.sh`.

Result (measured 23.12, binary 9759ef42, under `/data/p42-engine.lock`): byte gate equal on four grids (`fills.tsv` and `blow-orders.tsv` of cells 401 / 421 against `line-flight/run`); rerun of all six cells equal on four grids (`fills.tsv` with cells 1401 / 2401, `blow-orders.tsv` without the `dropped` column, `rr-lots.tsv`), so the money above stands.

After the merge of master ae73fe299 (new highs; `newhighs/entries.rs` takes the fields and the pass of `wx`, with no pass = the old way), measured 23.12, binary 815fe70b of 9f2a25379, grid 0: `fills.tsv` of cells 401 / 421 (425 / 660 lines) equal to `line-flight/run`, of cells 1401 / 2401 (685 / 1 849) equal to `run/`. Files kept: `/data/tk1125/next-extreme/gate-merged/` (7 MB); `tools/p42/tk1125/next-extreme/gate_merged.sh`.
