# Site :8090 (TK-1125, В-362)

Owner words: «почему двек таблицы с тоталами и они разные? зачем две вообще одну можно сделать» · «почему для месяцев нет деления на лонг шорт?» · «внешка пока еще выглядит как ии слоп» · «переделай полностью сайт, мне он весь не нравится. всё» · «надо более аскетично сделать» · «выходить должны были на сломе тренда красной зоны» · «я думаю что должно быть 2 листа. 1 вот графики с микроскопическим подходом и понятными рузельтатами сделок с шарпом винрейтом просадкой, мпу мпп. и второй лист с эквити и тоже метриками» · «почему не могу раздвигать график до атомов?».

`index.html` and its font (`rc-cyr.woff2`, `rc-lat.woff2`: Roboto Condensed, the Google Fonts subsets), no build, follows the system theme, two sheets in the hash. Times are GMT+4; the period line is read from the index (`lo`, `hi`, `margin`).

- `#deals` (a trade: `#deals/<SYM>/<open_ms>`): trade list (a click on a column head sorts, filter, coin box) with the statistics of the filtered trades under it, tick chart, his grade and note per trade (kept in his browser, `localStorage` `macd-marks`; «Скопировать» gives them as text). Arrows step through trades, 1 / 2 / 3 grade.
- `#equity`: realised equity (all / long / short) and drawdown by close time, one table under it: the period and every month, each as all / long / short; a click opens the trade.
- `#trades...`, `#equity/...`, `#bot...`, `#funnel...`, `#features...`, `#config...`, `#ctor...` still go to `old.html`.

Chart: the wheel zooms time from the whole tape down to a 1 ms window (prints of one ms are spread evenly in tape order); over the price axis or with Shift it zooms price; drag pans both ways; double click = the whole trade, on the price axis = price by the visible tape. «Вся сделка», «Вход», «Выход». Crowded: a dim min..max band per pixel; else a step line with prints coloured by aggressor and sized by $. Our orders: buys blue, sells magenta. Dashed lines: the MACD colour change and the exit. «Калман» (off by default) and «Лимитки» (on) draw the trade file's top-level `kalman` and `limits` keys and are remembered (`macd-show`); without the keys nothing is drawn. Owner: «я понимаю что калман в целом пока что не нужен но вдруг найдётся применение».

Definitions (the `<script id="pure">` block): a trade = a position of the index's `episodes`; Sharpe = mean / sample sd of the daily net over all calendar days (UTC, as the period) × √365, a day without trades = 0; drawdown = realised, by close order, from zero; the largest / worst one is shown with the % of the same trade; МПП / МПУ of a position = sum of its lots' `mfe` / `mae` (after fees; the lots' extremes may be at different moments), % of the lots' $.

Data: the one layer `data/runs/wk-macd-p/trades/` (rule P, 6 / 52 / 21, 0.25-s bars, stop 0.1 % after 10 s, taker exits +100 ms and 2 ticks, `fc=100`, phase 0, no LYNUSDT) and the tick files `data/book/`; the page computes no trade result, only sums, the excursions' sums and the first colour change after the entry. Layer: `R=/data/tk1125/retune-site-macd-p-ov LAYERS=mp bash tools/p42/tk1125/wick_trades_macd.sh export` (its dump was made with `OVERLAYS=`, empty); its cell row and `ref/book.tsv` (a separate pass of the same binary, `cmp/`) are in that directory.

Deploy: copy `index.html` and the two `.woff2` files to srv `/data/pages/ml/`. The old site is `/old.html`; backup `index.html.pre-macd-site`.

Look: accepted by the owner on 22.12.2026 («мне очень сильно нравится что ты сделал на сайте! выглядит круто»). Keep it; new books go in the same style.
