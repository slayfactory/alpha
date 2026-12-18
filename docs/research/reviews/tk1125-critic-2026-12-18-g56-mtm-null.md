# TK-1125 critic — gap rows 5 / 6: the MTM selection null re-read, 18.12.2026

Object: `kb/task/TK-1125/data/wick-only/g56-stops-rust/` (`README.md` «MTM selection null», `mtm-null.csv`, `tables.csv` worst-coin columns) at branch `t3/tk1125-mtm-selection-null` @ e0c81459a. Read-only, nothing rerun; every number is read from those files or is simple arithmetic on them (label: измерено unless marked). First record: `docs/research/reviews/tk1125-critic-2026-12-18-g56-stops.md` (§ 6 asked for this test).

Owner words: «а нужно чтобы он не денег добавил а идиотизма сократил», «4% зачем стоп тестировал».

**Verdict on the reading: FIX (text, no rerun).** The run is the test § 6 asked for and its numbers hold. Three text fixes: (a) the thesis as written in § 6 is the conjunction (MTM dd < p5 AND money ex-UAI >= p50) — its count is **4 of 8**, not «5 of 8»; (b) «0 of 200 at five» is wrong — 0 of 200 at 4 (all +0 / +250), 2 of 200 at W10s10 +500; (c) the 4 clean hits are **one coin, PTBUSDT**, at the phases where a rung stop fires on it — say so; it is the honest size of the evidence.

Scope vs owner words: «не денег добавил а идиотизма сократил» — in scope: the ladder-off refuses 18–29 re-buys after a rung stop; where that happens inside the worst coin's fall (PTBUSDT, 4 of 8) it cuts the worst-coin MTM dd by 4.2–6.1 pp, which no random refusal of the same count does (0 of 200), and money ex-UAI is not paid for it (above null p50 at 6 of 8, above plain `rgk0.25` at 5 of 8). That is the closest count to «less stupidity» we have; it rests on one coin. «4% зачем стоп тестировал» — answered in the first record, not touched here.

Speed first: no run needed for this reading. The run was 1 600 draws in 582.7 s wall on 3 threads (shared srv); the window-splice lever (≈ 9x fewer prints per re-walk, модель) is not needed before the next test — the next test's cost is a second month's data, not the null (не посчитано).

False positive: «5 of 8 below p5» read as 5 independent confirmations — 4 of them are the same coin (PTBUSDT) at the 4 phases of the +0 / +250 entries; the 5th (W10s10 +500) is QUSDT with 2 of 200 draws below.
False negative: «no cut» at r0 +500 / r0 +750 / W10s10 +750 read as «no effect» — there no rung stop fires on PTBUSDT (its dd is the same in both cells), so the ladder-off has nothing to act on at the worst coin; at r0 +500 the tail statistic `w5` does fall below its p5 (60.34 < 60.87, 8 of 200).

## (1) What 5 of 8 honestly shows — one coin's fall, cut where the stop fires on it

- Worst MTM coin of `stk-rgk0.25` (`tables.csv`): PTBUSDT at 6 of 8 (15.6–19.4 %), QUSDT at 2 (W10s10 +500 / +750).
- **+0 / +250 (4 rows, the 4 clean hits):** `rgk0.25` worst = PTBUSDT 18.5–19.4 %; under `-offw` PTBUSDT leaves the top and the worst is LYNUSDT / QUSDT at 12.4–15.2 %. Cut 4.2–6.1 pp; null p5 16.2–17.5; 0 of 200 below (dd all), 0–1 of 200 (ex), 0 of 200 (`w5`). This is the ladder-off cutting PTBUSDT's fall — one event seen through 4 entry phases (shifts of 250 ms), not 4 samples.
- **W10s10 +500 (the 5th hit):** worst under `rgk0.25` is QUSDT 17.35; `-offw` cuts QUSDT and the worst becomes the PTBUSDT floor 15.56. Below p5 15.86, 2 of 200 below; but `w5` NOT below p5 (66.35 vs 66.17, 16 of 200) and money below p50 (2 551 vs 2 587 $). The weakest of the five.
- **The 3 rows with no cut:** r0 +500 and r0 +750 — dd identical to the base (15.556 / 16.697 PTBUSDT, untouched); W10s10 +750 — 16.385 vs 16.398 (PTBUSDT replaces QUSDT by 0.01 pp), equal to p5 (16.3847), so strict «below» fails by construction. At these 3 the tail statistic `w5` is below p5 at 1 of 3 (r0 +500); the other two sit at 12 % (r0 +750, 24 of 200) and 6.5 % (W10s10 +750, 13 of 200) of the null.
- Honest reading: **not a miss and not an effect hidden at 3.** Where a rung stop fires inside the worst coin's fall, refusing the re-buys cuts the worst-coin dd by 4.2–6.1 pp — far outside random refusal. Where no stop fires on the worst coin, the floor is a coin the rule cannot touch, and the tail shows a smaller cut (`w5` −1.7 to −3.7, below p5 at 1 of 4 of the +500 / +750 rows). The evidence is 2 coins (PTBUSDT at 4 phases, QUSDT at 1), one month.
- Thesis count (the § 6 conjunction): 4 of 8 against 6 asked — **not met**. dd alone 5 of 8; `w5` alone 5 of 8 (a different set: r0 +500 in, W10s10 +500 out); money alone 6 of 8.

## (2) Is the null fair — it answers «which fills», and a clustered null would widen it downwards

- The uniform null refuses 18–29 of 1 359–1 612 fills over ~54 coins: it hits 11–15 coins and the worst coin in fewer than half the draws — p50 equals the base dd at 8 of 8. So it tests «are these particular fills special», and ANY rule that refuses fills inside the worst coin's deepest fall would pass it. It does not separate «after a stop» from «deep in a fall».
- The ladder-off's refusals are clustered (several re-buys in one coin-window). A time-clustered null — refuse the same NUMBER and SIZES of (coin, window) clusters as `-offw`, at random windows — puts its whole budget into a few coins, so it hits the worst coin far more often and its p5 falls. Direction: fewer hits, not more (моё рассуждение; не посчитано).
- Caution for README «Next» 6: a pool «fills that follow a rung stop in a window» with `n` = what `-offw` removes may BE `-offw` (if `-offw` removes the whole pool, every draw equals the cell). The pool must be wider than the cell's own refusals, or the null degenerates; state the pool size against `n` before running it.
- The rival that actually decides «after a stop» vs «deep in a fall» is a rule, not a null: refuse re-buys below the same depth in the window with no stop condition (a depth cap). Not run.

## (3) Multiple testing — one coin, 47 cells, seen month

- `-offw` was picked among 47 cells on this month by MTM dd; the null calibrates random refusal for one fixed rule, not the best of 47 rules. With 200 draws the smallest resolvable p is ≈ 0.005 per base-phase; a 47-cell correction asks ≈ 0.001 — the run cannot show it even at 0 of 200.
- The 4 zero-hit rows are one event (PTBUSDT); effective n is 1–2 falls, not 8 base-phases (догадка, based on the worst-coin identity).
- Every cell of the 47 that refuses fills in PTBUSDT's fall would score the same 0 of 200 against its own uniform null; how many do is not counted (the ladder-off family is 24 cells).

## (4) Direction — the next test (one)

**The second month (R7, open owner question) is the next test**; nothing more on this month can raise the evidence above «one PTBUSDT fall». Thesis, to write before the run: on a month not used for the 47-cell pick, `stk-rgk0.25-offw` MTM dd below the uniform null p5 at >= 5 of 8 base-phases with the hits carried by >= 3 distinct worst coins, AND money ex-UAI >= null p50 at >= 6 of 8. Same binary, same seeds; cost = the month's tape preparation + ≈ 10 min of selnull (не посчитано for the tape).
Before it, at no run cost: count from the existing walker output which (coin, window) clusters `-offw` refuses per base-phase and which of them change a coin's dd — the «open the sum» line the README lacks (how many falls carry the cut). If R7 is refused, the time-clustered null + the depth-cap rival on this month are the fallback; they can only lower the count.

What works now (direction): refusing re-buys after a rung stop removes the worst coin's worst fall where the stop fires on it (worst-coin dd −4.2 to −6.1 pp, 0 of 200 random refusals), at no money cost (6 of 8 above null p50). Why (mechanism, from the coin identity): after a rung stop the coin is still falling; the re-buys are the losers. Caveat that changes the decision: the evidence is one coin's fall in one seen month.

## Seven moves (CRITICAL-THINKING.md §2)

1. Speaker off: «5 of 8, 0 of 200 at five» — 0 of 200 at 4, all the same coin; the conjunction the thesis named is 4 of 8.
2. Question vs number: the number answers «is the worst coin's dd cut beyond random refusal»; the owner asks «is the stupidity removed» — yes for the one fall where it happened, unknown as a rule.
3. Object: the statistic is a max over ~54 coins; it sees PTBUSDT, not the ladder-off.
4. Whose words: «one-coin floor hides it at 3» is ours — `w5` at those 3 says the cut is smaller there, 1 of 3 below p5.
5. The bar: a uniform null with p50 = base at 8 of 8 is narrow; any targeted refusal in the worst fall passes it.
6. Open the sum: 5 hits = PTBUSDT x 4 phases + QUSDT x 1; money above `rgk0.25` ex-UAI at 5 of 8 (+52 to +186 $, −29 to −85 $ at W10s10 +500 / +750, r0 +750).
7. Push the other way: «no» — one coin, seen data, picked among 47, thesis 4 of 8; «yes» — at every row where a stop fires on the worst coin the cut is 0 of 200, and no row shows `-offw` worse than the base.
