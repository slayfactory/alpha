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
