# TK-1107 gate, part 4 — the offset at the trigger = book against the tape at its own stamp + the tape move between the stamp and the trigger

Legs at size 500; sign + = worse for us; bps. `dev(A)` = book top at tb against the last same-side print ≤ A (the replay's view at the trigger); `dev(tb)` = the same book against the last print ≤ tb; `move` = print(tb) against print(A) (the tape between the snapshot and the trigger). dev(A) = dev(tb) + move (to a second-order term).

| class | year | n | mean dev(A) | mean dev(tb) | mean move tb→A | median dev(A) | median dev(tb) | median move | share legs with move > 20 bps | median age A − tb ms |
|---|---|---|---|---|---|---|---|---|---|---|
| e1 | 2025 | 177 | -2.2 | +6.5 | -8.7 | +2.6 | +3.6 | -0.0 | 1 % | 33 |
| e1 | 2026 | 256 | -2.2 | +6.6 | -8.8 | +1.8 | +4.2 | -0.0 | 0 % | 18 |
| e2 | 2025 | 127 | +2.2 | +6.5 | -4.3 | +2.1 | +3.9 | -0.0 | 0 % | 33 |
| e2 | 2026 | 179 | -1.5 | +7.2 | -8.7 | +2.3 | +4.9 | -0.0 | 0 % | 17 |
| rt | 2025 | 170 | +17.1 | +9.6 | +7.5 | +6.6 | +5.3 | +0.0 | 10 % | 25 |
| rt | 2026 | 302 | +28.0 | +9.2 | +18.9 | +11.6 | +5.5 | +0.0 | 29 % | 16 |
| stop | 2025 | 21 | +3.2 | +4.4 | -1.2 | +2.8 | +3.7 | +0.0 | 0 % | 25 |
| stop | 2026 | 21 | -7.0 | +5.3 | -12.3 | +3.1 | +3.7 | +0.0 | 0 % | 21 |
| trail | 2025 | 65 | +25.6 | +14.5 | +11.1 | +3.7 | +3.3 | +0.0 | 12 % | 33 |
| trail | 2026 | 73 | +36.6 | +10.4 | +26.2 | +7.9 | +6.6 | +0.0 | 22 % | 15 |

## rt: by the age of the snapshot (A − tb, ms)

| age ms | n | mean dev(tb) | mean move tb→A | median move | share move > 20 bps |
|---|---|---|---|---|---|
| (-1.0, 5.0] | 64 | +14.6 | +1.5 | +0.0 | 9 % |
| (5.0, 15.0] | 133 | +10.3 | +17.2 | +0.0 | 22 % |
| (15.0, 30.0] | 154 | +7.6 | +17.7 | +0.0 | 29 % |
| (30.0, 60.0] | 104 | +7.6 | +14.7 | +0.0 | 21 % |
| (60.0, 1000000000.0] | 17 | +7.6 | +19.8 | +0.0 | 24 % |

## trail: by the age of the snapshot (A − tb, ms)

| age ms | n | mean dev(tb) | mean move tb→A | median move | share move > 20 bps |
|---|---|---|---|---|---|
| (-1.0, 5.0] | 12 | +32.4 | -7.3 | +0.0 | 0 % |
| (5.0, 15.0] | 33 | +11.3 | +35.4 | +0.0 | 27 % |
| (15.0, 30.0] | 46 | +10.5 | +14.7 | +0.0 | 15 % |
| (30.0, 60.0] | 43 | +14.6 | +17.7 | +0.0 | 16 % |
| (60.0, 1000000000.0] | 4 | -41.6 | +28.5 | +2.2 | 25 % |

## e1: by the age of the snapshot (A − tb, ms)

| age ms | n | mean dev(tb) | mean move tb→A | median move | share move > 20 bps |
|---|---|---|---|---|---|
| (-1.0, 5.0] | 40 | +12.9 | -3.4 | -0.0 | 0 % |
| (5.0, 15.0] | 114 | +7.2 | -7.5 | -0.0 | 0 % |
| (15.0, 30.0] | 120 | +5.8 | -11.4 | -0.0 | 0 % |
| (30.0, 60.0] | 141 | +5.1 | -7.3 | -0.0 | 1 % |
| (60.0, 1000000000.0] | 18 | +4.8 | -22.4 | -10.7 | 0 % |
