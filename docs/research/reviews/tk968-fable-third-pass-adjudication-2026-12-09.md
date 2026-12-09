# Live critic — adjudication of the Fable third pass on TK-968 (FIX 13–24), 09.12.2026

Source: `docs/research/reviews/tk968-fable-rereview-2026-12-09.md` «Third pass», branch bb/tk-968-fable-v1-thr_hvffkm7szg @ 27bb5bc8d. I checked these in the executor tree @ 8a8171f6f: `cells.py` 135–175, `q3b.py` 185–215, `q1.py` 170–235, `d9chain.sh`, `keys.tsv` (`xe`: «нет строки — нет сделки»). Nothing is read yet, so every ruling applies before a read.

| FIX | ruling | blocks |
|---|---|---|
| 13 T1 eat entry | ACCEPT (a, b, c, d) + an engine confirmation before any «работает» | cells, read |
| 14 T2 stop-be | ACCEPT as a data gate (below) | eng3 grid, stop-be nulls |
| 15 T3 add-on | ACCEPT | null jobs, wording |
| 16 T4 wu_min | ACCEPT — no conflict with 968-B | q1 rerun, cells |
| 17 T5 warm replay | ACCEPT all, before `report.md` is read | snapwarm read |
| 18–21 T6 a–d | done by the executor (14:04 UTC) — recorded | — |
| 22 T7 | ACCEPT, print only | — |
| 23 T8 | ACCEPT, descriptive | — |
| 24 speed | executor's choice, bit-equal changes only | — |

**13 (T1).** Confirmed in the code. For the `xe` cells the affected Δ = Σ_fired (cell trade − base) − Σ_unfired base. At 5–20 % of base trades fired, this is mainly a skip of the other trades. The pick chance (`q3b.excess`, grid branch) covers the fired rows only, so the pick follows exposure: the densest cell wins on an earning year, the sparsest on a losing one.
Required:
- (a) the family split: fired = cell − base; unfired = −base, as stops / small / wins n · $.
- (b) the verdict line = the combined line «вход по сработке на сработавших + база K1 на остальных», post-hoc from the existing batch outputs. Δ = Σ_fired (cell trade − base); the null is built the same way from the existing null variants; the pick chance stays Σ_fired of the grid per-trade Δ, which is consistent with this line. The present whole-line read is printed beside it, labelled «фильтр + вход».
- (c) rates 30 / 50 % added, with the trial count stated.
- (d) as in (b).
- Knock-ons: the combined line ignores slot interactions; print the count of fired setups whose base trade shares a slot window with another trade. A combined line that reads «работает» is confirmed with an engine mode «`xe`: нет строки — базовая сделка» before it is reported. Until then it reads «кандидат, без движка».

**14 (T2).** Run the 12 stop-be model cells, `vxba301…312` and the twins: they are cheap and they give the mechanism counts on the D9 fires. The grid 401–490 and both stop-be null passes run only if some cell has ≥ 20 effective setups in BOTH years. Otherwise the family reads «мало сделок», with this line per cell and year: armed / beyond lots, the median adverse bps at the fire. Exit at entry on RETURN: report Fable's post-hoc counts, labelled post-hoc. The tighter stop after a W fire is a search-mode candidate: post-hoc table from the frames first, labelled «post-hoc, не движок». It goes to the engine (with its own amendment) only if the table is positive in both years.

**15 (T3).** A null job is skipped when its picked cell has < 20 effective / affected setups in either year; the verdict then reads «мало сделок». The trials are the number of distinct row sets (print «12 cells, N distinct row sets»). The wording is «в прибыли на + 60 с» (a price rule), which matches my PS-1291 note «= in profit only».

**16 (T4).** Confirmed in the code (`q1.py` 186–195, scores to cells at `mom == sig`, N / A). 968-B made `wu_min` a CONTROL feature, there to measure how much the model reads the format (gain %); it was never meant as an input of decision scores. A live book is snapshot-anchored and has no such feature. Decision scores (skip / boost, anything given to `cells.py`) come from the fit WITHOUT `wu_min`. The fit with it is printed beside: AUC both, wu gain %. If the AUC falls without wu (CI of the difference excluding 0), the set reads «не ясно: данные». q1 reruns (fits ≈ 1 s) and the chain holds before cells.

**17 (T5)** — added to the 5(a)–(c) rule of PS-1289 before `report.md` is read:
- θ check in the blow-up direction: refit on 2026 with the 366 windows swapped to their warm replay, score 2025, and compare the fired share with the stored-2026 fit. The 2025 → 2026 check stays beside it.
- The warm side's own `wu_min` is a confound; use the no-wu model (T4).
- Spearman per feature and moment, with this rule:

  | Spearman | ratio | consequence |
  |---|---|---|
  | ρ < 0,8 | any | the family reads «не ясно: данные» in both years |
  | ρ ≥ 0,8 | outside 0,8…1,25 | only the cross-format reads fall |

- 5(c) applies only where the stored AUC CI excludes 0,5.
- 5(a) decides on the larger of the miss share and the phantom-wall share (walls only in the warm book).
- 5(b): a set holding a format-dependent family is re-read without it.
- Note in the report: the replay warms for 90 min, and 40 % of the 2025 windows warmed longer, so the 2025 miss share is an upper bound.

**18–21 (T6).** Done: `cp --remove-destination`, `LAST` per directory, the md5 skip mark (xe.csv + cells.txt + binary), and `full2/.critic-ok` removed. Card note: `full/f` of the 116 D9 setups is NOT pre-D9 any more (hard link overwritten); no per-setup «before vs after D9» comparison is possible from `full/`. Still open (nit): the `lib968` frames cache key (`f/` + `info.jsonl` md5), an atomic `np.savez` (tmp + rename), and a status check on `evaa`. `full2/.critic-ok` is set by the critic after `rows.log` and the gates are shown.

**22 (T7).** Print `share` (base trades) vs `share_all` per cell and year. The band is already on the base-trade share; if share > 1,5 × share_all, state it beside the cell.

**23 (T8).** Print the adverse bps at the park fire (median, per cell and year) and a comparator matched on it (θ = that median). Descriptive.

**24.** Only bit-equal speedups now. No `deterministic` / `force_row_wise` pin mid-run, because it changes numbers. The frame-level 6 vs 4 eqgate stays optional (my LightGBM ruling).

## Part 2 (FIX 25–33 + speed), Fable @ 730394ee8 — adjudication

Checked in the executor tree:
- `q2b.py` 34–52 (`at_count` tie-break by the earliest fire), 75–82 (the causal set keeps post-eat frames), 110–126 (the causal scores are stored as `np.float32`; θ for SR uses `b` = the FULL model on `ho`, which is inside its own training rows);
- `affected.py` 193–220 (`stratified_draw` redraws the delay up to 50 times until the trade is open) and 278–292 (`few` = affected n).

| FIX | ruling | blocks |
|---|---|---|
| 25 U1 saturation | ACCEPT (a, b, c); (d) beside, labelled | q2b, the eat-cell read |
| 26 U2 RW columns | ACCEPT — drop them (redefinition only with an amendment) | — |
| 27 U3 post-eat frames | ACCEPT | eat cells |
| 28 U4 null delays | ACCEPT — slot-wise draw in q3b AND q3c | every null batch |
| 29 U5 «мало сделок» | ACCEPT — effective n < 20 in either year | q3c read |
| 30 U6 R1 ratio | ACCEPT | q3c read |
| 31 U7 θ for SR in-sample | ACCEPT | q2 / q2b |
| 32 U8 table G | ACCEPT | snapwarm read |
| 33 U9 C2 / cuts / tape | ACCEPT | snapwarm read |
| speed 1–3 | ACCEPT, if bit-equal | — |

**25.** Float32 storage plus a 2025 → 2026 shift puts the score at exactly 1,0 for most 2026 setups. θ, the pools and `at_count` then degenerate, and the time tie-break turns «park @ N» into «the first 90 setups of January».
- (a) θ, the pools and `at_count` use the raw margin (`predict(raw_score=True)`) in float64.
- (b) Print the setups tied at θ. Ties > 10 % of n → the cell reads «не читается: насыщение»; no time tie-break.
- (c) The cause table comes BEFORE any 2026 eat read (owner rule: causes before a verdict): the leaves that carry the margin (value, split feature, threshold, share of 2025 vs 2026 frames beyond). If the cause is one feature out of the training range, name it in the report.
- (d) A beside-run without `is_unbalance` for the 4 main sets, labelled, never a pick.

**27.** Print per causal cell and year the share of first fires at τ ≥ t_eat10 or τ ≥ t_thru. Above 20 % → the fire frames and the θ pool go back to the live-state set (`rows`, τ ≥ signal), with no refit. Drop the «look-ahead» label.

**28.** Confirmed in the code. Every null draw (q3b skip / exit / cut, q3c both passes, side cells) becomes slot-wise:
- each effective row of the cell is one slot (month, delay);
- a trade of that month is drawn among the trades open at THAT delay, without replacement;
- a slot with no such trade is short.
`rows.log` prints the cell vs null delays p10 / p50 / p90 per job, with the gate |Δ p50| ≤ 10 %. This is in addition to the two-pass rule of PS-1293: pass 1 = slot-wise candidates, pass 2 = the selected rows.

**29–30.** «мало сделок» = effective n < 20 in either year; affected n is printed beside. For stop-be / add-on the R1 ratio is dropped. In its place, print the fate of the base stops and wins of the effective setups (be / stop / win, n · $), stops and wins on separate lines.

**31.** `lib968.fit` returns the inner model too. θ matched to SR is taken from inner-model scores on the held-out 25 %.

**32–33.** Table G decides on the unselected «all features» line; the top 8 are printed as descriptive. C2 gets the upper line «stored walls with no warm frame counted as missed», and 5(a) reads the larger of all lines. `assert Fw.cuts == Fs.cuts` in `Pair`. Print the tape-family gate line (max share |Δ| > 20 % = 0).

**Speed.**
- (1) `Boot.ci` with the setup-pair matrix: before use, ALL 2 000 draws must be bit-equal to the old code on one frame-level CI, not just the first 10.
- (2) `single()` rank-once: bit-equal check on one cell.
- (3) q2 stores the raw scores + θ, and q2b reads them: the same 72 fits, saved once.

Order for the next executor session:
1. one amendment text (PS) covering 25, 27–31 for the chain and 32–33 for snapwarm, sent to me before q2b / cells run;
2. `.go-cells` only after my PASS;
3. `full2/.critic-ok` only after `rows.log` with the delay gate.
