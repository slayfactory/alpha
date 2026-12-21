### TK-1125 retune run M-MACD, amendment 4 to PS-1443: count correction in PS-1445 item (d) — 2 120 stop rows, not 2 520; registered 21.12.2026 BEFORE the reading of any pass

Amendment to PS-1443, correcting PS-1445 (item (d), «of 2 520 rows»). The count of stop rows is 2 120 (measured by the registered row set): 420 OFF + stop rows, 1 680 combo + stop rows at the default setting, 20 host-0 best-setting rows. The figure 2 520 was a typing slip; the code counts the rows it reads (`ladder_mm.rs`), so no number of the run depends on it. No cell, bar, host, X, G, label rule or print is changed; PS-1444, PS-1445 (apart from this one figure) and PS-1446 stand. State when written (measured): the engine pass M0-p0 has run (654 rows, rc 0, wall 401 s, concurrent with a clippy build); no table has been read.

## Drop basis
Nothing is dropped and no drop condition is added; a count correction only.
