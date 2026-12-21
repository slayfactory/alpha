# Site :8090 (TK-1125, В-362)

Owner words: «переделай полностью сайт, мне он весь не нравится. всё» · «надо более аскетично сделать» · «выходить должны были на сломе тренда красной зоны».

One file, `index.html`, no build, system font, follows the system theme. Total and equity curve (a click selects a trade), trade list (one filter, one coin box), tick chart with the engine's MACD histogram, his grade and note per trade (kept in his browser, «Скопировать» gives them as text). Arrows step through trades, 1 / 2 / 3 grade, the wheel zooms, a double click shows the whole trade.
Two dashed lines: the colour change (the middle) and the exit.
Data: the one layer `data/runs/wk-macd-p/trades/` (rule P, 6 / 52 / 21, 0.25-s bars, stop 0.1 % after 10 s, taker exits +100 ms and 2 ticks, `fc=100`, phase 0, no LYNUSDT) and the tick files `data/book/`; the page computes no result, only sums and the first colour change after the entry. Layer: `R=/data/tk1125/retune-site-macd-p LAYERS=mp bash tools/p42/tk1125/wick_trades_macd.sh export`; its cell row and `ref/book.tsv` (a separate pass of the same binary, `cmp/`) are in that directory.
Deploy: copy `index.html` to srv `/data/pages/ml/index.html`. The old site is `/old.html` (old `#trades/...` links go there); backup `index.html.pre-macd-site`.
