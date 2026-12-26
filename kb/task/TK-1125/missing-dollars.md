# TK-1125 / H-595: the limit where the coin's usual dollars are met

Owner: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «попробуй поискать взлом на новой дате + частичных входах. типа не одной лимиткой входить тремя пятью» · «проверь еще с ебаным шагом цены монеты».

**Thesis.** Where the coin's own usual dollars are missing behind the extreme, the stick goes on until it has met them, so the limit's place is the price where the book reaches the usual dollars, not a fixed percent. False if a limit there does no better than live's on the thin lots, or does as well on the lots that are not thin.

**Before.** H-584 (`deeper-limit.md`): 1 % deeper is better on the same blows and misses the ones that turn. H-588 (`split-entry.md`): parts, unclear without a mark that knows the blows that turn. H-594 (`thin-book.md`): the thin book against the coin's own.

## Frozen (before any outcome in R or $ of these rows)

- **Object:** live's entry orders (cell 1504, `exit-ahead/out/orders.tsv`, filled or not), 1 October - 18 December 2026, four grids (a grid = sum / 4). Fine price step = the named object; every contract beside. All days seen: the best label is a candidate.
- **Replay** of H-584 / H-588 (`looks/src/splitentry/sim.rs`): 4 ms of flight, post-only, a fill on a print strictly beyond the price, life 5 s, way out at the stop or 10 s after the first fill, worst print of our side, fees 0.049 %.
- **Mark and border** of H-594 unchanged: span $ (extreme to live's stop) over the median of the coin's own of the 24 h before at live's moments (3 and more), book by the vendor's received time; thin at or under **0.853** (fine) / **0.718** (coarse).
- **Depth d:** the smallest distance beyond the extreme at which the known book's $ (the extreme's own level in) reach that median; 0 at least, 5 % at most.
- **Size:** 5 $ at the stop, all parts at most 500 $; one 500 $ deposit a grid, a position that does not fit at its first fill is not taken.
- **Variants:** (a) thin → one limit at d, live's stop distance beyond it; **(b, named)** thin → three equal parts at 0, d/2, d, one stop live's distance beyond d; (c) five parts likewise; (d) thin → skip. Not thin or no mark → live's one limit at the extreme. Parts on one price step = one order.
- **Bar:** (b) less live, one deposit, $ paired by days (79), 95 % band of draws of days above 0 on the fine step, and the fall not larger than live's.
- **Controls:** d dealt at random among the thin orders of the same day (100 deals); the same treatment on the not-thin orders (it must hurt); a fixed d = the middle d of the thin fine orders.
- **Rows:** long / short, fine / coarse, months, without the 23.10 evening, 5 and 6 ms of flight, 5 and more earlier moments; $ split into the same lot at a better price, the missed lot, the new lot.
- **Power** (model, a guess of the spread: 1.3 R a lot, about 60 thin filled lots a grid): the standard error of the sum of differences is about 50 $ a grid; 80 % power needs about +140 $ a grid. Live's thin fine lots earn about -6 $ a grid (H-594), so the variant must make about 135 $ of them: reachable only if the depth works as H-584's price part.
- **Guess:** (b) less live is above 0 by less than the bar can see; (d) about +6 $.
- **Drops: none.**

Code: `looks/src/tipquotes/depth.rs` (`alpha-look tip-quotes --stage depth-marks | depth-blind | depth-read`).

## Amendment 1 (26.12.2026, before any outcome in R or $ of these rows)

From the critic of H-594 (`docs/research/reviews/tk1125-critic-2026-12-26-thin-book.md` on `t3/tk1125-thin-book-critic`, section 6): the thin lots that win at the extreme are missed by a deep limit and cut to a third by equal parts. **The named row (b) and its bar are unchanged.** Two variants are added beside it; **five variants with a depth are now read** (a, b, c, e, f), plus the known skip (d).

- **(e)** thin → half at the extreme, the other half in two equal parts at d/2 and d, one stop live's distance beyond d.
- **(f)** thin → live's one limit at the extreme, the stop at d plus one price step (never nearer than live's stop, never over 5 %), the size lowered so that the risk stays 5 $.
- Both get the same controls, rows and deposit.
- **For (f)** also printed: of the thin lots stopped in live whose (f) stop is further, how many come back to our price after touching live's stop and before (f)'s stop, within the position's 10 s.

## Blind (26.12.2026, no outcome read; per grid)

| set | orders | with a mark | thin | filled by live | depth, % of price, q25 / 50 / 75 / 90 | depth over the way, q25 / 50 / 75 / 90 | at the 5 % cap |
|---|---|---|---|---|---|---|---|
| fine step | 873 | 606 | 141 | 54 | 2.15 / 2.63 / 3.35 / 4.06 | 0.34 / 0.41 / 0.51 / 0.62 | 6 |
| every contract | 3305 | 1872 | 501 | 178 | 2.27 / 2.90 / 3.98 / 5.00 | 0.35 / 0.44 / 0.58 / 0.74 | 72 |

- The depth is 1.8 of live's stop distance in the middle (fine; q25..q90 1.4..2.9). No depth of 0: every thin lot gets a limit beyond the extreme.
- Thin orders whose price is passed within the order's life (4 ms), fine step: at the extreme 56, at half the depth 36, at the depth 22 of 141; every contract: 187, 102, 48 of 501.
- Cost of the read: 2 084 coin-hours of vendor book, 27.8 GB, 425 s on srv.

## Result (26.12.2026, measured; $ a grid, one 500 $ deposit; all days seen)

**The bar is not met: (b) less live = +32 $ [-154 .. +168] on the fine step** (live +886 $, (b) +918 $; fall 41 $ against 64 $). **The largest row, (f) +108 $ on every contract, is the wide stop, not the book** (below). Gate: live without the deposit 404.8 lots, 911.1 $ (H-584 / H-588: 405, 911).

| fine step | lots | $ | fall $ | less live [95 % by days] |
|---|---|---|---|---|
| live | 402.5 | +886 | 64 | |
| a: one limit at the depth | 368.5 | +878 | 64 | -9 [-283 .. +190] |
| b: three parts (named) | 402.5 | +918 | 41 | +32 [-154 .. +168] |
| c: five parts | 402.5 | +914 | 41 | +28 [-164 .. +168] |
| d: skip the thin | 346.5 | +902 | 40 | +15 [-169 .. +151] |
| e: half first, two quarters | 402.5 | +923 | 42 | +36 [-133 .. +164] |
| f: limit at the extreme, stop at the depth | 402.5 | +921 | 54 | +35 [-44 .. +104] |

Every contract: live +877; a -15, b +18, c +42, d +18, e +61, f +108 [-40 .. +265] (every band includes 0). Coarse step alone: b -29, f +74.

**(f)'s +108 $ is the wide stop, not the book** (verifier's own code): +100 $ [+10 .. +225] comes from the 30 lots at the 5 % cap, where the stop is simply 5 %; +17 $ [-119 .. +138] from the 157 lots where the book shows the depth; with a deposit of 750 $ instead of 500 $ the row is +12 $ [-137 .. +158] (one not-thin lot let in by the freed deposit, TAKEUSDT 4 December, makes 41 of the 108).

**Own-lot depth (the thesis).** Depths dealt at random among the thin lots of the same day, 100 deals; the number is how many deals reach the true row:

| dealt | set | a | b | c | e | f |
|---|---|---|---|---|---|---|
| by stick, inside one price-step class | fine step | 76 | 67 | 68 | 70 | 69 |
| by stick, inside one price-step class | every contract | 63 | 60 | 21 | 16 | 34 |
| copies apart (dealt as in the first reading) | fine step | 89 | 76 | 85 | 83 | 98 |
| copies apart (dealt as in the first reading) | every contract | 65 | 63 | 7 | 1 | 18 |

- The four grids' copies of one stick are one stick: the first reading dealt them apart, which halved the spread of the chance row. It was mended in the code (`deal_units`, with a test).
- **The place where the usual $ are met is no better than chance, on the fine step and on every contract.** A fixed 2.625 % for every thin lot, fine step: a +28, b +47, c +43, e +53, f +60 (the true rows: -9, +32, +28, +36, +35).
- A finer measure (verifier): how far the stick goes beyond our price in 60 s goes with the depth (rank +0.24 [+0.11 .. +0.35], 317 thin sticks), and the way back goes with it as much (+0.21): the depth tells how wide the coin swings, not where the stick ends.

**Thin mark.** The same treatment on the not-thin lots, fine step: a -434, b -245, c -231, e -222 (it hurts, as it must), f +14 [-4 .. +38] (no harm: on them the far stop is hardly further than live's, so (f) is weakly tested there).

**Where the difference comes from** (thin lots, fine step, no deposit): (b) live -15 $ on 56 lots, variant +17 $; nothing missed, nothing new. (a) misses 34 of 56 lots that earned live +150 $ and saves 141 $ on the other 22: the two cancel.

**(f), the come-back.** Of 41 thin fine lots a grid stopped in live (-255 $), 24 come back to our price before the far stop, 17 reach the far stop first. Every contract: 121 stopped, 74 back, 41 reach, 6 neither.

**By rows, (b) less live, fine step:** long -76 [-365 .. +100], short +108 [+25 .. +235]; October -46, November +40 [+4 .. +90], December +37 [+8 .. +73]; without the 23.10 evening +3; 5 ms +17, 6 ms +36; 5+ earlier moments +44. (f): long -27, short +61, October +13, November 0, December +21, without 23.10 +25.

**Short side: not one evening, and not the depth** (verifier): (b) on short without the 23.10 evening is +91 $ [+18 .. +193], but skipping the thin short lots gives +122 $, more than any depth ((b) less the skip -15 [-42 .. +11]). The 29 thin short lots lose 122 $ in live, spread over them; the 27 thin long ones earn 107 $, all of it three IRYSUSDT lots of 23 October. Short less long +184 [-51 .. +574]: the sides are not told apart.

**What is left of a «yes»** (verifier, a cut made after the reading, no bar): the thin mark does part who needs a further stop on the fine step. Live's stop times 1.8, no book: thin +0.22 R a lot, marked and not thin -0.19, difference +0.40 [+0.12 .. +0.85] by coin-days; in $, thin +60 [-10 .. +131], not thin -224 [-374 .. -84]; no difference on the coarse step (-0.06). It is a wide stop, so it is not proposed as a row: В-273 (sitting a loss out; here 24 of 41 stopped lots come back before the far stop); В-368 leaves a wide stop open only where the profit matches it, and here it does not.

## Own attack

- The whole-period +32 of (b) falls to +3 without the 23.10 evening: the full-period figure is one evening's loss cut; the same evening makes the smaller fall (41 against 64).
- October, the biggest month, is negative for a-e; the border of the mark was taken from 1-10 November.
- A deeper stop or deeper parts also shrink the dollars at risk on the thin lots, which lose in live; skipping them gives +15, so most of the variants' +28..+36 does not need a depth at all.
- Short side +108 and long -76 were not predicted: no rule is taken from the split.
- Five variants with a depth and one skip were read on seen days, two of them added after the H-594 outcome was known.

## Algorithm (b), the named row (read; not proposed for live: the bar is not met)

1. At the send, take the coin's usual $ (median over its own live moments of the 24 h before) and the known book behind the extreme.
2. Mark thin if span $ / usual ≤ 0.853 (fine) or 0.718 (coarse).
3. Not thin: live's order unchanged.
4. Thin: three equal parts at the extreme, half the depth and the depth where the book reaches the usual $ (5 % at most), one stop live's distance beyond the depth, 5 $ at risk in all.

## Weak points

- **Power, measured by the spread of days: 80 of 100 needs +231 $ a grid for (b) on the fine step, +105 for (f) on the fine step, +216 for (f) on every contract** (the +140 above was a guess made before). A true +100 $ of (b) would mostly be missed: the «no» is «not told».
- The way out is a 10 s clock: on every contract the replay makes 1 529 $ on 1 331 lots where the engine makes 2 241 $ on 1 314 (fine step near: the engine 949 $ on 406). On every contract these $ are not live's.
- The four grids are one sample: 496 of 507 thin moments stand in all four; «56 lots a grid» is 56 sticks.
- No variant stands above the skip with its band in any set looked at (verifier); on short (f) stands under it, -61 [-107 .. -22].
- The book is the vendor's by received time, not our own; fills are a print strictly beyond the price.

## Development

- No row for new days from this page: (f) and a fixed further stop are wide stops, and the book depth is no better than chance.
- Where the stick ends needs something read while it flies; the standing book's depth tells only how wide the coin swings.

Outputs: `missing-dollars/`; code `looks/src/tipquotes/depth.rs`.
