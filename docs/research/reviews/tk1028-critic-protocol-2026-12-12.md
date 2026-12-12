# TK-1028 — critic of the protocol (stage 1, before the run), 12.12.2026

Object: `kb/task/TK-1028/prereg.md` = Chronicle PS-1375 (immutable), journal L-944, card `kb/task/TK-1028.md`, branch `worktree-agent-aa6fedbd5453975a7` @ c670e81ce. Context read: `kb/task/TK-1026/data/report.md` + `trades.csv`, `kb/task/TK-1024/data/rr.md`, `docs/research/VESSELS.md` §6, `RULEBOOK.md` §2–§5, `CRITICAL-THINKING.md` §2.

**Verdict: FIX** (13 lines below; all go in as Amendment 1 — `chron.py psec add --amends PS-1375` + an «Amendment 1» section appended to `prereg.md`, the original lines are not edited). One question goes to the owner through the coordinator (F2); **the launch does not wait for his answer** — all readings are pre-registered and printed side by side, so nothing is chosen after the look.

Owner (12.12, verbatim): «При стопе 4-8% у нас практически никогда не будет достигать риск реварт того значение, которое позволит стратегии жить нормальной жизнью.» · «можно было понимать сразу, что монеты действительно ходят в минус больше, чем в плюс, и наблюдается асимметрия в хвосте».

## 1. Framing check — every condition he never said

| term in the protocol | his / ours | changes the object of his words? | action |
|---|---|---|---|
| «стоп 4–8 %» → S ∈ {4; 5; 6; 8} | his range, our grid | no, but 7 is inside his range and missing while 25 and 30 are in | F7: add S 7 (and T 7) |
| «стратегии» → a single-lot fixed bracket held up to 24 h on the base entries | **ours** | **yes**: his sentence is about the strategy (the engine: ladder, lot 2, seconds-to-minutes lives); a 24 h swing bracket is another strategy | F1: the map is a development direction, not the test of his word; relabel H1 and the m_B labels |
| «риск реварт» → planned T/S and realized avg win / abs(avg loss) | **ours**, decisive | yes: on the engine at S 4–8 this realized ratio reads **2,2–2,5** (it folds the many −0,12 % small minuses into the loss), while avg win / abs(avg stop) reads **0,15–0,29** (TK-1024 `rr.md`, D-K0N pooled, measured). The definition flips the answer | F3 |
| «нормальной жизнью» → net > 0 after costs in both years | **ours**, decisive | **yes**: by this definition the engine at S 4–8 already lives — Σ P&L 16 months +73,6 / +73,1 / +83,8 / +80,6 % at S 4 / 5 / 6 / 8 against +50,5 % at the base 2,5, plus in both years in every cell (TK-1024 `rr.md` C-K0N, measured). His sentence says it does not. So our definition cannot be his | F2: question to him; three readings pre-registered |
| «достигать» → P(T first) at T ≥ S | ours, fits | no | — |
| Block B = T ≥ S | ours (planned R:R ≥ 1) | decides the H1 label | rows S 4–8 printed whole anyway; the T < S part of these rows is the engine's own shape (outsider, kept, see Development) |
| 24 h cap | **ours** (inherited from TK-1026's descriptive window) | decisive for which pairs resolve; the engine's trades live seconds to minutes | F8: add 1 h beside 4 h and 24 h |
| single lot at the lot-0 fill, p = 1 | ours, named | not for the ORDER of touches (a price event); yes for money | accepted as the map model; money = model only |
| twin = same coin, random time in the calendar month | ours | decides the label «выше близнеца» | F9: add a local twin beside |
| region ≥ 6 side-connected PP cells | ours | decides the region labels | F6: measured null instead of the «quarter by luck» guess |
| fees VIP 3 maker 1,4 / taker 3,5 bp | his (В-269) | — | — |
| funding not modelled | ours (omission) | flatters wide S | F5 |
| no liquidation at position = deposit | ours (omission) | **yes** at S ≥ ~90 % and S = ∞ | F4 |
| «монеты ходят в минус больше … асимметрия в хвосте» → a prior only | his | no | — |

Where his word already stands (measured, seen data, TK-1024 `rr.md`): at S 4–8 the engine's avg win is +0,62 … +0,70 %, avg win / abs(avg stop) 0,15–0,29, trades reaching +1 R: 1 of 612 at S 4, 0 at S 5–8. Read as «a win never pays for a stop», his sentence is **true+ on the engine** — by construction of the ladder (take 8 averages 5,82 % < S 6, half the lot on the ladder), and net is still > 0. The map does not re-test that; it asks the next question: is the cause the entries or the exit?

## 2. The executor's open questions

1. **Single-lot bracket vs the engine (8-take ladder, p = 3).** Accepted for the map: who is touched first is a property of the price path, not of the lot. Money stays «model» and never enters the ledger; the engine stage is D3. p = 1 is the headline (В-274); no p = 3 row (a leverage row, only on his request).
2. **«Нормальной жизнью» = net > 0 in both years, a 6-cell region.** Ours, and contradicted by the measured engine (§1) → F2.
3. **The blind bar (±0,5 … 0,7 % per trade).** The arithmetic holds: per-trade sd ≈ 5,5–6 % at T = S = 6 → 90 % half-width 0,5–0,6 %, × 1,3 for day clustering ≈ 0,65–0,8 % (guess, arithmetic). At p = 1 that is several pp a month — the sign of a wide cell is blind; reading shape and region is right. But the region rule is not a guard against luck (F6).
4. **Gate tolerances.** G0 byte-equal, G3 kernel = loop, G4 counts: right. G1 90 % / 2 bp and G2 95 % let 4 of 42 stops miss silently — the misses would sit on the gap trades the wide cells are about → F10.
5. **Twin type.** The month-random twin is the honest «entries by price alone» null for the ORDER, but for 24 h holds on coins that pump for days it mixes quiet days of the month → a weak null for the label «выше близнеца». Keep it, add a local twin (F9); the state-matched twin stays D1.

## 3. The other attacks

- **Trial count.** 1 280 map reads of one pass (headline 256), engine-cell counter unchanged at 194 — correct. After F7–F9 the count grows (18 × 18 = 324 cells a map; V4, T2, T3 maps): recount in §9 of the amendment. Holm / DSR as info columns only — right (В-282).
- **Reading without crowning (В-282).** The map is printed whole, no best cell is named, the card quotes a region as a range — right. Two leaks of crowning: the money label by the **median** cell (line 104) and the m_B label naming «his word holds» (line 103). F1, F13.
- **Do the data see the object?** Yes: aggTrades in ms see every level touch; the tick store is proven (no re-verification). Same-ms ties → stop first is conservative; a tie needs a move of S + T ≥ 1,5 % inside one ms, so «ties n» should print ≈ 0 — if it does not, that is a data finding to look at. A take print inside the stop's 4 ms latency is not credited — conservative (the take is a resting order and would fill first); count it as its own line beside ties.
- **Look-ahead in the entry set.** None found. The 615 rows are the engine's first-come rows; `fc` depends on the exits of EARLIER trades (past at entry), not on the trade's own future; incomplete windows are dropped by data availability, not by outcome. Name in the data sheet: the set is conditioned on the 2,5 % engine regime (cooling, stop-pause after its stops) — a 24 h bracket engine would see a somewhat different set. The twin's random time may fall after our entry — it is a null, fine.
- **Fees and slip.** VIP 3 by order type, 1 bp slip, 4 ms — rigid and right at $500. Funding and liquidation are not (F4, F5).
- **2025 vs 2026.** Per year, pooled extra, both ways — right. 2025 = 5 months and holds 6 of the 8 trades whose raw 24 h MAE ≥ 90 % (F4): the 2025 wide-S cells rest on a handful of names; print every cell also without those 8 trades.
- **24 h hold.** Ours (§1); 4 h is in; 1 h is the step toward the engine's own life (F8).

## 4. Two axes (RULEBOOK §4, В-264)

Placed before the run, by what the protocol as written could claim:
- A «живая область» at wide S or S = ∞ would risk **false+**: liquidation is missing (the (∞, ∞) corner's mean raw 24 h end moves −0,07 → −0,57 % per trade before costs once the 8 trades past +90 % are cut at −100 %, measured on `kb/task/TK-1026/data/trades.csv`, liquidation level guessed at +90 %) — larger than the bar's ±0,5–0,7; funding omitted on the very pumps; correlated cells counted as independent luck.
- «m_B = 0 → his word holds at this definition» would be a **true− claimed on an object he did not name** (framed, ours): his word is about the engine, already true+ there by construction (§1).
- After the fixes the honest ceiling of this map is a **lead** (descriptive, found on seen data, model money): it can say where on (T, S) the order of touches tilts in our favour beyond the twin, and send corners to D3. That is the cell it should claim; a label, not a closure.

## 5. FIX list (file:line → change; all as Amendment 1, PS-1375 untouched)

- **F1** `kb/task/TK-1028/prereg.md:30`, `:103`, `:105`; `kb/task/TK-1028.md:15` → H1 is «ours: his word extended to fixed single-lot brackets», not «his». His word on the engine is quoted as measured (TK-1024 `rr.md`: avg win / abs(avg stop) 0,15–0,29 at S 4–8, +1 R reached by ≤ 1 trade, by construction of the ladder). m_B = 0 label → «no fixed 24 h single-lot bracket with S 4–8 and T ≥ S pays in both years (model)»; never «his word holds / is shown wrong».
- **F2** `prereg.md:20`, `:103`–`:105` → «нормальная жизнь» = three readings, pre-registered now, all printed, none headline until his answer: (a) ours — E > 0 in both years; (b) R:R — avg win / abs(avg stop-first loss) ≥ 1 and E > 0 in both years; (c) money — model month % ≥ the base (+3,05 · +3,25) in both years. Question to the owner through the coordinator, before the run, verbatim: «"Жить нормальной жизнью" при стопе 4–8 % — это (а) просто плюс в оба года, (б) средний профит не меньше среднего стопа, или (в) месяц не ниже нынешней базы ≈ 3 % депозита? Сейчас движок при стопе 4–8 % в плюсе оба года (за 16 мес +73…+84 % против +50 % на стопе 2,5), но средний профит — 0,15–0,29 среднего стопа.» His answer picks the headline; if it comes after the run, it is written as a deviation (В-157), the three readings are already printed.
- **F3** `prereg.md:68` → add per cell avg win / abs(avg stop-first loss) and mean R = E / S; the mixed avg win / abs(avg loss) stays as a side column with a note that it folds small minuses into the loss.
- **F4** `prereg.md:43`, `:46`, `:50`, `:95` → liquidation at 1x: position = deposit, no leverage → the short is liquidated at the first print ≥ e × 1,90 (headline, guess for the maintenance margin; side row e × 1,95), loss −100 % of the deposit plus fee; S = ∞ means «stop = liquidation». Same for the twin. The capacity read marks a wipe and ends the account at that trade (no sum of simple % past −100 %). Print every cell also without the 8 trades with raw 24 h MAE ≥ 90 % (HIPPO 373, BSB 262 and 94, ALPINE 173, GIGGLE 116, B2 103, PIPPIN 98, FHE 92).
- **F5** `prereg.md:49` → model funding: rate × c/e at each stamp crossed while open (short receives a positive rate), from the engine's own funding rows (`<SYM>/funding.csv` → `.b42` / `.m42` funding rows, `src/breakout/data.rs:332`); print per cell funding n · Σ. «Up to 3 stamps» is wrong where Binance shortens the interval to 1–4 h, and those are the pumping coins of the S tail — the omission is not a bound, it flatters the wide S cells.
- **F6** `prereg.md:90`, `:102`, `:103` → the «quarter of cells by luck» guess assumes independent cells; neighbouring cells share most trades, so one lucky year paints a whole block. Replace by measured nulls: (a) the 3 twin draws as 3 separate maps of the same n (same coins, same months) — region sizes and m_B per draw; (b) region persistence = the share of the 4 000 day-block draws in which every cell of the region stays PP in both years. Labels unchanged; these two numbers print beside every region and replace «expected by chance».
- **F7** `prereg.md:31`, `:50` → add S 7 and T 7 (his range 4–8; zero cost, two more levels of the same pass); block B = S ∈ {4; 5; 6; 7; 8} × finite T ≥ S, recount its cells.
- **F8** `prereg.md:51`–`:60` → add V4 = 1 h horizon (last print before ent + 1 h, same pass) and its twin row; the 24 h cap is ours.
- **F9** `prereg.md:38`, `:59` → add T2 = local twin: same coin, a random time a ∈ [ent − 72 h; ent − 25 h] (window ends before our entry, no overlap with our path, same regime of the coin), 3 draws, seed 1028; the label «выше близнеца» is printed against both twins. Cost ≈ +1 845 windows ≈ +5 min (TK-1026 rate).
- **F10** `prereg.md:77`, `:78` → G1 / G2: every miss gets a cause class; a miss where the model fills earlier or at a better price than the engine (in the model's favour) fails the gate unless a named engine event explains it (reprice, cancel).
- **F11** `prereg.md:7` → «at stop 6 % no trade reached +1 R» is by construction of the ladder (take 8 mean 5,82 % < 6 %, half the lot on it); say so in the thesis — it is not evidence about the entries.
- **F12** `prereg.md:48` → print «take inside the stop latency n» as its own line beside «ties n».
- **F13** `prereg.md:104` → the money label of a region by its weakest cell (min in both years) with the max beside, not by the median cell; «cross-model, not comparable at the decimal» stays in the label.
- Also: `prereg.md:84` (§9) recount after F7–F9; `kb/task/TK-1028.md` «Weak points» gets liquidation and funding until F4 / F5 land.

## 6. Development (relayed uncut)

What part works and why: the instrument is right — one pass that stores the first-passage tick of every level answers the whole (T, S) grid at once, the twin is in the same pass, the map is printed whole with no winner, G0 ties it byte-for-byte to TK-1026 and G1 / G2 tie the fill rules to the engine. It is the cheapest way to ask «entries or exit?» about his sentence.

Next variants (none cut, outsiders kept):
1. **Lower-left calibration toward the engine:** the cells T 0,5–2 × S 1–3 at 1 h are where the engine lives; how close a single fixed bracket gets to the base shows how much of the base is the ladder and lot 2 (feeds D3 / D4).
2. **The outsider inside his rows:** S 4–8 with T < S (T 1–3) — high WR, low R:R, the engine's real shape; it stays on the map and gets read with the same labels, not dropped because it is outside B.
3. **State split pre-registered now (H-371 lead, seen data):** the map for the third of trades on coins that moved ≥ 35 % in the 24 h before entry vs the rest — if the order of touches tilts only there, that is D2 (a bracket chosen in the moment).
4. **Far take + insurance stop:** T 6–15 with S 20–30 and a 1 h / 4 h time exit — the ledger's «far take + insurance stop» lever (+1,3 … +2,3 pp a month, TK-1024) seen as one bracket; read beside the liquidation-capped corner.
5. **Path-dependent extensions (D4):** breakeven after T / 2, partial take then stop to entry — the ladder as a family of brackets.
6. **Horizon curve (D5):** 30 min / 1 h / 4 h / 24 h as one curve per cell; 72 h only for the far-tail names.
7. **Unseen days (D6)** 14.11–10.12.2026 for any region found here — on the owner's word only.

The count that decides the next step: Amendment 1 (≈ 30 min to write) → the one pass on srv ≈ 10–15 min with F7–F9 → the map with three «нормальная жизнь» readings side by side.
