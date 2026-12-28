# TK-1125 verifier, 28.12.2026: the site counts any money setting itself

`t3/tk1125-site-money` @ c7d3c424bd5bca5614b0c9bfa264bded7fd1c35e - RETURN. The counting is right; one control of the page is dead, live now. All numbers are measured by me unless marked otherwise.

## Finding (the reason of the RETURN)

**The take buttons «нет / треть / половина» of version 4 do nothing.** The rewrite dropped the line `$('#part').onclick=…` (`macd_site/index.html:294` on master); the new page has no handler for `#part`, while line 303 still paints the pressed button. On the live page I clicked «нет» and «половина»: the button, the link and the table stayed at «треть» (+13 544 $). By a link with `_h_` the page counts a half right (+13 406 $), so only the control is lost.

- **Mend, tried by me on the live page's text in Chrome:** one line beside `$('#mkt').onclick` (`index.html:345`): `$('#part').onclick=e=>{const v=e.target.dataset.v;if(v&&v!==cnt.part)setSet({part:v})};`. Clicks then give, as my own count: none +13 552 $ / 9.7 % / 1.43, half +13 406 $ / 7.6 % / 1.23, third +13 544 $ / 8.0 % / 1.42.
- **Why the check was green:** `site-sets/months.js` sets its 80 random mixes by the link only (`location.hash`, line 40), so it cannot see a dead control. Let it click each button of `#part`, `#mkt`, `#money`, `#mode`, and look that the link changed.

## 1. Own recount: pass

My own counter in Python, written from the rules, reads only the stored lots (`feed.tsv.gz`), no code of the crate. 239 settings (19 named, 220 random over leverage 0.1 - 125, ceiling, reinvest 10 - 100 %, start 20 - 2 500 $, share, take, month, versions 1 - 4): every row equal in coin, time, size, result, working deposit and end of the account; the largest gap of a row is the rounding of the written size (0.00005 $).

| setting (version 4, a third, share 10 %, start 500 $) | fall | risk / reward | deposit before -> after |
|---|---|---|---|
| partial 1.2x | 482.24 $, 9.0 % | 1.36 | 500 -> 15 393.89 |
| partial 3x | 1 593.47 $, 24.8 % | 1.08 | 500 -> 19 831.44 |
| full 10 %, 0.7x | 118.28 $, 4.6 % | 1.59 | 500 -> 6 654.20 |
| full 15 %, 1x | 294.97 $, 6.0 % | 1.43 | 500 -> 11 276.70 |
| full 50 %, 1x | 2 356.26 $, 18.0 % | 1.04 | 500 -> 16 792.62 |
| full 50 %, 2x | 5 155.23 $, 35.8 % | 0.86 | 500 -> 13 281.93 |
| full 100 %, 2x | 6 375.77 $, 59.3 % | 0.78 | 500 -> 7 264.99 |
| December alone, partial 1.2x | 74.40 $, 13.9 % | 1.11 | 500 -> 597.29 |
| December alone, partial 3x | 151.86 $, 28.8 % | 0.98 | 500 -> 566.16 |
| December alone, full 30 %, 2x | 110.42 $, 20.8 % | 1.08 | 500 -> 604.49 |
| July alone, partial 3x | 431.23 $, 24.6 % | 1.32 | 500 -> 2 116.15 |
| April alone, full 50 %, 2x | 130.92 $, 14.6 % | 1.17 | 500 -> 2 330.81 |
| September alone, fixed 5x | ends 10.09 08:30 GMT+4 | 0.64 | 500 -> -4.04 |
| full 100 %, 20x | ends 13.05 12:00 GMT+4 | 0.66 | - |

Versions 1 (partial 1.2x, start 200, ceiling 300, 25 %), 2 (full 10 %, 0.7x, 100 %) and 3 (partial 3x) are among the 19 too: equal.

## 2. 594 stored countings: pass

576 byte equal, 18 unequal (the stored sets on Sofia = the live page's by md5). All 18 are partial at 1.9x; only an exit price or the price of the take's rest differs, by at most 3.6e-15 of itself; no size, result or count. 20 280 printed forms of the unequal values: 0 different; table and side panel of all 18 equal as text.

## 3. What moved into the crate: pass

- Every moved function (`price`, `price_behind`, `within_dist`, `through_tape`, `priced_beyond`, `cost`, `deeper`, `prune`, `grant`) and constant is the same text; `e8` only writes the cast itself (`as i64`, the same rule as `i64_from_f64`). The engine's profile has full LTO, so the crate border costs no inlining.
- `alpha-look` before and after on srv: `take.tsv` and `hand.tsv` byte equal; `summary.tsv` changed only in the partial rows above 1x (231 / 256 / 305 / 955), 0 other rows; `lots.tsv`: 3 new lots in version 1, 3 stored values in versions 2 and 3 each, version 4 equal. That is the changed ceiling, nothing else.
- No second counter: the page only maps rows; `site.rs::gates` repeats the size line on purpose, as a check of the engine's sizes.

## 4. No look ahead: pass

- 32 cuts (8 moments with an open trade x 4 settings): every result, exit book and print after the cut replaced by a random one; the sizes at and before the cut moved in 0 of 32, later ones moved in 16.
- The end of the account reads the open lots' worst losses at the entry of the last lot (all at one moment). It stops the account, it never sizes an order. It is pessimistic on that, and knows no maintenance margin and no coin's own leverage limit: at high leverage an exchange would close earlier.

## 5. The page: the numbers pass, the control does not

- 12 settings through the page's own fields, both positions of «месяцы», all months, three chosen months, all / long / short, table and side panel: 12 468 numbers, 1 different (below). Fall and risk / reward are the first two lines. A dead account says «депозит кончился <дата>» with my date in all 56 places.
- Odd input («1 000», «1,25», «0», «-3», «abc», 200, empty) gives a limit or the old value, never a wrong number; old links open; the five older books open; no page error.
- Every lot the feed's row takes is in the page's index (2 165 / 2 349 / 3 152 / 2 719, none missing).
- Live `index.html` 22c046e2… = the SHA; I built the wasm from the SHA on Sofia: fc8c052d… = the live file.

Small, no return by themselves:

- «Общий счёт», a month after the account ended: the tooltip of the period says «151 $ депозит в начале», it is -151 (`index.html:321`, `num` drops the sign).
- «Из них отложено» follows the filter: with one coin chosen it shows 155 $ (70 % of that coin's result), the account's is 10 189 $. Better hidden under a filter (`index.html:378`).
- The set-aside part is not locked: the working deposit is start + share x the profit of the moment, so at 10 % a loss of 100 $ takes 10 $ from the working deposit and 90 $ from «отложено». The hint says so in general words; the owner may read «отложено» as untouchable.
- `site-sets.md`, the leverage table: 11 of 180 risk / reward cells are 0.01 off, rounded twice (three digits, then two), e.g. partial 1x May 1.18, exactly 1.1749; the page shows 1.17. All falls, $ and end dates of the 180 are right.

## 6. CI and merge: pass

GC 52193602927 and Quality 52193602918, success on the head SHA. Merges with master c8824fd42 cleanly. `kb.py check`: 0 errors.

## Rule lines

- Scope vs owner words: any leverage, partial with a ceiling and a deposit, full with 10 - 100 % by 10, December from its own 500 $ - all there; the take setting he already had is lost (the finding).
- Speed first: n/a, no engine run; a setting is counted in the page (388 ms at the slowest by the author's check, not measured by me).
- Not checked: the feed's quotes and prints against the tape (they give the 594 sets checked in the earlier looks), the chart's curve by numbers, sizes far beyond the stored book at high leverage against a real fill.
