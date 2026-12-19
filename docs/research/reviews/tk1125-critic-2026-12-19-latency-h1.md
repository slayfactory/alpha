# TK-1125 critic — latency H1 result (LAT-COUNT, PS-1422 / L-1022), 19.12.2026

Read: branch `t3/ab3231f6` @ d3551108d — `kb/task/TK-1125/latency-msgs/README.md`, `STATE.md`, `data/h1/{A,B}/*.csv`, prereg v3 `kb/task/TK-1125/latency-msgs-prereg.md` (§ 1, § 4, § 7, § 9, § 11), Chronicle L-1022, `kb/decision/В-342.md`, the card section in `kb/task/TK-1125.md`, `src/wickwalk/kernel.rs` (the `lat` sites). Recounts below are mine, from `events-{A,B}.csv` (the per-part rows), not from the README.

Owner words: «у нас конвенция скорости» · «не надо считать переставления лимиток и лимиты бинанса» · «кроме разве что ситуации когда это индикатор для чего то»; the run's own: «титровать до 2 мс», «ага в целом ускоряйся».

**Verdict: FIX (text only; no re-run).** The numbers reconcile and the label is the registered one; the headline sentence («monotone 6 → 4 → 3 → 2 in both months», «carried by few coins») hides two things the table can show: the money is almost all exits, and the 3 ms and 6 ms rungs rest on single events.

## Scope vs owner words

Scope vs owner words: in scope — 6 / 4 / 3 / 2 ms is «титровать до 2 мс» plus the registered 6 ms mirror; H2 stopped at once after В-342, no new message runs, the account split not written. One miss: `STATE.md` still carries the H2 labels (FIX 5).

## Speed first

Speed first: one entry pass per month with `--lat 6,4,3,2` (51.7 s A, 42.9 s B against the plan's ~60 s; measured) — the lever was used. The walk stage is slow: 48 walks in 218 s = 0.22 walks/s against the registered base 1.23 cell-walks/s (5.6× slower); the README gives «waits for the engine lock … not profiled», with no count of the wait. Over 2× the base with an unmeasured cause (FIX 6).

## Checks asked by the brief

1. **Label = the reading rule.** Yes. § 11 registers one label, LAT-COUNT, with the count, coins ≥ 1 / ≥ 5 distinct, money per coin (%, $ last) and total $, with / without CROSSING, classes, monotone listing, step-0 ceiling beside. All printed. «Crossing credit» correctly not used: ex CROSSING 42.92 of 43.66 $ (A 2 ms), equal elsewhere. Coins ≥ 5 is counted on distinct events (A 2 ms: AIN 9, IDOL 11, THE 6, UAI 6 = 4), as § 7 says. Per-coin sums reconcile with the summary (A 2 ms: 15 rows sum to 43.65 $).
2. **«Mean of 8 parts» — parts with counts.** Not shown in the README (only the mean and «parts with an event»); § 7 says «all 8 parts are printed per coin» and «sums … over the 4 phase groups». My recount, money of the changed events per part, $ (events in brackets):

| month, lat | r2-ph0 | r2-ph250 | r2-ph500 | r2-ph750 | r3-ph0 | r3-ph250 | r3-ph500 | r3-ph750 | mean | groups > 0 |
|---|---|---|---|---|---|---|---|---|---|---|
| A 2 ms | 20.3 (18) | 11.6 (11) | 136.0 (7) | 7.5 (20) | 20.6 (13) | 9.7 (9) | 136.0 (7) | 7.5 (20) | 43.66 | 4 of 4 |
| A 3 ms | 11.5 (6) | −15.8 (4) | 111.8 (3) | −0.3 (15) | 11.5 (6) | −15.8 (4) | 111.8 (3) | −0.3 (15) | 26.78 | 2 of 4 |
| A 6 ms | 16.6 (10) | −12.7 (12) | −68.6 (6) | −36.5 (16) | 16.0 (7) | −12.7 (12) | 8.8 (5) | −20.1 (13) | −13.66 | 1 of 4 |
| B 2 ms | −0.4 (8) | 16.7 (5) | 18.9 (15) | 10.2 (12) | 7.6 (8) | 16.7 (5) | 18.9 (15) | 46.4 (14) | 16.87 | 4 of 4 |
| B 3 ms | −10.3 (4) | 0.7 (2) | 1.4 (7) | 1.4 (3) | −2.3 (4) | 0.7 (2) | 1.4 (7) | 35.7 (4) | 3.58 | 3 of 4 |
| B 6 ms | 2.0 (9) | 6.7 (1) | −4.0 (10) | −16.6 (11) | 1.2 (7) | 6.7 (1) | 0.1 (9) | −125.7 (9) | −16.20 | 2 of 4 |

   Monotone 6 → 4 → 3 → 2 per phase group: A 2 of 4 (ph500, ph750), B 2 of 4 (ph500, ph750). The sentence «monotone in both months» is true of the sums only.
3. **Per-coin trigger.** Correctly not fired: the registered trigger is ≥ 10 coins with ≥ 5 re-assigned prints (step 0) in both months; the largest per-coin step-0 count over 8 parts is 4 (A: QUSDT, AINUSDT; B: AINUSDT). Even on the observed distinct events (not the registered measure) it is 4 (A) and 3 (B) coins, below 10.
4. **Look-ahead in the latency shift.** None found. Entry decisions stay on the lat-0 grid (prereg § 1, `run.rs:364, 370`); the scan shifts by `lat`. In the walker every `lat` site sends at `tk + lat` from a decision at `tk` (`kernel.rs` 749, 850, 866, 1091, 1162), the gate reads `t − lat` (713, 965), the worst-print scan keeps prints at least `lat` old (874–880). A lower `lat` sees fresher prints but never a print after its own send. The CROSSING skip on the decision second is the one model credit; it is flagged and ex-CROSSING columns are printed.
5. **H2 against В-342.** README, card and L-1022: clean — counted once, «no label and no verdict». `STATE.md` (committed in `kb/`) still says «k = 8 of 8 over on both counters in both months -> `ca` OVER, `cb` OVER» and «NOT-COUNTED» for `d4` / `b1` / `rwb`: a reading built on H2. `data/h2/*/reading.csv` carries OVER as a column; as a raw record that В-342 keeps («stays as a record») it may stay.

## Opening the sum (move 6) — what the headline hides

- **By class: the money is the exit channel.** A 2 ms: EXIT-MOVED / exit-only +41.71 $ of +43.66 (96 %); entries (LOST −1.47, GAINED +3.42) +1.95 $. B 2 ms: exit-only +16.00 of +16.87 (95 %); entries +0.87 $. The README says «about half of the events are exit-only» (54 / 105, 50 / 82) — true of the count, not of the money. The thesis' mechanism (§ 3: «place the rung orders 1 – 2 ms earlier … the prints in the 2 – 4 ms head meet the new order») carries about 4 – 5 % of the 2 ms money; the exit sent 2 ms earlier carries the rest.
- **One moment carries month A.** `UAIUSDT` 2026-11-03 13:58:36.8, rung 9, exit-moved: +114.09 $ in r2-ph500 and r3-ph500, −23.42 $ in both ph750 parts (the same market moment, opposite sign by phase). Net (2 × 114.09 − 2 × 23.42) / 8 = +22.67 $ = 52 % of A 2 ms, and +22.08 $ = 82 % of A 3 ms. Without the +111.75 $ events alone A 3 ms is −1.16 $.
- **Month B.** `QUSDT` exit 2026-09-27 14:32:55.762 moves +10.1 – 10.4 $ in all 8 parts (the steadiest event of the run: +10.28 $ mean = 61 % of B 2 ms). `QUSDT` GAINED entry 04:25:01.754 in r3-ph750 only, +34.23 $ → 4.28 $ of the mean: more than all of B 3 ms (3.58); without it B 3 ms is −0.70 $. B 6 ms: one part (r3-ph750) is −125.7 $, = 97 % of −16.20; inside it three `QUSDT` LOST entries (−37.0, −39.8, −51.2 $).
- **A 6 ms:** `PTBUSDT` one GAINED entry in one part, −77.41 $ → −9.68 $ = 71 % of −13.66.
- § 1 model [c17] exceeded: it bounded root events at ≲ 75 (A) / ≲ 55 (B) before de-duplication; counted 105 / 82 at 2 ms (+40 % / +49 %). The conclusion it served (no 10 coins with ≥ 5) still holds (4 / 3); the README does not list it as a deviation.

## Four cells (prereg § 11 asks the critic to place them)

- «2 ms adds money against 4 ms» — **true+, weak**: positive in 8 of 8 phase groups (4 per month), but small (+43.66 / +16.87 $ a month over 57 / 63 coins) and 95 – 96 % exits.
- «Monotone 6 → 4 → 3 → 2» — **partly false+**: holds on the sums; per group 2 of 4 in each month; the 3 ms rung's sign rests on one event in each month (UAI A, QUSDT gained B), the 6 ms rung on one event (A) / one part (B).
- «Per-coin money moves on ≥ 10 coins» (the brief's thesis, first half) — **false− by design, not tested**: the count could not reach it (registered, § 1 [c17]); not a «no».
- «Entry re-peg speed carries the money» (the thesis' mechanism) — **true−-leaning**: entries +1.95 / +0.87 $ at 2 ms; the tape does not see queue or post-only reject, so this is a ceiling, and a ceiling near zero.

## False positive / false negative

False positive: the 2 ms edge — best phase group carries 78 % in A (ph500: 136.0 of the 4 groups' 174.6), 42 % in B (ph750); one market moment carries 52 % (A, UAI) and 61 % (B, QUSDT exit); the top-10 events carry 91 % (A) and 95 % (B); month A gives 72 % of the two months' sum (43.66 of 60.53). The 3 ms rung: one event > 100 % of its sum in B, 82 % in A.
False negative: no lower-money variant is steadier — 3 ms is positive in 5 of 8 groups and 2 ms in 8 of 8; the entry-only channel (dropped from the headline) is +1.95 / +0.87 $, steadier only in being near zero; 6 ms is negative in 5 of 8 groups, the mirror behaves as expected.

## FIX (text only)

1. `README.md` Result, bullet «Direction» (l. 18), the card section of `kb/task/TK-1125.md` and L-1022 (a Chronicle amendment): replace «monotone 6 → 4 → 3 → 2 in both months» by «monotone on the sums; per phase group 2 of 4 in each month; 2 ms positive in 8 of 8 phase groups; 3 ms rests on one event per month (A `UAIUSDT` 03.11 13:58:36 = 82 %, B `QUSDT` 27.09 04:25:01 > 100 %); 6 ms on one event (A, `PTBUSDT` 71 %) / one part (B, r3-ph750, 97 %)».
2. `README.md` Result: add the money by class — exit-only 96 % (A) / 95 % (B) of the 2 ms money, entries +1.95 / +0.87 $ — beside «about half of the events are exit-only» (l. 20).
3. `README.md` H1 sections: print the per-part table (8 parts × money $ × events, per month and latency, as above) and the 4 phase-group sums (§ 7: «all 8 parts are printed», «sums … over the 4 phase groups»); the tables script `tools/p42/tk1125/latency_h1_tables.py` can derive it from `events-*.csv`.
4. `README.md` Result l. 11 / 14 / 18, card, L-1022: the «% of the coins' summed capital» (+0.037 % / +0.013 %) is a pooled number § 7 forbids («no result is pooled across coins»); drop it or mark it «ours, not registered»; the registered total is the $ sum.
5. `kb/task/TK-1125/latency-msgs/STATE.md`: remove «-> `ca` OVER, `cb` OVER (V10 and V60)» and the «NOT-COUNTED» label (or rewrite as «counted once, no label, В-342»); the H1 heading «CODE WRITTEN, NOT BUILT, NOT RUN» is stale — mark done or drop the section.
6. `README.md` Speed bullet (l. 22): the walk stage 218 s for 48 walks is 5.6× below the base 1.23 walks/s; add the engine-lock wait in seconds (the journal / unit log) or «Slow: unmeasured».
7. `README.md` Deviations: add «§ 1 model ≲ 75 / ≲ 55 root events; counted 105 / 82 at 2 ms (+40 % / +49 %); the per-coin conclusion it served still holds (4 / 3 coins with ≥ 5 distinct)»; replace «the four cells … are not placed» by a pointer to this record.
8. `README.md` Next 2: the queue / post-only modelling names entries; the money is exits — name the exit channel (the taker / maker exit sent `lat` after the decision, `kernel.rs` 749 / 1023–1091) as what the 2 ms money depends on, and its model limit (a taker exit at the first print after `tk + lat`, no depth, inside wick moments such as UAI 03.11).

## Development

- What works: 2 ms is positive in every phase group of both months; the direction is consistent, the size small.
- Why: an exit (taker trigger or maker exit) sent 2 ms earlier meets an earlier print in a fast wick; the entry head / tail swaps nearly cancel.
- Next: (a) an exit-latency-only variant (entries at 4 ms, exits at 2 ms) — tests the channel that carries 95 % of the money, cheap on the same walks; (b) the per-coin case `QUSDT` B (one exit event in 8 of 8 parts) and `UAIUSDT` A (same moment, +114 / −23 $ by phase) as the phase-sensitivity yardstick, «found after the look» → a new prereg on unseen days; (c) the queue / post-only reject on entries — its ceiling is already near zero (+1.95 / +0.87 $), so it ranks below (a); (d) outsider: a slower exit (6 ms) loses −5.68 $ (A) on exits — a jitter model of exits may matter more than a lower constant.
