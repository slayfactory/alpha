# TK-1125 critic: MACD 0.1-s bars + rule P pre-registration (Chronicle PS-1455, В-354) — 21.12.2026

Object: PS-1455 (registered 21.12 17:24 +04:00, before any bar100 pass), decision card `kb/decision/В-354.md`, branch `t3/macd-exit-rule-g-100ms` @ 9c500b594 (rule P in 7fc15e14b: `src/wickentry/macd.rs` `Scanner::commit` / `macd_rules` / `Brk`, `macd_peak_tests.rs`, `retune/combos_tables.rs`), card `kb/task/TK-1125.md` § «Rule P (В-354)». Read only; nothing run.

**Verdict: FIX (F1 – F4 below; F1 is text plus a label fix, F2 – F4 are text and two printed counters), then the run may start.** Rule P matches the owner's words, there is no look-ahead in the decision path, and the cell set and the counts are right (19 × 3 = 57 rows a pass, × 8 = 456, × 2 = 912; 36 + 6 = 42 new cells a host). The weak part is the trend-break reading that answers the owner's doubt about 0.1 s. As written, its «holds the trend» outcome is close to unreachable at 0.1 s by construction (F1). It also cannot tell a noisy price break from an EMA drift on a bar with no print (F2).

Scope vs owner words: rule P matches the owner's three sentences; two of our readings (green entry waits for a new cross, a one-bar «trend») are named but not counted → F3.
Speed first: model ≈ 23 min is a lower bound for the 36 rows on 0.1-s bars (≈ 138 s a pass, модель, against the 176-s stop); time pass 1 first.
False positive: 2 (2-of-4 counts the C2 + C4 pair as two, «(a) or (b)» doubles the draws → F4; ATUSDT hand-pick: no tuning, P has 0 free parameters).
False negative: 3 (`p_brk_mean` 17 vs 7 breaks by bar count → F1; silent-bar breaks not separated → F2; histogram new high, not price → recommendation).
Drop basis: 0 conditions, 0 checked as detectors, 0 only label — nothing is dropped; gate 2 compares 4 of 6 combo rows to the stored grid, the 2 P rows have no stored twin.

## Scope vs owner words
- «выход должжен был быть как только тренд зеленых прервется»: yes. P fires at the end of the first armed bar lower than the bar before it (`sd*prev > 0 && sd*h < sd*prev`, macd.rs `macd_rules`), and a drop straight to <= 0 counts.
- «сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход»: yes for an entry on the opposite colour. P arms on a closed bar with `sd*h > 0` after `sd*prev <= 0` (`commit`), so it waits for the zero cross and then the run in the favourable colour.
  - Two readings are ours, and both are named in § 7 but not measured. (i) An entry already in the favourable colour waits for a NEW cross, which can mean holding through a whole adverse run with no stop in this grid. (ii) A «trend» may be one bar: if the first favourable bar is followed by a lower one, P fires on the 2nd bar. → F3 counts both.
- «но еще неясно как это будет работать с 0.1 тк там тренд будет менее устойчивым»: answered by labels (`p_newhigh_pct`, `p_dip1_pct`, `p_brk_mean`) plus a named next lever («P with a confirmation bar»). No noise-robust variant is in the grid. That is acceptable for one pass, since it is labelled and the lever is named before the run. It is not acceptable while the label is biased (F1) and blind to the mechanism (F2).
- «Может попробуем макди 0.1с сделать?»: yes. (a) is the owner's literal «faster»; (b) separates the bar from the span.
- C2 / C4 run without the stop of В-353's combo («MACD + stop + трейл»). § 4 / § 7 say so, so the result must be read as «C2 / C4 without stop».

## Speed first
The model is 16 passes × (36 s + 57 × 0.91 s) ≈ 23 min, with a stop rule of 176 s a pass. The 0.91 s a row was measured on 0.25-s bars only. 36 of the 57 rows scan 2.5 × more bars, so the model is a lower bound for those rows, not the «upper bound» the text claims (не посчитано: the MACD-scan share of a row's wall). If the scan dominates, a pass is ≈ 36 + 21 × 0.91 + 36 × 2.3 ≈ 138 s (модель): under the 176-s stop, but not by much. Lever: time pass 1 and set the stop from it, or order the passes so that a tripped stop costs one pass. Not a FIX.

## Look-ahead, latency, fill
- Decision at bar end `E`, from prints before `E`; fill at the first print at or after `E + lat` (macd.rs header, `lat_x`, `j0`). This is clock-consistent: a silent bar is decided at its own `E`, not at the proving print. c0's `ml = -1` is the engine's `lat`, not zero. No look-ahead.
- P arms on a closed bar only (`commit`; `provisional` never sets `p_arm`; `mi = 0` in the grid). It can arm on the fill's own bar `b0`, which is decided at that bar's end, after the fill: allowed. It fires only from `first` on.
- The `Brk` labels read bars AFTER the exit from a copy of the EMA state. They are labels only and never traded. Correct for a label.
- c1 (100 ms) is one 0.1-s bar against 0.4 of a 0.25-s bar. The same delay is charged in absolute time to both bars, so the comparison is fair. The 2-tick slippage is the same for both. Fill realism (lot vs traded volume) is another open review and is not re-argued here.

## False positive
1. **«2 of 4 combos» can be one effect counted twice (F4).** C1 / C3 share rule R, and C2 / C4 share rule P, differing only by the Kalman take (Only vs OrTake). «0.1 s above» in C2 and C4 is one rule's result, yet it switches the bar of ALL the next MACD runs. The decision also takes «(a) or (b)», which doubles the draws, and the two hosts are in-sample cells of one book on the same days, so «both hosts» filters less than two independent samples would. Under the null, the chance that the decision fires is не посчитано (догадка: well above 5 %).
2. **Hand-picked ATUSDT lot**: no tuning risk. P has no free parameter. The grid runs the owner's 2 / 39 / 15 (and the span-fixed 5 / 98 / 38), while the replay was at 6 / 52 / 21. The card's replay also shows the opposite case on the same lot: at 100 ms 2 / 39 / 15, P exits on a one-bar dip at +59.2 bps with 17 breaks, against +115.2 at 250 ms. The card prints this, so it is not an argument for P. Pass.

## False negative
1. **`p_brk_mean` grows with the bar count (F1).** It counts lower bars from the exit to the end of the favourable run. A 0.1-s run of the same duration has 2.5 × the bars, and a noisier histogram, so it has more breaks by construction (ATUSDT: 17 at 100 ms against 7 at 250 ms, on different periods). «0.1 s holds the trend» requires X's `p_brk_mean` ≤ (c)'s on both hosts, so it is close to unreachable for (a) and (b), and «mixed» becomes the default even when 0.1 s does hold the trend. The label is biased toward the side the owner doubts.
2. **Silent-bar breaks are not separated (F2).** On a thin coin a 0.1-s bar often has no print. The close is carried, and the green histogram shrinks from EMA decay alone (fast EMA period 2 ≈ the close within 1 – 2 bars; the MACD then decays, and the signal lags). A P break on such a bar is a «≈ 200 – 300 ms with no new print» timer, not a trend break. The fix differs by case: a confirmation bar if the breaks are price noise, skipping silent bars if they are EMA decay. As written, «breaks early» always names the confirmation bar. That is a decision the labels could misdirect. `commit` already gets `silent`, so the counter is cheap.
3. **`p_newhigh_pct` is a histogram new high, not a price new high.** The owner's cost is the price given back. Print the existing capture / giveback (`mx_capture`, `mx_giveback_bps`, median per row) beside the break labels. This is a recommendation, not a FIX.

## Drop basis
Nothing is dropped. Gate 2 maps C1 / C3 / C2T / C4T to the stored C1 / C3 / C2 / C4, so it proves that `mw` at its default and the added rule P leave the stored books bit for bit. The P rows have no stored twin and rest on the hand-tape tests (3 tests, 100 / 250 ms, long and mirrored short, against an independent histogram) and the ATUSDT replay. Accepted.

## Reading rule
It is written in advance (PS-1455 is immutable). The 10-point threshold is ours and stated. One gap: the decision has no precedence when (a) reads «0.1 s above» and (b) reads «250 ms above» in 2 combos each, a plausible outcome (faster helps, a finer bar at the same span hurts). Both bullets fire → F4.

## FIX
- **F1** (amendment + code label): make the break count bar-free. Either use breaks per second of the favourable run, or drop `p_brk_mean` from the «holds the trend» condition and keep it printed. Write it as an amendment to PS-1455 before the run.
- **F2** (code, printed label): add `p_brk_silent_pct`, the share of P exits whose break bar had no print (`silent` in `commit`). Amend the «breaks early» path: if more than half of the breaks are silent, the next lever named is «P on bars with a print (skip silent bars)», not the confirmation bar.
- **F3** (code, printed, not counted): add the share of P lots entered in the favourable colour (waiting for a new cross) with their median hold and net, and the share of P exits on the 2nd favourable bar (a one-bar «trend»). These measure our two readings of the owner's words.
- **F4** (text): «2 of 4 combos» must include one R combo and one P combo. Otherwise the label is «rule-specific» and the bar changes only for that rule's next runs. Count «(a) or (b)» per X and state the precedence: «0.1 s above» on X decides for X, and if the two settings read opposite, the lever is the span (a period axis), not a default switch.

## Re-check 1 (21.12.2026): amendment PS-1456, code cdc115370 (branch `t3/macd-exit-rule-p-fix` @ 26ddc7c9a)

Object: Chronicle PS-1456 (amends PS-1455, registered 18:45 +04:00 before any pass), its copy `kb/task/TK-1125/macd-exit/bar100-prereg-amend1.md`, the diff 9c500b594 → cdc115370 (`macd.rs`, `macd_peak_tests.rs`, `combos_tables.rs`, `combos_tables_tests.rs`, `macd_bar_run.sh`), notes `kb/task/TK-1125/bar100-fix.md`. Read only; nothing run.

**Verdict: FIX, one text item (R1, below).** F1 – F4 are closed in code and text, and nothing new looks ahead. A4 replaces the «Decision» of PS-1455 § 2 but leaves out that decision's robustness guard (c2 and the coin-out row). Register R1 as amendment 2 before pass 1; no code change and no new re-check of the code are needed.

Scope vs owner words: unchanged and kept. P is untouched (the diff only adds write-only label fields), the doubt «тренд будет менее устойчивым» is now read on a bar-free share, and our two readings are named as ours and counted per lot.
Speed first: the run is timed as the record asked. Pass 1 is `H-J-p0` (first in `PASSES`), `macd_bar_srv.sh` exports `MODEL_FIXED=36 MODEL_ROW=0.91`, and `macd_pass.sh` exits 3 after any pass over 2 × (36 + 57 × 0.91) = 176 s. The 176 s is a model limit, not a measurement: 0.91 s a row was measured on 0.25-s bars, and the 138-s pass is модель.
False positive: 1 (R1: the c2 / coin-out guard dropped → looser decision). One residual is named in A4's guess and is acceptable: «at least one of a rule's two combos» is an OR over two near-identical combos.
False negative: 0 new. F1 – F3 closed the three earlier ones.
Drop basis: 1 condition dropped, `p_brk_mean` from «holds the trend». The basis is stated in A1 (per-second scales with the bar, per-bar has no fixed direction), and the condition is kept printed. Accepted: it was my option 2.

### F items
- **F1 closed.** «0.1 s holds the trend» = X's `p_newhigh_pct` ≤ (c)'s + 10 points on both hosts. No break count enters it. `p_run_bars`, `p_brk_per_bar` (Σ n / Σ L, pooled), `p_brk_per_s` (Σ n / Σ L × bar s) and the raw `p_brk_mean` are printed. The run `L` includes the break bar and the closing bar (`Brk::new` bars = 1, `feed` += 1, the bar at ≤ 0 included). This is tested against an independent count (`expect_run_bars`) on 100 / 250 ms, long and short.
- **F2 closed.** P's treatment of a silent bar is now stated: carried close, can arm and break, decided at the bar's own end. Test `peak_treats_a_silent_bar_like_any_bar_and_counts_its_breaks` makes the break bar and the next bar silent. It asserts `t_sig` = the silent bar's end, the fill at the first print ≥ end + lat with that print after the end, `brk_x_silent` = 1, and `brk_silent` against an independent count. It checks this on 100 / 250 ms, long and mirrored short. The test's break comes from the carried close, i.e. from the EMA decay that F2 named. The lever is set before the run: `p_brk_silent_pct` > 50 on both hosts → «skip silent bars», ≤ 50 on both → «confirmation bar», otherwise both are named.
- **F3 closed.** `entry_fav` is set from the bar `b0 − 1`. That is the bar P's arming reads as `prev` on `b0`, so `entry_fav = 1` ⇔ P needs a new cross. It is set only for rule-P cells, and NaN means unknown (counted by `p_lots_known`). `p_nrun = gb − arm_gb` is the bars from the arming bar to the bar before the break; 1 = the 2nd bar, since P cannot fire on its arming bar (`prev ≤ 0` there). Both are tested. The per-lot groups (`p_fav_*` / `p_opp_*`, exit by P vs take / tape end) are tested on a hand file (`shape_file_gives_the_amendment_labels_per_cell`, 5 lots, values computed by hand).
- **F4 closed in substance.** The unit is rule × X. «0.1 s above» for X needs both rules (one R combo and one P combo); one rule → «rule-specific». Each X decides for itself, and opposite readings → the span with no default switch. Both X → (a)'s periods. The trend label is one per X, and C2 and C4 must agree. Counted labels: 4 money (2 rules × 2 X) + 2 trend = **6** (was 12). The count is right for this decision structure. The 8 per-combo labels are inputs, printed. The chance under no effect stays не посчитано (догадка > 5 %), and A4 states it.

### R1 (FIX, text): restore the c2 / coin-out guard
PS-1455 § 2 asked «0.1 s above» on c1 **and** «the same label not «250 ms above» on c2 and in the coin-out row». A4 says it replaces § 2's «Decision» and reads everything «on c1 against (c)». § 5's money label holds no c2 / coin-out condition (it reads the twin label on c1 only). As registered, the guard is gone, and the default could switch on a c1 result that reverses under the 250-ms delay or without LYN / AKE. Amendment 2 needs one line: «a rule carries «0.1 s above» for X only if neither of its combos is «250 ms above» for X on c2 or in the coin-out row (PS-1455 § 2, kept)». This changes 0 counted labels: these are guards on the same cells, not new draws.

### Not FIX (named)
- `p_trend1_pct` is per bar: a one-bar «trend» is 100 ms at 0.1 s against 250 ms at 0.25 s. It is printed only, so read it with the bar length beside it.
- Gate: `test -- macd shape_file` rc 0, but the final counts were not kept. The filter is known to match: 30 `macd` tests in the first run, plus the `shape_file` tests. The verifier should take the count from the gate output if it is kept, or record «count not kept».
- My earlier recommendation 3 (median `mx_capture` / `mx_giveback_bps` per row beside the break labels) is still open. The columns exist in `macd-shape.tsv`.
