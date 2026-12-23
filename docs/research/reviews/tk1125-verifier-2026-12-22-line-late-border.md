# TK-1125 verifier: `line-late` @ 5f5cecf6e and `border` @ 3b2a823b9 (22.12.2026)

Object: `t3/tk1125-line-late` @ 5f5cecf6e45c51a628781faa68402cb0146b4680, then `t3/tk1125-border` @ 3b2a823b93b5edb67ffd4b9c66056ca5520b5985 (stands on it). GC and Quality are green on both heads, no conflict with master ca4b27ddf. $ = four grids / 4, one deposit of 500 $, 1 Oct - 18 Dec 2026. My counts: own readers of the ticks and of the stored books, own account and bands (20 000 draws); stored hours only, nothing fetched, no engine run, no lock.

**Verdict.** `line-late`: LAND, one sentence owed. `border`: RETURN for words only: PS-1490 edit 5 is not counted in the note, and by my count it changes the word. Code, tables and numbers of `border` stand.

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - the step is a table of `border` (§ 2.5), recounted; «не забывай проверять себя в спеке на хуйню» - the spec sentence «the line earns» does not survive a cancel 4 ms later (§ 2.3).
Speed first: stored fills, ticks and books; the longest of my scripts 38 s on 5 threads; the engine's order rule replayed, not run again.

## 1. `line-late`

| check | result |
|---|---|
| `bx=0` | equal in fills and orders to the stored cells, 16 of 16 comparisons (four cells, four grids) |
| `--no-cap-tape` | byte-equal to the old walk, both sets |
| order rule (`bx=2`, `bx=3`; `first`, `whole`) from raw ticks, 5 cell-grids | 658 of 659, 531 of 532, 470 of 471, 477 of 478, 468 of 469 fills: same ms, price, arrival, rejections, size; none of mine that the engine lacks |
| capped walk, 7 394 exits level by level | last print, age of the book, age of the next book equal in all; the price lower by 3 - 12 $ a grid (band arithmetic of the walk, before the deposit) |
| committed `line-flight-real.tsv` | equals the table on srv |

- The one fill that differs a cell is EVAAUSDT of 30.11: the extreme stood before the blow print, the engine counts the wave from the blow print.
- **Table at 5 % and more, mine (note):** 421 249 (251), 422 446 (446), 423 473 (474), 424 407 (408), 434 636 (636), 425 647 (648). M: 401 385 (377), 402 658 (660), 403 449 (451), 404 542 (543).
- Against my stale-book record: § 4 274 -> 251 is the charge of exits without a book (76 bps) and the band arithmetic; § 5 within 3 $; § 6 150 / 164 -> 145 / 150.
- **«Holds in part» holds:** 251 [48..501], under half of the engine's 636; own side 201 [7..437], book after 243: the same label.
- **Late order (PS-1482 MAIN 1) at 250 ms, from ticks and books, mine (note):**

| set, touch | crossed / resting / before | as_base | as_0 |
|---|---|---|---|
| M beyond | 10 / 29 / 1 (equal) | +15.4 [-0.9..36.9] (+15.8) | -19.9 [-91..45] (-19.5) |
| M at | 10 / 66.5 / 1 (equal) | +15.4 (+15.8) | +11.8 [-84..135] (+12.0) |
| L5 beyond | 9 / 28 / 0 (equal) | +14.7 [2.1..34.6] (+15.0) | -59.4 [-150..16] (-59.0) |
| L5 at | 9 / 62.5 / 0 (equal) | +14.7 (+15.0) | -27.8 [-81..21] (-27.6) |

  Base 336.6 on 267.25 and 350.9 on 227 trades (337.5, 351.2). «не видно» holds. In `at` / `as_0` the deposit is granted again after the drop: two more trades a grid enter, worth about +43 $. With the base's own trades only, the rows are -31.8 and -70.3; the note does not say it.

**Owed, a commit that touches only `kb/task/` keeps the LAND:**
1. `line-late.md:115` says of `bx3` «both above half and above zero by the band» with nothing beside it. Add: "This is no proven gain of the cancel: on the robot with the border at 5 % it is +63 $ [-242..362], with the cancel 1 ms behind the order -53 $ [-253..142]; 129 of the +220 $ on L are the 5 % cut (critic, `docs/research/reviews/tk1125-critic-2026-12-22-order-in-flight.md` § 1)".
2. Lines 5 and 56 («not read by the critic or the verifier», «not reviewed») are stale.
3. One line at the table of line 19: `as_0` grants the deposit again; the base there is the old walk (337 / 351; by the cut 310 / 336).

## 2. `border`

### 2.1 PS-1487, class 4 - 5 % at the real price: «не видно» holds
My walk of cell 903 at 4 % and more (1 569 lots; 17 without a book, 13 of them 1000000BOBUSDT with a book older than 2 s, charged 82.5 bps), mine (note), $ a trade:

| price | 4 - 5 % | $ | 4 - 5 less 5+ | by this price |
|---|---|---|---|---|
| model | +2.06 [0.94..3.21] (+2.06) | 351 (351) | +0.65 [-0.57..2.05] (+0.65) | - |
| real | +1.22 [0.16..2.18] (+1.31) | 208 (222) | +0.05 [-0.97..1.06] (+0.11) | goes to 4 |
| own side | +0.91 [-0.14..1.83] (+0.99) | 155 (168) | -0.04 [-1.08..1.00] (+0.01) | «не видно» |
| book after | +0.85 [-0.38..2.04] (+0.94) | 145 (158) | -0.27 [-1.44..1.03] (-0.21) | «не видно» |

«The worse price decides» is registered: PS-1488 point 4. 5+: 259 $ on 221.25 (266). The note has 169 trades, I have 170: a post-only lot that crosses by the fresher book is dropped there.

### 2.2 MAIN (cell 423, 4 % and more), mine (note)

| price | MAIN | border: less 403 | cancel: less 421 |
|---|---|---|---|
| model | 849 [475..1269] (849) | +263 [-97..581] (+263) | -184 [-529..166] (-184) |
| real | 593 [219..997] (598 [229..1002]) | +144 [-206..443] (+148) | -85 [-346..185] (-100) |
| own side | 545 [180..940] (550) | +124 [-224..418] (+128) | +82 [-208..385] (+67) |
| book after | 535 [163..951] (540) | +110 [-252..436] (+114) | -5 [-283..302] (-25) |

- 460.5 trades, 226.5 wins, 1.53 (1.54), drawdown 87 / 89 (83 / 89), Sharpe 6.0 (6.1), worst -17.9, months 242 / 211 / 140 (247 / 211 / 140), without two coins 345 (350), without ten best 338 (343); long 185 on 217, short 408 on 243. Reinvested 786 / 1 185 / 1 542 (793 / 1 197 / 1 558), drawdown 16.1 / 16.7 %; worst chain in 10 min -41.7 (-38.6).
- Class 4 - 5 %: 95 [-198..382] on 213.5 (100); 5+ 473 on 254 (473). First sent under 5 %, filled at 5+: 47.25 trades, 129 $ (equal).
- **Eight rows of choosing:** real 628, mean 614 (642, 617); own side 418, mean 523 (431, 527); book after 859, mean 580 (863, 584). Rows chosen at the real price 421, 422, 422 (equal).

With the cancel as in the engine the word stands: «the line earns, the gains are not seen apart».

### 2.3 PS-1490 edit 5: not in the note, and it changes the word
Registered: "MAIN's $ is also given with the robot's cancel reaching the exchange 2, 4 and 6 ms later than in the engine and with the ties against us …; if the word changes at 4 ms later, the sentence to the owner carries both." `line-border.md` holds «Place for the critic's count … not counted here», while its bold word stands alone. The critic's replay is stored (`/data/tk1125/critic-flight/O.pkl`, set L, never read at 4 % and more by him). On his fills, with my prices and account:

| cancel | real | own side | book after | cancel less 421 (real) | word by the worst price |
|---|---|---|---|---|---|
| as in the engine (gate: 593, 545, 535) | 593 [220..997] | 545 [180..939] | 536 [163..951] | -85 [-346..185] | the line earns |
| tie against us (1 ms after the order) | 493 [8..1011] | 323 [-175..836] | 348 [-152..848] | -185 [-391..7] | **not seen** |
| 2 ms later | 525 [24..1019] | 324 [-179..807] | 394 [-124..883] | -153 [-333..19] | **not seen** |
| **4 ms later** | 651 [146..1171] | 445 [-68..955] | 512 [-9..1022] | -27 [-171..116] | **not seen** |
| 6 ms later | 687 [167..1223] | 464 [-57..979] | 540 [6..1063] | +9 [-145..160] | **not seen** |

- 99.1 % and more of these fills are stored fills of the engine with their own exits; the rest carry the critic's price less the mean gap. Dropping them moves a sum by at most 31 $ and no word by the worst price.
- At the headline price alone the line earns in every row (the tie against us by 8 $ of the lower end). It is the own-side price that crosses zero.
- The cancel is never a gain; with the tie against us it costs by the book after (-192 [-398..-1]).
- The gain of the border stays not seen apart: +163, +131, +220, +230 $, every band across zero.
- The word depends on when the exchange sees the cancel, by one millisecond. The archive has whole milliseconds, no replay sees inside.

### 2.4 The repair (one commit, `kb/task/` only)
1. In place of «Place for the critic's count»: the table of § 2.3 (source: his replay, my prices, this record).
2. The bold sentence of Part 2 becomes: "**With the cancel as in the engine: «the line earns, the gains are not seen apart», at all three real prices. With the cancel 4 ms later: «not seen»** (651 $ [146..1171] at the last print, 445 [-68..955] at our own side's print; the worse price decides). The same with 2 and 6 ms and with the tie against us."
3. What is told to the owner carries both, as registered.

### 2.5 Coarse price step
The step of `border` is the most frequent gap between neighbouring prices of the day. By it I count 52.75 trades, -7 $ (52.75, -1). By the finest step of the day (greatest common divisor) it is 34 trades and +63 $: on some days of AGTUSDT, AKEUSDT and 1000000BOBUSDT the prices stand on two grids, and 18.75 trades (-70 $) hang on the choice. So «coarse coins earn nothing» is not shown: -7 or +63 $ of 593. The note gives the table without a sentence, which is right; one line on the definition would help.

### 2.6 Code and glue
`border.rs`, `joint.rs` read: classes by the size at the send, one deposit within a class, the same drawn blocks for both sides of a difference, the word by the worst of three prices as registered. Python and shell of the branch are glue (cells, names, calls); no new computing code in Python.

## 3. Not checked
The 35 - 41 coin-hours fetched to memory (my sums charge those lots instead; hence 5 - 15 $ of difference); `border` classes under 4 % and the bounces 1 and 3 % at the real price; the gate table 5+ against 401 / 402; `late` at 100, 500 and 1 000 ms; the turned sign of blow-elsewhere MAIN 2.

LAND t3/tk1125-line-late 5f5cecf6e45c51a628781faa68402cb0146b4680
RETURN t3/tk1125-border 3b2a823b93b5edb67ffd4b9c66056ca5520b5985

## 4. Re-check of `border` @ 415d1df9d (23.12.2026): LAND
One commit over 3b2a823b9, `kb/task/TK-1125/line-border.md` only (+13 -3). The table of the later cancel is § 2.3 cell for cell, the bold word carries both readings, the step has its definition with 34 trades and +63 $. No conflict with master. CI of the head was still running at the check; the code is that of 3b2a823b9, which is green.
Small: «not seen apart in any row» is true of the price shown in the table; by the book after, the cancel with the tie against us costs (-192 [-398..-1], § 2.3).

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - the definition of the step and both counts stand in the note.
Speed first: the difference read against § 2.3 - 2.5, nothing counted again.

LAND t3/tk1125-border 415d1df9d54a5c7a0c966bfe56ee456c5764a2d9
