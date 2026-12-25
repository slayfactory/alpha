# TK-1125 / H-572: the open lot and the mark (written before any $ of a cell)

Owner: «поискать выходы, входы или места, где можно срезать убыток с помощью Марка» · «запрещено пользоваться пересидкой как взломом системы» · «если у нас 5% стоп у нас должна быть сниженная позиция при этом» · «таймер мне совсем не нравится».
**Thesis.** See: the lot is open and the mark prints a row; liquidations of one side follow within 250 ms of its stamp. Do: a row against us = leave at once; a row with us = stay past the colour's exit while the mark still pushes our way. Why: forced orders after the row move the price the row's way. If false: leaving at a row against us costs more on the lots that would have turned than it saves on the stopped ones.

## Object
- Lots: cell 3404 of every contract (`one-clock/runs.tgz`, `x1/p0 p500 p250 p750`), 1 Oct - 18 Dec 2026, days seen. **Fine step** (price step under 0.01 %) is the headline, every contract beside. Four grids are one sample: $ and counts a grid = sum / 4.
- A row of the mark: the stored rows (`tk1125-mark`, `-mev-mark`), move = mark / mark of the row before, only if the two are at most 1.5 s apart. Known at its stamp + 95 ms; our order flies 4 ms; the exit is the first print of the exit's own side from then, with the lot's own run slippage.
- Live way out, replayed: the stop (first print at it, not sent before fill + 4 ms) and the colour (MACD 12/104/42 on 0.25 s bars). Whichever order is sent first is the exit; a tie is live's.

## Cells, fixed
"Against" = the row's move against the lot's side, "our way" = with it. A row counts for L1, L2, E2 only if it became known after the fill; the order leaves at max(known, fill + 4 ms).
- **L1** leave at the first such row of 1 % and more against. **L2** the same at 0.3 %.
- **L3** leave before the row: the forecast of row j = the study's own mark (index of row j-1 x the last ratio mark / index off the 3 % cap) over row j-1, 1 % and more against; sent at max(row j-1 known, fill + 4 ms), only before row j's stamp. It can differ from zero only after a capped row (else the ratio is row j-1's own).
- **L4** half size (planned risk at the hard stop stays 5 $). While the last print is at or beyond the old stop, leave when the last known row (any age) is 0.3 % and more against; asked at each such print and each new known row. Hard stop at two stop distances from the entry. The colour stays.
- **E1** at the colour's send, if the last known row is 0.3 % and more our way, stay; leave at the first row that is not (or 1.5 s after the last row if none comes). The stop stands.
- **E2** at a row 0.3 % and more against, while the last print is in plus against the entry, leave.
- **Controls, one a cell:** the same rule with the futures' own last-print move over the row's second (s - 1 s, s] in place of the row's move, same moments. L3's control: that move of row j-1's second, 1 %, at L3's moments. If the control does as much, it is not the mark.

## Reading
- Both arms priced alike: `book walk` + `book flight --lots`, deposit 500 $, R = 5 $. Headline = the tape's own-side print (`usd_model`); the stored book (`usd_real`) said apart.
- Per cell and control: lots touched, saved on losers, lost on winners (by the sign of the live lot), $ and % of 500 $ a grid, drawdown, Sharpe, won of 100, plus over minus, worst lot, MFE / MAE, months, long / short, $ at live's drawdown, band of the paired difference (3-day blocks and coin-days, the wider), without the largest coin and the largest day.
- Ceiling (live lots a grid, fine step): 184.5 stopped = - 949 $ (book), 90.75 of them (- 511 $) live to see a row; 77 die within 0.1 s; 221.75 colour = + 1 898 $. Recounted below by the stored rows.
- Five lots by hand for each cell that gains and five it spoils, tape and rows beside. Attack: a later row, the row of the fill's second, stop and row in one ms.
- 6 cells + 6 controls, nothing tuned after this page. No verdict: the days are seen.

## Drop basis
| condition | whose notion | formula | how checked | count |
|---|---|---|---|---|
| LYNUSDT | owner | coin = LYNUSDT | the reader's `DROPPED_COIN` | blind |
| not fine step (headline only) | task | step of the day before / entry >= 0.0001 | `book flight --lots-step-under` | blind |
| lot the 500 $ deposit refuses | robot's money | buying power 500 $ taken | `book flight` grant | blind |
| no row known within 1.5 s at the fill: the lot stays, the rule may wait | ours | no row with stamp + 95 in (fill - 1.5 s, fill] | merged store | blind |
| rows over 1.5 s apart: that row moves no exit | ours | stamp - stamp before > 1 500 | merged store | blind |
| colour's turn not replayed: live exit kept | ours | replayed send's print != stored exit | gate on colour lots | blind |
| no print after a rule's send: live exit kept | ours | none of own side in the tape read | counter | blind |

## Blind counts (no $)
Measured before any $ (`blind.tsv`; fine / every, lots a grid). Lots 406.25 / 1 320.75 (stopped 184.5 / 681, colour 221.75 / 639.75); LYNUSDT 0; no row at the fill 0 / 0; colour not replayed 0 / 0; stops in the ms of a row 0.
Ceiling by the stored rows: stopped lots that see a row before their stop leaves **88.75** / 346.25 (the coordinator's 90.75: two lots apart, not traced); out within 0.1 s 77 / 234.5.

| lots touched (fine) | L1 | L2 | L3 | L4 | E1 | E2 |
|---|---|---|---|---|---|---|
| mark, stopped + colour | 62.25 + 183.5 | 77.75 + 217 | 14 + 41 | 76.5 + 0 | 0 + 73.5 | 48.25 + 212 |
| futures control | 72.25 + 187.5 | 82.75 + 215.5 | 93 + 199.5 | 78 + 0 | 0 + 60.25 | 53.25 + 198.75 |

L4 also halves every lot. L3's mark fires rarely by construction (only after a capped row); its control does not.
