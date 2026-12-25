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

## Result (counted after the definitions above; tables: `spot-market/report.md`)

**The gate is not met: 64 own falls of 5 % on fine-step pairs (100 needed), on 12 coins (20), INIT 38 of them = 59 % (25 % at most).** 61 coin-events; with listing hours and stale references 74 on 14 coins. For the fine step the count is the answer.

**The no is for the fine step only.** The cut of 0.01 % is borrowed from the futures' seen days (H-501). At 0.02 % there are 105 falls on 37 coins, INIT 37 %; **at 0.03 % the gate would be met: 168 falls, 58 coins, 23 %**; at 0.05 % 269 on 91. With 500 $ printed at the extreme: 15, 27, 42, 64. Under 0.01 % no reading meets it: 83 falls with nothing left out (verifier).

- Why so few: the step under 0.01 % of the price is rare on spot. Of 1 265 own falls (no listing hour, no stale reference): 64 under 0.01 %, 104 at 0.01 - 0.03 %, 339 at 0.03 - 0.1 %, 746 at 0.1 - 1 %, 12 at 1 % and more. By the exchange's tick of today: 70 falls on 15 coins, the largest 54 %, below too.
- Why no page on the wider step now: the spot's fee takes 0.12 R more a lot than the futures', and the futures' lots at a step of 0.01 - 0.05 % made 0.12 - 0.17 R (seen days, model). About nothing would be left. No price after a spot fall was read, so this is a reason to wait, not a proof.
- Beside, not the gate: any step 1 265 pair-falls on 241 coins; 1 M$ or more of turnover the day before 184 on 69; 10 M$ or more 30 on 19; with 500 $ printed at the extreme 322 on 122.
- Not a shadow of the futures: of 64, 58 had a contract without a blow of 5 % (33 of these fell 1 % and more within a second in the minute before or after), and 59 have no contract blow of 3 % either. Among all falls with a contract blow the contract is first more often (coarse: 289 against 91). INIT's 38 are three days, 34 of them on INITUSDC.
- Attack, all 1 951 falls: 966 are on pairs that lost half their price or more in the window; 315 have a reference older than 60 s; two hours of one night (4 December, 22h and 23h) give 178 = 9 %. The gate's 64: 3 on such pairs, no stale reference by definition, 35 of them on 9 - 11 November.
- Fees against the stop of 1.25 %: spot 0.2 % in and out = 16 % of it (0.15 % with BNB = 12 %), futures 0.049 % = 3.9 %. The spot figures are third-party guides ([example](https://www.binance.com/square/post/25992597333673)); the official fee page was not checked.

## How it was counted
- `alpha-look spot-market` (`looks/src/spotmarket/`), files by `tools/p42/tk1125/spot_market_fetch.sh`; tables on srv `/data/tk1125/spot-market`, prints in `/dev/shm/tk1125-spot-market` (peak 5.3 GB; 4.5 GB left there: `rm -rf` when not wanted). Data wall on srv 04:34 - 06:23 UTC; no refusal from the archive.
- Universe: 3 789 archive symbols; 820 counted pairs traded (USDT, USDC, FDUSD), 62 256 pair-days, 5 122 candidates, 7 578 more read (2.9 - 4.8 %); 284 M prints. Out: 28 stable or fiat pairs, 48 leveraged tokens, 9 symbols no quote of the list fits; LYNUSDT is not on the spot. Of 1 264 pairs left 820 traded.
- Archive: stamps are microseconds, 0 rows with time going back, 0 with an id not growing. `checks.tsv` says one pair-day without a prints file: its range 0.02899999.. is under the sieve and was rounded to 0.029000 in `days.tsv`.
- Sieve: 0 blows of 5 % on all pair-days under it (6 780 of them at 3 - 4.8 %; 20 drawn are in the report).
- Reuse: `prove.tsv`, three contract days of the tick store, 26 / 18 / 13 blows, equal one for one.
- Contracts: the store, else the archive's prints of the day (133 files; 252 days the contract did not trade).

## Limits
- The candle sieve is wider than first written only by the close before the two minutes (it can only add days); the step is read from the day-before minute candles, not its prints.
- Tokenized shares are pairs like any other: DELLB, FRHCB, MDBB, GEVB (by their tickers, not checked) give 6 of the 64.
- U and USD1 (42.5 B$) are outside the gate; the verifier counted them: 5 own fine falls on 3 coins, no change. Lira pairs (311) are not counted.
- Rises are not in the gate: spot is sold only from stock or borrowed on margin.
- If the spot is opened again: coins with no contract at all first (122 falls on 38 coins; verifier). Record: `docs/research/reviews/tk1125-verifier-2026-12-25-spot-market.md`.
- A reference before a day that was not read is the last price of the last traded minute; the extreme and the 60 s after the bounce do not cross midnight.
