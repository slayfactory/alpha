# TK-1125 MACD exit: state (executor, 21.12.2026; resume here)

Branch t3/tk1125-macd-exit (worktree .t3/worktrees/alpha/t3-51af7254-...). master merged (fbc30df4a). Card: kb/decision/В-351.md (kb check 0 errors).

Done: src/wickentry/macd.rs (kinds m/t/d/p, rules R G T, mi intrabar, mo offset, ml/mt costs, Shape M1-M4 labels), Extras keys mx mk mr mf ms mg mb mo mn mp ml mt mi in run.rs, hook in engine.rs gen_core (after the memoised base walk), Fill.shape, retune driver writes macd-shape.tsv with --dump-fills, tests macd_tests.rs + engine test at the end of tests.rs.
Build 1 on srv: lib compiles; only test literal retune/tests.rs Fill lacked `shape` (fixed, not yet rebuilt).

Next: (1) `CHECK_HOST=srv bash tools/vps-check.sh <tree> test macd` -> fix test failures; (2) `... test retune`; (3) build binary: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/retune-macd/bin/alpha-wickentry build`; (4) smoke, one cell per run = run J cells-j.tsv row 32 (as tools/p42/tk1125/wick_trades_rh.sh dump), append to base+canon columns: OFF (compare fills.tsv byte-equal to /data/tk1125/retune-site-rh/dump/fills.tsv), `;mx=1;mr=R`, `;mx=1;mr=T`, `;mx=1;mr=T;mi=1`; blocks 2026-10..2026-12-18 only, phase 0; (5) report NAORISUSDT short (entry 19:56:00.292 GMT+4 = 1797609360292 ms epoch, 3 lots) and TAKEUSDT long (trade 1676, entry 19:56:01.365 at 0.06569): exit time, price, net; hand counts: R 2/39/15 bar close 02.000 at 0.01668 (exit = first print after +lat); T closed NAORIS 03.263 at 0.01711, T intrabar NAORIS 01.571 at 0.01672, TAKE intrabar 09.656 at 0.06685; cell net per month vs run J book.tsv (Oct 4860.12 / Nov 3001.84 / Dec 2268.63 = 10130.59); (6) commit, push, final report.
Not built (record asks): clock E, G2, aggressor-side fill (tape has no side). Mode X (the signal only, no take) is built as `mx=1` (corrected 21.12 by the second reading of the turbo-critic: `run.rs` `"1" => MacdMode::Only`).

## Result (21.12.2026, executor, измерено; smoke only, not a result of the grid)

Gates: `vps-check test retune` 101 passed; `test macd` 11 passed; engine test `signal_exit` 1 passed (OFF = `walk_centre` bit for bit). Binary `/data/tk1125/retune-macd/bin/alpha-wickentry` (sha 6ecd48e5), runs `tools/p42/tk1125/macd_smoke.sh`, report `macd_smoke_report.py`, outputs `/data/tk1125/retune-macd/{off,r,t,ti}/out/`.
OFF = stored: `fills.tsv` and `positions-all.tsv` byte-equal to the earlier rh dump; book rows equal run J cell 32 (Oct 4860.12 / Nov 3001.84 / Dec 2268.63 = 10130.59 $).

Hand counts, NAORISUSDT short (entry 19:56:00.292, 3 lots) and TAKEUSDT long (entry 19:56:01.365), GMT+4, 2/39/15, macd-only:
| run | NAORIS decision → executed print | TAKE decision → executed print |
|---|---|---|
| R closed | bar end 19:56:02.000 (close 0.01668) → 02.010 at 0.01669 (+10 ms) | 03.000 (0.06614) → 03.005 at 0.06621 |
| T closed | 03.250 (0.01712) → 03.263 at 0.01711 (= hand count) | 10.000 (0.06683) → 10.072 at 0.06689 |
| T intrabar | trigger print 01.571 at 0.01672 (= hand count) → 01.708 at 0.01672 | 09.656 at 0.06685 (= hand count) → 09.680 at 0.06686 |
Net per lot (bps; R: 131 / 189 / 309 NAORIS, 74 / 99 TAKE; T closed: −117 / −58 / +65 NAORIS, 178 / 203 TAKE; T intrabar: 113 / 171 / 291 NAORIS, 173 / 198 TAKE; OFF take: +198 / 256 / 374 NAORIS, TAKE −366 / −342 end of tape).
The decision time of R is the bar END (02.000), not the open 01.75: gate of the record § 8.3 met.

Cell 32, phase 0, Oct 1 - Dec 18 (net $ Oct / Nov / Dec = total; positions; end-of-tape lots): OFF 4860 / 3002 / 2269 = 10131 (871; 73). R: 1188 / 275 / 470 = 1933 (990; 0). T closed: 746 / 110 / 525 = 1380 (985; 0). T intrabar: 957 / 317 / 449 = 1723 (999; 0). The signal exits free the slot early, so the book takes more entries (positions 871 → 985 - 999); the net is not the exit's effect alone (stage A frozen entries vs stage B live ledger, record § 5).
Wall: 35 - 40 s per pass (base 34 s); the OFF pass 165 s on a loaded srv (8/8 cores).

Not done / deviations: clock E, G2, exit-print side (the tape has no aggressor side), clippy `-D warnings` not run; the pre-registration text and the grid wait for the coordinator.
