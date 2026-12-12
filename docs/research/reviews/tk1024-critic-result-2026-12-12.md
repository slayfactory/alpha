# TK-1024 critic: the result (stage 2; PS-1373 + PS-1374, L-941; branch worktree-agent-a2ea6878be6d34b78 @ 311902fad), 12.12.2026

Verdict: **measurement OK** (the three deviations are explained, none voids a comparison). **Reading: FIX** (7 lines, text and two missing columns; no rerun of the engine, no owner question).

Owner words used (verbatim): 12.12 «давай что то прогоним» · В-282 «если мы нашли что-то, что не конвертится в бабке, это не dead-end … нужно поразвивать тему» · «7 шагов критика. + как брюс ли говорил "be water my friend" + две оси» · В-273 «широкий стоп понятно почему сработал. пересидка банальная» · TK-998 «ну и нахуй мне такой стоп у меня будет ликвидация позиции по марже в любом случае».

My own counts below come from the run rows on srv (`/data/tk1024/run`, the same reader `tools/p42/tk1024/lib.py`, `ev_tape.load_cell`, first-come, cut 13.11.2026), all marked **measured**. Units: % of the deposit at position = deposit; $ at 500 $ = % × 5.

## 1. Deviations: the measurement is rigid, so these come first

| deviation | ruling | ground (measured) |
|---|---|---|
| G0(b): a fresh re-run of the TK-903 line is not byte-equal to L-757 (+4 trades, +28,2 $) | **Explained; does not void any comparison of this task** | All extra rows sit on 4 symbols that are absent from the stored TK-903 file and present in the TK-947 window lists: m01 RVVUSDT, m03 B3USDT ×2, m04 B3USDT ×2 + DUSDT, m05 MLNUSDT. With these symbols removed, the fresh file equals the stored one byte for byte in m01, m03, m04 and m05. No shared trade moved and no row is missing (c5n is p = 3, so nothing is displaced). The cause is the universe, not the binary. The tables of TK-1024 stand on G-off (18 stored TK-985 cells byte-equal in 16 of 16 windows), so every Δ is on one universe. Only one thing follows: the TK-985 base levels (+3,05 · +3,20 · +3,85 · +3,85) are not on L-757's universe and must not be quoted as «the L-757 line». The card does not quote them that way. The card line «m04 / m05 extras not checked» is now checked (FIX 7). |
| `--keep-orders` ON | **Inert on money** | Registered before the run (PS-1374 A9). The stored loader needs `short-orders.csv`, so the stored reference cells also carry orders. G-off is byte-equal on the trade files. The cost is disk only (0,46 GB). |
| PS-1373 «breakeven after a take» sentence wrong | **No number changes; one mechanism is void** | The base graph is `be 1 bm 1` (no breakeven). `bm 1` is byte-equal to its base in every cell, and `bm 2` differs only in the exit-kind label at (2,5; ×1), with Δ 0,00. So M3 «the far take delays the breakeven» never applied. F1's label «first-take / breakeven shift» loses its breakeven half, and the first-take half stands (section 3). The 8 E1 cells per line were spent on an inert lever and are in the trial counter. |
| **Not listed by the executor:** the affected-setups Δ against the same-count month-stratified null (p50 / p95). PS-1373 §7 promised it as an info column, and §6 promised it beside every M-count | **Missing column (FIX 2)** | `grep null` over report.md and tools/p42/tk1024: absent. It does not change any Δ. But RULEBOOK §4 «кандидат» = «> p95 in one year and > p50 in the other», so H-374 cannot carry the label «candidate» from this run until the column is printed. |

Trial counter ≤ 162 + 78 = ≤ 240: correct. Look-ahead, fills, fees (VIP 3, 1,4 / 3,5 bps, rebate), latency 4 ms, engine fill line: unchanged from TK-999 (frozen binary `65dcbf12`, G-off): OK.

## 2. The first number: what pays for «перехай 40 → 60»

**K0N 2025: «40 → 60» is mostly an artefact of one day (measured).** The base and both (6 %; ×2) share a P&L high on 21.08.2025. The base sets a new high on 25.09 by **+0,17 % (+0,85 $)** (+0,30 → +0,47 %). That splits its own flat stretch into 35 days (21.08–25.09) and 40 days (25.09–04.11, depth 8,0 %). Without that +0,85 $, the base's перехай would be **75 days** (21.08–04.11). Both (6 %; ×2) starts the same stretch from a higher peak (+5,10 % on 21.08): the wide stop skipped August's base stops (base August 5 stops · −32 $, cell 1 · −15 $). It misses the 25.09 high by 0,69 % and sets a new high on 20.10: **60 days, depth 5,5 %**. Both (10 %; ×2) runs 67 days, 21.08–27.10, depth 7,3 %. So in K0N 2025 the cell's flat stretch is *shorter and shallower* than the base's in substance (60 d / 5,5 % against 75 d / 8,0 %), and *longer* by the metric because of +0,85 $. **K5N 2025 (527 of its 528 trades are K0N trades) reads the other way: base 41 → both 6 % 25, both 10 % 31.** The first number at this n is fragile in K0N 2025, not a property of the lever.

**What fills the 60-day stretch of both (6 %; ×2), 21.08–20.10.2025** (measured): stops 5 · −76 $ (−15,2 %), small minuses 50 · −33 $, wins 38 · +110 $, tail ≤ −5 %: none. These are Sept–Oct 2025 (alt market −23 % and −49 %): the far take turns wins into small minuses at ≈ the rate of the wins it enlarges. Both (10 %; ×2), 21.08–27.10: 3 tails · −75 $ (XNYUSDT 22.08 −5,0 %, HOLOUSDT 14.09 −5,1 %, TURBOUSDT 13.10 −5,1 %), 60 small · −42 $, 40 wins · +118 $. **At S 10 the stretch is paid by the −5 % tails; at S 6 it is paid by five −3 % stops.**

**K0N 2026: 49 → 54 is real and belongs to the far take.** The base's longest stretch is 13.02–03.04, 49 d, depth 4,6 %. Far take alone, both 4 % and both 6 % share another one, 02.06–26.07: 54 d, depth 4,4 / 5,7 / 7,5 %. Inside it, both 6 % has stops 3 · −45 $, small 37 · −27 $, wins 26 · +74 $. The base's own June–July stretch is 44 d (12.06–26.07, depth 3,7 %), with small 19 · −11 $. The far take adds ≈ 10 days and ≈ 18 small minuses to the June–July flat. The wide stop alone shortens 2026: S 10 alone 32 d, S 6 alone 43 d. So do both 8 % and both 10 % (37 / 32 d), because their 10 % stop skips the June stops. K5N 2026 agrees: far take alone 35 → 54, both 6 % 61, both 10 % 37.

**The price in money, both (6 %; ×2) against the base, 16 months K0N** (from the card's K0N table, summed): stops **42 · −326 $ → 14 · −229 $** (avg −7,8 $ → −16,4 $; one tail SQDUSDT 30.11.2025 −31 $ = −6,2 %); small minuses **239 · −147 $ → 329 · −211 $** (avg −0,62 → −0,64 $); wins **334 · +727 $ → 265 · +860 $** (avg 2,18 → 3,25 $). Max DD 8,0 / 4,6 % → 6,4 / 7,5 % (40 / 23 $ → 32 / 38 $). Monthly stops n · $ and small n · $ for base / both 6 / both 10 by month (measured; the card has only net and the stop count; RULEBOOK §5 asks for them by month):

| month | base: stops · small · tail · wins ($) | both 6 %; ×2 | both 10 %; ×2 |
|---|---|---|---|
| 2025-08 | 5·−32 · 12·−6 · 0 · 13·+27 | 1·−15 · 18·−8 · 0 · 11·+35 | 0 · 18·−8 · 1·−25 · 11·+35 |
| 2025-09 | 4·−32 · 18·−12 · 0 · 19·+43 | 2·−30 · 19·−14 · 0 · 17·+54 | 0 · 20·−16 · 1·−25 · 16·+53 |
| 2025-10 | 7·−51 · 31·−21 · 0 · 38·+73 | 2·−30 · 44·−28 · 0 · 28·+83 | 0 · 43·−28 · 1·−25 · 27·+78 |
| 2025-11 | 2·−20 · 21·−14 · 0 · 37·+87 | 0 · 30·−20 · 1·−31 · 29·+121 | 0 · 30·−20 · 1·−51 · 29·+121 |
| 2025-12 | 2·−13 · 17·−9 · 0 · 21·+58 | 0 · 22·−13 · 0 · 17·+59 | 0 · 22·−13 · 0 · 17·+59 |
| 2026-01 | 4·−26 · 11·−5 · 0 · 18·+57 | 2·−30 · 16·−10 · 0 · 15·+78 | 1·−25 · 15·−10 · 1·−26 · 15·+78 |
| 2026-02 | 1·−15 · 13·−9 · 0 · 24·+46 | 0 · 17·−12 · 0 · 21·+58 | 0 · 17·−12 · 0 · 21·+58 |
| 2026-03 | 2·−13 · 15·−6 · 0 · 13·+26 | 1·−15 · 21·−10 · 0 · 8·+26 | 0 · 21·−10 · 1·−25 · 8·+26 |
| 2026-04 | 3·−27 · 13·−9 · 0 · 22·+54 | 0 · 19·−13 · 0 · 18·+57 | 0 · 19·−13 · 0 · 18·+57 |
| 2026-05 | 2·−13 · 17·−8 · 0 · 27·+63 | 1·−17 · 24·−10 · 0 · 21·+84 | 0 · 25·−11 · 0 · 21·+84 |
| 2026-06 | 4·−40 · 18·−11 · 0 · 22·+50 | 3·−45 · 22·−15 · 0 · 19·+59 | 1·−25 · 23·−16 · 0 · 20·+60 |
| 2026-07 | 2·−20 · 11·−7 · 0 · 18·+36 | 0 · 18·−13 · 0 · 13·+33 | 0 · 18·−13 · 0 · 13·+33 |
| 2026-08 | 2·−12 · 15·−9 · 0 · 19·+31 | 1·−15 · 20·−15 · 0 · 15·+46 | 1·−24 · 20·−15 · 0 · 15·+46 |
| 2026-09 | 1·−7 · 10·−6 · 0 · 20·+39 | 0 · 17·−13 · 0 · 14·+36 | 0 · 17·−13 · 0 · 14·+36 |
| 2026-10 | 1·−7 · 13·−11 · 0 · 17·+18 | 0 · 17·−13 · 0 · 14·+15 | 0 · 17·−13 · 0 · 14·+15 |
| 2026-11 | 0 · 4·−3 · 0 · 6·+19 | 0 · 5·−4 · 0 · 5·+16 | 0 · 5·−4 · 0 · 5·+16 |

(tail = trades ≤ −5 % whatever the exit kind; a 10 % stop costs ≈ −25 $ (−5 %) per hit, a 6 % stop ≈ −15 $ (−3 %).) Small minuses are higher in the cell in 16 of 16 months (+64 $ in all). That is the far take's steady price. Stops are lower in 12 of 16 months. Wins are higher in 9 of 16 months, concentrated in 2025-11, 2026-01, 2026-05 and 2026-08.

## 3. Two axes, per lever and the combination

| lever | the card claims | my cell | why (measured unless marked) | what moves it |
|---|---|---|---|---|
| far take alone (S 2,5; ×2) | plus in 4 of 4; «rests on ≤ 5 setups»; interval touches 0 | **unclear, leaning false plus as a standalone lever; true plus possible as a regime lever** | Δ16 +0,63 [0,00; +1,38]. Without the top 5 setups ≤ 0 in 4 of 4. Without the best month 2025 +0,26, 2026 −0,06. It pays in the down tercile of alt-market months (+1,80) and gives nothing in the up tercile (−0,01): 2 of 5 months carry it. It lengthens перехай in 2026 (K0N 49 → 54, K5N 35 → 54). | Toward true plus: the regime-conditioned ladder (E4) on unseen days. Toward false plus: E4 with a twin by price alone that earns the same. |
| wide stop alone, S 10 | plus in 4 of 4; interval covers 0 | **unclear; false plus possible (tail under-sampled)** | Δ16 +1,06 [−0,60; +2,66]. Without the top 5 ≤ 0 in 4 of 4. 6 tails ≤ −5 % in 16 months, plus RIVERUSDT −10,15 % in the 27 used-up days (side: −8,52 against the base). His «пересидка» measured: 19 of the 42 base stops end ≥ 0. | Tail rate on more days; the lev-3 margin row (−30,7 % of margin per tail). |
| wide stop alone, S 6 (found after the look) | in the axis line | **true plus possible** | Δ +2,11 · +1,11 · +1,51 · +0,61; Δ16 +1,42 [+0,23; +2,53]. 1 tail (−6,2 %); 17 of 42 base stops end ≥ 0, 28 better than −2,5 %. Shortens 2026 перехай (43 against 49). | Own prereg on unseen days. |
| both, S 4–8 × M 2–4 (the block) | candidate, found after the look | **true plus possible (seen data); «candidate» not earned yet** | A plateau, not a spike: 15 cells, each plus in 4 of 4. Δ16 K0N +1,36 … +2,08, every 90 % interval above 0 at M 2. b6 holds without the top 5 (+1,06 · +0,21 · +0,03 · +0,03), unlike S 4 and S 10. It also holds without the best month (+3,05 · +1,10 · +1,34 · +0,77); month Δ > 0 in 12 of 16 (K0N). Against: the null was not printed; the перехай bar of В-267 (≤ base × 1,25) fails on K0N 2025 (60 > 50; the +0,85 $ artefact) and on K5N 2026 (61 > 44); the 27 used-up days went the other way (b6 −4,23, b4 −1,70 against the base; n = 24 trades, RIVERUSDT carries the tail). | The null (FIX 2), then a forward window on his word (В-185). |
| both (6 %; ×2) as the point | «+3,42 / +1,48, 60 / 54 days» | **the point is not the claim; the block is** | Best of 12 steps on the S axis at M 2, and of ≈ 73 K0N cells. Its neighbours sit within noise: S 5 +2,58 · +0,88, S 8 +3,50 · +1,15. Adjacent S steps differ on 9–15 setups a period. Adjusted for being picked from 12 steps (guess: Bonferroni-type widening ×1,6), its Δ16 interval would reach ≈ 0. | Read as «S 4–8», never «S 6». |
| both (10 %; ×2) | the old lead | **unclear; same block, worse tail** | 4 + 2 tails; the best 2026 перехай (32 / 37 d); its 2026 intervals clear 0 in both lines (K0N [+0,01; +3,26], K5N [+0,42; +3,04]). | Tail rate; lev-3 row. |
| S 15 / S 25 | mixed | **true minus possible in 2025, unclear in 2026 (outsider kept)** | S 25 2026 +1,84 / +1,13, 2025 −1,72 / −2,71. Unreachable at lev 5 (5 trades past D5). | Lev-3 row only. |

**«4 of 4» is «2 of 2 years»**: K5N ⊂ K0N (527 of 528 K5N trades are K0N trades, measured). The weak points of the card say so, but the lead table still reads «plus in k of 4» as four observations (FIX 3).

**«The first-take distance carries it»**: F1 as written is **mixed**, and the card says so. The next sentence goes further than the label: «fat-tailed continuation … is not what this lead is made of». The contrast is also mis-named. Moving the first take from 1 to 2 NATR is itself a bet on continuation, the near part of it. What the cells show (found after the look) is **near continuation (1 → 2 NATR) pays, the far tail (5 → 10 NATR) adds ≈ 0**: (1;10) gives +0,21 / +0,22 in 2025 and −0,21 / −0,16 in 2026. The ladder has 8 takes between t_low and t_high, so (2;5) moves the whole lower half of the ladder, not one take (FIX 4).

**«The 2026 gap sits inside noise»**: correct as the A5 label (every gap interval covers 0; it sees ≥ 1,4 pp for the far take, ≥ 4,9 pp for the 10 % cells). Pushed the other way: 2026 is not «the weak year» of the combination. It is the steady one: 11 months, and of the 4 per-period intervals of the lead cells that clear 0, 3 are 2026 (b10 K0N [+0,01; +3,26], K5N [+0,42; +3,04]; S 10 alone K5N [+0,06; +2,27]), 1 is 2025 (far take alone K0N [+0,27; +2,91]). 2025's bigger Δ is 5 months, and the far-take half of it is mostly 2025-11.

## 4. RULEBOOK §5 numbers: present or not

- перехай first, its axis (exit day) named: present. Its **margin** (size of the deciding new high) and the second stretch: absent → FIX 1.
- DD % and $, WR, Sharpe, R:R, stops n · Σ, small n · Σ, wins n · Σ, tail, worst month, months ≥ 3 %: present by year. Max stops in a row: present (cells tables).
- Stops n · $ and small n · $ **by month**: absent (net and the stop count only) → FIX 5 (the table of section 2 can be pasted).
- Avg win / avg loss with counts: derivable from n · Σ; no median, no mixed per-trade mean: OK.
- Trade-by-trade list: present for 4 pairs. Absent for both (6 %; ×2), the cell the brief now quotes first → FIX 5.
- Sum without top 3–5, best month, best coin: present for far take alone, S 10 alone, b10, b4; for b6 only in this record (best coin not counted) → FIX 5.
- «Σ 16 months» rows (card :105, data/monthly.md:21, :51) and the «Sixteen-month numbers» block (card :137) sit side by side per variant. Digest 11 says «never compare variants by Σ $» → FIX 6 (label them registry rows).
- Null p50 / p95 (RULEBOOK §3 :40, PS-1373 §7): absent → FIX 2.

## 5. FIX list

1. `kb/task/TK-1024.md:80` → after «Reading of the first number» add: «K0N 2025: the base's 40 d = 35 + 40 split by a new high of +0,17 % (+0,85 $) on 25.09.2025; without it 75 d (21.08–04.11, depth 8,0 %); both 6 % 60 d (21.08–20.10, depth 5,5 %; stops 5 · −76 $, small 50 · −33 $, wins 38 · +110 $), both 10 % 67 d (3 tails · −75 $). K0N 2026: the far take sets the 54 d (02.06–26.07, +≈ 18 small minuses against the base's June–July stretch of 44 d). перехай at this n is fragile; K5N 2025 reads the other way (41 → 25).»
2. `kb/task/TK-1024.md:147` and `:160` → compute the affected-setups Δ against the same-count month-stratified null (p50 / p95; `tools/p42/affected.py`, 400 draws) for far take alone, S 6 alone, S 10 alone, both 4 / 6 / 8 / 10 at M 2, from the stored rows (no engine). Until it is printed, H-374 / L-941 read «direction (unclear), candidate bar not computed» and not «candidate». Add the missing column to the deviations line.
3. `kb/task/TK-1024.md:23` (lead table header) and `data/report.md:13` → «plus in k of 4 (K5N ⊂ K0N, 527 of 528 trades: two nested views of 2 years)».
4. `kb/task/TK-1024.md:118` → replace «So «fat-tailed continuation beyond the ×2 distance» is not what this lead is made of» with «F1 mixed as written. Descriptive, found after the look: the money sits in the near continuation (the lower half of the ladder moved from 1 to 2 NATR), and the far tail (5 → 10 NATR) adds ≈ 0 (+0,21 / +0,22 in 2025, −0,21 / −0,16 in 2026)».
5. `data/monthly.md` (and the card's monthly block :84) → add stops n · $ / small n · $ / tail / wins n · $ by month for base, both 6 %, both 10 % (section 2 table). Add `data/changed-both-6-2-K0N.csv` / `-K5N.csv` and the b6 leave-outs (top 5 +1,06 · +0,21 · +0,03 · +0,03; best month +3,05 · +1,10 · +1,34 · +0,77; best coin: count it).
6. `kb/task/TK-1024.md:105`, `:137`; `data/monthly.md:21`, `:51` → mark «Σ 16 months» as a registry row: «not a comparison of variants (digest 11); compare by pp a month per period and перехай».
7. `kb/task/TK-1024.md:21` → G0(b): «explained: the 7 extra rows are on B3USDT, RVVUSDT, MLNUSDT, DUSDT (in the TK-947 lists, absent from the TK-903 file); with them removed, fresh = stored byte for byte in m01 / m03 / m04 / m05; the binary reproduces L-757 on every shared trade; the TK-985 base levels are on the wider universe».

## 6. Seven moves, one line each

The speaker off the sentence: «both 6 % is the lead» is the executor's post-look pick; the block S 4–8 × M 2–4 is the data's. The number answers «Δ pp a month on seen days at first-come one position», not «what the bot earns». The object: the data see the exit path (engine fills on the proven tick store), so yes. His words in the measure: «пересидка» is his and measured (M4); «страховка» stays his inverted point (the exit comes first) and is not answered by this batch. The bar could see ≥ 1,3–1,8 pp per 16 months at 90 %, so the block's +1,4…+2,1 is just above it and any single neighbour step is below it. Open the sum: stops +97 $, small −64 $, wins +133 $ (b6 against the base, 16 months). Push the other way: the 2025 перехай penalty is +0,85 $ of the base, and 2026 is the steady year, not the weak one.

## 7. Development (relay uncut)

- **What part works and why (seen data, measured):** the wide stop in the S 4–8 band turns half of the base stops into exits ≥ 0 or small minuses (his «пересидка»: of 42 base stops, under S 6 14 stay a stop, 17 end ≥ 0, 1 tail). The far take converts win rate into win size (WR 52 → 42 %, avg win 2,18 → 3,25 $), and the price is a steady +64 $ of small minuses over 16 months. Together they form a 15-cell plateau, plus in both years in each cell. b6 also holds without its top 5 setups and without its best month. Reported as good; the one caveat that changes the decision: seen data, and the 27 used-up days went the other way (n = 24, one tail).
- **Next 1: the S 4–8 × M 2–4 block to its own prereg on unseen days** (forward window on his word, В-185), read as a block, with the null and the перехай bar printed with its margin. The S 4 / 5 / 6 / 8 cells stay side by side; none is crowned.
- **Next 2: the far take as a regime lever (E4):** it pays in the sharp-fall months (down tercile +1,80, up −0,01; 2025-11, 2026-01, 2026-05). The ladder scale is set by the alt-market state known at entry, with a twin by price alone. The near ladder (×1) stays the default in quiet months.
- **Next 3: choose M by перехай, not by pp:** the far take lengthens the 2026 flat (+10 d, +18 small minuses in June–July), and the wide stop shortens it. Read S 6 × M 1 (Δ +2,11 · +1,11 · +1,51 · +0,61, перехай 64 / 43, DD 6,2 / 7,1) and S 6 × M 1,5 (+3,02 · +0,99 · +1,96 · +0,63) as the перехай-friendly rows of the block.
- **Next 4: near continuation, titrated:** t_low 1,25 / 1,5 / 2 / 2,5 with t_high 5 fixed ((2;5) already gives +1,21 · +0,57 · +0,56 · +0,73), plus the take share (q75 +1,49 · +0,41 · +0,75 · +0,60, which holds better without the top 5 than q25).
- **Next 5: his «в моменте менять стоп и его длину» (E3):** keep the wide stop only while the squeeze-revert state holds, and tighten it after the first take or on stuck. The seed is the 42 base stops (17 revert ≥ 0 under S 6, 6 become −5…−10 % tails under S 10). This is the event-driven development; this batch had no event cell.
- **Next 6: the money at his margin:** the lev-3 row (S 6 stop ≈ −3 % of the deposit = −9 % of a 500 $ margin per hit; S 10 tail −30,7 %), and the `sn` NATR stop for the 9 tail coins (XNY, HOLO, TURBO, SQD, CYS, H, SPACE, VELVET, TUT).
- **Outsiders kept alive:** far take ×0,5 / ×0,75 (negative here) as the up-tercile / quiet-month row; trail ×4 / ×4 (+0,74 · +0,83 · −0,44 · +0,97) as another definition of «far»; S 25 (2026 +1,84 / +1,13, unreachable at lev 5) only as a 2026 observation; S 2 in 2026 (+0,09 / +0,15) with re-entry on its own stop; `tn`, the take at the next level (a far take defined by the market).
- **Measurement path for every П-42 report:** print перехай with the size of its deciding new high and the second-longest stretch. A +0,85 $ high must never again decide «40 against 60».
