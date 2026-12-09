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
