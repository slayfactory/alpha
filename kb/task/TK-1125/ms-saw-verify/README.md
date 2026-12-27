# The verifier's own count of the saw, the limit at the stop and the late stop, 27.12

- `ms.rs`: own reader, no code of the branch. Stored lots of cell 3404, own charge, deposit and fall, own turns, edge, half way, crossing, limit, standing price, 4-hour windows, 3-day blocks (95 %). Taken from the stored walks: the sale 4 and 108 ms after the crossing (`stop-slip/<range>/walk.tsv`) and the market order at fill + 8 (`stood/<range>/walk.tsv`). Output: `feb-jul.txt`, `oct-dec.txt`.
- `fz.rs`: `src/wickentry/walk.rs` of master against the branch's on random tapes, the key off and on. Put the two files as `old/walk.rs` and `new/walk.rs`, with `tick_round` and `sec_of` beside. Output: `fz.txt`.
- srv, 2 threads: 1.5 min (October - December) and 3.5 - 5 min (February - July); `fz` 8 s. Days 1 February - 31 July and 1 October - 18 December 2026; the bars of 30 September for the windows of 1 October.
