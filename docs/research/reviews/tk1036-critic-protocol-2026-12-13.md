# TK-1036 — critic on the pre-registration DRAFT, retests fixed family (2026-12-13)

Object: `kb/task/TK-1036/protocol-draft.md` (SHA eea1aee5d), `kb/task/TK-1036.md`, `kb/task/TK-1036/counts.txt`; background TK-1029 (`retests.csv`), TK-1028, TK-1026, H-375 / H-376 rows, RULEBOOK §2–§4. No run exists; this is the framing and design check before the Chronicle prereg.

Owner words (verbatim): «я думаю что помимо тупых тейк стопов и трейлов надо потестить ретесты» · «для ретестов на время можно выключить или ослабить выход по возврату за уровень» · «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков … сообщающиеся сосуды».

**Verdict: FIX** (10 items, none needs the owner; after them PASS without another round if the executor writes them as stated).

## 1. My own reading of his words (before the draft's)

1. «потестить ретесты» beside «тупых тейк стопов и трейлов»: the retest is a trade-management tool on OUR trades (keep / add / re-enter at the broken level), not a new signal.
2. «для ретестов на время можно выключить или ослабить выход по возврату»: the return exit is the obstacle to a retest (a retest crosses back toward the level, the rt exit fires, we are out). Two readings of «на время»: (a) «temporarily, for the retest study» → rt off / loosened globally while the retest arms run; (b) «for the retest window» → rt paused after a break. Both are honest; both must run. In both readings the retest arms run **with rt off or loosened**, not on the base rt.
3. «увеличить длинную прибыль … чуть … снижения коротких убытков»: two vessels named — the LONG profit (trail / ladder wins) and the SHORT (small) losses; «чуть» = he expects the small-minus effect to be small and does not require it. The stops vessel is the price he did not name.

## 2. Framing check (every condition he never said)

| condition in the draft | his / ours | changes his object? | action |
|---|---|---|---|
| retest = break ≤ L × 0.99, band L × 0.997, within 60 min of the fill (D 1 %) | ours (TK-1029) | decisive: D defines which events are retests; «фиксированные» = a fixed distance, the value is ours | run his axis: D as a model axis (FIX 7) |
| W 15 min (chosen after the lag table) | ours, after the look | no | labelled, keep |
| «на время» = rt paused W min after the **touch** (A5 / A6) | ours | **yes**: the touch (first print ≤ L) happens on almost every trade, so `rw` from the touch is a global delay, not «для ретестов» | FIX 2 (anchor on the break) |
| A1 global «the nearest the engine has» | ours wording | under reading (a) A1 IS his literal cell | FIX 2 (relabel) |
| «ослабить» = rk 0 / rs 30 / fp 50 | ours | partly: the literal «ослабить выход по возврату за уровень» is a wider return depth rf, missing from the grid (H-375's own note lists «off / wider rf / longer rk») | FIX 1 |
| add-on C1 / C2a run with the base rt («rt at L + 0.2 % acts first») | ours | **yes**: contradicts «для ретестов … выключить выход по возврату»; the add at L × 0.997 is cut at L × 1.002 | FIX 3 |
| «длинная прибыль» = the wins vessel | ours | **yes**: wins mix 202 rt small wins (+29.68 %) with 132 trail wins (+115.60 %); arm A removes the rt pot, so «wins up» cannot read his vessel | FIX 4 |
| stop L × 1.005 / L + 1 NATR; «bar» = 1 min; take T 1 / 2 / 4 % in the model | ours | no (two values each, labelled) | keep |
| K0N one position, displaced setups counted | inherited base frame | no | keep |
| exposure-neutral add, leverage row on request | his (В-274, VESSELS §3) | — | keep (answers §13 Q3: yes) |

No owner question is needed: every decisive «ours» is fixed by running his reading beside ours.

## 3. Checks on the numbers (re-counted on `retests.csv`, measured, seen data)

- Pools, fills, rt pot (+29.68 − 29.51 = +0.17), day σ 0.81 / 0.71, the 2.92 pp minimal effect: re-computed, match `counts.txt`.
- **Where arm A actually lands (the sum opened):** the 441 rt trades are 184 with no retest (135 no break, 49 no return), 27 retests while open (K), 230 retests after our exit (R). Of the 230, **228 break AFTER our rt exit** (2 before). So A1 acts first on 184 non-retest trades, and with rt off those 228 trades are still open at the break and the retest: under the owner's lever the K pool is ≈ 72 + up to 228 (minus the trades the 2.5 % stop takes before the break; R0 counts it), not 72. Arm B «re-enter after our exit» is mostly «rt on, then sell again at the band» — a valid variant (ours) and the natural paired twin of «rt off / paused from the break» on the same 228 events.
- Unseen window events: «≈ 21 by the 367 / 470 day rate» (`protocol-draft.md:68`); by the per-trade rate 24 × 367 / 615 ≈ 14 retests, ≈ 11–12 R-pool fills. A sign check either way; the number is corrected.
- Fill-line bias for arm A (`protocol-draft.md:29`, `:127`): «engine Δ is conservative» pushes one way only. rt exits leave (optimistic fill removed), but the same trades now leave by the stop, also filled at the trigger print in a fast rise (optimistic too). Direction not established.
- Thesis number «3 of 4» = 75 % (n 236) against the base entry's 69 % (raw 24 h ≥ 6 %), on the look-ahead label «held»: stated by the draft itself; held as an unchecked lead.
- Look-ahead in model readings: the rules as written use only the break, the band entry, the exit time and the cutoff timer — all causal. The risk is the file: `retests.csv` carries `cls`, `cls_d03`, `cls_d2`, `t_peak`, `post24_*`, `r24_*`; G-causal must name these columns as forbidden in any filter or pool assignment (FIX 8).
- Twin T2 (same coin, 25–72 h BEFORE the setup) sits on the calmer pre-setup stretch: its ≥ 6 % fall share is 45–50 % against 66–71 % at entry (TK-1026), so it is an easy null for arm B. N3 «defined by the executor before the run, used only if T2 is blind» (`:138`) leaves the only null that sees the retest shape undefined and optional (FIX 5).

## 4. The bar (what it can see) and how to see smaller

- Honest as written: unpaired ≈ 2.9 pp a month pooled, arm A ≈ 2.2 borrowed (model), ledger levers 0.2–2.3 → most single cells «unclear». Fewer cells do not narrow a cell's bar; they only lower the trial count.
- What can see smaller, all inside the frozen data: (i) **paired per setup**: arm A vs base on the same setups, and «rt paused from the break» vs B1 on the same 228 events (common market noise cancels); the day-block interval on the paired day-difference, not on two unpaired lines; (ii) X in «unclear (sees ≥ X)» (`:163`) = the cell's OWN measured paired half-width × 2.8 / 1.645 after the run, not the borrowed 2.2; (iii) the trade-by-trade paired list by group (none 184 / K 27 / R-after-rt 230 × exit kind), which shows the mechanism (rt-off trades moved to trail / stop / BE) where the money bar is blind (RULEBOOK §3 «cause before verdict»). Do not pool L1 with L2 (the same trades).

## 5. RULEBOOK §2 line by line

Thesis ✓ · data see the object (ticks, event level) ✓ · his words in columns ✓ with rows wrong (FIX 2, 3, 4) · smallest effect + dumb rule ✓ (refine FIX 6) · plan vs design, unit cost × count ✓; **smoke slice missing** (FIX 9) · prereg contents (thesis, row, data, frozen set, variants in trade order, metrics, budget, reading rule, falsifier with a number) ✓ · compute only the delta: the cell store is not searched for existing `rf` / `rk` cells on graph `fx300rk-jw33-0221`, and TK-886 numbers are «units not re-read» (FIX 9) · Binance, event level ✓ · trial counter ✓ (restate after the fixes) · card Algorithm / Weak points ✓ · deviations section ✓; the non-PGO research build (RULEBOOK §3, В-32) is stated but not written as a deviation with whose call (FIX 10).

Reading rule (§11): labels, no closure, development by vessel, «no money at this definition» names the next cell — В-282 compliant ✓. H-B's «stop-first ≥ 20 %» (`:62`) tests the thesis SENTENCE, not money: keep it labelled so.

## 6. FIX list (`file:line → change`)

1. `kb/task/TK-1036/protocol-draft.md:109` (after A7) → add **A8 `rf=0.5`** (return depth = L × 1.005, the arm-B stop line) and **A9 `rf=1.0`**, × L1 / L2 = 4 param cells: the literal «ослабить выход по возврату за уровень» (H-375 note «wider rf»).
2. `protocol-draft.md:10`, `:79`, `:107–108` → the «на время» row lists both readings (a) temporarily = A1 / A8 / A9 global — HIS cells, not «the nearest the engine has»; (b) a window — `rw` anchored on the **break print ≤ L × 0.99** (rt off, or its threshold at L × 1.005, for W min after the break), not on the touch; A5 / A6 redefined so; the touch-anchored delay may stay as a separate variant if wanted, labelled «global delay».
3. `protocol-draft.md:117–118` (C1, C2a) → the add cells run on top of **A1 (rt off)** on both lot 1 and the add lot (his «для ретестов … выключить»), with the base-rt version beside as ours; restate the K pool under A1 in R0 (≈ 72 + up to 228, minus stops before the break).
4. `protocol-draft.md:11`, `:19`, `:127`, `:165` → four vessel lines, pre-registered by exit kind: **long wins** (trail / ladder / take, his «длинная прибыль») · **small wins** (rt, BE) · **small minuses** (any non-stop exit < 0, rt and BE) · **stops** (+ tails), each n × avg = Σ pp a month, with g per vessel; «long profit up» is read on the long-wins line only.
5. `protocol-draft.md:138` → define **N3 now** (same coin, random time inside the same 16 windows, causal: a ≥ 1 % fall below the 60-min high then a return to within 0.3 % of that high, the same bracket / stop) and run it beside T2 on every Mx / Bx reading, not «only if T2 is blind».
6. `protocol-draft.md:136`, `:163` → arm A and «paused-from-break vs B1» read as **paired day-differences**; X in «unclear (sees ≥ X)» = the cell's own measured paired half-width × 2.8 / 1.645; add the trade-by-trade paired list by group (none 184 / K 27 / R-after-rt 230 × exit kind).
7. `protocol-draft.md:91` (definitions) and §6.3 Mx row → D as the model axis the thesis names: B1 at T 2 % for **D ∈ {0.3, 2} %** beside D 1 % (`cls_d03` / `cls_d2` already exist in the scanner), +2 model readings; plus a **taker band-entry fill line** for B1 / B2 (sell at the first band-entry print, taker fee) as the second fill line, not a trial (answers §13 Q2: maker without queue is «at most»).
8. `protocol-draft.md:68` → unseen ≈ 14 retests / ≈ 11–12 R-pool fills (per-trade rate), not ≈ 21; `:29` and `:127` → arm A fill bias «direction not established» (rt optimism removed, stop optimism added), the E + Δ line printed for arm A if the TK-989 tool runs; G-causal (§5) names the forbidden `retests.csv` columns (`cls*`, `t_peak`, `p_peak`, `t_leave`, `post24_*`, `r*_min/max`, `e*_min/max` beyond the decision time).
9. `protocol-draft.md:144–147` → R1 and R3 open with a **smoke slice** (one window, control byte gate there first); before R1 search the cell store for existing `rf` / `rk` cells on graph `fx300rk-jw33-0221` and re-read the TK-886 `rm` units.
10. `protocol-draft.md:123`, `:131`, `:149`, `:184` → stage 2 code cells (C2b, C3, C4a, C4b: 4 cells, ≥ 200 lines) leave this prereg's counter: own prereg after stage 1, counted when opened (not cut); the budget restated (43 − 4 + 4 A8 / A9 + 2 C1 / C2a on A1 + 2 D readings ≈ 47); the non-PGO research build for R3 written in §14 as a pre-stated deviation with the coordinator's call (RULEBOOK §3, В-32).

Answers to §13: Q1 K-pool cells are worth it only on top of rt off / paused (FIX 3), where the pool is up to ≈ 4×; Q2 keep the limit, add the taker fill line (FIX 7); Q3 yes; Q4 yes, up front (FIX 5); Q5 one shared unseen pass and one binary — agreed; the H-375 counter is one number across TK-1036 + TK-1037.

## 7. Two axes (the draft's claims, placed)

| claim | cell | attack |
|---|---|---|
| «3 of 4 held retests fell ≥ 5.8 %» (lead for the thesis) | **unclear, framed** — leans true+, risk false+ | look-ahead label; base's own tail 69 %; no shape null until N3 (FIX 5) |
| «the rt pot is net zero, the lever opens it» | true (measured +0.17 over 441) | net zero does not mean free: 239 small minuses at −0.123 may become stops at −1.555 (MAE ≥ 2.5 % in ~80 % of raw 24 h); 184 of 441 never retest |
| «most cells will read unclear» | true− forecast of the bar | narrowed by pairing (FIX 6); the vessel and trade lists read where the money bar cannot |
| «arm A engine Δ is conservative» | **unclear** (one-sided push) | stop fills are optimistic too (FIX 8) |
| «a limit at the level is adverse by construction» (26 % vs 10 % failed) | true (measured, look-ahead label for description only) | kept as the literal H-376 cell — right |

## Development

- **What part works (seen, lead):** the retest is frequent (367 of 615; 295 after our exit, 268 band fills), the moves after it are far, and the rt pot is a net-zero 441-trade vessel his lever opens. The thesis has a real mechanism: the stop can sit just past the level (0.5–0.8 % risk) at the point where the base now exits.
- **Why it may not:** the same coins fall that far from random moments; with rt off the trade sees a > 2.5 % rise in ~80 % of raw 24 h windows; 184 of the 441 rt trades never retest, so a global rt-off pays its cost mostly outside the retest.
- **Next variants, in order of nearness to working:** (1) rt off / rf 0.5 on line L2 (wide stop, tail capped) — the cheapest test of «длинная прибыль»; (2) rt paused from the BREAK for W min, its threshold at L × 1.005 — his object literally, one small key; (3) the paired twin: «stay in» (2) vs «exit and sell again at the band» (B1) on the same 228 events — sees a smaller effect than either alone; (4) the add at the band on top of rt off (K pool up to ≈ 4×), exposure-neutral; (5) B1 at d 0.3 % before the literal limit at L.
- **Outsiders kept alive:** the literal H-376 (limit at L, 3 min, 1 NATR); D 0.3 % and D 2 % retests; the taker band entry; the long cutoff Bx30 / Bx60 for his «длинные ретесты»; the opposite long on failed retests (33 rows, 24 h +5.5 % p50, a direction only); A7 tighter rt; stage 2 (H-377 second add, H-378 sizing, H-392 loop) as its own prereg on the stage-1 counts.
- **Rigid only the measurement:** G-causal with the named columns, G-off byte gate on a smoke slice first, fills named per line, VIP 3 fees, 4 ms, one unseen pass for both families, one H-375 counter.

---

## Re-check of draft v2 (SHA 33d39610e), 2026-12-13

**Verdict: PASS.** All 10 items are applied in `kb/task/TK-1036/protocol-draft.md` (v2). Budget re-counted: engine 27 = param-only 14 (A1–A4, A7–A9 × 2 lines) + code 9 (A5 / A6 × 2, B1–B5) + producer 4 (C1, C2a × on A1 / base rt); model 20 = Mx 12 + Bx 6 + MD 2; 47 trials, arithmetic matches.

The executor's deviations, judged:
1. **`rf 0.5 / 1.0` with `rk 0`** — accepted. A2 (`rf 0.2 rk 0`) is the anchor at the same `rk`, so A2 → A8 → A9 is a clean titration along `rf` alone, and his «ослабить» is not undone after the first take (with `rk 1` the threshold drops to the level itself). One condition: the reading names the pair A8 − A2 as the `rf` effect and A2 − base as the `rk` effect (no step reads as two levers at once).
2. **Pause window holds the threshold at L × 1.005, not rt off** — accepted. It is «ослабить» under reading (b), at the same price as arm B's stop, so A5 / A6 against B1 is a fair paired comparison on the same events; «выключить» is covered by A1 under reading (a), and rt off inside the window is kept as a named outsider (once `rw` exists it costs seconds, so opening it is cheap and gets counted when opened).
3. **228 = at or after our exit (222 strictly after, 6 in the same millisecond)** — correct; my count used `t_break ≥ ext`. Same-millisecond cases: the K / R pool rule (band entry at or after the exit) is causal either way.
4. **Non-PGO research build** — no reason against the coordinator's call. Rust has no fast-math, and PGO changes code layout and inlining, not the arithmetic, so results can differ only through a bug the byte gate would show. The condition that makes it safe is already in G-off: on the new build, every control and the `off` values of `rw` / `rre` are byte-equal to the stored cells in 16 of 16 windows; if any differs, stop and explain before reading. Write the call into §14 with the date when the Chronicle prereg is entered (it now says «to be written»).

Notes that do not block:
- N3 (pseudo-level = running 60-min high, fall ≤ H × 0.99, return ≥ H × 0.997 within W): a sound shape twin. Print the share of N3 draws that fall within ± 60 min of a real setup of the same coin; if it is large, the twin partly copies the object.
- The touch-anchored delay A5t / A6t and B3–B5 are outsiders run after the nearest cells; they are counted when opened, never dropped.

Two axes: no result yet; the protocol claims only «expected unclear for single cells», a true− forecast of the bar, now narrowed by pairing.

Development (v2): the order in §10 is right: first A1 / A8 on L2 (rt off or rf 0.5 with the 6 % stop, tail capped), then the `rw` build and A5 / A6 (his object literally), then the `rre` build and the paired «stay in versus exit and re-sell» on the same 228 events, then adds on top of rt off where the K pool grows up to about 4×. Outsiders alive: H-376 literal (B3–B5), D 0.3 / 2 %, the taker band-entry line, the Bx cutoffs for his «длинные ретесты», the long side on failed retests, A7 tighter rt; stage 2 (H-377 second add, H-378 sizing, H-392 loop) gets its own prereg on the stage-1 counts.
