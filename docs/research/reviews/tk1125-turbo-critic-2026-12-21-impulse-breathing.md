# TK-1125 turbo-critic, 21.12.2026: «дышал импульс» — how long the price keeps going against a ladder fill, and what a stop with a grace window cuts

**Verdict: FIX** (for the stop that the MACD-exit combos task is building; nothing here is a trading verdict, every number is a critic count on stored fills, frozen entries).

Owner words: «ты скорее всего криво сделаешь стоп, так как после каждой лимитки перехай или перелой в минус и нужен короткий промежуток, очень короткий, без стопа, чтобы дышал импульс» · «отдай это супер критику и пусть посмотрит именно импульсные сделки как это выглядит выяснит сколько это времени».

## Answer in five lines

1. The fill's own burst is short, as he says: the first run of new adverse extremes (no pause longer than 5 s) is over within **5.2 – 5.8 s for 90 % of lots and 7.8 – 8.2 s for 95 %** (books J / K / L); only 2.6 – 3.3 % of the runs last longer than 10 s.
2. The burst is not the whole adverse move: it holds the lot's deepest point in only 23.8 – 24.5 % of lots (59 – 60 % of the depth on average). The price comes back for more: the deepest point of a lot that ends in profit arrives at a median **3.4 – 4.1 s**, p75 64 – 70 s, p90 246 – 257 s, p95 402 – 417 s after its fill; of a losing lot at a median 563 s (it is near its exit).
3. Depth: median 2.3 – 2.4 % of entry, p90 12.4 – 12.7 %, p95 18.1 – 18.5 %; profitable lots alone 1.5 – 1.6 % / 6.1 % / 8.6 – 8.7 %.
4. A grace window removes the «кривой стоп» (the stop fired by the sweep print itself) but does not make a stop free: **0 of 1 485 stop cells (3 books × 3 definitions × 11 G × 15 X) add money on the same entries**; the range is −176 … −21 905 $ per phase against an OFF net of 13 832 / 17 246 / 19 322 $.
5. What the stop buys is the loss tail: with G = 10 s and X = 5 % from the own fill the lots that end below −10 % shrink from −15 128 / −12 618 / −11 946 $ to −724 / −730 / −698 $ per phase and the worst lot from −72.6 / −66.2 / −66.0 % to −13.5 / −12.2 / −12.0 %, for 6 572 / 8 378 / 9 389 $ of net (47.5 / 48.6 / 48.6 % of OFF).

**Recommended grace window: G = 10 s, counted from the position's LAST fill event and restarted by every new fill**, tested beside 30 s and 60 s (never 0, never 300 s: see § 4). **Stop definition: per position, the level measured from the adverse extreme reached inside the grace window (the wick), X beyond it — not from the lot's own fill and not per rung.** X stays open (a wide X, 5 – 10 %, is tail insurance; a tight X cuts the profitable lots): the engine decides it on a live book, not this count.

## What was read

- Fills (the engine's own `--dump-fills` rows, 4 grid phases each, blocks Oct / Nov / Dec 1 – 18 2026): book J = cell 0 of `/data/tk1125/retune-k/dump/fills.tsv` (run J best = host H-J OFF, `ls` 0.25; 4 006 lots in phase 0 as in `macd-exit/stage-b.md`), book K = cell 2874 of the same file (run K best, `ls` 0.35 `lr` 1.25), book L = cell 373 of `/data/tk1125/retune-l/dump/fills.tsv` (run L best, `ls` 0.6 `lk` 1 `ln` 11 `lr` 1.2).
- Tape: the raw prints of the tick store `/data/p42-tk599/tick-store` (`.tk` days, the proven reader `tools/p42/tk986/ev_tape.py:read_day_file`), every print of `[t_in, t_out]` of a lot.
- Count: `tools/p42/tk1125/critic_breathing.py` (per lot, per position, the stop grid), tables `tools/p42/tk1125/critic_breathing_tables.py`. Output on srv `/data/tk1125/critic-breathing/out2/` (`lots.tsv` 45 751 rows, `positions.tsv` 15 770 rows, `grid.tsv`); in the repository `kb/task/TK-1125/impulse-breathing/` (`tables.md`, `grid-agg.tsv`, `check.txt`).
- Checks (measured): 45 751 lots, 15 770 positions, **0 missing tape days**, a print at the fill ms in 45 751 of 45 751 lots. My adverse depth against the engine's stored `mae_bps`: equal within 1 bp in 38 181 lots, mine deeper in 7 570, the engine's deeper in 0. In those 7 570 the deepest print sits at a median 1 ms, p99 4 ms after the fill (99.97 % inside 50 ms): the engine starts its `mae` after the order latency (`src/wickentry/walk.rs:41-43`), so it does not see the sweep print that filled the rung. 836 rows are the opposite fills that net a lot (hold 0, net 0): left out of every statistic.

## 1. Time from the fill to the adverse extreme, up to the exit the book took (brief item 1)

Per lot, s (median / p75 / p90 / p95), lots pooled over the 4 phases:

| | J | K | L |
|---|---|---|---|
| all lots (15 827 / 14 963 / 14 961) | 24.8 / 300.8 / 804.2 / 1 104.4 | 21.4 / 295.2 / 796.1 / 1 085.0 | 20.0 / 277.7 / 792.5 / 1 086.5 |
| profitable in OFF (11 404 / 10 937 / 11 003) | 4.1 / 69.7 / 245.7 / 401.9 | 3.6 / 67.5 / 253.7 / 417.3 | 3.4 / 64.3 / 256.7 / 417.3 |
| losing in OFF (4 423 / 4 026 / 3 958) | 563.1 / 920.8 / 1 368.3 / 1 712.8 | 563.1 / 922.7 / 1 370.7 / 1 712.0 | 563.1 / 909.7 / 1 370.7 / 1 695.1 |
| rung 1, profitable | 5.9 / 80.1 / 239.7 / 400.3 | 5.3 / 75.0 / 250.8 / 414.9 | 4.7 / 73.3 / 267.7 / 417.3 |
| rung 2, profitable | 5.3 / 75.0 / 249.9 / 422.7 | 4.6 / 75.1 / 293.9 / 443.1 | 4.1 / 75.2 / 298.7 / 443.1 |
| rung 3+, profitable | 3.0 / 61.6 / 249.9 / 402.6 | 2.8 / 58.2 / 249.9 / 399.2 | 2.3 / 55.9 / 239.5 / 400.3 |
| position from its LAST fill, profitable (4 630 / 3 737 / 3 421) | 2.7 / 60.8 / 234.8 / 396.4 | 3.0 / 61.2 / 251.8 / 413.1 | 2.7 / 60.0 / 256.0 / 401.9 |
| position from its LAST fill, losing (1 599 / 1 253 / 1 130) | 541.7 / 909.7 / 1 368.3 / 1 757.7 | 548.4 / 920.2 / 1 372.9 / 1 712.0 | 558.3 / 910.5 / 1 381.8 / 1 803.7 |

Long / short (book J, all lots, from the first pass with the 403 netting rows still in): long 12.0 / 239.5 / 770.5 / 996.0 s, short 30.6 / 328.9 / 830.9 / 1 164.0 s; profitable rung 3+ long 0.5 / 40.3 / 168.3 / 324.0, short 5.2 / 91.6 / 293.9 / 444.0 — shorts (into a pump) breathe longer than longs (into a dump). The full rung × side × outcome table: `tables.md` T1.

The identical 563.1 s median of the losing lots is a cluster of 32 lots that happens to sit at the median (IDOLUSDT Nov, 6 lots × 4 phases + others), not one event carrying the group: the largest clusters of the 4 423 losing lots are 46, 33, 32, 31, 31 lots.

## 2. Depth of that extreme, % of entry (brief item 2)

| | J med / p90 / p95 | K | L |
|---|---|---|---|
| all lots | 2.37 / 12.71 / 18.45 | 2.32 / 12.46 / 18.16 | 2.28 / 12.43 / 18.06 |
| profitable | 1.56 / 6.10 / 8.62 | 1.54 / 6.12 / 8.58 | 1.51 / 6.15 / 8.66 |
| losing | 7.96 / 22.67 / 28.46 | 8.12 / 22.33 / 27.06 | 8.31 / 22.43 / 26.79 |
| position beyond its last fill's deepest rung, profitable | 0.69 / 4.24 / 6.43 | 0.65 / 4.27 / 6.44 | 0.59 / 4.23 / 6.35 |
| position beyond its last fill's deepest rung, losing | 5.76 / 19.76 / 25.95 | 5.74 / 19.33 / 25.55 | 5.91 / 19.38 / 25.43 |

## 3. The curve a grace window cuts (brief item 3): share of units whose adverse extreme comes LATER than N s, %

| unit (J / K / L) | > 0.5 s | > 1 s | > 2 s | > 5 s | > 10 s | > 30 s | > 60 s | > 120 s | > 300 s |
|---|---|---|---|---|---|---|---|---|---|
| lots, all — J | 70.1 | 68.1 | 65.8 | 60.7 | 56.5 | 48.7 | 42.7 | 35.5 | 25.1 |
| lots, profitable — J | 61.2 | 58.5 | 55.3 | 48.4 | 43.2 | 33.8 | 26.6 | 18.0 | 8.2 |
| lots, profitable — K | 59.7 | 57.1 | 54.4 | 47.2 | 42.5 | 33.2 | 26.1 | 17.9 | 8.5 |
| lots, profitable — L | 58.5 | 55.9 | 53.4 | 46.2 | 41.8 | 32.9 | 25.8 | 17.6 | 8.5 |
| lots, losing — J | 93.0 | 92.9 | 92.7 | 92.2 | 90.6 | 87.0 | 84.2 | 80.7 | 68.5 |
| positions from the last fill — J | 64.8 | 63.3 | 61.1 | 55.9 | 51.9 | 45.1 | 39.5 | 32.7 | 22.6 |
| end of the first adverse run, pause 5 s — J | 39.5 | 34.4 | 27.5 | 13.0 | 3.3 | 0.1 | 0.0 | 0.0 | 0.0 |
| end of the first adverse run, pause 5 s — K | 37.0 | 32.4 | 26.2 | 11.9 | 2.9 | 0.1 | 0.0 | 0.0 | 0.0 |
| end of the first adverse run, pause 5 s — L | 35.4 | 31.0 | 25.1 | 11.1 | 2.6 | 0.1 | 0.0 | 0.0 | 0.0 |
| end of the first adverse run, pause 30 s — J | 54.5 | 51.2 | 46.7 | 37.4 | 28.0 | 12.1 | 3.5 | 0.5 | 0.0 |

Two readings of «сколько это времени», both his object:
- **The burst** (the run of new extremes right after the fill): length median 0.0 s, p75 2.0 – 2.4 s, p90 5.2 – 5.8 s, p95 7.8 – 8.2 s with a 5-s pause rule; 0.5 – 1.2 / 10.4 – 12.1 / 30.4 – 33.2 / 41.7 – 47.3 s with a 30-s pause rule. Its depth: median 0.82 – 0.84 %, p90 3.4 – 3.6 %, p95 5.3 – 5.5 % (5-s rule). This is the «очень короткий промежуток».
- **The whole adverse move to the exit**: the table above. The burst is the lot's deepest point in 23.8 / 24.1 / 24.5 % of lots (5-s rule) and 31.2 / 31.5 / 31.5 % (30-s rule): in three lots of four the price returns later and goes deeper.

How fast a lot is X % under water (book J, `tables.md` T4): 0.5 % is reached by 83.6 % of lots, 61.4 % of them within 1 s; 1 % by 71.9 % (40.4 % within 1 s); 2 % by 55.0 % (22.6 % within 1 s, median 16.4 s); 5 % by 30.3 % (median 100.5 s). In 23.6 / 25.0 / 25.9 % of lots the life-time extreme is inside the first 10 ms — the sweep print.

## 4. A stop X % armed after a grace window G (brief item 4) — numbers, no leader

Frozen entries: the book's own lots, each closed by the stop at the triggering print (cost 1.4 + 3.5 bps, no slip) or left as the book closed it. False stop = the stop exit is worse than the book's exit of that lot; true stop = better. Mean of the 4 phases, 500 $ lots. Three definitions: `lot_own_fill` (X from the lot's fill), `lot_wick_extreme` (X beyond the adverse extreme seen inside G), `pos_last_rung` (per position, X from the deepest rung of the latest fill event, clock restarted by each fill event, later rungs of a stopped position not entered).

Book J, OFF 3 957 lots per phase (2 851 profitable), net 13 832 $, lots below −10 %: −15 128 $, worst lot −72.6 %. Cell = net change $ (false n / true n; profitable lots stopped):

| definition, G | X 0.5 % | X 1 % | X 2 % | X 5 % | X 10 % | X 20 % |
|---|---|---|---|---|---|---|
| own fill, 0 s | −14 668 (2 390 / 917; 2 245) | −13 513 (2 031 / 816; 1 796) | −11 376 (1 528 / 650; 1 168) | −9 265 (842 / 356; 393) | −6 664 (392 / 153; 97) | −4 036 (118 / 49; 15) |
| own fill, 10 s | −5 884 (1 758 / 824; 1 550) | −6 093 (1 602 / 752; 1 324) | −5 911 (1 299 / 618; 918) | −6 572 (774 / 352; 332) | −5 489 (376 / 153; 84) | −3 788 (116 / 49; 13) |
| own fill, 60 s | −4 961 (1 513 / 744; 1 225) | −4 935 (1 387 / 679; 1 038) | −4 809 (1 141 / 570; 720) | −5 594 (719 / 334; 273) | −3 972 (347 / 151; 62) | −2 300 (101 / 49; 9) |
| own fill, 300 s | −1 953 (1 063 / 574; 610) | −2 184 (996 / 529; 506) | −2 375 (848 / 458; 340) | −2 775 (554 / 292; 116) | −2 977 (295 / 143; 25) | −2 240 (94 / 48; 3) |
| wick extreme, 10 s | −4 742 (1 337 / 656; 1 009) | −4 657 (1 182 / 586; 803) | −4 852 (951 / 461; 521) | −5 659 (544 / 282; 182) | −5 061 (302 / 111; 49) | −2 194 (77 / 40; 6) |
| wick extreme, 60 s | −3 848 (1 014 / 509; 614) | −4 471 (909 / 459; 490) | −4 305 (713 / 372; 313) | −2 534 (393 / 212; 81) | −2 785 (216 / 88; 18) | −1 089 (53 / 28; 3) |
| position last rung, 10 s | −5 672 (1 640 / 769; 1 185) | −4 924 (1 460 / 692; 964) | −4 986 (1 169 / 564; 643) | −5 839 (668 / 313; 230) | −5 092 (316 / 124; 57) | −2 611 (85 / 44; 10) |
| position last rung, 60 s | −4 377 (1 374 / 681; 940) | −3 894 (1 232 / 613; 757) | −4 457 (1 011 / 521; 522) | −4 695 (606 / 298; 184) | −3 794 (287 / 123; 47) | −935 (71 / 44; 4) |

Books K and L, the same cells: own fill G 10 s X 5 % −8 378 / −9 389 $ (profitable stopped 319 / 322), wick extreme G 10 s X 5 % −6 991 / −7 908 $ (168 / 169), position last rung G 10 s X 5 % −7 931 / −8 726 $ (223 / 219); all cells: `grid-agg.tsv` (1 485 rows), `tables.md` T7. Net change over every cell: J −177 … −16 565, K −176 … −19 688, L −371 … −21 905 $; positive cells 0.

What the grace window does (book J, X 2 %, own fill): G 0 → 10 s takes the stopped profitable lots from 1 168 to 918 and the cost from −11 376 to −5 911 $; G 60 s → 720 and −4 809 $; G 300 s → 340 and −2 375 $. With the wick reference at the same G 10 s: 521 and −4 852 $.

The other side of the price — the loss tail left ($ per phase in final lots below −10 %; worst final lot), book J, X ≤ 5 %: own fill G 0 s −28 $ (−11.5 %), G 10 s −724 $ (−13.5 %), G 60 s −2 215 $ (−25.0 %), **G 300 s −8 176 $ (−39.2 %)**; wick extreme, X 5 %: G 10 s −4 036 $ (−19.3 %), G 60 s −9 157 $ (−30.8 %), G 300 s −15 904 $ (−65.1 %). A long grace window gives the tail back: the losing lots make their extreme at a median 563 s and the fast part of a collapse happens inside the window.

Why no cell is positive (mechanism, measured): a lot that touches −X % ends, in the book, on average well above −X: touched −2 % → mean final −1.04 %, −5 % → −3.54 %, −10 % → −7.64 %, −20 % → −15.26 %, −30 % → −26.33 % (book J; K / L: −0.78 / −0.67 % at 2 %, −3.14 / −2.92 % at 5 %, −7.05 / −6.61 % at 10 %, −13.92 / −13.37 % at 20 %, −26.59 / −25.93 % at 30 %). Of the lots that touch −5 %, 32.8 % still end in profit; of those that touch −10 %, 17.8 %. The book earns by waiting for the return to the centre; a fixed stop realises the full X where the book realises 0.3 – 0.9 of it.

## Attacks

- **One sweep, one extreme (asked).** 30.6 / 37.6 / 42.8 % of lots are filled in a same-ms sweep of 2 + rungs; 53.1 / 58.4 / 60.1 % of lots are not of their position's last fill event, so their extreme is, by the ladder's construction, at or after a deeper rung's fill. A position has 2.12 / 2.35 / 2.45 fill events and 2.54 / 3.00 / 3.29 lots: the per-rung count repeats one extreme 2 – 3 times. The independent unit is the position from its last fill (rows above): the reading does not change (profitable: median 2.7 – 3.0 s, p90 235 – 256 s). The 4 phases are near copies of one book: phase 0 alone gives 24.8 / 278.8 / 788.2 / 1 048.5 s (J), so the effective count is about a quarter of the pooled one.
- **A few coins / one month (asked).** Time is not concentrated: the lots with an extreme later than 60 s (6 763 of 15 827, book J) sit in 90 of 104 coins, top five 34.5 % (AGT 9.0, AIN 8.2, Q 6.6, BULLA 5.4, IDOL 5.3 %), months 42.3 / 35.3 / 22.4 % against 41.9 / 35.1 / 23.0 % of all lots; median by month 31.0 / 22.5 / 19.7 s. Depth IS concentrated: the deepest decile (1 583 lots above 12.71 %) sits in 44 coins and the top five hold 47.6 % (AGT 12.4, AIN 11.8, AKE 9.5, IRYS 7.7, Q 6.2 %); the losing $ of book J (−29 278 $ per phase): IRYS 8.6, AIN 8.5, Q 7.8, AGT 7.5, AKE 6.4 %. Per coin the median time differs widely: 0.0 … 573.6 s over the 61 coins with 40 + lots, quartiles 12.2 / 27.1 / 84.3 s — one G for all coins is a compromise.
- **Look-ahead (asked).** Every measure of a lot uses the prints of `[t_in, t_out]` only, `t_out` = the exit the book took. Two labels are hindsight and are used only to split tables, never to act: profitable / losing in OFF, and «the extreme comes later than N s». The time of the life-time extreme is itself known only at the exit; the tradable object is the burst rule and the stop grid.
- **What the engine's own numbers hide.** The stored `mae_bps` starts after the order latency and misses the sweep print in 7 570 of 45 751 lots (16.5 %): a stop designed from `mae_bps` would look safer at G = 0 than it is.
- **Optimism of the grid.** The stop fills at the triggering print with no slip and no latency; on these coins, inside a spike, the real fill is worse, so the cost of every cell is a lower bound.
- **Frozen entries.** The stop frees the slot and stops the deeper rungs; a live book takes other entries (stage B of the MACD exit showed how far a live book moves from frozen entries). Only the `pos_last_rung` rows drop the later rungs (50 – 223 lots per phase at X 2 – 5 %, G 0 – 60 s); none re-deals. The sign of this bias is not measured.
- **A dropped measure.** «Time under water in the first excursion» came out 0.0 s at every percentile (99.3 % of lots are back at the fill price inside the same ms: tick bounce around the level): it measures the tape's granularity, not breathing; not used.

## Framing check

His: «стоп», «после каждой лимитки перехай или перелой в минус», «короткий промежуток, очень короткий, без стопа», «импульсные сделки», «сколько это времени».
Ours: (1) «adverse extreme up to the exit» (the brief's item 1) — it is not the «короткий промежуток» of his sentence, so the burst reading is run beside it and both are shown; (2) the pause rule 5 / 30 / 60 s that ends a burst — decisive for the short answer, all three shown; (3) «импульсные сделки» read as every wick-ladder fill: 14 944 of 15 827 lots (94.4 %, book J) follow a move of 1 % or more in the 5 s before the fill, 880 a move of 0.3 – 1 % (their extreme is later: median 95.7 s, and their net is −53 $ per phase), so the book is impulse entries by construction and no cut was applied; (4) the stop reference (own fill / wick / last rung), the G and X grids, the stop fill at the trigger print, 4.9 bps; (5) profitable / losing by the OFF outcome. None narrows his object; (1) would have, alone.

## Record lines

Scope vs owner words: the count answers «сколько это времени» for the fills he named (every ladder fill of the three current books) in two readings, plus the brief's stop grid; nothing registered, no engine run, no page.
Speed first: two passes of one Python reader on srv, own units `tk1125-critic-breathing` / `-2`, one thread, nice 10, `MemoryMax` 8 G, no engine and the engine lock not taken; wall 772 s and 1 026 s (the second: netting rows out, X to 30 %, tail columns); 453 / 426 coin-days of tape for books J / K (L not counted), each read once per coin.
False positive: no cell is positive (0 of 1 485); the least negative (own fill, G 300 s, X 30 %: −177 / −176 / −371 $ per phase) rests on 47 / 38 / 37 stopped lots per phase, so any «cheap stop» reading there is a handful of trades; its month split was not counted. The time percentiles hold by month (median 31.0 / 22.5 / 19.7 s Oct / Nov / Dec, book J) and across the three books (all-lot median 24.8 / 21.4 / 20.0 s).
False negative: every stop variant loses on profit yet is steadier on the vessel that the stop is for: own fill, G 10 s, X 5 % gives up 47.5 / 48.6 / 48.6 % of the OFF net and cuts the lots below −10 % from −15 128 / −12 618 / −11 946 $ to −724 / −730 / −698 $ per phase and the worst lot from −72.6 / −66.2 / −66.0 % to −13.5 / −12.2 / −12.0 %; the marked drawdown, the margin labels and the live book of a stopped book are not measured here, so «the stop only costs» is not a reading this count supports.
Drop basis: 4 conditions, 1 checked as detectors, 3 only label — (a) the stop X after G: his notion («стоп», «промежуток … без стопа»), formula ours (first print X % beyond the reference after G s), checked here as a detector of «the trade keeps going» by the false / true counts per cell, stops 17 – 3 807 lots per phase over the 1 485 cells; (b) «later rungs of a stopped position are not entered»: ours, not checked, 50 – 223 lots per phase at X 2 – 5 %, G 0 – 60 s, label (the lot rows are shown without it too); (c) the netting rows left out of the statistics: ours, 836 accounting rows with hold 0 and net 0, not trades; (d) the impulse cut by the 5-s move: ours, a label, removes nothing. Nothing in this count rejects a trade of a result: the stop is the object under test.

## FIX list

1. Stop design in the combos task → no stop measured from the lot's own fill with G = 0: 96.2 % of lots are 0.1 % under water (91.1 % of them within 1 s), 83.6 % are 0.5 % under (61.4 % within 1 s), a quarter have their deepest print inside 10 ms. This is the neighbourhood of run K's `ihs` 0.1 / 0.2 % (0 eligible cells).
2. Unit → the position, the clock restarted by every fill event (a same-ms sweep is one event); a per-rung stop treats one extreme as 2 – 3.
3. Reference → the adverse extreme reached inside the grace window, X beyond it; at G 10 s, X 2 % it stops 521 profitable lots per phase against 918 from the own fill, at a smaller cost (−4 852 against −5 911 $).
4. Every stop cell is reported with: lots stopped, profitable lots stopped, false / true $ on the same entries (paired, as `macd_pairs.rs` does), the lots below −10 % and the worst lot, the marked drawdown and margin labels, and the live book beside the frozen one. Net alone hides what the stop is bought for; tail alone hides its price.
5. The stop fills after the engine's latency at the next print, not at the trigger print.
6. `tools/p42/tk1125/critic_breathing.py` is a critic count in Python (В-339): before any of its numbers is quoted as a result of the task, the per-position timing and the stop grid go into Rust (`src/wickentry/retune/`, a table beside `ladder-tables`).
7. `mae_bps` of the fills dump → add the excursion measured from the fill print itself (or say in `book-schema.md` that it starts after the latency).

## Development

- **What works:** his sentence is right about the mechanism — the fill is followed by a burst that is over in 5 – 8 s for 90 – 95 % of lots, and a stop armed inside it is fired by the sweep itself. The breathing window is real and short.
- **What it does not give:** the burst is the deepest point of only a quarter of the lots; a tight stop (X ≤ 2 %) after a grace window of 10 – 60 s still cuts 313 – 1 550 of the 2 851 profitable lots per phase (book J), because the profitable lot's own depth is 1.5 % at the median and 6.1 % at p90.
- **Variants to try next (in the engine, live book):** (a) grace 10 / 30 / 60 s from the last fill + wick-extreme reference + wide X 5 / 7.5 / 10 % — tail insurance, read by the tail and the marked drawdown, with its net price shown; (b) a time rule in place of a price rule: a position that makes a NEW adverse extreme later than N s after its last fill (the wick reference with a small X and a long G is its first form: G 300 s, X 0.5 % stops 877 lots per phase, 164 of them profitable, −1 782 $) — the losing lots are the ones still making extremes after minutes (after 120 s: 80.7 % of losing against 18.0 % of profitable lots, a hindsight label that this rule turns into a signal); (c) G per coin: the coins' median times span 0 – 574 s (quartiles 12 / 27 / 84 s); (d) the depth tail as a coin question: five coins hold 47.6 % of the deepest decile, so the liquidity labels (В-352) and a per-coin size may remove the tail at a lower price than a stop; (e) the outsider stays alive: no stop, a cap on the lots of one coin — the ladder's own `cap` axis of run K; (f) shorts breathe longer than longs (median 30.6 against 12.0 s): a side-specific G.
- **Not checked:** the marked drawdown and margin of a stopped book; the live book (slots freed, re-entries); slip and latency of the stop fill; months before October; a stop on the MACD-exit host cells (only the OFF books were read); the month split of the stop grid.
