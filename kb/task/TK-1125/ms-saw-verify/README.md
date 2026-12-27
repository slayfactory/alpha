# The verifier's own count of the saw, the limit at the stop and the late stop, 27.12

- `ms.rs`: own reader, no code of the branch. Stored lots of cell 3404, own charge, deposit and fall, own turns, edge, half way, crossing, limit, standing price, 4-hour windows, 3-day blocks (95 %). Taken from the stored walks: the sale 4 and 108 ms after the crossing (`stop-slip/<range>/walk.tsv`) and the market order at fill + 8 (`stood/<range>/walk.tsv`). Output: `feb-jul.txt`, `oct-dec.txt`.
- `fz.rs`: `src/wickentry/walk.rs` of master against the branch's on random tapes, the key off and on. Put the two files as `old/walk.rs` and `new/walk.rs`, with `tick_round` and `sec_of` beside. Output: `fz.txt`.
- srv, 2 threads: 1.5 min (October - December) and 3.5 - 5 min (February - July); `fz` 8 s. Days 1 February - 31 July and 1 October - 18 December 2026; the bars of 30 September for the windows of 1 October.

Added for the repair (`t3/tk1125-stop-repair` @ ea786349a):

- `fz.rs` now asks the repaired rule (the exit gone at the order's arrival); `old/` = 00d687f7d, before the key. Its earlier output is `fz.txt`, the new one `fz-repair.txt`.
- `standing_random_tests.rs`: the engine's signal race against `macd_ref.rs` with `sb` on, and both with it off against the reference of 4f305a6af (`macd_ref_old.rs`, one field added). Built as a test of the branch's own `macd.rs`, `macd_ref.rs`, `walk.rs`, `filter.rs`, the head of `riskexit.rs`; output in `fz-repair.txt`.
- `replay.rs`: the real stopped lots of 3404 through the branch's `walk.rs` and through the live row's own rule; the fills around the end of the order's second. Built after the reader of `ms.rs` (first lines of the file). Output: `replay-feb-jul.txt`, `replay-oct-dec.txt`. srv, 2 threads: 50 and 20 s.
