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

## Stage B run (executor 2, 21.12.2026; branch `t3/tk1125-macd-run`; stopped at context 265k, resume here)

Done: the turbo-critic FIX P1 – P6 are in `prereg-draft.md` (marked [P1] … [P6]); the stale «mode X not built» lines are fixed (it is `mx=1`); **registered as Chronicle L-1058** (kind amend, linked TK-1125, PS-1432, L-1049, L-1055, commit ae380cf4b, the draft and the second-reading record; В-351 could not be linked: the card is not on master, so chron has no node for it); `chron.py check` = 6 errors, all old (L-979, L-980, L-992 …), none mine. A stray test note **L-1057** («t», «x») was made while diagnosing `chron add` on Windows (cause: Cyrillic HOME decoded as cp1251: run `PYTHONUTF8=1 python tools/chron.py …`); corrected by L-1059. The engine branch got its LAND at 06:12 (`56c1ec192`) before the first stage-B pass (the registered Route text said «re-verification still running»; now it is LAND).

Code: `tools/p42/tk1125/macd_cells.py` (cells generator, glue: host row of run J's `cells-j.tsv` + the exit tail, `mo` paired with the phase, ids stable per host; 385 rows = OFF + 324 lattice + 12 textbook + 16 unions + 24 timers + 2 lower-close + 6 targets; 0 duplicate base strings), `macd_run.sh` (launcher), `macd_pass.sh` (srv: one pass per (host, phase) under `/data/p42-engine.lock`, resume-safe, stop rule 2 × (36 + 0.75 × rows) s), `macd_md.py` (formats only); Rust: `src/wickentry/retune/macd_tables.rs` + `macd_tables_tests.rs` (`alpha-wickentry retune macd-tables`: medians over the 4 phases, S / S_own, bars (a) (e) (p), labels (b) (c) (d) (h), X-f, best baseline of the mode, common / new / lost lots against the OFF book, lots by exit kind and side, levels, summary, gates incl. the OFF row against run J's book), and the driver flag `--no-overlays` (with `--dump-fills` the overlays are ≈ 50 MB a cell: 13 rows wrote 650 MB, 385 rows would have been ≈ 19 GB on a disk with 12 GB free; default off = stored behaviour; test literals updated).

Pilot (measured, no money printed): H-H, phase 0, OFF + the 12 pre-named cells, 13 rows: wall 52 s (model 36 + 0.75 × 13 = 45.8 s, unshared model 112 s; the stop rule 2 × model = 92 s not hit), RSS peak 3.79 GB, 8 cores, load 3.2 → 5.6 (of 8), 13 of 13 distinct fill sets and 13 of 13 distinct books (live ledger: every exit makes its own book).

Stage B (unit `tk1125-macd-stageb`, dir `/data/tk1125/retune-macd/stageb/<host>-p<phase>/`, binary `/data/tk1125/retune-macd/bin/alpha-wickentry.6591aab2`, built from this branch before the last rewrite of `macd_tables.rs`; engine code = the LAND commit + `--no-overlays`): passes `H-J-p0` 326 s, `H-J-p250` 329 s, `H-J-p500` 435 s (waited 574 s for the lock held by the engine-speed child; load 14 of 8 cores while srv builds ran) — each 385 rows, rc 0, RSS 4.6 GB (all measured; model 325 s a pass). Pending when this was written: `H-J-p750`, `H-H-p0 … p750` (the unit runs them in turn, never killed; if it died: `bash tools/p42/tk1125/macd_run.sh stageb` again, it skips a pass whose `out/run.json` exists, and it re-writes the cells files, so first check `ls /data/tk1125/retune-macd/stageb/*/out/run.json`). Disk: srv `/` is at 97 % (12 GB free) — after each pass `rm -f <pass>/out/{macd-shape,positions,positions-all}.tsv <pass>/out/overlay-*.tsv` (the pass dirs of `H-J-p0 … p500` are already cleaned; ≈ 460 MB a pass is left, `fills.tsv` 480 – 510 MB is read by the tables).

Not done: the checks of the last `macd_tables.rs` rewrite (a rewrite without indexing and `as` casts because `tools/lint-gate.sh` counts indexing / casts against a budget of 8: the first version gave 47 hits and a red gate; `CHECK_HOST=srv bash tools/vps-check.sh . all macd` was running, log `$TEMP/macd-logs/all-macd4.log` on the PC; rerun it: it must show lint-gate ≤ 8 and the macd tests incl. `macd_tables_tests` green); the tables of both hosts on real data (untested on real size: the code was only tested on a synthetic 4-phase set); `stage-b.md`; the 4 phases of H-H.

## Stage B result (executor 3, 21.12.2026; branch `t3/tk1125-macd-run-2`; measured; labels only, no word of the read rule: stage A missing)

Chronicle **L-1062** (result, linked L-1058, the В-351 card file; the `В-351` node itself is missing until `chron.py sync-kb` runs on a tree that holds it). Report `kb/task/TK-1125/macd-exit/stage-b.md`; tables `kb/task/TK-1125/macd-exit/stage-b/` (cells / levels / summary / gates TSVs per host, per-pass logs). All 8 passes of unit `tk1125-macd-stageb` finished (rc 0, 139 - 435 s a pass, stop rule never hit); gates green on both hosts: OFF row = run J's book 12 of 12, S 41.8515 / 29.0108 equal to 4 digits, lots vs book 0.000000. The three smoked cells reproduce to the dollar at phase 0.

Median phase, 3 tune months (net $ / positions / $ per position):
| | OFF | best MACD cell | best timer (k = 240, 60 s) | best fixed target (2 %) |
|---|---|---|---|---|
| H-J | 13 433 / 1 557 / 8.66 | 6 136 / 2 117 / 2.93 (T m1 closed 6/52/21) | 10 605 / 1 806 / 5.81 | 14 180 / 1 578 / 9.03 |
| H-H | 9 853 / 874 / 11.33 | 3 569 / 1 007 / 3.56 (T m2 closed 6/52/21) | 6 535 / 946 / 6.84 | 8 170 / 900 / 9.07 |

0 of 352 MACD cells reach OFF (median phase or any single phase), 0 of 352 are above the best baseline of their mode, X-f 0, bar (a) rejects 290 / 90, (e) none. Default 2 / 39 / 15: R and T rows 18.7 - 22.0 % of OFF (H-J), 21.2 - 25.4 % (H-H); G intrabar negative. The signal exit removes the end-of-tape loss (OFF −3 664 $) and gives up the take's winners (OFF 17 553 $ on 3 707 lots against 6 039 $ on 5 066 signal lots); the extra entries it frees (+36 % / +15 % positions) add about +1 000 $ on H-J. The best cells and the best timer / target sit on the edge of our lattice (fast 6, sig 21, slow 52, k = 240, 2 %): the grid did not close. The only baseline above OFF is the fixed target 2 % on H-J (+747 $, inside its phase band 2 031).

Deviations: `macd_tables.rs` read `coin3.tsv` by `part`, the real column is `phase` (fixed, ae116f204); stage A not built; pass dirs on srv cleaned of positions / shape / overlay files. The critic has not read the tables.

## Next (resume from here)

1. The critic reads `stage-b.md` and its tables (В-282) before any sentence reaches the owner; the coordinator states no verdict before that record.
2. Decide with the owner: stage A (`mh`, frozen entries, the stage-A tables, the re-deal, offset and cost rows, M1 - M4 / L4 / L5) under the same registered text L-1058 (after it the words can be read), or a lattice beyond the edge (fast > 6, sig > 21, slow > 52, a timer beyond 60 s) as a new amendment.
3. Not landed; the branch carries the tables code fix, the md formatter columns, `stage-b.md` and the table TSVs.
