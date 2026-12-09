# Live critic — TK-968 q1-path read (amendments 14 / 14a / 14b / 14c / 14c-1), 09.12.2026

Source: `kb/task/TK-968/q1-path.md` @ 1d0457d27 (run 17:25–17:30 UTC, 60 tests pass, first opened by the critic).

## Search mode first — the one lead

**Remaining P&L after + 3 min (label «rem», the price already made is out of it): single book features at L separate it in both years, above the price.** `dZL3_P · share` 0,661 / 0,634, `ZL_P · mean` 0,609 / 0,611, `zu_n · slope` 0,613 / 0,631; the price baseline on the same label 0,604 / 0,595. The search count: 43 features found against a shuffle null of mean 14,1, p95 40 (share of shuffles ≥ 43: 0,045). The LightGBM path model did not use it (A · rem 0,527 / 0,560; 564 features on 96–99 trades). This is a **lead, not a finding**: the named features are the best of 564 × 3, and the count beats chance only just. A next step would be a prereg of 1–3 named features (no model), read on data not used here (forward dates). That is the coordinator's call.

## Verdicts (the prereg rule, with the lines beside)

| window | label | rule says | what the numbers add |
|---|---|---|---|
| 3 min before the signal | stops | «проверка слепа» (A_min at 80 % 0,663 / 0,687) | set N is reversed in BOTH years (0,378 [0,273; 0,490] / 0,274 [0,183; 0,369]): what marks stops in one year marks non-stops in the other. Search: 6 features vs a chance mean of 16. Nothing stable to find |
| 3 min before the signal | small minuses | «проверка слепа» (A_min 0,607 in 2025, 0,592 in 2026) | the path AUC is 0,45–0,50 in both years. The 2026 CI upper bound is 0,518–0,522, which excludes an AUC of 0,60. Search: 0 features vs a chance mean of 0,5. **No sign of an effect the test missed** |
| 3 min after the entry | stops | A · stop passes (0,687 / 0,679), **«no better than the price at + 3 min»** (price 0,716 / 0,715; paired −0,03 / −0,04) and no better than the plain values | the separation is the price already made; the top search features are price features (`dmid3_N`, `dmid1_N`, `bbL_N`) |
| 3 min after the entry | small minuses | «проверка слепа» | path 0,61–0,64, below the price 0,655 / 0,727 in both years; the month-blocked read is the same |
| 3 min after the entry | rem | «проверка слепа» for the model | see the lead above |

No stage 2: nothing passes and beats both comparisons. Format: no flag applies (the A · stop subsets are below the floor).

Reach (14b): + 3 min holds 90–96 % of the stop $ but only 26–28 % of the small-minus $. «After 3 minutes» cannot cut the small-minus line.

## For the card / owner wording

1. «За 3 минуты до сигнала: в динамике стакана нет признака стопа или мелкого минуса. По минусам 2026 исключает даже слабый эффект; по стопам связь меняет знак между годами.»
2. «3 минуты после входа: стопы видны (≈ 0,68), но цена сама видит их лучше (0,72); стакан сверх цены не добавляет.»
3. «Зацепка (не вывод): исход ПОСЛЕ + 3 мин, без уже сделанной цены, — стенка у L (dZL3_P, ZL_P) в обоих годах чуть лучше цены, 0,61–0,66 против 0,60; нужна отдельная проверка на новых датах.»

Cells (В-264): before the signal = true− for losses, blind for stops with no sign of a missed effect; after = true+ for separation, but by construction (the price); the lead = a possible false− of the model, to be named first in search mode.
