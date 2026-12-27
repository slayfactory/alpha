# TK-1125 verifier, own counts for H-604 and H-605 (27.12)

- `li.rs` -> `li.txt`: the list a day, coins of 10 / 20 %, the median range, out of the minute store `/data/bars/m42` (28 s, one thread).
- `pa.rs` -> `pa-seen.txt`, `pa-new.txt`: the share of $ against us from the raw prints of the tick store on the stored lots, own charge, thirds, 3-day blocks (71 s and 160 s, two threads).
- Sticks, orders and trades: one `awk` over `blow-orders.tsv` and `lots.tsv`, printed in the record of H-604.

Days: 1 February - 31 July and 1 October - 25 December 2026 (`pa.rs` to 18 December). srv: `/data/tk1125/december-push-verify/`. Records: `docs/research/reviews/tk1125-verifier-2026-12-27-december-regime.md`, `docs/research/reviews/tk1125-verifier-2026-12-27-push-at-fill.md`.
