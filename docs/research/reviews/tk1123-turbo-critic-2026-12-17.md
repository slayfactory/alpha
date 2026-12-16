# TK-1123 · turbo-critic · a leap toward ≥ 3 % a month in most months, on the vessels · 2026-12-17

Labels: **m** = measured (a number of a card, a Chronicle entry or a count on stored rows), **model** = arithmetic over measured numbers, **guess** = neither. No engine run, no srv compute. Everything below is seen data unless a line says otherwise; nothing here is a verdict on a study, it is a plan with counted ceilings.

**Verdict: FIX (framing, three lines; no measurement attacked).**
1. «2025 год вообще минусы или 0» holds for 2025-08 … 10 only: 2025-11 +10.46, 2025-12 +7.16 (m, `kb/task/TK-1001.md:33-34`); the bar-era months 2025-01 … 07 of the same line are −3.47 / +6.55 / +5.39 / +2.81 / +4.86 / +0.36 / +3.75 (m, `docs/research/reviews/tk983-slots-critic-2026-12-10.md:56-63`, minute-bar universe, weaker than the tick era).
2. «why are these three months ≤ 0» has no cause in the recorded data, only a sum: 5.4 extra stops and 8.7 missing wins at ordinary sizes (§ 1). The months are what 38 trades a month at these odds give by arithmetic (§ 1.3): the target «most months ≥ 3 %» is a property of the month mean against the month spread, not of those three months.
3. The brief's lever (a) «long fills the months where short is flat» has no recorded count at the K0N configuration: not counted (§ 2a). The ledger pair (b) is NOT in the base (`tools/p42/tk985/cells3.txt:1`: `s=2.5`, no `t_low` / `t_high`).

## Owner words (verbatim) and the framing check

«и мы не имеем понятия как сделать прибыль в каждом месяце или не в каждом но в большинстве без плеча от 3%?» · «есть идеи как сделать качественный скачок? по сообщающимся сосудам» · «да но ты смотри 2025 год вообще минусы или 0. отдавай».

| condition | whose | changes the object? |
|---|---|---|
| ≥ 3 % a month, most months, no leverage, framed on the vessels | his | — |
| «most» counted as ≥ 9 of 16 months (and ≥ 12 of 16 beside) | ours | no — both printed |
| base = K0N + e (`x_e25_cn`) | ours | K5N + e beside: 2025-08 … 10 −1.96 / +5.16 / +0.03 (m, `kb/task/TK-1001.md:89`) |
| the candidate list a – d | ours (coordinator) | yes for (a): «a second leg» was narrowed to the long mirror; a recorded second leg exists and is not the long one (§ 2e-2) |
| «a leap» read as one lever | ours | yes — `docs/research/VESSELS.md` § 2: the rung is the target of the SUM of levers; read here as the sum |
| «2025 … минусы или 0» read as 2025-08 … 10 | ours | see FIX 1 |

## 1. Why 2025-08 … 10 are ≤ 0 — the sum opened by the four vessels

Source: the 639 base trades of TK-1001 / TK-1000 (`docs/research/reviews/tk1001-critic-2026-12-11/critic_trades.csv`, equal to `kb/task/TK-1001/data/month.csv` on all 17 months); count `tools/p42/tk1123/count.py`, output `kb/task/TK-1123/count.txt` (m). % of the deposit, position = deposit, entry day UTC.

### 1.1 The vessels by month

| month | trades N | stops n × L = Σ | small n × S = Σ | wins n × W = Σ | net |
|---|---|---|---|---|---|
| 2025-08 | 30 | 5 × −1.28 = −6.42 | 12 × −0.09 = −1.12 | 13 × +0.42 = +5.40 | −2.14 |
| 2025-09 | 41 | 4 × −1.59 = −6.35 | 18 × −0.14 = −2.48 | 19 × +0.45 = +8.61 | −0.22 |
| 2025-10 | 76 | 7 × −1.47 = −10.30 | 31 × −0.14 = −4.26 | 38 × +0.38 = +14.55 | −0.01 |
| 2025-11 | 60 | 2 × −1.98 = −3.95 | 21 × −0.14 = −2.90 | 37 × +0.47 = +17.30 | +10.46 |
| 2025-12 | 40 | 2 × −1.29 = −2.59 | 17 × −0.10 = −1.78 | 21 × +0.55 = +11.52 | +7.16 |
| 17 months pooled | 37.6 a month | 7.2 % of trades × −1.56 | 39.3 % × −0.12 | 53.5 % × +0.43 | +2.65 a month |

### 1.2 The gap against the pooled odds (m)

2025-08 … 10: 147 trades, expected +10.38 at the pooled odds, actual −2.36, gap −12.74 pp:

| vessel | n (expected) | count effect, pp | size effect, pp |
|---|---|---|---|
| stops | 16 (10.6) | **−8.44** | +1.86 (each stop smaller than pooled: −1.44 against −1.56) |
| wins | 70 (78.7) | **−3.75** | −1.66 (2025-10: W +0.38) |
| small minuses | 61 (57.7) | −0.40 | −0.35 |

Per month the same picture: stop count −4.42 / −1.63 / −2.38, win count −1.32 / −1.27 / −1.16. 2025-11 … 12 is the mirror: stops 4 where 7.2 are expected (+4.98), wins 58 against 53.5 (+1.93), W larger (+3.79).

**Answer to the four questions of the brief.** Fewer trades — no: 30 / 41 / 76 against 37.6 a month, 2025-10 is the busiest month of the 17. Smaller W — no: +0.42 / +0.45 / +0.38 against +0.43. Larger L — no: −1.28 / −1.59 / −1.47 against −1.56. More stops and fewer wins — yes: two thirds of the gap is 5.4 extra stops, a third is 8.7 missing wins. Market regime — not found: the median coin FELL in all three months (−2.5 / −8.9 / −27.5 %), month result against the market ρ +0.13 [−0.30; +0.52], the traded coin itself −0.023 [−0.113; +0.066] (m, `kb/task/TK-1001.md:19, 82-83`).

**What the data can and cannot see.** Seen: counts and sizes of the three lines by month; the market at month / week / day / 24 h / 4 h / 1 h before the entry; 15 features of the stops — none separates the stretch (`docs/research/reviews/tk1001-critic-2026-12-11.md` § 4). Not seen: why a given short was stopped (the order book and tape in the minutes around the entry were not read for these months); a real regime of ±3 pp a month — the shuffle test sees it in 33 of 100 (`kb/task/TK-1001.md:22`); the stretch itself is 16 stops against 10.6 at p 0.067, a split chosen after the outcome. So «bad luck at constant odds» is not refuted and not proven; no rule can be built on «2025-08 … 10 was a regime».

### 1.3 The arithmetic of «most months ≥ 3 %» (the part the four-vessel sum shows and the list a – d misses)

Per trade (m): mean +0.0706 %, sd 0.675 %. A month of 38 independent trades at these odds: mean +2.68, sd 4.15 → **a month ≥ 3 % in 47 of 100, a month below 0 in 26 of 100** (model: 40 000 draws from the 639 trades). Observed: 8 of 17 (47 %) and 5 of 17 (29 %). The base is delivering exactly its odds; three flat months in a row is the middle of the shuffle (−2.54 against ours −2.36, `kb/task/TK-1001.md:21`).

The variance of a trade sits in the stops (47 %) and the wins (49 %); small minuses 4 % (m). What each vessel does to the month, by arithmetic only (model, never-errs, not rules):

| change | month mean | sd | month ≥ 3 % | month < 0 | ≥ 9 of 16 months ≥ 3 % |
|---|---|---|---|---|---|
| base, 38 trades | +2.7 | 4.15 | 47 % | 26 % | 31 % |
| all stops removed (the stop ceiling, +4.2 pp) | +6.9 | 2.95 | 92 % | 0 % | 100 % |
| half of the stops removed | +4.7 | 3.67 | 69 % | 9 % | 91 % |
| all small minuses removed (+1.8 pp) | +4.5 | 4.09 | 65 % | 13 % | 84 % |
| wins × 1.5 | +7.0 | 5.30 | 78 % | 9 % | 99 % |
| trades × 1.5 at the same odds | +4.0 | 5.11 | 58 % | 21 % | 67 % |
| trades × 2 (a second leg with the short's odds) | +5.4 | 5.90 | 66 % | 18 % | 86 % |
| trades × 3 | +8.1 | 7.18 | 76 % | 13 % | 98 % |

Reading: (i) no single realistic lever makes «every month»; «most months» (≥ 9 of 16) needs about +2 pp of month mean, or the stop line halved; (ii) the stop vessel is the only one that raises the mean AND cuts the spread; (iii) more trades at the same odds raise the mean and the spread together — they buy «most months», never «no minus months» (18 of 100 months stay below 0 at × 2).

## 2. The levers as VESSELS § 2 rows

### (b) Wide insurance stop, with and without the far take — the stop vessel. Rank 1.

| field | content |
|---|---|
| vessel | stops (n ↓, L ↑ per stop), with the far take also wins (W ↑, n ↓) and small minuses (n ↑) |
| reason | 28 of the 42 base stops come back inside a 6 % stop and end at +0.16 % on average; 38 of 42 big stops never go 10 bps our way before the 2.5 % stop, i.e. the 2.5 % stop is hit by the first push, not by the move (m, `docs/research/VESSELS.md` § 6, § 3) |
| in the base? | **no** — `x_e25_cn` is `s=2.5`, M 1 |
| ceiling (never-errs, m) | stop line: −71.7 pp in 17 months = 4.2 pp a month (with fees 4.08, `kb/task/TK-1110.md:22`); on 2025-08 … 10: −23.07 pp = **7.7 pp a month** |
| size of the move, recorded (m) | ledger § 5: both +2.30 / +1.34 (K0N 2025 / 2026); 16-month cell «both 6 % × 2» +2.08 pp a month (Σ 83.83 against 50.47, `kb/task/TK-1024.md:130-146`); walk-forward picks LAD_K0N (158 of 161 picks carry `s` ≥ 4) +1.94 on the 11 test months 2026, worst month +1.02, 0 months below 0 (`docs/research/reviews/tk1110-turbo-critic-2026-12-15.md:87`) |
| on 2025-08 … 10 (m) | base −2.14 / −0.22 / −0.01 → both 6 % × 2 **+2.35 / +1.85 / +4.90** (hard stops 16 → 5); stop 10 % alone +0.24 / +1.14 / +5.06; far take alone −1.67 / +0.64 / −0.07 (the far take does nothing in these months — the lift is the stop). The reversed walk of TK-1110 (picks trained on later months, these three months are test folds): LAD_K0N Δ +4.70 / +1.45 / +6.50 → +2.56 / +1.23 / +6.49; PORT_K0N Δ +3.74 / +3.30 / +4.96 (`kb/task/TK-1110/results/stage2/stage2.csv`; fold order inferred from the two months the TK-1110 record names) |
| months ≥ 3 % (16 months, seen) | base 8, both 6 % × 2 10 (1 month below 0, worst −0.14), LAD picks 11 (0 below 0; reversed folds 2025 + expanding folds 2026, model sum of base month + fold Δ) |
| price in the other vessels | small minuses more negative in 16 of 16 months (+64 $ of small minuses at 500 $); a tail: 1 trade at −31 $ (6 %) or 6 at −178 $ (10 %) in 16 months; drawdown 4.65 → 6.99 % (LAD) |
| opposite direction (m) | tighter stop `s` 1.0 – 2.0 × far take: «2026-only candidate», −0.9 … +1.5 in 2025-08 … 12, month about the base at position = deposit (`docs/findings/vessels-2026-12-10.md:108`); `s 3` −0.25, `s 4` +0.77 (`kb/task/TK-1110.md:56`); return exit OFF with `s 6` (RET) = −25.87 % in 2025-10 and −10.55 % in 2025-12 on the reversed walk — the wide stop pays only with the return line ON |
| tail read (§ 6) | at 4 – 10 % the plus side is reached as often or more; the minus tail overtakes at ≈ 13 %; S 6 saves 28 / crosses 14 at −3.27 %, S 10 saves 33 / crosses 9 at −5.58 % |
| data that sees it | the tick store (stop and take are prices of our own trade) — sees the object fully; fills past the wide stop measured on one trade (6.5 – 8.3 bps) |
| attack | (1) by construction a stop lever shows most where the stops clustered: 34 % of the cell's 16-month Δ sits in 2025-08 … 10 (19 % of the months); its forward size is the pooled +1.9 … +2.1, not the +3.8 … +4.2 of these months. (2) Ten changed trades carry 110 % of the LAD Δ on the headline walk (without them −0.19; reversed +0.08): about one saved runner a month is the lever. (3) The 27 unseen days: the 10 % line −12.57 against the base −5.36, one trade (RIVERUSDT −10.15, `kb/task/TK-1000.md:27`); the 6 % line on those days — not counted. (4) Label of the registered reading: «noise at N» (the null clause cannot be met by a gain that holds in every month). (5) E + Δ fill line not computed. |
| pre-registration | ready: TK-1110 «Next» 1 (fine steps 2.5 → 4, `s` 4 … 12, saved / crossed per year, a cap for the crossed trades) at the base portfolio only; forward registration on unseen days only on the owner's word |

### (a) Long breakout as a second leg — the count vessel. Rank 2 (with e-2).

| field | content |
|---|---|
| vessel | wins / small minuses / stops n — more trades; size untouched (the deposit is busy 63.5 h of 497 days = 0.53 % of the time, m; a second leg takes no capital from the first) |
| reason | to be written before the first look: why a break UP of a level pays (the short's reason — a falling coin entered on a break down, 634 of 634 trades — has no mirror yet) |
| ceiling | **not counted**: the count that decides is one `breakout grid --side long` pass over the 16 windows (long trades n, stops n, Σ by month, 2025-08 … 10 first). Model bound: a leg with the short's odds and count adds +2.7 pp a month and moves «month ≥ 3 %» from 47 to 66 of 100 (§ 1.3) |
| what is recorded about a long (m, another engine configuration, many simultaneous 500 $ trades, not K0N) | anchor long stop 3 %: +325.70 $ in 298 trades 01.07 – 13.11, «found on these data» (L-334); re-selection Feb – Jun 2026: «не отличается от случайного» (L-436); long A −15.8 $ in 89 days; forward of long B stopped by its own rule after 2 days, −26.84 $ against +2.99 expected (L-468). None of it covers 2025-08 … 10 |
| opposite direction | the mirror IS the opposite direction of the base; the other reading — «long only in the months where the short is flat» — is not a rule: nothing recorded tells a flat month in advance (§ 1) |
| does long fill 2025-08 … 10? | not counted. The market fell in all three months (median coin −2.5 / −8.9 / −27.5 %); for the short the market explained nothing, so it is no argument for the long either |
| data | the tick store sees it; the grid's long side equals the engine on 16 windows × 2 sides (TK-1116) |
| pre-registration | **the most valuable place to register before the first look**: the K0N-configuration long side is the one object here whose 16 months nobody has read — a reading rule written now (month table, the three months, walk-forward) is a true out-of-sample read at the cost of minutes |

### (c) Skip the short when a buy wall ≥ 20 000 $ stands within 10 bps under the level — stops / wins. Rank 4.

| field | content |
|---|---|
| ceiling (m) | 60 trades of ≈ 616 lose −6.16 % → +0.40 pp a month (2025 +0.65 / 2026 +0.28); this IS the never-errs number of the rule (it skips all 60) |
| on 2025-08 … 10 | per month not recorded. Bound (model): the whole 2025 gain is 5 × 0.65 = +3.25 pp; if all of it sat in the three months, +1.08 pp a month — it cannot turn −2.36 into three months ≥ 3 % |
| price | wins 33 of 100 in the skipped set are lost; cut chosen after the look, one wall size |
| opposite direction (m) | trade only the wall set: −6.16 % (minus, consistent); the long side of the same object — limit buy before a sell wall — +52.9 bps better than without a wall, the trade itself +11.2 bps ± 25 (`docs/research/reviews/tk997-critic-2026-12-11.md`) |
| data | order book at our fill (`/data/tk988/out2/run`) — sees the object |
| pre-registration | ready as a forward read on unseen trades; ≈ 4 wall trades a month → blind for about a year; a ledger lever, small |

### (d) Size: idle deposit, concurrent signals — the size vessel. Rank 5 as a lever, but it is the argument for (a) / (e-2).

| field | content |
|---|---|
| idle deposit (m) | in a trade 63.5 h of 497 days (0.53 %); by month 0.8 … 10.4 h of ≈ 720 h |
| concurrent signals under first-come (m) | setups minus trades: 11 of 650 in 17 months; 2025-08 … 10: 1 / 1 / 5. Ceiling if every skipped setup were taken at the full deposit (it cannot be, В-274) and paid the pooled +0.07 %: +0.05 pp a month |
| opposite direction | split the deposit over simultaneous signals: every line × 0.5, no ratio changes, net ≈ 0; size down after a stop: of 615 trades 5 / 8 / 14 enter within 60 / 120 / 240 min after a stop and none is a stop (`kb/task/TK-1110.md:22`) — nothing to save |
| reading | size multiplies every line and changes no ratio (§ 1 of VESSELS); without leverage the size vessel is full. Its content is the 99.5 % idle time: capital is free for a second leg |

### (e) What the four-vessel sum shows and a – d miss

**e-1. The count vessel is the missing fifth row** (§ 1.3): at fixed odds «most months» is bought by the number of independent trades; the brief's list has it only as «long».

**e-2. A recorded second leg that was positive in 2025-08 … 10: the approach leg I-01 (H-363, `kb/task/TK-975.md`).** Both sides (30-day ceiling → long, floor → short), taker entry 10 bps before the level, take +200 bps beyond, stop 150 bps, 30 min; one position = the whole deposit with compounding, Bybit VIP 3 fees inside, deposit ≤ ≈ 1 000 $ (the book walk eats the edge above ≈ 5 000 $). Overlap with the base 0 of 603 trades, daily correlation +0.02 (m). Months (m, model A, % on equity): 2025-08 … 10 **+1.34 / +7.40 / +4.73**; 16 months mean +4.1, sd 7.0, 7 months ≥ 3 %, 5 below 0, worst −7.84 (2026-11). Month sums with the base (model: two recorded series added, no joint run): base + I-01 → 11 of 16 months ≥ 3 %, 3 below 0, 2025-08 … 10 −0.80 / +7.18 / +4.72; both 6 % × 2 + I-01 → **14 of 16, 2 below 0, 2025: 5 of 5** (+3.69 / +9.25 / +9.63). Against it: 2025 is the minute-bar era («calibrated bars»), one fixed cell found on these data, 2026-11 −7.84 with 6 stops, months spread wider than the base; **parked on the owner's word of 10.12 («не надо ниче прогонять в тупую») as a statistic without a thesis** — reopening is his decision, not a research fork. The part with a reason (critic of TK-975): the run THROUGH an aged level is level-specific (≥ 5 bps further in 90 – 96 % of touches against 78 – 91 % on speed-matched random lines). Opposite direction (m): the fade and the maker entry lose (maker net −8.6 bps, 0 of 13 months).

**e-3. The far-part sleeve p10k4 (TK-1055, wins vessel):** +2.22 pp a month [+0.83; +3.55] against the base, account ≥ 3 % in 12 of 16 months (base 8), but 2025-08 −3.51 (the month becomes −5.65), 09 +3.40, 10 +4.56; the take's own gain over no take +1.10 [−0.04; +2.14], 91 % in 10 keys. It deepens the worst of the three months.

**e-4. Wide coins (H-371) — the opposite of a 3 % lever:** trading only the upper third (24 h range ≥ 35 %) gives month mean +2.0, sd 2.56, month ≥ 3 % in 33 of 100 (model); on 2025-08 … 10 the wide trades are −0.55 / −0.08 / +2.05, the calm ones −1.58 / −0.14 / −2.05 (m). It cuts the spread and the mean together; without leverage the freed deposit cannot be re-used. It stays a mix lead, not a road to «most months».

## 3. Rank — ceiling × chance on 2025-08 … 10

| rank | lever | ceiling on those months | recorded on those months | chance (what the records support) | ready to pre-register | data that sees it |
|---|---|---|---|---|---|---|
| 1 | wide insurance stop 4 – 8 % with the return line on (± far take) | 7.7 pp a month never-errs (m) | +3.8 pp a month (seen cell) · +4.2 (reversed walk); 3 of 3 months above 0, 1 of 3 ≥ 3 % | three recorded readings of one object, all positive in 3 of 3; forward size smaller (+1.9 … +2.1), tail open | yes — TK-1110 «Next» 1 | tick store |
| 2 | a second, uncorrelated leg (count vessel): I-01 recorded; long mirror uncounted | model +2.7 pp a month per leg at the short's odds; no never-errs number exists for unseen trades | I-01: +4.5 pp a month, 3 of 3 above 0, 2 of 3 ≥ 3 % (bar era) · long: not counted | I-01: one seen cell, parked by the owner; long: old records lean to 0 on another configuration | long: yes, the rule before the first look · I-01: only on his word | tick store (long); prints (I-01, 2026) / bars (2025) |
| 3 | far-part sleeve p10k4 (wins) | +2.22 pp a month pooled (m, seen) | +1.5 pp a month; Aug −3.51, Sep +3.40, Oct +4.56 | 2 of 3 months; the take's own part not separated from noise | registered already (PS-1390); forward on his word | tick store |
| 4 | wall skip | ≤ +1.1 pp a month (bound, model); +0.40 pooled (m) | not recorded per month | post hoc cut | yes, forward only; blind ≈ a year | order book at the fill |
| 5 | size / concurrency | +0.05 pp a month (m) | 7 skipped setups | — | no need | engine rows |

**The sum, not one lever (VESSELS § 2).** By the recorded month series, rank 1 alone takes the base from 8 to 10 – 11 months ≥ 3 % of 16 and 2025-08 … 10 from three months ≤ 0 to three months above 0 (one ≥ 3 %); rank 1 + a second leg of I-01's kind reaches 14 of 16 on paper (model, both found on these data, no joint run, no unseen day). That is the shape of a leap the records support: **the stop vessel for the minus months, the count vessel for the mean.** Neither is shown on unseen days; the 27 unseen days lean against the wide stop through one trade.

## Two axes

- **«2025-08 … 10 are luck at constant odds»** — a negative of the kind «no regime found»: NOT REFUTED, NOT PROVEN (blind to ±3 pp a month in 67 of 100). Label, not a closure.
- **«The wide stop lifts 2025-08 … 10»** — a positive on seen data, partly by construction (the lever acts on the line that made the hole). True for the arithmetic of those months; as a forecast it is the pooled +1.9 … +2.1 with a tail. Candidate.
- **«A second leg fills the flat months»** — I-01: positive in 3 of 3 on a weaker measurement (bars), candidate, framing not excluded (one fixed cell); long: no cell — not counted.
- **«Size is the lever»** — a true minus for this definition (no leverage, 0.53 % busy); the direction «use the idle time» stays open and is the second leg.

False positive: the leader, the wide stop — seen cell «both 6 % × 2» Δ +33.37 pp in 16 months: 34 % in 2025-08 … 10 (three of 16 months), best single month 16 % (2026-04), last quarter 2026-09 … 11 −4 % (the lever lost there); LAD_K0N walk-forward Δ +21.38: best month 33 %, last quarter 10 %, ten changed trades 110 % of Δ (without them −0.19 pp a month).
False negative: steadier and lower in profit — stop 10 % alone (+1.06 pp a month, months below 0 2 against 4, worst −1.19 against −2.14) loses 1.0 pp a month to both 6 % × 2; sleeve p05k6 (sd of its monthly V 1.39 against 2.72 for p10k4) loses 1.72 pp a month to p10k4; wide coins only (month sd 2.56 against 4.15) lose 0.7 pp a month to the base; PORT_K0N reversed walk keeps its worst month at +1.00 and 2025-08 … 10 at +1.60 / +3.08 / +4.95 beside LAD.

Scope vs owner words: matches — a plan on the vessels for ≥ 3 % in most months without leverage, his 2025 point answered first from recorded data; wider than the brief in one place (the recorded second leg I-01 and the count arithmetic, which his «качественный скачок» needs and the list a – d lacks); nothing was run.
Speed first: n/a — no engine run and no srv compute; one local stdlib count on 639 stored rows (seconds) and month arithmetic over card tables.

## Development

What works, by the records: the base delivers its odds (47 of 100 months ≥ 3 %); the stop line is the vessel that carries both the minus months and half of the spread; a wider insurance stop with the return line on removed 11 of the 16 stops of 2025-08 … 10 in three recorded readings; the deposit is idle 99.5 % of the time, so a second leg costs no capital; one such leg is already recorded with plus in those three months. Why: the 2.5 % stop is hit by the first push of trades that later come back (28 of 42 inside 6 %); the base's edge per trade is small against its spread, so months follow the count of stops.

Next variants, outsiders included:
1. **Wide stop, the money question first** (TK-1110 «Next» 1): `s` 2.5 → 4 in fine steps and 4 … 12, return line on, base portfolio only; the § 6 saved / crossed rows per year; the month table with 2025-08 … 10 as a named row; the 6 % line on the 27 unseen days (one stored-cell read); a cap for the crossed trades (the a5 rule exits) as the answer to the tail. Outsiders kept beside: stop 4 % alone, stop 10 % alone, `s 7`, the tight stop × far take of 2026.
2. **Long mirror at the K0N configuration**: write the row and the reading rule BEFORE the first look, then one grid pass — months where the short is ≤ 0 first. If the long is flat, the direction «count» is not closed: the entry lines (ENTRY panel: Δ on 2025-08 … 10 +3.74 … +5.18 / +1.52 … +3.30 / −3.30 on the reversed walk) and K5N + e (2025-09 +5.16 where K0N is −0.22) are the same vessel.
3. **I-01 approach leg**: put to the owner as a question with its thesis line (the run through an aged level) and its three weak points (bar-era 2025, 2026-11 −7.84, deposit ≤ ≈ 1 000 $); nothing is launched without his word.
4. **The joint month** of rank 1 + a second leg on one deposit (first-come across legs) — a stored-rows count once both legs have rows; today's 14 of 16 is a sum of two series.
5. **Sleeve p10k4 on top of the wide stop**: does the far part still add when the stop is wide (2025-08 is its hole and the wide stop's gain).
6. **Wall skip** into the ledger as a forward read; **wide coins** as a mix descriptor of months, not a filter.
7. **The stop cause** stays the open object: the order book and tape in the minutes around the 46 stops (16 of them in 2025-08 … 10) have not been read; that is the only road from «luck» to a rule that acts in the moment.

## Method of this review

Read: `docs/research/VESSELS.md` whole; `kb/task/TK-1001.md` whole and its `data/month.csv`; `kb/task/TK-1110.md` whole, `results.md` (grep), `results/stage2/stage2.csv`; `kb/task/TK-1024.md:120-176`; `kb/task/TK-1055.md:1-90`; `kb/task/TK-975.md` (status, month table, capital model); `kb/task/TK-1000.md` (grep, the unseen days); the critic records tk1001, tk997, tk983-slots, tk999, tk1110-turbo; Chronicle L-334, L-436, L-468 (`python tools/chron.py find / show`). Counted: `tools/p42/tk1123/count.py` (decomposition, variance shares, bootstrap seed 1123, wide / calm by month, busy time) and `months.py` (recorded month series and their sums) → `kb/task/TK-1123/count.txt`.

Not checked: no row of TK-1024 / TK-1055 / TK-975 / TK-1110 was recomputed — their month tables are taken as recorded; the fold order of the reversed walk is inferred from two named months; the wide-coin count gives 211 trades where the TK-1001 critic has 212 (the cut's rounding); the bootstrap treats trades as independent (TK-1001: lag-1 −0.016) and a month as 38 trades; the brief's «fees not inside» for the TK-1001 table was not traced — its 2026-01 … 11 sum is +35.73 (379 trades) beside TK-1110's +35.21 with fees (368 trades); nothing was read from srv.
