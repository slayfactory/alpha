# TK-1125 critic: trend filter spec v7b (third reading; the tick gate of § 3a) — FIX (text and cheap code, no fourth full reading)

Read: `git diff eab58127b 77bd0ed5d` on `t3/tk1125-kalman-trend-concepts-v6` (git show, no checkout): `kb/task/TK-1125/trend-filter/SPEC-v7.md` (lines below are of 77bd0ed5d), `kb/decision/В-344.md`, `src/wickfit/regimeg.rs` (new), `regimeg_tests.rs` (new), `regime.rs`, `regime_run.rs`, `regimek.rs`, `src/bin/alpha-wickfit.rs`, `tools/p42/tk1125/run_trend_filter.sh`; `src/wickentry/filter.rs` `grid_filter` (the clock convention). Second reading: `tk1125-critic-2026-12-19-trend-filter-spec-v7.md` (55df68b4a, FIX: N1 – N6).

Owner words: «Минутная свеча запаздывает? У тебя ж тики есть» · «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим».

**Scope vs owner words:** met. (a) «У тебя ж тики есть»: quoted in SPEC l. 3, l. 5 and В-344; every v6 cell (price W 1 – 30, K1 / K2 W 1 – 240) reads the prints `t < g`, `g = t_in − LAT` (SPEC l. 58, `regimeg.rs` l. 52 – 63, `regime_run.rs` `rec_p = gst.get(t_in − LAT)`). The minute bar holding `g` is no longer hidden. (b) Windows 1 / 5 / 15 / 30: unchanged, met. (c) Exactly 2 Kalman concepts: unchanged, met. What stays bar-based is named: the scale `N` (completed minutes before the window start, SPEC l. 62) and the fit thresholds (minute-boundary quantiles, SPEC l. 68). Both are scales of the coin, not the trend read, so the owner's lag question is answered for the read itself.

**Speed first:** the `g42` records ride the `k42` tape pass (`regimek.rs` `build_coin`: the same `grid_filter` output feeds `aggregate` and `chunk_recs`). No second decode. Per instant, 31 bars × 2 binary searches; ≈ 2 × 21 711 instants → ≈ 2.7 M searches (модель): seconds next to the 659 M filter steps of the build. The gate reads one record per fill instead of a bar index, so its 32 s (модель) stays. Walks, R3, nulls and E4 are unchanged: 16.9 – 20.6 min (модель from measured rates). The build wall is still «не посчитано»; the lever is unchanged: `kstore --syms <one coin>` first, then project × 62 / threads.

## 1. The items of the second reading

| # | status | rests on | kind |
|---|---|---|---|
| N1 tick read for price AND K at W ≤ 30 | **closed** | SPEC l. 58 – 66 (§ 3a), l. 74 – 76 (§ 4); `regimeg.rs` `price_part` (bar `j` = prints in `[g − 60(j+1) s, g − 60 j s)`), `chunk_recs` (`s_g = floor((g − w0) / 1000)`, so `u_{s_g} ≤ g`); `regime_run.rs` tick branch: `verd` = `gbyte(c, rec_sel)`, no bar index. The K lag left is the sub-second gap `[u_{s_g}, g)`, named in § 11 (1). The minute-boundary reading is not a second labelled grid (87 cells stay). | compute-affecting (applied) |
| N2 twins for every v6 cell, any W, same family | **open** | SPEC l. 121: «twin of v5 `<cell>`» still reads «a K cell … with a v5 cell of the same `W`». E8 (l. 130) still says «the K cells with the C cells at the same `W`». C2s / C4s / C8s / C8qs at W 30 and K cells at W 15 / 30 can copy a seen v5 cell at W 30 / 60 unmarked. | compute-affecting (E8 pairs; cheap) |
| N3 «v7 addition» wording | **closed by code** | `regime.rs` `tie_at`, `CONSTS.degen_share = 0.10`, `tie_report`; `regime_run.rs` `ThrStats`, `ties.csv`, the DEGENERATE lines of `wall.txt`. SPEC l. 144 is now true. Item 5 of the first reading is closed with it. | — |
| N4 best-of-10 over 8 picks | **open** | SPEC l. 123 and l. 130 / l. 159 still say «≤ 10 picks, best-of-10 bar». Decide best-of-8 or «10, conservative on purpose» before registration. | text-only |
| N5 binary comment «120 cells» | **open** | `src/bin/alpha-wickfit.rs` l. 84: «`v6` (120 cells, spec v6)». | text-only |
| N6 EK2 `sd` relative bound | **open** | SPEC EK2: «`sd` is checked to 1e-9 relative». | text-only |

## 2. Look-ahead at the gate

* **Boundary print at `t_in − LAT`:** excluded. `bar_cht` uses `partition_point(x < b)` with `b = g` for bar 0, so a print at exactly `g` is out; test (c) of `a_record_never_changes_when_the_prints_after_g_change` inserts a print AT `g` and gets the same record bytes, and the record at `g + 1` reads it (`cl[0] = 777`). `LAT` = 4 ms is the base's constant (`wickwalk::run::LAT`, the same as the v5 gate). Prints in `[g, t_in)` are not read: conservative.
* **Ties at equal timestamps:** all prints with the same ms as `g` are out together; inside a bar, the close of several same-ms prints is the last in tape order: the bar convention, no future data.
* **Kalman update order:** `grid_filter` sets `y_s` = last print with `t < u_s`; `filter_from_y` makes `c_s`, `σ_s` from `y_0 … y_s`; `D_s = (y_s − c_s) / σ_s` uses only second `s`. `s_g` takes `u_{s_g} ≤ g`. The test instant 20 000 000 lies exactly on a grid second (`u_s = g`), and the inserted print at `g` leaves the centres unchanged: the tie at the clock edge is proven, not assumed.
* **Does the test prove no tick after the gate is read?** For the record, yes: (a) every price at `t ≥ g` × 3, (b) tape cut at `g` with the grid ending there, (c) an extra print at `g`; bytes equal for 4 instants (on a second, mid-second, at second 59.999, and mid-minute), all 31 closes, 30 true ranges, 8 centres, 7 windows finite. Not covered by this test: the scale `N` (`Core::natr_at_ms`, the bar series from `m42`). It reads the minute holding `g − 60 W` and bars before it, so it is causal by index (`regime.rs`: minute `m` → `natr[m]` = bars `≤ m − 1`), and the boundary-equality test ties it to the bar features already covered by E1. Accepted.
* **Missing records:** a fill whose instant has no record is unknown, so it is kept. The code counts only coins with no `g42` file (`g_missing`). The per-part count of fills with no record or an unknown feature, which SPEC EK5 (d) promises, is not in `regime_run.rs` (0 hits). See N8.

## 3. Grid, cost, label rule

* Cell count: 87, unchanged. The tick mode replaces the bar read for v6 cells, so no second labelled grid exists. `--g42` with a non-tick feature bails (`regime_run.rs`), and `run_trend_filter.sh` passes `--g42 $K42` for `GRID=v6`. Consistent.
* Cost line: walks 87 × 16 + 64 = 1 456, unchanged. The build row now names the records inside the same pass. Consistent.
* The label rule is fixed before the run for every rule I listed in the second reading (6a, 75 % / `k ≥ 4`, merge, degenerate 10 %). Not yet fixed: N2 (twin scope), N4 (bar size), N7 (EK5 (c) pass bar).

## 4. New in this reading

**N7 (text-only, before registration).** EK5 (c) compares the g-anchored bars at minute boundaries with `/data/bars/m42` and prints the count of differing minutes. That count needs a pass bar, because the thresholds come from `m42` and the verdicts from the tick store. Example bar: closes equal in ≥ 99 % of the minutes per coin; a coin below it has its price cells read «source mismatch». Also state how an EMPTY minute is treated in both series. In the g-bars it is `NaN`, so the feature is unknown and the fill is kept. In `m42` it is whatever the kline source gives (not checked here: a zero-volume kline would carry the previous close). If they differ, the fit and gate measures differ on quiet coins. That hits W 15 / 30 hardest: one empty minute in 30 kills the read. The cheap fix is to carry the previous close forward in the g-bars (`h = l = cl`) whenever `m42` does the same.

**N8 (compute-affecting, cheap code, before the run).** Implement the EK5 (d) count: per part and cell, the fills with no record and the fills with an unknown feature. Today a coin with a partial `g42` file shows 0 in `g_missing` while its fills silently keep. That is a false-negative path.

**False positive:** N2 is still the one open path. Up to 14 price cells at W 30 plus the K cells at W 15 / 30 can be re-readings of seen v5 cells without the twin mark. The bar itself is sound, and best-of-10 over 8 picks errs conservative (N4).
**False negative:** N8 and N7. Unknown-keeps from missing records, and empty minutes on quiet coins at W 15 / 30, both let the filter go silent on fills, and that would read as `V0`. Before N8 lands, nothing counts them.

## Verdict: FIX

Look-ahead at the gate: none found, and the record test proves it. N1 is closed. Open: N2 and N8, which are compute-affecting but cheap (E8 pairs; one counter), and N4 – N7, which are text-only. None of them changes § 3a. A fourth full reading is not needed: the coordinator, or a verifier on the diff, can check that the six items are applied before `psec add --prereg`.
