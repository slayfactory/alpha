# TK-1125 R7: month B (14.09–13.10.2026), `stk-rgk0.25-offw` against the random-refusal null

Protocol: PS-1418 amended by PS-1419 (`kb/task/TK-1125/r7-prereg.md`), run once, by code (`alpha-wick reading`), nothing read before the capitals. Owner words: «зачем ждать моего да?» (on the second month) · «всё в раст». Critic reads this first; the verdict column of the Chronicle entry is empty.

## Result (measured)

**Label L4** — «the dd cut below the null p5 does not repeat at this definition and size on month B». Rule order L0 → L4 → L2 → L3 → L1: L0 no (n = 0 at 0 of 8 parts), L4 yes (a ≤ 4).

| count | month B | base month (check run, same binaries) | thesis needs |
|---|---|---|---|
| a: dd MTM of `stk-rgk0.25-offw` below the null p5 | **1 of 8** (r0-ph250) | 5 of 8 | ≥ 5 |
| b, label rule: distinct worst coins of `ctrl-live` that are hits | **1** (QUSDT) | 3 (AGTUSDT, PTBUSDT, UAIUSDT) | ≥ 3 |
| b beside: worst coin of `stk-rgk0.25` that is a hit | **1** (AKEUSDT, r0-ph250: 25.59 → 21.00 %; by hand from the table, the other 7 parts have `coin_base` = `coin_test` and dd ≥ p5) | 1 (PTBUSDT, the G56 record) | ≥ 3 |
| b alt in `reading.md` (worst coin's own dd under the test cell below the base cell) | 1 (QUSDT) | 2 (PTBUSDT, UAIUSDT) | — |
| c: money ex-UAI of the cell ≥ null p50 | **5 of 8** | 6 of 8 | ≥ 6 |
| a0: dd of the cell below `ctrl-live` (beside) | 4 of 8 | 8 of 8 | — |
| money all coins ≥ null all-coin p50 (beside) | 7 of 8 | 8 of 8 | — |

The rung stop executed on the worst coin of `ctrl-live` at **8 of 8** parts (fills closed by it: 6, 17, 13, 16, 8, 12, 5, 8; `n` = fills of `stk-rgk0.25` minus `-offw` = 6, 12, 15, 27, 13, 18, 7, 13).

Thesis (fixed before any look): not met on all three legs, a 1 of 8 against ≥ 5, one coin against ≥ 3, c 5 of 8 against ≥ 6. This is a label, not a closure.

## Reading

- Best working variant stays `stk-rgk0.25-offw` as a lead of the base month (a 5 / c 6 / a0 8 there); month B does not repeat the dd cut.
- One caveat that changes the decision: the worst coin carries the dd and the stop does not reach it. AKEUSDT at r0-ph0 (14.26 under all three cells), r0-ph500 (13.83, all three) and r0-ph750 (17.08 → 16.96); at W10s10-ph500 the cell is higher than `ctrl-live` (18.07 → 20.61). QUSDT at W10s10-ph0 / ph250 / ph750 moves 21.30 → 22.56, 34.39 → 30.80, 23.25 → 22.31: from +1.3 to −3.6 pp, never below the p5.
- What works: the stop acts (8 of 8 on the worst coin); money of all coins is not below random refusal at 7 of 8 parts; coins that move with ≥ 1 pp: SAGAUSDT 20.17 → 10.61 and MOVRUSDT 2.44 → 1.00 (r0-ph250, W10s10-ph250), 1000000BOBUSDT 12.02 → 8.12 (r0-ph500), FUSDT 5.87 → 3.16 (ph0).
- Carrier coins of the one hit (r0-ph250, n 15): AKEUSDT (stk → offw 25.59 → 21.00), QUSDT (22.99 → 19.40), SAGAUSDT (20.17 → 10.61), MOVRUSDT (2.44 → 1.00).
- Next by § 6 L4 (not started): what differs between the months (rung stops, `n`, the worst coin); what kind of fall carries B's worst dd where the stop did not fire (between rungs, time-out, MTM before a rung); no new cell chosen on B.

## Checks before the numbers

- Base-month check through the same binaries: 25 EQ, 0 DIFF — 16 fills / windows files and 8 meta lines equal to `wick-entries/out7` (body byte for byte), 24 table rows (8 parts × 3 cells) equal to the stored G56 tables; the reading on the check runs with the G56 null gives a 5, c 6, a0 8 (`data/base-month-reading.md`).
- A defect in my driver, found on the first run: the table compare split a tab file by comma (0 rows compared, equal by emptiness) and the stage ended with rc 1 on `grep -c` = 0 DIFF; fixed (tab split, the 24-row guard, a33fb3547), the chain run again from `check`. The cause was our code.
- Month B: 86 coins, 1 291 windows, 8 variants, 9 724 fill rows (30 cut at or after 14.10.2026 00:00 UTC, 59 before the month start kept as in the base month). Capital computed before any dd or money: 63 coins with a capital, 23 without (`data/no-capital.txt`); pass 1 (cap 0) and pass 2 (real capitals) differ in the `cap` column only (`passcheck-done`).
- Binaries (srv `/data/tk1125/r7-month-b/`): `bin/alpha-wickentry` 1691a6d037b51059d19099c745703069, `bin/alpha-wick` 06bfedfb68ceb7633c04547353cc902f (the run), `bin-reading/alpha-wick` a793dff4329de0fae3e233e6b7deaaeb (the final reading, adds the alternative b line only).

## Speed (measured, 8 threads on an 8-core srv)

- Entries (month B, 1 291 windows): 8 variants in 14.7 s = 0.544 variants/s (pass 1: 16.4 s, 0.489).
- Walker, 8 parts × 3 cells: walk 40.6 s (base 40 s), cache 63.8 s.
- Null: 200 draws × 8 parts = 1 600 draws in 168.9 s = 9.5 draws/s (15 494 coin re-walks, 91.7 re-walks/s).
- The whole chain under one hold of the engine lock: 438 s (7 min 18 s), of which the base-month check 133 s. Before that the unit waited ≈ 26 min for another child's `sizenull` hold (unit start 18:55:56, check start ≈ 19:22 from the logged walls). The first chain run stopped at the check (driver defect above).

## Files

`data/reading.md`, `data/reading.csv` (parts, coins that move, per-coin rows of the worst coin), `data/mtm-null-month-b.csv`, `data/capitals.csv`, `data/no-capital.txt`, `data/base-month-check.txt`, `data/base-month-reading.md`, `data/wall.txt`. Driver: `tools/p42/tk1125/run_wick_r7b.sh`. State of the first executor: `state.md`.
