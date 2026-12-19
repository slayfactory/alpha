# TK-1125 critic: trend filter spec v6 (short windows 1 / 5 / 15 / 30 min, Kalman centre of the base, В-344) — FIX

Read: branch `t3/tk1125-kalman-trend-concepts-v6` @ 1050281e2 (git show, no checkout): `kb/task/TK-1125/trend-filter/SPEC-v6.md`, `kb/decision/В-344.md`, `SPEC.md` v5 § 2 / § 9; the uncommitted `src/wickfit/regimek.rs` (347 lines) in the executor's worktree `t3-f8b395f8-…` (read in place, not in the commit); `src/wickentry/filter.rs` `grid_filter`; `src/wickwalk/tape.rs` `slice`. Earlier: `tk1125-critic-2026-12-19-trend-filter-result-2.md` (FIX 1: per-choice z).

Owner words: «А проверяли по цене плбс калману или только по цене?» · «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит».

**Scope vs owner words:** partly. The first question is answered with a count (v5 read price only, 10 of 10 concepts). The windows 1 / 5 / 15 / 30 are built. But the third quote («2 фильтра по калману») is missing from the spec and from В-344, and the spec builds 4 Kalman concepts (K1 – K4, 75 of 120 cells), not 2. В-344 § 3 itself names two («the slope of the centre», «the distance / the time of the price away»). K3 (distance) is a split of the owner's second filter. K4 («price AND centre») is our addition. Cost of the extras in the bar is small (one-sided Šidák z at 5 %: best-of-87 3.25, best-of-120 3.34, model). So they may stay, if named as ours (FIX 1).

**Speed first:** the stated total «≈ 21 – 22 min» omits E4. Sum of the table rows: 0.7 + 16.7 + 1.3 + 1.3 + 2.1 + 8.3 = **30.4 min** (model from measured rates). The arithmetic of each row checks: 1 504 / 759.4 = 1.98 cell-walks/s; 1 984 / 1.98 = 1 002 s; 1 920 000 part-draws / 15 100 = 127 s. The «3.1 s per onepos walk» of E4 has no source in the spec. The `k42` build is «не посчитано»: 62 coins × 123 days × 86 400 s ≈ 659 M filter steps. Lever: time 1 coin × 1 chunk first, project, then `--threads`. Second lever: skip the walk of a cell-part whose refused set is bit-equal to one already walked (nested q 0.95 / 0.98 often coincide on few-fill parts). Per-cell results are copied, the walk count printed (FIX 7).

## Code check of `regimek.rs` (the causal core): passes

* Bar `b` of a chunk: boundary second `sb = s0 + 60 b`, `u_sb` = the minute's start. `c[sb]` uses `y[sb]` = last print `t < u_sb`. So `cb` holds only prints before the bar. Its 60 seconds `sb+1 ..= sb+60` read prints `< T_{b+1}`. Window at `i` = `cb[i]`, `cb[i−W]`, prefix sums `lo .. i` = bars `i−W ..= i−1`. No print of minute `i` enters. Correct.
* `grid_filter` returns `ns + 1` values, so `sb + 60 = ns < ns + 1`: the last bar of a chunk is known (I checked for the off-by-one; there is none).
* `slice(w0, end, ds·DAY)` sets `ok = false` only for a missing day at or after `ds` (warm-up day may be missing). Matches § 3.
* σ: the median of past `|e|` only; floor `2e-4 · c_{s−1}` keeps σ > 0 after 300 s. `window` needs all `60 W` seconds valid. «Unknown never refuses» holds.
* Not yet written, so not checked: `Core::with_kmin`, the `i` ↔ `m` mapping at the gate, and `regimechoice`. EK1 must cover the gate mapping, not only the builder (FIX 6).

## False positive (what could make a cell read «above» falsely)

1. **The final label is not fully defined.** § 7 step 4 labels all 120 cells on both months pooled. Step 6 picks on B and reads A. The spec never says how the two combine. Does a step-4 `V1` that fails step 6 stay `V1`? Is a step-6 pass without step-4 `V1` a finding? This is exactly the room A1 used post hoc. FIX 2.
2. **The secondary 214 bar is conditional on files «not verified».** If the v5 per-(draw, part) money values are gone, the rule says nothing. Then a cell above 120 would read «above» by default. The v5 z16 null was per part, so the per-choice pooling needs the per-draw per-part `m_p`, not stored z. FIX 3.
3. **K1 / K4 at the v5 windows (30 – 240) are twins of v5 cells whose results are already seen.** Examples: the C1 cells, and C4 W 240, the one setting that came near the bar. A twin with Jaccard ≈ 1 «passing» in v6 is a re-reading of a seen cell, not new evidence. The spec prints the overlap (E8), but the reading rule does not use it. FIX 4.
4. **Ties in discrete features.** `Tk_W` takes values in steps of 1 / (60 W); at W = 1 only 61 levels, and `|#up − #dn| = 0` has a large mass on quiet coins. If `Q_{Tk_1}(q)` equals the feature's minimum (0), the rule `Tk ≥ Q` refuses every known minute. ER_5 (C3s) has the same risk. E6 flags > 80 % refused, but the rule does not exclude the cell from the bar or from the labels. FIX 5.
5. The bar construction itself is sound under dependence. The bar per choice is the best-of-120 at 5 %. So P(any cell above in a given choice) ≤ 5 %, and «above in ≥ 75 % of k choices» cannot be more likely than that, however equal the choices are. FIX 1 of the earlier record is met. Near-equal choices (not merged, because they are not equal to 1e-6) add no evidence. `k` overstates the independent count, but this costs no false positive.

## False negative (what could hide a real effect)

1. **The stale read kills W = 1 by construction.** A 1-min window ends up to 60 s before the print, and the centre's memory is ≈ 20 s. So `Yk_1` at the print is mostly a past minute, which the centre has already forgotten. The follow-up (a second-resolution gate) is built only «if the short-window cells show an effect». That leans one way: the stale read can hide exactly that effect, and then the follow-up never comes. The print-second value is cheap: `kstore --from-fills` already walks the filter over every second of those fills. FIX 8: at least, for K1 – K3 at W 1 / 5, store the print-second value per fill and print the labels under both (as E5). Otherwise a `V0` at W ≤ 5 reads «not seen at a 0 – 60 s stale read», never «no».
2. Independent permutations `π_c` per cell make the bar the independent-cells bar. The 120 cells share features (K1 – K3 per W, nested q). So the true max is lower and the bar is conservative. It is named («effective far below 120»), acceptable. The effect is fewer `V1`, not false ones.
3. **The reading of «минутное … 30 минутное» as a window.** The spec calls the timeframe reading «the same information with candle alignment». It is not. ER and NATR computed on 15- or 30-min candles over a lookback of many candles (the usual trader's «trend on the 30-minute») measure a different path than one 30-min window of minute bars. The spec rightly flags this as our reading. The sentence «same information» should go. The choice is the owner's; it is cheap to ask in one line (FIX 9).

## Answers to the spec's questions

1. Boundary state, 1-day warm-up, 5-day chunks: correct (code check above). EK2's «bit for bit» may fail by 1 ulp in f64 without any error, because the contraction 0.95 / s does not force bit equality. Pass criterion: max |Δc| / c ≤ 1e-12 and equal `n / up / dn` in ≥ 99.9 % of bars, with the count printed (part of FIX 6).
2. `Tk` / `Dk` with A = 1 σ against the coin's own quantile: they are what «время / расстояние от центра» means, given σ inflation is named. Ties: FIX 5.
3. The short-window table: right. `Y_1` = a one-bar move; ER is undefined at W = 1; ER_5 coarse. Ties: FIX 5.
4. Per-choice z, distinct choices, 75 % with `k ≥ 4`: valid as error control (FP 5). «vol-proxy» still says «≥ 75 % of the parts», not of the distinct choices: FIX 2.
5. The 214 bar: keep it as the gate for «above», with the fallback of FIX 3.
6. K4 is our reading of «по цене плюс калману»; the missing divergence KEEP set is fine as named. FIX 1.
7. `k42` from the tick store only: yes. If the stored base's `WKC1` caches are gone, EK4 can run without them: rerun `grid_filter` at the window's own `w0` from the same tape for 3 windows. That is the base's computation by definition. FIX 6.

## Verdict: FIX

1. Quote «Добавь 2 фильтра по калману тоже виесте с этим» in the spec and in В-344. Map it: K1 = slope; K2 + K3 = «distance / time» (one owner filter, two measures). Name K4 as our addition. All 120 stay in the bar.
2. § 7: one final-label rule, written now. Final `V1` = step-4 `V1` AND (for the concept's pick) the step-6 month-A pass with B's sign. Step 4 alone gives «V1, not split-checked» for non-picks. «vol-proxy»: ≥ 75 % of the distinct choices, not parts.
3. § 6: if the v5 per-(draw, part) money values are not on srv, every v6 `V1` carries «214-bar not checked». It is never read as «above the line». Name the file the 214 bar reads.
4. § 7: a K cell with E8 Jaccard ≥ 0.8 to a v5 cell (same W, same month) gets the suffix «twin of v5 <cell>». It counts as a re-reading of a seen cell, not a new finding.
5. § 3 / § 7: a cell whose threshold `Q_f(q)` equals the minimum of the finite fit values of `f` is «degenerate», excluded from the bar and not labelled. Print the tie mass at `Q` per coin for `Tk` at W 1 / 5 and `ER_5`.
6. EK1 also over the gate (a fill's K features recomputed from a store cut at its minute `m`, through `Core::with_kmin`). EK2 tolerance as in answer 1. EK4 fallback as in answer 7.
7. § 10: the total is 30.4 min with E4, not 21 – 22. Give the source of 3.1 s or label it «догадка». `kstore`: time 1 coin × 1 chunk first, print the projection. Lever: dedupe walks of identical refused sets per part.
8. § 4 / § 11 (1): the print-second K value for W 1 / 5 as a check with both labels, or the «stale read» wording for any W ≤ 5 `V0`.
9. § 1: drop «the same information with candle alignment». Write «the timeframe reading (trend on 5 / 15 / 30-min candles) is a different measure, not built; the owner's choice».

Items 1 – 7 and 9 are text plus small check code; item 8 is either one more check or a text line. After them, ready to register.
