# TK-1125: the map of the blow — reading of PS-1476

Written 22.12.2026. Protocol `blow-map-prereg.md` (PS-1476). Srv `/data/tk1125/blow-map/run/p{0,250,500,750}` (64 cells, engine md5 ab7af90e…), tables `/data/tk1125/map-read/out/` (md5s and gates in `../map-tables.md`, branch `t3/tk1125-map-read`). Days 1 Oct – 18 Dec 2026, seen; LYNUSDT out; sum of four grids / 4; one deposit of 500 $ a cell; **real price from the stored books** where the walk has it (95.6 – 99.3 % of the lots), elsewhere the model minus 0.17 / 0.30 $ a trade. The code is not reviewed yet. **No critic yet.**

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
- **Shorts: (iii) «меньшие и медленные удары теряют: граница настоящая».** X3 stays.
- **Longs: (ii) «4 % — нижний порог, не пик; о меньших ударах не видно».** Across zero, while 5 % and more is above it.

## 3. The rings: size carries it, by steps

$ a trade (R) at the real price, by the largest move within one second known when the order is sent. First number: source `q-be2.5-w1000-bb2`; after the dot: the union of the 1 s cells:

| size | long | short |
|---|---|---|
| 2.5 – 3 % | −1.69 (−0.45) · −0.79 | −2.21 (−0.58) · −1.54 |
| 3 – 4 % | −1.67 (−0.40) · −0.13 | −1.89 (−0.44) · −1.73 |
| 4 – 5 % | −0.81 (−0.18) · −0.49 | +0.20 (0.03) · +0.98 |
| 5 – 6 % | +2.19 (0.44) · +2.47 | +1.32 (0.26) · +2.66 |
| 6 – 8 % | +1.57 (0.31) · +0.49 | +0.98 (0.20) · +0.83 |
| 8 % and more | +0.42 (0.08) · +0.64 | +1.27 (0.25) · +1.50 |

- The sign turns between 4 and 5 %: for shorts at 4 %, for longs at 5 %. Below it the bands of the shorts lie under zero (3 – 4 %: −163 [−288..−35]); above it no step goes back under zero on either side. It does not rise further with the size.
- **5 % and more inside the centre:** both sides +363 $ [125..646] on 226 trades, R 0.33 [0.12..0.58], wins 52 %, win / loss 1.56; long +141 [20..273] (110 trades, R 0.27), short +222 [66..415] (116 trades, R 0.38). It is 91 % of the centre's money on 59 % of its trades. This is the first line of the longs whose own band is above zero; it was chosen after the bank's look, so it is a direction, not a finding.
- **But the cell that asks for 5 % does not repeat it on the shorts:** `q-be5-w1000-bb2` +94 [−88..288] on 136 trades (scaled bounce +64). On the longs it does: +244 [46..521], 132 trades, R 0.38, win / loss 1.84 (October 189 of 244). A cell of 5 % starts later than the centre on the same fall: it sees another extreme and gets other fills. The mark to test is «the move had reached 5 % when the order is sent» on the centre's own order, not the key `be=5`.

## 4. The rings of time
At 4 %, by the shortest window: 0.25 s long +21, **short +134 [−7..295]**; every slower ring of the shorts is below zero (−36, −12, −64 [−119..−14], −44), the longs about zero. Read with care: the source is the 5 s cell, which arms earlier and is itself −23 on the shorts, while `q-be4-w250` alone is +180 on 166 trades and the centre +313 on 203. So: windows wider than 2 s spoil the entry on the same blows (they arm on an earlier extreme); between 0.25, 0.5 and 1 s nothing is separated.

## 5. The map
No cell is better than X3 (every widened difference reaches zero), and no cell has its own widened band above zero, X3 included (short [−23..648] over 128 rows). No new candidate. `a` (stop 1.5 %) shows the same picture: shorts 4 % / 0.5 – 1 s +466 / +386, 5 % +92 … +120, small blows worse.

## 6. What it says
- «Почему именно 4 % за одну секунду?»: the 4 came from a scan, not from a reason. Measured now: under 4 % the entry loses on both sides, from 5 % on it pays on both; 4 – 5 % is the grey step. One second is not special: 0.25 – 1 s do the same, slower than 2 s is worse.
- The money sits in large, sudden moves. Smaller blows do not give more trades that pay; they give more trades that lose.

## 7. What follows
1. Mark «at least 5 % when the order is sent» on the centre's own orders, both sides, as a registered row on the coins outside the list (`blow-elsewhere`), where these days have not been looked at.
2. The blow in the coin's own measure (its size over the mean minute range of the hour before).
3. The spec: «4 % and more, 0.25 – 1 s», the longs from 5 %.
