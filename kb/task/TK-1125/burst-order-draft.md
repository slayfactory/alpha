# TK-1125 / H-574: the order lives only inside the burst, and the start is not a magic 5 % (page, before the run)

Owner, 25.12.2026: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «Целиком слишком амбициозно, но хотяб верхнюю/нижнюю треть четверть пятую хз на сколько хватит идеи».

**Row.** Vessels «small-minuses» and «wins». **Thesis.** See: a stick, a bounce, and a second hit at once. Do: rest at the extreme only for the length of the burst (tens of ms from the first print of the signal), then take the order back; the start may be anything from 2.5 to 5 %. Why: the second hit of the same burst is the last market order running through an empty book, the stick ends there; a second hit a second later is a price that came back to its extreme through a filled book, and it goes on. If it is false: fills of a short order stand no nearer to the end than those of a long one, or they do so only at one start.

## The measure (the owner's third, quarter, fifth)
Start = the last print at least 1 s old before the stick. Tip = the furthest price after the fill until the price has come back by half of the way, 60 s at most. Share left = (tip - fill) / (tip - start). «In the last third» = share left of 1/3 and less. Known only afterwards: it is a scoreboard, not a mark. A price that walks at random would give 36 / 44 / 56 of 100 in the last fifth / quarter / third (worked out: 1 - (1 - s)^2).

## What is known (seen days, 1 October - 18 December 2026, fine step, real books, a grid; coordinator's count of 25.12 on stored lots, not verified)
| rule | lots | last fifth / quarter / third of 100 | R of the last third | the rest: lots, R |
|---|---|---|---|---|
| live: 5 %, order by the MACD life | 411 | 65 / 72 / 77 | + 302 | 95, - 84 |
| 5 %, 20 ms from the first 5 % print | 192 | 79 / 84 / 87 | + 175 | 25, - 22 |
| 3 %, 20 ms | 342 | 75 / 85 / 90 | + 275 | 33, - 30 |
| 3 %, 20 ms, network 8 ms | 240 | 52 / 65 / 78 | + 114 | 54, - 66 |
| 3 / 4 / 8 % start, long life | 855 / 603 / 118 | 61 / 64 / 64 fifth, 76 / 78 / 80 third | | 201 / 130 / 24 lots |
- **No setting of the re-check map moves the place:** over 29 cells the last third holds 76 - 83 of 100. The length of the wait does: live's fills within 20 ms of the send 88 of 100 in the last third (+ 157 R on 210 lots), later ones 66 (+ 33 R on 196).
- Money, stored notes: 3 % / 20 ms + 226 % at a drawdown of 8.7 %, live + 191 % at 10.5 % (H-539, `quick-small.md`: better than live at an equal drawdown in 0.88 of the draws, 0.9 was asked; «not shown»). Its weak place: every ms of flight costs about 58 % of the deposit, at 8 ms + 38 % is left.
- The life at 5 % (H-530, `order-life.md`): 20 / 50 / 100 / 500 / 1 000 ms make 1 331 / 1 295 / 1 254 / 1 402 / 1 418 $ at live's drawdown, live 1 009.
- A rough machine on the open half (prices only, one refusal model too kind): start 2.5 / 3 / 4 / 5 % at 20 - 100 ms, the last third 82 - 88 at every start; a bounce of half the way does as well as 2 %.

**New here:** the starts between and beside 3 and 5 % with a short life were never run; the two were never read by the place in the stick; whether a longer life with a smaller start stands the network better is not known.

## Run
Cell 1504 (`be`, `bl`, everything else as live, the clock from the first print of the start, the taking back flies too): start 2.5 / 3 / 3.5 / 4 / 5 / 6 % x life 20 / 50 / 100 ms at 4 ms = 18 cells; 3 and 4 % x 50 ms at 5, 6 and 8 ms = 6 cells. Four grids, 1 October - 18 December, `thin-window/ctx-db`. Gates: 1504 and 3300 equal to the stored runs; the main of H-539 (3 % / 20 ms) equal to its stored lots. First, blind: how many sticks of 2.5 - 3 % have a stored window; if under 95 of 100, the row of 2.5 % is dropped and it is said.
The account as H-539's: one clock at the refusal (`book stop-news`), mended exits, one 500 $ deposit, LYNUSDT out.

## The words (two), fine step
**Named now, not after: the middle cell, 3.5 % / 50 ms.** It was never run.
1. **Place:** its share in the last third stands over live's by 8 points and more, band over 0 (3-day blocks and coin-days, the wider). And the sentence «the start does not decide the place» is said if at a life of 50 ms the starts 2.5 - 5 % lie within 6 points of each other.
2. **Money:** its $ at live's drawdown beat live's in 0.9 of the draws, and 6 of its 8 neighbours beat live too.
Both: a candidate, frozen beside the live rule for days not opened. Place alone: the entry stands where the owner asked and earns no more: said so, his choice. The days are seen and a neighbour has been read: no word here is more than «candidate».

## Beside, no word
Every contract; all / long / short; months; the full set (%, drawdown, Sharpe, lots, won, plus over minus, MFE, MAE, worst trade); last fifth and quarter; R of the last third and of the rest; stopped within 1 s; without the largest coin and day; the six cells of the network; how many sticks of the live rule are no longer taken and what they made; the size bound by 500 $.

## Traps named beforehand
- **The queue.** The fill needs a print through our price, but in a burst of about 1 300 prints in 24 ms nothing shows our place in the exchange's own queue. No history answers that; Test 0 (smallest live orders) does, and it needs the owner's word.
- 20, 50 and 100 ms are a clock. It ends an order, never a position. A state in its place (the tape falls silent, the book is filled again) is a page of its own if the clock holds.
- A small stick has a small stop: the size meets the bound of 500 $ and fees eat more. Hence $ in the word, not R.
- Fills in the last third are partly a mirror of the stop: a stick that goes on far is a stop. Place and $ are printed apart.

Drop basis: LYNUSDT (the owner's word), ban hours (the exchange's rule). Tries: 24 cells, 2 words.
