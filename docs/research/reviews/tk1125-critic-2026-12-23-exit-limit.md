# TK-1125 critic: leaving in plus by a resting order (`exit-limit-draft.md` @ 27631cc22, H-470), 23.12.2026

**FIX, 9 texts; PASS once they are in word for word. The draft's own sentence «what the order tries to earn is what it may lose» is false: when our side falls it falls by 2.3 spreads, the order wins 1.2 with the fee. It pays only if about 66 % is filled before the give-up; the stored books show 49 - 60 %. So a blind gate on the share filled goes first and may end the question in one pass.**

Scope vs owner words: «запрещено пользоваться пересидкой как взломом системы» - clean once the order is sent only for a position in plus; «таймер мне совсем не нравится» - the row with 3 s is a timer and goes.
Speed first: stored exits, stored walk, answers of the Rust book reader (17 331 and 113 606 moments, 1.5 and 5.3 s, network off); no engine, no lock, no tape, the $ of the rule not summed.
Drop basis: right as it stands; without a book within 1 s of the signal 0.8 % of the exits, limit 15 %.
False positive: prints in the arrival's own ms, and fills counted between the true fall and the book that shows it (books are 12 ms old at the median, 24 at 90 %), are gifts; texts 3 and 4 take them away.
False negative: a book cannot see a fill, only that their bid reached our price (49 %) or that the far level is gone (60 %, cancels included). The careful fill by prints may be above both.

Object: MACD exits of the fine step on the 500 $ deposit, 213 a grid (211 with a usable book); R, $ and blocks as in the earlier records; looks every 4 ms to 0.2 s, then coarser, to 12 s.

## 1. What the exits have to give
- Far price at the signal less the stored exit price **77 $**, one step inside **74 $**, fee **13 $**: the ceiling is **87 $** of 1 001 with every order filled. Measured on 99 % of the exits, it replaces «75 - 100 (model)»; the verifier was right.
- The spread itself is 50 $; the other 27 $ are our own side's print standing under the book, which a market order at the give-up pays too.
- Spread: median 12 steps, 5.3 bps, tenth to ninetieth part 1.5 - 16.5; one step in 7 % of the exits. `inside` and `join` are different orders almost always.

## 2. Does the price run against us
| after the arrival, ms | our own side, $ a grid | mid worse / better |
|---|---|---|
| 10 | -8 [-12..-4] | 26 / 16 % |
| **25** | **-12 [-17..-7]** | 47 / 34 % |
| 60 | -13 [-21..-6] | 49 / 42 % |
| 100 | -10 [-21..1] | 49 / 47 % |
| 1 000 | -4 [-41..34] | 47 / 53 % |
| 12 000 | -332 [-667..-92] | 50 / 50 % |

Yes, for the first 25 - 60 ms, then a coin's toss, and a wait of seconds loses. «No drift against us by then» holds at 100 ms and hides the first 25.

| give up at | our side falls first / their bid reaches our price first | far level gone by then | ms of the fall / of the reach, median | lost when it falls, spreads (median; by $) | share of $ that must be filled to pay even |
|---|---|---|---|---|---|
| 0.5 spread | 56 / 44 % | 55 % | 24 / 76 | 1.3; 1.6 | 58 % |
| **1** | **51 / 49 %** | 60 % | 40 / 84 | 1.9; **2.3** | **66 %** |
| 2 | 42 / 58 % | 69 % | 64 / 96 | 3.0; 3.5 | 75 % |

- The bar is symmetric, the price is not: it steps over the bar. Seen at once or 8 ms later the loss is the same, so it is a jump and no delay of ours. All three bars lie on the wrong side by 3 - 6 points at the kindest reading of the book, by 14 - 17 at the strict one.
- It does not pick the good exits: the given up are counted. It would, if their price were taken at the bar and not where our side stands.

## 3. The fill rule
- **Careful, right:** the queue at our price in the first book after the arrival (those are mostly people behind us); a better price in front of us; the size of the prints. A taker who paid the far price takes ours first: that is the exchange's rule, no gift.
- **Gifts:** a print in the same ms as the arrival may be older than our order; a give-up read from a book 12 - 24 ms old lets prints fill us after the fall.
- **No row can show** that others go one step under us once we stand there. Two bounds beside the word say how much hangs on it.
- **«At the signal print» is not what the engine does:** the signal is the end of a 0.25-s bar, by the clock; in 1 685 of 2 360 exits (71 %) no print proves the bar over before the order arrives. The robot must close the bar by its own clock.
- Refused at the arrival: 1.2 %; the far price has already come towards us in 7 %.

## 4. `В-363` and the word
- Exits in minus: 0.75 of 213 a grid. «Over a third» is a bar out of the air and can never fire. The card says it plainly: only the part in plus counts. So the order is sent only in plus and the bar goes.
- It is no wait under another name: half is decided in 40 - 84 ms, all but 1 % within 12 s, at a loss of a few spreads (5 bps each) against a stop of 1.5 %.
- 2.8 SE of the paired sum about **19 $** (model: the race of the books put into the 27 blocks). A word needs about 74 % filled by $; the most it can say is 87 $.
- «Not told apart with a point over 30 $: live orders decide» cannot happen by that SE, and it is a second door. It goes.

## 5. The stored books
Enough: 194 of 194 coin-hours answer every moment to 12 s after the signal. `out/prices.tsv` holds our own side only; the far side is asked anew, seconds. **106 of the 194 stand in `/dev/shm` alone** (584 hours, 1.9 GB in the whole store) and die with a restart; the disk has 18 GB free.

## Texts
1. **What is known, from «Fee 13 $» to «no drift against us by then», replace:** «Measured on 99 % of the exits: far price at the signal less our price 77 $, one step inside 74 $, fee 13 $, so at most 87 $ of 1 001 with every order filled. The spread is 5.3 bps at the median. Our side goes against us at once, -12 $ [-17..-7] in the first 25 ms, then no way to 1 s, -332 $ [-667..-92] by 12 s. By the books our side falls a spread first in 51 %, their bid reaches our price first in 49 %; a fall is 2.3 spreads by $, so the order pays only if about 66 % of the $ are filled.»
2. **The order, first sentence, replace:** «At the end of the bar that fires (the robot's own clock; no print has to prove it), and only if the position is in plus at our own side's best price after both fees, the robot reads the last book stamped at or before that ms. A position in minus leaves at the market as today, in both arms.»
3. **Fill, add at the end:** «Only prints stamped later than the arrival's ms count, for the queue too. A print in the ms of the give-up does not fill us.»
4. **Giving up, replace the first sentence with its bracket:** «Market order for the rest when our own side has gone against us by the spread read at the signal, seen by the first of two: a book whose best price of our side is there, or a print of our side there; or at the trade's stop. The price may step over the bar: the loss is what it is, printed in spreads.» The next sentence, end: «priced as the stored exit is: the walk of the book for the size left, lowered to our side's print if that is newer.»
5. **New, before the word: the gate, blind.** «First, without any $ of a lot: refused; share of the spread's $ filled before the give-up (`inside`, MAIN's lots); its loss in spreads; ms of both. Under 60 % filled by $: the word is not read, H-470 is closed as "our side falls first, and by more than a spread". The share that pays even is about 66 %, a word needs about 74 % (model).»
6. **New: the base arm.** «Both arms run through the same code. Gate: with a give-up at once the new arm gives every stored exit, price for price.»
7. **By `В-363`, replace:** «Only positions in plus at the signal get the order. Beside the $: МПУ after the signal, and the share of orders that ended in minus.» The bar of a third goes.
8. **Rows:** out: «3 s in place of the give-up». In: «every print at our price fills us (the kind bound) and only prints beyond it (the hard one); prints of the arrival's ms counted; the share filled by thirds of the spread in bps».
9. **What each answer leads to, replace the middle:** «Not told apart, or a no: the market order stays. The word sees about 19 $ (2.8 SE, model).» And in the object: «The book hours that stand in `/dev/shm/tk1125-stop-hole-store` alone (584, 1.9 GB) are copied to the disk first.»

Development: works = nothing yet; next = the gate alone, a few minutes; to try after a no: the price goes against us in the first 25 ms, so the $ lie before the signal, not after it: a resting order already standing when the bar ends (put in plus, taken away with the colour), which needs its own page; outsider to keep = the wide third of spreads, where one step inside is worth most.
Not checked: prints (no tape pass by me), the true queue, the 27 $ between the book and our side's print one by one, every contract.
Reproduce (srv): `/data/tk1125/critic-recheck/` `q0.py` - `q4.py`, `q1.txt`, `q4.txt`.
