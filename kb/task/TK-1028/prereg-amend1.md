# TK-1028 Amendment 1 to PS-1375 — the 13 fixes of the protocol critic (written 12.12.2026 BEFORE the run; the original PS-1375 is not edited)

Critic record: `docs/research/reviews/tk1028-critic-protocol-2026-12-12.md` (a9fb68dc5), verdict FIX, 13 lines F1–F13. This section amends the lines it names; every other line of PS-1375 (`kb/task/TK-1028/prereg.md`) stands. Reading frame unchanged: В-282 (a map of directions, no cell crowned, only the measurement rigid). Owner words quoted verbatim in § A2. What the owner means by «нормальной жизнью» is being asked through the coordinator; the run does NOT wait for the answer (all readings are fixed below and printed side by side; an answer after the run is a deviation, В-157, never a relabel).

## A1 — F1: the object is not the engine; H1 and the block labels reworded (replaces PS-1375 §4, §12 B-labels)

- **H1′ (ours, an extension of his word):** no FIXED 24 h single-lot bracket with S 4–8 % and T ≥ S pays in both years (model). **H2′:** some such bracket does. His word is about the strategy (the engine: 8-take ladder, lot 2, lives of seconds to minutes) — a different object, already measured (TK-1024 `kb/task/TK-1024/data/rr.md`, K0N, S 4 / 5 / 6 / 8 at M 2): avg win / abs(avg stop) 0,32 · 0,25 · 0,19 · 0,14 (2025) and 0,27 · 0,23 · 0,20 · 0,15 (2026), trades reaching +1 R: 1 in 2025 at S 4, none otherwise. Read as «a win never pays for a stop» his sentence is true on the engine, by construction of the ladder (F11 below); the map does not re-test it, it asks whether entries or exit are the cause.
- **Block B** = S ∈ {4; 5; 6; 7; 8} × finite T ≥ S (7 added, A7): 11 + 10 + 9 + 8 + 7 = **45 cells**.
- m_B labels (model, found on these data): m_B = 0 → «no fixed 24 h single-lot bracket with S 4–8 and T ≥ S pays in both years (model; says nothing about the engine)»; 1 ≤ m_B < 6 → «isolated plus cells, no region»; a region of ≥ 6 cells with ≥ 2 cells in B → «a living bracket region reaches S 4–8 % (model, found on these data)» with the twin labels of A9. The phrases «his word holds» / «his word is shown wrong» are never used.

## A2 — F2: «нормальная жизнь» = three readings, all printed, none the headline

Owner (12.12, verbatim): «При стопе 4-8% у нас практически никогда не будет достигать риск реварт того значение, которое позволит стратегии жить нормальной жизнью.» The phrase has no number; by our net > 0 reading the engine at S 4–8 already lives (TK-1024 `rr.md` C-K0N: Σ 16 months ≈ +73 … +84 % at S 4 / 5 / 6 / 8 against +50,5 % at 2,5, plus in both years), so our reading cannot be his. Three readings, each a cell set PP_x with its own regions (§ A6):
- **(a) money:** E_2025 > 0 and E_2026 > 0 (the PS-1375 «PP»).
- **(b) risk:reward:** (a) AND avg win / abs(avg stop-first loss) ≥ 1 in both years (stop-first = stop + liquidation exits; a cell with no stop-first trade does not meet (b)).
- **(c) month level:** model month % ≥ the engine base (+3,05 · +3,25 pp a month, K0N + e 2025 · 2026, TK-1024 stored cell; cross-model, not comparable at the decimal) in both years.
The coordinator asks him; the question text is the critic's (F2 of the record). The report prints the three readings in three columns; no headline until his answer.

## A3 — F3: the ratio columns

Per cell and year: **avg win / abs(avg stop-first loss)** (the TK-1024 `rr.md` «avg win / abs(avg stop)» column), **mean R = E / S** (S finite), and the mixed avg win / abs(avg loss) (losses = stop-first + losing time exits) as a side column with the note «folds the small minuses into the loss».

## A4 — F4: liquidation at 1x (replaces the PS-1375 §6 «not modelled» omission of it)

Position = deposit, no leverage: a short is liquidated at the first print ≥ **e × 1,90** (headline V0; guess for the maintenance margin — a real 1x isolated short sits near 1,95–1,99, so 1,90 is the conservative side), side row **e × 1,95** (V5). Exit order by ms: liquidation, stop trigger, take (equal ms: the most adverse first, L > S > T). A stop whose fill ms is ≥ the liquidation trigger ms (tL ≤ fill ms; includes a fill print ≥ the liquidation level) is a liquidation. Liquidation net = −(1 + entry fee 3,5 bp) of the position (= the deposit), no exit fee. **S = ∞ means «stop = liquidation».** Applies to the twins. The capacity read (§ 11) ends the account at the FIRST liquidation (trades after it are not taken, no sum of simple % past −100 %), marks the cell «wiped <date>» and keeps the full month count for the month %. **Wild set X8** = base trades with raw 24 h MAE ≥ 90 % (the critic lists 8: HIPPO 373, BSB 262 and 94, ALPINE 173, GIGGLE 116, B2 103, PIPPIN 98, FHE 92; the pass prints the number found): every base cell is printed also without X8.

## A5 — F5: funding from the engine's own rows (replaces the PS-1375 §6 funding line)

Source = the engine's funding rows: the merged store `/data/bars/m42/<SYM>.m42` (rows `(abs_min, rate_e8, mark_e8)`, the file the window caches reference; format `tools/p42/bars42.py`). A stamp is paid when **ent < stamp ms < exit ms** (the engine's `settle.rs` rule); a short receives `rate × mark / e` (fraction of the position at e; positive rate = receipt). Coverage was probed before this amendment (measured): the engine has rows for 2025-08 … 2025-12 and 2026-09 … 2026-11 (4 stamps in 2026-08) and NONE for 2026-01 … 2026-08 — the engine itself settles those 8 months with zero funding; the 24 h windows of the base trades hold 7,5 stamps on average (the «up to 3» of PS-1375 was wrong: 4 h / 1 h intervals on the pumping coins). So V0 uses the engine's rows (zero where it has none, as the engine does) and **prints the coverage per month and per cell «funding n trades with ≥ 1 stamp · Σ»** plus E without funding; no REST pull is made (new data, not the engine's): development branch D7. New gate **G5**: for the base trades in covered months the set of trades with ≥ 1 model stamp in (ent, ext) equals the set with a non-zero engine funding column, signs agree in ≥ 99 %.

## A6 — F6: measured nulls replace the «quarter by luck» guess (replaces PS-1375 §10 last bullet, §12 region/B counts)

The guess assumed independent cells; neighbouring cells share most trades, so one lucky year paints a block. Two measured numbers print beside every region of the base (each reading a / b / c) and replace «expected by chance»: **(a)** the 3 draws of the month twin T0 as three separate maps of the same size (~610 rows, same coins, same months): region sizes (≥ 6 cells, per reading) and m_B per draw; **(b) region persistence** = the share of the 4 000 day-block draws (one draw set shared by all cells, the two years resampled independently) in which EVERY cell of the region is plus in both years. Labels unchanged.

## A7 — F7: S 7 and T 7 added

Grid: T ∈ {0,5; 1; 1,5; 2; 3; 4; 5; 6; **7**; 8; 10; 12; 15; 20; 25; 30; ∞} × S ∈ {1; 1,5; 2; 2,5; 3; 4; 5; 6; **7**; 8; 10; 12; 15; 20; 25; 30; ∞} = **17 × 17 = 289 cells** (the critic's «18 × 18 = 324» is not reproducible: the original 16 plus the one level 7 give 17); the finite part for regions is 16 × 16.

## A8 — F8: the 1 h horizon

**V4 = 1 h horizon** (time exit at the last print before ent + 1 h, same pass, same costs) and its twin **T3** (the month twin at 1 h). V1 (4 h) stays. The 24 h cap remains the headline and is ours.

## A9 — F9: the local twin T2

T2 = same coin, a random time a uniform in **[ent − 72 h, ent − 25 h]** (the window [a, a + 24 h) ends ≥ 1 h before our entry: no overlap with our path, the coin's own regime), 3 draws per trade, seed 1028, up to 6 tries, entry = first print at / after a (within 10 min) with 1 bp adverse slip, own horizons from a; draws skipped (coin listed less than 25 h before, tick gap) are counted and printed (a bias toward older coins, named). ΔE and the label «выше близнеца» are printed against T0 and T2 separately: **«выше обоих близнецов»** (ΔE > 0 in both years against both), «выше одного» (names which), «не выше» (= «плюс, не отличим от волатильности» for a plus cell). Cost ≈ +1 845 windows ≈ +5 min.

## A10 — F10: tighter G1 / G2

The thresholds of PS-1375 G1 (≥ 90 % fill ms, ≥ 90 % within 2 bp) and G2 (≥ 95 % take fill ms) stay as MINIMA; added: every miss gets a cause class from a closed list {engine reprice / cancel / later place · equal-ms print order · arrival-latency rule · lot-2 reference of the stop level · other}; **a miss in the model's favour (the model fills earlier, or at a better price for the short, than the engine) fails the gate unless a named engine event explains it**; an «other» in the model's favour stops the reading. G2 reads all take events of `short-orders.csv` (place ms and price), not the reduced `ev_tape` rows.

## A11 — F11: the thesis line

«At stop 6 % no trade reached +1 R» (PS-1375 §1) is a consequence of the engine's ladder (the 8th take averages 5,82 % < 6 %, half the lot sits on the ladder); it is NOT evidence about the entries.

## A12 — F12: a second counter beside ties

Printed per cell: **ties n** (equal ms of take-through and stop trigger; expected ≈ 0, a non-zero number is a data finding to look at) and **take inside the stop latency n** (stop trigger first, a take-through print after it but not after the stop fill; not credited, conservative).

## A13 — F13: the money label by the weakest cell (replaces PS-1375 §12 «median cell»)

A region's money label = the **min** over its cells of the model month % in both years against the engine base (+3,05 · +3,25), the **max** beside: «region ≥ base level» only if the min of every year is ≥ the base; else «region below base level (min a · max b)». «Cross-model, not comparable at the decimal» stays in the label.

## A14 — added by the critic's development path 3: the state split is stored now

The pass stores per base trade `pre24` = the coin's move from the first print at / after ent − 24 h (within 10 min) to the entry fill, in % of that print, signed. A DESCRIPTIVE split of V0 at |pre24| ≥ 35 % against the rest (the H-371 cut, found on seen data; our definition may differ from the TK-1001 feature) is printed with the same labels; it is «found after the look», never a lead, its own prereg is needed to develop it.

## A15 — recount, cost, items named from the record

- **Variants (all one pass):** V0 headline (24 h, strict take, liquidation 1,90, funding on, VIP 3 no rebate) · V1 4 h · V4 1 h · V2 take at touch · V3 rebate on (maker 1,26 / taker 3,15 bp) · V5 liquidation 1,95 · X8 (V0 without the wild set) · T0 / T1 / T3 month twin at 24 h / 4 h / 1 h · T2 local twin 24 h · state split (2 subsets of V0). **Map-cell reads: 13 × 289 = 3 757; headline 289.** The engine-cell counter stays at 194. Holm / DSR remain info columns for region cells only.
- **Data-sheet line:** the 615 rows are conditioned on the engine's 2,5 % regime (cooling, stop-pause after its stops); a 24 h bracket engine would see a somewhat different set.
- **Cost:** pass ≈ 626 + 1 831 (T0) + ≈ 1 845 (T2) 24 h windows + 615 small `pre24` reads ≈ 10–15 min, one python on srv, `systemd-run --unit=tk1028-pass -p MemoryMax=40G`; report stage on srv, minutes.
- **Card:** «Weak points» gets liquidation and funding coverage. The critic's development paths go into the card uncut.
- **Development branch D7 (new):** funding for 2026-01 … 2026-08 from Binance REST history (as `tools/p42/tk904/fund25.py` did for 2025), read beside V0.

## Deviations

(filled in along the way)
