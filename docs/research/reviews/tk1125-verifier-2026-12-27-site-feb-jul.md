# TK-1125 verifier: February - July on the site, `t3/tk1125-site-feb-jul` @ 0c83b50f2a72cba104a961348daec92578f07fe9

**Verdict: LAND.** No real fault on the live page, no need for the way back. Every trade of the three new books equals my own count. One wrong number in the card's page (item 3), three small texts and two small habits of the page are left, all below.

Owner words: «слабо пока понимаю но обнови и выведи сделки на сайт» · «зачемвкладки. просто настройки такие сделай» · «мне очень сильно нравится что ты сделал на сайте! выглядит круто»

- Scope vs owner words: the trades are on the site, as a setting and not as new tabs; the look is unchanged. The filter «поздние» was not in his words; it is one more setting on one book.
- Speed first: no engine turn, no lock. My count of all three books 104 s on 2 threads, the late mark and the raw prints beside each other, 74 000 files hashed in 25 s, about 40 trades opened in a browser. Nothing on the live page or its folders was changed.

Own code and outputs: `kb/task/TK-1125/site-feb-jul-verify/` (`sfj.rs` = the count, built from the verifiers' two earlier readers; `look.js` = the browser look; `files.sh`).

## 1. The files: untouched but for what is said
- `index.html` and `next.html` in git, on srv and as served are the same bytes (md5 4acd35f46f47f3b2fd1deea8ccfdc4e8). `index.html.pre-febjul` is the page I read before (8af515567d04b33babf306dc83fb36d7).
- The hash list of 26 December, 20:50 UTC (made before this branch): of 73 767 files two differ, `index.html` and `wk-step/trades/index.json`. The other books and all old trades are byte-equal.
- `wk-step` index, field by field: 414 trades, `lag_b` and `lag_f` added, nothing else changed; the old one is kept and is the one I hashed before (e151350f).
- 20 021 old tick files, none changed since 23:00 UTC of 26 December. 1 123 new gzip files, 276 MB, none broken, no name in both forms.

## 2. The new books, lot for lot
From the look's stored fills, stops and walks, the raw prints and the warm books, by my own code: lots, the exit at our side's price, the charge, the fine step, the 500 $ rule, the size by the book, the take.

| grid 0, fixed 1x | trades | $ | fall, $ | page's trades I do not have | largest gap in $ of a trade |
|---|---|---|---|---|---|
| «Мелкий шаг» | 1 120 | 2 222.83 | 68.06 | 0 | 0 |
| «Меньше риска», take | 823 | 2 026.81 | 53.45 | 0 | 0 |
| «Меньше риска», no take | 821 | 2 005.01 | 72.62 | 0 | 0 |

- Coin, side, entry and exit ms, entry and exit price, size and deposit are equal in all of them. Four grids of the step book: 2 141.19 $ on 1 119.75, the look's row of cell 3404.
- **The charge comes from 1504.** 37 trades of the step book left without a book (28 in each of the other two). It matters: from 3404's own lots the band under 5 M$ a day would be charged 3 627 bps, from 1504's 118.
- Raw prints: in all 1 120 and 823 trades a print of the other side stands at or past the entry price in the entry ms, and there is a print in the exit ms.

## 3. The late trades
Joined by myself on coin, side and fill ms: 0 of 1 120 and 0 of 414 trades have other delays. Late: 303 and 107.

| four grids | all | without the late | only the late |
|---|---|---|---|
| February - July | 1 119.75 / 2 141.19 $ | 815.75 / 2 145.96 $ | 304.00 / -4.77 $ |
| 1.10 - 18.12 | 406.25 / **948.87 $** | 301.00 / 910.50 $ | 105.25 / 38.37 $ |

- **`site-feb-jul.md:30` says 947.9; it is 948.9** (the reader's `grids.tsv`: 948.8675).
- The 14 ms are counted from the order's arrival at the exchange (`t_order_ms`), not from the send as the brief says. Counted from the send: 814.75 / 2 158.44 $ and 300.00 / 904.60 $; one trade of each page moves. The page's words «после заявки» are fine.
- List, statistics and equity change alike: 817 / 2 201 $ and 303 / 22 $ (February - July), 304 / 917 $ and 107 / 37 $ (October - December, fixed 1x), each equal to my sums.

## 4. The settings
- **First opening:** October - December, «Мелкий шаг», reinvest yes, leverage 1: 412 trades, 2 264 $, as before.
- **February - July:** «Реинвест: да» and «Плечо: 2» are grey, do not press, and say «Для фев – июл не посчитано»; «нет» and «1» are lit; the $ are the fixed ones. Coming from reinvest or leverage 2 gives the same. No numbers of October - December, no empty table.
- **Change of months:** 8 trades there and back in both books: always a trade of the period on screen (the nearest one of the coin, else the first of the list). A link to a February trade opens February in a fresh browser, a name in Chinese letters too.
- An index that does not load: the message stands, the old period stays lit. A tick file that does not load: «Для этой сделки нет ленты тиков».
- The months table adds up to the total (2 223 $); trades closed after 20:00 UTC of 31 July are counted into July.

## 5. The charts
Six trades of «Мелкий шаг», four of «Меньше риска», one with a Chinese name, three old ones: the tape from 5 minutes before to 2 minutes after, entry, exit, stop, order's life and MACD are drawn, no error of the page. srv has no browser, so the look ran on Sofia (a folder of its own, removed). In a new trade the browser first asks for the plain file and gets a 404, then the gzip one: harmless.

## 6. Code, CI, cards
- `--charge-cell` and `--only-f1` do what they say; without them the way is the old one (read, not run again). The exporter's new settings keep the old values by default. No test covers any of it; the lot-for-lot count above does for this state.
- GC and Quality: success on 0c83b50f2. `kb.py check`: 0 errors. Trial merge onto origin/master 45f0342e4: clean.

## 7. To mend (none blocks)
1. `kb/task/TK-1125/site-feb-jul.md:30`: «910.5 of 947.9» -> «910.5 of 948.9».
2. `index.html`, `next.html`, title of `#late`: «в сумме такие сделки почти ничего не дают» holds for the fixed deposit and for reinvest at leverage 1 (-24 $ of 2 264), not at leverage 2 with reinvest: there they take away 656 $ of 6 013. Right words: «Палка отскочила позже 10 мс, и налили позже 14 мс после заявки. Без реинвеста такие сделки в сумме почти ничего не дают. Размеры остальных сделок фильтр не пересчитывает».
3. Title of `#months`: «август и сентябрь не открыты»: closed are August and 1 - 13 September (В-382). Right words: «августа и сентября здесь нет».
4. The chip «по модели» behind «ещё» is still there (my note of the last reading, В-381): «по цене ленты».
5. With a «поздние» filter on, a change of months can open a trade that the filter hides (KOMAUSDT with «только они»): `same()` looks in all trades of the period. Look in `view` first. The volume filter does the same and did before.
6. On February - July a press on «нет», which is already lit, turns reinvest off for October - December too. The page's own comment says the kept choice stays.

## Not checked
Safari; Sharpe and the medians of the new books; the look's own fills, stops and walks (read by the look's verifiers).
