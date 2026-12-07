## TK-954 prereg — the pressure-robot park (every detector as causal per-frame features, both book sides) in LightGBM, and its money through the engine: skip / cut lot 2 / exit / entry and lot-2 timing at the park's eat fire

Written 07.12.2026 before the models (`tools/p42/tk954/models.py`) and before any engine count of the cells below. Follows TK-950 (eat model, PS-1225…1227) and TK-951 (PS-1228, engine keys `xe` / `xx`).

**Owner (verbatim).** «добавь в лайт на проверку весь парк существующих роботов оказывающих давление. будем развивать и текущее направление и вот новых роботов»; «все проверяем критиком по 2 осям как у нас и записано: ложно положительно / ложно отрицательно / истинно положительно / истинно отрицательно».

**Questions.** (a) Do the park features (129: walls, depth, queue, flow, blink, iceberg, layering, stuffing, spoof, tape, absorb, combo, liq — `park-features.tsv` gives the source task of each) raise the TK-950 eat prediction? (b) Do they predict the base trade's outcome (stop / small minus / win) at the base entry and at the touch, and a coming stop after the entry? (c) Does acting on these predictions through the engine beat the tradeable base K5N (all setups, same months) and a random null, in both years?

**Models (fixed, no tuning).** LightGBM, TK-950 params (`model3.PARAMS`, 100 trees). Walk-forward only: a test month is predicted by a model trained on earlier data only (eat: windows of days < month start − 1 day; trade / stop: earlier months). Thresholds θ_q from an inner time-ordered 75 / 25 hold-out of the training data. Months without enough training data (eat < 20 eaten windows; trade < 60 trades or < 5 positives; stop < 200 stop frames) have no model → no rows → these setups trade as base.

**(a) Eat lift rule.** Feature sets `tk950` (28) vs `park` (28 + park) vs `parkonly`; labels a·w2, a·pt2. The park **lifts** the eat prediction if for a label in BOTH years: precision of the q 2 % fires (eat within the label lead after the fire) of `park` > `tk950` AND AUC on the test frames of `park` > `tk950`. Importance by family: gain share + permutation Δ AUC (descriptive, no verdict).

**Engine.** Keys `xe` / `xx` (TK-951) + new `xk` (a setup with a row: no order, no slot — the slot is free for other setups), `x2c` (lot-2 order cancelled when row moment + lat ≤ the lot-2 fill; a lot 2 already filled stays), `x2f` (lot 2 at market at row moment + lat while lot 1 is open; fill as `xe`). Off → byte-equal (gate: c5n `short-trades.csv` equal to `/data/tk951/y25|y26/<w>/c5n` in every window, else the batch is void). File `P42_XE` from `tools/p42/tk954/export.py`. One batch, windows y07…y12 (2025) and m01…n1 + fwd (2026), lat 4 ms main; eat cells 341…344 also at 0 / 200 ms (beside, never decide).

**Cells.**
- skip (`xk`) 301…306: trade model at the base entry, label stop / loss × top q 5 / 10 / 20 % (θ of the month's model), t = b_entry − 4 ms.
- cut lot 2 (`x2c`) 311…316: trade model at the touch (stop / loss × q); 317…322: at the base entry; 334…336: stop-coming model first fire q 2 / 5 / 10 %.
- exit all (`xx`) 331…333: stop-coming model first fire q 2 / 5 / 10 %.
- eat entry (`xe`, whole stake, K1) 341, 342: park eat model fire (a·w2, a·pt2, q 2 %).
- eat lot 2 (`x2f`) 343, 344: park eat model fire; 345, 346: the same model on TK-950 features (the park's increment; comparator, not a trial).
- 350: cut lot 2 in every setup (lot-1-only world for the cut null).
- nulls: 401…420 `x2f` and 421…440 `xe` at b_entry + d_k (d_k = 20 quantiles 2,5…97,5 % of the park fires' waits); 441…460 `xx` and 461…480 `x2c` at b_entry + e_k (20 quantiles of the stop-model q 5 % fire delays). A delay never looks at the setup's future.

**Money and metrics.** net × 5 (500 $ margin, lev 5), simple P&L, all taker, ALL trades of a variant (a skip frees a slot: new trades count). Per year AND month: stops n · $, small minuses n · $, wins n · $ (separate lines), Σ $, new highs n, longest gap without a new high, max drawdown $ and % of 500 $. Base = c5n, all setups, same months.

**Nulls.** Timing families (exit, eat entry, eat lot 2): N1 same setups — each setup of the look takes its trade in a random delay cell k of the family (no trade = 0 $), 200 draws → percentile of the look's Σ. Skip: N2 — the same number n of random setups of the year skipped (their c5n trades removed), 200 draws. Cut lot 2: N2 — n random setups take their cell-350 trades instead of c5n, 200 draws.

**Verdict rules (written now).** Per family (skip, cut lot 2, exit, eat entry, eat lot 2): rank the family's cells by Σ on 2025 (model months) → the top cell is checked on 2026: **passes** if Σ > base (same months) AND ≥ p95 of the family's null. Then back: rank on 2026 → check on 2025. Both directions pass → **работает** (true+ candidate, for the critic); one direction → **не ясно**; none → **не работает** + the not-checked list. A cell that cuts both cost lines (stops $ and small minuses $) in both years with Σ ≥ base − 5 % of |base| is reported as a cost cutter (В-263). Every verdict is given in 4 cells (true+ / false+ / true− / false−) with its checks (В-264).

**Trial counter.** TK-951 289 + 2 eat-lift looks + 30 engine cells (301…346) = 321.

**Amendment to PS-1230 (07.12.2026, before any model or engine count; the models run was stopped after loading, no output written).** Coordinator steer after the TK-953 critic: the TK-950 frames come from two ±60 s windows; after signal + 59,5 s frames exist only in setups whose price later reached L, and all base stops (50 of 571) are no-touch setups — a model or rule firing after signal + 59,5 s avoids stops by construction.

Rule: (1) the eat-model test / fire frames and the random-frame baseline, and all stop-coming frames (training and test), are limited to τ ≤ signal + 59,5 s (`CAUSAL` in `models.py`). Eat-model training keeps all past frames (past months only; no future information). The trade model at the base entry is unchanged (the entry frame lies inside the common window). The trade model at the touch stays: it acts only where lot 2 fills (= the touch), and its rows sit at the touch fill − 4 ms. (2) Every result is reported on this causal set; anything computed on later frames is labelled look-ahead. (3) The continuous-data alternative (CHFT base entry → exit for all setups) is not done: 295 of 571 setups are open after 60 s (55 no-touch, 21,2 h of book) and it needs window extraction + TK-950 frames + park — listed as not checked.

Registered as PS-1231.
