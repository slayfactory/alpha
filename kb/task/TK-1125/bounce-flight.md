# TK-1125 / H-582: a smaller bounce so that the order already stands at the second hit (seen days 1 Oct - 18 Dec 2026)

**At 8, 12 and 20 ms of flight no smaller bounce beats live's 2 % (at 8 ms, fine step, % of the 500 $ deposit: 2 % = 105, 1 % = 87, 1.5 % = 85, 0.5 % = 64; every contract 157 / 70 / 108 / -23). At 2 ms 1.5 % is ahead by 21 points (319 against 297, band [-8; +50], every contract +34 [-14; +87]) and at 4 ms by 11 [-15; +37] on the fine step only. The thesis is not seen. For the hit at the extreme where the 2 % order is sent the smaller bounce wins no time. At 8 ms the 1 % order does fill 498 blows a grid that the 2 % order never fills (every contract). Fine step: 132 new lots bring +43 %, and 62 shared lots filled at an earlier extreme cost 52 (-42 against +10).**

**The 2 ms rows are the engine's, for an order that stands 2 ms after the print every time.** 173 of the 457 lots are hit in the first ms after that (155 of 297 %). With the 301 crowded blows (1 000 prints and more in the 24 ms before the send) at 8 ms and the rest at 2 the 2 % row is 199 against 191 % at 4 ms (+8 [-74; +96]; verifier, `docs/research/reviews/tk1125-verifier-2026-12-26-bounce-flight.md`), as in `delay-curve.md`; with the crowded ones at 8 and the rest at 4 it is 120.

Rows on seen days: a candidate at most, never a proof; no row is chosen.

Owner: «так давай заново. мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «сначала мвп собирай».

| flight ms | best bounce, fine step | % (2 % bounce) | best bounce, every contract | % (2 % bounce) |
|---|---|---|---|---|
| 2 | 1.5 % | 319 (297) | 1.5 % | 533 (499) |
| 4 | 1.5 % | 202 (191) | 2 % | 253 |
| 8 | 2 % | 105 | 2 % | 157 |
| 12 | 2 % | 79 | 2 % | 72 |
| 20 | 3 % | 55.4 (54.9) | 2 % | 45 |

## Why (mine)
- **No time is won.** The 1 % print and the 2 % print are in the same millisecond in 61 of 100 blows (median lead 0 ms). Of 100 blows hit again the order is in time at 8 ms: 1 % bounce 57.8, 2 % bounce 57.7.
- **The earlier order fills at a worse place of the same stick.** 8 ms, fine step, 1 %: the 354 episodes both rows hold earn 44 R where the 2 % bounce earns 91 R; 132 new lots earn 43 R, 9 lost ones 14 R. Every contract: 1 034 shared episodes -23 R against 125 R; 483 new lots 94 R.
- More lots, more stops: every contract, 8 ms, 1 517 lots against 1 072; stopped within 1 s of the fill 466 against 308.

## Item 1: the blind count (no $, no R; `bounce-flight/lead.md`, `looks/src/bouncelead/`)
3 639 blows of cell 1504 (the same in all four grids). Gate: the reader's first 2 % print is the engine's `t_bounce_ms` in 3 083 of 3 087 orders never refused.
- Same millisecond as the 2 % print, same extreme: 0.5 % 59, 1 % 61, 1.5 % 65 of 100 (fine step 59 / 60 / 64). Median lead 0 ms; p75 144 / 98 / 33 ms. Under 80, so the full grid ran.
- Print to the second hit, median: 175 - 220 ms (fine step 3 ms), p25 1 ms.
- The first Z % print stands at an earlier extreme than the 2 % one in 30 / 24 / 13 of 100 live blows (0.5 / 1 / 1.5 %): the smaller order is sent into a stick that goes on.

## The row named before the engine turn (committed before the run)
**Bounce 1 % at 8 ms** (the brief's row). Prediction written after item 1 and before any money: it does not beat the 2 % bounce at 8 ms. It came out so: fine step 87 against 105 (-18 [-72; +31]; coin-days [-72; +35]), fall 16.6 against 10.3 %; every contract 70 against 157 (-87 [-205; +29]).

## Tables
All rows: `bounce-flight/tables.md` (25 cells x fine step / every contract: the columns of `life-flight.md`, the difference to the 2 % bounce with both bands, without the evening 23.10 19:55 - 24.10 01:30, without each row's three best coins, new / kept / lost).

Gates: cell 1504 equal to the stored run on all four grids; 2 % x 8 ms equal to H-536's cell 1808 lot for lot on all four; the live rows read 191 / 253 % at 4 ms and 105 / 157 % at 8 ms, as stored.

## Attack on the result
- **Without the evening** 23.10 19:55 - 24.10 01:30: the order of the rows stands. 8 ms, 2 % against 1 %: fine step 113 against 98 (-15 [-64; +31]), every contract 159 against 80 (-79). 2 ms, 1.5 %: +22 fine, +34 every contract.
- **Without each row's three best coins** (the 2 % row loses the same ones): 2 ms, 1.5 % falls to +11 [-15; +37] fine and +12 [-31; +59] every contract; 8 ms, 1 % is -19 [-69; +24] fine and -101 [-203; -13] every contract.
- **Concentration** (`bounce-flight/concentration.tsv`, $ on the deposit). 1 % at 8 ms, every contract: -436, of it IRYSUSDT -132, without that coin -304; the worst day (23 Oct) -119, without it -317. Months -168 / -55 / -213. Not one coin, day or month. On the fine step it is: IRYSUSDT -64 of -88 $, without it -24; and on blows refused in neither row 1 % is +15 [-34; +63] (verifier). There the 18 points are no measured lead of the 2 % bounce.
- **The one gain is narrow.** 1.5 % at 2 ms, fine step: +107 $, of it AINUSDT 51; the three best coins give 115, more than the whole. Every contract: +168, the three best 168. Months every contract -35 / +75 / +128.
- **Ten blows that moved most, print by print** (1 % at 8 ms, every contract; `bounce-flight/moved.md`): six gains where the earlier order is filled by a hit the 2 % order never got (DOSUSDT twice, WLFIUSDT, IRYSUSDT, TREEUSDT, AIAUSDT), three losses where it is filled inside a stick that still flies and is stopped (BTWUSDT: filled at 1.2862 at 11 ms, out at 27 ms, the 2 % order filled at 1.3411; IRYSUSDT; STARUSDT), one where only the 2 % row holds a lot (JCTUSDT). The big gains are few; the sum is carried by the shared episodes.
- **Trials:** 25 cells x 2 universes = 50 rows looked at; no band above is corrected for that.

## Not checked
- Our place in the exchange's queue and our real delay: order, stop, cancel and the refusal's news all take the same d in the model.
- The drawdown as one path's luck: no draws of the drawdown.
- A second order in the same blow after the early lot is out. With the 2 % order as that second one: 104 against 105 % fine, 95 against 157 every contract (verifier, 1 % at 8 ms, no new deposit account).
- Days are seen. No new day was read.

## Development paths
- **What works:** the new lots of a smaller bounce pay (8 ms: +0.33 R a lot on the fine step, +0.19 on every contract); 1.5 % at 2 ms is not behind.
- **Why the rest fails:** the price of the shared episodes. The order goes to an earlier extreme.
- **Next:** (a) keep the 2 % order and measure only the blows where no 2 % fill comes, as a second order with its own cap, chosen by nothing known later; (b) the hits that come within the flight cannot be caught by an order sent at a bounce: only an order already resting beyond the price can, which is the whole-stick branch (В-376); (c) 1.5 % x 2 ms on new days, as a row beside live, only if a line of 2 ms is real in the crowd (`feed-lateness.md`: the news alone takes 3.3 ms at the middle); (d) what tells the early fill (-52 on the fine step) from the new one (+43) at the send: how many extremes the blow has made, prints in the last ms; a blind count first.

## Code and outputs
Engine `alpha-wickentry-nr` 2f06fdbd (H-574's), `stop-news` and `walk` 5630afcf (H-574's), `book hold --granted` c2c17b17 (this branch), `stick-share` f1a0f103; readers `alpha-look bounce-lead` / `bounce-lots` (`looks/src/bouncelead/`). Launchers `tools/p42/tk1125/bounce-flight/` (`run.sh`, `read.sh`, `cuts.sh`, `place.sh`, `table.py`). The walk ran once for all flights in eight parts of the coins (`/dev/shm` floor).

Kept on srv: `/data/tk1125/bounce-flight/runs.tgz` (the four grids' run files), `read/f*/tables/` (with `hold-granted.tsv`), `lead/`, `lots/`. The walked lots stood in /dev/shm and are deleted.
