# TK-1125 H-634: one score of all signs sizes version 4's orders

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «есть смысл сразу искать с помощью градиентного бустинга?» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «таймер мне совсем не нравится»

Thesis: each sign known at the send was read alone and most came out as «not shown» because one sign is weaker than the noise; their sum may be strong enough to send the poor lots smaller, so the largest fall gets smaller at the same income.

Base (the ruler): version 4 with a third at +2.5 %, repaired stop charge, 4 ms, 500 $ a grid; largest fall / risk-reward / $: February - July 10.1 % / 1.96 / 4 608, 1 October - 18 December 9.5 % / 2.12 / 1 477 (`post-only.md`). Lots: `/tmp/tk1125-po/{fj,oct}/new4` on srv, stored; no engine pass. Days: February - July and 1 October - 18 December 2026 (seen); no other day is read by the signs. LYNUSDT out. Fees 0.014 / 0.035 %.

## Signs, model and rule (fixed and pushed before any result is joined)

All at the send, from prints up to the bounce print, closed minute bars, the book stored for the size rule. No new download: the futures' distance from the index is **left out** (the stored rows do not hold it before the send). A window that would start before its range's first day is blank. 13 signs in 15 columns:

| # | column | what it is |
|---|---|---|
| 1 | blow | the stick's size, % |
| 2 | pre | ms from half of the 5 % to the 5 % print (speed) |
| 3 | spent_behind | $ of the prints going the stick's way from its start to the send / $ in the book between the extreme and our stop (H-541, H-540) |
| 4 | behind_usual | that $ behind / the median of it at this coin's earlier sticks of the last 7 days (H-594 took 24 h; 7 days is ours, so that fewer are blank) |
| 5 | turns | steps back of 0.5 % from the first 5 % print to the bounce (H-613) |
| 6 | to_bounce | ms from the last print at the extreme to the 2 % bounce |
| 7 | swing240 | highest over lowest minute close of the 240 minutes before the stick, less 1 (H-615) |
| 8 | usd24h | the coin's $ turnover of the last 1 440 closed minutes |
| 9 | usd1h | the same, 60 minutes |
| 10 | step | the price step / the entry price |
| 11 | prints1h | prints a second in the hour before the send |
| 12 | since_stick | hours from the coin's previous stick (any side), at most 168 |
| 13 | gave_back | that stick was given back: a minute after it, before the send, reached its pre-stick price again (1 / 0) |
| 14 | others10m | sticks of the same side on other coins in the 10 minutes before this stick |
| 15 | btc1m | BTC's move over the last closed minute before the send, signed by our side |

The list of sticks for 12 - 14 is every stick the cell had an order for (filled or not).

**Unit.** One stick (coin and side, fills at most 60 s apart) is one event; the four grids are not four samples. A stick's signs are those of its earliest send; its result is the mean over its lots of R (net after costs over the stop's distance), clipped at ± 3. All lots of a stick get the same share.

**Model.** Ridge on ranks (a column = the place among the training sticks, -0.5 … 0.5; a blank = 0), long and short apart. One penalty from 1 … 3 000 (8 steps) by leaving out one month at a time inside the training range. Train February - July, read October - December; train October - December, read February - July. Nothing is chosen on the reading range.

**Check of the eye** (before any result): on each reading range sticks get random thirds, the top third +edge/2 R, the bottom -edge/2 R, edge 0.2 and 0.4; how many of 200 draws pass the stop rule, and the size rule below (with 200 random deals in place of 2 000).

**Stop rule.** The score's rank correlation with R on the unread range against 2 000 shuffles (R shuffled among the side's sticks). Under the 90th percentile in **both** directions: no $ rows, said so.

**Size (one form).** Thirds of the score by the training range's borders, a side its own: full, two thirds, one third of version 4's own order. Nothing is made larger.

**Reading.** $ per $ of the bad case (the largest fall that one in twenty of 4 000 redraws of 3-day blocks exceeds), against: version 4 on the same redraws (share of redraws where the row's $ per $ of fall is higher); the same shares dealt to sticks at random (2 000 deals, shuffled within the side); version 4 at the flat mean share. **Kept** if on both reading ranges it beats version 4 in 80 % and more of the paired redraws and the random deal in 95 %, and risk / reward is not below version 4's.

**Boosting.** Only if the ridge passes the stop rule: 100 trees of depth 2, rate 0.05, no tuning, on the same ranks, read the same way as a second row.

**Gate before any score:** the reader gives 4 608 | 1 477 $.

**Drop basis.** No lot is removed: the score only changes the size. A blank sign is 0 in ranks (the middle).

## Count before any result (no $, `one-score/count.tsv`)

| range | lots (four grids) long / short | sticks long / short |
|---|---|---|
| February - July | 3 701 / 2 345 | 929 / 586 |
| 1 October - 18 December | 1 011 / 976 | 254 / 244 |

- Coverage of sticks: every sign 85 % and more, but `behind_usual` 65 / 70 % (a coin's first stick of the week has no usual) and `gave_back` 86 / 85 % (a coin's first stick of the range has none).
- Four signs are nearly one: the coin's 4-hour swing, its 1 h and 24 h turnover and its prints a second (rank correlation 0.67 - 0.98); the price step (-0.47 … -0.75) and hours since its last stick (-0.54 … -0.75) lean on them. So the ridge has about eight separate signs, not fifteen.

## Check of the eye, before any result (`one-score/eye.tsv`)

Planted edge between random thirds of the sticks (top +edge/2 R, bottom -edge/2 R), 200 draws.

| edge | stop rule sees, Feb - Jul / Oct - Dec | size rule keeps, Feb - Jul / Oct - Dec | size rule keeps on both |
|---|---|---|---|
| 0.2 R | 192 / 154 | 5 / 19 | **0** |
| 0.4 R | 199 / 185 | 51 / 47 | **12** |

**The size rule is nearly blind:** an edge of 0.4 R between the thirds passes it on both ranges in 6 of 100 draws. So «does not pass» below is not «no edge». The stop rule does see such an edge. Gate: version 4 with a third makes 4 607.77 / 1 476.59 $ (holds).
