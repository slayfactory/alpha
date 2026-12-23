# TK-1125 critic: a state in place of the 60 seconds (`kb/task/TK-1125/quiet-state-draft.md` @ c1c81e609), 23.12.2026

**FIX, 8 texts; PASS once they are in word for word. The idea is sound: rule 2 does part a new move from the old one. Four faults: the state has a hole before the first send and after a refusal; rule 2 keeps a dead second after each end; a blow whose wave never ends would hold the side for good; the preference rule passes a worse cell about as often as an equal one.**

Scope vs owner words: «таймер мне совсем не нравится» - the timer goes by his word, the page has to show the price of it and not a word «preferred»; «да если был новый импульс мы пока такое рассматриваем» - a new move of 5 % after the end is what counts, §§ 1, 3.
Speed first: one Rust reader of the prints after each stored blow, three parts of 48 s, four scripts of under a minute; no engine, no lock. The cell itself needs one engine turn.
Drop basis: 1 conditions, 1 checked as detectors, 0 only label: the quiet 60 s. The lots on blows it refuses, from the stored 15 s cell: fine step 78.8 a grid, +34 R [-17..+119], without one coin -0.9; every contract 347.8 lots, +2.9 R [-78..+100].
False positive: S1 will look better on the fine step by the one coin that is already seen: IRYSUSDT gives +33.4 of the +32.5 R of the lots that pass rule 2 between 15 and 60 s.
False negative: an equal cell passes the page's rule in 18 - 65 % of draws, because more lots mean a deeper drawdown; the state can be refused for that alone.

Object: cell 1504 and the 15 s cell 1709 of the re-check map, four grids, counts divided by 4; every contract 3 639 blows a grid, fine step 952. "End" = the exit of the lot, else the moment the order or the waiting is given up.

## 1. What the 60 s refuse, and what passes rule 2
First new print of 5 % after the end, one a blow, within the 60 s (what follows on such a new blow is not in it, so these are lower bounds for S1).

| a grid | every contract | fine step |
|---|---|---|
| counted blows | 3 639 | 952 |
| 5 % printed again while the order, the waiting or the lot is alive | 3 171.5 | 886 |
| 5 % printed again after the end = refused by the clock alone | 864 | 197.5 |
| **of them pass rule 2** | **629** | **133.5** |
| refused by rule 2, the reference is older than the end | 235 | 64 |
| pass, under 15 s after the blow (no stored cell shows their money) | 322 | 65.5 |
| pass with the reference cut at the end (text 2) | 669.5 | 147.8 |
| counted today and refused by S1 | 1 | 0 |

- **Rule 2 does its work.** The 235 are the old move still on the tape: half of them print within 5 ms of the end, 95 % within 0.65 s. A state without rule 2 would trade them.
- **It hides a clock, a small one.** The reference is at least 1 s old, so nothing counts in the first second after an end. On the fine step 27.8 of 147.8 new moves are complete in that second: 14 of them never count, 13.5 count late. The second belongs to the definition of a blow, the dead time does not.
- **One fall can be traded again, lower.** On the fine step 74 % of the first new blows stand beyond the old extreme (80 % after a lot), half of them come within 3.3 s of the end. By the page's words each is a new move, and it may stay so; the reader has to see it.
- **What the 60 s also do and the page does not say: they bound the lots of one fall.** Lots in a chain where each blow comes under 60 s after the last end: today 3 at most (fine step 2); in the 15 s cell up to 17, on the fine step too. At 1 R a lot that is 17 % of the deposit on one move of one coin. S1 has no bound at all.

## 2. The hole, and the give-up in the engine today
- Rule 1 holds the side while an order is in flight or in the book, or the lot is open. Between the blow print and the first bounce there is no order. **In 3 171.5 of 3 639 blows 5 % print again in the life of the blow; every such print without an order at that moment would open a second blow beside the first if the text is coded as written** (how many fall before the first send: not counted).
- After a refusal there is no order either, until the next send. "Refused for good" does not exist in the engine: `flight_fill` learns of the refusal 4 ms later, goes on with the running extreme and sends again at the next moment the bounce is there, until the wave ends. 231 blows a grid have a refusal, 105.5 of them fill later; on the fine step 106 and 50, the 50 lots are +38.8 R. If a refusal is an end, rule 2 asks for a new 5 % and these lots are gone.
- **The give-up without a bounce** (`blow.rs`, `Life::end`, `bl=w`): the close of the first 0.25 s bar at which a position opened at the last extreme would leave by the MACD 6/52/21, plus the 4 ms of `bf`. Every new extreme before a send starts it anew. It is no clock. 327 blows a grid (9 %) end so, half of them within 7.1 s, 95 % within 20 s; 34.8 have a 5 % print after it, 32.8 pass rule 2.
- One blow a grid never ends (GUAUSDT, `t_gone` = the largest number there is: no such bar on the tape). Today it harms nobody, the 60 s pass. In S1 it holds the side for good.
- The lot's exit is not known where the blows are counted: `blow_fills` writes all orders of a window first, `gen_core` walks the lots after it. S1 needs the exit before the next blow of that side is read. The gate «state off = 1504» does not test that.
- The deposit is laid over the lots later: 6.8 fine and 178.8 lots of every contract a grid are refused by it, and in the engine they hold the side all the same.

## 3. The preference rule
Test: the 78.8 new fine lots of the 15 s cell, their mean moved to a chosen truth, 27 blocks drawn with the base, 200 draws; the page's two conditions read on each draw. In brackets the same without IRYSUSDT (36 lots).

| true R of a new lot | true change of the sum | «not below by its band» | drawdown not over by a tenth | **the page passes** |
|---|---|---|---|---|
| 0 | 0 | 89 % (94) | 21 % (67) | **18 % (65)** |
| -0.1 | -4 % (-2) | 81 % (88) | 15 % (61) | 14 % (58) |
| -0.2 | -7 % (-3) | 79 % (85) | 10 % (70) | 6 % (60) |
| -0.3 | -11 % (-5) | 46 % (80) | 4 % (60) | 0 % (52) |
| -0.5 | -19 % (-9) | 1 % (52) | 4 % (38) | 1 % (23) |

- **Yes, a worse cell passes.** "Not below by its band" is met by a cell that loses 7 % of the sum in 79 % of draws; the wider the band, the easier. With new lots of -0.3 R spread over many coins the whole rule passes in 52 %.
- **And an equal one fails.** The drawdown over the base's: 1.24 times at the median for equal lots, 5 - 95 % 1.02 - 1.66. A tenth is about one lot (5 $ of 52).
- The page cannot be blind on the part from 15 to 60 s: 77.5 of the 78.8 lots pass rule 2, +32.5 R [-17..+114], one coin. New is only what comes under 15 s.
- The choice is not one of money. The timer goes by the owner's word unless the new lots are shown to cost; the page should say that and show the price.

## Texts to change
1. Rule 1 → «From the print that makes a blow until its end the side is held: while we wait for the bounce, while an order is in flight or in the book, between a refusal and the next send, while the lot is open. No other blow is taken in that time. A refusal is not an end: the same blow goes on, as today.»
2. Rule 2 → «After the end a blow counts only if the 5 % are made after it: measured from the last print at or before 1 s earlier, or, if that print is before the end, from the first print at or after the end. No dead second.»
3. Rule 3 → «A blow that sent no order, or whose order did not fill, ends when the engine gives it up: the close of the first 0.25 s bar at which a position from the last extreme would leave by the MACD 6/52/21, plus 4 ms. If there is no such bar on the tape it ends with its window; such blows are counted (today one a grid).»
4. Rule 4, add → «The end of a lot is its exit plus the 4 ms in which the robot learns of it. The state is the engine's, before the deposit: a lot the deposit refuses holds the side too (fine step 7, every contract 179 a grid).»
5. «Read», add → «New blows and lots by: beyond the old extreme or not; after a stop, a MACD exit, an order given up; the lots of one chain (each blow under 60 s after the last end): their number, the longest, the worst sum in R. Expected before the run: at least 148 new blows a grid on the fine step, 670 on every contract; no lot of 1504 refused at its own blow.»
6. «Known already» → «15 s instead of 60: +38 R, one coin. Of its lots on blows the 60 s refuse 77.5 a grid pass rule 2: +32.5 R [-17..+114], without IRYSUSDT -0.9; every contract +13.8 [-57..+103], without it -14.4. Blind is only the part under 15 s after a blow; it is shown apart. The 60 s also bound the lots of one fall: 3 at most, in the 15 s cell up to 17.»
7. The preference rule, from «The state is preferred» to «called a timer» → «Money does not choose here: 60 s and the state are not told apart by these days. The timer goes by the owner's word. It stays, and is called a timer, if one of three holds on the fine step: the sum is under the base's by more than a tenth; the band of the new lots' R lies wholly under nought; the drawdown is over one and a half times the base's. If one chain loses more than 5 R (our bar), the owner sees that number before the spec changes. Otherwise the spec names S1 as the rule that replaces row 3 AFTER the honest look, whose page is frozen with the 60 s; S1 becomes a row there.»
8. Gate, add → «On S1's own log: no blow of a side before the last end of that side; the move of every blow measured after that end; no two lots of one coin and side open at once. Tests also: 5 % printed again before the first bounce; a refusal, then a send in the same blow; a new move complete in the first second after the end; a wave that does not end; a state carried from one window into the next.»

With text 7 an equal cell passes the condition on the sum in about 85 % of draws, one of -0.2 R a lot in 64 %, one of -0.5 R in 11 % (model, from the spreads of § 3): still no sharp test, and the page says so.

## Development
- A bound without a clock, if the chains show a price: a new blow on the same side only after the price has once come back 2 % from the last extreme, or one lot a fall until the MACD 12/104/42 turns. A cell after S1, not beside it.

## Not checked
- The money of new blows under 15 s: not counted, decides the cell.
- What follows on a new blow inside the 60 s, and the shift of later blows. 31 blows a grid (fine step 5) come today at 60 - 61 s after the last one: they exist because the clock ran out.
- The rule for the drawdown was tested before the deposit.
- The reader is a small Rust crate beside the repository, not under `src/`.

## Reproduce
srv, `/data/tk1125/critic-recheck/`: `q1.py` (list of blows with their ends), `quiet/` (reader; `q1r.tsv.*`), `q2.py` (§ 1, the 15 s cell), `q3.py a`, `q3.py b` (§ 3), `q4.py` (the second after the end, refusals, the blow without an end), `q5.py` (the deposit, chains).
