# Owner idea «compare only the affected trades» — critic review + rule text (09.12.2026)

Owner 09.12: «давай подумаем как наиболее справедливо сравнивать такое с базой. голый шарп, голые деньги ну такое» → «… брать выборку только затронутых сделок».

Verdict: **ADOPT with 8 changes.** The idea is sound: the money of an action lives only in the trades it touches, and a null drawn on the same count strips out the noise of the untouched trades. These are the holes and their fixes.

## Holes (В-264)

| # | hole | cell it creates | fix |
|---|---|---|---|
| 1 | «Affected» defined by the action list misses the knock-on trades: freed slots, re-signals, cool-downs, and a later trade on the same coin moved by an earlier exit. | false+ (hidden costs) or false− (hidden refills) | Affected = every **setup** (signal key: coin + signal time, incl. no-fills and held touches) whose engine outcome differs between the cell run and the base run (presence, entry, exit, size, $), taken from the engine diff. Then Σ Δ over affected = the full-line Δ $ exactly, so nothing is lost. |
| 2 | Picking the best cell among N on both years = in-sample. | false+ | The cell is ranked on one year and tested on the other, in both directions (as PS-1267). Report the family's P(pass by chance) with random families. |
| 3 | The model's picks cluster (one crash day, one coin, one bad month), while random draws are spread out. The model sum then has more variance than the null, so it beats p95 by luck, or it is just a month filter. | false+ | The main null is **stratified by month** (same count per month, same eligibility). The unstratified null is beside. Robustness: the gain stays > 0 after dropping the best month AND, separately, the best coin. |
| 4 | Few affected setups make a wide null, so it cannot pass (false−); one big stop decides it (false+). | both | < 20 affected setups in a year → «мало сделок», no verdict for that year. Show the stops share of the gain (gain from removed or shortened stops vs from small minuses vs from wins). |
| 5 | The random design for entry timing / exit / cut. | false± | Draw random setups among the eligible ones only: still open at the delay for exit / cut; not yet entered and not past the action for entry. The delay comes from the cell's own delay distribution. The outcome comes from the engine (grid cells at the delay), not post-hoc. Skip: same-count random skips **through the engine**, so slot refills exist in the null too. Boost: the null = ×1,5 on random same-count trades (post-hoc is fine; size vs book depth is reported). |
| 6 | Per-trade dependence: trades on the same day share the market. | false+ | Next to the null p95, a day-block bootstrap CI of the affected Δ. «Работает» needs the lower CI > 0 in at least one year. |
| 7 | Affected Δ > 0 while the full line gets worse in the owner's key metrics (longer перехай, more stops in a row through concentration). | false+ | Guard on the full line: перехай ≤ base × 1,25, and max stops in a row ≤ base + 1. Beside: Sharpe, Σ $, перехай at equal risk. |
| 8 | «Equal risk» is undefined, and the choice of risk measure can move a verdict. | false± | It is a side line only. Two scalings (max dd $ = base; daily SD = base), with $ and % compounded. |

Also: the 2025 part is Aug–Dec only (В-266); the month rule counts only months with ≥ 3 affected setups.

## Final rule text (for the decision card)

> **Comparison of an action with the base (from 09.12.2026).** The main comparison is on the **affected setups** only. A setup is a signal: coin + signal time, incl. no-fills. «Affected» = the engine outcome differs between the action run and the base run (presence, entry, exit, size, $), incl. knock-on trades in freed slots. Affected Δ = Σ (action − base) over them; it equals the full-line Δ $.
> **Null:** the same action on a same-count random selection, 400 draws, **stratified by month**. It goes through the engine whenever slots can change (skip, exit, entry); the delay comes from the action's own delay distribution, and only eligible setups are drawn.
> **Per year (2025 / 2026) and per month:**
> - affected Δ $;
> - removed and added stops n · $;
> - small minuses n · $;
> - wins n · $ (separate lines);
> - the null p50 / p95;
> - a day-block bootstrap 95 % CI.
> **Selection:** the action's variant is picked on one year and checked on the other, both directions.
> **«Работает»:** in BOTH years the affected Δ > the null p95, and the lower CI > 0 in at least one year. Also all of:
> - affected Δ ≥ 0 in ≥ 50 % of the months with ≥ 3 affected setups;
> - the gain stays > 0 without the best month and without the best coin;
> - full line перехай ≤ base × 1,25, and max stops in a row ≤ base + 1.
> **«Кандидат»** (→ forward days, not a decision): > p95 in one year and > p50 in the other.
> **«Мало сделок»:** < 20 affected setups in a year.
> **«Не работает»:** everything else, with the not-checked list.
> **Side line, no decision — money at equal risk:** the action's line is scaled so that its risk equals the base's in the same year, under two scalings: (a) max dd $ = base max dd; (b) daily P&L SD = base. Shown as $ and % with 100 % reinvest (compounding), plus Sharpe and перехай. Also the family's P(pass by chance). Best working variant first (В-263); every verdict in 4 cells (В-264).

## Addendum — owner «ну остальное тоже сделай если считаешь сильным» (coordinator's split)

- The decision rule = (1) affected setups + (2) same-count random null + (4) the paired per-month check «affected Δ ≥ 0 in ≥ 50 % of the months». All three are in the rule above.
- (3) equal risk stays a **side line**, and I agree. The scale factor is a free leverage knob: max dd and worst day are single extremes, and the factor moves with them. Exposure effects (skip removes trades, boost adds size) are already neutralised by the same-count null of the same action, so equal risk adds no decision power. Two scalings are shown so a verdict that flips between them is visible.
