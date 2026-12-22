# TK-1125: the map of the blow — reading of PS-1476

Written 22.12.2026. Protocol `blow-map-prereg.md` (PS-1476). Srv `/data/tk1125/blow-map/run/p{0,250,500,750}` (64 cells, engine md5 ab7af90e…), tables `/data/tk1125/map-read/out/` (md5s and gates in `../map-tables.md`, branch `t3/tk1125-map-read`). Days 1 Oct – 18 Dec 2026, seen; LYNUSDT out; sum of four grids / 4; one deposit of 500 $ a cell; **real price from the stored books** where the walk has it (95.6 – 99.3 % of the lots), elsewhere the model minus 0.17 / 0.30 $ a trade. The code is not reviewed yet. Critic: `docs/research/reviews/tk1125-critic-2026-12-22-blow-map-reading.md`, FIX, both labels stand, its 8 edits are in.

Owner: «Почему именно 4% за одну секунду?»

## 1. Gates
All fills have their order (123 758 lots, 0 misses); the centre equals the rows of PS-1471 and PS-1472 (times and prices on four grids, 386 trades, +400 $ at the real price); 64 cells a grid. The six `be8` cells have 22 – 34 trades a grid and side: too few, printed only.

## 2. The two main questions

| | side | trades a grid | $ [95 %] | $ a trade | R [95 %] | wins | win / loss |
|---|---|---|---|---|---|---|---|
| MAIN 1: own trades of the eight neighbours | long | 162 | −21 [−237..213] | −0.13 | −0.02 [−0.35..0.32] | 38 % | 1.55 |
| | **short** | 147 | **−308 [−505..−130]** | −2.10 | −0.46 [−0.76..−0.20] | 23 % | 1.59 |
| MAIN 2: under 4 % in 1 s, 4 % in 2 s | long | 58 | −17 [−140..109] | −0.29 | −0.16 [−0.66..0.32] | 35 % | 1.71 |
| | short | 37 | −54 [−132..15] | −1.47 | −0.29 [−0.72..0.08] | 25 % | 1.86 |
| the centre, whole | long | 183 | +87 [−102..305] | 0.48 | 0.10 [−0.11..0.35] | 43 % | 1.51 |
| | short | 203 | +313 [134..514] | 1.54 | 0.34 [0.15..0.55] | 52 % | 1.48 |

The mean of the eight neighbours as whole cells is +73 long / +78 short: positive, and entirely the centre's own trades. The three shorts' months are all below zero (−131 / −115 / −61).

**Labels by the four answers:**
- **Shorts: (iii) «меньшие удары теряют: граница настоящая».** X3 stays. The words of the protocol say «меньшие и медленные»; «slower» is not shown: MAIN 2 is across zero on both sides, and 12 of the 146 own shorts are blows of 4 % whose centre order died with the wave (without them −266 [−426..−106]).
- **Longs: (ii) «4 % — нижний порог, не пик; о меньших ударах не видно».** Across zero, while 5 % and more is above it.

- **The 60 s cut helps «own», it does not make it.** It looks ahead: a small blow that grows into a 4 % blow loses, then the centre fills and the trade is struck out. Without the look ahead (all trades under 4 % when the order stands): short **−402 $ [−641..−190]** on 180, long **−176 $ [−432..68]** on 185. From the other side centre trades without a neighbour are as good as the rest.
- Under the wide stop 3 – 4 % loses too, not visibly (short −179 [−429..86], long −285 [−762..123]).

## 3. The rings: size carries it, by steps

$ a trade (R) at the real price, by the largest move within one second known when the order stands (50 ms after the bounce print). First number: source `q-be2.5-w1000-bb2`; after the dot: the union of the 1 s cells:

| size | long | short |
|---|---|---|
| 2.5 – 3 % | −1.69 (−0.45) · −0.79 | −2.21 (−0.58) · −1.54 |
| 3 – 4 % | −1.67 (−0.40) · −0.13 | −1.89 (−0.44) · −1.73 |
| 4 – 5 % | −0.81 (−0.18) · −0.49 | +0.20 (0.03) · +0.98 |
| 5 – 6 % | +2.19 (0.44) · +2.47 | +1.32 (0.26) · +2.66 |
| 6 – 8 % | +1.57 (0.31) · +0.49 | +0.98 (0.20) · +0.83 |
| 8 % and more | +0.42 (0.08) · +0.64 | +1.27 (0.25) · +1.50 |

- The sign turns at 4 % for shorts (4 – 5 % inside the centre: +91 $ on 87 trades) and between 4 and 5 % for longs (−54 $ on 73). 5 % and more against 4 – 5 % is **not visible** on either side: +0.86 $ a trade [−2.11..3.45] short, +2.03 [−0.35..4.26] long. Below it the bands of the shorts lie under zero (3 – 4 %: −163 [−288..−35]); above it no step goes back under zero on either side. It does not rise further with the size.
- **5 % and more inside the centre:** both sides +363 $ [125..646] on 226 trades, R 0.33 [0.12..0.58], wins 52 %, win / loss 1.56; long +141 [20..273] (110 trades, R 0.27), short +222 [66..415] (116 trades, R 0.38). It is 91 % of the centre's money on 59 % of its trades. This is the first line of the longs whose own band is above zero; it was chosen after the bank's look, so it is a direction, not a finding.
- For a reader with 500 $: 2.9 trades a day, average size about 270 $, 51 of 79 days have a trade and 31 of them end in plus, drawdown 37 – 45 $, worst trade −14.5 $. **Months +243 / +58 / +62: two thirds is October.** Without the ten best blows +144 $.
- **The cell that asks for 5 %** (`q-be5-w1000-bb2`) is the same thing: 109 of the 116 shorts are the very same fills; both sides +338 [95..607] on 267 trades against +363 [119..632] on 226, difference −25 [−93..50]. The split by side differs (short +94, long +244), not visibly. Half of the shorts' gap are 24 more trades (−59 $), mostly after a fill of the centre under 5 % on the same rise.
- As a rule the line needs the sentence «one order a blow; under 5 % at the bounce print the blow is dropped for the minute»: else a new order stands at 5 %, and that is the cell.

## 4. The rings of time
At 4 %, by the shortest window: 0.25 s long +21, **short +134 [−7..295]**; every slower ring of the shorts is below zero (−36, −12, −64 [−119..−14], −44), the longs about zero. Read with care: the source is the 5 s cell, which arms earlier and is itself −23 on the shorts, while `q-be4-w250` alone is +180 on 166 trades and the centre +313 on 203. What the 5 s window changes on the shorts, −336 $ (critic's pairs): another order on the same blow, 0.5 s earlier, 24 trades −112 [−231..−11]; new trades, mostly slower than 4 % in 1 s, 66 trades −85; centre trades lost because an earlier blow holds the minute, 32 trades −80; the same order with a wider stop and a smaller size, 147 trades −60. On the longs the other orders are better. The 2 s cell is not worse (long +163 against +87, short +167 against +313); between 0.25, 0.5 and 1 s nothing is separated.

## 5. The map
No cell is better than X3 (every widened difference reaches zero), and no cell has its own widened band above zero, X3 included (short [−23..648] over 128 rows). No new candidate, and by this protocol's bar **X3 is not one either: the base of the search.** Its band crosses zero over 128 rows (over 41 rows it was [34..592]: only the count of rows changed) and its four direct neighbours lose on their own trades (−190, −28, −36, −76). `a` (stop 1.5 %) shows the same picture: shorts 4 % / 0.5 – 1 s +466 / +386, 5 % +92 … +120, small blows worse.

## 6. What it says
- «Почему именно 4 % за одну секунду?»: the 4 came from a scan, not from a reason. Measured now: under 4 % the entry loses on the shorts and is no better than zero on the longs; 5 % and more is in plus on both, as a direction found on these days; 4 – 5 % is grey for longs and pays a little for shorts. One second is not special: 0.25 – 2 s are not separated, 5 s is worse for shorts.
- The money sits in large, sudden moves. Smaller blows do not give more trades that pay; they give more trades that lose.

## 7. What follows
1. «5 % and more» on coins that were never in the list, both sides together as the main number (`blow-elsewhere-prereg.md`): the days are seen, the coins are not.
2. A blow that grows after the fill is the avalanche: 2.5 – 4 % blows that later became 4 % cost 12.77 (long) and 2.37 $ (short) a trade. The same count for 4 → 5 and 5 → 6 %.
3. A larger blow replaces a smaller one inside the minute (22 shorts and 27 longs of the centre are lost to it in the 5 s cell).
4. The blow in the coin's own measure (its size over the mean minute range of the hour before).
