# TK-1125 / H-573: the whole stick or none, and no fixed 5 % (page, put away without a run)

**Looked at on the open half before any run (critic, 25.12). The coin's own measure in place of 5 %, at an equal number of fills: dead within 1 s 27.9 of 100 against 18.9, + 9.0 [+ 3.8; + 14.2]; the marks together no better than 5 %. The closed half was not read and stays for another rule. No run.** Record: `docs/research/reviews/tk1125-critic-2026-12-25-whole-stick.md`. The way that does move the fill to the end: `burst-order-draft.md` (H-574).

Owner, 25.12.2026: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит». Before: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «как взять палку ближе к ее концу, иссяканию ее инерции» · «почему там именно 5%» · «поискать выходы, входы или места, где можно срезать убыток с помощью Марка» · «не упарывайся жестко. сначала мвп собирай».

**Row.** Vessels «small-minuses» and «wins». **Thesis.** See: a move that is large *for this coin*, whose push is spent. Do: only then lay the limit at its extreme; else no order. Why: 5 % is a storm on one coin and an ordinary second on another; the live rule calls the end by one mark, a bounce of 2 %, whatever the stick's length. If it is false: at an equal number of trades the coin's own measure and the marks together put as many fills into a flying stick as the plain 5 %.

## What is known (seen days, 1 October - 18 December 2026; not asked again)
- Live, fine step, a grid: 406 lots, + 190 % of the deposit. **110 lots are stopped within 1 s of the fill, - 91 R (1 R = 1 % of the deposit): these are the sticks that still flew.** 77 of them within 0.1 s, no exit can help those.
- The number 5 is not special: at equal risk 3 / 4 / 6 % make the same on the fine step; on every contract 3 % is worse (PS-1508).
- The bounce does not tell a flying stick: with 1 / 2 / 3 % the share in flight is 33 / 30 / 33 of 100 at a way under 6 %, 23 / 24 / 21 at 8 - 12 % (coordinator's look on stored cells, 25.12). On ways over 12 % it is 4 - 9 of 100: the stop, a quarter of the way, is wide there.
- One mark at a time is weak: a dying push best 1.15 times where 1.4 was asked (H-532), the age of the extreme has the wrong sign (H-529), the $ spent, open interest, the book, other exchanges, the spot, the turn before a mark row: not told apart.
- Eleven marks together on the 4 % fills (H-492, 2 447 events): it found the price step, no edge beside it. It held neither the coin's own measure nor the mark price, and it learned $, not «does the stick still fly».
- Entries by the mark's last row (skip, wait) run apart as H-571; the open lot as H-572.

**So new here:** (1) the size in the coin's own units, as the rule of entry; (2) learning the flight itself on every stick from 2.5 %, 20 417 of them, not $ on some hundred lots; (3) the mark among the marks.

## Object
Every stick of 2.5 % and more in 1 s (`who-blow/marks25.tsv`, every contract; the hours of a trading ban and LYNUSDT out), and in it every moment at which the machine of the live rule would send: a print back from the running extreme by **a third of the way**, but no less than 0.5 %. (Not 2 %: of a 5 % stick that is two fifths, of a 20 % stick a tenth.) A new extreme asks for a new moment. Order: post-only at the extreme, 4 ms, life by the live MACD, one try a stick after a fill. Stop a quarter of the largest 1-s move at the send (0.3 - 5 %), exit the live colour: nothing else changes.
- **Own measure** `own` = the median over the 24 hours before the stick of the largest 1-s move of each hour (hours with under 60 prints left out; under 12 hours left: no value, counted). **`k` = way / own.**
- **Flight** (what is learned; prices only): after the fill the price goes on by a quarter of the way before it returns a quarter, within 60 s. «Whole» = the fill stands within a tenth of the way from the furthest price of the 60 s.

## Marks known at the send (twelve, fixed now)
`k` · way, % · price step of the day before, % · share of the way made in the largest ms · ms since the extreme over ms of the way up to it · bounce at the send over the way · $ of the way over $ of the coin's hour · $ for the last fifth of the way over the first · the last known mark row: its move in the stick's way, % · gap of the extreme to that mark, over the way · rows of 1 % and more in the stick's way in the 60 s before · minutes since the coin's last stick. The side is held apart (rises and falls have their own model).

## Steps
0. **Blind to money.** Coverage; correlations; how many sends and fills; share in flight by fifths of `k` inside fifths of the way, and by the way inside fifths of `k`: which of the two carries it. The number of trades is then known, before any R.
1. **`k` in place of 5 %, no tuning:** the border K is the one that gives the live rule's number of fills on the open half (fine step). Every other part as live.
2. **The marks together:** ridge on ranks (the code of H-492), learns «flight» on the open half (blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27) from every stick of 2.5 %; an order is sent only if the score is in the calmest part, the border again by live's number of fills. Read once on the closed half.
3. The same border on R: both rules in the engine's own account (one 500 $ deposit), the owner's full set.

## The words
A rule that leaves out live's orders is worth a page only if over 53 of 100 of the orders left out die within 1 s (- 0.83 against + 0.95 R a lot, seen days). The best of 18 cuts holds 35 in its third and 44 in its tenth. No word is asked.

## Beside, no word
Every contract; K a fifth lower and higher; a bounce of 2 % as live in place of a third; rises / falls; months; without the largest coin and day; the model without the mark's marks, and without `k`: what each adds; sticks live takes whole and the new rule leaves; sticks of 2.5 - 5 % the new rule takes: do they pay after fees.

## Traps named beforehand
- The live lots of these days have been read many times; the closed half is closed for this rule only. A yes is a candidate for days not opened.
- A small stick pays fees out of a small way: flight may fall while R falls too, hence R in the word.
- `own` is itself high after a wild day: a coin in a storm gets a high border. That is meant; the table by hours since the last stick shows what it does.
- A third of the way and a quarter are numbers too. They are ratios of the stick and not of the coin's price; one neighbour each is printed, none is chosen.
- The 77 lots that die within 0.1 s are swept by the same burst that filled them: if nothing known 4 ms before tells them, the answer is «speed», and it is said so.

Drop basis: ban hours (176 sticks of 5 %, the exchange's rule), LYNUSDT (the owner's word), no `own`, no mark row within 3 s (kept with the row «no mark», counted). Tries: 2 words, one model, 12 marks, about 25 rows.
