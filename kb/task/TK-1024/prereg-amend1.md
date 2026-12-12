# TK-1024 amendment 1 to PS-1373 — critic FIX (docs/research/reviews/tk1024-critic-2026-12-12.md), written BEFORE any engine run of this task

The original section PS-1373 stays as written (immutable). Where this amendment and PS-1373 differ, this amendment holds. The only numbers read before it are on stored rows (no engine, step 2): `kb/task/TK-1024/data/lead-stored.md` (`tools/p42/tk1024/lead.py`, srv `/data/tk985/p3/run`).

## A1. Falsifiers (fix 1) — replaces §9 «Falsifier at this definition»

The lead cell (10 %; ×2) has no falsifier on seen data: its Δ vs the base is known before the run (the base and the lead cell are both among the 18 byte-gate cells). Falsifiers sit on cells not yet run, labels not closures:
- **F1 (far take = fat-tailed continuation):** label «far-take money is the first-take / breakeven shift, not continuation, at this definition» if the far-end-only cell (`t_low 1, t_high 10`, S 2,5) has Δ ≤ 0 against the base in ≥ 3 of the 4 periods while the near-end-only cell (`t_low 2, t_high 5`, S 2,5) has Δ ≥ 0,8 × the Δ of (S 2,5; ×2) in ≥ 3 of 4. The opposite reading (far end carries, near end ≤ 0 in ≥ 3 of 4) is «continuation at this definition».
- **F2 (concentration):** every cell is printed also without its top 5 setups (per period the 5 setups with the largest Δ over the base, matched on window · symbol · level · signal; mirror without the 5 worst printed beside it, «by construction»); label «rests on ≤ 5 setups» if that Δ ≤ 0 in ≥ 2 of 4. Known now on the stored cells (TK-998 form, reproduced): far take alone −0,09 · −0,54 · −0,54 · −0,33, both (10 %; ×2) −0,06 · +0,10 · −0,68 · +0,30, stop 10 % alone −1,39 · −0,22 · −1,27 · −0,21.

## A2. His words — rows added / corrected (fix 2, fix 9) — replaces rows 2 and 3 of the table of §2

| his word | our definition / reading | his / ours | decides? |
|---|---|---|---|
| «в общем мой поинт там был такой - страховка не нужна потому что мы туда не собираемся идти» (11.12) | **his meaning: the fast exit comes first, so the stop is never reached.** PS-1373 row 2 read it backwards («insurance if reached rarely») — withdrawn. His variant = 10 % + far take + the 60 s exit, measured (TK-999 / TK-998: −0,6 … −1,1 pp against the no-exit cell); printed beside, not re-run | his word, our earlier reading inverted | yes — the batch measures the OTHER half (the wide stop without his exit); it does not answer his sentence |
| «что если до него дайдёт 3 раза в месяц? а 5?» (TK-998) | column per cell: stops reached per month, worst month, max in any 30 days, longest run; column «erased by N more S-hits a period» = (Δ over base in % of the deposit for the period) ÷ S | his | yes for S ≥ 10 |
| «ну и нахуй мне такой стоп у меня будет ликвидация позиции по марже в любом случае» (TK-998) | liquidation columns (below): trades whose highest tick between entry and exit reaches the liquidation distance at leverage 3 and at 5 — D3 = 32 %, D5 = 19 % of the entry price (isolated margin, maintenance 1 % assumed: OURS) — n and loss in % of the 500 $ margin; a cell with S ≥ D(L) is labelled «stop unreachable at lev L» | his word, our distance | yes for S 15 / S 25 (at lev 3 a 25 % stop is −75 % of margin) |
| «пересидка» (10.12, В-273) | for the stop half the reason is his word «пересидка» (the squeeze reverts and we sit it out), not «often reverting» | his word | label of the stop-half reason |
| «в моменте менять стоп и его длину …» (10.12) | **this batch contains no event-driven cell** (all 78 cells are deterministic price-path rules, a static titration of the kind he calls «не является действительной стратегией»; the report says so); the event branches are E2–E4 | his | the report's framing |

Beside the base −5,36 % and the 10 % + exit line −12,57 % in the 27 used-up days (TK-1000), the line nearest the lead: 10 % + far take + exit −14,22 %, wins 4 · +1,34 against 8 · +2,35 in the base (the far take lost half the wins) — one trade of −10,15 % (RIVERUSDT), n = 1, a fact with its price, not a rate.

## A3. One reader (fix 3) — replaces the readers named in §3, §7

Cut: entries up to **13.11.2026 by the entry day**; daily series and перехай by the **exit day**; first-come flag `fc` (one position at a time); months 2025 = 5, 2026 = 11 (2026 is 1 Jan – 13 Nov = 10,4 months and is divided by 11, as TK-985 part3 and TK-999 — written once, −5 % on every 2026 level, deltas scaled alike). Code `tools/p42/tk1024/lib.py` (reuses `tools/p42/tk999/report.py` `metrics` / `daily_sum`, `tools/p42/tk985/ev_tape.py`, `tools/p42/affected.py`). **The lead in this reader (step 2, measured on stored rows):** base 3,05 · 3,20 · 3,85 · 3,85; far take alone +1,38 · +0,28 · +0,65 · +0,50; stop 10 % alone +0,97 · +1,09 · +0,77 · +0,97; both (10 %; ×2) **+2,30 · +1,46 · +1,36 · +1,49** (K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026). The part3 numbers of PS-1373 (+1,34 / +1,39 in 2026) are the same cells in another reader (all windows).

## A4. The first half of 2025 (fix 4) — replaces «`y01 … y07` is a development path»

Data before 28.06.2025 were deleted (В-266); `y01 … y06` can never run and `y07` has no 20-day warm-up (T0 11.06). A short July 2025 window with warm-up from 28.06 is a development path only if the engine's warm-up allows ≥ 10 owned days; it would be unseen for the lead cells and descriptive (the bar cannot see ≈ 1 pp in two weeks). The window of the batch stays 01.08.2025–13.11.2026 for the named reason of §3.

## A5. The 2026 gap is tested before it is explained (fix 5) — precedes M1–M6; the card title is «whether 2026 is weaker, and why»

Measured on stored rows (7-day block, 2025 and 2026 resampled independently, 90 %): Δ2025 − Δ2026 for far take alone K0N **+1,10 [−0,29; +2,80]**, K5N +0,15 [−0,98; +1,44]; for both (10 %; ×2) K0N +0,85 [−4,20; +4,98], K5N −0,13 [−4,86; +3,49]; stop 10 % alone −0,12 [−5,04; +3,64] / −0,20 [−4,76; +3,08]. **Every interval covers 0: the 2026 weakness is not distinguishable from noise at this size (the check sees a gap ≥ 1,4–1,5 pp for far take alone, ≥ 4,9 pp for the 10 % cells).** Therefore M1–M6 are printed as **descriptive**, each labelled «gap not distinguishable»; 2025 may be the outlier and 2026 the typical size (the critic's push the other way is printed: the 2026 numbers alone, with their intervals, beside the 2025 ones). Leave-one-month is printed first: Δ without November 2025 for «both» is +3,03 / +2,76 pp a month (K0N / K5N) against +2,30 / +1,36 with it — **November 2025 does NOT carry the no-rule lead; the sentence of PS-1373 §6 («November 2025 is +5,5 pp of the +12,1») was read from the stuck-exit-rule cell and is withdrawn for the no-rule cells** (the SQD −10,25 % tail trade of 29.11.2025 sits in November).

## A6. E1 renamed (fix 6)

E1 = **breakeven timing (deterministic, price-path rule; not an event of В-273)**: its «twin by price alone» is itself. It stays in the batch as the test of M3 (the first take moves from 1 to 2 NATR with ×2 and so does the stop-to-entry move). The batch contains no event-driven cell.

## A7. Intervals and the bar (fix 7) — replaces the interval lines of §7 and §8

Level named: **90 % = percentiles 5 / 95 of the 7-day block bootstrap** (`affected.boot_ci` with `q = (5, 95)`; 4 000 draws; seeds fixed in `lib.py`). What the 7-day block sees on the lead pair (half-width of the 90 % interval of Δ per period, K0N 2025 / 2026, K5N 2025 / 2026; 16 months K0N / K5N): far take alone ±1,32 / 0,82 / 0,91 / 0,79 and ±0,69 / ±0,62; stop 10 % alone ±3,94 / 1,48 / 3,70 / 1,11 and ±1,61 / ±1,40; both ±4,08 / 1,62 / 3,88 / 1,31 and ±1,74 / ±1,54. 16-month Δ (pp a month): far take alone K0N +0,63 [0,00; +1,38], K5N +0,54 [−0,03; +1,20]; both K0N +1,72 [+0,04; +3,53], K5N +1,45 [−0,08; +3,01]. The TK-999 single-day resampling is printed beside for the lead cell. Expected **unclear**: single periods and adjacent steps of every axis. Report data sheet (RULEBOOK §2): source, symbols per window, bounds, gaps, checks, a look at the raw trade list of three far-take cells — printed as the first section of the report.

## A8. Trial counter and «by construction» (fix 8)

Counter at the start: 122 (TK-985, TK-999) + TK-998 (18 cells and their twins, upper bound 36) + TK-1000 (4 lines on the unseen days) = **≤ 162**; this task adds the new cells of §A9 → the counter is printed with every table. The stop-axis shape is **by construction** at first mention: cells that differ in S differ only on trades whose adverse move lies between the two S values; the number of setups whose outcome differs from the previous step is printed beside every Δ.

## A9. Cells (changes to §5; fix «read the S 4–6 band first», the critic's development)

Added per line: S 5 × M {1,5; 3; 4} (the S 4–6 band is now complete at M {1; 1,5; 2; 3; 4}) → +3 per line, +6 in all → **78 new engine cells + 18 gate re-runs = 96 per window**. The S 4–6 band is read first in the report. **Orders are kept (`--keep-orders`)**: the stored loader `ev_tape.load_cell` requires `short-orders.csv`, so PS-1373 §5 «without orders» is withdrawn; output ≈ 4,8 MB per cell → ≈ 0,46 GB for 96 cells (srv 42 GB free, the run stops under 15 GB); only tables (≤ 2 MB) enter the repo. Liquidation / hits columns need the highest tick between entry and exit (`ev_tape.Store.span`, read only) for the cells with S ≥ 8 (the S 10 cells serve as the check that no trade of a 10 % cell reaches D5). Gate G0(b) (chain to L-757) is attempted with `tools/p42/tk903/matrix.py` on the stored TK-903 cell; if it cannot be run it is written as a deviation and (a) stands.

## A10. E2 cites the counted result (fix 10)

TK-997 count 3 (stored cells): far take only on «busy coin» marked setups (mark known at entry) −0,27 / +0,71 pp a month K0N, −0,27 / +0,78 K5N — the mark flips with the year. VESSELS §5 line «Not counted yet … far take on busy coin trades» is stale and is corrected in this commit. E2 differs from it: the state at +N s after the fill (flow and progress), not a mark at entry; twin by price alone = progress without flow.

## A11. Development paths of the critic, named as branches (relayed uncut)

1. **Cheapest stop that keeps the money — the S 4–6 band** (in the batch): stored (S 4; ×2) already holds most of the lead (K0N +2,06 / +1,17 in this reader against +2,30 / +1,46 for S 10) with the tail capped at 4 %.
2. **`tn` — a take at the next level** (existing key; far take defined by the market, not by NATR): own prereg, two cells per line; not run here.
3. **E3 — an event moves the stop instead of exiting** (stuck + busy → tighten): needs a key, own prereg + critic; seed: the 7 trades the TK-999 rule leaves alone, 6 came back under the 10 % stop (+9,02) and RIVERUSDT did not (−7,53).
4. **E2 / E4** (ladder scale by the state at +N s / by the alt-market state): seeds from D0 and from block B (which end of the ladder pays).
5. **Outsiders kept alive:** nearer take (×0,5 / ×0,75, −2,7 … −0,3 in 4 of 4) as the quiet-coin variant against far take on busy coins; the 2 % stop in 2026 (+0,09 / +0,15) with a re-entry keeping its own stop (the TK-999 critic's candidate); the stop in NATR `sn` for the nine tail coins.
6. **Honest checks open:** forward days on his word (В-185); a short July 2025 window if buildable (§A4); a **leverage-3 row with liquidations** (money at lev 3, his margin 500 $ × 3), which decides whether S ≥ 15 exists for his account at all — the columns of §A2 are its first reading, the row itself is its own task.
