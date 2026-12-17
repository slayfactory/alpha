# TK-1125 H1b — block the re-arm only while the stack is under water, pull the target at the coin's own p50 hold (executor, 17.12.2026)

**Result (seen data, a description, nothing registered, no critic record; label: direction).** H1b as specified does not keep the winners that H1 blocks. Against v2 (rule a, same headline row), two months 14.09–13.11.2026, per coin: AGT +51 → −126 $ (23 → 16 fills), AKE +186 → +50, BR +382 → +254, LYN +97 → +29, IRYS +586 → +388, BULLA +116 → +41; close to what H1 stored (median reference) gives on these coins (H1b − H1 stored: AGT −56, AKE −13, BR +24, BULLA +9, IRYS 0, LYN 0). What it keeps of H1's gains: AIN +130 → +152 (55 → 42 fills), ICNT −29 → +16 (7 → 4); UAI month −429 → −329 (8 → 6) but two months −113 → −129, where H1 stored gives −14. The age-gated variant (the block also needs the oldest open position to be older than the coin's own p50 hold) is v2 itself on every coin but four (two months: AKE +186 → +119, LYN +97 → +102, Q −5 → −10, AIN +130 → +129): the gate almost never opens.

**Why: every deeper rung joins an under-water stack.** A long rung 2 or 3 fills only after the price has fallen through rung 1's entry, so a stack that is still open at that moment is under water by construction. Every v2 fill of the named coins that H1b did not take had an open under-water stack at the decision time, except one on LYN (+15 $). Per coin, two months, v2 fills with such a stack / of them not taken by H1b, their v2 $, winners among the not taken: AGT 8 / 7, +178, 6; AKE 2 / 2, +123, 2; BR 4 / 4, +127, 4; LYN 4 / 4, +52, 2; ICNT 3 / 3, −45, 0; UAI 4 / 3, +16, 2; AIN 18 / 15, +17, 8. The state separates "a deeper rung of a falling wick" from "a fresh wick" and nothing else; it cannot tell the winners among the deeper rungs from the losers (the table «What the under-water state can separate»).

**The pull at the coin's own p50 hold almost never fires and, where it fires, cuts the winner.** Pulled exits in the two months (pull alone): AKE 4 fills (v2 +164 → +97 $), Q 3 (+51 → +45), AIN 1 (+12 → +11); no other coin. The pulled target is the best price printed since the fill (floor: the entry), so it fills only when the price prints a new high after the pull second, and then it sits below the live-centre target the position would have reached (AKE +88 → +52 on one fill); one loser turned (Q −13 → +6).

**One caveat that changes the decision.** Everything is fitted on 1–7 episodes a coin on seen days; the unopened window 14.11–13.12.2026 is untouched. The stack seen by H1b is its own (blocked fills are not in it), the stack in the «under water» table is v2's.

Owner words: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?» · «нужно четкое обоснование для таймаута. он не может просто так быть».
Thesis (brief): blocking a side's re-arm only while its stack is under water, and pulling the target at the coin's own p50 hold time, keeps H1's UAI / AIN / ICNT gains and removes the AGT, AKE, BR and LYN losses that the plain no-re-arm caused. **Reading: kept for AIN, ICNT and (month) UAI; not removed for AGT, AKE, BR, LYN.**

## What was run

Same machinery as v2 and H1 (`wick_only.py`, kernel from `wick_h1_kernel.py`): the frozen windows, selector (top 20 by 3-h NATR, armed 24 h), live Kalman centre re-pegged every grid second, 500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms order delay, no clock, seen days 2025-12-12 … 2026-11-13. The new kernel is `wick_h1b_kernel.py` (`machines6`), driven by `wick_h1b.py`, aggregated by `wick_h1b_agg.py` / `wick_h1b_tables.py`, test `test_wick_h1b.py`.

**The block (H1b).** A candidate fill of a side at time te is not taken when, at the decision time td = te − 4 ms (the cancel needs the order delay to arrive), the same-side stack is **under water and its burst is alive**. Stack = the same-side positions filled at or before td whose exit is after td (the coin's own earlier fills of any rung, also those of the previous windows). Under water = the sum over them of side × (mark − entry) / entry is negative, mark = the last print before td. Alive = at least one of them has a burst whose tape has not faded at td (the H1 fade: the notional of the last 10 s ≤ 3 × the coin's own median of that number over the 1 800 s that ended 60 s before; a fill with no reference, fewer than 300 s of tape, has a burst that is not alive: as in H1, no reference, no rule). A stack that has closed, or is above water, takes the candidate. A blocked rung is armed fresh: the scan restarts at the next grid second (a new touch is needed).
**State across windows.** The verifier found that H1 reset the block at each window start, so a block that was open at the end of a window did not stand in the next one (the windows of a coin are mostly adjacent: the next one starts within minutes of the previous end). Here the stack and the block are carried across the windows of a coin; a position closed before the window start is dropped; a burst not faded by the end of the tape of its window is taken as ended there (only the H1 control variant has a block until the fade). Variant 6 keeps the old reset behaviour only to reconcile with the stored H1.
**The pull.** The resting target of a position whose burst is still alive T after its fill is pulled to the best price printed since the fill (floor: the entry price), re-pegged each second from earlier prints, a maker order, never a stop (the H1 part (b), unchanged); **T = the coin's own p50 hold** = the Kaplan–Meier median of the time to exit (target reached, `how` 0 / 1) of the coin's EARLIER v2 fills (a fill still open at the window start, or closed by the end of the tape, is censored there; floor 1 s; fewer than 5 fills that reached the target = not measured = no pull). **The reason for T (the owner's «обоснование для таймаута»):** it is not a clock; it is the time by which half of the coin's own positions have already left on their target, so a position still open after it, with its burst still alive, is outside the coin's usual wick; measured per coin from its own earlier fills (walk-forward), nothing pooled. The T at the coin's last window with a measured T (`windows.csv.gz`), with the p75 fade of the same coin that H1 used: LYN 111 s at 03.10 (fade 149 s), AKE 55 s at 16.10 (825 s), AGT 248 s at 03.11 (249 s), AIN 174 s at 06.11 (337 s), BR 140 s at 10.11 (202 s), UAI 147 s at 13.11 (330 s); ICNT never measured (fewer than 5 of its fills reached the target), so ICNT never gets the pull.
**One fade reference everywhere: the coin's own median** (the code default, `H1_REF` not set); the H1 README headline used the mean, its median run is `h1-burst-life/median-ref/`.

Seven variants on the same windows, one pass: 0 = v2 rule a; 6 = H1 as stored (state reset per window, p75 fade pull); 1 = H1 with the state carried; 2 = pull at the p50 hold alone; 3 = the under-water block alone; **4 = H1b = the under-water block + the p50 pull** (settings 114; Trades layer `wk-h1b`); 5 = H1b-age (the block needs the oldest open position older than the coin's own p50 hold; agemin NaN = no block). Settings written to the fills: 4, 103, 111, 112, 113, 114, 115.

**Checks before reading.** Variant 0 reproduces the stored v2 fills exactly: every stored fill matched, none only on either side, max |net difference| 0 bps, max |exit time difference| 0 ms. Variant 6 reproduces the stored H1 median-ref fills the same way (the stored csv holds 12 significant digits, so the times are compared to 12 digits): max |net difference| 5e-9 bps, 0 ms (`reconcile.csv` has the counts). The no-reference rule of the block was fixed after the first run (a burst with no reference was counted alive); the fills and $ of the second run equal the first run's per coin (cmp of `per-coin-2months.csv`).

## Looks (counted, nothing corrected)

Four new rows of one headline row on seen days (pull alone, block alone, H1b, H1b-age) beside three controls (v2, H1 stored, H1 carried); one fade reference (median), one threshold (3×), one quantile (p50), one fade window (10 s). The first run and the second differ in one rule that changed no fill.

## Not done, caveats

- The under-water test is the sum of returns of the open same-side positions at the last print before td; a different definition (the average entry in σ, the worst rung only, the time under water) was not run.
- A fill that H1b does not take frees nothing and is replaced only by a later touch (`added-fills-*.csv` lists the fills H1b has that v2 has not).
- The base column is the stored base layer (a different fill set); the H1 stored column is the median-reference run of H1, not the mean-reference headline of the H1 README (its AGT −132 is −70 here).
- Entries by UTC date: month = 14.10.2026 00:00 – 13.11.2026 23:59, two months = 14.09 – 13.11; no unopened window was run.
- A fill counts 500 $, no queue position, no capacity check; a position still open at the end of the tape of its window is closed there as a taker (`how` 3), as in v2.
- The H1 carry changes H1 on two coins only (median reference, two months): AIN 41 fills +123 $ → 40 fills +146 $, ICNT 4 / −7 → 3 / +3; PTB is the same (5 / −22).

## Files

`fills.csv.gz` (all seven variants; `setting` as above; columns of the v2 runs + `fade_ms`, `tpull_ms`, `n_open` = the same-side open positions at td, `stack_ret_bps` = their sum of returns at td), `windows.csv.gz` (`fade_p75_ms`, `hold_p50_ms` = the coin's own measures at that window start), `per-coin-month.csv`, `per-coin-2months.csv` (= `per-coin-last-2-months.csv`, the reconcile file of the layer: column `h1b_usd`), `classes-*.csv`, `stack-state-*.csv`, `added-fills-*.csv`, `fills-by-variant-2months.csv`, `v2-fills-with-burst-life-and-outcomes-2months.csv.gz`, `reconcile.csv`, `run.log`, `tables-body.md` (the tables below). Trades tab: layer `wk-h1b` («Фитили · H1b · блок под водой»), H1b = setting 114, the fills of 14.09–13.11; the tab's registry keeps wk-h2, wk-h3 and wk-h1 as they are live on srv.

## Wall

Run (seven variants, all coins) 200 s on 6 shards of an idle srv (the H1 run: 393 s on 3 shards, five variants); first run 259 s; smoke 62 s; aggregation 4 s; unit tests 2 passed.

## Next

1. The state that can separate a winning deeper rung from a losing one is how far under water, not whether: the stack's adverse excursion against the coin's own measured adverse excursion of its winning earlier v2 fills (walk-forward); block only past that, per coin, on the unopened window 14.11 – 13.12.2026 after registration.
2. The pull as specified fires only on AKE, Q and AIN: a target at the stack's average entry (a maker order, once the p50 hold has passed and the burst is alive) reaches further than the best price since the fill.

## Per coin: base vs v2 vs H1 vs H1b (fills / $ per coin; entries by UTC date)

Columns: base = the stored base layer (5 known rungs, always armed, 600-s exit); v2 = rule a of the wick-only v2 headline row; H1 stored = H1 as in the H1 run (block reset at each window start; median reference); H1 = the same rule with the block carried across the windows of the coin; H1b = the under-water block + the pull at the coin's own p50 hold; H1b-age = H1b whose block also needs the oldest open position to be older than the coin's own p50 hold. A coin with a fill in none of the columns in the period is not listed.

### 14.10 – 13.11.2026

| coin | base n / $ | v2 n / $ | H1 stored n / $ | H1 n / $ | H1b n / $ | H1b-age n / $ | H1b − v2 $ | H1b − H1 $ | H1b-age − v2 $ |
|---|---|---|---|---|---|---|---|---|---|
| 4 | 5 / +29 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ACT | 1 / +2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| AGT | 109 / +181 | 23 / +51 | 12 / -70 | 12 / -70 | 16 / -126 | 23 / +51 | -178 | -56 | +0 |
| AIN | 275 / +201 | 41 / -45 | 31 / +77 | 30 / +100 | 31 / +96 | 41 / -46 | +142 | -4 | -1 |
| AKE | 5 / +7 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ARC | 8 / +102 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ARIA | 278 / +466 | 2 / +17 | 1 / +2 | 1 / +2 | 1 / +2 | 2 / +17 | -15 | +0 | +0 |
| BLESS | 5 / +9 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| BR | 28 / +290 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| BTR | 13 / +87 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| BULLA | 88 / +97 | 9 / +109 | 6 / +25 | 6 / +25 | 7 / +34 | 9 / +109 | -75 | +9 | +0 |
| EPIC | 59 / +161 | 2 / +27 | 2 / +27 | 2 / +27 | 2 / +27 | 2 / +27 | +0 | +0 | +0 |
| ESPORTS | 30 / +86 | 2 / +14 | 1 / +9 | 1 / +9 | 2 / +14 | 2 / +14 | +0 | +4 | +0 |
| GTC | 2 / -9 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| HANA | 2 / +10 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| HMSTR | 1 / -3 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ICNT | 39 / -17 | 7 / -29 | 4 / -7 | 3 / +3 | 4 / +16 | 7 / -29 | +45 | +14 | +0 |
| IRYS | 36 / +552 | 12 / +586 | 8 / +388 | 8 / +388 | 8 / +388 | 12 / +586 | -197 | +0 | +0 |
| LIGHT | 4 / -9 | 3 / -45 | 1 / -14 | 1 / -14 | 3 / -45 | 3 / -45 | +0 | -31 | +0 |
| NIL | 5 / +49 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ONE | 3 / +2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| PROM | 5 / -11 | 1 / -4 | 1 / -4 | 1 / -4 | 1 / -4 | 1 / -4 | +0 | +0 | +0 |
| PTB | 85 / +216 | 6 / -33 | 5 / -22 | 5 / -22 | 5 / -22 | 6 / -33 | +11 | +0 | +0 |
| Q | 131 / +132 | 31 / -5 | 18 / +20 | 18 / +20 | 21 / -8 | 31 / -10 | -4 | -29 | -6 |
| SOPH | 1 / +6 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| TLM | 3 / -15 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| TOWNS | 6 / +26 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| TRUTH | 32 / +77 | 7 / +83 | 5 / +50 | 5 / +50 | 5 / +50 | 7 / +83 | -33 | +0 | +0 |
| TST | 3 / +14 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| UAI | 53 / -348 | 8 / -429 | 5 / -159 | 5 / -159 | 6 / -329 | 8 / -429 | +100 | -170 | +0 |
| XNY | 10 / +62 | 1 / +10 | 1 / +10 | 1 / +10 | 1 / +10 | 1 / +10 | +0 | +0 | +0 |
| ZEREBRO | 6 / +75 | 1 / +24 | 1 / +24 | 1 / +24 | 1 / +24 | 1 / +24 | +0 | +0 | +0 |
| ZIL | 1 / -1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |

### 14.09 – 13.11.2026 (two months)

| coin | base n / $ | v2 n / $ | H1 stored n / $ | H1 n / $ | H1b n / $ | H1b-age n / $ | H1b − v2 $ | H1b − H1 $ | H1b-age − v2 $ |
|---|---|---|---|---|---|---|---|---|---|
| 4 | 12 / +30 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ACT | 1 / +2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| AGT | 109 / +181 | 23 / +51 | 12 / -70 | 12 / -70 | 16 / -126 | 23 / +51 | -178 | -56 | +0 |
| AIN | 432 / +364 | 55 / +130 | 41 / +123 | 40 / +146 | 42 / +152 | 55 / +129 | +23 | +7 | -1 |
| AIOT | 8 / +103 | 2 / +27 | 1 / +2 | 1 / +2 | 1 / +2 | 2 / +27 | -26 | +0 | +0 |
| AKE | 74 / +242 | 5 / +186 | 3 / +63 | 3 / +63 | 3 / +50 | 5 / +119 | -135 | -13 | -67 |
| ARC | 8 / +102 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ARIA | 278 / +466 | 2 / +17 | 1 / +2 | 1 / +2 | 1 / +2 | 2 / +17 | -15 | +0 | +0 |
| ASR | 4 / +6 | 1 / +4 | 1 / +4 | 1 / +4 | 1 / +4 | 1 / +4 | +0 | +0 | +0 |
| BLESS | 14 / -15 | 1 / +2 | 1 / +2 | 1 / +2 | 1 / +2 | 1 / +2 | +0 | +0 | +0 |
| BR | 116 / +1156 | 17 / +382 | 12 / +230 | 12 / +230 | 13 / +254 | 17 / +382 | -127 | +24 | +0 |
| BTR | 64 / +80 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| BULLA | 119 / +135 | 11 / +116 | 8 / +32 | 8 / +32 | 9 / +41 | 11 / +116 | -75 | +9 | +0 |
| C | 1 / -8 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| EPIC | 59 / +161 | 2 / +27 | 2 / +27 | 2 / +27 | 2 / +27 | 2 / +27 | +0 | +0 | +0 |
| ESPORTS | 30 / +86 | 2 / +14 | 1 / +9 | 1 / +9 | 2 / +14 | 2 / +14 | +0 | +4 | +0 |
| FHE | 6 / +0 | 2 / +4 | 1 / -1 | 1 / -1 | 1 / -1 | 2 / +4 | -5 | +0 | +0 |
| GTC | 2 / -9 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| HANA | 2 / +10 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| HEI | 1 / +11 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| HEMI | 38 / +71 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| HMSTR | 1 / -3 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ICNT | 39 / -17 | 7 / -29 | 4 / -7 | 3 / +3 | 4 / +16 | 7 / -29 | +45 | +14 | +0 |
| IRYS | 36 / +552 | 12 / +586 | 8 / +388 | 8 / +388 | 8 / +388 | 12 / +586 | -197 | +0 | +0 |
| LIGHT | 4 / -9 | 3 / -45 | 1 / -14 | 1 / -14 | 3 / -45 | 3 / -45 | +0 | -31 | +0 |
| LSK | 4 / +32 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| LUMIA | 1 / -22 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| LYN | 59 / +133 | 14 / +97 | 8 / +29 | 8 / +29 | 9 / +29 | 12 / +102 | -67 | +0 | +6 |
| MYX | 7 / +7 | 1 / -2 | 1 / -2 | 1 / -2 | 1 / -2 | 1 / -2 | +0 | +0 | +0 |
| NIL | 5 / +49 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| ONE | 94 / +22 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| PIXEL | 3 / -8 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| PLAY | 6 / -60 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| PORTAL | 2 / +0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| POWER | 7 / -19 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| PROM | 5 / -11 | 1 / -4 | 1 / -4 | 1 / -4 | 1 / -4 | 1 / -4 | +0 | +0 | +0 |
| PTB | 88 / +258 | 6 / -33 | 5 / -22 | 5 / -22 | 5 / -22 | 6 / -33 | +11 | +0 | +0 |
| Q | 131 / +132 | 31 / -5 | 18 / +20 | 18 / +20 | 21 / -8 | 31 / -10 | -4 | -29 | -6 |
| RESOLV | 1 / +6 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| SCR | 7 / -4 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| SOPH | 4 / +31 | 1 / +6 | 1 / +6 | 1 / +6 | 1 / +6 | 1 / +6 | +0 | +0 | +0 |
| SYN | 29 / +31 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| TLM | 3 / -15 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| TOWNS | 9 / +29 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| TRUTH | 32 / +77 | 7 / +83 | 5 / +50 | 5 / +50 | 5 / +50 | 7 / +83 | -33 | +0 | +0 |
| TST | 3 / +14 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| UAI | 86 / +64 | 17 / -113 | 10 / -14 | 10 / -14 | 14 / -129 | 17 / -113 | -16 | -114 | +0 |
| UB | 26 / +7 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| USELESS | 14 / -53 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| VELVET | 3 / +13 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |
| XNY | 10 / +62 | 1 / +10 | 1 / +10 | 1 / +10 | 1 / +10 | 1 / +10 | +0 | +0 | +0 |
| ZEREBRO | 6 / +75 | 1 / +24 | 1 / +24 | 1 / +24 | 1 / +24 | 1 / +24 | +0 | +0 | +0 |
| ZIL | 10 / -23 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | +0 | +0 | +0 |

### The parts of H1b, per coin, two months (fills / $): pull at p50 hold only, under-water block only, both

| coin | v2 n / $ | pull p50 only n / $ | block only n / $ | H1b n / $ |
|---|---|---|---|---|
| 4 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| ACT | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| AGT | 23 / +51 | 23 / +51 | 16 / -126 | 16 / -126 |
| AIN | 55 / +130 | 55 / +129 | 42 / +152 | 42 / +152 |
| AIOT | 2 / +27 | 2 / +27 | 1 / +2 | 1 / +2 |
| AKE | 5 / +186 | 5 / +119 | 3 / +63 | 3 / +50 |
| ARC | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| ARIA | 2 / +17 | 2 / +17 | 1 / +2 | 1 / +2 |
| ASR | 1 / +4 | 1 / +4 | 1 / +4 | 1 / +4 |
| BLESS | 1 / +2 | 1 / +2 | 1 / +2 | 1 / +2 |
| BR | 17 / +382 | 17 / +382 | 13 / +254 | 13 / +254 |
| BTR | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| BULLA | 11 / +116 | 11 / +116 | 9 / +41 | 9 / +41 |
| C | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| EPIC | 2 / +27 | 2 / +27 | 2 / +27 | 2 / +27 |
| ESPORTS | 2 / +14 | 2 / +14 | 2 / +14 | 2 / +14 |
| FHE | 2 / +4 | 2 / +4 | 1 / -1 | 1 / -1 |
| GTC | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| HANA | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| HEI | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| HEMI | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| HMSTR | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| ICNT | 7 / -29 | 7 / -29 | 4 / +16 | 4 / +16 |
| IRYS | 12 / +586 | 12 / +586 | 8 / +388 | 8 / +388 |
| LIGHT | 3 / -45 | 3 / -45 | 3 / -45 | 3 / -45 |
| LSK | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| LUMIA | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| LYN | 14 / +97 | 14 / +97 | 9 / +29 | 9 / +29 |
| MYX | 1 / -2 | 1 / -2 | 1 / -2 | 1 / -2 |
| NIL | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| ONE | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| PIXEL | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| PLAY | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| PORTAL | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| POWER | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| PROM | 1 / -4 | 1 / -4 | 1 / -4 | 1 / -4 |
| PTB | 6 / -33 | 6 / -33 | 5 / -22 | 5 / -22 |
| Q | 31 / -5 | 32 / -17 | 21 / -3 | 21 / -8 |
| RESOLV | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| SCR | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| SOPH | 1 / +6 | 1 / +6 | 1 / +6 | 1 / +6 |
| SYN | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| TLM | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| TOWNS | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| TRUTH | 7 / +83 | 7 / +83 | 5 / +50 | 5 / +50 |
| TST | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| UAI | 17 / -113 | 17 / -113 | 14 / -129 | 14 / -129 |
| UB | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| USELESS | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| VELVET | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| XNY | 1 / +10 | 1 / +10 | 1 / +10 | 1 / +10 |
| ZEREBRO | 1 / +24 | 1 / +24 | 1 / +24 | 1 / +24 |
| ZIL | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

### What the under-water state can separate: the v2 fills of the named coins by the stack at their decision time (two months)

Under water = at the decision time (the fill time minus 4 ms) the coin has an open same-side position and the sum of the returns of the open same-side positions, marked to the last print before the decision, is negative (the v2 stack; the tape alive is not split out). 'H1b not filled' = the same fill (coin, side, rung, entry time) is not taken by H1b; 'winning' = the v2 $ of the fill is positive.

| coin | open stack under water | v2 n / $ | of them winning (v2 $ > 0) | H1b not filled: n, v2 $ | not filled and winning |
|---|---|---|---|---|---|
| AGT | no | 15 / -119 | 5 | 0, +0 | 0 |
| AGT | yes | 8 / +171 | 6 | 7, +178 | 6 |
| AIN | no | 37 / +91 | 26 | 0, +0 | 0 |
| AIN | yes | 18 / +39 | 11 | 15, +17 | 8 |
| AKE | no | 3 / +63 | 3 | 0, +0 | 0 |
| AKE | yes | 2 / +123 | 2 | 2, +123 | 2 |
| BR | no | 13 / +254 | 13 | 0, +0 | 0 |
| BR | yes | 4 / +127 | 4 | 4, +127 | 4 |
| ICNT | no | 4 / +16 | 3 | 0, +0 | 0 |
| ICNT | yes | 3 / -45 | 0 | 3, -45 | 0 |
| LYN | no | 10 / +44 | 8 | 1, +15 | 1 |
| LYN | yes | 4 / +52 | 2 | 4, +52 | 2 |
| UAI | no | 13 / -130 | 9 | 0, +0 | 0 |
| UAI | yes | 4 / +17 | 3 | 3, +16 | 2 |

### The coins of the H1 reading (AGT, AKE, BR, LYN, UAI, AIN, ICNT) by the life of the burst of each v2 fill (two months)

fast = the tape faded within 30 s of the fill; mid = 30 s – 2 min; alive = still alive after 2 min or never faded in the tape. 'Kept' = the same fill (coin, side, rung, entry time) exists under the variant; 'v2 $ → H1b $' is its $ before and after.

| coin | burst life of the v2 fill | v2 n / $ | H1 stored: n kept, v2 $ → H1 $ | H1 stored not filled: n, v2 $ | H1b: n kept, v2 $ → H1b $ | H1b not filled: n, v2 $ | H1b-age: n kept, v2 $ → $ | H1b-age not filled: n, v2 $ | pulled exits H1b / H1b-age |
|---|---|---|---|---|---|---|---|---|---|
| AGT | alive_gt2min_or_never | 15 / +55 | 6, -57 → -57 | 9, +112 | 10, -113 → -113 | 5, +169 | 15, +55 → +55 | 0, +0 | 0 / 0 |
| AGT | fast_le30s | 2 / -18 | 1, -7 → -7 | 1, -11 | 1, -7 → -7 | 1, -11 | 2, -18 → -18 | 0, +0 | 0 / 0 |
| AGT | mid_30s_2min | 6 / +13 | 5, -6 → -6 | 1, +20 | 5, -6 → -6 | 1, +20 | 6, +13 → +13 | 0, +0 | 0 / 0 |
| AIN | alive_gt2min_or_never | 33 / -120 | 23, -16 → -18 | 10, -104 | 24, +11 → +11 | 9, -132 | 33, -120 → -121 | 0, +0 | 0 / 1 |
| AIN | fast_le30s | 6 / +16 | 6, +16 → +16 | 0, +0 | 6, +16 → +16 | 0, +0 | 6, +16 → +16 | 0, +0 | 0 / 0 |
| AIN | mid_30s_2min | 16 / +234 | 10, +85 → +85 | 6, +149 | 10, +85 → +85 | 6, +149 | 16, +234 → +234 | 0, +0 | 0 / 0 |
| AKE | alive_gt2min_or_never | 3 / +134 | 1, +12 → +12 | 2, +123 | 1, +12 → +7 | 2, +123 | 3, +134 → +76 | 0, +0 | 1 / 3 |
| AKE | mid_30s_2min | 2 / +51 | 2, +51 → +51 | 0, +0 | 2, +51 → +43 | 0, +0 | 2, +51 → +43 | 0, +0 | 1 / 1 |
| BR | alive_gt2min_or_never | 10 / +208 | 8, +161 → +161 | 2, +47 | 9, +186 → +186 | 1, +22 | 10, +208 → +208 | 0, +0 | 0 / 0 |
| BR | mid_30s_2min | 7 / +174 | 4, +69 → +69 | 3, +105 | 4, +69 → +69 | 3, +105 | 7, +174 → +174 | 0, +0 | 0 / 0 |
| ICNT | alive_gt2min_or_never | 4 / -74 | 2, -39 → -39 | 2, -35 | 1, -30 → -30 | 3, -45 | 4, -74 → -74 | 0, +0 | 0 / 0 |
| ICNT | mid_30s_2min | 3 / +46 | 2, +32 → +32 | 1, +14 | 3, +46 → +46 | 0, +0 | 3, +46 → +46 | 0, +0 | 0 / 0 |
| LYN | alive_gt2min_or_never | 5 / -23 | 3, -18 → -18 | 2, -6 | 3, -18 → -18 | 2, -6 | 3, -18 → -18 | 2, -6 | 0 / 0 |
| LYN | fast_le30s | 2 / +21 | 2, +21 → +21 | 0, +0 | 2, +21 → +21 | 0, +0 | 2, +21 → +21 | 0, +0 | 0 / 0 |
| LYN | mid_30s_2min | 7 / +99 | 3, +26 → +26 | 4, +73 | 4, +26 → +26 | 3, +73 | 7, +99 → +99 | 0, +0 | 0 / 0 |
| UAI | alive_gt2min_or_never | 10 / -260 | 5, -103 → -103 | 5, -157 | 8, -231 → -231 | 2, -29 | 10, -260 → -260 | 0, +0 | 0 / 0 |
| UAI | fast_le30s | 1 / +1 | 1, +1 → +1 | 0, +0 | 1, +1 → +1 | 0, +0 | 1, +1 → +1 | 0, +0 | 0 / 0 |
| UAI | mid_30s_2min | 6 / +146 | 4, +87 → +87 | 2, +58 | 5, +101 → +101 | 1, +45 | 6, +146 → +146 | 0, +0 | 0 / 0 |

### The coins of the H1 reading (AGT, AKE, BR, LYN, UAI, AIN, ICNT) by the life of the burst of each v2 fill (14.10 – 13.11)

fast = the tape faded within 30 s of the fill; mid = 30 s – 2 min; alive = still alive after 2 min or never faded in the tape. 'Kept' = the same fill (coin, side, rung, entry time) exists under the variant; 'v2 $ → H1b $' is its $ before and after.

| coin | burst life of the v2 fill | v2 n / $ | H1 stored: n kept, v2 $ → H1 $ | H1 stored not filled: n, v2 $ | H1b: n kept, v2 $ → H1b $ | H1b not filled: n, v2 $ | H1b-age: n kept, v2 $ → $ | H1b-age not filled: n, v2 $ | pulled exits H1b / H1b-age |
|---|---|---|---|---|---|---|---|---|---|
| AGT | alive_gt2min_or_never | 15 / +55 | 6, -57 → -57 | 9, +112 | 10, -113 → -113 | 5, +169 | 15, +55 → +55 | 0, +0 | 0 / 0 |
| AGT | fast_le30s | 2 / -18 | 1, -7 → -7 | 1, -11 | 1, -7 → -7 | 1, -11 | 2, -18 → -18 | 0, +0 | 0 / 0 |
| AGT | mid_30s_2min | 6 / +13 | 5, -6 → -6 | 1, +20 | 5, -6 → -6 | 1, +20 | 6, +13 → +13 | 0, +0 | 0 / 0 |
| AIN | alive_gt2min_or_never | 23 / -154 | 15, -22 → -22 | 8, -132 | 15, -2 → -2 | 8, -152 | 23, -154 → -155 | 0, +0 | 0 / 1 |
| AIN | fast_le30s | 6 / +16 | 6, +16 → +16 | 0, +0 | 6, +16 → +16 | 0, +0 | 6, +16 → +16 | 0, +0 | 0 / 0 |
| AIN | mid_30s_2min | 12 / +93 | 8, +42 → +42 | 4, +50 | 8, +42 → +42 | 4, +50 | 12, +93 → +93 | 0, +0 | 0 / 0 |
| ICNT | alive_gt2min_or_never | 4 / -74 | 2, -39 → -39 | 2, -35 | 1, -30 → -30 | 3, -45 | 4, -74 → -74 | 0, +0 | 0 / 0 |
| ICNT | mid_30s_2min | 3 / +46 | 2, +32 → +32 | 1, +14 | 3, +46 → +46 | 0, +0 | 3, +46 → +46 | 0, +0 | 0 / 0 |
| UAI | alive_gt2min_or_never | 4 / -499 | 2, -184 → -184 | 2, -315 | 3, -355 → -355 | 1, -145 | 4, -499 → -499 | 0, +0 | 0 / 0 |
| UAI | fast_le30s | 1 / +1 | 1, +1 → +1 | 0, +0 | 1, +1 → +1 | 0, +0 | 1, +1 → +1 | 0, +0 | 0 / 0 |
| UAI | mid_30s_2min | 3 / +68 | 2, +24 → +24 | 1, +45 | 2, +24 → +24 | 1, +45 | 3, +68 → +68 | 0, +0 | 0 / 0 |

