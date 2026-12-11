# Critic · TK-863 · level quality — report (Opus, fresh)

Read: `kb/task/TK-863.md`, `tables-outcome.md`, `tables-hypotheses.md`, `features.csv`, `tools/p42/tk863/{dissect,analyze}.py` on branch `bb/tk-863-level-quality-pivots-v1-thr_3hxab3y8gj` (HEAD 49152c994).
Recomputed from `features.csv` on srv (`/data/tk863/crit/a1–a4.py`, copies in this thread storage `crit863/`). A = 422 trades 01.01–24.11, F = 14. All $ lev 5. Everything below is «found on this data».

## 1. Defects (worst first)

1. **H3 is a grid-phase artefact.** Shift the 4h grid by an offset (0…230 min, step 10) and the «one 4h candle» set (n 88–111) has mean +0.22 … +4.53 $. The UTC phase (+3.85) sits near the top. The mean over phases is +2.51, close to the base mean of +2.00. At offset +60 min the set totals −11 $ (all) instead of +445 $. Among trades with the same timing (span < 240 min), the UTC split gives span4h = 0: 113 trades, +3.94 vs span4h = 1: 118 trades, +0.21. Same timing, different grid phase, a 3,7 $ gap: noise. H3b (1h grid) behaves the same way: the 5-min phase sweep gives +1.25 … +6.81. The grid-free version (span_min < 120, A: 96 trades, +3.22) has permutation p = 0.20 against random equal-size subsets. The block-bootstrap Δ of a ×1.5 size-up is +154.6 [−1.4; +342.5].
2. **Wrong statistic for the size actions.** Comparing the set mean with the rest («8 of 10 windows set>rest») and using the static Δ = 0.5×Σset both ignore that the base mean is positive. Sizing up any random 109-trade subset of A also «earns» +109 $. Measured against random subsets, H3's excess is +101 $ (p = 0.085, before ≈ 220 cells). The same error in reverse hits H5: it is a size-down of a positive set and loses money by construction.
3. **«Visible» is coded 0 when it is undefined, and in practice it measures age.** A swing needs k closed HTF candles to its right, and the entry comes ≤ 240 min after the last pivot. So all 113 span4h = 0 trades have vis1_4h = 0, and vis1_4h_k2 = 1 occurs only at span4h ≥ 2 (30/30). The visibility tables therefore measure «P1 is old enough», not level quality. H4 (k1-not-k2) is a slice of span4h 1–2 (median span 367 min). 1d k=1 is undefined for P1 on day D with the signal on D+1. Undefined cases should be NA, not 0.
4. **The `nsw_*` columns (HTF swing near L, not a member) are broken.** `jlo = max(min(idxs)−4, jlast−14d−6)` takes the later bound, so the search starts only 4 TF candles before P1, not 14 days back. The count also includes the members' own swings. `nsw_4h_k2 − visany_4h_k2 = 0` on 436/436. The owner's real question (does a pre-existing 4h/1d low stand at L?) was never measured.
5. **The H1/H2 evidence comes from F, i.e. the owner's own examples.** In A the H1 set is +17.2 $ (29 trades) and the H2 set is +22.0 $ (22 trades). Skipping them costs money in A: −17.2 [−101; +64] and −22.0 [−100; +61]. Their «loss» is F −36,2 $ (USELESS ×2, BLUR), which is the very trades that prompted the hypothesis. H1 has 1 stop in A.
6. **NATR30 confound, never stratified.** The tight-cluster effect sits only in NATR30 3–4 %: 34 trades, mean +11.8, against −3.1 / −4.0 in the ≤ 2 % and 2–3 % bins and −3.4 above 6 %. Across the base, NATR30 ≤ 3 % gives 198 A trades Σ +4 $ (5/11 months > 0), while NATR30 > 3 % is positive in 11/11 months. Every level cut has to be read inside NATR bins.
7. **Lots are a post-entry mediator, not a confounder.** Lot 2 fills when price comes back to L (`lot2_decision`), so it cannot be a pre-entry filter. The lot-2 share is flat across buckets: 0.53–0.61 by span and by age_last. Lots 1: 192 trades Σ −377; lots 2: 244 trades Σ +1 141. The tight effect lives in the size of lot-2 wins (lot-2 mean +6.8 vs +4.0; lot-1 mean −1.87 vs −1.99). It is not a stop effect.
8. **Smaller defects:**
   - Static Δ ignores p = 3 slot competition: a skipped trade frees a slot for another trade.
   - The windows are uneven (wa 64 trades over 2 months, n1 11 trades).
   - H6 is non-monotone: pos 0.15–0.2 −3.8, 0.2–0.25 +6.2.
   - H7 rests on 2 April trades (−72.4) plus January −32.6 (n 9).
   - Cells looked at: ≈ 150 (executor) + 9 cuts + ≈ 60 (this critique: phase sweeps, permutations, new bins) ≈ 220.
   - The look-ahead gate is trivially satisfied: the code never reads past `jlast`. It does not test the signal time itself. OK, but it is weak evidence.
   - UTC grid alignment is correct: window bases are UTC midnights and the pivots equal the 30m lows 436/436.
   - k / 0,2 % tolerance: fine for members. For HTF visibility a 4h low within 0,2 % is very strict: the 4h candle low is the min of all its 30m lows.

## 2. Hypotheses: verdicts

Counts: 8 killed (H1, H1b, H2, H3, H3b, H4, H5, H6 as written), 1 modified (H7), 2 replaced by grid-free / physical versions (H3 → N6, H6 → N5).

| id | verdict | reason (A, recomputed) |
|---|---|---|
| H1 | kill | A set Σ +17.2 (6/11 months > 0); the «loss» is only in F, which is the owner's example trades |
| H1b | kill | the set is positive in A, so a half size loses −8.6 $ |
| H2 | kill | A set Σ +22.0; 1d k=1 is partly undefined; 4h «not visible» = not yet confirmable |
| H3 | kill | depends on grid phase (0.22 … 4.53 over offsets); excess over a random subset p = 0.085 before ≈ 220 cells |
| H3b | kill | 1h phase sweep +1.25 … +6.81; n 38 |
| H4 | kill | measures P1 age (span4h 1–2); the loss rests on 2 months (04: −76.8, 07: −101.0); boot Δ [−66; +318] |
| H5 | kill | size-down of a positive set (A +203); Δ −101.6 [−324; +117] |
| H6 | modify → N5 | pos depends on the range top, not on the room below; non-monotone; boot [−150; +352] |
| H7 | keep (low) | n 9, mean −12.3, permutation p = 0.007, boot Δ +110.7 [+5.7; +280.3], 1/7 months > 0; rests on 2–3 trades |

New mechanism-based hypotheses (exact causal definitions):

- **N1 — the second test is fresh (age_last).** age_last = signal minute − extremum minute of the LAST member pivot. Entry only if age_last ≤ 120 (engine `fx = 120`) or ≤ 180 (`fx = 180`).
  - Mechanism: price coming back to the support soon after the second bounce means the buyers' defence is weak and sellers press. A return after 3–4 h means the level was defended for hours and the breakdown has no momentum.
  - A, by age_last bucket (60–90 / 90–120 / 120–180 / 180–240 min): mean +6.37 / +1.96 / +1.21 / +0.05, monotone; stops 2 / 8 / 12 / 10; avg win 14.1 / 9.1 / 9.5 / 9.1. ≤ 120: 191 trades Σ +670, 9/11 months > 0; > 180: 92 trades Σ +4.9.
  - Holds in both NATR halves except 90–120 at NATR ≤ 3.
  - F: > 180 is 4 trades −39.9.
  - It is an existing engine parameter. fx 240/300/400 were run before; < 240 was not on this base, so check the Chronicle (В-213).
- **N2 — volatility regime of the coin.** NATR30 (mean TR of 14 closed 30m candles / close) > 3 %.
  - Mechanism: a 2,5 % stop and a fixed take ladder need movement; in a quiet coin the level is chopped until the time exit.
  - A: ≤ 3 %: 198 trades Σ +4, 5/11 months > 0; > 3 %: 11/11 months > 0.
  - Engine `natr_min` (0.4 now; map its NATR definition to this one by the cut share ≈ 47 %). It is a coin filter, not level quality; check the Chronicle for earlier `natr_min` sweeps first.
- **N3 — cascade cap = H7 modified.** The level is admitted only with exactly 2 members (n_mem = 2); a third joined pivot cancels the setup.
  - Mechanism: a support tested three or more times has its bids already used up and becomes a chop zone; the breakdown came earlier or never comes.
  - A: 9 trades −110.7. This needs an engine parameter (cap on members); if none exists, it is a code change.
- **N4 — the true HTF level (the owner's «видно ли на 4h/1d», measured correctly).** A confirmed swing low of 4h (k=1) or 1d (k=1), within 0,5 % of L, whose candle closes BEFORE P1's 30m candle and is not later than 14 d before the signal (fixed `nsw`, members excluded).
  - Mechanism: a level visible to HTF traders gathers more orders, so its break releases more stops below.
  - Not measured yet: phase-3 measurement first (fixed `dissect.py`), no engine cell before that.
- **N5 — room below to the floor (replaces H6).** room = (L − min low of the closed 30m candles of the last 7 d) / L, measured in the engine's first-take distance. Skip if 0 < room < 1 take.
  - Mechanism: an older low just below the support catches the breakdown before the take, and the trade exits flat or at the time limit.
  - Needs the take distance of the base keys; static check before any cell.
- **N6 — grid-free tight pair (what is left of H3).** span_min = last member extremum − first member extremum < 120 min (the minimum possible is 90 at k=2).
  - Mechanism: a double test within two hours is one supply event seen twice, not two unrelated lows (the owner's «один пивот по факту 4h»).
  - A: 96 trades +3.22 vs +1.64; p = 0.20; the effect sits only in NATR 3–4 %. Weak.
- **N7 — a weak bounce between the pivots.** bounce_peak (highest high between P1 and P2 minus L) ≤ 1,5 NATR30.
  - Mechanism: the second «pivot» is part of the same dip, not a defended return.
  - A: 112 trades mean +0.64 vs +4.85 in the 1.5–2 bucket; non-monotone above. Low priority, no cell.
- **Not pursued:** time of day (signal at 08–12 UTC −0.3, 20–24 UTC −1.5; no mechanism); width_1d / NATR4h ≤ 2 (92 trades −0.25, 6/11 months, weak).

## 3. Ranking and proposed pre-registration

Ranking: **N1 (fx) > N2 (NATR regime) > N3 (cascade cap) > H1 as the owner's rule (answer only) > N6 size-up (risk cell)**. N4 and N5 go to measurement first.

Engine cells (≤ 8; base = В-254 keys + s = 2.5, lev 5, p = 3; one batch):

| cell | change | answers |
|---|---|---|
| C0 | base | reference (must equal the page 436/436) |
| C1 | fx = 180 | N1 |
| C2 | fx = 120 | N1 |
| C3 | natr_min ≈ 3 % (mapped) | N2 |
| C4 | member cap n = 2 (if the parameter exists, else drop) | N3 |
| C5 | fx = 120 + natr_min 3 % (one line, not a sum) | N1 × N2 |
| C6 | gap1 ≥ 2 d → skip (the owner's practitioner rule, threshold fixed now) | H1 for the owner |
| C7 | span_min < 120 → size ×1.5 | N6 + the risk line below |

**Selection / confirmation (written before the run):**
- Split A into A1 = 01.01–30.06 (m01–m06) and A2 = 01.07–24.11 (wa, wb, wc, n1).
- A cell is accepted only if, in BOTH A1 and A2 separately:
  - the paired-by-day Δ Σ $ vs C0 > 0;
  - the lower bound of the block bootstrap by days (block ⌈n^{1/3}⌉, Holm over 7 cells) ≥ −20 $;
  - the longest days to re-high ≤ base + 3 d;
  - max drawdown $ ≤ base.
- For fx/natr choose the value on A1, confirm on A2, then cross: choose on A2, confirm on A1. A cell is kept only if both directions agree.
- F 25.11–05.12 is an observation only.

**What the engine run must show** (static Δ is not evidence):
- The trades removed vs C0 match the static cut set (≥ 90 % overlap). New trades that enter through freed slots are listed separately with their $.
- Δ per month.
- Wins and losses separate with counts, stops separate.
- Max drawdown $ and % of margin, re-high (max / mean / p90 / share under water), Sharpe.
- The trial counter ≈ 220 + 7.

**C7 risk line (lev 5, 2 500 $ position, 500 $ margin):**
- Observed stops: lot-1-only −32.4 avg (worst −35.6); both lots −68.1 (worst −76.2).
- At ×1.5 (3 750 $ position, effective leverage 7.5 on 500 $): lot-1 stop ≈ −49 avg / −53 worst; both lots ≈ −102 avg / −114 worst = 23 % of the margin per trade. Three concurrent both-lot stops ≈ −343 $ = 69 % of one margin, 14 % of the 2 500 $ account.
- Liquidation distance at 7.5× ≈ 13,3 % − maintenance ≈ 12,5 %, so 5× the 2,5 % stop. Safe unless there is a gap or slippage on thin coins; worst observed slippage 2,75 % against 2,5 % nominal.
- Acceptance for C7 additionally: max drawdown ≤ base × 1.2 and no single day ≤ −150 $.
