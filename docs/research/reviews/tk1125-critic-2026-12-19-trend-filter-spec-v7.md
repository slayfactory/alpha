# TK-1125 critic: trend filter spec v7 (second reading; v6 + the nine FIX items) — FIX

Read: branch `t3/tk1125-kalman-trend-concepts-v6` @ eab58127b (git show, no checkout), `git diff b55c92e3d eab58127b`: `kb/task/TK-1125/trend-filter/SPEC-v7.md`, `kb/decision/В-344.md`, `src/wickfit/regime.rs` (`GRID_V6`), `regimek.rs` / `regimek_tests.rs`, `regime_run.rs`, `src/bin/alpha-wickfit.rs`, `tools/p42/tk1125/run_trend_filter.sh`, the TK-1125 card. First reading: `tk1125-critic-2026-12-19-trend-filter-spec-v6.md` (d41a432a3, FIX, 9 items).

Owner words: «А проверяли по цене плбс калману или только по цене?» · «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим» · «Минутная свеча запаздывает? У тебя ж тики есть» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит».

**Scope vs owner words:** partly. (a) Exactly 2 Kalman concepts: met. `GRID_V6` has 8 rows, Kalman rows K1 and K2 only, 21 cells each; the test `the_v6_grid_has_87_cells…` asserts 87; K3 / K4 and `Feat::Tk` are removed from the code, not only from the text. (b) Windows 1 / 5 / 15 / 30: met for K1 and K2 (plus 60 / 120 / 240, named as ours). Met for the price block wherever the measure is defined. C1 and C3 at 30 already exist in v5. ER is undefined at W = 1, which is named. (c) «Минутная свеча запаздывает? У тебя ж тики есть»: **not met, and not quoted anywhere in v7 or В-344** (git grep: 0 hits). The spec still reads closed candles. Price features read «completed minutes» (SPEC-v7 l. 64). K features read the state at the minute boundary, up to 60 s before the print (l. 66). The tick reading at the print is deferred as a «follow-up, not built» (l. 66, l. 149). That is FIX N1.

**Speed first:** the cost table checks. Walks: 1 456 / 1.98 = 735 s = 12.3 min. R3 and R3b: 160 / 1.98 = 81 s each. Nulls: 1 392 000 / 15 100 = 92 s, or / 19 085 = 73 s. Sum: 0.5 + 12.3 + 1.3 + 1.3 + 1.5 = 16.9 min, then 18.3 with E4 at 1.4 min, or 20.6 with E4 at 3.7 min (модель from measured rates). The unsourced «3.1 s» is gone. The `k42` build stays «не посчитано», with the right lever: one coin first, then project. Fix N1 adds no tape decode if it rides the same `kstore` pass. The builder already walks every second of every fill day (`y_s`, `c_s`, `σ_s`), so the per-fill instant values come out of that pass. Second lever unchanged: dedupe identical refused sets per part.

## 1. The nine FIX items of the v6 reading

| # | item | status | where (SPEC-v7 line) | kind |
|---|---|---|---|---|
| 1 | quote «2 фильтра по калману», map K1 / K2, extras named | **closed**. K3 / K4 dropped, not kept as ours, which fits «exactly 2» better than my wording did. | l. 5, l. 16 – 18; В-344 «Owner's words» + Summary 3 | text-only |
| 2 | one final-label rule; vol-proxy over distinct choices | **closed** | l. 108 (6a), l. 105 («DISTINCT CHOICES») | text-only |
| 3 | 214 / 181-bar: file named, fallback | **closed**. Path `/data/tk1125/trend-filter/null/<part>/draws-<cell>-r1/-r4.f64`; a missing file means «181-bar not checked» and the cell is never «above». I did not check the srv file count (284 in `A-r3-ph0`); the fallback is mechanical. | l. 89 | text-only |
| 4 | twins of v5 cells | **partly closed**: the rule covers K cells against v5 cells of the SAME W only (l. 105). A price-block cell can be just as much a re-reading. Examples: C4s W 30 against v5 C4 W 60, C2s W 30 against v5 C1 W 30. So can a K cell against a v5 cell of a neighbouring W. See N2. | l. 105, E8 l. 114 | compute-affecting (E8 pairs; cheap) |
| 5 | degenerate thresholds | **closed in the spec**, with the cut-off fixed at 10 % of coins. **The code is not written**: `ties` / `degenerate` have 0 hits in `src/wickfit`. Yet § 9 l. 126 calls it a «v7 addition» in the commit series. See N3. | l. 52, l. 103, l. 105, l. 126 | text-only now; the code must land before the run |
| 6 | EK1 over the gate, EK2 tolerance, EK4 fallback | **closed**. `Core::with_kmin` + `KMin::cut(i)` are wired in the E1 cut Cores (`regime_run.rs` l. 471, l. 494); test `every_k_feature_is_causal_a_cut_store_gives_the_same_bits`. Nit: the EK2 «`sd` to 1e-9 relative» fails on a window sum near 0; use an absolute bound (N6). | l. 116 – 119 | text-only |
| 7 | cost 30.4 → recomputed, source of 3.1 s, kstore lever, dedupe lever | **closed** (arithmetic above) | l. 131 – 145 | text-only |
| 8 | stale read at W ≤ 5: check, or the «stale read» wording | **closed as I wrote it** (the wording option, l. 66, l. 149). **Overtaken by the owner's later words** «Минутная свеча запаздывает? У тебя ж тики есть», which ask for the tick reading itself. Reopened as N1, for the price block too, not only K at W ≤ 5. | l. 64, l. 66, l. 149 | compute-affecting |
| 9 | the timeframe reading is a different measure | **closed** | l. 11 | text-only |

## 2. What is new or still open in v7

**N1 (compute-affecting, blocks registration).** Read every feature from the ticks at the gate instant, not from the last closed candle. This is the owner's «У тебя ж тики есть». Write it in § 3 / § 4 and quote it in the spec and in В-344.
* **Gate instant** `t_g` = the fill's print time minus the order latency of its window (the base's `Prep.lat`, on master since 07adbe874). A cancel has to arrive before the print. Then `s_g = floor((t_g − w0) / 1000)`, and all prints are `< u_{s_g}`. This keeps the filter's own convention, so the fill's print never enters.
* **K1 / K2:** `Yk_W = |ln(c_{s_g} / c_{s_g − 60W})| / (N · √W)` and `Dk_W = |Σ_{s_g−60W < s ≤ s_g} D_s| / (60 W)`. These are per-second values from the same `grid_filter` pass, written per fill by `kstore --from-fills` (21 711 fills: a small file).
* **Price block:** `Y_W` and `ER_W` on the per-second last-print series `y_s`, with W steps of 60 s ending at `s_g`. `S_W` / `Qt_W` take the high and low of the ticks in `(t_g − 60W, t_g)`. `N` = the NATR of the 180 completed bars before the window start; a scale, so its lag is harmless, but state it.
* **Thresholds:** `Q_f(q)` from the minute-boundary values of the fit days stays valid. At a minute boundary the anchored feature equals the instant feature with `s_g` at that boundary, so the fit sample is a sample of instants. State this.
* **Cell count unchanged:** one labelled grid of 87 at the gate instant. The minute-boundary reading becomes a printed check column, like E5, and gets no label. Labelling both would make the bar best-of-174.
* EK1 (b) must then cut the store at `s_g`, not at minute `m`. E9 «1-s delay flips» becomes «latency ± 1 s flips».

**N2 (compute-affecting, cheap).** The «twin of v5 `<cell>`» rule should cover every v6 cell, price and K, against every v5 cell of the same concept family at any W, with Jaccard ≥ 0.8 in the same month. E8 then prints those pairs too. Otherwise a price cell at W 30 that copies a seen v5 cell at W 60 reads as new evidence.

**N3 (text-only).** § 9 l. 126: «v7 addition» → «to be written before the run (not in eab58127b)». § 12 should list it beside `regimechoice`.

**N4 (text-only).** § 7 step 6 and § 10 say «≤ 10 picks, best-of-10 bar». v6 has 8 concepts, so there are 8 picks. Either write best-of-8, or keep 10 and say it is conservative on purpose. Decide it now, before the run.

**N5 (text-only, code comment).** `src/bin/alpha-wickfit.rs` still says «`v6` (120 cells, spec v6)». It should say 87 cells, SPEC-v7.

**N6 (text-only).** EK2 `sd`: use `|Δ sd| ≤ 1e-9 · n` (absolute), not relative.

**Checked, nothing found:**
* Look-ahead: the fit windows end before each month (A fit 15.08 – 13.10, B fit 15.07 – 13.09). `k42` covers 14.07 – 13.11. The boundary state uses prints `< T_i`. Selection is on B, and A is read only for the picks.
* The cost line against the cell count: 87 × 16 + 64 = 1 456 walks, consistent.
* The label rule is fixed before the run: 6a, the 75 % share with `k ≥ 4`, merge to 1e-6, twin 0.8, degenerate 10 %. All are written now.
* The `VC` arm («loses beyond chance») has no split check and no 181-bar. That is acceptable only because a `VC` is never a finding that switches the filter on. Name that in 6a (text-only, optional).

False positive: one open path, N2. 14 price cells at W 30 (C2s 2, C4s 4, C8s 4, C8qs 4) and the K cells at W 15 / 30 can copy a seen v5 cell at a neighbouring W without the twin mark. The bar itself is sound. Best-of-10 over 8 picks errs conservative (N4).
False negative: N1. The read lags 0 – 60 s, against a centre memory of ≈ 20 s. This can hide an effect in the 23 cells at W ≤ 5 (C1s 6, C2s 2, C3s 3, K1 6, K2 6).

## Verdict: FIX

N1 is compute-affecting. It changes § 3 / § 4, the `kstore` output (per-fill instant values) and the gate's feature reader. N2 adds E8 pairs. Both need a **third reading**, which can be short: § 3 / § 4 and the twin rule only. N3 – N6 and the open part of item 5 are text-only, and need no third reading by themselves.
