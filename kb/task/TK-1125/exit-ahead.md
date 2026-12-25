# TK-1125 H-581: an exit that already stands when the entry fills (seen days 1.10 - 18.12.2026)

Owner: «так давай заново. мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» ·
«таймер мне совсем не нравится» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2» ·
«не забывай проверять себя в спеке на хуйню». Seen days only: a candidate, never a proof. Drops: none.

## Answer

**Partly: a sell sent before the fill cuts the losing lots (-1 002 -> -101 $ a grid, 60 of 179 turn to plus), net; those still in minus -665 $, but the same sell is hit on 228 orders a grid that never fill and loses 381 $ there (-534 $ of minuses). The account's minuses grow to -1 198 $, and at 8 ms of flight no row beats live. A take of 2.5 % sent on the news of the fill, on live's own clock, cuts the minuses by a fifth (-1 002 -> -812 $; net of the same losing lots -574 $) and costs 87 $ of 949 [-314 .. +121].**

Cell 3404, four grids, $ of a 500 $ deposit (sum / 4), measured on the tape. The pre-sent row was named by its reason before the first run: sell goes out when the price is back within 1 % of the order's price, k = half of the stick's largest 1-s move.

| | $ | % of 500 | minuses $ | fall $ | Sharpe | Oct / Nov / Dec | without the evening 23.10 | flight 8 ms |
|---|---|---|---|---|---|---|---|---|
| live | 949 | 190 | -1002 | 52 | 9.9 | 564 / 271 / 114 | 997 | 567 |
| take on live's clock (stands 8 ms after the fill), +2.5 % | 862 | 172 | -812 | 42 | 10.4 | 448 / 263 / 151 | 872 | 459 |
| pre-sent, back 1.0 %, half 1-s move | 1254 | 251 | -1198 | 52 | 11.8 | 717 / 242 / 295 | 1260 | 297 |
| take after the fill, 2 ms, +2.5 % (a faster clock than live's) | 1224 | 245 | -681 | 42 | 13.9 | 654 / 286 / 284 | 1229 | 459 |
| take after the fill, 4 ms, +half 1-s move (a faster clock than live's) | 1027 | 205 | -851 | 43 | 11.1 | 574 / 289 / 164 | 1040 | 477 |

- Of the pre-sent row's 1 254 $, **654 $ is sells with no buy**: +1 035 $ on 122 orders filled later, -381 $ on 228 never filled. Difference to live +305 $, 95 % band by coin-days -3 .. +620 $.
- The lots' own minuses fall (-1 002 -> -653 $); sells with no lot add -534 $, cut winners -12 $: -1 198 $ in all, the fall stays 52 $.
- A take after the fill cuts minuses on every clock: -681 / -743 / -812 $ when it stands 2 / 4 / 8 ms after the fill, all at +2.5 %. It adds $ only when it stands within about 6 ms (model), and at 4 ms its $ are not above live if the arrival ms does not pay (906 against 949). The smaller fall (42 against 52 $) is the evening of 23.10: without it 42 against 41.
- Live learns of a fill 4 ms late and sends for 4 ms: its own take would stand 8 ms after the fill. The rows at 2 and 4 ms are a faster robot's.
- All 31 rows: `exit-ahead/store-rows.md`, `store-rows-parts.md` (worst, long / short, band, coarse step), `store-rows-without.md` (evening, best three coins).

## The parts

**Orders (item 1).** `blow-orders.tsv` of the stored cell: 14 556 rows over four grids, 1 308 never sent. All 1 625 lots match a filled order one to one. 27 more fine-step fills are refused by the 500 $ deposit (out of live and every row). Fine step: 1 625 filled, 1 866 never filled (`reconcile.txt`).

| trigger | stands before the fill, % of lots | sell went out on never-filled orders, % |
|---|---|---|
| back 0.3 % | 85 | 48 |
| back 0.5 % | 87 | 52 |
| back 1.0 % | 91 | 65 |
| with the entry order | 100 | 100 |

**Sells with no buy (item 2).** Orders a grid where the sell is filled before, or without, the entry (`store-naked.md` has all 18 rows).

| pre-sent row | lots later filled / never filled | share of orders, % | stopped | $: entry covers, stop, order's death | $: closed by market at once |
|---|---|---|---|---|---|
| back 0.3 %, +3 % | 118 / 174 | 34 | 80 | +452 | -145 |
| back 1.0 %, +2 % | 249 / 286 | 61 | 190 | +209 | -747 |
| back 1.0 %, half 1-s move | 122 / 228 | 40 | 77 | +654 | -16 |
| with the entry, half 1-s move | 173 / 357 | 61 | 131 | +760 | -104 |

- "Filled while the entry is not" (never-filled orders only): 228 of 466 a grid (49 %) in the best-founded row.
- With market closes that row is 954 $ (live 949 $). 122 orders whose sell the entry covered make +1 062 $, of it +1 035 the sells; 228 not covered -381. 81 of the 122 covers fill within 8 ms of the send. A second trade on the same milliseconds, not an exit.
- Size: the sell is never larger than the entry (the lot's $; never filled: 5 $ / (stop + 4.9 bps of fees), at most 500 $). A stop of the sold part takes the entry back.

**Rows (item 3).** Half of the lot: 1 100 $, minuses -929, fall 41. Stop to entry after +2 %: 1 170 $, minuses -1 089, fall 48. At live's fall the pre-sent best is 1 274 $, take 2 ms +2.5 % is 1 519 $.

**Coarse step apart** (engine's model exits, not walked, so not comparable with the $ above): live 1 292 $, pre-sent best 818 $, take 2 ms +2.5 % 1 767 $.

## Attack (item 4)

**(a) Order inside one ms, and the tape itself.** The tick store holds the venue's aggregate trades: one record joins fills of one price and side over up to 100 ms under the first fill's time (seen: CTUSDT 1.10, 58 raw trades from ...909 ms on in one record). So every row was run again on the venue's raw trades (318 coin-days): live 949 $, pre-sent best 1 246 $, take 2 ms +2.5 % 1 224 $, stands 91 % (`raw-rows.md`, `raw-modes.md`, `raw-stands.md`). **The aggregation does not carry the result.** Ten lots print by print: `raw-ten.txt`. Our fill print comes first, the flash after it in venue trade order; the five largest gains are live stops of -11 .. -17 $ turned into +10 $, the sell standing 1 - 4 ms before the fill.

Two rules of the reader lean to the take (verifier): the ms in which our sell arrives pays it, and so does the ms in which the stop's price prints. The engine's own orders never fill in their arrival ms. The truth lies between the columns, the tape has whole ms.

| $ at 4 ms of flight | page | arrival ms dead | stop's ms dead | both |
|---|---|---|---|---|
| take 2 ms, +2.5 % | 1 224 | 1 145 | 1 207 | 1 111 |
| take 4 ms, +2.5 % | 1 047 | 906 | 952 | 897 |
| take 4 ms, half move | 1 027 | 926 | 966 | 926 |
| pre-sent best | 1 254 | 1 175 | 1 254 | 1 175 |

**(b) Queue and size.** Base already asks a print one full step beyond.

| pre-sent best | one step | two steps | half the print | a tenth |
|---|---|---|---|---|
| $ / minuses | 1254 / -1198 | 1249 / -1199 | 1241 / -1199 | 1150 / -1212 |

Take 2 ms +2.5 % with a tenth of the print: 1 092 $.

**(c) Bid-ask in an empty book.** 42 % of lots (169 of 406 a grid) show a taker's print 2 % our way within 4 ms of the fill. $ traded there per such lot: median 8 254, p25 2 340, p10 505. Real volume, but the ten lots show both sides up to 13 % apart inside one ms.

**(d) Flight, the strongest attack.** 696 of the 1 625 lots fill within 8 ms of the send. An order then arriving late is rejected if the price is already through, else filled by the next print through (348 lots never fill at 8 ms, 528 at 20 ms, and have no result; the 348 and 304 that fill later keep their stored one).

| flight, both orders | live | take 2 ms row | pre-sent best $ / fall |
|---|---|---|---|
| 4 ms | 949 | 1224 | 1254 / 52 |
| 8 ms | 567 | 459 | 297 / 82 |
| 20 ms | 278 | 179 | -131 / 234 |

At 8 ms **every one of the 30 rows is below live** (best 481 $); 22 different rows there: the 2, 4 and 8 ms takes are one row at 8 ms. On the engine's own 8 ms orders (grid 0, verifier) live is 504 $, this row 445 [-335 .. +213 to live], back 0.3 % 503: not worse beyond noise; the 297 above is the same row by the page's way. Live itself loses 40 % of its $ from 4 to 8 ms.

In this table the takes stand 8 ms after the fill, one clock would give 16: they are flattered and still lose. Live by the engine on one clock is 524 $ at 8 ms.

**(e) Concentration.** Pre-sent best, gain to live +305 $: IRYS -68, POWER +82, ten best days +373 (without them -67). Without the row's three best coins (AGT, BTW, MAGMA): 761 $, +179 to live.

**(f) Winners cut short.** Pre-sent best: live's losers +901 $, orders never filled -381 $, winners cut -461 $, winners improved +246 $ (live winners' plus 1 950 $). Take 2 ms +2.5 %: +752, -618, +142. Live's 79 lots over 10 $ hold 1 174 of its 1 950 $ of plus; the take leaves none. Mean plus over mean minus 1.53 -> 1.13 on live's clock, 1.31 with half the lot.

**Rows looked at:** 30 and live, each in 7 conditions on 2 tapes; the coordinator's rough look before, about 60 (srv `/data/tk1125/take-look/tp.rs`, `tp2.rs`, 33 of them in `tp2.txt`); 3 half-lot takes of the critic.

## Not checked

- The lot's own exit is the stored walked one; a resting sell beside the stop order and the MACD exit is not walked together.
- The book: our queue, our own effect, rejects of the sell itself. A resting sell before the position exists cannot be reduce-only.
- Delay in learning of a print (the trigger is the print's time + 4 ms flight).
- Never-filled orders are not held to the 500 $ deposit (all are counted).
- Stops and closes of the sold part and the stop-to-entry row are priced by prints (worst of the ms), not by the book.
- No closed day was read. Critic and verifier of 26.12: `docs/research/reviews/tk1125-critic-2026-12-26-exit-ahead.md`, `tk1125-verifier-2026-12-26-exit-ahead.md`.

## Engine keys that would be needed (words only)

1. A resting exit sent before the fill: its trigger (price back within a of the order's price, or with the entry), its distance (a % or a share of the largest 1-s move), cancel with the entry's death.
2. A position opened by that exit: netting with the entry order, its own stop, its close at the order's death, the shared 500 $ / 5 $ limit.
3. Flight set per order, entry and exit separately, with the post-only reject at a late arrival (the row that decides).

## Reproduce

`alpha-look exit-ahead --stage orders | days | run [--raw <dir>] | show` (`looks/src/exit_ahead/`); raw trades: `tools/p42/tk1125/exit_ahead_raw.sh`. srv `/data/tk1125/exit-ahead/` (`in/` = `one-clock/runs.tgz` x1). Wall: store run 18 s, raw run 6 s, raw fetch 383 s.

## Development paths

- What works: the flash after the fill is real volume and a sell standing in the book gets it, at 4 ms.
- Why the account's minuses do not fall though the losers' do: the same sell is hit with no buy in 40 % of orders, with stops of its own (77 a grid).
- Next: (1) the floor of our flight, without an order: a small server in Tokyo, the feed's lateness in the rush and the way to the exchange's door. Refused as a 4 ms strategy if the floor is over 8 ms; the takes are out if news plus send is over 6 ms.
- (2) A take the exchange itself holds until the fill (`held-stop.md`: the look on conditional orders gives nothing; a limit placed on the fill was not found for Binance futures).
- (3) The 2.5 % take on live's clock, whole and half, as rows of the frozen page.
- (4) What tells, when the sell goes out, that the order will not fill (228 orders, -381 $).
