# TK-1125 OFF + tight stop vs MACD C2 / C4: amendment 4 to PS-1448 (the critic's re-check 2: N3, R3, R4), registered 21.12.2026 BEFORE the run

Critic re-check 2: `docs/research/reviews/tk1125-critic-2026-12-21-offstop-prereg.md` § «Re-check 2 after amendment 3 PS-1452» (branch `t3/tk1125-offstop-prereg-critic` @ b7b59188b), verdict FIX N3. N1 and N2 are closed, the count 1 120 is right, and S-coin (LYNUSDT, AKEUSDT out) is valid as fixed. PS-1448 and amendments 1 – 3 (PS-1450, PS-1451, PS-1452) stand except where this section changes them. Nothing has been run.

Owner words: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».

## N3. S-part (thin lots out): the window and the per-lot rule, fixed now (replaces «taken as that task defines the window» in PS-1452)

1. **The window is the entry's only.** A lot's participation is measured at its **entry fill** and never at its exit. An exit window would favour the stop: a stop row's taker exit at a thin moment is a loss, while its no-stop reference keeps the lot. Dropping it would condition the removal on the exit outcome.
2. **The window is `fill` = `[t, t + 1 s)` from the entry print t.** The engine fills our maker limit at the first print at or through the level, so the touch and the fill are the same print. The time from the touch to the fill is therefore the one second the rung stays placed at that price, before it is re-placed. This is the window `fill` of the fill-realism tool (`src/wickentry/fillreal.rs` on `t3/tk1125-fill-realism-participation`; results to `kb/task/TK-1125/fill-realism/`). Its windows `ms`, `1m` and `5m` are not used for the filter.
3. **The measure is the tool's entry participation in that window** (`part_in` at the window `fill`), defined as:
   - market $ = the notional of the prints in the window whose aggressor could trade against our maker limit (for our buy, a sell that hit the bid; for our sell, a buy that lifted the ask), at our price or better for us;
   - ours $ = the notional of every maker entry of the same book, coin and side in the window, at our price or deeper, the lot itself included;
   - participation = ours $ / market $, and +∞ when the market $ is 0.

   The tool's per-lot `part` and `part_mk` are not used: they take the larger of the entry and the exit.
4. **Bar: a lot is out if its entry participation is above 100 %.** A lot whose window could not be read (NaN, a missing day of the tape) stays in. Their count is printed per row.
5. **The key is one lot: symbol + entry time + rung** (with its side, which the lot carries). This is the key (coin, side, rung, entry time) of `fills.tsv`. Taking a lot out removes only that lot, with its marks and its P&L. The other lots of its position stay as they are, with their own fills and exits; the position is not walked again.
6. **The same out-status in every row of a pair.** «Ours $» depends on the book, so the out-status is decided once per pass (host, phase): a key is out if its entry participation is above 100 % in any row of that pass where it appears. It is then taken out of every row of that pass where it appears. Both rows of any pair (same host, phase and cost row) therefore lose exactly the same lots.
7. The list is computed by the fill-realism tool on THIS run's `fills.tsv`, after the run. The window, the measure, the bar and the key are the ones fixed here, before any number of this run is seen. Numbers the tool has already printed for the combos grid (H-J) do not change them.

## R3. One more acceptance check of the lot filter (adds to PS-1452)

Besides the empty filter (every row reproduces the main `risk.tsv` and `risk-days.tsv` bit for bit), a one-coin filter must also pass. With LYNUSDT it removes exactly the lots of LYNUSDT in `fills.tsv`, per row and pass. The printed count of the lots taken out equals their count in `fills.tsv`, and the printed net $ equals their `fills.tsv` sum within 0.01 $. The sensitivity readings are used only after both checks pass.

## R4. The add-on pick names what it ignores (adds to PS-1452 N2)

The add-on rule picks on E against the twin only. M and the new highs enter only at the check month. Beside the pick the reading prints «add-on picked on E; new highs not used in the pick». So the owner's «перехаях» is visibly not part of the pick.

## Unchanged

Cells (264 strings, 1 056 cell-phases), views (24), the comparisons (1 120), the primary (8), the main reading rule, S-coin, the cost and the stop rule of the passes. No code changes in this amendment: the lot filter is still built before the sensitivity reading (PS-1452).
