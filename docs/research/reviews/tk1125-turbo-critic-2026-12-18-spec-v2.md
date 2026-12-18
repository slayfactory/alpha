# TK-1125 — turbo-critic: tear-down of the wick strategy spec v2 (18.12.2026)

**FIX.** The spec (`kb/task/TK-1125/spec-v2.md` at 4b53b226a, branch `t3/tk1125-wick-strategy-spec-v2`) is an honest inventory, and its three headline readings do not survive a recount on a fixed capital: (1) the % and the noise band ride on a capital that changes between variants (42 of 57 coins change capital between the four phases; AGT's band is 21.05 pp as written and 8.1 – 9.4 pp on one capital); (2) «no exit beats the centre exit on more coins than it loses» is a count of signs inside the noise — outside the band the exits cost 1 – 4 coins and cut the largest drawdown from 53.6 % to 17 – 20 %; (3) «cap 1: drawdown lower on 0 coins, higher on 39» reverses on the base capital — lower on 29, higher on 0. The frozen centre (§3.2) is a far take with no way out: +842 $ is +20 921 $ minus 20 101 $ marked at an arbitrary instant.

Owner words (brief): «как все доделается и пересчитается, заново выведи спеку и отдай супер критику на разъёб и дальше продолжишь» · «передавай все это супер критику и проси чтобы разъебал и доебался до каждого пункта» · «все нужно в ПРОЦЕНТАХ!»

Label of everything below: a count on seen data, ONE month (14.10 – 13.11.2026 UTC), nothing registered; my reasoning, a direction, not a closure. Flags are models: a refused fill is dropped, nothing re-armed.

## 0. What was read and counted

- Read: the spec whole (354 lines); `e1-exit-grid`, `e2-exit-grid`, `p1a-phase-step`, `p1b-leg-floor`, `n2-nonsense` csv files and the parts of their README that the spec cites; my earlier record `tk1125-turbo-critic-2026-12-18-owner-spec.md` §7 – §9.
- Counted (no engine; `tools/p42/tk1125/spec_v2_critic_recount.py`, 8 parts, seconds on the PC): the base by episode, half-month, week; all 212 + 205 exit rules per coin on the BASE capital against the P1a band and against drawdown; the band per phase capital; 27 gate flags (8 of them joint); cap 1 of N2 against the E1 flag fill by fill; depth in % of the price; step and leg-window variants on the base capital.
- **Fixed capital** in every table of mine = the coin's capital of the base row (`base-per-coin.csv`), the same for every variant. «Outside the band» = the change of the coin's net % on that capital exceeds the coin's P1a band. «ex-UAI money» = the sum of net $ of the other 55 coins as a share of the base's 2 836 $ (a pooled number, used only as the cost column of a trade-off, never as a result).
- Trials added by this record on the same month: 27 flag cells (8 of them joint), 4 splits (half, week, odd / even episode, hold time). Running count of cells looked at on this month is above 700.

## 1. Four findings that change the reading

### 1.1 The denominator moves, so the % and the band are not what they say

Capital = the coin's realised maximum of concurrent positions × 500 $. It is an order statistic of the same run, so it changes with every variant.

| where | coins whose capital differs from the base's | effect |
|---|---|---|
| P1a, four phases | 42 of 57 between phases | the band mixes P&L noise with a 500 $ step of the denominator |
| P1b variants | 19 – 63 per variant | W3: AGT 3 000 → 4 500 $, IDOL 4 500 → 6 500 $ |
| E1 cap 1 / cap 2 | 47 / 41 | 500 $ / 1 000 $ against 2 000 – 5 000 $ |
| E2 frozen centre | 14 | AIN 4 000 → 5 500 $, Q 4 000 → 6 000 $ |

The band per coin, as in `noise-band.csv` and on one capital (coins with ≥ 30 trades): AGT 21.05 → 8.08 (9.43 on the base capital); EVAA 5.99 → 2.15; AKE 4.64 → 2.24; PARTI 1.85 → 0.84; LYN 14.32 → 9.85; UAI 15.37 → 19.31; BULLA 10.18 → 11.20. The median hardly moves (6.51 → 6.42 pp), every per-coin mark does. «AGT +37 / +45 / +24 / +25 %»: in dollars the four phases span 283 $ (8.1 pp of 3 500 $); the rest of the 21 pp is the capital moving between 2 500 and 3 500 $.

Consequence: every «inside / outside» of §2.4 and §3.2 and every % of §4.3 / §4.4 has to be redone on one capital per coin. The answer to the spec's question 7: one denominator per coin for all rows — the committed ladder (10 rungs × 500 $ = 5 000 $ a side) or the base's capital — and the realised maximum as its own column.

### 1.2 «No exit beats the centre exit» is a sign count inside the noise; the question asked was the tail

The claim is true as counted: 0 of 212 E1 rules have more coins above than below by net $ (my recount: 0). Against the band on the base capital the same rules look like this (coins outside the band above / below; ≥ 30-trade coins in brackets; the largest drawdown and the worst coin over the 56; ex-UAI money):

| row | above / below ($ sign) | outside the band above / below | largest dd % | worst coin % | ex-UAI money |
|---|---|---|---|---|---|
| base | — | — | 53.6 | −51.2 | 100 % |
| trailing take (i) 4 V | 15 / 25 | 2 / 4 (1 / 1) | 17.6 | −17.6 | 67 % |
| take 2 V | 14 / 31 | 3 / 3 (1 / 0) | 19.2 | −17.1 | 68 % |
| stop 8 NATR | 8 / 8 | 1 / 3 (1 / 2) | 18.2 | −16.2 | 75 % |
| take 2 NATR | 15 / 30 | 4 / 3 (1 / 1) | 20.4 | −14.1 | 69 % |
| stop 2 d | — | 1 / 2 (1 / 1) | 33.8 | −31.4 | 73 % |
| stop 4 d (the spec's «best») | 3 / 7 | 0 / 1 (0 / 1) | 47.1 | −44.7 | 82 % |
| cut 2 d (the spec's «best») | 9 / 14 | 0 / 1 (0 / 1) | 43.7 | −41.3 | 86 % |
| take 0.5 d | 19 / 30 | 4 / 1 (0 / 0) | 51.8 | −49.4 | 86 % |
| trailing stop a0 b0.25 | 15 / 40 | 7 / 27 (3 / 8) | 11.4 | −10.4 | −19 % |

Three things follow. (a) «loses on 25 – 40 of the other coins» is mostly differences smaller than the phase noise of the same coin: trailing take (i) 4 V is below on 25 coins by sign and on 4 outside the band. (b) The measure is not the one his words ask for: «не денег добавил а идиотизма сократил» and «что стопа нет это прикол конечно» are about the tail. On drawdown 152 of the 212 E1 rules lower it on more coins than they raise it; the spec's table has no drawdown column in the headline. (c) The rule that picked stop 4 d and cut 2 d («largest above − below among rules changing ≥ 10 coins», written after the look) picks the two rules that do the least to the tail (47.1 % and 43.7 %). The cost is real and is in the money column: 25 – 33 % of the ex-UAI money for a tail of 17 – 20 %.

### 1.3 Entry gates sit above the exits on the same trade-off, and the spec's cap-1 drawdown line is a denominator artefact

Flags on the base, base capital (my `capk` for the cap; kept fills 971 at cap 1 = the spec's 1 998 − 1 027):

| flag | kept fills | outside the band above / below | largest dd % | worst coin % | ex-UAI money | UAI % | AGT % |
|---|---|---|---|---|---|---|---|
| none | 1 998 | — | 53.6 | −51.2 | 100 % | −51.2 | 37.2 |
| approach share ≥ 0.2 | 1 739 | 3 / 2 (3 / 0) | 16.9 | −16.9 | 122 % | −4.4 | 27.9 |
| approach share ≥ 0.33 | 1 363 | 3 / 9 (3 / 2) | 13.7 | −13.7 | 95 % | −1.2 | 19.8 |
| depth ≤ 15 V | 1 920 | 1 / 1 (1 / 0) | 20.7 | −18.7 | 104 % | −14.9 | 37.4 |
| depth ≤ 10 V | 1 794 | 1 / 3 (1 / 0) | 20.7 | −18.4 | 95 % | −5.6 | 35.5 |
| cap 4 | 1 860 | 1 / 1 (1 / 0) | 25.8 | −24.1 | 90 % | −24.1 | 34.2 |
| cap 2 | 1 458 | 2 / 10 (2 / 3) | 14.8 | −13.0 | 57 % | −13.0 | 21.0 |
| cap 1 | 971 | 2 / 13 (2 / 5) | 7.6 | −6.4 | 33 % | −6.4 | 13.2 |
| wick age ≤ 3 h | 370 | 4 / 19 (4 / 6) | 8.0 | −2.8 | 31 % | −0.5 | 11.8 |
| wick age ≤ 6 h | 722 | 5 / 18 (4 / 5) | 7.6 | −3.4 | 67 % | 1.6 | 18.6 |
| wick age ≤ 6 h OR approach ≥ 0.33 | 1 597 | 3 / 5 (3 / 2) | 18.2 | −12.8 | 119 % | −0.8 | 31.9 |

- **Row G2 is wrong as written.** «Cap 1: drawdown lower on 0 / higher on 39» is in % of 500 $. On the base capital the drawdown under cap 1 is lower on 29 coins, higher on 0, equal on 27; the largest is 7.6 % against 53.6 %. Cap 1 does cost money (33 % of the ex-UAI money is left), which is the true objection; cap 4 keeps 90 % and halves the tail. In the spec's §4.4 «cap 1: UAI −64.0 %, AGT +79.3 %» is −320 $ and +397 $.
- A gate buys the same tail as an exit for 0 – 10 % of the money instead of 25 – 33 %. The gates were shown only with sign counts («refused part earns on 30 – 40 of the coins touched»).
- **One event carries every gate.** The refused $ of every flag above is more than 100 % UAI: depth ≤ 10 V refuses −2 150 $, of which UAI −2 279 $; the other 23 coins' refused part is +129 $. UAI 08.11 is one stack of 10 fills that left at one instant. After any gate the worst coin is LYN (−16.9 %, 22 episodes, 9 of them above zero): a coin that loses steadily, and no gate here touches it.
- Depth in V and the approach share are one axis measured twice (rank correlation −0.62 over 1 998 fills); the wick age is independent of both (−0.02). So the joint grid has two entry axes, not three.

### 1.4 The spec files the two strongest levers as «nothing to say»

- **Centre memory (row B1).** P1a's «unscaled» cells are memory cells: 250 ms unscaled = a 5-s memory. On the base capital it gives UAI −1 148 $ (−23.0 %) against −2 561 $, the largest drawdown 24.1 % against 53.6 %, 45 coins above zero and 14 below, ex-UAI money 134 %, outside the band 13 above / 14 below. The 2-s unscaled cell (40-s memory): 44 above / 6 below, ex-UAI money 175 %, outside the band 11 above / 9 below. The memory was never swept at a fixed step, and the spec reads these cells only as fill counts.
- **Step (row B2).** His doubt was «не великоват ли шаг». The data lean the other way: 2 s with the memory held at 20 s is outside the band above on 7 coins and below on 2, ex-UAI money 149 %, fills +21 %; 250 ms scaled is above on 5 and below on 14 (75 %). Four points, monotone toward the coarse end, and 2 s is the edge of the grid: 3 s and 4 s were not run.
- **Leg window (row D2).** «Not a peak, inside the band» is right for the net and misses the tail: the largest drawdown is 53.6 % at 10 s, 39.9 % at 20 s, 30.8 % at 30 s, 20.9 % at 60 s, with ex-UAI money 120 / 111 / 91 %; UAI −51.2 → −37.1 → −27.7 → −16.8 %, AGT 37.2 → 36.4 → 33.4 → 28.9 %. W 3 and 5 go the other way (60.7 %, 59.2 %).

## 2. A verdict per row of §2.1 (23 rows)

holds = the row's statement survives my recount; weak = true as counted, not a ground for a decision; wrong = the number or the reading does not stand; unmeasured = nothing in the data sees it.

| id | verdict | the number that decides | what was not checked / the push the other way |
|---|---|---|---|
| A1 top 20 by 3-h NATR | unmeasured | 40 of 56 coins have ≤ 3 trade days, the median coin 2; only 14 coins trade in both halves of the month | the selector makes the coin list and the list is the result; «top 20 only, no wick memory» still not run; no NATR rank in the fill file |
| A2 volume ≥ 1 M$ | unmeasured | 1 M$ a day is 694 $ a minute on average against a 5 000 $ ladder | must be read with H1 and H4 (printed size) |
| A3 armed 24 h | holds | ≤ 3 h keeps 31 % of the ex-UAI money, below the band on 19 coins, above on 4; ≤ 12 h does not cut UAI (its wick was 9.6 h old) | a flag, not a run; the age is independent of the approach (−0.02), so it is its own axis |
| A4 wick catalogue | unmeasured | 48 definitions counted as events, 0 with money | the 60 % and 2 × body parts were never varied |
| A5 ≥ 5 wicks, 20 min, 2 h | unmeasured | the 2-h window is what ends the tape for the 716 frozen fills and resets «no re-entry» | — |
| B1 gain 0.05 (20 s) | wrong as «nothing to say» | memory 5 s: largest dd 53.6 → 24.1 %, UAI −51.2 → −23.0 %; memory 40 s: ex-UAI money 175 % | the memory at a fixed step; the centre is the depth reference AND the exit target, one number does both |
| B2 step 1 s | holds on «250 ms is another entry»; weak on direction | 2 s scaled: 7 above / 2 below outside the band, ex-UAI money 149 % | 3 s, 4 s; the step is three clocks in one (§4 R1) |
| B3 phase | holds; the per-coin values are wrong | median band 6.5 pp on ≥ 30-trade coins; 42 of 57 coins change capital between phases | the band on one capital; 8 phases; a band of the variant, not of the base |
| B4 clip, σ window | unmeasured | σ feeds the gate C1 and the clip, five numbers, 0 runs | joint with C1 |
| C1 gate 1.5 σ | unmeasured | a rung rests 2.0 s; the gate sets the trade count | the trade-count knob of the whole thing was never moved; 1.5 and 5.0 came from a stats stage of another base |
| D1 rung list | weak; wrong on the deep rungs | rungs j = 12 and 16: −129 $ and −127 $ with UAI, +41 $ and −21 $ without (15 and 10 fills); the row's counts (36 / 17, 1 058 fills) are from the base WITH re-entries, not this one (646 fills, 33 / 20) | in % of the price: 1 159 fills (58 %) are shallower than 3 % and bring +68 $; 746 fills at 3 – 10 % bring +2 615 $ ex-UAI (60 – 94 bps a fill) |
| D2 W = 10 s | holds on the net; weak (tail not counted) | largest dd 53.6 / 39.9 / 30.8 / 20.9 % at 10 / 20 / 30 / 60 s | W changes V, so it changes every rung depth and the floor in V: joint with D1, I1, G3 |
| I1 floor p15 | weak | no floor: 8 147 fills for 68 % of the ex-UAI money; q0 6 453 fills, 102 %; the floor in % of the price runs from 0.07 % to 8 % by coin (median fill 1.45 %) | the parameter is not in %; a floor in % of the price (1 / 2 / 3 %) was never run |
| F1 one order per price | holds | 0 of 2 717 maker fills removed | under longer holds (frozen centre) the guard would bite and was not applied |
| F2 no re-entry | holds: the ban costs | reading (a): ex-UAI money 141 %, outside the band 4 above / 1 below, largest dd unchanged (53.5 %) | which reading he means is his answer; joint with the cap (both are «how many positions in a stack») |
| F3 target guard | holds | fired 0 times; 2 of 1 998 | — |
| G1 centre exit, no stop | holds by sign; weak as a decision | §1.2: exits cost 1 – 4 coins outside the band, cut the largest dd to 17 – 20 %, for 25 – 33 % of the ex-UAI money | every exit is per fill, none per stack; no exit was run on a gated base |
| G2 cap | wrong on drawdown | on the base capital cap 1 lowers dd on 29 coins, raises on 0; money left 33 %; cap 4: 90 %, dd 25.8 % | cap 3 – 6 were not in E1; N2's choice of cap 1 was made on 12 of AGT's 38 windows (§3.1) |
| G3 gate 10 V | weak (one event), cheapest row of the trade-off | refused −2 150 $, of which UAI −2 279 $; 15 V: 78 fills refused, 1 / 1 outside the band, dd 20.7 % | same axis as the approach share (−0.62): choose one |
| H1 500 $ | unmeasured | — | with A2 and H4 |
| H2 fees | holds (his «комса ок») | the 819 fills shallower than 2 % net 2.5 bps each: one fee tier decides their sign | — |
| H3 latency | holds; the model cannot see it | 3 / 51 / 2 coins, 9 and 6 fills differ | a fill model without a queue has nothing for latency to change |
| H4 fill model | unmeasured, the largest open risk | 1 373 messages in the peak minute against 1 200; printed size against 500 $ not checked on this base | the shallow 58 % of fills (2.5 bps) are the ones a queue would erase; the 3 – 10 % depth fills are not |

## 3. §2.2, §3, §3.2 and the three gaps

**§2.2 one at a time — holds as a description, and the flags already allow joint counts in seconds.** Eight joint cells of mine (§1.3 and the script): «wick age ≤ 6 h OR approach ≥ 0.33» is outside the band on 3 / 5, dd 18.2 %, ex-UAI money 119 %, 44 coins above zero and 10 below — better than either flag alone, and a pick among 8 cells on seen data. Depth ≤ 10 V + cap 4 adds nothing to either (dd 18.3 %, 88 %).

**§3 the per-coin base — the sign count overstates what a coin is.**
- 41 above / 15 below by sign; over the four phases 32 coins are above zero in every phase, 6 below in every phase, 19 change sign or touch zero (≥ 30 trades: 10 / 4 / 3).
- A coin here is a two-day episode: median 2 trade days, 40 of 56 coins ≤ 3 days, 5 coins ≥ 10 days. Of the 14 coins that trade in both halves 11 are above zero in both, 0 are below in both. The data hold no «bad coin» seen twice: K1-style stand-aside and a walk-forward choice per coin (question 11) have about two days to learn from.
- The unit is the episode, not the fill: 985 chains of fills (gap ≤ 60 s) over 598 windows. 6 of the 15 coins below zero change sign without their single worst episode; 11 of the 41 above lose theirs without their single best; 22 coins have fewer than 5 episodes.
- The pooled sum the spec rightly refuses as a result still has to be said once: +276 $ on 119 500 $ of capital (+0.23 %), gross +10 285 $ / −10 009 $; without UAI +2 836 $; by 7-day block (the last one is the last 10 days, 04.11 – 13.11) +637 / +215 / +794 / −1 370 $, coins below zero 2 / 7 / 7 / 10. AGT + AIN + BULLA are 83 % of the ex-UAI sum. His own forecast was «скорее всего без реакций на возврат это будет чудовищно плохо» — the composed base IS the version without reactions, and it nets about zero.
- Hold time splits the month cleanly and after the fact: 1 434 fills out within 120 s = +8 210 $ (98.8 % of the fills out within 30 s and 77.7 % of those out in 30 – 120 s close above zero), 564 fills held longer = −7 934 $ (120 – 600 s: above zero on 9 coins, below on 27; over 600 s: 0 and 3).

**§3.2 the frozen centre — weak as a result, alive as a direction.**
- Artefact: 716 of 1 998 fills (36 %) are closed by the end of the data, between 11 min and 2 h 11 min after the entry depending on where in the 2-h window the fill fell — a random time-out. The total is +20 921 $ on 1 274 fills and −20 101 $ on 716; a 4.2 % change of the mark of the 716 erases the +842 $.
- On the base capital: outside the band 23 – 24 above / 12 below (≥ 30 trades 8 / 5); drawdown lower on 9 coins, higher on 27; largest dd 83.1 %, worst trade −90.1 %. The one honest closer that was tested turns the money around: with stop 4 d the ex-UAI money is 89 % of the base's (169 % without it) and the largest dd is still 76.0 %.
- Not checked by the executor: F1 and the caps under 15 × longer holds (the «same 1 998 fills» would not be the same in the engine); the band of the frozen rule itself; any margin model.
- The push the other way: the coins it lifts outside the band are the base's losers and flat ones — Q +33.7 pp, SIREN +20.9, ARIA +18.6, PTB +13.9, IDOL +9.9 (the spec's own-capital figures). On these the live centre walks to the price and exits early. That is a statement about the centre's memory (§1.4), and a far target on HALF the size with a stack-level stop is the variant that keeps it.

### 3.1 The executor's three gaps — all three reconcile

1. **N2 against E1 on cap 1 (BULLA, AGT).** The bases agree where they overlap; the gap is the window set. AGT: N2 sees 12 of AGT's 38 windows with fills; inside them E1 has the same 41 fills, +174 $, as N2's `nr+Gd` (41 of 41 identical). The other 26 windows hold 68 fills and +943 $ — the stand-aside rule that chose the stored windows (spec §0) dropped 84 % of AGT's month. Cap 1 inside the common windows: flag 15 fills, +31 $; N2's run 16 fills, −7 $; 14 fills identical. BULLA: 14 of 33 windows; inside them E1 42 fills, +204 $ against N2's `h6c` 43 fills, +201 $; cap 1 flag +3 $ against −4 $ (9 of 18 fills identical: N2's base differs inside the windows too). E1's sentence «N2's −4 / −7 was a window-local cap, not reproduced» is wrong: it reproduces to 7 – 38 $ once restricted to N2's windows. Base of record: E1's (all armed windows). N2's choice of `c: cap1` was made where AGT has 16 % of its money and has to be redone on the composed base, as a run.
2. **UAI 08.11: 9 or 10 fills.** One stack of 10: 4 fills at 01:20:35 UTC, 5 at 01:21:00, 1 at 01:23:13, all out at 01:34:03. The «chain within 60 s» stops before the tenth (133 s later): 9 fills −1 459 $, the tenth −110 $, together −1 569 $ = −31.4 % of 5 000 $. Use 10; define an episode by the open stack, not by a 60-s gap.
3. **14 or 15 coins below zero.** HAEDAL is −0.15 $: «equal» under the 0.5 $ dead band of the README (41 / 1 / 14), «below» by the sign of the csv (41 / 15). Use the dead band everywhere.

Question 9 (two capitals): confirmed — `capital_usd_max` of P1a is the maximum over the four phases, the band is computed on each phase's own capital, and 25 coins have a P1a capital different from E1's.

## 4. Ranked run plan (ceiling × chance)

Ceilings are flag-level counts of this record on seen data: the size of what could be there, not a forecast.

| # | run | titrated JOINTLY | ceiling (measured basis) | chance | cost |
|---|---|---|---|---|---|
| R0 | Tables on one capital per coin; band on that capital; columns: drawdown, UAI-out, six-heaviest-out, episodes | — | removes wrong marks on 42 coins; no money | certain | minutes, no engine |
| R0b | Fill model on the stored fills: printed size against 500 $ per rung, messages a minute with rungs shallower than 3 % removed | H4 × H1 × A2 | a gate on everything; the shallow 58 % of fills are 25 % of the net and most of the messages | medium that it removes the shallow fills, low for the 3 – 10 % ones | minutes |
| R1 | **Events instead of the 1-s grid**: three clocks — centre updated on every print with memory τ in seconds; the gate on a sliding window evaluated at every print; a level placed at the gate-on print + 4 ms and held H seconds. Grid τ 5 / 20 / 40 × H 0.5 / 1 / 2 / 4 (12 cells), then the best row finer | B1 × B2 × B3 (and G1: the same centre is the exit target) | ex-UAI money +49 … +75 % (the 2-s cells) and largest dd 53.6 → 24.1 % (the 5-s cell); the phase band (6.5 pp) should go to zero by construction (a tape-shift test shows it), so every later comparison gets sharper | medium-high: 2 of the 6 existing cells are already outside the band (7 / 2 and 11 / 9) | 12 engine passes; base 205 s one exit-grid run on srv (measured) |
| R2 | Entry depth in %, on R1's clock: W 10 / 20 / 30 / 60 s × floor in % of the price none / 1 / 2 / 3 % × one slide gate (depth in V 10 / 15 OR approach share 0.2 / 0.33, with its windows 5 / 30, 10 / 60, 20 / 120 s) | D1 × D2 × I1 × G3 × approach (V is made by W; the floor and the gate are in V) | largest dd to 17 – 21 % at 95 – 122 % of the ex-UAI money; about half the fills and messages gone | medium: the tail evidence is one stack of one coin | W as 4 engine passes, floor and gate as flags inside each, then the 3 best cells as runs |
| R3 | Stack size: cap none / 6 / 4 / 2 × re-entry (a) on / off, on R2's gate | G2 × F2 × the gate | re-entry (a) +41 % ex-UAI money at an unchanged tail; cap 4 dd 25.8 % at 90 % | medium | 8 runs (the cap and the re-entry change the engine state) |
| R4 | His reactions on the return, never built on this base: enter only after the tape fades / the volume repeats / the speed drops; virtual rungs placed only on the return | with R2's gate | the largest: 564 fills held over 120 s = −7 934 $ against +8 210 $ for the rest | low to unknown; earlier layers h1 – h4 on older bases did not find it | a feature pass first (what is visible before the entry), then runs |
| R5 | Exits on the gated base, per STACK (§5) | exit × gate | the gated tail 17 % (LYN) → about 10 %; expected money cost below the 25 – 33 % measured with UAI inside | low-medium | one exit-grid pass per gate cell |
| R6 | Selector: «top 20 only, no wick memory»; top 10 / 20 / 40; NATR window 1 / 3 / 6 h; the arm 6 h as a RUN | A1 × A3 × A5 | unknown; it changes the coin list every other number stands on | unknown | new windows for all coins: the most expensive, one cell first |
| R7 | A second month for the chosen cell only | — | the only check that is not on seen data | — | his decision: «причем тут 9 месяцев если я говорил вообще про один?» — one question through the coordinator, not a run of mine |

Order: R0 and R0b now (no engine) → R1 → R2 → R3 → R5, with R4's feature pass beside R1. Alone, not jointly: H3 latency, F1, F3, H2.

**A rule for «different», written before R1** (answer to questions 1, 3, 6, 8): a cell differs from its reference only if, on one capital, it is outside the band on at least 3 more of the ≥ 30-trade coins one way than the other, AND the direction holds with UAI removed and with the six heaviest coins removed. Cells are ranked by the largest drawdown subject to ≥ 90 % of the ex-UAI money. Every cell looked at is counted. The headline count stays over all coins, with the ≥ 30-trade count beside it and the episode count per coin.

## 5. His exit list — what is still not tested

«стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе»; «забыл добавить выход по центру, выход по прибыль(какой то), выход по риск реварду, выход по натру».

1. **Every exit per stack, not per fill.** E1: «every exit is a function of one fill's own path». UAI 08.11 is a stack of 10: a stop on the stack's loss in % of the coin's capital, an exit at the stack's average price, a size cut when the k-th rung fills. N2 ran a stack stop on the other base only.
2. **«вместе».** Pairs on a coarse 3 × 3 grid and 3 triples; no stop × take × trail on one stack, none on a gated base.
3. **«выход по центру» as a family**: memory 5 / 10 / 20 / 40 / 80 / 160 s — not run (R1 covers it); the frozen centre with a real closer; half the size at the live centre and half at the far target.
4. **«снижение объёма при уходе в минус»**: only a taker cut of half at k × d; not a maker cut on a partial return, not a cut by the count of filled rungs.
5. **«безубыток»**: only a taker at entry + fees after a × d; not at the stack's average.
6. **«выход по натру» / «по прибыль»**: run on the executor's own readings (NATR at the entry; a take in % of the entry). The readings are «ours»; with «трейл тейк» (two readings) and the «leg start» lag they go to him as one question.
7. **Exits by a reaction** — his first message: «затухание», «скорость ленты», «повторяющийся объём»: none exists as an exit or as an entry.

## 6. Framing — his and ours

| in the spec | whose | note |
|---|---|---|
| % of the coin's own capital | his («все нужно в ПРОЦЕНТАХ!») | the denominator = realised max concurrent × 500 $ is **ours** and changes the object: a % that moves when nothing but the denominator moves. FIX (§1.1) |
| count of coins above / below by net $ | ours | his measure of an exit is the tail. Run both; the tail first |
| «leg start» = centre 10 / 30 / 60 s before | ours | to him, before anything is built on the frozen centre |
| the composed base as «the strategy» | ours | his idea names reactions on the return as load-bearing; the base has none. Say so in the first paragraph |
| one month | his | kept; R7 is his decision |
| 3-h NATR window, the wick catalogue, 24-h arm | ours | never run with money (A1, A3 – A5) |

## 7. The spec's twelve questions, short

1 — no: signs over all coins plus the band count on one capital plus episodes (§4 rule). 2 — yes, an artefact of the tape end (§3.2); a stack stop and a time cap as the closer; the band must be the rule's own. 3 — §4, J-clusters in the table; overfit by the written rule and the trial counter. 4 — the approach / V gate, cap 4, the 6-h arm, in that order (R2, R3, R6). 5 — reconciled (§3.1); E1's base is the record; redo N2's choice. 6 — the band on one capital first; 8 phases only if R1 is not run (R1 removes the phase). 7 — one capital per coin for all rows. 8 — every claim with UAI out and the six heaviest out. 9 — reconciled; yes, another denominator. 10 — the «leg start», «трейл тейк», «по натру», «по прибыль», the re-entry reading: one message through the coordinator. 11 — not per coin from earlier fills (two days of life); per coin-state within its first hours. 12 — as a description, yes; as a strategy it nets +0.23 % with a 53.6 % hole, and approach ≥ 0.2 / depth ≤ 15 V / cap 4 are the rows that cut the hole with at most 2 coins below the band.

## 8. Development

- **What works and why (my reasoning).** Entries deeper than 3 % of the price that return within two minutes: 746 fills at 3 – 10 %, +2 615 $ without UAI, 60 – 94 bps a fill; the fills out within 30 s are above zero on 31 of 31 coins, those out in 30 – 120 s on 42 of 47. The engine is an acceleration detector, and the money is in the deep part of the ladder.
- **What does not carry weight.** The shallow 58 % of fills (2.5 bps each): they make the message load and the fill-model risk and a quarter of the net.
- **What breaks it.** One mechanism seen once at full size: a slide that fills the whole stack while the centre waits 13 minutes. The centre's memory, the leg window, the approach / depth gate and the cap all cut it, each from another side — which is why they must be crossed, not stacked.
- **Next variants, outsiders included.** The event clock with τ and H in seconds · the coarse end of the step (2 – 4 s) · memory 5 s for the exit target with 20 – 40 s for the depth reference (two centres) · W 20 – 30 s · a floor in % of the price · approach ≥ 0.2 as a gate and as half size · cap 4 with re-entry (a) on · the far (frozen) target on half the size with a stack stop — alive for Q, SIREN, ARIA, IDOL · W 60 s, below the band on 8 coins and the lowest tail of the window axis (20.9 %), a slow-leg mode · cap 1 as the mode of a coin already in a slide · stop 8 NATR, the steadiest exit, dropped by the count rule · reactions on the return, his own first idea, not yet built.
- **What not to conclude.** That exits do not help: they were measured per fill, on the ungated base, by sign. That the gate is found: one stack of one coin, picked among 27 flag cells. That the frozen centre is refuted: its closer was never built.

## 9. Attacked in my own reading, and not checked

- Every gate and cap row is a flag: a refusal changes the one-price ledger and the re-arm state in the engine. Exact only where N2 ran the rule (the 10 V gate, cap 1), and that was on another window set.
- My band is P1a's range of 4 draws applied on the base capital; it understates the spread and is the base's, not the variant's. A wider band moves more cells inside — it strengthens §1.2 and weakens every «outside» row of §1.3 and §1.4.
- «ex-UAI money» is a pooled sum over 55 coins and 83 % of it is three coins; the six-heaviest-out column is in the script (`ex3`), not in the tables here: approach ≥ 0.2 keeps 93 %, depth ≤ 10 V 70 %, cap 4 81 %, trailing take (i) 4 V 60 %, stop 8 NATR 102 %.
- The memory reading of §1.4 comes from cells where the step moved too (250 ms with 5 s; 2 s with 40 s); memory and step are not separated — that is R1, not a result.
- The drawdown of a flag row is my own (cumulative net by exit time per coin; it reproduces the base's 53.6 %).
- Look-ahead and fills of the kernels were not re-read; I rely on the fill-by-fill reconcile to K1 (2 717 / 2 717). The E1 / E2 README were read only where the spec cites them. K8, A9, N1 were not recounted.
- No engine run; nothing on srv. The task card was not edited.

## 10. Record lines

- **False positive:** the base's «41 coins above zero»: the last 10 days are −1 370 $ against +1 646 $ in the first 21 (coins below zero 2 / 7 / 7 / 10 by block); the best 7-day block is 288 % of the month's +276 $; the top 10 trades are +487 $ (4.7 % of the gross profit), so the edge is not in a few trades but in three coins — AGT + AIN + BULLA are 83 % of the ex-UAI net; 19 of 57 coins change sign over the four phases. The frozen centre: 716 fills (36 %) marked at the tape end, +842 $ = 4.2 % of either side.
- **False negative:** dropped or lower-ranked rows that are steadier on the tail: approach ≥ 0.2 (largest dd 16.9 % against 53.6 %, ex-UAI money 122 %), depth ≤ 15 V (20.7 %, 104 %), cap 4 (25.8 %, 90 %), stop 8 NATR (18.2 %, 75 %), trailing take (i) 4 V (17.6 %, 67 %), W 30 s (30.8 %, 111 %), memory 5 s (24.1 %, 134 %); each loses 0 – 33 % of the ex-UAI money against the base.
- **Scope vs owner words:** the tear-down he asked for and no more — every row of §2.1 has a verdict with its number, §2.2 / §3 / §3.2 and the three gaps are answered, the run plan is ranked; no engine run, no card edit, no page. One addition beyond the brief: the recount script (`tools/p42/tk1125/spec_v2_critic_recount.py`), so the numbers here can be re-made.
- **Speed first:** n/a for an engine — nothing ran; the recount reads stored csv files on the PC in seconds (8 parts, one pass each); base 205 s for one exit-grid run on srv (E2, measured) was not spent.
- **One remark ≠ rule:** «все нужно в ПРОЦЕНТАХ!» was turned into «% of the row's own realised capital» without asking which capital; the denominator is ours (§1.1, §6).

PASS / FIX: **FIX** — `kb/task/TK-1125/spec-v2.md` §0 Units → one capital per coin for all rows, band on that capital · §2.1 G2 → drawdown on the base capital (lower on 29, higher on 0) · §2.1 B1, B2, D2 → the tail and the direction of §1.4 · §2.1 D1 → counts of this base, depth in % of the price · §4.2 → a drawdown and a band column, the «best» rule replaced by §4's · §3.2 / §5.1 → «a far take with no closer», not «the one family that beats» · §6 item 5, §5.2 → reconciled (§3.1) · first paragraph → the base has no reaction on the return and nets +0.23 %.
