# TK-1125 verifier: `t3/tk1125-site-line` @ 308f8ec9e, re-check of the RETURN (22.12.2026)

Head 308f8ec9e1f3d7ecd3cfafb12aafcdbfcef118da, only the difference since 63c12c488: 5 files, +91 -29. GC and Quality are green on it. The live page is byte for byte the branch's `index.html` (md5 08ad6f71). First record: `docs/research/reviews/tk1125-verifier-2026-12-22-site-line.md`. **Verdict: LAND.** No verdict on the money, that is the critic's.

Scope vs owner words: «выгрузи пока сделки на сайт и эквити» - 321 trades and the curve, every drawn stop is now the engine's.
Speed first: stored files and ticks, the replay of all 321 pictures 51 s; the live page driven by a browser on Sofia, no build, no engine.

| asked | result |
|---|---|
| 1. stops of rows 133 / 134 | 0.104947 / 0.121411 on the live page; the engine's 0.1049465 / 0.121411. The side is in both keys of `flight_lots.rs` (`Id`, `Pos`), with a test on these two trades |
| no other row changed | the index is the old one with another version number: with `v` = 1797966279 its md5 is the old 2c45b490b277da7ba508ae3bb6e4d34c. Drawn stops equal to the engine in 321 of 321 (319 before), in `lots.tsv` 1 276 of 1 276 over four grids. All 321 pictures replayed from the ticks again: blow, sends, dropped sends, fill, MACD break, exit equal in 321 |
| 2. «От 500 $» and % of the deposit | shown on «4 мс» only; absent from the table and the summary of «Текущая», «Новый импульс», «Плюс ведём» |
| 3. cancels and rejections | two chips: 171 cancelled on 153 trades, 66 rejected on 55; row 133 now says «снято до налива 0», «отклонено биржей 1». At most 4 sends a trade, the file keeps 8, so no count is cut |
| 4. the filter in the total | from 100 M$ a day: «+297 $ · 219 из 321, фильтр объёма» on both sheets and in the table's first row (mine 296.5 on 219); without the filter «Все сделки», +456 $ on 321 |
| his grades | the six `localStorage` keys and the grade key (`book, sym, open_ms, side`) unchanged; a grade and a note stored under the old key are shown on their trade, a new grade does not touch the others |

The three old indexes are byte-equal (8f5e0e16, 0f943f37, 7038fc83), no tick file is newer than 19:04 UTC. No error in the page's console.

**Order of landing.** `line-late` first: this branch carries its history up to 67c23d61f. No merge into this branch is needed: with 5f5cecf6e it merges without a conflict, the only file both sides touch is `book/mod.rs` (`--cap-own` in the arguments of `walk`, `--lots` in those of `flight`), and `flight_lots.rs` uses nothing the two later commits of `line-late` changed. The joined tree itself was not compiled by me.

Small, no reason to hold: with the volume filter and a coin or a selection on together, the line names the volume filter alone.

Not checked: the dark theme, a phone's width.

LAND t3/tk1125-site-line 308f8ec9e1f3d7ecd3cfafb12aafcdbfcef118da
