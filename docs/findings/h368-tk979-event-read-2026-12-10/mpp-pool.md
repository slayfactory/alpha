# TK-979 event read — МПП of the no-burst pool rows beside the burst rows (critic review 12c)

Source `/data/tk979/ev`; read period 01.07 – 25.11.2026 GMT+4, fresh only, taker 4 ms, E1 exits. МПП = the best favourable excursion in bps from the fill (gross, no fees); mean · best; «of 100 saw» = share of rows whose МПП reached ≥ +0,25 / 0,5 / 1 N (N = NATR(30) of the row); «until exit» = prints up to the row's own exit, «until cancel» = up to the first print ≤ P* − stop distance (cap 30 min); adverse = mean lowest print before the МПП. **No one-position stream here (every moment / burst a sample), so the burst row differs from the sequenced cell row of read-ev.md § 1.** Descriptive, not a verdict.

| rows | n | МПП until exit: mean · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | МПП until cancel: mean · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | adverse before the МПП, mean bps |
|---|---|---|---|---|---|---|
| E1 bursts (full trigger X*, every burst, no one-position) | 14223 | +51.9 · +5497 | 36 / 18 / 7 | +92.6 · +9969 | 33 / 22 / 13 | -19.7 |
| E1 pool moments (no burst in the last 10 s, taker 4 ms, the same exits) | 133139 | +26.5 · +3202 | 28 / 12 / 2 | +56.6 · +6823 | 27 / 17 / 10 | -4.6 |
| E3 IOC at P* (half trigger, filled only; not like-for-like — another entry, K1) | 4572 | +64.8 · +2045 | 54 / 27 / 8 | +160.7 · +9977 | 53 / 37 / 22 | -20.5 |

The pool rows are the same coins' moments inside the −100 … +5 bps zone of L(60) with NATR(30) ≥ 1 % (v2 pool), so the pool is the like-for-like base for the E1 rows; the tape-burst rows are not matched on NATR / level distance here (the matched comparison is the race table of read-ev.md § 5).
