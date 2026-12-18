# TK-1125 — turbo-critic, round 2: tear-down of the wick strategy spec v3 (18.12.2026)

**REVISE.** The spec (`kb/task/TK-1125/spec-v3.md` at 61dae6241, branch `t3/tk1125-wick-strategy-spec-v3`) is an honest inventory and its arithmetic reproduces (17.6 % PTB, 16.0 % IRYS, ex-UAI money 107 %). Its headline does not carry what it is read as. **(1) The «3× cut» 53.6 → 17.6 % is three episodes of one coin in six days** (UAI 02.11, 05.11, 08.11 UTC = 52.3 of the 117.0 pp of the ten worst episodes of the base). Without UAI the largest drawdown goes 22.6 → 17.6 %, the median of a random refusal of the same 26.2 % of the fills (17.5 %; 51 % of 1 000 draws are at or below it), and the count of episodes worse than −2 % of the coin's capital is **29 before and 29 after** (a random refusal leaves 20; p95 24). **(2) My round-1 rule for «different» is the wrong instrument for a tail** — it counts NET % on 17 coins, so a one-coin tail moves it by at most 1 — **and the obvious replacement is biased the other way:** a random refusal of 26.2 % of the fills lowers the drawdown on 14 of the 17 big coins (the R2 base: 12). **(3) «Largest drawdown 17.6 %» has four values by the denominator:** 17.6 % (PTB) on the E1 capital, 24.2 % (UAI) on the run's own capital, 19.3 – 23.3 % (PTB, AGT) marked to market — the metric is realised only, with no stop — and 11.1 % of the book's own capital (33.0 % for the E1 base). **(4) The base is two different things in the two halves of the month:** first half 850 fills against 840, 160 % of the ex-UAI money, drawdown lower on 11 coins and higher on 17; second half 622 against 1 158, 63 % of the money, lower on 21 and higher on 8. **(5) The money bar is inside the noise of its own reference:** the E1 base's ex-UAI money is 98 – 134 % of itself over the four grid phases; the R2 base was run at one phase; with the six heaviest coins out it keeps 83.7 %. What IS beyond a random refusal: the money (107 % with 74 % of the fills; 1 draw of 1 000 reaches it) and the cut of UAI (0 draws of 1 000). **The R2 gate is shown as a money selector that also removed UAI; a tail reducer outside UAI it is not shown to be.** No cell of this month can add a second UAI: R7 is the cheapest step that can decide the tail claim (§7).

Owner words (brief): «как все доделается и пересчитается, заново выведи спеку и отдай супер критику на разъёб и дальше продолжишь» · «передавай все это супер критику и проси чтобы разъебал и доебался до каждого пункта» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»

Label of everything below: a count on seen data, ONE month (entries 14.10 – 13.11.2026 UTC), nothing registered; my reasoning, a direction, not a closure. Times are UTC. % = of the coin's one capital (the E1 base's) unless a line names another denominator; $ only as a cost.

## 0. What was read and counted

- Read: spec v3 whole (280 lines); my round-1 record §4, §10; R2 `cells-summary-final.csv`, `flag-vs-run.md`, `tallies.txt`, `best-cell-per-coin.csv`; R3 `per-coin-all-cells.csv.gz`; R5 `cells-summary.csv`, `fills-key-cells.csv.gz`; R6 `cells-summary.md`; R0 `per-coin-one-capital.csv.gz` (the four P1a phases); E1 `base-per-coin.csv`; R4 `features.csv.gz` (the base's 1 998 fills with MAE). The metric: `tools/p42/tk1125/wick_e1_metrics.py:7,51` (max drawdown = «the largest fall of the running realised $»).
- Recounted (five scripts, `tools/p42/tk1125/critic_spec_v3/`, 1 – 40 s each on the PC, stored csv only): the paired drawdown per coin and against the coin's phase range; drawdown on the run's own capital; halves and four 8-day blocks; the episode tail; a floating-loss bound; a random-refusal null (1 000 draws, seed 7, by fill and by episode); the neighbours of the best cell; the R0 gate cell against the R2 base; the book.
- Reproduction check: the base's fills give 53.6 / 22.6 / 16.9 / 15.4 % (UAI, Q, LYN, PTB) and 2 836 $; R5's `ctrl-live` rows give 17.6 / 16.0 / 11.0 / 9.7 % (PTB, IRYS, ZEREBRO, UAI) and 3 038 $ ex-UAI (107.1 %; 1 474 rows = the 1 472 fills + 2 entered outside the month, 13 $).
- Not recounted, read from the spec only: R1, R4, R0b, the floor marginals. No engine run; nothing on srv. The task card was not edited.
- R6 is on master now (landed at the same 4b5126b24): the spec's «may change» caveat is closed, its numbers stand.

## 1. Findings that change the reading

### 1.1 The tail cut is UAI's week; outside it the tail is a random refusal's

Episodes (a fill opens one when no earlier fill of the coin is open; net of the episode in % of the coin's capital):

| | E1 base | R2 base |
|---|---|---|
| episodes | 971 | 882 |
| worse than −5 % | 9 | 6 |
| worse than −2 % (without UAI) | 33 (29) | 30 (29) |
| worse than −1 % | 52 | 57 |
| coins with an episode worse than −2 % | 14 | 16 |
| sum of the ten worst, pp (without UAI) | −117.0 (−76.9) | −73.2 (−69.6) |
| the four worst | UAI 08.11 −31.4 (10 fills); Q 27.10 −16.8; UAI 05.11 −12.0; LIGHT 25.10 −12.0 | IRYS 24.10 −16.0 (3 fills); PTB 22.10 −13.4; TAG 25.10 −8.6; UAI 05.11 −7.1 |

Random refusal of 26.2 % of the base's fills (the R2 base has 1 472 of 1 998), 1 000 draws; «by episode» drops whole episodes:

| statistic | R2 base | null by fill p5 / p50 / p95 | draws at least as good | null by episode p5 / p50 / p95 | draws at least as good |
|---|---|---|---|---|---|
| largest drawdown, % | 17.6 | 31.7 / 40.1 / 47.1 | 0.0 % | 17.6 / 46.7 / 55.8 | 5.0 % |
| largest drawdown without UAI, % | 17.6 | 12.9 / 17.5 / 23.3 | 51.3 % | 14.1 / 19.3 / 27.8 | 34.8 % |
| sum of the five largest drawdowns, pp | 63.8 | 79.2 / 92.2 / 102.5 | 0.0 % | 65.8 / 102.1 / 119.8 | 3.5 % |
| episodes worse than −2 %, without UAI | 29 | 16 / 20 / 24 | 100 % (0 draws as bad) | 17 / 21 / 25 | 100 % (1 draw as bad) |
| sum of the ten worst episodes without UAI, pp | −69.6 | −67.3 / −60.4 / −51.4 | 98.4 % | −76.9 / −67.0 / −50.9 | 63.7 % |
| ex-UAI money, % of the base | 107 | 57 / 74 / 90 | 0.1 % | 44 / 74 / 108 | 5.6 % |
| big coins (17) with a lower drawdown | 12 | 11 / 14 / 16 | 93.2 % | 7 / 10 / 13 | 16.5 % |

Read: with UAI in, the tail is far beyond a random refusal by fill (0 of 1 000) and at the 5 % edge by episode (dropping the 08.11 episode alone happens in 26 % of the draws). With UAI out, every tail statistic sits inside the null, and the R2 base has MORE bad episodes than a random refusal leaves (29 against 20). The money is the one property beyond the null on both sides.

For the cut being real (pushed the other way): 41 of the 48 grid flag cells with the share ≥ 0.33 hold UAI's month above −15 %, 0 of 16 ungated cells and 1 of 16 depth ≤ 15 V cells do: it is the gate family's property, not one cell's luck. Against: the family was chosen after UAI was seen (the spec's own «fitted on one event (UAI)» for G3; G4 comes from the E1 flags of the same month). One coin, six days: n = 1.

**Most of the cut is the ladder, not the gate.** The same W60 / floor 2 % ladder with NO gate (engine pass, `grid W60 f2 none`): 1 711 fills, largest drawdown 24.4 % (UAI), UAI's month −19.4 %, money 107.8 %, six-heaviest-out money 64.2 %. So 53.6 → 24.4 % is W and the floor; the gate adds 24.4 → 17.6 % and UAI −19.4 → −3.0 %.

**The R2 ladder makes its own tail.** Four of its six largest drawdowns are coins that had none in the base or under R0's gate: IRYS 4.5 → 16.0 %, ZEREBRO 0.0 → 11.0 %, TAG 0.9 → 8.6 %, AGT 2.4 → 9.5 % (AGT is the best coin, +29.7 %). The spec's «the tail moves to the next coin» is too kind: the base did not have these episodes. «The four bad episodes cut» is true and is a selection on the reference: the four were named from the base's worst after the look; the R2 base's own four worst include two new ones and PTB 22.10 made worse (−8.1 → −13.4 %).

### 1.2 «Different»: my rule is blunt for a tail, and its replacement must be read against a null

- The rule counts coins by NET % outside the band among 17 coins and needs a gap of 3. A tail on one coin moves it by 1 at most; it cannot see the object of «идиотизма сократил». For net it stays (R0 – R6 as reported).
- A tail version built the same way (the coin's drawdown against its own range over the four P1a phases): the R2 base is **below on 12, inside on 1, above on 4** of the 17 big coins (AGT, AIN, PARTI, PTB above), 11 / 4 without UAI: «different, lower» by a 3-coin gap. Over all coins: 23 below / 14 inside / 19 above; raw paired 23 lower / 23 higher / 2 equal (R5's own column: 15 / 14).
- That count is biased: any refusal of fills lowers a realised drawdown. The null of §1.1: 14 of 17 by fill, 10 by episode; the base's 12 is inside both. By half: first half 5 lower / 6 higher of the 17, second half 11 / 3.
- So «not different» is too blunt as a sentence and «3× lower» is too strong. What the counts carry: **different on UAI's week and on money; not shown different on the tail anywhere else.**
- A tail rule that can be fixed before R7 (§6 P0): per cell, against the ungated reference of the same month AND against the episode-level random refusal at the cell's own fill share — (i) episodes worse than −2 % of the coin's capital, with and without the worst coin; (ii) the sum of the ten worst episodes, the same two ways; (iii) the book's drawdown in % of the book's one capital. «Lower» = below the null's p5 on (i) or (ii) WITHOUT the worst coin. The cost column: money against the same null's p95, not a pooled bar.

### 1.3 Is the drawdown of one coin a fair tail measure? Four denominators, four answers

| measure of the R2 base | value | the coin | the E1 base |
|---|---|---|---|
| realised, on the E1 capital (the spec) | 17.6 % | PTB | 53.6 % (UAI) |
| realised, on the run's own capital | 24.2 % | UAI (own capital 2 000 $, E1's 5 000 $) | 53.6 % |
| floating bound: single worst fill … same-side stack at one print | 19.3 … 22.0 % / 10.1 … 23.3 % | PTB / AGT | 54.3 … 57.6 % (UAI) |
| the book, realised, % of the book's own capital | 11.1 % | most positions open at once 10 = 5 000 $ | 33.0 % (15 = 7 500 $) |

- The own capital is below the E1 capital on 29 of 51 coins, above on 5: the fixed capital is right for comparing cells (round 1) and understates the run's own drawdown where the gate removed the stack.
- The metric is realised only, the strategy has no stop and no time-out; the spec's own table has worst adverse excursions of −34.0 % (IRYS), −30.4 % (UAI), −29.3 % (AGT), −26.1 % (Q) of the entry price. The lower bound 19.3 % (PTB) is solid; the upper assumes the same-side fills of an episode are worst at one print. Coins with the upper bound above 20 %: 5 → 3.
- One coin's maximum over 51 coins, 23 of them under 10 trades, changes its owner with every cell (PTB in 60 of 88 R5 cells, then IRYS, ZEREBRO, AGT; along W at the best floor and gate: IRYS, PTB, IRYS, PTB). It is a maximum of noisy numbers: PTB's own range over the base's four phases is 13.3 – 15.8 %, LYN's 3.8 – 16.9 %, BULLA's 3.9 – 11.7 %; the base's ex-UAI maximum 20.6 – 25.6 %. Not fair as the ranking number; the episode counts and the book are steadier.
- **The book is missing from the spec.** The sum of the coin capitals is 119 500 $ and the book never holds more than 15 positions (7 500 $). Book, realised: E1 +276 $ / drawdown 2 474 $; R2 +2 828 $ / 556 $; worst day −1 252 → −434 $; days below zero 10 of 31 → 7 of 32. In % of the book's own capital: E1 +3.7 % / 33.0 %; R2 +56.6 % / 11.1 % (on E1's 7 500 $: +37.7 % / 7.4 %). Without UAI: E1 +37.8 % / 10.6 %, R2 +60.8 % / 8.1 %; by half the ex-UAI book drawdown is 791 → 406 $ in the first and 264 → 315 $ in the second. Which percent the owner means — the coin's or the book's — is his (§5).

### 1.4 The base is two things in two halves

| entries (UTC) | fills E1 / R2 | largest drawdown E1 / R2 | drawdown lower / higher, all coins | of the 17 big | ex-UAI money R2, % of E1 |
|---|---|---|---|---|---|
| 14.10 – 29.10 12:00 | 840 / 850 | 22.6 (Q) / 17.6 (PTB) | 11 / 17 | 5 / 6 | 160 |
| 29.10 12:00 – 13.11 | 1 158 / 622 | 53.6 (UAI) / 9.7 (UAI) | 21 / 8 | 11 / 3 | 63 |
| days 1 – 8 | 342 / 385 | 12.2 (SIREN) / 11.0 (ZEREBRO) | 9 / 8 | 6 / 1 | 143 |
| days 9 – 16 | 540 / 511 | 16.8 (Q) / 17.3 (PTB) | 8 / 11 | 3 / 7 | 136 |
| days 17 – 24 | 687 / 338 | 22.2 (UAI) / 8.3 (UAI) | 14 / 6 | 10 / 2 | 19 |
| days 25 – 31 | 429 / 238 | 31.4 (UAI) / 4.3 (AGT) | 15 / 5 | 9 / 2 | 149 |

In the first half the «gate» refuses nothing net (more fills than the base) and earns more at the same tail; in the second it removes half the fills, UAI, and 37 % of the money (81 % in days 17 – 24). «107 %» is +766 $ and −578 $. Which half the next month looks like is not known.

### 1.5 The 90 % bar and the 107 % are inside the reference's own noise

- The E1 base over the four grid phases (R0's one-capital file): ex-UAI money 2 836 / 3 809 / 2 771 / 3 606 $ = **100 / 134 / 98 / 127 %** of itself; largest drawdown 53.6 / 55.3 / 56.6 / 42.5 % (UAI); without UAI 22.6 / 20.6 / 25.6 / 24.3 % (Q); coins above 10 %: 6 / 5 / 7 / 5.
- The R2 base was run at ONE phase. Its 107 % and R0's gate cell's 90.9 % are both inside 98 – 134 %; «misses the bar by 0.9 pp» (R5 stop 2 % + take 2 %, 89.1 %) is precision the bar does not have.
- With the six heaviest coins out the R2 base keeps 83.7 % (R5's control on 48 coins: 80.1 %): by round 1's own clause the money does not «hold with the six heaviest removed». AGT alone is 32 % of the pooled net, AGT + BULLA + AIN 62 %.
- Flags do not predict runs: 5 of the 6 flag cells that were run miss their run by 8.4 – 22.2 pp of the largest drawdown; the best cell is the only one that agrees. A ranking of 288 flags is a ranking of something else.

### 1.6 The look-elsewhere count

- The arithmetic holds: 700 + 1 + 29 + 608 + 22 + 419 + 148 + 5 = 1 932. As a measure of luck it is weak both ways: the cells are heavily dependent (one ladder, one month), and the forks that are NOT cells are not in it — the tail statistic (one coin's maximum), the four episodes and nine coins named after the look, two sets of big coins, two money denominators (107 / 105.1 %), the 90 % bar, the reading of «идиотизм».
- The path that bears on the headline is short: 288 flags → 6 runs → 1 named, with flags that mispredict runs. The 14 one-axis flag neighbours of the best cell (8 gates, 3 windows, 3 floors) are 19.0 – 24.9 % (the cell is 1.4 – 7.3 pp under each); among the 119 grid flags with ≥ 90 % of the money the minimum is 16.9 %, p10 20.4 %, median 27.4 %; 20 are under the base's phase floor without UAI (20.6 %). A corner and an edge of the distribution, as the spec says.
- This record adds about 60 looks on the same month (six time splits × two bases, 14 null statistics, two tail rules, 17 neighbour rows, eight book splits).

## 2. Verdict per row

| row / claim of the spec | verdict | the number that decides |
|---|---|---|
| Best base R2: 17.6 % against 53.6 % at 107 % | **weak** | reproduces; without UAI 22.6 → 17.6 % = the null's median 17.5 %; bad episodes without UAI 29 → 29; first half lower on 11 / higher on 17 coins; 83.7 % with the six heaviest out; one phase |
| «Not different» by the rule (4 / 3) | **holds for net, wrong instrument for the tail** | a one-coin tail moves the count by ≤ 1; drawdown against the phase range 12 below / 4 above, and a random refusal gives 14 of 17 lower |
| The four bad episodes cut | **weak** | named from the reference after the look; the R2 base's own four worst: IRYS 24.10 −16.0 % (new), PTB 22.10 −13.4 % (was −8.1), TAG 25.10 −8.6 % (new), UAI 05.11 −7.1 % |
| R5 stack exits add 16.3 % at 98.4 % | **weak** | 1.3 pp; the 16.3 % is IRYS unchanged (16.0 in the control), the move is PTB 17.6 → 13.0 %, whose phase range in the base is 2.5 pp; lower on 6 coins / higher on 1; 77.0 % with the six out. «Per stack is not shown to be the lever» **holds** (5 per-fill references also pass under 17.6 %, to 13.8 %) |
| R5: stop 2 % + take 2 % misses the bar by 0.9 pp | **wrong precision** | the bar's reference spans 98 – 134 %; the cell stands on its own numbers: 9.0 %, lower on 13 / higher on 14 coins, 62.5 % with the six out. The owner's «что стопа нет это прикол конечно» stays open, not answered «no» |
| R3 never run on the R2 base; R0's gate cell 13.7 % at 90.9 % | **holds** | and that cell is no worse on the tail: five largest drawdowns 51.3 pp against 63.8; R2 lower on 20 coins / higher on 26 (big: 8 / 9); net higher on 11 / lower on 6 of the big. Neither is the base of record |
| More than 1 930 cells looked at | **holds as arithmetic, weak as a luck measure** | 1 932; the deciding path is 288 flags → 6 runs → 1; no null in the spec (§1.1 supplies one) |
| R6 is not different (5 / 4) | **wrong for the target** | on the base's own 56 coins the asked cell keeps 62 % of the money and the largest drawdown is 65.9 % on AGT (2.4 % in the base, the best coin); armed / unarmed AGT +37.1 / −47.2 %. By the tail it is worse; the wick arm A3 is protective; run on the ungated base, A3 and A5 removed together |
| The tail cut outside UAI is inside a random refusal's range | **holds**, sharper | at the matched 26.2 %: 51 % of draws by fill, 35 % by episode |
| Corner, not peak (W 60, share 0.33) | **holds** | neighbours 19.0 – 24.9 %; W alone (no gate) already gives 24.4 % |
| R0 one capital | **holds** | the phase table reproduces (53.6 % UAI, 2 836 $); the book row is missing |
| R0b fill model | **weak** | never measured on a gated base; on the older layer 115 of 330 fills at 2 – 5 % depth (35 %) had a printed size under 500 $ — the depth band the 2 % floor moves the base into |
| R1 event clock: worse, set aside | **holds** (read, not recounted) | 20 of 22 cells worse; 8 532 fills against 1 998 |
| R2 promised half the fills and messages gone | **holds as reported: not delivered** | 74 % of the fills, rung-seconds 4.03 M against 3.78 M; the first half has MORE fills than the base (850 / 840) |
| R3 re-entry (a) adds money, never tail | **holds** | +35 / +41 pp; three coins carry 51 – 62 % of it; the owner asked for less nonsense, not more money |
| R4 reactions add nothing beyond the two gates | **weak both ways** (read, not recounted) | 0 of 414 filters; 12 coins, 985 episodes, features at the fill instant: under-powered rather than answered; the gate G4 is a reaction on the approach, not on the return |
| R7 | **not run** | the only row that can add tail events (§7) |
| Components never titrated (A2, B4, C1, D1, H1, H2, H4) | **H4 first** | the fill model gates every number; the others move no claim of this spec |

## 3. What one month bears

- **Bears:** the description (which coins, which episodes); «the share ≥ 0.33 family holds UAI» (41 of 48 cells); «the gate keeps money beyond a random refusal» (0.1 % by fill, 5.6 % by episode).
- **Does not bear:** a ranking of cells whose gap is under the reference's own phase range (5.0 pp of the ex-UAI largest drawdown, 36 pp of the money): R2 against R0's gate cell, R5's 16.3 against 17.6 %, W 60 against 30, the corner extension; any tail claim outside UAI (9 → 6 episodes worse than −5 %, on 5 – 6 coins); the stability of the money (160 % / 63 % by half, 19 % in one 8-day block); a per-coin fit (23 of 51 coins under 10 trades).
- The tail sample is one coin-week. More cells on this month add looks, not events.

## 4. What R1 – R6 did not check

1. **The fill model on the R2 base** (printed size at the level, queue, partial fills). A maker ladder is filled fully when the price goes through and partly when it touches and returns: the losers are full size. Not measured on any gated base; the message limit is not met either (1 373 a minute against 1 200 in A9; rung-seconds not lower).
2. **The grid phase of the R2 base** (three more passes) — the base stays on the 1-s grid whose band R1 failed to remove, and its headline is one draw.
3. **A null** for any tail number (§1.1 is the first).
4. **Mark-to-market drawdown** in the engine (the metric is realised; no stop).
5. **The book** (one capital for the whole list, positions open at once, the worst day).
6. **Why the R2 ladder has its own tail** (IRYS 24.10, ZEREBRO 16.10, TAG 25.10, AGT): what W60 / 2 % placed there that W10 / p15 did not; and the crossing p15 × W60 × share gate, which could join R0's tail (13.7 %, five largest 51.3 pp) with R2's money.
7. **The owner's per-coin adaptation** (§5 item 2): every parameter of R1 – R6 is one number for all coins.
8. R3, the arm A3 alone and the selector on a gated base; latency 2 ms on the R2 base; W above 60 s and the share above 0.33 as runs.
9. The owner's virtual limit orders placed only on the return — never built as an entry.

## 5. The owner's points still open

1. **What «идиотизм» is, in which percent, and how much he accepts:** one coin's drawdown (17.6 … 24.2 %), the worst episode (−16.0 %), or the book (11.1 %)? The reading «the tail is the object» is ours.
2. **«это не должно быть переносимым это должно быть именно подгонкой … важно адаптироваться к ним в моменте на монете»** — R2 replaced the one per-coin element (the coin's own p15 floor) by a global 2 % and searched one global cell for 51 coins. The spec does not list this as open.
3. **R7, a second month** (§7) — «причем тут 9 месяцев если я говорил вообще про один?» fixed one.
4. **«виртуальными лимитками ТОЛЬКО на возврат»** and «поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными» — not built, no coin classes.
5. **The stop:** «что стопа нет это прикол конечно» — R5's stop cells cut to 9.0 – 11.5 % at 87 – 89 % of a bar that is ±18 % wide: open.
6. **Re-entry** (a) or (b): «повторный вход - не знаю»; (b) not run.
7. **The coin list:** «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» — the 3-h window and the wick arm are ours; without the arm AGT's drawdown is 65.9 %.
8. **«задержку я сказал титровать до 2 мс»** — not on the R2 base. «лимиток может быть сколько угодно много» against the message limit — not on the R2 base.
9. The definitions read by us (the leg start, «трейл тейк», «по прибыль», «по натру», the cascade); «обратную стратегию» waits for this one.

## 6. Ranked round-2 plan (ceiling × chance; cost)

Engine cost base: 205 s for one exit-grid run on srv (measured, round 1); 316 s for one selector cell (measured, R6). Ceilings are counts of this record on seen data: the size of what could be there, not a forecast.

| # | step | ceiling | chance | cost |
|---|---|---|---|---|
| P0 | Spec rows, no engine: the tail rule of §1.2 with its null; the book in %; the own-capital and floating columns; the halves | replaces a headline that one coin decides; no money | certain | minutes (the five scripts exist) |
| P1 | The R2 base and R0's gate cell at the three other grid phases | says whether 17.6 / 13.7 % and 107 / 90.9 % are apart at all: the reference moves 5.0 pp and 36 pp by phase | high that they are not apart | 6 passes, about 21 min of engine |
| P2 | Fill model on the R2 base's 1 472 fills: printed size at / through the level, a partial-fill variant | a gate on every number; 35 % of the 2 – 5 % depth fills were under 500 $ printed on the older layer | medium-high that the money moves by over 10 %; direction on the tail unknown | one tick-store pass of the fills, minutes |
| P3 | Mark-to-market drawdown in the engine (1-s marks) for the base and the two gate cells | the largest drawdown reads 19.3 – 23.3 %, the tail coin may become AGT | certain that it is ≥ 19.3 % | a kernel column + 3 passes |
| **R7** | **A second month, frozen before the run:** the ungated reference, the R2 base, R0's gate cell; four phases; the rule of §1.2; registered in the Chronicle first | the only source of new tail events; decides «tail reducer» against «money selector + UAI» | about even, my guess: the money selection is the better supported half | the month's wick catalogue and windows + 12 passes; не посчитано (no measured base for building a month) |
| P4 | The crossing p15 × W 10 / 60 × share gate 5 / 30, 10 / 60 + an autopsy of the four new episodes | R0's tail (13.7 %, 51.3 pp) with R2's money (107 %) | medium | minutes for the autopsy, 4 – 6 passes |
| P5 | The stop cells of R5 on the phase fills of P1, read against the null | the stop question (9.0 % at 89 %) gets an answer | medium | walker on stored fills, minutes after P1 |
| P6 | Per-coin adaptation, walk-forward inside the coin (the first N episodes set the floor and W for the next) | the owner's own design; unknown | low on one month (23 coins under 10 trades), better after R7 | new code; after R7 |
| P7 | R3 and the arm A3 alone on the frozen base | money +35 pp at an unchanged tail | medium for money, low for the tail | 8 passes |
| P8 | W 90 / 120, share 0.5 as runs | 2 – 5 pp of a number whose noise is 5 pp | low before P1 | 4 – 6 passes |
| P9 | Selector on a gated base; virtual limit orders on the return as an entry | unknown; R6 and R4 lean against | low | 316 s a cell; new kernel logic |

P0 – P3 are cheap and sharpen what R7 freezes; none of them can replace it.

## 7. Is R7 now the cheapest decisive step? One question for the owner

Yes for the claim that matters to «идиотизма сократил»: the tail evidence is one coin-week, and no further cell on the seen month adds a second one. P1 – P3 cost less and decide only which cell is frozen and how it is read.

**The question:** «One more month, fixed in advance — the ungated base and two frozen gate cells, read by a tail rule written before the run — yes or no?» (If yes, the month is his to name; an adjacent one already in the tick store costs least — its presence there was not checked.)

## 8. The spec's twelve questions, short

1. Base of record: neither until P1; both go frozen into R7. 2. Yes, replaced for the tail (§1.2); kept for net. 3. The E1 base's 17; in R7 the big coins of that month's ungated reference. 4. A pooled share is not admissible as a pass bar at ±18 %; money is read against the null's p95, the book in % beside it. 5. Yes — money selection is the shown mechanism; the null is the episode-level random refusal at the cell's fill share. 6. After P1, not before. 7. No more flag rankings (5 of 6 miss their run); a flag becomes a run only if P2 makes fills the constraint. 8. A coin-level pause is a fit on PTB (21 episodes); one coin's maximum is not stable — §1.3. 9. Set aside; the disclosed off-grid cell does not count against it. 10. Under-powered, not answered. 11. Not before R7; the arm alone first, if at all. 12. None on this month; R7.

## 9. Attacked in my own reading, and not checked

- The null treats the R2 base as a refusal of the base's fills; it is another ladder (the first half has more fills). It answers «what does a random refusal of this size do», not «is R2 luck».
- The floating upper bound assumes same-side fills of an episode are worst at one print; only the lower bound is solid.
- The book capital is the most positions open at once × 500 $ on realised fills, no margin model.
- The halves and the 8-day blocks were fixed before the split was run; all six are shown.
- The phase range is the E1 base's, four draws, applied to another ladder; the R2 base's own is unknown (P1).
- My tail counts were not redone with the six heaviest coins out. R1, R4, R0b were read, not recounted.

## 10. Record lines

- **False positive:** «17.6 % against 53.6 %» as a property of the gate: three episodes of one coin; the ladder alone gives 24.4 %; without UAI the cut is a random refusal's median; the R2 base's four own worst episodes include two the base did not have.
- **False negative:** R0's gate cell (13.7 %, five largest drawdowns 51.3 pp against 63.8) ranked under R2 by a money bar that is 36 pp wide; the stop cells (9.0 – 11.5 %) dropped for 0.9 – 2.7 pp of that bar; the wick arm A3, filed under «ours» while it holds AGT at 2.4 % against 65.9 %; the money selection of the gate (1 draw of 1 000), which the spec reports as a cost column.
- **Scope vs owner words:** the second tear-down he asked for and no more — a verdict with its number on every row, both ways on the «different» rule, a ranked plan, one question. No engine run, no card edit, no page. One addition beyond the brief: the five recount scripts (`tools/p42/tk1125/critic_spec_v3/`), so the numbers can be re-made. «все нужно в ПРОЦЕНТАХ!»: every result here is %, with the denominator named; «не денег добавил а идиотизма сократил»: the finding is that the measured gain is money and one coin.
- **Speed first:** n/a for an engine — nothing ran; five scripts on stored csv, 1 – 40 s each on the PC; base 205 s for one exit-grid run on srv (measured) was not spent.
- **One remark ≠ rule:** «идиотизма сократил» was turned into «the largest realised drawdown of one coin on the E1 capital, at ≥ 90 % of a pooled money share»; the statistic, the capital and the bar are ours (§1.3, §5 item 1).

PASS / REVISE: **REVISE** — `kb/task/TK-1125/spec-v3.md` first paragraph → the cut is UAI's week, the ladder gives 24.4 % without the gate, the tail outside UAI is inside a random refusal, the money is beyond it · §0 rule → the net rule kept for net, the tail rule of §1.2 with its null beside it · §2.1 → columns: own capital, floating bound, the book in %, halves; the four phases of the base (98 – 134 % of the money) beside the 90 % bar; «misses by 0.9 pp» removed · §2.1 / §4 R2 → «the four episodes cut» with the R2 base's own four worst · §2.2 A1 / A3 → R6 by the tail (65.9 % AGT, 62 % of the money), the arm protective · §5 → the owner's per-coin adaptation and the percent question added · §6 → the null of §1.1, the path 288 → 6 → 1 · §7 item 1 → no base of record before the phases.
