# TK-1125 critic: what spec v8 still does not say, and the nine marks to call the scenario off, 23.12.2026

**Part 1 - FIX, 7 texts. The 12 % constant is not the only invented price, but all of them together move the sum by about 1 %. What v8 hides is larger: half of the R is filled in the first millisecond our order is in the book, and two coins hold a third of it.**
**Part 2 - FIX. Of the nine marks 1 PASS, 5 FIX, 3 DROP. As written, the page drops every mark of a coin's character before it is read. Read first: `load`, `behind`, and a new one, `return`.**
**For the owner: on our book POWERUSDT is in plus, 52 lots, +5.3 R (shorts 43, -2.7 R; longs 9, +8.0 R). Not trading it would have cost money.**

Scope vs owner words: «если кто то сильно разгружается или сильно загружается, как на power, то лучше не лезть?» is `load` only; his «индивидуальность монеты/маркетмейкера» is asked by `memory`, `heal`, `hand`, and none of them can be seen on these days as the page tests them. `crowd`, `stuck`, `behind`, `storm`, `age` are ours, not his.
Speed first: stored tables, one Rust reader over 1 625 lots in two parts, 54 s; no engine, no lock, no book pass.
Drop basis: 4 conditions, 0 checked as detectors, 2 only label (LYNUSDT is the owner's word; lots without a mark stay beside), 2 reject and are FIX items: «2.8 SE over 0.40» and «rank correlation over 0.7», both ours.
False positive: October is 62 % of the 200 R, December 11 %, the ten best lots 27 %, BTWUSDT and MAGMAUSDT 33 %.
False negative: n/a - no variants are compared here. The nearest one, a border of the price step at 0.012 % in place of 0.010 %, holds 60 more lots and +20 R.

Object: cell 1504, fine step, four grids / 4, 406 lots after the deposit, 200.1 R (`lev2/out/f1`), R = 5 $, our own side's price. «Every contract» = grid 0 before the deposit, 1 325 lots. Seen days 1 Oct - 18 Dec 2026.

# Part 1. The spec

## 1. Invented prices in the real money
| what is ours and not the market's | code | lots a grid | R |
|---|---|---|---|
| 12 % from a stale best for the part of the order past the 10 % band | `walk.rs:34` | 2 (POWERUSDT, FIGHTUSDT); every contract 7 | -6.84, with `--beyond-after` -5.12 |
| no usable book (6 - 12 s old): the model's price less a constant of the coin's volume band, 92 - 138 bps | `flight.rs:689` | 2.75 | -2.1 (model -0.2) |
| **no book at all, and the constant of that band is 0.0 bps: the model's own price** (CTUSDT, 1 October) | same | 1.75 | **+2.75** |
| the $ of a band spread evenly, the levels better than the last print taken as gone | `walk.rs`, `through_tape` | 260 | 23 (model 68) |

- The fix gives 1 009 $ = 202 %, drawdown 10 % as before; the worst trade is then IRYSUSDT, -3.47 %. It touches two lots of the book, not one: the constant also acts on a part of an order.
- **The sum does not hang on the stale book:** every walked exit at the first book after it gives 199.9 R against 200.1.
- Other constants: the size is cut by the $ of the next second (`fc=100`, 11 lots, +11.6 R at the cut size), stop bounds 0.3 and 5 %, fees 1.4 / 3.5 bps. All are in v8. The 500 $ of `LOT_USD` and the two price steps of `mt` do not reach the money.
- The refusal is decided by the last print of any side. Against the last print of the side we would hit it is wrong in 1 lot a grid (-1.1 R). Every fill is by a print of the right side.

## 2. The torn millisecond
**The POWERUSDT fill is real if our order was in the book, and it had 1 ms to spare.** The order was sent 5 ms before the fill at 0.175, on a bounce made by one sale of 248 $ at 0.16783. The buys at 0.17988 were 2 - 3 ms before the fill, that is before our arrival. At the arrival the last buy was 0.16924 and the last sale 0.16835, so nothing refused us. In the ms of the fill 52 buys went from 0.16926 to 0.18031 for 32 000 $, through our price.

The exit is the torn part: 4 ms later the buys of one ms run from 0.17341 to 0.18186. The model takes the first (+0.56 R), the money the last (-3.51 R).

| farthest two opposite prints inside the ms of the fill | lots a grid | R | a lot |
|---|---|---|---|
| only one side printed | 154 | +35.6 | +0.23 [-0.07..0.47] |
| under 1 % | 52.5 | +25.4 | +0.48 |
| 1 - 3 % | 84.8 | +71.2 | +0.84 |
| 3 - 5 % | 72 | +43.0 | +0.60 [0.12..1.08] |
| **5 % and more** | **43** | **+25.0** | **+0.58 [0.06..1.06]** |

A torn ms is no worse than the rest, so it is no reason to refuse. But 161 lots with +102 R are filled where the sides are 2 % and more apart, and there the order of prints inside one ms decides. **123 lots with 102.9 R, 51 % of the sum, are filled in the first ms after the ms of the arrival.** At 5 ms the cell still makes 174 %, so these lots do not vanish with 1 ms; they are the ones a rush takes away first.

## 3. Concentration (not in v8; only «without the ten best» 728 $ and the best coin stand in stored tables)
| left out | R | % of the deposit |
|---|---|---|
| nothing | 200.1 [107..314, by coins] | 200 |
| BTWUSDT (+39.7) | 160.4 | 160 |
| BTWUSDT and MAGMAUSDT (+25.5) | 134.9 [80..197] | 135 |
| the five best coins | 93.3 | 93 |
| the best day (23 October) / 3 / 5 / 10 best days of 70 | 184 / 154 / 129 / 77 | same |
| the ten best lots | 145.7 | 146 |

53 coins, 38 in plus. **December is 21.6 R, and 17.2 of it is BTWUSDT and POWERUSDT.** Leaving out the best is a harsh count by its nature: it is a measure of how few carry the sum, not a forecast.

## 4. Rules of ours a reader of v8 would not see
1. **The 1 second of the blow (row 2).** Counted on the re-check map and not named: 300 ms -40 R [-89..-2], 3 s -18 R [-58..19].
2. **The border of 0.01 % (row 1) is not a place where something changes.** R a lot by step: under 0.002 % +0.37, then +0.71, +0.50, +0.49, +0.45 (0.008 - 0.010), +0.34 (0.010 - 0.012), -0.17 (0.012 - 0.015), +0.20 (0.015 - 0.020). The step is read from the prints of the day before, not from the exchange. On 1 October there is no day before and the day's own step stands in: 7 lots, +11.4 R. Harmless: the step changes on 56 of 40 705 coin-days.
3. **A stop is not -1 R (row 10).** 184.5 stops a grid, mean -0.97. 70 lose more than 1.1 R (-115.4 R together). 38 lose less than half or are in plus (+7 R together), because the price came back in the 4 ms before our exit.

## Texts for the spec
1. Row 13, state → «keep, a floor. Not the market's in it: 2 lots priced 12 % from a stale best (POWERUSDT, FIGHTUSDT; from 23.12 at the first book after: 1 009 $, 202 %), 2.75 lots with a book over 2 s old at the model's price less 92 - 138 bps, 1.75 lots without a book at the model's price with nothing taken off (+2.75 R). All exits at the first book after: 199.9 R against 200.1.»
2. Row 8, add → «In 43 lots the two sides print 5 % and more apart inside the ms of the fill: +25 R, +0.58 a lot, no worse than the rest.»
3. Row 6, add → «123 lots with 103 of the 200 R are filled in the first ms our order is in the book.»
4. Row 10, add → «A stop costs 0.97 R at the mean: 70 a grid cost more than 1.1 R (-115 R together), 38 less than half, because the price came back in 4 ms.»
5. Row 2, add → «The 1 second is ours: 300 ms -40 R [-89..-2], 3 s -18 R [-58..19].»
6. Row 1, add → «The border is ours and nothing breaks at it: 0.008 - 0.010 % +0.45 R a lot, 0.010 - 0.012 % +0.34, 0.012 - 0.015 % -0.17. The step is read from the prints of the day before.»
7. Under the headline → «Who carries it: without BTWUSDT 160 %, without BTWUSDT and MAGMAUSDT 135 %, without the five best coins 93 %; without the best day 184 %, without the ten best days of 70 77 %. December without BTWUSDT and POWERUSDT is 4 %.»

Code, one line: `flight.rs:689` → a volume band with no walked lot of its own, or with a charge of 0, takes the charge of all lots (`any`, 107 bps).

# Part 2. The page

## 5. What breaks the test before the marks
1. **The gate «2.8 SE over 0.40 R is dropped» removes the owner's question.** A coin trait dealt at random among the coins has 2.8 SE of 0.41 on every contract and 0.71 on the fine step. All six traits go before they are read. By В-350 a bar of ours may only label.
2. **A worse third is not a reason to refuse.** The most money open at once is 437 $ of 500, so a lot not taken frees nothing. A refusal pays only where the marked lots lose. Depth, the strongest mark we have, gives +0.60 R between its thirds on the fine step, and its worst third still earns +0.23 R a lot. The page's «yes» could cost money.
3. **The main reading has to be on the fine step.** That is the book; 909 of the 1 325 lots are not in it.
4. **«174 lots closed within 5 s make -137 R» is mostly the stop itself:** 165 of them are stops. 25.5 are in plus (+32.8 R), and of the 71 closed within 50 ms 15 are in plus. It is not a sum a mark can win back.
5. **A constant character of a coin is not seen in R.** Share of the variance of R between coins: 1.5 % on every contract (2.8 % when R is dealt inside the day, p 0.62), under zero on the fine step (p 0.85). The check sees coins that differ by an SD of 0.6 R in 80 - 94 % of draws, 0.4 R in about 30 %: not refuted below that.
6. **But the character itself exists in how a coin's blows are made.** 20 417 blows of 2.5 % and more, first days of a coin against its later days, 224 coins: share of the way in one ms 0.48, number of prints 0.45, time to the bounce 0.31, equal sizes 0.16. So the promising question is not «which coin is bad» but «is the coin itself today».

## 6. The marks
| id | word | why, with the count |
|---|---|---|
| H-517 a `load` | **FIX, read first** | his own words, and never counted: the looks of 1 h / 4 h / 24 h are another thing. 0 of 1 325 lots have the 14 days on disk; 844 of about 5 750 coin-days are there. The side by the price since the low is a guess: every contract has a long and a short |
| H-517 b `memory` | **DROP as a test**, keep a label | repeated: plus +0.35 R (564), minus +0.09 (296). On the fine step +0.51 against +0.55: nothing. With a book of 100 000 $ and more +0.54 against +0.51. It is the price step and the depth again |
| H-518 `crowd` | **FIX** | the case is misread: POWERUSDT was 0.97, fell to 0.66 thirty minutes before, and stood at 0.84 - 0.90 at the send. The sign contradicts L-1096, where forced closing is, if anything, better (+0.05). Needs the same 14 days |
| H-519 `stuck` | **DROP** | rank correlation with the day volume -0.85, over the page's own 0.7: it is H-499 |
| H-520 `heal` | **FIX, blind part only** | 572 of 1 325 lots have no earlier blow with a stored book, 647 have three. First show that it repeats in a coin |
| H-521 `behind` | **FIX, read second** | the only mark about our own stop. The book before the send is mostly the book before the blow (about 12 ms old). In 314 of 1 325 lots (fine 74 of 416) the stop lies past the 10 % the book holds. As a ratio to the $ of the blow it repeats PS-1510, where the ratio gave nothing and the $ did |
| H-522 `storm` | **DROP as a test**, keep a label | feature 10 of PS-1499 with 60 s in place of 10. 53 % of the lots have zero, so there is no lower third |
| H-523 `hand` | **FIX** | the more prints a coin has, the more sizes were «seen». PS-1496 found equal sizes no more common than in a busy minute. 317 lots have no blow in the 3 days before |
| H-524 `age` | **PASS as a label** | no copy of depth or step (-0.14, 0.21). 2 lots are under 14 days old, 19 under 90, so «young» has no one in it. The sign comes from breakouts, which are not a source (В-371) |

**Holm over nine on seen days:** the first step asks for a difference of about 0.53 R on every contract and 0.92 R on the fine step (80 % of draws, model). Three tests ask for 0.47 and 0.82. Register three.
**Signs:** only `memory` has a count behind it, and it was found after the look. The others are guesses: two-sided tests.
**Time of the daily files:** 42 of them stamp 5 minutes early (L-1096). «The last snapshot» can look ahead; take one at least 10 minutes old.

## 7. The marks we missed
- **`return`: how the coin's own earlier blows ended, all of them, not our lots.** Share of the blow given back before the next extreme, over the coin's blows of 2.5 % and more of the 14 days before. The median lot has 73 of them, only 40 lots have none; `memory` has three closed lots in 860. This is the character he asks about, counted on the coin's behaviour and not on our luck.
- **`stranger`: is the coin itself today.** This blow's share in one ms and its number of prints against the coin's own median of 14 days. These two repeat in a coin, so a break in them is a change of hands. It asks for no new data: `who-blow/marks25.tsv` holds both. The share in one ms alone was read in PS-1496; the distance from the coin's own usual was not.

**Read first: `load`** (his words, a state and not a constant), **`behind`** (says something of our stop, one value a lot, so the band is narrower), **`return`** (the character of a coin on 28 times more events).

## Texts for the page
1. «Where the money goes», end → «165 of the 174 are stops, so this is the shape of the exit and not a sum to win back.»
2. The case, its last sentence → «Our lots there: fine step 43 shorts -2.7 R, 9 longs +8.0 R, together in plus. Every contract, grid 0: 50 shorts -7.5 R, 10 longs +9.3 R (our own side's price, before the 12 % is mended).»
3. «Known», the slow change → «the 24 h change is known for about 700 of the 1 311 lots.»
4. H-517 a → «`load`: open interest over its lowest value of the 14 days before, both from snapshots at least 10 minutes old. Side = the sign of the price change since that low. Read: `with` less `against` on lots with a load of 1.3 and more; beside: the same split by the price change alone, without the open interest. Needs about 4 900 daily files.» The 1.3 is mine: set it on the blind count, before any R.
5. H-518, the case → «POWERUSDT 11.12: 0.97, 0.66 thirty minutes before, 0.84 at the send.»
6. H-521 → «`behind`: $ standing between the extreme and our stop in the last book before the send, log10, beside the depth within 2 %. Lots whose stop lies past 10 % of the best are a group of their own (74 of 416). The age of the book is printed.»
7. New → «H-5xx `return`: median share of the blow given back within 10 s after the coin's earlier blows of 2.5 % and more, 14 days, blows ended before the send, 5 and more. The 10 s only measure, they are no rule of the trade.»
8. New → «H-5xx `stranger`: distance of this blow's share in one ms and of its log number of prints from the coin's median of the 14 days before, in units of the coin's own spread.»
9. Object → «Main: the fine step, with its 2.8 SE printed. Beside: every contract.»
10. Blind step → «Printed for every mark: lots, coins, share between coins, 2.8 SE, rank correlations; for a trait also the correlation of a coin's first days with its later ones. These are labels, nothing is dropped by them. A mark with a correlation over 0.7 to a known one is read beside that one.»
11. Test → «Three tests, Holm: `load`, `behind`, `return`, two-sided. The rest are labels. A candidate for calling off needs both: the difference off zero, and the marked lots losing, mean R under 0 with its upper edge under +0.10. A difference without a loss is a candidate for the size, not for a refusal.» The +0.10 is mine as well.
12. Signs → «guesses, not used by the test.»

## Development
- The strongest path is a change of a coin, not a coin: `load` and `stranger` say the same thing from two sources. If they agree on the same days (POWERUSDT from 6 December), that is the owner's phenomenon, and it can be counted blind before any R.
- `return` can be judged on the 37 414 stored blows, not on 1 325 lots: does the return of a coin's earlier blows order the return of its next? That has the power our lots lack.
- `memory` and `storm` are alive as labels on the coarse step: +0.21 against -0.05 R there. They could widen the book beyond 0.01 %, not narrow it.
- The spec: the step as a slope in place of the border, 0.012 % beside 0.010 % on new days as a row.

## Not checked
- `behind`, `heal`, `load` themselves: no value was computed, no R was read by them.
- My reader did not match five contracts with Chinese names in the age and metrics tables (48 lots); coverage is slightly better than written.
- The order of prints inside a ms is the exchange's trade number, taken as it stands.
- Looks spent here on seen R: concentration, torn ms, the step in 12 bands, variance between coins, `memory` in 8 cuts, thirds of the depth. No choice of the rule follows from them.

## Reproduce
Inputs: srv `/data/tk1125/lev2/out/f1/{lots,walk}.tsv`, `lev2/out-beyond/f1`, `lev2/x1/p0/blow-orders.tsv`, `blow-money/blows.tsv`, `blow-elsewhere/{blows.tsv,ctx/*/ticks.tsv}`, `who-blow/{marks25,wide-list}.tsv`, `recheck/ages.json`, the daily `metrics`. The reader of the ms of the fill was built in srv shared memory from `critic-recheck/spec8/src/head.rs` and removed after the count; the scripts were small and stayed on the PC. Bands: 27 blocks of 3 days, 2 000 draws; by coins 4 000.

# Part 3. Amendment 1 to PS-1529 (`call-off-amendment-1.md` @ 4ac2140f0, blind tables @ edec8d0a1), 23.12.2026, before any R of the marks

**FIX, 5 texts, then it can be read. The move to «inside each side» is right. Three things are not: the border, the missing half of his sentence, and the claim that no R was seen.**

Scope vs owner words: «сильно загружается» is test 1; «сильно разгружается» is in no mark of the page; «на power» stands at a load of 2.6 - 3.5, the border at 1.3.
Speed first: the stored blind table only, one script of a few seconds; no run, no R read, the column `memory` not opened.
Drop basis: 0 conditions, 0 checked as detectors, 0 only label: the amendment throws no lot out.
False positive: n/a - no result yet. False negative: n/a - no result yet.

**1. Does it answer him.** Yes, for a coin: «лучше не лезть» means neither side of a loaded coin, and the sum of both sides is that. But our thesis expects the two sides to go apart, and on POWERUSDT they do (shorts -2.7 R, longs +8.0 R). A sum near zero would then hide the effect and not deny it. What the load is mixed with on the fine step, counted blind:
- a coin that has run up: the price is above that of the low in 94 % of the loaded lots, in 76 % of the rest;
- few coins: the loaded lots weigh as 11 equal coins, the others as 8; 19 % of the loaded are POWERUSDT, at a border of 2.0 32 %;
- day volume: 0.32 inside the longs, 0.22 inside the shorts; the depth no (0.00, -0.05);
- October no: loaded are 67 / 58 / 75 % of the lots of October / November / December. At 2.0 it is December: 35 / 20 / 68 %.

**2. The border.** It is honest, but its reason is not the count: by group sizes 1.5 is better (effective 100 lots, 1.3 has 89, 2.0 has 98). The 1.3 was my number and it is a poor one: 67 % of the lots are «loaded», which is not «сильно». The rank inside each side is the better test (model): for an effect that grows evenly it has 1.2 times the signal over noise of the split at 1.3, for an effect only above 2.0 about 1.4 times. It also ends the choice of a border.

**3. Unloading is needed, as a test.** It is half of his sentence. And a coin that went 50 -> 150 -> 100 has a load of 2.0 today: the mark calls it loaded while it is being unloaded. The files are there, nothing new is fetched.

**4. The other two.** `behind` stays, but only beside the depth: with a rank correlation of 0.53 and +0.60 R between the thirds of the depth, about +0.3 R would come with no merit of its own (model). `return` becomes a label: if our R followed the tape's 0.074 fully, the thirds would differ by about 0.29 R, against a 2.8 SE of 0.58 by lots and 0.81 by coin-days (model). A test that cannot say yes only costs the others in Holm.

**A leak.** «No R of any mark was read» is not exact. `memory` is the mean R of a coin's earlier lots, and `passport-cross.tsv` prints it against the load: -0.50 on 327 fine lots, 24 coins. So it has been seen that loaded coins are those whose earlier lots paid less. The change inside each side has its own reason and stands; the sentence has to be mended.

## Texts for the amendment
1. «Test 1 becomes» and «The border stays 1.3», both → «Test 1 becomes: the slope of R on the rank of the load, ranked inside each side of the lot, the two sides weighted by their lots; printed as the middle of the upper third less the middle of the lower. 2.8 SE at a spread of 1.7 R: about 0.54 R by lots, 0.77 by coin-days (model). Marked lots, for the rule of calling off = the upper third inside each side. Beside, no word: the thirds; borders 1.3, 1.5 and 2.0 (POWERUSDT stands at 2.6 - 3.5); the old `with` less `against`. If the two sides have opposite signs, the sum gets no word and both sides are given.»
2. New → «What the load is mixed with: a price above that of the low (94 % of the lots at 1.3 and more, 76 % of the rest), few coins (as 11 and 8 equal ones), the day volume (0.32 longs, 0.22 shorts). The number read is the slope less the mean of its placebo, the load dealt among the coins of the same day and side. Beside: the same slope with the day volume held, and with the rise of the price since the low in place of the load.»
3. New → «Test 3 becomes `unload` (H-517): open interest over its highest value of the 14 days before, the same snapshots; read as test 1, a low value = unloaded. Blind first: its rank correlation with the load. Both marks are also read in one line, each beside the other.»
4. «`behind`» and «`return`» → «Test 2 is the slope of R on the rank of `behind` with the rank of the depth beside it; the plain thirds are a label. `return` becomes a label: 0.074 on the tape allows about 0.29 R between the thirds, the test sees 0.58. Holm stays over three: `load`, `behind`, `unload`.»
5. The first line → «No R of a lot was read beside a mark, with one exception: `memory`, made of earlier R, was printed against the others, and the load stands at -0.50 with it (24 coins). The sign of test 1 is therefore half seen; the test stays two-sided, and the page of the result says so.»

## Development
- If the load orders R on one side only, that side is the rule to ask on new days: not a coin left out, but shorts left out in a loaded coin.
- `return` has its power on the tape: 33 116 blows. Its next step is there (which coins, how long it lasts), not on our lots.

Not checked: the load itself was not recomputed; the rise of the price is in the stored table by its sign only; how `unload` lies to the load is not counted.
