# TK-968 Q3 re-read by В-267 — affected setups vs a month-stratified same-count null (amendment 3 PS-1275 + amendment 4)

Pick: per family the model cell with the largest affected Δ on year A, read on year B. Null: 400 draws, month-stratified (entry families: month × base state traded / no-fill / held), through the engine (boost post-hoc). Base: c5n; whole stake at the fire — the K1 run k5n1 (amendment 4). Money = net × 5. «removed» = base trades of the affected setups, «added» = the action's trades there.

Identity check (affected Δ vs the full-line Δ from the raw csv rows): `vxk6` 2026 −252 / −252 · `vxk12` 2025 −61 / −61 · `vxx27` 2026 −63 / −63 · `vxx31` 2025 −293 / −293 · `vx2c42` 2026 −41 / −41 · `vx2c31` 2025 −30 / −30 · `boost5` 2026 +84 / +84 · `boost5` 2025 +102 / +102

Null completeness (draws · short draws): skip 2026 400 · 0 · skip 2025 400 · 0 · exit 2026 400 · 1 · exit 2025 400 · 0 · cut 2026 400 · 0 · cut 2025 400 · 0 · boost 2026 400 · 0 · boost 2025 400 · 0

Causal eat cells (amendment 7 + Fable 968-C + amendment 12 T7; cell|year: rate r · base trades fired / base trades = share (band [r / 2, 2 r]) · setups fired / setups = share_all (trades have frames up to the exit, non-trades up to signal + 3 min; share > 1,5 × share_all is stated) · rows t < signal · rows t + 4 ms < base entry · read · θ p10 / p50 / p90): 

## Picks, the pick's affected Δ in both directions (critic R5) and the non-traded share (critic note on amendment 12)

Per family and pick year: the picked cell, its pick-year score (raw Δ · same-count chance · excess), the fired rows of the ENTRY family (acting rows plus the rows on non-traded setups, whose chance is 0) with the non-traded share (other families: —), and the affected Δ of the SAME cell in the read year with the Δ per class (action − base; > 0 = the loss of the class shrank). R5: Δ ≤ 0 in the read year and the stops $ and the small-minus $ not both cut → the family is «не работает», no null job («нулевая не считалась: Δ ≤ 0»; families in the rule: skip, boost, entry, lot2; exit / cut keep their null).

| family | pick year → read year | cell | cells | pick-year raw Δ · chance · excess | fired rows · non-traded · share | read-year affected n · Δ $ | stops Δ · small Δ · wins Δ | R5 |
|---|---|---|---|---|---|---|---|---|
| skip | 2025 → 2026 | `vxk6` skip · P(stop) at the signal · set A · top 20 % | 12 | +235 · −60 · +295 | — | 118 · −252 | +33 · +51 · −336 | ok |
| skip | 2026 → 2025 | `vxk12` skip · P(loss) at the signal · set A · top 20 % | 12 | −84 · −188 · +104 | — | 117 · −61 | +128 · +37 · −226 | ok |
| exit | 2025 → 2026 | `vxx27` stop coming · W ∪ W+ · set N · q 2 % | 12 | −35 · −46 · +11 | — | 19 · −63 | +302 · −296 · −69 | Δ ≤ 0, not both cut |
| exit | 2026 → 2025 | `vxx31` stop coming · W ∪ W+ · set A · q 5 % | 12 | −43 · −61 · +18 | — | 37 · −293 | +348 · −478 · −164 | Δ ≤ 0, not both cut |
| cut | 2025 → 2026 | `vx2c42` small coming · W · set N · q 5 % | 24 | +12 · −6 · +18 | — | 8 · −41 | +0 · +3 · −44 | Δ ≤ 0, not both cut |
| cut | 2026 → 2025 | `vx2c31` stop coming · W ∪ W+ · set A · q 5 % | 24 | +11 · −5 · +16 | — | 12 · −30 | +0 · +12 · −42 | Δ ≤ 0, not both cut |
| boost | 2025 → 2026 | `boost5` boost ×1,5 · score ≤ causal 10 % quantile of the year's past P(stop) · set A | 12 | +102 · +7 · +96 | — | 28 · +84 | −17 · −11 · +112 | ok |
| boost | 2026 → 2025 | `boost5` boost ×1,5 · score ≤ causal 10 % quantile of the year's past P(stop) · set A | 12 | +84 · +43 · +42 | — | 22 · +102 | −16 · −20 · +138 | ok |

## Null delays (critic ruling FIX 28: slot-wise draw; gate |Δ p50| ≤ 10 % of the cell's p50) and the power line (critic R5)

Delays after the signal, seconds, p10 / p50 / p90: the cell's acting rows vs the pooled rows of the 400 null draws (each slot of the cell draws a setup open at its own delay, so the two agree except for slots that found no setup — short draws). Power line: the null's p95 − p50 in $ and in net stops against the reachable gain of the cell (loss-cutting families: Σ of the losses of the touched base trades and their base stops; the others: Σ |$| of the touched base trades); spread > reachable → «проверка слепа».

| job | delays cell p10 / p50 / p90 | delays null p10 / p50 / p90 | p50 gate | p90 cell vs null (beside, not the gate) | read year | null p95 − p50 $ | reachable $ | null p95 − p50 net stops | reachable stops | power |
|---|---|---|---|---|---|---|---|---|---|---|
| skip · 2025 → 2026 | -0.0/-0.0/-0.0 | -0.0/-0.0/-0.0 | PASS | -0.0 vs -0.0 s (-0 %) | 2026 | +163 | +209 | 3 | 4 | ok ($) |
| skip · 2026 → 2025 | -0.0/-0.0/-0.0 | -0.0/-0.0/-0.0 | PASS | -0.0 vs -0.0 s (-0 %) | 2025 | +203 | +305 | 4 | 7 | ok ($) |
| exit · 2025 → 2026 | 67.8/291.0/1013.6 | 63.0/291.0/1314.2 | PASS | 1013.6 vs 1314.2 s (+30 %) | 2026 | +104 | +313 | 2 | 8 | ok ($) |
| exit · 2026 → 2025 | 2.4/118.8/837.8 | 2.2/118.8/856.2 | PASS | 837.8 vs 856.2 s (+2 %) | 2025 | +153 | +373 | 3 | 11 | ok ($) |
| cut · 2025 → 2026 | 0.2/0.2/1.6 | 0.2/0.2/3.0 | PASS | 1.6 vs 3.0 s (+87 %) | 2026 | +24 | +43 | 0 | 1 | ok ($) |
| cut · 2026 → 2025 | 2.4/118.8/837.8 | 2.2/118.8/856.2 | PASS | 837.8 vs 856.2 s (+2 %) | 2025 | +53 | +373 | 0 | 11 | ok ($) |
| boost · 2025 → 2026 | — | — | — | — | 2026 | +64 | +279 | 0 | 1 | ok ($) |
| boost · 2026 → 2025 | — | — | — | — | 2025 | +71 | +349 | 0 | 1 | ok ($) |

## Acting rows vs affected setups (critic check 09.12; unexplained > 10 % of acting → the family's read stops)

| family · test year | acting rows on base trades | affected base trades | both | new setups (no base trade) | explained by the engine rules | unexplained · share |
|---|---|---|---|---|---|---|
| skip · 2026 | 87 | 87 | 87 | 31 | — | 0 · 0 % |
| skip · 2025 | 80 | 80 | 80 | 37 | — | 0 · 0 % |
| exit · 2026 | 19 | 19 | 19 | 0 | — | 0 · 0 % |
| exit · 2025 | 37 | 37 | 37 | 0 | — | 0 · 0 % |
| cut · 2026 | 18 | 8 | 8 | 0 | cut: lot 2 not filled / filled before the cancel 10 | 0 · 0 % |
| cut · 2025 | 37 | 12 | 12 | 0 | cut: lot 2 not filled / filled before the cancel 25 | 0 · 0 % |

## Verdicts

Wording (critic on Fable fable-all, 09.12): until the warm-vs-snapshot replay (968-A) every «at the signal» verdict (skip, boost) reads «не ясно: данные»; until the power line (R2) every «не работает» of skip / exit / cut reads «не работает по деньгам; стопы — не проверено». Raw В-267 verdict in brackets. Eat entry (amendment 12 T1): the verdict line is the COMBINED line (post-hoc: the cell's trade on the fired setups + the K1 base trade on the rest; no engine mode «xe: no row = base trade» yet) — a «работает» reads «работает → needs engine mode before report», a «кандидат» reads «кандидат, без движка»; the whole-line read follows labelled «фильтр + вход». Lot 2 is the whole-line read as before.

| family | verdict | pick → test | affected n | affected Δ $ [CI 95 %] · Δ > 0 | null p50 / p95 | stops removed / added n · $ | small removed / added n · $ | wins removed / added n · $ | months Δ ≥ 0 (of ≥ 3-setup months) | − best month / − best coin | guards перехай · stops row |
|---|---|---|---|---|---|---|---|---|---|---|---|
| skip | не ясно: данные [не работает] | `vxk12` skip · P(loss) at the signal · set A · top 20 %: 2026 → 2025 | 117 | −61 [−233; +66] · NO | +23 / +226 | 7 · −225 / 3 · −97 | 31 · −79 / 16 · −42 | 42 · +454 / 18 · +228 | 2 of 5 | −70 / −93 | 43 vs 43 · 2 vs 2 |
| skip |  | `vxk6` skip · P(stop) at the signal · set A · top 20 %: 2025 → 2026 | 118 | −252 [−447; −70] · NO | −76 / +86 | 4 · −130 / 3 · −97 | 34 · −79 / 14 · −28 | 49 · +471 / 14 · +135 | 3 of 11 | −286 / −286 | 55 vs 39 · 2 vs 2 |
| exit | мало сделок | `vxx31` stop coming · W ∪ W+ · set A · q 5 %: 2026 → 2025 | 37 | −293 [−521; −110] · NO | −120 / +34 | 11 · −348 / 0 · +0 | 10 · −25 / 37 · −503 | 16 · +164 / 0 · +0 | 0 of 5 | −293 / −322 | 55 vs 43 · 2 vs 2 |
| exit |  | `vxx27` stop coming · W ∪ W+ · set N · q 2 %: 2025 → 2026 | 19 | −63 [−251; +132] · NO | −69 / +34 | 8 · −302 / 0 · +0 | 5 · −11 / 19 · −307 | 6 · +69 / 0 · +0 | 1 of 2 | −143 / −121 | 35 vs 39 · 1 vs 2 |
| cut | мало сделок | `vx2c31` stop coming · W ∪ W+ · set A · q 5 %: 2026 → 2025 | 12 | −30 [−90; +20] · NO | −20 / +33 | 0 · +0 / 0 · +0 | 5 · −14 / 3 · −2 | 7 · +112 / 9 · +70 | 0 of 2 | −33 / −34 | 43 vs 43 · 2 vs 2 |
| cut |  | `vx2c42` small coming · W · set N · q 5 %: 2025 → 2026 | 8 | −41 [−97; −1] · NO | −13 / +11 | 0 · +0 / 0 · +0 | 2 · −8 / 2 · −6 | 6 · +101 / 6 · +57 | 0 of 0 | −44 / −44 | 51 vs 39 · 2 vs 2 |
| boost | не ясно: данные [кандидат] | `boost5` boost ×1,5 · score ≤ causal 10 % quantile of the year's past P(stop) · set A: 2026 → 2025 | 22 | +102 [+3; +233] · yes | +3 / +74 | 1 · −33 / 1 · −49 | 9 · −40 / 9 · −60 | 12 · +277 / 12 · +415 | 2 of 2 | +49 / +57 | 43 vs 43 · 2 vs 2 |
| boost |  | `boost5` boost ×1,5 · score ≤ causal 10 % quantile of the year's past P(stop) · set A: 2025 → 2026 | 28 | +84 [+15; +172] · yes | +38 / +102 | 1 · −33 / 1 · −50 | 8 · −22 / 8 · −32 | 19 · +224 / 19 · +335 | 4 of 5 | +43 / +53 | 51 vs 39 · 2 vs 2 |
| entry | — | not in this engine root (R2 batches: A = eng2, B = eng2b) | | | | | | | | | |
| lot2 | — | not in this engine root (R2 batches: A = eng2, B = eng2b) | | | | | | | | | |

Trials (cells in each family's pick · distinct row sets): skip 12 cells, 12 distinct row sets · exit 12 cells, 12 distinct row sets · cut 24 cells, 24 distinct row sets · boost 12 cells, 12 distinct row sets · entry 0 cells, 0 distinct row sets · lot2 0 cells, 0 distinct row sets. Causal eat cells made 0, in the band in both years 0 (best of N is flagged, not a finding).


## Stops (critic R1) and window format (Fable 968-B) of the picked cells

| family · test year | stops removed − added n | null p50 / p95 | stops-cut % ÷ trades-cut % | base stops | affected n · Δ $ exact | affected n · Δ $ warm |
|---|---|---|---|---|---|---|
| skip · 2026 | 1 | 3 / 6 | 0,30 | 20 | 34 · −40 | 84 · −212 |
| skip · 2025 | 4 | 6 / 10 | 0,80 | 28 | 0 | 117 · −61 |
| exit · 2026 | 8 | 5 / 7 | — | 20 | 7 · +31 | 12 · −94 |
| exit · 2025 | 11 | 8 / 11 | — | 28 | 0 | 37 · −293 |
| cut · 2026 | 0 | 0 / 0 | — | 20 | 5 · −8 | 3 · −33 |
| cut · 2025 | 0 | 0 / 0 | — | 28 | 0 | 12 · −30 |
| boost · 2026 | 0 | 0 / 0 | — | 20 | 9 · +48 | 19 · +37 |
| boost · 2025 | 0 | 0 / 0 | — | 28 | 0 | 22 · +102 |

## Months (affected n · Δ $ of the picked cells)

| family · test year | 2025-08 | 2025-09 | 2025-10 | 2025-11 | 2025-12 | 2026-01 | 2026-02 | 2026-03 | 2026-04 | 2026-05 | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 | 2026-12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| skip · 2026 |  |  |  |  |  | 8 · +7 | 12 · −20 | 10 · +34 | 9 · −23 | 13 · −78 | 22 · −49 | 5 · −3 | 9 · −24 | 8 · −58 | 14 · +9 | 8 · −48 |  |
| skip · 2025 | 9 · +10 | 20 · −26 | 37 · −19 | 31 · +9 | 20 · −35 |  |  |  |  |  |  |  |  |  |  |  |  |
| exit · 2026 |  |  |  |  |  | 6 · −32 |  | 1 · −13 |  | 2 · −23 | 3 · +80 |  | 2 · −42 |  | 1 · −15 | 2 · −15 | 2 · −2 |
| exit · 2025 | 6 · −23 | 5 · −50 | 13 · −102 | 6 · −39 | 7 · −78 |  |  |  |  |  |  |  |  |  |  |  |  |
| cut · 2026 |  |  |  |  |  |  |  |  |  | 1 · +0 | 1 · −11 | 2 · +3 | 1 · −6 | 2 · −25 | 1 · −2 |  |  |
| cut · 2025 | 1 · −3 | 2 · +3 | 5 · −1 | 1 · +3 | 3 · −33 |  |  |  |  |  |  |  |  |  |  |  |  |
| boost · 2026 |  |  |  |  |  |  | 4 · +15 |  | 1 · −1 | 1 · +17 | 4 · −6 | 2 · +2 | 8 · +41 | 3 · +8 | 4 · +2 | 1 · +7 |  |
| boost · 2025 |  | 1 · −2 | 10 · +51 | 9 · +53 | 2 · −0 |  |  |  |  |  |  |  |  |  |  |  |  |

## Months by class (affected setups of the picked cells; stops, small-minus and wins on separate lines per month)

Class as in `affected.split`: removed = the base trades of the affected setups by their BASE class (stop = engine stop exit; small-minus = non-stop ≤ 0 $; wins > 0 $), added = the action's trades there by the ACTION class; n · $ each; Δ $ = added $ − removed $ of that class (a class Δ > 0 on stops / small-minus = the loss of the class shrank). Entry: the combined line. «all months» = the family · test year in total (equals the verdict table's removed / added).

| family · test year | month | class | removed n · $ | added n · $ | Δ $ |
|---|---|---|---|---|---|
| skip · 2026 | 2026-01 | stops | 0 · +0 | 0 · +0 | +0 |
| skip · 2026 | 2026-01 | small-minus | 4 · −7 | 0 · +0 | +7 |
| skip · 2026 | 2026-01 | wins | 2 · +19 | 2 · +19 | +0 |
| skip · 2026 | 2026-02 | stops | 0 · +0 | 1 · −31 | −31 |
| skip · 2026 | 2026-02 | small-minus | 3 · −8 | 1 · −2 | +6 |
| skip · 2026 | 2026-02 | wins | 5 · +31 | 2 · +36 | +5 |
| skip · 2026 | 2026-03 | stops | 1 · −32 | 0 · +0 | +32 |
| skip · 2026 | 2026-03 | small-minus | 3 · −5 | 0 · +0 | +5 |
| skip · 2026 | 2026-03 | wins | 4 · +19 | 2 · +16 | −3 |
| skip · 2026 | 2026-04 | stops | 0 · +0 | 0 · +0 | +0 |
| skip · 2026 | 2026-04 | small-minus | 1 · −4 | 1 · −4 | +0 |
| skip · 2026 | 2026-04 | wins | 6 · +34 | 1 · +12 | −23 |
| skip · 2026 | 2026-05 | stops | 0 · +0 | 0 · +0 | +0 |
| skip · 2026 | 2026-05 | small-minus | 2 · −3 | 2 · −6 | −3 |
| skip · 2026 | 2026-05 | wins | 8 · +81 | 1 · +6 | −75 |
| skip · 2026 | 2026-06 | stops | 2 · −65 | 1 · −33 | +31 |
| skip · 2026 | 2026-06 | small-minus | 7 · −18 | 4 · −9 | +9 |
| skip · 2026 | 2026-06 | wins | 7 · +93 | 1 · +3 | −89 |
| skip · 2026 | 2026-07 | stops | 0 · +0 | 0 · +0 | +0 |
| skip · 2026 | 2026-07 | small-minus | 1 · −4 | 0 · +0 | +4 |
| skip · 2026 | 2026-07 | wins | 3 · +11 | 1 · +3 | −7 |
| skip · 2026 | 2026-08 | stops | 0 · +0 | 0 · +0 | +0 |
| skip · 2026 | 2026-08 | small-minus | 3 · −1 | 1 · −0 | +1 |
| skip · 2026 | 2026-08 | wins | 4 · +54 | 1 · +29 | −25 |
| skip · 2026 | 2026-09 | stops | 0 · +0 | 0 · +0 | +0 |
| skip · 2026 | 2026-09 | small-minus | 1 · −3 | 1 · −2 | +1 |
| skip · 2026 | 2026-09 | wins | 4 · +62 | 2 · +4 | −59 |
| skip · 2026 | 2026-10 | stops | 1 · −33 | 1 · −33 | +0 |
| skip · 2026 | 2026-10 | small-minus | 7 · −24 | 2 · −2 | +22 |
| skip · 2026 | 2026-10 | wins | 3 · +13 | 0 · +0 | −13 |
| skip · 2026 | 2026-11 | stops | 0 · +0 | 0 · +0 | +0 |
| skip · 2026 | 2026-11 | small-minus | 2 · −3 | 2 · −3 | +0 |
| skip · 2026 | 2026-11 | wins | 3 · +55 | 1 · +7 | −48 |
| skip · 2026 | all months | stops | 4 · −130 | 3 · −97 | +33 |
| skip · 2026 | all months | small-minus | 34 · −79 | 14 · −28 | +51 |
| skip · 2026 | all months | wins | 49 · +471 | 14 · +135 | −336 |
| skip · 2025 | 2025-08 | stops | 1 · −32 | 1 · −31 | +0 |
| skip · 2025 | 2025-08 | small-minus | 4 · −11 | 1 · −2 | +9 |
| skip · 2025 | 2025-08 | wins | 1 · +0 | 1 · +0 | −0 |
| skip · 2025 | 2025-09 | stops | 1 · −33 | 1 · −33 | −0 |
| skip · 2025 | 2025-09 | small-minus | 6 · −15 | 2 · −7 | +8 |
| skip · 2025 | 2025-09 | wins | 6 · +88 | 4 · +54 | −34 |
| skip · 2025 | 2025-10 | stops | 2 · −65 | 1 · −33 | +32 |
| skip · 2025 | 2025-10 | small-minus | 9 · −29 | 8 · −23 | +6 |
| skip · 2025 | 2025-10 | wins | 14 · +102 | 3 · +45 | −56 |
| skip · 2025 | 2025-11 | stops | 3 · −96 | 0 · +0 | +96 |
| skip · 2025 | 2025-11 | small-minus | 6 · −15 | 2 · −5 | +10 |
| skip · 2025 | 2025-11 | wins | 13 · +152 | 7 · +56 | −97 |
| skip · 2025 | 2025-12 | stops | 0 · +0 | 0 · +0 | +0 |
| skip · 2025 | 2025-12 | small-minus | 6 · −9 | 3 · −5 | +4 |
| skip · 2025 | 2025-12 | wins | 8 · +111 | 3 · +72 | −39 |
| skip · 2025 | all months | stops | 7 · −225 | 3 · −97 | +128 |
| skip · 2025 | all months | small-minus | 31 · −79 | 16 · −42 | +37 |
| skip · 2025 | all months | wins | 42 · +454 | 18 · +228 | −226 |
| exit · 2026 | 2026-01 | stops | 2 · −65 | 0 · +0 | +65 |
| exit · 2026 | 2026-01 | small-minus | 3 · −9 | 6 · −82 | −73 |
| exit · 2026 | 2026-01 | wins | 1 · +24 | 0 · +0 | −24 |
| exit · 2026 | 2026-03 | stops | 0 · +0 | 0 · +0 | +0 |
| exit · 2026 | 2026-03 | small-minus | 0 · +0 | 1 · −10 | −10 |
| exit · 2026 | 2026-03 | wins | 1 · +3 | 0 · +0 | −3 |
| exit · 2026 | 2026-05 | stops | 1 · −31 | 0 · +0 | +31 |
| exit · 2026 | 2026-05 | small-minus | 0 · +0 | 2 · −25 | −25 |
| exit · 2026 | 2026-05 | wins | 1 · +29 | 0 · +0 | −29 |
| exit · 2026 | 2026-06 | stops | 3 · −141 | 0 · +0 | +141 |
| exit · 2026 | 2026-06 | small-minus | 0 · +0 | 3 · −62 | −62 |
| exit · 2026 | 2026-06 | wins | 0 · +0 | 0 · +0 | +0 |
| exit · 2026 | 2026-08 | stops | 0 · +0 | 0 · +0 | +0 |
| exit · 2026 | 2026-08 | small-minus | 1 · −1 | 2 · −43 | −41 |
| exit · 2026 | 2026-08 | wins | 1 · +0 | 0 · +0 | −0 |
| exit · 2026 | 2026-10 | stops | 0 · +0 | 0 · +0 | +0 |
| exit · 2026 | 2026-10 | small-minus | 0 · +0 | 1 · −15 | −15 |
| exit · 2026 | 2026-10 | wins | 1 · +0 | 0 · +0 | −0 |
| exit · 2026 | 2026-11 | stops | 1 · −33 | 0 · +0 | +33 |
| exit · 2026 | 2026-11 | small-minus | 0 · +0 | 2 · −35 | −35 |
| exit · 2026 | 2026-11 | wins | 1 · +13 | 0 · +0 | −13 |
| exit · 2026 | 2026-12 | stops | 1 · −32 | 0 · +0 | +32 |
| exit · 2026 | 2026-12 | small-minus | 1 · −1 | 2 · −35 | −34 |
| exit · 2026 | 2026-12 | wins | 0 · +0 | 0 · +0 | +0 |
| exit · 2026 | all months | stops | 8 · −302 | 0 · +0 | +302 |
| exit · 2026 | all months | small-minus | 5 · −11 | 19 · −307 | −296 |
| exit · 2026 | all months | wins | 6 · +69 | 0 · +0 | −69 |
| exit · 2025 | 2025-08 | stops | 3 · −93 | 0 · +0 | +93 |
| exit · 2025 | 2025-08 | small-minus | 1 · −1 | 6 · −106 | −105 |
| exit · 2025 | 2025-08 | wins | 2 · +11 | 0 · +0 | −11 |
| exit · 2025 | 2025-09 | stops | 1 · −31 | 0 · +0 | +31 |
| exit · 2025 | 2025-09 | small-minus | 1 · −4 | 5 · −71 | −68 |
| exit · 2025 | 2025-09 | wins | 3 · +13 | 0 · +0 | −13 |
| exit · 2025 | 2025-10 | stops | 3 · −96 | 0 · +0 | +96 |
| exit · 2025 | 2025-10 | small-minus | 6 · −16 | 13 · −187 | −171 |
| exit · 2025 | 2025-10 | wins | 4 · +28 | 0 · +0 | −28 |
| exit · 2025 | 2025-11 | stops | 2 · −65 | 0 · +0 | +65 |
| exit · 2025 | 2025-11 | small-minus | 1 · −1 | 6 · −77 | −77 |
| exit · 2025 | 2025-11 | wins | 3 · +28 | 0 · +0 | −28 |
| exit · 2025 | 2025-12 | stops | 2 · −64 | 0 · +0 | +64 |
| exit · 2025 | 2025-12 | small-minus | 1 · −4 | 7 · −62 | −58 |
| exit · 2025 | 2025-12 | wins | 4 · +84 | 0 · +0 | −84 |
| exit · 2025 | all months | stops | 11 · −348 | 0 · +0 | +348 |
| exit · 2025 | all months | small-minus | 10 · −25 | 37 · −503 | −478 |
| exit · 2025 | all months | wins | 16 · +164 | 0 · +0 | −164 |
| cut · 2026 | 2026-05 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-05 | small-minus | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-05 | wins | 1 · +2 | 1 · +2 | +0 |
| cut · 2026 | 2026-06 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-06 | small-minus | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-06 | wins | 1 · +25 | 1 · +14 | −11 |
| cut · 2026 | 2026-07 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-07 | small-minus | 2 · −8 | 2 · −6 | +3 |
| cut · 2026 | 2026-07 | wins | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-08 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-08 | small-minus | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-08 | wins | 1 · +16 | 1 · +10 | −6 |
| cut · 2026 | 2026-09 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-09 | small-minus | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-09 | wins | 2 · +53 | 2 · +28 | −25 |
| cut · 2026 | 2026-10 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-10 | small-minus | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | 2026-10 | wins | 1 · +5 | 1 · +3 | −2 |
| cut · 2026 | all months | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2026 | all months | small-minus | 2 · −8 | 2 · −6 | +3 |
| cut · 2026 | all months | wins | 6 · +101 | 6 · +57 | −44 |
| cut · 2025 | 2025-08 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2025 | 2025-08 | small-minus | 0 · +0 | 0 · +0 | +0 |
| cut · 2025 | 2025-08 | wins | 1 · +10 | 1 · +6 | −3 |
| cut · 2025 | 2025-09 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2025 | 2025-09 | small-minus | 1 · −4 | 1 · −0 | +3 |
| cut · 2025 | 2025-09 | wins | 1 · +2 | 1 · +3 | +0 |
| cut · 2025 | 2025-10 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2025 | 2025-10 | small-minus | 3 · −6 | 1 · −1 | +5 |
| cut · 2025 | 2025-10 | wins | 2 · +25 | 4 · +19 | −6 |
| cut · 2025 | 2025-11 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2025 | 2025-11 | small-minus | 0 · +0 | 0 · +0 | +0 |
| cut · 2025 | 2025-11 | wins | 1 · +0 | 1 · +4 | +3 |
| cut · 2025 | 2025-12 | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2025 | 2025-12 | small-minus | 1 · −4 | 1 · −0 | +4 |
| cut · 2025 | 2025-12 | wins | 2 · +75 | 2 · +39 | −36 |
| cut · 2025 | all months | stops | 0 · +0 | 0 · +0 | +0 |
| cut · 2025 | all months | small-minus | 5 · −14 | 3 · −2 | +12 |
| cut · 2025 | all months | wins | 7 · +112 | 9 · +70 | −42 |
| boost · 2026 | 2026-02 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-02 | small-minus | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-02 | wins | 4 · +30 | 4 · +44 | +15 |
| boost · 2026 | 2026-04 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-04 | small-minus | 1 · −3 | 1 · −4 | −1 |
| boost · 2026 | 2026-04 | wins | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-05 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-05 | small-minus | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-05 | wins | 1 · +34 | 1 · +52 | +17 |
| boost · 2026 | 2026-06 | stops | 1 · −33 | 1 · −50 | −17 |
| boost · 2026 | 2026-06 | small-minus | 1 · −2 | 1 · −3 | −1 |
| boost · 2026 | 2026-06 | wins | 2 · +23 | 2 · +35 | +12 |
| boost · 2026 | 2026-07 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-07 | small-minus | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-07 | wins | 2 · +3 | 2 · +5 | +2 |
| boost · 2026 | 2026-08 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-08 | small-minus | 2 · −11 | 2 · −16 | −5 |
| boost · 2026 | 2026-08 | wins | 6 · +94 | 6 · +140 | +47 |
| boost · 2026 | 2026-09 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-09 | small-minus | 1 · −0 | 1 · −0 | −0 |
| boost · 2026 | 2026-09 | wins | 2 · +17 | 2 · +25 | +8 |
| boost · 2026 | 2026-10 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-10 | small-minus | 3 · −6 | 3 · −8 | −3 |
| boost · 2026 | 2026-10 | wins | 1 · +9 | 1 · +14 | +5 |
| boost · 2026 | 2026-11 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-11 | small-minus | 0 · +0 | 0 · +0 | +0 |
| boost · 2026 | 2026-11 | wins | 1 · +13 | 1 · +20 | +7 |
| boost · 2026 | all months | stops | 1 · −33 | 1 · −50 | −17 |
| boost · 2026 | all months | small-minus | 8 · −22 | 8 · −32 | −11 |
| boost · 2026 | all months | wins | 19 · +224 | 19 · +335 | +112 |
| boost · 2025 | 2025-09 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2025 | 2025-09 | small-minus | 1 · −4 | 1 · −6 | −2 |
| boost · 2025 | 2025-09 | wins | 0 · +0 | 0 · +0 | +0 |
| boost · 2025 | 2025-10 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2025 | 2025-10 | small-minus | 3 · −10 | 3 · −15 | −5 |
| boost · 2025 | 2025-10 | wins | 7 · +113 | 7 · +169 | +56 |
| boost · 2025 | 2025-11 | stops | 1 · −33 | 1 · −49 | −16 |
| boost · 2025 | 2025-11 | small-minus | 4 · −22 | 4 · −33 | −11 |
| boost · 2025 | 2025-11 | wins | 4 · +161 | 4 · +242 | +81 |
| boost · 2025 | 2025-12 | stops | 0 · +0 | 0 · +0 | +0 |
| boost · 2025 | 2025-12 | small-minus | 1 · −4 | 1 · −6 | −2 |
| boost · 2025 | 2025-12 | wins | 1 · +3 | 1 · +5 | +2 |
| boost · 2025 | all months | stops | 1 · −33 | 1 · −49 | −16 |
| boost · 2025 | all months | small-minus | 9 · −40 | 9 · −60 | −20 |
| boost · 2025 | all months | wins | 12 · +277 | 12 · +415 | +138 |

## Side lines (no decision): full line Sharpe · Σ $ · перехай; money at equal risk (Σ $ scaled; % with 100 % reinvest, base %); simple-rule cells' affected Δ

| family · test year | Sharpe action / base | Σ $ action / base | перехай action / base | equal risk dd: × · $ · % | equal risk SD: × · $ · % | base % | best simple-rule affected Δ |
|---|---|---|---|---|---|---|---|
| skip · 2026 | 2,70 / 3,45 | +762 / +1015 | 55 / 39 | 0,85 · +649 · +222 % | 1,04 · +796 · +306 % | +528 % | — |
| skip · 2025 | 0,52 / 0,86 | +84 / +145 | 43 / 43 | 1,16 · +97 · +3 % | 1,03 · +87 · +4 % | +17 % | — |
| exit · 2026 | 3,44 / 3,45 | +951 / +1015 | 35 / 39 | 1,36 · +1291 · +875 % | 1,06 · +1013 · +528 % | +528 % | adverse · mid ≥ entry + 20 bps · W −824 |
| exit · 2025 | −0,94 / 0,86 | −149 / +145 | 55 / 43 | 0,92 · −136 · −31 % | 1,05 · −157 · −36 % | +17 % | adverse · mid ≥ entry + 30 bps · W ∪ W+ −146 |
| cut · 2026 | 3,36 / 3,45 | +974 / +1015 | 51 / 39 | 0,98 · +951 · +462 % | 1,02 · +990 · +498 % | +528 % | adverse · mid ≥ entry + 20 bps · W ∪ W+ −164 |
| cut · 2025 | 0,70 / 0,86 | +115 / +145 | 43 / 43 | 1,00 · +115 · +10 % | 1,02 · +117 · +10 % | +17 % | adverse · mid ≥ entry + 20 bps · W −46 |
| boost · 2026 | 3,56 / 3,45 | +1099 / +1015 | 51 / 39 | 0,93 · +1025 · +548 % | 0,95 · +1049 · +574 % | +528 % | — |
| boost · 2025 | 1,32 / 0,86 | +247 / +145 | 43 / 43 | 0,92 · +228 · +37 % | 0,90 · +221 · +36 % | +17 % | — |
