# TK-1125 critic: against the thin twin at 1 % (H-564), the page before the $, 25.12.2026

**Verdict: STOP on these 40 days. If the plan is true to the cent (0.48 $ a lot with the 20 late lots), the word would say so 14 - 27 times in 100 (model). The page cannot answer. The same page can answer on 12 December 2025 - 30 September 2026: 293 days, never opened for this thought, plan seen 100 times in 100. But by its own numbers the place is small: about 48 $ in 40 days on one account against 481 $ of the live line. My advice: put it away as «real, too small», with the condition that opens it again (text 1).**

Read: `usdc-one-percent-draft.md` @ c77c4a07c, `usdc-pair.md` link 2 and `pierce_word.md` @ ec4b86ce5, `word.rs`, `books.rs`, `site-one-clock.md`, `RULEBOOK.md` § 2, `В-368`, `В-372`.

Scope vs owner words: «либо где огромный винрейт типа 90%+» - at most 172 of 252 lots, 68 of 100, have a gain left at the fill (model, F held still); «поверхностные выводы ложно положителные ложноотрицательные не нужны» - a "no" here would be wrong about 3 times in 4; «не забывай проверять себя в спеке на хуйню» - I found an error of my own, below; «сначала мвп собирай» - text 2 begins with a count of the tape, no book.
Speed first: books of 208 episodes and 208 fills in seconds, the model in under 100 s, one pass of the tapes about 75 s; 4 threads at most.

**My error, corrected.** The "51 fills in 40 days" of my last record used the crowded windows of a move of 0.1 %. D 1 % moves at 0.2 %. Right: 103 fills on the 20 largest contracts, 30 in crowded windows, **73 left** (46 good against 6 bad at 500 $ and more).

Code and tables: `kb/task/TK-1125/usdc-one-percent-critic/` (`late.rs`, `power.rs`, `fills.rs`, `agg7.awk`, `out.txt`). No quote of the side a filled lot is left to was read by me, no price after a fill, no $ of a lot.

## 1. The way out: honest in kind, five holes

- **No look ahead,** if F is the last USDT print at or before the state's stamp. The page does not say it.
- **"The state standing then" is the state we decided on** about 9 times in 10: a new state came within 4 ms in 20 of 208 episodes. So it is the next one that prices the lot. The worse of the two is a little too hard, never too soft. Keep it, and show the standing one as a row.
- **The best quote is not a price for 500 $.** The count's own table: 286 - 395 $ stand at it at the middle, 19 - 30 $ in the worst tenth. A take decided on it fires on a crumb. Decide on the walked price.
- **After the sweep the first state is 18 ms old at the middle,** 30 at the 90th. In 9 of 208 fills it comes later than 1 s, and 24 of 232 fills have no held hour. These need a rule.
- **What one state cannot take** has no rule: $ within 0.3 % are 463 in the worst tenth, 100 ms after.

## 2. Take and stop: `В-368` is broken as written

- A lot with F at 0.96 %: gain 0.96 - 0.33 - 0.04 = **0.59 %**. Stop when F is 0.63 % beyond our price; the book is 0.33 % short of F there too, so the loss is 0.63 + 0.33 + 0.04 = **1.00 %**. That is 1 to 1.7 against us; 63 of 100 must be won. The distance is taken on F for the loss and on the book for the gain.
- Equal legs: F may go against us, from its place at the fill, by twice (distance - 0.37 %). At 0.96 % that is 1.18 %; gain and loss are 0.59 %.
- **"Nearer than 0.5 %, closed at once" is sound as a cut:** 60 of 232 fills, 53 of them under 0.37 %, where no take can pay; 7 lie between. "At once" is not: it sells into the book just swept. First whole book, or the stop.

## 3. The late orders: 20 are enough for the headline

- While the stale order stood (2.7 ms on average) only 11 new states were stamped in 208 episodes. None was a hit. So the count's 5 is a look at one moment, not at 4 ms.
- **What the grid can hide:** the first state after the order was gone shows a quote at our old price or through it in 18 more. 6 of these are among the 15 blanks. So **at most 32 of 208 by quotes** (5 + 15 + 12). A quote that came and went between two states is seen by nobody.
- With the 26 where we stood first on our side: at most 58. No sum was made of the overlap.
- 20 already counts 15 blanks as hits, where under 1 would be expected at the rate seen. Good as a headline. 32 is a row, and it matters: the plan falls from 0.48 $ to 0.29 $ a lot (model).

## 4. Power: the 40 days cannot answer (model)

Real in it: coin, day, $ and distance of the 232 fills. Drawn: way out 0.33 % short plus 0.05 % slip, fee 0.04 %, a random move of 0.5 % a lot, a fifth of it common to the coin-day; the page's own word on top. 300 draws a cell, so ± 3 - 5 of 100.

| days | late lots | plan, $ a lot | plan, $ in 40 days | the word says yes | yes at a true zero | seen 80 of 100 from |
|---|---|---|---|---|---|---|
| 40 | 0 | 0.83 | 192 | 77 | 0 | 0.9 $ |
| **40** | **20** | **0.48** | **120** | **21** (14 - 27 at a move of 0.8 - 0.3 %) | 0 | 0.9 $ |
| 40 | 32 | 0.29 | 77 | 6 | 0 | 0.8 $ |
| 79, both halves | 20 | 0.48 | 120 | 74 | 0 | 0.6 $ |
| three times 40 (756 lots) | 20 | 0.48 | 120 | 89 | 0 | 0.5 $ |
| 293 before October | 20 | 0.48 | 120 | 100 | 0 | 0.3 $ |
| 293, slip 0.15 % | 20 | 0.11 | 27 | 6 | 0 | 0.3 $ |

- The 1.4 $ of my last record was before the bid and the late orders. It is not the number to test.
- **The page's own guard would let this through:** it stops over 2.50 $, five times the plan. And lots at a random minute know no sweep; their spread says nothing of these.
- The days exist: the tick store runs from 12 December 2025, the vendor's books from 28 June 2025, 36 of the 38 contracts were listed, 10 092 contract-days. The rule book asks for all data unless a reason is named (§ 2, «Window»). The page names none.

## 5. The place: real, too small

- One account: 73 fills, 400 $ each, 0.66 % from F. Less 0.42 % for the way out = 71 $; less its 6 late lots = **about 48 $ in 40 days, 10 % of the deposit (model, before F runs on)**.
- The live line at the same deposit and fixed size: 949 $ in 79 days (measured on seen days), 481 $ in 40. **The twin is a tenth of it,** and it holds the margin of 20 resting orders beside it.
- What would change it is size: 67 of 232 fills had 5 500 $ and more beyond our price. At 500 $ a lot no answer moves a decision; with a lot of 5 000 $ about 3 fills in 10 would still be filled whole.

## 6. Is the word clean?

- **D 1 % was chosen after 0.3, 0.5 and 1 % were seen** on these very days, by counts and by a plan in $. Mild, but it is one of three.
- **The exit was already seen.** The page quotes the side we leave to, 0.12 / 0.32 / 0.41 % short, after the 114 good fills. With 0.96 % at the fill that is the result of half the lots at the middle: about + 0.5 %. "Blind of $" is no longer true for the open half.
- The missed gate is paid for: it is named, and the decision with it.
- **How it is paid:** not by the shut half, which has 39 days and the same weakness. By the 293 earlier days, on which nothing of this was opened. Then the shut half is a second look, not the proof.

## Texts

1. **Head of the page, new second line:** "STOPPED 25.12 before any $ (critic): 40 days cannot tell the plan (0.48 $ a lot, model) from zero, the word would say yes in about 1 of 5. Put away as real and too small: about 48 $ in 40 days on one account of 500 $ (model) against 481 $ of the live line. Opened again when a lot of 5 000 $ is allowed, or when the robot stands beside the exchange and the live test has shown its delay. Then by the texts below."
2. **«Object», if opened again:** "The word is read on **12 December 2025 - 30 September 2026** (293 days, 36 contracts, never opened for this thought). First the tape alone: the number of fills and of late orders, no book, no $. **Under 700 lots the page is not run** (756 lots show 0.48 $ a lot 89 times in 100, 504 lots 74 times). The open half gives rows only: D was chosen there and the book after its good fills was read. The shut half is read once after a yes."
3. **«Seen before», add:** "The book after the 114 good fills was read (0.41 % short of the fair at 100 ms, the middle): the way out of half the lots is known on the open half."
4. **«Way out», in place of its two paragraphs:** "Every decision is made on the **walked price** of our whole size in one state of the book, and on F = the last USDT print at or before that state's stamp. Only states stamped after the last print of the sweep count. **Take:** the walked price is within 0.33 % of F, or 1 % beyond our price, and beyond our price + the fee. **Stop:** F has gone against the lot, from its place at the fill, by twice (its distance from our price at the fill - 0.37 %); so the loss planned is the gain planned (`В-368`). **A fill with F nearer than 0.5 %** and every late order: out at the first state whose walked price is within 0.33 % of F, gain or loss, or once F has gone 0.5 % further. The order is at the exchange 4 ms after the stamp of the state (for the stop: of the USDT print) and is filled by the worse of the state standing then and the next one. What a state cannot take goes to the next state."
5. **«Way out», add:** "No state within 1 s after the sweep (9 of 208 fills): the lot is left by the first one that comes, and is a row of its own. An hour the vendor does not have: counted, not a lot."
6. **«Counted before the $» 2, in place of the text:** "The number of lots (text 2). The random minute is struck: it has no sweep, and 2.50 $ is five times the plan."
7. **«Rows», change:** "all 32 late orders that quotes could have hit (5 seen, 15 without a book, 12 whose first later state stands at our price) as lots; the 26 that stood first on their side stay a row. Add: filled by the standing state alone."
8. **Traps, «The place is small»:** "in the last row 73 fills in 40 days are left (critic, corrected from 51), the plan there about 48 $ after the bid, the fee and 6 late lots (model)."

Drop basis: 3 conditions, 2 checked as detectors: fills after a silence of the deep contract over 1 s (out of the 232, 47 at D 0.5 %), no book at the vendor (24 of 232 not held, not looked for); the exchange's ban is taken over from the last record.
False positive: on the open half a "yes" is nearly impossible by chance (0 - 1 of 100), but the exit side of 114 good fills was seen before the word, so it would not be a blind yes.
False negative: the likely error of this page, 73 - 86 of 100 if the plan is true; STOP avoids it, and "too small" may be wrong if a lot grows ten times.

## Development

What works: at 1 % the good fills outnumber the bad 114 to 25, the late order is seldom hit, and the book refills to about 0.4 % of the fair in 100 ms. Why it is small: such sweeps come six a day on 38 coins, and one account of 500 $ may hold one lot. Next, cheapest first: (a) nothing until size or place changes; (b) the tape count of text 2, downloads by month, about 12 GB passing through (guess by days); (c) a table of the same sweeps for the live coins is not possible, they have no twin.

## Not checked

- The random move after a fill (0.3 - 0.8 %) and the slip (0.05 %) are guesses; the verdict holds over the range tried with 20 late lots.
- The number of fills before October is unknown; "seven times" is by days. The vendor's books of USDC contracts before October were not looked for.
- "20 largest" is by the mean turnover of the 79 days, not of the day before.
