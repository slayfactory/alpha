# TK-1125 verifier: the registered distance run (PS-1465), gates (b), (c) and the distance of D6 and D7 (22.12.2026)

Object: `/data/tk1125/keep-distance/prereg/p{0,250,500,750}`, 14 cells, binary e686f0a6 (md5 checked by `run-prereg.sh`), rc 0 four times. LYN out. Stored tables only, no pass over the tape, no engine run. **Result: gates (b) and (c) hold; no lot of D6 or D7 whose distance is known was filled nearer than 1 %. Gate (d), the real book, is not judged here.** No dollar of a cell is quoted.

The cell files were written at 05:17:32 UTC and the run began at 05:17:44; PS-1465 is stamped 05:17 (09:17 +04) and `run-prereg.sh` names it.

## 1. Distance of every lot from the price the key looks at
The price was rebuilt from the critic's table of the stored lots (`dist.pkl`): all lots of one coin, grid and second share the last print before the edge (8 920 seconds), all lots of one print share the price of 200 ms before (8 936 prints); where several lots give it, they agree every time.

| cell | the price | lots | known | nearer than 1 % | smallest |
|---|---|---|---|---|---|
| D6 (6106, `kw=e`) | last print before the second's edge | 12 378 | 12 153 = 98.2 % | **0** | 1.0000 % |
| D7 (6107, `kl=1`) | 200 ms before the fill | 11 051 | 9 651 = 87.3 % | **0** | 1.0001 % |
| D1 (6101) | 200 ms before the fill | 11 023 | 10 641 = 96.5 % | 0 | 1.0001 % |
| control: D0 by the edge | | 19 679 | 19 663 | 7 589 | 0.1153 % |
| control: D6 by the 200 ms | | 12 378 | 12 184 | 2 182 | −0.7731 % |

The controls show that the check can fail and that D6 is a different rule from D1.

**D7, the level of the second before.** The 9 114 lots filled later than 200 ms after the edge: where this second's level is known (9 101) it is the lot's level in all 9 101. The 1 937 lots of the first 200 ms: where the level of the second before is known (17) it is the lot's level in all 17; of the 807 with this second's level known, 315 stand at another one, so the new level was not in the book yet. In the first 200 ms the distance is known for 1 451 of 1 937 lots, later for 8 200 of 9 114, 0 nearer in both.

Not known: 225 lots of D6 and 1 400 of D7 have no stored twin at that second or print. For them there is only the reading of `keep.rs`: both keys use earlier prints alone.

## 2. Gate (b): D9 and D10 against the scan's lots
| cell | grid | scan lots | missed | found | on a rung spent by the stop | their stored $ | found, spent rungs apart |
|---|---|---|---|---|---|---|---|
| D9 (6109) | **250** | 4 897 | 106 | 97.8 % | 106 | −162 | 100 % |
| | **750** | 4 860 | 75 | 98.5 % | 75 | −13 | 100 % |
| | 0 | 4 739 | 96 | 98.0 % | 96 | −134 | 100 % |
| | 500 | 5 037 | 154 | 96.9 % | 154 | +351 | 100 % |
| D10 (6110) | **250** | 2 558 | 66 | 97.4 % | 66 | −79 | 100 % |
| | **750** | 2 577 | 41 | 98.4 % | 40 | −156 (all 41) | 99.96 % |
| | 0 | 2 530 | 56 | 97.8 % | 56 | −68 | 100 % |
| | 500 | 2 669 | 112 | 95.8 % | 112 | +316 | 100 % |

**Met on 250 and 750 for both cells, with the spent rungs apart and also with them.** The dollars are the stored ones of the scan's lots, model price. No rung was filled again after a stop in the same window (0 of 749 stops in D9, 0 of 663 in D10).
The one other miss: ARIAUSDT sell, rung 3, 0.13, grid 750, t 1793618143403. The price of 200 ms before stood at exactly 1.0 % (0.1287): most likely the rounding of a tie; D1 lacks it too, D0, D6 and D9 have it.

## 3. Gate (c)
Exits by a stop: **0 in 6100 – 6108 and 6111 – 6113 on all four grids**; only netting and the MACD break occur. Stops only in 6109 (749) and 6110 (663). `endlots.tsv` has only its header on all four grids: no lot ended by the end of the tape.

## 4. D14 against D11
The same 15 904 entries, one for one. The exit time differs in **9 516** lots: 9 509 later in D14, 7 earlier (IDOL, BULLA, BEAT, AKE; four positions, cause not looked for). So D14 is a different exit and the equal lot counts are right.

## What the reading still needs
- Gate (d): unknown books ≤ 5 %.
- The points 3, 4 and 7 of `tk1125-verifier-2026-12-22-blow-amend.md`: the way back and the avalanches for D6, the ten worst trades for D11 and D14.
- With `kl=1` the post-only test takes the price at the edge, not at edge + 200 ms: a false fill is possible in D7 in rare cases; not counted.

Scope vs owner words: «возможно кстати причина в наивности выставления лимиток» - the run changes only when a limit stands, and the distance holds in the lots; «стоп 5% нигде не может быть» - no stop in any cell but the two controls
Speed first: stored tables, seconds a count. The engine took 117 / 165 / 143 / 119 s a grid, 9 min in all against the 3 min of the protocol's § 6.
