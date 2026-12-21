# TK-1125 OFF + tight stop vs MACD (rule P, 0.25-s bar): run of the PS-1448 grid with amendments 1 – 7 (PS-1459), 21.12.2026

Status: run done, the critic's FIX (F1 – F3, `docs/research/reviews/tk1125-critic-2026-12-21-offstop-reading.md`) applied, the sensitivity sets S-coin and S-part run (§ 3b, § 7). No Chronicle result entry (waits for the critic's re-reading). No verdict: a label per reference (В-282). Thesis and drops as registered: offstop, books off-stop under rule P (`mr=P`) on the 0.25-s bar, `P-BAR: 250` copied from Chronicle L-1073 (OFFSTOP-BAR-ORDER); the launcher read it itself. Task card: `kb/task/TK-1125.md` (body untouched). Registration text: `kb/task/TK-1125/macd-exit/offstop-prereg.md` + `offstop-amend-{1,3,4,5,6,7}.md` = Chronicle PS-1448, PS-1450 – PS-1454, PS-1458, PS-1459.

## 1. Owner order after the registration, and the deviation from PS-1459 (read first)

Owner (relayed by the coordinator, 21.12.2026): «лин не может быть в выборке. это неторгуемо»; his reason, said next: «лин убираем не потому что он плохой. а потому что там так мало объёма что видишь движения большие а денег нет. это свойственно пустым монетам». The reason names a class (thin coins), not one coin: LYN is the member removed from the primary, AKEUSDT and the thin lots of other coins stay in it (S-coin and S-part remove them one step further, § 3b). PS-1459 was registered with LYNUSDT in the coin universe, so this is a deviation from the registration, made on the owner's order, not a choice of the executor.

- **Primary numbers = LYNUSDT out of the coin universe for the whole period** (set `nolyn`): the same 148 rows × 8 passes, same cells, views and code, `retune run --only` = the 132 other coins of the 133 in the three blocks (`macd_pass.sh` `ONLY_COINS`, the mechanism of the bar100 coin-out set; script `tools/p42/tk1125/offstop_nolyn_srv.sh`). AKEUSDT stays in.
- **The registered sample (LYN in, set `main`) is kept as the second line, labelled «registered sample, includes LYN (owner: untradeable)».**
- **Why a rerun and not a recompute from the per-lot output.** The pass files hold no per-lot marks: `marks.tsv` is one row per cell, phase and block, and `fills.tsv` has the entry and the exit of each lot only. The marked worst-print drawdown `dd_usd`, the axis of every label, cannot be rebuilt without LYN from them. Whether the engine's selection depends on LYN was measured: the fills of the 8 LYN-out passes equal the main fills minus the LYNUSDT lines, `ep` (the window-episode ordinal) dropped, in order (`nolyn/gate-fills.txt`: 8 of 8 «fills equal»). The books of the other coins are the same books; only the portfolio sum, marks and drawdown change. The rerun cost 23 min of srv wall.
- **The registered sensitivity rows are run as sets of their own** (PS-1452 / PS-1459 § 3; never a replacement of the primary): **S-coin** = LYNUSDT and AKEUSDT out (131 coins), the same script with one more coin out (`tools/p42/tk1125/offstop_coinout_srv.sh`), no lot filter needed (the critic's F3); **S-part** = LYNUSDT out and the lots whose entry participation in the window `fill` is above 100 % out (PS-1453 N3), which needs the lot filter in the risk step, built and checked first (`retune run --lot-drop-file`, § 3b). Both sit on the LYN-out sample (owner: LYN cannot be in the sample). The routing guard of PS-1459 § 3 is read from them in `readings-nolyn.md` § 7 and in § 3b.
- Other deviations: (1) the binary was built by the launcher's `tools/p42/build-srv.sh` (rbuild queue, the registered path of the launcher) and not by `vps-check.sh binrel`; same cargo build of `alpha-wickentry`, md5 `d9d40030`, from the merged tree 87ff858fb (rule-P head 9d90b3d9e + amendment 7); (2) the H-J trial correction (PS-1450 C: ≥ 8 of the 15 PS-1442 tails «stop above» against the same C at c1) is applied with the c1 count to every cost row of that C (the text names c1 only); (3) the `-T` rows (C2 / C4) are printed as «old reading» and route nothing, as registered; (4) the S-part lot filter acts on the walk's fills of each (cell, phase) before the book, the marks and the dump are made (not on a finished book): a lot that is out leaves its position and the positions are numbered again, so `positions.tsv` and the margin labels of a row with lots out differ, while the per-lot books, marks, `risk.tsv` and `risk-days.tsv` are the book without those lots (checked § 3b); (5) acceptance check A (empty filter) is run against the LYN-out set, not the main one, because the S-part sample is LYN-out; check B is the stricter form (the filter must reproduce the LYN-out run); (6) the S-part chain was restarted four times by my script faults (a missing list script copy after an ssh timeout, a stale pass-runner copy without the filter flag, a duplicate-key filter file, a comment that swallowed a redirect), each found by the check or the engine's refusal before any label; the results above are from the last full chain, the lists of the first chain were kept (the same program on the same fills).

## 2. What ran (counts as registered)

148 rows a pass × 8 passes = 1 184 cell-phases; 40 views; pairs a host 960 = off 144 + macd 768 + twin 16 + off_stop 16 + s_star 16 (the count PS-1459 § 1 demands; both sets, both hosts). OFF c0 = run J's book: `main/gate.txt` «24 blocks compared, 0 differ». Cells were generated with `P_BAR=250` (no row carries `mw`); `best` for rule P = (6, 52, 21), «the chart setting, T-selected, not tuned on P». Binary `alpha-wickentry-offstop.d9d40030`, run units `tk1125-offstop` (main) and `tk1125-offstop-nolyn`, raw output on srv: `/data/tk1125/retune-macd/offstop` and `/data/tk1125/retune-macd/offstop-nolyn` (fills, marks, risk files; not in git).

Checks before any label (all pass; details in `readings-main.md` § 1, `readings-nolyn.md` § 1):
- (a) `offstop-tables --drop-day 2026-12-31` (a day outside the window): max |`x_calmar` − `calmar_days`| = 0.000000 over 148 cells a host, both sets.
- (b) c0 after dropping 2026-10-23: OFF 6.5822 / 6.4083, C2 best (T) 7.2303 / 5.7076 against the record's 6.58 / 6.41 / 7.23 / 5.71, within 0.01 (main; the record holds LYN).
- (c) reconciliation max |`calmar` − `calmar_days`| = 0.0000 (both hosts, both sets).
- c0 continuity at OFF's drawdown, H-J: S* 500.14 %, C2 best (T) 379.15 %, OFF 134.33 %, the record's digits (main). The 19 + 19 c0 rows that repeat the combos grid have the same `book_key` (main).
- Stop rule of PS-1454 § 5: the slowest pass 193 s against the 341 s limit; no pass stopped the run. No «TABLES FAILED» in either set.
- (d) of PS-1450 A 6 (a verifier reads `offstop_tables.rs` before X is used) is not mine to close: the critic's / verifier's record decides whether X stays in the labels. Until a verifier has read the file the labels are «pending (d)»; the critic's own recomputation agrees with X on both hosts for S* and C2P default.

## 3. Labels on S* = X 0.1 %, G 10 s (primary cost row c1), per MACD reference C

Rule P is the reading; rule T is «old reading» and routes nothing. Both hosts must carry the label; each label line has E with its paired band, M, X and new highs (`readings-<set>.md` § 2 holds every number, all four cost rows). «Without LYN» is primary; «with LYN» is the registered sample, includes LYN (owner: untradeable).

<!--T1-->
| C | setting | c1 without LYN (primary) | c1 registered sample, includes LYN (owner: untradeable) | c0 / c2 / c3 without LYN | c0 / c2 / c3 with LYN | the label moves without LYN |
|---|---|---|---|---|---|---|
| C2P | default | stop above | stop above | stop above / stop above / stop above | stop above / stop above / stop above | no |
| C2P | best | partly, toward stop | partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | no |
| C4P | default | partly, toward stop | stop above | stop above / partly, toward stop / stop above | stop above / stop above / stop above | yes: c1, c2 |
| C4P | best | partly, toward stop | partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | no |
| C2 (old reading) | default | stop above | stop above | stop above / stop above / stop above | stop above / stop above / stop above | no |
| C2 (old reading) | best | undecided | undecided | undecided / undecided / undecided | partly, toward stop / undecided / partly, toward stop | yes: c0, c3 |
| C4 (old reading) | default | partly, toward stop | stop above | partly, toward stop / partly, toward stop / partly, toward stop | stop above / stop above / stop above | yes: c0, c1, c2, c3 |
| C4 (old reading) | best | undecided | undecided | undecided / undecided / undecided | undecided / undecided / partly, toward stop | yes: c3 |
<!--/T1-->

(`python -I tools/p42/tk1125/offstop_compare.py kb/task/TK-1125/offstop` prints the same table with the short label words.) «The label moves without LYN» is written for the four rows marked yes. The primary labels, as registered, are 4 (the 4 P references) × 2 hosts at c1 on S*; the 8 T label lines are printed, not primary. **After the critic's F1 the 6 label lines whose H-J leg is «selected only» (7 / 4 of 15 or fewer «stop above» tails) read «partly, toward the stop» (the registered cap), where the first version of the script printed «undecided»**: nolyn C4P best c1 – c3 (the primary row among them) and C4 (old reading) default c1, c2; main C4 (old reading) best c3.

Why the labels read as they do (counts, from the tables):
- **P at `best` stops at «partly, toward the stop»** in both sets because of the H-J trial correction (PS-1450 C): S* was the best of 15 on H-J, so its H-J leg counts as «stop above» only when ≥ 8 of the 15 PS-1442 tails are «stop above» against the same C; otherwise the leg is printed «selected only» and the label cannot be above «partly». At c1 on H-J the count is 7 (C2P best) and 4 (C4P best) with LYN in, and 2 and 1 without LYN (the P default rows have 15 of 15 in both sets). Without the correction C2P best would read «stop above» on both hosts.
- **C4P default changes without LYN** because the H-H leg falls into the band: E band −0.21 … 43.17 (point 19.80), with LYN 5.30 … 56.91. C4P best's H-H leg also falls into the band without LYN (−3.77 … 29.19, with LYN 3.12 … 36.26), but its label is «partly, toward the stop» in both sets (the H-J leg stands as selected only), so it does not move.
- E and the books (c1, point E in % of `D0` = 10 000 $, band = paired 5 % … 95 % ends; k scales S*'s lot to C's drawdown):

| C | setting | host | E point, without LYN (band) | E point, with LYN (band) |
|---|---|---|---|---|
| C2P | default | H-J / H-H | 75.88 (31.75 … 156.50) / 23.94 (4.75 … 52.79) | 94.00 (47.24 … 189.03) / 30.59 (11.82 … 66.93) |
| C2P | best | H-J / H-H | 38.05 (6.66 … 71.58) / 15.12 (1.75 … 35.75) | 46.16 (15.41 … 88.37) / 20.80 (6.60 … 43.42) |
| C4P | default | H-J / H-H | 68.53 (24.91 … 142.82) / 19.80 (−0.21 … 43.17) | 84.49 (40.78 … 185.92) / 27.24 (5.30 … 56.91) |
| C4P | best | H-J / H-H | 43.13 (3.26 … 75.54) / 14.27 (−3.77 … 29.19) | 52.46 (12.47 … 90.98) / 20.13 (3.12 … 36.26) |

| book at c1 (median of 4 phases) | host | return %, without LYN | dd $ | calmar | return %, with LYN | dd $ | calmar |
|---|---|---|---|---|---|---|---|
| OFF | H-J / H-H | 122.64 / 89.81 | 5 244 / 2 355 | 2.33 / 3.70 | 134.17 / 98.44 | 5 244 / 2 355 | 2.59 / 4.14 |
| OFF + stop S* (X 0.1 %, G 10 s) | H-J / H-H | 70.22 / 44.95 | 1 003 / 756 | 7.00 / 5.97 | 78.87 / 52.13 | 1 003 / 756 | 7.87 / 7.01 |
| C2P best (6, 52, 21) | H-J / H-H | 26.19 / 20.67 | 895 / 603 | 2.82 / 3.33 | 27.75 / 22.30 | 895 / 602 | 3.05 / 3.63 |
| C4P best (6, 52, 21) | H-J / H-H | 26.90 / 23.96 | 960 / 641 | 2.80 / 3.79 | 28.09 / 25.18 | 960 / 640 | 2.98 / 3.79 |
| C2P default (2, 39, 15) | H-J / H-H | 5.06 / 14.29 | 1 373 / 640 | 0.37 / 1.78 | 4.61 / 13.47 | 1 472 / 640 | 0.33 / 1.67 |
| C4P default (2, 39, 15) | H-J / H-H | 7.52 / 17.24 | 1 196 / 650 | 0.53 / 2.34 | 3.87 / 15.73 | 1 261 / 650 | 0.28 / 2.25 |

Other readings printed (not labels; `readings-<set>.md`): § 3 the numbers behind each primary row (D axis, X calmar, months); § 4 the surface of the 24 tails and S*'s neighbours (independence assumed, tails share books; 1.2 of 24 expected under no effect; «best of 24, selected» is never an effect); § 5 the 4 P + stop rows against their twin, OFF + the same stop and S* (every row is at `best`: «best = the chart setting (6, 52, 21), T-selected, not tuned on P»); § 6 taker share and exit slip; § 7 the routing guard.

Cost rows beside c1 (printed; «the cost moves the label» is written in `readings-<set>.md` § 2): without LYN only C4P default moves (c0 and c3 read «stop above», c1 and c2 «partly, toward the stop»); with LYN only the old-reading C2 best (c0, c3 «partly, toward the stop») and the old-reading C4 best (c3).

## 3b. The sensitivity rows (PS-1452 / PS-1459 § 3): S-coin and S-part, and the routing guard

Both rows sit on the LYN-out sample (owner: LYN cannot be in the sample), use the same label rule as § 3 (E with its band, M, X without 2026-10-23, new highs, the trial correction counted inside the set, the add-on rule) and never replace the primary label (PS-1452). «Moves» = the label of the same (C, cost row) differs from the primary.

- **S-coin = LYNUSDT and AKEUSDT out** (131 coins): the LYN-out script with AKEUSDT also out, no lot filter. Gate: fills equal to the LYN-out fills without AKEUSDT, 8 of 8 passes (`scoin/gate-fills.txt`). Wall 14.7 min with 40 views and the tables, passes 56 – 87 s.
- **S-part = LYNUSDT out and the thin lots out** (PS-1453 N3): a lot is out if its entry participation in the window `fill` = [t, t + 1 s) is above 100 % (the Rust `fill-real` measure, `part_in_fill`; +inf counts as above; an unread window stays in: **0 of 3.46 M lots unread**). The list is per pass, made on the LYN-out run's own `fills.tsv` (every cell of the pass is a book): a key (coin, side, rung, entry time) is out if it is above the bar in ANY row of the pass, and then in EVERY row where it appears. Keys out per pass: H-J 156 / 170 / 136 / 135, H-H 37 / 31 / 29 / 31. Row-lots out (the sum over the 148 rows of a pass, § 8 of `readings-spart.md`): 14 472 – 17 030 of 600 682 – 620 208 on H-J (2.4 – 2.7 %), 3 764 – 4 626 of 242 986 – 259 948 on H-H (1.5 – 1.9 %).
- **The lot filter was built before the reading and passed both acceptance checks on all 8 passes** (`spart/accept.log`): (A) an EMPTY filter on the LYN-out coins reproduces the LYN-out `risk.tsv`, `risk-days.tsv`, `marks.tsv` and `fills.tsv` byte for byte, 8 of 8; (B) the ONE-COIN filter (every LYNUSDT lot of the main `fills.tsv`) on ALL coins reproduces the LYN-out run's `risk.tsv`, `risk-days.tsv` and `marks.tsv` byte for byte, 8 of 8, and `lotdrop.tsv` carries the LYNUSDT lot count of `fills.tsv` per row with the net $ within 0.01 $, 8 of 8 (PS-1453 R3: count and net checked per row). The S-part fills equal the LYN-out fills without the lots of the list, 8 of 8 (`spart/gate-fills.txt`, `ep`, `pos`, `lot` dropped: a lot that is out leaves its position and the positions are numbered again). Wall: the set 14.9 min with the views and tables.

Labels at c1 beside the primary (`offstop_compare.py`; c0 / c2 / c3 and «moves» per cost row):

<!--T2-->
| C | setting | c1 primary (LYN out) | c1 scoin | c0 / c2 / c3 scoin | moves vs primary | c1 spart | c0 / c2 / c3 spart | moves vs primary |
|---|---|---|---|---|---|---|---|---|
| C2P | default | stop above | stop above | stop above / stop above / stop above | no | stop above | stop above / stop above / stop above | no |
| C2P | best | partly, toward stop | undecided | partly, toward stop / undecided / partly, toward stop | yes: c1, c2 | partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | no |
| C4P | default | partly, toward stop | partly, toward stop | stop above / partly, toward stop / stop above | no | stop above | stop above / stop above / stop above | yes: c1, c2 |
| C4P | best | partly, toward stop | undecided | partly, toward stop / undecided / partly, toward stop | yes: c1, c2 | partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | no |
| C2 (old reading) | default | stop above | partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | yes: c0, c1, c2, c3 | stop above | stop above / stop above / stop above | no |
| C2 (old reading) | best | undecided | undecided | undecided / undecided / undecided | no | undecided | undecided / undecided / undecided | no |
| C4 (old reading) | default | partly, toward stop | partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | no | partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop | no |
| C4 (old reading) | best | undecided | undecided | undecided / undecided / undecided | no | undecided | undecided / undecided / undecided | no |
<!--/T2-->

Reading, counts from the tables: **C2P default stays «tight stop above MACD at equal drawdown» in the primary, in S-coin and in S-part on all four cost rows** (E bands H-J / H-H at c1: primary 31.75 … 156.50 / 4.75 … 52.79; S-coin 29.12 … 138.55 / 2.97 … 42.09; S-part 35.62 … 158.82 / 6.12 … 53.59; M 3/0/0 on both hosts in all three). The two `best` rows go from «partly, toward the stop» to «undecided» in S-coin at c1 (both H-J and H-H legs fall into the band without AKEUSDT; C2P best H-J −0.20 … 57.11), and stay «partly» in S-part. C4P default reads «stop above» in S-part (H-H band 0.50 … 43.80) where the primary says «partly» (−0.21 … 43.17): the 5 % end crosses 0 by 0.71 pp in a band 43 pp wide, no cause is claimed. No sensitivity row reads the opposite label («MACD above the tight stop») anywhere, in any set or cost row.

**Routing guard (PS-1459 § 3), by the rule written before the run** (`readings-nolyn.md` § 7; a veto is read only if the OPPOSITE label shows on c2, in S-coin at c1 or in S-part at c1):

| C | setting | primary c1 | primary c2 | S-coin c0 / c1 / c2 / c3 | S-part c0 / c1 / c2 / c3 | veto read | routing |
|---|---|---|---|---|---|---|---|
| C2P | default | stop above | stop above | stop above / stop above / stop above / stop above | stop above / stop above / stop above / stop above | none | reference of the next MACD variants = OFF + tight stop (§ 2); the check month goes to the frozen line of this row with S* as its reference, not to OFF + stop alone (PS-1450 A 5, PS-1458 § 3) |
| C2P | best | partly, toward stop | partly, toward stop | partly, toward stop / undecided / undecided / partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop / partly, toward stop | none | routes nothing (label «partly, toward stop») |
| C4P | default | partly, toward stop | partly, toward stop | stop above / partly, toward stop / partly, toward stop / stop above | stop above / stop above / stop above / stop above | none | routes nothing (label «partly, toward stop») |
| C4P | best | partly, toward stop | partly, toward stop | partly, toward stop / undecided / undecided / partly, toward stop | partly, toward stop / partly, toward stop / partly, toward stop / partly, toward stop | none | routes nothing (label «partly, toward stop») |

So the counted routing is: **C2P default (the only primary «above» label) carries «tight stop above» into § 2's routing: the next MACD variants are read against OFF + tight stop; no veto is read; pending (d) of PS-1450 A 6** (c2, S-coin and S-part all read the same side). The other three P rows are «partly, toward the stop» and route nothing. The other half of the rule keeps MACD first: the next step stays MACD + stop (PS-1450 A 5), and the check month goes to the frozen C2P default line (no stop add-on at the default setting, PS-1459 § 1) with S* as its reference, not to OFF + stop alone (PS-1458 § 3). The label names the reference for MACD, it does not close MACD. Uncapped exits can move it (§ 4, first item). This is a label per reference on 79 days of one market phase, not a verdict; the C2P default book is weak on its own (§ 4).

## 4. What the bar could see (additional to PS-1448 § 7, PS-1459 § 6)

- **Stop exits and MACD exits are uncapped.** Over 100 % of the matching $ in the exit second: 42 % / 35 % of S*'s stops (H-J / H-H, upper bound) and 34 % / 28 % of C2P default's exits (measured at c1 by the critic, `docs/research/reviews/tk1125-critic-2026-12-22-offstop-reading-2.md`). A one-sided extra slip of about 39 bps on S*'s share takes the C2P default label to «partly» on H-H, which routes nothing (model); charged to both sides it does not. The slip itself: «не посчитано». Quote this next to the label.
- The P `default` rows are weak books on their own (return 5.06 % / 14.29 % for C2P default, calmar 0.37 / 1.78 without LYN), so «stop above at equal drawdown» against them leans on a low base; the stronger MACD reference is P at `best`, a transferred T-selected corner (not tuned on P), where the label stops at «partly» through the H-J correction.
- 79 days of one market phase; the 4 phases are near copies of one book; the bootstrap resamples days, not coins. LYNUSDT out removes 11.5 pp of OFF's return on H-J (134.17 → 122.64) and moves no max drawdown in $ (OFF 5 244, S* 1 003 on both).
- The H-J S* leg is a selected one (best of 15 on H-J); H-H is the out-of-host replicate.
- The owner's reason names a class (thin coins, «это свойственно пустым монетам»): the primary removes LYN only, so AKEUSDT and the thin lots of other coins stay in the primary numbers, which can still carry fills «где денег нет». S-coin and S-part (§ 3b) take them out one step at a time; the day bootstrap resamples days, not coins or lots, so the thin-coin objection is read through these rows and not through the band.
- Not run: the check month, the add-on pick for the check month (PS-1459 § 1: it runs on the P rows at `best`; the T rows have no stop row, «old reading: no stop row»); the routing of the next MACD work is counted in § 3b (C2P default carries «tight stop above», no veto; the other P rows route nothing).

## 5. Wall and speed (Type run)

- Base: 21 min, the bar100 run on srv, 19:26 – 19:47 (measured). Lever used: sequential passes under the engine lock (the lock is exclusive, `flock` per pass, so passes cannot run concurrently; one engine at a time on srv).
- Main set: the binary was installed 9 min after the launcher started (queued behind two other builds of the 2-slot rbuild runner; the split of queue and compile is not measured), then 33 min passes + gate + tables (16:57:10 → 17:30:09 srv): 8 passes of 79 – 193 s (0.53 – 1.30 s a row, base model 0.48 – 0.91), of which lock waits 656 s in total (another executor's Equiv probes held the engine lock, 436 s of it before H-H-p0). LYN-out set: 23 min (17:22:58 → 17:46:05), passes 74 – 145 s, lock waits 181 s.
- Busy cores, 3 `top` samples during a main pass: 100 % / 52 % / 47 % busy (the engine's process 800 % → 375 % → 283 % of 800 %), so the engine's single-threaded part (the open task «Engine speed») leaves about half of the 8 cores idle inside a pass; 2 – 3 jobs of other executors (builds at nice 19, Equiv probes at nice 0) shared the machine for most of the run.
- **Critic-FIX run (21.12.2026)** (base 23 min the LYN-out set, measured; lever: the engine pool of master 53309a3ae): S-coin set 14.7 min (18:18:34 → 18:33:17Z, 40 views and tables included), passes 56 – 87 s (0.38 – 0.59 s a row; the LYN-out set's passes were 74 – 145 s), no lock wait. S-part: lists 8 × (2 – 5 min) of `fill-real` (3.46 M lots) under the engine lock, acceptance 16 engine runs of 56 – 90 s, the set 14.9 min (19:33:27 → 19:48:19Z). The srv builds went through the 2-slot rbuild queue (7 min 18 s compile each, queue wait beside other executors' builds). Wall of the whole chain from the first start of the filter binary (18:30:10Z) to the last table (19:48:19Z): 78 min, of which about 11 min are my four restarts (§ 1 (6)).
- Slow: H-J-p250 / H-J-p500 at 1.30 / 1.14 s a row against 0.89 for H-J-p0 (same cells), when the load average rose to 12 – 13 from the other jobs; no stop rule fired.

## 6. Files

- `main/`, `nolyn/`, `scoin/`, `spart/`: `tables/<cost>-<view>/combos-cells-<host>.tsv` (40 views × 2 hosts) + `combos.md` + view logs, `offstop-tables/` and `offstop-tables-outside/` (`offstop-cells-<host>.tsv`, `offstop-pairs-<host>.tsv`, `offstop.md`), `gate.txt` (main) / `gate-fills.txt` (the other sets), `run.log`, `views.txt`, `<pass>/pass.log` (8) and the pass cells; `spart/` also holds `<pass>/out/lotdrop.tsv` (the engine's count of lots taken out per row), `<pass>/drop-stats.tsv`, `drop-summary.txt` and `accept.log` (the acceptance checks). Raw output on srv: `/data/tk1125/retune-macd/offstop`, `offstop-nolyn`, `offstop-scoin`, `offstop-spart` (+ `offstop-spart-lists`, the participation lists and fill-real tables; `offstop-spart-accept`); not in git.
- `readings-{main,nolyn,scoin,spart}.md`, `labels-{main,nolyn,scoin,spart}.tsv`: generated by `tools/p42/tk1125/offstop_read.py <set dir> main|nolyn|scoin|spart` (glue: it applies the label rule written before the run to the printed Rust tables and computes no statistic); `tools/p42/tk1125/offstop_compare.py` prints the tables of § 3 and § 3b.
- Launcher and srv scripts: `offstop_run.sh`, `offstop_srv.sh` (as registered), `offstop_nolyn_srv.sh` (the LYN-out set), `offstop_coinout_srv.sh` (a set with coins out: S-coin; with `LOT_DROP_DIR` S-part), `offstop_spart_srv.sh` (lists by `retune fill-real`, acceptance checks, the S-part set), `offstop_spart_list.py` (the lot list from the participation), `offstop_fetch.sh` (a set from srv into this directory). Rust: `src/wickentry/retune/lotdrop.rs` (`retune run --lot-drop-file`, `lotdrop.tsv`), tests `lotdrop_tests.rs`.

## 7. Next (for the critic, not decided here)

1. The critic re-reads the labels, the sensitivity sets and the routing table (§ 3b) before any Chronicle result entry (no entry written).
2. S-coin needed no lot filter (the critic's F3, confirmed: it is the LYN-out script with AKEUSDT also out, fills equal 8 of 8); only S-part needed the filter, built here and checked (§ 3b).
3. Development paths (В-282): P at its own best (stage B has 0 P cells); the C4P default row, whose label moves without LYN, on a longer window; the stop add-on on P at `best` (the 4 P + stop rows are printed in § 5 of the readings, none is primary).
