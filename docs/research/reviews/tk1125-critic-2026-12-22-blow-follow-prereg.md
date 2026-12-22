# TK-1125 critic: protocol of the entry WITH the blow, before its run (22.12.2026)

Judged: `kb/task/TK-1125/macd-exit/blow-follow-prereg.md` @ 895c27729 (`t3/tk1125-distance-reading`). The brief named 25291edc9; the newer draft replaces the exit, so the older one is not judged apart. Keys: `kb/task/TK-1125/blow-follow-keys.md` @ 85586bfd8, code also @ 156e974b0 (local, not pushed when read). `bf:N` = line N of the protocol.

**Verdict: FIX, 9 items. MAIN 1 is not what its name says: in 84 % of its trades the «bounce» and the «break» lie within 250 ms of each other, so it is MAIN 2 bought a second time.** All my numbers on the follow cells are counts, times and entry prices of the gate run (grid 500, LYN out); I opened no result column of them. No engine run.

## 1. Can the two main cells refute the thesis?

**One cell, not two.** Gate cells `bg=x` 1 % and `bg=n`:

| | count |
|---|---|
| `x1` trades whose blow is also an `n` trade | 1 265 of 1 265 |
| entry of `x1` against `n` on the same blow, 25 / 50 / 75 / 95 % | 0 / 0 / +0.11 / +1.67 % |
| same fate at the stop (both stopped or both not) | 91 % |
| blow to the 1 % bounce, median | 1 ms |
| bounce to the break, median / 75 % | 0 / 3 ms |
| bounce to the break under 50 ms / under 250 ms | 79 % / 84 % |
| trades with 250 ms or more between them / 1 s or more | 207 / 125 of 1 265 |

Inside one sweep the prints of the two sides stand 1 % apart in the same millisecond; the engine reads that as a bounce and a break. A pullback that a person or a robot could see happens in about 207 trades a grid.

**The refutation rule and the labels disagree.** `bf:7` drops the thesis when the mean is not above 0; `bf:33` – `bf:35` calls a band across 0 «not visible». A mean of −0.02 R would be both. The rule has to be on the upper end of the band (item 3).

**The mechanism is not tested.** «Fed by forced orders» has no mark in any cell. A plus would show that a break goes on, not why.

**What is known must be said.** `bf:3` «No dollar of these cells has been seen by anyone» is too strong:
- The verifier's record prints, for the gate cells with the old exit, the stop at −106 bps and the MACD exits at +59 / +66 bps (medians). With 66 % and 70 % of the lots stopped, the other lots must bring +2.2 % / +2.6 % on average to reach 0, and +2.6 % / +3.2 % with the real entry. That is about four to five times their median. The gate cells are therefore probably in minus; a mean is not a median, so this is my inference, not a measurement.
- The mirror of the stored entry against (bounce 2 %, 366 trades a grid, held to the other side's MACD exit, before costs): the follower's end is −0.53 % (6/52/21) and −0.78 % (12/104/42) on average. In 79 – 82 % of these trades the price goes 1 % against the follower at some moment. If the stop is always counted first: −0.41 / −0.37 R; the order inside the trade is not known, so this is the lower bound only. By side (6/52/21, end of hold): longs −0.61 %, shorts −0.43 %.
- The exit there is another one, so the mirror does not decide. It says that a plus must come from the exit or from the trigger, not from the side.

**Map cells into step 2:** the rule is written before the run and widened over 192 × 2, so it is not after the fact. Two holes: the direction gets «not seen» although a map cell may still pass (`bf:30`), and nothing separates such a cell from a main one in the final sentence.

## 2. The fill: what is still too good

| what | size | answered in the protocol? |
|---|---|---|
| entry dearer through the book | 10.5 – 19.1 bps, 0.10 – 0.18 R | yes, step 2 |
| waiting for a print of its own side | up to 393 s at the gate | yes, dies after 1 s |
| **entry behind the extreme** | 64 % of `x1` trades fill behind the extreme they «broke», median −0.39 %; with a bounce of 250 ms or more 41 %, median +0.06 % | no |
| **stop in the same second** | of the stopped lots 24 – 27 % leave within 0.25 s, 57 – 60 % within 1 s of the fill | partly: gate (c) looks at the model price |
| **own trace in the book** | the exit walks a book that has not felt our own entry of up to 500 $ a moment before | no |
| volume cap | counts what takers traded, not what rested; read at 500 $, so strict for the smaller size of § 2 | named |
| stop slip known so far | 2 – 5 % stops of the entry against: mean −0.08 … +0.01 %, one in twenty 1.3 – 1.8 %, worst 5.5 %. **Nothing is known for a 1 % stop hit in the same second** | no |

The delay cells are the right control. A follower that is LATE can also be cheaper, since most breaks come back; a delay cell better than 50 ms is then a hint about the trigger, not a proof of robustness.

## 3. The unit and § 5

- **5 $ = 1 % of 500 $: right for «1 или 2%».** Three corrections. With a 0.5 % stop the size stops at 500 $, the planned loss is 2.85 $, so dividing by 5 $ shows 0.57 of the true ratio. The cells carry no size key: the size is applied after the run and must be said so. 2 % (10 $) fits into 500 $ only from a stop of 1.93 % up; at a 1 % stop the most he can risk is 5.35 $.
- **One position at a time** is right and costs little: 1 601 of 1 635 and 1 249 of 1 265 trades remain.
- **§ 5 is usable as a threshold per trade, not in dollars.** Real counts are 1 601 / 1 249, not 1 000. The stored entry against with a 1 % stop had 2.8 SE ≈ 634 $ on 366 trades, that is 2.4 R of noise a trade, not 1.5 × 1.3 = 2.0. Model: 2.8 SE ≈ 0.17 R (`n`) and 0.19 R (`x1`), about 1 320 / 1 170 $ a grid; one side 0.23 / 0.26 R. The new exit is shorter, so the real spread may be smaller.
- With 0.10 – 0.18 R of entry cost, a model-price edge has to be about 0.3 R to be both visible and alive after the book. His bar («реально охуевше») is above that, so the bar is good enough for his question.

## 4. A better main cell

Both ideas use the same blows. Trades needed at 2.4 R of noise: 0.5 R visible = 180, 0.4 R = 280, 0.25 R = 720.

**A. The break that took its time (instead of MAIN 1).** Bounce of 1 %, and at least 250 ms from the last extreme to the break. 207 trades a grid at the gate (95 longs, 112 shorts), so 0.47 R is visible on both sides together and 0.65 R on one. The fill is honest there: 5 – 95 % of entries −0.67 … +1.16 % around the extreme, against −2.50 … +1.93 % for the fast ones. Needs one key (a minimal age). `bb=2` without the age is no substitute: the same millisecond can hold 2 % as well.

**B. Follow where the entry against is proved wrong.** Bounce 2 %, break, and the order goes 1 % or 2 % BEYOND the extreme. From the stored trades (366 a grid):

| order at | trades | goes on 1 % more | 2 % more | 3 % more |
|---|---|---|---|---|
| the extreme | 366 | 62 % | 44 % | 32 % |
| 1 % beyond | 227 | 71 % | 52 % | not counted |
| 2 % beyond | 161 | 73 % | not counted | 34 % |

With a 1 % stop and 0.21 R of costs, break-even is 61 % at 1 to 1, 40 % at 1 to 2, 30 % at 1 to 3. These shares are an UPPER bound: whether the stop came first is not in the table. At the extreme itself the best case is about zero (62 against 61 %); 1 % beyond at 1 to 2 leaves room (52 against 40 %). `bo` exists for the entry against and is refused with `bs=f`; allowing it is a small change.

**Not proposed:** following only the large blows. Mirror by size, bounce 2 %, blow of 8 % and more: shorts (43 a grid) −0.14 / −0.40 %, longs (40) −1.16 / −0.97 % at the end of the hold. Too few trades and no plus. Liquidation marks are for later: they need their own detector check first.

## FIX: exact texts

1. `bf:14`, MAIN 1 →
> | **MAIN 1** | `be4-x1-a250-s1-r12` (blow 4 %, bounce 1 %, at least 250 ms from the last extreme to the break, stop 1 %, slow exit) | does a break after a pullback that can be seen pay the risk |

And under the table →
> Without the 250 ms the cell is MAIN 2 again: at the gate 84 % of its breaks came within 250 ms of the bounce, all 1 265 blows are also trades of `n`, and 91 % share the same fate at the stop. The form without the age stays in the map and is read as a variant of `n`.

If the key is not wanted now: only ONE main cell, `be4-n-s1-r12`, and `x1` goes to the map.

2. `bf:3`, second sentence →
> The follow cells have been run only as a gate on grid 500 with the old exit; their sums were not read. Known from the verifier: stops −106 bps, MACD exits +59 / +66 bps (medians), 66 % and 70 % of the lots stopped. Known from the entry against the same blows (bounce 2 %, 366 trades a grid): the mirror ends at −0.53 / −0.78 % before costs and meets −1 % in 79 – 82 % of the trades. The expectation is a minus.

3. `bf:7`, last sentence →
> The thesis is refuted for a cell when the UPPER end of its band at the model price is below +0.2 R, the known price of the real entry. A band across 0 with the upper end above 0.2 R is «not visible». «Forced orders» is an explanation, no cell tests it.

4. `bf:22` →
> Risk 5 $ a trade (1 % of his 500 $); size = 5 $ / (stop % + both fees), at most 500 $, applied after the run: the cells trade 500 $, and the volume cap is read at 500 $. **R** = the result / the planned loss of that row: 5 $, but 2.85 $ for the 0.5 % stop, where the 500 $ limit cuts the size. Slip beyond the stop is not in the size, so a loss may be more than 1 R. Risk of 2 % is not a separate row: it fits into 500 $ only with a stop of 1.93 % or more.

5. `bf:27`, gate (c), add →
> The same line is printed through the real book, apart for lots stopped within 0.25 s, within 1 s and later (at the gate 24 – 27 % and 57 – 60 % of the stopped lots). The book does not know our own entry: the row «both ends, the exit walks 500 $ deeper» is printed beside it as the strict edge.

6. New gate (d) →
> (d) printed before any result: the share of `x` entries filled behind the extreme and the median distance in % (at the gate 64 %, −0.39 %), and the quantiles of the time from the bounce to the break.

7. `bf:30`, last sentence →
> Both main cells not above 0 on both sides AND no map cell with a widened band above 0 → «not seen with these entries». A map cell that passes step 2 while the main ones do not is written as «found on the map, on seen days»; it is named only if its neighbours by stop and by blow have the same sign, and its next step is a protocol of its own.

8. `bf:43` →
> Counts at the gate: 1 601 (`n`) and 1 249 (`x1`) trades a grid with one position at a time. Noise of the stored entry against with a 1 % stop: about 2.4 R a trade, blocks included. So 2.8 SE ≈ 0.17 R and 0.19 R (about 1 320 and 1 170 $ a grid), one side 0.23 and 0.26 R; for MAIN 1 with the age (207 trades) 0.47 R, one side 0.65 R. This is a model; the run's own 2.8 SE is printed before its sums.

9. Before the start, a line in § 3 →
> (e) `pa=1` and `bt` have their gates in the key card (off = byte-equal; the share of lots that leave by the ridden wave), the head is pushed and CI is green. The cell files are written anew: those on srv hold the 132 rows of the old draft, without `pa`. Names, count and md5 go into this protocol.

## Record lines

- Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - the same place, the other side, with a stop. The label at 1 to 1 follows «минимум 5 прибыль»; the 90 % label follows «винрейт типа 90%+»; sides are apart. «можно на этой заходить когда откат пошел» is what MAIN 1 promises and, without item 1, does not do.
- Speed first: no engine run, no pass over the tape; four short scripts over stored tables. The run itself is about a minute a grid for 48 cells, so 196 cells are a few minutes.
- Drop basis: 5 conditions, 0 checked as detectors, 1 only label. The age of 250 ms is ours and would drop 1 058 of 1 265 trades: they stay in the map as `x1`, so the cost is seen.
- False positive: a plus of `x1` read as «the break pays» when it is `n` (84 % of its breaks); a plus at the model price under 0.2 R; a 1 % stop that is not 1 % in the same second.
- False negative: a mean slightly under 0 drops the thesis at 2.8 SE of 0.17 R; an exit at the first weaker bar may cut the wins the thesis lives on, so `e12` in the map must be read before «not seen» is said.
- Stability (VESSELS § 7): all 27 blocks and all three months hold trades (`n` 714 / 471 / 450, `x1` 543 / 376 / 346).

## Development

1. **MAIN 1 with the age** costs one key and answers his «когда откат пошел» for the first time.
2. **B, the order beyond the extreme** (`bo` = 1 and 2 with `bs=f`, `bb=2`, stop 1 %): four rows. It is the only place where the stored counts leave room above break-even, and it is also a check of the stop of the entry against: what one loses there the other must earn.
3. **Before B, a cheap look:** for the 366 stored trades, which came first after the extreme, −1 % or +1 / +2 / +3 %. One small Rust pass over 366 short windows turns the upper bound into a number; if it falls to break-even, B needs no run.
4. **Late is cheaper?** If `bf=300` beats `bf=50`, the next trigger is a limit order into the first return to the broken extreme, a maker's entry that saves most of the 0.10 – 0.18 R.

Not checked: grids 0, 250, 750; the code of `pa` and `bt` (their verifier's work); CI of 156e974b0; the order of touches inside a trade; the noise of the new exit.

# Addition: re-check of the difference (22.12.2026)

Judged: the protocol @ 0e6d2a45a (`t3/tk1125-distance-reading`), `bg:N` = its line N. The nine texts are in. **Verdict: FIX, 5 short texts. With them in and `bg:32` filled (names, count, md5, code landed), it may be registered without another round.**

Correction of my item 9: the cell files on srv have since been rewritten (196 rows with `pa=1`); they are still not the 222 of this version.

## A. MAIN 3 has the fault MAIN 1 had

`o1` waits for a bounce of 2 % but carries no age. The engine counts prints of one sweep as a bounce: at 1 % it sends 1 265 orders a grid, while my stored table, where 50 ms must pass, has 580. The 227 trades and the shares 71 % / 52 % in `bg:20` come from that stored table, so without an age the cell is not the thing they describe. In the code being written the age (`bk`) works together with `bo` (read, not run).

## B. One side of MAIN 1 or MAIN 3 cannot be seen

The labels are given by side. One side of MAIN 3 has about 113 trades: 2.8 SE ≈ 0.63 R (model). The best its stored counts allow is 0.49 R at the model price and 0.35 R after the book (52 % at 1 to 2, the stop never first). So by side the answer «not visible» is nearly fixed before the run. Both sides together: 0.45 R, just inside. The sides stay apart in every table, as he asked; the sum decides only whether the book is walked.

## C. Is `pa=1` the right exit?

**Keep `r12` as the main one; not `r6`, not three weaker bars; `e12` beside it as a pair on the same entries.** Arithmetic of the histogram on the engine's 250 ms bars, a clean blow of 4 % in one bar and then a steady move (no market data):

| after the blow the price goes | `r6` leaves after | `r12` leaves after | made by then, `r6` / `r12` |
|---|---|---|---|
| nowhere | 1.0 s | 2.25 s | 0 / 0 |
| +0.4 % a second | 1.25 s | 2.75 s | 0.5 / 1.1 % |
| +0.8 % a second | 1.5 s | 3.75 s | 1.2 / 3.0 % |
| +2 % a second | 2.25 s | 7.5 s | 4.5 / 15 % |

- **It measures slowing down, not the end of the move:** a steady ride is left too. With `r6` a ride under about 0.7 % a second cannot reach 1 R, so it does cut the wins the thesis lives on. `r12` reaches 3 R from about 0.8 % a second. Real bars are ragged, so both leave earlier than in the table.
- **Three weaker bars in a row** leave two bars, 0.5 s, later than one: not another exit.
- **`e12`** stays for the next wave: half of its MACD exits come after 6.3 s (`n`) and 6.5 s (`x1`), a quarter after 16 s. It keeps the long rides and also gives them back. Which effect is larger is not counted.
- **How long a big move takes** (stored entry against, 366 a grid): 28 % of the blows went 3 % or more beyond the extreme before the other side's 6/52/21 exit (median hold of those 6.4 s), 32 % before the 12/104/42 exit (11.1 s). These holds are upper bounds of the time to 3 %, so whether 2 – 4 s is too short is open. That is what the pair measures.
- **The stop is less touched by this choice than it seems:** 46 – 51 % of the gate lots are already stopped by 2.0 – 2.25 s; 19 % are stopped later and would mostly leave by `r12` first.

## FIX: exact texts

1. `bg:16` →
> | **MAIN 3** | `be4-o1-s1-r12` (bounce 2 %, the order 1 % BEYOND the extreme, at least 250 ms after the print of the extreme) | does the move go on where the entry against is proved wrong |

and in `bg:20`, after «The forms without the age stay in the map» →
> `o1` and `o2` carry the same 250 ms as `a1` and `a2`: the counts of MAIN 3 come from a table where at least 50 ms had to pass.

In `bg:31`: «`x` / `a` entries» → «`x` / `a` / `o` entries»; and add →
> For `o` also the number of trades beside the 227 of the stored table; fewer than 150 a grid → MAIN 3 is printed, but its label is not read.

2. `bg:35`, after «its book is not walked» →
> For MAIN 1 and MAIN 3 one side is too small to be seen (2.8 SE about 0.65 R), so there the book is walked for both sides when the band of their SUM is above 0. The sides are printed apart; a side is named only by its own band, and a sum that stands on one side says so in its first sentence.

3. `bg:37`, a label before the others →
> 0. (step 1) upper end of the band below +0.2 R → «refuted for this cell»; across 0 with the upper end above it → «not visible at the model price».

4. `bg:10`, at the end →
> Bars are 250 ms. After a blow that stops, `r12` leaves in about 2.25 s and `r6` in 1.0 s; at +0.8 % a second in 3.75 s and 1.5 s (arithmetic). `pa=1` leaves when the move slows, not when it ends.

and in `bg:45`, first →
> for each main cell the pair `r12` against `e12` on the same entries: the difference in R with its band, and of the lots that were 3 R or more in plus at their best print within the `e12` hold, how many end under 1 R by each exit. «Not seen» is not said while the pair stands above 0 for `e12`; then the exit is the next question, not the trigger.

5. `bg:59`, two rows after it →
> | 250 ms from the extreme to the break (`a`, `o`) | ours | 1 058 of 1 265 (`bb=1`), the rest stay in the map as `x` |
> | the order dies after 1 s | ours | 28 of 1 635 (`n`), 2 of 1 265 (`x1`) |

## Record lines of the addition

- Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - MAIN 3 is the nearest to «в другом месте» on the same blows. «лонги надо отделить от шортов»: kept in every table, item 2 uses the sum only to open the book.
- Speed first: no engine run; three short scripts, counts, times and arithmetic. The pair needs no cell more: `e12` is already in the map for all three forms.
- Drop basis: 7 conditions, 0 checked as detectors, 1 only label.
- False positive: MAIN 3 without the age fills on one sweep and is read as «the move goes on»; a sum that stands on one side.
- False negative: one side of 113 trades at 0.63 R; `r12` leaves a steady ride under 0.4 % a second at about 1 R.

Not checked: the code of `bk` and `bo` beyond reading; the count of `o1` in the engine; the order of touches; the real raggedness of the bars.
