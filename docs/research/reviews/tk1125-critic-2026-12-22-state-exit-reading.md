# TK-1125 critic: the reading of run PS-1461 (exit by the state of the position) — FIX

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/state-exit-reading.md` at 572bf187b, against `state-exit-prereg.md` § 4 and `state-exit-amendment-1.md`.
Own recount from `/data/tk1125/state-exit/p{0,250,500,750}/` (fills, macd-shape, fills-cap), four phases, dollars a phase, LYNUSDT out, seen days 01.10 - 18.12.2026. No engine run, no other month opened. Scripts and output: srv `/data/tk1125/critic-state-exit/` (`a.py` - `h.py`), analysis only.
Bands: 95 %, 3-day blocks, all phases inside. Cells checked against `cells.md`: 4200 - 4212 = A1 - A10, A2z, A3z, gate; 4220 - 4225 = B1 - B4, B2z, B2L.
Words: MPP / MPU = «мпп» / «мпу», the largest run-up / drawdown of the position; P = the 6/52/21 exit; handed = led on after the break because the position was in plus.

**Verdict: FIX, 10 items. Every number of the page that I recounted is equal. The words around them need work: two wrong statements, three omissions that change the decision, and a deposit sentence that is an identity.**

## 1. Recount: equal

| | page | mine |
|---|---|---|
| B2 - B1 | +980 | +979.7 |
| Oct / Nov / Dec | +453 / +595 / -68 | +453.1 / +594.7 / -68.1 |
| phases | +1 040 / +949 / +899 / +1 031 | +1 040.1 / +949.4 / +898.9 / +1 030.5 |
| long / short | (print) +408 / +571 | +408.3 / +571.4 |
| from lots in plus at the break | not on the page | **+976.0** on 2 414 lots; not handed +3.4; lots in one book only +0.3 |
| waiting in minus, B2 | 21 %, short 31 % | +206.8 = 21.1 %; short 177.1 of 571.4 = 31.0 % |
| MPP / MPU B1 | 1.16 / -0.91, -5.30, -9.56 | the same, own grouping of lots into positions |
| MPP / MPU B2 | 1.31 / -0.93, -5.33, -9.58 | the same |
| A2, A3, A4 over the mix | +4.17, +3.32, +0.74 | the same |

By month and side, B2 - B1: long +43 / +346 / +19, short +410 / +249 / -87.

## 2. § 4 (a): the 14 lots are not a bug, but the page has the unit wrong

- They are **14 lots in all four phases together** (3.5 a phase) of about 5 555, not «14 lots a phase». The dollars, +3.4, are a phase (+13.8 in all). The 17 joined lots are also a total. The reader does not divide the counts by 4 (`state_exit_read.py:86`).
- All 14 carry the joined flag, and no lot without it differs from A1 in exit time or dollars. They filled after a sibling was handed over, the new average was at or below zero, all left at the end of the fill bar. That is § 3 as written.
- They were never «in minus at the break»: they were read at their own fill bar. The reader puts every lot that was not handed into that bucket. With the joined lots in their own line, § 4 (a) is exactly 0 on the rest. Not a bug by the letter either.
- The page counts only the pleasant half. The 17 joined lots gained 18.4 $ in all against A1, their 17 handed siblings lost 77.6 $. The whole event is **about -15 $ a phase**, not +3.4.

## 3. «Something beyond the hold on seen days»

**Built as § 4 says: yes.** The fixed cells hold what they are named after (median 0.50 / 1.00 / 2.00 / 4.00 / 6.01 / 8.01 s).

**Is it fair?** Mostly.
- The result at the break is in both terms and cancels, so a position that was already good does not help the signal.
- That the signal's hold follows the price path is the thing being measured, not a bias. A bias would be a hold that follows something already known at the break. Weights inside strata: by the result at the break +4.09, by the range before the break +3.81, by range and side +3.56. So up to about 0.6 of the 4.17 is «which positions», the rest is «when».
- Inside one coin A2 gives +3.37 (long +0.07, short +5.92), A3 +2.83 (long +2.29, short +2.71). This control is too strict, there are few events a coin.
- The other way: 4.5 % of holds are above 8 s (mean 9.1 s) and are set against 8 s. At the slope of the fixed holds this is worth less than 0.1 bps.

**What the label does not say, and the page must.**
- The gain of A2 on positions in plus, +9.28 bps, is **5.12 from holding longer and 4.17 from the signal**. Long: 6.12 and 1.48. Short: 4.08 and 7.04.
- «More than a clock of the same holds» is not «more than a clock». One fixed 8 s hold (A10) makes +2 769 $ against +2 679 for A2: A2 - A10 = -90 $ [-475 .. 259]. The page does not show A10 at all.
- What the signal does buy against 8 s: handed lots with a bar in minus 19 % against 32 %, seconds in minus 429 against 2 037, stops 8 against 121, MPU worst 5 % -5.31 against -5.51. The same money with less sitting in minus. That is the real plus, and it is the one the owner asked for.

**Does it survive?** bps over the mix:

| | all | no best 3 coins | no best 10 events | no best and worst 10 events |
|---|---|---|---|---|
| A2 all | +4.17 [2.06 .. 6.36] | +2.18 [0.46 .. 3.75] | +1.94 [0.48 .. 3.33] | +3.04 [1.82 .. 4.19] |
| A2 long | +1.48 [-1.21 .. 3.73] | +0.44 [-2.56 .. 3.03] | -0.75 [-3.20 .. 1.65] | +0.95 [-1.04 .. 2.98] |
| A2 short | +7.04 [2.57 .. 11.69] | +3.40 [-0.58 .. 7.13] | +2.62 [0.11 .. 5.04] | +4.72 [2.49 .. 6.84] |
| A3 all | +3.32 [1.90 .. 4.82] | +2.18 [0.81 .. 3.75] | +1.86 [0.55 .. 3.21] | +2.88 [1.60 .. 4.16] |
| A3 long | +3.03 [1.17 .. 4.83] | +1.85 [-0.01 .. 3.87] | +1.00 [-0.69 .. 2.69] | +2.49 [1.02 .. 3.98] |
| A3 short | +3.57 [1.69 .. 5.42] | +2.08 [0.51 .. 3.54] | +0.95 [-0.59 .. 2.39] | +2.79 [0.76 .. 4.63] |

Taking away only the best is a one-sided cut and pulls any number down; the last column is the even one.
- A2 for both sides together survives. On longs it is «not visible (sees 3.6 or more)».
- Do not read «works on shorts only»: the difference between the sides is -5.6 bps [-11.5 .. 0.1], across zero.
- A3 is the steadier of the two: months +3.4 / +1.7 / +5.5 and phases +2.1 .. +4.1, against A2 +6.3 / +3.6 / +1.1 and +2.4 .. +7.3. Level on both sides.

**The scan is repeated for two exits, not three.** § 2 of the protocol expected +1 019 / +644 / +917 $ for flow / three weaker bars / 12/104/42. The engine gave +980 / +664 / **+423**. By § 4 the third is «the engine takes away 494 $», with same lots +423 and lost and added fills 0. The page is silent. A cause is visible in the code: the scan's second exit must first turn to the position's side after the entry (`exit-scan/ex.py`, `armed`), the engine's fires on a weaker bar of any colour (`macd.rs`, «any colour»). Extra hold 1.9 s in the engine against 3.5 s in the scan. How much of the 494 $ this explains: not counted. So «A4 not visible» is about another exit than the scan's.

## 4. Is B2 a way round the ban (В-363)

Not as a whole. A part of it is.

| B2 against B1 | lots | $ in B1 | $ in B2 | difference |
|---|---|---|---|---|
| in minus at the break, not handed | 1 562 | -8 730 | -8 727 | +3 |
| handed, never closed a bar in minus | 1 951 | +10 284 | +12 202 | **+1 918** |
| handed, closed a bar in minus | 463 | +688 | -254 | **-942** |

- The gain comes from positions that stay in plus. Those that fall into minus cost 942 $; waiting there instead of leaving at once gives back 207 $ [51 .. 385] of it.
- The 207 $ are short (177 [51 .. 321]). On longs +30 [-49 .. 126], and in part A -7: leaving at the first bar in minus costs longs nothing visible.
- «Below one half» is our bar, his word is «запрещено», and point 2 of В-363 says only the plus side counts. So **the headline is +773 $ (B2z), with +980 beside it**, not the bold +980.
- The strict form is weaker under the cuts: B2z without the best 3 coins +279 [-164 .. 706], without the best 10 events +364 [-143 .. 823].
- «The avalanches are untouched» is true **by construction**: a position in minus at the break has the same exit in both cells. It is no merit of the exit. These lots are the big loss, -8 730 $ a phase, and nothing in this run works on them.
- Not on the page: 398 of 2 414 handed lots (16 %) end in minus, -972 $; in B1 the same lots made +204 and 233 of them were wins. Share of wins 60.3 → 56.4 %, minuses 1 579 → 1 732 lots, their sum -9 779 → -10 332 $. The gain is fewer, larger wins (+1 533 $) paid by more minuses (-553 $).

## 5. December

Extra gain of a fixed hold on positions in plus, bps over P:

| | 0.5 s | 1 s | 2 s | 4 s | 6 s | 8 s |
|---|---|---|---|---|---|---|
| Oct | +1.5 | +1.4 | -0.7 | +3.3 | +9.9 | +13.4 |
| Nov | +3.7 | +6.1 | +9.7 | +15.8 | +14.5 | +14.6 |
| Dec | +2.0 | +0.8 | -1.0 | -3.6 | -6.5 | -3.3 |
| Dec short | +1.0 | -2.0 | -6.6 | -11.6 | -12.3 | -9.8 |

- **What works:** in October and November the bounce went on after the 6/52/21 break, and any longer hold was paid. In December it did not, on shorts it turned back. The flow signal has a median hold of 3.5 s, so it pays for that; its own part stays near zero (+1.1).
- Three weaker bars leave after 1.0 s and stay in plus in all three months (+163 / +356 / +145) and four phases.
- **Overstated:** one number, +980, for three months of which the last is below zero; its best month holds 61 % and the best 3 coins 57 %. Without these 3 coins +424 [-49 .. 872]; without the best 10 events +570 [100 .. 1 018]; without the best and the worst 10, +835 [410 .. 1 248].
- **Understated:** the book becomes more even. B1 makes 63 % of its money in December, B2 42 % (884 / 1 000 / 1 341). 23 of 27 three-day blocks and 54 of 79 days are above zero for the gain. By В-313 this evenness is his measure.
- December is 18 days and the loss sits in one six-day stretch (-170 $). That is a thin basis for «it stopped working», as is +980 for «it works».

## 6. Deposit table

**The sentence under the table is an identity up to 23 $, not a finding.** Longs and shorts almost never meet in the slot: trades taken 840 + 864 = 1 704 against 1 703 with both sides. So «both» = «long» + «short»:

| phase | B1 long + short | B1 both | B2L long + short | B2L both |
|---|---|---|---|---|
| 0 | 551 + 0 = 551 | 548 | 682 + 129 = 811 | 804 |
| 250 | 602 - 177 = 425 | 424 | 751 - 125 = 626 | 623 |
| 500 | 563 - 188 = 375 | 372 | 656 - 113 = 543 | 536 |
| 750 | 370 - 88 = 282 | 279 | 403 + 45 = 448 | 425 |

- «Long alone ends at or above both in all four phases» only says «short alone was not above zero in four phases». One fact told twice, and § 4 says that the phases are not four samples.
- Long account minus the account with both: B1 +116 $ [-350 .. 612], B2L +26 [-458 .. 524]. Not told apart in dollars.
- **His idea is two strategies, both running.** Two accounts of 500 $ give the same dollars on 1 000 $, half the percent, and the same drawdown in dollars when added. Separation alone frees no slot. What the page shows is something else: dropping the shorts.
- **Dropping the shorts is a choice made on these days** (the side totals were seen before the amendment was written). The cost of the choice is in December: both sides +77 % of 500 $, long alone +30 % (B2L, mean of phases).
- **What is true and in favour of his idea:** the long account is the even one. B2L by month +49 / +45 / +30 % of 500 $, no month below zero in any of the four phases (0 of 12), against 1 of 12 for both and 7 of 12 for short; drawdown 20 - 22 % against 45 - 69. Long alone +623 $ [337 .. 921], short alone -16 [-511 .. 459], long minus short +639 [105 .. 1 215].
- **«Short alone loses» belongs to the one-slot rule.** The slot takes the shallow rung in 71 - 73 % of trades. In the whole book B1 the shorts lose on the first two rungs (-241 $) and earn on the deeper ones (+774 $).
- **The caveat «cancelling in time is not modelled» has a size.** After 48 - 52 % of the taken fills another rung of the same coin fills within 10 ms. With several rungs resting, half of the trades would be 1 000 $ or more on a 500 $ deposit. The table is for an account that can hold one rung.
- The «reverse order of the names» control is blind: no millisecond has fills of two coins, so it can only print the same number. It proves nothing.
- § 4 asks for lines the page leaves out: percent by month, bps a trade taken beside all lots (B1 3.9 - 6.9 against 10.1 - 12.5), number taken of offered, the day band, the end without the best 10 trades and 3 days. Reinvesting without its band is the misleading half: B2L phase 0 ends at 1 921 $ with a band of 518 .. 8 697, and at 1 136 $ without the best 10 trades.
- The exit alone in the slot: B2L - B1 +192 $ [11 .. 363] for both, +101 [-2 .. 197] for long.
- MPP / MPU on the page are of B2, the deposit is of B2L. B2L: 1.33 / -0.95, worst 5 % -5.39, worst 1 % -9.71. Slightly deeper than B1.

## 7. What may go to the owner

As is, one sentence (measured, seen days, every rung 500 $, not the 500 $ deposit):

> «На виденных днях новый выход без ожидания в минусе добавляет +773 $ к +2 245 $: октябрь +293, ноябрь +550, декабрь −70.»

Second, if he asks about the sides:

> «Лонги отдельно ровнее: ни одного минусового месяца, просадка 20–22 % против 45–69 %; денег столько же, декабрь у шортов был лучше.»

Not to him yet: «сигнал знает больше таймера» without the 8 s line; any reinvested end without its band; «лонги лучше в четырёх фазах». The verifier's word on the code and § 5 (exits through the real book) are both open. The gain of B2 is 8 bps a handed lot, B2z about 6: that much extra slippage at the later exit would take it all.

## FIX list

1. `state-exit-reading.md:6` → «14 lots in all four phases (3.5 a phase), all of them lots that joined a handed position; +3.4 $ a phase; the 17 handed siblings of the joined lots -19 $ a phase; § 4 (a) is exactly 0 on the rest. Not a bug.» And `state_exit_read.py:86`: joined lots in their own line, counts a phase.
2. `state-exit-reading.md:12,15` → headline B2z +773 [208 .. 1 371], B2 +980 beside it with «207 $ of it is waiting in minus, 177 of them short».
3. `state-exit-reading.md:14,21` → add «12/104/42: +423 against +917 in the scan, the engine takes away 494 $; the second exit is not the scan's (any colour)».
4. `state-exit-reading.md:22` → add the split 5.12 hold + 4.17 signal; A10, the fixed 8 s: +2 769 $ against +2 679, -90 [-475 .. 259], with 32 % against 19 % in minus and 121 against 8 stops; the label for long becomes «not visible (sees 3.6 or more)»; the side difference [-11.5 .. 0.1].
5. `state-exit-reading.md:24` → «the avalanches are the same by construction»; add wins 60.3 → 56.4 %, 398 handed lots ended in minus (-972 $, in B1 +204), and the MPP / MPU row of B2L.
6. `state-exit-reading.md:18` → add the gain without the best 3 coins +424 [-49 .. 872], without the best 10 events +570 [100 .. 1 018], and one sentence on December (a longer hold was not paid in that month).
7. `state-exit-reading.md:37` → replace the first sentence: «the account with both sides equals the sum of the two; long alone minus both +116 $ [-350 .. 612] in B1, +26 [-458 .. 524] in B2L; long alone is the evener one: no month below zero, drawdown 20 - 25 %».
8. `state-exit-reading.md:37` → «two ledgers» = both run, 1 000 $ in all; long alone is a label «chosen on these days», with December beside it (+30 % against +77 %).
9. `state-exit-reading.md:27-35` → the lines § 4 asks for: % by month, taken of offered, bps taken beside all, day band, without the best 10 trades and 3 days; the size of the cancelling caveat (48 - 52 % of fills within 10 ms); the reverse-order control named blind.
10. `state-exit-reading.md` → a «Drop basis» section (the protocol's table is enough) and the quote of stored cell 4005 that § 3 promises, with «its gain includes waiting in minus».

None of the ten needs an engine run.

## Development

What works: leading on only positions in plus, and leaving when the push ends. The money is in October and November, where the bounce continued.
- **B3 as an equal, not «the second of three».** Less money (-315 $ [-756 .. 147] against B2, across zero), but every month and phase above zero, 298 against 463 handed lots with a bar in minus, level on both sides. Its strict live form (B3z) was not run.
- **Leave at the first bar in minus** as the default form of any of them: on longs it costs nothing visible, on shorts 177 $, and it needs no question about the ban.
- **When does the bounce continue?** The sign of the longer hold changed in December. A feature known at the break (range before it, speed of trades, market side) that separates October - November from December is worth more than another signal. Found after the look: own protocol, days not yet seen.
- **The 12/104/42 exit as the scan had it** (first turns to the position's side, then the weaker bar): never run in the engine, 494 $ apart.
- **Shorts from the third rung on, in their own ledger:** first two rungs -241 $, deeper +774 $ in B1. Serves «отделить от шортов» better than dropping them. Found after the look.
- **The side that loses:** 1 562 lots a phase in minus at the break, -8 730 $. No exit after the break touches them. The next question is about the entry or the minutes before the break, with MPU as the ruler.
- **The hold did not reach its end:** fixed holds still rise at 8 s in October. What happens after 8 s is not measured; a control only.
- **One slot:** one resting rung a coin against a ladder of smaller rungs that fits 500 $; that is his question of size, not of the exit.
- Outsider kept: A4 as run, +423 $ on the live book.

## Two axes

- «The exit repeats the scan»: true+ on seen days for flow and three weaker bars, false+ if said of all three.
- «The signal knows more than a clock»: true+ against its own holds, between true+ and false+ against the plain 8 s clock (level in dollars, better in minus).
- «Long alone is better»: false+ in dollars, true+ in evenness.

False positive: B2 - B1 = +980 $; the best month (Nov) holds 61 %, the last month -7 %, the top-10 events 42 %, the best 3 coins 57 %; all of it is one quarter, picked as the largest of three after 178 printed exits.
False negative: B3 loses 315 $ (32 % of the gain) but is above zero in 3 of 3 months against 2 of 3, 12 % against 19 % of handed lots in minus (part A), share of wins 58.1 against 56.4; B2z loses 207 $ (21 %) and never waits in minus; long alone in one slot has 0 of 12 phase-months below zero against 1 of 12.
Drop basis: 6 conditions, 0 checked as detectors, 3 only label. Rejecting: LYNUSDT (his), re-entry on a new impulse (his word, our definition), the fill cap (a fact of the tape). Dropping the shorts would be a seventh, ours, chosen on these days: label only.
Scope vs owner words: «запрещено пользоваться пересидкой» is met by B2z, by B2 in 79 % of its gain; «мпп и мпу» are there, for B2 and not for B2L; «пустить двумя стратегиями» is read as «long alone», fix 8; «а сколько это к депозиту» has no percent by month on the page, fix 9; «с реинвестом» is there without its band.
Speed first: no engine run; stored fills only, one table shared by the scripts, the later ones run side by side; wall time not recorded.
Gate evidence: GitHub CI on `t3/tk1125-state-exit`, GC and Quality both success on the latest push (22.12, 02:27 UTC). The code itself is the verifier's.
