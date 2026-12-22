# TK-1125: the pause of the stop — reading of PS-1472

Written 22.12.2026. Protocol `pause-prereg.md` (PS-1472). Srv `/data/tk1125/pause/`: `walk.tsv` md5 97acfe9f… (65 108 lots), `read/levels.tsv`, `read/beyond.tsv`, `split.txt` (side table, script `tools/p42/tk1125/pause_split.py`). Days 1 Oct – 18 Dec 2026, seen hundreds of times. $ on the real book, sum of four grids / 4, one 500 $ deposit. **Not reviewed yet.**

Owner: «очень короткий, без стопа, чтобы дышал импульс» · «за импульсный хай от которого лимитки» · «запрещено пользоваться пересидкой как взломом системы».

## 1. Gates
(a) `none` = row 299: 397 of 397 lots a grid equal. `a1-p0` = row 167 but for 8 lots a grid of an opposite fill (named in the protocol) and 4 – 7 lots with another **label** of the same exit (30 against 36, same ms, same price). My script first compared the label too and stopped the reading; it now compares time and price and counts the label (deviation, before any $ was read). (h) `q0.25` = X3: all equal. (d) 0 stops inside a pause. (g) 6 second lots. (c) unknown books 32 of about 390 lots in four grids together (8 a grid, 2 %).
(e) 14 lots a grid look untouched by `mae` and are stopped in the T = 0 cells only: the stop is hit by the rest of the very sweep that filled us, within 4 ms of the fill, and the engine's `mae` starts when the order would arrive. So МПУ on every page leaves out the first ms: 6 of 397 lots at 1 %. The stop itself is right.

## 2. The two questions: not visible

| | side | diff, $ [95 %] | 2.8 SE | at 5 $ a mean stop |
|---|---|---|---|---|
| MAIN 1 `a1-p1` − `a1-p0` | long | +11 [−188..181] | 261 | +6 |
| | short | +86 [−161..340] | 354 | −10 |
| MAIN 2 `w0.5-p1` − `a1-p0` | long | +140 [−103..422] | 379 | +62 |
| | short | −28 [−404..268] | 486 | −108 |

By the rule: «не видно» four times; on shorts the two sizes disagree in sign for MAIN 1. The protocol said it beforehand (+374 and +122 at the very most).

## 3. What the map shows
**A longer pause buys $ with a larger loss.** Shorts, 1 % stop, then the same behind the new extreme:

| cell | $ short | mean / 95 % / worst loss at the stop, % | win / loss | at 5 $ a mean stop |
|---|---|---|---|---|
| `a1-p0` | +219 [14..466] | 1.18 / 2.4 / 5.1 | 1.85 | +182 |
| `a1-p0.25` | +328 [99..582] | 1.33 / 2.8 / 5.5 | 1.93 | +244 |
| `a1-p1` | +305 [−9..641] | 1.70 / 4.1 / 9.7 | 1.59 | +172 |
| `a1-p3` | +281 [−163..650] | 2.42 / 8.5 / 14.2 | 1.10 | +107 |
| `w0.5-p0.25` | +226 [−39..522] | 1.62 / 4.5 / 5.9 | 1.56 | +137 |
| `w0.5-p1` | +191 [−111..500] | 2.31 / 5.9 / 13.4 | 1.16 | +74 |
| `w1-p3` | +414 [64..712] | 3.57 / 9.1 / 11.3 | 0.91 | +113 |
| no stop | +591 [217..943] | – | 0.82 | – |

- At one risk every pause of a second or more earns less on shorts than the stop awake at once. The one row that goes the other way is a quarter of a second (+62 $, inside the noise: 2.8 SE of the raw difference 235).
- **The largest rows are the ones that hardly have a stop**: `w1-p3` +847, `w0.5-p3` +750, `w0.3-p3` +716 for both sides; their win / loss is 0.95 – 1.01 and the worst losses 10 %. That is waiting, not breathing; not offered (В-363, В-368).
- Behind the new extreme (`w`) with a short pause is worse than 1 % from the entry at every S: at 0.1 % and 0.3 % the stop stands inside the bounce and throws out winners (trades that never went 1 % against us: 549 and 681 against 914 $ on shorts).
- **Where the losses are:** the touches of the first 50 ms cost shorts 218 $ with the stop at once and 170 – 224 with any pause up to a second; the touches of the first second 299 against 240 – 345. The price that has gone 1 % in the first second does not come back within the pause: the pause only sells it lower. The thesis («the burst runs on for a moment and turns») is not what these trades do.
- **Longs:** no cell with a 1 % or 1.5 % stop is off zero with a pause of up to a second or none (−23 … +41; at 2 and 3 s −82 … +158); the long money (+484 without a stop) is made by trades that never touched −1 % (+776) minus touches that no pause saves.

## 4. The stop as a share of the blow holds on shorts

| share of the blow | short, $ | wide band | wins | win / loss | long, $ |
|---|---|---|---|---|---|
| 0.15 | +181 [−3..381] | [−107..469] | 43 % | 1.79 | −56 |
| 0.20 | +240 [63..428] | [−33..513] | 46 % | 1.65 | +108 |
| **0.25** | +313 [134..514] | [34..592] | 52 % | 1.53 | +88 |
| 0.30 | +243 [105..400] | [28..459] | 52 % | 1.43 | +48 |

The rule of the protocol (0.2 and 0.3 above 0 on shorts, win / loss ≥ 1.3) is met: X3 keeps its mark. Mean loss at the stop 1.4 – 1.9 %, worst 5 – 7 %, sized to about 5 $. At the same real risk it stands above every row of § 3 on shorts (+313 against +244 for the best pause); that difference itself is not tested. No row of this run has a long side off zero.

## 5. What follows
- The pause goes into the list of what was tried: neither helps nor hurts visibly; spec v6 keeps the stop awake at once.
- Shorts: the stop as a share of the blow, 0.2 – 0.3, is the one form that keeps his ratio (≥ 1.4) with a band above 0. It is the candidate row of the search, on days that chose it.
- The open question is unchanged: what tells the trade that comes back from the avalanche **at the touch** (`touch-prereg.md`).
