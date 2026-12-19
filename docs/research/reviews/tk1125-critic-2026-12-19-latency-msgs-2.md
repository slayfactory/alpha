# TK-1125 latency and the message limit: critic second reading of the prereg v2 (2026-12-19)

Read: `kb/task/TK-1125/latency-msgs-prereg.md` v2 on `t3/ab3231f6` @ 89c23727a (with `git show`; v1 was 8f3f54c8a), my first record `docs/research/reviews/tk1125-critic-2026-12-19-latency-msgs.md` @ 9208c4483, and `src/wickentry/run.rs` / `scan.rs` at 89c23727a for the placebo (finding 16). Owner words: «титровать до 2 мс»; «лимиток сколько угодно много»; «ага в целом ускоряйся».

## Verdict: FIX (text only; no third reading needed if items 15 – 19 are applied as written; the coordinator checks the diff)

All 14 items of the first reading are applied or argued. Four new parts carry a defect: the 10-second counter under batching is wrong in one direction (item 15). The placebo P4 is not a placebo (item 16). LAT-BLIND is fixed by arithmetic, not «expected» (item 17). The UFR column is degenerate (item 18). H2 can start now; H1 should be cut to a count statement (item 19, the answer to question 3).

## A. The 14 items of the first reading

| # | applied? | where in v2 | note |
|---|---|---|---|
| 1 | yes | § 1 ceiling, § 7 event table, READABLE N = 5, bar as a side column, step 0 of § 10 | see item 17: the ceiling now decides the label |
| 2 | yes | § 5 «4 independent phase groups», root events, SE over 4 groups, sd = 0 rule | nit: «≥ N root events in ≥ 2 groups» reads two ways (N in total, or N in each); write «in total, spread over ≥ 2 groups». 2·SE over 3 df is a loose bar (t₃ 0.975 = 3.18); moot after item 19 |
| 3 | yes | § 1 HEAD / TAIL / EXIT, cascade to the root, `blocknull.rs:184` named | — |
| 4 | yes | § 1 CROSSING, Δ with and without, «crossing credit» label | — |
| 5 | yes | § 1 physical `lat` paragraph, § 11 ceiling line | — |
| 6 | yes | § 6 venue units, V10 / V60 = place + amend as the headline, venue named (Binance), C1 / C2 as brackets | the fee is Bybit-VIP-3-equivalent applied to Binance: argued, acceptable |
| 7 | yes | UFR / GCR columns, «not part of H2; thresholds not confirmed» | see item 18 |
| 8 | yes | `d4` / `b1` / `rwb` counted from the walker's events, else NOT-COUNTED; «upper bound» only under the stack-second model | I did not check that all three sit on `stk-rgk0.25-offw`: the executor's statement |
| 9 | yes | 8 parts alone + 4 pairs r3-phX + r2-phX for `ca` / `cb` | — |
| 10 | yes | minutes over 1 200, 10-s buckets over 300, share of active minutes | — |
| 11 | yes | LAT-FEW covers {0, 1 – 9}; «unclear» = LAT-BLIND or «(placebo-level)» | — |
| 12 | partly | L6 mirror: yes. P4 placebo: present but wrong (item 16) | — |
| 13 | kept | per coin, % of capital, one capital for all latencies | — |
| 14 | kept | readings before the run | — |

## B. New findings

15. **Batching raises the 10-second counter; it does not leave it unchanged.** v2 quotes the batch page as «5 on 10s order rate limit … 1 on 1min» per call of up to 5 orders. A batch call costs 5 on the 10-s counter whatever the number of orders in it. So a batch of k < 5 orders costs more than k single calls. § 6 says «V10 does not change with batching». That is right only when every batch is full. FIX: define **V10-batched = Σ over seconds of 5·⌈places/5⌉ + 5·⌈amends/5⌉ ≥ V10**, and print it beside V60-batched. Also state the assumption behind both: one batch call may carry orders of different symbols. This is not read in v2. If a batch is per symbol, the ⌈·/5⌉ is taken per coin and second.

16. **P4 is not a placebo of the same perturbation; it moves the decisions.** A phase enters `w0 = … + phase` (`src/wickentry/run.rs:360`). The 1-s filter (`y`, centre, sigma), the selector, the arming mask and the rung levels are all computed on that grid. So P4 (phase + 2 ms, lat 4) re-computes every decision of every second on a clock shifted by 2 ms. Against the L4 grid its arrival is s + 6 ms. It is «L6 with decisions on another clock». It is not «the same size, no faster content».
   - It will change far more fills than any lat step, because every centre and level can move by a tick. The «(placebo-level)» suffix (≥ half of p(m)) is then near-certain, and it says nothing about latency.
   - The § 7 matching key (coin, D, side, rung, decision second) is also undefined between L4 and P4: the decision seconds differ by 2 ms.
   - FIX: drop P4. This saves 2 of 10 cache sets and one variant of code. The false-positive yardstick becomes the L6 mirror, and the monotone check over 6 → 4 → 3 → 2 already in § 11. If a placebo is kept, it must hold the decisions on the L4 grid and shift only the scan boundary. That is a latency by definition, so no clean placebo exists in this engine: say so in § 9.

17. **LAT-BLIND is fixed by the count before the run; it is not a «догадка».** § 1's ceiling gives, in month B, 14 lost prints in all coins and 8 parts. Uniformity gives about 19 gained, and the exits move at about the same 0.2 % of about 9.6 k exits, so about 20 (модель). That is ≲ 55 root events before the phase-pair de-duplication. nb(B) ≥ 10 needs ≥ 50 of them, concentrated at ≥ 5 on each of 10 coins. The stored counts put them on 0 – 3 coins a part. In A the bound is about 75 events against the same 50. So nb(B) < 10 is near-certain by arithmetic (модель), and LAT-BLIND follows whatever the run shows.
   - FIX: write in § 4: «Expected: LAT-BLIND, fixed by the step-0 count (модель), not a guess». Make step 0 decisive. If step 0's re-derived count gives fewer than 10 coins with ≥ 5 re-assigned prints in a month, the per-coin H1 is not run as a test (item 19).

18. **The UFR column is ≈ 1 by construction and reads nothing on its own.** A coin has 8 – 11 fills a month and many placed or amended orders, so nearly every 10-minute window with an order has UFR = 1 ≥ 0.995. The rule bites only above a minimum order count. The summary in v2 gives 5 000 GTC orders for GCR, and none is read for UFR. FIX: print, per coin and 10-min window, **the count of orders placed** (max, and windows at ≥ 5 000 and at ≥ 1 000, both labelled «threshold not confirmed») as the readable column. The UFR value is printed only for windows over that count. Otherwise the column is a wall of 1.0.

19. **Question 3: is the H1 run worth its cost? Cut H1 to a count statement; run H2 first.**
   - Cost (модель, from v2's bases): entries ≈ 2.5 min, caches ≈ 10 min (8 min without P4), walks ≈ 1 min. The bulk is code: `--lat` as a list in two binaries and `blocknull`, plus the new `alpha-wick latency` with event matching, five classes, READABLE, the bar and the placebo.
   - What the per-coin machinery buys: a label known in advance (item 17).
   - The owner's order «титровать до 2 мс» is a titration, so dropping the latency run entirely departs from his words. What can be cut is the per-coin test, not the run.
   - FIX, recommended:
     - (a) **H2 runs first and alone.** It needs only the L4 run and `alpha-wick msgs`, not `--lat`. It is deterministic, and it answers «сколько угодно много» directly.
     - (b) **H1 becomes a count statement:** «at 2 / 3 / 6 ms against 4 ms: the number of changed fills (lost / gained / exit-moved, CROSSING among them) and their money, listed per coin and in % of each coin's capital, with the sum over coins in $». No per-coin bar, no READABLE rule, no LAT-MOVES / FEW / NONE ladder. The label is LAT-COUNT, with the step-0 ceiling beside it.
     - (c) L3 / L2 / L6 stay, because they are free in one list pass. P4 is dropped (item 16).
     - (d) The class taxonomy shrinks to LOST / GAINED / EXIT-MOVED + the CROSSING flag. SWAP is a LOST + GAINED pair, printed as such.
   - This keeps the titration, removes most of the new reading code, and reads exactly what the data can see.

## Seven moves (short)

1. Speaker off: «Expected: LAT-BLIND (догадка)» is checked. It is arithmetic (item 17). «V10 does not change with batching» is checked against the quoted line, and it is wrong (item 15).
2. Question vs number: the owner asks for a titration and the limit. A per-coin 10-coin test answers neither when nb < 10 is fixed (item 19).
3. Object vs data: P4 changes decisions, not latency (item 16).
4. Whose words: V = place + amend is the venue's, quoted. The cancel non-count is «read from absence», labelled. The batch-symbol mix is ours and unread (item 15).
5. What the bar can see: per coin nothing, by count (item 17). The UFR column sees nothing without the order count (item 18).
6. Open the sum: H2 per part, pair, minute and class is in v2. The H1 count per coin and class is kept (item 19).
7. Push the other way: L6 stays as the mirror; the P4 «noise» would push toward «placebo-level» by construction (item 16).

## Scope vs owner words

Scope vs owner words: 3 of 3 covered. «титровать до 2 мс» is kept as L4 / L3 / L2 (+ L6 ours) with a count reading (item 19 cuts the per-coin test, not the titration). «лимиток сколько угодно много» is covered by V10 / V60 on the venue's quoted units, run first. «ага в целом ускоряйся» is served by H2-first, by dropping P4 and by the smaller reading code.

## Speed first

Speed first: bases as in v2 (14.7 s per entry pass per month, 7 – 10 s per cache part, 1.23 cell-walks/s; measured, TK-1125 cards and `r7-month-b/logs/wall.txt`). The levers:
- Dropping P4 removes 16 of 80 cache parts (≈ 2 min, модель).
- H2 needs no `--lat` build and starts at once.
- The list pass `--lat 6,4,3,2` decodes once. Its ~75 s a month is unmeasured; the report gives it.

## False positive / False negative

False positive: Low. With P4 as written, the «(placebo-level)» suffix would be a false «noise» call (item 16). With the batching line as written, V10-batched would be under-read (item 15).

False negative: Medium for H1 as a per-coin test (blind by count, item 17). Low for H1 as the count statement of item 19. Low for H2 on V60. Medium for the order-to-fill rule while the UFR column lacks the order count (item 18).
