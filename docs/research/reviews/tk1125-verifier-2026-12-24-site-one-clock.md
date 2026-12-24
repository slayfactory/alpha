# TK-1125 verifier: site :8090 on one clock (cell 3404), 24.12.2026

Object: `t3/tk1125-site-one-clock` @ c6bf80166c42c38b8b983f4d8a0ba367ea4ca474 (9 files, +246 / -14) and the live page.
**Verdict: LAND.** Every $ on the page is the new book's. One leftover of the old book, not in money: 15 of the 409 trades show a worst or best move that ends at the old exit (section 3, text 1).
**Correction, 25.12.2026:** the 15 trades with a worst or best move that ends at the old exit are rows of the reader's `lots.tsv`, not of the page. I took one for the other. On the page 0 of the 42 moved trades end at the old exit (`tk1125-verifier-2026-12-25-site-mpu.md`). The verdict line, «The leftover» in section 3 and text 1 of section 5 are to be read with this.
Scope vs owner words: «мне нужно 2 варианта / компаундинг без плеч и с плечом» and «просто настройки такие сделай» - met, the two switches give the four countings and the page's code is untouched. «чек спеки. калибровка» - not this branch.
Speed first: stored files and raw prints only, small readers side by side, each under about a minute; no engine, no browser.
CI of the head SHA: Quality success, GC still running when read; the diff holds no Rust.

## 1. The page against the books: equal
From the files the server gives out (they equal the disk, plain and gzip; the index is sent `no-cache`):
| switches | $ | drawdown, $ | trades / won | Oct / Nov / Dec, $ |
|---|---|---|---|---|
| fixed, 1x | 942.30 | 52.41 | 409 / 230 | 562 / 275 / 105 |
| fixed, 2x | 1 773.72 | 100.24 | 409 / 230 | 1 066 / 529 / 179 |
| reinvested, 1x | 2 200.44 | 200.95 | 410 / 231 | 923 / 909 / 368 |
| reinvested, 2x | 5 736.39 | 1 728.03 | 412 / 228 | 2 640 / 3 873 / -777 |

- All, long and short of each: $, drawdown, trades, won, worst lot and months equal the reader's grid-0 rows. Lot by lot too: exit ms, exit price, entry, size and $ of all 1 640 rows, none missing, none extra.
- The 412 trade files draw the index's exit ms and price. 42 trades have another exit ms than in the old book, 41 of them are in fixed 1x.
- The four other books open through the server (index, volumes, 40 trades of each). The 41 rewritten tick files serve 98 trades of the runs kept beside each other, 16 of them of «4 мс»; every one is covered with at least 2 minutes after its exit.

## 2. 949 $ against 954 $: the sentence is true
- The page reader's lots, with the 4.5 lots a grid that have no book charged the `book hold` way by own code: **954.1979 $**, the same to the last digit. All 5.33 $ are October's.
- What the note does not say: the gap is one coin. CTUSDT had no volume the day before, and that band holds a single walked lot of cell 1504 with a gap of zero. So `book hold` charges its lots **0 bps**, the page 102 bps, the charge of all lots. The other lots without a book go the other way by 0.7 $ a grid. The page's number is the more careful of the two.
- On screen the same charge would read 948 $ instead of 942 $.
- 954, 949, 191 and 202 stand nowhere in the page's code or in the texts of its index.

## 3. Trades from raw prints
Six of my own choice (none of the note's five), own reader of the day files; in each the extreme, the 2 % back at the end of the send's ms and the first print through the limit after the arrival are as drawn.
| trade | fill after the arrival, ms | exit after the fill: tape / page / old book, ms | exit price drawn | $ |
|---|---|---|---|---|
| 263 AINUSDT short, moved | 1 204 | 8 / 8 / 4 | 0.10342455 | -10.10 (was -7.56) |
| 367 POWERUSDT short, moved | 1 | 8 / 8 / 4 | 0.1775661 | -4.97 (was -13.94) |
| 135 IRYSUSDT short, moved | 1 717 | 10 / 10 / 4 | 0.14517348 | -7.81 (was -8.12) |
| 152 IRYSUSDT short | 381 | 2 324 / 2 324 / 2 324 | 0.30615171 | -7.06 |
| 128 BTWUSDT short | 2 | 519 / 519 / 519 | 1.5220543 | -5.05 |
| 87 AGTUSDT short, MACD exit | 1 | the moment not recounted | 0.085336513 | +17.59 |

The price is the book's on our side, 0 - 3 bps from the last own-side print of that ms; fees 4.90 bps in each.

**The leftover.** `book stop-news` moves the exit and keeps `mfe_bps` / `mae_bps` of the source cell: equal in all 131 moved rows of grid 0. On the page, by the prints strictly between the two exits, the worst move is too small in 14 trades (up to 113 bps, POWERUSDT 11.12) and the best in 2; 15 trades in all. The median of both does not move, the deepest one goes from -19.66 to -20.07 $. `reject-news.md` already says this of its own rows.

## 4. The diff
- Scripts, texts and one label of the exporter; no file under `src/` or `looks/`. The floor stays 15 GB by default; the run used `FLOOR=14`. The new parameters of `lev2/read.sh` default to what stood there.
- The table old / new, rebuilt by `tables.py`, equals the note's. Both gates of the engine turn stand in `run.log`.
- The way back is whole: `index.html.pre-one-clock` equals the live `index.html`; `wk-step.pre-one-clock` holds 412 trades with their files and gives the old book's four sums.
- What may go after LAND (nothing was deleted): `/data/pages/ml/data/runs/wk-step.pre-one-clock` (16 MB; the way back goes with it) and `/data/tk1125/one-clock/site/code` (6.5 MB, put there again by every export). To keep: `one-clock/out` (2 MB, `check step` reads it), `one-clock/x2` (1 MB, the exporter's input), `one-clock/runs.tgz` (3.4 MB, else an engine turn).
- Not of this task, but of the same kind: `/data/pages/ml/data/runs/wk-step.bak-20261223` (16 MB). `/data/tk1125/lev2/out-site` (55 MB) must stay, `hand.py` and `spot/` read it.

## 5. Texts for `site-one-clock.md`, not blocking
1. A new line under «On screen»: «The worst and best move of a trade (МПУ, МПП) still end at the old exit in the 42 trades whose exit moved: too small in 15 of the 409 (up to 113 bps), the medians unchanged. `book stop-news` keeps the source cell's columns; to be mended there and exported again.»
2. «Where it parts», after the second point: «Nearly all of it is CTUSDT, which had no volume the day before: `book hold` charges that band 0 bps (one walked lot of 1504 in it), the page 102 bps. The page's number is the more careful one.»
3. «The live page and the way back», the third point, add: «After LAND `wk-step.pre-one-clock` (16 MB) and `one-clock/site/code` (6.5 MB) can go; `out/`, `x2/` and `runs.tgz` stay.»

## 6. Not checked
The page in a browser (no picture; its code is byte-equal to the accepted one); the moment of a MACD exit; the engine turn at leverage 2 beyond its log; the sizes of the reinvested countings beyond the reader's own rows.
