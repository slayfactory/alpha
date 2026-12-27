# TK-1125 critic: exits on version 4 and the stop that does not wait (H-620, H-622)

Read: `kb/task/TK-1125/exits-v4.md` @ 497681485 with its tables, `looks/src/assembly/`, `looks/src/riskset/money.rs`, `looks/src/fastturn/saw/turns.rs`. Seen days only: 1 February - 31 July and 1 October - 18 December 2026. $ on one 500 $ deposit, mean of four grids, fee 0.014 / 0.035 %. Below, "site" = version 4 as the site sells it, a third at 2.5 %.

**FIX, 8 texts and one line of code. The best working direction stands: a third sold nearer than 2.5 %, at 1.5 stop distances (1.5 R) or at a third of the stick. Against the site it takes 4 - 6 $ off the largest fall at 4 ms and keeps risk / reward. H-622 falls: its price "at the send" holds a price of 4 ms later.**

| claim | verdict | in one line |
|---|---|---|
| a. a third at 1.5 R is the best row | FIX | fall holds against the site (-4.3 / -4.6 $); 83 and 94 % of the risk / reward gain is only "a third instead of a half" |
| b. two thirds at 1.5 R, does not carry to 8 ms | FIX | on October - December at 8 ms the largest fall cannot see an exit at all |
| c. H-622, one reading of sixteen | FIX, not a find | look-ahead in the column; with the right price $ -15 and -13, the fall gain is one lot |
| d. falls are rows of losses on one coin | FIX | true for February - July; on October - December 1 fall of 10 has such a row |

Scope vs owner words: «меня интересует всегда просадка и риск ревард» and «с тейком наполовину … на треть» are answered by the page's grid; the comparison was with a half, the site sells a third - that is the main FIX. No timer («таймер мне совсем не нравится») is proposed here.
Speed first: no engine run; one build and one reading of the stored lots per flight on srv in the memory disk, then small tables (seconds each). The build took 23 min and the 4 ms reading 23 min on a machine loaded by others (load 13 - 20); February - July was read before October - December was written.
Drop basis: 4 conditions, 0 checked as detectors, 1 only label (the pick rule's "$ not under version 4", every row stays in the tables), 3 reject: LYNUSDT (his word), an order that filled later than 1 s (ours, version 4's lever), the lots of 1 February (ours, their warm-up is a closed day).
False positive: the third at 1.5 R against the site is +25 $ on February - July, of it June +19, April -11; +2 $ on October - December (December +13, November -10). Ten best lots carry 7 and 17 % of its $. Its fall gain is mostly one lot a range: CLO +3.8 of 4.3 $, BTW +4.4 of 4.6 $.
False negative: a third at a third of the stick has a fall not above the site's in 12 of 12 cells (range x side x flight; -5.0 / -5.9 $ at 4 ms, -3.7 / 0 at 8 ms), risk / reward +0.04 / +0.01, for $ -14 / -30 at 4 ms. Two thirds at 1.5 R has the smallest fall (-8.2 / -9.0 $) for risk / reward -0.30 / -0.39.

Axes: claim a = true plus in direction, its size part false plus (one lot a range, half the compared gain is the share). Claim c = false plus. Claim b "does not carry" = false minus on October - December (a blind bar). Claim d = true plus on one range, false plus on the other.

## 1. Which one change holds

Difference to the site: fall $ / risk-reward / $.

| row, rest on the colour | 4 ms Feb - Jul | 4 ms Oct - Dec | 8 ms Feb - Jul | 8 ms Oct - Dec | cells of 12 with fall not higher / risk-reward not lower |
|---|---|---|---|---|---|
| **third at 1.5 R** | -4.3 / +0.04 / +25 | -4.6 / +0.02 / +2 | -2.3 / +0.01 / +19 | 0 / 0.00 / -8 | 10 / 9 |
| **third at a third of the stick** | -5.0 / +0.04 / -14 | -5.9 / +0.01 / -30 | -3.7 / +0.02 / +5 | 0 / -0.02 / -30 | 12 / 9 |
| third at 2 % | -3.8 / +0.03 / -46 | -6.6 / 0.00 / -35 | -6.3 / 0.00 / -19 | 0 / -0.01 / -20 | 11 / 6 |
| third at 2 R | -1.3 / 0.00 / +98 | +0.4 / +0.01 / +6 | +3.1 / +0.01 / +102 | 0 / +0.03 / +7 | 7 / 8 |
| half at 2.5 % (the page's "version 4") | -2.6 / -0.22 / +1 | +0.1 / -0.28 / -7 | -1.1 / -0.17 / -24 | 0 / -0.16 / -23 | - |

- **How much of claim a is the share, how much the level.** Risk / reward 1.565 -> 1.781 -> 1.825 and 1.590 -> 1.873 -> 1.892 (half at 2.5 % -> third at 2.5 % -> third at 1.5 R): the share gives 0.22 of 0.26 and 0.28 of 0.30. The fall is the other way: a third instead of a half costs +2.6 $ on February - July and nothing on October - December; the level gives all of the gain.
- **Risk / reward from the share is no money.** Won falls with it, 65.8 -> 62.2 and 62.9 -> 58.5 of 100; pluses over minuses stay 3.0 and 2.7. It is the owner's measure and it is higher, but it must be shown beside the won share.
- **By side** the level's gain sits on one side a range: longs 49.5 -> 45.0 and shorts 48.8 -> 48.5 on February - July; longs 46.2 -> 47.0 and shorts 42.1 -> 36.5 on October - December.
- 1.5 R is 2.2 % of the price at the middle lot and nearer than 2.5 % for 68 and 73 of 100 lots: "a little nearer" is the mechanism, not the number 1.5. All five nearer thirds (1.5 %, 2 %, 1 R, 1.5 R, stick / 3) lower the fall on both ranges; 2 R and half the stick do not.

## 2. Recount

Own limit prices, own print filter, own deposit, fall and risk / reward over the stored lots (sizes and admission are the reader's). All rows meet the branch's to the cent.

| 4 ms | fall | grids | mean of the five deepest | risk / reward | $ | won |
|---|---|---|---|---|---|---|
| Feb - Jul, third at 2.5 % | 51.35 | 51.4 51.8 50.3 51.9 | 41.0 | 1.781 | 4 403.6 | 62.3 |
| Feb - Jul, third at 1.5 R | 47.03 | 47.1 47.4 46.0 47.6 | 39.0 | 1.825 | 4 428.9 | 62.2 |
| long, 2.5 % -> 1.5 R | 49.54 -> 44.99 | | 35.5 -> 32.4 | 1.771 -> 1.829 | 2 929.7 -> 2 944.1 | 63.2 -> 63.0 |
| short | 48.81 -> 48.54 | | 30.5 -> 30.5 | 1.781 -> 1.801 | 1 473.9 -> 1 484.8 | 60.7 -> 60.9 |
| Oct - Dec, third at 2.5 % | 48.37 | 47.0 48.6 48.6 49.2 | 36.8 | 1.873 | 1 377.4 | 58.5 |
| Oct - Dec, third at 1.5 R | 43.82 | 42.6 44.2 44.2 44.2 | 34.3 | 1.892 | 1 379.3 | 58.5 |
| long | 46.16 -> 47.02 | | 27.0 -> 26.9 | 1.935 -> 1.898 | 818.4 -> 812.5 | 60.9 -> 61.4 |
| short | 42.11 -> 36.50 | | 26.8 -> 24.0 | 1.781 -> 1.850 | 558.9 -> 566.8 | 56.1 -> 55.7 |

## 3. Artefacts

- **Fill rule: clean.** Only a taker of the other side a whole price step beyond the limit fills it, no more than its coins. Two steps beyond: 1.5 R does not move, 2.5 % loses 6 and 4 $. At the price itself: +1 and +3 $.
- **Before the lot is ours: no.** 0 fills earlier than the entry plus two flights.
- **One soft place.** For 86 of 1 077 lots a grid (24 of 381) the price is already past the limit when the order arrives. The model fills it at the limit as a maker. If such an order were refused: site 55.1 and 48.4 $, third at 1.5 R 50.4 and 44.9 $; the difference stays -4.8 and -3.5.
- **The fall is one deposit in time order**, by the closed $: yes. Open lots are not in it, so the owner's screen will show a deeper one (H-600).
- **Grids hide nothing** (worst against mean at most 0.9 $), because they are one path, not four tries.
- **Is it more than noise? Partly.** Fall of the third at 1.5 R less the site's, 1 020 draws, mean [5 .. 95 %], share of draws lower:

| drawn again by | February - July | October - December |
|---|---|---|
| 7-day blocks | -2.2 [-5.6 .. -0.2], 97 % | -2.6 [-4.5 .. +0.1], 90 % |
| days | -3.9 [-8.8 .. +0.5], 81 % | -0.8 [-4.4 .. +0.9], 69 % |
| coins | -3.3 [-12.2 .. +2.4], 68 % | -5.5 [-18.5 .. +2.8], 67 % |

The sign is the same in all six, zero is inside in five. Expect 1 - 4 $, not 4.6. A half against a third at 2.5 % is not told apart (24 - 79 % of draws).

## 4. H-622

- **The column is not the book at the send.** `read.rs:98` takes `w.p_out`, the engine's own price at the order's arrival (last trade), and adds the book's change from the send to the arrival. The book's price at the arrival stays inside with a minus sign: a lot whose book at T+4 is better than the last trade at T+4 looks "far beyond". That is exactly a lot where the market sale at T+4 is good. Rebuilt from `walk.tsv`, the branch's column comes out equal to 1e-14. `read.rs:99` ("book, arrival") is the last trade's price, not the book's.
- **By hand, the lots the page lists:** the book at the send itself stands a whole stop distance beyond in 10 of 18 and 2 of 5. SIREN 2.04: 0.15, not 2.96. AGT 24.05: 2.4 stop distances on the good side of the stop, book 290 ms old. BTW 20.10, Q 26.10, EVAA 1.12: at T+4 the book is 1.1 - 2.3 stop distances better than the stop while the last trade is beyond it.

| X = 1 | touched | fall | $ against version 4 (half) |
|---|---|---|---|
| Feb - Jul, branch's column | 18.8 | 48.7 -> 43.0 | -1 |
| Feb - Jul, the book at the send | 12.5 | 48.7 -> 43.9 | **-15** |
| Oct - Dec, branch's column | 6.0 | 48.4 -> 48.4 | +19 |
| Oct - Dec, the book at the send | 6.0 | 48.4 -> 48.4 | **-13** |

- X = 0.1 / 0.25 / 0.5 with the right price: -75 / -50 / -52 $ and -53 / -51 / -11 $.
- **The fall gain is one lot:** TAC long, 10 July, -15.2 -> -6.2 $, inside the deepest fall, 1.04 against a bar of 1. That lot alone gives 48.74 -> 43.92. A draw, not a find. "Under every draw" said only that a random pick rarely takes TAC.
- **Known to us then?** Not shown. The book carries the exchange's clock, 0 - 290 ms old in these lots, and the way of the news to us is not counted (version 4's own stop has the same convention).
- **Beside, version 4 itself:** its limit at the stop is judged by the last trade, its market sale by the book. In 26 and 15 lots a grid the book at the arrival stands at the stop or better, where a limit would fill at once: +7 and +27 $, the fall unchanged. Not a gain to book: which of the two prices is true there is open.

## 5. What the falls are

40 rows are **10 different falls** a range, each seen by four grids. One coin is half the depth or more in 9 of 10 and 6 of 10. Three or more losses in a row on one coin: 7 of 10 and **1 of 10**. The deepest of October - December is 9 lots on 7 coins in 32 hours (BTW 33 %) in three grids of four.

"No lever helps out of its own range" is true of the picked one only. "After 2 stops on the coin a half until its next win" lowers the fall in all four cells (-4.9 / -5.0 at 4 ms, -11.1 / -7.0 at 8 ms) for $ -247 / -165 / -170 / -105. A deposit made smaller by the same $ would give -2.7 / -5.8 / -5.8 / -7.4: better than that on February - July only.

## FIX, texts

1. `exits-v4.md:7-14` -> add a column "site: a third at 2.5 %": fall 51.4 / 48.4 / 90.3 / 52.0, risk / reward 1.78 / 1.87 / 1.53 / 1.73, $ 4 404 / 1 377 / 2 645 / 764. Headline: «Against the site's version a third at 1.5 R takes 4.3 and 4.6 $ off the largest fall at 4 ms, risk / reward +0.04 and +0.02, $ +25 and +2. The rest of 1.57 -> 1.83 and 1.59 -> 1.89 is a third instead of a half, and won falls by 4 points with it.»
2. `exits-v4.md:7` «It is the one row of the four beside it that is not worse …» -> add «Against the site it is worse in one cell of the all-side four: $ -8 at 8 ms on October - December. A third at a third of the stick has the fall not higher in 12 of 12 cells, for $ -14 and -30.»
3. `exits-v4.md:14, 75` -> «At 8 ms on October - December 138 of 149 exits give the same 52.0 $: that fall (12 - 13 October) is lots hardly any exit touches. The largest fall says nothing of the take there.» «does not carry» -> «carries on February - July (-6.7 $ against the site), cannot be read on October - December».
4. `exits-v4.md:32` (chance) -> «By 7-day blocks the fall is lower by 2.2 [0.2 .. 5.6] and 2.6 [-0.1 .. 4.5]; by days and by coins zero is inside on both ranges. One lot a range makes most of it (CLO, BTW).»
5. `looks/src/assembly/read.rs:98-99` -> the price from the sale's own net: `l.p_in * (1.0 + sd * (net + MAKER + TAKER))` with `net_send` for the send and `base` for the arrival; a test on a lot whose last trade and book differ. Then `gone*.tsv`, `together.tsv` and the 8 ms tables again.
6. `exits-v4.md:48-49, 60-66, 76` -> «H-622: none of sixteen holds. The one that stood out used a price of 4 ms after the send. With the book at the send X = 1 gives $ -15 and -13; the fall 48.7 -> 43.9 is one lot, TAC of 10 July.»
7. `exits-v4.md:55` -> «Ten different falls a range (the four grids are one path). One coin is half the depth in 9 and 6 of 10; 3 and more losses in a row on it in 7 and 1 of 10. October - December falls are several coins within a day or two.»
8. `exits-v4.md:50` -> add the row of section 5 «after 2 stops on the coin a half until a win» with its $ and the smaller deposit beside it.

## Development

- **What works, and why:** the first part taken a little nearer catches the lots that go 2 % our way and walk back. The third keeps the big wins on the colour. That is why the fall moves and risk / reward does not.
- **Run first, one row frozen before new days are opened:** a third at 1.5 R, with a third at a third of the stick beside it, against the site's third at 2.5 %, at 4 and 8 ms. Read the mean of the five deepest falls beside the largest one: it is not one lot (41.0 -> 39.0 and 36.8 -> 34.3).
- **H-A, the stick that was never given back.** If the coin's last stick did not return half of itself and the next one the same way goes beyond its extreme, the coin is being repriced, not swept. Known at the send, no clock. First look, 11 cuts read: such lots pay 2.29 against 3.12 $ and 2.10 against 3.02 $ a lot. At half size the fall goes 51.4 -> 40.3 (a deposit smaller by the same $: 47.8) and 48.4 -> 47.3 (46.2). Works on one range. My proxy is the best price of our last lot; the run needs the tape's own return.
- **H-B, one bet on several coins.** October's deepest fall is 7 coins within 32 hours: the risk of a new lot should count the risk of lots still open or lost since the deposit's last high, all coins together. First look (2 and more other coins with a lot in the hour before, half size): 51.4 -> 37.7 and 48.4 -> 47.3. These lots pay more a lot (3.52 against 2.90, 4.44 against 2.78), so it is a size question, not a bad mark. Replace the hour by "still open".
- **H-C, who stands behind the row.** Open interest that stays up after a stick we lost to = positions built, the next stick goes on; open interest gone = forced closing, it comes back. Joins H-618 to the coin's row of losses. Not counted: needs open interest at the send of about 300 and 90 second lots.
- **H-622 stays a direction as insurance** against a rare jump (the ROBO kind), not as income: 12.5 and 6 lots a grid cannot tell. It wants the jumps of all coins, not only of our lots.
- **Outsider kept:** two thirds at 1.5 R, the smallest fall of the simple rows, if the owner puts the fall above risk / reward.

## Not checked

The 8 ms recount (my reading was stopped to free the machine; the branch's 8 ms tables are used); admission and sizes of the lots (the reader's); the book store itself; random control of the exit level; falls with open lots marked; August - September and the days after 18 December not opened. `exits.tsv`'s other 140 rows were read only as differences to the site.

## Reproduce

srv `/tmp/tk1125-crit/` (memory disk, gone at a restart): the branch's reader at 497681485 with one added dump (`keep/crit.rs`: lots and what may fill a limit at five levels, three fill rules), `out4/`; `a.py` (recount, fill rules, draws), `h622.py` (the column), `last.py` (single lots), `hyp3.py` (first looks); outputs `*.txt`. No table of the project rests on these scripts.
