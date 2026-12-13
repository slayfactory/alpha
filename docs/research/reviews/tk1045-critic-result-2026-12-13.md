# TK-1045 — critic of the result (after the run), 13.12.2026

Object: card `kb/task/TK-1045.md`, tables `kb/task/TK-1045/result/`, reader `tools/p42/tk1045/read45.py`, Chronicle PS-1385 (prereg, registered 13.12 15:17, before the first engine file 15:33) and L-954, at SHA 607ce56f7 (branch `worktree-agent-a7bdbb22b5861a124`). Protocol critic record: `docs/research/reviews/tk1045-critic-2026-12-13.md` (v1 + v2).

**Verdict: FIX (4 text items, no rerun).** The run follows PS-1385; the gates hold; the H-418 and stage-M labels are applied as written. One label (F1n) was read on a basis chosen after the first table and must be returned to the registered basis. The F3n reading in the card under-states it in one place and over-states it in another (§4).

## 1. Owner's words and the object (my reading)

- «остальное в целом делай прикольное» (В-301) — approval of the list items H-407 (BTC turn after liquidations) and H-383 (hold the last part on the 1-h SMA20). His H-407 object is a BTC buy-back after a liquidation flush: counted directly, 10 fires in 16 months, no cell, no verdict — correct, and H-418 (ours, price-only bounce) is kept apart in the card, L-954 and the hypothesis rows. Relay line for the owner stays: «his cascade object is blind on our trades, n = 10; what ran is ours (H-418)».
- «меня слабо интересуют метрики авг меня интересуют устойчивость стратегии и помесячные метрики» (В-299) — the card leads with перехай, monthly tables and the robustness block. Met.
- Ours inside the measure (unchanged from v2, all disclosed): R = 2,5 %, +6R = 15 % of the fill, far share `fp 50`, 24 h cap, far stop 6 %, no return exit (`fzf -1`), BTC minute grid, market exit at the first exit-side print + 4 ms. None of these is his; the decisive ones for the result are the far-part structure and the cap (§4, §5).

## 2. Run per PS-1385

Checked line by line against §5, §6, §10, §11 of the registered text: cells (19 H-418 + 14 F + 18 stage-M readings = 51 trials), nulls (N2 exact pairs 400 × B1–B4, N1 400 × B1 / B2 and 100 × B3 / B4, N3t 400 engine draws for F1n and model draws in stage M, N3 info), one interval level 90 %, the robustness block, equal-risk line, Holm / DSR as info. Gates G0-a..d logged. Deviations 2–9 of the card: accepted (N1 sign: the text gives no sign, backward is the only one that does not cross 14.11; twin pairing B1 ↔ T1, B2 ↔ T2 is the pre-written line §5.1; surface cells without nulls follow §5.3; the G0-b checker fix aligns the checker with the engine's own fill rule, producers unchanged; stage M memory rewrite keeps the definitions). `chron.py check` 28 vs 22: others' entries — the coordinator confirms before the merge, not a TK-1045 item.

## 3. The label-1 fork (deviation 1)

What the registered text says:
- §11 line 240: «**affected Δ** (setups whose outcome differs, incl. knock-on of freed / taken slots)» against the base — for F1n that is 247 · 368 (the reader's own `paired.aff`).
- §11 label 1, line 242, written before the run: «B1 / B2 **and the `fzf -1` cells are above 20 pooled**; their per-year rate is printed after the run and the same rule applies» — the basis there is the touch count (105 at +6R, 93 reached in the engine's life, `h383/diag.log`).

On either registered basis F1n is not label 1 (rates 593 / 425 by affected; ≫ 20 by touches). The third basis — «rule-affected vs the H0 control» (11 · 16, rate 26,4 / 18,5) — appears nowhere in PS-1385 and was chosen after the first table; it is the only basis on which F1n becomes «мало сделок», and it moves F1n off a label that says «a plainer arm does as well». That is a fork in the direction of the softer label. **Label of record for F1n: «not better than H0 / H2 (seen only)»** (net > 0 in both years, +3,19 / +2,69; the H2 twin F2n +4,35 is not beaten). The rule-affected count stays as an information line — it is a real finding (§4.2), not a label.

The card title's «(F1n +2.84 pp pooled, unclear)» is a third wording: F1n is «unclear» on no basis.

## 4. Attacks asked

### 4.1 DD 43,5 % on F1n — units and reality

`robust36.py:56-75`: DD = peak − trough of the cumulative daily P&L by exit day, in pp of the $500 deposit, not compounded, peak from 0 — the same units as the base's 8,0 %. So 43,5 % = $217 on $500, real in those units. Mechanism check: the far part is 25 % of the deposit (take +15 % → +3,7 % a win, `f3n vessel avg 3.77 / 3.71`; far stop 6 % + lot stop → −2,1 % a stop, `avg −2.10 / −2.17`), consistent with lot-0 = half the deposit. 2025-11 alone: 21 stops of 28 trades, month −34,6; max stops in a row 9 against the base's 2. Not a unit error and not an artefact: a squeeze month against a held short.

### 4.2 F1n — what its +2,84 is made of

F1n − F0n (the SMA rule against no rule, same structure) by month: +19,5 pp over 16 months; **2025-10 alone +22,6, the other 15 months −3,1**. The SMA rule's whole edge over holding to the cap is one month; the rest of F1n's money is the structure (F0n +1,62, DD 63,1 %, перехай 339). Without the top 5 trades F1n is −0,00 pp a month, without top 10 −3,55, without the top 5 coins −0,57; each cell without its own two best months: F1n −1,06 against the base's +2,26. This agrees with stage M (H1 − H2 < 0 in 6 / 6 pooled). Cell: **false plus if read as money** — the +2,84 is a structure with a fat left tail plus one month.

### 4.3 F3n +4,67 «unclear» — lead or artefact

Opened by month, day, coin, trade (measured, `read_h383.json`, `xe_h383.csv`, `robust_h383.md`):
- Not one day, not one coin: 134 producer take rows on 94 coins, at most 4 a day (2026-04-19), 3–16 a month in every month; top 2025-10 days are 10-01, 10-14, 10-28 (3 each), not the 10.10 crash alone. Top coin FHEUSDT 5.
- Δ by quarter +6,2 / +17,6 / +16,6 / −6,4 / +26,3 / +14,4 (5 of 6 > 0); both years +4,78 / +4,63; months beating the base 9 of 16.
- The card's «other 14 months +0,62» removes F3n's two best Δ months but keeps the base's best months on the other side. Like for like (each cell without its own best months): F3n +3,85 pp a month without its 2 best, +3,04 without 3, against the base's +2,26 / +1,88; without the top 10 trades F3n +2,87 against the base's own +1,66; without the top 5 coins +3,53 against +2,19. **On every like-for-like cut F3n stays above the base.** The card's sentence «money is two crash months» is too strong for F3n (it is exact for F1n / F0n).
- What does limit it: monthly std 13,7 against 3,5; DD 27,9 % against 8,0; worst month −14,7 (2026-06, 19 stops); Sharpe 1,98 against 3,12; at the base's DD (equal-risk line, whole cell scaled) +3,0 / +1,3 against +3,05 / +3,20. It is a high-variance stream (151 takes × +3,7 % against 200 stops × −2,1 %: wins / stops in pp 1,26 (2025) and 1,35 (2026) — a 20 % shift in either side flips a year), not more money per unit of risk at full size.
- Where F3n's Δ comes from: the structure (no return exit, far part held) makes 2025-10 / 2026-01; the take at +6R against no rule (F3n − F0n, +48,8 pp) is largest in 2025-11 (+35,6: the take banks before the squeeze) and 2026-04 (+16,3). Each part leans on one or two months; the sum is spread.
- Not found after the look: F3n (H3, take at the touch) was a pre-registered control in the `fzf -1` row of PS-1385 §5.2. Its label «unclear (sees ≥ 9,93)» is the ladder applied as written (no null for a control, interval [−1,86; +9,80] contains 0).
- Sleeve arithmetic (model, monthly sums, seen 16 months; a linear blend base + w × Δ, which the engine's `fp` share only approximates): Δ is negatively correlated with the base month (ρ −0,27); w 0,1 → +3,63 pp a month, Sharpe 3,67, worst month −2,2, 14 months ≥ 0; w 0,2 → +4,09, Sharpe 3,65, worst −3,0; w 1 → the cell itself (Sharpe 1,98). F2n gives nearly the same (w 0,1: +3,60, Sharpe 3,61). The lead is a **small** far part, not the 25 %-of-deposit one that ran.
- Stage M note: the take at the touch (H3) is not ≈ −fee in the model (−0,55 … −1,78 pp a month, ≈ 20–45 bps a touch): the first exit-side print after a 15 % dump is well above the touch print. The engine F3n pays the same spread (exit-side fill). A resting take at +kR (the engine's own far take `fz`, maker) would not cross it — untested, and a part of F3n's cost.

Cell for F3n: **candidate true plus of the structure «far part held + take at +6R», seen only**, at a size where it is a high-variance sleeve; true minus as «more money per unit of risk at 25 % of the deposit». Read as a direction, the best working variant of this card.

### 4.4 H-418 — loss mechanism (B1)

Vessel lines (`h418_vessel.md`): the cover exits are market exits on a losing trade (46 of 52 and 53 of 63 `tx` negative; −0,39 % of the deposit each in 2025, against a stop's −1,48 %): it is a BTC-timed tighter stop. Stops 20 → 7 and 22 → 13 save +3,90 / +1,28 pp a month; small minuses 99 → 134 and 140 → 170 with the average doubled (−0,127 → −0,263) cost −4,54 / −1,67; long wins 62 → 49 and 70 → 53 cost −2,02 / −1,58. 2025: B1 −2,20 sits on the N2 median −1,95 and inside N1 [−3,37; −1,44] — the cost of any early exit at a random second of the same setups. 2026: B1 −1,45 below N2 p5 −1,10 and below N1 p5 −0,97; B2 2025 −2,33 below N2 p5 −2,18. The whole 16-cell surface is ≤ +0,02, a plateau of one sign. Labels («no money at this definition» B1 / B2, «мало сделок» B3 / B4 by the registered rate rule) are applied as written.

Push the other way: in 2026 the BTC-timed cover is worse than the same cover at a BTC moment from another day. A BTC minute closing up drags the alt up in the same minute, so the market cover buys at the alt's local high — the cost is the exit price, not proof that BTC tells the trade's future. Not counted: alt price 60–300 s after the fire against the cover's fill (cheap, on the stored fires). If the alt reverts down after the co-bounce, the lever's inverse (hold / do not cover through a BTC co-bounce) and a resting cover (stop to entry, or a limit below) are where it lives.

Cell: **true minus candidate for «market cover at a BTC minute bounce on our base», seen only**; false-minus risk in the exit form (market, minute grid), not in the trigger family.

### 4.5 Stage M (the rule itself)

All six readings «no money at this definition» by the second clause (H1 inside the N3t p5–p95 band in both years) — checked by hand on the printed bands. H1 − H2 < 0 in 2026 in every reading (S 6: interval below 0 in 2026), > 0 in 2025 at S 6 (+1,72, +3,43; wide). Mechanism: after a 15 % dump the post-touch drift was up (mean reversion) in 2026 and flat-to-down in 2025; the SMA hold is the longest hold, so it loses most where the drift reverts and ties the take where it trends (2025 S 6: H1 −0,84, H3 −1,04, H0 +0,09). The N3t band is 9–11 pp wide in 2025: «inside the band» there is weak. Cell: **true minus candidate at this definition (24 / 72 h, R 2,5 %, the touched subset), regime-split**; the false-minus risk is a regime where the hold is right (a market-wide cascade).

## 5. Two axes, summary

| reading | label (ladder) | cell | the attack on the cell |
|---|---|---|---|
| H-407 his cascade | blind, n = 10 | neither | someone writes «не работает» from H-418 — forbidden by the card |
| H-418 B1 / B2 | no money at this definition | true− candidate | exit form (market at a co-bounce high), minute grid |
| H-418 B3 / B4, D ≥ 60 | мало сделок | blind | — |
| T1 / T2 | unclear (sees ≥ 1,24 / 1,32) | open | own-price stop tighten, its own lever |
| stage M H1 − H2 | no money at this definition | true− candidate, regime-split | 2025 S 6 positive; wide N3t band |
| F1n | **not better than H0 / H2** (record) | false+ if read as money | one month carries the rule; top-5 out = 0 |
| F2n / F3n | unclear (sees ≥ 9,8 / 9,9) | candidate true+ of the structure + exit, seen only | high variance, Sharpe below base at full size; small sleeve is the open test |

## 6. FIX list (`file:line → change`)

1. `kb/task/TK-1045.md:44` and `:101` (item 2), `kb/task/TK-1045/result/report/h383_main.md` row f1n, `kb/task/TK-1045/result/cells_summary.md:13`, L-954 (amendment) → F1n label of record «not better than H0 / H2 (seen only)» (registered basis, PS-1385 §11 lines 240 / 242); «rule-affected 11 · 16 (rate 26,4 / 18,5)» stays as an info line, marked «basis chosen after the first table, not a label». `tools/p42/tk1045/read45.py:173-182`, `:243-245` → label 1 of `fzf -1` cells on the registered basis; the rule-affected count printed beside.
2. `kb/task/TK-1045.md:5` (title) → «… H-383 rule not separable from the structure (F1n +2.84 pp pooled, not better than H0 / H2; F3n +4.67, unclear) …» — drop «unclear» for F1n.
3. `kb/task/TK-1045.md` Robustness block, line «Concentration of the F-cells» and Result item 3 → keep the F1n / F0n sentence; for F2n / F3n add the like-for-like cuts: without each cell's own 2 best months F3n +3,85 / F2n +3,71 against the base's +2,26; without top 10 trades +2,87 against +1,66; and «F1n − F0n = +19,5 pp, 2025-10 alone +22,6». «Money is two crash months» → exact for F0n / F1n, not for F2n / F3n.
4. `kb/task/TK-1045.md` Next (H-383) → put first: the far part as a small sleeve (far share giving 5–10 % of the deposit) with the take at +kR (F3n) / the trail (F2n), and the take as the engine's own resting far take `fz` (maker) instead of the `xx` market exit; label the sleeve figures above «модель».

None of the four changes a measured number; FIX 1 changes one label.

## 7. Development

- **What works and why.** The far part held without the return exit, with an exit that banks (take at +6R, F3n; trail 3,75 %, F2n), makes money on both years and on every like-for-like cut (§4.3): the breakouts that turn into multi-hour dumps exist on 94 coins across all quarters, the base closes them in seconds. The cost is variance (DD 28–29 %, worst months −15 … −18, Sharpe < base). The H-418 stops line is real (+3,90 / +1,28 pp, 42 → 20 stops) and is bought back by market exits at a loss.
- **H-383 / the far part, next variants:** (a) far share sized so the far part is 5–10 % of the deposit (`fp` 10–20 %) — model says Sharpe up from 3,12 to ≈ 3,6 at +0,5–0,9 pp a month; engine test, own prereg; (b) the take as a resting maker order (`fz` = +kR) instead of the `xx` market exit — removes ≈ 20–45 bps a take; (c) the take step titration k 4 / 5 / 8 (7,5 … 20 %) for a plateau — F3n is one point; (d) far stop 3–4 % (the squeeze months 2025-11, 2026-06 are the stops line); (e) partial take at the touch + trail on the rest; (f) `fzf 2000` between the two structures; (g) the SMA20 hold only inside a market-wide cascade (many coins dumping at once — the regime where 2025 H1 ≈ H3 ≥ H2), which is also where his H-407 object lives.
- **H-418 (ours), next variants:** count first (cheap, stored fires): the alt's price 60 / 300 s after each B1 fire against the cover's fill — if it reverts down, the 2026 «worse than random» is the exit price, and the lever is (a) a stop tighten to entry at the bounce instead of a market cover, or (b) the inverse: hold through a BTC co-bounce (no rt exit in that minute); also D 15 / 45 × X 15 / 25 and a 10-s BTC grid.
- **H-407 (his):** on the held far part (F2n / F3n structure, hours of life) the cascade meets the trade far more often than on the 615 base trades — count the fires there before any cell; the 2025-11 vendor hours.
- **Outsiders kept alive:** T1 / T2 as their own stop-tightening lever (cover 37–38 of 42 stops, lose less than B1 / B2, «unclear»); F3s / F2s (`fzf 0`, far stop 6 %: +0,85 / +0,70, DD 7,1 %, 13 months ≥ 0 — blind by n, the low-variance end of the same idea); B3 / B4; F1kn; the stage-M S 6 2025 readings (+1,72 / +3,43). No reading here closes any of them.
