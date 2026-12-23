# TK-1125 / H-529 (PS-1535): a stick that still flies - marks known at the send (a look, no border chosen)

Owner: «2 раза не попали в сделку, на третий идеально попали / надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

Page: `still-flying-draft.md` (branch `t3/tk1125-records-5`). Reader `alpha book flying` (`src/wickentry/book/stillflying.rs`), glue `tools/p42/tk1125/flying.sh`. Object: the stored lots of cell 1700 = 1504 (four grids / 4, LYNUSDT out), 1 October - 18 December 2026, and the orders sent and not filled. Send = arrival less 4 ms; prints up to the send ms only. Every set has its own 500 $ deposit: fine step 406.25 lots, every contract 1 139.

## The page's counts match

Fine step: stopped within 100 ms of the fill 77 lots -58.2 R, within 1 s 109.75 lots -92.8 R, the book +200.1 R; no refusal before 356.25 lots +0.45 R a lot (won 55 %), one and more 50 lots +0.78 R (won 75 %).

## The test (`pace`, older peak pays more, fine step)

Slope of R on the rank of `pace`, side and month held: **-0.535 [-1.065, -0.038], one-sided p = 0.98** (394.5 marked lots, 70 days). The sign is against the thesis. Long -0.16 [-1.30, +0.85], short -0.76 [-1.36, -0.13]. Every contract -0.10 [-0.52, +0.26], p = 0.72.

| third of `pace` (fine) | lots | stopped <= 100 ms | stopped <= 1 s | R a lot [3-day blocks] | unfilled orders |
|---|---|---|---|---|---|
| low: peak printed in the send ms (pace 0) | 205 | 39.25 (19 %) | 51.25 (25 %) | +0.67 [0.45, 0.92] | 130 |
| mid: 0.09 - 1 | 62 | 13 (21 %) | 17 (27 %) | +0.42 [-0.12, 0.99] | 55 |
| high: 1.16 and more | 127.5 | 21.75 (17 %) | 36.75 (29 %) | +0.33 [0.01, 0.55] | 267 |

The thirds are uneven: half of the filled lots have the peak in the send ms (tied at 0). By class of order, 59 % of the unfilled ones are in the high third.

- **The quick stops are not told apart.** Their share by thirds is 19 / 21 / 17 % (100 ms) and 25 / 27 / 29 % (1 s).
- **A lot dropped without replacement** (`flying-drop.tsv`, fine): without the high third the sum is 157.8 R against 200.1, at the live drawdown 171.4.

## The other marks (rows, not tests)

- `refused`: the slope is +0.73 [0.06, 1.41]: an order after a refusal pays more (the two-group counts above).
- `turn` -0.40 [-0.99, +0.12], `share` +0.45 [-0.20, +1.10], `last` -0.25 [-0.68, +0.23] (fine). Thirds: `flying-thirds.tsv`.
- Every contract: only `refused` has a band off zero (+0.52 [0.06, 1.04]).

## By hand (`flying-hand.txt`)

- **FIGHTUSDT short, 14 December 14:32:06:** send 24 ms after the blow's start, fill 10 ms later (34 ms), peak 0.044339, two refusals. The peak is printed in the send ms itself (0.040801 .. 0.044339 in that ms), so age 0, `pace` 0: by `pace` the stick was «still flying» at the very send that hit. `share` 0.47, `turn` 1.26.
- **Ten quickest stops of the fine step** (all within 4 ms of the fill): `pace` 0 for seven, 1 for one, 9 and 40.6 for two. They look like the FIGHT send on this mark.

## Limits

- Seen days only; a look, not a rule; no border is chosen.
- 36.25 of 1 139 lots a grid and 64.5 unfilled orders have no marks (the tape before the send does not reach the order's extreme); they stay in the counts and are out of the slopes and thirds.
- `turn` compares $ since the peak with $ in a window of the same length before it: with the peak in the send ms that window is one ms.

## Runs

- Final tables: binary `/data/tk1125/flying/alpha-wickentry`, md5 `cc16f3c13b8f1e5979ee608940f287d0` (built on Sofia from `e4ce0c1e3`), wall 113 s, 3 threads.
- The first run used the coordinator's `alpha-wickentry.928953661-sofia` (md5 `1b4ecce2c6d0340c7dd3db8466e09458`): one deposit for all lots gave 398.5 fine lots instead of 406, and the hand check could not read 14 December. Both fixed after it.
- Per-lot rows stay on srv: `/data/tk1125/flying/out/flying-lots.tsv`.
