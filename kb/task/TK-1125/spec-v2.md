> **Old page. The spec is now `spec-v10.md` (29.12.2026), built from the code.**

# TK-1125 — wick strategy spec v2: the strategy as it runs now, from measured results only (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, a description, nothing registered, no critic record).** The strategy as it runs is ONE composed base — 1 835 armed windows, 56 coins, **1 998 fills**, maker entries, one order per price across windows, no re-entry, exit at the live centre, no stop, no time-out — and on it **41 of 56 coins end above zero and 15 below; 17 coins with ≥ 30 trades carry 1 624 of the 1 998 fills (11 up, 6 down), 24 coins with < 10 trades carry 91**. Of the 23 parameter rows of §2.1, **9 were never swept (a magic number)**, 2 partly, 6 swept by a run, 4 are flags on the base, 2 are rules the owner gave. **Every component that was swept was titrated ONE AT A TIME against this base; the only joint cells are exit × exit pairs (E1, E2), six depth × cap gate pairs and latency × two exits (E1), and N2's gate 10 V × cap / clock / stack stop and K8's take × stop on the OTHER base (the stored windows) (§2.2).** On this base **no exit of the owner's list beats the centre exit on more coins than it loses (0 of 212 rules in E1)**; the one family that does in E2 is the centre frozen at the leg start (37–38 coins above, 18–19 below), and it is a different trade: 716 of 1 998 fills end at the tape-end taker close (§5.1).

Owner words (this spec): «как все доделается и пересчитается, заново выведи спеку и отдай супер критику на разъёб и дальше продолжишь» · «все нужно в ПРОЦЕНТАХ!» · «почему 10 секунд? что за магические числа?»; earlier, E1 / P1a: «причем тут 9 месяцев если я говорил вообще про один?».
Written from the stored outputs of K8, A9, N1, N2, E1, E2, P1a, P1b, h6c (`kb/task/TK-1125/data/wick-only/…`), the card, and the turbo-critic's record of the owner's review (`docs/research/reviews/tk1125-turbo-critic-2026-12-18-owner-spec.md`). **No engine run.** The tables of §3 and the P1b band count of §2.4 and the named-coin tables of §4.3 / §4.4 were made from the stored per-coin csv files by `tools/p42/tk1125/spec_v2_tables.py` (seconds). Next: the turbo-critic tear-down.

## 0. How to read

- **Units.** Every result is in **% of the coin's own capital**; capital = the coin's maximum concurrent positions × 500 $, counted across windows (so 500 – 5 000 $ per coin: the denominator differs by coin, and by row when a rule changes how many positions are open at once); $ is the last column only. Distances in % of the price (1.4 / 3.5 bps = 0.014 % / 0.035 %). Sharpe = mean / std of the coin's 31 daily returns, not annualised (the annualised value is in the csv). MFE / MAE = median / worst, % of the entry price, before fees.
- **Counts.** «Coins above / equal / below the centre exit» = coin counts by net $ against the centre exit, |Δ| ≤ 0.5 $ = equal (E1, E2); the per-coin % amounts are in the csv files. A count of signs over coins with 1 – 359 trades is a count of signs, not an effect size.
- **Noise band** = P1a's: per coin, max − min of net % over four phases of the 1-s grid (+0 / +250 / +500 / +750 ms), in percentage points (`p1a-phase-step/noise-band.csv`). «Inside» = the variant's net % differs from the base's by no more than the coin's band. The band is the range of 4 draws, so it understates the true spread.
- **Labels.** измерено = read from stored per-coin files of the run named. модель = a flag on the base: a refused fill is dropped, nothing re-armed, nothing re-run. Month = entries 14.10 00:00 – 14.11 00:00 UTC; times GMT+4 unless written.
- **Base.** `wick_e1_kernel.gen_candidates`: h6c ladder, every armed window of the main selector that overlaps the month (the 5 713 stored windows + the 5 976 the base's stand-aside rule did not keep, as K1), maker entries only; reconciled fill by fill to the K1 run (2 717 = 1 998 + 719 re-entries; 0 only in either, E1 README §1). E1's base = E2's base (the two `base-per-coin.csv` are byte-identical).

## 1. The owner's idea, verbatim, and the later inputs

«идея изначальная такая что монеты часто ускоряются с высоким натром. очень высоким натром. и часто показывают свечи с очень длинными шпилями. мы можем вычислять такие монеты, строить там калман и что то типа границ/крокодила/стандартных отклонений по мад или как то еще. на основе отклонений будут разбросаны лимитки. лимитки следуют за ценой. задержка 4 мс. лимиток может быть сколько угодно много. можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться. нупример реакцией может быть повторяющийся объём или скорость ленты или затухание или что то еще надо придумать. это не должно быть переносимым это должно быть именно подгонкой потому что скорее всего это алгоритмические высеры одноразовые важно адаптироваться к ним в моменте на монете»

Variants and later inputs: «щас нет монет улетающих за 10 минут на 150%. но есть всплески которые мы можем отрабатывать на возврат сеткой» · a plain grid in a corridor «это идиотизм» · breakout continuation «нет» · «скорее всего без реакций на возврат это будет чудовищно плохо» · «я думаю что если это получится то мы из этого развернем и обратную стратегию» · «проверить можно ли движком например эмулировать движение лимиток, "виртуально", и подсовывать лимитки ТОЛЬКО на возврат. как защитную такую логику» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками».

His answers that fix the base: «повторный вход - не знаю» (both re-entry readings kept as columns, the base stays at no re-entry); «я сказал и то и это, и трейл тейк и трейл стоп» (both trailing takes and the trailing stop, alone and together); the cascade of levels «не знаю надо потестить разное» (several definitions as flags).

## 2. The strategy as it runs now

### 2.1 One row per component: value, origin, what the sweep showed

Status: **SWEPT** = a run varied it on this base; **FLAG** = counted as a model flag, not in the base; **PARTLY** = moved only together with something else or only on part of its range; **NEVER** = a fixed number nobody titrated for this base (a magic number); **RULE** = a rule the owner gave, not a number. «Above / below» = coins above / below the reference by net $.

| id | component | parameter = value | origin | status | what the sweep showed |
|---|---|---|---|---|---|
| A1 | selector | the coin is in the top 20 by the 3-h NATR, re-ranked every hour (NATR = the mean true range of the 180 one-minute candles before the minute) | owner: «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются»; the 3-h window is ours | NEVER | — |
| A2 | selector | 24-h quote volume ≥ 1 M$ | owner: «объём вообще любой мне кажется от ляма» | NEVER | — |
| A3 | selector | armed while the coin has ≥ 1 known catalogue wick in the last 24 h | ours, written before any money as «armed 24 h after a wick»; the 60-min / 24-h / 72-h rows were run only for the OLD 600-s ladder over 9 months (not evidence for this base) | FLAG | E1 §5, model, wick age at the entry: ≤ 3 h refuses 1 628 of 1 998 fills on 47 coins, the refused part loses on 9 coins and earns on 36, kept net above / equal / below the ungated 9 / 11 / 36; ≤ 6 h refuses 1 276, 10 / 13 / 33; ≤ 12 h refuses 711, 9 / 17 / 30. Critic (month, h6c-all): the ≤ 3 h part above zero on 30 coins, below on 13; the 3 – 24 h part above on 37, below on 8; every large loss of the month sits in the 3 – 24 h part, and so does most of the good coins' money. Named coins in % — §4.4 |
| A4 | selector | catalogue wick = depth ≥ 2 %, wick ≥ 5 typical candle ranges, ≥ 60 % of the candle range and ≥ 2 × the body, NATR rank ≥ 90 % in the cross-section of 592 coins | Step 0: 48 definitions counted (depth 1 / 2 / 4 / 8 % × Z 3 / 5 / 8 × rank 0 / 75 / 90 / 97.5 %), one catalogued, fixed before any count, no money in the choice; the 60 % and 2 × body parts were not among the 48 | PARTLY | counts of events only, no strategy run per definition: 3 779 events on 377 of 592 coins at 2 % / 5 / 90 %; 7 825 down events on 516 coins without the rank cut; 386 on 140 coins at rank 97.5 %; 115 on 67 coins at depth 8 % |
| A5 | selector | ≥ 5 earlier known wicks of the coin or the window is skipped; a wick counts as known 20 min after its last event; a window lasts ≤ 2 h | code constants of the first model (`coin_fit.py:66`, `:61`, `levers.py:45`) | NEVER | — |
| B1 | centre | local-level Kalman on the last print, gain 0.05 per 1-s step (memory ≈ 20 s, half-life 13.5 s) | the first model, `coin_fit.py:57`; not titrated on this base | PARTLY | the gain alone at a fixed step was never swept. It moved only with the step (P1a): rescaled to the same 20-s memory, or kept at 0.05 per step (5 s at 250 ms, 40 s at 2 s) — see B2. The memory 5 … 160 s as an exit-target family was NOT run; the infinite memory (frozen at the leg start) is E2 §4.2: 37 – 38 above / 18 – 19 below, a different trade. H5 (a faster centre for the rung levels only) was not better (critic record §2.2) |
| B2 | centre | grid step 1 s: centre and rung levels recomputed once a second and held for that second; fills by tick | the first model; the step is the entry rule (a rung fills only if the price extends the 10-s extreme by j × V inside the second the level is held) | SWEPT | P1a: base 1 998 fills; step 250 / 500 / 2 000 ms with the gain rescaled 1 085 (−46 %) / 1 479 (−26 %) / 2 423 (+21 %) fills; inside the band on 37 / 38 / 47 of 57 coins (65 / 67 / 82 %); gain unscaled 3 291 / 2 537 / 1 592 fills, inside 34 / 36 / 36 (60 / 63 / 63 %); a pure phase shift falls inside the band of the other three phases in 70 % of cases (120 of 171), an iid model says 81 %. The fills change by half, so a 250-ms grid is a different entry, not the same strategy seen finer |
| B3 | centre | phase of the 1-s grid (seconds aligned to the wall clock) | arbitrary, never varied before P1a | SWEPT | P1a: shifting the grid by +250 / +500 / +750 ms moves a coin's net by a median 2.2 pp (57 coins), 6.5 pp on the 17 coins with ≥ 30 trades; the sign of the net changes between phases on 12 of 57 coins (3 of 17); the band is at least the mean net on 27 of 57 (7 of 17). AGT +37 / +45 / +24 / +25 %, UAI −51 / −55 / −54 / −39 %, Q −7 / +2 / −7 / −8 % |
| B4 | centre | innovation clipped at 4 σ; σ = 1.4826 × the median of abs(innovation) over the last 1 800 s, recomputed every 10 s, floor 0.02 % of the price, unknown for the first 300 s | the first model, `coin_fit.py:57`; none of the five numbers was titrated on this base | NEVER | critic: with the clip the centre moves ≤ 0.2 σ a second |
| C1 | gate | the range of the last full second ≥ 1.5 σ | the v2 stage: two values, 1.5 and 5.0, from the p50 / p75 of the 1-s range, fixed after the stats stage and before any fill; owner: «норм» | NEVER | A9: the gate is on for a second or two at a time; a rung rests 2.0 s on average and 97.8 – 99.7 % of cancels are the gate going off |
| D1 | rungs | 10 rungs a side, the level = the W-s running extreme ∓ j × V; j = 0.5, 1, 1.5, 2, 3, 4, 6, 8, 12, 16; V = the fastest 1-s range of the last W s; the level of a second uses prints before that second only | the list was 7 rungs first and was extended to 10 after a 4-coin smoke run showed the realised depths (no money used); owner: «по 10 ок» | NEVER | per rung, coins above / below zero (critic, month, h6c-all): j 0.5 — 36 / 17 (1 058 fills); 1 — 34 / 12; 1.5 — 31 / 9; 2 — 28 / 9; 3 — 25 / 4; 4 — 22 / 5; 6 — 15 / 3; 8 — 14 / 3; 12 — 5 / 4 (16 fills); 16 — 2 / 3 (10 fills). UAI is below zero on all 10 rungs, SIREN on 9 |
| D2 | rungs | W = 10 s | before P1b two values were run, 10 and 60, as round numbers | SWEPT | P1b, 32 coins with ≥ 10 base trades: both neighbours (5 s, 20 s) keep the base's sign on 29; the base is the single highest point on 6, lowest on 4; W3 above the base on 18 / below 14, W5 15 / 16, W20 14 / 18, W30 12 / 20, W60 11 / 20. Against the P1a band: §2.4 |
| I1 | floor | no rung shallower than the coin's own p15 of the depths of its earlier known wicks | a leftover: the first model's 5-rung ladder used the quantiles 15 / 30 / 50 / 70 / 85 %; 15 was never chosen for this base | SWEPT | P1b (W = 10 s only): quantile 0 / 5 / 15 / 30 / 50, a floor of 1 / 2 / 4 V below the live centre, and no floor; both quantile neighbours (p5, p30) keep the sign on 27 of 32, the base is the single highest on 6; p5 above on 17 / below 13, p30 11 / 21, p50 9 / 23; V floor 1 / 2 / 4 V above on 12 / 13 / 12, below on 19 / 19 / 18; no floor 12 / 20. K2 (older base, 26 coins): half the floor above on 16 / below 10, double above on 9 / below 16; no floor below on 20 of 37 coins (IRYS 1 813 fills instead of 23). Against the P1a band: §2.4 |
| F1 | one order per price | a rung is not filled at the entry price of a same-side open position of the coin, across the coin's windows | owner: «одна заявка на цену - это про дубли чтоли? ну да одна заявка на цену это бессмысленно по 2 или 3 на одну цену» | RULE | K8: 35 groups of 2 – 5 fills at one price in the stored month (89 fills, 8 coins, all taker entries); on maker entries only 3 groups, 6 fills (critic); P1a: the guard removes 0 of the 2 717 maker fills; N2 (across windows): cap 1 had 2 doubled positions in the month, 4 in the year before the carry |
| F2 | no re-entry | a rung fills at most once per window (≤ 2 h) | owner: «повторный вход - запрещен пока не придумана такая гипотеза обоснованная»; asked which reading: «повторный вход - не знаю» | FLAG | E1 §6, the base vs the re-entry: reading (a) = the same rung re-armed after a centre exit: 715 re-entry fills on 27 coins, net above the no-re-entry base on 23, equal on 30, below on 3 (the ban costs on 23 of the 27 coins); reading (b) = re-armed after a take / stop / trail: 0 fills under the centre exit, under early exits up to 1 746 re-entries on 39 coins (trailing take 1 V) |
| F3 | target guard | a fill whose target is not beyond the entry is refused | N1 guard | RULE | fired 0 times on maker entries (E1); the old line «target already through at the entry → taker» closed 0 of 697 stored month fills and 2 of 1 998 base fills (ICNT 06.11 18:00:56, IDOL 31.10 02:26:56, both winners) |
| G1 | exit | a maker limit at the live Kalman centre, re-pegged every second; no stop; no time-out | owner: «лимитом по живому центру - класс»; and «стопа и таймаута нет - что стопа нет это прикол конечно» | SWEPT | the exit list of §4.2 (E1 212 rules, E2 206 rules): none of the owner's list beats the centre exit on more coins than it loses; the centre's own hidden stop: 2 715 of 2 717 exits are the centre limit, the losing fills are held 2 – 6 × longer than the winning ones (critic) |
| G2 | cap on open positions | none in the base; flags cap 1 and cap 2 (counted over the coin's open positions across windows) | ours (N1 cap 2, N2 cap 1) | FLAG | E1 §5: cap 1 refuses 1 027 fills on 47 coins (earns on 37, loses on 10), kept net above / equal / below 10 / 9 / 37, drawdown lower on 0 / higher on 39; cap 2 refuses 540, 10 / 15 / 31. N2 (stored windows, other base): `c: cap1` chosen by the count rule written before the run, 17 nonsense episodes, 280 fills; in % of own capital its drawdown is higher on 13 of 26 coins, lower on none |
| G3 | entry gate in the coin's unit | none in the base; flag: no rung filled ≥ 10 V from the live centre | the turbo-critic's record, fitted to the same month on one event (UAI); neighbours 8 / 12 / 15 V shown, not chosen | FLAG | N2 (stored windows): gate 10 V keeps UAI at +0.3 %, AIN +13.5 %; E1 §5 depth ≤ 10 V refuses 204 fills on 24 coins, 7 coins gain / 17 lose, kept net 7 / 32 / 17; critic (on h6c-all with re-entries): UAI is 83 % of the refused loss of the 8 losing coins; below 8 V the gate eats AGT |
| H1 | size | 500 $ per fill | owner: «позиция ок» | NEVER | — |
| H2 | fees | maker 0.014 %, taker 0.035 % of the notional | `coin_fit.py:54`; owner: «комса ок» | NEVER | — |
| H3 | latency | 4 ms order delay | owner: «задержка 4 мс но можно покрутить до 2 мс как базовую тк 2 мс для байбита нормально есличе в колокации»; «задержку я сказал титровать до 2 мс» | SWEPT | E1 §7: 3 ms vs 4 ms — coins above / equal / below 3 / 51 / 2, 2 ms vs 4 ms 4 / 48 / 4 (fills present at one latency only: 9 at 4 ms and 6 at 2 ms); with stop4d 3 ms 7 / 44 / 5, 2 ms 8 / 41 / 7; with cut2d 3 ms 8 / 43 / 5, 2 ms 14 / 37 / 5. N2 at 2 ms (other base): the chosen cap 1 280 fills, 17 episodes, as at 4 ms; its 3-ms pass was not rerun |
| H4 | fill model | a maker fills on a print strictly through the level; no queue, no impact; a taker exit takes the first print at or after its arrival | model of the project | NEVER | the printed size against 500 $ per rung (layer h7) and the venue message limit were not checked on this base (A9: 1 373 messages in the peak minute against 1 200) |

### 2.2 Titrated ONE AT A TIME, never jointly

Each of these was varied against the same composed base with every other component at its base value; none was crossed with another one:

| axis | run | cells | crossed with |
|---|---|---|---|
| grid phase and step (and the gain with the step) | P1a | 4 phases + 3 steps × 2 gain readings = 10 variants + 2 references | nothing; the step and the gain move together by design |
| leg window W | P1b | 6 values | nothing |
| floor (quantile, V floor, none) | P1b | 5 + 3 + 1 | W = 10 s only («a floor of k V on the other windows is not crossed») |
| exit list | E1 | 38 single cells + 171 pairs + 3 triples = 212 rules + the base | exit × exit only; a coarse 3 × 3 grid for the pairs |
| second exit list (centre variants, time cap, % take, risk-reward, NATR) | E2 | 59 alone + 143 pairs = 206 rules incl. the base and 3 E1 companions | exit × exit only (each alone rule × stop4d / cut2d / trailing stop) |
| entry gates and cap | E1 §5 | 40 flags: 3 wick age, 5 approach, 8 depth, 4 sweep, 12 swing points, 2 cap, 6 depth × cap | the six depth × cap pairs only; shown with the centre exit, stop4d and cut2d |
| latency | E1 §7 | 4 / 3 / 2 ms | the base, stop4d and cut2d (latency × exit: the only latency × something cells) |
| re-entry | E1 §6 | readings (a) / (b) | 39 rules, not the pairs |
| nonsense guards (cap, gate in V, clock, stack stop, leg reading) | N1, N2 | 24 variants (N2), 4 guards (N1) | N2's headline variants are gate 10 V × cap 1 / clock / stack stop / leg reading (joint), but built on the stored windows (5 713, chosen by the base ladder's money): another base than E1's |
| take / stop / per-coin switch | K8 | 8 variants | take × stop (joint) on the stored windows, mixed maker and taker entries |
| own-book stand-aside | K1 | 1 rule | stored vs all windows |

Consequences, in plain words. (1) **The effect of any one component is measured with the others left where they happened to be; whether two of them add, cancel or one hides the other is unknown for every pair of §2.1 except those named above** — e.g. the 3-h arm × cap 1 × the frozen centre was never run together. (2) Gates, cap and the exit family were counted as flags on the base (a refused fill is dropped, no re-arm); only N2 and K8 ran the rule inside the engine, and they ran on the other base, so their numbers and E1's differ and are not reconciled (§6 item 5). (3) The best exits (stop4d, cut2d) were picked by a rule written AFTER the first look at the counts (E1 §7); the layer `wk-e1` is base + stop4d, `wk-e2` is base + the 30-s frozen centre. (4) Cells looked at on this one month: E1 213 exit cells, 40 gate flags × 3 exits, 39 × 2 re-entry readings; E2 206; P1a 12; P1b 15; N2 24; K8 8; and the turbo-critic's 8 splits and 18 rank tests. The best cell of 213 / 206 is partly luck by construction; no walk-forward choice of an exit per coin was run.

### 2.3 What the magic-number question («почему 10 секунд? что за магические числа?») comes to

Never swept for this base (9 rows): A1 top 20, A2 1 M$, A5 (≥ 5 wicks, 20 min, 2 h), B4 (clip 4 σ, 1 800 s, 10 s recompute, 300 s warm-up, 0.02 % floor of σ), C1 1.5 σ, D1 (10 rungs, the j list, the V definition), H1 500 $, H2 fees, H4 the fill model; A3's 24 h and B1's gain only as a flag / with the step. The two numbers he named were swept only after he asked: **W = 10 s** — the base is not a peak (the highest point on 6 of 32 coins) and the size moves with the window; **p15** — not a peak either (6 of 32), and the quantile is a frequency knob (AGT 980 trades at q0, 41 at q50).

### 2.4 The P1b variants against the P1a noise band (counted here from the stored files; the P1b README had no band yet)

Per variant: coins whose net % differs from the base's by no more than the coin's P1a band / by more, above / by more, below. 56 coins with a base fill (the 32 with ≥ 10 base trades beside):

| variant | coins with a base fill: inside / outside above / outside below | coins with ≥ 10 base trades: inside / above / below |
|---|---|---|
| W3 | 48 / 4 / 4 | 29 / 1 / 2 |
| W5 | 51 / 2 / 3 | 30 / 0 / 2 |
| W20 | 51 / 2 / 3 | 29 / 1 / 2 |
| W30 | 47 / 5 / 4 | 25 / 4 / 3 |
| W60 | 45 / 7 / 4 | 24 / 6 / 2 |
| q0 | 38 / 9 / 9 | 23 / 5 / 4 |
| q5 | 41 / 9 / 6 | 23 / 6 / 3 |
| q30 | 38 / 10 / 8 | 23 / 6 / 3 |
| q50 | 37 / 5 / 14 | 23 / 3 / 6 |
| 1V | 34 / 7 / 15 | 21 / 4 / 7 |
| 2V | 31 / 12 / 13 | 20 / 8 / 4 |
| 4V | 36 / 9 / 11 | 23 / 5 / 4 |
| nofloor | 34 / 7 / 15 | 22 / 4 / 6 |
| (coins) | 56 | 32 |

Reading (my reasoning, not a verdict): the window axis stays inside the band on 45 – 51 of 56 coins (24 – 30 of 32); the floor axis leaves it far more often (q0 / q5 / q30 / q50 and the V floors: inside on 31 – 41 of 56), and the one-sided ones are q50, 1 V and no floor — below on 14 – 15 coins against above on 5 – 7. A gap inside a band of a coin with 12 – 25 trades is not a difference.

## 3. The composed base, per coin (E1 base = E2 base; measured)

**Capital line.** Capital of a coin = the most positions open at one instant (both sides, across windows) × 500 $: 500 – 5 000 $ across the 56 coins. Net % = the coin's net / its capital. No pooled average and no pooled sum is a result here; the parts, by the coin's own number of trades:

| part of the base (by the coin's own trades) | coins | trades | coins net % > 0 | coins net % < 0 |
|---|---|---|---|---|
| < 10 trades | 24 | 91 | 17 | 7 |
| 10 – 29 trades | 15 | 283 | 13 | 2 |
| ≥ 30 trades | 17 | 1624 | 11 | 6 |
| all | 56 | 1998 | 41 | 15 |
| frozen centre 30 s, all (same 1 998 fills) | 56 | 1998 | 42 | 14 |

HAEDAL is the one coin at −0.03 % (2 trades); the E1 README counts «41 above, 14 below», the csv has 41 above and 15 below.

### 3.1 The base, every coin (sorted by net %; `e1-exit-grid/base-per-coin.csv`)

| coin | trades | net % | gross profit % | gross loss % | max dd % | Sharpe (daily) | best trade % | worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGT | 109 | 37.25 | 43.35 | -6.10 | 2.35 | 0.55 | 9.75 | -5.65 | 5 | 82.6 | 2.69 / 0.00 | -2.67 / -27.52 | 3000 | 1117 |
| BULLA | 115 | 17.29 | 25.17 | -7.89 | 3.94 | 0.37 | 10.56 | -12.83 | 4 | 76.5 | 1.56 / 0.00 | -1.57 / -15.11 | 3500 | 605 |
| AIN | 168 | 15.79 | 27.40 | -11.61 | 4.18 | 0.32 | 12.08 | -7.46 | 6 | 67.3 | 1.53 / 0.00 | -2.16 / -14.26 | 4000 | 632 |
| EVAA | 44 | 9.91 | 12.56 | -2.65 | 1.30 | 0.26 | 3.63 | -2.47 | 3 | 79.5 | 0.92 / 0.13 | -0.55 / -3.24 | 1500 | 149 |
| AKE | 65 | 8.42 | 14.42 | -6.00 | 4.11 | 0.25 | 5.42 | -8.17 | 5 | 75.4 | 1.46 / 0.01 | -1.35 / -10.30 | 3000 | 253 |
| BR | 7 | 8.40 | 8.40 | 0.00 | 0.00 | 0.32 | 4.16 | 0.87 | 0 | 100.0 | 2.91 / 2.31 | 0.00 / -1.39 | 1000 | 84 |
| PARTI | 47 | 8.07 | 10.57 | -2.51 | 0.98 | 0.29 | 5.54 | -4.25 | 3 | 74.5 | 1.96 / 0.14 | -0.86 / -6.83 | 3500 | 282 |
| ARC | 15 | 5.47 | 5.47 | 0.00 | 0.00 | 0.25 | 3.74 | 0.41 | 0 | 100.0 | 1.38 / 0.60 | -1.19 / -5.38 | 2000 | 109 |
| 1000RATS | 8 | 4.50 | 4.50 | 0.00 | 0.00 | 0.18 | 4.84 | 0.55 | 0 | 100.0 | 2.00 / 0.75 | -0.64 / -3.08 | 2000 | 90 |
| INIT | 17 | 4.49 | 5.47 | -0.98 | 0.91 | 0.31 | 2.34 | -2.72 | 1 | 88.2 | 0.97 / 0.40 | -0.21 / -8.31 | 1500 | 67 |
| DODOX | 28 | 4.28 | 4.60 | -0.32 | 0.16 | 0.19 | 1.35 | -0.48 | 2 | 85.7 | 0.59 / 0.11 | -0.27 / -1.84 | 1500 | 64 |
| ON | 20 | 4.23 | 4.64 | -0.40 | 0.37 | 0.23 | 4.47 | -2.56 | 1 | 85.0 | 2.39 / 1.05 | -1.79 / -5.26 | 3500 | 148 |
| XNY | 8 | 4.13 | 4.13 | 0.00 | 0.00 | 0.31 | 3.18 | 0.34 | 0 | 100.0 | 1.78 / 1.06 | -1.11 / -2.35 | 1500 | 62 |
| APR | 2 | 3.46 | 3.46 | 0.00 | 0.00 | 0.25 | 2.26 | 1.20 | 0 | 100.0 | 1.88 / 1.26 | -0.67 / -0.72 | 500 | 17 |
| TA | 35 | 3.12 | 3.92 | -0.81 | 0.47 | 0.27 | 2.23 | -1.46 | 4 | 77.1 | 0.78 / 0.02 | -0.42 / -6.53 | 3000 | 94 |
| THE | 39 | 3.02 | 3.69 | -0.66 | 0.55 | 0.18 | 3.45 | -0.80 | 4 | 79.5 | 0.32 / 0.00 | -0.21 / -3.66 | 2000 | 60 |
| TOWNS | 4 | 2.96 | 2.96 | 0.00 | 0.00 | 0.18 | 2.57 | 0.61 | 0 | 100.0 | 1.54 / 1.05 | -1.61 / -2.73 | 1000 | 30 |
| XAN | 18 | 2.92 | 7.88 | -4.96 | 4.42 | 0.18 | 5.68 | -13.12 | 3 | 72.2 | 1.60 / 0.44 | -1.04 / -14.65 | 2000 | 58 |
| ERA | 1 | 2.86 | 2.86 | 0.00 | 0.00 | 0.18 | 2.86 | 2.86 | 0 | 100.0 | 2.90 / 2.90 | -1.85 / -1.85 | 500 | 14 |
| GTC | 20 | 2.49 | 3.07 | -0.57 | 0.56 | 0.29 | 2.84 | -0.91 | 3 | 80.0 | 0.56 / 0.11 | -0.92 / -2.22 | 1500 | 37 |
| HOT | 23 | 2.49 | 2.52 | -0.03 | 0.01 | 0.26 | 2.04 | -0.07 | 1 | 87.0 | 0.88 / 0.22 | -0.62 / -2.86 | 2500 | 62 |
| KOMA | 25 | 2.44 | 2.90 | -0.45 | 0.28 | 0.24 | 3.50 | -1.07 | 4 | 72.0 | 1.55 / 0.65 | -1.11 / -4.37 | 4500 | 110 |
| EPIC | 22 | 2.42 | 3.29 | -0.86 | 0.66 | 0.21 | 2.00 | -1.10 | 4 | 72.7 | 0.74 / 0.00 | -0.59 / -3.45 | 2000 | 48 |
| ARIA | 90 | 2.22 | 7.74 | -5.52 | 2.80 | 0.13 | 2.19 | -5.55 | 4 | 67.8 | 0.64 / 0.03 | -0.89 / -11.25 | 3000 | 67 |
| ONE | 3 | 2.19 | 2.19 | 0.00 | 0.00 | 0.18 | 2.53 | 1.85 | 0 | 100.0 | 2.22 / 1.88 | -1.99 / -2.31 | 1500 | 33 |
| TRUTH | 22 | 1.93 | 3.73 | -1.80 | 0.86 | 0.16 | 2.69 | -2.24 | 4 | 54.5 | 1.20 / 0.00 | -2.35 / -6.43 | 2500 | 48 |
| HANA | 3 | 1.81 | 1.81 | 0.00 | 0.00 | 0.18 | 1.72 | 0.30 | 0 | 100.0 | 1.98 / 0.99 | -1.28 / -2.78 | 1000 | 18 |
| ZEREBRO | 1 | 1.65 | 1.65 | 0.00 | 0.00 | 0.18 | 1.65 | 1.65 | 0 | 100.0 | 2.08 / 2.08 | -0.02 / -0.02 | 500 | 8 |
| FOLKS | 12 | 1.52 | 1.60 | -0.08 | 0.08 | 0.25 | 2.53 | -0.42 | 2 | 83.3 | 0.65 / 0.00 | -0.53 / -2.27 | 3000 | 46 |
| BTR | 66 | 1.44 | 9.26 | -7.83 | 4.01 | 0.03 | 5.90 | -5.57 | 6 | 63.6 | 0.50 / 0.00 | -0.67 / -11.13 | 2000 | 29 |
| JCT | 17 | 1.40 | 2.21 | -0.81 | 0.35 | 0.30 | 2.39 | -0.87 | 2 | 58.8 | 1.10 / 0.56 | -0.92 / -3.06 | 2000 | 28 |
| PROM | 9 | 1.11 | 1.21 | -0.10 | 0.10 | 0.23 | 2.23 | -0.33 | 2 | 77.8 | 1.01 / 0.14 | -0.56 / -1.56 | 2500 | 28 |
| MITO | 1 | 1.10 | 1.10 | 0.00 | 0.00 | 0.18 | 1.10 | 1.10 | 0 | 100.0 | 1.24 / 1.24 | 0.00 / 0.00 | 500 | 5 |
| IDOL | 359 | 0.92 | 23.01 | -22.09 | 5.58 | 0.03 | 4.26 | -9.34 | 9 | 69.1 | 0.63 / 0.00 | -0.64 / -13.35 | 4500 | 41 |
| MOVR | 5 | 0.67 | 0.67 | 0.00 | 0.00 | 0.18 | 1.07 | 0.35 | 0 | 100.0 | 0.68 / 0.38 | -0.08 / -0.37 | 2500 | 17 |
| TST | 2 | 0.64 | 0.79 | -0.15 | 0.15 | 0.18 | 1.58 | -0.30 | 1 | 50.0 | 1.14 / 0.63 | -1.16 / -2.13 | 1000 | 6 |
| BLUAI | 12 | 0.50 | 0.62 | -0.11 | 0.07 | 0.28 | 0.81 | -0.23 | 3 | 58.3 | 0.39 / 0.07 | -0.94 / -1.64 | 3000 | 15 |
| G | 1 | 0.47 | 0.47 | 0.00 | 0.00 | 0.18 | 0.47 | 0.47 | 0 | 100.0 | 0.52 / 0.52 | -0.30 / -0.30 | 500 | 2 |
| CROSS | 6 | 0.45 | 0.67 | -0.21 | 0.15 | 0.18 | 0.73 | -0.30 | 1 | 66.7 | 0.66 / 0.17 | -0.31 / -0.75 | 1000 | 5 |
| ESPORTS | 7 | 0.40 | 1.55 | -1.16 | 1.16 | 0.05 | 1.60 | -1.41 | 2 | 71.4 | 1.20 / 0.50 | -0.84 / -2.54 | 1000 | 4 |
| TLM | 1 | 0.14 | 0.14 | 0.00 | 0.00 | 0.18 | 0.14 | 0.14 | 0 | 100.0 | 0.50 / 0.50 | 0.00 / 0.00 | 500 | 1 |
| HAEDAL | 2 | -0.03 | 0.08 | -0.10 | 0.10 | -0.04 | 0.08 | -0.10 | 1 | 50.0 | 0.39 / 0.38 | -0.16 / -0.26 | 500 | -0 |
| ICNT | 15 | -0.07 | 3.40 | -3.47 | 3.47 | -0.00 | 7.24 | -6.10 | 6 | 60.0 | 1.05 / 0.45 | -1.23 / -6.98 | 3000 | -2 |
| CYBER | 34 | -0.14 | 1.08 | -1.22 | 0.65 | -0.14 | 1.62 | -1.87 | 4 | 50.0 | 0.16 / 0.00 | -0.45 / -2.87 | 3000 | -4 |
| TAG | 7 | -0.27 | 0.59 | -0.86 | 0.85 | -0.06 | 0.68 | -3.40 | 1 | 71.4 | 0.91 / 0.42 | -0.54 / -6.56 | 2000 | -5 |
| 4 | 1 | -0.29 | 0.00 | -0.29 | 0.29 | -0.18 | -0.29 | -0.29 | 1 | 0.0 | 1.34 / 1.34 | -2.52 / -2.52 | 500 | -1 |
| IRYS | 17 | -0.33 | 7.75 | -8.08 | 4.48 | -0.02 | 13.15 | -8.26 | 3 | 52.9 | 3.22 / 0.71 | -3.80 / -37.33 | 2000 | -7 |
| NIL | 1 | -0.73 | 0.00 | -0.73 | 0.73 | -0.18 | -0.73 | -0.73 | 1 | 0.0 | 3.89 / 3.89 | -1.51 / -1.51 | 500 | -4 |
| XPIN | 4 | -0.84 | 0.00 | -0.84 | 0.84 | -0.18 | -0.48 | -1.31 | 4 | 0.0 | 0.22 / 0.11 | -3.15 / -3.69 | 2000 | -17 |
| BLESS | 3 | -1.65 | 0.00 | -1.65 | 1.65 | -0.18 | -0.87 | -2.42 | 3 | 0.0 | 1.77 / 0.98 | -3.24 / -3.99 | 1500 | -25 |
| Q | 233 | -7.41 | 40.87 | -48.28 | 22.64 | -0.10 | 7.98 | -27.77 | 9 | 68.2 | 1.40 / 0.00 | -1.66 / -32.45 | 4000 | -296 |
| SIREN | 57 | -9.26 | 3.70 | -12.95 | 12.21 | -0.14 | 3.02 | -13.47 | 10 | 54.4 | 1.11 / 0.00 | -2.36 / -15.10 | 5000 | -463 |
| PTB | 38 | -10.85 | 7.61 | -18.47 | 15.41 | -0.16 | 5.96 | -13.37 | 6 | 57.9 | 0.68 / 0.00 | -1.65 / -18.03 | 2500 | -271 |
| LIGHT | 4 | -11.98 | 0.00 | -11.98 | 11.98 | -0.18 | -10.52 | -13.41 | 4 | 0.0 | 1.56 / 0.73 | -25.48 / -26.68 | 2000 | -240 |
| LYN | 42 | -16.94 | 3.69 | -20.62 | 16.94 | -0.29 | 3.15 | -9.30 | 12 | 33.3 | 0.60 / 0.00 | -2.79 / -16.51 | 2500 | -423 |
| UAI | 83 | -51.21 | 8.74 | -59.96 | 53.60 | -0.28 | 7.18 | -33.52 | 19 | 42.2 | 2.18 / 0.00 | -6.30 / -37.42 | 5000 | -2561 |

### 3.2 The same fills under the centre frozen at the leg start − 30 s (layer `wk-e2`; E2, `exit-grid-per-coin.csv.gz`, rule `ctrfrz30s`)

Same 1 998 fills, one change: the resting limit sits at the centre value of the second 30 s before the decision second, held for the whole life (the «leg start» is MY reading of the owner's words; 10 s and 60 s are the other two curve points). «vs band» = the change of the coin's net % against the base compared with that coin's P1a band (the band is the BASE's; a frozen fill has a fatter tail, so «outside» is optimistic). Coins above / below the centre exit: **38 / 18 (0 equal); net % up ≥ 1 pp 30, down 13; outside the band 21 above, 12 below, inside 23**; net % > 0 on 42 coins, < 0 on 14.

| coin | trades | Δ net vs base, pp | P1a band, pp | vs band | net % | gross profit % | gross loss % | max dd % | Sharpe (daily) | best trade % | worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGT | 109 | -65.94 | 21.05 | below outside | -28.69 | 60.93 | -89.63 | 62.60 | -0.11 | 13.02 | -90.14 | 9 | 64.2 | 4.80 / 0.00 | -5.48 / -97.85 | 3000 | -861 |
| BULLA | 115 | +4.78 | 10.18 | inside | 22.07 | 53.09 | -31.01 | 8.48 | 0.26 | 24.86 | -21.17 | 7 | 76.5 | 3.07 / 0.00 | -2.87 / -23.36 | 3500 | 773 |
| AIN | 168 | -17.46 | 2.62 | below outside | -1.67 | 38.36 | -40.02 | 17.01 | -0.02 | 18.18 | -51.62 | 13 | 66.1 | 3.09 / 0.00 | -3.99 / -57.00 | 5500 | -92 |
| EVAA | 44 | -2.90 | 5.99 | inside | 7.02 | 18.90 | -11.88 | 3.43 | 0.15 | 4.09 | -4.48 | 5 | 59.1 | 1.82 / 0.52 | -1.98 / -9.74 | 1500 | 105 |
| AKE | 65 | -11.11 | 4.64 | below outside | -2.69 | 33.45 | -36.15 | 18.00 | -0.02 | 18.25 | -25.43 | 5 | 73.8 | 3.12 / 0.01 | -2.17 / -52.35 | 3000 | -81 |
| BR | 7 | -10.53 | 3.20 | below outside | -2.13 | 6.06 | -8.19 | 8.19 | -0.05 | 4.43 | -5.50 | 4 | 42.9 | 3.29 / 2.33 | -2.18 / -8.96 | 1000 | -21 |
| PARTI | 47 | -4.93 | 1.85 | below outside | 3.14 | 17.27 | -14.13 | 6.16 | 0.09 | 14.36 | -42.34 | 6 | 55.3 | 3.80 / 0.19 | -3.97 / -50.55 | 4000 | 125 |
| ARC | 15 | +5.02 | 0.80 | above outside | 10.49 | 10.49 | 0.00 | 0.00 | 0.25 | 6.91 | 1.26 | 0 | 100.0 | 2.31 / 1.32 | -1.19 / -5.38 | 2000 | 210 |
| 1000RATS | 8 | +1.38 | 1.39 | inside | 5.88 | 6.17 | -0.29 | 0.29 | 0.18 | 7.62 | -0.80 | 2 | 75.0 | 3.99 / 2.08 | -1.93 / -3.08 | 2000 | 118 |
| INIT | 17 | -6.78 | 2.01 | below outside | -2.29 | 4.89 | -7.18 | 3.81 | -0.16 | 4.04 | -11.10 | 3 | 52.9 | 1.60 / 0.66 | -1.39 / -13.03 | 2000 | -46 |
| DODOX | 28 | +0.28 | 2.22 | inside | 4.56 | 6.24 | -1.68 | 1.01 | 0.23 | 2.53 | -3.21 | 2 | 85.7 | 1.14 / 0.34 | -0.57 / -4.04 | 2500 | 114 |
| ON | 20 | +5.24 | 1.47 | above outside | 9.48 | 10.15 | -0.67 | 0.36 | 0.22 | 8.90 | -2.03 | 2 | 80.0 | 4.54 / 1.05 | -2.12 / -7.02 | 3500 | 332 |
| XNY | 8 | -6.40 | 0.93 | below outside | -2.28 | 2.10 | -4.37 | 3.14 | -0.28 | 4.34 | -8.16 | 2 | 50.0 | 2.45 / 1.41 | -2.34 / -11.55 | 2500 | -57 |
| APR | 2 | -0.21 | 2.06 | inside | 3.25 | 3.25 | 0.00 | 0.00 | 0.25 | 2.06 | 1.20 | 0 | 100.0 | 2.83 / 2.12 | -1.83 / -2.91 | 500 | 16 |
| TA | 35 | +7.66 | 2.42 | above outside | 10.78 | 10.90 | -0.12 | 0.12 | 0.23 | 6.16 | -0.85 | 1 | 97.1 | 2.04 / 0.38 | -1.52 / -6.53 | 3500 | 377 |
| THE | 39 | +1.67 | 8.90 | inside | 4.69 | 5.18 | -0.49 | 0.23 | 0.19 | 4.04 | -1.16 | 2 | 87.2 | 0.47 / 0.00 | -0.21 / -3.67 | 2500 | 117 |
| TOWNS | 4 | -0.76 | 3.80 | inside | 2.19 | 3.91 | -1.72 | 1.72 | 0.18 | 4.54 | -5.16 | 1 | 75.0 | 3.69 / 1.35 | -4.04 / -10.50 | 1500 | 33 |
| XAN | 18 | +5.13 | 11.39 | inside | 8.05 | 12.62 | -4.57 | 2.42 | 0.18 | 8.25 | -9.69 | 4 | 72.2 | 3.22 / 0.91 | -3.21 / -16.88 | 2000 | 161 |
| ERA | 1 | +4.35 | 2.87 | above outside | 7.21 | 7.21 | 0.00 | 0.00 | 0.18 | 7.21 | 7.21 | 0 | 100.0 | 9.25 / 9.25 | -1.85 / -1.85 | 500 | 36 |
| GTC | 20 | +2.06 | 1.20 | above outside | 4.55 | 7.63 | -3.08 | 1.83 | 0.35 | 5.85 | -7.31 | 2 | 75.0 | 1.87 / 0.18 | -1.93 / -8.61 | 2000 | 91 |
| HOT | 23 | +7.07 | 0.89 | above outside | 9.55 | 10.33 | -0.77 | 0.77 | 0.23 | 5.52 | -2.08 | 2 | 91.3 | 1.61 / 0.98 | -1.21 / -4.78 | 2500 | 239 |
| KOMA | 25 | -6.16 | 0.28 | below outside | -3.72 | 4.71 | -8.43 | 7.26 | -0.11 | 4.80 | -16.71 | 4 | 64.0 | 2.78 / 0.68 | -2.91 / -20.59 | 4500 | -167 |
| EPIC | 22 | -0.62 | 2.99 | inside | 1.80 | 10.08 | -8.27 | 7.55 | 0.26 | 3.87 | -14.73 | 2 | 86.4 | 2.10 / 0.27 | -0.73 / -15.22 | 2000 | 36 |
| ARIA | 90 | +18.58 | 5.00 | above outside | 20.79 | 25.22 | -4.42 | 1.32 | 0.28 | 7.63 | -7.48 | 3 | 85.6 | 1.72 / 0.34 | -1.91 / -12.79 | 3000 | 624 |
| ONE | 3 | -2.32 | 0.44 | below outside | -0.13 | 0.07 | -0.20 | 0.20 | -0.18 | 0.20 | -0.46 | 2 | 33.3 | 2.22 / 1.88 | -7.82 / -8.12 | 1500 | -2 |
| TRUTH | 22 | +3.31 | 2.70 | above outside | 5.24 | 10.23 | -5.00 | 4.79 | 0.21 | 4.08 | -23.93 | 2 | 86.4 | 2.51 / 0.35 | -2.51 / -31.27 | 2500 | 131 |
| HANA | 3 | -0.72 | 1.69 | inside | 1.09 | 1.97 | -0.88 | 0.88 | 0.18 | 3.94 | -1.57 | 2 | 33.3 | 4.04 / 3.44 | -1.28 / -2.78 | 1000 | 11 |
| ZEREBRO | 1 | +3.15 | 5.25 | inside | 4.80 | 4.80 | 0.00 | 0.00 | 0.18 | 4.80 | 4.80 | 0 | 100.0 | 4.83 / 4.83 | -0.02 / -0.02 | 500 | 24 |
| FOLKS | 12 | +2.16 | 2.52 | inside | 3.68 | 3.73 | -0.05 | 0.05 | 0.22 | 2.92 | -0.31 | 1 | 91.7 | 2.39 / 0.22 | -0.53 / -2.27 | 3000 | 110 |
| BTR | 66 | +4.98 | 5.54 | inside | 6.41 | 12.19 | -5.78 | 1.51 | 0.24 | 8.23 | -7.82 | 4 | 80.3 | 1.36 / 0.08 | -1.69 / -15.69 | 3500 | 224 |
| JCT | 17 | +8.18 | 1.65 | above outside | 9.58 | 12.05 | -2.47 | 1.36 | 0.35 | 5.69 | -5.43 | 3 | 76.5 | 3.74 / 1.19 | -4.75 / -9.66 | 2000 | 192 |
| PROM | 9 | +5.70 | 0.78 | above outside | 6.81 | 6.81 | 0.00 | 0.00 | 0.26 | 5.03 | 2.03 | 0 | 100.0 | 4.18 / 3.58 | -1.19 / -2.19 | 2500 | 170 |
| MITO | 1 | +0.22 | 1.10 | inside | 1.32 | 1.32 | 0.00 | 0.00 | 0.18 | 1.32 | 1.32 | 0 | 100.0 | 1.46 / 1.46 | 0.00 / 0.00 | 500 | 7 |
| IDOL | 359 | +9.94 | 7.34 | above outside | 10.86 | 53.17 | -42.31 | 11.32 | 0.19 | 8.50 | -21.57 | 8 | 77.2 | 1.32 / 0.00 | -1.59 / -34.06 | 5000 | 543 |
| MOVR | 5 | +0.60 | 0.60 | above outside | 1.27 | 1.27 | 0.00 | 0.00 | 0.18 | 1.68 | 0.95 | 0 | 100.0 | 1.28 / 0.98 | -0.08 / -0.37 | 2500 | 32 |
| TST | 2 | -0.22 | 1.01 | inside | 0.42 | 0.68 | -0.26 | 0.26 | 0.18 | 1.36 | -0.52 | 1 | 50.0 | 1.42 / 0.63 | -1.16 / -2.13 | 1000 | 4 |
| BLUAI | 12 | +1.70 | 2.63 | inside | 2.20 | 2.75 | -0.55 | 0.55 | 0.21 | 2.61 | -2.06 | 2 | 83.3 | 1.56 / 0.18 | -1.32 / -4.87 | 3000 | 66 |
| G | 1 | +0.45 | 0.54 | inside | 0.92 | 0.92 | 0.00 | 0.00 | 0.18 | 0.92 | 0.92 | 0 | 100.0 | 1.08 / 1.08 | -0.30 / -0.30 | 500 | 5 |
| CROSS | 6 | +0.19 | 0.21 | inside | 0.64 | 1.30 | -0.66 | 0.66 | 0.18 | 1.65 | -0.89 | 3 | 50.0 | 1.07 / 0.26 | -0.70 / -1.91 | 1500 | 10 |
| ESPORTS | 7 | -6.56 | 2.66 | below outside | -6.16 | 4.23 | -10.39 | 10.39 | -0.11 | 2.42 | -20.78 | 1 | 85.7 | 1.79 / 1.20 | -3.62 / -23.41 | 1000 | -62 |
| TLM | 1 | +1.08 | 0.14 | above outside | 1.22 | 1.22 | 0.00 | 0.00 | 0.18 | 1.22 | 1.22 | 0 | 100.0 | 1.33 / 1.33 | 0.00 / 0.00 | 500 | 6 |
| HAEDAL | 2 | +1.37 | 0.06 | above outside | 1.34 | 1.34 | 0.00 | 0.00 | 0.25 | 0.89 | 0.45 | 0 | 100.0 | 0.73 / 0.52 | -0.69 / -1.17 | 500 | 7 |
| ICNT | 15 | +1.07 | 1.98 | inside | 1.00 | 5.36 | -4.37 | 4.37 | 0.04 | 9.55 | -8.07 | 4 | 73.3 | 1.57 / 0.57 | -1.42 / -16.23 | 3000 | 30 |
| CYBER | 34 | +0.95 | 0.55 | above outside | 0.81 | 2.99 | -2.18 | 1.46 | 0.15 | 4.06 | -8.03 | 3 | 61.8 | 0.27 / 0.00 | -0.45 / -9.36 | 3000 | 24 |
| TAG | 7 | +0.92 | 1.41 | inside | 0.65 | 5.31 | -4.66 | 4.66 | 0.05 | 7.11 | -18.65 | 1 | 85.7 | 2.22 / 1.73 | -0.55 / -19.64 | 2000 | 13 |
| 4 | 1 | +2.89 | 0.29 | above outside | 2.60 | 2.60 | 0.00 | 0.00 | 0.18 | 2.60 | 2.60 | 0 | 100.0 | 2.71 / 2.71 | -2.52 / -2.52 | 500 | 13 |
| IRYS | 17 | -44.83 | 13.67 | below outside | -45.16 | 28.93 | -74.09 | 73.97 | -0.13 | 19.25 | -79.20 | 4 | 64.7 | 7.42 / 1.16 | -5.73 / -172.05 | 2000 | -903 |
| NIL | 1 | +7.03 | 1.25 | above outside | 6.30 | 6.30 | 0.00 | 0.00 | 0.18 | 6.30 | 6.30 | 0 | 100.0 | 6.34 / 6.34 | -3.08 / -3.08 | 500 | 31 |
| XPIN | 4 | -0.18 | 0.85 | inside | -1.03 | 0.00 | -1.03 | 1.03 | -0.18 | -0.67 | -1.50 | 4 | 0.0 | 0.22 / 0.11 | -3.15 / -3.69 | 2000 | -21 |
| BLESS | 3 | +11.89 | 3.29 | above outside | 10.25 | 10.25 | 0.00 | 0.00 | 0.18 | 11.11 | 9.39 | 0 | 100.0 | 10.27 / 9.42 | -3.24 / -3.99 | 1500 | 154 |
| Q | 233 | +33.69 | 9.25 | above outside | 26.28 | 67.22 | -40.94 | 22.71 | 0.23 | 17.49 | -50.79 | 7 | 82.8 | 2.87 / 0.04 | -3.45 / -51.32 | 6000 | 1577 |
| SIREN | 57 | +20.88 | 6.51 | above outside | 11.62 | 17.41 | -5.79 | 5.60 | 0.26 | 8.96 | -6.81 | 12 | 77.2 | 3.24 / 0.00 | -3.81 / -18.29 | 5000 | 581 |
| PTB | 38 | +13.94 | 7.15 | above outside | 3.08 | 23.67 | -20.59 | 10.07 | 0.04 | 19.42 | -26.86 | 3 | 65.8 | 3.26 / 0.00 | -8.75 / -32.55 | 2500 | 77 |
| LIGHT | 4 | +3.66 | 15.56 | inside | -8.31 | 0.00 | -8.31 | 8.31 | -0.18 | -6.80 | -9.81 | 4 | 0.0 | 7.43 / 5.69 | -25.48 / -26.68 | 2000 | -166 |
| LYN | 42 | +9.15 | 14.32 | inside | -7.79 | 8.80 | -16.59 | 9.93 | -0.17 | 6.04 | -11.61 | 4 | 52.4 | 1.56 / 0.00 | -4.50 / -16.51 | 3500 | -273 |
| UAI | 83 | -27.89 | 15.37 | below outside | -79.10 | 10.74 | -89.84 | 83.14 | -0.34 | 9.07 | -33.79 | 21 | 34.9 | 3.12 / 0.00 | -11.10 / -40.50 | 5000 | -3955 |

## 4. The owner's review, point by point

### 4.1 Status

| # | the owner's point (verbatim) | what was run | result (counts of coins, %) | status |
|---|---|---|---|---|
| 1 | «почему фиксация на сутки монет? почему не на те же 3 часа?» | E1 §5 wick age ≤ 3 / 6 / 12 h as a flag on the base | A3 above: ≤ 3 h kept net above / equal / below the ungated 9 / 11 / 36; named coins in % in §4.4 (UAI −51.2 → −1.3 %, AGT +37.2 → +14.1, AIN +15.8 → +9.0, BULLA +17.3 → +1.9) | **tested as a model flag**; a 3-h arm as a RUN, and «top 20 only, no wick memory»: **not tested** |
| 2 | «по калману и шагу сказать нечего кроме того что не великоват ли шаг. усилление вообще хз что это» | P1a: step 250 / 500 / 2 000 ms, gain rescaled and unscaled; 4 phases | B2 / B3 above: fills −46 % … +21 %, inside the band 65 – 82 % of coins | **tested** (step, phase, gain only with the step); the centre's memory 5 … 160 s, clip, σ window: **not tested** |
| 3 | «от секунды до секунды это что значит? почему не по ивентам?» | nothing event-driven; only the step | the 1-s step is the entry rule; an event-driven grid is P1a's offer | **not tested** |
| 4 | gate: «норм» | — | C1: the gate is on for 1 – 2 s at a time | **not tested** (not asked) |
| 5 | «по 10 ок» · «глубина ступени - ни слова не понял» | per-rung counts only (critic) | D1: a rung is above zero on more coins than below on 9 of the 10 (not j = 16: 2 / 3); UAI below zero on all 10 | the rung list **not swept** |
| 6 | «почему 10 секунд? что за магические числа?» | P1b W = 3 / 5 / 10 / 20 / 30 / 60 s | D2 and §2.4 | **tested** (one month, per coin, against the band) |
| 7 | «почему 15 процентиль? почему именно 15 и вообще процентиль?» | P1b floor q0 / 5 / 15 / 30 / 50, 1 / 2 / 4 V, none | I1 row above and §2.4 | **tested** |
| 8 | «если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?» | N1 / N2 target guard, E1 count | F3: 0 of 697 stored month fills, 2 of 1 998 base fills, both winners; the guard fired 0 times | **tested (counted)**; the critic: the line should not stay in the spec text |
| 9 | «стопа и таймаута нет - что стопа нет это прикол конечно» | E1 stop 0.25 … 4 d (taker); E2 stop in NATR and risk-reward; E2 time cap | §4.2 | **tested** |
| 10 | «задержку я сказал титровать до 2 мс» | E1 §7 (4 / 3 / 2 ms), N2 at 2 ms | H3 above: the base differs on 5 coins at 3 ms and 8 at 2 ms | **tested** (3 ms of N2 not rerun) |
| 11 | K1: «пропускает окно если сумма 10 сделок в минусе. как будто туповато» | K1 against h6c-all | not the last 10 trades but the sum of ALL the coin's earlier fills; K1 vs all windows: above 6 / equal 43 / below 7 coins; against the stored h6c 31 / 18 / 7; it acts only after the loss (UAI −575 before the book turned), does not see LYN or SIREN | **tested earlier, removed from the base** («no stand-aside»); replaced by flags on a state known before the entry (rows 1, 16) |
| 12 | «одна заявка на цену - это про дубли чтоли? ну да» | K8 guard, P1a, N2 across windows | F1 above | **tested** |
| 13 | «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» | E1 §6, both readings | F2 above: the ban costs on 23 of the 27 coins that have a re-entry | **tested; the owner has not answered which reading** |
| 14 | the exit list: «стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе»; «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру» | E1 212 rules, E2 206 rules | §4.2: 0 of 212 rules beat the centre exit; only the frozen centre does in E2 | **tested** (my readings of «трейл тейк», «leg start», «по прибыль», «по натру» not confirmed by him) |
| 15 | the cascade of levels: «заряженного пробоя» | E1 §5: no swing point of 1 h / 4 h / 24 h within 5 / 10 / 20 V beyond the entry, fewer than 2 within 10 V; the critic's hourly extremes | the swing-point cascades do not separate: the 1 h cascade within 5 V refuses AIN +176 / AGT +222 / BULLA +132 against UAI −10, Q −319 ($); refused part earns on 30 – 40 of 42 – 54 coins touched | **tested, one family of definitions** (1-min swing pivots, m = 5); the owner: «не знаю надо потестить разное» |
| 16 | «в случае резкого долёта до уровня с возвратом - это тоже заебись» | E1 §5 approach share (the last 10 s of the last 60 s' range) ≥ 0.2 / 0.33 / 0.5 / 0.7 / 0.9 | ≥ 0.33 refuses 641 fills on 40 coins, kept net above / equal / below 10 / 17 / 29; ≥ 0.5 refuses 1 121, 12 / 10 / 34; named coins in % §4.4 (UAI −51.2 → −2.4 %, AGT +37.2 → +23.8, AIN +15.8 → +16.0); the critic: 3 of the 13 losing coins carry 86 % of the refused loss, one heavy coin | **tested as a flag**; «the return» is after the entry and cannot be a gate |
| 17 | «возможно если стакан прожигается тейкерской ликвидностью на таких вбросах, то это наш кандидат на возврат» | E1 §5: the taker sweep in $ and in levels at the second before the decision, against the coin's own earlier median | pre sweep $ refuses 829 fills on 30 coins, kept net 7 / 27 / 22; named coins §4.4 (UAI −51.2 → −19.2 %, Q −7.4 → +17.8, AGT +37.2 → +33.2); the critic: the half of a coin's episodes with the larger 1-ms sweep earns more on 15 of 21 coins; a bigger sweep is also a bigger wick | taker side **tested**; the resting book **not testable** (no book for the month: collectors stopped 09.12) |
| 18 | «выбор выхода - ок» (K8 per-coin switch) | K8 switch-all / switch-20 | above h6c on 1 / 2 coins, below on 7 / 7, equal 18 / 17; UAI −1 491 → −1 517 $ | **tested; measured worse than approved** |
| 19 | «что сломано надо допиливать» (UAI 08.11 05:20, IRYS 23.10 23:10) | N1, N2, E1, E2 episodes | §5.2 | **open** |

### 4.2 The exit list against the centre exit (E1: 212 rules on the base; E2: 206 rules; coins above / below the centre exit by net $)

«Best» = the E1 rule written after the first look at the counts: among rules that change ≥ 10 coins the largest above − below.

| family (owner's word) | rules | coins above, range | coins below, range | rules with above > below | best: above / equal / below | outside / inside the P1a band, best rule (above / below) |
|---|---|---|---|---|---|---|
| stop at k × d, k 0.25 … 4 (taker) | 5 | 3 – 12 | 7 – 39 | 0 | stop4d 3 / 46 / 7 | 0 / 1 (E2 reference row) |
| take at f × d or k × V (maker) | 7 | 0 – 19 | 0 – 39 | 0 | take0.5d 19 / 7 / 30 (take1d = the centre exit on all 56) | not marked |
| trailing stop (after a × d in profit, b × d behind the best price) | 9 | 5 – 15 | 21 – 40 | 0 | a0.5 b1 5 / 30 / 21 | 0 / 3 (E2 reference row) |
| trailing take (i): the maker target follows the worst price + k × V (out on the first bounce) | 3 | 14 – 15 | 25 – 40 | 0 | 4 V 15 / 16 / 25 | not marked |
| trailing take (ii): armed at f × d, then a taker callback k × V behind the best price | 9 | 1 – 13 | 3 – 29 | 0 | f 0.75 k 4 V 3 / 43 / 10 | not marked |
| breakeven (after a × d, taker at the entry + fees) | 2 | 7 – 9 | 31 – 41 | 0 | be0.5d 7 / 18 / 31 | not marked |
| size reduction (half closed by a taker at k × d against) | 3 | 8 – 11 | 14 – 34 | 0 | cut2d 9 / 33 / 14 | 0 / 1 (E2 reference row) |
| centre frozen at the leg start − 10 / 30 / 60 s | 3 | 37 – 38 | 18 – 19 | **3** | ctrfrz30s 38 / 0 / 18 | 21 / 12 (inside 23) |
| centre partial 25 / 50 / 75 % of the way | 3 | 20 – 24 | 29 – 34 | 0 | ctrpart50 24 / 3 / 29 | 10 / 7 |
| time cap = m × the coin's own median time-to-centre, m 1 / 2 / 3 (IS and causal) | 6 | 5 – 12 | 10 – 33 | 0 | tcapIS3x 9 / 37 / 10 | 0 / 0 |
| profit take in % of the entry, 0.1 … 2 % (maker) | 8 | 14 – 16 | 26 – 40 | 0 | takepct2 14 / 16 / 26 | 4 / 0 |
| risk-reward: take = k × stop, stop s × d | 20 | 3 – 17 | 7 – 38 | 0 | rr_s4d_k0.5 (= stop4d) 3 / 46 / 7 | 0 / 1 |
| NATR exits: take, stop, risk-reward in the coin's NATR at the entry | 19 | 7 – 17 | 8 – 42 | 0 | nstop8N 8 / 40 / 8 | 1 / 3 |
| pairs and triples | E1 174, E2 143 | E1 1 – 21 | E1 5 – 43 | E1 0 of 174 (best above − below −4); E2 12 of 143, all with the frozen centre (alone 37 – 38 / 18 – 19; + stop4d 33 / 23; + cut2d 36 – 39 / 17 – 20; + trailing stop 29 – 31 / 25 – 27) | — | — |

**The one caveat that changes the decision (E1):** the exits that cut the three bad episodes close early and lose on 25 – 40 of the other coins: **every rule that changes ≥ 10 coins has more coins below the centre exit than above it (above 3 – 19, below 7 – 41)**; the curves are monotone, not a plateau with an edge (the tighter the stop the more coins lose: stop 0.25 d 9 / 8 / 39 → 4 d 3 / 46 / 7). The centre exit's hidden stop is paid back on the other coins.

### 4.3 The named coins under the exits (net % of each rule's own capital; max drawdown %; trades)

| exit rule | UAI | SIREN | Q | IRYS | AGT | AIN | BULLA |
|---|---|---|---|---|---|---|---|
| base | -51.2 (53.6; 83) | -9.3 (12.2; 57) | -7.4 (22.6; 233) | -0.3 (4.5; 17) | 37.2 (2.4; 109) | 15.8 (4.2; 168) | 17.3 (3.9; 115) |
| stop1d | -27.2 (29.3; 83) | -6.0 (8.6; 57) | 3.0 (12.1; 233) | -5.1 (8.7; 17) | 21.5 (5.6; 109) | 5.6 (11.6; 168) | 7.4 (4.2; 115) |
| stop4d | -44.7 (47.1; 83) | -9.3 (12.2; 57) | -3.1 (21.9; 233) | -0.3 (4.5; 17) | 23.6 (12.7; 109) | 10.9 (6.1; 168) | 17.3 (3.9; 115) |
| cut2d | -41.3 (43.7; 83) | -8.8 (11.7; 57) | -5.5 (19.0; 233) | -3.2 (7.3; 17) | 29.4 (4.9; 109) | 11.3 (5.3; 168) | 16.7 (3.9; 115) |
| tstop_a0_b0.25 | -10.4 (11.4; 83) | -6.0 (6.6; 57) | 0.6 (2.3; 233) | 3.2 (0.8; 17) | -3.8 (8.7; 109) | 0.4 (3.2; 168) | -2.0 (2.1; 115) |
| ttakeI4V | -5.2 (7.8; 83) | -5.0 (6.7; 57) | -2.8 (15.5; 233) | -5.2 (8.2; 17) | 21.3 (6.5; 109) | 14.5 (5.2; 168) | 12.1 (1.5; 115) |
| ctrfrz30s | -79.1 (83.1; 83) | 11.6 (5.6; 57) | 26.3 (22.7; 233) | -45.2 (74.0; 17) | -28.7 (62.6; 109) | -1.7 (17.0; 168) | 22.1 (8.5; 115) |
| takepct0.5 | -9.3 (11.4; 83) | -8.3 (10.0; 57) | -5.9 (13.1; 233) | 2.4 (0.0; 17) | 9.0 (0.8; 109) | 9.9 (0.7; 168) | 9.2 (0.5; 115) |
| nstop2N | -9.4 (9.9; 83) | -6.1 (7.2; 57) | -0.9 (10.3; 233) | -2.4 (4.3; 17) | 5.9 (9.3; 109) | 0.2 (15.7; 168) | 5.3 (3.9; 115) |
| nstop8N | -16.2 (18.0; 83) | -8.5 (11.4; 57) | -1.9 (18.2; 233) | -0.3 (4.5; 17) | 13.1 (12.2; 109) | 9.2 (8.0; 168) | 17.2 (3.1; 115) |

### 4.4 The named coins under the entry gates (flags on the base, centre exit; net % of the ROW'S OWN capital; max drawdown %; trades)

The capital of a gated row is smaller when the gate cuts the positions open at once, so a % here is of a smaller denominator — read it with the trades count and the drawdown, not as a rise by itself. Cap 1 holds one position, so its capital is 500 $ and its % are not comparable with the base's 2 000 – 5 000 $ by size alone (N2 §6 makes the same point).

| entry gate (flag on the base, centre exit) | UAI | SIREN | Q | IRYS | AGT | AIN | BULLA |
|---|---|---|---|---|---|---|---|
| none | -51.2 (53.6; 83) | -9.3 (12.2; 57) | -7.4 (22.6; 233) | -0.3 (4.5; 17) | 37.2 (2.4; 109) | 15.8 (4.2; 168) | 17.3 (3.9; 115) |
| wick age <= 3 h | -1.3 (1.8; 6) | 2.0 (0.3; 17) | -4.5 (15.9; 35) | 3.8 (1.0; 3) | 14.1 (0.0; 25) | 9.0 (1.9; 33) | 1.9 (0.6; 16) |
| wick age <= 6 h | 4.1 (1.8; 15) | 3.2 (0.3; 24) | 11.7 (15.3; 74) | -1.4 (3.5; 7) | 22.4 (2.0; 51) | 4.8 (1.4; 75) | 3.9 (0.5; 38) |
| wick age <= 12 h | -53.8 (54.8; 70) | 3.6 (0.3; 28) | 16.8 (7.4; 164) | 1.6 (4.5; 13) | 31.7 (2.8; 72) | 11.8 (1.4; 115) | 3.5 (3.9; 59) |
| approach share >= 0.33 | -2.4 (13.2; 35) | 3.1 (2.3; 25) | 5.5 (12.9; 177) | -0.7 (4.5; 14) | 23.8 (2.0; 51) | 16.0 (6.3; 98) | 11.7 (2.1; 79) |
| approach share >= 0.5 | -8.3 (11.6; 17) | 1.0 (2.3; 15) | 2.3 (12.2; 119) | 2.0 (2.2; 9) | 17.0 (1.4; 26) | 12.4 (5.0; 70) | 10.5 (3.6; 38) |
| depth <= 10 V | -14.1 (23.0; 38) | -7.7 (14.5; 45) | -7.8 (23.7; 217) | -0.5 (4.5; 15) | 42.6 (2.0; 84) | 13.7 (4.2; 143) | 18.5 (2.1; 106) |
| cap 1 | -64.0 (69.2; 26) | -5.4 (16.4; 24) | -22.5 (61.0; 97) | -4.4 (13.8; 9) | 79.3 (7.9; 46) | 38.4 (20.3; 76) | 19.4 (13.2; 52) |
| cap 2 | -65.2 (66.4; 42) | -6.5 (16.2; 38) | -24.4 (59.3; 154) | -3.6 (9.2; 13) | 63.0 (7.1; 74) | 34.8 (17.4; 112) | 25.8 (10.5; 81) |
| pre sweep $ >= own earlier median | -19.2 (21.2; 59) | -10.0 (12.0; 42) | 17.8 (10.6; 102) | 2.0 (4.5; 14) | 33.2 (2.0; 69) | 15.5 (2.4; 98) | 12.9 (2.9; 56) |
| no swing point of 4 h within 10 V beyond the entry | -25.4 (28.8; 50) | 1.8 (1.0; 17) | 11.6 (8.9; 96) | -1.2 (4.5; 13) | 25.8 (1.8; 70) | 7.9 (1.7; 62) | 7.5 (3.9; 38) |

## 5. Known weaknesses

**5.1 716 of 1 998 fills of the frozen-centre exit end at the tape-end taker close.** The exit never fired for them: they are closed as a taker at the last print of the tape (window end + 10 min + 60 s), `how` 3, at −561 bps on average (the same fills under the live centre −137 bps); 1 274 fills hit the frozen level at +328 bps (live centre +81 bps), 8 are taker at arrival. Median hold 70 s → 1 004 s, p90 5 809 s, longest 7 856 s. So the count «37 – 38 coins above» is a count over a model whose losing tail is closed by the END OF THE DATA, not by a rule, with no stop at the squeeze and no liquidation model: AGT +37.25 % → −28.69 % (max drawdown 2.35 → 62.60 %, worst trade −5.65 → −90.14 %; three AGT shorts of 11.11 12:13:15 are closed at +90 % price, −90 % each), UAI −51.21 → −79.10 %, IRYS −0.33 → −45.16 %, against Q −7.41 → +26.28 %, SIREN −9.26 → +11.62 %. Per coin the frozen-centre coins above gain a median 65 $ each (38 coins), those below lose a median 105 $ (18 coins). The band used for «outside» is the base's, so it is optimistic for a fat-tailed exit. The layer `wk-e2` draws this exit; its Σ +842 $ is a page check, not a result.

**5.2 UAI 08.11 05:20 («по факту ликвидация. че в сделке делаем?»).** Base, the chain of fills within 60 s: 9 fills from 05:20:35 = −29.2 % of the base capital (E2 §4; −1 459 $); P1a's window of the same event: 10 fills, −31.4 % (−1 569 $) — the two counts of «the event» differ by one fill and 110 $ and are not reconciled. UAI month: net −51.21 % of its own capital, max drawdown 53.60 %, worst trade −33.52 %, 19 losses in a row. It is a slide, not a spike (critic §2.9): the wick that armed the coin was 9.6 h old, the hour before was flat, the last 10 s made 20 % of the last minute's range and that minute 95 % of the 10-min range; ten rungs filled within 3 minutes and the centre reached them 13.5 min later. What cuts it (UAI net % of its own capital, §4.3): stop1d −27.2 (UAI 08.11 −349 $), trailing stop a0 b0.25 −10.4, trailing take (i) 4 V −5.2 (UAI 08.11 +7 $), % take 0.5 % −9.3 (+26 $), nstop2N −9.4 — **and each of them loses on more coins than it gains: stop1d 8 above / 26 below, trailing stop 15 / 40, trailing take (i) 4 V 15 / 25, % take 0.5 % 16 / 36, nstop2N 10 / 35**. What does not: stop4d −44.7 %, the frozen centre −79.1 % (UAI 08.11 −1 472 $), partial centre, time cap. The entry gates cut it too (wick ≤ 3 h −1.3 %, approach ≥ 0.33 −2.4 %, 10 V −14.1 %) — and N2's gate 10 V alone takes UAI −1 491 → +6 $ on the other base — but the refused part of those gates earns on 30 – 40 of the coins they touch, and UAI is one coin, one event: 83 % of the refused loss of the gate 10 V. The question «what do we do in the trade» has no answer in the exit list that does not cost more coins.

**5.3 Windows.** The brief's «overlapping windows» is read here as four measured facts. (a) Windows of one coin do not overlap in time (0 of 1 764 pairs, E1 §1); they are ≤ 2 h and back to back. (b) A position crosses a window edge: the one-price ledger and the cap carry it since the verifier's RETURN on N2 («cap 1 holds only inside one 2 h window»: 2 doubled positions in the month's 282 fills before the carry, 4 in the year); the leg reading and the stack stop (N2 variants e / f / g) do NOT carry, so a stack that crosses an edge is two stacks there; and «no re-entry» is per window, so a rung armed fresh at the next window's start is not counted as a re-entry (my reading of «a rung fills at most once per window»; not counted). (c) The month is cut by the entry instant: 83 of 52 496 P1b fills lie outside it (window overlap with 14.10 / 14.11); windows straddling the edges are counted whole in the message counts (K8, A9). (d) The 1 835 windows are the union of the 5 713 stored windows (chosen by the base ladder's money) and 5 976 the base's stand-aside rule did not keep; N1, N2, K8, A9, h6c ran on the stored windows only (5 713 over the year, 706 in the month), the composed base on all — their numbers are on different bases.

**5.4 The P1b kernel copy.** `wick_p1b_kernel.py` is a copy of `wick_p1a_kernel.py` made at P1a's branch (f2ad68351) because P1a was not on P1b's base; its header says «When P1a lands, delete this copy and import wick_p1a_kernel». Checked at this commit: the two files differ only by the three header comment lines (diff of 4 lines), so the P1a noise band applies to P1b. P1a has landed (merge cde51e55a) and the copy is still imported by `wick_p1b.py` and `test_wick_p1b.py`: a fix in one file will not reach the other. There are four walkers of the same base — P1a / P1b kernel, `wick_e1_kernel` (reconciled to K1 fill by fill, 2 717 / 2 717), `wick_e2_kernel` (equals E1's `walk_rule` at zero new parameters on random paths), `wick_n2_kernel` — each reconciled once, none shared.

**5.5 Other measured limits.** One month, three heavy coins (AGT, AIN, BULLA up; UAI, Q, SIREN down) carry the money and the damage. The fill model is a print through the level with no queue and no impact; the taker exits are first-print. The Kalman memory, clip and σ window were never titrated. Month bounds are UTC entry instants, the tables show GMT+4; a month cut in GMT+4 would move 4 h at each end (P1a §6). The 10 V gate (N2) and 3-h arm (A3) counts are models: a refused fill is not re-armed. The venue's message limit (1 200 a minute) is exceeded by the ladder as it is in the peak minute (1 373; A9) — the re-peg step brings it to 809 (d0.2). E1 / E2 exits were not marked against the noise band by E1 (no phase run of the exit rules); E2 used the BASE's band.

## 6. Open questions for the critic

1. **Is a count of coin signs the right measure?** Above / below by net $ with |Δ| ≤ 0.5 $ over coins with 1 – 359 trades: 24 of the 56 coins have < 10 trades (91 fills). Should the headline be restricted to the 17 coins with ≥ 30 trades (11 up / 6 down), and what threshold, written before the numbers?
2. **The frozen centre (§5.1).** Is «37 – 38 above» an artefact of the tape end? What stop / liquidation model closes the 716 fills honestly, and does the sign of the count survive it? Should the band be the frozen rule's own (phase run of E2)?
3. **Joint titration (§2.2).** Which crossings must be run before any number is quoted for «the strategy»: arm × cap × exit; W × floor (the V floor only at W = 10); gain × step with the memory fixed? A factorial on 56 coins × ~50 fills: how is overfit counted when the best cell of 213 / 206 is already partly luck?
4. **Flags vs runs.** E1 §5 gates are model flags (a refused fill is not re-armed; the engine's state after the refusal differs). Which flags must become runs, in order: wick age 3 h, approach, cap 1, depth 10 V?
5. **Two bases disagree.** E1 reports cap 1 leaving BULLA ≈ +97 $ and AGT ≈ +396 $ («N2's −4 / −7 was a window-local cap, not reproduced»); N2's RERUN, with the cap counted across windows, still shows BULLA −0.9 % (−4 $) and AGT −1.4 % (−7 $) for `c: cap1`. So «window-local» does not explain the gap; the bases differ (N2: the stored 5 713 windows and h6c; E1: all 1 835 armed windows of the month, maker only). Which is the base of record, and should N2's choice (`c: cap1`, by the count rule) be redone on E1's base?
6. **The noise band.** Four phases, the range of 4 draws, a base band applied to variants with other tails and other trade counts; the band is lumpy below ~10 trades. Is 8 phases (every 125 ms) the minimum, and should «outside the band» be required for any statement in this spec?
7. **Denominators.** The % of rows with another number of simultaneous positions (cap 1: 500 $; base 2 000 – 5 000 $) are not comparable by size. Which single denominator should the comparison rows use (the base's capital, as K8's `net % h6c cap`)?
8. **One event, one coin.** UAI 08.11 is 83 % of the refused loss of the gate 10 V and the thing every exit pays for; is any gate or exit claim admissible when it is carried by one event, and what leave-out is the minimum (UAI, the 5 heaviest coins, the heaviest date)?
9. **The two UAI counts** (9 fills −29.2 % vs 10 fills −31.4 %) and the capital definitions: E1's base capital (max concurrent positions of the base run, AIN 4 000 $) vs P1a's `capital_usd_max` column (AIN 4 500 $ with the same net % +15.79, so it looks like the maximum over the four phases — my inference from the column name): is the % table of P1a / P1b on a different denominator than E1's?
10. **Owner definitions I read myself:** the «leg start» (the frozen centre's lag 10 / 30 / 60 s), «трейл тейк» (two readings kept), «по прибыль» (a take in %), «по натру» (the NATR at the entry), the time cap's «median» (per coin), the cascade of levels (1-min swing pivots, m = 5), re-entry (a / b). Which must go to the owner before anything is built on them (the coordinator carries the questions)?
11. **Walk-forward per coin.** None of the exits was chosen per coin from the coin's earlier fills (about 50 fills a coin, 213 cells). The owner's idea says the opposite of a portable value («это должно быть именно подгонкой … важно адаптироваться к ним в моменте на монете»): is that the next run, and against what shuffle null?
12. **Is the composed base itself acceptable as «the strategy»?** It has no stop, no time-out, no cap, an arm of 24 h and re-entry only across windows; on it 15 of 56 coins are below zero and UAI is −51.21 % with a 53.60 % drawdown. The owner's thesis was «не денег добавил а идиотизма сократил»: which of §4.2's exits or §4.4's gates reduces the nonsense without a count of coins below larger than above?

## 7. Not done, files, run

Not done: the phase run of the E1 / E2 exit rules (the band is P1a's from the base), the walk-forward choice of an exit per coin, the centre's memory 5 … 160 s, the own-time exit as a family, the event-driven grid, the 3-h arm as a run, joint runs, gates on the E2 rules, the frozen centre with a stop at the squeeze beyond stop4d / the trailing stop, the book. Not asked: the owner's answers (§6 item 10).

Sources, all on master: card `kb/task/TK-1125.md` (K8, A9, N1, N2, E1, E2, P1a, P1b sections); `data/wick-only/{k8-leg-take, a9-order-flow, n1-nonsense, n2-nonsense, e1-exit-grid, e2-exit-grid, p1a-phase-step, p1b-leg-floor, h6c-own-floor, k1-own-book}/README.md` and csv; `docs/research/reviews/tk1125-turbo-critic-2026-12-18-owner-spec.md`. Code that made the tables: `tools/p42/tk1125/spec_v2_tables.py` (`python -I spec_v2_tables.py <repo root> <out dir>`; 5 fragments, no engine). Speed: no engine run; base 205 s one exit-grid run on srv (E2, measured) not spent.
