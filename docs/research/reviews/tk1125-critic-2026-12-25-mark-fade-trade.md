# TK-1125 critic: the wave of the mark as a trade, the page before it is registered, 25.12.2026

**Verdict: FIX, 15 texts. The way in is sound. The way out O1 is not: at + 10 s more than the whole gain of the measured lot lies beyond O1's limit, and with the wide stop no lot of O1 can win what it risks. The books must be whole before a day's $ can be summed.**

Read: `mark-fade-trade-draft.md` (master), `mark-fade-book.md` @ 583f55677 (no verifier yet), the verifier's record on `mark-fade` @ cf57e05b2, `spec-v8-draft.md`, `reject-news.md`. Counted: `tr.rs` over the open half's lots (`lots.tsv`, rule 1, half 0) and `book.tsv`. **No cell of the page was run. The closed half was not read.**

Scope vs owner words: «если 5 стоп, тогда должна быть минимум 5 прибыль» - three of the six cells cannot keep it (point 1); «таймер мне совсем не нравится» - O2 may be a clock in practice (point 1); «сначала мвп собирай» - still six cells, nothing added to the choice.
Speed first: stored tables, one Rust reader, about a second; no tape, no engine, no book fetched.
Drop basis: 9 conditions (the row's six of `mark-fade-draft.md`, fine step, 5 $ at the stop, live first), 7 checked as detectors or counted, 2 only label (live first: the resting orders are not counted; lots standing past the end of a block).
False positive: the entry was found on these lots; on the other half the fine step gave 0.44 for 0.55. A cell chosen by the largest of six is higher still. Expect less than it shows.
False negative: O1 as written would come out bad and would be read as «the wave cannot be traded without a clock», though it is the place of the limit.

All counts: fine step, open half, 1 407 lots, others' prints, 0.07 % off, unless said.

## 1. The six cells against his words

| | stop 1/2 push | 1 push | 2 pushes |
|---|---|---|---|
| risk from the entry, 10 / 50 / 90 of 100, % | 0.23 / 0.44 / 1.03 | 0.43 / 0.76 / 1.75 | 0.82 / 1.41 / 3.40 |
| O1: most it can win over what it risks, middle | 1.49 | 0.82 | **0.43** |
| O1: lots that can win at least their risk, before / after fees, of 100 | 71 / 59 | 35 / **0** | **0 / 0** |
| O1: wins needed to stand at zero, middle | 46 of 100 | 59 | **73** |
| size, mean; lots at 500 $ | 485 $; 87 of 100 | 441; 63 | 333; 19 |

- **O1 x 2 pushes is the hack he names:** risk 1.41, reward 0.55. O1 x 1 push breaks his words too, for every lot after fees. O1 x 1/2 push keeps them on 59 of 100.
- **O1 stands where the money begins, not where it ends.** At + 10 s 53 of 100 lots are past the last print before the stamp, on the mean by 1.43 %. What lies beyond it is **0.75 % a lot of all lots; the whole lot makes 0.55.** The furthest run our way is 1.53 % at the middle, the room to O1's limit 0.55. The same lots with the gain cut at that print, seen at + 10 s only: - 0.19 [- 0.39; + 0.02]. (O1 itself does better: lots that touched the print and came back are losses here.)
- So **the thesis is wrong about the source:** the money is not the push coming back. It is the return of the whole run before the row (1 % and more in 10 s). The verifier took away the proof of «given back» on the closed half as well. «Done when the price is back at the last print before the stamp» must go.
- **O2 has no clock in its words and one in practice:** in live 90 of 100 of its exits come 5 - 16 s after the fill, 10.3 at the middle, and + 10 s is the very form measured here. H-553 is counting that now.
- The stops: the furthest run against us within 10 s is 0.73 % at the middle. The stop at 1/2 push is inside it for more than half of the lots, 1 push for about half. At + 10 s itself 24 / 19 / 13 of 100 lots stand past the three lines.

**Six cells stay six: O1 becomes a limit at one risk** (text 2). It keeps his words on every lot by construction, has no clock and no place taken from the open half's result. The old O1 is printed as a row.

**O1 without hindsight, state by state**

| state | as written | needed |
|---|---|---|
| never reached | stands until O2's break: no hindsight | fine |
| the price is already at or past the limit at the entry | not said: 2.1 of 100 lots, 2.8 with less room than the fees | gone with the new O1; the row: market at once |
| reached between the fill and the limit's arrival | not said; a robot learns of the fill 4 ms later, the limit flies 4 more | text 4 |
| partly filled | not said; «strict pass» fills all | text 5 |
| reached while the market order of the stop or of O2 flies | not said: both would fill and turn the lot over | text 5 |
| stop and limit in the same ms | not said | text 5 |

## 2. Which delay carries the word: **+ 350 ms**

Both news (the row, the last print up to + 200 ms) in by the send, 1 400 fine lots, of 100:

| way in at | + 250 | + 300 | + 325 | + 336 | **+ 350** | + 400 | + 500 |
|---|---|---|---|---|---|---|---|
| recorder's raw stamps, **nothing taken off** | 0.0 | 1.7 | 30.9 | 88.2 | **95.9** | 96.3 | 97.6 |
| half of its distance taken off | 4.0 | 96.1 | 96.3 | 96.4 | 96.4 | 97.2 | 98.0 |
| all of it | 96.2 | 96.5 | 96.9 | 97.2 | 97.5 | 97.8 | 98.2 |

- At + 250 the word hangs on one guess: take off the whole distance and 96 are in, take off half and 4 are. At + 350 it hangs on nothing: a recorder that stands far away had them.
- The price of it is small: by prints + 0.551 -> **+ 0.465 [+ 0.380; + 0.568]**; by the book + 0.436 at + 300 and + 0.343 at + 400, so about + 0.39 (read between, not counted).
- Waiting longer buys nothing: + 400 brings 0.4 of 100 lots more.
- The choice is made on one delay. + 250 (what our own server may give), + 300 and + 500 are rows for the chosen cell only, not for all six.

## 3. What the cells will lose, and whether the page shows where

| step from the measured form | what it takes | shown? |
|---|---|---|
| + 250 to + 350 | about 0.09 of 0.55 (measured by prints) | rows at + 300, 400, 500; not + 350 |
| the book | 0.115 (measured) | step 1 |
| **the way out** | **the most:** O1 cuts off up to 0.75 a lot; O2 unknown | only as a finished cell |
| **the stop** | second: over half / about half of the lots touch the first two; what they would have made is lost | one row «no stop, + 10 s», mixed with the change of the way out |
| size by risk | 485 / 441 / 333 $ for 500; the biggest pushes lose most, and lots with room over 0.6 make 0.79 a lot against 0.36 | no |
| one deposit | at a hold of 10 s little: 1 375 of 1 407 lots stay. Without a clock unknown | «the most lots at once» |
| live first | 149 of 1 408 lots have a live lot open in their 10 s | only the sum of both |

**No.** The page prints the two ends. Text 9 asks for the stairs: the same lots, one change a step.

## 4. Can the choice be made on these lots

- **«Above zero»: yes, if a cell keeps over half.** Spread 12 $ a lot, the error of the mean by blocks 0.31 $ (every fine lot, by prints). Seen in 80 of 100 (model): **1.1 $ a lot (0.22 %) at Holm's first step, 0.9 $ at the last.** The measured form at + 350 by the book is about 1.9 $.
- **Not with the books as they are.** 833 lots are priced, the drawn ones weigh 4.56: worth 492 even lots. Worse, **a day's $ and a deposit's path cannot be summed from a draw.** Missing are 291 coin-hours with 574 fine lots. The 300 drawn hours took 56 s and 4.6 GB in memory: fetch them all, and the weights go.
- **«Which of the six»: no.** Mean over SD of the daily $ of the measured form is 1.05 [0.74; 1.55] on 40 days. Two ways out as far apart as + 10 s and the cut at the print differ by 1.30 with an error of 0.23: it sees 0.64 (model). Neighbours will differ by a tenth or two. The largest of six is then mostly luck.
- «A neighbour has the same sign» keeps nothing out: the cells hold the same lots, their signs go together.
- Hence a cell named beforehand (text 8).

## 5. Texts

1. **Thesis**, replace: "See: a run of 1 % and more in 10 s, a row of the mark that moved 1 % and more with it, and a push behind that row. Do: stand against the run when the wave has passed. Why: the forced orders of that second are through and the run comes back. **Dead when** the price goes beyond the furthest print by the stop. **Done when** the lot has won what it risked, or the run back has lost its colour."
2. **O1**, replace: "a limit on our side of the entry as far away that the gain after fees equals the loss at the stop after fees: risk + 0.12 % (0.07 at the stop, 0.049 at the limit). It stands until O2's break; at the break it is taken back and the lot leaves by market. The return to the last print before the stamp is a row at each stop, no cell."
3. **The way in**, replace the second sentence: "Market at **+ 350 ms** by the book, sent at + 346; this row carries every word and the choice. Rule 1's push is still read at + 200 ms. For the chosen cell alone, rows: + 250, + 300, + 500. A lot whose two news were not in by the send on the recorder's raw stamps (about 4 of 100) stays in and is counted; the word is also read without them."
4. **The clock**, add: "One clock, as cell 3404: we know a print 4 ms after it, an order flies 4 ms. The furthest print is the furthest from the stamp to 4 ms before the send, or our own entry if that is further. The stop and the limit are sent at the news of the fill (+ 4 ms) and act from + 8. At that news we look back: a print since the fill at or beyond the stop, and the lot leaves. The stop leaves by the book 8 ms after the touch, not 4. A limit that is already passed at its arrival is filled at market by the book, fee 0.035."
5. **Two orders at once**, add: "The limit is filled by the first print strictly beyond it. If less than our size printed beyond in that ms, the lot is counted, and a row gives the $ when only that part fills and the rest waits. Every market order may only reduce the lot: a limit passed while it flies has closed the lot, and the market order does nothing. In one ms the order of the tape decides."
6. **O2**, add: "Exactly the live reader's (`mr`): until the histogram has crossed zero into our favour only the stop works; an entry already in our colour waits for a new cross; the bars are warmed on the same tape. Gate: the reader gives back the exits of cell 3404 on its own stored lots, lot by lot. Printed: the seconds from the fill to O2's exit, 10 / 50 / 90 of 100, and how many lots waited for a new cross. Beside, a row: the same lots by a plain clock at that middle. If the clock does as well, the page says «in practice a clock» and claims no event."
7. **The lots**, add: "Every fine coin-hour of the open half without a book is fetched into memory (291, and the next hour while a lot still stands). All six cells and all rows are read on the same lots, unweighted. Hours the vendor lacks are counted, their lots are out of every cell alike. Fewer than 90 of 100 lots with a book: no choice."
8. **Chosen**, replace: "Named now: **the stop 1 push, O1.** It goes to new days if its $ a lot stands above 0, wider band, p by Holm over the six. Another cell takes its place only if it passes the same and its mean over SD of the daily $ is above the named one's with the paired band off zero, blocks of 3 days. If the named one fails and others pass: the narrowest stop among them. None: said so."
9. **The stairs**, new, first table of the note: "$ a lot, $ in all, lots, the furthest fall, on the same lots: (a) + 250, prints, + 10 s; (b) the book; (c) + 350; (d) the stop, out at + 10 s; (e) the way out; (f) 5 $ at the stop; (g) one deposit; (h) live first. One change a step, for the named cell and for the chosen one."
10. **One table for the word**, add: "The word is read on the lots of the one deposit without live (step g): $ a lot and the daily $ alike, a day without a lot is 0, 40 days. Every lot at 500 $ without the deposit's bound, and both strategies together, are rows."
11. **One lot a coin, one deposit**, replace «one lot a coin: rule 1 with its amendment»: "The 10 s hold of rule 1 falls away: a coin is taken until its lot is out. One wave lot over all coins; a row that comes meanwhile is skipped and counted; two in the same second: the one with the earlier stamp, then the name."
12. **The end of the hours**, add: "A lot still open when its open block of days ends leaves by the last book before midnight and is counted: no price of a closed block is read. The same for a delisting's last half hour and for a tape that stops."
13. **Live first**, replace from «the live strategy's order goes first»: "The live side is read by each of its four grids and the four sums divided by 4. No wave lot opens while a live lot is open **or a live order rests.** If live wants to send an order while a wave lot stands, the wave lot leaves by the book first and live's order goes 4 ms after the news: the moved order is read again, not taken from the store. Printed: how many wave lots this keeps out and cuts short, how many live fills are lost." If this needs the engine: "the live lots lost are only counted, and the sum of both is called an upper edge."
14. **Rows beside**, replace «within 60 s»: "in the 60 s before the stamp". Add: "the chosen cell on the five nearest quiet seconds out of every quiet second of the half (the verifier's pool), so that it is seen whether the mark is needed; by size of the room; buy and sell apart with their share of the $" (sells + 0.65, buys + 0.23 with a band over zero).
15. **Fees and what to expect**, add: "Market 0.035 %, limit 0.014 %, each way. The rows and the push were found on these lots: on the other half the fine step kept 0.8 of its size. The number that goes to new days is written as «seen X, expected at most 0.8 X»."

## Development

- **Best form to run:** + 350 ms, stop 1 push, a limit at one risk. What works in it: the run comes back further than the push, and the fine step has our 500 $.
- **Next if it passes:** 1.5 and 2 times the risk, his «желатеьно соотношение 1к1.5 или 1к2»: the furthest run our way (1.53 at the middle, 3.81 in the best tenth) leaves room. A page of its own.
- **Next if every stop kills it:** the lot smaller and the entry later, after the first print back our way, so that the stop stands behind a turn and not in the run.
- **The big rooms** (over 0.6 %: 625 lots, + 0.79) carry 63 of 100 of the money. Known at the entry; a row now, a size rule later.
- Before money: our own server's stamps of the row and the prints in the same seconds. One day of listening settles point 2.

## Not checked

- No path inside the 10 s: how many lots touch each stop or each limit is from two separate spreads, not lot by lot.
- `mark-fade-book` has no verifier; its book prices were taken as they are. My recount of its mean gives + 0.470 (833 lots) for its + 0.472 (834).
- How often a live order rests while a wave comes; whether the exchange lets both stand on 500 $.
- Where the recorder stands and whether its clock is right; the exchange's own delay in a rush.
- My record of this night (`tk1125-critic-2026-12-25-mark-protocol.md`) said «given back on both halves»; the verifier showed its zero was picked with hindsight. On the closed half: not decidable.
- New looks at the open half for the ledger: gain cut at the print, four sizes of the room, early and late news (7 cells).

## Reproduce

`kb/task/TK-1125/mark-trade-critic/tr.rs`, `tr.txt`; srv `/data/tk1125/critic-small/tr.rs` (`rustc -O`; arguments `mark-fade/out/lots.tsv`, `mark-fade/book/book.tsv`).

## Delta, 25.12: the rewritten page @ 3238c7b52

**FIX, 8 sentences. With them word for word it is PASS, no further reading; one of them mends my own text 4.** Texts 1 - 15 are in place, 13 in the short form agreed. The coordinator's own additions: the title is right; «risk = from the entry to the stop line» is right and no hindsight; «four grids, sums divided by 4» is right; the bracket under the thesis reads wrongly (D2); 0.6 % for the room is a border taken from my table of results (D8).

- **D1. The clock (my mistake in text 4).** Cell 3404 does not work so. Its 4 ms hold both ways, the print to us and our order back (`reject-news-draft.md`: f + g = d = 4 ms); its stop leaves 4 ms after the later of the touch and the news of the fill (`stopnews.rs`, `moved_exit`). «8 ms after the touch» contradicts «as cell 3404» and makes every stop dearer than live's. Replace the first five sentences of «The clock»: "One clock, as cell 3404: 4 ms hold both ways, a print to us and our order to the exchange; the news of our own fill comes 4 ms after it. The furthest print is the furthest from the stamp to + 346 ms, or our own entry if that is further. The stop and the limit are sent at the news of the fill; the limit stands from the fill + 8 ms. A touch is a print at the stop line or beyond it. The lot leaves by the book 4 ms after the later of the touch and the news of the fill, also when the price is back inside." The way out by the colour: 4 ms after the bar's close.
- **D2. The bracket:** "(The earlier thesis, «the push is given back», was wrong about the source: at + 10 s the lots past the last print before the stamp have 0.75 % a lot of all lots beyond it, more than the 0.55 the whole lot makes; the others lose.)"
- **D3. «What it can see»:** 0.64 is no $: "which of the six is better, only a difference of 0.64 in the mean over SD of the daily $ (the measured form has 1.05)."
- **D4. Size**, now a circle (the size needs the entry, the entry needs the size): "The size is set at the send: 500 $, less when the way from our side's best price in the book at + 346 ms to the stop line, plus 0.07 %, would cost over 5 $. The fill does not change it; the stop line and O1's limit are set from the mean price of the fill."
- **D5. The stairs** against «a coin is taken until its lot is out»: "Steps (a) - (f) read rule 1's own lots, each alone, also when two of one coin stand together without a clock. The bound of one lot a coin and one over all coins comes in at step (g) and changes the list of lots there; the list is printed for each cell."
- **D6. Chosen**, two silent places: "If several cells pass the test against the named one, the one with the largest mean over SD. The narrowest stop among them, and at one stop O1 before O2. p = twice the share of draws at or under 0, the larger of the two bands' (3-day blocks, coin-days), 4 000 draws, seed 1."
- **D7. Beside live:** "The wave's path is walked four times, once beside each grid, on the 40 open days alone, and the four sums are divided by 4. A live fill is known 4 ms after it and the wave lot leaves by the book 4 ms later: for these 8 ms both stand, counted. A live lot is «lost» when its order was sent or rested while a wave lot stood; it stays in the sum, therefore the upper edge."
- **D8. Two borders:** "A lot's $ belongs to the UTC day of its way in; a lot may pass from one open block into the next." "The 0.6 % of the room was read off results on these lots: a row, no size rule comes of it without new days."
