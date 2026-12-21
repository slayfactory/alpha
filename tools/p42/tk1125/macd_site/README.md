# Site :8090, rebuilt 22.12.2026 (TK-1125)

Owner words: «переделай полностью сайт, мне он весь не нравится. всё» · «мы сейчас изучаем ТОЛЬКО макди стратегию с импульсами».

One file, `index.html`, no build. One screen: total and equity curve (a click selects a trade), trade list, tick chart with the engine's MACD histogram, his grade and note per trade (kept in his browser, «Скопировать заметки» gives them as text).
Data: the stored layers `data/runs/wk-macd-{c2,c4,stop,off}/trades/` and the tick files `data/book/`; the page computes no result, only sums, filters, best / worst price between entry and exit, and the first colour change after the entry.
Months are by the close time in GMT+4 (November 2 132 $, December 1 238 $ on C2; the engine's UTC blocks give 1 996 / 1 375 $).
Deploy: copy `index.html` to srv `/data/pages/ml/index.html`. The old site is `/old.html` (old `#trades/...` links go there); backup `index.html.pre-macd-site`.
