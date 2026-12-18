# TK-1125 size levers, month result: critic reading (2026-12-19)

Read: `kb/task/TK-1125/size-levers/README.md` on `t3/tk1125-size-levers-run` @ 62d4bc9e9 (with `git show`), against the protocol `kb/task/TK-1125/size-levers-prereg.md` (master; Chronicle PS-1421), result entry L-1019 (verdict empty). Owner words: «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард».

## Verdict: FIX (text and one rule question; no label and no count changes)

The § 6 counts and the § 11 labels are right: I recounted all 18 cells from the raw numbers of `run/labels/parts.csv` (144 rows; my own awk, not the Python reader), and every condition, k and label agrees. The FIX items are a mis-statement of what check 5 proves, a missing comparator line, and the В-339 question on the Python label reader. The reading may go to the coordinator once they are fixed or answered.

## Findings

1. **Counts and labels reproduce (measured).** The three conditions were recomputed from the dd / money / w5 columns, not from the flag columns. Flag differences: 0 of 144. k = 1 for `ctrl-live-scut2-f0.25` and `stk-rgk0.25-offw-scut2-f0.25`, 0 for the rest. Money holds in 2 of the 96 cut-cell parts, so it fails in 94. No host money ≤ 0.
   The label order of § 11 (LESS / MORE first, then SIGNAL, NULL-NOMINAL, COUNT-ONLY, DD-BOUGHT, CARRIED-BY-FEW, MIXED, NO-DD-EFFECT) gives:
   - 11 `LESS-SIZE`, 2 `MORE-SIZE`, 3 `DD-BOUGHT-WITH-MONEY` and 2 `NO-DD-EFFECT`;
   - the DD-BOUGHT cells have dd lower in 7 / 8 / 6 parts, with money failing in 6 / 8 / 5 of those;
   - the `-natrsz` cells have dd lower in 3 and 0 parts.
   With k < 5 everywhere, § 8 runs no null. Hashes: the `cut-caps.csv` blob is `0456d6ba…` and the `natr-k.tsv` blob is `35c0749f…`, both as reported (deviation (d): a typo in § 6 and a CRLF checkout; no input changed).
2. **Deviation 4 (exposure aggregate) does not move a label.** The only straddling cell is `stk-rgk0.25-offw-scut2-f0.5`. It is below 0.9 in 7 of 8 parts (0.864 – 0.895; r3-ph500 0.909), so it is `LESS-SIZE` by the sum and by a part majority. Read as any-part-above, it would be `DD-BOUGHT-WITH-MONEY` (dd lower 6, money fails 6). Neither reading reaches k ≥ 5.
3. **Check 5 is not independent (FIX the README sentence).** `sizenull` calls the same `run::walk_coin_ext` / `walk_window_null` as the walker (`src/wickwalk/sizenull.rs:19-21`). The 432-pair agreement (max 5.0e-7 pp, 0.005 $) therefore proves file I/O and table consistency. It does not prove a re-sum of the cut marks (§ 10 item 2). The marks of the cut piece rest on the unit test alone. This changes no label: the failing condition is money (net $ of the rows, not the marks) in 94 of 96 cut parts. A marks error could only move a cell among DD-BOUGHT / LESS / MIXED / NO-DD, never to k ≥ 5. Required: reword «independent in-memory walk» to «the same kernel through the null's in-memory path; a file and table consistency check».
4. **Is the cut mis-sized so that money fails by construction? Partly.**
   - **Cells with exposure < 0.9 (8 of 12, plus the straddler).** The 8 are below 0.9 in every part, the straddler in 7 of 8. For them money ≥ 90 % needs money per unit of exposure > 1, i.e. the cut itself must earn. That bar comes from the thesis (the coordinator's words, not the owner's), and it is close to unreachable for a pure size reduction.
   - **The other 3 cells (`scut2-f0.25` on both hosts and `stk-rgk0.25-offw-scut1-f0.25`), with exposure 0.907 – 0.943.** For them the bar is reachable, and they fail on the data: money per unit of exposure is 0.90 – 0.91. The cut takes size off stacks that later recover, which is the opposite of H1 at 1 – 2 R.
   - **How often the trigger fires.** R = 1 fires on 369 – 486 of 1 359 – 1 612 fills per part, ≈ 27 – 30 % of fills (`size/<part>.tsv`, `ctrl-live-scut1-f0.25`). A 1 % capital loss is a normal wick depth here, not the tail. That is a reason for a deeper or NATR-scaled trigger as a new trial, not a reason to doubt this reading.
   - **The fallback capital.** 28 of 57 coins take the 2 000 $ fallback, so their trigger is a median, not their own. This does not change the reading.
5. **Missing comparator: uniform downsizing (add a descriptive line).** Holding less of everything scales dd and money alike, so a size lever earns its keep only where dd ratio ÷ money ratio < 1. Means over parts (measured, `parts.csv`, post-hoc, no label reads it):
   - every cut cell is 1.05 – 1.88, i.e. worse than trading smaller;
   - `-natrsz` is 1.54 / 1.82;
   - `ctrl-live-rwB` is 1.01 and `-rwF` is 1.02 / 1.09;
   - only `stk-rgk0.25-offw-rwB` is below 1: 0.896, < 1 in 6 of 8 parts.

   This is one cell of 18 with no null, so it is a development path (an exposure-matched back-loaded tilt on the stop host), not a signal. The README's «per unit of exposure … 1 = what a proportional change of size alone would give» holds only for uniform scaling. A targeted cut removes $-seconds from long-lived losing stacks, so $-seconds over-counts the size removed. Say so beside the column.
6. **«зависимость объёма от натра» is tested at one reading, and NO-DD-EFFECT is not an artefact of K.** K = 0.0072 is the fill-weighted harmonic mean of the NATR fraction (§ 6). The realised mean multiplier per part is 0.994 – 1.014, and the multipliers run 0.10 – 2.83, so size really moved. dd rose (1.13 / 1.39 of the host) and money fell (74 / 77 %), mechanically: size went to low-NATR coins, which earn less per fill. Caveat that changes nothing here but matters next: the metric is the largest coin dd in % of a FIXED per-coin capital (sized at m = 1). A coin given m up to 2.8 is over its own capital, so any reallocation at a matched total tends to raise the max (the max is convex). The question «is inverse-NATR a better key than a random key with the same sizes» (the permutation null) is unanswered because k = 0. The label `NO-DD-EFFECT` reads «did not lower»: the README states the rise, keep that beside the label.
7. **«смена весов» is tested, but not at matched size.** The ±0.5 tilt realised 1.30 / 1.34 (rwF) and 0.70 / 0.66 (rwB) of the host's exposure, because deep rungs fill less. H2 («at the same total») is false on the fills, and the exposure-first labels pre-empt the reading. The protocol foresaw this (§ 6 «measured and reported»). Next: an exposure-normalised tilt (README lists it).
8. **Deviation (b): Python label reader vs В-339.** В-339 allows Python as «drivers, tables, plots». The reader applies the pre-registered decision rule: thresholds, per-condition counts, label order. That is a research step, so it is computing by В-339's own list («research passes … nulls»). The verifier rule makes new Python computing code a RETURN finding. Here it is harmless for the numbers: the k matches Rust `k_cell` 18 of 18, and my independent recount matches. But the rule is the owner's. Required: either a Rust `labels` output in `sizenull` / `tables` before the next size run, or the coordinator records explicitly that a label reader over Rust CSVs counts as «tables». The critic does not decide the owner's rule.
9. **Deviation (c): `--check-full` not run on the other cut cells.** Correct: no null ran, so the reuse path was never used for a reading. It must run before the first cut-cell null of any later section.
10. **Seven moves, pushed the other way.** Could the levers work and the reading miss it (false negative)? The 90 % bar is the coordinator's and couples dd with keeping money. Exposure-first labels hide the efficiency question for 13 of 18 cells. The NATR metric penalises reallocation. The cut trigger sits inside the normal wick depth. Only one month, already seen, was walked. All of these are open paths, not a closure. The README's «what stays open» names most of them; add finding 5 and the trigger depth in NATR units.

## Scope vs owner words

Scope vs owner words: 3 of the 7 asked items covered, one reading each; detail below.

The owner asked «ты тестил …» for seven items. This result covers three: «снижение объёма» as an in-stack cut after a marked loss of 1 – 2 R, «зависимость объёма от натра» as size ∝ 1 / NATR at a matched total, and «смена весов в сетках трейлов» as ENTRY-ladder rung weights ±0.5. Each is one reading (§ 1 names the readings not covered: a cut after realised losses across stacks, weights of an exit ladder). Stop trading / shortlist / stop list are part 2 (`coin-levers/`). «цель по достижению прибыли рискревард» is not run. The honest answer to «ты тестил» for these three is «yes, at one reading each, on one seen month; none lowers the drawdown more cheaply than trading smaller, except one post-hoc cell (finding 5)».

## Speed first

Speed first: wall 445 s; 308 s of it (69 %) re-walks the stored walk; lever below.

- Wall 445 s, build excluded (measured).
- Walk: 136.7 s for 160 cell-parts at 8 threads, 1.17 cell-parts / s. The protocol model was ≈ 100 s at 3 threads; the run was ≈ 1.4× over it with srv load 6.5 from a neighbour build. That is under 2×, and the stated cause is plausible.
- **Lever:** the count stage took ≈ 308 s of the 445 (69 %). It ran 27 `sizenull --draws 0` jobs, each re-walking the host and the cell in memory, although the walk had already written `rows.f64` / `m.f64` for all 20 cells. The host was walked about 27 extra times. Reading the counts from the stored walk, or one in-memory pass per part for all cells, would cut that stage to seconds (модель). Because the walk is shared code, it would lose nothing as a check (finding 3).
- No null ran, so the null speed (6.59 variants / s, § 13) is unchanged and untested on the month.

## False positive / False negative

False positive: Low: no cell counts, and no label reads as the thesis. The one positive-sounding sentence is «dd per unit of exposure below 1 at f = 0.25» (0.945 – 0.990). It has no null, and it uses a normaliser that is not neutral for a targeted cut (finding 5), so it must not reach the owner as «the cut helps».
False negative: Medium. The money bar makes every lever with exposure < 0.9 fail unless it earns. The NATR test uses a metric that penalises reallocation. The cut trigger is at normal wick depth. The rung tilt is not size-matched. The one cell that beats uniform downsizing (`stk-rgk0.25-offw-rwB`, 0.896) was not a pre-registered reading. Any «size levers do not work» sentence would overreach; «these settings, on this month, do not beat trading smaller» is what the data hold.
