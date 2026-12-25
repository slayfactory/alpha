# TK-1125 H-563: the sticks of Binance's own spot market (blind count)

Written and committed before anything was counted. Owner: «а спот? давай развивать тему в сторону спотов» · «в общем мой адвайс такой - искать взлом рынка в другом месте» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «проверь еще с ебаным шагом цены монеты» · «не забывай проверять себя в спеке на хуйню».

**Blind:** no $ result, no "where did the price go after", no entry simulated.

## Thesis
See: a fall of 5 % and more within a second on a pair of Binance's own SPOT market. Do (later, not now): a limit at its extreme after a 2 % bounce, long only, as the live futures rule does. Why: a forced or careless market order empties a thin book and the price comes back. If false: there are too few such falls on the spot, or they are only the shadow of the futures' stick.

## Gate
**Go on to a page with $ only if the spot has at least 100 own falls of 5 % on fine-step pairs in the 79 days, on at least 20 coins, with no coin above a quarter of them.** Below: the count is the answer.

## Definitions
- Days: 1 October - 18 December 2026 (79). No other day is opened.
- Pairs: every spot pair quoted in USDT, USDC, FDUSD with a trade in those days (`data.binance.vision`, `data/spot/`). Out and counted: leveraged tokens, stable-to-stable (and fiat-to-stable) pairs. LYNUSDT out. TRY and other quotes: number of pairs and turnover only.
- Coin = the base asset. A fall on two quote pairs of one coin is two pair-falls; the coin-events (same coin, same way, within 60 s) are counted beside.
- Blow: the engine's own code (`src/wickentry/`: `ref_print`, `short_of`, `take_quiet`, through `blowlist::Detector`): a print 5 % or more from the last print at or before its time - 1 s; 60 s quiet per pair and side.
- Own: no futures blow of 5 % of the same way on the same coin within 60 s either side. Beside it: the same with a futures blow of 3 %, the "shadow" test.
- Fine step: the price step of the day before under 0.01 % of its last price (`blowlist::grid_step` over the prices of that day's minute candles). On 1 October and on a pair's first day the day itself is used (no other day is opened), counted apart.
- Turnover: quote volume of the pair the day before.
- Listing: a blow within 24 h of the pair's first candle of the window, when that is after 1 October 00:00. Stale reference: the reference print is more than 60 s older than the blow. Both are counted apart; the gate is read without them and shown with them.
- Extreme: the running extreme from the blow until the first print 2 % back (sought for 120 s). "A 500 $ limit could be reached": 500 $ or more printed at or beyond that extreme within 60 s after the bounce print (strictly beyond shown beside). A count of blows, no price path.
- One taker order: the prints of the trigger's microsecond and aggressor side alone carry the price 5 % from the print before them.

## Sieve
A coin-day is a candidate when the range of one minute, joined with the minute before it and the close before those two (the reference of a print can be nothing older), reaches 4.8 %. Days of 2.9 - 4.8 % are read too: for the 3 % row, and as the proof that the sieve loses nothing (0 blows of 5 % there; 20 of them drawn at random are shown by name).

## Reuse proof
On three coin-days of the futures tick store the list here equals the engine's `blow_fills` one for one.
