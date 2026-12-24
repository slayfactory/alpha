# TK-1125 verifier: МПУ / МПП after a moved way out, `book stop-news` and the page, 25.12.2026

Object: `t3/tk1125-site-mpu` @ 886dbaeef35b2c26611000d83576b6f42b36b2d2 (6 files, +185 / -11) and the run `wk-step` as served on :8090.
**Verdict: RETURN, for the page, not for the code.** The brief's rule: the page differs from the recounted moves, so return with the count. It differs in **71 of 409 trades** (fixed 1x), 76 of 409 (fixed 2x), 76 of 410 (reinvested 1x), 78 of 412 (reinvested 2x). The cause is not the moved way out: every one of the 42 moved trades is drawn to its new way out. The page takes whole milliseconds, so it counts prints from before our fill and from after our way out.
**My own mistake of 24.12:** the «15 of the 409 trades on the page» of `tk1125-verifier-2026-12-24-site-one-clock.md` were read from the reader's `lots.tsv`, not from the page. On the page there were 0. That record is put right.
Scope vs owner words: «вот графики с микроскопическим подходом и понятными рузельтатами сделок с шарпом винрейтом просадкой, мпу мпп» - the page shows both for every trade, but in 71 of them not what the trade itself had. «в анализе используй мпп и мпу тоже» - the mended columns are right for the analysis.
Speed first: stored tables and raw prints, seven readers side by side, the longest part 83 s; the table rewrite by the branch's own binary 20 s; no engine, no build.
CI of the head SHA: GC success, Quality success (read, not rerun).

## 1. The definition: the engine's own
- The engine: `excursion` from the lot's fill print to the print of its way out, from 0 (`riskexit.rs`, with a test that a print of the fill's ms before the fill is not the lot's). The fill is the first print strictly beyond the price on the filling side (`blow.rs`). `life_moves` does the same.
- By my own reader of the day files, over the run's own way out: **all 2 724 stopped lots of the four grids equal the engine's stored columns, worst gap 0.0 bps.** The command's own gate says the same (`moves_not_as_stored 0`).
- **No way out moved earlier: 520 moved, 520 later.** So both lots by hand are later ones, neither is in the note's table:

| lot | fill | way out, old / new | best / worst, bps: old column | mended | mine from the prints |
|---|---|---|---|---|---|
| IDOLUSDT long, 21.11 22:25:32.105 UTC, 0.041445 | the 9th of the 105 prints of its ms | +4 / +8 ms | 299.0 / -266.4 | 319.7 / -327.2 | 319.7 (at +4 ms) / -327.2 (at +7 ms) |
| LUMIAUSDT long, 11.10 10:57:30.031 UTC, 0.148 | the 72nd of the 152 prints of its ms | +7 / +8 ms | 653.4 / -202.7 | 689.2 / -222.3 | 689.2 (at +7 ms) / -222.3 (the way out itself) |

## 2. The rewritten table: as the note says
- Cell 3404, four grids: 5 283 rows, 520 moved, **208 changed**, 0 of the 4 763 unmoved (byte for byte), 0 in any other column. The best move is larger in 51, the worst deeper in 184, never the other way. Largest change 500.0 bps of the best, 250.0 of the worst. All 520 equal my own count.
- `rr-lots.tsv`, `blow-orders.tsv`, `fills-parts.tsv`, `cells.tsv` are the same files. So $, fills and equity are untouched.
- Grid 0: 53 changed, 25 on the page, worst deeper in 21, best larger in 8.

## 3. «The page was right»: about the way out yes, about the moves no
Every trade of the four countings from the served `trades/index.json`, its costs taken out, against raw prints:
| | fixed 1x | fixed 2x | reinvested 1x | reinvested 2x |
|---|---|---|---|---|
| trades / moved | 409 / 42 | 409 / 42 | 410 / 42 | 412 / 42 |
| page off all prints of the ms fill .. **new** way out | 0 | 0 | 0 | 0 |
| page off the lot's own moves (the mended column) by over 2 cents | **71** | **76** | **76** | **78** |
| of these the best / the worst | 33 / 43 | 35 / 46 | 35 / 46 | 36 / 47 |
| by over 1 $ | 21 | 41 | 44 | 62 |
| largest, best / worst, $ | 3.03 / -2.59 | 6.06 / -5.19 | 12.14 / -9.82 | 63.65 / -53.60 |
| median best, page / the lot's own, $ | 9.48 / 9.31 | 18.49 / 18.22 | 22.50 / 22.21 | 77.55 / 76.86 |
| median worst, $ | -4.11 / -4.11 | -8.22 / -8.22 | -8.97 / -8.88 | -29.48 / -29.34 |

- The page's error goes one way: moves too large, at most 0.98 % of the trade's size for the best and 0.79 % for the worst. 54 of the 71 are trades whose way out never moved, so it is older than this branch.
- The page's own words are «самая большая прибыль, которая была по сделке до выхода». In AINUSDT (trade 246) it shows a best move of 329 bps; the lot had 231, the rest was traded before our fill in the same ms.
- Where: `wick_trades_export.py`, the block «the best / worst P&L of the position», `cd.prints(t_in, t_out)` takes whole ms.
- The note says that the two measures «differ on some lots»; it gives no count and heads the section «The page was right».

**What closes it, one of two:**
1. The exporter starts at the fill print and ends at the print of the way out (the rule of `life_moves`), `wk-step` is exported again; then this check gives 0 of 409.
2. The coordinator keeps the page's measure. Then the note says: «The page counts every print of the fill's and the way out's ms: in 71 of the 409 trades it shows a move the lot itself did not have, up to 3 $ of 500; medians 9.48 against 9.31 and -4.11 against -4.11», and the heading becomes «The page already ends at the new way out».

The code, the table and the scripts need no change either way.

## 4. The rest
- The other books of the page (`wk-line4`, `wk-macd-*`) come from the same exporter block; mending one run alone makes it unlike them. Not counted there.
- **May the two old directories go? Yes, both:** `/data/pages/ml/data/runs/wk-step.pre-one-clock` (16 MB) and `/data/tk1125/one-clock/site/code` (6.6 MB). No page (`*.html`), no list in `data/*.json` or `wk-step` and no link there names them; the server holds no file of them open and serves only its own folder. With the first the way back to the old book goes. The second is laid down again by every export; `hand.py` and `page_moves.py` need it only as a path to the tape reader. If way 1 is taken, better after the new export. Nothing was deleted.
- `page_moves.py` compares with whole ms, so it could not see the 71.
- Merge with master 2416e00c4: clean.

## 5. Not checked
The page in a browser; the other books; `rr-lots.tsv`'s `mfe_r` / `mae_r`, which the note names as left at the old way out.

## 6. Delta: 2d3e337a7, then 8db035dbc576419fae1f3b07a0bd69aae4a6efe5
**Verdict: LAND.** The page's moves are now the trade's own.
Scope vs owner words: «в анализе используй мпп и мпу тоже» - on `wk-step` they can be used. «а мпу тут авг или минимальный» - per trade it is the deepest point, from the fill print to the way-out print, after fees; the page's lines «медиана» and «хуже всех» are the median and the deepest over trades.
Speed first: 181 coin-days in four parts, the longest 58 s; no engine, no export, no build.

- **My own recount of the served index from raw prints: 0 off** in 409 / 409 / 410 / 412 trades and in the trade list, largest gap 0.01 $. The same script on the kept copy gives 71 / 76 / 76 / 78.
- The exporter's `life_span` is the rule of `life_moves`; its three tests pass. From 0 at the entry price: one trade (324, CROSSUSDT) so shows a larger best move than before, by 0.12 $ in fixed 1x. All others got smaller or stayed.
- **Nothing else moved.** 415 files as served against `wk-step.pre-moves`: all but `trades/index.json` equal byte for byte. In it only `mfe`, `mae` (78 rows) and the version differ. $ 942.30 / 1 773.72 / 2 200.44 / 5 736.39, won 230 / 230 / 231 / 228, as before. No tick file and no `index.html` was written. Median best 9.48 -> 9.31 $, median worst -4.11 $ as before (fixed 1x).
- **The four older sets are offered without a word.** The list «Какая книга сделок» holds «4 мс», «Текущая», «Новый импульс», «Плюс ведём», the hint says «которая была по сделке до выхода» for every set, and no text of the four says otherwise. Recounted by my own reader: «4 мс» 62 of 367 off, as the note says, up to 3.03 $, median best 8.72 against 8.62, worst the same. The three `wk-macd-*` were not recounted.
- **The cheapest honest fix:** no export. `moves_books.py` already counts the right two numbers for every one of these trades; let it write them into the four `trades/index.json` (0.1 - 1.3 MB each) with a new `v`, as `wk-step`'s swap changed that file alone. Until then one clause in the page's two hints: «в книгах «4 мс», «Текущая», «Новый импульс», «Плюс ведём» считано по целым миллисекундам: завышено у 62 из 367, 544 из 4 767, 483 из 3 908 и 438 из 3 908 сделок».
- The merge 8db035dbc: against 2d3e337a7 only master's files and the card; against master only the branch's own 12 files. Items 33, 34, 36, 37, 38, 40, 41 stand in order, no conflict mark. `kb.py check` 0 errors.

Texts, not blocking:
1. Note, the table of three trades: FIGHTUSDT short shows -2.71 on the page now, not -2.98. The other two stand.
2. Note, first paragraph, «prints of the fill's ms traded before the fill counted as the trade's»: add «, and so did prints of the way out's ms after our own».
3. `tk1125-verifier-2026-12-24-site-one-clock.md` on master still says «15 of the 409 trades» of the page; the corrected file is on `t3/tk1125-behind-verify`, please bring it with this record.

May go now: `wk-step.pre-one-clock` and `one-clock/site/code` (section 4). `wk-step.pre-moves` is the way back of this swap.
