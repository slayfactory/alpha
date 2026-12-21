# TK-1125: the critic's FIX F1 – F4 on the MACD 0.1-s + rule P pre-registration — state and Next (executor, 21.12.2026)

Branch `t3/macd-exit-rule-p-fix` = `t3/macd-exit-rule-g-100ms` @ 9c500b594 + `t3/tk1125-bar100-prereg-critic` @ 1f8f71b0b (the critic record `docs/research/reviews/tk1125-critic-2026-12-21-bar100-rule-p-prereg.md` lands with it). The main card `kb/task/TK-1125.md` is not edited here (another executor holds it; the merge conflict with the base's own appended blocks was resolved by keeping both).

Owner words: «Может попробуем макди 0.1с сделать?» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход» · «но еще неясно как это будет работать с 0.1 тк там тренд будет менее устойчивым».

## Done

1. **F1 — bar-free break count (done, cdc115370).** The favourable run after a P exit is now counted in bars and seconds (`mx_brk_bars`, `mx_brk_s`); the combos tables print `p_run_bars`, `p_brk_per_bar` (Σ breaks / Σ run bars), `p_brk_per_s` beside the raw `p_brk_mean`. The «0.1 s holds the trend» label no longer asks anything of the break count (the critic's second option): it rests on `p_newhigh_pct` (a share of exits) alone; the normalised columns are printed with no threshold. Reason (amendment A1): per second still scales with the bar for an equal per-bar share, and a per-bar share has no fixed direction after a true peak.
2. **F2 — silent bars (done, cdc115370).** P treats a silent bar like any bar (carried close, decided at that bar's own end, no skipping): stated in the amendment, tested (`peak_treats_a_silent_bar_like_any_bar_and_counts_its_breaks`, 100 / 250 ms, long and short, against an independent histogram). Counted apart: `mx_brk_silent`, `mx_brk_x_silent` → `p_brk_silent_pct` (the critic's name), `p_brk_silent_share_pct`, `p_brk_silent_mean`. The lever of «breaks early» / «mixed»: `p_brk_silent_pct` > 50 on both hosts → «P on bars with a print (skip silent bars)», ≤ 50 on both → «P with a confirmation bar».
3. **F3 — our readings (done, cdc115370).** The green-entry new-cross wait and the one-bar «trend» are named as ours (amendment A3) and counted per lot: `mx_p_entry_fav`, `mx_p_nrun` → `p_lots_known`, `p_fav_entry_pct`, `p_fav_pexit_pct`, `p_opp_pexit_pct`, `p_fav_hold_med_s`, `p_fav_net_med_bps`, `p_opp_hold_med_s`, `p_opp_net_med_bps`, `p_trend1_pct`. Reading note, no threshold: `p_fav_entry_pct` > 50 on either host is written next to the money label.
4. **F4 — the family (done, text, in the amendment A4).** The unit of the decision is the rule × X ∈ {(a), (b)}: «0.1 s above» for X needs one R combo (C1 / C3) and one P combo (C2 / C4); a single rule gives «rule-specific (R / P)», the bar changes only for that rule. Each X decides for itself; opposite readings → the span (period axis), no default switch; both X above → 0.1 s with (a)'s periods 2 / 39 / 15. **New trial count: 6 counted labels (was 12): 4 money labels (2 rules × 2 X) + 2 trend labels (one per X, C2 and C4 together).** Cells unchanged: 42 new MACD cells a host, 57 rows a pass, 456 / 912 cell-phases. Chance of a decision under no effect: не посчитано.
5. **Amendment registered before any pass: Chronicle PS-1456** (`psec add P-42 --prereg --amends PS-1455 --link TK-1125`, immutable, 21.12.2026 18:45 +04:00); text `kb/task/TK-1125/macd-exit/bar100-prereg-amend1.md` (a copy of the registered body; PS-1455's own copy `bar100-prereg.md` is left as registered). It also corrects the time model (A5): a lower bound ≈ 138 s a pass (модель), the 16 passes ≈ 37 min, against the 176-s stop of a pass.

## Gate (measured, srv slot, Sofia busy)

- `bash tools/vps-check.sh . test macd`: 29 passed, 1 failed on the first tree (my one-bar-trend test path rose one extra bar: EMA catch-up after the jump; fixed in the test only, two paths now).
- `bash tools/vps-check.sh . test "-- macd shape_file"` on the final tree (code of cdc115370): rc 0 (wall 1 249 s, most of it the srv queue); the tail kept did not hold the counts. 30 `macd` tests were seen before (29 + the failed one), plus 2 `shape_file` tests (one new).
- `... clippy` (-D warnings, all targets) rc 0; `... lint` «срабатываний 8, бюджет 8» rc 0; `cargo fmt --check` clean (local).
- Nothing else run: no engine pass, no table over a pass.

## Not done (recommendations, not FIX)

- The critic's recommendation 3: print `mx_capture` / `mx_giveback_bps` medians per row beside the break labels (the price given back, not the histogram new high). Not in this commit; the columns exist in `macd-shape.tsv`, a table column can follow.
- The 2.3 s a 0.1-s row (A5) is the critic's model; pass 1 of the run measures it.

## Next

1. **Critic re-check** of PS-1456 and the code of cdc115370 (A1 – A4; in particular the choice in A1 to drop the break count from the «holds the trend» condition, and the rule-level family in A4).
2. Verifier LAND of `t3/macd-exit-rule-p-fix`, then `~/.claude/bin/land.sh t3/macd-exit-rule-p-fix` (the coordinator); the main card gets this section's pointer from its holder.
3. Then the run: `DRY=1 bash tools/p42/tk1125/macd_bar_run.sh` (guard 0 missing, it now also greps `p_brk_silent_pct` and `mx_brk_x_silent`), `bash tools/p42/tk1125/macd_bar_run.sh`; pass 1's `wall_s` (limit 176 s) is read first.

---

# Run of PS-1455 + PS-1456 + PS-1457 (executor, 21.12.2026, branch `t3/tk1125-macd-01s-exit-rule-p`)

Owner words: «Может попробуем макди 0.1с сделать?» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход» · «но еще неясно как это будет работать с 0.1 тк там тренд будет менее устойчивым».
Files: tables, gates, pass logs `kb/task/TK-1125/macd-exit/bar100-result/` (`tables/<main|coinout>/<c0|c1|c2>-<vs250|ab>/combos.md` + `combos-cells-<host>.tsv`, `gate-off.txt`, `gate-250.txt`, `gate-coinout-ep-dropped.txt`, `<set>/<pass>/pass.log`, `run.log`); the readings by the rule written in advance `kb/task/TK-1125/macd-exit/bar100-result/readings.md` (script `tools/p42/tk1125/macd_bar_read.py`: it applies the label rules to the printed tables and prints every number it uses). On srv `/data/tk1125/retune-macd/bar100/`.

## Done

1. **Amendment 2 = Chronicle PS-1457** (`psec add P-42 --prereg --amends PS-1456 --link TK-1125`, 21.12.2026 18:53 +04:00, before pass 1; PS-1456 itself amends PS-1455): the c2 / coin-out guard of PS-1455 § 2 restored in the critic's words («a rule carries «0.1 s above» for X only if neither of its combos is «250 ms above» for X on c2 or in the coin-out row (PS-1455 § 2, kept)»), 0 counted labels added, 6 stand, no code. Text `kb/task/TK-1125/macd-exit/bar100-prereg-amend2.md` (d24ecdaa6).
2. **Merge of master 486660778** and the branch `t3/macd-exit-rule-p-fix` @ 26ddc7c9a + the critic record: one text conflict (`combos_tables.rs`: master's `pub(super)` on `FillStat` fields against the rule-P fields; both kept) and two compile clashes with master's new `barsdump.rs` and `ladder_mm.rs` (bar width argument `w` in `bar_of` / `bar_end` / `each_bar`; `..FillStat::default()` needs the new fields reachable): fixed in 3ee29700c and cb89a2a2b, values identical at the 250-ms default (gate 1 below proves the stored books). Gate = GitHub CI on cb89a2a2b by the owner's order («ну так пусть гитхаб делает своё грязное дело, сервер пусть своё»): Quality run 50830607890 success, GC run 50830608146 success. Three `vps-check test macd` tries on srv before that: 2 compile errors (the clashes above) and one scp drop; the 4th was cancelled by the order.
3. **The run** (launcher `macd_bar_run.sh`, binary `alpha-wickentry-bar100.a1e7d9e7`, one unit `tk1125-macd-bar100`, engine lock free, 15:26:44Z – 15:47:45Z): **pass H-J-p0 first, 93 s** against the 176-s stop (base 176 s measured for the stop pass on 0.1-s bars; 138 s was the model); all 16 passes 53 – 103 s (main H-J 93 / 94 / 103 / 89, H-H 59 / 56 / 60 / 59; coin-out H-J 88 / 91 / 96 / 91, H-H 55 / 53 / 63 / 61); no pass over the limit; srv load at pass start 3.2 – 6.5 (a neighbour's python on 1 core); the run in all 21 min 1 s with the gates and 12 table sets (model 37 min).
4. **Gates (§ 6):** OFF c0 = run J's book: 24 blocks, 0 differ. The 250-ms c0 rows R / T = the stored combos grid: 96 blocks, 0 differ, 16 rule-P rows have no twin. Coin-out fills = main fills without LYNUSDT and AKEUSDT: the script printed «fills DIFFER» in 8 of 8 passes; cause found: column 4 `ep` (the window episode ordinal) renumbers when two coins leave; with `ep` dropped the line counts are equal (265 791 / 273 430 / 279 169 / 270 924 H-J, 96 396 / 100 063 / 104 637 / 102 614 H-H) and the fills are equal in order in all 8 (`gate-coinout-ep-dropped.txt`, measured). The check in `macd_bar_srv.sh` now drops column 4.
5. **Chronicle result entry L-1071** (descriptive, `--vessel none`: the exit timing of the MACD exit is not one of the five vessels, the coordinator may re-file it). **Tables and labels** (below; `readings.md`). `retune offstop-tables` is not in this tree: the row «without 2026-10-23» is **not computed** (the passes are kept, no engine needed later).

## Labels by the rule written in advance (c1, median of 4 phases; no verdict, no «winner»)

Money (PS-1455 § 5, A4, guard PS-1457; H-J / H-H; (c) = 0.25 s, (a) = 0.1 s at 2 / 39 / 15, (b) = 0.1 s at 5 / 98 / 38):

| combo | rule | return % (c) | return % (a) | calmar (c) → (a) | dd % (c) → (a) | (a) label | (b) label |
|---|---|---|---|---|---|---|---|
| C1 | R | 12.23 / 18.55 | 15.40 / 18.34 | 1.23 / 2.83 → 1.82 / 3.72 | 9.93 / 5.72 → 7.96 / 4.37 | 0.1 s partly above | 250 ms above (B1 worse on both hosts) |
| C3 | R | 12.31 / 21.16 | 15.49 / 21.39 | 1.25 / 3.11 → 1.94 / 4.13 | 9.74 / 5.57 → 7.09 / 4.33 | 0.1 s partly above | inside the band (hosts differ) |
| C2 | P | 4.61 / 13.47 | 4.30 / 13.59 | 0.33 / 1.67 → 0.39 / 2.70 | 13.99 / 5.82 → 10.55 / 4.79 | 0.1 s partly above | inside the band (hosts differ) |
| C4 | P | 3.87 / 15.73 | 6.06 / 17.12 | 0.28 / 2.25 → 0.58 / 3.34 | 12.07 / 5.68 → 8.39 / 4.67 | 0.1 s partly above | inside the band (hosts differ) |

Counted labels (6): (a) rule R open, (a) rule P open, (b) rule R **250 ms above**, (b) rule P open, trend (a) **holds the trend**, trend (b) **breaks early**. No rule carries «0.1 s above» (every (a) row is `partly`, B1 tie with the band over 0: lo −0.3 … −1.2, hi +1.1 … +2.7; D lower on both hosts only for C4 (a), on one for C3 (a)); the guard (PS-1457) vetoes nothing because there was nothing to veto on c1. Decision by A4: **neither X «0.1 s above» → the 0.25-s bar stays the default for the next MACD runs, `mw` stays in the code, next MACD step = the card's Next 2** (a direction, not a closure: the 0.1-s bar at 2 / 39 / 15 is `partly above` on all four combos; on H-J the R rule's two combos gain +3.2 points of return and −2.0 / −2.7 points of drawdown, on H-H the return is equal (−0.2 / +0.2) and the drawdown 1.3 points lower).
Sensitivities (printed in `readings.md`, combo labels per set and cost row): (a) is `partly` in 4 of 4 combos on c0 and c1 (main and coin-out), in 2 of 4 on main c2 (C3, C4; C1, C2 `band`) and 3 of 4 on coin-out c2 (C1 `band`), and never «250 ms above» on any row; (b) is «250 ms above» for C1 on c1 (main and coin-out) and for C2 and C4 on coin-out c2, `band` or `partly` elsewhere. The row «without 2026-10-23» is not computed.

Trend breaks at 0.1 s (the owner's doubt «тренд будет менее устойчивым»; `p_newhigh_pct`, % of P exits after which the trend made a new high; (c) → X, H-J / H-H): C2 (a) 50.8 / 51.8 → 52.5 / 54.8 (+1.7 / +3.1 points), C4 (a) 50.4 / 51.6 → 52.6 / 55.1 (+2.2 / +3.5): **holds the trend** (≤ +10 on both hosts). (b) 62.6 / 63.8 and 62.4 / 63.9 (+11.8 … +12.3): **breaks early**. The bar-free reading (c1, C2 and C4 alike; raw beside): the run after a P exit lasts **15.9 – 17.0 bars at 0.25 s, 16.4 – 18.4 at (a), 42 – 45 at (b)**; breaks per run (raw `p_brk_mean`) 10.0 – 10.6 at 0.25 s, 10.2 – 11.3 at (a), 25 – 26 at (b); **per bar 0.62 – 0.63 (c), 0.61 – 0.62 (a), 0.59 – 0.60 (b)**; per second 2.5 (c), 6.1 – 6.2 (a), 5.9 – 6.0 (b). In plain words: with the periods held in bars, the run after the P exit is as long in bars and breaks as often per bar at 0.1 s as at 0.25 s; in time it is 2.5 × shorter and has 2.5 × the breaks a second. The one-bar «trend» share (ours): 21.9 – 23.7 % (c), 23.1 – 24.7 % (a), 11.0 – 11.9 % (b), per bar, so a one-bar trend is 100 ms against 250 ms.
Silent bars: P exits whose own break bar had no print 1.0 – 1.1 % (c), 1.2 – 1.6 % (a), 1.8 – 2.0 % (b); the share of the runs' breaks that fell on a silent bar 5.8 – 6.9 % (c), 11.4 – 13.6 % (a), 16.2 – 18.1 % (b); silent breaks per run 0.6 – 0.7 / 1.3 – 1.4 / 4.3 – 4.5. By the A2 lever (above 50 on both hosts → skip silent bars; ≤ 50 on both → confirmation bar) the lever of «breaks early» is the **confirmation bar** (the % is far under 50 on both hosts).
Our two readings counted (A3): lots filled in the favourable colour (P waits for a new cross) 13.0 – 14.3 % at (c), 20.7 – 23.4 % at (a), 11.0 – 12.4 % at (b); never above 50 on a host, so no note on the money label. P exits take 100 % of C2's lots (mode Only) and 93 – 98 % of C4's (the Kalman take leaves the rest).

P against T (the old reading, printed, not a label of this run; same bar, return % / calmar, H-J / H-H): at 0.25 s **P is below T on both hosts**: C2 4.61 / 13.47 against C2T 17.92 / 17.38 (calmar 0.33 / 1.67 against 1.64 / 2.31), C4 3.87 / 15.73 against C4T 18.12 / 21.14 (0.28 / 2.25 against 1.70 / 2.52). At (a) the pair converges because T falls (C2T 4.04 / 14.35, C4T 7.43 / 17.96), not because P rises. So the book does not show the thesis «P gives back less of the peak» (the ATUSDT lot +101.9 against +79.1 bps is one lot) at the owner's 2 / 39 / 15 on these tune months.

## What the bar could see / caveat

79 days of one market phase, tune months only, in-sample books; the 4 phases are near copies of one book; B1 bands include 0 for every (a) row, so `partly` is a direction, not a gain. The drop of «p_brk_mean» from the trend condition (A1) is respected: the trend label rests on `p_newhigh_pct` alone.

## Deviations

- Gate by GitHub CI instead of `vps-check` on srv (owner's order), CI run ids above.
- Merge clashes fixed in 3ee29700c, cb89a2a2b (code outside the pre-registered rule P; stored books reproduced by gate 1 / 2 above).
- The coordinator's lever «passes 2 – 3 at once» (message 21.12) was **not applied**: the main stage had finished (8 passes in sequence, 613 s) and the coin-out stage was at pass 5 of 8 when the message came; restarting the unit for 3 passes would cost more than it saves. Walls before: main 613 s, coin-out 598 s sequential at 3.3 – 4.4 load. Applicable next time in `macd_bar_srv.sh` (an `xargs -P 3` over passes with the 176-s check scaled by the share of CPU), not done here.
- The coin-out fills check printed DIFFER by the `ep` column (see Done 4); fixed in the script after the run, no result changed.
- «Without 2026-10-23»: not computed (`offstop-tables` has not landed in this tree).
- PS-1457 amends PS-1456 (which amends PS-1455); the brief said «amends PS-1455 / PS-1456».

## Next

1. **Critic on the reading** (`readings.md`, this section; in particular the host-disagreement convention in the combo label, which moves no carry, and the A1 / A4 structure applied to a result where no rule carries «0.1 s above»).
2. Verifier LAND of `t3/tk1125-macd-01s-exit-rule-p`; then `~/.claude/bin/land.sh` by the coordinator (the branch carries the merge of `t3/macd-exit-rule-p-fix` and the critic record).
3. The card's Next 2 (MACD on the losing lots, on a part of a lot) at the 0.25-s bar; if the owner wants the 0.1-s line followed: the lever is the confirmation bar on 0.1-s bars (A2) and the rule-P question at 0.25 s itself (P below T on both hosts), not a finer bar.

## Critic reading FIX (executor, 21.12.2026; record `docs/research/reviews/tk1125-critic-2026-12-21-bar100-reading.md`; branch `t3/tk1125-macd-rule-p-reading-fix`)

- **F1 (printed):** C4 (a) c1 has D lower on both hosts (95.7 / 96.8 %) with return above 0, but stays `partly` because `dd-lower` applies only to «not» rows; under the § 5 gloss rule P (a) would be «rule-specific (P)»; by the letter the label stays **open** for P at 0.1 s. The hidden drawdown gain: 8 of 8 drawdowns lower at (a) c1 (4 combos x 2 hosts); B1 band 0 on all 8 — a direction, not a gain. Details: `macd-exit/bar100-result/readings.md`, last section.
- **F2:** Chronicle L-1071 re-filed with `--vessel wins,small-minuses` (correction entry, L-1071 stays marked «исправлена»).
- **OFFSTOP-BAR-ORDER:** Chronicle `result` entry with `P-BAR: 250` (amendment 7 = PS-1459, critic R7 / R8).
- **R1, R2:** printed in `readings.md` (the VETO cell, the «label moves» lines); the reading script is not changed.
- Next: verifier LAND of this branch (record at `docs/research/reviews/`, only if the brief asks); then the card's Next 2 at 0.25 s.
