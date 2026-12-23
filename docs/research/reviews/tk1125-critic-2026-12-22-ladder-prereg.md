# TK-1125 critic: protocol of the ladder depth and density under the MACD exit (draft 1) - FIX

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/ladder-prereg.md` @ 941a1946c, before registration and run.
Counts: stored lots of cells 4030 / 4034 (srv `/data/tk1125/two-set`) and stored positions of run M-MACD (srv `/data/tk1125/retune-macd/m-macd`), 4 phases, dollars a phase, bands 2.5 - 97.5 % over 3-day blocks (27 blocks), LYNUSDT out. No engine run, only Oct 1 - Dec 18 2026. Everything is on seen days. The check scripts are analysis only and are not kept.
Words: d1 = distance of the first rung in units; reach = distance of the last rung; blow = fills of one coin and side less than 60 s apart.

**Verdict: FIX, 10 items. The idea stands and the run is cheap; the draft misses a run that already answered half of it, and its two labels are decided by counting, not by the market.**

## 0. The main finding: this was already run under a MACD exit
Section 2 says «The MACD exit never met another ladder». It is false. Run M-MACD (`kb/task/TK-1125/retune/result/run-m-macd/result.md`, PS-1443, L-1068, L-1070) ran 84 ladders under four MACD exits on the same days, 2 407 new trials.
My count on its stored positions (exit C1: MACD only, rule R, 2/39/15, stop 0.1 %), 80 geometric ladders against the ladder of our base:

| | count |
|---|---|
| ladders with more dollars than the base ladder | 80 of 80 (Oct 80, Nov 76, Dec 62) |
| own band above 0 / band widened for 80 looks above 0 | 70 / 56 |
| net per 1 000 $ traded above the base, band above 0 | 73 of 80 (base 0.86 $) |
| mean gain at `lr` 1.2 / 1.25, by `ls` | +920 .. +1 530 $ / +630 .. +1 170 $ |
| mean gain at `lr` 1.1, `ls` 0.45 / 0.7 / 0.8 | +2 590 / +2 600 / +2 060 $ on 1.96 / 1.01 / 0.81 of the money traded |

What it does not cover: rule P 6/52/21, re-entry only on a new impulse, the volume cap on fills. There the hosts have no same-side cap and the base ladder has a cap of 10. The new run is worth it for these differences only: it asks «does the known direction survive the present book», not «is there a direction».
The record of that run stands: no single ladder is separable from the best of 84.

## 1. «6+ fills = the loss»: a mark, not a mechanism
The page quotes 4034 but runs 4030. In 4030: 1 - 5 fills +4 532 $ (1 666 positions), 6+ -2 288 $ (55); inside 6+ the fills 1 - 5 give -2 371 and the later ones +84; a cap of 5 gives 2 161 against 2 245.

**The count that decides: bps a lot at the same depth beyond the first fill (cell 4030).**

| price went beyond the first fill by | 1 - 2 fills | 3 - 5 fills | 6+ fills |
|---|---|---|---|
| below 2 % | +57.5 [51 .. 64] | +40.3 [34 .. 46] | +3.3 [-23 .. 23] (4 positions) |
| 2 - 4 % | -53 [-89 .. -21] | +6 [-14 .. 28] | -18 [-50 .. 15] |
| 4 - 8 % | -276 [-363 .. -206] | -120 [-168 .. -64] | -114 [-162 .. -42] |
| over 8 % | -171 (2.5 positions) | -533 [-720 .. -320] | -617 [-755 .. -419] |

- At the same depth a lot in a 6+ position loses no more than a lot in a 3 - 5 position: the bands overlap from 2 % up. The number of fills adds dollars, not a worse price path.
- Positions that went over 4 % lose 4 213 $; only 29 % of them have 6+ fills. The loss sits in the deep blow, and 6+ catches about half of it.
- His count is right as a count («с 5 до 10»: -2 598 $ in 130 positions). It is known only after the blow.
- Concentration: 104 blows a book over all phases, the worst 5 are 46 % of the 6+ loss, the worst 10 are 70 %; 40 of 104 exist in one phase only.
- Not rechecked: AUC 0.60 and the 302 / 353 bps line.

**Is the depth table the cure? The idea yes, the definition no.** «Beyond the first fill» moves with the ladder: a deeper first rung makes the same blow look shallower, and the extreme is read only until the position's own exit. The ruler must not depend on the cell: depth from the live centre at the first fill of the blow, the extreme over all cells and phases, the same blow in the same class for every cell. All columns are stored (`centre`, `p_in`, `mae_bps`). For the base alone:

| depth from the centre | blows | lots a phase | net $ | bps a lot |
|---|---|---|---|---|
| to 4 % | 1 087 | 1 099 | +3 052 | +56.6 |
| 4 - 8 % | 1 087 | 2 053 | +1 809 | +17.8 |
| 8 - 12 % | 210 | 490 | -358 | -14.2 |
| over 12 % | 137 | 335 | -2 259 | -133.6 |

It is a table seen afterwards, never a rule.

## 2. The cells
**What the keys do (`src/wickentry/run.rs:180-199`, `scan.rs:283-305`).**
- Rung i = multiple x unit beyond the running extreme of 120 s (not from the centre). Unit = the largest 1-s range inside the same 120 s. So the first rung is already measured in volatility; no cell is needed for that.
- `lr` = 0: `LAD_WIDE` from place `lk`, `ln` rungs, times `ls` = 0.375, 0.5, 0.75, 1, 1.5, 2, 3, 4, 6, 8 units for the base.
- `lr` > 0 REPLACES the list: `LAD_WIDE[lk]` x `ls` x `lr`^i. `lk` then only sets d1 (1.5 x `ls`).
- `ls` 0.25, `lk` 2, `ln` 10 without `lr` is the base string of stored 4030, so it is the base bit for bit. Same binary family; the gate lot for lot is right.

**Error 1: `lr` mixes density with reach.** Reach in units at `ls` 0.25: stored 8.0, `lr` 1.2 -> 1.9, 1.3 -> 4.0, 1.5 -> 14.4. The 1.2 cells delete rungs 7 - 10 (in the base: 149 lots, +344 $, 46 bps a lot). Hold the reach by `ln` (limit 16): 1.2 with 16 rungs, 1.3 with 13, 1.5 with 9.

**Error 2: `ls` hardly moves the first live rung.** The base has a floor: no rung nearer than 2.5 % to the centre (`r2:120:2.5`). 29 % of first fills sit within 2.75 %, 26 % of positions have no fill on rung 1. Model on 1 060 positions a phase with a measurable unit (two or more fills, so not all positions): first live rung 321 bps at `ls` 0.25 and 402 at 0.6, that is x1.25 for a factor of 2.4.
The key that does what the thesis says is the floor. Stored lots of 4030 by distance from the centre:

| only lots at least | lots | net $ | bps a lot | 6+ positions |
|---|---|---|---|---|
| 2.5 % (base) | 3 976 | 2 245 | 11.9 | -2 288 |
| 3.0 % | 2 904 | 2 426 | 17.4 | -1 682 |
| 3.5 % | 2 160 | 2 393 | 22.9 | -1 111 |
| 4.0 % | 1 621 | 2 008 | 25.5 | -790 |

The same money with 46 % fewer lots at 3.5 %. Found after the look; in the engine a refused rung may fill later, so it needs a cell.

**Missing / useless.** Add: floor 3.0 and 3.5 %; two ladders of run M-MACD as bridges, one of them dense and deep (`lr` 1.1, 15 rungs: the direction that paid most there and that the volume cap hits hardest); the base without the cap of 10 (dense ladders reach it, the base about twice a phase). Not readable as written: `lr` 1.2 with 10 rungs (density and reach move together). Nearly empty: `lr` 1.5 with 10 rungs at `ls` 0.6 (last rung 35 units, about 2.5 rungs live within 6 %).
Order size by rung: no key, and it needs none. Rungs 1 - 2 at half size on stored lots: 2 010 $ on 1.41 M$ traded against 2 245 on 1.99 M$. It breaks «500 одна лимитка», so print it as a label and do not run it. Fewer rungs: covered by `lr` 1.5 with 9.

## 3. The reading rule
- **«Loss of 6+ positions smaller per 1 000 $ traded» is decided by counting.** On M-MACD it holds in 20 of 20 ladders at `lr` 1.1, 18 of 20 at 1.15, 1 of 20 at 1.2, 0 of 20 at 1.25. At 1.1 there are 520 «6+» positions a phase against 68: the ordinary ones dilute the class.
- **«Only trades less, within 10 points» hides the answer.** The base gains 11 169 $ and loses 8 925 $; 10 points are about 1 000 $, half of the net. Without rungs 1 - 2 the gain falls 48 % and the loss 55 %: the label says «only trades less» while the net per 1 000 $ traded goes from 1.13 to 2.12 $. The two labels can also both be true.
- **Peak open is one second.** 7 000 / 5 000 / 6 000 / 6 000 $ by phase; three of four are set on 4 Dec at 22:47. A ratio to it jumps by 40 % between phases of one book. Use the money traded; print the peak and the median daily peak beside.
- **Max statistic: right.** On M-MACD the limit is 2.5 SE for 15 cells and 2.7 for 80. SE of the difference is 210 - 540 $ at `lr` 1.2 - 1.25, so 2.8 SE = 600 - 1 500 $; the seen gain is 630 - 1 530. The run sits at the edge of what it can see. «Not visible» will be a likely answer and is not a «no».
- **Neighbours.** `ls` 0.25 and 0.6 have one neighbour: «both» cannot be met at the edge. `lr` neighbours are not asked at all.
- **The 500 $ line cannot see the ladder.** With one order at a time 100 % of the taken lots are the first fill of a position (1 709 of 3 976, 72 % rung 1). Four `lr` cells of one `ls` share the first rung, so the line shows d1 and the floor only. «The best cell» is also a pick after the look.
- **МПП / МПУ in bps flatter a dense ladder.** More fills in one blow pull the average entry down while the money at risk grows. This is his «наивный DCA» and the ban on «пересидка»: МПУ is needed in dollars too.
- **Long / short:** right, one setting and no pick per side. Base: long 1 711 $, short 534 $; 6+ -1 194 / -1 094, so the 6+ loss is not a matter of side.

## 4. Look-ahead and selection
- Look-ahead: none found in the ladder. The unit and the extreme come from closed seconds and the order is live 4 ms later. The volume cap is known only after the fill: 2.1 % of lots are cut by it now, a dense ladder may be cut more. Print the share per cell.
- Not admitted by the page: run M-MACD; the range of `ls` and `lr` comes from runs K, L, M and M-MACD on the same three months (family above 51 000 trials); the base exit 6/52/21 was also chosen there. So a positive result repeats a known one.
- The drop basis is incomplete: the 2.5 % floor and the cap of 10 are «ours», remove rungs and lots, and are not named.

## Framing: his and ours

| condition | whose | decides |
|---|---|---|
| the ladder as the cause; «500 одна лимитка» | his | yes |
| 6+ as the class of bad positions | his count, our success rule | yes -> replaced by the depth of the blow |
| floor 2.5 % from the centre | ours | yes -> two cells |
| cap of 10 lots a side | ours | in dense cells -> cap none |
| unit = largest 1-s range in 120 s | ours | yes, unchanged here |
| peak open as the measure of exposure | ours | yes -> money traded |

No question to the owner is needed before the run.

## FIX list, exact text (`kb/task/TK-1125/macd-exit/ladder-prereg.md`)
1. **:9 (§ 2, title), new first line:** «Run M-MACD (PS-1443, L-1068, L-1070) already ran 84 ladders under four MACD exits on these days. Under MACD-only 2/39/15 with LYNUSDT out 80 of 80 geometric ladders made more than the ladder of our base, 56 with the band widened for 80 looks; no single one is separable from the best. New here: rule P 6/52/21, re-entry on a new impulse, the volume cap.»
2. **:12, last sentence → delete** «The MACD exit never met another ladder.»
3. **:10, first line →** «Book 4030, $ a phase: 1 - 5 fills +4 532 (1 666 positions), 6+ -2 288 (55); inside 6+ fills 1 - 5 give -2 371, the later ones +84; a cap of 5 fills gives 2 161 against 2 245. At the same depth beyond the first fill a lot of a 6+ position loses no more than a lot of a 3 - 5 position: 6+ is a mark of a deep blow, known afterwards.»
4. **:6 (thesis), last sentence →** «A first rung further from the centre (the floor, `ls`) skips ordinary noise; a denser ladder with the same reach puts more of the money near the bottom of the blow. On these days the direction is known from run M-MACD; the question is whether it survives rule P, the new-impulse re-entry and the volume cap.» **:7 →** «Against: the net per 1 000 $ traded does not rise.»
5. **:15 (§ 3) →** «Rung i = multiple x unit beyond the 120-s extreme; `lr` replaces the stored list by `LAD_WIDE[lk]` x `ls` x `lr`^i. `lk` 2. 21 cells: (a) stored list, `ln` 10, `ls` 0.25 (= stored 4030, cap 10, gate lot for lot) / 0.35 / 0.45 / 0.6; (b) the same four `ls` x `lr` 1.2 with `ln` 16, 1.3 with 13, 1.5 with 9 (reach held near the stored one); (c) stored list `ls` 0.25 with the floor 3.0 and 3.5 % instead of 2.5; (d) bridges to M-MACD, `lk` 1: `ls` 0.6, `ln` 11, `lr` 1.2 and `ls` 0.7, `ln` 15, `lr` 1.1; (e) the base without the cap. All cells but the gate run without the same-side cap and are compared with (e). d1, reach and the mean number of live rungs are printed per cell.»
6. **:19 (avalanche table) →** «Fills table 1 - 2 / 3 - 4 / 5 / 6+: printed, decides nothing. Blow table: a blow = fills of one coin and side less than 60 s apart over all cells and phases; depth = from the live centre at its first fill to the furthest price seen in any cell; classes to 4 / 4 - 8 / 8 - 12 / over 12 %; the same blow has the same class in every cell. Per class: lots, money traded, net $, net per 1 000 $ traded. A table seen afterwards, not a rule.»
7. **:20 →** «Against (e): difference in $ a phase and in net $ per 1 000 $ traded, band 2.5 - 97.5 % over 3-day blocks with all phases inside. Peak open and the median daily peak are printed only.»
8. **:21 - :22 (both labels) →** «One label a cell, in this order. «Repeats the known direction»: both bands above 0, widened for 19 looks (the cells without the gate and (e)) (max statistic), and every existing one-step neighbour on `ls` and on `lr` has the same sign; a cell at the end of an axis adds «edge, not bracketed». «Only trades less»: money traded falls and the band of the net per 1 000 $ traded crosses 0. «More money at risk, not a better ladder»: $ above 0, per 1 000 $ traded not above 0. Otherwise «not visible», with 2.8 SE of that cell (expected 600 - 1 500 $). Gain and loss are printed apart, by blow class.»
9. **:23 (deposit) →** «500 $ deposit, one order at a time, four phases side by side: cells (a) and (c). It takes only the first fill of a position, so it reads the first rung and the floor and says nothing about density.» **:18, end, add:** «МПУ also in dollars of the position and for the worst blow; share of lots cut by the volume cap; label only: rungs 1 - 2 at half size, from the stored lots.»
10. **:27 (cost) →** «21 cells x 4 phases, about 3.5 min.» **:30 (drop basis), instead of «Nothing else is dropped», add two rows:** «floor 2.5 % from the centre: ours, not checked as a detector; it removes the nearest rungs, 26 % of positions have no fill on rung 1; two cells move it» and «same-side cap 10: ours, not checked, reached about twice a phase in the base; off in all cells but the gate».

## Owner-rule lines
Scope vs owner words: «в том как она сделана, как наивный DCA» is about the shape of the ladder: depth, density, floor. With items 4 - 6 the run answers it; size by rung stays a label because of «500 одна лимитка».
Speed first: 21 cells x 4 phases about 3.5 min by the last measured rate; this review ran no engine, only stored tables.
Drop basis: 9 conditions, 0 checked as detectors, 0 only label (LYNUSDT, new impulse, volume cap, 2.5 % floor, cap 10, approach share 0.275, top 25 coins, range 1.75 sigma, one price); two are missing on the page (item 10).
False positive: n/a - a protocol before a run; the risk is named in § 0: a gain here repeats 80 of 80 on the same days.
False negative: n/a - a protocol before a run; the risk: at 600 - 1 500 $ smallest visible size a real gain of 500 $ reads «not visible».

## Development
- What works: the first rungs earn little (3.0 and 6.9 bps a lot on rungs 1 - 2, 24 bps on rungs 4 - 5, 82 - 90 on rungs 9 - 10). Money moved outward earns more per dollar on all counts here.
- Nearest next step: the floor. 3.5 % keeps the money with 46 % fewer lots; then the floor in units of volatility instead of % (needs a key).
- Dense and deep together (`lr` 1.1, `ls` 0.7 - 0.8, up to 15 rungs): +2 060 .. +2 600 $ in M-MACD on the same or less money traded. The strongest direction in the stored data, without a volume cap there; cell (d) checks it. At `ls` 0.45 the same density trades twice the money: size, not shape.
- The deep blow itself (over 12 % from the centre, 137 blows, -2 259 $): no ladder removes it. The exit by the state of the position and a limit on dollars per blow belong here.
- Outsider kept: `lr` 1.5 with 9 rungs, the thinnest ladder; it fits a 500 $ deposit best.
- The proof needs days not yet read; they stay closed.
