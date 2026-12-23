# H-491: a blow without a forced liquidation, leave at the quick MACD (PS-1526)

Tables: `kb/task/TK-1125/noliq/*.tsv`; reader `alpha-wickentry book noliq` (`src/wickentry/book/noliq.rs`), run `tools/p42/tk1125/noliq.sh`, srv `/data/tk1125/noliq/`.

## Blind step (committed before any R by the mark)
`noliq-counts.tsv`, lots a grid, each beside the critic's blind count. All within 2 %; the widest is «after the feed's end», 144.25 against 147 (1.9 %).

| row | here | critic |
|---|---|---|
| with a liquidation file | 1 026.5 | 1 028.5 |
| no file / after the feed's end | 147 / 144.25 | 145 / 147 |
| OLD / NEW | 236.25 / 790.25 | 235 / 793 |
| NEW, quick break first and after L | 418.5 | 420.5 |
| of them `none` / `has` | 274.5 / 144 | 275.5 / 145 |
| wild `none` / `has` | 33.75 / 62.5 | 34 / 62.5 |
| feed silent | 0 | about 1 |

Gate (`noliq-gate.tsv`): sd of (R quick - R slow) pooled over `none` and `has` 1.16 R; 2.8 SE test 1 = 0.18 R (limit 0.5), test 2 = 0.35 R (limit 0.6). **Both tests have their word.**

## The two tests (NEW lots, quick break first and at fill + L or later)
R quick - R slow, R a lot; bands by 3-day blocks or coin-days, the wider one (`noliq-tests.tsv`).

| test | mean R | 95 % band | 2.8 SE | p | Holm |
|---|---|---|---|---|---|
| 1: `none` (274.5 lots a grid) | -0.092 | -0.243 .. +0.032 | 0.196 | 0.93 | no |
| 2: `none` less `has`, inside side x wild / other | +0.050 | -0.162 .. +0.257 | 0.301 | 0.31 | no |
| row: test 1, window to fill + 1.0 s (211.25) | -0.068 | -0.260 .. +0.091 | 0.247 | 0.78 | no |
| row: test 2, the same window | +0.088 | -0.130 .. +0.299 | 0.311 | 0.21 | no |

Test 1: October -0.045, November - December -0.117, without the best coin -0.114, without the best 3-day block -0.104.

**Word by the page: not seen, under 0.20 R (test 1) and 0.30 R (test 2) not excluded.** Test 1's sign is against the thesis and its band ends at +0.03 R; the page gives no stronger word. H-491 is closed on these days by this word. The $ row on the deposit is not run (test 1 not seen).

## Rows without a word (`noliq-rows.tsv`; diff = R quick - R slow on the lots where the break fires)
| NEW row | all: diff [band] (lots) | long | short |
|---|---|---|---|
| `none` | -0.09 [-0.24 .. +0.03] (274) | -0.04 [-0.17 .. +0.08] (123) | -0.13 [-0.39 .. +0.08] (152) |
| `has` (slow is better by it) | -0.18 [-0.37 .. -0.02] (144) | -0.21 [-0.47 .. -0.02] (89) | -0.14 [-0.39 .. +0.09] (55) |
| fine step `none` / `has` | -0.07 (90) / -0.23 (46) | -0.10 / -0.10 | -0.05 / -0.31 |
| wild `none` / `has` | +0.03 (34) / -0.26 (62) | +0.14 / -0.29 | -0.08 / -0.17 |
| OLD `none` / `has` | -0.17 (78) / -0.27 (36) | -0.22 / -0.37 | -0.11 / -0.16 |
| noise low half `none` / `has` | -0.23 (137) / -0.21 (73) | +0.01 / -0.17 | -0.45 / -0.29 |
| noise high half `none` / `has` | +0.05 (138) / -0.15 (71) | -0.11 / -0.25 | +0.16 / -0.00 |

$ of the blow and the median second by halves: every cell is between -0.25 and +0.03 R. Halves are cut at the median of the tested lots.

### МПП, МПУ, seconds held (means, NEW, break fired)
| mark, exit | R | МПП, R | МПУ, R | seconds |
|---|---|---|---|---|
| `none`, slow / quick | 1.33 / 1.24 | 2.82 / 2.45 | -0.50 / -0.41 | 11.6 / 5.7 |
| `has`, slow / quick | 1.23 / 1.05 | 2.55 / 2.15 | -0.50 / -0.40 | 9.2 / 4.6 |

### His split: at fill + L the price is back inside the extreme, or beyond it
| lots | a grid | R slow, mean | quick - slow [band] (fired) |
|---|---|---|---|
| every lot, inside | 856 | +0.75 | -0.13 [-0.22 .. -0.05] (574) |
| every lot, beyond | 462 | -0.75 | -0.17 [-0.39 .. +0.02] (104) |
| NEW `none`, inside / beyond | 366 / 156 | +0.74 / -0.69 | -0.09 (236) / -0.13 (38) |
| NEW `has`, inside / beyond | 178 / 91 | +0.83 / -0.95 | -0.20 (126) / -0.08 (18) |

The split stands far apart under the slow exit (+0.75 against -0.75 R), long and short alike. It is read after the fill: a lot beyond the extreme at fill + L is already against us, and a lot stopped inside 1.2 s is there by itself. So it is not yet a rule: what is left to win from the price at fill + L on is not counted. The page gives such a row a page of its own.

## Drop basis (lots a grid)
| drop | lots | what the dropped row shows, R quick - R slow |
|---|---|---|
| no liquidation file | 147 | -0.09 [-0.27 .. +0.11] (78 fired) |
| after the feed's end | 144.25 | -0.18 [-0.49 .. +0.02] (68) |
| OLD | 236.25 | -0.20 [-0.33 .. -0.06] (113) |
| NEW, quick break before fill + L | 9 | +0.16 a lot, +1.5 R in all (`noliq-quick.tsv`) |
| NEW, quick break not first | 362.75 | 0.00 a lot, +1.8 R in all |
| feed silent | 0 | - |
| LYNUSDT | not counted | - |
| the gate | none | - |

## A number of the page to correct
«The quick exit on ALL lots of the book loses 45 R [-76 .. -20]» is the fine-step cut of P15. On every contract it loses 87 R [-135 .. -43] (`macd-exit/recheck-main1.tsv`, set `all`); the pairs here give -86.66 R, the same to the digit (`noliq-quick.tsv`, `every_pair`).

## Where the code reads the page its own way
1. The decision moment of a row's receipt is the quick break (fill + L where none fires). At fill + L for all, 1 NEW tested lot differs.
2. «The break at fill + L or later» is read on the stored exit time (it holds the 4 ms order flight).
3. Gate: the cluster SE of the pooled difference, rescaled to each test's lot counts; no mean by the mark is in it.
4. p is one-sided from the wider clustering, Holm at 0.025. October, November - December, best coin and best block are asked of test 1 only.
5. «No file» = an hour between the reference print (or 60 s before the decision) and the decision has none; 147 against the critic's 145, after the end 144.25 against 147.
6. OLD is matched against all 329 events of `new-highs/site.tsv`, not only the 260 with a feed.
7. Wild = 3 % or more in the minute before; 2 lots a grid without that minute count as other.
8. «Beyond» = the last print at or before fill + L is strictly past the order's extreme.

