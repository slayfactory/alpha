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
