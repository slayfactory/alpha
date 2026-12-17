# TK-1125 H9 — a same-side stack cap on h6c: the H1 block and a cap of 2 / 3 / 5 open positions of a side (executor, 18.12.2026)

**Result (seen data, a description, nothing registered, no critic record; label: direction).** On h6c the cap of **3 open positions of a side** is the variant that fits the thesis best in dollars: UAI's month loss −1 469 → −605 $ (the drawdown $ 1 569 → 667, losses in a row 10 → 4) while AIN keeps +894 of +980 $ (−9 %), BULLA +172 of +201 $ (−15 %), AGT +129 of +119 $ (+9 %). **In % of the capital the UAI drawdown does not fall (31.4 → 33.3 % in the month): the cap cuts the loss and the capital together (5 000 → 2 000 $), and the worst fill stays −33.5 %.** Every row below is one coin, no pooled sum, no average.

Owner words: «Какая просадка на каждой монете … Макс убыток … Сколько лоссов подряд» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?»
Thesis (brief): on h6c (leg-speed depth, own floor, no rung rule), a same-side stack cap cuts the UAI-type drawdown without cutting AIN, BULLA or AGT; the cap is decided per coin in the moment: H1's block until the tape fades, or a cap on the open rungs of a side. **Reading: partly. In $ — at cap 3 AIN −9 %, BULLA −15 %, AGT +9 % and UAI's loss cut by 59 %; in % of the capital (capital = the most positions open at once × 500 $) — not kept: the drawdown % of UAI, PTB and Q does not fall (PTB 12.3 → 18.4, Q 10.9 → 15.9 at cap 3).**

## The one caveat that changes the decision

**UAI's whole drawdown is one burst, and no fill-triggered cap can touch its first part.** On 2026-11-08 01:20:35 UTC a long burst filled rungs 0–3 (0.5, 1, 1.5, 2 × V) **in the same millisecond** (the stack at the decision: 0 open each; the cancel needs 4 ms), 24.6 s later rungs 4–8 (3, 4, 6, 8, 12 × V; 4 open), 158 s later rung 9 (16 × V; 9 open). All ten closed at the live centre 650–808 s later at −21.9 … −33.5 % of the position (−2 191 … −3 353 bps), −1 569 $ together = the month's whole UAI drawdown and the 10 losses in a row. The cap leaves rungs 0–3 (−667 $) and removes the later six (−902 $ at cap 2 / 3; at cap 5 only rung 9, −110 $: four are open, five fire together). So the cap shrinks the money at risk and the losing run, not the loss per dollar of the stack that fires first: **the worst fill (−33.5 % UAI, −13.4 % PTB, −19.0 % Q) is the same in every variant** — a cap does not limit one position's loss; that is the exit's job (rule a has no stop).

## Per coin — the month 14.10–13.11.2026 and the two months 14.09–13.11.2026

Capital = the most positions open at one moment (both sides) × 500 $; net and drawdown in % of that capital (the running realised $ by exit time, start 0); worst fill = in % of its own 500-$ position; losses in a row = the longest run of fills with net < 0 in the order of exit. The 8 coins with the largest h6c drawdown of the period + AIN, BULLA, AGT; **all 40 coins: `tables-last-month.md`, `tables-last-2-months.md`, `risk-*.csv`** (h6c numbers of the brief reproduced: UAI −29.4 / 31.4 / 10 / −33.5, PTB drawdown 12.3, Q 10.9 / −19.0, AIN +19.6 / 1.3).

### 14.10 – 13.11.2026

| coin | variant | fills | net $ | capital $ | net % | drawdown $ | drawdown % | worst fill % | losses in a row |
|---|---|---|---|---|---|---|---|---|---|
| UAIUSDT | h6c | 38 | -1469 | 5000 | -29.4 | 1569 | 31.4 | -33.5 | 10 |
| UAIUSDT | h6c+H1 | 27 | -646 | 2000 | -32.3 | 676 | 33.8 | -33.5 | 4 |
| UAIUSDT | cap2 | 29 | -600 | 2000 | -30.0 | 667 | 33.3 | -33.5 | 4 |
| UAIUSDT | cap3 | 30 | -605 | 2000 | -30.3 | 667 | 33.3 | -33.5 | 4 |
| UAIUSDT | cap5 | 37 | -1360 | 4500 | -30.2 | 1459 | 32.4 | -33.5 | 9 |
| PTBUSDT | h6c | 23 | -265 | 2500 | -10.6 | 309 | 12.3 | -13.4 | 6 |
| PTBUSDT | h6c+H1 | 19 | -78 | 1000 | -7.8 | 120 | 12.0 | -13.4 | 2 |
| PTBUSDT | cap2 | 20 | -190 | 1000 | -19.0 | 223 | 22.3 | -13.4 | 4 |
| PTBUSDT | cap3 | 21 | -243 | 1500 | -16.2 | 276 | 18.4 | -13.4 | 5 |
| PTBUSDT | cap5 | 23 | -265 | 2500 | -10.6 | 309 | 12.3 | -13.4 | 6 |
| QUSDT | h6c | 98 | +110 | 4000 | +2.8 | 437 | 10.9 | -19.0 | 9 |
| QUSDT | h6c+H1 | 53 | -85 | 2000 | -4.3 | 210 | 10.5 | -19.0 | 4 |
| QUSDT | cap2 | 70 | -58 | 2500 | -2.3 | 349 | 13.9 | -19.0 | 5 |
| QUSDT | cap3 | 81 | +16 | 2500 | +0.6 | 397 | 15.9 | -19.0 | 6 |
| QUSDT | cap5 | 93 | +15 | 3000 | +0.5 | 499 | 16.6 | -19.0 | 9 |
| IRYSUSDT | h6c | 23 | +45 | 2000 | +2.2 | 162 | 8.1 | -8.3 | 4 |
| IRYSUSDT | h6c+H1 | 4 | +26 | 1000 | +2.6 | 5 | 0.5 | -1.0 | 1 |
| IRYSUSDT | cap2 | 19 | +43 | 1500 | +2.8 | 148 | 9.9 | -8.3 | 5 |
| IRYSUSDT | cap3 | 22 | +23 | 2000 | +1.1 | 184 | 9.2 | -8.3 | 7 |
| IRYSUSDT | cap5 | 23 | +45 | 2000 | +2.2 | 162 | 8.1 | -8.3 | 4 |
| AGTUSDT | h6c | 47 | +119 | 3000 | +4.0 | 135 | 4.5 | -7.1 | 4 |
| AGTUSDT | h6c+H1 | 38 | +50 | 3000 | +1.7 | 123 | 4.1 | -7.1 | 3 |
| AGTUSDT | cap2 | 39 | +51 | 3000 | +1.7 | 123 | 4.1 | -7.1 | 3 |
| AGTUSDT | cap3 | 45 | +129 | 3000 | +4.3 | 110 | 3.7 | -7.1 | 3 |
| AGTUSDT | cap5 | 47 | +119 | 3000 | +4.0 | 135 | 4.5 | -7.1 | 4 |
| ICNTUSDT | h6c | 15 | -35 | 3000 | -1.2 | 104 | 3.5 | -6.1 | 6 |
| ICNTUSDT | h6c+H1 | 10 | +39 | 1000 | +3.9 | 31 | 3.1 | -6.1 | 1 |
| ICNTUSDT | cap2 | 12 | -7 | 1500 | -0.4 | 76 | 5.1 | -6.1 | 3 |
| ICNTUSDT | cap3 | 12 | -7 | 1500 | -0.4 | 76 | 5.1 | -6.1 | 3 |
| ICNTUSDT | cap5 | 14 | -29 | 2500 | -1.2 | 98 | 3.9 | -6.1 | 5 |
| LIGHTUSDT | h6c | 4 | -61 | 2000 | -3.0 | 61 | 3.0 | -3.0 | 4 |
| LIGHTUSDT | h6c+H1 | 4 | -61 | 2000 | -3.0 | 61 | 3.0 | -3.0 | 4 |
| LIGHTUSDT | cap2 | 4 | -61 | 2000 | -3.0 | 61 | 3.0 | -3.0 | 4 |
| LIGHTUSDT | cap3 | 4 | -61 | 2000 | -3.0 | 61 | 3.0 | -3.0 | 4 |
| LIGHTUSDT | cap5 | 4 | -61 | 2000 | -3.0 | 61 | 3.0 | -3.0 | 4 |
| ARIAUSDT | h6c | 143 | +141 | 3000 | +4.7 | 85 | 2.8 | -5.6 | 4 |
| ARIAUSDT | h6c+H1 | 112 | +91 | 2000 | +4.6 | 65 | 3.3 | -5.6 | 5 |
| ARIAUSDT | cap2 | 122 | +70 | 2000 | +3.5 | 86 | 4.3 | -5.6 | 5 |
| ARIAUSDT | cap3 | 137 | +121 | 2000 | +6.0 | 85 | 4.2 | -5.6 | 5 |
| ARIAUSDT | cap5 | 143 | +141 | 3000 | +4.7 | 85 | 2.8 | -5.6 | 4 |
| AINUSDT | h6c | 165 | +980 | 5000 | +19.6 | 65 | 1.3 | -7.5 | 9 |
| AINUSDT | h6c+H1 | 110 | +524 | 2500 | +21.0 | 62 | 2.5 | -7.5 | 5 |
| AINUSDT | cap2 | 133 | +835 | 2500 | +33.4 | 64 | 2.6 | -7.5 | 5 |
| AINUSDT | cap3 | 145 | +894 | 2500 | +35.8 | 65 | 2.6 | -7.5 | 5 |
| AINUSDT | cap5 | 155 | +952 | 3000 | +31.7 | 65 | 2.2 | -7.5 | 6 |
| BULLAUSDT | h6c | 43 | +201 | 2500 | +8.0 | 41 | 1.6 | -4.4 | 3 |
| BULLAUSDT | h6c+H1 | 32 | +67 | 1500 | +4.5 | 43 | 2.9 | -4.4 | 4 |
| BULLAUSDT | cap2 | 40 | +172 | 2000 | +8.6 | 53 | 2.7 | -4.4 | 3 |
| BULLAUSDT | cap3 | 40 | +172 | 2000 | +8.6 | 53 | 2.7 | -4.4 | 3 |
| BULLAUSDT | cap5 | 43 | +201 | 2500 | +8.0 | 41 | 1.6 | -4.4 | 3 |

### 14.09 – 13.11.2026

| coin | variant | fills | net $ | capital $ | net % | drawdown $ | drawdown % | worst fill % | losses in a row |
|---|---|---|---|---|---|---|---|---|---|
| UAIUSDT | h6c | 53 | -1157 | 5000 | -23.1 | 1569 | 31.4 | -33.5 | 10 |
| UAIUSDT | h6c+H1 | 33 | -580 | 2000 | -29.0 | 676 | 33.8 | -33.5 | 4 |
| UAIUSDT | cap2 | 40 | -385 | 2000 | -19.3 | 667 | 33.3 | -33.5 | 4 |
| UAIUSDT | cap3 | 45 | -293 | 3000 | -9.8 | 667 | 22.2 | -33.5 | 4 |
| UAIUSDT | cap5 | 52 | -1048 | 4500 | -23.3 | 1459 | 32.4 | -33.5 | 9 |
| PTBUSDT | h6c | 24 | -247 | 2500 | -9.9 | 309 | 12.3 | -13.4 | 6 |
| PTBUSDT | h6c+H1 | 20 | -61 | 1000 | -6.1 | 120 | 12.0 | -13.4 | 2 |
| PTBUSDT | cap2 | 21 | -173 | 1000 | -17.3 | 223 | 22.3 | -13.4 | 4 |
| PTBUSDT | cap3 | 22 | -226 | 1500 | -15.0 | 276 | 18.4 | -13.4 | 5 |
| PTBUSDT | cap5 | 24 | -247 | 2500 | -9.9 | 309 | 12.3 | -13.4 | 6 |
| QUSDT | h6c | 98 | +110 | 4000 | +2.8 | 437 | 10.9 | -19.0 | 9 |
| QUSDT | h6c+H1 | 53 | -85 | 2000 | -4.3 | 210 | 10.5 | -19.0 | 4 |
| QUSDT | cap2 | 70 | -58 | 2500 | -2.3 | 349 | 13.9 | -19.0 | 5 |
| QUSDT | cap3 | 81 | +16 | 2500 | +0.6 | 397 | 15.9 | -19.0 | 6 |
| QUSDT | cap5 | 93 | +15 | 3000 | +0.5 | 499 | 16.6 | -19.0 | 9 |
| AINUSDT | h6c | 242 | +750 | 5000 | +15.0 | 481 | 9.6 | -14.7 | 9 |
| AINUSDT | h6c+H1 | 162 | +464 | 2500 | +18.6 | 258 | 10.3 | -14.7 | 5 |
| AINUSDT | cap2 | 193 | +768 | 2500 | +30.7 | 280 | 11.2 | -14.7 | 6 |
| AINUSDT | cap3 | 211 | +689 | 2500 | +27.5 | 425 | 17.0 | -14.7 | 6 |
| AINUSDT | cap5 | 228 | +694 | 3000 | +23.1 | 494 | 16.5 | -14.7 | 8 |
| IRYSUSDT | h6c | 23 | +45 | 2000 | +2.2 | 162 | 8.1 | -8.3 | 4 |
| IRYSUSDT | h6c+H1 | 4 | +26 | 1000 | +2.6 | 5 | 0.5 | -1.0 | 1 |
| IRYSUSDT | cap2 | 19 | +43 | 1500 | +2.8 | 148 | 9.9 | -8.3 | 5 |
| IRYSUSDT | cap3 | 22 | +23 | 2000 | +1.1 | 184 | 9.2 | -8.3 | 7 |
| IRYSUSDT | cap5 | 23 | +45 | 2000 | +2.2 | 162 | 8.1 | -8.3 | 4 |
| AGTUSDT | h6c | 47 | +119 | 3000 | +4.0 | 135 | 4.5 | -7.1 | 4 |
| AGTUSDT | h6c+H1 | 38 | +50 | 3000 | +1.7 | 123 | 4.1 | -7.1 | 3 |
| AGTUSDT | cap2 | 39 | +51 | 3000 | +1.7 | 123 | 4.1 | -7.1 | 3 |
| AGTUSDT | cap3 | 45 | +129 | 3000 | +4.3 | 110 | 3.7 | -7.1 | 3 |
| AGTUSDT | cap5 | 47 | +119 | 3000 | +4.0 | 135 | 4.5 | -7.1 | 4 |
| MYXUSDT | h6c | 3 | -56 | 1500 | -3.7 | 56 | 3.7 | -4.9 | 3 |
| MYXUSDT | h6c+H1 | 1 | -24 | 500 | -4.9 | 24 | 4.9 | -4.9 | 1 |
| MYXUSDT | cap2 | 2 | -43 | 1000 | -4.3 | 43 | 4.3 | -4.9 | 2 |
| MYXUSDT | cap3 | 3 | -56 | 1500 | -3.7 | 56 | 3.7 | -4.9 | 3 |
| MYXUSDT | cap5 | 3 | -56 | 1500 | -3.7 | 56 | 3.7 | -4.9 | 3 |
| ICNTUSDT | h6c | 15 | -35 | 3000 | -1.2 | 104 | 3.5 | -6.1 | 6 |
| ICNTUSDT | h6c+H1 | 10 | +39 | 1000 | +3.9 | 31 | 3.1 | -6.1 | 1 |
| ICNTUSDT | cap2 | 12 | -7 | 1500 | -0.4 | 76 | 5.1 | -6.1 | 3 |
| ICNTUSDT | cap3 | 12 | -7 | 1500 | -0.4 | 76 | 5.1 | -6.1 | 3 |
| ICNTUSDT | cap5 | 14 | -29 | 2500 | -1.2 | 98 | 3.9 | -6.1 | 5 |
| BULLAUSDT | h6c | 47 | +235 | 2500 | +9.4 | 41 | 1.6 | -4.4 | 3 |
| BULLAUSDT | h6c+H1 | 36 | +101 | 1500 | +6.7 | 43 | 2.9 | -4.4 | 4 |
| BULLAUSDT | cap2 | 44 | +206 | 2000 | +10.3 | 53 | 2.7 | -4.4 | 3 |
| BULLAUSDT | cap3 | 44 | +206 | 2000 | +10.3 | 53 | 2.7 | -4.4 | 3 |
| BULLAUSDT | cap5 | 47 | +235 | 2500 | +9.4 | 41 | 1.6 | -4.4 | 3 |

**Counts of coin rows against h6c** (`counts-*.md`; a count of rows, not a sum of $): drawdown % lower / equal / higher — month: H1 block 5 / 15 / 6, cap 2 1 / 15 / 10, cap 3 1 / 16 / 9, cap 5 0 / 22 / 4 (26 coins with an h6c fill); two months: H1 block 6 / 23 / 11, cap 2 3 / 25 / 12, cap 3 2 / 29 / 9, cap 5 0 / 36 / 4 (40 coins). Net % higher / equal / lower — month: H1 6 / 6 / 14, cap 3 5 / 17 / 4; two months: H1 8 / 15 / 17, cap 3 7 / 27 / 6.

## What each rule does, coin by coin

- **H1 block (until the tape fades) on h6c is the blunt one.** UAI −1 469 → −646 $, but AIN +980 → +524, BULLA +201 → +67, AGT +119 → +50 (the month): it keeps one position per burst and side, so it removes the stack that pays on AIN. over all windows 93 of AIN's candidates were blocked (`blocked-candidates-by-coin.csv`).
- **Cap 5 changes almost nothing** (UAI −109 $, AIN −28, AGT 0, BULLA 0): the first cluster is already ≤ 4–5 positions; 4 coins have a higher drawdown %.
- **Cap 2 / cap 3 cut the second wave.** Fills of h6c that the cap did not take, with their h6c $ (month, `vs-h6c-*.csv`): UAI 8 fills −864 $ (cap 3; cap 2: 9, −869), AIN 20 fills +85 (cap 2: 32, +144), BULLA 3 fills +29, AGT 2 fills −10 (cap 2: 8 fills +68), PTB 2 fills −22 (cap 2: 3, −74), Q 17 fills +94 (cap 2: 28, +168). **No fill was added** by a re-armed rung on any coin for the caps (`added_n` 0 in both periods) — the capped variants are subsets of h6c; the H1 block does add some (up to 6 a coin in the month, 10 in two months).
- **Where a coin's h6c money sits by the stack at the decision** (`stack-h6c-last-month.csv`; fills with 0 / 1 / 2–4 / 5+ same-side positions already open, n and $): UAI 24 / −638, 5 / +38, 8 / −760, 1 / −110; PTB 17 / −85, 3 / −106, 3 / −74, 0; AIN 104 / +557, 29 / +278, 22 / +116, 10 / +28; BULLA 31 / +59, 9 / +112, 3 / +29, 0; AGT 33 / +36, 6 / +16, 8 / +68, 0; **Q 49 / −46, 21 / −12, 23 / +72, 5 / +96 — the deep stack pays on Q and a cap costs it (cap 3: +110 → +16 $)**. So the depth at which the stack stops paying differs by coin (UAI and PTB lose from the second fill on, AIN and Q pay all the way up) — a common cap number is the part of H9 that is not per coin.
- **Cost of cap 3 over the two months, per coin, in $ against h6c** (`risk-last-2-months.csv`): AKE −114, BR −105, Q −94, LYN −77, AIN −61, BULLA −29, TRUTH −24, IRYS −22; ARIA −21, ONE −15; UAI +864, ICNT +28, PTB +22, AGT +10; 14 of the 40 coins differ, the other 26 are 0 (no fill taken away).

## What was run

Machinery of h6c unchanged — the h6 depth (rung j × V_10 beyond the 10-s extreme, j = 0.5 … 16, 10 rungs a side, gate 1-s ≥ 1.5 σ, the coin's OWN floor, no rung rule, exit at the live Kalman centre, 500 $, maker 1.4 / taker 3.5 bps, 4 ms), the frozen windows of v2, walk-forward, tape only up to the decision. The new kernel `wick_h9_kernel.machines7` is `wick_burst_kernel.machines4` restructured as an event merge over the 2 × 10 rungs (as H1 / H1b did for the fixed-σ rungs) so that the rungs of a side can be coupled: the rung scan is the body of `machines4` for one rung, the exit is `exit_trade3` with the same arguments.

Five variants on the same windows in one pass (settings written to the fills): **130 = h6c reproduced**, 131 = h6c + the H1 block as landed (a fill opens a block from te + 4 ms until the coin's 10-s tape has faded below 3 × its own mean; a rung inside the block is re-armed fresh at the fade second; the block is carried across the windows of a coin), **132 / 133 / 134 = h6c + a cap of 2 / 3 / 5**: a candidate fill of a side at te is not taken when at td = te − 4 ms the coin already has the cap or more positions of that side open (filled by td, closed after td; the earlier windows of the coin included); the rung is armed fresh at the next grid second (a new touch is needed). Fills inside the cancel delay stand, so a cluster that fires in one millisecond can exceed the cap (UAI: 4 positions at cap 2 and 3). The caps 2 / 3 / 5 were chosen before the run («pick 2–3 caps»), the same number for every coin; the stack they read is the coin's own.

**Checks before reading.** Variant 130 reproduces the stored h6c fills (`h6-fills.csv.gz`, setting 13) on every coin: 3 907 / 3 907 fills, none only on either side, max |net difference| 0.0 bps, max |exit time difference| 0 ms (`reconcile.csv`); the 3-coin smoke before it (UAI, AIN, BULLA) matched 506 / 506. Unit tests `test_wick_h9.py` 6 / 6 (no block + no cap = `machines4` fill by fill for 4 entry variants × 2 floors × 3 seeds; the cap is never exceeded at a decision and `n_open` is recounted from the output; the H1 block with a tape that never fades leaves only the fills inside the cancel delay; the risk metrics of a hand-made coin; a close and an open at the same ms do not overlap). The risk definitions reproduce the brief's four h6c coins to the printed digit.

## Looks (counted, nothing corrected)

One headline row (h6c) beside four new rows (H1 block, caps 2, 3, 5); one fade reference (the landed H1: mean, 3 ×, 10 s); two periods read from one run; a 3-coin smoke and one full run, none thrown away. No prior registration: a description on seen days.

## Not done, caveats

- The unopened window 14.11–13.12.2026 was not run. UAI's drawdown is **one burst** (8 Nov): «cap 3 cuts UAI by 59 %» is one episode; AIN, BULLA, AGT, Q rest on 43–165 fills a month.
- The cap number is common to all coins; a per-coin cap (the depth at which the coin's own earlier stack fills stopped paying, walk-forward) was not run.
- A cap that limits the resting orders (arm at most K rungs, the deeper ones when a position closes) would also limit the same-millisecond cluster; not run (it changes the h6c idea of «as many limits as the ladder has»).
- The % columns use the variant's own capital: a cap lowers the denominator, so net % rises (AIN +19.6 → +35.8) and drawdown % can rise while the drawdown $ falls (PTB $ 309 → 276, % 12.3 → 18.4). Read the $ and % columns together.
- A fill counts 500 $, no queue position, no capacity check; entries by UTC date; the layer's per-coin $ come from the 2-month period.

## Trades-tab layer `wk-h9` (cap 3)

997 fills (entries 14.09–13.11.2026, 40 coins) of variant 133 exported by `wick_trades_export.py --layers h9` from the run dir `h9-stack-cap`: per-coin `h9_usd` reconciled to the cent before any write (max |page − csv| = 0.000000000 $), $ to the cent 997 / 997, page sum = stored $ 997 / 997 (Σ $ 2 374.42, the page check, not a result), a tape print at the exact entry and exit ms 997 / 997; export 60 s (`export.log`). The layer is one variant; the fills of all five are in `fills.csv.gz` (settings 130–134).
**Published.** Before publishing the live `TR_RUNS` was read from the served `trades.js` (18 entries: base … h7, wk-h8; VERSION 20:34 UTC; `live-tr-runs-before-publish.txt`); the app was published with the same 18 + `wk-h9` (`publish.sh --no-restart` from `2749fa75f`, md5 of all 20 files = the SHA); afterwards the served `TR_RUNS` has 19 entries, every one kept in the same order, and `data/runs/wk-h9`, `wk-h8`, `wk-h6c`, `wk-h6`, `wk-h5`, `wk-h4`, `wk-h7` answer 200 (`#trades/wk-h9/0`). Master moved (H8 landed) after the publish: the branch merged it, the registry (`wick_page_layers.json`, `wick_trades_export.LAYERS`, `LAYER_ORDER`, `App.tsx` `TR_RUNS`) = master + h9, and the app tree of the merge equals the published one.

## Wall

Run (five variants, 103 coins, 34 043 windows, 17 089 fills) **358 s on 4 shards** of a shared srv (load 6–9 of 8 cores, the H8 run beside; base: the h6 run 232 s on 6 shards — 1.5×, five variants in one pass instead of one setting; the decoded-tape cache, one feature build per window for all variants); smoke 67 s (3 coins, with the numba compile); aggregation 12 s; layer export 60 s; tests 24 s.

## Next

1. A per-coin cap walk-forward: the depth at which the coin's EARLIER stack fills (same side, n open ≥ k) stopped paying in sum, from its own closed fills only (the table `stack-h6c-*.csv` shows the signal: UAI and PTB lose from the 2nd fill, AIN, BULLA, AGT, Q pay) — run on the same windows; the unopened window 14.11–13.12.2026 after registration.
2. The first cluster (UAI rungs 0–3 in one millisecond, −33.5 %) is outside any cap: a per-coin limit on the resting rungs (arm the K nearest, the deeper ones after a position closes) and an exit that cuts one position at the coin's own adverse excursion (the H1b Next 1) are the two levers on the worst fill.
3. The PTB and Q readings (the cap raises the drawdown %) — check whether a cap by the money open at once ($ per coin, not the count) keeps the % flat.

## Files

`fills.csv.gz` (all five variants, settings 130–134, columns of the h6c fills + `n_open` = the same-side positions open at the decision), `risk-last-month.csv`, `risk-last-2-months.csv` (coin × variant: fills, usd, max_open, capital, net_pct, dd_usd, dd_pct, worst_pct, worst_cap, max_loss_run), `tables-*.md` (every coin, the h6c-drawdown order), `key-coins-*.md`, `counts-*.md`, `vs-h6c-*.csv` (fills of h6c a variant did not take / added, their $), `stack-h6c-*.csv`, `blocked-candidates-by-coin.csv` (candidates blocked by the fade block / the cap, per coin and variant), `reconcile.csv`, `run.log`, `export.log`, `live-tr-runs-before-publish.txt`. Code: `tools/p42/tk1125/wick_h9.py` (run), `wick_h9_kernel.py`, `wick_h9_agg.py` (tables, layer), `wick_h9_risk.py` (the metrics), `run_wick_h9.sh`, `test_wick_h9.py`.

## Pre-check

`test_wick_h9.py` 6 passed; with `test_wick_trades.py`, `test_wick_h6c.py`, `test_wick_page.py`: 30 passed, 1 failed — `test_wick_page.py::test_specs_are_complete_and_titles_russian` (`h2` has no `arm_ref`; the same on master). `python tools/kb.py check`: 1 077 cards, 0 errors.
