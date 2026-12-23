# TK-1125 critic: protocol of the exit by the state of the position (draft 1) — FIX

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/state-exit-prereg.md` at 1026bbd46, before registration and run.
Counts below: the stored grid and the stored two-set fills on srv, 4 phases, dollars a phase, bps a lot after costs, bands 5 - 95 % by a day-block bootstrap (seed 1125). No engine run. «In plus» = result at the close of the break bar, against the average entry, net of the fee and the slippage, above 0. All of it is on days already seen. The check scripts are analysis only and are not kept.
Words: MPP = «мпп», the largest run-up of the position; MPU = «мпу», its largest drawdown; P = the 6/52/21 exit; flow = flow MACD 16/64/21.

**Verdict: FIX, 10 items. The idea stands, the run is worth its 4 minutes.** Three items change cells or keys, so they go to the author of the Rust keys now: 1 (whose average), 2 (pairs), 4 (a handed position that falls into minus).

## Item 1. The signal against any extra hold of the same length

**The pairs are not the same entries in the live book.**
- With re-entry on, a rung is armed again from its own exit, so a longer hold moves or removes later fills. Stored live cells: P 3 908 lots, two-setting x2.5 3 902 in phase 0; the counts are close, the lots are not guaranteed to be the same.
- The stored form «one fill per rung per window, re-entry off» gives exact pairs: 13 971 pairs, 0 unmatched on both sides, for every exit of the last run. The question about the signal belongs there, the money belongs to the live book.

**The control at 1.5 / 3 / 6 s is not sound as written.**
- Median extra hold: flow 3.5 s (10 - 90 %: 0.5 - 7.2), wide 3.5 s (0.8 - 8.0), three weaker bars **1.0 s** (0.5 - 3.8). Three weaker bars lies outside the control range.
- The gain of a fixed hold is not smooth: 1.77 bps at 1 s, 1.32 at 1.5 s, 2.25 at 2 s, 3.62 at 3 s, 5.33 at 3.5 s, 4.80 at 4 s, 9.19 at 6 s, 11.71 at 8 s. A single point between two noisy anchors carries their noise.
- A spread of holds is not its median. Interpolation to the median flatters the signal:

| signal minus control, bps on positions in plus | interpolated to the median (draft) | mix of lengths by the signal's own holds | the same holds shuffled |
|---|---|---|---|
| flow | +3.7 [1.3 .. 6.4] | +3.2 [1.1 .. 5.6] | +2.8 [0.7 .. 5.2] |
| three weaker bars | +3.8 [1.2 .. 6.4] | +2.8 [1.1 .. 4.6] | +2.9 [1.2 .. 4.7] |
| wide 12/104/42 | +2.6 [-1.0 .. 6.3] | not counted | +1.6 [-1.4 .. 4.9] |

The mix needs no new code: the average gain of the fixed-hold cells, weighted by the share of positions the signal held that long. It sees about 3.8 bps for flow and 3.0 for three weaker bars (2.8 SE), so «about 5» in the draft is too pessimistic and both signals sit just under their own limit.

## Item 2. Zero by construction, and sitting through a loss after the handover

**True only on the same lots.** On paired lots a position in minus at the break has the same exit in both cells, so its difference is 0. In the live book it is not: re-armed rungs, the one-price rule and fills that no longer happen change the sum. «Any above 0 = a bug, the run is void» would void a good run.

**The engine has no average entry.** `macd.rs:877` (`PosIn`) and `engine.rs:271` (`walk_lot`) decide each lot alone, at its fill, against its own price; later rungs are not known there.
- At the P break 371 of 2 077 positions a phase hold lots of both signs. 224 lots in plus sit in positions in minus, 287 lots in minus sit in positions in plus.
- The gain is the same in size (flow +1 238 $ by the average, +1 256 $ by the lot), but not in kind: by the lot, 249 $ come from positions that are in minus as a whole.
- By the average is the reading that respects the ban. It needs every open lot of the side to be decided together at the break bar, with the fills before that bar only.

**Yes, a way to sit through a loss remains.** A handed position can fall into minus and wait for the second signal.

| after the handover | flow | three weaker bars | wide |
|---|---|---|---|
| handed positions a phase | 1 382 | 1 382 | 1 382 |
| fell into minus at a bar close | 268 (19 %) | 154 (11 %) | 280 (20 %) |
| made a new low of the whole position | 117 | 44 | 140 |
| time in minus, median / 95 % / longest, s | 0.75 / 7.2 / 14 | 0.5 / 1.5 / 4 | 1.75 / 9.5 / 16 |
| gain over P, positions that never fell into minus | +2 589 $ | +1 370 $ | +2 325 $ |
| gain over P, positions that did | -1 351 $ | -611 $ | -1 251 $ |
| of them, came back above the break result | 69, +587 $ | 28, +201 $ | 81, +683 $ |
| gain of the cell | +1 237 $ | +759 $ | +1 074 $ |
| gain if it leaves at the first bar close in minus | +963 $ | +656 $ | +704 $ |
| so waiting in minus adds | **+274 $ (22 %)** | +103 $ (14 %) | +370 $ (34 %) |

- Does it cross the ban? By В-363 item 1 (an exit «whose gain comes from holding positions that are in minus»): no, 78 % of the gain of flow does not. By his words «но не просадку» taken strictly: that 22 % does. «The state is read once, at the break» is ours, and it decides, so the strict reading runs beside it.
- My colleague dropped the zero exit because it earns less. That is right for a proposal. Here it is the ruler of the ban, and it still keeps +6.4 bps [3.1 .. 9.8] over P for flow.
- A later fill into a handed position is adding to a falling one. In the scan 16 positions a phase get another same-side entry before the flow exit, 12 of them end in minus, -262 $ against P. The draft has no rule for it. The stop window also restarts at each fill (`sp`), so a refill disarms the stop of the handed lots for 10 s more.

**Question to the owner (does not block the run):** «позиция была в плюсе, мы её ведём дальше, и она ушла в минус — выходить сразу или ждать сигнала? Ждать даёт около пятой части прибавки»

## Item 3. Cells

- Wrong base: § 2 quotes the book with free re-entry (cell 4034, 4 911 lots a phase), § 3 runs re-entry on a new impulse (stored cell 4030, 3 976 lots, +2 245 $ a phase in the engine). «The site book» and «only on a new impulse» are two different books. On positions whose first lot exists in the 4030 book the scan expects: flow +1 019 $, three weaker bars +644 $, wide +917 $. These are the numbers to compare the run with.
- Missing: the paired form; the control at short and long holds; the strict cells; state by the lot's own price for the 500 $ reading (item 4).
- Superfluous: 12/104/42 for everything. It is stored on the same first lots (cell 4005, 4 088 $ a phase against 1 705 for P). Quote it.
- Better gate: P must also equal the stored cells 4000 and 4030 lot for lot.
- One main cell with six comparisons is honest only if the text says that flow was chosen as the largest of three on these days, after 178 printed rows. With the right control flow and three weaker bars are level (+3.2 and +2.8 bps), so «main» is a choice of what is read first, not a rank.

## Item 4. The 500 $ reading

One order at a time, first come first served, stored live cells, my count without the size cap:

| | trades taken | bps a trade taken / all lots | end $ with reinvesting, by phase | drawdown | day bootstrap, phase 0 | without the best 10 trades |
|---|---|---|---|---|---|---|
| P, new impulse (4030) | 1 681 - 1 749 | 3.9 - 6.9 / 10.1 - 12.5 | 1 333 / 1 019 / 861 / 784 | 44 - 50 % | 409 .. 4 098 | 449 - 783 |
| two settings x2 (4032) | 1 678 - 1 745 | 7.9 - 12.2 / 14.5 - 20.4 | 3 164 / 2 064 / 1 534 / 1 991 | 32 - 43 % | 1 035 .. 9 110 | 885 - 1 768 |

What misleads:
- **One phase.** Phase 0, the one on the site, is the highest of four in both rows: 1 333 against 784, 3 164 against 1 534.
- **The compounded number.** It turns a difference of a few bps into a multiple. The day band spans ten times.
- **Which trades are taken.** One order takes mostly the first, shallow rung. By order in the ladder (free book, phase 0): first lot 3.2 bps (2 686 lots), second 13.1, third 20.7, fourth 43.0 (287), fifth and later -3.9 (202). So a trade taken earns about half of the average lot. About 640 fills a phase share their millisecond with another one, so the sort order picks the trade. Dropping 5 % of fills at random moves the end by about 10 - 15 % each way.
- **The exit belongs to another position.** With one order there is no ladder and no average. The state must be read against that order's own price.
- **Size.** «Volume that traded through the limit» is known only afterwards. It is a cap on a partial fill, not a size one can choose.
- Resting orders on many coins reserve margin (В-364 item 2). One order at a time assumes all the others are cancelled at the instant of the fill.

## Item 5. Can the reading declare success by selection alone

Yes, in four places.
1. «Handover pays» is nearly decided before the run: the scan already shows +8.3 bps [4.4 .. 12.2] on these days. A band above 0 repeats what was seen. The run can only say «the engine gives what the scan gave» or «it does not».
2. «Pays in cell 2 or 3» takes the better of two.
3. The rule is not symmetric: a yes goes to the site, a no is «explained by refills / overlaps before anything else».
4. The thesis is «wrong» if the gain over the fixed hold is not above 0, while § 4 expects «not visible». Not visible is not wrong.

## Framing: his and ours

| condition | whose | decides |
|---|---|---|
| no sitting through a loss; MPP and MPU | his | yes |
| 6/52/21 on 0.25-s bars | he looks at it and reads it on the site; chosen by us | yes |
| state = net result against the average entry | ours | yes |
| state read once, at the break | ours | yes → strict cells beside |
| flow as the second signal, 16/64/21 | ours, his «в том числе микроструктурных» | yes |
| a position in minus leaves at the P break and not earlier | ours | yes, as today |
| fixed extra hold | ours, control only («таймер мне совсем не нравится») | never shown as a proposal |
| what is «a new impulse» | ours | yes, В-361 |
| one order of 500 $, reinvesting | his; first come first served is ours | the 500 $ reading only |

## FIX list, exact text

1. **§ 3, «State: …» →** «State: decided once per position (all open lots of the coin and side together) at the close of the bar where the first set breaks: the size-weighted average of the lots filled before that bar's end, result net of the taker fee and 2 ticks; <= 0: all lots leave, as in cell 1. A lot filled after the handover is a new fact: at the close of its bar the state is read again on the new average, <= 0: all leave. The number of such fills and their dollars are printed. The flow signal period 21 is fixed here.»
2. **§ 3, title and table →** «Entries, stop, costs = stored cell 4000 (part A) and 4030 (part B, a rung is re-armed only on a new impulse, В-361); `mo` 125 / 187 / 0 / 62 by phase; LYNUSDT out (his).
   Part A, one fill per rung per window, re-entry off, exact pairs: A1 P · A2 state → flow (MAIN) · A3 state → three weaker bars · A4 state → 12/104/42 · A5 - A10 state → fixed extra hold 0.5 / 1 / 2 / 4 / 6 / 8 s (control, never a proposal) · A2z and A3z = A2 and A3, and a handed position leaves at the first bar close in minus.
   Part B, live book: B1 P · B2, B3, B4 as A2 - A4 · B2z · B2L = B2 with the state read by each lot's own price (only for the 500 $ reading; for P that reading takes B1, its exit does not depend on the average).
   Gates: A1 = stored 4000 and B1 = stored 4030 lot for lot; the state key with «leave at once» = A1 lot for lot. 12/104/42 for all positions is quoted from stored cell 4005, not run.»
   That is 12 + 6 + 1 = 19 cells.
3. **§ 4, «the signal knows» →** «Part A, positions in plus at the break: A2 minus the mix of the fixed-hold cells. The mix = cell A1 (0 s) and A5 - A10 weighted by the signal's own extra holds (each hold is split linearly between the two nearest lengths, above 8 s = 8 s; the share above 8 s is printed). Smallest effect seen: 2.8 SE of this comparison; on the scan about 4 bps for flow and 3 for three weaker bars. Band above 0: «something beyond the hold on seen days». Band across 0: «not visible». Upper end below 0: «worse than its hold».»
4. **§ 4, «Forbidden part» →** «(a) Part A: positions in minus at the break have the same exit as in A1, difference exactly 0; anything else is a bug. In part B the difference is split into same lots and lots present in one book only; it is printed and voids nothing. (b) After the handover: count of positions that close a bar in minus, seconds in minus (median, 95 %, longest), new low of the position, dollars of those that came back. (c) Money of waiting in minus = A2 - A2z and B2 - B2z. The gain of the exit is always printed twice: with it and without it. If more than half of the gain is (c), the exit is not a proposal (В-363).»
5. **§ 2, first sentence →** «Tape grid on the book with FREE re-entry (cell 4034), no refills: P 2 717 $ … On the entries of the book run here (4030) the scan expects flow +1 019 $, three weaker bars +644 $, wide +917 $ a phase over P. Flow is called main because it was the largest of three on these days, after 178 printed exits.»
6. **§ 4, «handover pays» →** «The engine repeats the scan: B2 - B1 (book, $ and bps) and A2 - A1 (pairs) with their bands. A2 - A1 on positions in plus is read against the scan's +8.4 bps [4.4 .. 12.5]. Inside that band: «repeats on seen days». Below it: «the engine takes away N $», split into same lots, lost entries and added fills. The label «pays» is not used.»
7. **§ 1, «Wrong at this definition …» →** «Against: the upper end of the band of A2 - A1, or of A2 - its mix, is below 0. A band across 0 is «not visible», not «wrong».» And **§ 5 →** «Cell B2 goes to the site beside the present book when it repeats the scan, with the label of the signal question and with the money of waiting in minus. B3 is shown only as «the second of three looked at». If B2 does not repeat, the split of fix 6 is reported as it is; no new exit is tried on these days in its place.»
8. **§ 4, «Unit» →** «bps = sum of the lots' bps / number of lots; dollars a phase. An event = fills of one coin and side less than 60 s apart, over all phases. Days are resampled in blocks with all phases inside. The phases are not four samples. Months, phases, best 3 coins and best 10 events are printed and decide nothing. MPP and MPU are of the position against its average entry, from the last fill to the exit; the engine's `mfe_bps` / `mae_bps` are of the lot and are converted.»
9. **§ 4, «Deposit 500 $» →** «Cells B1 and B2L. One order at a time, first come first served; same millisecond: the order of the coin names, and the end with the reverse order beside it. First line: 500 $ fixed, dollars and % by month, drawdown %, bps a trade taken beside bps of all lots, number taken of number offered. Second line: with reinvesting, all four phases side by side and never one alone, drawdown, the day band, without the best 10 trades and the best 3 days, the share of trades cut by the size cap. Said in the same line: seen days; resting margin, cancelling the other orders in time and larger slippage are not modelled; the cap by the volume traded through the limit is a partial fill known only afterwards.»
10. **New section, «## 7. Drop basis» →**

| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT out | his | coin | — | one coin |
| re-entry only on a new impulse | his; the definition is ours | a print at or through the live centre after the exit | not checked on his episodes | 935 of 4 911 lots a phase; the stored free book (4034) for P stands beside |
| one fill per rung per window (part A) | ours, for pairs only | first fill | — | repeats; they stay in part B |
| fill not above the traded volume | fact of the tape | cap of the order's second | fill-cap record | count per cell |
| state at the break | ours | fix 1 | not checked | 0 trades, it only moves the exit |
| one order at a time (500 $ reading) | his; the order of choice is ours | first come first served | — | about 57 % of lots, in that reading only |

Also: § 6 → «19 cells x 4 phases, model 36 s + 0.75 s a cell a pass = 50 s, about 3.5 min». The card В-361 exists only at 9942b5d90, not on this branch or on master: bring it in, the protocol cites it.

Order for the key author: the average over the open lots is the only real work (the lots of a side must be decided together; `stop_lots` in `engine.rs` already walks lots again after a later fill). The strict exit and the state by the lot are one flag each. If the average proves slow to write, run the state by the lot first and label it so; the money is the same within 20 $ for flow, 249 $ of it from positions in minus as a whole.

## Two axes

- «A position in plus may be led on»: true+ in dollars on seen days, all four phases; not a proof.
- «The flow knows»: between true+ and false+, +3.2 bps against a limit of 3.8. Three weaker bars is as close (+2.8 against 3.0) and spends less time in minus: reading it as the lesser one would be a false−.
- «784 - 1 333 $ from 500 $»: a false+ if one phase is quoted.

False positive: n/a — a protocol before a run. Known from the exit-scan record for the flow handover: best month 46 %, top-10 events 39 %, two best coins 43 % of the gain.
False negative: n/a — a protocol before a run. At risk: three weaker bars, 478 $ less than flow, with 11 % of handed positions in minus against 19 % and 95 % of them back out within 1.5 s against 7.2 s.
Drop basis: 6 conditions, 0 checked as detectors, 3 only label. Rejecting: LYNUSDT (his), the re-entry rule (his word, our definition, the free book beside) and the fill cap (a fact of the tape, not re-checked here). The draft has no such section: fix 10.
Scope vs owner words: the design meets «запрещено пользоваться пересидкой» at the break and not after it (fix 4); «мпп и мпу» are there; the fixed hold stays a control, as «таймер мне совсем не нравится» asks. Nothing asked is missing; the cell with 12/104/42 for all is more than needed.
Speed first: no engine run; four checks on stored files, 4 - 14 s for the timed ones. The proposed run stays at about 3.5 min for 19 cells, less than the last one with 47.

## Development

1. **Lead a position in plus on.** What works: positions that never return to minus make +2 589 $ with flow. The loss is in the 19 % that do (-1 351 $). The next step is to leave those sooner, not a better second MACD.
2. **Give-back limit** in place of the zero line: leave when 40 / 55 / 70 % of MPP is given back. The zero line is its loosest form and already costs only 274 $.
3. **Flow and three weaker bars together**, whichever comes first or both: the two have the same margin over a hold and different lengths (3.5 s and 1.0 s). Not counted.
4. **Price and flow apart:** a new MPP without new signed flow. Not counted.
5. **Deeper rung first for the 500 $ order:** one order at a time takes the shallow rung and earns about half of the average lot. Waiting for a deeper rung is an entry question worth more than the choice between the exits.
6. **Kept outsiders:** wide 12/104/42 (its money is mostly the hold), burst energy, the state by the lot.
7. Proof needs days not yet read; they stay closed (В-358).

Not checked: refills inside the engine; the control mix by day and range group (my colleague's grouped control gives +2.9 and +2.6 bps); the 500 $ reading with the size cap; the 500 $ reading of the state exits themselves.

1: done. 2: done. 3: done. 4: done, on stored cells, without the size cap. 5: done.
