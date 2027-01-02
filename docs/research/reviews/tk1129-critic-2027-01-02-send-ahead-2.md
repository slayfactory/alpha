# TK-1129 critic: the send-ahead, round 2, and the own stop (2.01.2027)

Read: `t3/tk1129-stop-limit` @ 192a7ae04, `stop-limit.md` «Round 2», its tables, `xrobot.rs`, `xsplit.rs`; `t3/tk1129-own-stop` @ c37d1b2e1 for item 4.
Owner: «Нормально. Больше всего беспокоит очередь на вход и выход конечно» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

Recounts are from the lots already written, dealt by the same `alpha-rows`. My control equals the page to the dollar (D 1, alive 11, fallback 11: 10.37 % / 1.69 / 2 772 $ / 1 547). Cells: fall % / risk-reward / $ / lots, one 500 $ deposit, exit 8 ms. All are a **model**. Tonight's live numbers are the brief's; I did not check them.

## Verdicts

| item | verdict | the count behind it |
|---|---|---|
| 1. «not better than the ordinary order made larger» | **holds**; two sentences beside it overstate | door by the crowd: 0.90 (February - July), 1.00 (October - 18 December) of the enlarged order's $ |
| 2. a rule that keeps the ordinary fill and adds `only` | the rule exists, **no gain over enlarging** | 4 078 $ against about 4 340 $ at a 9.8 % fall; October - December 1 146 $ at 9.9 % against at most 1 026 $ |
| 3. alive 7 or 11 | read **11** | news 2 - 3 ms + send to `NEW` 6 - 8 ms = 8 - 11 ms from the print |
| 4. the own stop, `limit` | tonight neither passes nor fails it: **2 triggers, none a closing order** | may go on at 20 $ after one whole road on the exchange; not at 250 $ |

## Item 1

- **The tables carry the sentence.** I repeated the means over alive 7 and 11, D 0 - 3: 1.09 at fallback 11, 0.87 at fallback 4. At fallback 4 no cell beats the larger order.
- **The ratio depends on the point of the curve, so give a range.** D 1, alive 11, fallback 11, February - July:

| size of the send-ahead | its fall / $ | ordinary order of the same fall, $ | ratio |
|---|---|---|---|
| x0.24 | 6.6 / 1 002 | about 1 450 | 0.69 |
| x0.40 | 7.7 / 1 490 | about 1 730 | 0.86 |
| x0.83 | 8.9 / 2 404 | about 2 000 | 1.20 |
| x1 | 10.4 / 2 772 | 2 641 (x4) or 2 270 (x1.5, fall 9.8) | 1.05 or 1.22 |

  «Loses at every D» is the x0.40 row only. The ordinary curve itself is flat from x1.5 to x4 (fall 9.7 - 10.4 %, 2 270 - 2 641 $), so 0.94 - 1.05 is a tie. Without any one month the last ratio against x1.5 stays 1.10 - 1.38.
- **At small orders it loses.** The edge appears only near full size, where the deposit has no room for all its lots. 20 $ on 101 $ is a fifth of the deposit an order, against about 320 of 500 $ in the count: near the x0.3 rows.
- **«Alive time: +7 points of fall» is one cell.** At D 0 the fall goes 11.6 -> 18.6 %, at D 1 10.0 -> 12.8, at D 3 11.0 -> 11.7. The $ are steadier: -562, -290 and +98. Write «-560 to +100 $, +1 to +7 points» (g = 1).
- **The `*` rows are fair to the send-ahead** in $, and hide that its fall is above anything the ordinary order reaches. The cause is the 500 $ cap on an order.
- **October - 18 December decides nothing here:** 0.92, 1.23, 1.18, 1.24 over D 0 - 3. October alone is 66 % of the levels' $ and five coins are 68 %.
- **What the page leaves out: the 11 ms door is not the usual one.** Tonight 16 - 290 prints in the 10 ms before gave a wait of about 0, and 917 - 1 246 prints 3 - 8 ms. So I let the ordinary order wait by the crowd: 4 ms at up to 294 prints, 11 ms above (the counts stored by `xcrowd`; 300 - 900 prints are not measured live).

| door by the crowd | February - July | 1 October - 18 December |
|---|---|---|
| ordinary order | 7.9 / 1.79 / 3 168 / 1 091 | 6.4 / 1.96 / 653 / 282 |
| ordinary order x1.5 | 9.9 / 1.81 / 4 381 / 1 087 | 7.2 / 1.97 / 816 / 280 |
| ordinary order x4 (all at 500 $) | 10.4 / 1.82 / 4 961 / 1 087 | 7.5 / 2.07 / 1 026 / 281 |
| send-ahead as on the page (D 1, alive 11) | 9.8 / 1.78 / 3 878 / 1 633 | 10.3 / 1.89 / 1 028 / 544 |

  The ordinary order makes 3 168 $ here, not 1 732 $: that, and not a smaller `only`, takes the gain away.

## Item 2

**Nothing known at the fill tells `only` from `both`.** February - July, D 1: of the levels' lots 239 `only` and 230 `both` fill in the first ms; by prints before the send `only` is 49 % up to 83, 51 % at 84 - 294, 39 % at 295 - 600, 42 % at 601 - 900. So the rule is not to choose: the ordinary order always goes, as today, and the levels stand beside it.

Two forms, chosen on February - July, October - 18 December read once; D 1, alive 11, every order whole.
**A** = the ordinary order always, plus all levels. **B** = the same, levels only where the 4 % print had over 294 prints in its 10 ms.

| door by the crowd | all | long | short | $ against the ordinary order of equal fall |
|---|---|---|---|---|
| A, February - July | 9.8 / 1.77 / 4 078 / 1 864 | 8.1 / 1.73 / 2 708 / 1 102 | 8.9 / 1.80 / 1 370 / 761 | 0.94 |
| B, February - July | 10.4 / 1.82 / 3 666 / 1 486 | 8.7 / 1.82 / 2 433 / 856 | 8.2 / 1.79 / 1 232 / 631 | 0.75 |
| A, 1 October - 18 December | 9.9 / 1.86 / 1 146 / 588 | 11.2 / 1.90 / 636 / 283 | 9.1 / 1.81 / 510 / 305 | 1.12 * |
| B, 1 October - 18 December | 9.9 / 1.84 / 1 055 / 508 | 11.8 / 1.89 / 553 / 224 | 8.5 / 1.79 / 502 / 285 | 1.03 * |

`*` = the fall is above the most the ordinary order reaches (8.9 %).

- **A is the better way to send ahead.** Were every wait 11 ms: 9.8 / 1.66 / 2 981 / 1 745 against the page's 10.4 / 1.69 / 2 772 / 1 547, and 9.9 / 1.81 / 1 096 / 579 against 10.6 / 1.87 / 988 / 536; 1.20 and 1.36 of the enlarged order.
- **Under the door by the crowd A is a tie.** Dropping any one month leaves it at 0.89 - 0.99 of the x1.5 order's $. At half size 0.91 and at least 1.15, at a third 0.75 and 0.94.
- **Its price is the single stick:** the worst one costs at least 108 | 134 $ against 25 | 30 $ of the ordinary order, because several whole orders stand on one fall.
- **At orders of 20 $ there is a cheaper lever:** the ordinary order can simply be made larger. A earns its place only once that order stands at its cap: x1.5 plus the levels is 10.8 / 1.85 / 5 148 / 1 840 against 4 961 $ at 10.4 % (February - July only).

## Item 3

The count's alive time runs from the exchange's stamp of the print that sent the order to the ms the order can fire: news 2 - 3 ms, then 6 - 8 ms to `NEW`, 8 - 11 ms. **Read the alive 11 rows with D 1.** Seven is right only if the exchange fires an order before it stamps `NEW`.

What hangs on it, form A, door by the crowd: alive 7 gives 9.3 / 4 237 $ (1.03) and 10.7 / 1 379 $ (1.34 *), alive 11 gives 0.94 and 1.12 *.

**The one measurement:** the age at which an order first fires = exchange stamp of the touching print minus exchange stamp of the print that made us send. Put the dummy's trigger one step ahead of the price, so that the touch comes 4 - 15 ms after the source print. Record for each: fired on that print, fired on a later one, or `-2021`. About 20 touches aged 7 - 11 ms decide: most fired -> 7, most missed -> 11. A trigger 2 % back almost never gives a touch that young.

## Item 4

- **BICO, +1 ms:** passes «< 6 ms», but it is no rush: at 314 prints an ordinary order waits about as little as at 290, near 0.
- **ACU, +9 ms in the storm:** fails the letter and meets the purpose. My line was built on our own sale acting at 8 ms; that sale is an ordinary order, and those waited 143 and 220 ms then. **The line was the wrong form.** The right one: the stop's match comes before our own sale, sent on the same print, would have come.
- Both were entry dummies, not closing orders; 600 - 1 250 prints, where the ordinary order waits 3 - 8 ms, has no trigger at all.
- **The limit form has a tail in a storm.** What the limit does not sell in 100 ms goes by an ordinary market order: about 9 + 100 + 143 to 220 ms after the touch. The count has 108 ms. Not counted.
- **The code waits longer than the count:** a stop that stands and does not fire is given 60 ms (`OWN_STOP_WAIT_MS`), then its cancel's answer, up to 60 ms more; the count sells at once. Not counted.

| before | needed |
|---|---|
| 20 $ | 1. a verifier's LAND on the branch (CI of c37d1b2e1 is green; no LAND seen). 2. One whole road on the exchange: entry with both stops, `NEW`, touch, sold, flat. 3. One touch before the fill: `REJECTED` heard, our own sale goes. 4. The fired order's name and the `DELETE` as the code takes them. 5. The 10 % spare stop stays: about 2 $ a lot. The time in a rush is **not** needed here: 20 $ orders are how it is measured |
| 250 $ | 1. Twenty own stops touched, about ten days at two stopped lots a day; in at least 18 the match comes before our own sale would have (18 is my bar). 2. At least five of them over 600 prints, one in a storm or on the made-up exchange with 220 ms. 3. The bare time after `REJECTED` and in the 60 ms wait, measured. 4. The limit stop counted on May - September, November and December, and once with the storm's road for the rest after 100 ms |

## Changes to the page

1. `stop-limit.md` headline: give the range (1.05 - 1.22 at x1, D 1) and add that under the door by the crowd it is 0.90 | 1.00.
2. «The other direction reads worse … loses at every D»: add the x0.83 point, 1.20.
3. «The alive time takes it: -562 $ and +7 points»: say D 0 only.
4. Name form A (the ordinary order never withheld) as the best way to send ahead.

## Development

- **The second leg on the exchange too:** limit at the level and a `STOP_MARKET` a little beyond it, in place of our market order after 100 ms. It takes the storm's tail away. Count the distance first.
- **Levels for storms only.** When ordinary orders wait 143 - 220 ms and a trigger 9 ms, the levels are the only entry. Needs the count of such minutes in the year: not counted.
- **Form A with one level, the nearest,** to bring the worst stick from -108 $ towards -25 $. Not counted.
- **Outsider that stays:** the send-ahead at alive 7, 1.54 | 1.84 at D 0 in an always slow door; item 3's measurement decides it.

## Lines

- Scope vs owner words: entry and exit queue, his two worries; items 1 - 4 of the brief only.
- Speed first: no tape or engine pass; stored lots and stored crowd counts, five deals of about a minute each or less.
- Drop basis: 4 conditions, 1 checked as detectors, 1 only label, 2 reject. Checked: the 294-print cut (`xcrowd`: 72 % of sends in the right third, chance 33 %), it picks the wait. Label: a shared stick = sends within 2 s. Reject, the page's: a filled level waits 60 s; an order's life and lots under 5 $ (removed lots not counted).
- False positive: levels' $ in October - 18 December are 33 % of both periods, the best month is April 26 % and October 66 % of its period, the five best coins 32 % and 68 %.
- False negative: form B loses 412 | 91 $ to A; A with alive 7 reads 159 | 233 $ higher with a fall 0.5 lower and 0.8 higher.
- Cell: the page's «not better» true-; `only` as a separate gain false+, since it cannot be taken without the levels' lots beside ordinary fills.
- Tries on February - July: 16 forms and sizes beside the ordinary curve (levels at half $, only in calm, only in the crowd, alive 7 and 11, both doors, three smaller sizes). October - 18 December read once, after the choice: A, B, the page's form, A with alive 7, A with the 11 ms door, A at three smaller sizes.

How: `tk1129-critic-2027-01-02-send-ahead-2.py.txt` (analysis only).
