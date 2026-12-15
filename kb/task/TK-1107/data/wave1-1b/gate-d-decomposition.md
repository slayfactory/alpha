# TK-1107 gate, part 4 — the offset at the trigger = book against the tape at its own stamp + the tape move between the stamp and the trigger

Legs at size 500; sign + = worse for us; bps; every cell is a count of legs (k of n) or a median, no mean (owner: «в среднем вообще нахуй забудь слово»). `dev(A)` = book top at tb against the last same-side print ≤ A (the replay's view at the trigger); `dev(tb)` = the same book against the last print ≤ tb; `move` = print(tb) against print(A) (the tape between the snapshot and the trigger). dev(A) = dev(tb) + move to a second-order term, read per leg.

| class | year | n | dev(A) > 20 bps | of those, move > 20 bps | of those, move ≤ 20 bps | dev(tb) > 20 bps | move > 20 bps | move < −20 bps (in our favour) | \|move\| ≤ 5 bps | median dev(A) | median dev(tb) | median move | median age A − tb ms |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| e1 | 2025 | 177 | 8 of 177 | 1 | 7 | 8 of 177 | 1 of 177 | 25 of 177 | 125 of 177 | +2.6 | +3.6 | -0.0 | 33 |
| e1 | 2026 | 256 | 14 of 256 | 0 | 14 | 15 of 256 | 0 of 256 | 38 of 256 | 159 of 256 | +1.8 | +4.2 | -0.0 | 18 |
| e2 | 2025 | 127 | 3 of 127 | 0 | 3 | 5 of 127 | 0 of 127 | 8 of 127 | 93 of 127 | +2.1 | +3.9 | -0.0 | 33 |
| e2 | 2026 | 179 | 4 of 179 | 0 | 4 | 13 of 179 | 0 of 179 | 30 of 179 | 107 of 179 | +2.3 | +4.9 | -0.0 | 17 |
| rt | 2025 | 170 | 40 of 170 | 17 | 23 | 25 of 170 | 17 of 170 | 4 of 170 | 125 of 170 | +6.6 | +5.3 | +0.0 | 25 |
| rt | 2026 | 302 | 121 of 302 | 89 | 32 | 37 of 302 | 89 of 302 | 11 of 302 | 168 of 302 | +11.6 | +5.5 | +0.0 | 16 |
| stop | 2025 | 21 | 0 of 21 | 0 | 0 | 0 of 21 | 0 of 21 | 0 of 21 | 18 of 21 | +2.8 | +3.7 | +0.0 | 25 |
| stop | 2026 | 21 | 1 of 21 | 0 | 1 | 1 of 21 | 0 of 21 | 2 of 21 | 15 of 21 | +3.1 | +3.7 | +0.0 | 21 |
| trail | 2025 | 65 | 13 of 65 | 8 | 5 | 9 of 65 | 8 of 65 | 5 of 65 | 47 of 65 | +3.7 | +3.3 | +0.0 | 33 |
| trail | 2026 | 73 | 22 of 73 | 15 | 7 | 9 of 73 | 16 of 73 | 2 of 73 | 45 of 73 | +7.9 | +6.6 | +0.0 | 15 |

## rt: by the age of the snapshot (A − tb, ms)

| age ms | n | dev(tb) > 20 bps | move > 20 bps | move < −20 bps | \|move\| ≤ 5 bps | median move |
|---|---|---|---|---|---|---|
| (-1.0, 5.0] | 64 | 17 of 64 | 6 of 64 | 6 of 64 | 43 of 64 | +0.0 |
| (5.0, 15.0] | 133 | 21 of 133 | 29 of 133 | 4 of 133 | 85 of 133 | +0.0 |
| (15.0, 30.0] | 154 | 13 of 154 | 45 of 154 | 3 of 154 | 87 of 154 | +0.0 |
| (30.0, 60.0] | 104 | 9 of 104 | 22 of 104 | 1 of 104 | 68 of 104 | +0.0 |
| (60.0, 1000000000.0] | 17 | 2 of 17 | 4 of 17 | 1 of 17 | 10 of 17 | +0.0 |

## trail: by the age of the snapshot (A − tb, ms)

| age ms | n | dev(tb) > 20 bps | move > 20 bps | move < −20 bps | \|move\| ≤ 5 bps | median move |
|---|---|---|---|---|---|---|
| (-1.0, 5.0] | 12 | 5 of 12 | 0 of 12 | 2 of 12 | 7 of 12 | +0.0 |
| (5.0, 15.0] | 33 | 4 of 33 | 9 of 33 | 0 of 33 | 22 of 33 | +0.0 |
| (15.0, 30.0] | 46 | 4 of 46 | 7 of 46 | 3 of 46 | 32 of 46 | +0.0 |
| (30.0, 60.0] | 43 | 5 of 43 | 7 of 43 | 2 of 43 | 28 of 43 | +0.0 |
| (60.0, 1000000000.0] | 4 | 0 of 4 | 1 of 4 | 0 of 4 | 3 of 4 | +2.2 |

## e1: by the age of the snapshot (A − tb, ms)

| age ms | n | dev(tb) > 20 bps | move > 20 bps | move < −20 bps | \|move\| ≤ 5 bps | median move |
|---|---|---|---|---|---|---|
| (-1.0, 5.0] | 40 | 7 of 40 | 0 of 40 | 2 of 40 | 32 of 40 | -0.0 |
| (5.0, 15.0] | 114 | 8 of 114 | 0 of 114 | 15 of 114 | 71 of 114 | -0.0 |
| (15.0, 30.0] | 120 | 5 of 120 | 0 of 120 | 20 of 120 | 78 of 120 | -0.0 |
| (30.0, 60.0] | 141 | 2 of 141 | 1 of 141 | 20 of 141 | 95 of 141 | -0.0 |
| (60.0, 1000000000.0] | 18 | 1 of 18 | 0 of 18 | 6 of 18 | 8 of 18 | -10.7 |
