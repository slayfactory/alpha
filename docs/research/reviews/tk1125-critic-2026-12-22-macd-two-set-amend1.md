# TK-1125 critic: two-setting MACD exit (H-465), amendment 1 before the run — FIX

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/two-set-amendment-1.md` @ 7a045cfdf, with `two-set-prereg.md` (read before: FIX, 8 items, worked in). No engine run. Only stored lots of the tune window were read (Oct 1 – Dec 18 2026, host H-J, no LYNUSDT); no other month was opened. The code was read only as far as needed to see which cells it accepts; the verifier judges it.

**Verdict: FIX (7 items): text plus 8 cells, no new rule in the code.** Moving the block to the set he looks at is right. The missing piece is the hold: on this set, holding longer pays by itself, and that explains rule T too.

## 1. What the stored lots say (measured)

Same first lot of a rung per window, 13 983 lots over 4 phases, day-block bootstrap (79 days). The rows have no stop and no fill cap, so they are a guide to size, not the run's cells.

| exit | median hold, s | bps a lot, zero slip | bps a lot, +100 ms and 2 ticks |
|---|---|---|---|
| P 6/52/21, 0.25 s | 5.1 | 15.0 | 11.7 |
| timer 20 bars | 5.2 | 13.5 | not stored |
| timer 40 bars | 10.2 | 24.0 | not stored |
| T 6/52/21, 0.25 s | 12.5 | 20.7 | 17.1 |
| timer 120 bars | 30.2 | 28.4 | not stored |

| difference | bps | SE | 5 – 95 % band | Oct / Nov / Dec |
|---|---|---|---|---|
| timer 40 − timer 20 (zero slip) | +10.6 | 3.2 | 5.6 … 15.9 | +13.3 / +12.2 / +2.5 |
| P − timer 20 (zero slip) | +1.5 | 1.4 | −0.9 … 3.9 | not split |
| T − timer interpolated to 12.5 s (zero slip) | −3.8 | 2.7 | −8.1 … 0.7 | −4.1 / −2.8 / −4.8 |
| T − P (with costs) | +5.3 | 2.9 | 0.6 … 10.0 | +7.4 / +11.1 / −8.4 |

- One extra 0.25-s bar of holding is worth about 0.5 bps between 20 and 40 bars. A second set that only holds 2 s longer gains about 4 bps with no skill at all.
- T's lead over P comes with 7 s more hold. Against a timer of the same hold T shows no lead.
- After the middle, plain P lasts 6 bars (1.5 s) in the median. The favourable run goes on for 29 bars (7.2 s) and holds 19 one-bar breaks. In 54 % of P exits the hump made a new high afterwards (2 551 of 4 760, the site book).

Checked and right in the amendment: +2 140 / +222 / +4 222 $; 4 767 lots; hold 5.3 s, 4.2 – 6.5 s, 7.8 s at 90 %; 86 lots past 10 s (the stop closed 3); 19 cells; the periods; 38 + 1 cells at 36 s + 0.75 s a cell = 65 s a pass.

## 2. Answers

**Q1. The move to 6/52/21: honest, not complete.** It says the baselines were seen. It leaves out three things:
- the same pass had three more baselines (P 2/39/15 on 0.25 s −312 $, P 5/98/38 on 0.1 s −275 $, T 2/39/15 on 0.1 s +131 $), so the main block sits on the best of four P sets;
- 6/52/21 was picked for rule T on this same window, at the corner of the stage-B lattice (324 cells a host) (В-362 says so);
- «longer hold earns more» was already known here, and all three second sets push that way. This tilts Z − x1 upward. The level of the baseline does not: it cancels in the pair.

Trials: + 19 cells planned, + 6 baseline settings seen (12 rows with their zero-cost twins). The deciding family stays three second sets, because one block decides.
§ 4 holds in form (same first lot, day blocks). Three of its texts still name 2 / 39 / 15 and the 0.1-s pair (fix 2).
`mo=125` is the site's offset at phase 0. The stored books pair the offset with the phase (0 / 62 / 125 / 187). One offset for all phases tests one bar grid four times (fix 2).
Whose set: «с дефолтной настройкой 2 39 15» is his; 6/52/21 is what our site shows him. His two sentences together also allow «2/39/15 before the middle, 6/52/21 after», on one bar size. That is one cell, and its «set alone» control is already the main block's plain P (fix 3).

**Q2. Second sets and timers: partly.**
- x1.5 and x2 answer «чуть пошире»; x2.5 is an outer point. «Supports» through x2 and x2.5 without x1.5 is a wider set, not a slightly wider one (fix 5).
- The timers separate «a signal» from «the same hold for every lot». They do not separate «a wider second set» from «the first set's break, taken later»: Z may beat a timer only because its middle comes from the first set. The key `ml` (exit delay) already gives that control: plain P with a later order (fix 3).
- The nearest timer can be 4 bars (1 s) away, about 2 bps, half of what may be visible. Interpolate (fix 4).
- The zero-line cells hold longer than the longest timer (12 s) in many lots, and have no cell with the first set's own zero line. Their gain cannot be split into «wider» and «zero line» (fix 3).

**Q3. The 0.1-s block: a loophole as written.** The blocks differ in bar AND periods (slow average 13 s against 3.9 s), so «one bar size only» names a cause the run cannot see. The label fires only on «against»; a «not visible» second block would pass in silence. Nothing is said about the opposite case (fix 5).

**Q4. Z above P and below T: not said plainly.** «Reported as such» has no test and no form. The +1 cell does not say whether T is one fill or a live book; the phase-0 dollars come from books with free re-entry, which part B does not allow. T is rightly not an arm: he rejected it twice («нет неправильно. выход должжен был быть как только тренд зеленых прервется» · «выходить должны были на сломе тренда красной зоны -»). But a money reference that is itself explained by hold must be printed with its timer (fix 6).

**Q5. If he answers «the turn of the hump».**
- Kept: the timers, the middle, rule T, the zero-line cells, the new-impulse book. Not reusable: the one-bar Z cells and the «alone» cells.
- Cheapest useful cells, both without new code: (a) Z with second set = first set and the zero line (`zf=6;zs=52;zg=21;zx=1`); (b) T 6/52/21 with one fill per rung. For any «turn» read on closed bars of the first histogram, the exit lies between plain P and (a) on the same lot. That brackets the time of the exit, not its money.
- The label «new high after the exit» (54 % on the site book) is the share of lots where his two answers surely differ.

**Q6. A simpler run: no.** Dropping the second block saves about 1 minute. One phase saves 3.5 minutes and loses the average. The estimate of 4.5 min is a fair model; with fix 3 it is 4.7 min. Faster than any run for the open word «слом»: 10 – 20 of his own trades with both exits marked.
Expectation, my reasoning: the one-bar break fires on about 64 % of the bars of a favourable run (19 of 30), so Z will probably add only a bar or two of hold. «Not visible» is the likely label and says little about his idea.

## 3. FIX list (`kb/task/TK-1125/macd-exit/two-set-amendment-1.md`)

**Fix 1, line 3 («What was seen»).** Replace the paragraph with:
> What was seen: after the protocol was written, one pass of phase 0 compared six plain exits at equal costs (stop, +100 ms, 2 ticks, `fc=100`, no LYNUSDT, free re-entry; card В-362): P 6/52/21 on 0.25-s bars +2 140 $, P 2/39/15 on 0.1-s bars +222 $, P 2/39/15 on 0.25-s bars −312 $, P 5/98/38 on 0.1-s bars −275 $, T 6/52/21 +4 222 $, T 2/39/15 on 0.1-s bars +131 $. The main block therefore stands on the best of four P sets, and 6/52/21 was chosen for rule T on this same window (stage B, 324 lattice cells a host, a corner of the lattice). Known too: on these lots a longer hold earns more (stored timers, zero slip: 13.5 bps at 20 bars, 24.0 at 40), and every second set here pushes that way. No rule-Z cell has been run. Trial counter: + 6 settings seen, + all cells of this amendment.

**Fix 2, line 7 (item 1).** Append:
> In § 1, § 2 and § 4 «2 / 39 / 15 alone» reads «the first set of the block alone». Bar offset by phase 0 / 250 / 500 / 750 ms: `mo` = 125 / 187 / 0 / 62 in this block and 50 / 75 / 0 / 25 in the 0.1-s block, so phase 0 is the book on the site and the four phases use four bar grids. The «about 7 bps» of § 4 belongs to the 0.1-s pair. For this block the smallest visible effect is computed from each comparison's own SE; stored stand-ins: 4.0 bps (P − timer 20), 8.0 bps (T − P).

**Fix 3, after item 2 (line 8), new item 2a.** Add:
> 2a. Eight more cells of the main block. One fill per rung per window: Z with the second set equal to the first and the zero line, `zf=6;zs=52;zg=21;zx=1` (1), the base of the three zero-line cells; plain P with a later exit order, `ml` = 1100, 2100, 4100 ms (3), «the same break, held longer»; a timer of 56 bars (1), so that rule T's hold (12.5 s in the median) is enclosed; T 6/52/21 (1); first set 2 / 39 / 15 and second set 6 / 52 / 21, both on 0.25-s bars (1), label only, read against plain P 6/52/21. Live book with the new-impulse re-entry: T 6/52/21 (1). The zero-line cells are read against the first of these cells; where their median hold is above that of the longest timer they carry the label «no timer match».

**Fix 4, line 8 (item 2).** Append:
> The timer of § 4 is not the nearest one but the linear interpolation, lot by lot, between the two timers whose median holds enclose the median hold of Z (one bar is worth about 0.5 bps here). The delayed P is interpolated the same way. Outside the range of holds: «no match», the comparison is not read. «Supports» needs Z − x1 and Z − timer above 0, as in § 4. «The wider second set matters» also needs Z − delayed P above 0; without it the line says «holds longer, the second set is not shown».

**Fix 5, line 9 (item 3).** Replace the last sentence with:
> The result line of the main block always carries the second block's label for the same three sets, whatever it is. «Supports» in the main block without «supports» in the second is printed as «this first set only (6 / 52 / 21 on 0.25 s)»: the blocks differ in bar and in periods, so no cause is named. «Supports» in the second block alone is printed as «not visible on the main block; a direction for a new protocol». «Supports» through x2 and x2.5 without x1.5 is printed as «a wider set, not a slightly wider one».

**Fix 6, line 11 (item 5).** Replace with:
> 5. Rule T is a reference of money, not an arm: the owner rejected it (В-354, В-362). It is printed in the same two forms as Z (one fill; live book with the new-impulse re-entry), four phases, with Z − T and its band, and with T − the timer interpolated to T's own hold (above the longest timer: «no match»). Known: T − that timer = −3.8 bps, band −8.1 … +0.7 (stored first lots, zero slip, no stop). If Z is above plain P and below T, the line reads: «the second set adds N bps to plain P and earns M bps less than holding to the zero line; T holds K s longer, and T against a timer of the same hold is X (band)». No dollar figure of the phase-0 pass is compared with a cell of this run: its re-entry was free.

**Fix 7, lines 12 – 13 (items 6 and 7).** Replace with:
> 6. OPEN with the owner: what is a «слом», one weaker bar or a turn of the hump. This protocol reads one weaker bar. If he answers «the turn», the one-bar cells are not re-read; plain P and the zero-line cell with the second set equal to the first bracket the time of any such exit on the same lots, and the label «new high after the exit» counts the lots where the two answers differ. The new rule gets its own protocol.
> 7. Cost: 27 + 19 = 46 cells × 4 phases, about 70 s a pass, 4.7 min in all (model). Lots alive past 10 s and exits by the stop are counted per cell, for the timers of 40, 48 and 56 bars and for T too: there the stop is armed on many lots (T: 64 % live past 10 s); on plain P it closed 3 of 4 767.

## 4. Conditions: his or ours

| condition | whose | decides? |
|---|---|---|
| middle = colour change; other settings after it; «чуть пошире» | his | yes |
| first set 6/52/21 on 0.25 s | ours (our site shows it); his default is 2/39/15 | yes → both stand, fix 3 |
| the break = one weaker bar | ours, open with him | yes → fix 7 |
| factors x1.5 / x2 / x2.5 on all three periods | ours | yes, x2.5 is an outer point |
| new impulse = back at the centre | ours | part B only |

## 5. Development

- **What works:** the bounce goes on well after plain P leaves (29 bars against 6), so his «тренд шел медленнее» fits these lots. December is the exception: T − P is −8.4 bps there.
- **Why the periods alone may not catch it:** one weaker bar is noise at every speed; the definition of the break decides more than the width.
- **Next:** the turn of the hump as its own rule: two weaker bars in a row, or a fall by a share of the hump's peak, on the first set and on x1.5.
- **Outsiders kept:** 2/39/15 before the middle with 6/52/21 after it; the plain timer of 10 s (+9.0 bps over P, band 3.9 … 14.1, zero slip, Dec −1.1), a measure that any exit has to pass.
- **For the owner:** 10 – 20 trades with the first weaker bar, the hump's top and the zero line marked settle «слом» faster than a grid.

## 6. Record lines

Scope vs owner words: his middle, his second set and his re-entry on a new impulse are kept; 8 cells are added, 7 of them controls or brackets and one a second reading of his own two sets.
Speed first: stored lots only, short reads (the last two about 13 s each); the run stays under 5 min (46 cells, model 4.7 min).
Drop basis: 5 conditions, 0 checked as detectors, 2 only label (the prereg's § 5 table, unchanged; the amendment adds no filter).
False positive: n/a — a protocol before a run; the risk named here is hold taken for skill (0.5 bps a bar), fixes 3, 4 and 6.
False negative: n/a — a protocol before a run; the smallest visible effect is about 4 – 8 bps on the stored stand-ins, and Z may well add less.
Not checked: rule Z itself (needs the tape) and its SE; the timers with costs, the stop and the fill cap; the second host; the engine code beyond the keys used above.
