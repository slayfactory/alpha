# TK-1125 N1 — the senseless things of the wick ladder, named, counted per coin, and four mechanical guards (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date as every K8 table, a description, nothing registered, no critic record). Every number is one coin; the «sum over coins» cells of `counts-month.md` count episodes, never $.**
**The owner's IRYS 23.10 23:10 case is not an h6c case.** In h6c (own floor) IRYS 23:00–23:30 GMT+4 holds 5 fills, +148 $, worst −41 $, no stack, no same-second churn; the picture «5 shorts 0.1615 … 0.1964 −247 $ + longs in and out within 4 ms» is the **no-floor layer h6n** (`h6c-own-floor/h6n-fills.csv.gz`, setting 14: 305 fills, −958 $ in the window; IRYS −5 393 $ over the month) and, in part, the K2 floor-0.5σ layer (5 shorts 0.1735 … 0.1964, −204 $). With the guards the h6n window goes 305 fills −958 $ → 10 fills +114 $ (all four), 28 fills −378 $ (the target guard alone).
**Guards on h6c (26 coins with a fill): the class episodes a / c / d / e / b fall from 34 / 3 / 35 / 42 / 0 to 1 / 3 / 0 / 29 / 10 with all four (114 → 43); UAI 08.11 05:20 −1 569 $ → −108 $ (10 fills → 2, worst −168 → −54 $); the price is paid on other coins: AIN +980 → +381, IRYS +45 → −372, BULLA +201 → +75, AGT +119 → −28, Q +110 → −36 $; net higher on 5 coins, lower on 11, equal on 10.** The stack stop alone does not cut idiocy: it turns collapses into fast stop-outs (b 0 → 32). The cap, the one-price rule and the target rule each cut their own class and nothing else.
**Turbo-critic correction (18.12, `docs/research/reviews/tk1125-turbo-critic-2026-12-18-n1.md`, verdict FIX; the numbers above reproduce, the reading did not hold in four places).** (1) 30 of the 43 remaining episodes are made or altered by the stop itself: of the 29 class e fills 12 are worse than the hold (7 did not exist as deep losers before, 5 got deeper), and the 10 class b churn fills are all stop exits that did not exist in h6c. (2) The owner's own IRYS 23.10 23:10 trade goes **−41 → −155 $** on the published layer `wk-n1`. (3) Per coin the price is larger than the headline: ARIA +141 → −47, TRUTH +59 → −57, Q +110 → −36 $ with all four guards; the cap alone is steadier (AIN +643, BULLA +113, AGT +17, IRYS +32 against +381, +75, −28, −372 under all four). (4) The same-price fills («задвоены») are a decision of the entry (§2, class d), profitable on 7 of 8 coins, not a bug of the ladder.

Owner words: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «причем тут 9 месяцев если я говорил вообще про один?» · «почему некоторые сделки задвоены некоторые затроены?»
Thesis (brief): the wick strategy does visibly senseless things; each class can be named, counted per coin, and cut by a mechanical guard, and the cut matters more than $.

## 1. What how = 0 / 1 / 2 mean, and why an entry and an exit sit in the same millisecond

`how` is the exit kind of the kernel (`wick_k8_kernel.exit_k8`): **0** a maker limit resting at the live Kalman centre (re-pegged every second), filled when a print goes through it; **1** a taker at arrival — when the exit order reaches the book (fill + 4 ms) the price is already beyond the target, so the exit is a market order at the first print at or after the arrival, fees 1.4 + 3.5 bps; **2** the time-out taker; 3 end of tape; 7 maker take; 8 stop taker; 9 (new here) the stack leaves with a stopped position.
**An exit is never in the same millisecond as the entry — it is 4 ms later (the order latency), 4–10 ms in the table, which reads as one second or one ms on the page.** Why an in-out at a loss happens at all: in h6n a long rung is filled at its level 0.21079 while the live centre is 0.19854 — **below** the entry (no floor: nothing requires the target to be on the profit side), so the first exit order meets a target already through → how 1 at a loss. And the rung is re-armed **at the next print** after any h6c-style exit (`jn = kx + 1`, as in the stored h6c fills; K8 changed this to the next decision second only for a take / stop), the price is still beyond the level, the rung fills again at the same level, and the cycle repeats: IRYS 23.10 23:13:31 → 20 fills in 200 ms, 4–7 ms apart (h6n); over the month h6n has 490 same-rung re-fill groups of 5 979 fills (up to 139 times a group), v2 65 groups / 147 fills, h6c 0.
The own floor (h6c) removes all of it: the rung exists only while the centre is at least the coin's floor beyond the level, so the target is on the profit side and a how-1 exit is a genuine jump through the target.

## 2. The classes (definitions: `wick_n1_classes.py`; one round number each)

A **stack** = same-coin, same-side positions whose open intervals overlap (connected). **a** ladder against a running leg: a stack of ≥ 3 positions at ≥ 3 prices whose total net < 0. **b** in-out churn at a loss: held < 1 s and net < 0 (episode = same coin, side, rung, second; b0 = held ≤ 10 ms). **c** stack under a collapse with no exit: a stack of ≥ 2 containing a fill that lost ≥ 10 % of its notional (−1 000 bps). **d** rungs collapsed onto one price: ≥ 2 different rungs of a coin and side at the same price in the same second (the owner's «задвоены, затроены»; episode = group, `extra` = fills beyond the first). **Mechanism of d (turbo-critic):** h6c is a per-coin mix of two entry kinds, a maker limit at the rung's level and touch-then-turn (the rung is touched, the entry is a taker order at the first print after the price turns back, `next_entry_b`, `wick_h9_kernel.py:101–123`); every rung the wick touched enters on the SAME turn print, at one price, in one millisecond (AIN 31.10 04:16:38: five rungs with levels 0.19214 … 0.19624, all filled at 0.19594, +119 $). It is one decision of N × 500 $, N = the number of rungs the wick reached; the 35 same-price groups of h6c are all of this kind. Their extra fills are PROFITABLE on 7 of 8 coins (AIN 22 extra fills +171 $, BULLA 7 +27, EPIC 12 +21, PTB 3 +11, UAI 4 +21, ICNT 1 +8; LIGHT 3 −46). The owner's rule from 18.12 for N2: «одна заявка на цену - это про дубли чтоли? ну да одна заявка на цену это бессмысленно по 2 или 3 на одну цену» — the one-price rule stays on. **e** a deep loser: one fill that lost ≥ 5 % of its notional (−500 bps). **f** one print fills ≥ 2 rungs (information: why a cap counted at the decision cannot touch the first wave). Class episodes overlap (UAI 08.11 is a, c, e and f at once).

Counts by layer, month, coin rows summed as COUNTS (per coin and $: `classes-catalogue-month.md`, `classes-month-by-layer-coin.csv`):

| layer | coins | fills | a | b | c | d groups (extra fills) | e fills | f |
|---|---|---|---|---|---|---|---|---|
| h6c (K8 180) | 26 | 697 | 34 | 0 | 3 | 35 (54) | 42 | 70 |
| K8 take 1 V + stop (184) | 26 | 876 | 36 | 17 | 4 | 37 (60) | 30 | 85 |
| K8 switch-20 (187) | 26 | 727 | 33 | 2 | 2 | 35 (54) | 40 | 72 |
| K2 floor 0.5 σ (f0.5) | 32 | 1 837 | 71 | 0 | 8 | 85 (135) | 71 | 211 |
| v2 base (600-s exit) | 33 | 1 332 | 42 | 1 | 15 | 34 (48) | 88 | 75 |
| h6n (no floor, setting 14) | 37 | 13 676 | 607 | 625 | 15 | 335 (567) | 112 | 1 805 |

The worst 30 h6c trades of the month are: 10 fills of the UAI 08.11 stack (−110 … −168 $ each, class a, c, e, f), 2 of Q 18.10 14:37 (−95, −90), 4 + of PTB 22.10 12:29–12:35 (−67 … −33), and 14 lone losers of −5 … −8 % held 3–10 min against the move to the centre (class e: IRYS 23.10 −41, 24.10 −39, AIN −37 / −34 / −30, AGT −35 / −34 / −31, ICNT −30, UAI −32). Per-coin h6c rows (episodes / fills / $): UAI a 2 / 14 / −1 599, c 1 / 10 / −1 569, e 12 / −1 629; PTB a 1 / 5 / −203, c 1 / 5 / −203, e 6 / −299; Q a 5 / 24 / −527, c 1 / 5 / −258, e 8 / −354; AIN a 7 / 39 / −147, d 14 / 22 extra / **+274** (the doubled fills of AIN are profitable); AGT a 4 / 13 / −184, e 5 / −154; IRYS a 2 / 7 / −121, e 5 / −164; EPIC d 7 groups, f 7.

## 3. The guards (a bit mask in `wick_n1_kernel.machines_n1`; off = `machines8` fill by fill, tests; each acts at the fill decision, a refused rung is re-armed at the next decision second)

- **Ga CAP (class a):** a rung fills only if fewer than **2** same-side positions of the coin are open at the fill instant, the fills of the same millisecond counted in rung order (only the two nearest rungs rest on the book; a sweep fills two, not ten). 2 is the one round number, written before the run; caps 1 and 3 are shown as neighbours, not chosen.
- **Gb TARGET (class b):** a fill whose own target is not beyond the entry (side × (centre − entry) ≤ 0) is refused, and every rung is re-armed on the next decision second after any exit, never at the next print.
- **Gc STACK STOP (class c):** the K4 stop (2 × the entry-to-centre distance, K8's number) of ONE position is the stop of the coin's whole same-side stack: every same-side position still open at the stop's exit print leaves at it (taker, how 9) and the side is off for the rest of the window (≤ 2 h; no number). On h6c this includes the stop itself (rule 3); on K8 it is added to take 1 V + stop (rule 4).
- **Gd ONE PER PRICE (class d):** a rung whose fill price equals the entry price of an open same-side position of the coin is not filled (collapsed rungs = one order at that price).
- **Gall** = a + b + c + d. «Best guard» = the variant with the fewest episodes a + b + c + d + e (a count, written before the numbers; the stated numbers of the caps decide nothing): **h6c + Gall = 43** (h6c 114; k8b + Gall 50 against k8b 124) → layer `wk-n1`. **Turbo-critic correction:** the rule «fewest episodes» does not select Gall. Over the whole table of this README it selects **h6c + Ga cap 1 (17 episodes: e 17, a b c d 0)**, which was a printed neighbour («not chosen») and never named; Gall (43) won only among the combinations of the four guards, the candidate set that was not written down before the numbers. The published layer is therefore «all four guards, stop included», not the variant with the fewest episodes.

**Base K8 variant = take 1 V + stop (k8b, setting 184).** It is the K8 variant that cuts the UAI case (−1 469 → −210 $, K8 README) and the only fixed rule that the stack stop can act on (switch-20 leaves UAI at −1 492 $, its class counts a 33 / c 2 / d 35 / e 40 are those of h6c). h6n (no floor) is the third base because the owner's IRYS example lives there.

Totals (counts of class episodes over the coin rows of the month; coin rows with net higher / equal / lower and drawdown $ lower / equal / higher than their own base): `counts-month.md`.

| base | variant | coins | net $ higher / equal / lower | dd $ lower / equal / higher | a | b | c | d | e | f |
|---|---|---|---|---|---|---|---|---|---|---|
| h6c | h6c | 26 | – | – | 34 | 0 | 3 | 35 | 42 | 70 |
| h6c | +Ga cap 2 | 26 | 5 / 10 / 11 | 10 / 14 / 2 | 2 | 0 | 3 | 29 | 28 | 46 |
| h6c | +Gb | 26 | 0 / 26 / 0 | 0 / 26 / 0 | 34 | 0 | 3 | 35 | 42 | 70 |
| h6c | +Gc | 26 | 3 / 16 / 7 | 4 / 18 / 4 | 38 | 32 | 3 | 31 | 47 | 63 |
| h6c | +Gd | 26 | 1 / 18 / 7 | 2 / 23 / 1 | 34 | 0 | 3 | 0 | 42 | 35 |
| h6c | **+Gall** | 26 | 5 / 10 / 11 | 9 / 13 / 4 | 1 | 10 | 3 | 0 | 29 | 15 |
| h6c | +Ga cap 1 / cap 3 | 26 | 6 / 5 / 15 · 5 / 13 / 8 | 13 / 13 / 0 · 7 / 17 / 2 | 0 · 34 | 0 · 0 | 0 · 3 | 0 · 31 | 17 · 33 | 0 · 58 |
| k8b | k8b | 26 | – | – | 36 | 17 | 4 | 37 | 30 | 85 |
| k8b | +Ga | 26 | 3 / 11 / 12 | 7 / 17 / 2 | 23 | 9 | 4 | 32 | 24 | 57 |
| k8b | +Gb | 26 | 0 / 26 / 0 | 0 / 26 / 0 | 36 | 17 | 4 | 37 | 30 | 85 |
| k8b | +Gc | 26 | 2 / 17 / 7 | 3 / 17 / 6 | 34 | 30 | 3 | 32 | 26 | 72 |
| k8b | +Gd | 26 | 2 / 18 / 6 | 2 / 24 / 0 | 36 | 11 | 4 | 0 | 30 | 48 |
| k8b | +Gall | 26 | 2 / 10 / 14 | 7 / 15 / 4 | 11 | 14 | 3 | 0 | 22 | 21 |
| h6n | h6n | 37 | – | – | 607 | 625 | 15 | 335 | 112 | 1 805 |
| h6n | +Ga | 37 | 10 / 6 / 21 | 21 / 13 / 3 | 5 | 577 | 15 | 291 | 79 | 1 515 |
| h6n | +Gb | 37 | 18 / 18 / 1 | 15 / 21 / 1 | 235 | 43 | 15 | 330 | 112 | 832 |
| h6n | +Gc | 37 | 17 / 3 / 17 | 22 / 5 / 10 | 187 | 577 | 3 | 240 | 32 | 581 |
| h6n | +Gd | 37 | 7 / 22 / 8 | 11 / 26 / 0 | 606 | 621 | 15 | 0 | 111 | 1 474 |
| h6n | +Gall | 37 | 17 / 3 / 17 | 25 / 4 / 8 | 2 | 163 | 3 | 0 | 20 | 193 |

### Per coin, h6c base (net $; net % of own capital = the most positions open at once × 500 $; drawdown % own / of the base's capital; worst fill % of its 500 $; a b c d e episodes left). All 26 coins: `tables-month.md`, `risk-month.csv`.

| coin | variant | fills | net $ | net % | dd % own / base cap | worst fill % | a b c d e |
|---|---|---|---|---|---|---|---|
| UAI | h6c | 38 | −1 469 | −29.4 | 31.4 / 31.4 | −33.5 | 2 0 1 2 12 |
| UAI | +Ga | 20 | −337 | −33.7 | 34.3 / 6.9 | −33.5 | 0 0 1 1 4 |
| UAI | +Gc | 37 | −322 | −7.2 | 9.4 / 8.4 | −10.8 | 2 0 1 2 11 |
| UAI | +Gd | 34 | −1 491 | −29.8 | 31.5 / 31.5 | −33.5 | 2 0 1 0 12 |
| UAI | **+Gall** | 19 | −112 | −11.2 | 11.8 / 2.4 | −10.8 | 0 0 1 0 4 |
| IRYS | h6c | 23 | +45 | +2.2 | 8.1 / 8.1 | −8.3 | 2 0 0 0 5 |
| IRYS | +Ga | 18 | +32 | +3.2 | 14.8 / 7.4 | −8.3 | 0 0 0 0 5 |
| IRYS | +Gc | 19 | −408 | −20.4 | 23.5 / 23.5 | −31.0 | 2 0 1 0 6 |
| IRYS | **+Gall** | 14 | −372 | −37.2 | 40.7 / 20.3 | −31.0 | 0 0 1 0 5 |
| AIN | h6c | 165 | +980 | +19.6 | 1.3 / 1.3 | −7.5 | 7 0 0 14 3 |
| AIN | +Ga | 113 | +643 | +32.2 | 3.2 / 1.3 | −7.5 | 1 0 0 10 3 |
| AIN | +Gd | 144 | +822 | +20.5 | 1.6 / 1.3 | −7.5 | 7 0 0 0 3 |
| AIN | **+Gall** | 94 | +381 | +19.1 | 5.0 / 2.0 | −9.8 | 1 2 0 0 5 |
| BR | h6c … Gall | 7 | +84 | +8.4 | 0.0 | +0.9 | 0 0 0 0 0 (every guard) |
| BULLA | h6c | 43 | +201 | +8.0 | 1.6 / 1.6 | −4.4 | 1 0 0 5 0 |
| BULLA | +Gd | 36 | +173 | +6.9 | 1.6 / 1.6 | −4.4 | 1 0 0 0 0 |
| BULLA | **+Gall** | 28 | +75 | +7.5 | 5.3 / 2.1 | −5.9 | 0 1 0 0 0 |
| AGT | h6c | 47 | +119 | +4.0 | 4.5 / 4.5 | −7.1 | 4 0 0 0 5 |
| AGT | **+Gall** | 25 | −28 | −2.8 | 12.8 / 4.3 | −6.8 | 0 0 0 0 2 |
| Q | h6c | 98 | +110 | +2.8 | 10.9 / 10.9 | −19.0 | 5 0 1 0 8 |
| Q | **+Gall** | 56 | −36 | −3.6 | 23.6 / 5.9 | −8.6 | 0 5 0 0 6 |
| PTB | h6c | 23 | −265 | −10.6 | 12.3 / 12.3 | −13.4 | 1 0 1 3 6 |
| PTB | **+Gall** | 17 | −186 | −18.6 | 20.8 / 8.3 | −12.1 | 0 0 1 0 4 |

**The caveat on %:** a cap shrinks the loss and the capital together (UAI capital 5 000 → 1 000 $), so the drawdown % of its OWN capital rises on 11 coins (UAI 31.4 → 11.8 %, but IRYS 8.1 → 40.7, Q 10.9 → 23.6, AGT 4.5 → 12.8); in % of the BASE capital it falls on 9 coins and rises on 4 (`counts-month.md`, column «drawdown $»).

K8 base (take 1 V + stop) per coin, +Gall: UAI −210 → −8 $, IRYS +327 → +211, AIN +280 → +145, BULLA +70 → +4, AGT +48 → 0, Q +155 → +8, BR +40 → +40. h6n: IRYS −5 393 → −333 (+Gb) → −175 (+Gall), BULLA −4 160 → −6 → +41, Q −3 148 → +70 → −223, UAI −1 440 → −1 264 → −151.

## 4. The two owner episodes under every variant (`episode-A-irys.md`, `episode-B-uai.md`: every fill, GMT+4)

**A — IRYSUSDT 23.10 23:00–23:30 GMT+4 (fills, $):**

| base | none | +Ga | +Gb | +Gc | +Gd | +Gall |
|---|---|---|---|---|---|---|
| h6c | 5 / +148 | 5 / +148 | 5 / +148 | 1 / −155 | 5 / +148 | 1 / −155 |
| k8b | 10 / +235 | 10 / +235 | 10 / +235 | 10 / +235 | 10 / +235 | 10 / +235 |
| h6n (the owner's layer) | **305 / −958** (281 in-out < 1 s) | 300 / −832 | **28 / −378** (4) | 21 / +131 | 305 / −958 | **10 / +114** (4) |

In h6c the owner's 5-short ladder does not exist (one short at 0.18528 −41 $ and four winners); the stack stop (Gc) cuts the one short at 23:13:17 for −155 $ and takes the side off — the 5 winners after it are lost (the cost of Gc on IRYS: +45 → −408 over the month). In h6n the churn goes with the target guard (281 → 4 in-out fills) and the stack with the cap + stop.
**B — UAIUSDT 08.11 05:15–05:45 GMT+4:**

| base | none | +Ga | +Gb | +Gc | +Gd | +Gall |
|---|---|---|---|---|---|---|
| h6c | 10 / −1 569 (worst −168) | 2 / −335 | 10 / −1 569 | 9 / −421 (worst −54) | 10 / −1 569 | **2 / −108** (worst −54) |
| k8b | 31 / −307 | 9 / −216 | 31 / −307 | 21 / −48 | 31 / −307 | 5 / −64 |
| h6n | 93 / −1 695 | 84 / −463 | 10 / −1 569 | 9 / −421 | 93 / −1 695 | 2 / −108 |

The ten longs under the fall are four at 05:20:35.746 (rungs 0–3 in ONE millisecond, `f` class: the cap counted at the decision cannot see them, the cap counted at the fill instant lets two through), five at 05:21:00, one at 05:23:13; h6c+Gall holds two of them and leaves at 05:23:13 at 0.1092 when the first stop is hit (stop −54 $ each), instead of at 05:34:03 at 0.0814.

## 5. Caveats and what was not checked

- One month, seen data, no critic record, nothing registered; the classes and the guards were written after the owner's cases were seen (the cap 2 and the thresholds 1 s / 5 % / 10 % are round numbers written before the run, the neighbour caps 1 and 3 reported, not chosen).
- Gc as designed costs the winners that come after a stop (side off until the window's end, ≤ 2 h): IRYS +45 → −372, AIN −599, AGT −147, BULLA −126, Q −146 $ on h6c. **Turbo-critic correction:** these figures are the cost of ALL FOUR guards together (h6c → h6c + Gall), not of the stack stop alone. Attributed fill by fill per coin (record §2): BULLA −126 $ is the cap for 72 % (8 refused fills, +90 $), one price 22 %, the stop 6 % (the stack stop alone leaves BULLA at +193); AGT −147 $ is the cap for 54 % (17 refused fills, +80 $) and the stop family for 46 %; AIN −599 $ is the stop family (side block, stop, flush) for 60 %, one price 21 %, the cap 19 %; the cap refuses the better-priced deep rungs of a sweep and is a premium paid by 8 coins for one event on one coin. A shorter block or a re-arm after the leg is over is an untested alternative (a number I did not fit).
- «b» of the guarded h6c grows from 0 to 10 episodes (fast stop-outs): the guards trade the unbounded loss for cheaper losses; by the count they are not idiocy but they are in class b by its definition.
- The how-1 target guard has no effect on h6c and k8b (the own floor already puts the target beyond the entry): it matters only where there is no floor (h6n) and is a no-op insurance elsewhere.
- v2 (the owner's «short 0.18367 held to 23:20:23 at 0.33138 −402 $», setting 0, a 600-s exit, no floor on the target side) is another engine and was **not re-run with the guards**; its classes are in the catalogue only.
- Capital = the most positions open at once × 500 $ per variant (as K8 / H9); the % of the base capital is given beside it. MFE / MAE of the positions the stack stop closes are those of the original exit (not recomputed; not used here).
- Same-ms ties: fills of one print are taken in rung order (the kernel's); the `d` guard and the cap count same-ms fills taken before.

## 6. Development paths

What works: the cap at the fill instant + the one-price rule remove the stack classes (a 34 → 2, d 35 → 0) and the UAI case (−1 569 → −335 with the cap alone) at a price of 5 up / 11 down coins; the target guard + grid re-arm is the whole cure for the no-floor layer (h6n b 625 → 43, IRYS −5 393 → −333). What costs: the stack stop with the window-long block. Next: (1) a block that ends when the leg ends (the centre catches the price) instead of the window's end; (2) the cap at 2 with a re-arm of the third rung only after the first is out in profit; (3) the guards on v2 and on K2 f0.5 (the layers where A lives); (4) the unopened window 14.11–13.12 after one registered protocol; (5) critic on the class definitions and the choice rule.

## Wall, tests, reconcile

Run **490 s on 6 shards** (23 variants × 5 713 windows, 88 coins; base 301 s for 8 variants on 4 shards: 21 s a variant against 38 s, 0.56×; the lever: 6 shards + one pass for all variants); aggregation 251 s; the 3-coin smoke 55 s. Reconcile (`reconcile.csv`): h6c 3 907 / 3 907, h6c+stop 4 105 / 4 105, k8b 4 664 / 4 664, h6n 75 053 / 75 053 fills, max |Δnet| 0.0 bps, max |Δt_out| 0 ms against the stored K8 / h6n fills. Tests `test_wick_n1.py` 5 passed on srv (`pytest.log`): guards off = `machines8`, the cap bound, the target rule, one price, the stack stop.
Files: `counts-month.md`, `tables-month.md` (all coins), `key-coins-month.md`, `risk-month.csv`, `classes-catalogue-month.md`, `classes-month-by-layer-coin.csv`, `episode-A-irys.md`, `episode-B-uai.md`, `refusals-month.csv`, `fills.csv.gz` (h6c and k8b variants; the h6n fills of the run equal the stored `h6n-fills.csv.gz`), `agg.log`, `export.log`. Code: `tools/p42/tk1125/wick_n1*.py`, `run_wick_n1.sh`, `test_wick_n1.py`.

## Trades-tab layer `wk-n1` (h6c + Gall: all four guards, stop included — not the cleaned strategy)

**Turbo-critic correction:** the layer shows the stop-made losers: 7 of its 29 class e fills and all 10 class b churn fills did not exist in h6c, and the owner's IRYS 23.10 23:10 short is −155 $ here against −41 $ in h6c (stop at −31 %, 174 s; h6c left at the centre 21 s later). It is ONE variant shown for display; the layer of N2 (`wk-n2`) replaces it as the reading of the guards.

432 fills of **h6c + Ga + Gb + Gc + Gd** (variant `h6c+Gall`; entries 14.10–13.11.2026, the month only, 20 coins) exported by `wick_trades_export.py --layers n1` from the run dir `n1-nonsense` (srv `/data/tk1125/wick-layers/src/n1-nonsense`, written by `wick_n1_agg.py layer`; the csv keeps the exporter's name `per-coin-last-2-months.csv`, the file holds the month): per-coin `n1_usd` reconciled to the cent before any write (max |page − csv| = 0.0 $), $ to the cent 432 / 432, page sum = stored $ 432 / 432 (Σ $ −114.58, the page check, not a result), a tape print at the exact entry and exit ms 432 / 432; export 35 s (`export.log`, with `/data/tk1125/code-wick-n1` = this branch's `tools/p42/tk1125`, `ev_tape` from `code-wick`). Exit kinds on the page: how 9 (the stack leaves with a stopped position) is shown as «жёсткий стоп, тейкер». **The layer is ONE variant, shown for display, not as a winner; the fills of all h6c / k8b variants are in `fills.csv.gz`.**
**Published.** Before publishing the live `TR_RUNS` was read from the served `trades.js` (23 entries: base … k8, a9; VERSION 22:40 UTC; `live-tr-runs-before-publish.txt`) and read again right before the upload (unchanged); the app was published with the same 23 + `wk-n1` (`publish.sh --no-restart` from `2c50a7633`, md5 of all 20 files = the SHA, after master and the A9 publish commit `a60e34ced` were merged into the branch); afterwards the served `TR_RUNS` has 24 entries, the first 23 identical and in the same order, `data/runs/wk-n1` answers 200 (`#trades/wk-n1/0`). Registry = master + a9 + n1 (`wick_page_layers.json`, `wick_trades_export.LAYERS`, `wick_page_runs.LAYER_ORDER`, `App.tsx` `TR_RUNS`).
