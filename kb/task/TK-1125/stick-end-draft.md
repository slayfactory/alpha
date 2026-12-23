# TK-1125 / H-532: where the stick ends - what is known, inside the stick, about its last extreme (a look)

Owner, 23.12.2026: «как взять палку ближе к ее концу, иссяканию ее инерции». Before that: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**Why now.** 42 pauses by the clock lost to the live rule (H-528), a life of the order changes the drawdown and not the money (H-530, not verified). A clock does not know the stick. The live rule calls the end by one mark only: a bounce of 2 %. Lots stopped within 1 s of the fill: 110 lots, -92.8 R: the stick went on.

**Row.** Vessels «small-minuses» and «wins». **Thesis.** See: the push dies (slower, dearer per 1 % of the way, no new money) while the price still stands near the extreme. Do: put the limit there and only then; or stand ahead at the place where sticks of this coin end. Why: the reversal is paid by those who were swept at the end; an entry in the middle is paid by nobody.

**Known, not asked again.** The next extreme after ours (`wx`, PS-1495); a limit short of the extreme: 0.1 % +61 $ [-45; 165], 1 % -707 $ (H-508); half of the way to the extreme as a scale: dropped (H-510); entering with the new high at the market: -0.55 R (PS-1494); prints dying as one of eleven features: no word (H-495). New here: the object is the stick itself (37 414 stored blows of 2.5 %, `/data/tk1125/blow-elsewhere/blows.tsv`) and not our fills, and the question is «is this extreme the last one», asked at every extreme.

## Object and answer
- One stick = one blow, coin and side; LYNUSDT out. Main row: the 3 620 blows of 5 % in 1 s (the engine's own rule, the event table of `new-highs`); beside: the 37 414 of the list, whose `move_pct` is the print that crossed 2.5 %, moments from 2.5 % on. Start = the reference print of the blow. Marks may read prints up to T only.
- **Moments T.** Two sets. `ext`: each new extreme once the way is 5 % (2.5 % in the row beside), at the first print at least 0.1 % beyond the last moment taken (no more than 30 a stick; count of cut ones said). `bounce`: the first return of 0.5, 1, 2 % from the running extreme (2 % = the live rule).
- **Answer.** `left` = how far the price still goes beyond the extreme of T, in % of the price and as a share of the way, until it first comes back by half of the way, or 60 s pass (their share said). `last` = `left` under a tenth of the way.

## Step 0: the ceiling (first, alone; push and send me the line)
- `left` at the live rule's moment (bounce 2 %): median, 75 %, 90 %, share of `last`, rises / falls.
- The way back from the true end within 10 s, 60 s, 10 min, in % and in units of a stop of a quarter of the way: what an entry exactly at the end is worth beside an entry at the live rule's extreme.
- Our own lots of cell 1504 (fine step): the way from the fill to the farthest price before the exit (МПУ), in shares of the way; R of the lots by whether the extreme was the last one.
If the live extreme is already the last one in most sticks and the rest costs little, say so and stop here: the ceiling is small.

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
Baselines beside every mark: the way itself in %, ms since the start, ms since the last extreme.

**Test.** At `ext` and at `bounce` 1 %, rises and falls apart: rank correlation of the mark with `left` / way, one stick = one vote (its moments share a weight of 1), bands by 3-day blocks, 4 000 draws, seed 1; then the same with the three baselines held (partial rank correlation). Days 1 Oct - 8 Nov choose (Holm over 8 marks x 2 sides x 2 sets = 32); days 9 Nov - 18 Dec confirm: same sign, band off zero. A shuffle of `left` inside coin-days beside it as the zero.
**Said beside:** share of `last` in the top fifth of each mark against all, by month, coins with the most sticks left out once, coverage of each mark.

## Step 2: only marks that passed step 1 (at most two, else the best one as a row)
A paper entry on the tape, no engine: limit at the extreme of T, sent at T, 4 ms flight, post-only, taken back after 1 s; own side's price; stop a quarter of the way, the live exit is not simulated: R of a target of 1, 2, 3 stops and МПП / МПУ, beside the same entry (a) at every T, (b) at the live bounce of 2 %. Fees 0.014 / 0.035 %. Long / short / all, fine step first.
If the entry by the mark beats (b) in R a lot with the band off zero in both halves, it goes to the engine as a cell (new amendment, base 1 009 $ at 52 $). Else rows.

**Reading.** Seen days: every word is «on these days». Refuted if with the baselines held no mark keeps its sign and band in the second half. Sees at 80 %: with 3 620 sticks of 5 % a rank correlation of about 0.07 a side in one half (model, before clustering).
Drop basis: LYNUSDT and the fine step, the owner's words.
