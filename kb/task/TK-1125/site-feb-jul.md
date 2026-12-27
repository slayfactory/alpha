# TK-1125: the trades of 1 February - 31 July on the site, and the late trades (27.12.2026)

Owner: «ну давай глянем палки. если дед энд то поштормим куда идти» · «на сайт сделки выведены новые?» · «зачемвкладки. просто настройки такие сделай» · «мне очень сильно нравится что ты сделал на сайте! выглядит круто» · «слабо пока понимаю но обнови и выведи сделки на сайт».

**Live** on `http://5.231.25.224:8090/` since 27.12.2026 (the page before it: `index.html.pre-febjul`; back: copy it over `index.html`). The same page in git: `tools/p42/tk1125/macd_site/index.html`.

## What is on the page

- Setting «месяцы: окт – дек / фев – июл» on «Мелкий шаг» and «Меньше риска» (take yes / no). February - July starts from its own 500 $; August and September stay closed.
- February - July is the **fixed 500 $ at leverage 1 alone**; «Реинвест: да» and «Плечо: 2» are off there. The stored passes of the look hold no run at `rd=1000` and no `fills-cap.tsv`, so those three countings need an engine pass (four grids, the engine took about 180 s a grid on these days).
- Filter «поздние: все / без них / только они» on «Мелкий шаг», both periods; the head line says «отскок через N мс, налив через M мс после заявки». Late = bounce more than 10 ms after the first print of the move **and** fill more than 14 ms after the order (`t_order_ms`).
- With «Реинвест: да» the period line names the largest order.
- Tick files of the new days: `data/book/<COIN>-<entry ms>.json.gz`, 1 123 files, 276 MB, the usual 5 minutes before the entry.

## Countings (grid 0, fine step; each equal to its reader's `grid0.tsv`: all / long / short, trades, $, wins, fall, worst)

| February - July, fixed 1x | trades | $ | fall, $ |
|---|---|---|---|
| «Мелкий шаг» | 1 120 | 2 222.83 | 68.06 |
| «Меньше риска», take | 823 | 2 026.81 | 53.45 |
| «Меньше риска», no take | 821 | 2 005.01 | 72.62 |

The step book's mean of four grids is 2 141.19 $ on 1 119.75 lots, the stored row of the look (`one-clock-live`, cell 3404, 2 141). The lots come from the stored passes and walks (`febjul.sh lots`); an exit without a book is charged from cell 1504's lots (`book flight --charge-cell 1504`). No engine run.

## The late filter

| «без них», mean of the four grids | $ | trades |
|---|---|---|
| February - July | 2 146.0 of 2 141.2 | 815.75 of 1 119.75 |
| 1.10 - 18.12, the page's reader | 910.5 of 948.9 | 301 of 406.25 |

The page shows grid 0 and does not deal the deposit again: February - July without them 2 201 $ on 817 of 1 120, only them +22 $ on 303. October - December was expected at about 906 of 954 (another reading of the same days, which charges an exit without a book differently).

## Checked

- Every file of `data/runs` and `index.html` byte-equal after the install (74 060 files). The one later change: `lag_b`, `lag_f` added to `wk-step/trades/index.json` (kept as `index.json.pre-late`), every other field equal (`late.py`).
- One headless look (`febjul-shot.js`, Sofia; srv has no browser) on the staged and the live page: both periods, a chart of a new trade, equity, each filter, a link to a February trade, no page error.
- Free on `/` after: 2.3 GB.

Not checked: no verifier has read this page; the February - July books are warm books only (as the look itself).
