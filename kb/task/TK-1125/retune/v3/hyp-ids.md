# TK-1125 retune v3: the hypothesis-bank ids the critic re-reads after the run (F8, SPEC § 6.5 d)

Source: `python tools/chron.py hyp list --json -n 0`, rows with task TK-1125, read 20.12.2026 (all status «не ясно»).

| id | what | protocol / log |
|---|---|---|
| H-454 | trend filter C1s | PS-1428, L-1030 |
| H-455 | trend filter C2s | PS-1428, L-1030 |
| H-456 | trend filter C3s | PS-1428, L-1030 |
| H-457 | trend filter C4s | PS-1428, L-1030 |
| H-458 | trend filter C8s | PS-1428, L-1030 |
| H-459 | trend filter C8qs | PS-1428, L-1030 |
| H-460 | K1 centre drift | PS-1428, L-1030 |
| H-461 | K2 centre displacement | PS-1428, L-1030 |
| H-462 | flat-spike size FS1 | PS-1431, L-1033, L-1034 |
| H-463 | flat-spike size FS2 | PS-1431, L-1033, L-1034 |
| H-464 | flat-spike size FS3 | PS-1431, L-1033, L-1034 |

These rules are outside the 20 axes of the grid. **The check-month number that bears on each hypothesis** (named now, computed after the look, a reducer, no run): the net $ and the count of the fills that the rule would skip (a filter) or size up (FS) per check month under the carried cell, beside the carried cell's own month number.

No bank row exists for the other wick-family results (exit T1, depth stop, latency, coin levers, one position, per-coin v6): the registration adds rows with `chron.py hyp add` or cites their PS / L ids; the critic names which.
