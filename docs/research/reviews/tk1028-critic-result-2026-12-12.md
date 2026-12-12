# TK-1028 — critic of the RESULT (stage 2), 12.12.2026

Object: branch `worktree-agent-aa6fedbd5453975a7` @ 705eb829f — `kb/task/TK-1028/report.md`, `kb/task/TK-1028.md`, `kb/task/TK-1028/data/` (`cells.csv`, `vessels.csv`, `eng_ref.json`, `top3.txt`, `maps.md`), Chronicle L-945 (protocol PS-1375, amendments PS-1376 / PS-1377), code `tools/p42/tk1028/fp_report.py`. Earlier record: `tk1028-critic-protocol-2026-12-12.md`. Every number below is read from those files or recomputed from them (scripts in the critic's scratchpad, not committed); «guess» = arithmetic, not measured.

**Verdict: FIX** — the measurement holds (gates G0–G5 pass, fills reconciled 42 / 42 and 322 / 322, no overlap, no fill optimism). The sentences over it do not: the money headline compares objects of different risk, «mostly scale» is wrong by arithmetic, the pre-registered E intervals were computed and never printed, and the headline cell was chosen after the look. Nothing about this map reaches the owner as money until R1–R8 land.

Owner (verbatim): «При стопе 4-8% у нас практически никогда не будет достигать риск реварт того значение, которое позволит стратегии жить нормальной жизнью.» · «либо вытягивание прибыли длинной / либо сокращение длинного убытка … ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков».

## 1. The coordinator's question: +30 pp a month against the engine's ≈ +3 — units, overlap or fill optimism?

None of the three. It is the size of each trade.
- **Units and overlap: correct.** S 6 × T 10, 2026: 248 of 367 trades taken first-come, ONE position at a time (the 119 others are skipped while a trade is open). Wins 128 × +7,85 = +1 005 %, stops and tails 112 × −5,98 = −670 %, small minuses 8 × −0,64 = −5 % → +330 % over 11 months = **+30,0 pp a month = +1,33 % per taken trade × 22,5 trades a month** (recomputed from `vessels.csv`, matches). No overlapping positions, no p = 3.
- **Fill optimism: none.** V2 (take filled on touch) equals V0 (strictly through) to two decimals in every cell shown; G2 matched the engine's take fills 322 / 322 under the strict rule; the stop fill rule X matched 42 / 42 engine stops in ms and price.
- **What it is:** each bracket trade puts the whole deposit at risk for up to 24 h with a −6 % stop: its average stop-first loss is −6,05 / −5,98 % of the deposit against the engine's average stop −1,48 / −1,62 % — **about 4× the risk per trade**. The +30 is the engine-sized edge multiplied by that risk, plus a real 2026 effect (§3).
- **Risk-equal reading (measured, same `report.metrics` function):** Sharpe of the bracket exceeds the engine's (2,35 / 2,98) in BOTH years in **1 of 289 cells** (S 6 × T 1; §4). S 6 × T 10: Sharpe 1,4 / 3,2 — below the engine in 2025, about equal in 2026; DD 63 / 64 pp of the deposit; перехай 40 / 75 days against the engine's 40 / 49 (worse in 2026). Scaled linearly to the engine's stop size (× 0,245 / 0,271, guess) S 6 × T 10 is ≈ +3,6 / +8,1 pp a month — one year at the engine level, one above.

## 2. «The gap to the engine base is mostly scale» — wrong by arithmetic

The engine's lot 0 is about half of its position (TK-1024 `rr.md` §C: a stop with lot 2 unfilled costs ≈ S / 2 of the deposit; R_dep −0,59 against R_fill −1,03). So the scale difference is **≤ 2×**. The per-trade gap is **19×**: engine +0,08 % of the deposit per trade (Σ +50,5 % / 615), bracket S 6 × T 10 2026 +1,82 % per trade. After the 2× of scale, ≈ 10× is left — carried by the 24 h hold and the far take (wins +7,85 % against the engine's +0,43 %) and by 4× the stop size. The sentence in the report (`report.md:5`), the card (`TK-1028.md:31`) and the weak points must say that.

## 3. What the map does show — the 2025 / 2026 split, funding, the trial count

- **The order of touches tilts toward the take on these entries (measured, seen data).** ΔE against the month twin T0 > 0 in both years in 239 of 256 cells; at S 6 × T 4 P(T first) 61 / 70 % against the twin's 51 / 48 % (report §7). The twins have E > 0 in both years in 0 of 256 cells — random shorts on these coins lose (they drift up), so ΔE is partly the twin's minus.
- **The local twin T2 is a pre-pump window** (the coin 72–25 h before a breakdown): T2 E at S 6 × T 10 2026 is −1,56 % per trade against T0 −0,36. ΔE against T2 (254 of 256) is inflated by that; T0 is the null to quote.
- **The effect is a 2026 effect.** 2026: E +0,61 … +1,82 at S 6 × T 2–10, holds without the top 3 (+1,75 at S 6 × T 10), without the best month (+1,71) and the best coin (+1,73). 2025: E +0,08 … +0,35 at the same cells; without the best month S 6 × T 4 is **−0,07**, S 6 × T 10 +0,14, S 4 × T 10 +0,02 (`top3.txt`). Read on 2026, checked on 2025: the sign holds, the size does not — 2025 is chance-sized. Cause not counted; one thesis (guess): the K0N entry filters were picked on 16 months of which 11 are 2026. The engine base itself is equal in both years (+3,05 / +3,20), so the year gap belongs to the 24 h path, not to the entry count.
- **Intervals are missing.** The protocol (PS-1375 §7, §11) requires E and ΔE with the 90 % day-block interval. `fp_report.py:288–306` computes them (`Edraw`) and never writes them out (`cells.csv` has no interval column, the report quotes the arithmetic guess ±0,5–0,7). Arithmetic guess for S 6 × T 10 (per-trade sd ≈ 7 %, × 1,3 for clustering): 2025 [−0,6; +1,3], 2026 [+1,0; +2,6] — the printed numbers must replace this.
- **Funding.** Measured where it exists: in 2025 shorts PAY — at S 6 × T 10 194 of 247 trades cross a stamp, E falls 0,436 → 0,353 (−0,08 per trade), S 8 × T 10 −0,11, S 6 × T 4 −0,04 (20–40 % of the 2025 E at T 2–10). 2026 is blind for 01–08 (57 of 367 trades carry funding at S 6 × T 10). At the 2025 rate the blind months would cost ≈ −0,06 … −0,09 per trade over the year (guess) — not the 2026 sign, ≈ −1,5 … −2 pp a month in the capacity read. A REST pull exists in the repo pattern (`tools/p42/tk904/fund25.py`, D7); until then every pp a month of 2026 carries the bound.
- **Trial count.** 13 × 289 = 3 757 map reads, one pass, regions by the pre-registered rule — honest. But the reference cells of §2.1 and the headline («S 6–8 × T 2–12», «S 6 × T 10» as the first number) were **not pre-registered** (`prereg*.md` names no such cell; A13 orders a region to be quoted by its min and max): they are chosen after the look, best-looking of 289. Holm / DSR info columns for region cells (PS-1375 §9) are not printed.

## 4. His vessels, his words, by year (pp a month of the deposit, capacity read V0, wins · small minuses · stops-and-tails = NET; all 289 cells × variants in `data/vessels.csv`)

2025 (engine base 11,5 · −2,5 · −5,9 = +3,05):

| S \ T | 1 | 2 | 3 | 4 | 6 | 8 | 10 | 15 | 20 |
|---|---|---|---|---|---|---|---|---|---|
| 2,5 | 35·0·−32 = 3,3 | 53·0·−52 = 0,7 | 65·0·−63 = 1,9 | 72·0·−65 = 7,2 | 76·−0,2·−70 = 6,0 | 84·−0,2·−64 = 19,9 | 82·−0,2·−64 = 17,3 | 74·−0,2·−62 = 12,1 | 60·−0,2·−64 = −4,3 |
| 4 | 39·0·−30 = 8,9 | 61·0·−60 = 1,0 | 76·0·−76 = 0,4 | 84·0·−84 = 0,1 | 91·−0,2·−92 = −0,4 | 106·−0,3·−81 = 24,8 | 106·−0,5·−78 = 27,1 | 92·−0,3·−78 = 14,6 | 76·−0,3·−79 = −3,4 |
| 5 | 40·0·−27 = 13,5 | 65·0·−61 = 4,0 | 82·0·−76 = 6,1 | 93·0·−83 = 10,6 | 108·−0,3·−89 = 18,8 | 106·−0,7·−86 = 20,0 | 101·−1,0·−82 = 17,5 | 91·−0,3·−84 = 6,5 | 63·−0,3·−83 = −20,5 (wiped) |
| 6 | 40·0·−28 = 12,4 | 67·0·−62 = 5,4 | 83·0·−80 = 3,3 | 97·0·−90 = 7,6 | 110·−0,7·−94 = 15,3 | 109·−1,2·−93 = 14,5 | 106·−1,4·−90 = 14,6 | 101·−0,7·−92 = 8,8 | 81·−0,7·−97 = −16,8 |
| 7 | 40·0·−31 = 8,7 | 68·0·−65 = 3,1 | 86·0·−83 = 2,8 | 100·0·−93 = 7,2 | 112·−0,5·−98 = 14,1 | 109·−1,3·−98 = 9,9 | 108·−1,6·−94 = 11,9 | 101·−1,4·−100 = −0,4 | 99·−0,9·−100 = −1,9 |
| 8 | 40·0·−29 = 11,7 | 69·0·−64 = 5,0 | 88·0·−81 = 6,9 | 103·0·−89 = 13,9 | 111·−0,7·−101 = 9,1 | 111·−1,5·−98 = 11,8 | 109·−1,8·−91 = 16,4 | 97·−1,1·−102 = −6,7 | 94·−0,6·−103 = −9,4 |

2026 (engine base 8,0 · −1,5 · −3,2 = +3,20):

| S \ T | 1 | 2 | 3 | 4 | 6 | 8 | 10 | 15 | 20 |
|---|---|---|---|---|---|---|---|---|---|
| 2,5 | 24·0·−19 = 5,1 | 41·0·−30 = 10,3 | 53·0·−37 = 15,9 | 59·0·−41 = 17,8 | 62·0·−48 = 14,3 | 63·0·−51 = 12,1 | 69·0·−50 = 18,5 | 59·0·−50 = 8,9 | 61·0·−49 = 11,6 |
| 4 | 27·0·−19 = 7,2 | 47·0·−33 = 13,2 | 60·0·−43 = 17,4 | 69·0·−48 = 21,4 | 73·−0,1·−57 = 15,9 | 73·−0,2·−61 = 11,2 | 79·−0,2·−62 = 17,6 | 70·−0,1·−62 = 7,4 | 73·−0,1·−61 = 11,4 |
| 5 | 27·−0,1·−19 = 8,4 | 48·−0,1·−34 = 14,6 | 63·−0,1·−44 = 19,3 | 75·−0,1·−48 = 27,1 | 82·−0,3·−56 = 25,1 | 83·−0,4·−63 = 20,0 | 86·−0,4·−63 = 23,1 | 77·−0,6·−65 = 11,0 | 78·−0,6·−64 = 13,7 |
| 6 | 28·−0,1·−17 = 10,8 | 51·−0,1·−31 = 19,2 | 67·−0,2·−42 = 25,0 | 80·−0,2·−47 = 32,8 | 88·−0,4·−56 = 31,5 | 89·−0,5·−61 = 27,5 | 91·−0,5·−61 = 30,0 | 81·−0,7·−65 = 14,7 | 82·−0,7·−64 = 17,3 |
| 7 | 28·−0,1·−18 = 9,6 | 51·−0,1·−32 = 19,1 | 68·−0,2·−43 = 24,9 | 81·−0,2·−49 = 31,3 | 89·−0,4·−59 = 29,2 | 90·−0,5·−66 = 24,1 | 92·−0,5·−64 = 27,2 | 81·−0,4·−69 = 11,5 | 82·−0,4·−69 = 12,2 |
| 8 | 28·−0,1·−19 = 9,2 | 51·−0,1·−33 = 18,9 | 68·−0,2·−44 = 24,8 | 81·−0,3·−49 = 32,2 | 90·−0,7·−58 = 31,6 | 91·−0,8·−66 = 24,6 | 92·−0,8·−64 = 28,1 | 82·−0,8·−70 = 11,9 | 82·−0,8·−69 = 12,2 |

Every pp here is at ≈ 4× the engine's risk per trade (§1). Read in his words:
- **«вытягивание прибыли длинной»** works on these entries: at S 6 the avg win goes +0,94 (T 1) → +7,85 % (T 10), wins +40 → +106 pp (2025), +28 → +91 (2026). The engine's ladder never gets there (avg win +0,43 … +0,69). The price is paid in the long loss, almost 1 : 1 in 2025 (wins +106 · stops −90 at T 10) and ≈ 3 : 2 in 2026 (+91 · −61).
- **«сокращение длинного убытка» by a tighter stop does not cut the Σ.** At T 10, S 8 → 4: stops 59 → 96 trades (2025) and 92 → 165 (2026), avg −7,7 → −4,1, but Σ −91 → −78 (2025) and −64 → −62 (2026). Inside S 4–8 the long loss is conserved — fewer big stops become more small ones. That is his «сообщающиеся сосуды» in one line, and it is the honest form of his first sentence: on these entries, moving the stop alone inside 4–8 % does not change what the stops cost.
- **«короткие убытки»** are ≈ 0 in every bracket cell by construction (no early exit; only a losing 24 h time exit lands there), so the vessel's improvement against the engine (g_S > 0 in 210 cells) is not information. The retest idea («ретестами … чуть зайти в зону снижения коротких убытков») is not on this map.
- **The vessel regions against the engine base** (W 256, S 210, L 0) are by construction of the object — the nulls show W regions of 147–244 cells and S regions of 111–256 in random entries. They carry no reading; the exchange inside the map (the two bullets above) and ΔE against T0 do.

## 5. Two axes (RULEBOOK §4, В-264)

| claim | cell | why |
|---|---|---|
| «S 6 × T 10 gives +14,6 / +30,0 pp a month against the engine's +3» as money | **false+** | 4× the risk per trade; Sharpe above the engine in both years in 1 of 289 cells; DD 63 / 64 pp; перехай 75 against 49 in 2026; funding blind for 8 months of 2026; cell chosen after the look |
| «the gap to the engine is mostly scale» | **false** (framed) | lot 0 ≈ half the engine's position → ≤ 2× of a 19× per-trade gap |
| «on these entries a fixed bracket tilts the order of touches toward the take, beyond random» | **true+ as a lead** (unclear + class «lead, found on seen data») | ΔE vs T0 > 0 both years in 239 / 256; 2026 holds without top 3 / month / coin; 2025 sign holds but chance-sized; intervals not printed; 615 entries read before (TK-1026) |
| «the twins have E > 0 in 0 of 256 cells» | true (measured) | random shorts on these coins lose; it lifts ΔE |
| vessel regions W 256 / S 210 / L 0 vs the engine base | not distinguishable (by construction) | nulls overlap; cross-object g |
| his word on the engine (TK-1024: avg win / avg stop 0,14–0,32 at S 4–8) | true+ (stands, not re-tested) | this map is another object |

## 6. FIX list (file:line → change)

- **R1** `kb/task/TK-1028/report.md:3`, `:5`; `kb/task/TK-1028.md:25`, `:31`; Chronicle L-945 (by a `chron.py add` amendment, not an edit) → the money line opens with the risk-equal reading: «Sharpe above the engine in both years in 1 of 289 cells (S 6 × T 1); S 6 × T 10 Sharpe 1,4 / 3,2 against 2,35 / 2,98, DD 63 / 64 pp, перехай 40 / 75 against 40 / 49»; any pp a month carries «at ≈ 4× the engine's risk per trade (avg stop-first −6,0 against −1,5 / −1,6 % of the deposit)». No «+30 pp a month» beside «+3» without that line.
- **R2** `report.md:5` («Scale warning»), `report.md` §3 bullet «Why g is large everywhere», `TK-1028.md:31` («mostly a scale and object difference») and the first «Weak points» line → «lot 0 is ≈ half the engine's position (TK-1024 `rr.md` §C), so scale is ≤ 2× of a 19× per-trade gap; the rest is the 24 h hold, the far take and 4× the stop size».
- **R3** `tools/p42/tk1028/fp_report.py:288–306` → write the computed `Edraw` out: E and ΔE (vs T0, vs T2) with the 5–95 % day-block interval per cell and year into `cells.csv` and the §2.2 table (pre-registered, PS-1375 §7 / §11); minutes on srv, no new pass. If the 2025 interval of the cells quoted crosses 0 — and the guess says it does — the 2025 label is «not distinguishable (sees ≥ X)».
- **R4** `report.md` §4 «Rebate / touch …» bullet and `TK-1028.md:31` → the funding line as measured: «2025: shorts pay, −0,04 … −0,11 % per trade at S 6–8 × T 4–10 (20–40 % of the 2025 E); 2026-01…08 blind, at the 2025 rate ≈ −0,06 … −0,09 per trade, ≈ −1,5 … −2 pp a month (guess)». D7 (REST pull, `tools/p42/tk904/fund25.py` pattern) before any 2026 pp a month leaves as money.
- **R5** `report.md:3`, `:5`, §2.1 heading; `TK-1028.md:25` → «reference cells and the headline cell were chosen after the look (not pre-registered), 1 of 289»; the first number per A13 = the region's min and max per year, a single cell only beside it with that label.
- **R6** `report.md:3` and §6 → the year line: «found in 2026 (holds without top 3, best month, best coin); 2025 is the check — sign holds, size chance-sized (S 6 × T 4 without its best month −0,07)».
- **R7** `report.md` §3 first two bullets → «the W / S regions against the engine base are by construction of the object (nulls: W 147–244, S 111–256); they carry no reading; the information is the exchange inside the map and ΔE against T0».
- **R8** `report.md` §3 «ΔE against the twin» → T0 is the quoted null; T2 is a pre-pump window (E −1,56 at S 6 × T 10 2026) and ΔE against it is inflated — printed, not quoted.
- Also: add the outsider S 6 × T 1 (§7, path 1) to the §2.1 table, labelled «found after the look».

## 7. Development (relayed uncut)

What part works and why: on these entries the order of touches leans toward the take — a short after a broken level on a coin that has pumped is followed, within hours, by a fall more often than a rise of the same size, and more often than at a random moment of the same coin (ΔE > 0 in 239 of 256 cells). The engine harvests only the first 0,4–0,7 % of that fall; a farther take pulls the long profit (avg win to +7,9 %), and the vessels show the price exactly: the long loss grows with it, and a tighter stop inside 4–8 % only re-splits that loss.

Next variants (none crowned, none cut; outsiders kept):
1. **The T < S outsider, nearest to the engine's shape:** S 6 × T 1 — WR 90 / 91 %, E +0,26 / +0,34 % per trade (T0 twin −0,02 / +0,04), Sharpe 2,84 / 3,33 against the engine's 2,35 / 2,98, перехай 29 / 51 against 40 / 49, DD 16 / 22 pp — the only cell of 289 above the engine's Sharpe in both years; found after the look (best by a criterion chosen after it), so its own prereg on the row T 0,5–2 × S 4–8, and the engine stage D3 with a 1 % take and a wide stop.
2. **Equal-risk map:** re-print the capacity read with the position sized so that the stop-first loss equals the engine's (≈ 1,5 % of the deposit) — the money comparison the owner can read; minutes, no pass.
3. **The 2026 plateau as an engine stage (D3):** T 4–10 × S 5–8 with the engine's ladder and lot 2; reconcile the model's per-trade E against the engine on the same trades — the first number that can enter the ledger.
4. **Why 2025 is weak:** month-by-month E of S 6 × T 4–10 against T0 and the K0N base; if the gap sits in a few months (10.10.2025 crash, 2025-10 best month) it is regime, if spread it is selection.
5. **Funding D7** for 2026-01…08, then re-read every 2026 pp a month.
6. **The horizon curve:** 2026 E is +0,35 already in the first hour and builds to +1,8 by 24 h; a 1–4 h hold with a far take is the variant closest to the engine's time scale (V1 / V4 rows exist).
7. **His long-loss vessel by entries, not by stop distance:** the stop-first trades at S 6 × T 10 (74 / 112) against the take-first ones on features known at entry (the owner's «зажимание фильтров», «сенсорные штуки»); the state split |pre24| ≥ 35 % (n 15 / 20) is too small — widen it.
8. **Retests (D8)** — his own lever for «длинная прибыль» with a step into «короткие убытки»: re-entry on a retest of the broken level, read on the same vessel lines.
9. **Unseen days (D6)** 14.11–10.12.2026 for any of 1, 3 — on the owner's word only.

The count that decides the next step: R3 (intervals) + path 2 (equal-risk map) — minutes on srv from the stored arrays, no new pass.
