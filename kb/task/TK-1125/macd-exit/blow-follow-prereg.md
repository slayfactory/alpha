# TK-1125: the entry WITH the blow, a short stop and the size from the risk - pre-registration (22.12.2026)

Written before the run. The follow cells have been run only as a gate on grid 500 with the old exit; their sums were not read. Known from the verifier: stops −106 bps, MACD exits +59 / +66 bps (medians), 66 % and 70 % of the lots stopped. Known from the entry against the same blows (bounce 2 %, 366 trades a grid): the mirror ends at −0.53 / −0.78 % before costs and meets −1 % in 79 – 82 % of the trades. **The expectation is a minus.** Critic: `docs/research/reviews/tk1125-critic-2026-12-22-blow-follow-prereg.md`, its nine texts and the five of its second round are in. H-486.

**Owner words.** «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «профессиональные скальперы выдерживают огромный риск ревард при просто убожеском винрейте, торгуя с коротким стопом …» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «короче покрути по всякому необязательно заходить прям на сведующей свече где все уже кончилось можно на этой заходить когда откат пошел» · «лонги надо отделить от шортов»

**Thesis.** A blow of 4 % in a second that breaks its own extreme after a bounce is fed by forced orders (stops, liquidations) and goes on further than a short stop costs: few wins, each several times the risk. **Against it:** 70 % of the lots of the gate cell leave by the 1 % stop; the entry against the same blows was the one with 57 – 63 % wins; the fill is a taker's in the worst second of the day. The thesis is refuted for a cell when the UPPER end of its band at the model price is below +0.2 R, the known price of the real entry, and its lower end is not above 0. A band across 0 with the upper end above 0.2 R is «not visible». «Forced orders» is an explanation, no cell tests it.

## 1. Cells
Entry: `bs=f`, blow `be` % inside 1 s, on the site's coins and hours, one price (`np=1`), taker 50 ms after the trigger, print + 2 ticks, 3.5 bps on both ends. `x bb` = the order goes at the first print beyond the extreme after a bounce of `bb` %, while the 6/52/21 wave lives; `n` = at the blow itself. Stop `ihs` from the fill, always awake. No clock in the exit; the order itself dies when no print of its side comes within 1 s after the flight. Exit: the break of the wave the lot RIDES (`pa=1`): entered in the favourable colour, it leaves at the first weaker bar; entered in the other colour, it waits for the cross as rule P does. `r6` = 6/52/21, `r12` = 12/104/42. `e12` = rule P as it stands (В-354), which waits for a new cross: 74 % of these lots enter inside the wave (against the blow: 8 %), so it leads them by the NEXT wave. `pa=1` is ours; В-354 was said about entries against the move. Bars are 250 ms. After a blow that stops, `r12` leaves in about 2.25 s and `r6` in 1.0 s; at +0.8 % a second in 3.75 s and 1.5 s (arithmetic). `pa=1` leaves when the move slows, not when it ends.

| | cell | question |
|---|---|---|
| **MAIN 1** | `be4-a1-s1-r12` (blow 4 %, bounce 1 %, at least 250 ms from the last extreme to the break, stop 1 %, slow exit) | does a break after a pullback that can be seen pay the risk |
| **MAIN 2** | `be4-n-s1-r12` | the same at the blow, no waiting |
| **MAIN 3** | `be4-o1-s1-r12` (bounce 2 %, the order 1 % BEYOND the extreme, at least 250 ms after the print of the extreme) | does the move go on where the entry against is proved wrong |
| delay | MAIN 1 – 3 with `bf=150` and `bf=300` | the owner's robot is slower than 50 ms, by how much is not known |
| map | forms `x0.5`, `x1`, `x2`, `n`, `a1`, `a2`, `o1`, `o2` × blow 3 / 4 / 6 × stop 0.5 / 1 / 2 × `r6`, `r12`, `e12` = 216 | where, if anywhere |

Without the 250 ms a bounce cell is MAIN 2 again: at the gate 84 % of the breaks of `x1` came within 250 ms of the bounce (both sides of one sweep, a millisecond apart), all 1 265 blows are also trades of `n`, and 91 % share the same fate at the stop. The forms without the age stay in the map and are read as variants of `n`. `o1` and `o2` carry the same 250 ms as `a1` and `a2`: the counts of MAIN 3 come from a table where at least 50 ms had to pass. MAIN 3 comes from stored counts of the entry against, an upper bound (the order of the touches is not known): 1 % beyond the extreme 71 % go on by 1 % and 52 % by 2 % (227 trades a grid); break-even with a 1 % stop and 0.21 R of costs is 61 % at 1 to 1 and 40 % at 1 to 2.

222 cells on bar grids 0 and 500. Days 1 Oct – 18 Dec 2026, LYN out. No other month is opened (В-358). The 1 % stop is ours, the middle of the map; no main cell was taken from a result of this entry.

## 2. Unit
Risk 5 $ a trade (1 % of his 500 $); size = 5 $ / (stop % + both fees), at most 500 $, applied after the run: the cells trade 500 $, and the volume cap is read at 500 $. One deposit of 500 $, first come: a second position is taken only while both sizes fit into it (stops of 2 %: under 1 % of the trades). **R** = the result / the planned loss of that row: 5 $, but 2.85 $ for the 0.5 % stop, where the 500 $ limit cuts the size. Slip beyond the stop is not in the size, so a loss may be more than 1 R. Risk of 2 % is not a separate row: it fits into 500 $ only with a stop of 1.93 % or more. The sum of the grids / 2. Band: 3-day blocks, 4 000 draws. Longs and shorts by the ORDER's side, two strategies; the sum is a reference line.

## 3. Gates before a number is read
- (a) the gate cells of the card repeat (1 813 and 1 316 fills on grid 500, less the orders that now die after 1 s: counted); `bs` off byte-equal (done, the verifier).
- (b) no fill later than 1 s after the flight; every fill at or after the trigger + flight, at a print of its own taker side or worse; no fill at the trigger's price unless a print stands there: counted on all lots of MAIN 1 – 3, 0 exceptions.
- (c) a stop fills at the first print beyond it + 2 ticks: the mean loss of a stopped lot in % is printed beside the stop. More than 1.5 × the stop → the word «стоп 1 %» is not used, the real loss is. The same line is printed through the real book, apart for lots stopped within 0.25 s, within 1 s and later (at the gate 24 – 27 % and 57 – 60 % of the stopped lots). The book does not know our own entry: the row «both ends, the exit walks 500 $ deeper» is printed beside it as the strict edge.
- (d) printed before any result: the share of `x` / `a` / `o` entries filled behind the extreme and the median distance in % (at the gate 64 %, −0.39 %), and the quantiles of the time from the bounce to the break. For `o` also the number of trades beside the 227 of the stored table; fewer than 150 a grid → MAIN 3 is printed, but its label is not read.
- (e) `pa=1`, `bt`, `bk` and `bo` have their gates in the key card (off = byte-equal; the share of lots that leave by the ridden wave), the head's CI is green and the verifier has said LAND on it before a number is read (the engine may start on the same binary while the review runs; a RETURN that touches the binary voids the run). Srv `/data/tk1125/blow-follow/`: `bin/new` md5 8d25411bd67aa3190eb216761167132f (code of 1c89c0186), `cells-follow-p0.tsv` 6004eb5ae2480f00395c12c0c74326cd and `cells-follow-p500.tsv` e640a5ee5a7d0f95b1c20086c31a3d84, 222 cells each, all rows parse on this binary; `cells-follow.names` 0b2f2830516b82d1f79821197a2261b0; `run-follow.sh`. The gate counts of the merged head stand in `kb/task/TK-1125/blow-follow-keys.md`; `o1` with a 4 % blow has 272 fills a grid without LYNUSDT, above the floor of 150.

(a), (b) or (e) failed = no reading. (f) Unknown books, at the entry or at the exit, ≤ 5 % of the lots of a walked cell; they keep the model price and are counted; more → that cell has no step 2. «150 a grid» is the mean of the two grids.

## 4. Reading, in two steps
**Step 1, model price** (prints + 2 ticks). Known before the run: this price is too good. Against the stored real book the whole entry is 10.5 – 17.6 bps dearer at the blow and 12.0 – 19.1 bps dearer at the break (verifier, 1 543 and 1 219 orders of grid 500), about 0.10 – 0.18 R of a trade with a 1 % stop. So step 1 can only throw out: a side that stands there with less than 0.2 R a trade is not named as a hope. A side of a main cell whose band is not above 0: its book is not walked. Order of the words for a side of a main cell at the model price: band above 0 → its book is walked, whatever its upper end; else upper end below +0.2 R → «refuted for this cell»; else «not visible at the model price». R a trade = the $ of the band / the number of trades / the planned loss of the row. For MAIN 1 and MAIN 3 one side is too small to be seen (2.8 SE about 0.65 R), so there the book is walked for both sides when the band of their SUM is above 0. The sides are printed apart; a side is named only by its own band, and a sum that stands on one side says so in its first sentence. «Not seen with these entries» is said at the end: when no side of a main cell has label 1 or 2 and no map cell passes step 2. A main cell that stood at the model price and is across 0 in the book → «есть только по ценам модели». A main cell walked for its sum alone gets the label of each side and, for the sum, only the band. A map cell that passes step 2 while the main ones do not is written as «found on the map, on seen days»; it is named only if its neighbours by stop and by blow have the same sign, and its next step is a protocol of its own.
**Step 2, real book** on both ends (`book walk --entry taker`): only for the sides that stood in step 1, and for the map's cells whose WIDENED band (sup-t over 216 cells and 2 sides) is above 0. The reading of a cell is step 2 only.
«Band» in the labels 1 – 3 is the plain band for a main cell and the widened one (sup-t over 216 cells and 2 sides, on book prices for the walked cells, the same factor) for a map cell. Mean win / mean loss is in dollars of the sized trades. Label 4 is read at the model price in step 1; such a cell is walked and named with both shares.
Labels of a side (0 after step 1, the others after step 2):
0. (step 1) as ordered in step 1;
1. band above 0 AND mean win / mean loss ≥ 1 → «проходит его планку 1 к 1», with the ratio, the share of wins and R a trade; ≥ 1.5, ≥ 2 and ≥ 3 are named as such;
2. band above 0 AND ratio < 1 → «в плюсе, но планку 1 к 1 не проходит»; not offered;
3. band across 0 → «not visible»;
4. share of wins ≥ 90 % in any cell with at least 100 trades → named, with МПУ and the ten worst beside it, since a far stop is the usual way to such a share (В-363).
The word «зарабатывает» is not used: the days are seen, though not with this entry.
- **Delay:** read on the same price as the label, by side: above 0 at 50 ms and across 0 at 150 ms → «держится только на 50 мс»; above 0 at 150 ms and across 0 at 300 ms → «держится до 150 мс».
- **Without the best ten trades**: a strategy of rare big wins rests on them by construction, so this line is printed with the count of trades that make half of the plus and by month; it decides nothing, but a cell whose ten best are more than the whole result says so in its first sentence.
- Printed beside: for each main cell the pair `r12` against `e12` on the same entries: the difference in R with its band, and of the lots that were 3 R or more in plus at their best print within the `e12` hold, how many end under 1 R by each exit. «Not seen» is not said while the pair stands above 0 for `e12`; then the exit is the next question, not the trigger.
- Also: exits by kind; МПУ and МПП; the ten best and ten worst by name (GMT+4); months; best three coins; the longest run of losses in a row and the drawdown in % of 500 $; the same trades at a fixed 500 $; messages a second (taker orders only, no resting limits).

## 5. What the bar can see
Counts at the gate: 1 601 (`n`) and 1 249 (`x1`) trades a grid with one position at a time. Noise of the stored entry against with a 1 % stop: about 2.4 R a trade, blocks included. So 2.8 SE ≈ 0.17 R for MAIN 2 (one side 0.23 R), 0.47 R for MAIN 1 (207 trades; one side 0.65 R), 0.45 R for MAIN 3 (227 trades). This is a model; the run's own 2.8 SE is printed before its sums. His bar «реально охуевше» is above that. «Not visible» is not «absent».

## 6. Trials
222 cells × 2 sides here. The same days carried thousands of cells of the ladder and of the entry against; none with the move. Three main questions by side, Holm printed beside, decides nothing.

## 7. Drop basis
| rule | whose | cost |
|---|---|---|
| site's coins and armed hours | ours, the engine's | the same blows as the entry against: 1 819 on grid 500 |
| volume cap `fc=100` | ours | 6 of 1 819 |
| one deposit of 500 $, first come | his 500 $ | counted in the run |
| wave dead before the break | ours | 438 of 1 819 (`bb=1`) |
| 250 ms from the extreme to the break (`a`, `o`) | ours | 1 058 of 1 265 (`bb=1`), the rest stay in the map as `x` |
| the order dies after 1 s | ours | 28 of 1 635 (`n`), 2 of 1 265 (`x1`) |
| LYN out | his | – |

## 8. Speed
The entry against took 62 s a grid for 48 cells (measured); the book only for what stood in step 1. Rust throughout.
