# TK-1125 per-coin step 0b: how many fit months the per-coin fit needs (counts only: no walk, no dd, no money)

Owner words: «задача стояла такая что каждая монета индивидуальна» · «зачем ждать моего да?». Label: измерено (counts of entry fills and of stored S rows; nothing was walked, no drawdown, no money, no net was read or printed). Design: the critic record `docs/research/reviews/tk1125-critic-2026-12-19-per-coin-prereg-3.md` (H5, H6, H10, H11). Months are named by their UTC days, never by letters (H11): the base month of earlier passes «A» is 2026-10-14 … 2026-11-13, R7's second month «B» is 2026-09-14 … 2026-10-13.

## Result

**Two earlier months are enough. Test month 2026-09-14 … 2026-10-13, fit months 2026-07-14 … 2026-08-13 and 2026-08-14 … 2026-09-13 pooled (an expanding fit): 33 coins are fitted (pooled fit median ≥ 15) and 14 of them are readable (test median ≥ 5); the bar is 20 and 10.** With one fit month (2026-08-14 … 2026-09-13) it is 18 fitted and 11 readable: the fitted bar of 20 is not reached. The months before 2026-07-14 were not built: the bar was reached at the second month, and a third would add no month needed (the lever of the brief). Statement (d) is therefore not made.

| test month | fit months (k) | fitted by rule (i) | readable R | bar 20 / 10 | at a fit median ≥ 15.5 (the S fills are 1.1 – 1.5 % below the entries) |
|---|---|---|---|---|---|
| 2026-09-14 … 2026-10-13 | 1: 2026-08-14 … 2026-09-13 | 18 | 11 | not reached | 18 / 11 |
| **2026-09-14 … 2026-10-13** | **2: + 2026-07-14 … 2026-08-13** | **33** | **14** | **reached** | 33 / 14 |

Secondary, a SEEN month (S itself was chosen on it): test 2026-10-14 … 2026-11-13: k = 1 (2026-09-14 … 2026-10-13): 17 / 7, not reached; k = 2 (+ 2026-08-14 … 2026-09-13): 32 / 11, reached on the entry bound, 30 / 9 at the 15.5 bar on the mixed basis (S where stored); k = 3 (+ 2026-07-14 … 2026-08-13): 45 / 17, reached at both bars. `step0b/step0b-counts.md` holds every table.

## 1. What is counted, and how

- Entry fills of a coin per part = the rows of the part's fills file (the `ctrl-live` rows of the entry engine; 2 bases × 4 phases = 8 parts). They bound the S count from above: the ladder-off drops a few fills. Measured on the two stored months, S / entries: **0.9886 in 2026-09-14 … 2026-10-13 (9 613 / 9 724) and 0.9848 in 2026-10-14 … 2026-11-13 (11 805 / 11 987)**; coins with an entry median ≥ 15 and an S median below 15: **0 in both**. For the two new months S is not walked: the same ratio is an assumption (модель), and the 15.5 column is the check on it.
- Pooled fit of a coin = per part the sum of its fills over the k months right before the test month, then the median over the 8 parts (H6); fitted = pooled median ≥ 15 (rule (i) of v3, unchanged); readable R = fitted with a test median ≥ 5 (the v3 bound of |R|). The test month's counts are S counts where the stored walk exists (2026-09-14 … 2026-10-13: 40 coins with a median ≥ 5 on S, the same as on entries), entries elsewhere.
- Code: `alpha-wick percoin step0` and `alpha-wick percoin blind` (`src/wickwalk/percoin.rs`, 13 tests in `percoin_tests.rs`, В-339 / H10). The standalone `tools/p42/tk1125/per_coin_step0a.rs` is in `docs/archive/per_coin_step0a-2026-12-19.rs`.

## 2. The months (counts per month)

| month (UTC days) | windows | coins with windows | entry rows over 8 parts | coins with ≥ 1 fill | per-coin median: mean / median | coins with median ≥ 15 / ≥ 10 / ≥ 5 | tick-store days missing | NATR NaN at a window start |
|---|---|---|---|---|---|---|---|---|
| 2026-07-14 … 2026-08-13 | 1 373 | 83 | 7 767 | 57 | 17.0 / 6.0 | 15 / 22 / 33 | 0 | 0 of 1 373 |
| 2026-08-14 … 2026-09-13 | 1 412 | 84 | 9 033 | 58 | 19.4 / 7.2 | 18 / 22 / 33 | 0 | 0 of 1 412 |
| 2026-09-14 … 2026-10-13 (R7's month; rebuilt as the control) | 1 291 | 86 | 9 724 (S: 9 613) | 63 | 19.3 / 8.0 (S 19.1 / 8.0) | 17 / 27 / 40 | 0 | 0 of 1 291 |
| 2026-10-14 … 2026-11-13 (stored fills) | 1 835 | 71 | 11 987 (S: 11 805) | 57 | 26.4 / 11.0 (S 26.0 / 11.0) | 24 / 31 / 38 | – | – |

Each new month is cut by the same exporter as the base month and R7 (`wick_entry_export.py ctx`, month bounds from the environment) from the stored fit files that cover the seen span, and by the same entry binary (`alpha-wickentry run --cut-end`, pass 1: no capitals). Entries cut at or after the month end: 8 and 12 fills; entry rows before the month start kept: 0 and 0 (B: 30 and 59). No window of the two months needs a missing tick-store day (`inputs-check-*.out`: 0 coins, 0 windows).

## 3. Coverage per coin

At k = 2 for test month 2026-09-14 … 2026-10-13 the 14 readable coins (`step0b/blind-coins-2026-09-14_2026-10-13.csv` has every coin):

| coin | test median (S) | fit median 2026-08-14 … 2026-09-13 alone (entries) | pooled fit median, two months (entries) | fit months with a fill |
|---|---|---|---|---|
| IDOL | 33.5 | 0 | 184 | 1 of 2 (the older) |
| FLOCK | 17.5 | 168.5 | 168.5 | 1 of 2 |
| AKE | 156 | 74.5 | 143 | 2 of 2 |
| BULLA | 27 | 63.5 | 76 | 2 of 2 |
| HEMI | 20.5 | 59 | 59 | 1 of 2 |
| FF | 12 | 57 | 57 | 1 of 2 |
| VTHO | 61.5 | 52 | 52 | 1 of 2 |
| ACE | 12 | 35.5 | 51.5 | 2 of 2 |
| UB | 12 | 0 | 47 | 1 of 2 (the older) |
| UAI | 10 | 26 | 38 | 2 of 2 |
| VELVET | 5 | 32 | 36 | 2 of 2 |
| BR | 31.5 | 23.5 | 34 | 2 of 2 |
| POWER | 7 | 23.5 | 25 | 2 of 2 |
| 1000RATS | 7 | 8 | 16.5 | 2 of 2 |

- 8 of 14 readable coins have fills in both fit months, 6 in one: four of those 6 only in the later month, two (IDOL, UB) only in the older one, so they have no capital in the latest fit month; v4 takes a coin's gate cap from its latest fit month WITH a capital (§ 6.2 of v4).
- The loss is still turnover (H1): of the 33 fitted coins 19 have a test median < 5 (15 of them a median of 0); 26 coins with a test median ≥ 5 are not fitted (pooled fit median < 15). The second fit month lifts the fitted count from 18 to 33 and the readable count from 11 to 14 (+3); a third fit month for this test month is not counted (not built). On the seen test month a third month still adds +6 (11 → 17), so the readable count keeps rising with months.
- A coin whose fills sit in one burst can pass the pooled bar alone (IDOL: 184 fills, all in 2026-07-14 … 2026-08-13): rule (i) counts fills, not independent bursts (~2 units per coin per month, H3); the pick bar and the two nulls of v3 stand as the guard.

## 4. Controls (counts only)

1. **Step 0a reproduced.** `alpha-wick percoin step0` over the stored A and B walks gives the v3 report **byte for byte**: 50 lines, md5 `1a9b4c3cd41dc9d864c4daf0574060e5` equal to the body of `step0a.md` (everything before «Provenance»). The first run is the control the critic asked for (H10); A: 11 805 S fills, 57 coins, 24 with median ≥ 15; B: 9 613, 63 coins, 17; how-3 closes 0 of 11 805 and 0 of 9 613; same-price pairs 0.
2. **H9, the same-price join.** `step0-control.md` adds the pair count over the exactly joined keys only (keys whose row count differs from their fill count left out): **0 in all 16 parts**, by the walk's exit time (A, B) and by the engine's `t_out0` (B). The 0 of A no longer rests on keys joined by occurrence only.
3. **The month pipeline reproduces R7.** The new script (`tools/p42/tk1125/run_percoin_months.sh`) run on 2026-09-14 … 2026-10-13 gives context files whose md5 equal R7's stored context (windows `25bbb659…`, tk `ddcac59c…`, rank `d03b696f…`) and entry files **byte-identical to R7's stored pass 1 in all 8 parts** (9 724 rows).

## 5. Wall of each step (измерено; the engine lock wait is not inside)

| step | wall | what |
|---|---|---|
| context build, 2026-07-14 … 2026-08-13 | **35.2 s** | Python exporter (glue), 3 threads, 1 373 windows |
| context build, 2026-08-14 … 2026-09-13 | **31.5 s** | the same, 1 412 windows |
| context build, 2026-09-14 … 2026-10-13 (control) | 35.4 s | the same, 1 291 windows (R7: 35 s) |
| entry engine pass 1, the three months | 30.9 s / 32.2 s / 30.5 s | `alpha-wickentry run --cut-end`, 3 threads, 8 variants (R7: 14.7 s on 8 threads) |
| one month, context + entries | ≈ 66 s | the cost of one more month in the blind check |
| the three months in all | 195.7 s | |
| coverage check (tick store, NATR) | 1.5 s / 1.6 s | `r7_inputs_check.py` |
| `percoin step0` over A and B (16 parts) | 0.40 s (0.42 s with the script) | the standalone counter: 0.22 s (1.8×: the crate reads every column of every fills file) |
| `percoin blind` over 4 months, 2 test months | 0.68 s | |
| release build of `alpha-wick` on srv | 3 min 27 s | the runner's target |
| gates | tests 13 of 13 ok, clippy `-D warnings` clean, lint budget 8 of 8 | `vps-check.sh` |

Speed: the count is 0.40 s against the base 0.22 s (1.8×). **Slow: the entry run is 30.5 – 32.2 s against the base 14.7 s (2.1×) because the unit ran 3 threads and the base ran 8; the context build is ≈ 33 s a month, half of the 66 s a month.** The next month would have cost ≈ 66 s more. Lever used: the count first, and no month added after the bar was reached (the months 2026-06-14 … 2026-07-13 and earlier were not built).

## 6. What was not checked, and what the counts do not say

- **S is not walked on the two new months.** The pooled fit uses entry counts there (an upper bound); the measured S / entries ratio of the two stored months is 0.985 – 0.989 with no coin crossing the bar of 15, and the 15.5 column gives the same 33 / 14. A walk of S on the two months may still move a coin or two (не посчитано until walked).
- **No fit, no pick, no n_aff, no rule (ii)** was run: 33 fitted and 14 readable are bounds from rule (i) alone, as in step 0a. Rule (ii) (n_aff ≥ 2 on a lever cell), the pick bar and the LOFO can only lower both. The label BLIND needs |R| < 10 or n_fit < 20 after them; step 0b of the run says.
- **Pooling doubles the weight of a one-month burst** (IDOL, UB, FLOCK, HEMI, FF, VTHO: the fills sit in one month); a pooled median of 15 is 7.5 fills a month.
- **The 2026-10-14 … 2026-11-13 test is a seen month**; its counts are printed for the secondary direction only.
- Months before 2026-06-14 are not built. The month 2026-06-14 … 2026-07-13 was built later, for the cut capitals only (J7, § 7); v5 drops the median fallback.

## Files

`kb/task/TK-1125/per-coin/step0b/`: `step0b-counts.md` (all tables), `blind-coins-<test month>.csv` (per coin: the test and the pooled fit medians for every k, entries and mixed), `step0-control.md` (the control run), `parts-control.tsv`, `parts-blind.tsv` (the manifests), `wall.txt`, `inputs-check-<month>.out`, `entries1-<month>.json`. On srv: `/data/tk1125/percoin/` (`<month>/ctx`, `<month>/entries1`, `bin/alpha-wick` md5 `8094043a4f502ec83b9555e206f2dab4`, built from this branch). Glue: `tools/p42/tk1125/run_percoin_months.sh`, `run_percoin_step0b.sh`.

## 7. Addendum (v5, 19.12.2026): the J1 pick bar and the month 2026-06-14 … 2026-07-13

Owner words: «задача стояла такая что каждая монета индивидуальна». Label: измерено (counts only; nothing was walked, no dd, no money, no net).

**The bound of |R| under the J1 bar (the pick bar scaled to the coin's own fit months, 5 of 8 per month the coin has fills in): primary test, two fit months: 33 fitted, 14 readable, 14 pickable. Under v4's bar (10 of 16 for every coin) the bound was ≤ 8.** The 6 coins with fit fills in one month only (FLOCK, HEMI, FF, VTHO: only 2026-08-14 … 2026-09-13; IDOL, UB: only 2026-07-14 … 2026-08-13) could reach 8 of 16 at most; they now need 5 of 8.

| test month | k | fit months added | fitted | readable | pickable = the bound of \|R\| | at a fit median ≥ 15.5 (fitted / pickable) |
|---|---|---|---|---|---|---|
| 2026-09-14 … 2026-10-13 (primary) | 1 | 2026-08-14 … 2026-09-13 | 18 | 11 | 11 | 18 / 11 |
| | **2** | + 2026-07-14 … 2026-08-13 | **33** | **14** | **14** | 33 / 14 |
| | 3 | + 2026-06-14 … 2026-07-13 | 44 | 15 | 15 | 44 / 15 |
| 2026-10-14 … 2026-11-13 (secondary, seen; mixed basis) | 1 | 2026-09-14 … 2026-10-13 | 17 | 7 | 7 | 17 / 7 |
| | 2 | + 2026-08-14 … 2026-09-13 | 32 | 11 | 11 | 30 / 9 |
| | **3** | + 2026-07-14 … 2026-08-13 | **45** | **17** | **17** | 44 / 16 |
| | 4 | + 2026-06-14 … 2026-07-13 | 58 | 22 | 22 | 57 / 21 |

The first k that reaches the bars (20 fitted, 10 pickable readable) is 2 for both tests, as in v4. The rows with 2026-06-14 … 2026-07-13 as a fit month are information only: v5 does not use that month as a fit month (it has no S or option walk; half the entry rows of a later month, 4 152 against 7 767 – 9 724). Coverage of the primary's readable coins at k = 2: fit fills in both months 8, in one 6, in none 0; the secondary at k = 2: 7 / 4 / 0. The counts-level condition for «pickable» is: informative parts (parts with ≥ 1 fill of the coin) ≥ 5 n_m(x). It is a ceiling: rule (ii), the picks and LOFO can only lower it, and the margin over the bar of 10 is 4 coins (if 5 of the 14 are lost, 9 < 10: BLIND, decided at step 0c on the true counts).

**The month 2026-06-14 … 2026-07-13 (J7), built with `tools/p42/tk1125/run_percoin_months.sh`:** 1 312 windows, 78 coins, 4 152 entry rows; context 31.1 s, entry pass 1 32.0 s, input check 0.8 s (0 tick-store days missing, NATR NaN 0), capital stage 0.05 s (`alpha-wick capital` with `-` run dirs): **56 coins with a capital, 22 without**; md5 of windows `188b97bd5a476c7811d49e363fe3c717`, tk `b2079e6175ecc5f87e35dd676abaffce`, rank `6d306a08a2069bd9b4c1bd3ac3a2349f`, natr `3fa6bc91f07355f65c9f090c67213f8a`. Its capitals feed the `--cut-caps` of 2026-07-14 … 2026-08-13. Measured against the coins with entry fills in 2026-07-14 … 2026-08-13: 27 of 57 have no capital in 2026-06-14 … 2026-07-13, so the cut options C1 – C6 have no trigger on them in that fit month (the walker's rule: a coin absent from the cut-caps file never triggers); no pooled value is made up for them.

**Controls after the J1 change.** `alpha-wick percoin step0` still equals the v3 step 0a body byte for byte (wall 0.27 s). 14 of 14 `percoin` tests pass on srv, `cargo fmt --check` and `clippy -D warnings` clean, the lint budget unchanged (8 of 8, no hit in `percoin`). Counting binary (release, srv): md5 `fca7a468b7940e6b36eb03660eeb5ddf` (the v4 binary `8094043a…` is kept as `bin/alpha-wick-v4`). Wall: step 0b over five months 0.46 s (the 14.06 month's build above is the only slow step).

Files added: `step0b/capital-2026-06-14_2026-07-13/` (`capitals.csv`, `no-capital.txt`), `step0b/inputs-check-2026-06-14_2026-07-13.out`, `step0b/entries1-2026-06-14_2026-07-13.json`; the csv, `step0b-counts.md`, `parts-*.tsv`, `step0-control.md`, `wall.txt` are refreshed with the five-month recount (new csv columns `fit_parts_with_fills_k*`, `pickable_k*`).
