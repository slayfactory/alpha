# Live critic — TK-968 batch A read (skip / exit / cut / boost), 09.12.2026

Inputs: `kb/task/TK-968/out/full2/{q3b.md,adv_eq.md,q1d-rows.md}` (CHAIN-DONE 16:43 UTC). Identity check equal for all 8 picks; nulls complete (1 short draw of 3 200); acting vs affected unexplained 0 %; delay gate p50 PASS.

## What changes in the wording

- The «не ясно: данные» on skip / boost was tied to 968-A. P-2 found no format effect (`tk968-snapwarm-full2-critic-2026-12-09.md`), so it is lifted: the raw В-267 verdicts stand.
- The «стопы — не проверено» on skip / exit / cut was tied to the power line. The power line is now printed, so the stop lines below replace it.

## Verdicts

| family | verdict | read-year Δ $ [CI] | stops | why |
|---|---|---|---|---|
| skip | **не работает** | 2025 −61 [−233; +66]; 2026 −252 [−447; −70] | removes 4 of 28 (null p50 6) and 1 of 20 (null p50 3), net: below random | kills wins: −226 / −336 $ against +128 / +33 on stops and +37 / +51 on small minuses |
| exit (stop coming) | **мало сделок** (19 in 2026); money negative in both years | 2025 −293 [−521; −110] (n 37); 2026 −63 [−251; +132] | removes 11 of 28 (null p95 11) and 8 of 20 (null p95 7): at or above random p95 | every removed stop costs ≈ 3 small minuses and 1–2 wins (2025: stops +348, small −478, wins −164) |
| cut (lot 2) | **мало сделок** (8 / 12) | −30 / −41 | touches 0 stops | — |
| boost ×1,5 | **кандидат, без движка** | 2025 +102 [+3; +233]; 2026 +84 [+15; +172] | 1 stop boosted each year (−33 → −49 / −50) | the same cell `boost5` picked in both directions; null p50 / p95 +3 / +74 (2025: above p95) and +38 / +102 (2026: below p95) |

## Attack on boost (false+)

- Random ×1,5 on the same count is already positive (null p50 +3 / +38): the base trades earn on average. The excess over the null p50 is +99 / +46, not +102 / +84.
- Best of 12 cells, but the same cell wins in both pick directions: no selection drift.
- n 22 / 28, months positive 2 of 2 and 4 of 5; without the best month +49 / +43, without the best coin +57 / +53.
- Positive in both window formats in 2026: exact 9 trades +48, warm 19 trades +37.
- Post-hoc ×1,5 of the trade's $: no engine. A larger lot changes fills on these thin books. Before any report as «работает»: an engine mode for boost (size ×1,5 at entry) with its own amendment, and the 2026 null p95 is not passed.

## Stop-coming enrichment (adv_eq.md) — the comparator changes the headline

At the same fired-trade count the plain adverse-move score catches MORE stops than the book's «stop coming» fires (e.g. W · N · 2 %: 7 of 28 vs 13 of 28 in 2025, 6 of 20 vs 9 of 20 in 2026; WW · N · 2 %: 11 vs 20 and 8 vs 16), but later (lead to the stop exit, median: 166 s vs 46 s; 538 s vs 26 s). So «стоп близко» from the book is an EARLIER warning, not a better one; the price alone finds more stops closer to the stop. The previous wording «the stop-coming enrichment ×5–6 first» must carry this line beside it; the fair comparison is at the same lead time, which is not printed (a descriptive print, not a gate).

## For the card / chron verdict

1. The wording above replaces the two placeholder wordings.
2. Exit: stops line «убирает 11 и 8 стопов (случайно 8 и 5), но каждый убранный стоп стоит ≈ 3 мелких минуса» — the money loss is the early exit, not the stop detection (owner rule: fix the engine, not kill trades).
3. Boost: «кандидат, без движка»; next step = an engine amendment (coordinator's call).
4. Adverse comparator line from § above.
