# TK-1125: a row of the doubled set in seconds (the lots' table and `alpha-rows`)

Owner: «почему так много времени тратится? можно ли то что делается ускорить кратно? заебался ждать всего».

A row is a replay of the filled orders with sizes and a brake. Each lot's outcome is now written once into a table (`alpha-look assembly --sticks double-dump`), and `alpha-rows` (`looks/lots`, no dependency on `alpha`) replays any row from it. `looks/src/assembly/rows/sticks/double.rs` stays the source of truth of what a row is.

## The table
One `lots-<range>-<flight>ms.tsv.zst` a range and flight, a row per filled order of each stream (version 4 with the still line; S; the still sticks c; sticks filled up to 60 ms): coin, side, send / arrive / fill ms, version 4's size, entry, the take's price and share with the prints that fill it, the exit with the limit at the stop and with the market at once (ms, net). For version 4 also what a larger order meets: the most $ the tape could fill and the walk of the exit's book by size (every 25 $ to 1 000, every 250 to 2 000, and x 1, 1.5, 2 exactly).

Any order size is recomputed from the prints (exact); only the walk's surcharge of a larger order is interpolated. Orders that did not fill are not stored: no row reads them.

## A row
`[name:] [v4|set|d4|dc|f] key=value ...` (`looks/lots/src/spec.rs`): `streams=`, `life=`, `room=`, `caps=S,c`, `big=` `under=` `bigmax=`, `brake=`, `marks=`, `coin=hours,$`, `stop=limit|now`, `road=3|4|life:0.6`, `missed=` (% of fast winners), `first=` (ms of fills missed), `drop=`. Printed per range and for all ranges together: fall $ and % of 500, bad case (per range only), risk-reward, $, lots, won %, the same by month (GMT+4 by entry) and by side, the worst five lots.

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

## Where it is
- Tables (11 MB, in memory, lost on a reboot of srv): `/dev/shm/tk1125-rows/tables`; the program `/dev/shm/tk1125-rows/bin/alpha-rows`.
- The first rows (items 11 - 12 of `double-set.md`, not judged): `fast-rows/first.tsv`, its rows `tools/p42/tk1125/fast-rows/first.rows`.
- Glue: `tools/p42/tk1125/fast-rows/` (`send.sh` from the PC; `dump.sh`, `run-dump.sh`, `cold.sh`, `look.sh` on srv).

## What differs from the brief and from the reader
- No `$` at 25 - 1 000 $ a lot: the table keeps the prints and the exits, so any size is recomputed; only the walk of a larger order is interpolated.
- Orders that did not fill are not stored.
- Over ranges together (`all ranges`) the brake starts anew at each range and no bad case is printed.
- The reader's plain larger order beside a row, its paired share, losing run and money out over 500 $ are not computed.
- The dump was built and run in this task's own `/dev/shm` copy of the parent's warm target: the shared warm build is on `/`, which had 268 MB free.
