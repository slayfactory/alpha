# The bot's page «Бот» (TK-1129)

Live: `http://5.231.25.224:8090/bot.html`; a new version is staged first at `/stage-bot/bot.html`.

Since `fa96d8ee0` (owner: «С дашборда воду прибери»; live, way back `/data/pages/ml/bot.html.pre-lean`) the page has no paragraph on percents, no empty sections and no starts and stops of a run without money among the alarms, a trade's exit time and commission are in its row's title, and a compared day is one row «День / Слушал / Совпало заявок / Бот, до комиссии / Бектест, до комиссии», its $ of the common trades only, «Бектест» the engine's own rows (`engine.tsv`; no file of the day holds $ after commission); with money the first line shows no account sum.

## How it runs

| what | where |
|---|---|
| reader | `looks/botpage` (`alpha-botpage`): a run folder -> one JSON; tests `looks/botpage/src/tests.rs` |
| unit on srv | `bot-page` (`tools/p42/tk1129/page/bot-page.service`, enabled): nice 10, CPUWeight 50, MemoryMax 1G |
| its folder | `/root/bot-page/`: binary, `run/` (pulled from Tokyo by `bot-read`, read only), `cmp/` |
| JSON | `/data/pages/ml/data/bot-run/{dry,tokyo,live}.json`, written by rename |
| page | `tools/p42/tk1129/page/bot.html`; stage / publish / way back: `stage.sh` |

Sources: «без денег» = `/root/tk1129-dry` (500 $), «без денег, Токио» = Tokyo `run/dry` (500 $), «деньги» = Tokyo `run/live` (100 $).
Tokyo `drill/` and `leave/` are pulled and not shown. The bot's machine gets nothing installed.

- A round = two `rsync` side by side (2.4 - 2.8 s, measured) + reading the new lines + 1 s sleep: 3.7 s mean, 6.3 s longest of
  seven (measured); the page asks every 2 s. A fill is on the page ≈ 9 s after the bot wrote it at worst of these.
- Publish (after PUBLISH): `bash stage.sh <dir with bot.html> publish` on srv; the replaced files are kept as `.pre-tk1129`
  (`bot.html` there was the TK-855 mock-up).
- **Way back, one command:** `bash /root/tk1129-page-build/tools/p42/tk1129/page/stage.sh x back` (unit: `systemctl disable --now bot-page`).
- Another publication of `index.html` (the site's chain) must keep the link `<a href="bot.html">Бот</a>` and the phone layout
  (the `max-width:800px` block, the button «Настройки»): both are in
  `tools/p42/tk1125/macd_site/index.html` on this branch.
- A compared day is a step of the new-day chain (`tools/p42/tk1125/new-day/bot_day.sh`, run by `day.sh` beside the count when
  the bot has a record of the day): the day's own tables, `bot/replay/day.sh` for live and dry, then `page_link.sh <source> <OUT>
  <DATE> <run dir>` for each: `ln -s` into `/root/bot-page/cmp/<source>/<DATE>`, the day's `store` added to the reader's `--store`,
  the last two days' stores kept, the reader restarted (the unit before: `/root/bot-page/bot-page.service.pre-<DATE>-<time>`, one a change). Without
  the store a busy coin's chart waits on the exchange's pages (one MAGMAUSDT chart took 9 minutes on 2.01; with the day's store
  all nine of the day came in 4 s).
- A compared day is marked «предварительно» until a file `/root/bot-page/cmp/<source>/<DATE>.final` exists. Linked:
  `dry/2026-12-31` -> `/root/tk1129-gt/day31-cmp`; `dry/2027-01-01`, `live/2027-01-01` -> `/root/tk1129-day/<source>-2027-01-01`.
- A claimed hole of a record is proven only with `ARCHIVE=<dir of the coins' aggTrades CSV>` for `day.sh` (the chain does not fetch it).

## A trade's chart

Live since 1.01 18:33 GMT+4 (head `7acb5c4d3`, CI green; published on the coordinator's order, no verifier's reading of
this part yet). On `/bot.html` under «деньги» the 18:08:00 MAGMAUSDT trade opens with entry, stop, exit and its 17 ms close
up ([screenshot](chart-live-1440.png)); click to chart 250 – 333 ms (measured, Sofia). The reader's own requests: 9 a
minute = 180 weight, 7.5 % of 2 400 (measured); the whole srv address showed 480 – 543 then, other jobs included.

A click on a trade (or a link `bot.html#t=<name>`) opens it as the block «Сделки» does. The drawing code of `index.html` is
**copied** into `bot.html`, not shared: there it is bound to the books' own state (resting orders, MACD settings, the third
book's breaks), and `index.html` is republished by another chain.

- One file a trade, `data/bot-run/charts/<source>/<send ms>-<L|S>-<coin>.json`, made by the reader in its own thread: the
  prints of 60 s before the send to 180 s after the last sale, the MACD 12 / 104 / 42 on 0.25-s bars by the bot core's
  `alpha_bot::bars` (1 040 s of warm-up), both trades' marks, the differences, the holes (a jump of the aggregate ids).
- Prints: a tick store that holds the day (`--store`), else the public `aggTrades` asked from srv by `curl`, no key, one page
  of weight 20 in 6 s (200 a minute; measured 184 a minute on srv's address with the dry run beside, under a tenth of 2 400), 10 min let be after 429 / 418, kept in `--tape`, asked for once.
- A busy coin: MAGMAUSDT's whole window was 400 000 prints, 400 pages, ≈ 40 min at that pace. So the shown window is asked
  first (drawn after its first 20 pages, ≈ 2 min) and the 1 040 s of warm-up after it; till then the chart says «MACD позже».
  The money's trades go before the others.
- A trade a few pixels wide on the chart is shown once more in a box, its milliseconds apart («крупно: 17 мс»).
- Publish of this part: binary to `/root/bot-page/`, the unit file, `stage.sh <dir> publish`; kept for the way back:
  `/data/pages/ml/bot.html.pre-chart`, `/root/bot-page/alpha-botpage.pre-chart`, `/root/bot-page/bot-page.service.pre-chart`
  (copy the three back, `systemctl daemon-reload && systemctl restart bot-page`).
- The backtest's trades the bot does not have open from the compared day's row. Before the comparison the bot's trade alone
  and «бектест будет после архива дня»; when `cmp/<source>/<DATE>` is linked the same file gets both, no hand work.
- Each result is % of its own order, before commission.

- The backtest's exits are named on the chart («тейк», «стоп», «по цвету»): its rows name none, so the prints before the last part are
  the take's, the last one a stop where the stored lot was part limit, else as the bot's core sold the same lot. A live lot's own stop on the
  exchange is «свой стоп». A trade with no twin says why in one Russian phrase, no word of the comparison beside it.
- The real day: `ln -s <day.sh's OUT> /root/bot-page/cmp/live/<DATE>`.

## How the numbers are counted

- A trade = a lot closed whole; its $ = the sum of its rows' `usd` (fees in); fee = result by prices − that. Wins `> 0`,
  losses `< 0`, risk/reward = mean win / mean loss (the site page's `stats`); the fall over closed trades in the order of
  closing by `sitecount::count::falls`, as a share of the money at the run's start.
- «Сегодня» and the clock are GMT+4; the bot's files are cut by UTC days.
- The stop = `stop_order_px(first fill, stop_share(reference, extreme), tick)` of the bot's core on its own note of the blow.
- Beside the backtest: sends as `live.txt` «live vs replay» says; $ of both sides by the prices of the rows (`bot.tsv` carries
  none), without fees. The sends' count is against the replay of the bot's core; the $ shown against the engine's rows (+15.94 $ for the 8 common fills of 31.12, the replay's +18.50 $).

## What it does not show

- The exchange's balance and funding: «на счету» = the start + the bot's own closed coins.
- The safety program, the resting 10 % stop, `drill/` and `leave/`.
- Without money a restart loses the open lots: «оборвана перезапуском», no result counted for the open coins.
- A stop for a lot whose note of the blow is not in the events (a restart's find): «—».

## Checks (1.01.2027)

- The first day: the page's 8 common fills give +20.87 $ (bot) and +18.50 $ (backtest), as `day-2026-12-31.md`.
- `shot.js` on Sofia, 1440 and 390, three sources, made states by the reader itself (`cases.sh`: the made exchange's
  `leave/` rows, open position with a half line, empty day, 130 trades, dead pull, no `live/`, stale file, server down):
  74 checks (head `9f2827874`, before the charts and the phone layout), 0 failed, 0 page errors.
- `same.js`: the live page and the staged one, four books x (сделки, эквити) — the text under the head is equal in 8 of 8;
  `index.html` differs from the live one by one line. That was before the phone layout (`7b6af10cd`), which changes only what stands
  where under 800 px and the chart's labels under 700 px.

![390, open positions (made)](page-390-open.png)
![1440, the reader stopped (made)](page-1440-stale.png)
