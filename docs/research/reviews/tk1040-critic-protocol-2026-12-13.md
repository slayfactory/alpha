# TK-1040 — critic of the protocol DRAFT v1 (coin stop-lists and dynamic per-coin size, H-409), 13.12.2026

Object: `kb/task/TK-1040/protocol-draft.md`, `kb/task/TK-1040.md`, `kb/task/TK-1040/data/precount.md` (+ `precount.py`) at `12baa3b5e`, branch `worktree-agent-a08f25d91e828921c`. Read against RULEBOOK §2–§5, CRITICAL-THINKING §2, TK-917 / TK-945 / TK-1003 / TK-1036 cards (master). No run; two side counts of my own on the stored rows `kb/task/TK-1003/data/rows.csv` (K0N, fc = 1, entries ≤ 13.11, 615 trades), labelled measured.

**Verdict: FIX (12 items, below).** The protocol is careful (revision first, look-ahead rules, engine `xk` found, tail read done, bar counted before the run). What blocks registration: (1) it plans a read of unseen days that no longer exist; (2) 96 cells with a per-cell null and no family null will hand out «candidate» labels by luck; (3) the two own-stop cells have a known outcome; (4) the owner's «динамический объём» (up AND down) and his «не везде пробои в целом работают» (breakouts on the coin) are pushed to stage 2 / to «if nothing separates».

## 1. Owner's words and the framing check (his / ours)

Owner 13.12 (verbatim): «я хотел протестить в плане стоп листы монет и динамический объём» · «у нас многовато монет» · «очевидно не везде пробои в целом работают» · «также очевидно где то характер самой монеты такой что скорее разъебёт чем заработаем». Vessels 12.12: «уменьшение количества монет путем зажимания фильтров либо уменьшение объёма на какие то сетапы … либо повышение объёма на что то».

My reading from his words: two levers on ONE object — a coin property known in advance that tells where a short breakout tends to lose. Lever 1 removes those coins; lever 2 scales size down there and up elsewhere. «Не везде пробои в целом работают» names the object as the coin's breakout record («пробои в целом»), «характер самой монеты» names it as a standing coin trait.

| condition / definition in the draft | his / ours | decisive? | routing |
|---|---|---|---|
| list = top q % of the pool by risk rank (relative quota every month) | ours | moderately: a quota lists 20 % even in a calm month; his «характер … скорее разъебёт» reads as an absolute trait | the quintile table (FIX 6) shows both shapes; an absolute threshold fixed on pre-window tape is a development path |
| monthly calendar refit at 00:00 UTC on the 1st | ours | no (cheap, no look-ahead) | keep |
| «характер» = tape habits S2–S5 + vol30 composite | ours | partly | keep, it is the only per-coin measure that sees every coin |
| «не везде пробои в целом работают» → own EXECUTED trades S1 (sees 20 % of trades with ≥ 2 priors) | ours, narrows his object | **yes**: his «пробои в целом» is the coin's breakouts in general, not our 615 first-come fills | FIX 8: run his reading beside ours (candidate-level per-coin breakout record) |
| «динамический объём» split into separate ½ T and ×1.5 B cells; the tilt (down on T + up on B in one rule) deferred to stage 2 | ours | **yes**: his vessels sentence is exactly down on some AND up on others | FIX 7: the tilt in stage 1 (leverage named on the up part, В-274) |
| «многовато монет» → q 10 / 20 / 30 % | ours | no | q 20 headline, 10 / 30 as neighbourhood only |
| «разъебёт» → stops vs long wins | ours, correct for this engine | — | with a 2.5 % stop the engine never meets the raw blow-up (TK-1026: MAE ≥ 30 % in 11 % of entries); «разъебёт» can only show as stops (42 · −65.31 %) and small minuses (239 · −29.51 %) — the draft's thesis line is the right object |
| window 01.08.2025–13.11.2026 | ours (inherited TK-1024) | no reason named on top (RULEBOOK §3: history from 28.06.2025) | FIX 12 |

No FIX goes to the owner: both decisive «ours» are routed as his reading run beside ours (be water).

## 2. Checks the brief asked for

**Look-ahead in per-coin features — mostly clean.** S1 uses exits before the month start; S1b a 90-day stop flag before the month start; S2 / S3 stop the last 24 h start ≥ 24 h before the month (the forward window does not leak); S4 / S5 windows end the day before; G1 masked rebuild (diff 0) is the right gate. Design-level look: the 10 % unit of S2 (after TK-1026), vol30 / liq30 in C (after TK-1003), the own-stop cells (after TK-917 / 945) — stated in the draft, but the own-stop cells go further: their outcome is known (FIX 5). G1's second clause («the hindsight reference must beat the walk-forward cell, else the pipeline is suspected») is not a gate: if the stop mechanism is unrelated to tape, neither sorts (FIX 11).

**Refit rule — fine.** Monthly, fixed windows, no fitted parameter; each month is out of sample FOR THE LIST, not for the definitions.

**Min trades per coin vs 615 / 290 traded coins — a per-coin record mostly cannot exist.** Measured (precount §B): 139 of 290 coins traded once, median 2; trades with ≥ 2 prior trades of the coin 122 (20 %, 10 stops), ≥ 3: 79 (6 stops); 2025-08 / 09 have 0 / 1 such trades. My side count (measured, rows.csv): **42 stops sit on 42 coins; under a permutation of the stop labels the expected number of coins with ≥ 2 stops is 2.81 (P(0) = 0.039, 5000 draws; within-month permutation 3.00, P = 0.030)**. Stops anti-cluster on coins, on overlapping data with TK-945 (0 vs 2.5, P 0.06): not an independent replication. So a per-coin stop record is (a) blind to ≈ 80 % of trades and (b) leaning the other way. «Character» can only be read cross-sectionally — coin-feature buckets pooled over coins — which is what S2–S5 / C do. That is the right design; the own-record cells are literal controls, not tests.

**Coin-feature buckets vs per-coin records — the buckets are the measurement.** My side print (measured, rows.csv at-ENTRY features = TK-1003's kinds, not the draft's monthly scores; quintiles low → high; n ≈ 111, 37 stops in the 556 valid rows): vol30 stops 8 / 2 / 5 / 11 / 11, Σ % +3.5 / +13.2 / +8.7 / +3.4 / +14.6, trail wins 21 / 19 / 20 / 25 / 32; liq30 stops 3 / 6 / 10 / 9 / 9, Σ +15.1 / +1.3 / +4.9 / +6.5 / +15.5; age (young → old, 615) stops 11 / 9 / 11 / 7 / 4 (2025 9 / 4 / 7 / 0 / 0, 2026 2 / 5 / 4 / 7 / 4). Reading: the high-vol coins hold the stops (22 of 37 in the top two fifths) AND the long wins (57 of 117 trail wins) and the best Σ; the illiquid fifth is the SAFEST (3 stops, +15.1) — opposite to S4's assumed sign; the age sort flips by year. So the thesis line of §12.1 (stops cut % ÷ trades cut % > long wins cut % ÷ trades cut %) is the decisive measure, and the prior says a vol-type skip cuts stops and trail wins in proportion while a trail win averages +0.88 % against a stop's −1.55 %.

**96 trials vs what the data can see.** The bar (precount §D–E): a random 20 % list moves the base −0.64 pp a month (p95 +0.06), the cell must cut ≥ 14 of 42 stops; the bar sees ≈ 0.7 pp over the random median. Of the 47 cells per line, G2 / G3 / G4 are linear transforms of the G1 bucket sums (Δ ½T = ½ Δ skip T; Δ U on T = −½ Δ skip T; U on B = −½ Δ skip B) except ≤ 11 knock-on rows and the path metrics: the information is ≈ 6 scores × 3 q × 2 tails + S1b, not 47. Yet with a per-cell T-match null only, the chance that some cell reads «candidate» (Δ > 0 both years, > p95 in one, > p50 in the other ≈ 0.05 per cell under the null, model) across ≈ 30 effectively independent cells is ≈ 1 − 0.95^30 ≈ 0.8 (model). Holm over 7 hypotheses as an info column does not cover 13 cells per hypothesis. → FIX 2 (family null) and FIX 6 (minimal grid).

**Null of random coin lists of the same size.** precount.py:89 draws each coin independently EVERY month (`cut = rng.random_sample(len(coins)) < q`) from the 290 TRADED coins (a set known from the outcomes). A character list is persistent month to month (stage 0 measures ρ) and ranks the engine pool (§6.2), not the traded coins. A persistent random list clusters by coin and has a different spread (with anti-clustered stops the stop spread may narrow, the Σ spread widen — not counted). → FIX 3.

**Post-hoc size vs engine.** One first-come slot, position = deposit: ½ frees no slot and changes no set, so the linear post-hoc reading is exact up to lot step / min notional (stated); ×1.5 is leverage (stated, В-274). Skip changes the set (≤ 11 knock-on rows), confirmed by `xk` (G3) — sound. One gap: «safe to adopt» (§12.7) compares DD with the base — any ½ list on 20 % of trades lowers DD by construction. → FIX 10.

**Why TK-917 / TK-945 as controls.** Correct to keep the owner's literal reading (own stop → stop-list) as a control, and correct that it is a repeat: precount §F (55 trades after an own stop, 0 stops, Σ +16.22 %) IS the TK-917 0 / 65 and TK-945 0 / 64 fact on overlapping months. But then G5-U («stop in 90 d → ×1.5») is not a «first pre-registered read» — its result is known before the run (≈ +16.22 × 0.5 / 16 ≈ +0.5 pp a month, 0 stops, leverage, on the S1b 90-day subset; model from §F). → FIX 5.

**Reading rule as a direction.** §12 labels follow RULEBOOK §4, nothing kills a cell, the rank orders work, «found after the look» goes to a new prereg — good. Two defects: «candidate → unseen days» points at days that are used up (FIX 1), and the falsifier uses a pooled bar for a per-year clause and a fixed 20 % trade share for a pool-quota list (FIX 4).

## 3. FIX list

1. `kb/task/TK-1040/protocol-draft.md:102-104, 161, 170, 185` and `kb/task/TK-1040.md:33, 38` → delete R5 and every «shared unseen pass». The window 14.11–10.12 was read once by TK-1036 (PS-1381: 24 setups, base −5.36 %, the draft itself quotes its 4 stops); RULEBOOK §3: «used up once read: a second rule checked on them is in-sample». Write: the only out-of-sample here is the monthly walk-forward of the lists (definitions in-sample); «candidate» → forward days after 10.12 on the owner's word (collectors restart = his data decision, В-185). Also line 72 «(§7)» points at the twins section.
2. `protocol-draft.md:117, 123-127, 176` → add a FAMILY null: replace every score by a random persistent coin score (one random rank per coin per draw, or one with the real score's month-to-month ρ), run the whole grid, 200 draws; print E[number of «candidate» / «works» labels] and its p95, and the null distribution of the best (affected Δ − T-match p50) over the grid. A grid result is read against this, before any single cell.
3. `precount.py:85-89` and `protocol-draft.md:123-124` → T-match / T-rand draw from the list's own pool (the month's valid `P42_SYMS` coins), and add T-persist (the same random list kept for all 16 months, or ρ-matched); re-print the §9 bar from it.
4. `protocol-draft.md:68` (falsifier) and `:141` (§9 bar) → the stop clause at the cell's REALISED trade cut (hypergeometric p95 at that n, per year: 2025 247 trades / 20 stops, 2026 368 / 22), the Δ clause against the per-year T-match p95, not the pooled +0.02.
5. `protocol-draft.md:114, 190` and `TK-1040.md:19` → S1b / G5 and the S1 opposite are «found after the look, outcome known» (precount §F = TK-917 / 945 on overlapping months): write their expected numbers into the prereg now; on these data they can only reproduce, never reach «candidate» / «works»; their check is forward days.
6. `protocol-draft.md:106-117` → the minimal grid (section 4): a per-score quintile table as the measurement, cells only where they add a decision; trial counter ≈ 23 instead of 96; G2 / G4 printed as transforms of the same bucket, not as independent trials.
7. `protocol-draft.md:117, 162` → the tilt (s 0.5 on T20, 1.5 on B20, 1 else; leverage named on the B20 trades) moves into stage 1 as the headline of lever 2 — it is his «уменьшение объёма … либо повышение объёма» in one rule; ½ T20 alone printed as the no-leverage row.
8. `protocol-draft.md:9-13, 89-97, 192-193` → his «не везде пробои в целом работают»: add S6 = the coin's past breakout record from the engine's candidate set (all signals of the cell before first-come / night skip, their outcome under the same exits or their raw 24 h MAE; months before the list month only). R0 counts its coverage (candidates per coin per month) and the cost of the dump (one engine pass with `fa` off, guess ≈ 5 min); if it costs more, a written deviation, not a silent drop.
9. `protocol-draft.md:115, 164` → A8 as a side line of the headline cells only (C skip T20, C tilt): 614 of 616 setups are the base's (TK-1036 slot split), so a second 47-cell line doubles the counter without independent information; A8's own cell after its unseen read is «as a rule unclear, regime-dependent» (TK-1036 result critic).
10. `protocol-draft.md:175` → «safe to adopt» in the RULEBOOK §3 form (lower bound of the day-difference ≥ −$5 each month) AND DD below the T-match twin's DD p50 (a random ½ list of the same trade count), not below the base.
11. `protocol-draft.md:146` → G1 = the masked-bar diff only; the hindsight cell is a printed reference, its failure to beat the walk-forward cell is information, not a pipeline alarm.
12. `protocol-draft.md:72` → name the reason for starting 01.08.2025 (RULEBOOK §3: history from 28.06.2025, В-266); R0 checks whether K0N + e was ever read on 28.06–31.07.2025; if not, those 34 days are the S1 / S1b / S6 warm-up (coverage in 2025-08 is 0 / 30 now) and, frozen before the read, an older sign check.

## 4. The minimal grid that answers his words (proposal)

Measurement (not a trial): per score, the 615 trades sorted by the coin's pre-month risk quintile — n, stops, small minuses, long wins, Σ, per year, L1. Both tails and both actions read off it.

| lever (his word) | cells per score | scores | counted |
|---|---|---|---|
| «стоп листы монет» | skip T20 | S3 (tail; S2 is its twin with a post-look unit, side print), S4, S5, C, S6 | 5 |
| «динамический объём» | tilt ½ T20 + 1.5 B20 (leverage named) | same 5 | 5 |
| opposite (counted, В-282) | U on T20 / skip B20, one per score (same bucket, other sign) | same 5 | 5 |
| literal controls (outcome known, FIX 5) | S1 skip T20 · S1b skip · S1b ×1.5 | — | 3 |
| headline neighbourhood | C skip at q 10 / 30 | C | 2 |
| A8 side line | C skip T20 · C tilt | C | 2 |
| reference | hindsight C T20 skip (look-ahead, never a result) | — | 1 |
| **total** | | | **23** (vs 96) |

Headline per lever: C · skip T20 and C · tilt. Family null (FIX 2) over these 23.

## 5. Two axes (the cell the design risks; a label, not a closure)

No result yet. The design's risk cells: **false+** — a «candidate» on one of 96 cells by luck (FIX 2), and G5-U reading as confirmation of a fact already known (FIX 5); **false−** — S1 / S1b blind to 80 % of trades and new listings set to size 1 by construction (the coins where the owner's «характер» intuition most likely lives: the youngest fifth holds 11 of 42 stops in my side print), so a real per-coin effect there would read «unclear» while being there. A true− on «coin character separates stops from wins» needs S6 (his reading) and the family null before it can be claimed.

## 6. Development

- **What works now and why:** the whole test is Python on stored rows plus the existing engine skip key `xk` (no Rust), the price of a wrong list is known in advance (random 20 % list −0.64 pp a month), and the tail read already sorts where a list can earn: stops live in the raw MAE 2.5–6 % and 10–20 % buckets, the fat tails (≥ 30 %) are where trail wins pay. Tape scores see every coin with ≥ 30 days of bars, the only per-coin measure that is not blind.
- **Nearest to working (direction, measured on seen data, overlapping months):** the opposite of the fear — after an own stop 0 of 55 stops (anti-clustering P ≈ 0.03–0.04 by my count). As a size-UP row (leverage, В-274) it is TK-945's candidate; its honest check is forward days, frozen now.
- **Next variants to try, in order of cost:** (1) S6 = per-coin breakout record from engine candidates (his «пробои в целом»), thickened by the 28.06–31.07.2025 warm-up; (2) the tilt as one «dynamic volume» rule per score; (3) the money side: U on the high-vol / fat-tail fifth (H-371 sign, leverage row) — my side print puts the best Σ and the most trail wins there; (4) an absolute-threshold list with thresholds fixed on pre-window tape (bars from 12.12.2024), not a monthly quota.
- **Outsiders that stay alive:** the illiquid fifth as the SAFE bucket (3 stops of 37, +15.1 — opposite to S4's assumed sign: a size-up candidate, not a stop-list); a «new listing» bucket (< 60 d, size ½) for the coins every tape score leaves at size 1; the post-small-loss pause (TK-945: 2025 cut 10 of 62 stops with 8 % of trades, flipped in 2026 — a regime lever); sector / cluster lists; the owner's own hand list as a table; ML on all candidate events («из 100 сигналов верны N» + base rate).
- **Rigid only the measurement:** masked-bar G1, `xk` byte gate G2 and per-trade independence G3, family null, realised-cut stop bar, per-year reading, trial counter ≈ 23 + whatever stage 2 opens.

## 7. Re-check of draft v2 (SHA 6e7c80ee1), 13.12.2026 — PASS

All 12 items checked against the text of v2:
1. No unseen read: §5, §6.4, §11, §13 and the card (line 30) say «no unseen days», «candidate» goes to forward days on the owner's word. Done.
2. Family null comes first (§7, §12 head): persistent random scores and ρ-matched ones, 200 draws, E[labels] and its p95, the best-cell null. A cell stands «as one of 22» unless it beats the family p95. Done.
3. T-match / T-rand now draw from the list's own pool; T-persist added. §9 re-printed with ρ 0 / 1: the pooled bar moves ≤ 0.03 pp (measured by the executor). Persistence turns out not to widen one cell's bar, so the null is about multiplicity, as §9 now says. Done.
4. The falsifier and the bar are per year, at the realised cut. 2025: ≥ 8 of 20 stops, Δ > +0.73. 2026: ≥ 9 of 22, Δ > +0.14 (q 20 %). Done.
5. Known-outcome cells carry their numbers in advance (precount §F2: S1b 21 trades, 0 stops, skip −0.34, ×1.5 +0.17 pp a month). They are labelled «reproduced / not reproduced» and can never reach «candidate». Done.
6. Grid of 23 plus the quintile table as the measurement; ½ T20 and skip B20 are printed as transforms, not counted as trials. Done.
7. The tilt (½ T20 + 1.5 B20) is the headline of lever 2, with leverage named. Done.
8. S6 is his «пробои в целом»: all candidates of the `fa`-off cell, exits before the month only. G6 coverage gate: below 40 % → «unclear: blind», not «no». Done.
9. A8 is a 2-cell side line. Done.
10. «Safe to adopt» = RULEBOOK §3 bound plus DD against the random ½ twin. Done.
11. G1 = the masked-bar diff only. Done.
12. The start date's reason is named; R0 checks 28.06–31.07. Done.

**Deviations accepted.** Size-up on the high-vol and illiquid fifths and the new-listings bucket are moved to stage 2. Three facts reduce the gap:
- S4's opposite cell (U on T20 = the least liquid fifth) already reads the illiquid size-up inside the 23.
- The quintile table carries vol30 level and age with a «< 60 d» bucket, so both are measured descriptively in stage 1.
- The S6 dump (≈ 5 min, one engine, lock) is a step of this protocol, not a new decision.

**Non-blocking notes for the run:**
- The falsifier's example numbers are for a random 20 % cut. The run must use the hypergeometric p95 at each cell's own n, as the sentence says.
- S6 must exclude every candidate whose exit is on or after the 1st, including candidates of the month that are still open. G1 should check this for S6 too: masked rebuild, diff 0.

**Two axes.** Still no result. The false+ risk is now held by the family null and the known-outcome labels. The false− risk (blind record scores, new listings at size 1) is held by G6 and the age bucket.

**Development.** Unchanged from section 6. Order in stage 1: S6 and the tilt first (his two words), then S5 / C. The money side, the illiquid-safe bucket and new listings stay alive as stage-2 cells.
