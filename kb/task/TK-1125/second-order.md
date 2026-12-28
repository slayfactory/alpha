# TK-1125 H-632: one more order at the further extreme (plan and reading rule, pushed before any $)

Owner: «где купить в конце палки так чтобы ебало себе не сломать если что» · «сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «да если был новый импульс мы пока такое рассматриваем» · «2 раза не попали в сделку, на третий идеально попали» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард».

**Thesis.** A stick that goes through our limit and our stop ends further on; the 60 s quiet lets nobody stand at its real end. One more limit there, on its own 2 % bounce, buys the end that the first order missed. **False** if the second orders lose, or only add risk that a bigger first order would add as well.

**The base beside every row:** version 4 with a third off at +2.5 % (`post-only.md`): 4 404 $ / largest fall 10.3 % of 500 $ / risk-reward 1.78 on 1 February - 31 July and 1 377 / 9.7 % / 1.87 on 1 October - 18 December 2026 (4 ms); 2 645 / 18.1 % / 1.53 and 764 / 10.4 % / 1.73 (8 ms).

**Known against it (H-514):** with the 60 s quiet dropped altogether money and fall both grew by about a half. This task differs: ONE second order a stick, only at a further extreme.

## Definitions (the long; the short is the mirror)

- **Stick** = version 4's blow (coin, side, grid, the blow's print) and its order: a fine-step coin, or a long on a still coin.
- **E1** = the extreme the first order's first send was priced from.
- **The first order is over** at the time the robot knows it:
  - *stopped*: its stop's market sale + 100 ms (the stop's limit) + two flights + one flight of news;
  - *not filled*: taken back by the wave, or by the 1 s of life (list coins: arrival + 1 000 ms) or refused and never sent again; + one flight;
  - a lot that left by the take or the colour, not by the stop: **no second order**.
- **Further extreme**: a print within 60 s of the blow, beyond E1 by at least X. It may be printed before the first order is over.
  - **row A**: X = the first order's own stop distance (a quarter of the blow, 0.3 - 5 %);
  - **row B** (a new impulse): a print after the first order is over, 5 % or more against the last print at least 1 s back, itself within 60 s of the blow and beyond E1 (any distance);
  - **control (b)**: X = 0.05 %.
- **The send**: the first 2 % bounce off the furthest extreme that stands after both the first order is over and the further extreme is printed; 0.05 % short of that extreme; the engine's own order rules (whole ms of the bounce, the wave's life, post-only refused by the quote or a later taker with the H-621 crossed list, resend after a refusal).
- **Life**: version 4's own: the wave, and a lot filled over 1 000 ms after its arrival is dropped (here also on still coins).
- **Stop**: a quarter (0.3 - 5 %) of the whole way from the blow's reference print to the further extreme; size 5 $ at the stop, at most 500 $, capped by the takers of the second after the fill, times the book to the stop (list coins).
- **Exits**: as version 4: a third at +2.5 % (list coins), the rest on the colour, a limit at the stop 100 ms, then market.
- **Deposit**: first and second lots in one 500 $ deposit a grid, dealt in the order of the fills.
- One second order a stick.

The second lots are built from the stored first orders by the engine's own order, exit and size functions (no engine pass), then priced by the same chain as the first lots (stop news, book walk). **Gate:** the same functions on the stored first orders give version 4's stored lots exactly; if not, stop.

## Rows and controls

- **A**, **B**, each split by the first order's fate (stopped / not filled).
- **Control (a)**: no second order, every first lot larger by one factor (500 $ a lot at most), the factor at which its bad case equals the set's.
- **Control (b)**: as A with X = 0.05 %.

## Reading rule

**Bad case** = the largest fall of closed $ that one in twenty of 4 000 redraws of whole 3-day blocks exceeds (mean of four grids).

A row is **kept** if on BOTH ranges at 4 ms the set (version 4 + the second orders) earns more than control (a) at the same bad case, and at 8 ms the second orders' own $ are not below zero on either range.

Printed first: largest fall %, bad case %, risk / reward; then $; all / long / short; months; the ten best lots' share; the longest row of losses.

Ranges: 1 February - 31 July and 1 October - 18 December 2026, four grids, 4 and 8 ms. Seen days: a candidate, never a proof. No other day is read; no other threshold is tried.

First reading (MVP): row A, 4 ms, February - July, one grid.
