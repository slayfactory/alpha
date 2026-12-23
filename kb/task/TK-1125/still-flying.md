# TK-1125 / H-529 (PS-1535): a stick that still flies - marks known at the send (a look, no border chosen)

Owner: «2 раза не попали в сделку, на третий идеально попали / надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

Page: `still-flying-draft.md` (branch `t3/tk1125-records-5`). Reader `alpha book flying` (`src/wickentry/book/stillflying.rs`), glue `tools/p42/tk1125/flying.sh`. Object: the stored lots of cell 1700 = 1504 (four grids / 4, LYNUSDT out), 1 October - 18 December 2026, and the orders sent and not filled; R at the last print of our own side, walked by the size (the mended walk). Send = arrival less 4 ms; prints up to the send ms only. Every set has its own 500 $ deposit: fine step 406.25 lots, every contract 1 139.

**What was wrong before (verifier, `c8645e460`):** the stick started at the 5 % print instead of after the reference print 1 000 ms earlier. 49.25 fine lots had another `pace`, 11.75 had no marks, `last` moved in 303.5 lots; the slope of `pace` read -0.54 and reads -0.81 now. All numbers below are of the fixed reader.

## The page's counts

Fine step: stopped within 100 ms of the fill 77 lots -56.5 R, within 1 s 109.75 lots -91.1 R, the book +201.8 R; no refusal before 356.25 lots +0.46 R a lot (won 55 %), one and more 50 lots +0.78 R (won 75 %). The lot counts are the page's; the page's R (-58.2, -92.8, +200.1) are of the stored exits.

## The test (`pace`, older peak pays more, fine step)

Slope of R on the rank of `pace`, side and month held: **-0.81 [-1.33, -0.33], one-sided p = 0.999** (406.25 lots, 70 days). The sign is against the thesis. Long -0.80 [-1.73, +0.13], short -0.84 [-1.45, -0.22]. Every contract -0.17 [-0.55, +0.19], p = 0.83.

| third of `pace` (fine) | lots | stopped <= 100 ms | stopped <= 1 s | R a lot [3-day blocks] | unfilled orders |
|---|---|---|---|---|---|
| low: peak printed in the send ms (pace 0) | 203 | 38.25 (19 %) | 50.25 (25 %) | +0.69 [0.48, 0.94] | 130.25 |
| mid: up to 2 | 85 | 17 (20 %) | 22 (26 %) | +0.41 [0.04, 0.86] | 81 |
| high: over 2 | 118.25 | 21.75 (18 %) | 37.5 (32 %) | +0.23 [-0.08, 0.44] | 253.25 |

For 350 of the 406 lots `pace` is 0 or the plain age in ms (the stick makes its extremes ms by ms, gap 1 ms): the test is a clock in ms for them, not the stick's own time.

Bar: 2.8 SE is about 0.7 R over the whole rank. An older peak that pays more is excluded on the fine step, not only unseen.

The thirds are uneven: half of the filled lots have the peak in the send ms (tied at 0). By class of order, 55 % of the unfilled ones are in the high third.

- **The quick stops are barely told apart.** Their share by thirds is 19 / 20 / 18 % (100 ms) and 25 / 26 / 32 % (1 s).
- **A lot dropped without replacement** (`flying-drop.tsv`, fine): without the high third the sum is 174.5 R against 201.8; scaled to the live drawdown it is 242.9, and without the mid third 243.5: the scaled figure rides on a drawdown made by few trades.

## The other marks (rows, not tests)

- `refused`: the slope is +0.76 [0.10, 1.45]: an order after a refusal pays more (the two-group counts above).
- `turn` -0.52 [-1.07, -0.03], `share` +0.53 [-0.12, +1.17], `last` +0.17 [-0.31, +0.67] (fine). Thirds: `flying-thirds.tsv`.
- Every contract: no mark's band is off zero on both sides together (`refused` +0.47 [-0.01, 1.01]).

## By hand (`flying-hand.txt`)

- **FIGHTUSDT short, 14 December 14:32:06:** send 24 ms after the first 5 % print, fill 10 ms later (34 ms), peak 0.044339, two refusals. The peak is printed in the send ms itself (0.040801 .. 0.044339 in that ms), so age 0, `pace` 0: by `pace` the stick was «still flying» at the very send that hit. `share` 0.47, `turn` 1.26.
- **Ten quickest stops of the fine step** (all within 4 ms of the fill): `pace` 0 for seven, 1 for one, 9 and 116 for two. Most look like the FIGHT send on this mark.

## Limits

- Seen days only; a look, not a rule; no border is chosen.
- Every lot and every unfilled order has its marks now.
- `turn` compares $ since the peak with $ in a window of the same length before it: with the peak in the send ms that window is one ms.

## Runs

- Final tables: binary `/data/tk1125/flying/alpha-wickentry`, md5 `ad0c824e4ead72b445abe7e61785a48e` (built on srv from `31b9cb8aa`), walk `/data/tk1125/passport/walk-beyond.tsv`, wall 129 s, 3 threads.
- Earlier runs, replaced: the coordinator's `alpha-wickentry.928953661-sofia` (md5 `1b4ecce2c6d0340c7dd3db8466e09458`: one deposit for all lots, 398.5 fine lots) and `cc16f3c13b8f1e5979ee608940f287d0` (the late start).
- Per-lot rows stay on srv: `/data/tk1125/flying/out/flying-lots.tsv`.
