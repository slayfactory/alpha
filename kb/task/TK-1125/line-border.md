# TK-1125: the border of the blow with the order at 4 ms (PS-1487), MODEL price only

Owner: «Почему именно 4% за одну секунду?» · «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «и 4мс даже длинная задержка для колокации».

Tables only, no verdict, not reviewed. **The PS-1487 label is NOT read**: MAIN is at the real price, and the walk of the real book is being repaired (`--cap-tape`, the line-late executor). `book walk` takes a book from before the crash, so a stop exit sells at bids that are gone.

## Run
- Six cells from row 56 of `blow-map` (blow 2.5 % and more; bounce 1 / 2 / 3 % x `first` / `whole`; bf=4, ml=4, bx=2), four grids, 1 Oct - 18 Dec 2026, LYNUSDT out. $ = sum of the grids / 4, one deposit of 500 $ a grid **within each class**.
- Engine: the neighbour's binary `line-flight/alpha-wickentry.b90a731e`. His bx=0 gate, re-run read-only with `eq.py`: 0 differing rows in all 8 comparisons.
- Glue `tools/p42/tk1125/{border_cells.py,run-border.sh,read-border.sh}`; code `book flight --border` (`src/wickentry/book/border.rs`); table binary md5 7b8f137d. srv `/data/tk1125/border/`.
- Tables: `macd-exit/border-res-size.tsv` (sides, months, drawdown, Sharpe, worst, without the two best coins), `border-res-diff.tsv`, `border-res-gate.tsv`.

## MAIN cell (bounce 2 %, `first`), MODEL price
| blow at the send, % | trades | $ | % of 500 | $ a trade [band] | wins | win/loss | dd worst $ | Sharpe | worst $ | $ without 2 best coins |
|---|---|---|---|---|---|---|---|---|---|---|
| 2.5-3 | 439.2 | -43 | -9 | -0.10 [-0.69..0.62] | 183 | 1.34 | 183 | -0.7 | -27.6 | -110 |
| 3-4 | 377.5 | -34 | -7 | -0.09 [-1.48..1.03] | 154 | 1.41 | 336 | -0.4 | -21.4 | -164 |
| 4-5 | 170 | +351 | +70 | +2.06 [0.92..3.19] | 91 | 1.69 | 42 | 6.6 | -11.3 | +208 |
| 5-7 | 129 | +186 | +37 | +1.44 [0.50..2.32] | 70 | 1.41 | 47 | 4.7 | -13.4 | +107 |
| 7+ | 92.2 | +126 | +25 | +1.37 [-0.07..2.82] | 48 | 1.54 | 36 | 3.9 | -8.6 | +16 |
| line, border 4 | 389.2 | +659 | +132 | +1.69 [0.92..2.37] | 208 | 1.56 | 70 | 7.4 | -13.4 | +384 |
| line, border 5 | 221.2 | +312 | +62 | +1.41 [0.61..2.24] | 118 | 1.46 | 48 | 6.2 | -13.4 | +133 |

- 4-5 against 5+, $ a trade: **+0.65 [-0.56..1.98]**. 3-4 against 5+: -1.50 [-3.02..-0.32].
- 4-5: long 213 $ (86 trades), short 138 $ (84); Oct 236, Nov 88, Dec 27 $ (December to the 18th).
- Line border 4: months 384 / 195 / 80 $; border 5: 148 / 107 / 57 $.

## Neighbours (bounce, reading), $ a trade at MODEL price
| cell | 3-4 | 4-5 | 5+ | 4-5 minus 5+ |
|---|---|---|---|---|
| b1 first | -0.31 | +1.03 [-0.02..2.13] | +0.86 | +0.16 [-1.17..1.64] |
| b1 whole | +0.20 | +1.59 [0.66..2.74] | +1.30 | +0.28 [-0.58..1.38] |
| b2 whole | -0.18 | +2.62 [1.57..3.82] | +1.94 | +0.68 [-0.61..1.95] |
| b3 first | -0.42 | +1.73 [0.19..2.97] | +1.58 | +0.15 [-1.32..1.60] |
| b3 whole | +0.22 | +1.69 [0.68..2.77] | +1.65 | +0.04 [-1.19..1.27] |

## Gate: 5 % and more of this source against the M cell (border 5 %) of the neighbour's run
They differ, at model price:

| | b2 first vs 401 | b2 whole vs 402 |
|---|---|---|
| source 5+: lots, $ | 222.25, 312 | 225.25, 435 |
| M: lots, $ | 422.5, 578 | 368, 847 |
| lots in both | 159 | 202 |
| M only: an earlier blow under 5 % within the quiet minute before | 186.5 (408 $) | 147 (420 $) |
| M only: another order within a minute / same order under 5 % at its send | 73 / 4 | 19 / 0 |
| source only | 63.25 (209 $) | 23.25 (89 $) |

So "line, border 5" here is NOT the M line: with the source at 2.5 % an earlier small blow holds the quiet minute and M's later blow is never sent. The same holds for "border 4". A robot that skips the small blows without holding the minute would be another cell (not run).

## Not done / next
- Real price and the label: after the repaired walk, `read-border.sh` with `--walk` / `--base-walk`.
- Seen while reading the old walk (not used anywhere above): on stop exits of cells 903 / 904 the real price beat the model by -3 bps with a book 0-5 ms old, +114 bps at 6-30 ms, +318 bps at 31-100 ms.
