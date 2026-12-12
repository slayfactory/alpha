# TK-1028 pre-registration — first-passage map: for every (take T, stop S) pair, which level is touched first on our short entries, and what it pays (stage 1 = this text; no number of this task exists yet)

Written BEFORE any run of this task. Reading frame: В-282 (a map of directions: nothing is killed or crowned, every reading ends in development paths; only the measurement is rigid), В-277 / В-278, В-293 (MFE / MAE vessel), `docs/research/RULEBOOK.md` §1–§5, `docs/research/CRITICAL-THINKING.md` §2, skill `alpha-research`. Seen data: the 615 base trades and their raw 24 h extremes were read in TK-1026 and the wide-stop cells in TK-1024; this map is NOT a check on unseen data (the 27 days 14.11–10.12.2026 stay closed, В-185).

## 1. Row (VESSELS §1–§2, §6; guidance) and thesis

- **Thesis (one line):** we see a short at a broken level (the base K0N trade) and the price path after its entry fill; we replace the engine's exit ladder by one fixed bracket (take T, stop S, 24 h cap) and read which level is touched first; money comes — a reason, labelled guess — from the ORDER of touches, not from how far the price goes: it goes far both ways (measured, seen data, TK-1026, raw 24 h, 614 trades: mean MFE 10,9 % · MAE 13,9 %; shares ≥ 8 %: plus 55 · minus 46; ≥ 30 %: plus 3 · minus 11), yet the engine's average win is 0,62–0,70 % at stops 4–10 % and at stop 6 % no trade reached +1 R (TK-1024 `rr.md`), so what the pair (T, S) pays is decided by who is touched first.
- **Vessel:** wins (W, n) and stops (L, n); small minuses move by knock-on (a 24 h exit that ends below 0). Size untouched. Every table shows the four lines and NET.
- **Reason (guess):** a driftless walk gives P(T first) = S / (S + T) and an expectancy of −costs at every pair; a pair lives only where our entries (or the coins' own drift after a break) tilt that order. The map shows where, before any engine cell is run.
- **Size of the move:** not claimed. The map prints a model month % per cell (§ 11) beside the engine's base (K0N + e: +3,05 · +3,25 pp a month 2025 · 2026, TK-1024 stored cell; different model, not comparable at the decimal).
- **Counted ceiling (from stored rows, seen data):** the 42 base stops sum −65,3 % of the deposit over 16 months, so «every stop saved at 0» = +4,1 pp a month (TK-1026); the measured far-take + stop lead of TK-1024 is +1,3 … +2,3 pp a month. The map touches all 615 trades; a small counted ceiling would not block it (В-282).
- **Opposite direction (same grid):** tighter stop (S 1 … 2) and nearer take (T 0,5 … 1) are the lower-left of the map; no stop (S = ∞) and no take (T = ∞) are the two edge lines; the pure 24 h hold (∞, ∞) is its corner. All printed, none re-run.
- **Data that SEES the object:** the proven tick store (every aggTrade of the coin after the fill: a level touch is a price event at event level), `/data/p42-tk599/tick-store` (2025 via `/data/tk904/w/ticks`), read by `ev_tape.Store.span`; no store verify, no zip check; the engine rows carry no path.
- **Tail read (VESSELS §6):** the TK-1026 table is the prior of this map: the tail shares at S and T are the marginals, the map is the joint ORDER they do not show.

## 2. His words — two columns (RULEBOOK §2)

| his word | our definition | his / ours | decides? |
|---|---|---|---|
| «При стопе 4-8% у нас практически никогда не будет достигать риск реварт того значение, которое позволит стратегии жить нормальной жизнью.» (12.12) | «стоп 4–8 %» = S ∈ {4; 5; 6; 8}; «риск реверт, который достигается» = the planned T/S of the pair AND the realized R:R (avg win / abs(avg loss)) of the cell; «нормальная жизнь» = a cell with net expectancy > 0 after costs in BOTH years (no number from him: this is our reading, for the critic) | his word, our definition | yes — defines block B and the falsifier (§ 4, § 12) |
| «можно было понимать сразу, что монеты действительно ходят в минус больше, чем в плюс, и наблюдается асимметрия в хвосте» (В-293) | counted in TK-1026 (partly: yes in simple %, symmetric in log, tail fatter only beyond ~13 %); this map reads the order of touches, not the extent | his word | no — a prior, not a condition |

## 3. Question and decision

- The question: on the base entries, for every pair (T, S) with a 24 h cap, what share of trades touches T before S, what does the pair pay per trade after costs, and where on the grid does a reward/risk live in both years?
- If a living region is seen (§ 12) → direction, not a decision: its own engine stage (bracket cells in the engine: one take, no trail, no breakeven, a time exit) with its own prereg and critic, the twin beside, unseen days only on the owner's word. If no region → «no money at this definition» with all 256 cells printed; development paths in § 14 (entries by state, other horizons, the ladder as a family of brackets). If unclear (the bar is blind, § 10) → the map is read as a shape only. Every outcome ends in development paths; none closes the idea.

## 4. Hypotheses and refutation (labels of the reading, not closures)

- **H1 (his):** at S ∈ {4; 5; 6; 8} no take T ≥ S gives a living cell. **H2 (the opposite):** some do, because the raw 24 h path goes ≥ 6 % our way in 69 % of trades.
- **Block B** = S ∈ {4; 5; 6; 8} × T finite ∈ the grid with T ≥ S: 34 cells (S 4: 10 · S 5: 9 · S 6: 8 · S 8: 7).
- Shown wrong at THIS definition (single-lot bracket, 24 h, base entries): **H1** by a living region of ≥ 6 side-connected cells that contains ≥ 2 cells of B, labelled by the twin axis (§ 12); **H2** by no «plus in both years» cell in B at all. Between the two: isolated cells (chance-sized, § 10). A label, never a closure.

## 5. Data (the data sheet is the first block of the report)

- Rows: cell `x_e25_cn` (base K0N, stop 2,5 %, ladder ×1; keys in `meta.json` of the cell) read from `/data/tk1024/run/<window>/x_e25_cn` by `ev_tape.load_cell` over the 16 windows; entries 01.08.2025 – 13.11.2026; 2025 = 5 months, 2026 = 11 months. **Object = the 615 first-come rows (2025: 247 · 2026: 368), per year, pooled only as an extra column.** The pool for the capacity read (§ 11) = all 626 rows of the cell (the 615 + the 11 not first-come: 257 · 369 per year), counted before the run on srv.
- Per trade: the lot-0 fill (`ent` ms, `ent_px` e8 — a market fill, the engine's entry slip 1 bp inside it) and the tick path of the window (ent, ent + 24 h]; incomplete windows (a day file missing / bad, or the window crossing the isolation line 14.11.2026; TK-1026: 1 trade, ARIAUSDT 2026-11) are excluded from the map and counted in the data sheet; the days ≥ 14.11.2026 are never opened.
- **Twin (null):** a short entered at a random moment of the same coin and the same calendar month, 3 draws per trade, seed 1026, entry = the first print at / after the random time (within 10 min) with 1 bp adverse entry slip (the base e8 already holds it); the TK-1026 draw stream re-derived over the same 615 rows in the same order (1831 of 1845 draws expected). It is «entries by price alone»; a twin conditioned on the coin's state is branch D1, not this task.
- Before any number the raw series is looked at: the paths of 5 named trades (the 2 largest MAE of TK-1026 included) are printed with their first touches (§ 8, G-smoke).

## 6. Frozen — the model, the grid, the variants

- **Position model (a deviation from the engine, named):** a single lot — the WHOLE position opened at the lot-0 fill price `e`, short; the engine's lot 2 (limit, 50 %), the 8-take ladder, trail, breakeven, return exit, cooling / stop-pause rules are NOT in the map. P&L is a simple return per unit position: net = (1 − c1/e) − fee_in − fee_out × c1/e (c1 = exit price). Money is NOT the engine's: the map cannot enter the ledger, it points where to run the engine.
- **Entry cost:** lot 0 is a market order → taker 3,5 bp (VIP 3); no extra entry slip (inside `e`).
- **Take (resting limit, level L_T = e × (1 − T)):** fills at the first print STRICTLY BELOW L_T after the entry fill (the engine's limit convention: a trade strictly through the price), at price L_T, maker 1,4 bp, no slip. Level comparison in integers (e8 × basis points), no float price.
- **Stop (level L_S = e × (1 + S)):** triggered by the first print ≥ L_S; a market exit follows: fill = the first print strictly after (trigger ms + 4 ms) (lat_exit 4 ms, the engine's «first trade strictly after the arrival»), price × (1 + 1 bp) adverse, taker 3,5 bp. If no print remains in the window the last print of the window is used. A gap through the level therefore costs what it cost (no fill at the level).
- **Time exit at 24 h:** the last print before ent + 24 h, price × (1 + 1 bp), taker 3,5 bp. Cap 24 h is the headline; 4 h is a side row of the same pass (exit price = the last print before ent + 4 h).
- **First touch** is decided in ms: take first only if its through-print ms < the stop trigger ms; **equal ms → stop first** (counted and printed per cell as «ties n»). A fill that falls inside the stop's 4 ms latency is not credited (the order of triggers decides).
- **Not modelled, named:** funding (a 24 h hold crosses up to 3 stamps; the Σ funding of the 615 base trades is −0,18 % over 16 months for lives of seconds — the omission is a bound, not zero for 24 h holds; printed per cell as «stamps crossed, mean»); the engine's tick rounding of limit levels (a ≤ 1 tick shift of L_T); the 10 % fee rebate (side row only: maker 1,26 / taker 3,15 bp).
- **Grid (256 cells):** T ∈ {0,5; 1; 1,5; 2; 3; 4; 5; 6; 8; 10; 12; 15; 20; 25; 30; ∞} × S ∈ {1; 1,5; 2; 2,5; 3; 4; 5; 6; 8; 10; 12; 15; 20; 25; 30; ∞}, % of `e`; ∞ = no such order. Every pair is a fixed bracket: no trail, no breakeven, no re-entry, no second order. S = ∞ is «the stop widened to infinity or removed» (owner's words, В-293). S = 2,5 is the base stop distance. One pass computes the first-passage tick of every level on the path; every cell is read from those vectors, nothing is re-read per cell.
- **Variants table** (columns in trade order; the values come from the run arguments `keys.tsv` of the pass, not from memory):

| variant | object | horizon | take rule | fee | role |
|---|---|---|---|---|---|
| V0 | 615 base trades (614 complete) | 24 h | strictly through | VIP 3, no rebate | **headline** |
| V1 | same | 4 h | strictly through | same | side (the TK-1026 horizon switch) |
| V2 | same | 24 h | at touch (print ≤ L_T) | same | side (take optimism) |
| V3 | same | 24 h | strictly through | rebate on | side (constant shift) |
| T0 | twin draws | 24 h | strictly through | same | **null** of V0 |
| T1 | twin draws | 4 h | strictly through | same | null of V1 |

- Code (written in stage 2, frozen by commit BEFORE the run; the hash goes into the first journal entry of stage 2): `tools/p42/tk1028/fp_collect.py` (srv, one pass), `fp_report.py` (stdlib + numpy, local); reuse, no copies: `tools/p42/tk1026/collect.py` (`path`, `full`, `null_recs`), `tools/p42/tk999/report.py` (`metrics`, `daily_sum`), `tools/p42/affected.py` (`boot_ci`), `tools/p42/tk1024/lib.py`.

## 7. Metrics (per cell, per year 2025 · 2026; pooled extra; V0 and T0)

Units: % of the position at the lot-0 fill per trade (simple return); model month % of the deposit at position = deposit, no leverage, deposit 500 $ (× 5 = $), months 5 / 11; fee VIP 3 maker 1,4 / taker 3,5 bp, slip 1 bp, delay 4 ms; the engine's entry fill.
- First-passage: n complete · n take-first · n stop-first · n time exit (split ≥ 0 · < 0) · ties n · **P(T first)** · P(S first) · P(neither); the random-walk line S / (S + T) beside.
- Money per trade: **expectancy E** (mean net % per trade) with the 90 % interval; avg win n · avg and avg loss n · avg (stops = stop-first; small minuses = losing time exits, shown as two lines); planned **R:R = T / S**; realized R:R = avg win / abs(avg loss); **break-even WR** = 1 / (1 + realized R:R) and WR − break-even in pp; planned break-even P(T first) = (S + c_S) / (T − c_T + S + c_S) with the cell's mean costs; stamps crossed, mean.
- Against the twin: E^twin, **ΔE = E − E^twin** per year with its interval; P(T first) of the twin.
- Capacity read (model, § 11): n taken · model month % · **перехай** (max days to a new P&L high, EXIT-day axis) · DD % and $ · WR · Sharpe · max stops in a row · max minuses in a row, by `report.metrics`.
- For every cell labelled «plus in both years» (§ 12): E without the top 3 trades, without the best month, without the best coin; the trade-by-trade list kept in the csv.
- Printed whole: 16 × 16 heat maps of P(T first), E, ΔE, realized R:R, model month % for 2025, 2026, twin; the whole cell csv. No cell is crowned.

## 8. Gates — rigid; a failed gate stops the reading and goes into «Deviations» before any map number

- **G0 — the reader reproduces TK-1026:** the 24 h and 4 h window extremes (pmax, pmin, last print) of the new pass equal `kb/task/TK-1026/data/trades.csv` byte for byte for every trade with `h24_full` / `h4_full` = 1 (614 / 615); the re-derived twin draws equal `null.csv` in (period, sym, mo, draw, `a`, `e8`) for all 1831. The pass stores the TK-1026 inclusive extremes for this gate; the map path is that window minus the prints at ms = ent (the engine's «strictly after the fill»).
- **G1 — stops reconciled with the engine:** TK-1026 saw own-life MAE of the 42 stop trades ≥ 2,45 % (not ≥ 2,5 %): the engine's stop sits at 2,5 % of its own reference, not exactly of the lot-0 fill. So (a) the stop RULE is checked at the engine's own level: for each of the 42, level = the last engine `stop` place / reprice price before its fill; the first print ≥ level in (ent, ext] is the trigger; the modelled fill ms (first print strictly after trigger + 4 ms) equals the engine's `stop fill` ms in ≥ 90 % (every miss listed) and the modelled fill price (× 1 bp) is within 2 bp of the engine's in ≥ 90 %; (b) the model difference is only printed: of the 42, how many the single-lot level e × 1,025 triggers in own life, and how many of the other 573 it triggers. A miss in (a) below these numbers is explained and written as a deviation before any cell is read.
- **G2 — takes reconciled with the engine:** for every base trade with ≥ 1 engine take fill, the first print strictly below the price of its first take fill, searched in (ent, ext], falls at the engine's fill ms in ≥ 95 % of trades (every miss listed): the through-print rule is the engine's.
- **G3 — no tick skipped (В-184):** the vectorised first-passage kernel equals a plain tick-by-tick loop on 30 random trades (seed 1028) × 12 cells including ties (a synthetic tape with equal-ms prints is in the test), unit test `tools/p42/tests/test_tk1028_fp.py`; the 5-trade raw look of § 5.
- **G4 — counts:** n complete per year · incomplete named; 626 pool rows · 615 fc; twin 1831; the sum take + stop + time = n in every cell.

## 9. Trial budget

Map cells read: V0 256 · V1 256 · V2 256 · V3 constant shift, no new cell · T0 256 · T1 256 = 1 280 reads of ONE pass; headline 256. The engine-cell counter is unchanged (194 after TK-1024; the TK-1026 stop counts ran no engine cell). No cell is selected: the map is printed whole; Holm / DSR appear as info columns only for the cells of a region (one-sided day-block p of ΔE ≤ 0, over 256 cells). Looks after the run (leave-outs, terciles, classes) are counted in the report.

## 10. What the bar can see; the dumb rules (labelled guess = arithmetic, not measured)

- n = 247 · 368 trades a year, on ~150 · ~320 trading days; day-block 90 % half-width of P(T first) ≈ ±5 · ±4 pp (binomial ±3,2 · ±2,6 at p = 0,5, inflated 1,3 for day clustering). Per-trade sd of net at T = S = 6 ≈ 5,5 % → the E interval half-width ≈ ±0,5 … 0,7 % per trade; at T = S = 1,5 ≈ ±0,15 … 0,2 %. **The base's own expectancy (+0,08 % per trade, engine) is below what the bar sees at the wide pairs: «expected unclear» for any cell near the random-walk line; the map is read for shape and region, not for the sign of one cell.** The measured intervals replace these numbers in the report.
- Dumb rules printed beside every cell: (a) the random-walk line S / (S + T) and E ≈ −costs; (b) the twin T0 (the coins' own order of touches); (c) the cell (∞, ∞), the pure 24 h hold; (d) the engine's base (WR 51,8 · 56,0 %, realized R:R 1,27 · 1,31, TK-1024).
- By luck alone about a quarter of cells show E > 0 in both years if the year signs were independent coin flips (guess); a region needs more than a cell, and the twin has the same test (§ 12).

## 11. Analysis plan

- **Observation = a day (RULEBOOK §3):** per cell and year E is resampled as a ratio of block sums — per-day (Σ net, n trades) by ENTRY day, 7-day blocks, 4000 draws, seed 1028, percentiles 5 / 95 (`affected.boot_ci` form); the twin is resampled the same way by its own draw day, independently, so ΔE's interval is conservative. No t-statistic over trades.
- **Capacity read (a model, labelled; not an engine run):** per cell the 626 pool rows are re-selected first-come in entry order with the cell's own exit times (take fills / stop fills / 24 h exit): a row is taken if its entry ms ≥ the busy-until ms of the last taken row (the engine's `fc` rule); one position, position = deposit, no leverage, no compounding. Rows have the `report.metrics` form (pnl = % × 25, kind stop / take / time, ext, day, mo), so month %, перехай, DD, WR, Sharpe and the runs of stops come from `tools/p42/tk999/report.py` unchanged; the day series is by exit day. The engine's cooling and stop-pause rules are not replayed and the pool holds only setups the base engine took, so the number of trades can be mis-stated both ways; the per-trade map (§ 7) does not depend on it. Printed for all 256 cells; the card quotes a region as min / median / max and never one cell.
- Reconciliation (G1, G2) before any table. Year-by-year read: pick year and check year both ways = both years printed; no third period.

## 12. Reading rule (verbatim, before the run; the record of the plan, not a guillotine)

Per cell, V0 and T0 each, per year, by the signs of E (point estimates):
- **PP — «плюс в обоих годах»:** E_2025 > 0 and E_2026 > 0. Subtype «виден»: PP and the lower 90 % bound of E is > 0 in at least one year. **BT — «выше близнеца»:** ΔE_2025 > 0 and ΔE_2026 > 0. PP without BT = «плюс, не отличим от волатильности». «Смешано» = the two signs differ; «минус» = both ≤ 0.
- **Region** = ≥ 6 cells of the finite 15 × 15 part of the grid connected by sides, all PP. The same rule is applied to the twin T0 (a twin region = PP of E^twin) so the base's region has its null. Region labels: «живая область, выше близнеца» (every cell BT) · «живая область, не отличима от волатильности» (the twin has a PP region that contains ≥ half of the base region's cells) · «изолированные клетки» (PP cells, no region of 6) · «нет плюса» (no PP cell).
- **The owner's block B (34 cells):** m_B = the size of the largest PP region touching B (0 if none). m_B = 0 → «his word holds at this definition: no cell with S 4–8 and T ≥ S pays in both years»; 1 ≤ m_B < 6 → «isolated plus cells, no region»; m_B ≥ 6 with ≥ 2 cells inside B → «a living reward/risk region reaches S 4–8 % (found on these data; label by BT / not distinguishable as above)». The number of PP cells in B is printed with the number expected by chance (guess, § 10).
- **Money label of a region (model, never a ledger claim):** model month % of its cells in both years against the engine's base (+3,05 · +3,25): «region ≥ base level» if the median cell is ≥ the base in both years, else «region below base level»; перехай and DD printed beside.
- Falsifiers with numbers: H1 shown wrong by m_B ≥ 6 with ≥ 2 cells in B (labelled «выше близнеца» if BT holds in ≥ half of its B cells, else «не отличим от волатильности»); H2 shown wrong by no PP cell in B; G-fail of G1 / G2 turns the whole reading into «model not reconciled». These are labels of this reading at this definition; the idea stays open for another definition (В-23, В-282).
- **Planned reading of the shape (labels, not verdicts):** P(T first) against the random-walk line along S = 4 … 8 (does the curve lie above it for T ≥ S?); E along T at fixed S (where it turns); the same along S at fixed T (the stop-widening direction, ending at S = ∞); 2025 against 2026 in the same cells; V1 against V0 (the horizon switch of TK-1026); V2 against V0 (how much of a take cell is optimism).

## 13. Cost (unit cost × count, before the run)

One pass on srv reads ≈ 626 + 1831 = 2 457 windows of 24 h ticks, one python process (TK-1026 `collect.py`: ≈ 6 min wall for ≈ 2 750 windows of that kind, one process). Kernel: two running-extreme arrays and 64 `searchsorted` calls per window. Estimate 5–10 min wall; memory ≤ 8 GB (a 24 h tape of the busiest coin is a few million prints × 3 arrays); unit `systemd-run --unit=tk1028-pass --collect -p MemoryMax=40G -p CPUQuota=100% -p Nice=10`; srv idle (load 0,00 at 12.12 12:31 UTC); one engine / run at a time. Output: per-trade vectors ≈ 2 MB csv, cell table ≈ 1 MB, maps and report ≤ 0,2 MB in `kb/task/TK-1028/data/`. The report stage (bootstrap 256 cells × 4 series × 4000 draws on day arrays) is numpy on the PC or srv, minutes. No engine run, no PGO question (no binary).

## 14. Development branches (named in advance; none is run in this task)

- **D1 — a twin conditioned on the coin's state:** the same twin matched on the coin's prior-24 h move band and NATR tercile (the H-371 lead: coins that moved ≥ 35 % in the 24 h before entry carried 34,2 of 43,9 % of the money) — «entries by price alone» made stricter.
- **D2 — state at entry picks the bracket:** if a region exists only in a state, the pair as a rule «in the moment» (VESSELS §3) with its twin; own prereg on days not yet seen.
- **D3 — the engine stage:** bracket cells in the engine (take = one level on 100 % of the lot, no trail, no breakeven, time exit, lot 2 as the engine has it) for the region's corners; reconcile the model month % against the engine; the cell store first (`chron.py cells-lookup`).
- **D4 — the ladder as a family of brackets:** the 8 takes as a sum of single-take cells weighted by q; where the engine's ladder sits on the map; partial take + stop move (breakeven) as a path-dependent extension.
- **D5 — horizons beyond 24 h and the far tail:** 1 h, 72 h, 7 d for the coins that go ≥ 30 % (HIPPO, BSB, ALPINE, TUTU repeated names of TK-1026); the cost is more tape per window.
- **D6 — unseen days** 14.11–10.12.2026 as a forward check of a region found here, on the owner's word only.

## 15. Deviations

(filled in along the way: the date, what deviated from the protocol, why, how it affects the reading)
