# TK-1125 — critic record: pre-registration draft of the size levers (size cut in loss, NATR size, rung weights)

Object: `kb/task/TK-1125/size-levers-prereg.md` on `t3/tk1125-size-levers` @ 149c743d2 (read with `git show`, not checked out); code read at the same SHA: `src/wickwalk/kernel.rs` (`P_SCUTR` trigger lines 732–738, the rung stop `rung_level` lines 355–375), `src/wickwalk/run.rs` (`natr_k`, `size_mults`), `src/wickentry/io.rs` (`natf` origin), the capital unit in `kb/task/TK-1125/data/rust-nulls/*/units.txt`. Critic, 18.12.2026. No lever cell has been walked; nothing here is a verdict on the levers.

Owner words (brief): «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард».

**Verdict: FIX** (edits S1 – S9 below). S1 – S4 change what the run means (null, causality of the trigger, the family bar, the coin rule); S5 – S9 are text. After the edits the draft is runnable; a re-read of S1 – S4 only is enough.

Scope vs owner words: 3 of the 7 levers named («снижение объёма», «зависимость объёма от натра», «смена весов в сетках трейлов»), each in one reading (S9); «цель по достижению прибыли рискревард» is still in neither draft.
Speed first: walker base 21 – 28 s for 47 cells on one part at 3 threads (measured by the executor) ≈ 0.45 – 0.6 s per cell-part; a 1 000-draw block null re-walked per cell is ≈ 1 – 1.3 h per cell at 3 threads (модель) — S1 names the levers (linear marks for the re-weighting cells, the null only for count-passing cut cells).
False positive: the main risk — the thesis as written is met by luck with probability ≈ 1 (S3, S6).
False negative: the money-matched refusal null is undefined for any cut cell that adds money (likely: a cut of losing stacks can raise money) and gives NO-NULL, which can never reach SIGNAL (S1).

## Answers to the six questions

### (1) The right null for a size lever — not the refusal null; two nulls, one per kind, both block-drawn

The refusal null (`selnull`) removes fills, i.e. it changes which coin-periods trade: a different vessel from size. It also has two holes here: n = 0 for every size cell (the draft says so), and when the lever adds money the null is undefined (§ 8 `NO-NULL`), and that label, first in the order, blocks `SIGNAL` for exactly the cells that do best. Replace it (keep it only as a reported floor, no label reads it):

* **Re-weighting levers (`-natrsz`, `-rwF`, `-rwB`): a permutation null.** Per draw, the cell's own multipliers are permuted among the host's fills that have one (fills without a NATR keep 1 and are not permuted): the same multiset, so Σ m, the min / max and the spread are matched exactly, only the assignment of size to fills is random. Pooled over the part (not within coin), because the NATR lever acts mostly between coins; the question it answers is «is inverse-NATR (or the rung index) a better key than a random key with the same sizes».
* **Size cut in loss (`-scut*`): a random-cut null at the same count.** Per draw and coin, cut the same number of stacks the cell cut on that coin, chosen uniformly among the host's stacks of that coin that lived ≥ `lat`, at a uniformly drawn print inside the stack's life, with the same fraction f and the same taker exit. Buildable in Rust over the stored rows: one host walk records the stack lives (first arrival print, close print), the draw passes an external list (stack, print) to the existing cut path of `stack_walk_sized` (the trigger replaced by «this print»); about 60 – 100 lines (модель). It matches the cut count and fraction; the realised cut $ is written per draw so the reading sees the match.
* **Block draws** (the coin-levers critic's F1, same reason): one draw = one seed applied to all 8 parts; per draw, k = the number of parts where the draw is below the host (the same three conditions as the cell); the cell's q_c = share of draws with k ≥ the cell's k. Not «below the p5 per part, counted»: the 8 parts are 2 bases × 4 phases of the same fills, so per-part independent draws make q_c far too small (≈ 0.06 vs ≈ 0.3 in the coin-levers case, модель).

### (2) Causality — NATR is causal, the capital and K are not

Holds in code: `natf` = the NATR over the 180 candles before the fill's minute (`wickentry/io.rs:8`, `natr_at`): causal. The rung weight reads the rung index of a fixed ladder: causal. The cut fires on prints at or after the order's arrival (`lat` 4 ms), taker: causal in form.

Not causal:
* **The cut trigger reads the coin's capital** (`upl <= -P_SCUTR / 100 * cap_usd`, kernel 738), and `cap` = «the most positions open at one instant × 500 $» over the base month (`units.txt`): a number known only on 13.11 sets the trigger on 14.10. As a denominator of a reported % it is fine; as a decision input it is look-ahead (a coin that later crowds gets a later trigger). → **S2**.
* **K of the NATR size** (`natr_k` = N / Σ 1/n over the whole fills file): a scalar from the month's own future. It moves every fill of the part by the same factor, so it is a normalisation, not a signal; still a live bot cannot know it. → S2 (from month B, or label it).
* Code vs text: § 6 says K is per part, `natr_k(&ff)` is per fills file (`run.rs:544`); state which (a file holds one base; if it holds the 4 phases, K is per base).

### (3) Multiple looks — the count of 18 is right, the bar is not strict enough

Arithmetic in § 7 is right (P(≥ 5 of 8 | fair coin) = 93/256 = 0.363). Its consequence must be stated plainly: P(at least one of 18 cells passes the thesis count) ≈ 1 − 0.637^18 ≈ 0.9997 (independent cells, модель); correlation lowers it but not to anything usable.

The SIGNAL bar «below the p5 in k ≥ 5 of 8» is a per-part bar counted over correlated parts: if the 4 phases are near copies, 5 of 8 is about «both bases below p5» = 0.0025 per cell, × 18 cells ≈ 0.044 family-wise; if the two bases are also close, it is ≈ 0.05 per cell and ≈ 0.6 family-wise (модель). The bar's strength depends on a correlation nobody measured. With the block null of (1) the correlation is inside the draws, and the family bar is a number: **q_c ≤ 0.05 / 18 ≈ 0.003**, which needs ≥ 1 000 draws (200 draws cannot resolve below 1/201 ≈ 0.005). → **S3**.

### (4) One label each, no closure — almost; one hole, one ambiguity

No label closes a lever; `NO-DD-EFFECT` keeps it open; no «winner» word. Good.

* Hole: dd lower in 6 of 8, money fails in 2 of those, coins fail in 1 → thesis count 3; not `DD-BOUGHT-WITH-MONEY` (needs ≥ 4 money fails), not `CARRIED-BY-FEW`, so it falls to `NO-DD-EFFECT`, whose text («did not lower the marked drawdown in ≥ 5 of 8 parts») is then false. Add `MIXED` (dd lower in ≥ 5 of 8, thesis count ≤ 4, neither of the two specific failures dominates) before `NO-DD-EFFECT`, and make `NO-DD-EFFECT` require «dd lower in ≤ 4 of 8». → S5.
* `LESS-SIZE` reads «the mean multiplier of the fills taken»: for a cut cell that multiplier is 1 at the fill, so the label never sees the cut. For `-rwF` the realised exposure is likely > 1 (shallow rungs fill more) and no `MORE-SIZE` label exists. Use one exposure measure for all cells: the $-seconds held (Σ size × m × seconds open, the cut piece ending at the cut), `LESS-SIZE` below 0.9 of the host's, `MORE-SIZE` above 1.1, both read as «compare dd per unit of exposure first». → S5.
* With the nulls of (1), `NO-NULL` disappears (both nulls are defined whatever the money).

### (5) 1 R = 1 % of capital — inherited from a seen cell, not tuned on the lever; acceptable if said

The unit is the one of `stk-stopcap` (seen on this month; `stk-stopcap2` = a 2 R stop), and the grid {1, 2} R sits at and before that seen stop. No size-lever number was seen, so it is not tuned on the lever's own outcome; it is chosen next to a seen stop's result. State that in § 6 (one line), and note that 2 R coincides with `stk-stopcap2`'s level, so on H0 the 2 R cut is «a partial `stopcap2`». The causal fix of S2 changes the unit anyway; the two R values stay.

### (6) The thesis needs the bar

Yes. The thesis count alone is met by luck with probability ≈ 1 (3), so a Chronicle line «thesis met» on the count is a false positive by construction. The thesis is «met» only with the lever's own null at the family bar (S3); the bare count stays a reported number. Not the R7 refusal p5: that bar is per part and on the wrong null (1). → S6.

## Edits (FIX)

* **S1 (null)**: replace § 8: permutation null for `-natrsz` / `-rwF` / `-rwB`, random-cut null at the same count per coin for `-scut*`, both block-drawn over the 8 parts, ≥ 1 000 draws, `Pcg64` seeded as `selnull`; the refusal null only as a reported floor. Before the run, a check: one cell × 8 parts × 100 draws, `Wall:` measured, the rest scaled from it.
* **S2 (causality)**: the cut trigger reads a capital known before 14.10: the coin's capital from month B (14.09 – 13.10, prepared on srv for R7), coins without one never trigger (named, counted); K of the NATR size likewise from month B's fills. If month B's capital cannot be built in this step, keep the hindsight `cap` but label every cut cell «trigger on hindsight capital» in the reading and in the Chronicle line.
* **S3 (bar)**: `SIGNAL-BY-COUNT` needs q_c ≤ 0.003 (18 trials); 0.003 < q_c ≤ 0.05 is a new label `NULL-NOMINAL` («beats its null alone, not the family of 18»); the count per base (r2 / r3 each ≥ 2 of 4) added as a condition, so one base cannot carry it.
* **S4 (coin rule)**: «carried by ≥ 3 coins» adds the cell's `w5` < the host's `w5`. Reason: the NATR lever moves size from high-NATR to low-NATR coins; the host's top-5 fall almost by construction while a low-NATR coin can rise into the top; the rule as written sees only the host's top-5.
* **S5 (labels)**: `MIXED` before `NO-DD-EFFECT`; `NO-DD-EFFECT` needs dd lower in ≤ 4 of 8; exposure = $-seconds held for every cell; `LESS-SIZE` / `MORE-SIZE` at 0.9 / 1.1.
* **S6 (thesis)**: § 3 adds «the thesis is read as met only with `SIGNAL-BY-COUNT`; the count alone is reported, never read».
* **S7 (§ 2)**: «Decision for the owner … whether the money-matched null is right» is a research fork; it goes to the coordinator and this critic, not the owner (it is decided here: S1). The owner decision left: whether part 2 starts.
* **S8 (text)**: § 6 one line on the R unit (5); § 6 K per part vs per file (2); § 12 point 4 (no clamp): the multiplier distribution per coin (not only min / max) is written to `size.tsv` before any dd is read, and a clamped NATR cell is a new trial in a new section.
* **S9 (scope)**: § 1 names the readings taken: «снижение объёма» as an in-stack cut after a marked loss (another reading, size cut after the coin's realised losses across stacks, is not covered); «смена весов в сетках трейлов» as weights on the ENTRY ladder under the trailing centre (if the owner meant the weights of an exit / take ladder, it is not covered). One line each, so the answer to «ты тестил» says what was tested.

## Seven moves

1. Speaker off the sentence: «a cut that acts after the loss takes size from the tail» (H1) is the executor's model, not a measure; nothing in § 9 measures it.
2. The question the number answers vs the question asked: the thesis count answers «lower than the host in 5 of 8», the question is «lower because of this lever and not by luck / by less exposure» → the null and the exposure label (S1, S5).
3. The object and whether the data see it: the walker does not re-run the entry, so a larger NATR multiplier is filled as if it had the base's queue (§ 12 point 4); on small-NATR coins the multiplier can be large and the fill unrealistic — the multiplier distribution must be seen first (S8).
4. Whose words inside the measure: 1 R, the 1 pp margin, the top-5 rule are the executor's (flagged in § 12, good); the bar and the null are now the critic's (S1, S3).
5. What the bar can see: per-part p5 counted over 8 correlated parts cannot see the family-wise error; the block q_c can (S3).
6. Open the sum: money ex-UAI and the largest coin dd hide which coins move; per base and per phase counts, per-coin dd, `w5` (S3, S4); the cut $ per coin in the null draws.
7. Push the way it is not leaning: the draft leans to «the cut lowers the marked dd by construction»; against it, the wick strategy's stacks often revert to the centre, so a cut at −1 R can lose the rebound and the money — the random-cut null at the same count prices exactly that.

## Speed first

Base: 47 cells × 1 part in 21 – 28 s at 3 threads (measured, executor) → the 20 cells × 8 parts walk ≈ 100 s (модель). The null is the cost: 1 000 draws × 8 parts re-walked per cell ≈ 1 – 1.3 h at 3 threads (модель), × 18 cells ≈ 18 – 24 h. Levers, in order:
1. **Linear marks for the re-weighting cells**: on both hosts the exits are price levels (the centre; the rung stop `deep − sd × mg`, kernel 365–366, no size in it), so a fill's marked path does not depend on any size if no exit reads the size-weighted average or $ — then a draw is a weighted sum of stored per-fill unit paths, no re-walk. Gate: one walked `-natrsz` cell equals the linear sum on 8 parts; if not equal, fall back to the re-walk.
2. **The random-cut null only for cut cells whose thesis count is ≥ 5** (fixed here, before any number): the null is the second gate; a cell that fails the count needs no null.
3. Threads to the free cores of srv under `/data/p42-engine.lock`; measured on 1 cell × 8 parts × 100 draws first.

## False positive / False negative

False positive: thesis met by luck with probability ≈ 1 on the count (S6); per-part p5 over correlated parts (S3); hindsight capital in the cut trigger (S2).
False negative: `NO-NULL` blocks the money-adding cut cells (S1); `LESS-SIZE` misses the cut (S5); the NATR coin rule can hide a coin that rises (S4 makes it visible, it does not fail the cell for it alone).
