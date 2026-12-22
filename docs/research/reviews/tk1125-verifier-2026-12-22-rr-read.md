# TK-1125 verifier: `t3/tk1125-rr-read` (22.12.2026)

Head `6a770d87c9c270386184db1f06ff5b5cf5c78233` (code of c18cb391b; the last commit is the card), 5 files. **Verdict: LAND. All 3 564 rows of `cells.tsv` counted again without a difference; the card repeats. One sentence for the reading: `out2/` was made by an older binary, two control cells are one win too low in it.** No dollar of the run stands here.

## 1. The code
`src/wickentry/book/risktables.rs` read whole, tests too. No fault.
- R, the wins, the trade counts, the open positions apart: as the card says. A net printed `0.0000` is a win, `-0.0000` a loss: a test holds both.
- The account rule is the engine's; the share is computed again and compared with `granted` on every run.
- A later walk table replaces a whole (cell, grid), never single rows: a test holds it.
- The pair: a position one cell alone has stands in the difference. The key (grid, job, coin, side, opening time) is unique: 0 of 763 777 positions double, so nothing is overwritten.
- `read.rs`: only constants made public and the drawdown split out; the arithmetic is the same.

## 2. The card's command again (binary 8089114d, 24 s)
| | card | mine |
|---|---|---|
| positions, cells | 763 777, 297 | same |
| rows of `rr-cells.tsv` that differ | 0 of 28 512 | 0 |
| shares against `granted` | 0 | 0 |
| unknown exits | 0.86 %, 0 cells over 5 % | 6 916 of 808 851 = 0.86 %, 0 |
| (cell, grid) in two walk tables | 660 | 660 |
| positions the walk lacks / model $ that differ | 0 / 0 | 0 / 0 |

## 3. Counted again without the tool (pandas, from `rr-positions.tsv`, `rr-lots.tsv`, both walk tables)
- `cells.tsv`: 297 cells x 2 accounts x 2 prices x 3 sides = 3 564 rows, 46 columns. Planned: every value equal to the last printed digit. Capped: at most 0.0012 $ apart, for I took the engine's `granted`, printed with four digits; no sign turns.
- Bar: `bar_wide`, `bar_ratio`, `bar_no_best3`, `passes` 0 differ. Neighbours: equal for 291 cells; the six 5 % controls (120, 127, 170, 255, 262, 281) list one neighbour in their own row (remark 2).
- Bands: 2.8 SE against the formula for 3-day blocks: 0.97 - 1.02 in all 297 cells. The widening is one factor per (account, price): 3.56 - 3.61.
- `pair.tsv` (189 - 167) and `need.tsv`: 12 + 12 rows, 0 values off; the four lines add up to the difference.
- Not counted by me: the 95 % quantiles, the touch shares and the split into the four lines (only their sum); a hand tape in the tests holds them.

## 4. Remarks, none stops the landing
1. **`/data/tk1125/rr-read/out2/` (09:02) is not the head's output.** Its log says 16 of 28 512 rows differ. The binary a3ef5e4c makes it byte for byte; the head's fix of the zero net came later. Against the head's output only cells 261 and 262 (`site-b1-s2`, `site-b1-s5`) change: 8 rows in `cells.tsv`, 8 in `months.tsv`, only the split win / loss (share, mean, R, hold), by one position. `usd`, bands, bar, `pair.tsv`, `need.tsv` are byte-equal, so the reading of the mains stands. The final tables should be the head's.
2. A 5 % control is nobody's neighbour, as the card says, but has one itself and could so pass the bar. None does now.
3. The card names no md5 of its binary. I could not tie 8089114d to the commit by the build key (64 mixes of line ends tried): what proves it is section 3 and the zero-net rows.

## Checks
GC and Quality: success on the head SHA. Merge with `origin/master` (c4d28d2b8) and with `t3/tk1125-blow-follow`: no conflict. `kb.py check` on the merged tree: 0 errors, 5 warnings. No secrets, no Python in the branch.

Scope vs owner words: «но соответствующий риску профит должен быть тогжа» - the tables set the mean win against the mean loss in R, longs and shorts apart; nothing beyond the registered columns
Speed first: 24 s for the whole run on 4 threads; my recount 40 s; no engine run

LAND t3/tk1125-rr-read 6a770d87c9c270386184db1f06ff5b5cf5c78233
