# TK-1125 MACD exit: state (executor, 21.12.2026; resume here)

Branch t3/tk1125-macd-exit (worktree .t3/worktrees/alpha/t3-51af7254-...). master merged (fbc30df4a). Card: kb/decision/В-351.md (kb check 0 errors).

Done: src/wickentry/macd.rs (kinds m/t/d/p, rules R G T, mi intrabar, mo offset, ml/mt costs, Shape M1-M4 labels), Extras keys mx mk mr mf ms mg mb mo mn mp ml mt mi in run.rs, hook in engine.rs gen_core (after the memoised base walk), Fill.shape, retune driver writes macd-shape.tsv with --dump-fills, tests macd_tests.rs + engine test at the end of tests.rs.
Build 1 on srv: lib compiles; only test literal retune/tests.rs Fill lacked `shape` (fixed, not yet rebuilt).

Next: (1) `CHECK_HOST=srv bash tools/vps-check.sh <tree> test macd` -> fix test failures; (2) `... test retune`; (3) build binary: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/retune-macd/bin/alpha-wickentry build`; (4) smoke, one cell per run = run J cells-j.tsv row 32 (as tools/p42/tk1125/wick_trades_rh.sh dump), append to base+canon columns: OFF (compare fills.tsv byte-equal to /data/tk1125/retune-site-rh/dump/fills.tsv), `;mx=1;mr=R`, `;mx=1;mr=T`, `;mx=1;mr=T;mi=1`; blocks 2026-10..2026-12-18 only, phase 0; (5) report NAORISUSDT short (entry 19:56:00.292 GMT+4 = 1797609360292 ms epoch, 3 lots) and TAKEUSDT long (trade 1676, entry 19:56:01.365 at 0.06569): exit time, price, net; hand counts: R 2/39/15 bar close 02.000 at 0.01668 (exit = first print after +lat); T closed NAORIS 03.263 at 0.01711, T intrabar NAORIS 01.571 at 0.01672, TAKE intrabar 09.656 at 0.06685; cell net per month vs run J book.tsv (Oct 4860.12 / Nov 3001.84 / Dec 2268.63 = 10130.59); (6) commit, push, final report.
Not built (record asks): clock E, G2, mode X, aggressor-side fill (tape has no side).
