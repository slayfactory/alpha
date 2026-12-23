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
