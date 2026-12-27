# TK-1125: 19 - 25 December 2026 on the repaired post-only rule, the walk held to the tape

Owner: «покажи появились ли сделки после 19 декабря с новыми вводными» · «нужна максимальная правдоподобность движка».

## The result (4 ms, four grids' mean, 500 $ deposit, fixed)

**The week has trades, and on the tape it loses: version 4 (take a third) 11 trades, −10.25 $, largest fall 5.60 % of 500 $,
risk / reward 1.86.** The table made before (walk without a tape after 18.12) said +28.40 $, 3.62 %, 2.42: wrong.

The week alone, on a deposit of its own:

| version | trades | $ | fall % | risk / reward | $ on the old walk |
|---|---|---|---|---|---|
| 1 base | 2 | −0.62 | 1.68 | 0.93 | +12.71 |
| 2 near limit | 2 | −0.93 | 1.72 | 0.89 | +12.40 |
| 3 + still long | 11 | −11.82 | 4.79 | 1.78 | +69.48 |
| 4 take none | 11 | −10.17 | 5.60 | 1.86 | +28.52 |
| 4 take a third | 11 | −10.25 | 5.60 | 1.86 | +28.40 |
| 4 take half | 11 | −10.28 | 5.60 | 1.86 | +28.34 |

1 October - 25 December, one deposit:

| version | trades | $ | fall % | risk / reward | $ on the old walk |
|---|---|---|---|---|---|
| 1 base | 461.25 | 908.31 | 14.20 | 1.49 | 922.07 |
| 2 near limit | 477.00 | 923.03 | 14.40 | 1.48 | 936.79 |
| 3 + still long | 577.50 | 1 243.81 | 16.24 | 1.53 | 1 323.10 |
| 4 take none | 493.75 | 1 327.26 | 9.73 | 1.82 | 1 363.69 |
| 4 take a third | 495.75 | 1 327.93 | 9.50 | 1.80 | 1 364.26 |
| 4 take half | 495.75 | 1 321.44 | 9.54 | 1.54 | 1 357.72 |

One week, 11 trades: no conclusion about the regime from it. Tables: `open-week/versions-*.tsv`, `months-*.tsv` (`-old-walk` = before
the fix); the 11 trades of version 4 (grid 0, times GMT+4) `open-week/trades-v4-week.tsv` (on grid 0: −10.18 $ against +28.35).

TAKEUSDT of 20.12 had no stored book at its exit: the reading charges it the model less the mean of the worst quarter of the gaps of the
exits that have a book (its volume band, over the lots read together; `book/flight.rs`). The table has it at −1.96 $ (100 bps); the site, which pools other lots, at −3.07 $ (142 bps), so the week on grid 0
is −11.29 $ there.

## The cause

`book walk` read no tape after 18.12 (`LAST_TAPE_DAY`, `src/wickentry/book/walk.rs`) and passed **silently**: 0 of 478 walked rows of
19 - 25.12 had a print at the exit, so a stale book paid what the tape no longer did (MANTRAUSDT 24.12 08:00:10: +20.94 $ instead of
+2.95). Fixed: the last day is 25.12, and an exit after it or without its day's tape file stops the walk with the coin and the day
(two tests). `t3/tk1125-tape-day` (from master, CI green, `b633e0064`); the same two commits on `t3/tk1125-site-sets`, where the
site's `--quotes` walk lives.

**Gate:** the walk of 1.10 - 25.12 made again: the 17 430 rows entered to 18.12 byte-equal to the earlier walk; all 478 rows of the
week now carry `tape_px`. The engine and the lots are unchanged.

Other day guards on the way of the two chains:

| guard | hit |
|---|---|
| `book/walk.rs` `LAST_TAPE_DAY` | **yes**: the week of chain A and of version 1's book; not August - September (days before it) |
| the site's `alpha-wickentry-q` (the same `walk.rs`) | **yes** for a December-to-25 feed: feed it with the fixed build (below) |
| `book line` defaults 10-01 .. 12-18 (`book/mod.rs:996`) | no: not on the chains |
| `book newdays::locked` (`newdays.rs:118`; `riskset` row, `stepchange`) | no: none of these commands runs |
| `looks/src/riskset/mod.rs` `--from / --to` defaults | no: the reader uses its `lots` and `money` modules only |
| stop news, crossed list | no day guard (the last day comes from the rows / the range) |

**August - September (sealed, `aug-sep.md`):** walked again with the fixed binary: byte-equal to the sealed walk; 17 330 rows, 17 330
with `tape_px`. Nothing else of it was read.

## Version 1 on the site, 19 - 25.12 (prepared, not uploaded)

Walked again the same way. The week of its four books, $ (8 lots), old → new: `f1` +50.84 → −2.48; `f2` +100.98 → −5.53; `r1`
+273.81 → −21.90; `r2` +1 169.13 → −218.17. Corrected files: srv `/data/tk1125/week1225/v1-fix/{f1,f2,r1/last,r2/last}/` (11 MB).

Gate on 1.10 - 18.12: the walk rows of `f1` / `f2` are byte-equal. Their `lots.tsv` differ in 15 rows, all without a walked exit
(`exit_known` 0): such a lot is charged the mean gap of the unknown exits over all lots, 102.5 → 103.9 bps with the week priced on the
tape (the seen lots' total −5.0 $ in `f1`, −9.7 $ in `f2`). `r1` / `r2` size by the deposit, so every size moves with that (at most
7 $ a lot).

## Binaries and commands

| sha256 | binary |
|---|---|
| `b971639ee1942ab46639de29fa45ae41c53e33a1894ea1742390d3ba91d6c1d5` | fixed walk, from `t3/tk1125-tape-day` (the re-walks) |
| `70b4af24c6f9032a8aa2b0b15bc0e7944c552a330a514041a571f0c11542a709` | fixed walk with `--quotes`, from `t3/tk1125-site-sets` (the listing; the coming feed) |

`tools/p42/tk1125/exam/srv.sh chain A` (engine, crossed list, stop news, gate: the December lots of 1 - 18.12 equal to H-621's, walk,
tables), then `rewalk.sh a | list | b | v1`, `trades.py`. Work on srv in `/tmp/tk1125-exam`, `/tmp/tk1125-walk` (RAM).

## The same on the final crossed list (quote or seen): the numbers to quote

`srv.sh final A`: list 1 has 12 sends for December (the first list had none), the second pass adds none. Gate: the December lots of
1 - 18.12 equal to H-621's final-list lots, the walked rows to 18.12 too (11 572, none gone, none extra).

**The week 19 - 25.12 is unchanged in every version** (version 4 a third: −10.25 $, 5.60 %, 1.86, 11 trades). 1 October - 25 December,
one deposit:

| version | trades | $ | fall % | risk / reward | first list: trades, $, fall %, r/r |
|---|---|---|---|---|---|
| 1 base | 455.25 | 909.83 | 14.20 | 1.49 | 461.25, 908.31, 14.20, 1.49 |
| 2 near limit | 467.00 | 957.78 | 14.40 | 1.51 | 477.00, 923.03, 14.40, 1.48 |
| 3 + still long | 566.50 | 1 277.99 | 16.24 | 1.56 | 577.50, 1 243.81, 16.24, 1.53 |
| 4 take none | 482.75 | 1 366.72 | 9.78 | 1.88 | 493.75, 1 327.26, 9.73, 1.82 |
| 4 take a third | 484.75 | 1 365.86 | 9.67 | 1.87 | 495.75, 1 327.93, 9.50, 1.80 |
| 4 take half | 484.75 | 1 358.60 | 9.68 | 1.59 | 495.75, 1 321.44, 9.54, 1.54 |

Tables: `open-week/*-final-list.tsv`.
