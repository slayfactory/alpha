# TK-1125: the pause of the stop — reading of PS-1472

Written 22.12.2026. Protocol `pause-prereg.md` (PS-1472). Srv `/data/tk1125/pause/`: `walk.tsv` md5 97acfe9f… (65 108 lots), `read/levels.tsv`, `read/beyond.tsv`, `split.txt` (side table, script `tools/p42/tk1125/pause_split.py`). Days 1 Oct – 18 Dec 2026, seen hundreds of times. $ on the real book, sum of four grids / 4, one 500 $ deposit. Critic: `docs/research/reviews/tk1125-critic-2026-12-22-pause-reading.md`, FIX, its 9 edits are in.

Owner: «очень короткий, без стопа, чтобы дышал импульс» · «за импульсный хай от которого лимитки» · «запрещено пользоваться пересидкой как взломом системы».

## 1. Gates
(a) `none` = row 299: 397 of 397 lots a grid equal. `a1-p0` = row 167 but for 8 lots a grid of an opposite fill (named in the protocol) and 4 – 7 lots with another **label** of the same exit (30 against 36, same ms, same price). My script first compared the label too and stopped the reading; it now compares time and price and counts the label (deviation, before any $ was read). (h) `q0.25` = X3: all equal. (d) 0 stops inside a pause. (g) 6 second lots. (c) unknown books 32 of about 390 lots in four grids together (8 a grid, 2 %).
(e) 14 lots a grid over four stop sizes (6 at 1 %) look untouched by `mae` and are stopped in the T = 0 cells only: `mae` and with it МПУ on every page leave out about the first 50 ms after the fill; the stop does not.
**Two kinds of bot.** 50 of 255 stops a grid (22 long, 28 short) are touched 0 – 4 ms after the fill, by the rest of the very sweep that filled us; they cost 117 and 151 $, the same lots without a stop −9 and −1. A bot that watches the tape and sells at the market does what the engine does (100 ms later). A stop **order** sent after the fill cannot stand there yet: its row is `a1-p0.05`.
**One trade by name:** 1000000BOBUSDT, 5 Oct 08:43, long, −22 %, −111 $ in two of four grids, on a book frozen for 11 minutes (a model price): it takes 56 $ from every long row whose worst loss is 22.3 %.

## 2. The two questions: not visible

| | side | diff, $ [95 %] | 2.8 SE | at 5 $ a mean stop |
|---|---|---|---|---|
| MAIN 1 `a1-p1` − `a1-p0` | long | +11 [−188..181] | 261 | +6 [−155..148] |
| | short | +86 [−161..340] | 354 | +1 [−156..160] |
| MAIN 2 `w0.5-p1` − `a1-p0` | long | +140 [−103..422] | 379 | +61 [−132..273] |
| | short | −28 [−404..268] | 486 | −100 [−335..86] |

By the rule: «не видно» four times (one size factor a cell for both sides, as registered). The protocol said it beforehand (+374 and +122 at the very most).

## 3. What the map shows
**A longer pause buys $ with a larger loss.** Shorts, 1 % stop, then the same behind the new extreme:

| cell | $ short | mean / 95 % / worst loss at the stop, % | win / loss | at 5 $ a mean stop |
|---|---|---|---|---|
| `a1-p0` | +219 [14..466] | 1.18 / 2.4 / 5.1 | 1.85 | +182 |
| `a1-p0.05` | +338 [112..594] | 1.21 / 2.4 / 5.6 | 1.94 | **+275** |
| `a1-p0.25` | +328 [99..582] | 1.33 / 2.8 / 5.5 | 1.93 | +244 |
| `a1-p1` | +305 [−9..641] | 1.70 / 4.1 / 9.7 | 1.59 | +172 |
| `a1-p3` | +281 [−163..650] | 2.42 / 8.5 / 14.2 | 1.10 | +107 |
| `w0.5-p0.25` | +226 [−39..522] | 1.62 / 4.5 / 5.9 | 1.56 | +137 |
| `w0.5-p1` | +191 [−111..500] | 2.31 / 5.9 / 13.4 | 1.16 | +74 |
| `w1-p3` | +414 [64..712] | 3.57 / 9.1 / 11.3 | 0.91 | +113 |
| no stop | +591 [217..943] | – | 0.82 | – |

- At one risk every pause of a second or more earns less on shorts than the stop awake at once. Two rows go the other way, 0.05 and 0.25 s. `a1-p0.05` − `a1-p0` on shorts is +119 $ [13..275] (2.8 SE 190, widened across 0), +105 of it from the touches of 0 – 4 ms, +112 of it in December; longs +21 [−16..58]. It is one of 4 differences of 72 whose plain band lies above 0; chance alone gives about 2.
- **The largest rows are the ones that hardly have a stop**: `w1-p3` +847, `w0.5-p3` +750, `w0.3-p3` +716 for both sides; their win / loss is 0.95 – 1.01 and the worst losses 10 %. That is waiting, not breathing; not offered (В-363, В-368).
- Behind the new extreme (`w`) with a short pause is worse than 1 % from the entry at every S: at 0.1 % and 0.3 % the stop stands inside the bounce and throws out winners (trades that never went 1 % against us: 549 and 681 against 914 $ on shorts).
- **The thesis is half right.** Of the trades that touch −1 % within the first second about half are back above it when the stop wakes; the others are sold lower, and that eats it:

| pause 1 s | touched | above −1 % at the wake | gain of those | of the rest | loss of the rest, at once → after the pause |
|---|---|---|---|---|---|
| long | 84 | 47 % (39 – 59) | +144 $ | −127 $ | 1.57 → 2.16 % |
| short | 89 | 56 % (48 – 68) | +272 $ | −193 $ | 1.31 → 2.31 % |

  144 and 272 $ are what a mark that tells them apart could keep (`touch-prereg.md`).
- **Longs:** no cell with a 1 % or 1.5 % stop is off zero with a pause of up to a second or none (−23 … +41; at 2 and 3 s −82 … +158); the long money (+484 without a stop) is made by trades that never touched −1 % (+776) minus touches that no pause saves.

## 4. The stop as a share of the blow holds on shorts

| share of the blow | short, $ | wide band | wins | win / loss | long, $ |
|---|---|---|---|---|---|
| 0.15 | +181 [−3..381] | [−107..469] | 43 % | 1.79 | −56 |
| 0.20 | +240 [63..428] | [−33..513] | 46 % | 1.65 | +108 |
| **0.25** | +313 [134..514] | [34..592] | 52 % | 1.53 | +88 |
| 0.30 | +243 [105..400] | [28..459] | 52 % | 1.43 | +48 |

The rule of the protocol (0.2 and 0.3 above 0 on shorts, win / loss ≥ 1.3) is met: X3 keeps its mark. Mean loss at the stop 1.4 – 1.9 %, worst 5 – 7 %, sized to about 5 $.
**One plateau of the same trades, not four confirmations:** of 209 shorts a grid 76 are stopped in none of the four, 94 in all; 38 make the difference. The neighbours say the fraction is not finely tuned; they add no evidence that it earns.

| short | Oct / Nov / Dec, $ | three best coins | without the ten best blows |
|---|---|---|---|
| 0.15 | +100 / +29 / +46 | 96 % | −77 |
| 0.20 | +115 / +78 / +48 | 83 % | −7 |
| 0.25 | +132 / +122 / +46 | 63 % (AGTUSDT 35 %) | +77 |
| 0.30 | +103 / +107 / +37 | 58 % | +56 |

**It is not the only form.** Shorts with a plain 1.5 % stop and 0.05 s: +387 [182..633], widened [39..734], ratio 1.57; with 0.25 s: +368, widened from +16, 1.53. At 5 $ a mean stop nothing is told apart: X3 +283, `a1-p0.05` +275, `a1.5-p0.05` +222; X3 minus them +7 [−163..169] and +61 [−50..170].
No long row with a win / loss above 1.1 is off zero; the long rows above 0 are the ones that sleep 3 s behind the new extreme (`w1-p3` +433 [25..903], ratio 1.0): waiting.

## 5. What follows
- The pause goes into the list of what was tried: neither helps nor hurts visibly; spec v6 keeps the stop awake at once.
- Shorts: three candidate rows, on days that chose them: the stop at 0.25 of the blow, 1.5 % standing 0.05 s after the fill, 1.5 % after 0.25 s. The spec must say which bot it means, one that watches the tape or a stop order at the exchange (about 50 ms late).
- The open question is unchanged: what tells the trade that comes back from the avalanche **at the touch** (`touch-prereg.md`).
