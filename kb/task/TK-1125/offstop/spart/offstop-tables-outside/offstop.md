# TK-1125 OFF + tight stop vs MACD: offstop-tables

Drop day 2026-12-31 = day index 91 of the path that starts 2026-10-01 (an index outside the path leaves every path whole: the `x_*` columns then equal the full path).

Pairs by reference kind (`pair_plan`, amendment 3): off = every row against OFF, macd = OFF + stop against each MACD row without a stop, twin / off_stop / s_star = each MACD + stop row against its no-stop twin, OFF + the same stop and S* (ihs=0.1;sg=10).

| host | cells | pairs | off | macd | twin | off_stop | s_star | max abs(calmar - calmar_days) |
|---|---|---|---|---|---|---|---|---|
| H-J | 148 | 960 | 144 | 768 | 16 | 16 | 16 | 0.0000 |
| H-H | 148 | 960 | 144 | 768 | 16 | 16 | 16 | 0.0000 |
