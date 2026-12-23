### The coin's passport: when to call the scenario off (TK-1125, H-517; DRAFT, not reviewed, not registered)

**Row.** Vessels «stops» and «small-minuses». Owner, 23.12.2026: «я думаю что есть смысл порассуждать над отменой сценария» · «если кто то сильно разгружается или сильно загружается, как на power, то лучше не лезть? я бы хотел происследовать феномен power. Очевидно у монеты собственный характер. Есть у нас что то, что могло бы помогать тречить индивидуальность монеты/маркетмейкера?»
**Thesis.** See: somebody took a large position in the coin days ago and still holds it. Do: do not stand against a blow that goes his way. Why: such a blow is his push, not a hole in a thin book, so it does not come back.

**What is known.**
- The open interest inside the 5 minutes of the blow does not tell the lots apart: +0.05 R [-0.14 .. 0.27] (L-1096).
- A coin's own thresholds could not be judged, too few coins (L-1025). Coin character on breakouts (H-258, H-409): not a source here (В-371).
- POWERUSDT, daily files: 6 December, open interest 55 -> 100 M coins with the price 0.065 -> 0.169; from 7 to 18 December it stays between 100 and 153 M. Our lots there (cell 1504, grid 0, every contract, 500 $ sizes): 50 shorts -5.3 R, 10 longs +9.2 R.
- **Looks of 23.12 by the coordinator, awk over stored tables, seen days, no word** (cell 1504, grid 0, 1 311 lots, every contract):
  change of the open interest before the entry, fifths: 1 h 0.12 .. 0.35 R, 4 h 0.08 .. 0.32 R, 24 h (703 lots) 0.14 .. 0.37 R, no order in any. In the lowest fifth of 24 h (-5.9 % and lower) 77 shorts -0.11 R, 64 longs +0.83 R: one pair of 15 looked at.
  A coin whose earlier lots (3 and more) are in plus: +0.37 R on 592 lots; in minus: +0.14 R on 261.

**Marks, all known before the order is sent.**
1. `load`: open interest at the last 5-minute snapshot over its lowest value of the 14 days before; its side = the sign of the price change since that lowest value. A blow is `with` the load or `against` it. 24 h is too short: POWER's position was taken in one day and then held for twelve.
2. `memory`: the mean R of the coin's own earlier lots that have closed by then, 3 and more.
Not used: any mark of the 5 minutes of the blow; a list of coins by result (nobody is banned by name).

**Object.** Cell 1504 of the stored run, every contract, LYNUSDT out, four grids / 4, 1 October - 18 December 2026 (seen). The fine step apart, long and short apart. No engine run; the daily `metrics` files for the 14 days before are to be fetched.
**Tests (two, Holm).** (1) R of `with` less R of `against` among lots of a load in the upper third. (2) The slope of R on `memory`.
**Band.** By coin, not by lot: the mark is a trait of the coin, so the sample is the number of coins. Blind first: the number of coins with the mark and 2.8 SE; if it is over 0.40 R, the page says «cannot be seen here» and R is not read.
**Placebo.** The passports dealt at random among the coins of the same days, 1 000 draws. **Without** the coin that adds most, and without POWERUSDT, which gave the idea.
**What a yes gives.** A candidate for calling the scenario off, tested on days not opened; no $ from these days.
**Drop basis.** LYNUSDT: the owner's word. Lots without 14 days of files: counted beside.
