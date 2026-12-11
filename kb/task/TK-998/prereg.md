# TK-998 pre-registration — stop combinations: a wide insurance stop + an exit on the stalled trade (+ far take)

Written BEFORE the first money number of the new rule. Owner 11.12 (verbatim): «ну вот я думаю что мы в комбинаторике стопов еще найдём что то»; earlier «нахуй нам большой стоп. или нахуй нам вообще любой маломальсктй стоп если мы можем быстро капитулировать при локальной отмене сценария при сохранении идеи сетапа»; 10.12 he named the cost of a wide stop «пересидка». Owner 11.12 (verbatim, added during the task): «что если до него дайдёт 3 раза в месяц? а 5?» and «ну и нахуй мне такой стоп у меня будет ликвидация позиции по марже в любом случае» → «если так уебет».

## Row (VESSELS § 2)

- vessel: stops (3–5 tail trades a period at −5 … −10 % under a wide stop), small minuses (the cut trades), wins (cut wins).
- reason: a trade that is open ≥ N s, never went 10 bps our way and has not touched the level is not the trade the engine's return exit is waiting for; under a 2,5 % stop it was cut by the stop at ≈ −1,2 %, under a 4 / 10 % stop it ends at ≈ 0 by the return exit (10–14 of 15–22 stop trades a period) or in the tail (3–5, −5 … −10 %); the exit saves 5–10 % on each tail trade and costs the wins it cuts.
- ceiling (counted from stored rows BEFORE any run of the rule, never-errs = every tail trade exits at ≈ 0): Σ of trades worse than −2,5 % in the stored 4 / 10 % cells (descriptive «tail» line below) ÷ months.
- opposite direction counted in the same pass: the stalled exit under the 2,5 % stop (cell column «2,5 %»), a wider stop alone (column «off»), far take alone.
- data: stored first-come trades of the engine batch `/data/tk985/p3/run` (cells `x_e25_cn` / `cn_s{4p0,10p0}_m{1,2}` / `cn_s2p5_m2` and `k5n_e25` / `k5_…`) + the stored 1-s tape `/data/tk991/tape75` (30 min before the signal … base exit + 15 min; covers every trade to entry + 600 s; a cell exit past the tape end is flagged). Step 0 (data check): `tools/p42/tk998/cover.py`, `/data/tk998/out/cover.json` — tape matches 603–615 of 621–633 first-come trades per cell, covers entry + 600 s for all matched, covers the cell exit for 578–602 (K0N) / 503–528 (K5N); no engine run, no new engine key.

## Cells (24 per line, K0N + e and K5N + e, 2025 and 2026 apart)

- hard stop (from the entry price): 2,5 % (base) · 4 % · 10 %.
- stalled exit X: **off** · **A** open ≥ 300 s, never ≥ 10 bps our way (1-s low), level untouched (1-s low > L), alive · **B** the same at ≥ 600 s · **C** open ≥ 300 s and the 1-s close ≥ 50 bps against (≥ entry × 1,005), level untouched, alive.
- take: base (m 1) · stored far take (m 2).
- fire = the end of the 1-s bar entry + N s (A, B) / the first 1-s bar ≥ entry + 300 s with the close ≥ entry × 1,005 (C); the order is a market exit of lot 1 (the only open lot: the level is untouched), fill = the first trade after the bar boundary + 4 ms (`xp`, engine formulas of `ev_cf`), taker fee as the engine, + 1 bp a market leg (5 bps beside, descriptive). A trade is cut only if the cell's stored exit is after the decision second.
- twins (price alone, beside every stalled cell; not extra grid cells): TA / TB = open ≥ N s, level untouched, 1-s close ≥ entry (not in profit at that second) — no memory of the 10 bps; TC = exit as soon as the 1-s close ≥ entry × 1,005, any age (the engine's `ax 0,5 %`).
- not refilled: slots freed by an earlier exit are not given to later setups (as `stall_count.py`); trades of the cell without a tape stay as stored (n printed). No other cells after the read.

## Output per cell

Three lines — stops n · Σ %, small minuses n · Σ %, wins n · Σ % (stop = the cell's hard-stop exit; win = pnl > 0; small = the rest) — plus «tail» (trades worse than −2,5 % of the deposit: n · Σ %); by month, 2025 and 2026 apart; key metrics: перехай (max days between new equity highs, daily curve by exit day), win rate, Sharpe (daily, ×√365), max stops in a row, max minuses in a row, R:R (mean win ÷ mean loss); pp a month (Σ % ÷ months of the period) against the engine base AND against the matched off-cell (same stop, same take); of 100 fires on stops (twin beside). Money = % of the deposit, position = deposit (В-274); the stored per-trade pnl ×5 ÷ 25.

Reconciliation gates before any reading: (G1) the lot-1 cash formula reproduces the stored pnl of stop trades with lot 1 only; (G2) the off-cells reproduce `part3.md` (month % 3,05 / 3,25 K0N, 3,85 / 3,90 K5N; 4,0 K0N 4 %, 4,02 / 4,34 for 10 %; WR, R:R, stops a month); a gate that fails is printed and the reading stops.

## Verdict rule (fixed now)

1. **Works (exit pays inside the combination):** Δ pp a month > 0 against the engine base in both years on both lines (4 of 4) AND the cell is not alone: ≥ 2 of its neighbours (same stop and take with the other stalled variant; same variant and take with an adjacent stop; same variant and stop with the other take) are also > 0 in 4 of 4. A lone grid winner is not a setup.
2. **The exit's own value:** Δ against the matched off-cell (same stop, same take) > 0 in 4 of 4. A cell that beats the engine base only because the wide stop / far take do (the ledger of VESSELS § 5), not the exit, is reported as such.
3. **Twin:** a cell that is > 0 in 4 of 4 but does not beat its twin in money is «плюс, не отличим от цены», never «не работает»; every hindsight bound prints the plain always-fires number of the same rule beside it.
4. Both cost lines separately (stops n·Σ, small minuses n·Σ) beside wins; best working cell first, one caveat line; number of cells looked at = 24 + 18 twin cells per line, stated beside any best-of.

## Descriptive pack (owner's two questions; not money cells, no verdict)

D1 — **how often a wide stop is reached** (owner: «что если до него дойдёт 3 раза в месяц? а 5?»): per month, the count of first-come trades whose adverse move from the entry price (max 1-s high ÷ entry − 1, from the bar after the fill until the trade's exit) reached 2,5 / 4 / 6 / 10 %; path = the stored 10 % cell (`cn_s10p0_m1`, `k5_s10p0_m1`: the widest stored stop; a 10 % stop fill counts as reached); the worst month for each threshold; the longest run of consecutive reaching trades (entry order) and the maximum count inside any 30 days; both lines, 2025 and 2026 apart; trades whose path leaves the stored tape are flagged and count as «reached» only when the covered part already reached.
D2 — **account rule** («after the 2nd hard stop in a calendar month — no new trades until the month ends»; month = UTC calendar month of the stop's exit; a position already open continues): one extra column per cell, Σ % and pp a month with the rule beside the same without it.
D3 — **stop slippage in the fastest moves** (owner: «если так уебет»): for every tape trade whose 1-s high crosses entry × (1 + 2,5 / 4 / 10 %), the 1-s close 1 / 5 / 30 s after the first bar beyond the level, in % beyond the level (n, median, worst 5, worst one with coin and date; max price inside 30 s beside); and over the whole stored tape the largest 1-s rise (high ÷ low of one bar) and 5-s rise (high ÷ lowest low of the five bars up to it).

## Weak points known before the read

Tape model, not the engine (fills are the stored first-trade-after-boundary prices; 1-s lows see a 10-bps excursion only at second resolution); the cell stored exits decide «alive»; freed slots not refilled (upper bound for the exit's gain on slots); 18 first-come trades per cell have no tape; seen data (the surface cells were read before), 24 cells + 18 twin cells; the account rule and the tail table are descriptions of 15 months. Not an engine run: `tu` (level untouched in N min) exists in the engine but has no «never 10 bps our way» condition — no key is added.
