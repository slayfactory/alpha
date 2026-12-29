> **Old page. The spec is now `spec-v10.md` (29.12.2026), built from the code.**

# TK-1125 — wick strategy spec v3: the strategy after R0–R6, from measured results only (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, a description, nothing registered, no critic record on R0–R6).** After R0–R6 the strategy is still one composed base; the best one so far is the R2 grid cell **W60 s / floor 2 % of the price / approach share ≥ 0.33 on 5 / 30 s**: **1 472 fills, 51 coins, 34 above zero and 17 below, largest drawdown 17.6 % (PTB, 39 trades) against 53.6 % (UAI) in the E1 base, at 107 % of the ex-UAI money** (105.1 % on the 48 coins with a base capital), UAI month −4.2 % against −51.2 %, the four bad episodes cut (UAI 08.11 −29.1 → +0.3 %, SIREN 16.10 −11.7 → −4.0, Q 27.10 −8.0 → +1.8, IRYS 23.10 0.0 → +5.0). **By the critic's rule it is NOT different from the E1 base** (outside the band on the ≥ 30-trade coins 4 above / 3 below, difference +1; the rule needs 3), and so is every cell RUN in R2 (6 of 6). **Among the 165 cells run in R1 / R2 / R3 / R5 / R6 four are «better» and none lowers the largest drawdown at ≥ 90 % of the money:** R3's re-entry (money +41 pp, tail 53.5 % unchanged), R5's two frozen-centre cells (an artefact: in `stk-frozen` 406 of 1 461 fills end at the tape end), R6's top 10 by 3 h (drawdown 59.4 %, money 88 %). R5 on the base: cut at the 4th rung 16.3 % at 98.4 %, stack take 2 NATR 17.3 % at 107.7 % (both not different); the cells that cut the tail hard (stop 2 % + take 2 % 9.0 % at 89.1 %) miss the 90 % bar by 0.9 pp. **R3 (cap × re-entry) was NOT run on this base**; on the neighbouring gate cell of R0 (W10, own p15 floor, share ≥ 0.33 on 10 / 60 s: 13.7 % at 90.9 %, a LOWER tail at the bar than R2's best and outside R2's grid) no cap / re-entry cell at ≥ 90 % goes below 13.7 %. R1's event clock removes the grid-phase band (0.000 pp by construction) but 20 of its 22 cells are WORSE by the rule; R4's tape features add nothing beyond the two gates the spec has (0 of 414 filters differ); R6's asked selector (top 20 by 3 h, no wick memory) is not different (5 / 4) and changes the list from 71 to 280 coins. **The count of cells looked at on this month is above 1 930 (above 2 280 with R4's separation tests); the chance that the best of 294 ranked R2 cells is luck: не посчитано.** The tail cut outside UAI sits inside the range of a random refusal (§7 item 5).

Owner words (this spec): «как все доделается и пересчитается, заново выведи спеку и отдай супер критику на разъёб и дальше продолжишь» · «все нужно в ПРОЦЕНТАХ!» · «а нужно чтобы он не денег добавил а идиотизма сократил»; earlier: «почему 10 секунд? что за магические числа?» · «причем тут 9 месяцев если я говорил вообще про один?».
Written from the stored outputs of R0 / R0b, R1, R2, R3, R4, R5 (`kb/task/TK-1125/data/wick-only/r0-one-capital … r5-stack-exits`, on master), from **R6 (`r6-selector`, branch `t3/tk1125-r6-top20-natr-selector` at 4b5126b24, NOT on master, in verification: its numbers may change)**, from spec v2 and from the turbo-critic's record of it (`docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §1, §4 run plan, the rule for «different»). **No engine run.** The tables of §3 and the R5 add-on tables were made from the stored per-coin csv files by `tools/p42/tk1125/spec_v3_tables.py` (0.7 s). Next: the turbo-critic tear-down.

## 0. How to read

- **Units.** Every per-coin result is in **% of the coin's ONE capital** (R0): the capital of the E1 base (`e1-exit-grid/base-per-coin.csv`: the most positions open at one instant × 500 $, 500 – 5 000 $), the same for every cell of every table; a coin without a base row (BEAT, DUSK, PLAY in R2 / R5) carries the largest capital over the passes and is marked *. $ is the last column. Sharpe = mean / std of the coin's daily returns, not annualised. MFE / MAE = median / worst, % of the entry price, before fees. Distances in % of the price.
- **The rule for «different»** (the critic, §4 of his record, verbatim, written before R1): «a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the ≥ 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest drawdown subject to ≥ 90 % of the ex-UAI money. Every cell looked at is counted. The headline count stays over all coins, with the ≥ 30-trade count beside it and the episode count per coin.» «Band» = P1a's range of the coin's net $ over four grid phases / the coin's one capital, pp. «Better / worse / not different» = this rule; it counts coins by NET %, it does not measure the tail.
- **Ex-UAI money** = Σ net $ of all coins but UAI as a share of the E1 base's 2 836 $ — a pooled share used only as the cost column of a trade-off, never a result. «Largest dd» = the largest max drawdown over coins, % of that coin's one capital (the coin in brackets).
- **The ≥ 30-trade set differs by task**, and the rule's 3-coin threshold is read on it: R2 counted the run's own 12 coins; R0, R1, R3, R5, R6 the E1 base's 17. For the R2 base the two sets give the same counts and other coins (measured, `spec_v3_tables.py`):

| set of ≥ 30-trade coins | coins | above the E1 base's band | below | inside |
|---|---|---|---|---|
| the run's own (R2) | 12 | 4: BR, Q, JCT, UAI | 3: AIN, AKE, PARTI | 5 |
| the E1 base's (R0, R1, R3, R5, R6) | 17 | 4: CYBER, LYN, Q, UAI | 3: AIN, AKE, PARTI | 10 |

- **Bases.** *E1 base* = the ungated composed base (1 998 fills, 56 coins, W10 s, own p15 floor, no gate, no cap, no re-entry, centre exit). *The R2 base* (= «the gated base» of R5) = the grid RUN W60 / floor 2 % / share ≥ 0.33 on 5 / 30 s (1 472 fills, 51 coins; the 3 coins outside the E1 coin list leave R5's tables: 1 461 fills, 48 coins, ex-UAI money 105.1 % where R2 printed 107 %). *R0's gate cell* = the E1 ladder with the share ≥ 0.33 on 10 / 60 s as a flag (1 357 fills; R3 ran it in the engine and reproduced it on 56 of 56 coins).
- **Labels.** измерено = read from the stored per-coin files of the run named. модель = a flag: a refused fill is dropped, nothing re-armed. Month = entries 14.10 00:00 – 14.11 00:00 UTC; times GMT+4 unless written.

## 1. The owner's idea, verbatim, and the later inputs

«идея изначальная такая что монеты часто ускоряются с высоким натром. очень высоким натром. и часто показывают свечи с очень длинными шпилями. мы можем вычислять такие монеты, строить там калман и что то типа границ/крокодила/стандартных отклонений по мад или как то еще. на основе отклонений будут разбросаны лимитки. лимитки следуют за ценой. задержка 4 мс. лимиток может быть сколько угодно много. можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться. нупример реакцией может быть повторяющийся объём или скорость ленты или затухание или что то еще надо придумать. это не должно быть переносимым это должно быть именно подгонкой потому что скорее всего это алгоритмические высеры одноразовые важно адаптироваться к ним в моменте на монете»

Variants and later inputs: «щас нет монет улетающих за 10 минут на 150%. но есть всплески которые мы можем отрабатывать на возврат сеткой» · a plain grid in a corridor «это идиотизм» · breakout continuation «нет» · «скорее всего без реакций на возврат это будет чудовищно плохо» · «я думаю что если это получится то мы из этого развернем и обратную стратегию» · «проверить можно ли движком например эмулировать движение лимиток, "виртуально", и подсовывать лимитки ТОЛЬКО на возврат. как защитную такую логику» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками».

His answers that fix the base: «повторный вход - не знаю» (the base stays at no re-entry; R3 runs reading (a) as a column); «я сказал и то и это, и трейл тейк и трейл стоп» (both, alone and together: E1, E2, R5); the cascade of levels «не знаю надо потестить разное». Inputs of this round: «все нужно в ПРОЦЕНТАХ!» (every table is %, one capital, $ last) and «а нужно чтобы он не денег добавил а идиотизма сократил» (read here as: the tail — the largest drawdown and the four named episodes — is the object, money is a cost column; this reading is OURS, §5).

## 2. The strategy as it stands after R0–R6

### 2.1 The current best base, and what R5 / R3 add on it

**The base** = the R2 grid RUN: the h6c ladder of 10 rungs a side, **leg window W = 60 s** (the level = the 60-s running extreme ∓ j × V, V the fastest 1-s range of the last 60 s), **no rung nearer than 2 % of the price to the live centre**, **a rung stands only while the approach share ≥ 0.33** (the range of the last 5 s over the range of the last 30 s), everything else as in the E1 base (1-s grid, Kalman centre gain 0.05, gate 1.5 σ, one order per price across windows, no re-entry, no cap, maker entry 500 $, exit = a maker limit at the live centre, no stop, no time-out, 4 ms, fees 0.014 % / 0.035 %). Per coin: §3.

| | fills | coins | largest dd % (coin) | ex-UAI money % of E1 | UAI month % | worst coin % | outside the band ≥ 30 tr. above / below vs E1 | label |
|---|---|---|---|---|---|---|---|---|
| E1 base | 1 998 | 56 | 53.6 (UAI) | 100 | −51.2 | −51.2 | — | — |
| **R2 base** (run) | 1 472 | 51 | **17.6 (PTB)** | **107** (105.1 on 48 coins) | −4.2 | −10.6 | 4 / 3 (diff +1; ex-UAI 0; ex-six 0) | not different |
| R0 / R3 gate cell (W10, p15, share ≥ 0.33 on 10 / 60 s) | 1 357 | 56 | 13.7 (LYN) | 90.9 | −1.2 | −13.7 | 3 / 3 | not different |

**Where the best cell sits in its grid (measured, R2 `marginals.md`).** W = 60 is the LARGEST window run (10 / 20 / 30 / 60) and the median largest drawdown falls with it, 30.4 → 27.9 → 27.8 → 22.3 %; the share 0.33 is the LARGEST threshold run (0.2 / 0.33; E1 ran 0.5 and 0.7 as flags) and the windows 5 / 30 s are the shortest of three pairs; only the floor (1 / 2 / 3 %) is interior. The cell is a corner of the grid on three axes, not a peak: the optimum may lie beyond it (the critic's §1.4 made the same point for the grid step).

**What R5 adds on it** (the owner's exit list per STACK, 110 cells on the fixed fills of this base; `r5-stack-exits`; % of the E1 money; «outside» = ≥ 30-trade coins vs the gated base):

| cell | fills | coins | largest dd % (coin) | ex-UAI money % of E1 base | % of the gated base's own | UAI month % | worst coin % | outside band ≥ 30 tr. above / below vs gated | label | end of tape |
|---|---|---|---|---|---|---|---|---|---|---|
| ctrl-live | 1461 | 48 | 17.6 (PTB) | 105.1 | 98.5 | -4.2 | -10.6 | 0 / 0 | not different | 0 |
| stk-cut4 | 1461 | 48 | 16.3 (IRYS) | 98.4 | 92.2 | -5.0 | -8.8 | 0 / 1 | not different | 0 |
| stk-takenat2 | 1461 | 48 | 17.3 (PTB) | 107.7 | 101.0 | 3.6 | -13.4 | 0 / 0 | not different | 0 |
| stk-takepx2 | 1461 | 48 | 17.9 (PTB) | 112.0 | 105.0 | -5.1 | -14.0 | 0 / 2 | not different | 0 |
| stk-stopcap8 | 1461 | 48 | 17.6 (AGT) | 88.7 | 83.1 | -5.0 | -12.0 | 0 / 1 | not different | 0 |
| stk-stopcap2 | 1461 | 48 | 11.5 (IRYS) | 87.3 | 81.9 | -1.4 | -7.6 | 1 / 1 | not different | 0 |
| tog-stopcap2+takepx2 | 1461 | 48 | 9.0 (PTB) | 89.1 | 83.5 | -2.3 | -7.5 | 0 / 1 | not different | 0 |
| tog-stopcap5+takepx2 | 1461 | 48 | 13.4 (ZEREBRO) | 89.9 | 84.3 | -1.2 | -10.0 | 0 / 2 | not different | 0 |
| stk-mem80 | 1461 | 48 | 19.6 (IRYS) | 132.6 | 124.4 | -7.0 | -7.5 | 2 / 2 | not different | 6 |
| stk-frozen | 1461 | 48 | 52.0 (ZEREBRO) | 133.4 | 125.1 | -4.6 | -32.9 | 5 / 2 | better | 406 |
| ref-ctrpart50 | 1461 | 48 | 13.8 (AGT) | 125.8 | 117.9 | 1.0 | -3.6 | 1 / 3 | not different | 26 |
| ref-cut2d | 1461 | 48 | 15.5 (PTB) | 93.7 | 87.8 | -2.0 | -9.0 | 0 / 0 | not different | 0 |
| ref-ttakeI4V | 1461 | 48 | 16.6 (PTB) | 102.0 | 95.6 | 1.2 | -13.2 | 0 / 0 | not different | 0 |

R5 in one line: two cells go under 17.6 % at ≥ 90 % of the money, by 0.3 – 1.3 pp, and neither differs; the stack stop / breakeven / trailing cells cut the tail to 5.8 – 11.5 % and keep 1 – 89 % of the money; the per-FILL references do as well or better (`ref-ctrpart50` 13.8 % at 125.8 %, with 26 fills at the tape end). «Per stack, not per fill» is not shown to be the lever: the gated tail is made of coins with one or two fills per episode (59.9 % of fills enter an empty side, 23.7 % a stack of two, 10.9 % of three, 5.6 % of four or more; the largest stack is 8, Q). The tail moves to the next coin when a cell cuts PTB: PTB is the largest-drawdown coin in 60 of the 88 stack cells (ZEREBRO 14, IRYS 13, AGT 1).

**What R3 adds on it: not run.** R3 ran cap none / 6 / 4 / 2 × re-entry (a) on / off × two gates on the E1 ladder; its gate is R0's share ≥ 0.33 on 10 / 60 s with W10 and the own p15 floor, not R2's; R3's README: «R2's chosen gate … is not used and R3 has to be rerun on it». On its own gated base (% of E1 money, largest dd):

| R3 cell on R0's gate | fills | largest dd % (coin) | ex-UAI money % | label vs E1 base |
|---|---|---|---|---|
| gate alone | 1 357 | 13.7 (LYN) | 90.9 | not different (3 / 3) |
| gate + re-entry (a) | 1 726 | 13.7 (LYN) | 125.9 | not different (4 / 3); vs the gate alone 1 / 0 |
| gate + cap 6 | 1 350 | 14.1 (Q) | 86.4 | not different |
| gate + cap 6 + re-entry | 1 716 | 13.7 (LYN) | 120.0 | not different |
| gate + cap 4 | 1 313 | 14.0 (PTB) | 77.1 | not different |
| gate + cap 4 + re-entry | 1 665 | 14.1 (PTB) | 108.1 | not different |
| gate + cap 2 / + re-entry | 1 097 / 1 370 | 10.6 / 10.8 (PTB) | 57.9 / 72.8 | worse (3 / 6) / not different |

No cell at ≥ 90 % goes below 13.7 %; only cap 2 moves the gated tail, at 58 – 73 % of the money. Re-entry (a) adds money (+35 pp gated, +41 pp ungated), never tail; the top three coins carry 51 % (ungated) / 62 % (gated) of the coins' positive re-entry money. On the UNGATED base cap 4 + re-entry gives 25.7 % at 125.8 % (cap 4 alone 25.8 % at 87.8 % when the refused rung is re-armed, 89.9 % when the fill is dropped: the 90 % bar sits between the two cap models).

### 2.2 One row per component: value, origin, how it was swept, what the sweep showed

Status: **JOINT** = crossed with other axes in one run; **ALONE** = varied by itself against a fixed base; **NEVER** = a fixed number nobody titrated for this base (a magic number); **RULE** = a rule the owner gave, not a number; **FLAG** = a model flag, not a run. «Label» = the critic's rule against the reference named. All numbers on ONE capital per coin.

| id | component | value now | origin | swept | what the sweep showed |
|---|---|---|---|---|---|
| A1 | selector list | top 20 by the 3-h NATR (mean true range of the 180 one-minute candles before the minute), re-ranked hourly | owner: «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются»; the 3-h window is ours | **ALONE, with A3 and A5 removed in all five cells** (R6: top 10 / 20 / 40 at 3 h; top 20 at 1 / 3 / 6 h) — on the E1 UNGATED base, not on the R2 base | asked cell (top 20, 3 h): 5 above / 4 below of the 17 coins, diff 1 → not different; top 10 5 / 2 → **better at exactly 3** (money 88 %, largest dd 59.4 %); top 40 5 / 6, top 20 1 h 5 / 4, top 20 6 h 4 / 5 → not different; the list is 280 coins in the month (E1: 71; 209 new, 0 dropped), 171 traded (56); fills 6 565 (1 998); largest dd 59.4 – 67.8 % in all five (E1 53.6 %); one of five passes: chance by luck не посчитано |
| A2 | selector | 24-h quote volume ≥ 1 M$ | owner: «объём вообще любой мне кажется от ляма» | NEVER | — |
| A3 | arm | armed while the coin has ≥ 1 known catalogue wick in the last 24 h | ours | **JOINT with A5, one direction** (R6 removed both together); alone as a RUN never; flags in E1 (≤ 3 h / 6 h / 12 h) | R6, a flag split of the asked cell's fills by the old arm: armed 2 114 fills on 76 coins (53 up / 23 down), unarmed 4 451 on 160 coins (113 / 47); per coin (armed / unarmed, % of capital): AGT +37.06 / −47.18, AIN +15.08 / −28.70, Q −4.09 / −25.18, AKE +6.84 / −6.48, UAI −50.65 / −12.62, but EVAA +9.63 / +38.04, IDOL −2.91 / +20.84, ARIA +2.58 / +10.62: the arm protects four coins and costs three; the armed fills alone reproduce the E1 coin (AGT +37.1 vs +37.3 %) |
| A4 | selector | catalogue wick: depth ≥ 2 %, ≥ 5 typical ranges, ≥ 60 % of the range and ≥ 2 × the body, NATR rank ≥ 90 % | ours; 48 definitions counted, one chosen before money | PARTLY (counts of events only) | unchanged since v2 |
| A5 | selector | ≥ 5 earlier known wicks or the window is skipped; known 20 min after the wick; a window ≤ 2 h | code constants of the first model | **JOINT with A3** (R6; fallback of mine: own p15 from 2 – 4 depths, pooled 15 σ below 2) | 672 of 6 565 fills are in the removed class (< 5 wicks): positive on 50 of 77 coin-class pairs, with lower medians; A5 alone not run |
| B1 | centre | local-level Kalman on the last print, gain 0.05 per 1-s step (memory ≈ 20 s) | first model | **JOINT** in R1 (memory τ 2.5 … 40 s × hold H 0.5 … 8 s, event clock, 22 cells); **ALONE** in R5 as the memory of the exit target on the R2 base (5 / 20 / 80 s, 3 cells; 20 s = the control, bit by bit) | R1: only τ ≤ 5 s lowers the largest dd (34 – 38 %; τ 7 s 48 %; τ ≥ 20 s 55 – 63 %), 20 of 22 cells «worse»; matched cell τ 20 s / H 1 s keeps 18 % of the money at 58.6 %. R5: 5 s → 17.5 % at 35.3 % of the money, worse (0 / 6); 80 s → 19.6 % at 132.6 %, not different (2 / 2), 6 fills at the tape end |
| B2 | centre | grid step 1 s: centre and levels recomputed once a second | first model | **JOINT** (R1 removed it: event clock) | R1: shifting every print time by 123 / 250 / 500 / 750 ms gives the same 8 532 fills, every column equal, band 0.000 pp on 66 coins (the 1-s grid: median 6.42 pp on the 17 coins, 2.53 pp on 56). The event clock did not carry through R2: its three best flag cells (16.7 – 17.0 %) run as 37.2 / 38.9 / 32.7 % (IRYS) at 89 / 82 / 93 % of the money. **The base stays on the 1-s grid** |
| B3 | centre | grid phase (seconds on the wall clock) | arbitrary | see B2 | the base's band stays: AGT 9.43 pp, UAI 19.31, median 6.8 pp over the 12 coins with ≥ 30 trades of the R2 run; 28 of its 51 coins are inside their own band vs E1 |
| B4 | centre | clip 4 σ; σ = 1.4826 × median of abs(innovation) over 1 800 s, recomputed every 10 s, floor 0.02 %, unknown for 300 s | first model | NEVER | — |
| C1 | gate | the range of the last full second ≥ 1.5 σ (R1: a sliding 1-s window at every print, +15 % gate time on a UAI hour, not recalibrated) | v2 stage; owner: «норм» | NEVER | — |
| D1 | rungs | 10 a side, j = 0.5, 1, 1.5, 2, 3, 4, 6, 8, 12, 16 × V | owner: «по 10 ок» | NEVER (R0b: counts per rung only) | per rung index (E1 base, % of capital, counts over coins): rung 0 has 646 fills on 53 coins (part > 0 on 33, < 0 on 20; of the 17 big coins 7 up / 10 down); rungs 1 – 2 above zero on 35 / 30 coins; rung 9 has 10 fills on 5 coins (2 up, 3 down); every rung has ≥ 2 big coins below zero |
| D2 | rungs | **W = 60 s** (was 10 s) | owner: «почему 10 секунд? что за магические числа?» | **JOINT** (R2: W 10 / 20 / 30 / 60 × floor × gate, 144 cells per clock) | grid: median largest dd by W 30.4 / 27.9 / 27.8 / 22.3 % (10 → 60); cells keeping ≥ 90 % money 27 / 32 / 27 / 33 of 36; best W is the edge (§2.1) |
| I1 | floor | **no rung nearer than 2 % of the price** to the live centre (replaces the coin's own p15 of earlier wick depths in σ) | owner: «почему 15 процентиль? почему именно 15 и вообще процентиль?»; the values 1 / 2 / 3 % are ours | **JOINT** (R2: none / 1 / 2 / 3 % inside the engine; the p15 floor only in the reference rows) | median largest dd none 30.5 (15 of 36 cells keep ≥ 90 % of the money) / 1 % 27.9 (36) / 2 % 25.9 (36) / 3 % 25.0 (32): **the floor decides whether a cell keeps the money, not the tail**. R0b: the 1 159 fills under 3 % of the price (58 %) bring 25 % of the pooled net (68 of 276 $) and 2 % of the ex-UAI money (64 of 2 836 $); without them 98 % of the ex-UAI money, largest dd 53.5 % (UAI), 13.7 % without UAI (22.6 % in the base); «no: < 3» by the rule |
| G4 | gate (new) | **a rung stands only while the approach share R_short / R_long ≥ 0.33** (the range of the last 5 s over the last 30 s) | owner: «в случае резкого долёта до уровня с возвратом - это тоже заебись» (E1 §5 flag); thresholds 0.2 / 0.33 and the windows 5 / 30, 10 / 60, 20 / 120 s are ours | **JOINT** (R2: 9 gates × W × floor) | median largest dd by gate: none 41.6, depth ≤ 10 V 27.5, share ≥ 0.2 34.0 / 27.4 / 30.2, **share ≥ 0.33 22.9 / 22.4 / 21.1** (windows 5 / 30, 10 / 60, 20 / 120): the share gate is the axis with the lowest tail. Flags vs runs (§2.3) |
| G3 | gate | depth ≤ 10 V / 15 V from the live centre | the turbo-critic's record, fitted on one event (UAI) | **JOINT** (R2: 2 of the 9 gates) | see G4 (d10 median 27.5 %) |
| F1 | one order per price | a rung is not filled at the entry price of a same-side open position of the coin, across windows | owner: «одна заявка на цену - это про дубли чтоли? ну да…» | RULE | **0 refusals in all 22 R3 cells and all 111 R5 cells**: it did not bind this month; untested here |
| F2 | no re-entry | a rung fills at most once per window | owner: «повторный вход - запрещен пока не придумана такая гипотеза обоснованная»; «повторный вход - не знаю» | **JOINT** (R3: re-entry (a) on / off × cap × gate, 22 cells) | re-entry (a) +41 pp of the ex-UAI money ungated (53.5 % tail unchanged; 23 coins up / 3 down; better vs the base 3 / 0), +35 pp gated (13.7 % unchanged; 18 up / 4 down; not different 1 / 0); reading (b) not run. **The base stays at no re-entry** |
| F3 | target guard | a fill whose target is not beyond the entry is refused | N1 | RULE | fired 0 times |
| G1 | exit | a maker limit at the live Kalman centre, re-pegged each second; no stop; no time-out | owner: «лимитом по живому центру - класс»; «стопа и таймаута нет - что стопа нет это прикол конечно» | **ALONE and exit × exit** (E1 212 rules, E2 205, recounted in R0 on one capital; R5: 88 stack cells (22 of them «together» cells) + 22 per-fill references on the R2 base) | R0, rule vs the centre exit: E1 162 of 212 differ BELOW, 0 above; E2 114 of 205 below, 2 above (the frozen centre 10 / 30 s). R5 on the R2 base: 2 better (the frozen centre, artefact), 55 worse, 53 not different of 110. Best at ≥ 90 %: §2.1 |
| G2 | cap on open positions | none in the base | ours | **JOINT** (R3: cap none / 6 / 4 / 2 × re-entry × gate) | §2.1; R0's one-capital recount of the E1 flags: cap 1 drawdown lower on 29 coins, higher on 0 (v2 said 0 / 39: a denominator artefact), largest dd 7.6 % at 33 % of the money, «worse» (2 / 6) |
| J1 | stack exit (new) | none in the base | the owner's list read per stack (critic §5) | **ALONE and in pairs** (R5, the family list above) | §2.1 |
| H1 | size | 500 $ per fill | owner: «позиция ок» | NEVER | — |
| H2 | fees | maker 0.014 %, taker 0.035 % | owner: «комса ок» | NEVER | — |
| H3 | latency | 4 ms | owner: «задержка 4 мс но можно покрутить до 2 мс…»; «задержку я сказал титровать до 2 мс» | **ALONE** (E1: 4 / 3 / 2 ms; recounted in R0, 6 cells) | not re-run on the R2 base; E1 (v2): the base differs on 5 of 56 coins at 3 ms and on 8 at 2 ms |
| H4 | fill model | a maker fills on a print strictly through the level; no queue, no impact, no printed size | model of the project | NEVER (R0b did not measure it on the base) | printed size: only the OLDER layer h7 (830 fills, 66 coins): fills under 500 $ counted size by depth < 1 / 1 – 2 / 2 – 3 / 3 – 5 / 5 – 10 / ≥ 10 %: 2 of 8, 23 of 82, 29 of 97, 86 of 233, 51 of 297, 10 of 113 — another base. Messages: A9 counted 1 373 in the peak minute against 1 200; a model removing the rungs under 3 % gives 926 (range 275 – 1 373); R2: rung-seconds 4.03 M against 3.78 M of the E1 W10 base — **not lower** |

### 2.3 What was titrated jointly, what alone, what the flags said

| task | axes crossed | cells | on which base |
|---|---|---|---|
| R0 / R0b | none (a recount of 669 stored cells on one capital + 1 new flag cell) | 670 | E1 / E2 / P1a / P1b / N2 stored files |
| R1 | memory τ × hold H (centre B1 × clock B2 × phase B3) | 12 written + 10 finer + 7 tests = 29 | E1 windows, event clock |
| R2 | W × floor in % × 1 gate of 9 (D2 × I1 × G3 × G4) | 144 ranked flag cells per clock × 2 clocks + 6 runs = 294 ranked; 608 evaluations | E1 windows, grid and event clock |
| R3 | cap × re-entry × gate (G2 × F2 × G4) | 22 | E1 ladder, gate share ≥ 0.33 on 10 / 60 s |
| R4 | 44 pre-entry features × hi / lo × 3 quantiles, a feature separation per coin | 414 filter cells + 5 controls; 264 + 88 + 3 separation tests | E1 base fills |
| R5 | the exit list per stack (J1 × G1), alone and in pairs | 110 + 38 flags | the R2 base fills |
| R6 | top N × NATR window H, A3 and A5 removed together (A1 × A3 × A5, one direction) | 5 | E1 ladder, no gate |

**Flags vs runs (measured, R2 §3).** The same cell as a flag on the fills of a pass and as a run with the gate inside the engine: grid W60 f2 a0.33@5/30 17.6 % / 17.6 % (the best cell agrees); grid W10 f1 a0.33@20/120 16.9 / 25.3 %; grid W10 f1 a0.33@10/60 17.6 / 28.0 %; event W60 f3 a0.33@20/120 16.7 / 37.2 %, event W20 16.7 / 38.9 %, event W30 17.0 / 32.7 %. A flagged fill is gone with its rung's single entry; a gate inside the engine leaves the rung free for the next window. **9 of the 144 grid flag cells are «better» by the rule; none was run**; their nearest runs are not different. **The crossings not run:** the R2 gate × R3 cap × R5 exit × the arm A3 in one run (R5 is on the R2 base; R3 on R0's gate; R6 and R4 on the E1 base); the p15 floor × W × gate (R0's gate cell with W10 and p15 is outside R2's grid).

## 3. The R2 base, per coin (measured; `r2-depth-window-gate/best-cell-per-coin.csv`)

**Capital line.** Capital of a coin = the E1 base capital (the most positions open at one instant × 500 $), 500 – 5 000 $, the same in every row of every table of this spec; the run's own capital (`capital_own`) is in the csv. Net % = the coin's net / its capital. No pooled average and no pooled sum is a result here; the parts, by the coin's own number of trades:

| part of the base (by the coin's own trades) | coins | trades | coins net % > 0 | coins net % < 0 | coins net % = 0 |
|---|---|---|---|---|---|
| < 10 trades | 23 | 100 | 17 | 6 | 0 |
| 10 – 29 trades | 16 | 265 | 8 | 8 | 0 |
| ≥ 30 trades | 12 | 1107 | 9 | 3 | 0 |
| all | 51 | 1472 | 34 | 17 | 0 |

Capital per coin (the E1 base capital; the 3 coins marked * have none and carry the largest capital over the passes): min 500 $, max 5000 $, 51 coins.
Against the E1 base, outside the coin's own P1a band (all 51 coins): above 12, inside 28, below 11.

Pooled net of the run: +2 815 $ on 51 coins (the layer total; $ only last). Per-coin band: the P1a range over four grid phases, 0.96 – 19.31 pp for the 12 coins with ≥ 30 trades.

### 3.1 Every coin (sorted by net %; * = no E1 capital; `episodes` = the open stack, a fill opens a new episode when no earlier fill of the coin is open)

| coin | trades | episodes | net % | gross profit % | gross loss % | max dd % | Sharpe (daily) | best trade % | worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGT | 253 | 145 | 29.71 | 53.79 | -24.08 | 9.54 | 0.40 | 6.68 | -9.78 | 7 | 76.3 | 1.67 / 0.00 | -1.40 / -29.32 | 3000 | 891 |
| BR | 47 | 29 | 27.06 | 32.37 | -5.31 | 2.34 | 0.35 | 4.16 | -2.45 | 3 | 83.0 | 1.48 / 0.07 | -0.67 / -4.09 | 1000 | 271 |
| BULLA | 77 | 44 | 13.17 | 18.67 | -5.50 | 3.31 | 0.39 | 7.95 | -8.84 | 4 | 83.1 | 1.72 / 0.00 | -0.96 / -11.22 | 3500 | 461 |
| AIN | 159 | 88 | 9.61 | 24.32 | -14.71 | 6.62 | 0.19 | 12.08 | -11.98 | 7 | 71.1 | 1.39 / 0.00 | -1.66 / -13.79 | 4000 | 384 |
| Q | 180 | 97 | 9.37 | 31.80 | -22.43 | 6.12 | 0.28 | 6.70 | -19.05 | 5 | 72.8 | 1.85 / 0.11 | -1.79 / -26.08 | 4000 | 375 |
| APR | 10 | 6 | 8.84 | 11.64 | -2.80 | 1.67 | 0.19 | 2.95 | -1.13 | 2 | 70.0 | 1.29 / 0.71 | -1.39 / -3.13 | 500 | 44 |
| EVAA | 21 | 13 | 7.86 | 9.15 | -1.29 | 1.06 | 0.22 | 4.15 | -3.17 | 1 | 85.7 | 1.41 / 0.41 | -0.69 / -8.92 | 1500 | 118 |
| BTR | 18 | 10 | 6.74 | 6.82 | -0.08 | 0.06 | 0.24 | 5.11 | -0.24 | 1 | 88.9 | 1.54 / 0.08 | -1.19 / -5.96 | 2000 | 135 |
| AKE | 62 | 44 | 5.20 | 12.21 | -7.01 | 1.85 | 0.30 | 5.10 | -10.36 | 4 | 72.6 | 1.45 / 0.17 | -1.45 / -12.44 | 3000 | 156 |
| IDOL | 110 | 65 | 5.12 | 12.54 | -7.41 | 2.74 | 0.24 | 5.11 | -6.41 | 6 | 66.4 | 1.46 / 0.00 | -1.70 / -11.50 | 4500 | 231 |
| XNY | 12 | 8 | 4.91 | 5.22 | -0.31 | 0.31 | 0.35 | 3.18 | -0.82 | 2 | 83.3 | 1.71 / 0.26 | -0.57 / -4.96 | 1500 | 74 |
| JCT | 40 | 33 | 3.98 | 9.39 | -5.41 | 3.33 | 0.15 | 2.59 | -5.92 | 3 | 67.5 | 1.19 / 0.00 | -1.04 / -7.16 | 2000 | 80 |
| INIT | 20 | 14 | 3.64 | 5.82 | -2.18 | 0.94 | 0.31 | 2.33 | -2.72 | 3 | 65.0 | 1.24 / 0.00 | -1.20 / -8.31 | 1500 | 55 |
| TOWNS | 4 | 2 | 3.62 | 3.62 | 0.00 | 0.00 | 0.18 | 2.57 | 0.95 | 0 | 100.0 | 1.95 / 1.05 | -1.09 / -2.73 | 1000 | 36 |
| TA | 15 | 10 | 3.09 | 3.22 | -0.14 | 0.14 | 0.18 | 2.33 | -0.81 | 1 | 93.3 | 1.74 / 0.97 | -1.05 / -4.87 | 3000 | 93 |
| EPIC | 6 | 5 | 2.62 | 2.62 | 0.00 | 0.00 | 0.20 | 2.24 | 0.97 | 0 | 100.0 | 1.95 / 1.31 | -0.30 / -0.98 | 2000 | 52 |
| THE | 3 | 1 | 2.58 | 2.58 | 0.00 | 0.00 | 0.18 | 5.07 | 1.80 | 0 | 100.0 | 3.67 / 2.02 | -1.49 / -3.66 | 2000 | 52 |
| ARC | 11 | 8 | 2.40 | 3.05 | -0.64 | 0.64 | 0.26 | 2.05 | -2.58 | 1 | 90.9 | 1.19 / 0.20 | -1.45 / -5.38 | 2000 | 48 |
| ONE | 8 | 7 | 2.31 | 2.42 | -0.12 | 0.12 | 0.18 | 1.92 | -0.35 | 1 | 87.5 | 1.16 / 0.65 | -0.39 / -1.73 | 1500 | 35 |
| PARTI | 40 | 26 | 2.29 | 7.48 | -5.19 | 3.27 | 0.08 | 4.58 | -10.91 | 5 | 65.0 | 1.48 / 0.00 | -1.38 / -14.18 | 3500 | 80 |
| BLESS | 11 | 9 | 2.08 | 4.24 | -2.15 | 1.96 | 0.26 | 2.40 | -4.55 | 2 | 72.7 | 1.70 / 0.09 | -1.33 / -13.85 | 1500 | 31 |
| 1000RATS | 8 | 3 | 1.78 | 2.21 | -0.43 | 0.31 | 0.18 | 2.70 | -1.22 | 2 | 62.5 | 1.46 / 0.63 | -2.37 / -5.05 | 2000 | 36 |
| HOT | 5 | 2 | 1.47 | 1.47 | 0.00 | 0.00 | 0.18 | 3.05 | 0.43 | 0 | 100.0 | 1.05 / 0.48 | -1.35 / -2.86 | 2500 | 37 |
| TST | 3 | 2 | 1.19 | 1.34 | -0.15 | 0.15 | 0.26 | 1.58 | -0.30 | 1 | 66.7 | 1.19 / 0.63 | -0.61 / -2.13 | 1000 | 12 |
| HANA | 2 | 1 | 1.01 | 1.01 | 0.00 | 0.00 | 0.18 | 1.72 | 0.30 | 0 | 100.0 | 1.70 / 0.99 | -2.03 / -2.78 | 1000 | 10 |
| FOLKS | 5 | 3 | 0.97 | 1.02 | -0.05 | 0.05 | 0.26 | 2.53 | -0.29 | 1 | 80.0 | 1.31 / 0.04 | -0.77 / -2.14 | 3000 | 29 |
| CYBER | 4 | 2 | 0.94 | 0.94 | 0.00 | 0.00 | 0.18 | 1.75 | 0.92 | 0 | 100.0 | 1.53 / 0.98 | -0.71 / -1.24 | 3000 | 28 |
| GTC | 4 | 3 | 0.76 | 0.94 | -0.18 | 0.18 | 0.18 | 1.88 | -0.55 | 1 | 75.0 | 1.07 / 0.54 | -1.75 / -2.23 | 1500 | 11 |
| PLAY* | 4 | 1 | 0.70 | 0.70 | 0.00 | 0.00 | 0.18 | 1.95 | 0.50 | 0 | 100.0 | 1.37 / 0.65 | -0.65 / -1.36 | 3500 | 24 |
| BEAT* | 4 | 2 | 0.63 | 0.63 | 0.00 | 0.00 | 0.23 | 1.79 | 0.57 | 0 | 100.0 | 1.30 / 0.70 | -0.75 / -1.54 | 3500 | 22 |
| KOMA | 7 | 3 | 0.54 | 0.65 | -0.12 | 0.12 | 0.22 | 2.63 | -0.73 | 2 | 71.4 | 1.58 / 0.76 | -3.09 / -4.27 | 4500 | 24 |
| BLUAI | 1 | 1 | 0.41 | 0.41 | 0.00 | 0.00 | 0.18 | 2.44 | 2.44 | 0 | 100.0 | 2.48 / 2.48 | 0.00 / 0.00 | 3000 | 12 |
| PROM | 1 | 1 | 0.17 | 0.17 | 0.00 | 0.00 | 0.18 | 0.87 | 0.87 | 0 | 100.0 | 2.33 / 2.33 | -0.13 / -0.13 | 2500 | 4 |
| XPIN | 2 | 1 | 0.14 | 0.14 | 0.00 | 0.00 | 0.18 | 0.52 | 0.04 | 0 | 100.0 | 0.61 / 0.37 | -2.06 / -2.31 | 2000 | 3 |
| DUSK* | 3 | 1 | -0.04 | 0.05 | -0.09 | 0.09 | -0.18 | 0.37 | -0.45 | 2 | 33.3 | 1.21 / 0.94 | -0.92 / -1.19 | 3500 | -1 |
| 4 | 1 | 1 | -0.29 | 0.00 | -0.29 | 0.29 | -0.18 | -0.29 | -0.29 | 1 | 0.0 | 1.34 / 1.34 | -2.52 / -2.52 | 500 | -1 |
| NIL | 1 | 1 | -0.73 | 0.00 | -0.73 | 0.73 | -0.18 | -0.73 | -0.73 | 1 | 0.0 | 3.89 / 3.89 | -1.51 / -1.51 | 500 | -4 |
| TRUTH | 22 | 13 | -0.87 | 2.82 | -3.69 | 3.08 | -0.13 | 2.41 | -9.06 | 6 | 50.0 | 1.31 / 0.00 | -2.54 / -11.02 | 2500 | -22 |
| LIGHT | 11 | 7 | -1.11 | 2.40 | -3.51 | 3.51 | -0.18 | 2.08 | -7.29 | 2 | 81.8 | 1.02 / 0.00 | -0.94 / -9.66 | 2000 | -22 |
| ON | 21 | 17 | -1.12 | 1.93 | -3.05 | 2.34 | -0.23 | 2.04 | -6.32 | 4 | 52.4 | 1.00 / 0.00 | -1.21 / -8.10 | 3500 | -39 |
| ICNT | 9 | 6 | -1.18 | 0.51 | -1.68 | 1.57 | -0.13 | 1.22 | -6.03 | 4 | 44.4 | 1.07 / 0.32 | -1.83 / -6.91 | 3000 | -35 |
| XAN | 14 | 9 | -1.21 | 3.37 | -4.58 | 3.10 | -0.18 | 4.24 | -4.42 | 3 | 50.0 | 1.72 / 0.33 | -3.67 / -7.79 | 2000 | -24 |
| ARIA | 19 | 14 | -1.40 | 1.79 | -3.19 | 2.92 | -0.14 | 2.06 | -5.40 | 7 | 52.6 | 1.09 / 0.38 | -2.13 / -11.10 | 3000 | -42 |
| ESPORTS | 7 | 6 | -1.78 | 1.66 | -3.44 | 3.44 | -0.26 | 1.55 | -4.57 | 3 | 57.1 | 1.24 / 0.52 | -0.77 / -5.37 | 1000 | -18 |
| SIREN | 24 | 14 | -2.49 | 1.80 | -4.30 | 4.25 | -0.11 | 2.65 | -11.43 | 4 | 58.3 | 1.51 / 0.00 | -1.79 / -13.09 | 5000 | -125 |
| LYN | 18 | 7 | -2.66 | 2.73 | -5.39 | 2.66 | -0.20 | 5.08 | -6.66 | 4 | 44.4 | 1.32 / 0.00 | -2.80 / -14.08 | 2500 | -66 |
| IRYS | 45 | 26 | -3.78 | 22.42 | -26.19 | 15.98 | -0.06 | 13.37 | -22.20 | 3 | 71.1 | 1.80 / 0.04 | -2.07 / -34.01 | 2000 | -76 |
| UAI | 55 | 33 | -4.20 | 6.80 | -11.00 | 9.69 | -0.09 | 8.91 | -24.87 | 6 | 67.3 | 1.28 / 0.00 | -1.84 / -30.39 | 5000 | -210 |
| TAG | 8 | 3 | -7.43 | 1.20 | -8.63 | 8.63 | -0.18 | 2.51 | -9.55 | 5 | 37.5 | 1.36 / 0.19 | -6.34 / -12.50 | 2000 | -149 |
| ZEREBRO | 18 | 13 | -7.58 | 7.44 | -15.02 | 10.99 | -0.18 | 1.82 | -3.41 | 6 | 44.4 | 1.03 / 0.00 | -1.76 / -9.16 | 500 | -38 |
| PTB | 39 | 21 | -10.63 | 10.84 | -21.47 | 17.60 | -0.10 | 11.05 | -14.80 | 10 | 46.2 | 0.84 / 0.00 | -2.10 / -20.80 | 2500 | -266 |

### 3.2 The nine named coins under the base and the R5 cells (net %, max drawdown %, trades; one capital per coin)

| R5 cell | UAI | SIREN | Q | IRYS | AGT | AIN | BULLA | LYN | PTB |
|---|---|---|---|---|---|---|---|---|---|
| ctrl-live | -4.2 (9.7; 55) | -2.5 (4.3; 24) | 9.4 (6.1; 180) | -3.8 (16.0; 45) | 29.7 (9.5; 253) | 9.6 (6.6; 159) | 13.2 (3.3; 77) | -2.7 (2.7; 18) | -10.6 (17.6; 39) |
| stk-cut4 | -5.0 (9.8; 55) | -0.8 (2.5; 24) | 6.6 (6.3; 180) | -4.4 (16.3; 45) | 23.3 (8.4; 253) | 11.7 (3.7; 159) | 12.5 (3.3; 77) | -2.9 (2.9; 18) | -8.8 (13.0; 39) |
| stk-takenat2 | 3.6 (1.3; 55) | -2.7 (4.3; 24) | 14.3 (4.6; 180) | -4.3 (16.0; 45) | 25.8 (9.5; 253) | 8.0 (6.3; 159) | 15.1 (0.9; 77) | -0.1 (2.2; 18) | -13.4 (17.3; 39) |
| stk-stopcap2 | -1.4 (5.1; 55) | -0.7 (2.5; 24) | 7.4 (4.1; 180) | -3.5 (11.5; 45) | 25.4 (5.4; 253) | 11.4 (3.9; 159) | 8.6 (3.9; 77) | -4.9 (4.9; 18) | -2.0 (8.5; 39) |
| tog-stopcap2+takepx2 | -2.3 (5.1; 55) | 0.3 (1.9; 24) | 11.2 (3.8; 180) | 3.2 (5.3; 45) | 25.9 (3.8; 253) | 7.5 (4.4; 159) | 6.0 (3.9; 77) | -5.0 (5.0; 18) | -7.0 (9.0; 39) |
| ref-ctrpart50 | 1.0 (4.2; 55) | 0.4 (1.3; 24) | 15.1 (5.7; 180) | 7.7 (7.0; 45) | 24.9 (13.8; 253) | 2.1 (8.0; 159) | 11.5 (2.0; 77) | 0.5 (2.7; 18) | -3.1 (6.5; 39) |
| ref-cut2d | -2.0 (7.2; 55) | -2.5 (4.3; 24) | 5.7 (5.0; 180) | -1.6 (13.4; 45) | 23.3 (10.0; 253) | 10.3 (5.7; 159) | 11.6 (3.3; 77) | -2.6 (2.6; 18) | -8.7 (15.5; 39) |
| ref-ttakeI4V | 1.2 (2.7; 55) | -2.5 (4.3; 24) | 8.6 (6.1; 180) | -1.3 (9.8; 45) | 26.7 (8.1; 253) | 10.6 (4.4; 159) | 17.7 (0.7; 77) | -1.3 (2.4; 18) | -13.2 (16.6; 39) |

Reading (mine, from the counts): the base keeps AGT (+29.7 % against +37.2 %) and takes UAI from −51.2 to −4.2 %; PTB (−10.6 %, 39 trades, 21 episodes) and IRYS (−3.8 %, 45 / 26) are the coins the tail moves to; where an R5 cell cuts PTB the largest drawdown moves to IRYS, ZEREBRO or AGT at 11 – 17 % (R5). The nine coins are named ex post, after the month was seen.

## 4. The plan rows R0 – R6: what each promised, what it measured, «different»

The ceilings are the critic's, spec v2 record §4, «flag-level counts of this record on seen data: the size of what could be there, not a forecast».

| row | promised (the critic's ceiling; chance) | measured (counts, %) | «different» |
|---|---|---|---|
| **R0** tables on one capital | «removes wrong marks on 42 coins; no money»; certain | 42 of 57 coins change capital between the four phases; on one capital the v2 readings change on ≥ 3 coins in every table (180 of 212 E1 exit cells, 108 of 120 gate cells, 151 of 205 E2 cells, all 11 P1a and 14 P1b cells relabelled); band AGT 21.05 → 9.43 pp; cap 1 drawdown lower on 29 coins, higher on 0 (v2: 0 / 39); frozen centre 30 s 21 / 12 → 25 / 13 outside the band, YES above by the rule, still 83.1 % largest dd; 101 of 669 cells keep ≥ 90 % of the money, best exit 39.3 % (E2 `ntake4N`, 98 %), nine gate cells 13.7 – 18.3 % | the rule over 669 stored cells: E1 exits 162 below / 0 above; E2 114 below / 2 above (frozen 10 / 30 s); gates and cap 25 below / 0 above; re-entry 10 above (money) / 0 below; P1a 1 below / 2 above and P1b 1 / 1 (the K1 re-entry references); N2 0 of 23; **no cell is «better» with a lower tail** |
| **R0b** fill model | «a gate on everything; the shallow 58 % of fills are 25 % of the net and most of the messages»; medium that it removes the shallow fills, low for the 3 – 10 % ones | the 1 159 fills under 3 % of the price = 58 % of fills, 25 % of the pooled net, **2 % of the ex-UAI money**; without them 98 % of the ex-UAI money, dd lower on 27 coins; printed size and messages a minute NOT measured on the base (not stored); message model 1 373 → 926 | **no** («no: < 3»: 13 / 9 / 34 above / equal / below, outside the band 2 / 9) |
| **R1** event clock | «ex-UAI money +49 … +75 % and largest dd 53.6 → 24.1 %; the phase band to zero»; medium-high | band **0.000 pp** on every coin, verified (8 532 fills identical in every column); the thesis «lower dd at ≥ 90 % money» **not supported**: none of the 12 written cells keeps 90 % (best 84 % at 36.5 %); τ 5 s / H 8 s (outside the written grid) 107 % at 33.6 %, but the cut is UAI alone (ex-UAI dd 32.9 % PTB against 22.6 % Q), 8 532 fills against 1 998, dd lower on 4 coins / higher on 44; matched cell τ 20 s / H 1 s 18 % of the money at 58.6 % | **yes, WORSE**: 20 of 22 cells worse, 2 not different, 0 better (τ 5 s / H 8 s: 3 above / 6 below, −3, −4 ex-UAI, −6 ex-six) |
| **R2** depth in %, W, one slide gate | «largest dd to 17 – 21 % at 95 – 122 % of the ex-UAI money; about half the fills and messages gone»; medium: the tail evidence is one stack of one coin | **the R2 base**: 17.6 % at 107 %, but fills 74 % of the base (not 50 %), rung-seconds 4.03 M against 3.78 M (not lower); four grid flag cells have 43 – 50 % of the fills at 18.9 – 21.0 % and 90 – 98 % of the money, none run; event flags do not survive as runs (§2.3); 17 of 51 coins net negative; 4 bad episodes cut | **no** for all 6 runs (the best cell 4 / 3, +1); of the 294 ranked cells: grid flags 133 not different / 9 better / 2 worse; event flags 93 / 0 / 51 |
| **R3** cap × re-entry | «re-entry (a) +41 % ex-UAI money at an unchanged tail; cap 4 dd 25.8 % at 90 %»; medium; 8 runs | ungated: cap 4 + re-entry 25.7 % at 125.8 %; cap 4 alone 25.8 % at 87.8 / 89.9 %; cap 6 37.2 % at 98.8 %; re-entry alone 53.5 % at 141.2 %. Gated (R0's gate): no cell ≥ 90 % below 13.7 %; **not run on R2's gate** | re-entry (a) on the ungated base **yes, better (3 / 0)** — money, not tail; 19 of 22 not different; 2 worse (gate + cap 2) |
| **R4** reactions on the return | «the largest: 564 fills held over 120 s = −7 934 $ against +8 210 $»; low to unknown | 17 of 44 features separate on ≥ 4 of 19 coins (fill level, naive null): busy-then-quiet tape, depth, approach share; **episode level (985 episodes, 12 coins): `reln_30` 4 up / 0 down, family p 0.007**, AUC 0.60 → 3 / 0, p 0.14 once depth is removed, nothing once the approach share is removed too; **fade is the opposite of «enter after the tape fades»** (long-held fills arrive after the burst: fade ratios < 1 on 4 – 5 of 19 coins, 0 the other way); repeated print sizes AUC 0.48 – 0.57, family p ≥ 0.36; filters: best `fade_peak` low 20 % cuts 46 % of the long-held loss for 18 % of the rest's profit, the approach gate ≥ 0.2 cuts 47 % for 9 % | **no**: 0 of 216 on the base, 0 of 198 on top of depth ≤ 10 V |
| **R5** exits per stack | «the gated tail 17 % (LYN) → about 10 %; money cost below the 25 – 33 % with UAI inside»; low-medium | §2.1: cut at the 4th rung 16.3 % at 98.4 %; take 2 NATR 17.3 % at 107.7 %; stop 2 % + take 2 % 9.0 % at 89.1 % (0.9 pp under the bar); 64 of 88 stack cells go under 17.6 % at some money, 58 of them keep < 90 %; per-fill references as good or better | **no** non-artefact: 2 better (frozen centre, 406 of 1 461 fills at the tape end), 55 worse, 53 not different; the two cells that pass both bars are not different |
| **R6** selector | «unknown; it changes the coin list every other number stands on»; unknown; the most expensive, one cell first | asked cell: not different (5 / 4); list 280 vs 71 coins, 171 vs 56 traded; 154 of the 157 base fills missing are the same rung filled earlier in the window (the arm moved the rung's first fill); drawdown higher in all five (59.4 – 67.8 %); wall 316 s for the asked cell (4.3 × the windows, 61 % decoded from the tick store) | asked cell **no**; top 10 by 3 h **yes, better, at exactly 3** (dd 59.4 %, money 88 %); numbers of an unlanded branch |
| **R7** a second month | «his decision» | not run | — (an owner question, §5) |

## 5. What is still never titrated, and the owner's open points

**Never titrated (a fixed number or a crossing nobody ran), measured status of §2.2:** A2 (1 M$), A4 (counts only), B4 (clip, σ window, floor, warm-up), C1 (1.5 σ), D1 (the j list, 10 rungs, V), H1, H2, H4 (printed size, queue, the message limit: not on the base); A3 and A5 each alone; the p15 floor × W × gate; **on the R2 grid itself:** W above 60 s, share above 0.33, share windows other than three pairs, floors between 1 / 2 / 3 % and above 3 %, two gates together, the four half-the-fills flag cells (W60 f3 …) as runs; **R3 on the R2 base**; the arm A3 and the selector A1 on the R2 base; R5 on the ungated E1 base (where the stacks are large) and across windows (the walker keeps a stack inside one window: 3 – 62 overlapping fills in 9 cells), a maker cut or a cut by price, the stack stop with the ladder switched off until the centre has caught the price; a coin-level lever for LYN / PTB / Q (a pause after a lost stack or small losses in a row); the event clock with V from the whole leg, a cooling time, H as «until the gate is off», two centres (5 s for the exit, 20 – 40 s for the depth); R4's gate on the SUM (`share_10_60` ≥ 0.2 OR (`reln_30` low and `ap_1` high)), features at the instant the order is placed (R4 reads t_in − 4 ms), the loss label on the E2 exits; the walk-forward choice per coin; **the owner's own «виртуальными лимитками ТОЛЬКО на возврат»** (never built as an entry: R4 tested features only, the older layers h1 – h4 triggers on older bases); the resting book (no book for the month: collectors stopped 09.12); the reverse strategy («обратную стратегию») is conditional on this one and untouched.

**The owner's points still open (the coordinator carries them; none is answered by a run):**
1. **R7, a second month — his decision.** «причем тут 9 месяцев если я говорил вообще про один?» fixed one month; every number here is on that month, seen, and R7 is the only check not on seen data (for the chosen cell only).
2. **Re-entry:** «повторный вход - не знаю» — reading (a) (re-armed after a centre exit) or (b) (after a take / stop)? R3 shows (a) adds money (+35 / +41 pp), never tail; (b) was not run.
3. **Definitions I read myself**, never confirmed by him: the «leg start» (the frozen centre's lag), «трейл тейк» (two readings), «по прибыль» (a take in %), «по натру» (NATR at the entry), the time cap's «median», the cascade of levels («не знаю надо потестить разное»: 1-min swing pivots, m = 5).
4. **«идиотизм»:** is it the largest drawdown and the four named episodes (UAI 08.11, SIREN 16.10, Q 27.10, IRYS 23.10)? What drawdown, in %, does he accept? The 17 – 21 % and the 90 % money bar are the critic's / ours, not his.
5. **The coin list:** «выбирать из них которые торгуются» — R6's top 20 re-ranked hourly puts 280 coins on the list in the month (171 traded); is a coin that stood on the list for one hour the strategy's coin?

## 6. The look-elsewhere count: every cell looked at on this one month

Counts as each README states them; a count, not deduplicated (a cell recounted in a later task is counted once where it was run). The critic's base «above 700» is a lower bound he gave in his v2 record.

| source | cells / looks | what |
|---|---|---|
| to the v2 critic record | **above 700** | E1 213 exit cells, 40 gate flags × 3 exits, 39 × 2 re-entry readings; E2 206; P1a 12; P1b 15; N2 24; K8 8; the critic's own 8 splits, 18 rank tests, then 27 flag cells (8 joint) and 4 splits |
| R0 / R0b | 1 new (the base without rungs under 3 %); 669 stored cells re-scored | the re-scoring is a new look at old cells, not a new cell |
| R1 | 29 | 22 ranked + 7 test settings (tape shift, anchor) |
| R2 | 608 evaluations, of them 294 ranked | 288 first-look flag cells (not ranked) + 288 ranked flag cells + 6 runs + 24 floor-flag comparison rows + 2 references |
| R3 | 22 | 16 + 6 side cells (cap dropped) |
| R4 | 414 filter cells + 5 controls; 264 + 88 + 3 = 355 separation tests | 216 on the base + 198 on top of depth ≤ 10 V |
| R5 | 148 | 110 cells (88 per stack, 22 per fill) + 38 side-off flag cells; the control is a check |
| R6 | 5 | the control is a check |
| **sum of cells (my arithmetic)** | **above 1 930** | 700 + 1 + 29 + 608 + 22 + 419 + 148 + 5 |
| with R4's separation tests | above 2 280 | + 355 |
| with R0's re-scorings | above 2 950 looks | + 669 |

**The best cell is the 1st of 294 ranked R2 cells (and of 144 grid flags, 3 grid runs); the chance that the best of that many reaches 17.6 % without a mechanism: не посчитано** (no shuffle null was run on the R2 grid). One piece of a null exists, R4's: a random refusal of 30 % of the base fills, 300 draws, gives the largest drawdown WITHOUT UAI of p5 / p50 / p95 = 12.1 / 16.7 / 23.6 %; the R2 base has 17.6 % without UAI (the same quantity) with 26 % fewer fills (not a subset of the base's fills), R5's best 16.3 %. Its money (107 % with 74 % of the fills) is not what a random refusal gives (about 74 %, модель: a random refusal keeps its share on average); its tail outside UAI is. No second month, no walk-forward: the count is the list of what could have been luck.

## 7. Open questions for the critic

1. **Which is the base of record?** R2's cell (17.6 % at 107 %, 1 of 294) or R0 / R3's gate cell on the E1 ladder (W10, own p15 floor, share ≥ 0.33 on 10 / 60 s: 13.7 % at 90.9 %, an engine run reproduced on 56 of 56 coins)? By the written ranking (lowest largest dd at ≥ 90 %) the second is lower; R2's grid has no p15 cell, so the two were never ranked together. Must the p15 × W × gate cell be crossed before either is named?
2. **Is «different» the right question for the owner's thesis?** The rule counts coins by NET %; the thesis is a tail. Of the 165 cells run, 4 are «better» and none cuts the tail at ≥ 90 % money; 6 of 6 R2 runs are «not different» although the tail falls from 53.6 to 17.6 %. What replaces it for a tail: coins above 20 % drawdown, the five worst coins' drawdown, the episodes? Or is «not different» the honest answer?
3. **The ≥ 30-trade set.** R2 used the run's own 12 coins, the other tasks the E1 base's 17; the counts coincide (4 / 3) on other coins. With the six heaviest out, 11 coins remain. Which single set, fixed before R7?
4. **The money bar.** 90 % of the E1 base's ex-UAI money (pooled; the three heaviest coins carry about 83 % of it) or of the gated base's own money? `stk-cut4` is 98.4 % of E1 and 92.2 % of the gated base; a 90 % bar of the gated base's own is 94.6 % of E1. Which, and is a pooled share admissible as the bar at all?
5. **The tail cut outside UAI is inside a random refusal's range** (§6: 12.1 / 16.7 / 23.6 % at 30 % refused; the base 17.6 % at 26 %, R5's best 16.3 %), while the money is far above it. Is «a gate that selects the money-making fills» a mechanism, and is the headline then the money kept, not the tail? Which null for the R2 grid (R4's random refusal per cell size, a coin-day shuffle)?
6. **Corner, not peak.** W 60 and share 0.33 are the largest values run, windows 5 / 30 the shortest; the median dd falls monotonically with W (30.4 → 22.3 %). Run W 90 / 120 and share 0.5 / 0.7 before any number is quoted for the cell?
7. **Flags vs runs.** The event flags fall apart as runs (16.7 → 37.2 %); one grid flag fell from 16.9 to 25.3 %; 9 grid flag cells «better» were not run; the cap models straddle the bar (87.8 / 89.9 %). Which flags become runs, in order: the 4 half-the-fills cells (W60 f3 …), the 9 «better» cells?
8. **The tail moves to the next coin.** PTB (39 trades, 21 episodes, −10.6 %) is the largest-drawdown coin in 60 of 88 R5 cells; a stack rule cannot reach it (episodes of one or two fills). Is the next row a coin-level lever (a pause after a lost stack / small losses in a row), and is «largest dd of ONE coin» a stable measure on 51 coins with 23 under 10 trades?
9. **R1's mechanism** (my reasoning from rung counts, no ablation): the event clock places the ladder on the first print of the gate, V is still small, rungs sit close to the price and the deep rungs fill 10 times more often (rung 9: 103 fills on 26 coins against 10 on 5). Is the event clock set aside, or must V from the whole leg / a cooling time be run? And did R1's rule-driven choice (a cell outside the written grid, a fallback written after the look) count against its «worse»?
10. **R4.** `reln_30` is four coins of twelve (family p 0.007, 0.14 once depth is removed, nothing without the approach share); the fade runs against the owner's «enter after the tape fades». Is the owner's reaction on the return answered («no, as he guessed»), or is the test under-powered (12 coins, 985 episodes, features at t_in − 4 ms) and the next step the gate on the sum?
11. **R6 on the right base.** The selector was run on the E1 ungated base with A3 and A5 removed together; top 10 is «better» at exactly 3 with a higher tail. Does the selector go on the R2 base (316 s for one cell, 4.3 × the windows), and A3-only / A5-only first? 115 new coins have no band and 82 of them < 10 trades.
12. **«идиотизм» and one month.** After 1 930 cells on seen data, which row of §4 reduces the owner's nonsense without a count of coins below larger than above, and is R7 (his decision) the only way to leave the seen month?

## 8. Not done, files, run

Not done: the engine on the R2 base for any of §5; a second month; the null of §6; the p15 cell inside R2's grid; the book. R6 is read from its branch (4b5126b24) and is not verified; nothing of R6 was edited. The task card was not edited.

**Where the owner's review points of v2 §4.1 moved** (the table is not repeated): 1 (24 h vs 3 h arm) → R6, A3 and A5 removed together, the asked cell not different; 2, 3 (Kalman gain, step, «почему не по ивентам?») → R1 and R5's memory cells; 4 (gate) and 5 (the rung list) → never swept; 6, 7 («почему 10 секунд?», «почему 15 процентиль?») → R2 (W, floor in %); 8, 12 (target guard, one order per price) → fired 0 times in R3 / R5; 9, 14 (stop / time-out, the exit list) → R5 per stack, R0 on one capital; 10 (latency) and 11, 15, 18 (K1, the cascade, K8) → not re-run; 13 (re-entry) → R3; 16 («долёт до уровня с возвратом») → R2's gate G4; 17 (the taker sweep) → R4 (tape only; the resting book is not testable); 19 (UAI 08.11, IRYS 23.10) → the four episodes are cut by the R2 base (§2.1), the stack by cap and the gate.

Sources, all on master except R6: `kb/task/TK-1125/spec-v2.md`; `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md`; `data/wick-only/{r0-one-capital, r1-event-clock, r2-depth-window-gate, r3-cap-reentry, r4-return-features, r5-stack-exits}/README.md` and csv; R6 `kb/task/TK-1125/data/wick-only/r6-selector/README.md` on `t3/tk1125-r6-top20-natr-selector`. Code that made the tables: `tools/p42/tk1125/spec_v3_tables.py` (`python -I spec_v3_tables.py <repo root> <out dir>`; 5 fragments: the per-coin table of the R2 base, its parts, the named coins under the R5 cells, the R5 add-ons, the two ≥ 30-trade sets; no engine). Speed: base 8 s table script on stored csv (measured, spec v2); this run 0.7 s of script + reading the six READMEs and the R6 README; no engine run.
