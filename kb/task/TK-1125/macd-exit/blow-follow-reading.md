# TK-1125: the entry WITH the blow — reading of PS-1473, step 1

Written 22.12.2026. Protocol `blow-follow-prereg.md` (PS-1473), H-486. Srv `/data/tk1125/blow-follow/run/p{0,500}` (222 cells, engine md5 8d25411b…), tables `/data/tk1125/follow-read/step1/` (`cells.tsv` md5 29587eda…, `book risk --fills-only`, binary 45fae053…, branch `t3/tk1125-follow-read`, not reviewed yet; the critic's raw recount: 443 of 444 sides within 5 $). Days 1 Oct – 18 Dec 2026, LYNUSDT out, sum of two grids / 2, size from a risk of 5 $, one deposit of 500 $. **Model price, which is too good for this entry** (the real book is 0.10 – 0.19 % dearer). Critic: `docs/research/reviews/tk1125-critic-2026-12-22-blow-follow-reading.md`, FIX, the refusal stands, its 6 edits are in.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+».

## 1. Gates
(a) the engine, off = byte-equal, and the gate counts: verifier LAND on 9325d7e3d. (b) 0 fills later than 1 s after the order, 0 before it, 0 without an order, 385 609 lots. (c) mean loss of a stopped lot at a 1 % stop 1.12 – 1.15 % with fees: the words «стоп 1 %» stand. (d) `o1` 272 trades a grid, above the floor of 150; filled behind the extreme: `n` 54 %, `a1` 46 %, `o1` 5 %. Bounce to break, median: `a1` 1.2 s, `o1` 2.0 s.

## 2. The main cells: refuted, all six sides

| | side | trades | $ [95 %] | R a trade [95 %] | 2.8 SE | wins | win / loss | 3 R and more |
|---|---|---|---|---|---|---|---|---|
| MAIN 1 `be4-a1-s1-r12` | long | 287 | −527 [−760..−302] | −0.37 [−0.53..−0.21] | 0.23 | 25 % | 1.30 | 3 % |
| | short | 274 | −411 [−624..−216] | −0.30 [−0.46..−0.16] | 0.21 | 28 % | 1.22 | 2 % |
| MAIN 2 `be4-n-s1-r12` | long | 807 | −1 518 [−2 015..−1 037] | −0.38 [−0.50..−0.26] | 0.17 | 26 % | 1.11 | 2 % |
| | short | 792 | −1 145 [−1 520..−808] | −0.29 [−0.38..−0.20] | 0.13 | 30 % | 1.22 | 3 % |
| MAIN 3 `be4-o1-s1-r12` | long | 144 | −221 [−461..72] | −0.31 [−0.64..0.10] | 0.52 | 22 % | 1.91 | 3 % |
| | short | 128 | −159 [−290..−22] | −0.25 [−0.45..−0.03] | 0.30 | 36 % | 1.02 | 2 % |

The upper end of every band is below +0.2 R at a price that is too good: label 0, «refuted for this cell», six times. No side goes to step 2; the real book is not walked.

## 3. The map
- **0 of 444 sides (222 cells, long and short) end above zero** (one answer, not 444: three nested lists of blows on two sides, through eight forms, three stops, three exits); 18 bands touch zero; the upper end reaches +0.2 R once (`be4-o1-s0.5-e12` long, 143 trades, −0.48 [−1.09..0.47]).
- The loss is 0.13 – 1.40 % of the planned lot a trade, the medians by form, size and stop 0.32 – 0.44 %.
- **Direction or costs** (critic's recount from real quotes at our own moments, 97 – 100 % of the lots known). Costs are about 0.33 % a trade: spread, depth, fees. On longs the direction itself is against us and the costs are 60 – 70 % of the loss; on shorts the costs are all of it. The other side of the same moments does not earn either:

| main cell | side | middle to middle | with the blow, walked | the other side, walked |
|---|---|---|---|---|
| `n` | long | −0.23 %, −913 [−1 338..−495] | −0.56 % | −0.09 %, −338 [−871..153] |
| | short | −0.01 %, −20 [−451..453] | −0.35 % | −0.33 %, −1 270 [−2 099..−564] |
| `a1` | long | −0.16 %, −228 [−400..−20] | −0.48 % | −0.16 %, −234 [−549..13] |
| | short | −0.07 %, −100 [−276..61] | −0.41 % | −0.25 %, −339 [−556..−132] |
| `o1` | long | −0.14 %, −97 [−342..227] | −0.47 % | −0.21 %, −151 [−559..115] |
| | short | −0.02 %, −15 [−163..174] | −0.39 % | −0.33 %, −206 [−495..−13] |

- **Not the exit:** targets of 1, 2 and 3 % against a stop of 1 %, held up to an hour, lose 0.8 – 2.4 $ a trade in all 18 lines (+1 % before −1 % comes in 32 – 45 %, even is 50 %).
- The best share of wins is 40 %; nothing near 90 %. 2 – 3 % of the trades make 3 R or more; the thesis needs «few wins, each several times the risk», here a win is 1.0 – 1.9 losses.
- **Later is better:** with 150 and 300 ms instead of 50 the loss of `n` long goes from −0.38 to −0.20 and −0.12 R (+1 145 $ [699..1 627] at 300 ms); `a1` +188 [28..353] long, +192 [10..419] short; not visible for `n` short and `o1`. It is a better entry price (0.22 of the 0.28 %), not a better trade: all six stay below zero.
- `r12` against `e12` on the same entries: +0.13 R [0.02..0.25] for `a1`: riding the wave the lot entered in is better than waiting for the next cross; not enough to matter here.

## 4. What it says
- The breaks of the extreme after a bounce (`x`, `a`), the entry at the blow (`n`) and the entry 1 % beyond the extreme (`o1`) all lose. MAIN 3 had the best stored count behind it (71 % go on by 1 % beyond the extreme): it was an upper bound of a price path, and a stop, the taker's price and the exit eat it.
- H-486 is answered on these days for blows of 3 – 6 % in one second with stops of 0.5 – 2 %. A longer hold with fixed targets is answered too (§ 3). Not asked: **coins outside the list** (at most 25, chosen by the number of their wicks, that is by moves that came back), blows of 8 % and more by themselves, moves of 5 s to minutes, a reason outside the blow (the whole market, a day's extreme, liquidations), a stop behind the last turn.
- The other side of the same moments does not earn either: a market order pays about 0.33 % both ways. The entry against does not live on «the blow ends more often than it goes on» but on a limit that stands at the extreme and pays no spread.

## 5. What follows
No step 2, no cell for the site. The work stays on the entry against: which touches are avalanches (PS-1474), which blow size and window (`blow-map-prereg.md`). Every candidate of the entry against prints how much of its result is the saved 0.33 %.
