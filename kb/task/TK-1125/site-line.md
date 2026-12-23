# TK-1125: the fourth book of the site :8090 («4 мс»)

Owner: «выгрузи пока сделки на сайт и эквити» · «так ну ты это считаешь лучшим вариантом на данный момент?» · «почему метрики не написал основные?»

23.12.2026: the book shows the robot the critic picked (`docs/research/reviews/tk1125-critic-2026-12-23-line-wait-reading.md` § 4, cell 504: it waits for the end of the bounce's millisecond and sends one post-only limit at the extreme, no cancel at a new extreme, taken back at the end of the wave, `bl=w`) in place of cell 403 (which took its order back at a new extreme). How it is built and what it draws: `tools/p42/tk1125/macd_site/README.md`; the page's text: `index.html` (`#what`).

Measured, real price, 500 $, 1 Oct - 18 Dec: grid 0 (the page) 367 trades, 187 won, +651.72 $, drawdown 38.88 $, Sharpe 8.41 (GMT+4 days, the critic's; the page shows 8.26 = the same net over UTC days), worst -17.53 $; long +421.25 $, short +230.48 $. Mean of four grids 365 trades, +659.90 $, long 410.03, short 249.87, drawdown 42.73 / 46.28 $, Sharpe 8.33: the critic's table. No verdict here.

Not on the chart (the stored run keeps none): the engine's MACD bars and break moment (the page counts MACD itself), the moments of the rejected sends (their number only).

## The fifth book «Мелкий шаг» (23.12.2026)

Owner: «выгрузи пока сделки на сайт и эквити» · «я вижу что фильтр монет с говенным шагом чето дал да?» · «назови это разными именами я путаюсь»

Entry «Терпеливый» (cell 1504) on «Весь рынок», the deposit only over price steps under 0.01 % of the order's price. The step is that of the UTC day before the blow (the day's own only on 1 October): the day's own step is read from the whole day's prints, also those after the blow (`tk1125-verifier-2026-12-23-all-coins.md` § 1). Exit at our own side's price. The reader got two options for it (`book flight --lots-own`, `--lots-step-under` with `--lots-ticks`), with a four-grid row in `grids.tsv`; no engine run.

Measured, own-side price, one 500 $ deposit, 1 Oct - 18 Dec: grid 0 (the page) 409 trades, 234 won, +994.86 $, drawdown 52.41 $, Sharpe 10.55 (GMT+4 days; the page shows 10.37 = the same net over UTC days), worst -17.53 $; long +542.54 $, short +452.32 $. Mean of four grids 406.25 trades, +1 000.67 $, drawdown 52.41 $: the verifier's 1 001 $ / 406 / 52. The border was found on these same days: not proven.

Not on the same price as «4 мс»: that book's exit is capped at the last print (`real`), this one at our own side's (`cut_own`, stricter). 2 of the 409 trades have no full day of tape for the volume filter.

Repairs after the verifier's LAND of 9ae0acb3b (`tk1125-verifier-2026-12-23-site-step.md`), texts only, no stored sum changed: the two CTUSDT trades of 1 October (11:45:03, 11:45:05) carried no charge (volume not known: the five walked lots of that band have no gap) and now say so; at the charge of the other three exits without a book (93 - 136 bps) the book is 986 - 989 $, not 1 001 $. The tab states the unfiltered set («Весь рынок», four grids, own side, the reader's charge): 1 360 $, 1 139 trades, drawdown 156 $ (the verifier's 1 354 $ is with one flat charge). The tab «4 мс» says its exit is at the last print, 602 $ at our own side's.
