# TK-1053 — critic of the result (PS-1389, L-960), 13.12.2026

Object: `kb/task/TK-1053.md` and `kb/task/TK-1053/data/*` at SHA 4079d19a5 (branch `worktree-agent-a4e910da27235739f`), read against PS-1389 (protocol-draft v2 + section 16), RULEBOOK §3–§5, В-274, В-299, В-301. Extra counts of my own on srv from the stored cells (`/data/tk1053/run/all`, `read53` / `lib53` functions, read only; script deleted after the run); every number below is measured, seen data.

**Verdict: PASS with 5 text FIX items (no rerun, no label changes).** The run follows the prereg, the gates hold, the labels follow the written ladder. The H3 headline needs three facts printed beside it: what the перехай 90 is, how concentrated the Δ is, and the exact meaning of «no leverage».

## 1. Owner's words and my reading

- «остальное в целом делай прикольное» (В-301): approval to test H-383 and its development. His rule (the SMA20 hold) ran as C1 on the same ladder, so his reading was run beside ours (be water). C1 A −0.45 [−2.57; +1.77], «no money at this definition», 3 / 8; the TK-1045 label stands.
- В-274 «без плечей», one place, the whole deposit: reading A is the record. Reading B is a leverage row: correctly shown beside and never as the headline.
- В-299 «устойчивость стратегии и помесячные метрики»: the monthly table and the robustness block come first. Met.

## 2. The brief's questions

### 2.1 Is A-pre really unleveraged? Mostly yes, with one wording fix.
- **During the base trade: no extra exposure.** The far part is carved out of each lot (lot = 50 % of the deposit; the main ladder keeps the base's absolute step sizes through `q_den = 100 − fp`, TK-918; the far part takes fp % from the remainder the base would close at its return / trail exit). G0-f checks this on m02: 45 of 45. The cell's notional equals the base's notional.
- **After the base exit and before the next entry:** 10 % of the deposit is held and 90 % is idle. Gross is below 1×.
- **At the next entry: 259 of 608 entries (43 %).** Two positions are open at once: the new trade on the whole deposit, plus the far part (up to 10 % of the deposit) until its exit fills. Gross is up to 1.1×, for p50 1.64 s / p90 8.43 s / max 29.71 s. The seconds come from the fill model, not from a choice to hold: the exit is the first trade print on a thin coin ≥ decision + 4 ms. The P&L of those seconds is the exit price of that fill model, not money earned by extra exposure. Live, a market close hits the book in milliseconds. **The +1.11 is not made by leverage.** Still, «no leverage» is literally false for those seconds → FIX 1.
- **Lost keys:** 7 base keys (base net +$9) are dropped against the cell. This is conservative.
- **Causality:** the pre-emption moment is the next first-come base entry. That entry is known from signals up to that moment and its exit happens after it. No look-ahead.

### 2.2 Which falsifier governs: the written pooled-Δ form or the per-trade test?
- **As written, the pooled-Δ falsifier trips.** Its written consequence: «the model is wrong at this definition, printed, and the engine cells are read as they are». That is what was done. No label of the run rests on the share model; every label comes from an engine cell. So nothing in the labels changes.
- **The written form was wrong when registered, and I missed it at my PASS.** PS-1389 §1.2 itself registers the A model as affine: +0.05 / +1.21 / +2.71 at fp 10 / 20 / 33. That is a share-independent displacement of +1.10 plus a slope, and the proportional test could never pass on it. The affine form passes exactly on the engine: Δ + 1.10 = 1.15 / 2.31 / 3.81, ratio 1 : 2.01 : 3.31 (asked for 1 : 2 : 3.3). The per-trade deviation is 0.004 pp. Engine = model to two decimals in A and in B.
- **What follows:** the model rows (`data/model_apre_shares.md`, Next (1) «fp 20: +5.49») remain models. They must carry the line «registered falsifier tripped as written (pooled form); affine form and per-trade linearity hold» → FIX 4. The engine cells at fp 20 / 33 under A-pre are still unrun, which is development path 1.

### 2.3 Is +1.11 pp real money? Open the sum.
- **Far-kind lines of H3, $ on $500 over 16 months:** take 50 · +255, pre-empted 248 · +302, far stop 258 · −535, cap 51 · +75, lost 7 · −9. Sum ≈ +$88 = +1.11 pp a month. Gross plus $632 against minus $535: the net is 14 % of the gross.
- **Paired per trade (my count, 608 keys):** 301 positive · +$710, 307 negative · −$612, sum +$98 before the lost keys.
- **Top paired trades:** the **top 10 paired trades = +$79 of +$98 (80 %)** and the top 20 = +$149, more than the whole Δ. Without its 10 best paired trades, H3's Δ is ≈ +$19 (≈ +0.24 pp a month; +0.12 after the lost keys). The 10 are spread over **8 different months** (2025-09 … 2026-08) at $7.4–11.1 each. That is the +6R take cap: 15 % of a far part of ≈ $50 ≈ $7.5.
- **Top coins:** the **top 5 coins by Δ = +$71 (73 %)** (USELESS 21.7, SKR 13.7, ARIA 12.8, XPL 12.5, SKYAI 10.4).
- **The no-take twin p10h0** (same mean, Δ +$101) is far more concentrated. Its top 10 paired = +$139, more than its Δ. ALPINE 2025-10 alone is +$36.7, USELESS +$21.8. Without its top 10 the Δ is negative.
- **What the take does:** with the same mean (+1.11 vs +1.12), the take turns a lottery tail into many capped, evenly spread wins. That is the one measurable thing it adds.
- The robustness block's «without top 10 trades» (H3 +2.51 vs base +1.66) cuts each cell's own merged top trades. Those are mostly base trades, so that cut does not test the sleeve. The paired cut above does → FIX 3.
- **By month:** without 2025-08 the Δ is +1.52 pp a month; without its best Δ month (2026-01 +6.41) it is +0.88. Δ is > 0 in 5 of 6 quarters. Only Q3-25 is negative (−2.1).
- **Reading:** a structural tail payoff (a far part pays only on dumps that continue). It is real in sign on these 16 months, not separable from noise: [−0.34; +2.51], 2025 +0.19, Holm 1.00, DSR 0.06.

### 2.4 What drives перехай 90?
- **One window: the start of the sample.** No new equity high from 31.07.2025 to 29.10.2025, trough −7.7 pp on 15.09.2025. Equity is −5.4 at the end of August; in August 16 of 30 far parts stopped, Δ −3.26 pp.
- **Outside that window the longest перехай is 53 days**, against the base's 49 (base second-longest 44). p10h0 has the same opening window, shorter (63 d, to 02.10.2025), then 49.
- So перехай 90 is real for anyone who started on 01.08.2025. It is one episode, the first window of the sample, not a recurring property. The worst 3-month window (+0.1, 2025-08..10) is the same episode.
- **H3's max DD of 8.4 % is a different episode** (42 d, recovery 11 d). The opening hole is 7.7 pp, measured from 0.
- The card states 90 against 49 without this split → FIX 2.
- **Stops by month (merged rows of kind stop = far stops):** 2025-08 16 · −$54; 2025-09 16 · −$69; 2025-10 31 · −$94; 2026-06 22 · −$72. Small minuses 54 · −$44 in total (base 239 · −$148).

### 2.5 Labels against the written ladder
- **H3 «плюс, не отличим от волатильности»:** correct. Δ > 0 in both years (+0.19 / +1.53) and its control p10h0 is not beaten (+1.12).
- **p10h0 «lead — null not evaluated»:** correct (it is a comparator cell). It is the object that earns, and it carries no null.
- **H1 «unclear (year split)»** (+0.76 / −0.27), **H2 «unclear (sees ≥ 2.99)»** and **C1 «no money at this definition»** all follow the ladder. H1 was pre-seen by the model (+0.05); the engine confirmed it, which is a model check, not a fresh test (as written in the prereg).
- **DSR N 134** (3 step-0 looks added, written in section 16 before the run): accepted.
- **«Seen only» everywhere; 13.12 not read; D0 14.12:** correct.

## 3. Two axes (the cell each claim sits in)

| claim | cell | attack |
|---|---|---|
| H3 / p10h0: «holding 10 % of each lot until the next entry adds ≈ +1.1 pp a month without leverage» | **plus seen, true+ vs false+ undecided.** The mechanism is real (p10k6 ≈ p10h0, 5 of 6 quarters); the money is not separable from noise | 80 % of Δ is in the top 10 paired trades, 73 % in 5 coins; the 2025 half is +0.19; leverage is ≤ 1.1× for seconds only (fill model) |
| H1: «a small take sleeve is ≈ 0 under one place» | **true− candidate for money under A** (engine = model; the displacement of 251 setups, +1.10 pp, eats it) | it is the accounting that kills it, not the far part: B and A-pre both say the far part itself earns |
| «the take adds nothing under pre-emption» | **true for the mean** (+1.11 vs +1.12) | **false− risk on shape:** the take cuts concentration (top 10 paired $79 vs $139) and spreads wins over 8 months; it lengthens the opening перехай (90 vs 63) |
| maker vs market per touch +19 / +22 bps | **plus seen, upper bound** (strictly-through fill, no queue) | invisible on money at fp 10 |
| C1 (his SMA20 hold at small size) | **true− candidate at this definition** (3 / 8, both years < 0) | definition-bound (A displacement, k 6 arm); it is not his full-size rule, which TK-1045 labelled |

## 4. FIX list (`file:line → change`)

1. `kb/task/TK-1053.md:19` «(… no displacement, no leverage)» → «no displacement; gross ≤ 1.1× for seconds at 259 of 608 entries while the far exit fills (p50 1.6 s, max 29.7 s; trade-print fill model, live ≈ ms); the money is not from that exposure».
2. `kb/task/TK-1053.md:19` and the robustness row «перехай» → «перехай 90 = the opening window 31.07–29.10.2025 (trough −7.7 pp on 15.09.2025; 2025-08: 16 of 30 far parts stopped); outside it 53 d (base 49 / 44); p10h0 63 → 49».
3. `kb/task/TK-1053.md:105` (Weak points, A-pre) → add: «paired Δ is a tail: H3 top 10 paired trades +$79 of +$98 (without them ≈ +0.24 pp a month), top 20 +$149, top 5 coins +$71; p10h0 top 10 +$139 > its Δ (ALPINE 2025-10 +$37) → negative without them; the take spreads the tail (top 10 over 8 months, ≈ $7.5 each = the +6R cap); the robustness block's own-top-10 cut is not this test».
4. `kb/task/TK-1053.md:95` (deviation 3) and `kb/task/TK-1053/data/gates.md:19` → add: «per the prereg's own consequence (model wrong → engine cells read as they are) no label depends on the model; the affine form passes on the engine (Δ + 1.10 = 1.15 / 2.31 / 3.81 = 1 : 2.01 : 3.31); the written pooled form contradicted PS-1389 §1.2's registered model numbers and the protocol critic missed it». The same line goes on `data/model_apre_shares.md` and on Next (1) «fp 20: +5.49» (model).
5. `kb/task/TK-1053.md:117` (What works (2)) → after «+1.12 [-0.46; +2.84]» add «lead — null not evaluated; Δ rests on its top 10 paired trades».

## 5. Development

- **What part works and why.**
  - **The far part earns when the place is not taken from the base.** p10h0 +1.12 and p10k6 +1.11 under A-pre; B +1.56 as a leverage row. Under A the same far part is ≈ 0 because the displacement costs +1.10 pp. Three accountings tell one story: the dumps after the base exit pay, the one-place rule was the price, and the pre-emption removes that price without leverage.
  - **The take does not add mean money under pre-emption, but it shapes the payoff.** The wins become capped ≈ $7.5 takes spread over 8 months, instead of a few lottery tails (ALPINE +$37).
  - **The maker take beats its market twin per touch** (+19 / +22 bps).
  - **The engine reproduces the share model exactly** (per trade and affine pooled). Any share is a cheap model row, and the engine run is a check.
- **Next variants (cheapest first):**
  1. **A-pre engine cells at fp 20 and fp 5** (own prereg, counted; the model at fp 20 says +5.49, DD 12.5, worst month −8.7). The share is the risk dial, and the concentration should be printed per share.
  2. **The opening hole (Aug–Sep 2025, 32 far stops):** far stop 3–4 %; or a far part kept only when the base exited on its take (the dump already under way), which is a pre-count on the stored rows (paired Δ by the base exit kind, one look); or a pause after N far stops in a row.
  3. **The take on A-pre as a concentration control, not a money lever:** k 8 / 10 and the maker take (K − T > 0) on the A-pre line. Read top-10-paired and coin shares as a registered column.
  4. **For live:** send the far close together with the new entry. The overlap shrinks to milliseconds; this is an execution note, no research run.
  5. **Forward cells from 14.12.2026** (the frozen 35 + base). Money label only after ≥ 20 take-fired far parts.
- **Outsiders kept alive:**
  - s20k5 (7 / 8, +4.89, перехай 56, lead) and s10k5 (7 / 8).
  - s33k4: the only interval above 0, at DD 18.
  - Reading B as a leverage row (k10n20 B 8 / 8); its 2025 ≤ 0 is a regime question.
  - C1 (his SMA20 hold) and C2; H0 at every share; the TK-1045 fp 50 cells.

No label here closes any of them.
