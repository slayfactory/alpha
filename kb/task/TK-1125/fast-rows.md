# TK-1125: a row of the doubled set in seconds (the lots' table and `alpha-rows`)

Owner: «почему так много времени тратится? можно ли то что делается ускорить кратно? заебался ждать всего».

A row is a replay of the filled orders with sizes and a brake. Each lot's outcome is now written once into a table (`alpha-look assembly --sticks double-dump`), and `alpha-rows` (`looks/lots`, no dependency on `alpha`) replays any row from it. `looks/src/assembly/rows/sticks/double.rs` stays the source of truth of what a row is.

## The table
One `lots-<range>-<flight>ms.tsv.zst` a range and flight, a row per filled order of each stream (version 4 with the still line; S; the still sticks c; sticks filled up to 60 ms): coin, side, send / arrive / fill ms, version 4's size, entry, the take's price and share with the prints that fill it, the exit with the limit at the stop and with the market at once (ms, net). For version 4 also what a larger order meets: the most $ the tape could fill and the walk of the exit's book by size (every 25 $ to 1 000, every 250 to 2 000, and x 1, 1.5, 2 exactly).

Any order size is recomputed from the prints (exact); only the walk's surcharge of a larger order is interpolated. Orders that did not fill are not stored: no row reads them.

## A row
`[name:] [v4|set|d4|dc|f] key=value ...` (`looks/lots/src/spec.rs`): `streams=`, `life=`, `room=`, `caps=S,c`, `big=` `under=` `bigmax=`, `brake=`, `marks=`, `coin=hours,$`, `stop=limit|now`, `road=3|4|life:0.6`, `missed=` (% of fast winners), `first=` (ms of fills missed), `drop=`.

`caps=` cuts after the brake's share, as item 9 is written; the critic's row «f, still sticks at most 250 $» 9 698 | 2 161 cut before it, `f caps=none,250` gives 9 862 | 2 197.

A value the tables do not hold is an error that names the key: `big=` 0.01 - 4 in steps of 0.01, `life=` 1 - 60, `first=` 0 - 60, `missed=` 0 - 100, `under=` over 0 up to 100 (with `big=` and the brake only), `$` over 0 or `none`, `coin=` hours 1 - 10 000 and a $ of 0 or under, `road=3|4|6|8|life:0..100`, `drop=` a coin some table holds, `life=` / `caps=` only with sticks, a key once; `judge=send|fill`, `apart=on|off` (sticks only); `caps=S,c` only with still sticks in the row; a name before `:` that begins with a preset's (`f, wide`) only with that preset after it. Printed per range and for all ranges together: fall $ and % of 500, bad case (per range only), risk-reward, $, lots, won %, the same by month (GMT+4 by entry) and by side, the worst five lots.

`resting=on` (default off): every sent order holds its room and coin; needs the `sends-` table of the flight, `judge=send`, `apart=on`, `road=3|4|6|8`, and no `missed=`, `first=`, `cut=` or `blind=drop`; `rests=refuse` (default) or `cancel` (`TK-1125/robot-room.md`).

## Gate
`alpha-rows --gate`: version 4, D4, f at 4 ms against `double-set.md` ($ within 0.2 %, falls and bad cases within 0.05 points).

## Walls (srv)

Measured 30.12, 8 cores, February - July with 1 October - 18 December.

| what | wall | asked |
|---|---|---|
| one row, 4 ms | 5.2 s (7.9 s with the dump running beside) | 60 s |
| one row, as in life | 10.7 s | 60 s |
| ten rows of `ten.rows` in one call | 76 s (dump running beside) | 180 s |
| `alpha-rows` built from cold | 41 s (149 s while it compiled zstd itself, then dropped) | 60 s |
| the gate and the 44 rows of `first.rows` | 339 s | - |
| the dump, once: October - December, four flights | 763 s | - |
| the dump, once: February - July, 4 + 3 ms / 6 + 8 ms | 1 282 / 1 410 s | - |

## The gate's result
4 ms, `--gate`: all six cells met ($ 4 362.2 | 1 366.0, 10 000.2 | 2 076.9, 10 686.6 | 2 255.5; falls and bad cases equal at two digits). The same three rows at 3 ms and as in life 0.6 / 1.5 against `double-set/join/join-roads-{fj,oct}.tsv`: $ within 0.03 %, falls and bad cases within 0.00 points.

The base of the owner's «ускорить кратно» is not one row: 3 726 s was the reader's `cap` stage on February - July alone - two rows, four roads, two stresses and the plain larger orders, twelve readings (`capfj.log`). Twelve readings here are about 90 s on both ranges (model, from 339 s for 44 rows and the gate): about **40 times** a reading (model). The wall a row is 5.2 s (measured, 4 ms).

## Independent numbers beyond the gate
The verifier (`docs/research/reviews/tk1125-verifier-2026-12-30-fast-rows.md`): two sources apart from the program - the critic's own reader and the verifier's replay written from the rule over the same tables (the same $ to 0.1 on every row tried at 4 ms). February - July | 1 October - 18 December, $, 4 ms unless said.

| row | program | independent |
|---|---|---|
| f, sticks at most 300 $ | 9 324.2 \| 2 016.8, falls 8.58 \| 7.75, bad cases 8.58 \| 8.14 | 9 324 \| 2 017, the same (reader, item 9) |
| f, sticks at most 250 $ | 8 786.4 \| 1 953.2, 8.23 \| 7.84, 8.23 \| 8.18 | 8 786 \| 1 953, the same (reader) |
| f, life 10 / 30 / 40 / 60 ms | 10 418.0 / 10 754.1 / 10 824.4 / 10 840.6 \| 2 103.1 / 2 285.7 / 2 344.3 / 2 371.5 | 10 418 / 10 754 / 10 824 / 10 841 \| 2 103 / 2 286 / 2 344 / 2 372 (critic) |
| D4, life 40 ms | 10 134.2 \| 2 233.7, the fall of October - December 5.80 | 10 154 \| 2 234, 5.80 (critic) |
| f, order x 3; x 4 (October - December) | 10 801.6 \| 2 308.9; 2 336.1 | 10 802 \| 2 309; 2 336 (critic) |
| d c; e | 9 929.3 \| 1 950.8; 10 525.4 \| 2 133.8 | 9 929 \| 1 951; 10 525 \| 2 134 (reader) |
| first ms missed: version 4; f | 3 437.2 \| 701.7; 9 050.0 \| 1 367.5 | 3 437 \| 702; 9 050 \| 1 367 (reader) |
| half of the fast winners missed, October - December: version 4; f | 657.4; 634.8 | 657; 635 (reader) |
| every stop at once: version 4 | 3 907.7 \| 1 104.5 | 3 909 \| 1 105 (critic) |
| the sticks' stops at once, version 4 with its limit (the replay) | 9 632.7 \| 1 502.1 | 9 633 \| 1 502 (critic) |
| every order at 6 ms, October - December: version 4, D4, f | 839.5, 1 068.8, 1 104.0 | 840, 1 069, 1 104 (critic) |
| every order at 8 ms, October - December | 684.7, 627.6, 660.2 | 685, 628, 660 (critic) |
| news + 3 ms, October - December (60 draws) | 934.5, 1 238.1, 1 272.0 | 951, 1 223, 1 272 (critic, 24 - 40 draws) |

`first.tsv` against `join-roads-*.tsv` (3 ms, as in life 0.6 and 1.5; version 4, D4, f; all, long, short): 54 rows, $ within 0.08 %, falls, bad cases, risk-reward and won % equal; against `months-4ms.tsv`: 116 months, equal to its rounding. As in life with the 40 ms life has no independent number. The 20 $ of D4 against the critic (10 134 | 10 154, the same at 20 ms of life) were not found in the critic's reader; `double.rs`, the program and the replay give 10 000.

## Where it is
- Tables (11 MB, in memory, lost on a reboot of srv): `/dev/shm/tk1125-rows/tables`; the program, `/dev/shm/tk1125-rows/bin/alpha-rows.93ef1d7aa`: it refuses the above and judges the room and «one lot a coin and side» at the send (`judge=fill` = the stored reader's, at the fill; `apart=off` = version 4 goes beside its coin's stick; `--extra` = the longest losing run, $ without the ten best sticks and without the best coin, the most out); every row name ends with `[send]` or `[fill]`.
- The first rows (items 11 - 12 of `double-set.md`, not judged): `fast-rows/first.tsv`, its rows `tools/p42/tk1125/fast-rows/first.rows`.
- Glue: `tools/p42/tk1125/fast-rows/` (`send.sh` from the PC; `dump.sh`, `run-dump.sh`, `cold.sh`, `look.sh`, `recheck.sh`, `check.sh` on srv).
- After the verifier's first list the `--gate` and the first rows of the new program were `first.tsv` byte for byte (3 616 lines); after the three refusals the gate and one row again. `check.sh` runs clippy and the tests of `alpha-rows` alone before CI.

## What differs from the brief and from the reader
- No `$` at 25 - 1 000 $ a lot: the table keeps the prints and the exits, so any size is recomputed; only the walk of a larger order is interpolated.
- Orders that did not fill are not stored.
- Over ranges together (`all ranges`) the brake starts anew at each range and no bad case is printed.
- The reader's plain larger order beside a row, its paired share, losing run and money out over 500 $ are not computed.
- The dump was built and run in this task's own `/dev/shm` copy of the parent's warm target: the shared warm build is on `/`, which had 268 MB free.
