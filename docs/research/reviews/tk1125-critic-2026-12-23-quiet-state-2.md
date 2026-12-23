# TK-1125 critic: the hold after a stop, cells S2 and S3 (`kb/task/TK-1125/quiet-state-2-draft.md`, `t3/tk1125-records-4`), 23.12.2026

**FIX, 8 texts; PASS once they are in word for word. S2 is a clean event and can be coded. But it does not make «one wave, one lot»: up to 18 lots a fall stay, on the fine step too. S3 lets go after 0.2 s at the median and is S1 again. And condition (c) fails 1504 itself, once the falls are measured by one ruler.**

Scope vs owner words: «таймер мне совсем не нравится» - S2 replaces the clock by our own exit, § 3; «лучше макди покрути или еще какие такие идеи индикаторные» - S2 is that, no new number; «опять взлом системы за счет риска» - the falls are counted by one ruler for every cell, and the bar is read at 1504's drawdown, §§ 2, 4.
Speed first: one Rust reader over the lots of S1, three parts of about a minute, scripts of under a minute; no engine, no lock. S3 is taken off the turn: one cell less.
Drop basis: 2 conditions, 0 checked as detectors, 2 only label: the hold of S2 and the hold of S3 after a stop. Only the number of the lots they refuse is counted; their money is left out on purpose, the cell has to be read blind.
False positive: with new lots that earn nothing S2 still meets (a) with IRYSUSDT in 47 % of draws; without the coin in 15 %.
False negative: a cell whose new lots are as good as 1504's own fails the page's three conditions in 74 % of draws, nearly always by (c).

Object: the logs of 1504 and S1 (1951), four grids, counts divided by 4, before the deposit unless said. S2 and S3 are laid over S1's log: a blow of S1 inside the hold, or before the 5 % are made anew, is refused; a refused lot holds nothing. No money of S2 or S3 was printed.

**A correction of my own record on S1.** I wrote that the 60 s bound a fall at 3 lots. That came from the ruler: a chain was "a blow under 60 s after the last end", and a clock of 60 s cuts such chains by itself. By the falls of S1 (the span of each S1 chain) 1504 has up to 6 lots in a fall.

## 1. Is S2 defined
- **The turn.** Rule P on closed bars of 0.25 s, 12/104/42, counted from the bar of the lot's fill: the histogram first crosses to the lot's side, then the first bar lower than the one before. Entry price, stop and size are not in it. My own MACD gives the stored exit of 3 548 of 3 548 lots of S1 that left by the signal.
- In 98.7 % of the 4 762 stops the cross had not come yet when the stop fired. So the hold is nearly always the whole way: the fall slows, the histogram turns, then weakens once.
- **Before the stop's own bar: no.** An earlier turn would have closed the lot. One case is open in the text: the stop is triggered, our side does not print, and the bar of the turn closes before the exit print. 6 stops of 4 762, one by more than a bar. The later of the two has to count.
- **A new extreme beyond the stop changes nothing in S2**: the MACD does not know our price. Counted again from each new extreme (as the order's life does) the hold is 10.0 s instead of 9.7 at the median and refuses 351 lots a grid instead of 341.5. Not worth a cell.
- The turn came within an hour after every stop, and so did the bounce of S3. "Never" is a rule for the end of the tape only.
- **S3 is not defined to the print**: the extreme since the trigger, the exit or its print; no 4 ms. I took the exit's print.

## 2. What they refuse
| a grid | S1 | S2 refuses | S3 refuses |
|---|---|---|---|
| blows, every contract / fine step | 5 054 / 1 213.5 | 517.5 / 114.3 | 101.5 / 18.8 |
| lots | 2 077.5 / 575.2 | **341.5 / 83.8** | 64.5 / 13.8 |
| of them lots of 1504 | | 9.5 / 2 | 0 / 0 |
| new lots against 1504 that stay | | 441 / 84.8 | 709 / 152.8 |
| blows of its own, S1 was held then (no lot known) | | 60.5 / 13 | 108.5 / 13.3 |
| held after the exit, s: 5 / 50 / 90 % | | **2.7 / 9.7 / 18.0** | 0 / 0.2 / 3.4 |

One ruler, the falls of S1, before the deposit:

| lots of one fall | 1504 | S1 | S2 | S3 |
|---|---|---|---|---|
| longest, every contract / fine step | 6 / 6 | 42 / 37 | **18 / 18** | 36 / 34 |
| falls with over 3 lots, a grid | 4 / 2 | 73.2 / 9 | 45 / 5 | 68.8 / 9 |
| falls of two lots and more under -5 R, on the deposit | 2.5 / 0, worst -7.4 / -3.0 | | not looked at | not looked at |

- **S2 gives back about half of the way**, not what the 60 s did. The longest: IRYSUSDT long, 23 October 19:19 UTC, 18 lots in 583 s, 13 by the stop; PUMPBTCUSDT short, 5 October, 18 lots in 121 s, 8 by the stop.
- Why: in the falls of over 3 lots the blow before ended by an order given up in 42 % of the links, by a stop in 39 %, by the MACD in 19 %. A hold after a stop cannot reach the other 61 %.
- On the fine step 47 of the 51 lots in falls of over 3 are IRYSUSDT.
- **S3 does nothing.** 74 % of its holds end under 1 s: a stop is so often the end of a spike that the price stands 2 % back at once.

## 3. A clock in disguise
Not the 60 s: 9.7 s at the median, over 60 s in 0.1 % of stops. It is an event with a scale of its own, the 26 s of its 104 bars. A plain clock of its own median (9.3 s on these blows) gives the same answer in 86 % of the first new blows after a stop, the best clock (7.7 s) in 87 %. One in seven is decided by the price. By the owner's words that is an indicator and not a timer; the spec should say how long it takes.

## 4. The choice rule
Cells of a known truth: 1504's lots and the new lots S2 (S3) would keep, their mean moved to a chosen value; 400 draws of the 27 blocks; deposit laid once. "As good" = the mean of 1504's own fine lots. Share of draws that pass:

| mean R of a new lot | (a) with IRYSUSDT | (a) without | (b) | (c) as written | **the page, S2** | the page, S3 | **text 6, S2** |
|---|---|---|---|---|---|---|---|
| +0.52, as good | 90 % | 66 % | 100 % | 42 % | **26 %** | 2 % | **66 %** |
| +0.2 | 68 % | 28 % | 98 % | 2 % | 1 % | 1 % | 28 % |
| 0 | 47 % | 15 % | 92 % | 1 % | 0 % | 0 % | 9 % |
| -0.2 | 17 % | 7 % | 81 % | 0 % | 0 % | 0 % | 5 % |
| -0.5 | 0 % | 1 % | 68 % | 0 % | 0 % | 0 % | 0 % |

- (a) does its work: worse cells pass in 7 % and less once the coin is out.
- (b) adds nothing: the drawdown is in (a) already, and it passes a loser of -0.5 R in 68 %.
- **(c) is not a test of S2.** By the falls of S1 1504 breaks it 2.5 times a grid, worst -7.4 R. More lots mean more falls under any fixed line, good lots or not. As written the page all but promises that the 60 s stay.
- The book in the spec is the fine step. There 1504 has no such fall, and the same bar parts the cells.

## Texts to change
1. Title and the first line of «The cells» → «The timer goes, second step: after a stop the wave has to end first (cell S2, rows without a word)». «One wave, one lot» goes: by S1's log up to 18 lots a fall stay.
2. S2 → «After a stop the side stays held until the lot's own exit would have come: the exit MACD 12/104/42 on closed bars of 0.25 s, counted from the bar of the fill as for an open lot, crosses to the lot's side and then has its first weaker bar. The side is free at the later of that bar's end and the exit print, plus 4 ms; from the first print after it the 5 % are measured anew, as in rule 2. A new extreme meanwhile changes nothing.»
3. S3 → «Not coded. By S1's log the bounce of 2 % stands 0.2 s after the stop at the median, 74 % under 1 s: 64.5 of 2 077.5 lots refused, chains up to 36. It is S1.» Take «S3» out of «Read», the choice rule and the gate.
4. «What S1 showed», add → «By one ruler, the span of each chain of S1, 1504 itself has up to 6 lots in a fall and on every contract 2.5 falls a grid under -5 R, worst -7.4 R (the "3 lots at most" came from a ruler of 60 s).»
5. «Read», add → «Lots a fall and R a fall by the spans of S1's chains, for 1504, S1 and S2 alike. Expected before the run, from S1's log: about 517 blows and 341 lots of S1 refused a grid (fine step 114 and 84), 60 blows of its own, held 9.7 s at the median and 18 s at 90 %, the longest fall 18 lots. Far from it is an error of the code, not a finding.»
6. The choice rule, from «The rule that replaces it» on → «The rule that replaces it is S2, if on the fine step (a) the sum at the drawdown of 1504 is not under nine tenths of 1504's, with IRYSUSDT and without it; (b) no fall of two lots and more, by the spans of S1's chains, loses more than 5 R (1504: none). On every contract the falls under -5 R and the worst one stand beside 1504's 2.5 a grid and -7.4 R as the price of the risk, the owner sees them, they decide nothing. If S2 fails, the 60 s stay and are called a timer. A cell as good as 1504 passes in 66 % of draws, one whose new lots earn nothing in 9 %, one of -0.2 R in 5 % (model). As with S1: into the spec only AFTER the honest look; until then a row there.»
7. Gate, tests → «Tests on made-up prints: a stop, 5 % between the stop and the turn; the turn's bar closed before the exit print; a new extreme beyond the stop while held; a cross that came before the stop; an exit by the MACD and an order given up, both free as in S1; the tape ends before the turn; the other side untouched. On its own log: every hold ends at the bar my own MACD gives (the critic's reader finds 3 548 of 3 548 signal exits).»
8. Add, the sentence for the spec → «After a stop we send nothing on that side of that coin until our exit MACD, run on as if we still held the lot, gives its exit (about 10 s, 18 s at most in nine of ten); then only a new move of 5 %, measured from that moment, counts.»

## Development
- What is left after S2 are new waves of one storm, not one wave traded again: 18 lots in 583 s have 18 exits of their own. If the owner wants a bound, it is one of size or number and needs a number from him: a third lot in a row after two stops on one side is the first candidate. Not an indicator.
- Counted and not better: held until the price is back at the stopped lot's entry - 0.3 s at the median, falls up to 36 lots, 55 lots of 1504 lost, 41.5 stops a grid not back in 6 hours. That together with S2: falls still up to 18.

## Not checked
- What S2's own 60.5 blows a grid become, and what follows on them: not counted, decides the run.
- The money of S2: not looked at. The pass rates keep the spread of S1's new lots and their chains; they are a model.
- My prices for § 4 give 1 007 / 1 474 $ on the fine step and 1 354 / 1 372 on every contract where the note has 1 000 / 1 469 and 1 333 / 1 319: the lots without a book are charged a little less.
- The reader is a small Rust crate beside the repository, not under `src/`.

## Reproduce
srv, `/data/tk1125/critic-recheck/`: `h1.py` (S1's lots), `hold/` (reader; `h5r.tsv.*`), `h2.py` (§§ 1, 2), `h4.py` (§ 3, links of the chains), `h6.py` (one ruler), `h3.py S2`, `h3.py S3`, `h8.py S2` (§ 4), `h7.py` (Development).
