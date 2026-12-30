# Site :8090 (TK-1125, В-362)

Owner words: «почему двек таблицы с тоталами и они разные? зачем две вообще одну можно сделать» · «почему для месяцев нет деления на лонг шорт?» · «внешка пока еще выглядит как ии слоп» · «переделай полностью сайт, мне он весь не нравится. всё» · «надо более аскетично сделать» · «выходить должны были на сломе тренда красной зоны» · «я думаю что должно быть 2 листа. 1 вот графики с микроскопическим подходом и понятными рузельтатами сделок с шарпом винрейтом просадкой, мпу мпп. и второй лист с эквити и тоже метриками» · «почему не могу раздвигать график до атомов?».

`index.html` and its font (`rc-cyr.woff2`, `rc-lat.woff2`: Roboto Condensed, the Google Fonts subsets), no build, follows the system theme, two sheets in the hash. Times are GMT+4; the period line is read from the index (`lo`, `hi`, `margin`).

- `#deals` (a trade: `#deals/<SYM>/<open_ms>`): trade list (a click on a column head sorts, filter, coin box) with the statistics of the filtered trades under it, tick chart, his grade and note per trade (kept in his browser, `localStorage` `macd-marks`; «Скопировать» gives them as text). Arrows step through trades, 1 / 2 / 3 grade.
- `#equity`: realised equity (all / long / short) and drawdown by close time, one table under it: the period and every month, each as all / long / short; a click opens the trade.
- `#trades...`, `#equity/...`, `#bot...`, `#funnel...`, `#features...`, `#config...`, `#ctor...` still go to `old.html`.

Chart: the wheel zooms time from the whole tape down to a 1 ms window (prints of one ms are spread evenly in tape order); over the price axis or with Shift it zooms price; drag pans both ways; double click = the whole trade, on the price axis = price by the visible tape. «Вся сделка», «Вход», «Выход». Crowded: a dim min..max band per pixel; else a step line with prints coloured by aggressor and sized by $. Our orders: buys blue, sells magenta. Dashed lines: the MACD colour change and the exit. «Калман» (off by default) and «Лимитки» (on) draw the trade file's top-level `kalman` and `limits` keys and are remembered (`macd-show`); without the keys nothing is drawn. Owner: «я понимаю что калман в целом пока что не нужен но вдруг найдётся применение».

Definitions (the `<script id="pure">` block): a trade = a position of the index's `episodes`; Sharpe = mean / sample sd of the daily net over all calendar days (UTC, as the period) × √365, a day without trades = 0; drawdown = realised, by close order, from zero; the largest / worst one is shown with the % of the same trade; МПП / МПУ of a position = sum of its lots' `mfe` / `mae` (after fees; the lots' extremes may be at different moments), % of the lots' $.

## The numbered books (В-386, В-387)

Owner: «на сайт это выкладывай. делай каждый месяц отдельно и все вместе. реинвест и без. выбор плеча от 1 до 2 с шагом 0.1» · «меня интересует всегда просадка и риск ревард».

- Each version is the one before plus one change and keeps its number: «1 · база» (= «Мелкий шаг»), «2 · + лимитка у края», «3 · + лонг на стоячей», «4 · + меньше риска и лимитка на стопе». The line under the choice says what the version adds. The metrics start with the largest fall and risk/reward.
- A numbered book (`data/runs/wk-v<n>`) is counted by setting in Rust, in the page itself (В-393): `looks/sitecount` built to wasm (`sitecount.wasm`, `../site-sets/wasm.sh`) on the book's feed `data/runs/wk-v<n>/feed.tsv.gz`, which `alpha-look assembly --site <n>...` writes; no stored sets. Exits are priced through the stored book at any size.
- srv: `../site-sets/srv.sh walk | count <n>... | export <n>` (`/data/tk1125/assembly/site/`); December to the 25th: `../site-sets/week.sh`. Page before the settings: `index.html.pre-sets`. The headless look: `../site-sets/shot.js` (Sofia).

## Five books

Since TK-1128 `book flight` is not in the tree: every `line4.sh lots` / `febjul.sh lots` rebuild below needs the pinned binary on srv (`$BIN` in `line4.sh`) or a build of the tag `archive/before-clean-2026-12-30`. The daily chain only links these books.

Owner (22.12.2026): «выгрузи пока сделки на сайт и эквити» · «просадки нет. почему метрики не написал основные?». The fourth book «4 мс» is first and the default (`localStorage` `macd-book2`), a line under the header says what it is, the equity sheet has the period's numbers above the chart.

A switch in the header, for both sheets, kept in `localStorage` `macd-book2`; it is not in the address and does not change the keys of his grades (`book|sym|open_ms|side`, so every book has its own). Switching keeps the trade open (same coin and `open_ms`), else the nearest in time of that coin. Owner: «я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть» · «запрещено пользоваться пересидкой как взломом системы» · «таймер мне совсем не нравится».

| button | directory | engine cell | what |
|---|---|---|---|
| «Мелкий шаг» (default, first) | `wk-step` | 3404 = 1504 with the stop not sent before the news of the fill (4 ms, H-536); passes and readings `/data/tk1125/one-clock/` (`../one-clock/run.sh`, `../lev2/read.sh`); `kb/task/TK-1125/site-one-clock.md` | the entry and exit of «4 мс» on every contract with a price step under 0.01 %; switches «Реинвест» да / нет and «Плечо» 1 / 2 (default да, 1): four countings in `index.pairs`, kept in the browser and the hash (`~r1`), one set of tick and trade files. `kb/task/TK-1125/leverage-2.md` |
| «Меньше риска» (live since 27.12.2026; the page before it: `index.html.pre-risk`) | `wk-risk`; setting «тейк на половину: нет» = `wk-risk-ls` | 3405 (1 s life) with the size by the book, and the take of half at +2.5 % (H-601, `kb/task/TK-1125/risk-set.md`) | lots by `alpha-look risk-set --stage site` (`../risk-set/site.sh`), grid 0, 1.10 - 25.12, four countings. Going live: `cp -p index.html index.html.pre-risk && cp next.html index.html` on srv (back: copy the backup over), and `macd_site/index.html` in git takes `next.html` in the same step |
| «4 мс» | `wk-line4` | 504 `5pc-4-nwhole-engine-bx2` of the wait run (`/data/tk1125/line-wait/`) | blow of 5 % and more in 1 s, bounce 2 %, the end of that millisecond (`br=w`), one post-only limit at the extreme, no cancel at a new extreme, taken back at the end of the wave (`bl=w`, rule P on 6 / 52 / 21); a rejected send is sent again, 4 / 4 ms, stop a quarter of the blow, exit P MACD 12 / 104 / 42; one 500 $ deposit, grid 0 of 4, exit at the real book |
| «Текущая» | `wk-macd-p` | 3007 | exit at the 6 / 52 / 21 break (rule P) |
| «Новый импульс» | `wk-macd-n` | 4220 | the same exit for all, re-entry only on a new impulse |
| «Плюс ведём» | `wk-macd-s` | 4224 | as 4220, but at the 6 / 52 / 21 break a position in plus is led on until the first weaker bar of the order-flow MACD 16 / 64 / 21 (any colour), or leaves earlier at the first bar close at or below zero; in minus it leaves at the break |

On the chart the grey dashed lines are the first 6 / 52 / 21 colour change after the entry and the real exit. The third book also draws «слом 6 / 52 / 21» (orange): the engine's own time of the break (`data/runs/wk-macd-s/breaks.json`); the colour change is not the break, it comes before it. A led position also has a second orange line at what closed it: «слом потока 16 / 64 / 21», «возврат в ноль» or «стоп». The gear counts a price MACD only, so 16 / 64 / 21 there is not that flow MACD.

Rebuild the two new books (cells and gate reference: srv `/data/tk1125/state-exit/`; own root `/data/tk1125/retune-site-books`; one engine pass at 4 threads, tick files already on the page are not written again): `bash tools/p42/tk1125/macd_site/books.sh dump` (engine + gate: every lot equal to the stored pass), `export` (trade files, `volumes.json`, missing tick files), `check` (indexes against the stored cells).

«4 мс», what differs: one row = one lot (no side of this book has a position of two lots; longs and shorts number their positions apart, so a number is read with its side), % of 500 $ is shown for this book only (500 $ is its deposit, in the three others one limit), its $ and size are the reader's (`book flight --lots`, the size of a lot varies, МПП / МПУ % are of it); the gear's default is 12 / 104 / 42 (kept apart, `macd-set4`). The chart draws the order's life from the trade file's `line` key: sent, on the exchange 4 ms later, the extreme it stood at, the stop, the exit; the number of sends the exchange rejected before it stands above. The stored wait run keeps no MACD bars, no break moment and no log of the rejected sends: the MACD pane is counted in the page from the ticks (the engine's rules), the grey line is the colour change (not the break), and the rejected sends are not marked on the tape. Sharpe on the page is by UTC days, the reader's by GMT+4 days.

Rebuild: `bash tools/p42/tk1125/macd_site/line4.sh lots` (the reader over the stored runs and walk; no engine run), `export`, `check` (index = the reader's grid-0 row). Before it the book was cell 403 (the robot that took its order back); the page before the four books: `index.html.pre-line4`, before this change `index.html.pre-whole`.

Rebuild «Мелкий шаг»: on srv `../one-clock/run.sh` then `../lev2/read.sh` (the command in `run.sh`'s head), keep `out/` and `x2/p0` in `/data/tk1125/one-clock/`, then `bash tools/p42/tk1125/macd_site/line4.sh lots step`, `export step` (adds `index.pairs` by `../lev2/pairs.py`), `check step` (each of the four against its reader's grid-0 row). Page before the switches: `index.html.pre-lev2`. Book before the one clock: `data/runs/wk-step.pre-one-clock` (cell 1504).

## February - July and the late trades

`kb/task/TK-1125/site-feb-jul.md`; live since 27.12.2026, the page before it: `index.html.pre-febjul`. «Мелкий шаг» and «Меньше риска» have a setting «месяцы: окт – дек / фев – июл»: `data/runs/<book>-fj` beside the first books, its own 500 $, never one curve over the closed August and September. February - July holds the fixed deposit at leverage 1 alone (the other buttons are off). A link to a trade opens its period. «Мелкий шаг» has the filter «поздние: все / без них / только они» for both sheets: late = the 2 % bounce more than 10 ms after the move's first print and the fill more than 14 ms after the order (`lag_b`, `lag_f` of the index, `late.py`, run by `line4.sh export step*`); the head line names both. A tick file is `data/book/<COIN>-<entry ms>.json` or `.json.gz` (the new ones; the page reads either).

Rebuild: `febjul.sh lots`, `line4.sh lots|export|check step-fj|risk-fj|riskls-fj` (`WICK_GZ=1 FLOOR=2 PROCS=3` for `export`), `febjul.sh install`; binaries `alpha-wickentry` and `alpha-look` into `/data/tk1125/site-fj/bin/` (`build-srv.sh`). One headless look: `febjul-shot.js` on Sofia.

## Data

The served book «Текущая»: the layer `data/runs/wk-macd-p/trades/` (rule P, 6 / 52 / 21, 0.25-s bars, stop 0.1 % after 10 s, taker exits +100 ms and 2 ticks, `fc=100`, phase 0, no LYNUSDT) and the tick files `data/book/`; the page computes no trade result, only sums, the excursions' sums and the first colour change after the entry. Layer: `R=/data/tk1125/retune-site-macd-p-ov LAYERS=mp bash tools/p42/tk1125/wick_trades_macd.sh export` (its dump was made with `OVERLAYS=`, empty); its cell row and `ref/book.tsv` (a separate pass of the same binary, `cmp/`) are in that directory.

Deploy: copy `index.html` and the two `.woff2` files to srv `/data/pages/ml/`. The old site is `/old.html`; backups `index.html.pre-macd-site`, `index.html.pre-books` (before the three books).

MACD gear (owner 22.12.2026: «игрушку - крутилку … чтобы я мог менять агрегацию макди как захочу и все периоды … в шестеренке у графика макди справа»): bar length and the three periods, a slider and a box each, kept in `localStorage` `macd-set`. At 0.25 s 6 / 52 / 21 the stored engine numbers are drawn; any other setting is counted in the page from the prints of the tick file (`macd` in the `pure` block, the engine's rules; the tape starts 5 minutes before the entry). Drawing only: the trade's exit and result stay those of the book. Check: at the book's setting the page's count equals the stored one on 60 715 bars of 121 trades.

Volume filter (owner 22.12.2026: «еще на сайт надо приделать фильтрацию монет по объёму суточному и часовому»): in the header, for both sheets; from / to in M$ for the 24 h and the 1 h that end at the last full minute before the first fill (so the blow itself is out), kept in `localStorage` `macd-vol`. The numbers are `data/runs/<book>/volumes.json` (`{ep: [24 h $, 1 h $]}`), built on srv by `PYTHONPATH=<code>/tk1125 python macd_site/volumes.py <trades/index.json> <out> [processes]`; rebuild it with every new index. No file = no filter on the page. The open trade's volume is shown in the row of the chart buttons.

Look: accepted by the owner on 22.12.2026 («мне очень сильно нравится что ты сделал на сайте! выглядит круто»). Keep it; new books go in the same style.
