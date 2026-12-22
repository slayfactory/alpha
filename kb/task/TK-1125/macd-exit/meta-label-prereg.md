# Meta-label on the blows, MVP (before the count)

Owner: «а че там по ивент дривенам? лопес де прадо или еще какие штуки?» · «только если пробуешь не упарывайся жестко. сначала мвп собирай на неделю или 2 или 3 или месяц» (В-370) · «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» (В-369) · «пока продолжай … перекапывать».
A reading of stored fills plus one pass over the tape around them. No engine run, no new days.

## 1. Question
The first signal (a blow, a bounce of 2 %, one limit at the extreme) fires on every blow from 2.5 %. The working line keeps the blows of 5 % and more and throws away the rest, which lose: a cut by ONE feature. López de Prado's second model asks: given the signal, which of them to take?
- **MAIN:** among the blows UNDER 5 %, does a model of ten features known when the order is sent pick trades that earn in a month it has not seen?
- Beside it, without a rule: does the same model drop losers of the line itself (5 % and more)?

## 2. Material
Cell 56 of the map of the blow (`q-be2.5-w1000-bb2`; blow ≥ 2.5 % in 1 s, bounce 2 %, stop a quarter of the blow, 5 $ at risk, exit P 12/104/42), `/data/tk1125/blow-map/run/p{0,250,500,750}`, 1 Oct – 18 Dec, LYNUSDT out. About 644 fills a grid, 466 of them under 5 % at the bounce print; 97 % are common to the four grids: **one sample of about 640**, so a fill is one event (coin, side, blow second), its result the average over the grids that have it.
Known before this count (seen): under 4 % 353 trades −619 $, 4 – 5 % 113 −24 $, 5 % and more 178 +241 $ (model price). So the pool of MAIN starts at about −1.4 $ a trade.
Result of an event = net $ at the model price **less 0.30 $** (the measured cost of the real book: 0.19 – 0.37 $ a trade on the lines read so far). Label for the fit = that / 5 $, held between −1.5 and +3 (three trades must not write the model); the reading uses the unheld $.

## 3. The ten features (at the moment the order is sent, only prints before it; the sign is turned so that «with the blow» is plus)
| # | feature | why |
|---|---|---|
| 1 | size of the blow in 1 s, % | the cut of today |
| 2 | share of the blow's $ in its densest 50 ms | one sweep or a run of many |
| 3 | $ of the blow second / the coin's $ a minute over the last 24 h | how unusual |
| 4 | ms from the extreme to the bounce print | how fast it is bought back |
| 5 | $ against the blow in the bounce / $ of the blow | who buys it back |
| 6 | range of the 10 minutes before the blow, % | out of a calm or inside a storm |
| 7 | move of the last hour, with the blow, % | the end of a run or its start |
| 8 | hours since the coin's last known wick, held at 720 | the list |
| 9 | $ of the last 24 h | the size of the coin |
| 10 | move of BTCUSDT over the last 10 s, with the blow, % | the market or the coin alone |

No feature is added, dropped or redefined after the count. A feature without data (24 h of tape missing) is given the median and counted.

## 4. The model
Each feature → its rank among the training events, 0 – 1. Ridge regression of the label on the ten ranks, penalty = the number of training events × 0.1, no search over it. Three folds: fit on two months (all blows ≥ 2.5 %), applied to the third. An event is taken when the predicted label is above zero.
No other model, no second threshold. Beside it, descriptive: the table of each feature alone in thirds (cut on all events), $ and trades by month and by side, **no rule attached**.

## 5. Reading (blows under 5 %, the three unseen months together, $ as four grids / 4)
- `sum`, trades, $ a trade, band by redrawing 3-day blocks (4 000), sides, months, win rate, win / loss, worst trade.
- **Chance:** labels shuffled inside (month × under / over 5 %), the whole fit and choice repeated 1 000 times: how often the $ a trade of the taken events is as high.
- **Can it see?** 0.5, 1 and 1.5 R a trade planted on the events of the upper half of feature 5: how often the rule below fires (200 draws each).

**Rule.** «Candidate»: sum > 0, at least 40 events taken, chance ≤ 5 %, each of the three months not below −25 $. Then: the picked trades go through the real book and to the critic. «Not seen»: anything else; the table of thirds then says whether a feature leans, and the event-driven branch ends its MVP here. If the planted 1 R is seen in fewer than half of the draws, the sentence is «644 trades cannot tell», not «it does not work».
Trials of this count: 1 (MAIN). It is on seen days, on a line whose 5 % was chosen on them.

## 6. Speed
One pass over the tape of the event's coin (24 h of $ from the day files, 1 h of prints before the event), in parallel over the coins, on srv under 8 threads: minutes, no engine lock. Reader in Rust (`book meta`, `src/wickentry/book/meta.rs`), with a brute-force test of every feature on a hand tape and a test that a print after the send moment changes nothing.
