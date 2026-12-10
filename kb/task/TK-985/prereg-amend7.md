# TK-985 amendment 7 (PS-1343) — inverse calculator, feasibility map, business-plan sheet — written 10.12.2026 BEFORE any inverse / feasibility number is computed

Owner 10.12 (verbatim, relayed by the coordinator): «исследование делается вот это в том числе для того чтобы можно было например накрутить риск ревард 3, и посмотреть что для этого нужно в какой комбинаторике. или рр 5. или рр 2. в общем чтобы любая бенча которую ты показываешь или которая существует была не просто цифрой а элементом бизнес плана».

Pure arithmetic on stored rows (no engine), except (b), which also places the Part 3 / arm-2 cells once the batch has run. Basis as PS-1332 §0 / amendment 6: lines K0N + e (`x_e25_cn`) and K5N + e (`k5n_e25`), periods «2025» = Aug–Dec 2025 and «2026» = Jan–Nov 2026, one position = the whole deposit, L1, first-come, fees Bybit VIP 3 inside, **month % = simple** (Σ of trade % ÷ months, the exact identity of section 1). Definitions (unchanged): R:R = avg win ÷ avg loss (all losses, small + stops); break-even WR = avg loss ÷ (avg win + avg loss); month % = N · L · [WR · (R + 1) − 1] with N trades a month, L avg loss.

## (a) Inverse calculator — `tools/p42/tk985/inverse.py` → `kb/task/TK-985/data/inverse.md`

**Targets** (each alone; the vessels not on the route stay at today's period values):

| target | definition |
|---|---|
| R:R | 2 / 3 / 5 |
| month % | 3 / 4 / 5 / 7 |
| every month ≥ 0 | model P(month < 0) ≤ 4 % (as the Part 1 price list) |
| days to a new high ÷ 2 | model mean of the max days to a new high = ½ of the model value today |
| win rate | 65 / 70 % |

**Pure routes** (one vessel moves, closed form for R:R / month % / WR; the model targets by the Part 1 grid + linear interpolation):

| route | what moves | stays |
|---|---|---|
| P1 avg win | every win × g | counts, losses |
| P2a stops n | stops → small losses at today's avg small loss (losing-trade count and WR fixed) | wins, small size |
| P2b stop size | every stop × g | counts, wins, small |
| P2c small size | every small loss × g | counts, wins, stops |
| P3 win rate | losses → wins (stop and small in today's proportion, at today's avg win; N fixed) — R:R does not move on this route | sizes |
| P4 N | more / fewer trades at today's mix — R:R and WR do not move | mix, sizes |

A target a route cannot move is printed «not on this route», a level beyond the possible (g ≤ 0, stops < 0, WR > 100 %) «not reachable».

**Mixed routes** (each solved for every R:R × month % target pair, 3 × 4 = 12 points per line-period):

| route | how the R:R is made | the month % is then closed by |
|---|---|---|
| X1 «bigger wins» | avg win = R × today's avg loss | win rate (the required-WR curve) |
| X2 «smaller losses» | avg loss = today's avg win ÷ R: stops → small first (P2a), then, if the stops are gone, small × g (P2c) | win rate |
| X3 «half-half» | avg win × √(R ÷ R0) and avg loss ÷ √(R ÷ R0), the loss part as in X2 | win rate |

A WR below today on a mixed route is printed as such (room, not a requirement).

**Implied metrics for every route point:** month % (exact), R:R, WR, break-even WR, edge, P(month < 0) and mean max days to a new high (model M1 on the altered pool, 400 draws, as Part 1 `sim_pool`: pool permuted over a resample of the observed exit slots), max stops / minuses in a row (same draws), Sharpe (same draws, daily), and the **distance from today** (the route's own unit: % of avg win / stop / small, stops a month, pp of WR, % of N). Altered pools: scaling multiplies the class; a stop → small conversion draws the small-loss value from today's small losses; a loss → win conversion draws from today's wins (wins → losses, for WR below today, from today's losses in proportion). Seeds fixed (9857).

**Check of the coordinator's arithmetic** (K0N + e 2026, stated before the run in the brief): month = N · L · [WR · (R + 1) − 1]; WR needed for 3 / 5 % a month = 42,5 / 48,5 % at R:R 2, 31,8 / 36,4 % at 3, 21,2 / 24,3 % at 5 (that is route X1); R:R 3 through losses alone = avg loss 0,141 % ≈ stops 1 % of losing trades (now 13 %), month +5,95 % (route X2 / P2a); R:R 5 through losses alone needs avg loss 0,084 % < the avg small loss 0,122 % (route X2 then P2c). Printed as «checked: equal / differs by …» in inverse.md.

## (b) Feasibility map — same axes

One chart and one table per line-period: x = R:R, y = win rate. Curves: break-even WR (month 0) and the required WR for month 3 / 5 / 7 % at today's N and loss size (route X1) and at today's N and win size (route X2). Points:
1. today (base);
2. **Part 3 surface** (72 cells, after the batch; amendment 6 periods) and the **arm-2 s1 ladder** (10 cells): measured WR and month % at the realised R:R, labelled by cell; read: the gap = measured WR − required WR at that R:R for each month target (in pp), and the month % the cell actually made;
3. **stored levers** (part2.json item-years, any base, each with its map cell and selection label from section 3 / 4 — «in-sample», «picked on 2026», «oos»; their periods are the stored ones, Jan–Dec 2025 and Jan–Nov 2026 — printed beside the point, not mixed into the amendment 6 reads).
No point is a setup: the best surface cell is named «best of 72» with its count. Gap sign is the only read; nothing is chosen on it.

## (c) Business-plan sheet — `docs/findings/vessels-2026-12-10.md` new section

One row per benchmark the project uses (month 3 / 4 / 5 / 7 %; every month ≥ 0; days to a new high ÷ 2; R:R 2 / 3 / 5; WR 65 / 70 %; the owner orientation 5–10 % a month smooth, В-185 / 09.12): → the required combination (the cheapest pure route and the mixed routes, in trading words) → the measured closest point (from (b), with label) → the gap → the arm that addresses it (cancel A1 / stop ladder A2 / behavioural A3 / take — Part 3 take axis), or «no arm» when none moves that vessel.

## Rules

- No route is a forecast: «required» = the arithmetic price; the model columns are the independent-trades model (Part 1: conservative, real months were smoother).
- The coordinator's line is 2026 only; every table prints both periods and both lines.
- Thereafter arm 3 (PS-1341 §2) goes on in its own amendment (code + columns before any count).

## Critic round 9 (thr_ze86mztkv6): PASS with items 9–10, taken verbatim

9. Feasibility gap: required WR per point with its own N, L, R: WR_req = (T / (N_pt * L_pt) + 1) / (R_pt + 1); today's curves are orientation only (stop-axis cells change L, skips change N).
10. Map at position = deposit, L1; risk-unit month % beside, not on the same axes; simple month % with compounded beside.
