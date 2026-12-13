# TK-1037 critic: protocol DRAFT, event-driven retest family (2026-12-13)

Object: `kb/task/TK-1037/protocol-draft.md` and `kb/task/TK-1037.md` at `dacb27ccf` (branch `worktree-agent-a461c7fe114627a13`), with `kb/task/TK-1029.md`, `kb/task/TK-1029/retests.csv`, H-375, H-401, В-273, RULEBOOK §2–§5.
Verdict: **FIX** (10 items below; 2 are rigid measurement items: look-ahead at the arm-K decision time, and the FALL4 anchor; 1 is a framing item: the owner's reading has to run as a variant). Not a run verdict: nothing was run, no cell is claimed.
Critic hygiene: I did not join `visibility.csv` with any label. The label-only counts below (FAILED × FALL4, peak vs `p_in`, label clustering by day and month, rt exit time vs `t_in`) come from `retests.csv` alone.

## 1. Framing check (his / ours)

| item in the protocol | his / ours | changes his object? | action |
|---|---|---|---|
| two families on the same rows, «то есть разные» | his | no | – |
| return exit off or loosened on a retest | his («для ретестов на время можно выключить или ослабить выход по возврату за уровень») | – | – |
| **arm K = the 72 retests that start while our trade is still open** | ours (TK-1029 retest = band entry after a 1 % break, «my addition» TK-1029 line 22) | **yes, partly.** His return exit fires at a return to the level. Of 441 rt exits in the 615 trades, 230 fire before the TK-1029 retest starts, and 27 inside the 72. If the exit is switched off, the 230 trades stay open into their retest. Arm K = 72 is the population *under the very exit he wants switched off* | FIX 1: run his reading as a variant (arm K′). No owner question is needed, because both readings can run |
| «ивен дривен» = 7 tape sensors read **once at `t_in`**, actions = keep / add / stay out | ours (H-375 note by the coordinator) | narrows his frame. В-273 is «в моменте менять стоп и его длину… объём, ведение позиции, вход выход», and «торговля на основании событий, не конкретных просто событий». The sensor list is broad (no В-273-style narrowing to one event kind). The *timing* (one snapshot) and the *action set* (no stop or size change) are narrower | FIX 2: add one in-the-moment variant to stage B |
| «alt-market move» = BTCUSDT 5 min | ours (declared) | no | keep. Market breadth stays an outsider |
| FAILED = band top L × 1,005 first; held = 0,3 % turn; break 1 % | ours (TK-1029, inherited) | no for this family | FIX 4 states what FAILED measures |
| FALL4 = −5 % in 4 h **from the retest peak** | ours | no, but it is mis-anchored | FIX 3 |
| sensor gate on arm K, arm A (add or enter after exit) | ours (declared) | no | – |
| round-number thresholds from label-blind quantiles | ours | no | judged clean in §3 |

The В-273 frame line («в моменте менять стоп…») is missing from the §1 table of the draft. Add it there (line 14 area); it is the owner's frame for the whole family.

## 2. Do the data see each sensor at the decision moment (look-ahead)

| sensor | window end | verdict |
|---|---|---|
| T1–T4 tape (N10, buy share, b_pre, wave peak) | `t_in` inclusive; b_pre ends at t_break − 60 s | causal **if** the last 10-s bin of the wave peak is cut at `t_in`. The bins are aligned at t_break − 60 s, so the last bin generally ends after `t_in`. The draft does not say that the bin is truncated → FIX 5 |
| T5 / T6 BTC 300 s | `t_in` | causal. But §6 says 300 s and §10 Gate 0 says «widened to t_in − 330 s» (line 121), which gives two definitions → FIX 6 |
| T7 liquidation, E clock | E ≤ `t_in` | causal (E is the exchange publish time, the earliest anyone sees it). The forceOrder stream sends at most one print per symbol per second, so the counts are lower bounds; the binary flag is robust to that |
| spot-perp gap | `t_in` | seen thin (114). Descriptive only: correct, no proxy is run |
| wall T8, H-401 | – | **not seen (0 / 367)**. Correctly marked as needs-data; the L2 cost is stated |
| **arm-K decision time** | the draft uses `t_in` | **look-ahead on part of arm K.** In the 27 arm-K rt cases our exit fill comes 1–4 ms after `t_in` in about 9 cases (`ext − t_in`: 0,001 / 0,001 / 0,002 / 0,003 ×5 / 0,004 s; median 0,092 s). With the 4 ms delay the rt trigger was then **before** `t_in`. The decision to keep must be taken at the rt trigger, not at the band entry → FIX 7 |

## 3. Thresholds from the «label-blind probe»: clean?

Clean, with conditions. The thresholds are quantiles of the sensor marginals (q82, q78, q19, q25, ±10 bps), rounded, one per sensor. No label was used, so no outcome leaks, and the degrees of freedom are about 1 per sensor. The baseline change (the break wave was taken out of b_pre) has a mechanical reason and was made blind. This counts as «frozen from label-blind marginals of the same rows», which is a valid prereg and not «found after the look». Using quantiles of both years does not spoil the year pair, because no y is used.
Conditions (FIX 8): the claim «no label read» is a claim about the process, not about the data structure (`visibility.csv` joins to `retests.csv` on sym + t_in in one line). So:
- commit `probe1037b.py` into `tools/p42/tk1037/`;
- record the sha256 of `probe2.csv`;
- write the thresholds into the Chronicle with `psec add --prereg` **before** any script joins a sensor to a label;
- Gate 0 asserts the flag counts of §6 exactly.

## 4. Labels and the noise bar

- **FAILED (33) measures the band top, not the short's money.** Of the 33 failed, 13 (39 %) still fall ≥ 5 % in 4 h; of the 334 held, 146 (44 %) do (label-only count from `retests.csv`). The two labels are close to independent, so «the mechanism fixes the FALL4 direction as the mirror of the FAILED direction» (line 72) is an assumption that these counts do not support. On FALL4 a reversed sign is as likely a priori as the frozen one → FIX 4.
- **FALL4 is anchored at the retest peak, which is a future point.** For failed retests the peak is the breaching tick: peak − `p_in` has median +0,79 % (max 0,80); for held the median is +0,14 %. The 4-h window also starts at `t_peak`, 12 s median after `t_in` for failed retests (max 166 s). A buy-burst sensor (T3) raises the peak, and a higher peak makes «−5 % from the peak» easier, which works against its frozen ↓ direction *by construction*. The label for an action taken at `t_in` must be measured from `p_in` → FIX 3.
- **FALL4 is mostly a volatility label** (≥ 5 % in 4 h; by month from 33 % (2026-05) to 59 % (2025-10)). Month strata absorb the regime, but not the coin's own volatility. Only T1 has a volatility twin → FIX 9.
- **The bar is stated as the 5 % critical count, not as the effect it can see.** Power at the frozen counts (binomial approximation, pooled, before the year / twin / coin conditions of «lead»):

| sensor | lift 1,5 or cut 50 % | lift 2,0 or cut 70 % |
|---|---|---|
| T3 | 0,45 | 0,84 |
| T5 | 0,32 | 0,68 |
| T7 | 0,34 | 0,74 |
| T2 | 0,59 | 0,89 |
| T4 | 0,39 | 0,71 |
| T6 | 0,47 | 0,80 |

  So the «sees ≥ X» of «not distinguishable» should be the effect at about 80 % power (lift ≈ 2,0–2,3 ↑, cut ≈ 70 % ↓ on FAILED), not the critical lift of 1,6–1,9 (FIX 10). Writing 1,6 overstates what a «not distinguishable» excludes.
- **The partial gate is near the noise.** Under the null, about 16 × 0,20 × ≈ 0,6 ≈ 2 of the 16 stage-A cells reach «partial» (p ≤ 0,20 with both years on one side; the cells are correlated, so the count spreads widely), and «partial» opens the neighbours (≤ 16 cells). Print the null-expected number of partials (from the same shuffles) beside the observed one (FIX 10). This is not a gate; it is the bar for reading the partials as a group.
- **Day clustering is small** (252 days; 16 days with ≥ 3 retests, at most 5). The within-month shuffle is enough. A day-block variant for T5 / T6 can be an info column, not a fix.
- **Arm K: 4 failed in 72, so the FAILED label is blind there.** Reading K by money only (line 115) is correct.

## 5. Seen / unseen

Days ≥ 14.11.2026 hold about 21 retests and 2 failed (model), so they cannot see the FAILED label. Keeping them closed for the forward check on his word is correct. Inside the seen days the honest check is the year pair, and since the thresholds use no label that pair is fair. Caveat to keep: the base cell `x_e25_cn` (TK-1024) and the retest definition (TK-1029, the 60 s cutoff found after the look) were chosen on these same days. The money stage «base + arm» inherits an in-sample base; this does not touch the flag-vs-twin reading.

## 6. Reading rule (В-282)

It reads as a direction, not a closure. Lead / partial / not distinguishable / reversed sign are developed; the falsifier is «at this definition»; Holm and DSR are info columns; the money bars are В-267 / «кандидат». Good. Two sharpenings (FIX 10): X from power, and the null count of partials. «Safe to adopt» X (open item 3), as the critic's choice (ours, a model): **X = $2,50 a month on the $500 deposit (0,5 pp a month), the lower bound of the 7-day block bootstrap of the day-difference, every month.**

## 7. Stage B dependency

Stage B reads 8 flags × 2 arms on TK-1036's arm vectors, which are not yet defined. The flag × arm set is fixed here regardless of stage A (good). To keep stage A from shaping the arms, **neither prereg is run until both TK-1036 and TK-1037 are in the Chronicle** (FIX 1 carries this).

## FIX list

1. `kb/task/TK-1037/protocol-draft.md:90` (Arms) → add **arm K′**, the owner's literal object: every rt exit of the 615 trades (441), with the sensors read at the rt **trigger** time (the same frozen thresholds, no refit) and the action «keep through the rt exit» against the base rt. Keep arm K (72) beside it as our reading. +2 stage-B readings (T3, T7 or all flags, counted). Add the line: «no stage-A label is joined before both the TK-1036 and TK-1037 preregs are in the Chronicle».
2. `:123` (Stage B) → add one **in-the-moment** variant (В-273 «в моменте менять стоп… вход выход»): while the price is in the band, at the first fire of T3 or T7 (window ending at that print, + 4 ms), exit (arm K / K′) or move the stop to L × 1,005 (arm A). Money only, path-aware, +4 readings in the counter. The survivor re-read (§14) stays the label-side follow-up.
3. `:72` (FALL4) → anchor at the decision price and time: the minimum over (`t_in`, `t_in` + 4 h] ≤ `p_in` × 0,95. Add the path-aware twin label **FP4**: from `p_in`, −5 % reached before +2,5 % (the base stop) within 4 h. Recompute both marginals blind at Gate 0. FP4 replaces FALL4 as the second label, or sits beside it as +16 counted cells (pick one before the freeze).
4. `:72` → replace «the mechanism fixes the FALL4 direction as the mirror» with: «FALL4 / FP4 direction is ours; FAILED and FALL4 are close to independent (13 / 33 vs 146 / 334), so a reversed sign on the second label is read at equal weight». Also: «FAILED = the band top is breached first, i.e. the stop of an add at L × 1,005; it is not the short's money».
5. `:75` (sensor definitions) → «the last 10-s bin of the wave peak is cut at `t_in` inclusive; no print with T > decision time enters any window». Gate 0 adds a unit check of that on 5 retests.
6. `:83` / `:121` → one BTC definition: the last BTC price at or before `t_in` against the last at or before `t_in` − 300 s; drop «widened to t_in − 330 s», and list the 10 empty-window retests as missing.
7. `:73` (Causality) → «decision time = `t_in` for arm A; for arms K / K′ = the rt trigger time if it comes first (about 9 of the 27 arm-K rt cases fill ≤ 4 ms after `t_in`); every window ends at the decision time».
8. `:89` (Thresholds) → add: probe code committed at `tools/p42/tk1037/probe1037b.py`, sha256 of `probe2.csv`, thresholds in `psec add --prereg` before any sensor × label join; label = «frozen from label-blind marginals of the same rows (clean)».
9. `:88` (twins) → for the second label every sensor also gets the volatility twin (`range_pre_bps`, same n). For T5 / T6 the price-only twin is the coin's own 300-s return, not `ret10`.
10. `:116`, `:132`, `:133`, `:154` → X of «not distinguishable» = the effect at 80 % power (table above, recomputed by shuffle at Gate 0); print the null-expected number of «partial» cells beside the observed count; «safe to adopt» X = $2,50 a month on the $500 deposit (lower bound of the 7-day block bootstrap, every month). Split the stage-A descriptive window means by class (held n, failed n) and add the sum without the top 3, not a pooled mean (`:94`, RULEBOOK §5).

## Two axes

No result exists, so no cell is claimed; this is a pre-placement for the run.
- A stage-A «no» on FAILED will most likely be a **false-minus risk** (power 0,3–0,5 at lift 1,5). Write it as «not distinguishable (sees ≥ X at 80 %)», never as «true minus».
- A stage-A «yes» on T3 / T4 carries a **false-plus risk** from impulse: buy share vs `ret10` ρ 0,66, so the twin may match it («плюс, не отличим от импульса»). Partials carry a false-plus risk from the gate (≈ 2 null partials expected).
- The only place where a true plus can be read with money is stage B on arms K′ / A, which is path-aware and not limited by the 33.

## Development

- **What works already:** the sensors are seen on all 367 (tape, BTC) and on 304 (liquidations). The thresholds are blind, the trial counter is honest, and the bar is written before the run. That is a clean base for the first event read on retests.
- **Why it may carry money:** among the after-rt held retests the 24-h minimum falls −9,3 % at the median (TK-1029). An event gate does not have to classify failed retests well; it only has to keep the short more often on the retests that go on to fall far. That is a money question on arms K′ / A, so the path-aware FP4 and stage B are the primary readings; FAILED is a side label.
- **Next variants (nearest first):**
  1. Arm K′ (rt exits, sensors at the rt trigger), which is his literal object and the largest population (441).
  2. T3 / T7 in the moment (exit or stop move at the first fire).
  3. T4 sell-fade as the «keep» gate.
  4. The survivor re-read at `t_in` + 5 / 15 / 30 s, by money, not by label.
- **Outsiders kept alive:**
  - the ask wall T8 and H-401 (L2 replay, about 8,4 GB transient; the 20-event timing test first);
  - market breadth (how many coins broke at the same time) as the other «alt-market» reading;
  - the spot-perp gap on the 114 retests;
  - OI on a forward collector;
  - the reversed-sign actions of every flag, counted in the same pass.
- **What the protocol cannot see:** the book wall (0 / 367), queue and icebergs, another venue, OI at retest speed, and liquidations on 63 retests until the hour files are fetched (≤ 0,4 GB; fetch them before stage A so that T7 runs on 367 and not on a sample missing by time of day).

---

# Re-check of draft v2 (SHA 639539e50), 2026-12-13

Verdict: **FIX (3 items; 1 is rigid measurement).** The 10 fixes of the first pass are applied as written (fix log §0, checked line by line against §1, §6, §9, §11 and `tools/p42/tk1037/probe.py`). The deviations are accepted:
- `visibility.csv` is replaced by the committed `probe.py` and `sensors_*.csv`. The old file stays in git history, and it is data, not a document.
- T6 moves 85 → 88 under the single BTC definition. The redefinition is blind and has a reason.
- The label files stay on srv, not joined.
I joined nothing; I read the code and the column headers only.

## Findings

1. **The FP4 anchor can fall back to price 0 (rigid; `probe.py:139–144`).** `labels()` reads the span from `D − 1 ms`. When no print lies in [D − 1 ms, D], `last_before` returns `p0 = 0`. Then `q <= 0` is never true and `q >= 0` is always true, so the row becomes «+2,5 % first» at its first print and FP4 = 0 by construction.
   - The retests are safe: D = `t_in` is itself a print.
   - Arm K′ (D = `ext` − 4 ms) and the 27 arm-K rt rows with D = the trigger are at risk whenever the trigger is not a print exactly 4 ms before the fill.
   - The K′ marginal «+2,5 % first 349 / 441 (79,1 %), FP4 64» may be partly this artefact. Not counted: the count of rows with `p0 = 0` is not printed.
   - Gate 0 (c) would freeze that number «exactly».
   - → read the label span from `D − 900 s`, as the BTC sensor does. Assert `p0 > 0` and print the age of the last print before D. Re-run `labels` on K and K′, re-write the marginals in §6 / §9 / §2, and only then freeze.
2. **The stage-B falsifier cannot fire (`protocol-draft.md:54`).** «No stage-B cell is above the null p50 in both years»: under the null each cell does that with probability ≈ 0,25. Over 28 cells, P(at least one) ≈ 1 − 0,75^28 ≈ 0,9997, so the clause is almost always met and refutes nothing. → «No stage-B cell reaches «кандидат», or the count of «кандидат» cells is not above its null-expected count.»
3. **Null-expected count for stage B (`:139`, `:157`).** «Кандидат» under the null (above p95 in one year, above p50 in the other) has a rate of about 2 × 0,05 × 0,5 ≈ 0,05 a cell, so about 1,4 of 28 cells by chance. Print it from the same 400 draws beside the observed count, as was done for the stage-A partials.

## Are 60 trials readable against the bar?

**Yes, on two conditions:** the null-expected counts are printed for both stages, and the reading is by group.
- Stage A (16) expects ≈ 2 partials by noise.
- Stage B (28) expects ≈ 1,4 «кандидат» cells by noise.
- The neighbours (≤ 16) open only after a partial, so they are local, not a new search.
- The trials are not independent (T1–T4 are about 2 features; K ⊂ K′ on 27 rows), so the effective count is lower than 60. Holm and DSR are info columns, as written.
- What does not read well: the 8 arm-K cells rest on 27 affected rows, below «мало сделок» (< 20 a year) in both years. They are counted but blind; print «мало сделок» on each and do not let them carry a reading. That is not a fix, because the counter already holds them.
- A true plus has room only on stage B (K′ / A, path-aware) and on FP4 (80 %-power lift 1,45–1,6). FAILED stays a side label.

## Development (added to the first pass, nothing removed)

- After fix 1, the K′ FP4 base (now 14,5 %) may rise; a higher base gives K′ more power on the second label.
- The in-the-moment K′ variant still needs the band-episode definition after the rt trigger (open item 6, with TK-1036). That is the nearest thing to his В-273 «в моменте».
- Outsiders unchanged: the wall and H-401 (L2), market breadth, spot-perp, OI forward, the reversed-sign actions.

---

# Re-check of draft v3 (SHA 9e14c7551), 2026-12-13

Verdict: **PASS** (the protocol may go to `psec add --prereg` once TK-1036 sits beside it, as §13 item 1 requires).

- **R1, FP4 anchor.** `probe.py` `labels()` now reads the span from D − 900 s, asserts `p0 > 0` and prints the age of the last print. The corrected K′ marginal is 119 / 441 (27,0 %, against the artefact 64); the retests are unchanged at 112 / 367, which is expected because D = `t_in` is a print.
  - The sensor CSVs from the previous revision are accepted: the diff touches only `labels()`, so `sensors()` is byte-identical.
  - **Not a fix, but Gate 0 (b) must do this:** at K′ the age of the last print before D is a median 2 ms, p90 267 ms, max 11,6 s, with 14 rows over 1 s. So D = `ext` − 4 ms is not the trigger print for most rows. Gate 0 (b) reads the real trigger from the engine order log and must print the number of K′ rows that have prints in (trigger, D]. Those are rows whose sensor windows run past the decision. Recompute their flags and labels at the true trigger before the prereg (§13 item 3 already says so; keep it binding).
- **R2, falsifier.** It is rewritten against the null-expected counts: about 2 of 16 partials in stage A, about 1,4 of 28 «кандидат» in stage B, about 1,0 of the 20 non-K cells. It can now fire. Correct.
- **R3, arm K.** The 8 cells on 27 rows are «мало сделок», carry no reading and are excluded from the observed «кандидат» count; they stay in the counter. Correct.
- **60 trials** are readable against the bar on group reading with the printed null counts (see the v2 re-check).

Two axes: unchanged pre-placement (stage-A «no» = false-minus risk; T3 / T4 «yes» = false-plus risk from impulse; a true plus is readable only on K′ / A money and on FP4).
Development: K′ now has a 27 % FP4 base, close to the retests' 30,5 %, so a K′ label read gains power. Make it the first «found after the look» candidate for its own prereg, not one of the 16 cells. The rest of the paths are unchanged.
