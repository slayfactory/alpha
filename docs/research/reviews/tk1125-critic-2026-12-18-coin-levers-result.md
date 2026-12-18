# TK-1125 critic — coin levers, result reading on the base month (14.10 – 13.11.2026), 18.12.2026

Object: `kb/task/TK-1125/coin-levers/README.md` at branch `t3/tk1125-coin-stop-shortlist-levers-2` @ bc544a358 (unchanged since b5c41fc4b, the commit L-1014 cites), with `kb/task/TK-1125/data/wick-only/coin-levers/block-null/labels.csv`, `block-null/<cell>/block-null{,-parts}.csv`, `logs/precount.jsonl`, `logs/controls.jsonl`. Protocol: PS-1420 = `kb/task/TK-1125/coin-levers-prereg.md` @ 195c86ec6 (that commit is on the two coin-levers branches, **not on master**). Result entry L-1014 (verdict empty). Read-only, nothing rerun; every number is read from those files or is simple arithmetic on them (измерено unless marked).

Owner words: «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард».

**Verdict: FIX (text and two printed columns, no rerun of the walks).** The 12 labels follow the pre-registered rule exactly; the family sum 0.271 is arithmetically right and follows G7. What must change before the coordinator reads it: the scope caveats (F1), the Q2 sentence (F2), the pre-registered prints that are missing (F3), and three wording points (F4 – F6). No label changes under any finding.

Scope vs owner words: stop trading (L/D), stop list (B), shortlist (Q; V1 not run) in scope; «зависимость объёма от натра» mis-mapped to V1/Q in caveat 4; «цель по достижению прибыли рискревард» missing (F1).

Speed first: walk 128 cell-walks 104.3 s (1.23/s vs base 1.18/s), block null 96 000 part-draws 46.8 s; no speed issue, no run needed.

False positive: Q2 «8 fall, 0 rise, sign p 0.0078» read as a direction — sign null biased by removal, 6–8 coins fully removed per part, block null unmatched 8 of 8; D4 A 5 vs null A≥5 in 17.1 %; B1 cut equals its null p50 in the +0 parts.

False negative: fixed fills understate lever money (B1 one part from A 5, D2 77.4–103.8 %); worst-coin metric sees PTBUSDT in 4 of 8 parts; no label can rise past «one coin» (carriers 1–2).

## Scope vs owner words

| owner word | where | status |
|---|---|---|
| «стоп торговлю» | L1 – L4, D1 – D4 | in scope, run |
| «стоп лист» | B1 – B2 | in scope, run |
| «шортлист» | Q1 – Q2 (24-h quote volume floor), V1 (NATR floor) | Q run; Q1 is a no-op (0 fills refused = S); V1 not run (no month B fills) |
| «снижение объёма», «смена весов в сетках трейлов» | size-levers card | out of this family — README caveat 5 says so, correct |
| «зависимость объёма от натра» | size-levers card (position size from NATR, PS-1420 § Scope) | **README caveat 4 maps it to V1 and to the volume floors Q1 / Q2 — wrong** (F1) |
| «цель по достижению прибыли рискревард» | neither draft; E2 ran it on the E1 base, not on S | **not mentioned in the README at all** (F1) |

## Speed first

Walk 128 cell-walks in 104.3 s (1.23 / s against the 1.18 / s base), block null 96 000 part-draws in 46.8 s (2 050 / s against 881 / s on synthetic blocks); shared srv, a correctness run. No speed issue; this reading needed no run.

## 1. The labels against the pre-registered rule (§ 5) — all 12 hold

Order: carried and selective → cuts, within luck → one coin → cuts by cost → worse → does not reach → not shown.

| cell | counts (labels.csv) | first rule that applies | README label |
|---|---|---|---|
| D4 | A 5, carriers 1 (PTBUSDT), A' 4, top coin QUSDT 58.6 % | one coin (three of its conditions hold: < 3 carriers, A' < 5, top coin > 50 %) | one coin ✓ |
| L2 | below 7, A 0 | cuts by cost | ✓ |
| D2 | below 7, A 3 | cuts by cost | ✓ |
| B1 | below 6, A 4 | cuts by cost | ✓ |
| D1 | below 3, above 5 | worse | ✓ |
| Q1 | no-reach 8 (0 fills refused) | does not reach | ✓ |
| L1 3/4, L3 2/3, L4 3/2, D3 4/4, B2 4/0, Q2 4/0 (below / above) | none of the above | not shown | ✓ |

Checked by hand on the parts file: D4's 5 passing parts are r0 +250, W10s10 +250, r0 +500, r0 +750, W10s10 +750; money ex-UAI 92.7 / 97.1 / 97.9 / 95.5 / 104.4 % of S (all ≥ 90; `A_all` 5). Two of the five are QUSDT parts (+250), three are PTBUSDT parts; r0 +0 rises 13.13 → 13.74, W10s10 +500 rises 15.56 → 15.65.

B1 sits one part from A = 5: on ex-UAI money 5 of its 6 below-parts pass (r0 +500 fails at 88.5 %); A = 4 means the all-coins money rule removes one more part (which one: not counted, per-part all-coins money is not in the committed files). Even at A = 5 its carriers are 2 (LYNUSDT + PTBUSDT), so the best it could get is «one coin» — the label cannot reach the first two rows.

## 2. Family sum 0.271 — right, and right per G7

- Read cells: L2 0.002 + D2 0.119 + D4 0.005 (lower bound, 2 unmatched) + B1 0.045 = 0.171; Q2 «not read» (8 unmatched) charged 0.05 → 0.221; V1 charged 0.05 → **0.271**. The arithmetic holds.
- G7 covers Q2 exactly (≥ 4 unmatched → «not read», 0.05) and D4 exactly (1 – 3 unmatched → own `q_c`, marked lower bound). The lower-bound direction is right: a null that refuses fewer fills than the cell leaves the worst coin nearer S, so its pass rate is too small.
- V1's 0.05 is **not** a G7 case (G7 is about size-unmatched cells; PS-1420 only says «the count of looks stays 13»). Charging it 0.05 is the executor's choice; it is the conservative one and acceptable, but the README must call the sum provisional: V1's real `q_c` replaces the 0.05 when it runs.
- What the sum decides: it guards only the first two labels; no cell reaches their counts (A ≥ 5 with ≥ 3 carriers and A' ≥ 5), so the sum changes no label. 0.20 is already exceeded by the read cells plus Q2's G7 charge (0.221) without V1; it is under 0.20 without both charges (0.171). D2's 0.119 alone is 60 % of the bar: a cell that itself has A = 3 carries most of the family's luck — a property of the 8 near-identical parts, not of D2.

## 3. Q2 — what «8 fall, 0 rise, sign p 0.0078» may and may not claim

May claim (counts): a 10 M$ floor refuses 676 of 11 805 fills (5.7 %), and over the 8 parts 8 coins' mean MTM drawdown falls ≥ 1 pp and none rises ≥ 1 pp, at money 93.4 – 99.3 % of S. The worst-coin figure falls only in the 4 PTBUSDT parts (A 4, PTB-out A' 0): the floor never reaches LYNUSDT / QUSDT, which set the other 4 parts.

May not claim: that the floor is **selective** (low-volume coin-hours worse than other coin-hours). Three reasons:

1. **The sign test's null is wrong for a refusal lever.** «Fall and rise equally likely» does not hold when fills are only removed: a coin that loses fills has less exposure, and a coin that loses **all** its fills goes to drawdown 0 — a mechanical fall equal to its whole drawdown. `precount.jsonl`: 6 – 8 coins lose all their fills in each part. Seven of the eight falling coins (4, CROSS, HANA, TAG, THE, TOWNS, XPIN) are small names; whether they are the fully-removed coins is **не посчитано: per coin, the share of its S fills Q2 refuses, beside its fall** (one pass over the `gate.f64` of the 8 parts). If ≥ 6 of the 8 are fully removed, the 8 / 0 is bookkeeping, not a direction.
2. **The block null cannot be read:** size-unmatched in 8 of 8 parts (null p50 12 – 18 refused fills a part against the cell's 72 – 95; sum 116 vs 676), its worst-coin p5 = p50 = S in every part, `null_q_a5` 0.000. The null is too small to say anything; its 0.000 is not evidence for Q2.
3. «1 of 12 looks, 12 x 0.0078 = 0.094» treats a non-pre-registered statistic (F3 is a printed column, not a label condition) as a family test. It may be printed; it may not be called «the only coin-level direction» without (1).

Right test (development path, not a verdict): per coin, Q2's fall against refusing the **same number of that coin's own fills** at random (the size-matched null the README already names as «to try next»), with fully-removed coins reported separately.

## 4. Push the way the result is not leaning — could a cell be under-shown?

- **By the null: no.** The null enters only the first two labels, and no cell reaches their non-null counts (carriers / A'). Size-unmatched nulls (D4, Q2) err the other way (they over-show the cell).
- **By fixed fills (PS-1420 § 7.1): yes, on money.** A refused fill does not free a slot for another fill, so if the exposure cap binds, the lever cells' money is understated. This touches the «cuts by cost» cells: B1 (one part from A = 5), D2 (77.4 – 103.8 %). It cannot lift any of them past «one coin» (carriers 1 – 2), so no label moves to the top two rows. The exact test is the entry engine with the gate inside.
- **By the worst-single-coin metric: yes, structurally.** S's worst coin switches with a 250 ms phase (LYNUSDT r0 +0, QUSDT in 3 parts, PTBUSDT in 4), so A and the carrier rule mostly count PTBUSDT's episode: a lever that cuts QUSDT / LYNUSDT can pass at most 4 parts. F3 is the guard and it shows few coins moving (n_fall 0 – 3 for every pause / bar cell): no hidden broad cut there.
- **The bar null is strong, the cut is luck-sized.** B1's re-placed bars (remaining-month length) cover most of a coin's active time: in r0 +0 the null p50 11.26 is below the cell's 11.93; in W10s10 +0 null p5 = p50 = cell = 11.26. B1's «cut the drawdown in 6 of 8» is what a random bar of the same shape gives; the README should say so next to recommending B1 for R7.
- **D4's A = 5 is within its own null:** random blocks of its shape reach A ≥ 5 in 17.1 % of draws (`null_q_a5`, a lower bound with 2 unmatched parts — the two unmatched parts are exactly its two QUSDT passing parts). The README says this; good.

## Findings

1. **F1 (scope, text).** README caveat 4 says «зависимость объёма от натра» is untested because V1 is not run, and that «only the volume floors (Q1/Q2) are» tested. V1 is a NATR floor on fills (a shortlist rule), Q1 / Q2 floor the coin's 24-h traded volume; «объём» in the owner's list is the position size, which PS-1420 § Scope assigns to the size-levers card. Fix: «зависимость объёма от натра» → size card; V1 → «шортлист by NATR, not run». Caveat 5 must add «цель по достижению прибыли рискревард»: in neither card, run only as E2 on the E1 base (not on S); placement is the coordinator's.
2. **F2 (Q2 claim, text + one count).** Replace «the only coin-level direction» by § 3 above: 8 / 0 is a count under a mechanically biased sign null, with 6 – 8 coins fully removed per part; print per coin the refused share of its S fills beside its fall (from `gate.f64`, no money read twice), and the 8 / 0 split with fully-removed coins out.
3. **F3 (pre-registered prints missing).** PS-1420 § 1 / § 4 / § 5 / § 8 name: every count also against `ctrl-live`; the money-matched `alpha-wicknull` thinning column (1 000 draws); the largest realised drawdown; the ten worst episodes; the part that goes the other way and the coin that carries it; `tables.csv`. None is in the README or the committed files (grep for `ctrl-live` / `wicknull` on the result dirs: 0 hits outside the timing / test logs). None changes a label; print them or write «not printed» with the reason in the README. Output paths also differ from § 8 (README under `kb/task/TK-1125/coin-levers/`, raw under `/data/tk1125/wickwalk/coin/`): state it once.
4. **F4 (family sum wording).** Call 0.271 provisional (V1's 0.05 is a placeholder, not a G7 charge) and add that the sum guards only the first two labels, which no cell reaches; it changes no label.
5. **F5 (D4 and B1 sentences).** D4: add «top coin QUSDT 58.6 % of the refusals» (a third «one coin» condition) — the refusals sit on QUSDT while the cut is carried by PTBUSDT. B1: add that its null p50 reaches the cell's drawdown in the two +0 parts (the cut is luck-sized), and that its A = 4 hinges on the all-coins money in one part.
6. **F6 (F8 wording).** «the cuts that exist are not a late-fire artefact» → «can be causal»: firing before the trough is necessary, not sufficient (D4 r0 +0: 1 firing before the trough, the drawdown rose 13.13 → 13.74).
7. **F7 (bookkeeping, no fix to the reading).** PS-1420's file (195c86ec6) is not on master; it lands with the coin-levers branch. `chron.py check` fails on the PC (STATE.md): run on srv before LAND.

## Seven moves (CRITICAL-THINKING § 2), in short

- Speaker off: the labels are re-derived from `labels.csv` and the parts files, not from the README sentences — they hold.
- The question the number answers: `q_c` is a null pass rate, not the cell's p-value (README caveat 2 says so); the sign p answers «symmetric fall / rise», not «selective floor».
- Object vs data: the thesis object is the worst single coin; 8 parts ≈ 2 bases, and the worst coin switches with 250 ms phase — the data see PTBUSDT's episode 4 times, QUSDT's 3, LYNUSDT's once.
- Whose words inside the measure: R = 1 % of capital and the grid (N, k, H, x, floors) are ours, fixed before the run; «объём» in the owner's list is position size (F1).
- What the bar could see: the block null sees refused coin-time, not money (§ 4 of PS-1420), and cannot see Q2 at all (F2).
- Open the sum: 0.271 = 0.002 + 0.119 + 0.005 + 0.045 + 0.05 (Q2) + 0.05 (V1); D2 is 44 % of it.
- Push the other way: § 4 — fixed fills can under-show money of the «cuts by cost» cells; no label can rise past «one coin».

## Direction (no closure)

Best working variant: D4 (A 5, money 92.7 – 104.4 % in its passing parts) and B1 as pre-registered cells on R7's second month — with the caveat that changes the decision: both cuts sit on PTBUSDT's episode and are inside their own null (D4 17.1 % of random blocks reach A ≥ 5; B1's null equals its cut in the +0 parts). What works: a long pause after a day's loss releases the part's worst coin (PTBUSDT 3 parts, QUSDT 2) before its trough: it fires before the trough in all 5 passing parts. Next: Q2 with the size-matched per-coin null and the fully-removed coins split out (F2); the 12 cells on month B; V1 once month B's fills exist.
