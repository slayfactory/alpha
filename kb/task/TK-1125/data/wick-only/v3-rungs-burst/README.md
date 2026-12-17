# TK-1125 wick-only v3 — rungs spaced from the live burst (executor, 17.12.2026)

Seen data 12.12.2025 – 13.11.2026, a description, nothing registered, no critic record yet. Per coin; the headline is a count of coins, never a pooled sum.
Owner words: «… лимиток может быть сколько угодно много … это не должно быть переносимым это должно быть именно подгонкой … важно адаптироваться к ним в моменте на монете свои рисунки» · «рисунок монеты не должен повторяться. если на монете были всплески они с какой то вероятностю да будут в будущем».
Thesis (brief): rungs spaced from the current burst give more coins above the shuffle p95 per coin than v2.

## What was run
Same windows, frozen variants, selector, fees, 4-ms delay and exit (live Kalman centre re-pegged every second, no clock; end of the tape closes the rest, 0 fills reached it) as v2 `39b28f80a`; only the rung level changed: `level = base − side × multiple × unit`, both arrays built from prints before the second (`wick_burst.py`, kernel `wick_burst_kernel.machines4`).
Three families × window W (10 s, 60 s) × gate (1-s range ≥ 1.5 σ = the v2 headline gate; 10-s range ≥ 8 σ) = 12 rows, 10 rungs a side each, no rung shallower than 15 σ below the live centre (pooled p15 of the earlier-wick depth, the same number for every coin):

| family | base | unit | multiples |
|---|---|---|---|
| E | live centre | excursion of the running extreme from the centre (last W s) | 1.5 2 3 4 6 8 12 16 24 32 |
| R | running extreme (last W s) | range of the last W s (the burst's range so far) | 0.5 1 1.5 2 3 4 6 8 12 16 |
| V | running extreme (last W s) | fastest 1-s range of the last W s (the burst's speed) | 0.5 1 1.5 2 3 4 6 8 12 16 |

Setting ids: 1–4 = E (W10 g1, W10 g10, W60 g1, W60 g10), 5–8 = R (same order), 9–12 = V; 100 = the headline capped at 3 fills per episode and side (by entry time); 0 = the v2 headline rebuilt on the new kernel. **Headline row, fixed before the run: id 3 (E, W 60 s, 1-s gate).** The coin's earlier bursts only select the coin (the armed windows); nothing is fitted on them or on money.
Equivalence: setting 0 reproduces the 830 stored v2 headline fills, 830 of 830 matched, max |net difference| 2e-13 bps, exit time difference 0 ms (`reconcile.csv`); 8 unit tests pass on srv (kernel with the v2 base / unit equals `wick_kernel.machines3` on random tapes, the burst measures use only prints before the second).
Bars, per coin: (a) the v2 headline (stored fills) on the same episodes; (b) the base's deep fills (stored base, d_sig ≥ 38 σ) on the same episodes, $ a fill, the sign test over coins (the base exits by its own rule: frozen target, 600-s clock); (c) two shuffles of 1 000 draws per coin: **N1** a random row of the family per episode (the v2 null; it tests the choice among rows; a draw counts only when it fills, after the verifier's finding on the v2 null: 21 of 92 coins have empty draws, mean share 8.7 %, max 77 %; every count above is the same with and without them), **N2** random same-depth fills of the coin's always-armed fixed-σ ladder (v2 control A, same exit; tests whether the moment / the burst scale picks better fills than random times at that depth; fills outside 27–120 σ have no pool and are dropped from both sides: 24 % of the headline's fills are matched).

## Numbers (coins; `counts-all.csv`, `counts-last-2-months.csv`; all 12 rows there)
Wins / losses = coins above / below; p = one-sided sign test, not corrected for 12 rows × 3 bars × 2 periods.

| row (all fills 12.12.2025–13.11.2026) | coins with a fill | up / down | $ vs v2, same episodes | $ a fill vs v2 | $ a fill vs base deep | above N1 p95 | above N2 p95 |
|---|---|---|---|---|---|---|---|
| **3 headline: E W60 g1** | 79 | 62 / 17 | 42 / 35 of 79 (p 0.25) | 17 / 42 of 60 | 16 / 42 of 58 | 0 of 79 | 5 of 57 |
| 9 V W10 g1 | 90 | 65 / 25 | 60 / 30 of 90 (p 0.001) | 14 / 49 of 64 | 14 / 49 of 63 | 22 of 90 | 8 of 67 |
| 10 V W10 g10 | 90 | 62 / 28 | 53 / 37 of 90 (p 0.06) | 16 / 47 of 64 | 16 / 46 of 62 | 17 of 90 | 12 of 66 |
| 6 R W10 g10 | 86 | 61 / 25 | 48 / 37 of 86 (p 0.14) | 18 / 44 of 63 | 20 / 40 of 60 | 2 of 86 | 11 of 64 |
| 100 headline, 3 fills cap | 79 | 59 / 20 | 36 / 41 of 79 | 18 / 41 of 60 | 15 / 43 of 58 | 1 of 79 | 6 of 53 |
| v2 headline (stored) | 66 | 51 / 15 | – | – | 25 / 38 of 63 | 9 of 66 | 4 of 66 |

| row (last two months 14.09–13.11.2026) | coins | up / down | $ vs v2, same episodes | $ a fill vs v2 | $ a fill vs base deep | above N1 p95 | above N2 p95 |
|---|---|---|---|---|---|---|---|
| **3 headline** | 34 | 26 / 8 | 16 / 16 of 34 | 2 / 16 of 19 | 3 / 14 of 17 | 0 of 34 | 1 of 16 |
| 9 V W10 g1 | 45 | 33 / 12 | 31 / 14 of 45 (p 0.008) | 4 / 18 of 23 | 3 / 17 of 20 | 9 of 45 | 4 of 22 |
| 10 V W10 g10 | 41 | 32 / 9 | 29 / 12 of 41 (p 0.006) | 4 / 17 of 22 | 5 / 15 of 20 | 4 of 41 | 5 of 24 |
| v2 headline (stored) | 25 | 18 / 7 | – | – | 9 / 13 of 22 | 2 of 25 | 4 of 25 |

Second look, written after the first tables (`deep-fills-vs-v2-and-base-*.csv`, `depth-buckets-pooled-description.csv`): only v3 fills at a realized depth ≥ 38 σ, per coin, $ a fill on the same episodes. Headline row: 40 coins with a deep fill (180 fills); vs the v2 headline 27 / 13 (p 0.019), vs the base's deep fills 20 / 18 of 38 (p 0.44). Row 9: 33 / 23 vs v2 (p 0.11), 29 / 24 of 53 vs base deep (p 0.29). Row 10: 34 / 22 (p 0.07), 33 / 20 of 53 (p 0.049). Last two months, headline: 9 coins, 6 / 3 vs v2, 7 / 2 vs base deep.
Pooled description by depth (never a headline), mean $ a fill: headline 15–27 σ 1.34 (1 174 fills), 27–38 σ 1.38 (216), 38–47 σ 3.77 (76), 47–66 σ 10.43 (57), 66–120 σ 5.04 (37); v2 headline 38–47 σ 4.01 (470), 47–66 σ 6.34 (246), 66–120 σ 7.76 (114); base 15–27 σ 1.73 (2 945), 27–38 σ 2.63 (1 256), 38–47 σ 5.90 (497), 47–66 σ 6.94 (388), 66–120 σ 6.65 (98).

## Reading (mine, not a verdict; no critic record)
- **Thesis, the row fixed in advance (E, W60, 1-s gate): not met.** 0 of 79 coins above the N1 p95 against 9 of 66 for v2; 5 of 57 above the N2 p95 against 4 of 66 for v2 (chance ≈ 3 of 57). Last two months 0 of 34 / 1 of 16 against 2 of 25 / 4 of 25. Per fill it loses to v2 (17 / 42) and to the base's deep fills (16 / 42): its median rung sits at 20 σ, not at 40–80 σ.
- **Depth, not the spacing, carries the $ a fill.** In v2 and the base the mean $ a fill rises with depth, from 1.73 (base, 15–27 σ) to 6–8 at 47–120 σ; the v3 headline rises too, unevenly (1.34 at 15–27 σ, 10.43 at 47–66 σ, 5.04 at 66–120 σ). At the same depth the burst-scaled rungs are not better than the fixed ladder or the base in the pooled buckets (38–47 σ 3.77 against 4.01 and 5.90; 66–120 σ 5.04 against 7.76 and 6.65; the 47–66 σ bucket 10.43 against 6.34 and 6.94 has 57 fills). Per coin on deep fills only: ahead of the v2 headline on 27 of 40 coins (p 0.019), level with the base's deep fills (20 / 18). Two rows in twelve reach p < 0.05 against the base's deep fills (row 6, 31 / 18 of 49; row 10, 33 / 20 of 53; uncorrected).
- **What the burst scale does change is coverage:** 73–90 of 99 coins get fills (v2: 66) and 52–68 of them end up (v2: 51), because rungs scale to small bursts; the 60 / 30 and 31 / 14 «beats v2 on the same episodes» of row 9 are that volume (a median 20 σ rung fills where a 40 σ rung does not), not a better rung: per fill the same row loses to v2 on 49 of 64 coins (14 ahead).
- **The part that works (post hoc, 12 rows):** the speed-scaled V rows (rungs beyond the running extreme in multiples of the fastest 1-s range of the last 10 s) — 8–12 coins above the N2 p95 in rows 9 / 10 against 4 for v2 and ≈ 3 by chance, 53–60 of 90 coins ahead of v2 on the same episodes, in the last two months 29–31 of 41–45. The N1 counts of V (22 / 17 of 90) mostly say V is better than E and R (N1 mixes the family), not that V beats chance; N2 does the depth-matched work and shows a modest excess. Not a result: the row was not the declared headline.
- **The tail is not removed:** worst fills −157 $ (headline), −283 $ (rows 9 and 10); the 3-fills cap leaves the worst fill unchanged, loses to v2 on the same episodes (36 / 41) and does not raise the count above N1 / N2 (1 of 79 / 6 of 53).
- **What to try next:** (1) the V row at W 10 s with the depth floor raised from 15 σ to 38 σ, so that the comparison with the base's deep fills is at equal depth by construction; (2) the same row under the exit variants of the sibling tasks (the exit on return); (3) a walk-forward by coin order for the V row only, declared in advance.

## Deviations, not done
1. The multiples were extended from 7 to 10 rungs a side after a 4-coin smoke run (IRYS, UAI, BR, LAB) showed the realized depth p90 at 36–50 σ, i.e. the «deep ones» of the brief were not reached; the smoke printed its $ columns as well, so the extension is not money-blind on those 4 coins. The 15 σ floor and the headline were set before any run.
2. The second look (deep fills only, depth buckets) was written after the first tables: it is a second look at the same fills, not a pre-set test.
3. N1 (filling draws only; `test_null_counts_only_draws_that_fill`) tests the choice among the 12 rows; N2 uses the v2 always-armed ladder as the pool (same exit, depths 40 / 55 / 80 σ) and covers the deeper quarter of the fills only. A base-exit comparison (the base's own frozen target and 600-s clock) differs in the exit as well as in the depth. No time-shift placebo, no registration, 13 settings + the cap counted as trials, p-values not corrected.
4. Wall 551 s against the v2 base 199 s: srv was shared (load 18 on 8 cores from other executors), 28 CPU-minutes, 13 settings × 20 rungs against 56 settings × ≤ 5 rungs.
5. The cap is derived from the fills by entry time (positions are independent in the kernel), not a kernel rule.

Files: `wick-burst-report.md` (counts per row, per-coin tables of the headline, reconcile), `per-coin.csv` / `per-coin-last-2-months.csv` (headline per coin with v2, base deep, cap, N1, N2), `per-coin-by-setting*.csv.gz` (every row per coin), `counts-*.csv`, `deep-fills-vs-v2-and-base-*.csv`, `depth-buckets-pooled-description.csv`, `fills.csv.gz` (27 968 fills, realized depth), `windows.csv.gz`, `settings.csv`, `reconcile.csv`, `run.log`. Code `tools/p42/tk1125/wick_burst.py`, `wick_burst_kernel.py`, `wick_burst_agg.py`, `wick_burst_deep.py`, `test_wick_burst.py`, `run_wick_burst.sh`; srv `/data/tk1125/wick-burst/` (code `/data/tk1125/code-wb`).
