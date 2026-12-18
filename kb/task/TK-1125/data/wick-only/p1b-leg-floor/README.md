# TK-1125 P1b — the 10-s leg window and the p15 floor: a sweep of both, per coin (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026, a description, nothing registered, no critic record, NO noise band yet — P1a has not published `noise-band.csv`). Every number is one coin; counts are counts of coins, never sums of $.**
**The base sits in a sign-plateau but is not a peak, and the floor in V does worse by count.** Of the 32 coins with ≥ 10 base trades: both window neighbours (5 s, 20 s) keep the base's sign on 29, both quantile neighbours (p5, p30) on 27; the base is the single highest point on 6 and 6. A floor in V (1 / 2 / 4 V) is above the p15 base on 12 / 13 / 12 coins and below on 19 / 19 / 18. Best working variants first: W3 is above the base on 18 of 32 (below on 14), p5 on 17 (below on 13). One caveat that changes the decision: on coins with 12–25 trades a gap of a few % is not scored against noise (no band) — read the heavy coins (AGT, AIN, UAI, IDOL, Q, BULLA, ARIA, SIREN, LYN: 42–359 trades), not the thin ones.

Owner words: «десятый объём самый большой размах понятно. почему 10 секунд? что за магические числа?» · «нижняя граница. почему 15 процентиль? почему именно 15 и вообще процентиль?» · «супер быстро?» · «причем тут 9 месяцев если я говорил вообще про один?»
Thesis (brief): the 10-s leg window and the p15 floor are not magic: per coin, the result sits on a plateau around them, or a floor in V units does as well without a quantile.
Spec: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-owner-spec.md` §2.4 and §7 run 6. Branch `t3/tk1125-leg-window-floor-sweep`, based on d29824acf.

## 1. What was run

- **Base = plain h6c** (`wick_h6c.py`: ladder j × V_W beyond the W-s extreme, 10 rungs a side, gate 1-s range ≥ 1.5 σ, maker, exit at the live centre, 500 $, 4 ms, own floor p15 of the coin's earlier-wick depth) **on every armed window** (K1's union: 706 stored + 1 129 the old base rule stood aside from = 1 835 windows, 71 coins, entry mode forced to the maker; no cap, no stand-aside) **with the two closed rules: one order per price (across the coin's windows, ledger) and no re-entry** — `wick_p1b_kernel.machines_p1a`, a verbatim copy of the P1a kernel (f2ad68351), so P1a's noise band applies to this base. No target guard (it would hide the churn the floor is asked about).
- **Window axis** (floor stays p15): W = 3 / 5 / **10** / 20 / 30 / 60 s. **Floor axis** (W = 10 s): own quantile q0 (the shallowest earlier wick) / q5 / **q15** / q30 / q50; a floor of k × V_W below the live centre, k = 1 / 2 / 4 (no history: the leg's own unit); extra, no floor at all (the end of the quantile curve, the old h6n layer). Variant 14 = K1's kernel with re-entry and doubles: the reconcile, not a point of the sweep.
- **Month** 14.10–13.11.2026 by entry instant in UTC, as N1 / N2 / K1 / P1a (the family's bounds; every time in the tables is GMT+4). Per coin, never pooled. Capital = the coin's max concurrent positions × 500 $, across windows. Sharpe = mean / std of the coin's 31 daily returns (UTC days, days without a trade = 0, not annualised); MFE / MAE before fees, % of the entry price, worst = the least favourable of the coin's trades; $ is the last column.
- **Pre-check:** `test_wick_p1b.py` 7 passed on srv (variant table, nested windows, the V floor equals the kernel's floor rule, one price / no re-entry, the ledger blocks the same price of an earlier window, the metric row by hand, the month). **Reconcile:** variant 14 against K1's stored h6c-all — 2 717 of 2 717 fills, 0 only on either side, max |net diff| 0.0 bps, max |exit-time diff| 0 ms (`reconcile.csv`).
- **Wall:** run 363 s on 2 srv processes (15 variants, 71 coins, 52 496 fills) + agg 44 s; the base was 490 s on 6 shards for 23 variants (2 940 shard-s against 726 here).

## 2. How it is read (written before the final numbers; no threshold but the sign and one round cut)

Per coin on each axis: **peak** = the base is the highest and above a neighbour; **flip** = a neighbour has the opposite sign; **same-sign** = both neighbours keep the sign and the base is not the highest. A variant with no fill counts as 0 %. The cut «≥ 10 base trades» is the one round number (a curve over fewer fills is not a curve); all-coin rows are shown beside it. Variant against base in $ (equal = within 1 $, as N1 / N2).

| axis (coins) | with a base fill | base highest | base lowest | neighbours keep the sign | peak / same-sign / flip / flat |
|---|---|---|---|---|---|
| window (all) | 56 | 16 | 14 | 48 | 9 / 35 / 7 / 5 |
| window (≥ 10 trades) | 32 | 6 | 4 | 29 | 6 / 23 / 3 / 0 |
| floor quantile (all) | 56 | 14 | 8 | 36 | 14 / 28 / 14 / 0 |
| floor quantile (≥ 10 trades) | 32 | 6 | 2 | 27 | 6 / 21 / 5 / 0 |

Coins (≥ 10 base trades) with the variant net $ higher / equal / lower than the base: W3 18 / 0 / 14 · W5 15 / 1 / 16 · W20 14 / 0 / 18 · W30 12 / 0 / 20 · W60 11 / 1 / 20 · q0 13 / 2 / 17 · q5 17 / 2 / 13 · q30 11 / 0 / 21 · q50 9 / 0 / 23 · 1V 12 / 1 / 19 · 2V 13 / 0 / 19 · 4V 12 / 2 / 18 · nofloor 12 / 0 / 20 (`shapes.md`, all 56 coins and these 32).

**The 32 coins, net % of own capital** (`reading-trades10.md`, every coin, every variant, with the shape labels; the full column set of the brief for all coins and variants: `tables-window.md`, `tables-floor.md`, `per-coin-variants.csv`; wide curves incl. trades: `curves.md`):

| coin | trades | W3 | W5 | **W10** | W20 | W30 | W60 | q0 | q5 | **q15** | q30 | q50 | 1V | 2V | 4V | nofloor |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGT | 109 | +38.3 | +39.9 | +37.2 | +43.7 | +40.1 | +34.7 | +32.6 | +31.1 | +37.2 | +27.5 | +20.6 | +32.6 | +33.8 | +34.6 | +28.6 |
| AIN | 168 | +7.7 | +9.1 | +15.8 | +16.8 | +18.8 | +20.0 | +11.6 | +19.0 | +15.8 | +10.0 | +10.7 | +10.6 | +10.3 | +15.8 | +10.0 |
| AKE | 65 | +7.8 | +9.2 | +8.4 | +11.2 | +9.2 | +4.4 | +12.7 | +14.9 | +8.4 | +8.6 | +7.8 | +12.7 | +13.5 | +15.3 | +12.1 |
| BULLA | 115 | +16.0 | +18.1 | +17.3 | +16.1 | +15.6 | +11.1 | +10.8 | +9.9 | +17.3 | +22.0 | +14.9 | +10.5 | +10.9 | +8.4 | +9.4 |
| ARIA | 90 | +2.0 | +1.4 | +2.2 | +0.9 | +0.6 | +0.1 | −0.4 | +0.4 | +2.2 | +7.7 | +2.8 | −0.3 | +0.7 | +6.8 | −1.0 |
| BTR | 66 | +0.5 | +0.4 | +1.4 | +3.4 | +3.5 | +3.6 | +2.1 | +2.1 | +1.4 | +7.3 | −1.2 | +2.2 | +1.7 | +0.5 | +3.1 |
| IDOL | 359 | +1.4 | +0.2 | +0.9 | +3.0 | +3.2 | +3.2 | −2.0 | −2.1 | +0.9 | +6.8 | +6.5 | −2.1 | −3.3 | −0.5 | −1.3 |
| Q | 233 | −15.5 | −7.0 | −7.4 | +3.1 | +7.3 | −0.6 | +7.1 | −5.4 | −7.4 | +5.6 | +3.1 | +5.3 | +7.4 | +10.0 | +5.8 |
| SIREN | 57 | −10.5 | −10.7 | −9.3 | −9.1 | −9.7 | −4.8 | −10.7 | −8.8 | −9.3 | −9.9 | −8.2 | −11.6 | −10.2 | −8.2 | −11.1 |
| LYN | 42 | −26.8 | −18.4 | −16.9 | −12.5 | −13.1 | −13.7 | −17.0 | −14.2 | −16.9 | −4.1 | −4.5 | −15.3 | −14.3 | −4.9 | −14.3 |
| UAI | 83 | −59.4 | −57.9 | −51.2 | −46.3 | −39.5 | −28.1 | −56.1 | −53.5 | −51.2 | −50.4 | −48.6 | −53.8 | −54.4 | −52.0 | −45.9 |
| IRYS | 17 | +2.0 | +6.5 | −0.3 | +1.4 | −4.4 | −6.7 | −0.9 | +1.5 | −0.3 | +7.1 | +12.1 | −8.9 | −12.8 | −11.1 | −9.4 |

(The other 20 coins with ≥ 10 trades are in `reading-trades10.md`.)

## 3. The cases he named (full column set: `key-coins.md`; episodes: `episode-uai.md`, `episode-irys.md`; churn: `churn.md`)

- **UAI (83 base trades, max DD 53.6 %, Sharpe −0.29):** −51.2 % at 10 s, −59.4 % at 3 s, −28.1 % at 60 s (34 trades, DD 34.9 %); the floor does nothing for it (q0–q50 −56.1 … −48.6 %, 1V −53.8 %). **UAI 08.11 05:20:** 10 fills, −1 569 $ (−31.4 % of the month capital) at 10 s, q0, q5, q30, 2 V and 4 V; W60 6 fills −747 $; W30 7 fills −987 $; q50 −1 432 $; 1 V 9 fills −1 401 $; no floor 8 fills −1 234 $. The slide is cut only by the longer window, and only by half.
- **AGT (109 trades, DD 2.3 %, Sharpe +0.55, win 83 %):** +37.2 % at 10 s, +43.7 % at 20 s, +34.7 % at 60 s (59 trades) — flat with the window. The floor changes the trade count, not the result: q0 / 1 V / no floor +32.6 / +32.6 / +28.6 % on 980 / 971 / 1 003 trades with DD 8.5 / 8.5 / 6.7 %; q50 +20.6 % on 41.
- **IRYS (17 base trades; thin, the sign flips along both axes):** −0.3 % at 10 s, +6.5 % at 5 s, −6.7 % at 60 s; +12.1 % at q50 on 3 trades; −8.9 % at 1 V on 125 trades. **IRYS 23.10 23:10:** base 2 fills +24 $; no floor 6 fills −114 $ (2 held < 1 s); 1 V 5 fills −107 $; K1's re-entry reading 5 fills +148 $. It is a no-floor and a V-floor case, as N1 said.
- **IDOL / CYBER / THE churn (month, trades with held < 1 s; class b = in-out at a loss):** IDOL 359 base trades, 7 under 1 s, class b 0; q0 451 / 14; no floor 465 / 47 with 23 class-b episodes; q30 61 trades +6.8 %, q50 18 trades +6.5 % against +0.9 % at p15. CYBER: 34 base trades, 0 under 1 s in every variant; q50 has no fill. THE: 2 under 1 s at base, no floor 11 with 4 class-b episodes. So the churn lives in the no-floor row (47 of 465 under 1 s on IDOL); the p15 base and the V floors stay at 0–8 such trades (IDOL 7 of 359 at base, 8 of 442 at 1 V, THE 0 at 1 V).

## 4. Reading against the thesis (my reasoning, not a verdict; labels, not closures)

- **10 s is not magic in the sense of the sign, and not tuned either.** 29 of 32 coins keep their sign at 5 s and 20 s, but the size moves with the window and moves a lot: AIN +7.7 → +20.0 % from 3 to 60 s, UAI −59.4 → −28.1, Q −15.5 → +7.3 at 30 s, BTR +0.5 → +3.6. The window is a rate and reach knob (AGT 161 trades at 3 s, 59 at 60 s), not an edge: the base is the highest on 6 coins of 32. The best window differs by coin: AIN and UAI 60 s, AGT and LYN 20 s, ARIA 10 s, BULLA 5 s.
- **p15 is not magic in the sign (27 of 32), and not an optimum:** p5 is above it on 17 coins and p50 below it on 23. The quantile works as a frequency knob (AGT 980 trades at q0, 41 at q50; IDOL 451 → 18); its result moves per coin in both directions (IDOL +0.9 → +6.5 %, AIN +15.8 → +10.7 %, AGT +37.2 → +20.6 %).
- **A floor in V does not do as well without a quantile, by count:** 1 / 2 / 4 V are above the base on 12 / 13 / 12 of 32 coins and below on 19 / 19 / 18; 1 V behaves as no floor (AGT 971 trades against 1 003, IDOL 442 against 465). 4 V is close to p15 on AIN (+15.8 = +15.8) and better on Q, ARIA, AKE; worse on BULLA, IDOL, TRUTH.
- **Not proven:** that any window or floor is better than the base — no band, no registration, one month, many coins with a handful of trades; W3, the variant above the base on most coins, adds fills (AGT 161 against 109, UAI 106 against 83, IDOL 437 against 359) and on UAI the deepest loss (−59.4 %).

## 5. Noise band (P1a)

`noise-band.csv` of P1a did not exist when this was written (branch `t3/grid-phase-step-noise-band` @ f2ad68351 holds the code only). The `vs P1a band` column of every table says so. When the file exists: `cd /data/tk1125/code-p1b && BAND=<noise-band.csv> STAGE=agg bash run_wick_p1b.sh` (re-reads `/data/tk1125/wick-p1b/run.npz`, 44 s); the marker reads a per-coin width column named `band_pct` / `half_width_pct` / `band` / `range_pct` (net %) — adjust `band_of` if P1a names it otherwise; «inside» = |variant net % − base net %| ≤ width. Pre-registered check on the numbers above: a gap smaller than the band is not a result.

## 6. Deviations, caveats, state

- **Month bounds are UTC (the family's), the tables show GMT+4** — the brief says «times in GMT+4»; the noise band of P1a and K1 / N1 / N2 are on the UTC month, and the month edges differ by 4 h.
- **Base = every armed window, maker only, with the ledger** (the composed base of the spec, run 1), not the stored h6c's 706 windows and frozen entry modes: IDOL / CYBER / THE exist only there. Two earlier drafts of this run (stored windows, GMT+4 month, no ledger) were looked at and discarded.
- **Variant «q0» is the literal 0th percentile (the shallowest earlier wick)**; «no floor» is an extra row. The kernel is a copy of P1a's (`wick_p1b_kernel.py`); when P1a lands, delete it and import `wick_p1a_kernel`. The `sigma` column of the V-floor fills holds k × V, not σ.
- 83 of 52 496 fills lie outside the month (window overlap) and are cut by the entry instant.
- Not done: the noise-band marking (no file), a critic record (not asked), any registration. The V floor is run with W = 10 s only; a floor of k V on the other windows is not crossed (one axis at a time, as briefed).
- **Next (for the coordinator):** (1) run the agg with P1a's band and read each variant inside / outside per coin; (2) ask the critic to read §4 before it goes to the owner; (3) if a window or floor is to be picked, register a protocol first — the per-coin curves above are seen data. Code: `tools/p42/tk1125/wick_p1b.py`, `wick_p1b_agg.py`, `wick_p1b_kernel.py`, `test_wick_p1b.py`, `run_wick_p1b.sh`; srv: `/data/tk1125/wick-p1b/` (run.npz), log `run.log`.
