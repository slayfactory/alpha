# TK-1125 critic: trend filter v6 result (spec v8, PS-1428 + PS-1429), 19.12.2026

Read: `t3/tk1125-kalman-trend-concepts-v6` @ 89319eadd: `kb/task/TK-1125/trend-filter/README-v6.md`, `SPEC-v8.md` § 6 – § 8, `run-v6/choice/*`, `run-v6/readme-tables/cells-v6.csv`, `run-v6/tables/by-coin-{A,B}.csv`, `run-v6/source/*`, Chronicle L-1030. Recounts by my own scripts on those files (scratchpad, not committed). Nothing was run on srv.

Owner words: «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим» · «Минутная свеча запаздывает? У тебя ж тики есть» · «я вроде говорил что если идёт ровно и даёт пики это наше».

Scope vs owner words: in scope — W 1 / 5 / 15 / 30, K1 + K2, tick gate (lag 10.9 % / 11.7 %); «ровно … это наше» untested as a keep rule.
Speed first: wall 1 217 s vs base 1 230 s; 1.80 vs 1.98 cell-walks / s; EK4 / EK2 one command each.
False positive: K2 q98 plus is 1 coin per month (5 of 6 readings < 0 without it); «cannot change a V0» false for 4 of 8 skipped checks; 58 → 59.
False negative: price cells refuse 0 fills on 25 coins (11.1 % A / 27.8 % B); keep / size rule untested; EK4 not run.

**Label: V0 (85 cells) + empty (2), the registered rule applied and reproduced; a direction, not a closure.** One caveat that changes the decision: the only cells with money > 0 (K2 at q 0.98) are carried by one coin per month; without it they lose money, so K2 q 0.98 is not a skip filter to develop.

## 1. Was the label applied by the registered rule?

**Yes, reproduced.** From `choice-z.csv` (682 representative (cell, choice) rows) and `choice-bars.csv` (bar87 per choice and control) I recomputed «above» = z R1 > bar R1 AND z R4 > bar R4, then § 7 step 4 (⌈0.75 k⌉, k ≥ 4, sign rule, VC low bar, empty, VU):
* flag mismatches with the file: 0; label mismatches with `choice-cells.csv`: 0 of 87.
* above both bars: 0 pairs; above R1 only: 4 (as README); below the VC bar: 2 pairs (no cell near ⌈0.75 k⌉).
* The nearest cell to a V1: `k2-w30-q98`, its 6th-best choice is 1.68 z below the nearer bar (best choice 0.99 below). The nearest price cell outside C8: `c3-w15-q70`, 2.49 z below at the 6th choice (`c1-w15-q90` 2.56).
* The split (step 6): 8 picks, 0 choices above in A, all fail: as `choice-split.csv`.
* A3 (c) precedence and the twin tally: no V1, so not exercised.
* Count fix: «58 of 87 cells have money > 0 in at most 2 of the 8 parts of A and of B» (README § 1.1, L-1030): I count **59** from `cells-v6.csv` (`parts_money_pos_A ≤ 2 AND parts_money_pos_B ≤ 2`). Does not change a label.

**«Cannot change a V0» for the skipped checks: holds for 4 of 8, not for 4.**
* Holds (they act only on a V1 or a pick's label): R3, R3b (only the «vol-proxy» suffix of a V1), E4 (`onepos` twin of the picks), § 7.7 conditional step. E6 / E7 prints are descriptive.
* Does NOT hold by logic: **E2** (walker mechanism), **E3** (control mechanics), **EK2** (chunk equality of the K store), **EK4** (the stored filter is the base's filter). They test that the number measures what it says; a defect moves z or the refused set in either direction and could hide a V1 as well as make one. What protects the reading instead: E0 16 / 16 (base re-walk), E1 0 differing, E8b 16 / 16 equal base sets, R1 / R4 mechanics unchanged from v5. EK4 is the one that matters for the owner: without it «K1 / K2 are the Kalman of the base» is a claim, not a check. One command each (README § 4).

**The 25 source-fail coins: could they hide a V1? Not measured; unlikely by two counts.**
* The gate makes every PRICE verdict of a listed coin unknown: the price cells refuse **0 fills** on those coins (by-coin tables, all 45 price cells). They hold 1 332 of 11 987 base fills in A (11.1 %) and 2 703 of 9 724 in B (27.8 %); B is the pick month. None of the big-money coins (PTBUSDT, QUSDT, UAIUSDT, AKEUSDT, AGTUSDT, BRUSDT, BULLAUSDT, AINUSDT) is on the list.
* Proxy from the K cells, which do read those coins: 0 of 42 K cells have money > 0 on the fail coins in both months; summed over the 42 cells the fail coins give −38 656 $ (A) and −9 846 $ (B).
* Distance: a price cell would need about +2.5 z in 6 of 8 choices from fills that are 11 % / 28 % of the book.
* So the executor's sentence is too strong: «the source-fail coins are unread for the price cells; the K proxy and the 2.5 z gap make a hidden V1 unlikely, not impossible». The registered carry-forward variant is the only test.

## 2. Parts: per coin and per month

**Yes, the nearest concept (K2) is carried by a few coins, as C4 was in v5.** Dollar change summed over the 8 parts, coins with ≥ 1 refused fill:

| cell | A total $ | top coin A | A w/o top coin | B total $ | top coin B | B w/o top coin | coins + / − (A; B) |
|---|---:|---|---:|---:|---|---:|---|
| `k2-w15-q98` | +1 939 | PTBUSDT +2 375 | −435 | −120 | QUSDT +1 851 | −1 971 | 10 / 20; 11 / 28 |
| `k2-w30-q98` | +2 227 | PTBUSDT +2 010 | +217 | −86 | QUSDT +2 150 | −2 236 | 9 / 19; 9 / 24 |
| `k2-w60-q98` | +872 | PTBUSDT +1 542 | −670 | +993 | AKEUSDT +1 433 | −440 | 10 / 18; 8 / 19 |
| `k1-w60-q98` (K1 pick) | −594 | ARIAUSDT +402 | −996 | −848 | AKEUSDT +1 080 | −1 928 | 10 / 17; 5 / 15 |
| `c1-w15-q90` (C1 pick) | −6 521 | PTBUSDT +2 671 | −9 192 | −3 388 | QUSDT +5 030 | −8 418 | 12 / 25; 11 / 28 |

* The top 3 coins hold 0.74 – 0.91 of the positive dollars in every row. The same 3 – 4 coins (PTBUSDT in A, QUSDT / AKEUSDT in B) are the positive side of every concept, price and Kalman alike: it is the coins, not the concept.
* Per month: `k2-w15-q98` and `k2-w30-q98` change sign A → B (+ / −); only `k2-w60-q98` keeps «+» in both, and loses in both without one coin.
* Per part (`cells-v6.csv`): K2 money rises monotonically as q rises and the refused share falls (q 0.90: 0 – 3 positive parts of 8; q 0.98: 0 – 7). The «best» K2 cell is the one that refuses least (7.6 – 12 % of the fills). Money → 0 as refusals → 0: that is size, not separation.
* Positive parts per concept (out of 16, mean over cells): K2 3.8, C4 3.8 (near-empty cells), K1 2.5, C3 1.5, C1 1.1, C2 0.8, C8 0.8, C8q 0.0. Cells with ≥ 5 of 8 positive parts in both months: 1 of 87 (`k2-w60-q98`).

**K1 / K2 against the price cells: they read differently in size and lag, not in direction.**
* K cells read the coins the price cells cannot (unknown 0.3 – 0.4 % vs 12.7 – 27.8 %), so the two families are not compared on the same fills in B.
* K1 at W 30 – 240 is the C1 of v5 again (8 twins, J 0.83 – 0.94); at W 1 – 30 no twin, but no cell near a bar either.
* K2 has more z > 0 pairs (130 / 168) than the price cells (188 / 360); with money < 0 in most parts this means «refuses fills worse than a random refusal», not «refusal adds money».

## 3. Label, caveat, directions

* **Label:** V0 85, empty 2, by the registered rule, reproduced; K2 q 0.98 is the nearest, 1.7 z short at the 6th choice.
* **The one caveat that changes the decision:** the positive money of the K2 q 0.98 cells is one coin per month (PTBUSDT / QUSDT / AKEUSDT); without it the three cells lose in 5 of 6 (cell, month) readings. Do not develop K2 q 0.98 as a skip filter on this result.
* **Best working variant:** none as a skip. What part works: across 87 cells the refused fills are, on net, the base's winners (59 of 87 cells have money > 0 in ≤ 2 of 8 parts in both months; VC 0, so not beyond chance either). Why: the trend / smooth regimes these measures flag are where the base earns, which is the owner's «если идёт ровно и даёт пики это наше» read from the other side. What to try:
  1. EK4 + EK2 (one command each) before the K answer goes to the owner as «the Kalman of the base».
  2. The opposite use of the same measures, registered before it is computed: a keep / size-up rule in the flagged regimes, read per coin with the top coin removed (leave-one-coin-out), since every concept's plus is 3 – 4 coins.
  3. The registered carry-forward variant of the price cells on the 25 coins (27.8 % of B), so the price and K families are compared on the same fills.
  4. A direction-aware K2 cell (sign of the distance against the trade side), the README's own next step.
* **Rule weakness to register for the next protocol:** § 7 step 4 asks only «the same sign in both months», so a cell above both bars with money < 0 in both months would read V1. Under the thesis («skip removes more losing $ than winning $») a V1 needs money > 0.

## Scope vs owner words

* «минутное, 5 минутное, 15 минутное, 30 минутное»: done, W 1 / 5 / 15 / 30 for the price concepts and K1 / K2 (plus K at 60 – 240). In scope.
* «2 фильтра по калману»: K1 (slope) and K2 (distance from the centre), 42 cells. In scope; EK4, which checks that it is the base's Kalman, was not run.
* «Минутная свеча запаздывает? У тебя ж тики есть»: the gate reads the ticks up to the gate instant; measured: the verdict differs from the completed minute for 10.9 % (A) / 11.7 % (B) of (cell, fill) pairs, 24 % at W 1. Answered.
* «если идёт ровно и даёт пики это наше»: not a cell of the grid (the grid tests skipping only). The result is consistent with it: refusing the flagged regimes removes money. Testing it as a keep / size rule is direction 2, not done.

## Speed first

* Wall 1 217 s against the v5 chain's 1 230 s (measured); cell-walks 1.80 / s against 1.98 (−9 %, a srv build ran beside at nice 19). No slow step.
* The cheapest open items: EK4, EK2 (one command each, seconds to minutes); the carry-forward variant reuses the gate (≈ 46 s gate + the walks of the W 15 / 30 price cells).

## False positive

* «K2 is the nearest concept» (README § 1.2) reads as a lead; its positive money is 1 coin per month and its z > 0 sits on money < 0 in most parts. Without the coin count it would be a false lead.
* «Not done (cannot change a V0)» (README § 4, L-1030) is a false assurance for E2, E3, EK2, EK4.
* «58 of 87» is 59 of 87.

## False negative

* The price cells refuse 0 fills on 25 coins (11.1 % of A, 27.8 % of B fills); a price V1 on those coins is unread. Unlikely by the K proxy (0 of 42 K cells positive there in both months) and the 2.5 z gap, not excluded.
* The grid tests skip only; a keep / size rule from the same measures, which the owner's «ровно … это наше» points to, is not tested by any cell.
* Without EK4 a mis-built K store would make K1 / K2 V0 for a reason unrelated to the Kalman idea.
