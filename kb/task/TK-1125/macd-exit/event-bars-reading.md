# TK-1125: the MACD exit on event bars — reading of PS-1479 (MVP, 1 – 18 December 2026)

Written 22.12.2026. Tables `../event-bars.md` § 7 (branch `t3/tk1125-event-bars` @ efdd8e300), critic `docs/research/reviews/tk1125-critic-2026-12-22-event-bars-reading.md` (its four sentences are in). $ a grid = four grids / 4, model price, seen days, bands over 19 days.

Owner: «а ты пробовал ивент дривен приколы?» · «что то около лопеса де прадо» · «сначала мвп собирай на неделю или 2 или 3 или месяц. не на год и не на 2 месяца».

## Answer: «хуже»
1. **MAIN, dollars k = 12 on the ladder: 1 612 → 782 $, −830 [−1 292..−404] on 846 pairs.** The band is on the $ of a grid; the page registered $ a trade: −0.98. X3 with the same row −49 [−193..75]: not visible. All 26 counted rows stand below the 250 ms bar; none of the event clocks (trades, dollars, signed flow, price) at three speeds reaches it with 12/104/42.
2. **About 330 of the 830 $ can be the price of a speed nobody tuned** (the time controls 125 and 500 ms lose 291 and 368: 12/104/42 was picked on the 250 ms clock on days that hold these 18), **about 500 is not:** against the mean of the two controls −496 [−884..−114].
3. **The cause: it leaves too early in the rush.** 366 lots leave at 1.0 s instead of 10.4 s after the fill; they are −776 of the −830 $. The event clock runs fastest right after the fill, exactly when the lot needs time: in the densest quarter 18 bars a second against 4, so 12 bars are 0.7 s and the first small swing is taken for the end. Dense quarter −601, calm quarter +76 [−87..250].
4. **Nothing in it carries a rule.** The mean time in a loss does not move (3.80 → 3.74 s), the worst loss grows from −47.5 to −76.6 $, stops from 3 to 8 %. On X3 four rows raise win / loss to 1.95 – 2.44 and bring 10 – 42 % less money, no difference visible.

## What follows
No next step for this exit (the bar by $ or 250 ms, whichever comes first, was tied to a loss in the calm lots; there is none). Never tried: another ratio than 12 : 104 : 42 on event bars. **Worth keeping for any other exit: where the signal came in the first 1 – 2 s after a ladder fill, in 7 of 10 lots the later exit did better, by about 3 $ a lot** (75 % of 183 lots within 1 s, 71 % of 258 within 2 s; found after the look). Meta-label on all blows waits for a direction (В-370).
