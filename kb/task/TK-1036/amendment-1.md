# TK-1036 Amendment 1 to PS-1378 — result-critic items (null clause for global exit levers, headline, equal-risk side line, wording) + two pre-stated param cells A10 / A11 (written 13.12.2026 BEFORE they run)

Amendment, not an edit: PS-1378 is immutable and stays as it is. Everything not named here stands. Reading frame unchanged: В-282 (a direction, no cell crowned, only the measurement rigid). Source: the result critic of stage 1, `docs/research/reviews/tk1036-critic-result-2026-12-13.md` (FIX, 7 items, record SHA b9230375e); the coordinator's order of 13.12.2026: apply all seven and run the cheap param cells rf 0.3 / 0.4 on L1 as a pre-stated amendment.

## B1 — the null clause for a GLOBAL exit lever (replaces the p95 / p50 clauses of §11 rules 1, 2, 4 for such levers only)

Finding (critic, `tools/p42/tk1024/null.py:50`): the affected-setups null draws a same-count random set from base ∪ cell and sums Σ(cell − base); setups a lever does not touch carry Δ = 0. For a lever that touches 64–100 % of the setups the null p50 is already 60–80 % of Δ, and where affected = all it equals Δ (P = 1.00). «> null p95» then tests the SHARE of setups touched, not the lever.
Rule from now on (it concerns the stage-1 cells and every later cell): a lever is **global** when the affected share (affected setups / setups of the line) is ≥ 0.60 in both years (stage 1: A8, A9, A3, A4, A1 on both lines: 0.64–1.00). For a global lever the null p50 / p95 stay PRINTED (side column), but they decide no label. The labels of §11 rule 1 / 2 are then read on the other clauses: paired per-year 90 % 7-day-block interval above 0 in each year, pooled interval above 0, Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups, holds without the best month and best coin, перехай ≤ base × 1.25, max stops in a row ≤ base + 1. A cell that passes all of them is printed «paired clauses pass (null degenerate for a global lever, share x / y)», never «works at this definition» (the unseen window is the next step either way); a cell with a candidate label by the letter keeps it with the flag «null degenerate». **Rule 4 («plus, not distinguishable from volatility») applies only where the dumb rule is NOT beaten**: for L2 cells the dumb rule is the L2 control (the wide stop alone), and A8 / A9 / A3 / A4 on L2 beat it with the interval above 0 in each year, so rule 4 does not apply there: they print «not labelled: null degenerate for a global lever (affected share a–b), paired interval > 0 in both years: yes / no». The stage-1 table `tables-engine.md` is regenerated with this rule; the first printed labels are kept in git history (SHA 0ae02dda0).

## B2 — the headline and the two levers

The clean retest lever is read on the line of the base stop L1 (`x_e25_cn`, stop 2.5 %, same position): A8 vs the base +2.98 pp a month pooled [+1.46, +4.87] (2025 +3.56 [+1.13, +6.66], 2026 +2.72 [+0.76, +5.00]). L2 (stop 6 %) is two levers: the wide stop alone (L2 control − base) +2.09 pooled, plus the return lever on top (A8 L2 − L2 control) +2.86; A8 L2 − base ≈ +4.95. The L2 sum (+8.10 pp a month) is never quoted as a retest result. A1 on L2 is an outsider framed by risk (stops × 4–5, DD ≈ 15 %).

## B3 — equal-risk side line

For A8 L1, A8 L2, A3 L2, A1 L2 and the L2 control against the base, per year: the cell's line scaled to the base's risk with `affected.equal_risk` (max DD = base; daily SD = base). Side table `kb/task/TK-1036/data/equal-risk.md`; it decides no label.

## B4 — wording and extra tables

(a) The rt fill of the engine is optimistic (TK-989 L-910) — its effect on the Δ of the loosened cells is **«direction not established»**: A8 replaces about 160 rt exits by trail exits (293 trail exits against 132), both stop-type fills at the trigger print; the line «E + Δ» is not computed. (b) The vessel trade of A8 is stated in his words: long wins up (+8.9 / +8.3 pp a month), small minuses worse (−3.9 / −3.7), stops unchanged. (c) Monthly table with win rate, Sharpe and the four vessel lines by month for A8 L1, A8 L2, A1 L2; the monthly Δ A8 L1 − base with the top-3-month share. (d) Written BEFORE any unseen read: the Δ of A8 L1 in 2026-09 / 10 / 11 is −1.7 / −1.5 / +0.5 pp (the gain thins at the end of the seen data), and the base lost −5.36 % in the unseen window; a weak unseen read is expected from this trend, not only from chance.

## B5 — two pre-stated param cells (frozen binary `alpha-tk999.65dcbf12`, L1, 16 windows; counter 47 → 49 trials)

| cell | keys on L1 `x_e25_cn` | what it asks |
|---|---|---|
| A10 | `rf=0.3 rk=0` | the knee of the titration between A2 (`rf 0.2 rk 0`, +0.55 pooled) and A8 (`rf 0.5 rk 0`, +2.98) |
| A11 | `rf=0.4 rk=0` | the same, the second point |

Prediction (before the run): the titration is monotone in both years, A2 ≤ A10 ≤ A11 ≤ A8 ≈ A9; a non-monotone point is a finding about the noise of the curve, not a cell to crown. Read: paired against the base per year (Δ, 90 % interval, own bar X), the four vessel lines with n, перехай, DD, WR, Sharpe, max stops / minuses in a row, the pair reads A10 − A2, A11 − A10, A8 − A11; labels by §11 as amended in B1 (these cells are global levers). No «best rf» is picked from this: the unseen window uses the preregistered `rf 0.5` (A8) and whatever the coordinator names. Gates: G-off on the controls (`x_e25_cn` vs `/data/tk1024/run`) 16 of 16, and A2 / A8 re-run beside them must be byte-equal to the stage-1 cells (the engine is run with more threads than in stage 1: the byte gate decides whether the thread count matters). Cost: 5 cells × 16 windows, a few minutes.
