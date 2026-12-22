# TK-1125 verifier: `t3/tk1125-keep-distance` (22.12.2026)

Head `da0d2a36312e81f4a1067ad3c1f5bbc9b565a609`, delta to `t3/tk1125-blow-entry`: `src/` 6 files, +1 161 −11, and the card. **Verdict: LAND for the code (keys `kd` / `kw` / `kl`, off by default). Before the D run the protocol's gate (b) needs an amendment: grid 500 is at 95.8 %, its bar is 97 %.**

## The points asked
1. **No look ahead.** By reading `keep.rs` and `keep_entry`:
   - `kw=W`: the price is the last print at or before t − W, against the level of the second of t;
   - `kw=e`: the last print before the edge of that second;
   - `kl=1`: the level of the second before stands until edge + W;
   - a refused print changes nothing but the place where the scan goes on.
   On the stored lots: 5 068 of the engine's 5 363 lots of `kd=1` (LYN out, both grids) are also stored lots with a distance measured by the critic. **0 of them is nearer than 1 %, the smallest is 1.0002 %.** The other 295 have no stored twin; their distance I did not check.
2. **`kd=0` = the stored fills.** My own comparison, grid 0, cells 4000 / 4030 / 4034: 3 427 / 3 908 / 4 767 lots, every column equal.
3. **Post-only.**
   - *A fill hidden that a real limit would have had:* 5 236 stored lots stood at 1 % and more; the engine lacks 168, and all 168 are explained by point 4. So on these two grids the rule hid nothing that can be seen. By reading, one case is possible: the last print is through the level while the best ask is still above it; a real put-back would rest there. The rule then errs to fewer fills.
   - *A fill given that a real limit would not have had:* a run of prints is judged inside one second only, but the scan itself places no rung in a second whose edge price is at or through the level, so the edge is covered. **Not covered: `kl=1`.** There the level arrives at edge + W and the test still uses the price at the edge. A price that crossed the new level in between would be filled, a real post-only order refused. It needs a stroke over 1 % around that moment and a new level nearer than the old one; rare, not counted. It touches D7 only.
4. **"144 of 168 are rungs spent by the 5 % stop": proven, and it is all of them.** For each missed lot I took the engine's last lot on the same rung, side and window:

   | | missed | the engine's last lot of the rung left by the stop before it, same window |
   |---|---|---|
   | `kd=0` | 250 | 250 |
   | `kd=1` | 168 | 168 (56 on grid 0, 112 on grid 500) |

   After a stop exit the engine never filled that rung again in the window: 0 of 397 and 0 of 351, against 2 632 of 9 183 and 963 of 5 012 after other exits. The code agrees: a rung is armed again only after a take or a signal. In 250 and 137 cases the stored run has the same lot and it left by the signal; in 31 the stopped lot is one the stored run did not have. The card's other two reasons ("filled earlier" 32 / 22, "crossed while pulled" 2 / 2) also sit on spent rungs. Cells without a percent stop (D0 - D8) have no such lot.
5. **Message peaks.** The table equals `msg-peaks.tsv`. The model counts pulls, which the venue may not count, and counts overlapping windows twice: it errs to more. It sums whole seconds and leaves out fills, exits and rungs armed again by an `sr=a` walk: it errs to less. The peaks are of the cell with the 5 % stop; the D cells print their own.

## Findings
1. **Gate (b) of `distance-prereg.md` fails as written.** "≥ 97 % of the scan's lots … A failed gate = no reading"; grid 500 with `kd=1` has 2 557 of 2 669 = 95.8 % (the protocol says 2 666). The cause is proven and lies in the control's stop only. Before the run: write into the protocol that lots on a rung spent by the stop are taken out of the count (then 100 % on both grids), or run as is and read nothing.
2. **The card, «Next» 3, is wrong:** "one limit a coin and side stays under or at the 10-s limit". Its own table has 304 in 10 s on grid 500, the limit is 300. The gate cell with `kd=1` and one limit is over it by 4 messages at its peak.
3. The card's reason table can be made shorter and stronger: 250 of 250 and 168 of 168.
4. `kw=e`, `kl=1` and the other `kw` have hand tapes only, no real data; the card says so. D6 is the form meant for the live book, so its first run is also its first test.

## Merge and CI
- With `t3/tk1125-blow-entry` 30b433c36: clean. That branch changed only its card since b2851ab66, so the code is the one the gates ran on. The gate binary is built from 91076b661; the head differs by one boolean written another way.
- With `origin/master` 0f54c1f2f and all four heads of this queue one after another: clean; `kb.py check` on that tree: 0 errors; no secret.
- GC and Quality: success on the head SHA.

Not checked: `kw=e` and `kl=1` on real data; the 295 engine lots without a stored twin; the count of coins with a resting limit (`first-lots.tsv`).

Scope vs owner words: «возможно кстати причина в наивности выставления лимиток, в наивной сетке» - the key changes when a limit stands, nothing else; «все долэно быть на раст» - the rule and the message count are Rust. The gate comparison script on srv (`cmp_b.py`, not in the branch) reads the tape in Python; my counts repeat its shares from stored tables.
Speed first: no engine run by me; stored tables only. The engine's gate passes took 26 - 38 s a grid.

LAND t3/tk1125-keep-distance da0d2a36312e81f4a1067ad3c1f5bbc9b565a609
