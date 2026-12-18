# TK-1125 R7: month B (14.09–13.10.2026), `stk-rgk0.25-offw` against the random-refusal null

Protocol: PS-1418 amended by PS-1419 (`kb/task/TK-1125/r7-prereg.md`), run once, by code (`alpha-wick reading`), nothing read before the capitals. Owner words: «зачем ждать моего да?» (on the second month) · «всё в раст». Critic record (reading of this result, FIX, label L4 stands): `docs/research/reviews/tk1125-critic-2026-12-18-r7-result.md`; its findings 4–9 are applied below as text, nothing rerun. The verdict column of the Chronicle entry is empty; no verdict here.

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
| money all coins ≥ null all-coin p50 (beside; the null is drawn from `stk-rgk0.25`, i.e. after the stop has already paid) | 7 of 8 | 8 of 8 | — |
| **money all coins, `-offw` against `ctrl-live` (no stop), Σ of the 8 parts** (beside, no bar) | **5 355 $ against 12 556 $ (43 %)**; `-offw` lower at **8 of 8** parts, by 334 to 1 275 $ a part | 23 016 $ against 22 849 $ (100.7 %) | — |
| label of the same code on the base month | **L4** | **L1** (a 5, **b 3**, c 6); by the alt-b line L2 (b 2) | — |

The rung stop executed on the worst coin of `ctrl-live` at **8 of 8** parts (fills closed by it: 6, 17, 13, 16, 8, 12, 5, 8; `n` = fills of `stk-rgk0.25` minus `-offw` = 6, 12, 15, 27, 13, 18, 7, 13).

Thesis (fixed before any look): not met on all three legs, a 1 of 8 against ≥ 5, one coin against ≥ 3, c 5 of 8 against ≥ 6. This is a label, not a closure.

Money of all coins is the largest measured difference between the months (critic finding 4): on all coins the `-offw` money is 5 355 $ against 12 556 $ of `ctrl-live` with no stop, 43 % of it; on the base month the same sum is 100.7 %. The c leg cannot see this by construction (money ex-UAI against a null drawn from `stk-rgk0.25`, after the stop has paid). `ctrl-live` all-coin money is 12 556 $ on B against 22 849 $ on the base month. (The critic record writes 12 558; the sum of the 8 `money_all_ctrl` values of `data/reading.csv` is 12 556.18.)

Base-month reference (critic finding 6): the same code reads the base month as **L1** (a 5, b 3: AGTUSDT, PTBUSDT, UAIUSDT; c 6), alt-b L2 (b 2). PS-1418 § 2 / § 4 wrote the base month as «thesis NOT met (4 of 8)» and «the 4 clean hits one coin, PTBUSDT» (the G56 per-part conjunction). Earlier prints of this README («a 5, c 6, a0 8») left b 3 / L1 out. The label b credits any fall of the worst coin of `ctrl-live` under `-offw`, including the cut made by the rung stop itself (base r0-ph0 AGTUSDT 19.87 → 7.08 is already under `stk-rgk0.25`, `-offw` equal), so b counts the stop, not `-offw`; it does not change B's L4 (a decides first; b ≤ a). Comparison sentence: base month L1 by this rule (L2 by alt-b, not met by the G56 conjunction), month B L4. For the forward-month pre-registration: fix b to the cut attributable to `-offw` (alt-b or the G56 conjunction) before the run.

## Reading

- Best working variant stays `stk-rgk0.25-offw` as a lead of the base month (a 5 / b 3 / c 6 / a0 8 there, L1 by the same code); month B does not repeat the dd cut at this definition and size, and costs 57 % of the no-stop money on all coins.
- One caveat that changes the decision: the stop's own cost on B. On all coins `-offw` earns 43 % of what `ctrl-live` earns without it (5 355 against 12 556 $, lower at 8 of 8 parts), against 100.7 % on the base month; this is not seen by c or by the «7 of 8» line, which compare with a null that has already paid the stop.
- What the stop does to the dd of the worst coin of `ctrl-live` (`ctrl-live` → `-offw`, own dd, pp): it fires on it at 8 of 8 parts (6–17 fills closed); cuts the dd by ≥ 1 pp at **2** of 8 (QUSDT r0-ph250 22.99 → 19.40 and W10s10-ph250 34.39 → 30.80, both −3.59); by < 1 pp at 2 (AKEUSDT r0-ph750 17.08 → 16.96, QUSDT W10s10-ph750 23.25 → 22.31); equal at 2 (AKEUSDT r0-ph0 14.26, r0-ph500 13.83); **raises it at 2** (QUSDT W10s10-ph0 21.30 → 22.56, +1.26; AKEUSDT W10s10-ph500 18.07 → 20.61, +2.54). The dd of the cell as a whole is below the null p5 at one part only (r0-ph250). Read from the counts (critic finding 5, a reading, not a verdict): on B the stop executes inside the falls that set the dd; the realised loss keeps the MTM dd and the re-entries are lost (QUSDT W10s10-ph0, net −920 → −1 236 $, already under `stk-rgk0.25`, `-offw` equal). This is half of the G2 question (what kind of fall carries B's dd).
- Not «the stop does not reach the worst coin»: it reaches it at 8 of 8 parts; what it does there is the line above.
- Works as counted: the stop acts at 8 of 8 on the worst coin; coins that move with ≥ 1 pp: SAGAUSDT 20.17 → 10.61 and MOVRUSDT 2.44 → 1.00 (r0-ph250, W10s10-ph250), 1000000BOBUSDT 12.02 → 8.12 (r0-ph500), FUSDT 5.87 → 3.16 (ph0). Beside, not under this line: money of all coins is not below random refusal at 7 of 8 parts (the null has paid the stop; see the 43 % above).
- False positive (what could make L4 read too strong): L4 is not «the stop fails»; the stop cut QUSDT by 3.6 pp at both ph250 parts, and random refusal of the same `n` does as much, which is what a ≤ 4 says and nothing more.
- False negative (what could hide a real cut): c is a near-tie, not a clear miss: W10s10-ph500 misses the null p50 by 1.05 $ (941.54 against 942.59) and W10s10-ph250 by 3.43 $ (−919.77 against −916.34); c 5 against 6 is decided by ≤ 3.43 $ (it does not move the label: a decides first). The dd ranking across coins depends on the capital rule (not re-read with another rule; the rule was fixed before the run, so that would be a description, not a rescue). The effective sample of 8 phase-shifted parts is smaller than 8 (догадка, as PS-1418 § 3 says).
- «The failure is an artefact of the coin mix (23 new coins)» is not supported (critic finding 8): the worst coins of B, AKEUSDT (107 windows) and QUSDT (45), are both inside the base month's 71-coin list (all their windows are in `windows-b-71sub.tsv`); the coins new to B move in the stop's favour (SAGAUSDT 20.17 → 10.61, 1000000BOBUSDT 12.02 → 8.12); the 23 coins without capital hold 88 of 1 291 windows and have 0 fills in every cell (fills `ctrl-live` = fills `stk-rgk0.25` at 8 of 8, `-offw` ⊂ `stk-rgk0.25`), so they enter no dd and no money.
- «Base a 5 was a single-month fit» (critic finding 9): plausible, not separable by B alone. Base a 5 was read on the month where the cell won among 47 (selection inflates it; the G56 conjunction was already 4 of 8); B gives 1. But B is also a different month for this ladder (`ctrl-live` all-coin money 12 556 against 22 849 $; the stop costs 57 % of it on B, ≈ 0 on the base month). «Fit» and «regime» both explain a = 1; B is not forward for the entries.
- Carrier coins of the one hit (r0-ph250, n 15): AKEUSDT (stk → offw 25.59 → 21.00), QUSDT (22.99 → 19.40), SAGAUSDT (20.17 → 10.61), MOVRUSDT (2.44 → 1.00).
- Next by § 6 L4 (not started): what differs between the months (rung stops, `n`, the worst coin, the stop's money cost 43 % against 100.7 %); what kind of fall carries B's worst dd, where the stop fired and did not cut it (between rungs, time-out, MTM before a rung; the count of finding 5 is the first piece); the forward month A with b fixed to the cut attributable to `-offw` before the run; no new cell chosen on B.

## Checks before the numbers

- Base-month check through the same binaries: 25 EQ, 0 DIFF — 16 fills / windows files and 8 meta lines equal to `wick-entries/out7` (body byte for byte), 24 table rows (8 parts × 3 cells) equal to the stored G56 tables; the reading on the check runs with the G56 null gives a 5, **b 3**, c 6, a0 8, label **L1** (`data/base-month-reading.md`).
- A defect in my driver, found on the first run: the table compare split a tab file by comma (0 rows compared, equal by emptiness) and the stage ended with rc 1 on `grep -c` = 0 DIFF; fixed (tab split, the 24-row guard, a33fb3547), the chain run again from `check`. The cause was our code.
- Month B: 86 coins, 1 291 windows, 8 variants, 9 724 fill rows (30 cut at or after 14.10.2026 00:00 UTC, 59 before the month start kept as in the base month). Capital computed before any dd or money: 63 coins with a capital, 23 without (`data/no-capital.txt`); pass 1 (cap 0) and pass 2 (real capitals) differ in the `cap` column only (`passcheck-done`).
- Binaries (srv `/data/tk1125/r7-month-b/`): `bin/alpha-wickentry` 1691a6d037b51059d19099c745703069, `bin/alpha-wick` 06bfedfb68ceb7633c04547353cc902f (the run), `bin-reading/alpha-wick` a793dff4329de0fae3e233e6b7deaaeb (the final reading, adds the alternative b line only). Capitals table `run/capital/capitals.csv` md5 eb0b35fd64cae1365a920b2a20da5a88 (from `data/wall.txt`; capital = max_open × 500 $, max_open = the maximum of the 8 per-part counts at 63 of 63 rows).
- Open record-keeping items (critic finding 7, not rerun): (a) PS-1418 § 3 / § 7 promise the capital table and the binary md5 in the Chronicle entry; L-1016 carries neither (the md5 are above) — to be added to L-1016; (b) PS-1419 is still «черновик» in the Chronicle while L-1016 links it (it changes no bar); (c) the final reading ran on `bin-reading/alpha-wick` (a793…), not on the run binary (06bf…): the equality of a / b / c / label between the two binaries is not shown — one line to add; (d) the `reading` stage's rc is swallowed by `| head` in the driver (line 68), harmless here because `reading.md` exists and reads L4.

## Speed (measured, 8 threads on an 8-core srv)

- Entries (month B, 1 291 windows): 8 variants in 14.7 s = 0.544 variants/s (pass 1: 16.4 s, 0.489).
- Walker, 8 parts × 3 cells: walk 40.6 s (base 40 s), cache 63.8 s.
- Null: 200 draws × 8 parts = 1 600 draws in 168.9 s = 9.5 draws/s (15 494 coin re-walks, 91.7 re-walks/s).
- The whole chain under one hold of the engine lock: 438 s (7 min 18 s), of which the base-month check 133 s. Before that the unit waited ≈ 26 min for another child's `sizenull` hold (unit start 18:55:56, check start ≈ 19:22 from the logged walls). The first chain run stopped at the check (driver defect above).

## Files

`data/reading.md`, `data/reading.csv` (parts, coins that move, per-coin rows of the worst coin), `data/mtm-null-month-b.csv`, `data/capitals.csv`, `data/no-capital.txt`, `data/base-month-check.txt`, `data/base-month-reading.md`, `data/wall.txt`. Driver: `tools/p42/tk1125/run_wick_r7b.sh`. State of the first executor: `state.md`.
