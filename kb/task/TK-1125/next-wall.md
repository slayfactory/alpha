# TK-1125, H-543 step T5 and H-551: can an order stand at the NEXT wall (a blind count)

25.12.2026, measured. No money, no fill. Owner: «возможно ускорение марк прайса это и есть наш взлом?» · «как взять палку ближе к ее концу, иссяканию ее инерции» · «доделываем марк и прогоняем все необходимые гипотезы».

## Word: too rare — 0 coin-days
**At the first print within 2 % of the wall the exchange's own rows foretell no next step: 0 of 160 events.** Bar set before the run: 40 coin-days with a known step of 0.5 %+, 10 ms+ left, coming in 90 of 100. From 0 in 2.6 months no number of months gives 40.
Why: the decision falls a median 11 ms after the blow starts (90th: 530 ms); the last received row was stamped before the stick. Its mark stood within ±0.3 % in 144 of 160, 1 - 3 % the stick's way in 4, at 3 % in none (independent count).

## Events
3 970 blows of 5 %+, 1.10 - 18.12, 3 797 never within 2 % of the wall, 13 in the last half hour before a delisting (LYNUSDT: none in the list) -> **160 events, 99 coins, 142 coin-days**. 73 of the 75 at the wall (8 %+) are in; 2 fell in a delisting half hour.
Wall = mark row x (1 ± bound); prints = the stick's own aggressors; decision = that print + 4 ms; known = rows stamped 95 ms or more before it.
Time from the decision to the next row's stamp, 10/50/90: -5 / 370 / 751 ms; under 10 ms in 19 of 160.

## What the next row did, the stick's way (% of rows; step in %)
| known at the decision | events / coin-days (10 ms+) | next row: that way / x+ | median (10/90) | two rows x+ |
|---|---|---|---|---|
| (a) cap's catch-up, any size | 0 / 0 | - | - | - |
| (b) index row at 5.000 % | 0 / 0 | - | - | - |
| (c) futures expect 0.3 % or 0.5 % + (x = 0.5) | 8 / 8 (8) | 100 / 75 | 1.71 (0.18 / 3.00) | 100 |
| (c) futures expect 1 % + (x = 1) | 5 / 5 (5) | 100 / 20 | 0.72 (0.06 / 3.00) | 60 |
| (c) futures expect 2 % + | 0 / 0 | - | - | - |
| every event, x = 0.5 | 160 / 142 (141) | 59 / 26 | 0.03 (-0.04 / 2.61) | 70 |
| at the wall (the 75), x = 0.5 | 73 / 70 (68) | 60 / 27 | 0.08 (-0.02 / 2.13) | 74 |
| every event, x = 1 / 2 | 160 / 142 (141) | 59 / 18, 12 | same | 52, 43 |

(c) is F2's formula (our weight x the futures' move of the gap): speaks on 78 events, the stick's way in 29, 0.3 % + in 8; no band; it reached its own expected size in 4 of 8. 523 / 583 / 752 ms left.

## What came at the wall (10 s)
No event had a known step, so «reached the new wall» is empty. Without one: **went 0.5 % past the present wall 29 of 100 [23; 37]** (47 of 160, 142 coin-days); with 10 ms+ left 29 [22; 37] (41 of 141); at the wall 47 [36; 58] (34 of 73, 70 coin-days).

## H-551: after an index row of exactly 5.000 % (all stored rows, 82.8 M, 523 coins)
| rows | coins / coin-days | next index step same way, % | median (10/90) | next mark step same way, % |
|---|---|---|---|---|
| all 1 689 | 111 / 236 | **75** [72; 77] | 5.00 (-0.00 / 9.75) | 60 [54; 68] |
| not told by the cap's rule, 1 301 | 30 / 72 | 76 [74; 79] | 5.00 (-0.00 / 9.75) | 49 [45; 54] |
| without PUMPBTC (882) and GUA (365), 442 | 109 / 202 | 69 [65; 74] | 1.16 (-0.09 / 5.00) | 89 [85; 93] |

Chains of 2+ rows: 2: 189, 3: 58, 4: 17, 5: 12, 6 - 9: 7. 46 rows cut before a delisting. The study's 633 rows are the first store alone (recounted: 633); the second adds 1 102 rows on 4 coins, 1 093 of them PUMPBTC and GUA.

## Attack
- **Chosen by what came later: yes.** A blow is 5 %+ by its later extreme; touches that did not grow into one are not here. This flatters every «came» share; it does not make the zero of (a) and (b).
- **The moment is the brief's:** the first touch. A second decision (the next row has arrived, the price still at the wall) is NOT counted; two rows move 0.5 %+ in 70 of 100.
- The index's 5 % at the decision is zero of 160 too: H-551 lives in rows, not in the first touch of a blow.

## Not checked
The second decision moment; the 1 % cap of the protected mode; rows outside the stored hours (near blows and walls); (c) is silent without a known weight above 0 and was tried at one lead (950 ms), not checked by hand.

## Next
What stands: the mark does move after (two rows 0.5 %+ in 70 of 100, hindsight on the blow). Missing: knowing it at the touch. Try: the decision again at each received row while the price is at the wall; the spot venues in place of our futures (`mark-spot.md`: 0.30 of a step).

## Reproduce
`BIN_NAME=alpha-look bash tools/p42/build-srv.sh /data/tk1125/nextwall/alpha-look build`; on srv `sh /data/tk1125/nextwall/next_wall.sh` (40 s, 2.4 GB; inputs in the script, mark rows in `/dev/shm/tk1125-mark`, `-mev-mark`). Reader `looks/src/nextwall*`. Tables `next-wall/`: `words.txt`, `table3.tsv`, `events.tsv`, `hand.txt` (3 events by `tools/p42/tk1125/next_wall_hand.py`, the exchange's aggTrades: 0 differences).
