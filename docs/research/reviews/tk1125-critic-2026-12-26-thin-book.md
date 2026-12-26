# TK-1125 critic: a thin book against the coin's own usual one (H-594)

Read: `kb/task/TK-1125/thin-book.md` @ fe3b8cdfd, its tables, `looks/src/tipquotes/thin.rs`, `flight.rs`, `live.rs`; `behind.md` and the record of H-591. CI of the head: GC and Quality green. Days 1 October - 18 December 2026; no new day opened.

**Label: unclear as a key to «the stick still flies»; the bar is met by its letter (1.23 against 1.2); a candidate for the lot's size on the fine step. FIX, 8 texts.**

Scope vs owner words: «либо не входили с лимитками там, где палка ещё летит» asks about the moment of the send; the mark tells whether the extreme holds once the price is back at it, and nothing about the send. «проверь еще с ебаным шагом цены монеты» - checked on A, but the page does not say that live's lots on the coarse step show nothing.
Speed first: the marks file, the lots file and the stored outcomes of 2 - 10 November only; passes of seconds to about a minute; no engine run, no pass over the tape.
Drop basis: 7 conditions, 0 checked as detectors, 5 only label (3 and more earlier moments, book under 2 s old, the borders, the fine step, the quarter barriers within 60 s), 2 reject (LYNUSDT, the owner's; A over filled and not refused limits, ours: 7 178 of 11 799 marked moments leave A, counted in B).
False positive: 1.23 is not one month's (1.21 / 1.24 / 1.24). The money is: of the 33 $ a grid a skip saves, December makes 33.8 (102 %), October -10.9; the ten worst of 281 grid-lots make 36.5 (110 %).
False negative: half size on the thin side gives less $ than the skip (+874 against +890 on one deposit) but keeps the best thin coin-day (+29 $), fall 40 against 37; history of 5 and more 1.27 [1.18 .. 1.37] on fewer moments.

## What I counted

Bands by coin-days. «Lots» = live's filled lots, cell 1504, a grid = four / 4. My rebuild gives the page's fine-step row exactly: 70.2 lots at -0.094 R against 194.2 at +0.581. Per-moment outcomes of the read days are not stored anywhere; the only stored ones are 2 - 10 November (`tip-quotes-nine/nine-rows.tsv`, 806 marked fills).

| question | count |
|---|---|
| same 806 fills, low third over rest on A | plain $ **1.25** [1.09 .. 1.43]; ratio **1.12** [0.99 .. 1.29]; usual 1.13; ratio less plain -0.13 [-0.28 .. +0.02] |
| both in one fit (log odds a standard deviation) | span -0.35 [-0.53 .. -0.21], usual **+0.00** [-0.14 .. +0.15] |
| the same fit on fine-step lots, all read days, «lost» | span -0.36 [-0.67 .. -0.09], usual **+0.29** [+0.07 .. +0.52] |
| fine lots over the $ border of H-540 | under 1.0 -0.07 R (52 lots) against +0.59 (188): -0.66 [-1.18 .. -0.27] |
| fine lots inside one coin-day (21 with both sides) | -0.64 R [-1.02 .. -0.17] |
| **coarse lots, under 1.0** | +0.206 R (154.5) against +0.208 (290.5): **0.00 [-0.35 .. +0.36]** |
| stopped within 1 s of the **fill**, fine | **41 against 19 of 100, 2.2 [1.4 .. 3.6]**; without the 23.10 evening 2.2; coarse 1.29 [0.93 .. 1.70] |
| low share by the time since the coin's last moment | under 1 min 50 of 100; 1 - 10 min 34; over 10 min 23 |

## 1. Is it new

- **Not shown to beat the plain dollars.** The page's 1.14 (plain $) and 1.23 (ratio) are read on different fills: 6 302, with 1 681 that have no mark, against 4 621. On the one set where I could put them on the same fills the plain $ is no worse and the usual adds nothing.
- 1.14, 1.14 and 1.23 do not fit one additive picture: from the two parts the ratio would be about 1.05 (model). With the ratio at 1.23 and the usual at 1.14, the plain $ on the same fills would be about 1.27 (model). One reading on the same fills settles it.
- **On live's fine lots it is more than H-540**: it parts the lots H-540 calls thick, and the usual has a weight of its own. The two readings disagree, hence «unclear».
- «Days it was not found on» holds for the ratio only. Its numerator (rank correlation 0.59 with the mark, 0.71 on the fine lots) was read in R on these same days by H-540. A verdict needs unopened days.
- H-571 is another object (a mark row in the stick's way), not a relative by content.

## 2. The bar

- May be said: the frozen point bar is met on 69 days, and the ratio is above 1.0 in every month, side and step.
- May not be said: «at least 1.2 is shown». From the band, the chance that the true ratio is 1.2 or more is about 0.76 (model). The seen days give 1.10 - 1.11 on the same low third.
- **48.5 is under half:** on the thin side 51.5 of 100 still come back or run out of 60 s. The thin side is a coin toss, the rest is a good bet (39.4). «The stick flies on» is the wrong sentence for it.
- A counts «neither barrier in 60 s» as «not in flight», and that share is not printed. If it differs by side, a part of 1.23 is activity. Not counted: needs the tape.

## 3. Flight or drift

- B is one second from the **send**, over all moments, filled or not. There the thin side is not more in flight (0.93), and at live's moments less (0.72): the stick is more often over when we send.
- The second after the **fill** is another thing, and the page's own lots table has it: stopped within 1 s 43 against 21 of 100. So line 122, «It tells the 60 s, not the next second», is wrong for live's fine step. It is no slow drift there: once the price is back at the extreme it goes through at once.
- So the mark tells whether the extreme **holds**, not whether the stick flies at the send. The owner's task needs both; this mark answers the second hit only. `flight::Outcome.fast` (in flight within 1 s of the fill) already exists in the code and was not read.

## 4. Is it activity

- Activity by itself does not part A: 42.0 / 42.0 / 42.7 of 100 for 3 - 4, 5 - 9, 10 and more earlier moments (from the page's table).
- A short median is not the reason either: with 10 and more earlier moments, the usual taken from 3 random ones gives 1.19 against 1.21 (2 - 10 November).
- The 3 - 4 row (1.01, 566 fills) lies about 2.2 standard errors under the 10+ row (1.30), one of some 40 rows; on 2 - 10 November it is 1.55 [0.82 .. 3.88] on 62 fills. Not told: chance, or the mark works only on a coin's busy day.
- What is behind «thin»: half of the moments under a minute after the coin's last one are thin, 23 of 100 after ten minutes. The book has not come back since the last stick. The mark still parts inside both groups (fine lots -0.60 R under a minute, -0.90 later), so it is not the gap alone.

## 5. Money

- Skipping the thin fine lots: +33 $ a grid [-80 .. +143]; half size +16 $ [-40 .. +71] (no deposit limit). **Beyond one evening the $ gain is not told.** The page says the smaller fall is that evening for the low third; under 1.0 a little is left (37 against 40 $).
- The object is small: 70 lots a grid are 71 different sends on 17 coins, 38 coin-days. The thin lots' own result is -0.09 R [-0.49 .. +0.18], not a proven loss.
- **What does stand is the difference**, -0.67 R [-1.13 .. -0.33]; without the five worst coin-days -0.45 [-0.85 .. -0.12].
- The rule to name now: **fine step, live's moments, mark under 1.0 → half size; no mark or coarse step → live's size.** Not a skip: 24 of the 70 thin lots win 251 $ a grid.
- Days: the R difference as seen needs about 50 days, at half its size (-0.33) about 200; A at 1.23 about 16 days, at 1.15 about 34 (80 % power, model). The $ gain itself will not be told by any stretch we have.

## 6. What works, why, what next (Development)

**What works:** at the second hit, a book thinner than the coin's usual goes with a stop within the first second about twice as often (fine step).

**Mechanism that can be refuted:** the coin's last stick ate the makers' orders and they have not been put back, so the next hit at the extreme meets less. 3 435 of the 4 621 fills use a book from before the stick (1.22, inside it 1.19), so «the maker has taken his part away» in this stick is not shown; H-591's `pulled` was flat too. Refuted if the thin share does not fall with the time since the last stick once the way is held, or if the second after the fill is the same on both sides on the third-of-way set.

| rank | link | ceiling | chance (guess) |
|---|---|---|---|
| 1 | **One pass of the existing reader, no new days:** in flight within 1 s of the fill; beyond / back / neither in 60 s; plain $, usual and ratio on the same fills. Decides whether this is a mark of its own or H-540 | decides links 2 - 4 | 0.6 that the first second holds |
| 2 | **Thin and the way under the coin's usual**, half size: 45 lots a grid at -0.40 R, stopped within 1 s 51 against 17 of 100. Found after the reading: a row for unopened days only | about 90 $ a grid if skipped, 45 at half size | 0.25 |
| 3 | **Half size under 1.0**, beside rule E of H-540 (half less E: +19 $ [-27 .. +67]), one row for new days | about 17 $ and 12 $ of fall | 0.5 |
| 4 | **The coordinator's deeper limit / three to five parts (H-595, running)** | the 47 thin lots that lose, -284 $ a grid | 0.15 |

**On the deeper limit.** At an even density the missing dollars put it 0.6 of the old stop beyond the extreme for a mark under 1.0, and 1.0 (at the old stop itself) for the low third (medians, model). There about half of the thin sticks never come (51.5 of 100 do not get a quarter further), and the 24 thin lots that win, +251 $ a grid, are missed by one deep limit or cut to a third by three equal parts (about -167 $, model). H-584 lost the same way (188 turning blows, 1 515 $) and H-588's equal parts gave -44 $. The missing dollars are a sound place for the **stop's** distance or a second part; as the only limit it leaves out the lots that turn. If parts, keep the largest at the extreme. «Where thick, the one limit stays» is right.

## FIX (texts of `kb/task/TK-1125/thin-book.md`)

1. :5 → the thesis sentence «the maker has taken his part away» marked «not shown: 3 435 of 4 621 fills use a book from before the stick».
2. :42 → add «48.5 is under half: a thin book makes the second hit a coin toss, not a flight; above 1.0 is told, at least 1.2 is not (about 0.76, model)».
3. :58 → «nothing about the second after the **send**; after the **fill** live's fine lots are stopped within 1 s 43 against 21 of 100».
4. :70 → the plain $ on the same 4 621 fills, or the note «other fills: 6 302, 1 681 without a mark».
5. :89 → add the coarse step alone: 0.00 R [-0.35 .. +0.36] on 445 lots a grid; «every contract» hides it.
6. :101 → add the band of the gain, +33 $ [-80 .. +143], and «71 different sends, 17 coins, 38 coin-days».
7. :113 → «the ratio was not read on them; its numerator was, in R, by H-540».
8. :122 → strike «not the next second»; write «not the second after the send».

## Best-founded statement for the owner

«Частично: тонкий против обычного стакан говорит, удержится ли конец палки, а не летит ли она. На мелком шаге в стоп за секунду после входа уходит 41 из 100 против 19. На крупном шаге разницы в деньгах нет: 0,00 R. Пропуск таких сделок даёт +33 $, от нуля не отличить.»

## Not checked

The numbers of the main table (the verifier's), the tape, the fall in the engine, a fresh Tokyo book on live's lots, days after 18 December. The history mixes both sides of the coin's sticks; same-side history gives nearly the same mark (rank correlation 0.94).
