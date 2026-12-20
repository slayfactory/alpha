# TK-1125 volatility cut-off study (executor 3, 20.12.2026): RESULTS AND STATE

Owner words: «пр отсечку по волатильности имел в виду какой натр лучше работает … или И меньше И больше, если в диапазоне натра будут лучшие варики» · «нельзя делать процентили» · «не мы пока считаем по месяцам. с обнулением». Branch `t3/tk1125-vol-cut`; protocol Chronicle PS-1433 + amendment PS-1434 (registered before any NATR money was read); step 0 L-1052. Tune months only: Oct 1-31, Nov 1-30, Dec 1-18 2026; Feb - Jul NOT read. No trade is dropped by this study; every word below is a label, not a verdict (no critic record on the result yet).

## STATE (executor 7, 21.12.2026): third verifier RETURN (В-339) — the whole sweep, then everything that computes is Rust
Owner words: «по 025 считай» · В-339: Rust for all computing code, Python glue only. The verifier's third return: `volcut_natr_tables.py` still computed (4-phase medians, min / max, % of D0 in tables 1 and 3). Each earlier round ported only the files the verifier named; this round lists EVERY vol-cut Python file first (`grep -rl -i "volcut|vol-cut|vol_cut"` over `tools/` and every `python` / `.py` call in `run_volcut.sh`; the two scripts import only `csv`, `os`, `statistics`, `sys`).
- **Sweep (item 1; any arithmetic on data beyond formatting = computing):**
  - `tools/p42/tk1125/volcut/volcut_natr_tables.py` — COMPUTES: median over the 4 phases of every count and $ column, min / max over the phases, S and Z as % of D0, string sort of the centres (tables 1 and 3).
  - `tools/p42/tk1125/volcut/volcut_cells.py` — COMPUTES (it was labelled glue): cell ids `1000 (k + 1) + 10 (slot + 1) + j + 1`, the dedupe of base strings, the counts in `trials.txt`; its token edit is string work.
  - `tools/p42/tk1125/volcut/run_volcut.sh` — bash glue, with one inline `python3 -c` (`ms()`): the calendar arithmetic of a month's two UTC millisecond bounds (month + 1, the year roll-over, x 1000) — COMPUTES. The rest is calls of the Rust binaries, `sha256sum`, `ls`, and a wall-clock subtraction in `awk` for the log line (not data).
  - Nothing else: no other Python file names the study or is imported by it; `tools/p42/tk1125/{breaks,levers,levers_agg,setups,events_glue,coin_levers_glue}.py` match neither `volcut` / `vol-cut` nor the NATR bounds of the study. The six reducers of the earlier rounds (`volcut_labels`, `volcut_profiles`, `volcut_finebins`, `volcut_onemoment`, `volcut_step0`, `volcut_natr_summary`) are already deleted.
- **Moved to Rust (item 2)** (`src/wickentry/retune/volcut_tables.rs`, tests `volcut_tables_tests.rs`): `retune volcut-natr-tables` (tables 1 and 3, replaces `volcut_natr_tables.py`), `retune volcut-cells` (`cells-label.tsv`, `cells-prof.tsv`, `levels.tsv`, `trials.txt`; replaces `volcut_cells.py`), `retune volcut-month-ms` (the month's two UTC millisecond bounds; replaces the inline `python3 -c` of `run_volcut.sh`). Both Python files are deleted; `run_volcut.sh` has no Python left (`cells`, `ctx24`, `tables` call the Rust modes; `ctx24` now also needs `BE`). Python's `statistics.median`, `{:.Nf}` and the rule of `min` / `max` for an unknown value are reproduced (`volcut.rs`, `py_min`, `py_max`). Unit tests: median over 4 phases (even / odd / unknown dropped / empty), min / max incl. the unknown-value rule, % of D0 (the order `x / D0 * 100`), tables 1 and 3 of a small scan, cell ids and the dedupe, the month bounds incl. the December roll-over and a leap February.
- **Numbers unchanged (item 3, измерено):** the 10 NATR tables written by Rust from the committed `scan/` equal the committed `tables-natr/table{1,3}-{i,open,ii,iii,iv}.md` — **10 of 10** (test `natr_tables_of_the_committed_scan_equal_the_committed_files`, run on srv; the old Python on the same scan also gave 10 of 10). The four cell files written by Rust from the committed inputs (`run-h/cells-joint.tsv` cells 2 and 18, `drops-ctrl/cells.tsv` cell 1) equal the committed ones — **4 of 4** (`cells-label.tsv`, `cells-prof.tsv`, `levels.tsv`, `trials.txt`; test `cell_files_of_the_committed_inputs_equal_the_committed_files`); the old Python on the same inputs hashed to the three sha256 of `cells.sha256` — **3 of 3** — so the three files committed now (they were only hashed before) are the study's own. Month bounds: the Rust test constants for Oct / Nov / Dec equal the old Python output — **3 of 3** (1790812800000 1793491200000, 1793491200000 1796083200000, 1796083200000 1798761600000).
- **Check (item 4):** `CHECK_HOST=srv bash tools/vps-check.sh . all retune` once on the final tree: exit 0 (fmt, clippy `-D warnings` on all targets, lint-gate within the budget, tests), 1 690 passed (1 676 before + 14 new), 0 failed, 7 ignored (измерено; wall 823 s, base 1 020 s, the srv runner queue included). Pushed to `origin/t3/tk1125-vol-cut` as a fast-forward. No Python is left in the vol-cut study: `tools/p42/tk1125/volcut/` holds `run_volcut.sh` only.

## STATE (executor 6, 21.12.2026): second verifier RETURN fixed — the four remaining reducers are Rust (В-339)
Owner words: «по 025 считай» · В-339: Rust for all computing code, Python glue only. The verifier's second return: bin counts, medians and money tables of four scripts were still Python.
- **Moved to Rust** (`src/wickentry/retune/volcut_reduce.rs`, tests `volcut_reduce_tests.rs`): `retune volcut-finebins` (the 0.25-step money table, replaces `volcut_finebins.py`), `retune volcut-onemoment` (`volcut_onemoment.py`), `retune volcut-step0` (`volcut_step0.py`; prints to stdout, never names the `usd` column), `retune volcut-summary` (`volcut_natr_summary.py`). The four Python files are deleted; `run_volcut.sh` modes `fine`, `onemoment`, `step0` (new) and `tables` call the Rust modes. Python's number formats, `sum` and `median` come from `volcut.rs`; the one place the old code leaned on Python internals is kept on purpose: the dollar sum above 1 % runs in the set order 8, 6, 7 (`ABOVE1`).
- **Numbers unchanged (измерено):** release `alpha-wickentry` built on srv from this tree (md5 d13e3c0b...), run on the dumps in `/data/tk1125/vol-cut` (`l-i`, `l-open`, `scan/`): **12 of 12** written tables equal the committed files byte for byte — `fine/` 3 (`fine-bins.md`, `fine-cum.md`, `fine-cum.tsv`), `step0/` 4 (`onemoment-tables.md`, `onemoment-headline.md`, `onemoment-topcoindays.tsv`, `step0-counts.md`), `tables-natr/summary-{i,ii,iii,iv,open}.md` 5; the fine-bin control against the dump and the engine book: 72 of 72 cells, 0 mismatches. All four modes together: 2.2 s wall on srv. `onemoment-tables.md` still names `volcut_onemoment.py` in its first line: kept as written so the file stays byte-equal.
- **Unit tests:** `volcut_reduce_tests.rs` — fine bin edges closed above (0.25, 0.5 ... 3, the unknown row), the eight step-0 edges, medians and Python rounding (`2.5` prints `2`), first-of-equal coin-day, the join of a position to its window (start, end, equal starts), top-3 order, the quantile index, and the fine tables end to end on a small dump (expected strings from the Python script run on the same input).
- **Master:** `origin/master` (760dd63ab: `t3/tk1125-margin-f1` landed) merged into the branch after the port, no conflicts; run J's margin step and this study's NATR / `--dump-pos` code both kept.
- **Check:** `CHECK_HOST=srv bash tools/vps-check.sh . all retune` once on the merged tree: exit 0 (fmt, clippy `-D warnings` on all targets, lint-gate within the budget, tests), 1 676 passed, 0 failed, 7 ignored (измерено; wall 1 020 s, the srv runner queue included).
- **Still Python (not in this brief):** `volcut_natr_tables.py` and `volcut_cells.py` — moved to Rust by executor 7 (the block above).

## STATE (executor 5, 21.12.2026): verifier RETURN fixed — master merged, labels and profiles in Rust
Record `docs/research/reviews/tk1125-verifier-2026-12-21-vol-cut.md` (RETURN, 2 fixes).
- **Fix 1 done:** `origin/master` (69419c4ea: runs I and J, the margin / marks step) merged into the branch; 5 conflicts, run J's `margin` / `--marks` and this study's NATR bounds / `--dump-pos` both kept. `--marks` and `--dump-pos` write the same `positions.tsv`, so `retune run` now refuses both flags together.
- **Fix 2 done (В-339):** the profile read rules (`beats`, single-peaked, leave one month out, the label words) and the realised drawdown per bin moved from Python into Rust: `src/wickentry/retune/volcut.rs`, `retune volcut-labels` and `retune volcut-profiles`, tests in `volcut_tests.rs` (Python's `{:g}`, `sum` of 3.12+, `median`, the drawdown rule, the read rules). The two Python scripts `volcut_labels.py` and `volcut_profiles.py` are deleted; `run_volcut.sh tables` calls the Rust modes. The other Python scripts stay table glue (sums, medians, joins).
- **Numbers unchanged (измерено):** the release binary built on srv from this tree was run on the dumps in `/data/tk1125/vol-cut` (`l-*`, `p-*`, `levels.tsv`) and its 56 output files equal the committed files in `tables-label/` and `tables-prof/` byte for byte, 56 of 56 (`tables-label/table2-hbest.md` and `tables-prof/profiles-compact.md` are not written by these scripts and were not compared); the control against the engine book: 324 rows, 0 mismatches.
- **Check:** `CHECK_HOST=srv bash tools/vps-check.sh . all retune` once on the merged tree with the Rust move: exit 0 (fmt, clippy `-D warnings`, lint-gate, tests), 1 665 passed, 0 failed, 7 ignored (измерено; wall 1 154 s, the srv runner queue included). The release `alpha-wickentry` of this tree (md5 48451140...) was built on srv as `/data/tk1125/vol-cut/bin/alpha-wickentry-rust` for the byte comparison; the two Rust modes ran in seconds on the dumps.

## STATE (executor 4, 20.12.2026 night): step-0 FIX X1 - X5 done, FINE bins done, tests green
Record `docs/research/reviews/tk1125-turbo-critic-2026-12-20-natr-step0.md`: L-1052 stays as measured, nothing is a wrong number; the FIX is about moments and wording. Owner words behind it: «а че за сделки на первых двух 025 и 035 почему статистика именно в таких метриках и параметрах? что за окна? что за доля окон? как мне это понять?» · «я чет нихуя не понимаю отдай это супер критику на разъеб какая то странная херня пусть проверит». No engine run, no cell, no rule changed: the dumps `/data/tk1125/vol-cut/l-i` and `l-open` re-read on srv, glue only.
- **X1 done:** positions and windows at ONE moment (the decision second of the first fill), arming kept as a second table: `step0/onemoment-tables.md` (every class i / open, centre, month: A at the first fill, B at arming), the headline per month with the 4-phase band `step0/onemoment-headline.md`; glue `volcut_onemoment.py` (mode `onemoment`, 4.8 s on srv). Headline item 7, Table 2c.
- **X2 done** (earlier): the header of the money table reads «NATR at the entry = the decision second of the first fill».
- **X3 done:** every «above X» sentence in Headline items 7 - 8 carries the three months and the phase band.
- **X4 done:** Headline item 4 names the three causes with their counts and says the 2.5 % entry floor (E2) is ours; the note stands beside Table 1 and Table 2c.
- **X5 done:** windows with >= 1 position, positions per coin-day, top-3 coin-days per bin: Table 2c, `step0/onemoment-tables.md`, `step0/onemoment-topcoindays.tsv`.
- **X6 done:** his four edges per month with the control book beside run-H best: Table 1 (unchanged) and «His four edges, what the form throws» in the fine-bin section; the thrown net $ equals -S of Headline item 2 (checked: run-H best class i «>1» Oct 2 715 $ = 26.3 % of D0 per 30 days in a 31-day month).
- **FINE done** (owner via the coordinator: «надо изменить шаг отсечек. видишь больше 1 и больше 2 огромные минусы. надо понять где» · «по 025 считай»): amendment PS-1435 registered BEFORE the fine-bin money was read, its correction PS-1436 (the cumulative line is the KEPT book of «> X») after the lines were first seen; section «NATR money per fine bin», files `fine/`; glue `volcut_finebins.py` (mode `fine`, 0.7 s). Header of the step-0 table «at arming» is gone from every sentence.
- **Tests:** `CHECK_HOST=srv bash tools/vps-check.sh . test wickentry::retune` once on this tree (Rust unchanged by this executor): 36 passed, 0 failed, 1 614 filtered out (log `%TEMP%/vc/test5.log` on the PC; the earlier queued run `test4.log` never finished). The earlier clippy `-D warnings` rc 0 was on 1e585d836.

## Headline (read first)

1. **No NATR cut saves money in all three months.** On class i and on the whole open set, in each of the three centres (run-H best, run-H rank 7, live R2 `ctrl:1`), 0 of the 44 forms has Z > 0 (Z = the money the cut saves in its worst month) in the 4 phases; the best Z is 0.00 (the forms «>0.18» and «>0.25» throw nothing), then −0.3 … −1.5 % of D0 per 30 days («>0.25» and «>0.35»). Every form: «not distinguishable at this step» (loss and drawdown labels). The re-deal null (1 000 draws, one permutation shared by the 4 phases) is 0.00 at its median, 95th percentile and maximum, so the bar is Z > 0 and no form reaches it.
2. **His four edges, per month** (run-H best, class i, S = net $ the cut saves per 30 days, % of D0 = 10 000 $; negative = the cut loses money): «>0.5» (throws NATR ≤ 0.5): −3.8 / −1.4 / +0.6 (Oct / Nov / Dec 1-18); «>1»: −26.3 / −9.6 / −8.1; «>1.5»: −32.7 / −27.3 / −22.7; «>2»: −41.6 / −30.9 / −31.1; «<0.5»: −35.3 / −29.7 / −43.4; «<1»: −12.9 / −21.9 / −33.5; band «0.5-2»: −3.2 / −2.4 / −11.2. Whole open set, run-H best: «>0.5» −4.2 / −2.3 / +0.1; «0.5-2» +12.8 / −2.3 / −12.3. Table 1 below has positions, net $, win rate and month drawdown.
3. **The only cuts that save money in two months** belong to the live R2 control `ctrl:1`: «>0.5» +6.2 (Nov) and +6.3 (Dec), but −3.9 (Oct); band «0.5-2» +4.4 / +4.0 and −13.3 (class i). Forms with S > 0 in 2 of 3 months: class i 6 / 1 / 0 of 44, open set 4 / 3 / 0 (ctrl:1 / run-H best / run-H rank 7); in 3 of 3 months: 0 everywhere. The sign of October flips them: not a stable cut.
4. **Why the low bins are empty (my mechanism; counts from the turbo-critic's recount, § 2 of its record; the study cannot say «low NATR works» or «does not»):** bins (0, 0.18] and (0.18, 0.25] hold 0 positions in every month, (0.25, 0.35] holds 5 / 4 / 1 (run-H best, class i, Oct / Nov / Dec 1-18). Three causes, the third is OURS. (a) The list of the 25 most volatile coins of the hour (his «топ 20», N = 25 ours): a second is armed only for a listed coin; over the 141 / 123 / 114 window coins the whole set is below 0.35 % in 86.9 / 82.4 / 77.6 % of the coin-minutes, the listed coins at or below 0.18 % in 0.0 %, at 0.18 - 0.25 % in 0.8 / 0.6 / 0.2 %, at 0.25 - 0.35 % in 12.0 / 10.4 / 5.1 %: the list alone gives the floor. (b) The catalogue (rank >= 90 %, depth >= 2 % and >= 5 x NATR; ours) takes the bin 0.25 - 0.35 from 12.0 / 10.4 / 5.1 % of the list's time to 5.0 / 5.9 / 2.6 % of the windows and lifts «above 1 %» from 15.3 / 15.6 / 21.3 % to 22.1 / 20.7 / 29.5 % (which of its two rules does it: not counted, the dumps hold only windows that passed both). (c) The 2.5 % ENTRY FLOOR of the run-H best book (`r2:120:2.5:...`, E2, a value tuned in run H: ours): the rungs stand no nearer than 2.5 % of the price, 8 ordinary minutes of range at NATR 0.3 %, 1.25 at 2 %. The control book (live R2, an own-history floor `p15`) has 15.4 % of its windows in (0.25, 0.35] giving a position against 6.6 % for run-H best (October), and 99 positions at or below 0.5 % against 28; the books differ in more than the floor, so the floor alone is не посчитано. The money of run-H best sits at NATR 0.5 - 2 % (Table 2); what is thrown below 0.5 is 16 - 39 positions a month with net +397 / +140 / -35 $, too few and too sign-unstable to save money in all months.
5. **The sigma-floor, rank and gate profiles** (S-A top N, S-B 1-s range gate, S-K5 sigma floor; 3 centres, 5 window sets): every axis «not distinguishable at this step, the widest level stays»; on S-A and S-B the widest level carries the most money in the three tune months (run-H best, open set: top-N all 12 763 $ against top-25 11 478 $; gate off 28 581 $ from 5 393 positions against the live gate 1.75 11 478 $ from 1 419, month drawdown 2 861 / 2 200 / 1 160 $ against 2 201 / 748 / 519 $), the sigma floor is flat (11 591 / 11 480 / 11 478 / 11 330 $). A level that earns more because it takes more positions is not a better filter; no level is proposed.
6. **Open for him** («твой NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?»): our ruler is the mean true range of the last 180 one-minute candles (3 h) at the decision second; the 24-h column (1 440 candles) is a second label column in the files. If he reads NATR on another candle (5-minute) or period, the edges are the same numbers on another ruler.

7. **One moment (step-0 FIX; run-H best, class i, phase 0 counts; shares median [min - max] over the 4 phases; Oct / Nov / Dec 1-18):** the first table put positions at their first fill and windows at arming (31 / 26 / 26 % of the positions sit one bin higher at the fill than at the arming of their window): two measurements in one sentence. Now each side at one moment. At the FIRST FILL, above 1 % NATR3: 56 [51 - 59] / 46 [42 - 47] / 53 [48 - 55] % of the positions, 50 [48 - 52] / 40 [37 - 41] / 49 [47 - 52] % of the windows that have a position, 35 [31 - 40] / 69 [61 - 76] / 79 [71 - 87] % of the net $. At ARMING: 22 / 21 / 30 % of the armed windows, 30 / 23 / 31 % of the armed seconds, 47 [45 - 49] / 38 [36 - 41] / 49 [44 - 52] % of the positions (by the arming NATR of their window): x1.6 over the armed seconds in each month. The control book `ctrl:1` on the same windows: 35 / 27 / 36 % of the positions on 31 / 26 / 34 % of the armed seconds, proportional. So the excess is the book's, not the market's (its 2.5 % entry floor E2 is ours, item 4), and the first fill tilts it further (the move that fills the order is already inside the 180 candles). 82 / 85 / 85 % of the armed windows hold no position at all (no fill moment, counted apart). Whole open set, run-H best: the net above 1 % is 0 [-4 - 7] / 52 [51 - 55] / 75 [72 - 88] % of the net: October's money sits below 1 %, the later months at or above it. Repeats: in the bin above 2 %, 3 coin-days hold 24 of 69 positions in October (35 %), 15 of 32 (47 %) in November, 10 of 26 (38 %) in December (Table 2c, `step0/`). The money is a label; the registered reading rule (PS-1433) is not applied here.
8. **FINE bins (the owner's order, step 0.25 % of the price; PS-1435 + PS-1436; run-H best, rank 7, `ctrl:1` x class i, open x 3 months; median over the 4 phases; section «NATR money per fine bin»):** (a) what his «>1» and «>2» throw, run-H best class i, net $ Oct / Nov / Dec 1-18: «>1» +2 715 / +964 / +485, «>2» +4 293 / +3 092 / +1 867 (equal to -S of item 2); the money is in the bulk bins, not in the tail: the kept book above 2 holds 64 / 28 / 29 of 370 / 302 / 204 positions and -58 / +30 / +759 $. (b) Run-H best class i money by bin: October (0.5, 1] holds +2 327 of 4 082 $; November (1, 1.5] +1 756 of 3 097; December (1, 1.25] +587, (0.5, 0.75] +400, (1.5, 1.75] +350 of 2 343: the best bin moves by month, no bin or edge carries all three; above 2 the bins hold 4 - 18 positions and flip sign by month ((2.25, 2.5]: +160 / -22 / -180; (2.75, 3]: -23 / -84 / +387). (c) The big minus above 2 on the open set in October (kept above 2: -1 710 $ run-H best, -1 868 $ rank 7) is ONE position: PUMPBTCUSDT 2026-10-05 08:30 UTC, NATR3 2.65 %, -1 910 $ (run-H best), -2 208 $ (rank 7), in all 4 phases; class i does not hold it. (d) Only `ctrl:1` throws a loss in two months with a band below 0: «>0.5» throws -621 [-870 .. -494] / -375 [-716 .. -172] $ in Nov / Dec (+406 in Oct); run-H best and rank 7 throw -35 / -89 $ in December with a band across 0. (e) Bins up to 0.25 hold 0 positions in class i in every month; (0.25, 0.5] holds 28 / 39 / 16 (run-H best). A table, no verdict, no rule changed, nothing dropped.

## Stage log (newest first)
- **Stage 7 done (FINE bins, owner's order):** PS-1435 registered before the money, PS-1436 correction; `fine/` (13 bins x 3 centres x 2 window sets x 3 months, median over 4 phases, check: bins add to the dump and the engine book in 72 of 72 cells); no engine, 0.7 s on srv.
- **Stage 6 done (step-0 FIX X1 - X5, no engine):** one-moment tables `step0/onemoment-*`, 4.8 s on srv; the dumps' positions all join an armed window (871 of 871 in run-H best class i phase 0); distinct coin-days 117 / 117 / 86 (awk recount equal).
- **Stage 5 done:** README results (this page); tables in `tables-natr/`, `tables-label/`, `tables-prof/`, `scan/`; Chronicle result entry L-1053 (descriptive, no verdict).
- **Stage 4 done:** 60 profile cells (57 new base strings + 3 centres) on i, ii, iii, iv, open: engine wall 139.8 / 145.5 / 47.9 / 31.8 / 318.0 s, rc 0; `tables-prof/`.
- **Stage 3 done:** 135 form cells on i, ii, iii, iv, open (engine wall 134.7 / 133.1 / 45.8 / 30.3 / 299.2 s, rc 0; class-i base of the brief 162.0 s for 241 cells = 0.67 s a cell, here 1.0 s a cell); `retune natr-scan` for the 5 window sets, 1 000 re-deals a centre, seed 1125 (8.0 / 2.2 / 1.5 / 0.8 / 11.3 s); engine-cell comparison in `scan/engine-<class>.tsv`.

- **Stage 2 done (step 0, no money read, Chronicle L-1052):** label dumps on 9 classes rc 0; ruler guard s = 0.0910 (open, 4 662 positions) / 0.0921 (class i, 3 434), threshold 0.41 not reached: no edge flagged, 135 cells a window set (`cells-natr.tsv` sha256 a012ff35...). The relative filters leave NATR3 >= 0.22 % (lowest armed window 0.221 - 0.270 % by month and centre), so the bins (0, 0.18] and (0.18, 0.25] hold 0 positions in every month; (0.25, 0.35] holds 1 - 5 positions a month (run-H best, class i). Counts: `step0/step0-counts.md`; measure `step0/step0-measure.md`. Note: run G's contexts had dangling `natr` links, so a first label run with NATR3 = NaN was stopped unread and redone with a fresh 3-h series (180 candles) and 24-h series (1 440 candles) from `alpha-wickwin ctx`. Binaries built on srv from 008e2e4aa (md5 alpha-wickentry bd9e7d56, alpha-wickwin f6b55c13).
- **Stage 1 done (executor 3):** the critic FIX of PS-1433 Part 2 (`docs/research/reviews/tk1125-critic-2026-12-20-ps1433-part2.md`: (iii) (iv) (ix) + window sets) is registered as **PS-1434** (`--prereg`, amends PS-1433, body `prereg-amendment-2.md`) BEFORE any NATR money was read, and is in the code (`natr.rs`): drawdown floor in Z' = the worst single position of the whole book (centre, phase, month; >= 1 $), one re-deal permutation per draw shared by the 4 phases, the ruler guard only labels («below ruler resolution», nothing dropped, 135 cells a window set), label words on class i and open only (bar 975 of 1 000), classes ii / iii / iv tables only. Compile clean; `cargo test wickentry::` 94 passed, `wickfit::tests::natr_window_look` 1 passed. Part 2 critic verdict was read: FIX, applied; no other reading changed.

## Units and method in words
% of D0 = 10 000 $ (the book's start capital); S(R, m) = − (net $ of the positions the form throws in month m) × 30 / days of the month, in % of D0: the money the cut saves per 30 days (negative = the cut costs money); Z = the lowest of the three months of S (median of the 4 phases for a form, per phase in rule (a)). Month figures start from 0 at each calendar month (Oct 31 days, Nov 30, Dec 1-18 = 18 days); the drawdown is realised, in exit order, exits of one second together. «>e» keeps NATR3 strictly above e and throws the rest; «<e» keeps strictly below e; bands keep (e1, e2) strictly. NATR3 = mean true range of the 180 one-minute candles before the decision second of the position's first fill, in % of the price. Units of the table cells are in the header of each table. The control that the Python realised drawdown of all positions equals the engine book's `dd`: 324 of 324 (cell, phase, month) rows equal (`tables-label/label-control.txt`).

## Table 1: his four edges 0.5 / 1 / 1.5 / 2 % of the price (always printed; per month, month drawdown from 0)

**Empty low bins, read this first:** the bins up to 0.35 hold 0 - 5 positions a month not because low NATR is bad but because of the list of 25, the catalogue and the 2.5 % entry floor of the run-H best book (E2, ours): Headline item 4; the study cannot say «low NATR works» or «does not».

Each cell is `Oct . Nov . Dec 1-18`; «kept» = the positions inside the form, «thrown» = outside; positions are those of the no-cut cell, median of the 4 phases. The full per-phase rows: `scan/forms-detail-<class>.tsv`; the same for classes ii, iii, iv: `tables-natr/summary-<class>.md`.
### Window set i (class i: 4 190 windows kept by the stored rules)

#### centre ctrl1, window set i

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 544 / 100 . 593 / 159 . 343 / 52 | 2841 / 406 . 1111 / -621 . 1609 / -375 | 76 / 72 . 71 / 64 . 73 / 69 | 488 / 465 . 824 / 627 . 553 / 313 | -3.93 . 6.21 . 6.26 |
| >1 | 236 / 411 . 196 / 557 . 134 / 264 | 1380 / 1672 . 575 / 37 . 1154 / -64 | 76 / 74 . 68 / 70 . 75 / 72 | 488 / 586 . 824 / 234 . 553 / 318 | -16.18 . -0.37 . 1.06 |
| >1.5 | 118 / 527 . 79 / 671 . 55 / 344 | 1664 / 1611 . 178 / 386 . 421 / 727 | 84 / 73 . 68 / 69 . 70 / 73 | 488 / 167 . 824 / 176 . 553 / 434 | -15.59 . -3.86 . -12.12 |
| >2 | 54 / 592 . 32 / 718 . 30 / 369 | 960 / 2307 . 166 / 407 . 255 / 921 | 89 / 73 . 69 / 69 . 63 / 73 | 488 / 82 . 824 / 98 . 553 / 384 | -22.33 . -4.07 . -15.35 |
| <0.5 | 100 / 544 . 159 / 593 . 52 / 343 | 406 / 2841 . -621 / 1111 . -375 / 1609 | 72 / 76 . 64 / 71 . 69 / 73 | 488 / 90 . 824 / 855 . 553 / 533 | -27.49 . -11.11 . -26.82 |
| <1 | 411 / 236 . 557 / 196 . 264 / 134 | 1672 / 1380 . 37 / 575 . -64 / 1154 | 74 / 76 . 70 / 68 . 72 / 75 | 488 / 217 . 824 / 763 . 553 / 878 | -13.35 . -5.75 . -19.24 |
| <1.5 | 527 / 118 . 671 / 79 . 344 / 55 | 1611 / 1664 . 386 / 178 . 727 / 421 | 73 / 84 . 69 / 68 . 73 / 70 | 488 / 497 . 824 / 866 . 553 / 604 | -16.11 . -1.78 . -7.02 |
| <2 | 592 / 54 . 718 / 32 . 369 / 30 | 2307 / 960 . 407 / 166 . 921 / 255 | 73 / 89 . 69 / 69 . 73 / 63 | 488 / 524 . 824 / 878 . 553 / 532 | -9.29 . -1.66 . -4.24 |
| 0.5-1 | 308 / 336 . 399 / 356 . 210 / 186 | 1305 / 1786 . 545 / 11 . 403 / 743 | 75 / 74 . 72 / 66 . 72 / 74 | 488 / 211 . 824 / 534 . 553 / 378 | -17.28 . -0.11 . -12.39 |
| 0.5-1.5 | 427 / 218 . 512 / 240 . 290 / 106 | 1206 / 2069 . 1009 / -384 . 1184 / -47 | 73 / 78 . 71 / 65 . 73 / 69 | 488 / 486 . 824 / 601 . 553 / 282 | -20.02 . 3.84 . 0.79 |
| 0.5-2 | 492 / 156 . 560 / 192 . 316 / 81 | 1936 / 1375 . 1013 / -442 . 1296 / -241 | 74 / 78 . 71 / 65 . 74 / 68 | 488 / 502 . 824 / 602 . 553 / 263 | -13.30 . 4.42 . 4.02 |
| 1-1.5 | 119 / 529 . 116 / 636 . 80 / 316 | -255 / 3367 . 423 / 216 . 720 / 264 | 69 / 76 . 67 / 69 . 80 / 72 | 488 / 723 . 824 / 269 . 553 / 81 | -32.58 . -2.16 . -4.41 |
| 1-2 | 182 / 465 . 164 / 589 . 105 / 292 | 476 / 2706 . 481 / 214 . 985 / 125 | 73 / 76 . 68 / 70 . 80 / 71 | 488 / 628 . 824 / 220 . 553 / 133 | -26.18 . -2.14 . -2.08 |
| 1.5-2 | 64 / 582 . 48 / 704 . 26 / 372 | 678 / 2516 . 50 / 584 . 167 / 906 | 80 / 74 . 70 / 69 . 74 / 72 | 488 / 142 . 824 / 136 . 553 / 141 | -24.35 . -5.84 . -15.10 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 36 / 2 / 6 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.00 (re-deals beaten 0 of 1000); >0.35 -0.69 (re-deals beaten 0 of 1000); >0.5 -3.93 (re-deals beaten 0 of 1000); <2 -9.29 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

#### centre hbest, window set i

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 341 / 28 . 262 / 39 . 187 / 16 | 3644 / 397 . 2972 / 140 . 2603 / -35 | 76 / 84 . 76 / 64 . 78 / 70 | 968 / 972 . 596 / 689 . 460 / 421 | -3.84 . -1.40 . 0.59 |
| >1 | 208 / 162 . 134 / 160 . 106 / 100 | 1338 / 2715 . 2192 / 964 . 2013 / 485 | 74 / 80 . 80 / 71 . 82 / 72 | 968 / 1073 . 596 / 412 . 460 / 384 | -26.27 . -9.64 . -8.08 |
| >1.5 | 125 / 240 . 62 / 234 . 58 / 146 | 840 / 3374 . 380 / 2732 . 1273 / 1361 | 78 / 76 . 80 / 73 . 81 / 76 | 968 / 944 . 596 / 412 . 460 / 394 | -32.65 . -27.32 . -22.68 |
| >2 | 64 / 304 . 28 / 272 . 29 / 174 | -58 / 4293 . 30 / 3092 . 759 / 1867 | 73 / 78 . 85 / 73 . 81 / 77 | 968 / 808 . 596 / 462 . 460 / 367 | -41.55 . -30.92 . -31.12 |
| <0.5 | 28 / 341 . 39 / 262 . 16 / 187 | 397 / 3644 . 140 / 2972 . -35 / 2603 | 84 / 76 . 64 / 76 . 70 / 78 | 968 / 122 . 596 / 287 . 460 / 375 | -35.27 . -29.72 . -43.39 |
| <1 | 162 / 208 . 160 / 134 . 100 / 106 | 2715 / 1338 . 964 / 2192 . 485 / 2013 | 80 / 74 . 71 / 80 . 72 / 82 | 968 / 367 . 596 / 664 . 460 / 461 | -12.94 . -21.92 . -33.54 |
| <1.5 | 240 / 125 . 234 / 62 . 146 / 58 | 3374 / 840 . 2732 / 380 . 1361 / 1273 | 76 / 78 . 73 / 80 . 76 / 81 | 968 / 445 . 596 / 663 . 460 / 426 | -8.13 . -3.80 . -21.22 |
| <2 | 304 / 64 . 272 / 28 . 174 / 29 | 4293 / -58 . 3092 / 30 . 1867 / 759 | 78 / 73 . 73 / 85 . 77 / 81 | 968 / 478 . 596 / 617 . 460 / 423 | 0.56 . -0.30 . -12.64 |
| 0.5-1 | 134 / 236 . 124 / 174 . 82 / 122 | 2280 / 1775 . 824 / 2332 . 591 / 1823 | 79 / 76 . 72 / 76 . 72 / 80 | 968 / 367 . 596 / 723 . 460 / 181 | -17.18 . -23.32 . -30.39 |
| 0.5-1.5 | 214 / 154 . 198 / 101 . 130 / 74 | 2939 / 1233 . 2636 / 520 . 1409 / 1157 | 75 / 79 . 75 / 75 . 76 / 79 | 968 / 437 . 596 / 778 . 460 / 244 | -11.93 . -5.20 . -19.28 |
| 0.5-2 | 276 / 93 . 235 / 67 . 156 / 46 | 3856 / 335 . 3008 / 240 . 1912 / 673 | 77 / 76 . 75 / 72 . 77 / 77 | 968 / 424 . 596 / 689 . 460 / 275 | -3.24 . -2.40 . -11.22 |
| 1-1.5 | 82 / 287 . 73 / 228 . 48 / 157 | 474 / 3521 . 1790 / 1313 . 801 / 1676 | 69 / 79 . 79 / 73 . 84 / 75 | 968 / 399 . 596 / 92 . 460 / 200 | -34.07 . -13.13 . -27.94 |
| 1-2 | 143 / 228 . 106 / 190 . 76 / 130 | 1549 / 2623 . 2140 / 930 . 1296 / 1193 | 76 / 78 . 79 / 73 . 83 / 73 | 968 / 601 . 596 / 137 . 460 / 227 | -25.38 . -9.30 . -19.88 |
| 1.5-2 | 60 / 308 . 34 / 264 . 29 / 177 | 898 / 3197 . 380 / 2785 . 497 / 1859 | 83 / 76 . 76 / 74 . 81 / 76 | 968 / 280 . 596 / 171 . 460 / 131 | -30.94 . -27.85 . -30.99 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 39 / 4 / 1 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.00 (re-deals beaten 0 of 1000); >0.35 -1.49 (re-deals beaten 0 of 1000); >0.5 -3.84 (re-deals beaten 0 of 1000); 0.5-2 -11.22 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

#### centre hr7, window set i

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 326 / 25 . 250 / 36 . 176 / 17 | 3633 / 397 . 2988 / 80 . 2152 / -89 | 77 / 85 . 77 / 70 . 79 / 68 | 1096 / 1100 . 466 / 498 . 421 / 421 | -3.84 . -0.80 . 1.48 |
| >1 | 192 / 160 . 127 / 154 . 100 / 93 | 1222 / 2771 . 1876 / 912 . 1754 / 308 | 75 / 80 . 77 / 75 . 82 / 73 | 1096 / 1236 . 466 / 233 . 421 / 374 | -26.82 . -9.12 . -5.14 |
| >1.5 | 118 / 234 . 58 / 224 . 54 / 140 | 618 / 3410 . 582 / 2310 . 1019 / 1060 | 78 / 77 . 76 / 76 . 85 / 75 | 1096 / 1189 . 466 / 238 . 421 / 374 | -33.00 . -23.10 . -17.66 |
| >2 | 64 / 287 . 28 / 258 . 27 / 166 | 54 / 3929 . 316 / 2776 . 444 / 1619 | 78 / 77 . 77 / 76 . 85 / 77 | 1096 / 1074 . 466 / 197 . 421 / 359 | -38.03 . -27.76 . -26.98 |
| <0.5 | 25 / 326 . 36 / 250 . 17 / 176 | 397 / 3633 . 80 / 2988 . -89 / 2152 | 85 / 77 . 70 / 77 . 68 / 79 | 1096 / 107 . 466 / 300 . 421 / 369 | -35.16 . -29.88 . -35.86 |
| <1 | 160 / 192 . 154 / 127 . 93 / 100 | 2771 / 1222 . 912 / 1876 . 308 / 1754 | 80 / 75 . 75 / 77 . 73 / 82 | 1096 / 148 . 466 / 479 . 421 / 523 | -11.83 . -18.76 . -29.24 |
| <1.5 | 234 / 118 . 224 / 58 . 140 / 54 | 3410 / 618 . 2310 / 582 . 1060 / 1019 | 77 / 78 . 76 / 76 . 75 / 85 | 1096 / 280 . 466 / 428 . 421 / 451 | -5.98 . -5.82 . -16.99 |
| <2 | 287 / 64 . 258 / 28 . 166 / 27 | 3929 / 54 . 2776 / 316 . 1619 / 444 | 77 / 78 . 76 / 77 . 77 / 85 | 1096 / 561 . 466 / 440 . 421 / 430 | -0.52 . -3.16 . -7.39 |
| 0.5-1 | 136 / 218 . 118 / 164 . 75 / 118 | 2401 / 1643 . 900 / 1914 . 397 / 1665 | 79 / 76 . 77 / 75 . 74 / 80 | 1096 / 114 . 466 / 389 . 421 / 187 | -15.90 . -19.14 . -27.75 |
| 0.5-1.5 | 208 / 144 . 189 / 94 . 122 / 71 | 2994 / 1039 . 2362 / 606 . 1241 / 930 | 76 / 79 . 77 / 74 . 76 / 80 | 1096 / 283 . 466 / 423 . 421 / 216 | -10.05 . -6.06 . -15.51 |
| 0.5-2 | 262 / 90 . 222 / 64 . 148 / 44 | 3509 / 429 . 2828 / 342 . 1774 / 355 | 76 / 80 . 77 / 73 . 78 / 77 | 1096 / 561 . 466 / 417 . 421 / 226 | -4.15 . -3.42 . -5.91 |
| 1-1.5 | 74 / 279 . 68 / 218 . 46 / 146 | 605 / 3330 . 1327 / 1633 . 861 / 1328 | 72 / 79 . 77 / 75 . 80 / 78 | 1096 / 326 . 466 / 118 . 421 / 128 | -32.23 . -16.33 . -22.13 |
| 1-2 | 128 / 224 . 100 / 183 . 74 / 120 | 1098 / 2765 . 1748 / 1212 . 1393 / 752 | 74 / 79 . 77 / 75 . 83 / 76 | 1096 / 791 . 466 / 173 . 421 / 136 | -26.76 . -12.12 . -12.53 |
| 1.5-2 | 54 / 298 . 30 / 254 . 28 / 166 | 493 / 3381 . 421 / 2539 . 576 / 1487 | 78 / 77 . 76 / 76 . 87 / 77 | 1096 / 615 . 466 / 162 . 421 / 34 | -32.72 . -25.39 . -24.78 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 42 / 2 / 0 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.00 (re-deals beaten 0 of 1000); >0.35 -1.26 (re-deals beaten 0 of 1000); >0.5 -3.84 (re-deals beaten 0 of 1000); 0.5-2 -5.96 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

### Window set open (the whole open set: 12 712 windows)

#### centre ctrl1, window set open

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 644 / 121 . 617 / 176 . 374 / 57 | 2548 / 482 . 1252 / -596 . 1726 / -373 | 74 / 72 . 71 / 65 . 73 / 70 | 488 / 495 . 773 / 602 . 550 / 309 | -4.66 . 5.96 . 6.22 |
| >1 | 271 / 490 . 200 / 590 . 148 / 286 | 1434 / 1426 . 628 / 145 . 1232 / -67 | 76 / 73 . 68 / 71 . 76 / 72 | 488 / 579 . 773 / 223 . 550 / 313 | -13.80 . -1.45 . 1.11 |
| >1.5 | 138 / 626 . 81 / 710 . 62 / 372 | 1737 / 1318 . 217 / 502 . 488 / 767 | 83 / 72 . 69 / 70 . 71 / 73 | 488 / 164 . 773 / 176 . 550 / 434 | -12.75 . -5.02 . -12.78 |
| >2 | 65 / 700 . 32 / 759 . 34 / 400 | 984 / 2090 . 166 / 586 . 294 / 994 | 88 / 72 . 69 / 70 . 66 / 73 | 488 / 75 . 773 / 98 . 550 / 384 | -20.23 . -5.86 . -16.56 |
| <0.5 | 121 / 644 . 176 / 617 . 57 / 374 | 482 / 2548 . -596 / 1252 . -373 / 1726 | 72 / 74 . 65 / 71 . 70 / 73 | 488 / 75 . 773 / 841 . 550 / 531 | -24.66 . -12.52 . -28.77 |
| <1 | 490 / 271 . 590 / 200 . 286 / 148 | 1426 / 1434 . 145 / 628 . -67 / 1232 | 73 / 76 . 71 / 68 . 72 / 76 | 488 / 371 . 773 / 744 . 550 / 879 | -13.88 . -6.28 . -20.53 |
| <1.5 | 626 / 138 . 710 / 81 . 372 / 62 | 1318 / 1737 . 502 / 217 . 767 / 488 | 72 / 83 . 70 / 69 . 73 / 71 | 488 / 574 . 773 / 826 . 550 / 569 | -16.81 . -2.17 . -8.13 |
| <2 | 700 / 65 . 759 / 32 . 400 / 34 | 2090 / 984 . 586 / 166 . 994 / 294 | 72 / 88 . 70 / 69 . 73 / 66 | 488 / 560 . 773 / 827 . 550 / 502 | -9.52 . -1.66 . -4.91 |
| 0.5-1 | 368 / 392 . 418 / 378 . 229 / 203 | 927 / 1950 . 626 / 102 . 430 / 857 | 72 / 75 . 72 / 67 . 72 / 75 | 488 / 408 . 773 / 534 . 550 / 378 | -18.87 . -1.02 . -14.28 |
| 0.5-1.5 | 503 / 260 . 534 / 258 . 315 / 117 | 846 / 2218 . 1084 / -310 . 1226 / 24 | 71 / 78 . 72 / 66 . 73 / 71 | 488 / 612 . 773 / 586 . 550 / 278 | -21.47 . 3.10 . -0.39 |
| 0.5-2 | 578 / 188 . 584 / 209 . 344 / 89 | 1608 / 1504 . 1131 / -413 . 1367 / -204 | 72 / 78 . 71 / 66 . 74 / 69 | 488 / 572 . 773 / 576 . 550 / 263 | -14.55 . 4.13 . 3.39 |
| 1-1.5 | 132 / 629 . 118 / 674 . 86 / 346 | -268 / 3229 . 437 / 373 . 751 / 330 | 68 / 75 . 67 / 70 . 80 / 72 | 488 / 753 . 773 / 269 . 550 / 71 | -31.25 . -3.73 . -5.50 |
| 1-2 | 204 / 556 . 168 / 624 . 114 / 317 | 521 / 2499 . 540 / 320 . 1057 / 197 | 72 / 75 . 68 / 70 . 80 / 72 | 488 / 629 . 773 / 217 . 550 / 133 | -24.19 . -3.20 . -3.28 |
| 1.5-2 | 73 / 690 . 50 / 743 . 30 / 403 | 719 / 2231 . 88 / 700 . 211 / 1005 | 78 / 73 . 71 / 70 . 76 / 72 | 488 / 142 . 773 / 134 . 550 / 141 | -21.59 . -7.00 . -16.76 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 36 / 4 / 4 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.00 (re-deals beaten 0 of 1000); >0.35 -0.76 (re-deals beaten 0 of 1000); >0.5 -4.66 (re-deals beaten 0 of 1000); >0.71 -7.60 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

#### centre hbest, window set open

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 544 / 47 . 476 / 59 . 270 / 23 | 3535 / 434 . 4314 / 231 . 2927 / -5 | 75 / 74 . 74 / 66 . 74 / 71 | 2201 / 2208 . 748 / 836 . 519 / 522 | -4.20 . -2.31 . 0.08 |
| >1 | 306 / 285 . 242 / 292 . 152 / 146 | 25 / 3892 . 2382 / 2150 . 2334 / 682 | 73 / 77 . 75 / 72 . 78 / 70 | 2201 / 2921 . 748 / 835 . 519 / 442 | -37.66 . -21.50 . -11.37 |
| >1.5 | 178 / 414 . 114 / 420 . 78 / 216 | -553 / 4430 . 119 / 4438 . 1224 / 1867 | 77 / 74 . 72 / 74 . 75 / 74 | 2201 / 2705 . 748 / 904 . 519 / 466 | -42.87 . -44.38 . -31.12 |
| >2 | 96 / 496 . 50 / 482 . 36 / 256 | -1710 / 5493 . -43 / 4450 . 791 / 2394 | 75 / 75 . 76 / 74 . 83 / 73 | 2201 / 2807 . 748 / 605 . 519 / 425 | -53.16 . -44.50 . -39.89 |
| <0.5 | 47 / 544 . 59 / 476 . 23 / 270 | 434 / 3535 . 231 / 4314 . -5 / 2927 | 74 / 75 . 66 / 74 . 71 / 74 | 2201 / 122 . 748 / 243 . 519 / 407 | -34.21 . -43.14 . -48.79 |
| <1 | 285 / 306 . 292 / 242 . 146 / 152 | 3892 / 25 . 2150 / 2382 . 682 / 2334 | 77 / 73 . 72 / 75 . 70 / 78 | 2201 / 398 . 748 / 782 . 519 / 405 | -0.24 . -23.82 . -38.89 |
| <1.5 | 414 / 178 . 420 / 114 . 216 / 78 | 4430 / -553 . 4438 / 119 . 1867 / 1224 | 74 / 77 . 74 / 72 . 74 / 75 | 2201 / 503 . 748 / 762 . 519 / 365 | 5.35 . -1.19 . -20.41 |
| <2 | 496 / 96 . 482 / 50 . 256 / 36 | 5493 / -1710 . 4450 / -43 . 2394 / 791 | 75 / 75 . 74 / 76 . 73 / 83 | 2201 / 619 . 748 / 639 . 519 / 397 | 16.55 . 0.43 . -13.19 |
| 0.5-1 | 238 / 354 . 230 / 304 . 124 / 174 | 3433 / 439 . 1912 / 2653 . 726 / 2305 | 77 / 73 . 74 / 74 . 70 / 77 | 2201 / 368 . 748 / 733 . 519 / 327 | -4.25 . -26.53 . -38.42 |
| 0.5-1.5 | 367 / 224 . 359 / 176 . 194 / 100 | 4015 / -161 . 4195 / 390 . 1896 / 1189 | 74 / 77 . 74 / 71 . 74 / 74 | 2201 / 512 . 748 / 840 . 519 / 305 | 1.55 . -3.90 . -19.81 |
| 0.5-2 | 448 / 143 . 427 / 106 . 233 / 60 | 5079 / -1318 . 4255 / 225 . 2422 / 737 | 75 / 74 . 74 / 70 . 73 / 78 | 2201 / 588 . 748 / 680 . 519 / 391 | 12.75 . -2.25 . -12.28 |
| 1-1.5 | 129 / 464 . 128 / 406 . 74 / 222 | 601 / 3541 . 2263 / 2321 . 1243 / 1859 | 66 / 77 . 76 / 73 . 82 / 72 | 2201 / 564 . 748 / 188 . 519 / 212 | -34.27 . -23.21 . -30.99 |
| 1-2 | 210 / 384 . 194 / 341 . 114 / 183 | 1735 / 2420 . 2356 / 2156 . 1826 / 1408 | 73 / 76 . 75 / 72 . 78 / 73 | 2201 / 882 . 748 / 673 . 519 / 263 | -23.42 . -21.56 . -23.46 |
| 1.5-2 | 86 / 510 . 65 / 470 . 40 / 253 | 1052 / 2974 . 130 / 4420 . 526 / 2372 | 80 / 74 . 71 / 74 . 70 / 75 | 2201 / 430 . 748 / 677 . 519 / 135 | -28.78 . -44.20 . -39.54 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 33 / 8 / 3 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.39 (re-deals beaten 0 of 1000); >0.35 -1.41 (re-deals beaten 0 of 1000); >0.5 -4.34 (re-deals beaten 0 of 1000); 0.5-2 -12.28 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

#### centre hr7, window set open

| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |
|---|---|---|---|---|---|
| >0.5 | 518 / 44 . 450 / 56 . 252 / 24 | 2942 / 473 . 5159 / 307 . 2886 / -16 | 76 / 78 . 76 / 72 . 78 / 69 | 2276 / 2343 . 475 / 484 . 438 / 438 | -4.58 . -3.07 . 0.27 |
| >1 | 284 / 279 . 234 / 280 . 138 / 141 | -518 / 3920 . 3048 / 2272 . 2142 / 728 | 73 / 79 . 76 / 75 . 81 / 73 | 2276 / 3477 . 475 / 238 . 438 / 385 | -37.93 . -22.71 . -12.14 |
| >1.5 | 173 / 394 . 111 / 401 . 66 / 210 | -1263 / 4587 . 1399 / 3984 . 974 / 1896 | 76 / 76 . 75 / 75 . 84 / 75 | 2276 / 3575 . 475 / 252 . 438 / 394 | -44.39 . -39.84 . -31.61 |
| >2 | 92 / 473 . 52 / 460 . 32 / 244 | -1868 / 5242 . 369 / 5026 . 415 / 2455 | 77 / 76 . 72 / 76 . 86 / 77 | 2276 / 3179 . 475 / 267 . 438 / 430 | -50.73 . -50.26 . -40.91 |
| <0.5 | 44 / 518 . 56 / 450 . 24 / 252 | 473 / 2942 . 307 / 5159 . -16 / 2886 | 78 / 76 . 72 / 76 . 69 / 78 | 2276 / 107 . 475 / 264 . 438 / 362 | -28.47 . -51.59 . -48.10 |
| <1 | 279 / 284 . 280 / 234 . 141 / 138 | 3920 / -518 . 2272 / 3048 . 728 / 2142 | 79 / 73 . 75 / 76 . 73 / 81 | 2276 / 187 . 475 / 376 . 438 / 413 | 5.01 . -30.48 . -35.69 |
| <1.5 | 394 / 173 . 401 / 111 . 210 / 66 | 4587 / -1263 . 3984 / 1399 . 1896 / 974 | 76 / 76 . 75 / 75 . 75 / 84 | 2276 / 353 . 475 / 338 . 438 / 401 | 12.22 . -13.99 . -16.23 |
| <2 | 473 / 92 . 460 / 52 . 244 / 32 | 5242 / -1868 . 5026 / 369 . 2455 / 415 | 76 / 77 . 76 / 72 . 77 / 86 | 2276 / 665 . 475 / 346 . 438 / 424 | 18.08 . -3.69 . -6.92 |
| 0.5-1 | 234 / 330 . 218 / 290 . 118 / 160 | 3458 / -58 . 2076 / 3333 . 745 / 2125 | 80 / 74 . 76 / 75 . 74 / 79 | 2276 / 187 . 475 / 378 . 438 / 241 | 0.56 . -33.33 . -35.42 |
| 0.5-1.5 | 348 / 218 . 340 / 170 . 188 / 90 | 4114 / -774 . 3760 / 1646 . 1959 / 957 | 76 / 77 . 76 / 74 . 76 / 80 | 2276 / 357 . 475 / 428 . 438 / 256 | 7.49 . -16.46 . -15.96 |
| 0.5-2 | 428 / 138 . 399 / 106 . 220 / 56 | 4763 / -1389 . 4802 / 762 . 2471 / 399 | 76 / 77 . 76 / 72 . 78 / 78 | 2276 / 705 . 475 / 391 . 438 / 319 | 13.44 . -7.62 . -6.65 |
| 1-1.5 | 114 / 454 . 118 / 390 . 72 / 208 | 757 / 2601 . 1665 / 3678 . 1355 / 1702 | 68 / 78 . 76 / 75 . 80 / 77 | 2276 / 476 . 475 / 211 . 438 / 129 | -25.17 . -36.78 . -28.37 |
| 1-2 | 192 / 372 . 182 / 329 . 108 / 174 | 1449 / 1925 . 2690 / 2638 . 1745 / 1144 | 71 / 79 . 77 / 75 . 81 / 75 | 2276 / 1051 . 475 / 207 . 438 / 261 | -18.63 . -26.38 . -19.06 |
| 1.5-2 | 81 / 486 . 62 / 452 . 35 / 242 | 692 / 2752 . 1041 / 4407 . 540 / 2312 | 75 / 76 . 78 / 75 . 84 / 77 | 2276 / 795 . 475 / 173 . 438 / 254 | -26.63 . -44.07 . -38.53 |

Forms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: 26 / 18 / 0 / 0 of 44. Forms with Z > 0 in all 4 phases: 0. Best by median-phase Z (% of D0 per 30 d): >0.18 -0.00 (re-deals beaten 0 of 1000); >0.25 -0.33 (re-deals beaten 0 of 1000); >0.35 -1.29 (re-deals beaten 0 of 1000); >0.5 -4.58 (re-deals beaten 0 of 1000); <2 -6.93 (re-deals beaten 0 of 1000). Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median -0.00, 95th percentile -0.00, maximum -0.00; null of Z' (net / drawdown difference): median 0.00, 95th 0.00.
Label words (loss / drawdown): not distinguishable at this step / not distinguishable at this step: 44.

## Table 2: the 9 fixed NATR3 bins (his 4 edges plus 0.18 / 0.25 / 0.35 / 0.71)

#### Table 2, the 9 bins, run-H best (cell 1000), class i, NATR3 at the first fill

Cell = positions | net $ | win rate % | realised drawdown $ of the bin's own positions in exit order (month starts at 0); median of the 4 phases; D0 = 10 000 $; a bin is (lower edge, upper edge].

| NATR at the entry = the decision second of the first fill (% of the price) | Oct | Nov | Dec 1-18 |
|---|---|---|---|
| (0, 0.18] | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |
| (0.18, 0.25] | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |
| (0.25, 0.35] | 4.5 \| 154 \| 100.0 \| 0 | 5 \| -6 \| 55.0 \| 42 | 1 \| -2 \| 66.7 \| 5 |
| (0.35, 0.5] | 24 \| 252 \| 81.3 \| 122 | 33.5 \| 157 \| 64.2 \| 276 | 15 \| -43 \| 73.2 \| 369 |
| (0.5, 0.71] | 52.5 \| 1054 \| 76.2 \| 84 | 53 \| 117 \| 67.9 \| 838 | 37.5 \| 461 \| 73.6 \| 112 |
| (0.71, 1] | 81.5 \| 1273 \| 80.1 \| 386 | 72.5 \| 794 \| 75.2 \| 303 | 45 \| 155 \| 69.5 \| 163 |
| (1, 1.5] | 82 \| 474 \| 69.4 \| 399 | 73 \| 1790 \| 78.8 \| 92 | 47.5 \| 801 \| 84.2 \| 200 |
| (1.5, 2] | 60.5 \| 898 \| 82.9 \| 280 | 33.5 \| 380 \| 75.8 \| 171 | 29 \| 497 \| 81.4 \| 131 |
| > 2 | 64.5 \| -58 \| 73.0 \| 808 | 28.5 \| 30 \| 84.8 \| 462 | 29 \| 759 \| 81.0 \| 367 |
| unknown | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |

#### Table 2, the 9 bins, run-H best (cell 1000), the whole open set, NATR3 at the first fill

Cell = positions | net $ | win rate % | realised drawdown $ of the bin's own positions in exit order (month starts at 0); median of the 4 phases; D0 = 10 000 $; a bin is (lower edge, upper edge].

| NATR at the entry = the decision second of the first fill (% of the price) | Oct | Nov | Dec 1-18 |
|---|---|---|---|
| (0, 0.18] | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |
| (0.18, 0.25] | 0 \| 0 \|  \| 0 | 1 \| 39 \| 100.0 \| 0 | 0 \| 0 \|  \| 0 |
| (0.25, 0.35] | 6 \| 146 \| 83.3 \| 13 | 7.5 \| 40 \| 70.8 \| 42 | 2 \| 13 \| 75.0 \| 5 |
| (0.35, 0.5] | 40.5 \| 292 \| 72.3 \| 122 | 50.5 \| 165 \| 64.4 \| 296 | 20 \| -22 \| 70.8 \| 397 |
| (0.5, 0.71] | 102.5 \| 1549 \| 76.6 \| 142 | 108 \| 664 \| 71.1 \| 837 | 59 \| 313 \| 68.9 \| 223 |
| (0.71, 1] | 135.5 \| 1943 \| 78.1 \| 386 | 122 \| 1235 \| 75.3 \| 335 | 66.5 \| 395 \| 69.9 \| 178 |
| (1, 1.5] | 129 \| 601 \| 66.4 \| 564 | 128.5 \| 2263 \| 75.9 \| 188 | 74 \| 1243 \| 82.5 \| 212 |
| (1.5, 2] | 85.5 \| 1052 \| 79.9 \| 430 | 65 \| 130 \| 71.2 \| 677 | 40.5 \| 526 \| 69.6 \| 135 |
| > 2 | 96 \| -1710 \| 74.7 \| 2807 | 49.5 \| -43 \| 75.8 \| 605 | 36 \| 791 \| 83.2 \| 425 |
| unknown | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 | 0 \| 0 \|  \| 0 |

The same for run-H rank 7 and `ctrl:1`, the nine classes and the 24-h column: `tables-label/label-<class>-3h.md`, `-24h.md`; the share of the month's armed windows per bin, binned at the window's first ARMED second (the arming moment, not the fill; the same-moment pairs are in Table 2c): `tables-label/armed-<class>-3h.md` (run-H best, class i, share of the month's armed windows Oct / Nov / Dec: (0.25, 0.35] 5.0 / 5.9 / 2.6 %, (0.35, 0.5] 21.8 / 24.4 / 15.1 %, (0.5, 0.71] 29.0 / 28.2 / 28.9 %, (0.71, 1] 21.9 / 20.8 / 23.9 %, (1, 1.5] 12.9 / 11.8 / 16.9 %, (1.5, 2] 5.0 / 5.5 / 8.0 %, above 2 4.2 / 3.4 / 4.6 %; bins up to 0.25 hold 0.1 %).

### Table 2c: the same bins at ONE moment, counts (run-H best, class i, phase 0; the other centres and classes: `step0/onemoment-tables.md`; per-month headline with the 4-phase band: `step0/onemoment-headline.md`)
A bin of the table A is the NATR3 at the first fill (a window with a position by its first position's first fill; a window with no position has no fill moment and is counted apart); a bin of the table B is the NATR3 at the first armed second (a position by the arming NATR of its own window). Coin-day = coin x UTC day of the entry. **The low bins are thin because of the list of 25, the catalogue and the run-H 2.5 % entry floor E2 (OURS), Headline item 4.** Repeats: positions per coin-day mean / max and the top-3 coin-days per bin are printed; 3 coin-days hold 35 / 47 / 38 % of the bin above 2 %.
#### hbest, class i, Oct: 372 positions, 1508 armed windows, 270 windows with >= 1 position, 1238 armed windows with no position; distinct coin-days 117 by the day of the entry, 117 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 5 | 1.3 | 5 | 1.9 | 5 | 1.00 / 1 | 1 + 1 + 1 = 3 (60 %) |
| (0.35, 0.5] | 23 | 6.2 | 22 | 8.1 | 18 | 1.28 / 2 | 2 + 2 + 2 = 6 (26 %) |
| (0.5, 0.71] | 52 | 14.0 | 48 | 17.8 | 43 | 1.21 / 3 | 3 + 3 + 2 = 8 (15 %) |
| (0.71, 1] | 82 | 22.0 | 59 | 21.9 | 53 | 1.55 / 6 | 6 + 5 + 4 = 15 (18 %) |
| (1, 1.5] | 85 | 22.8 | 64 | 23.7 | 50 | 1.70 / 4 | 4 + 4 + 4 = 12 (14 %) |
| (1.5, 2] | 56 | 15.1 | 37 | 13.7 | 34 | 1.65 / 7 | 7 + 5 + 3 = 15 (27 %) |
| > 2 | 69 | 18.5 | 35 | 13.0 | 19 | 3.63 / 9 | 9 + 8 + 7 = 24 (35 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 372 | 100.0 | 270 | 100.0 | 117 | 3.18 | |
| armed windows with no position (no fill moment) | 0 | | 1238 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 2 | 0.1 | 0.1 | 1 | 50.0 | 1 | 0.3 |
| (0.25, 0.35] | 76 | 5.0 | 3.6 | 5 | 6.6 | 5 | 1.3 |
| (0.35, 0.5] | 329 | 21.8 | 17.5 | 26 | 7.9 | 31 | 8.3 |
| (0.5, 0.71] | 437 | 29.0 | 26.6 | 53 | 12.1 | 74 | 19.9 |
| (0.71, 1] | 331 | 21.9 | 22.2 | 66 | 19.9 | 82 | 22.0 |
| (1, 1.5] | 194 | 12.9 | 14.7 | 53 | 27.3 | 71 | 19.1 |
| (1.5, 2] | 76 | 5.0 | 7.8 | 33 | 43.4 | 50 | 13.4 |
| > 2 | 63 | 4.2 | 7.5 | 33 | 52.4 | 58 | 15.6 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

#### hbest, class i, Nov: 312 positions, 1633 armed windows, 249 windows with >= 1 position, 1384 armed windows with no position; distinct coin-days 117 by the day of the entry, 117 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 4 | 1.3 | 4 | 1.6 | 4 | 1.00 / 1 | 1 + 1 + 1 = 3 (75 %) |
| (0.35, 0.5] | 31 | 9.9 | 31 | 12.4 | 26 | 1.19 / 3 | 3 + 2 + 2 = 7 (23 %) |
| (0.5, 0.71] | 56 | 17.9 | 49 | 19.7 | 44 | 1.27 / 4 | 4 + 3 + 3 = 10 (18 %) |
| (0.71, 1] | 74 | 23.7 | 62 | 24.9 | 54 | 1.37 / 4 | 4 + 3 + 3 = 10 (14 %) |
| (1, 1.5] | 74 | 23.7 | 54 | 21.7 | 42 | 1.76 / 7 | 7 + 4 + 3 = 14 (19 %) |
| (1.5, 2] | 41 | 13.1 | 30 | 12.0 | 24 | 1.71 / 4 | 4 + 3 + 3 = 10 (24 %) |
| > 2 | 32 | 10.3 | 19 | 7.6 | 16 | 2.00 / 7 | 7 + 5 + 3 = 15 (47 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 312 | 100.0 | 249 | 100.0 | 117 | 2.67 | |
| armed windows with no position (no fill moment) | 0 | | 1384 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 1 | 0.1 | 0.1 | 1 | 100.0 | 1 | 0.3 |
| (0.25, 0.35] | 96 | 5.9 | 4.7 | 5 | 5.2 | 5 | 1.6 |
| (0.35, 0.5] | 398 | 24.4 | 23.3 | 38 | 9.5 | 45 | 14.4 |
| (0.5, 0.71] | 460 | 28.2 | 26.7 | 49 | 10.7 | 56 | 17.9 |
| (0.71, 1] | 340 | 20.8 | 22.3 | 63 | 18.5 | 76 | 24.4 |
| (1, 1.5] | 192 | 11.8 | 12.8 | 46 | 24.0 | 65 | 20.8 |
| (1.5, 2] | 90 | 5.5 | 6.2 | 23 | 25.6 | 30 | 9.6 |
| > 2 | 56 | 3.4 | 4.0 | 24 | 42.9 | 34 | 10.9 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

#### hbest, class i, Dec 1-18: 187 positions, 1019 armed windows, 152 windows with >= 1 position, 867 armed windows with no position; distinct coin-days 86 by the day of the entry, 86 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 1 | 0.5 | 1 | 0.7 | 1 | 1.00 / 1 | 1 = 1 (100 %) |
| (0.35, 0.5] | 14 | 7.5 | 13 | 8.6 | 11 | 1.27 / 3 | 3 + 2 + 1 = 6 (43 %) |
| (0.5, 0.71] | 39 | 20.9 | 32 | 21.1 | 31 | 1.26 / 2 | 2 + 2 + 2 = 6 (15 %) |
| (0.71, 1] | 33 | 17.6 | 31 | 20.4 | 28 | 1.18 / 3 | 3 + 2 + 2 = 7 (21 %) |
| (1, 1.5] | 47 | 25.1 | 35 | 23.0 | 28 | 1.68 / 6 | 6 + 4 + 3 = 13 (28 %) |
| (1.5, 2] | 27 | 14.4 | 21 | 13.8 | 18 | 1.50 / 6 | 6 + 3 + 3 = 12 (44 %) |
| > 2 | 26 | 13.9 | 19 | 12.5 | 14 | 1.86 / 4 | 4 + 3 + 3 = 10 (38 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 187 | 100.0 | 152 | 100.0 | 86 | 2.17 | |
| armed windows with no position (no fill moment) | 0 | | 867 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.25, 0.35] | 26 | 2.6 | 2.0 | 1 | 3.8 | 1 | 0.5 |
| (0.35, 0.5] | 154 | 15.1 | 13.9 | 14 | 9.1 | 19 | 10.2 |
| (0.5, 0.71] | 294 | 28.9 | 29.0 | 37 | 12.6 | 42 | 22.5 |
| (0.71, 1] | 244 | 23.9 | 23.9 | 30 | 12.3 | 35 | 18.7 |
| (1, 1.5] | 172 | 16.9 | 18.2 | 34 | 19.8 | 45 | 24.1 |
| (1.5, 2] | 82 | 8.0 | 8.1 | 19 | 23.2 | 22 | 11.8 |
| > 2 | 47 | 4.6 | 4.8 | 17 | 36.2 | 23 | 12.3 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

## NATR money per fine bin (the owner's order; Chronicle amendment PS-1435, corrected by PS-1436; label only, no rule changed, nothing dropped, `Drop basis: none`)
Owner words: «надо изменить шаг отсечек. видишь больше 1 и больше 2 огромные минусы. надо понять где» · «по 025 считай» (the 0.1 step first relayed was REPLACED; no 0.1 money was computed). The 13 bins are fixed in PS-1435 before the money was read and never merged or moved: <= 0.25, (0.25, 0.5], (0.5, 0.75], (0.75, 1], (1, 1.25], (1.25, 1.5], (1.5, 1.75], (1.75, 2], (2, 2.25], (2.25, 2.5], (2.5, 2.75], (2.75, 3], > 3 (% of the price; NATR3 = the mean true range of the last 180 one-minute candles at the decision second of the first fill; ruler ours, edges his). Per centre (run-H best = 1000, run-H rank 7 = 2000, live R2 `ctrl:1` = 3000) x class (i, the whole open set) x month (Oct, Nov, Dec 1-18; the month = the block of the position) x 4 phases; the cells below are the median over the 4 phases (the min - max band is in `fine/fine-bins.md`). Per bin `fine/fine-bins.md` has positions, net $, net % of D0 (10 000 $) per 30 days, net $ per position, win rate, the worst position $, coin-days, the top coin-day (largest |net|) with its net $ and its share of the bin's net; a bin whose median phase has fewer than 10 positions is marked thin. Check: the bins add to the dump's positions and to the engine book's `n_pos` in 72 of 72 (class, centre, month, phase) cells. **In his notation «> X» KEEPS NATR3 above X and THROWS NATR3 <= X (the cumulative line below is the KEPT book; PS-1435 had labelled it «what the cut would throw»: corrected by PS-1436, the numbers did not change).**

### Money per bin (positions / net $ / net $ per position / worst position $; median over the 4 phases; `thin` = fewer than 10 positions in the median phase)
#### hbest, class i

| NATR3 at the first fill (% of the price) | Oct: positions / net $ / net per position / worst $ | Nov: positions / net $ / net per position / worst $ | Dec 1-18: positions / net $ / net per position / worst $ |
|---|---|---|---|
| <= 0.25 | 0 / 0 / - / - thin | 0 / 0 / - / - thin | 0 / 0 / - / - thin |
| (0.25, 0.5] | 28 / 397 / 14.8 / -86 | 39 / 140 / 3.6 / -151 | 16 / -35 / -1.6 / -223 |
| (0.5, 0.75] | 64 / 1204 / 18.8 / -114 | 66 / 289 / 4.8 / -387 | 48 / 400 / 8.0 / -143 |
| (0.75, 1] | 70 / 1123 / 15.6 / -344 | 60 / 465 / 8.3 / -241 | 33 / 211 / 7.9 / -99 |
| (1, 1.25] | 48 / 386 / 8.1 / -236 | 48 / 1068 / 22.5 / -87 | 26 / 587 / 22.6 / -144 |
| (1.25, 1.5] | 34 / 127 / 4.2 / -260 | 25 / 688 / 29.0 / -22 | 22 / 174 / 8.3 / -125 |
| (1.5, 1.75] | 33 / 582 / 17.6 / -166 | 18 / 236 / 14.8 / -75 | 20 / 350 / 18.9 / -65 |
| (1.75, 2] | 28 / 329 / 11.5 / -263 | 17 / 133 / 7.6 / -118 | 10 / 148 / 15.7 / -131 |
| (2, 2.25] | 14 / 72 / 4.3 / -129 | 8 / 119 / 17.3 / -4 thin | 10 / 200 / 19.2 / -18 |
| (2.25, 2.5] | 8 / 160 / 19.6 / -145 thin | 6 / -22 / -2.9 / -126 thin | 4 / -180 / -42.1 / -267 thin |
| (2.5, 2.75] | 10 / 182 / 18.0 / -176 | 4 / -42 / -10.5 / -195 thin | 4 / 178 / 43.6 / 8 thin |
| (2.75, 3] | 14 / -23 / -1.6 / -122 | 6 / -84 / -17.1 / -206 thin | 4 / 387 / 120.5 / 13 thin |
| > 3 | 18 / -361 / -21.6 / -553 | 4 / 109 / 24.1 / 3 thin | 9 / 268 / 29.7 / -83 thin |

#### hr7, class i

| NATR3 at the first fill (% of the price) | Oct: positions / net $ / net per position / worst $ | Nov: positions / net $ / net per position / worst $ | Dec 1-18: positions / net $ / net per position / worst $ |
|---|---|---|---|
| <= 0.25 | 0 / 0 / - / - thin | 0 / 0 / - / - thin | 0 / 0 / - / - thin |
| (0.25, 0.5] | 25 / 397 / 15.6 / -63 | 36 / 80 / 2.3 / -199 | 17 / -89 / -4.4 / -217 |
| (0.5, 0.75] | 70 / 1161 / 16.8 / -80 | 62 / 591 / 10.0 / -201 | 45 / 269 / 6.0 / -118 |
| (0.75, 1] | 68 / 1240 / 18.9 / -114 | 58 / 309 / 5.0 / -317 | 29 / 190 / 7.5 / -90 |
| (1, 1.25] | 42 / 426 / 10.3 / -236 | 46 / 795 / 17.3 / -114 | 25 / 644 / 24.8 / -54 |
| (1.25, 1.5] | 32 / 181 / 6.1 / -95 | 22 / 523 / 26.5 / -24 | 22 / 213 / 10.3 / -113 |
| (1.5, 1.75] | 30 / 599 / 19.6 / -71 | 16 / 161 / 10.9 / -149 | 18 / 329 / 17.8 / -24 |
| (1.75, 2] | 24 / -91 / -3.5 / -561 | 16 / 230 / 15.8 / -52 | 10 / 258 / 25.5 / -9 |
| (2, 2.25] | 12 / -214 / -18.7 / -171 | 8 / 174 / 20.8 / -4 thin | 8 / 89 / 11.5 / -14 thin |
| (2.25, 2.5] | 9 / 200 / 21.9 / -50 thin | 6 / -46 / -7.6 / -156 thin | 4 / -195 / -45.2 / -264 thin |
| (2.5, 2.75] | 10 / 321 / 30.6 / -11 | 4 / 158 / 40.1 / -5 thin | 4 / 164 / 41.2 / 13 thin |
| (2.75, 3] | 12 / 32 / 2.7 / -180 | 4 / -48 / -10.9 / -119 thin | 4 / 357 / 103.1 / 13 thin |
| > 3 | 19 / -435 / -23.8 / -794 | 5 / 58 / 12.5 / -5 thin | 6 / 117 / 17.3 / -77 thin |

#### ctrl1, class i

| NATR3 at the first fill (% of the price) | Oct: positions / net $ / net per position / worst $ | Nov: positions / net $ / net per position / worst $ | Dec 1-18: positions / net $ / net per position / worst $ |
|---|---|---|---|
| <= 0.25 | 0 / 0 / - / - thin | 0 / 0 / - / - thin | 0 / 0 / - / - thin |
| (0.25, 0.5] | 100 / 406 / 4.0 / -56 | 159 / -621 / -3.9 / -407 | 52 / -375 / -6.9 / -301 |
| (0.5, 0.75] | 202 / 883 / 4.4 / -159 | 242 / 143 / 0.6 / -450 | 134 / 99 / 0.8 / -161 |
| (0.75, 1] | 108 / 465 / 4.4 / -160 | 155 / 435 / 2.8 / -246 | 74 / 241 / 3.4 / -104 |
| (1, 1.25] | 67 / 77 / 1.2 / -134 | 79 / 564 / 7.8 / -61 | 48 / 342 / 8.0 / -54 |
| (1.25, 1.5] | 50 / -258 / -5.2 / -225 | 36 / -192 / -5.2 / -190 | 32 / 364 / 11.6 / -51 |
| (1.5, 1.75] | 41 / 393 / 10.2 / -112 | 33 / 17 / 0.6 / -130 | 16 / -38 / -2.3 / -73 |
| (1.75, 2] | 23 / 299 / 13.0 / -53 | 14 / 28 / 1.8 / -74 | 10 / 154 / 17.2 / -3 thin |
| (2, 2.25] | 15 / 177 / 12.2 / -55 | 12 / 68 / 6.4 / -27 | 9 / -16 / -1.5 / -46 thin |
| (2.25, 2.5] | 4 / 38 / 9.8 / -20 thin | 6 / 22 / 3.7 / -22 thin | 5 / -130 / -23.0 / -179 thin |
| (2.5, 2.75] | 10 / 185 / 20.2 / 4 | 4 / 17 / 3.1 / -31 thin | 4 / -62 / -15.6 / -211 thin |
| (2.75, 3] | 12 / 294 / 24.5 / -38 | 6 / 76 / 17.0 / -4 thin | 2 / 191 / 139.9 / 102 thin |
| > 3 | 14 / 293 / 20.2 / -25 | 4 / -23 / -5.1 / -32 thin | 8 / 278 / 26.9 / -30 thin |

#### hbest, class open

| NATR3 at the first fill (% of the price) | Oct: positions / net $ / net per position / worst $ | Nov: positions / net $ / net per position / worst $ | Dec 1-18: positions / net $ / net per position / worst $ |
|---|---|---|---|
| <= 0.25 | 0 / 0 / - / - thin | 1 / 39 / 64.9 / 65 thin | 0 / 0 / - / - thin |
| (0.25, 0.5] | 47 / 434 / 9.1 / -86 | 58 / 198 / 3.3 / -175 | 23 / -5 / -0.6 / -223 |
| (0.5, 0.75] | 127 / 2061 / 16.2 / -114 | 130 / 865 / 6.4 / -387 | 72 / 424 / 5.9 / -144 |
| (0.75, 1] | 112 / 1467 / 13.0 / -344 | 99 / 1034 / 10.6 / -241 | 52 / 298 / 6.4 / -123 |
| (1, 1.25] | 75 / 386 / 5.2 / -243 | 77 / 1756 / 22.2 / -87 | 40 / 792 / 19.2 / -144 |
| (1.25, 1.5] | 54 / 303 / 6.4 / -260 | 52 / 530 / 10.0 / -188 | 33 / 299 / 9.1 / -125 |
| (1.5, 1.75] | 42 / 765 / 17.2 / -166 | 36 / -289 / -8.0 / -538 | 30 / 325 / 10.8 / -67 |
| (1.75, 2] | 42 / 307 / 8.0 / -263 | 29 / 419 / 14.8 / -118 | 14 / 220 / 15.9 / -135 |
| (2, 2.25] | 22 / 12 / 0.3 / -223 | 20 / -70 / -7.9 / -335 | 14 / 256 / 16.9 / -24 |
| (2.25, 2.5] | 20 / 437 / 22.2 / -145 | 8 / 21 / 2.5 / -126 thin | 6 / -143 / -23.9 / -267 thin |
| (2.5, 2.75] | 14 / -1717 / -120.3 / -1908 | 5 / -20 / -4.0 / -195 thin | 4 / 178 / 43.6 / 8 thin |
| (2.75, 3] | 16 / -1 / -0.1 / -122 | 8 / -94 / -13.1 / -212 thin | 4 / 387 / 120.5 / 13 thin |
| > 3 | 25 / -400 / -16.0 / -553 | 9 / 230 / 24.4 / -23 thin | 10 / 211 / 20.9 / -100 thin |

#### hr7, class open

| NATR3 at the first fill (% of the price) | Oct: positions / net $ / net per position / worst $ | Nov: positions / net $ / net per position / worst $ | Dec 1-18: positions / net $ / net per position / worst $ |
|---|---|---|---|
| <= 0.25 | 0 / 0 / - / - thin | 1 / 33 / 51.0 / 51 thin | 0 / 0 / - / - thin |
| (0.25, 0.5] | 44 / 473 / 10.5 / -68 | 56 / 282 / 5.3 / -199 | 24 / -16 / -0.4 / -217 |
| (0.5, 0.75] | 130 / 1722 / 13.2 / -116 | 124 / 1274 / 10.0 / -201 | 70 / 424 / 5.9 / -118 |
| (0.75, 1] | 106 / 1717 / 16.4 / -114 | 95 / 721 / 7.3 / -317 | 49 / 347 / 7.1 / -138 |
| (1, 1.25] | 66 / 470 / 7.4 / -250 | 75 / 1134 / 15.1 / -114 | 40 / 1012 / 24.6 / -54 |
| (1.25, 1.5] | 49 / 288 / 6.3 / -152 | 47 / 552 / 12.9 / -110 | 32 / 319 / 10.6 / -113 |
| (1.5, 1.75] | 42 / 719 / 17.3 / -75 | 34 / 392 / 12.3 / -149 | 24 / 155 / 6.3 / -254 |
| (1.75, 2] | 38 / -85 / -2.2 / -561 | 29 / 609 / 21.7 / -52 | 14 / 288 / 21.4 / -34 |
| (2, 2.25] | 23 / -228 / -9.3 / -201 | 23 / 104 / 4.4 / -172 | 12 / 139 / 12.4 / -37 |
| (2.25, 2.5] | 20 / 509 / 28.3 / -53 | 8 / -4 / -0.5 / -156 thin | 5 / -172 / -32.1 / -264 thin |
| (2.5, 2.75] | 14 / -1869 / -129.6 / -2203 | 5 / 172 / 31.7 / -5 thin | 4 / 164 / 41.2 / 13 thin |
| (2.75, 3] | 13 / 44 / 3.3 / -180 | 8 / -19 / -3.6 / -122 thin | 4 / 357 / 103.1 / 13 thin |
| > 3 | 26 / -446 / -17.5 / -794 | 9 / 110 / 12.5 / -37 thin | 8 / 66 / 9.7 / -100 thin |

#### ctrl1, class open

| NATR3 at the first fill (% of the price) | Oct: positions / net $ / net per position / worst $ | Nov: positions / net $ / net per position / worst $ | Dec 1-18: positions / net $ / net per position / worst $ |
|---|---|---|---|
| <= 0.25 | 0 / 0 / - / - thin | 0 / 0 / - / - thin | 0 / 0 / - / - thin |
| (0.25, 0.5] | 121 / 482 / 4.0 / -56 | 176 / -596 / -3.4 / -407 | 57 / -373 / -6.5 / -301 |
| (0.5, 0.75] | 250 / 533 / 2.2 / -305 | 258 / 174 / 0.7 / -450 | 149 / 123 / 0.8 / -161 |
| (0.75, 1] | 123 / 452 / 3.7 / -160 | 158 / 466 / 2.9 / -246 | 78 / 234 / 3.1 / -104 |
| (1, 1.25] | 78 / 62 / 0.8 / -134 | 81 / 578 / 7.8 / -61 | 54 / 384 / 7.8 / -54 |
| (1.25, 1.5] | 55 / -242 / -4.4 / -225 | 36 / -192 / -5.2 / -190 | 32 / 372 / 11.5 / -51 |
| (1.5, 1.75] | 46 / 402 / 9.3 / -112 | 34 / 34 / 1.1 / -130 | 18 / -19 / -1.1 / -73 |
| (1.75, 2] | 28 / 333 / 12.0 / -53 | 16 / 50 / 3.0 / -74 | 11 / 169 / 16.1 / -3 |
| (2, 2.25] | 22 / 134 / 6.1 / -65 | 12 / 68 / 6.4 / -27 | 12 / 24 / 1.9 / -46 |
| (2.25, 2.5] | 6 / 61 / 10.6 / -20 thin | 6 / 22 / 3.7 / -22 thin | 5 / -130 / -23.0 / -179 thin |
| (2.5, 2.75] | 11 / 185 / 19.8 / 4 | 4 / 17 / 3.1 / -31 thin | 4 / -63 / -13.3 / -211 thin |
| (2.75, 3] | 12 / 294 / 24.5 / -38 | 6 / 76 / 17.0 / -4 thin | 2 / 191 / 139.9 / 102 thin |
| > 3 | 16 / 346 / 21.8 / -25 | 4 / -23 / -5.1 / -32 thin | 8 / 278 / 26.9 / -30 thin |

#### One line per month: the KEPT book of «> X» from the top bin down (net $ median over the 4 phases, positions kept in brackets); «> 0.25» is the whole book

**hbest, class i**

- Oct: 3: -361 (18) · 2.75: -399 (30) · 2.5: -195 (41) · 2.25: -135 (50) · 2: -58 (64) · 1.75: +258 (92) · 1.5: +840 (125) · 1.25: +1172 (160) · 1: +1338 (208) · 0.75: +2460 (278) · 0.5: +3644 (341) · 0.25: +4082 (370)
- Nov: 3: +109 (4) · 2.75: +6 (10) · 2.5: -107 (14) · 2.25: -67 (20) · 2: +30 (28) · 1.75: +260 (46) · 1.5: +380 (62) · 1.25: +1063 (86) · 1: +2192 (134) · 0.75: +2735 (194) · 0.5: +2972 (262) · 0.25: +3097 (302)
- Dec 1-18: 3: +268 (9) · 2.75: +614 (12) · 2.5: +764 (16) · 2.25: +570 (20) · 2: +759 (29) · 1.75: +880 (41) · 1.5: +1273 (58) · 1.25: +1495 (80) · 1: +2013 (106) · 0.75: +2223 (140) · 0.5: +2603 (187) · 0.25: +2343 (204)

**hr7, class i**

- Oct: 3: -435 (19) · 2.75: -351 (30) · 2.5: -31 (42) · 2.25: +200 (52) · 2: +54 (64) · 1.75: +6 (88) · 1.5: +618 (118) · 1.25: +819 (150) · 1: +1222 (192) · 0.75: +2473 (260) · 0.5: +3633 (326) · 0.25: +4052 (352)
- Nov: 3: +58 (5) · 2.75: +15 (9) · 2.5: +163 (14) · 2.25: +171 (20) · 2: +316 (28) · 1.75: +531 (42) · 1.5: +582 (58) · 1.25: +1072 (80) · 1: +1876 (127) · 0.75: +2188 (188) · 0.5: +2988 (250) · 0.25: +2960 (286)
- Dec 1-18: 3: +117 (6) · 2.75: +445 (10) · 2.5: +641 (14) · 2.25: +354 (18) · 2: +444 (27) · 1.75: +719 (37) · 1.5: +1019 (54) · 1.25: +1175 (75) · 1: +1754 (100) · 0.75: +1941 (133) · 0.5: +2152 (176) · 0.25: +2063 (193)

**ctrl1, class i**

- Oct: 3: +293 (14) · 2.75: +567 (26) · 2.5: +748 (36) · 2.25: +782 (40) · 2: +960 (54) · 1.75: +1273 (78) · 1.5: +1664 (118) · 1.25: +1376 (168) · 1: +1380 (236) · 0.75: +1960 (343) · 0.5: +2841 (544) · 0.25: +3247 (644)
- Nov: 3: -23 (4) · 2.75: +63 (10) · 2.5: +79 (14) · 2.25: +101 (20) · 2: +166 (32) · 1.75: +171 (46) · 1.5: +178 (79) · 1.25: +33 (115) · 1: +575 (196) · 0.75: +1036 (353) · 0.5: +1111 (593) · 0.25: +603 (752)
- Dec 1-18: 3: +278 (8) · 2.75: +468 (10) · 2.5: +412 (14) · 2.25: +338 (20) · 2: +255 (30) · 1.75: +468 (39) · 1.5: +421 (55) · 1.25: +777 (86) · 1: +1154 (134) · 0.75: +1395 (210) · 0.5: +1609 (343) · 0.25: +1055 (396)

**hbest, class open**

- Oct: 3: -400 (25) · 2.75: -314 (39) · 2.5: -2181 (52) · 2.25: -1722 (72) · 2: -1710 (96) · 1.75: -1403 (134) · 1.5: -553 (178) · 1.25: -361 (231) · 1: +25 (306) · 0.75: +1487 (419) · 0.5: +3535 (544) · 0.25: +3994 (592)
- Nov: 3: +230 (9) · 2.75: +52 (16) · 2.5: -9 (22) · 2.25: +38 (30) · 2: -43 (50) · 1.75: +382 (78) · 1.5: +119 (114) · 1.25: +587 (166) · 1: +2382 (242) · 0.75: +3376 (341) · 0.5: +4314 (476) · 0.25: +4552 (534)
- Dec 1-18: 3: +211 (10) · 2.75: +558 (13) · 2.5: +708 (16) · 2.25: +533 (21) · 2: +791 (36) · 1.75: +909 (51) · 1.5: +1224 (78) · 1.25: +1606 (111) · 1: +2334 (152) · 0.75: +2495 (200) · 0.5: +2927 (270) · 0.25: +2899 (292)

**hr7, class open**

- Oct: 3: -446 (26) · 2.75: -328 (38) · 2.5: -2205 (52) · 2.25: -1652 (70) · 2: -1868 (92) · 1.75: -1953 (128) · 1.5: -1263 (173) · 1.25: -888 (218) · 1: -518 (284) · 0.75: +1165 (392) · 0.5: +2942 (518) · 0.25: +3402 (564)
- Nov: 3: +110 (9) · 2.75: +101 (17) · 2.5: +288 (23) · 2.25: +318 (30) · 2: +369 (52) · 1.75: +993 (81) · 1.5: +1399 (111) · 1.25: +1951 (158) · 1: +3048 (234) · 0.75: +3886 (327) · 0.5: +5159 (450) · 0.25: +5351 (511)
- Dec 1-18: 3: +66 (8) · 2.75: +423 (12) · 2.5: +558 (15) · 2.25: +276 (19) · 2: +415 (32) · 1.75: +716 (46) · 1.5: +974 (66) · 1.25: +1238 (98) · 1: +2142 (138) · 0.75: +2488 (186) · 0.5: +2886 (252) · 0.25: +2870 (276)

**ctrl1, class open**

- Oct: 3: +346 (16) · 2.75: +585 (28) · 2.5: +789 (38) · 2.25: +850 (44) · 2: +984 (65) · 1.75: +1342 (94) · 1.5: +1737 (138) · 1.25: +1456 (194) · 1: +1434 (271) · 0.75: +2016 (395) · 0.5: +2548 (644) · 0.25: +3020 (764)
- Nov: 3: -23 (4) · 2.75: +63 (10) · 2.5: +79 (14) · 2.25: +101 (20) · 2: +166 (32) · 1.75: +192 (47) · 1.5: +217 (81) · 1.25: +71 (117) · 1: +628 (200) · 0.75: +1126 (361) · 0.5: +1252 (617) · 0.25: +783 (792)
- Dec 1-18: 3: +278 (8) · 2.75: +468 (10) · 2.5: +412 (15) · 2.25: +338 (20) · 2: +294 (34) · 1.75: +525 (44) · 1.5: +488 (62) · 1.25: +847 (94) · 1: +1232 (148) · 0.75: +1465 (227) · 0.5: +1726 (374) · 0.25: +1163 (432)

#### His four edges, what the form «> X» THROWS (NATR3 <= X): net $ median [min - max over the 4 phases], positions thrown / kept

| centre, class | month | > 0.5 | > 1 | > 1.5 | > 2 |
|---|---|---|---|---|---|
| hbest, i | Oct | +397 [+386 .. +475], 28 / 341 | +2715 [+2365 .. +2997], 162 / 208 | +3374 [+2849 .. +3460], 240 / 125 | +4293 [+3637 .. +4673], 304 / 64 |
| hbest, i | Nov | +140 [-67 .. +235], 39 / 262 | +964 [+756 .. +1148], 160 / 134 | +2732 [+2659 .. +2852], 234 / 62 | +3092 [+2706 .. +3342], 272 / 28 |
| hbest, i | Dec 1-18 | -35 [-296 .. +199], 16 / 187 | +485 [+304 .. +974], 100 / 106 | +1361 [+838 .. +1766], 146 / 58 | +1867 [+1324 .. +2275], 174 / 29 |
| hr7, i | Oct | +397 [+349 .. +440], 25 / 326 | +2771 [+2567 .. +3096], 160 / 192 | +3410 [+3084 .. +3589], 234 / 118 | +3929 [+3283 .. +4601], 287 / 64 |
| hr7, i | Nov | +80 [-193 .. +138], 36 / 250 | +912 [+752 .. +1187], 154 / 127 | +2310 [+1967 .. +2587], 224 / 58 | +2776 [+2067 .. +3016], 258 / 28 |
| hr7, i | Dec 1-18 | -89 [-411 .. +72], 17 / 176 | +308 [-41 .. +806], 93 / 100 | +1060 [+798 .. +1757], 140 / 54 | +1619 [+1298 .. +2389], 166 / 27 |
| ctrl1, i | Oct | +406 [+321 .. +440], 100 / 544 | +1672 [+1659 .. +2072], 411 / 236 | +1611 [+1271 .. +1849], 527 / 118 | +2307 [+2001 .. +2546], 592 / 54 |
| ctrl1, i | Nov | -621 [-870 .. -494], 159 / 593 | +37 [-366 .. +67], 557 / 196 | +386 [+143 .. +510], 671 / 79 | +407 [+215 .. +612], 718 / 32 |
| ctrl1, i | Dec 1-18 | -375 [-716 .. -172], 52 / 343 | -64 [-412 .. +542], 264 / 134 | +727 [+243 .. +1310], 344 / 55 | +921 [+320 .. +1554], 369 / 30 |
| hbest, open | Oct | +434 [+373 .. +546], 47 / 544 | +3892 [+3523 .. +4306], 285 / 306 | +4430 [+4307 .. +5031], 414 / 178 | +5493 [+5178 .. +6177], 496 / 96 |
| hbest, open | Nov | +231 [-121 .. +430], 59 / 476 | +2150 [+1782 .. +2351], 292 / 242 | +4438 [+3817 .. +4718], 420 / 114 | +4450 [+3885 .. +5216], 482 / 50 |
| hbest, open | Dec 1-18 | -5 [-312 .. +256], 23 / 270 | +682 [+337 .. +1197], 146 / 152 | +1867 [+1004 .. +2428], 216 / 78 | +2394 [+1363 .. +3049], 256 / 36 |
| hr7, open | Oct | +473 [+437 .. +495], 44 / 518 | +3920 [+3518 .. +4068], 279 / 284 | +4587 [+4326 .. +5043], 394 / 173 | +5242 [+4704 .. +6025], 473 / 92 |
| hr7, open | Nov | +307 [-13 .. +461], 56 / 450 | +2272 [+1813 .. +2681], 280 / 234 | +3984 [+3471 .. +4633], 401 / 111 | +5026 [+4079 .. +5793], 460 / 52 |
| hr7, open | Dec 1-18 | -16 [-348 .. +165], 24 / 252 | +728 [+180 .. +1255], 141 / 138 | +1896 [+1469 .. +2730], 210 / 66 | +2455 [+1751 .. +3312], 244 / 32 |
| ctrl1, open | Oct | +482 [+433 .. +529], 121 / 644 | +1426 [+1372 .. +1725], 490 / 271 | +1318 [+1008 .. +1544], 626 / 138 | +2090 [+1776 .. +2247], 700 / 65 |
| ctrl1, open | Nov | -596 [-860 .. -453], 176 / 617 | +145 [-319 .. +166], 590 / 200 | +502 [+200 .. +656], 710 / 81 | +586 [+315 .. +752], 759 / 32 |
| ctrl1, open | Dec 1-18 | -373 [-709 .. -165], 57 / 374 | -67 [-386 .. +510], 286 / 148 | +767 [+304 .. +1274], 372 / 62 | +994 [+385 .. +1564], 400 / 34 |

Files: `fine/fine-bins.md` (every statistic, with the band, per centre x class x month), `fine/fine-cum.md` and `fine/fine-cum.tsv` (kept and thrown per threshold with the band), Rust `retune volcut-finebins` (`volcut_reduce.rs`, mode `fine` of `run_volcut.sh`; reads only the existing dumps `l-i/positions.tsv`, `l-open/positions.tsv`; was `volcut_finebins.py` until 21.12). Three tune months, 0 untuned days; read as a map of where the money sits, not as a cut: a threshold the table suggests is a new hypothesis that needs its own registered cell.

## Table 3: the 44 forms
Per centre, class i and open: Z per phase, Z median, Z', the re-deal count, the neighbours, rules a - f and the label words: `tables-natr/table3-i.md`, `table3-open.md` (classes ii, iii, iv: the same tables without a label word, PS-1434 W). Counts: forms with Z > 0 in the 4 phases: 0 of 44 in all 6 (centre, window set) pairs; forms with median Z' > 0 (net / drawdown ratio above the whole book's in all 3 months): 0 of 44; re-deals beaten by the best real form: 0 of 1 000. The month floor of the drawdown in Z' (the worst single position of the whole book of the month; PS-1434 iii'): run-H best, class i, phase 0: 583 / 344 / 448 $; open set 1 910 / 430 / 448 $ (`scan/floor-<class>.tsv`). Caveat that changes how to read the null: the two forms «>0.18» and «>0.25» throw (almost) nothing and equal the no-cut book, so Z = 0 in every real and every re-dealt dataset; the null's largest Z is therefore 0.00 and the bar of rule (b) is Z > 0 plus beating 0 of 1 000: «no form beats the re-deals» and «no form has Z > 0» are the same fact here.

## Profiles (S-A / S-B / S-K5; label only; D1 of run I pending)
Read rule of PS-1433 Part 3 (a level «beats» a neighbour when in 3 of 3 months its lowest phase is above the neighbour's highest phase; «works better» needs single-peaked curve, 2 of 3 centres and 3 of 3 leave-one-month-out folds): all 15 (class × axis) cells «not distinguishable at this step; the widest level stays» (`tables-prof/profile-labels.tsv`; S-B level 0 passes in 1 of 3 centres on class i and on the open set). All five classes, three centres, all months and phases: `tables-prof/profile-<class>-<axis>.md`, `profiles.tsv`.

#### Profiles, centre run-H best (cell 1000), class i (kept by the stored rules)

Units: m = % of D0 = 10 000 $ per 30 days (months start at 0; lowest … highest of the 4 phases); net $ = the sum of the three tune months, median phase; Δ = the widest level minus this level, what this level throws away (a difference of two books: the books do not nest).


**S-A hour-rank top N (1000 = all, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 5 | 16.8 … 23.6 | 16.6 … 21.3 | 28.6 … 38.2 | 16.6 | 504 | 5839 | 434 | 4368 |
| 10 | 27.2 … 39.2 | 20.6 … 26.4 | 30.3 … 40.5 | 20.6 | 686 | 7724 | 250 | 2483 |
| 15 | 30.9 … 42.4 | 25.5 … 28.5 | 38.0 … 47.9 | 25.5 | 794 | 8867 | 144 | 1340 |
| 20 | 32.8 … 44.5 | 28.5 … 33.0 | 38.1 … 55.3 | 28.5 | 854 | 9236 | 82 | 972 |
| 25 | 35.3 … 47.0 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 875 | 9521 | 62 | 686 |
| 30 | 35.9 … 47.4 | 30.4 … 34.9 | 38.2 … 53.9 | 30.4 | 890 | 9774 | 48 | 434 |
| 40 | 36.4 … 47.7 | 31.1 … 35.0 | 41.5 … 55.9 | 31.1 | 907 | 10104 | 30 | 104 |
| 60 | 39.8 … 51.1 | 25.4 … 30.1 | 41.5 … 56.2 | 25.4 | 916 | 10100 | 20 | 108 |
| 1000 | 42.7 … 51.9 | 23.9 … 28.4 | 39.9 … 58.2 | 23.9 | 937 | 10208 | 0 | 0 |

**S-B 1-s range gate in sigma (0 = gate off, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 0 | 59.0 … 67.5 | 62.5 … 72.2 | 132.5 … 139.8 | 58.9 | 3342 | 21707 | 0 | 0 |
| 1 | 47.4 … 54.5 | 45.6 … 58.0 | 61.1 … 72.1 | 45.6 | 1562 | 14640 | 1779 | 7067 |
| 1.25 | 41.5 … 52.8 | 33.9 … 48.0 | 43.3 … 58.7 | 33.9 | 1269 | 12327 | 2072 | 9379 |
| 1.5 | 42.1 … 45.1 | 28.6 … 39.8 | 46.9 … 51.8 | 28.6 | 1044 | 10853 | 2298 | 10854 |
| 1.75 | 35.3 … 47.0 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 875 | 9521 | 2466 | 12185 |
| 2 | 35.1 … 47.3 | 22.8 … 35.0 | 28.6 … 54.0 | 22.8 | 750 | 9345 | 2592 | 12362 |
| 2.5 | 30.7 … 43.3 | 22.7 … 33.0 | 20.3 … 46.0 | 20.3 | 552 | 8546 | 2789 | 13160 |
| 3 | 24.0 … 35.9 | 23.5 … 33.2 | 16.6 … 28.7 | 16.6 | 420 | 7105 | 2922 | 14602 |
| 4 | 24.3 … 27.1 | 17.9 … 23.3 | -1.7 … 17.9 | -1.7 | 273 | 5451 | 3068 | 16256 |

**S-K5 sigma floor as a share of the price (0.0001 = 0.01 %, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 0.0001 | 35.4 … 47.9 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 876 | 9606 | 0 | 0 |
| 0.0002 | 35.3 … 47.1 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 875 | 9526 | 1 | 79 |
| 0.0004 | 35.3 … 47.0 | 29.2 … 33.1 | 37.8 … 55.2 | 29.2 | 875 | 9521 | 1 | 84 |
| 0.0008 | 34.9 … 46.7 | 29.0 … 32.9 | 38.0 … 55.3 | 29.0 | 874 | 9475 | 2 | 130 |

#### Profiles, centre run-H best (cell 1000), the whole open set

Units: m = % of D0 = 10 000 $ per 30 days (months start at 0; lowest … highest of the 4 phases); net $ = the sum of the three tune months, median phase; Δ = the widest level minus this level, what this level throws away (a difference of two books: the books do not nest).


**S-A hour-rank top N (1000 = all, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 5 | 2.1 … 8.9 | 17.3 … 26.4 | 34.4 … 49.9 | 2.1 | 787 | 5614 | 784 | 7149 |
| 10 | 25.3 … 32.0 | 28.1 … 38.1 | 35.3 … 55.7 | 25.3 | 1106 | 9093 | 466 | 3670 |
| 15 | 28.3 … 37.7 | 32.8 … 42.7 | 44.6 … 65.0 | 28.3 | 1282 | 10725 | 288 | 2039 |
| 20 | 30.9 … 40.4 | 33.2 … 47.1 | 40.3 … 70.9 | 30.9 | 1386 | 10975 | 184 | 1788 |
| 25 | 32.8 … 43.0 | 36.3 … 50.2 | 39.6 … 70.8 | 32.8 | 1418 | 11478 | 152 | 1285 |
| 30 | 35.0 … 43.1 | 36.7 … 51.1 | 41.1 … 70.4 | 35.0 | 1447 | 11714 | 124 | 1049 |
| 40 | 36.8 … 44.7 | 37.3 … 51.5 | 49.1 … 73.6 | 36.8 | 1483 | 12235 | 88 | 528 |
| 60 | 42.1 … 49.9 | 34.7 … 45.9 | 48.3 … 75.9 | 34.7 | 1514 | 12369 | 56 | 395 |
| 1000 | 41.7 … 51.5 | 31.5 … 45.2 | 45.4 … 72.2 | 31.5 | 1571 | 12763 | 0 | 0 |

**S-B 1-s range gate in sigma (0 = gate off, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 0 | 74.3 … 86.4 | 94.6 … 108.5 | 165.3 … 173.2 | 74.4 | 5392 | 28581 | 0 | 0 |
| 1 | 47.5 … 64.8 | 67.5 … 87.3 | 75.2 … 94.7 | 47.5 | 2571 | 18326 | 2822 | 10255 |
| 1.25 | 40.2 … 49.2 | 45.9 … 76.0 | 48.7 … 76.2 | 40.2 | 2081 | 15284 | 3312 | 13297 |
| 1.5 | 42.0 … 47.4 | 42.0 … 61.4 | 53.9 … 65.0 | 42.0 | 1704 | 12839 | 3688 | 15742 |
| 1.75 | 32.8 … 43.0 | 36.3 … 50.2 | 39.6 … 70.8 | 32.8 | 1418 | 11478 | 3974 | 17103 |
| 2 | 36.9 … 44.1 | 34.2 … 50.4 | 35.6 … 64.3 | 34.2 | 1207 | 10477 | 4186 | 18104 |
| 2.5 | 25.6 … 38.3 | 35.9 … 42.1 | 21.2 … 52.4 | 21.3 | 882 | 9040 | 4510 | 19541 |
| 3 | 18.3 … 28.9 | 30.4 … 41.9 | 16.6 … 33.1 | 16.6 | 662 | 7011 | 4731 | 21570 |
| 4 | 11.6 … 17.3 | 20.9 … 30.1 | -0.4 … 20.6 | -0.4 | 420 | 4695 | 4973 | 23886 |

**S-K5 sigma floor as a share of the price (0.0001 = 0.01 %, the widest)**

| level | Oct m | Nov m | Dec 1-18 m | worst month m | positions (3 months) | net $ (3 months) | Δ positions vs widest | Δ net $ vs widest |
|---|---|---|---|---|---|---|---|---|
| 0.0001 | 34.4 … 44.8 | 36.3 … 50.2 | 39.6 … 70.8 | 34.4 | 1421 | 11591 | 0 | 0 |
| 0.0002 | 33.6 … 44.0 | 36.3 … 50.2 | 39.6 … 70.8 | 33.6 | 1420 | 11480 | 2 | 111 |
| 0.0004 | 32.8 … 43.0 | 36.3 … 50.2 | 39.6 … 70.8 | 32.8 | 1418 | 11478 | 2 | 114 |
| 0.0008 | 32.4 … 43.1 | 36.1 … 50.2 | 39.8 … 71.0 | 32.4 | 1416 | 11330 | 4 | 261 |

## Cells, trials, speed
- Cells run: 3 no-cut label cells × 9 classes (`--dump-pos`); 135 form cells (3 centres × (44 forms + the no-cut cell)) × 5 window sets; 60 profile cells × 5 window sets. Distinct base strings added to the trial counter: 57 (profiles) + 132 (forms) = 189 (nothing dropped), on top of 45 077 (L-1045) and the 37 of run I (L-1047). Every label reads «best of 44 forms × 3 centres × 2 window sets, 3 tune months, 0 untuned days» (PS-1434 W), and there is none.
- Wall: label dumps 9 classes 275 s; form cells 5 sets 643 s; profile cells 5 sets 683 s; scan 24 s; guard 20 s (engine units `tk1125-vol-cut-*` on srv under `/data/p42-engine.lock`, 8 threads, `MemoryMax 40G`); wall log `wall.txt`. Lever used: one driver pass per window class with all cells (form cells 1.0 s a cell on class i against the base 0.67 s: inside 2× of the base).
- Binaries: alpha-wickentry md5 bd9e7d56 and alpha-wickwin md5 f6b55c13 built on srv from commit 008e2e4aa (the clippy fixes of 1e585d836 change no behaviour); cell files sha256: label 65c21899..., profiles 4e465a38..., levels d90591d1..., forms a012ff35... (`cells.sha256`).

## Deviations to carry into the report
1. The critic's FIX of PS-1433 Part 2 (floor (iii'), shared re-deal (iv'), guard labels (ix'), window sets (W), engine column (viii')) was registered as PS-1434 and run under the amended rules; (i), (ii), (v) - (viii) of the executor's readings were PASS and unchanged. The guard never reached its threshold (s 0.09 against 0.41), so (ix') changed nothing in the numbers.
2. Run G's contexts had dangling `natr` links: the first label run carried NATR3 = NaN everywhere; it was stopped unread and redone after the 3-h series was cut fresh (`run_volcut.sh ctx24` now writes both series). Its outputs were deleted.
3. The release binaries were first built on Sofia by default (`binrel` goes to Sofia unless `CHECK_HOST=srv`) and rebuilt on srv; my two files on Sofia were removed (nothing was run there).
4. The profile run went straight to the full run (no `pilot` pass): class i took 139.8 s, no cell blew up.
5. Not checked: the 24-h column in the form scan (label table only); the engine-cell comparison of rule (f) was computed for every form (`scan/engine-<class>.tsv`, columns «engine minus kept, net count» and net $, PS-1434 viii') but no form reached rule (a), so (f) decides nothing.

## Next
1. Coordinator: critic on this result page (the numbers above are mine; counts and files are in the tables).
2. To the owner via the coordinator (not blocking): «твой NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?» If his NATR is another candle or period, the same forms can be re-cut on that ruler (one `alpha-wickwin ctx` series and one scan, about 5 min of engine).
3. Not done by this study: Feb - Jul (frozen), a cut as a rejecting condition (needs a value he names after Table 1), D1 of run I for the marked drawdown.

## Predecessor state (executor 2, stopped at context 265k; the paragraphs below are history, the stage log above is current)

Branch `t3/tk1125-vol-cut` (the same commits are on `t3/tk1125-volatility-cutoff-grid`). Tune months only (Oct 1-31, Nov 1-30, Dec 1-18 2026); Feb - Jul NOT read. Owner words: «также нужно выяснить ан какой отсечке волатильности это все лучше работает» · «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки» · «не мы пока считаем по месяцам. с обнулением» · «нельзя делать процентили. потому что если рынок тихий мы берем верх процентиля и все равно это ТИХО».

## What is settled (read these, do not re-derive)
- **Pre-registration: Chronicle PS-1433** (amendment to PS-1432, `--prereg`, immutable): Part 1 = the § 4 spec text of `docs/research/reviews/tk1125-turbo-critic-2026-12-20-natr-grid.md` verbatim (8 fixed edges 0.18 0.25 0.35 0.5 0.71 1.0 1.5 2.0 % of the price, ruler NATR3 at the decision second of the first fill, 9 bins, 44 forms, Z / Z', 1 000-draw re-deal on coin x UTC day, read rule (a) - (f), table 1 of his four edges, no merge, no pass 2); Part 2 = window sets, run order, the choices the spec left open (i - ix), cell hashes, trials; Part 3 = the one-axis profiles S-A / S-B / S-K5 (levels, read rule, Drop basis rows P1 - P3). Body: `prereg-amendment.md` in this directory. The x1.5 ladder, the merge-at-30 rule, pass 2 and the eta-squared choice of the ruler are CANCELLED (the older text of this card is replaced).
- Cell files (generated on srv by `tools/p42/tk1125/volcut/run_volcut.sh cells`, sha256 in the amendment): `/data/tk1125/vol-cut/{cells-label.tsv (3 rows: 1000 = run-H best, 2000 = run-H rank 7, 3000 = live R2 ctrl:1), cells-prof.tsv (60 rows = 57 new + 3 centres), levels.tsv}`. The form cells file `cells-natr.tsv` is made by `run_volcut.sh natrcells` AFTER the ruler guard (135 rows; 63 if the guard drops 0.18 / 0.35 / 0.71).
- Facts of the predecessor still true: class contexts of run G on srv `/data/tk1125/run-g/ctx-cls/<class>/<ym>/` (read only; classes i ii iii iii-nk2..nk5 iv open); the engine lock `/data/p42-engine.lock` was free at 21:10 20.12 (run I may hold it: wait, never kill, no pkill); `retune run --dump-pos` writes `positions.tsv` and `windows-nat.tsv`; the driver groups cells by filter setting (the sf profile makes 4 groups per centre), cells with the gate off or N = all arm up to 23 x more seconds: do `run_volcut.sh prof pilot` first.

## Code in this branch (commit after 38a45cd7a)
- `src/wickentry/retune/natr.rs` (NEW, Rust, В-339): `retune natr-cells` (form cells from the no-cut rows), `retune natr-guard` (ruler guard, step 0 iii: odd against even minutes of the 180 candles at every phase-0 position's first fill, `--cell 0` = all cells of the file; s = rms relative difference; s > 0.41 drops 0.18 / 0.35 / 0.71), `retune natr-scan` (bins x month x phase x 3 h / 24 h, 44 forms, S, Z, Z', seeded re-deal, leave one month out, labels (a) - (f), engine-cell comparison; writes `bins-<class>.tsv forms-detail-<class>.tsv forms-<class>.tsv null-<class>.tsv lomo-<class>.tsv engine-<class>.tsv`); tests `natr_tests.rs` (44 / 20 forms, edge ties, neighbours, date arithmetic, a planted loss that must be labelled and become «slot-driven» when the engine disagrees, shuffled NATR in <= 3 of 24 datasets). Wired in `src/bin/alpha-wickentry.rs`. **NEVER COMPILED CLEAN YET:** the first compile found one format-string error (fixed), the closure annotation of `parse_centres` was added blind; expect 1 - 3 more compile / clippy errors (lint-gate: no indexing, unwrap, `as` casts, float `==`; they count against the budget).
- Two red tests of the predecessor fixed (my cause: `0.01f32` widened to f64 is 0.00999999977, so «< 1 %» was true on the tie): `extras_tests.rs natr_band_mask_...` and `retune/tests.rs the_natr_bounds_arm_only_seconds_inside_the_band` now use powers of two (0.78125 / 1.5625 / 3.125 %). Result of the other 83 `wickentry::` tests in that run: passed. Not yet rerun after the fix: `wickentry::`, `wickfit::tests::natr_window_look`, `wickwin::tests_ctx`.
- Glue (`tools/p42/tk1125/volcut/`): `volcut_cells.py` (cells), `run_volcut.sh` (modes `cells ctx24 label prof [pilot] guard natrcells natr scan tables`), `volcut_labels.py` (replaced by `retune volcut-labels` on 21.12; md tables of positions by bin + armed-window share per bin by month + a control that the realised drawdown of ALL positions equals the engine book's `dd`), `retune volcut-onemoment` (positions and windows at one moment, mode `onemoment`; was `volcut_onemoment.py`), `retune volcut-finebins` (fine bins, mode `fine`; was `volcut_finebins.py`), `retune volcut-step0` (step-0 counts, mode `step0`; was `volcut_step0.py`), `retune volcut-summary` (compact scan tables in `tables`; was `volcut_natr_summary.py`), `volcut_profiles.py` (replaced by `retune volcut-profiles` on 21.12; curves, what each level throws away against the widest, read rule for profiles). Files written on Windows must be LF (`sed -i 's/\r$//'`) before `scp` to srv.

## Brief items, honest account
1 tests: NOT done (compile error found and fixed once; rerun the three filters). 2 pre-registration: done, PS-1433. 3 label table: NOT done (code and glue written, nothing run). 4 profiles: NOT done. 5 report, trial counter: NOT done (trials in PS-1433: 57 + 132 distinct base strings, 117 if edges are dropped). «NATR: done» NOT done.

## Next (in order)
1. Run the three test filters (`CHECK_HOST=srv bash tools/vps-check.sh . test <filter>` > file, in a plain background command, never an inner `&`: it dies with the shell; retry on rc 127 / ssh banner timeout), then `vps-check . clippy` and `cargo fmt --check`; fix the code (the cause is ours).
2. Build on srv: `ALPHA_COMMIT=<sha> BIN_NAME=alpha-wickentry BIN_OUT=/data/tk1125/vol-cut/bin/alpha-wickentry bash tools/vps-check.sh . binrel`, same for `alpha-wickwin`; copy `tools/p42/tk1125/volcut/*` to `/data/tk1125/vol-cut/code/`.
3. Under `flock /data/p42-engine.lock systemd-run --unit=tk1125-vol-cut-<x> --collect --wait --pipe -p MemoryMax=40G -p Nice=19 -E BW=.. -E BE=.. bash run_volcut.sh <mode>`: `ctx24` (24-h series + class contexts), `label` (positions dumps, 9 classes), then `guard` (class open and i) — decide DROP from s > 0.41; the counts of step 0 (positions, coin-days per bin, armed-window share, lowest NATR3 that passed the relative filters per month) go into a `chron add` measure entry BEFORE money is read; `natrcells`, `natr` (135 cells x 5 classes ≈ 12 min model), `prof pilot` then `prof`, `scan` (`DROP=..`), `tables`.
4. README: label table (his four edges first, table 1), the 44 forms with Z / Z' / re-deal count / label per centre and class, the armed-window share by bin and month, the profiles (curve per month and class, what each level throws away against the widest: trades, net $, win rate, worst month), units in words (% of D0 = 10 000 $), month drawdown with reset, trial counter; report «NATR: done <SHA>»; commit, push `t3/tk1125-vol-cut`.
5. To the owner via the coordinator (not blocking): «твой NATR 0.5 / 1 / 1.5 / 2 — на какой свече и за какой период?».

## Deviations to carry into the report
The choices (i) - (ix) of PS-1433 Part 2 are mine where the spec was silent (ties on an edge, ratio floor of 1 $, the re-deal null as the maximum over forms of the median-phase Z, rule (d) / (e) / (f) readings); the critic should settle them. Nothing of this study has run: no money read, no label.
