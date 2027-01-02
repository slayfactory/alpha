# TK-1125: 1 January 2027

Owner words: «я сколько раз просил считать по вчера» · «и также мне кажется нужно совместить на одном графике бековую сделку и реальнуб» · «Все равно долго ускорь».

Branch `t3/tk1125-jan01`. Nothing is chosen on this day: it is closed, shown and compared only.

## The comparison with the live bot (before the site)

- Live (20 $ orders, listened from 12:20:34 UTC): 2 sends, both with a backtest twin at the same ms and price: MAGMAUSDT 14:08:00.790 (filled), PLAYUSDT 21:19:10.145 (not filled) on both sides. 1 backtest-only send, RIVERUSDT long 22:43:04: the bot's event says `sent: Err(Late)`.
- Dry (1 439 of 1 440 minutes, a restart at 02:26:13): 13 of the day's 15 backtest sends, 12 of 14 from 02:26:13; each with a twin. The 13th is MAGMAUSDT 00:03:20.690, before the restart.
- One table live | dry | backtest, refusals by reason: `kb/task/TK-1129/first-day.md`.
- The page: `bot-page.service` reads the day's tick store; all nine MAGMA / PLAY charts with both trades in 4 s (before: one chart 9 min on the exchange's pages). A chain step now (`new-day/page_link.sh`).

## Publish

Published after own checks (no verifier on this day's books). Way back: `new-day/back.sh 2027-01-01 2027-01-01` with `SRC`, `BUILD`, `PREV` of the run; the live set before: `box:offload-srv-2026-12-30/tk1125-site-before-2027-01-01.tar` (492 247 040 bytes, md5 `eb32506db88e3398116a56603ac77e67`, read back equal).

- `months.js`, headless Chrome on Sofia, staged and then live page: 288 month comparisons 0 different, 27 clicks 0 wrong, 160 random settings 0 different; live: 0 errors.
- `index.html` byte-equal to the page before (so the «Бот» link and the phone layout are the same); `sitecount.wasm` unchanged.

## Gates

- Archive: 515 of 515 files; tick store 515.
- Engine gate EQUAL, no new row under the cut; walk gate 12 960 rows before, 0 gone, 150 new; the quotes' walk equal.
- The page's counter against the reader: 7 722 rows, 0 different.
- Older days: the same lots; only the $ column changed (15 / 20 / 20 / 20 lines of v1 - v4; v4 one more column on 2 lines, as on 31.12), +0.08 / +0.08 / +0.09 / +0.04 $. Why they move: a lot with no exit book pays the mean of the worst quarter of a range, and the range grew by a day; each new day moves them again.
- Vendor quotes of 1.01: 18 coins with an order or a lot, 0 hours missing.

## Quiet list through 1.01

`kb/task/TK-1129/quiet-2027-01-01.txt` (srv `/root/tk1129-day/quiet-2027-01-01.txt`), `sum=12ea117c61bd80b3`, `from=2026-02-06`. The same 30 names as through 31.12: none came, none went. The sum differs by the header's dates. Not sent to Tokyo.

## Wall time by step (srv, UTC 2.01)

Archive complete 07:07:49, both comparisons done 08:24:19 (76 min), staged 09:11:13 (2 h 3 min; 31.12: 61 min).

| step | s |
|---|---|
| data | 123 |
| list | 292 |
| engine | 583 |
| gate, merge | 3, 3 |
| walk (bars beside) | 139 (47) |
| count | 2 033 |
| versions 1 - 4, held until count ended | 1 814 |
| read | 38 |
| export | 707 |
| quiet | 28 |
| stage | 73 |
| quick tables for the comparison, beside count | 2 376: engine 965, warm 1 012, walk 777, quotes 83, dump 319 |

- `count` and `versions` together reach 21.5 of the unit's 22 GiB, so `versions` was held. `day.sh` now runs it after STAGED when a bot record of the day exists; the comparison runs beside `count` in its place (`new-day/bot_day.sh`). Not measured on a whole run.

## Repaired at the turn of the year

- `ids_root` (`days.sh`): the old context had no months after December, the coin list stopped on it.
- `ctx_db.py`: named October - December 2026 only, so January had no context and the engine stopped. Now in the repo with a test.
- `daily.py`: its limit of days ran out on 7.01.

## The next break: the night 31.01 - 1.02.2027

A blow in a month's last 11 minutes gets no window (`blow-list --tail-s` 660: the block's list does not read into the next month), and no later run brings it back: 4 such on 30.11 (EVAAUSDT twice, RIVERUSDT, SWARMSUSDT), and 4 windows cut at 23:59:59 on 31.10. The chain's gate line now prints the count per month (`blows without a window`). The cure is in the card's Next.

## Versions 1 - 4 (the page's counter, launch brake, four grids / 4)

Cells: largest fall % of 500 $ / risk-reward / $ / lots.

| version | all 1.02 - 1.01 | long | short | 1.01 alone (all) |
|---|---|---|---|---|
| 1 | 10.31 / 1.49 / 2 430 / 2220 | 11.49 / 1.56 / 1 239 / 1050 | 15.61 / 1.43 / 1 191 / 1170 | 0.66 / 1.60 / 9 / 11 |
| 2 | 10.30 / 1.58 / 3 576 / 2399 | 10.19 / 1.64 / 1 675 / 1118 | 14.66 / 1.54 / 1 900 / 1280 | 0.68 / 2.21 / 12 / 12 |
| 3 | 10.39 / 1.63 / 5 821 / 3065 | 10.08 / 1.68 / 3 817 / 1798 | 13.08 / 1.55 / 2 004 / 1267 | 0.82 / 1.61 / 14 / 19 |
| 4 | 7.74 / 2.00 / 7 238 / 2657 | 7.49 / 2.01 / 4 772 / 1594 | 6.56 / 1.97 / 2 466 / 1062 | 1.76 / 2.48 / 58 / 18 |

## The table for the owner: version 4 | C | B

500 $ fixed at 1x, road 4 ms, judged at the send, every sent order holds its room and coin (`alpha-rows`). Cells: **largest fall % of 500 $ / risk-reward / $ / lots a grid**.

| 1 January (UTC day) | version 4 | C | B |
|---|---|---|---|
| all | 1.67 / 2.07 / 33 / 9 | 1.47 / 1.61 / 34 / 18 | 1.47 / 1.48 / 44 / 21 |
| long | 0.43 / 3.49 / 35 / 6 | 0.68 / 2.12 / 33 / 10 | 0.68 / 1.97 / 41 / 12 |
| short | 1.67 / 1.44 / -2 / 3 | 2.86 / 1.14 / 2 / 8 | 2.52 / 1.01 / 4 / 9 |
| sends at 4 ms | 15 (9 fills, grid 0; the bot comparison's engine rows) | not counted | not counted |

| 1.02 - 1.01 | version 4 | C | B |
|---|---|---|---|
| all | 7.17 / 2.01 / 7 191 / 2622 | 7.27 / 1.85 / 11 945 / 5451 | 7.83 / 1.86 / 12 666 / 5940 |
| long | 6.96 / 2.02 / 4 740 / 1564 | 7.16 / 1.85 / 8 296 / 3463 | 7.81 / 1.86 / 8 734 / 3763 |
| short | 7.08 / 1.96 / 2 451 / 1057 | 8.16 / 1.84 / 3 649 / 1988 | 7.92 / 1.84 / 3 933 / 2178 |

- Sends of C and B per day: no program prints them (`sends.log` gives 3 280 orders of the stick cells over 19.12 - 1.01 before room and coin are held).
- The page's «1.01» goes by GMT+4 (from 31.12 20:00 UTC), so its version 4 reads 58 $ / 18 lots against 33 $ / 9 here.
- A = C with `beside=room`, year all 8.70 / 1.87 / 13 155 / 5986.
- Rows wall (srv): engine 1 333 s, reader and sends 2 660 s, `alpha-rows` 202 s. Engine gate of the rows run: EQUAL.
