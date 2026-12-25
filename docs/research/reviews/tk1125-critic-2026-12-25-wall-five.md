# TK-1125 critic: the wall's own step and "why 5", the page before it is registered, 25.12.2026

**Verdict: FIX, 13 texts. A asks a clock that cannot say no: nothing may print past the old wall before a row lets it. B asks the wrong lots: with a gap under 5 a live lot is a coin that stood 4.7 % off before the blow. The stored 3 % cell asks B properly, and half of "why 5" is answered already.**

Read: `wall-five-draft.md` @ 9e1879648, `wall.md`, `exchange-bound.md`, `new-highs.md`, `mark-mechanics.md`, `recheck-map.md`, `quick-small.md`, `spec-v8-draft.md`.

Scope vs owner words: «почему там именно 5%. нужно доебаться до структуры рынка, выяснить почему 5» - B stays, on a pool that sees both sides of 5; «сначала мвп собирай» - two rows fall away, one count without money comes in.
Speed first: stored orders, fills, marks and the tapes of 75 blows; three readers, under 100 s each on one or two cores at low priority. No engine, nothing fetched.
Drop basis: 4 conditions (LYNUSDT, 8 % and more, within 0.1 % of the wall, index row under 2 s), 4 checked as detectors or counted: no event of three pools lacks a row, 6 of 20 417 blow ends do.
False positive: A's «yes» comes from the exchange's own rule (36 of 100 dealt waits break it, the real ones cannot); B's «the exchange's rule» would come from 333 of the live events, on coins that stood 4.7 % off their index beforehand.
False negative: a true step of 0.3 - 0.8 R is missed on the live lots (error 0.30 R, seen in 80 of 100 only from 0.84); «our grid's number» cannot be reached there at all, the band of + - 0.6 R is twice the border of 0.3.

**No R was opened, by gap or otherwise.** Chances marked «model» take 1.6 R of spread an event and no clusters, so the true ones are worse. A's kinds were opened by me (section 1); they can carry no word any more.

## 1. A, the wall's own step

75 blows, 61 coins, 72 coin-days, 24 falls, 51 rises.

| | any print | the stick's own side only |
|---|---|---|
| past the old wall by 0.02 % within 10 s | 41 | 41 |
| **of them after a turn of 2 %** | **22** | **18** |
| turned 2 %, never past | 34 | 33 |
| neither | 0 | 1 |
| past before the next row (cannot be by the rule) | 3 | 2 |

- **The word is true by construction.** The wall is drawn by the row and the exchange refuses past it. A first print past it can come only after a letting row. That the row lets it go is the rule itself and no finding.
- **The dealt wait breaks that rule:** 36 of 100 dealt passes fall before the row that lets them go. Its chance comes at 27 of 100, the 95th at 38 - 39; the true null has none of those 36.
- **The tie of the touch to the row, your question:** the deal keeps it, for the touch is not moved. But it is not there: 11 of 75 touches stand 50 - 250 ms after the stamp, 15 of 100 with 20 even. The 30 of 100 belong to live fills, not to the wall.
- **The line 0.3 % inwards is no control for "goes on":** all 75 blows pass it, because they are chosen by having come to the wall. As a control of the clock it stands (17 of 100 in the first 250 ms).
- **The three kinds overlap:** half of kind 1 turned 2 % first and came back. By what comes first, **23 of 75 go straight on (31 of 100 [21; 42]) and 51 turn 2 %** (own side; 19 and 56 by any print). So in two cases of three the stick at the wall was over for a trade.
- **Holes looked for:** a blow that never leaves the wall: none, a letting row comes within 10 s for all 75, after 0.9 s at the middle, 1.7 at 90 of 100. A wall that first goes back: 5. The next row leaves it still: 25; moves it on by 0.1 % and more: 39. Rows over 1.5 s apart: none.
- **What it sees:** 39 clean passes, + - 16 points. "Under chance + 16" for a no then asks for a share at chance or under it.
- **"Moved by the row, never by a timer" is so already:** H-537's order moves with every row. The count changes something only by saying whether a stick at the wall is over.
- Known before: of 249 touches 1 % before the wall 109 printed 0.5 % behind it within 10 s (`wall.md`).

## 2. B, why 5

**Answered already, by the size of the blow** (`new-highs.md`, «Why 5»): no step at 5 (+ 0.01 R [- 0.27; + 0.29]), no crowd of ends there (167 / 653, ratio 1.02), **no effect of a round price**. New here is only the gap to the index with our weight.

**The live lots cannot ask it.** Events by gap, all contracts, four grids as one:

| weight 0.25 and more | under 3 | 3 - 4 | 4 - 5 | 5 - 6 | 6 - 8 | 8+ | error of a step at 5 beside a line, R (model) |
|---|---|---|---|---|---|---|---|
| live, by the order's price | 70 | 8 | 38 | 111 | 146 | 93 | 0.30 |
| live, by the last print before the send (the page) | 226 | 98 | 57 | 35 | 31 | 19 | 0.32 |
| the same, fine step | 70 | 54 | 23 | **15** | 9 | 5 | 0.51 |
| 4 % cell, order's price | 102 | 26 | 168 | 142 | 147 | 90 | 0.20 |
| **3 % cell, order's price** | 206 | 181 | 210 | 129 | 131 | 91 | **0.18** |

- **A gap under 5 is another coin, not a smaller stick.** In the 333 live events under 5 the price stood 4.7 % on the other side of the index before the blow, at the middle; the index had followed by over 1 % in 47 of them. In the 3 % cell those under 5 stood at - 0.1: there the gap is small because the blow is small.
- **The page measures the gap in the wrong place.** The last print before the send stands after the bounce of 2 %. The lot is bought at the extreme.
- **+ - 0.3 R is out of reach.** The band of the step on the live lots is about + - 0.6 R. The best pool gives + - 0.35 - 0.4. A lot makes about 0.5 R, so the border that means something is 0.5.
- **In the 3 % cell size and gap can be parted:** at weight 0.25 and more 69 events have a blow under 5 and a gap over it, 90 the other way round. The error of the gap's step with the blow and its own step beside it: 0.20 R; it sees 0.56 R in 80 of 100 (model).
- **"Not there at weight 0" proves nothing** when neither is seen; the difference of the two steps must be off zero: error 0.28, sees 0.8 R (model). So B will most likely end in «our grid's number» or «not decidable». Say it now.
- **Where the exchange's line stands is not known:** 2.5 to 5 % (`mark-mechanics.md`). In a fresh blow the index has not moved yet and the line is 5; on a coin that stands off it shows at 5 x (1 - weight): 3.4 at 0.33, 2.5 for EVAA.
- **A better witness without any R:** do sticks end oftener or more rarely at a gap of 5? 20 411 ends of blows of 2.5 % and more have an index row; at weight 0.25 and more 889 end at a gap of 4 - 5 and 478 at 5 - 6. A window of half a percent holds about 340: it sees a crowd or a hole of about a quarter (model). This asks the structure of the market, the live lots only our own money.

## 3. The words

| word | can it be yes | can it be no | now |
|---|---|---|---|
| A «the row lets it go» | always, by the rule | only below chance | text 4 |
| B «the exchange's rule» | with a step over 0.6 R | - | texts 9, 10 |
| B «our grid's number» | **never on live lots** | - | text 10 |
| B's part 1, 20 events each side | every contract: asked (38 / 111 or 57 / 35); fine step: not asked (7 / 50 or 23 / 15) | | the page does not say which list: text 7 |

## 4. Texts

1. **A, the thesis**, replace: "See: a stick that stands at the wall. Nobody may print past it until a row moves it; that is the rule and no finding. Asked: is such a stick **held** (it goes on when the row lets it) or **over** (it turns)? **Wrong when** it turns oftener than a stick at a line that is no wall."
2. **A, prints and the line**, add: "Only prints of the stick's own aggressors are read (sellers in a fall), else the spread of a rush reads as a turn. «Past» is 0.02 % or one price step, the larger. The bound is of 22 December. A pass before the next row is an error of our wall: counted, out of the clock."
3. **A, the kinds**, replace: "By what comes first within 10 s of the touch: (1) the price goes 0.5 % past the old wall; (2) it turns 2 % from its furthest print since the touch; (3) neither. A pass after a turn is kind 2, counted. Opened already by the critic at 0.02 %: 23 straight on, 51 turned first, 1 neither."
4. **A, the word**, replace: "Beside the wall stand two lines that are no wall, the bound less 2 and less 3 points, each with **all** blows of 8 % and more that came within 0.1 % of it (about 140 and 180). «The wall ends the stick» if the share of kind 1 at the wall is under both lines' with the wider band off zero; «held, not over» if the lower edge of the difference is above - 20 points against both; else «not decidable, sees X». The lines share blows: draws by coin-days and by 3-day blocks take a blow with all its lines."
5. **A, the clock**, a row without a word, in place of the drawn chance: "The first pass, ms after **the stamp of the row that let it**: 0 - 50, 50 - 250, 250 - 1 000, a later row. 0 - 50 = the new wall is in force at the stamp; 50 - 250 = with the wave. Beside it the passes of the two lines after a row that moved 0.1 % and more. 39 passes: + - 16 points."
6. **A, what it changes**, replace: "«The wall ends the stick»: the wall is a place for a way out and for an order against the stick. «Held, not over»: no order at the wall itself, only before it, and T5 gets its page. The order of H-537 moves with every row already."
7. **B, the object**, replace: "The lots of the map's cell P01 (`recheck`, 1701: a blow of 3 % and more, all else as live), every contract, LYNUSDT out, on the old clock of the map; one event = coin, side, start of the blow over the four grids, R the mean of the grids that hold it. Gate: cell 1700 gives 1 344 events and 1701 gives 2 836. The live lots and the fine step are rows. Live events under a gap of 5 are coins that stood off their index before the blow."
8. **B, the gap**, replace: "The order's price (the extreme) over the index of the last row stamped at or before the send, less 1, in %, **the stick's way as plus** (a fall: under the index). Both are known at the send. Beside: the same gap at the reference price before the blow."
9. **B, the model**, replace part 2's first two sentences: "R an event = a line over the size of the blow, a step at a blow of 5, a line over the gap, a step at a gap of 5; events with both between 0 and 10 %. The word reads the last term over its error. Zero: the gap's step moved to 3.0 - 4.25 and 5.75 - 8.0 by 0.25; the borders next to 5 are left out, they hold a part of the same step."
10. **B, the words on R**, replace: "«The exchange's rule»: at weight 0.25 and more the step is off zero, its ratio to its error larger than at every other border, **and the step less the one at weight 0 is off zero**. «Our grid's number»: the band at weight 0.25 and more lies inside + - 0.5 R, a lot's whole mean. Else «not decidable, sees X R». Expected before the read: the step sees 0.56 R, the difference 0.8 (model)."
11. **B, a second word, without R**, add: "Do sticks end at the exchange's 5? The ends of the 20 417 blows of 2.5 % and more (`who-blow/marks25.tsv`) by the gap of the end to the index of the last row: the number in 4.75 - 5.25 over the mean of 4.25 - 4.75 and 5.25 - 5.75, at weight 0.25 and more over the same at weight 0. «A border» if the ratio of the two is off 1 by the wider band; «none» if the band lies inside 0.75 - 1.33; else «not decidable». A row: the same at 3.25 - 3.5, where the line of a weight of 0.33 would stand on a coin that is already off."
12. **B, rows**: strike the round prices ("asked and answered: no effect, `new-highs.md`") and give the push an end: "the furthest print beyond the entry within 10 s after the fill, whether the lot was stopped or not". Add to «Known»: "by the size of the blow the question is closed: no step (+ 0.01 R [- 0.27; + 0.29]), no crowd of ends (ratio 1.02)."
13. **Both**, replace the first two sentences: "Every band is the wider of coin-days and 3-day blocks, also where the text above says coin-days; 4 000 draws, seed 1. Three words: A one, B two (R, ends), Holm over B's two; the weights 0 and under 0.25 are controls and carry none."

## Development

- **What stands already for the owner's question:** by the size of the blow 5 is no border of the market. Sticks crowd at the exchange's 15 and 10 %, not at 5. The gap to the index is the last place where a 5 of the exchange's could hide.
- **If the ends show a border at a gap of 5:** the entry's threshold as a gap, its own page, on the 3 % cell, where both sides of 5 exist.
- **If the wall ends the stick** in two of three: a lot against the stick waits for the turn at the wall instead of standing before it. H-537 stands 1.5 % before it and pays for the 23 that go on.
- **An outsider:** the 333 live events of coins that stood off their index before the blow, a quarter of all lots. Whether they pay like the rest is one cut with no choice in it; a row of its own, not a part of "why 5".

## Not checked

- R of any cell, the ratio of ends at 5, the share of kind 1 at the two false lines, the ms of the pass: not opened, on purpose.
- Clusters are not in the errors of section 2. The weights are of 24 December, the bounds of 22 December.
- Whether the 2 - 3 passes before the next row come from a changed bound or from a wall that takes force later than the stamp.
- The fine step in the 3 % cell: not cut out.

## Reproduce

`kb/task/TK-1125/wall-five-critic/`: `w5.rs` (both parts), `w5s.rs` (A by the stick's own side), `w6.rs` (size against gap, the ends) with their `.txt`; srv `/data/tk1125/critic-small/`, `rustc --edition 2021 -O`. The mark rows lie in memory and go with a restart.
