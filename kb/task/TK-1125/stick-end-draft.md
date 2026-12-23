# TK-1125 / H-532: where the stick ends - what is known, inside the stick, about its last extreme (a look)

Owner, 23.12.2026: «как взять палку ближе к ее концу, иссяканию ее инерции». Before that: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**Why now.** 42 pauses by the clock lost to the live rule (H-528), a life of the order changes the drawdown and not the money (H-530, not verified). A clock does not know the stick. The live rule calls the end by one mark only: a bounce of 2 %. Lots stopped within 1 s of the fill: 110 lots, -92.8 R: the stick went on.

**Row.** Vessels «small-minuses» and «wins». **Thesis.** See: the push dies (slower, dearer per 1 % of the way, no new money) while the price still stands near the extreme. Do: put the limit there and only then; or stand ahead at the place where sticks of this coin end. Why: the reversal is paid by those who were swept at the end; an entry in the middle is paid by nobody.

**Known, not asked again.** The next extreme after ours (`wx`, PS-1495); a limit short of the extreme: 0.1 % +61 $ [-45; 165], 1 % -707 $ (H-508); half of the way to the extreme as a scale: dropped (H-510); entering with the new high at the market: -0.55 R (PS-1494); prints dying as one of eleven features: no word (H-495). New here: the object is the stick itself and not our fills, and the question is asked of the sticks where an entry can be had: the price has passed the extreme - does it run a stop further or come back.

## Object and answer
- One stick = one blow, coin and side; LYNUSDT out. Main row: the 3 620 blows of 5 % in 1 s (the engine's own rule, the event table of `new-highs`); beside: the 20 417 blows of 2.5 % in 1 s (`who-blow/wide-list.tsv`), levels from 2.5 % on. Start = the reference print of the blow. Marks may read prints up to T only.
- **Moments T.** `ext`: the first new extreme at a way of 5, 6, 8, 10, 15 and 20 %, one moment a stick at each level, no cap. `bounce`: the first return of 1 % and of 2 % from the running extreme.
- **Answer**, counted from T + 4 ms, T = the end of its millisecond. (0) `pass`: does the price print beyond the extreme of T before it is back by half of the way (measured to the running extreme) or 60 s are over; no pass = no fill, no money, counted apart. (1) **Main, among the passed: `stop first`** = the price goes a quarter of the way beyond the extreme before it comes back a quarter of the way inside it; neither in 60 s = its own group, counted. (2) Label, among the passed: `left`, as a share of the way. How much of `left` was over before T + 4 ms is said.

## Step 0: the ceiling (first, alone; push and send me the line)
- `left` at the live rule's moment (bounce 2 %): median, 75 %, 90 %, share of `last`, rises / falls.
- The way back from the true end within 10 s, 60 s, 10 min, in % and in units of a stop of a quarter of the way: what an entry exactly at the end is worth beside an entry at the live rule's extreme.
- Our own lots of cell 1504 (fine step): the way from the fill to the farthest price before the exit (МПУ), in shares of the way; R of the lots by whether the extreme was the last one.
Beside every share stands what a walk without inertia gives: at a new extreme `left` under a tenth of the way in 17 %, over a quarter in 64 %, median 0.41 of the way; no pass after a return b out of a way w in 2b/w. No stop rule here: the ceiling is known from the stored lots, 180 R for a perfect call of the stops, 91 R for an entry at the farthest price of the lots that lived.
- **The inertia itself, first table:** `left` over the way at each level (2.5 to 20 %) beside the walk's 0.41, all sticks, rises / falls: longer than the walk at short ways and shorter at long ones = a stick has an inertia that dies, and the level where it turns is an end without any mark. A row, no word.

## Step 1: eight marks, blind to money
Each in its own unit, larger = nearer to the end by the thesis (the sign is fixed here):
1. `pause`: ms since the last extreme over the stick's own median gap between extremes (a clock in the stick's own pace);
2. `slow`: speed of the whole stick (% per ms) over the speed of its last third;
3. `dear`: $ of the stick's side per 1 % of the way in the last third over the same in the whole stick (somebody takes it all);
4. `dry`: 1 - the $ rate of the stick's side in the last D ms over the stick's rate (D = a tenth of its length, 10 ms at least);
5. `answer`: $ of the other side since the last extreme over $ of the stick's side in the same time;
6. `climax`: the largest print (prints of one ms and side together) lies in the last tenth of the way: its $ over the stick's $;
7. `own size`: the way over the coin's median blow of the days before (5 blows at least, else no value);
8. `bound`: 1 - the distance from the extreme to the exchange's bound over the bound's width (table of H-503; no value where it has none).
Baselines beside every mark: the way in %, ms since the start, and at `bounce` the return at T over the way. All comparisons are made inside a level of the way, then averaged by the number of sticks.

**Test.** Four tests, Holm, rises and falls together, the sides printed apart: `dear` and `dry` at `ext`; `dear` and `answer` at `bounce` 1 %. The rest are labels: `pause`, `slow`, `climax`, `own size`, `bound`. `dry`, `slow` and `pause` have no value for a stick under 10 ms; `own size` takes only sticks that ended before T; `bound` has no value where the bound of that day is not known. Rank correlation with `stop first`, bands by 3-day blocks, the wider one with coin-days (4 000 draws, seed 1); 1 Oct - 8 Nov choose, 9 Nov - 18 Dec confirm with the same sign and the band off zero, printed also without the block of 3 December. Seen at 80 %: about 0.08 in the first half on every contract, 0.14 on the fine step (model, before clustering and before the sticks that do not pass are taken out). **Carried to step 2 only if the worst fifth has 1.4 times the share of `stop first` of all the passed;** a mark that is seen but does not reach it is a row, and the study ends there.
**Said beside:** share of `stop first` in each fifth of each mark against all the passed, share of `pass`, by month, coins with the most sticks left out once, coverage of each mark.

## Step 2: only marks that passed step 1 (at most two, else the best one as a row)
Paper entry, no engine: limit at the extreme of T, 4 ms flight, post-only, refused and sent again as in the live rule. The order's life and the exit are the live ones (6/52/21; stop a quarter of the way, 12/104/42 on closed bars of 0.25 s, 4 ms), one lot a side at a time, the last print of our own side in the ms of the exit. Gate: the reader gives the stored exits of cell 1504 back, lot for lot. Beside the same entry at the live bounce of 2 %: sum of R, drawdown, R a lot, МПП / МПУ. It goes to the engine if over all days the sum of R at an equal drawdown is higher with the band of the paired difference off zero, and both halves have the same sign. Beside, no word: a target of 1 stop, in the book not before 8 ms after the fill (4 to learn of it, 4 to send).

**Reading.** Seen days: every word is «on these days». Refuted for this use if no mark reaches 1.4 times in the worst fifth; a mark that keeps sign and band under that is «seen, too weak to act».
Drop basis: LYNUSDT and the fine step, the owner's words.
Critic: `docs/research/reviews/tk1125-critic-2026-12-23-stick-end.md` (FIX, 8 texts, all in).
