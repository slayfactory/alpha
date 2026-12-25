# TK-1127: which data can still be had to build hypotheses on

25.12.2026, executor. Owner: «отложенные задачи для поиска - выяснить какие данные еще можно собрать чтобы построить на них гипотезы» · «искать взлом рынка в другом месте».
Nothing was recorded, no service started, nothing bought, no sign-up. Labels: **M** measured here, **D** from the docs (link), **G** guess or model.

## Result first

- **Little is lost by waiting.** Binance Alpha trades for 1 October are served today (M), and Tardis holds the index's parts and weights (1 a minute, one line of 1 October read, M). The card and `mark-study.md` F4 said «only from now on»: not so.
- **Truly only from now on:** the exchange's bounds by day, ADL risk labels, arrival times at our own place.
- **Top three:** Alpha trades ($0) · Bybit's liquidations (vendor key we have) · Tardis fine open interest (Solo, $700 a month) and index parts (Professional, $1 000): first the three free days, then the free trial (days 1 - 10 of the month before, once, needs an account: the owner's word), and only then a paid month.
- **Disk:** srv has 11 GB free (98 %) (M, 25.12).

## 1. What we hold (srv; `ls` and bounded `du`, sizes M unless said)

| source | where | days | clock | size |
|---|---|---|---|---|
| Binance futures prints | `/data/p42-tk599/tick-store` (593 symbols) | 12.12.2025 – 18.12.2026 (BTC, AKE) | exchange trade time, ms | 53.4 GB with its metrics (`TK-1126/inventory.md`) |
| the same, older | `/data/tk901/tick-store` | 28.06 – 31.12.2025 | ms | 29.4 GB (inventory) |
| 100 ms books | `/data/tk1125/book-store`, 112 coins, only 15-min windows around asked moments | inside 1.10 – 18.12 | vendor's message time, ms | 18 GB |
| mark and index, 1 s rows | **RAM only**: `/dev/shm/tk1125-mark`, `-mev-mark` | 1.10 – 18.12, hours near blows and walls; 505 coins | row stamp at the whole second | 1.5 + 0.4 GB, **lost on a restart** |
| Binance liquidations | `/data/liq-vendor/all`, 10 047 hourly files | 28.06.2025 – 10.12.2026 19 h | trade time, ms; ≤ 1 a second a coin | 0.66 GB |
| open interest, ratios, taker ratio (5 min) | `/data/tk1125/micro/metrics`, `open-interest/`; `/data/p42-tk599/metrics-jun-jul` | 30.09 – 18.12; June - July | stamp in s; 42 files of 30.10 – 15.11 stamped 5 min early | 0.3 + 0.2 GB |
| Binance spot prints | `/data/spot/aggtrades`, 418 symbols | 0G: 22.09.2025 – 05.12.2026 | ms | 0.19 GB |
| spot of index venues (Binance, Bybit, OKX, Bitget, Gate, KuCoin) | **RAM only**: `/dev/shm/tk1125-spot-tape` | blow hours only (2 244 coin-hours, `mark-spot.md`) | venue's ms | 1.6 GB, lost on a restart |
| Bybit perp prints | `/data/bybit-tape` (19 public coin-days) | scattered | ms | 4.2 GB. November's vendor store (`bybit.md`) is no longer in `/dev/shm` |
| OKX perp | none stored (`late-venues.md` read the vendor in passing) | — | — | 0 |
| our own recording, Binance | `/data/collect/binance` | 08.12, 09.12, 24.12 (collector inactive now) | ours | 7.2 + 4.4 + 3.5 GB |

## 2. What can be had for the past (October - December 2026)

| # | source | who keeps it, since | clock | price, size a day | probe (one each) |
|---|---|---|---|---|---|
| A | **Binance Alpha trades** | Binance public REST `agg-trades` / `klines` (1 s) ([docs](https://developers.binance.com/docs/alpha/market-data/rest-api/aggregated-trades)); since: not stated | trade ms | $0; MYX 25 trades, 2.6 KB an hour (M) | 1.10 00 h served, ms stamps (M). Token list: 690 names (M) |
| B | **Liquidations of Bybit** (also OKX, Bitget) | CryptoHFTData, our key; Bybit from June 2025, Bitget from February 2026 ([site](https://www.cryptohftdata.com/)) | venue's trade and event ms + vendor's receive ns | on the key we have; 4 KB a coin-hour (M) | Bybit AKE 1.10 12 h: 2 rows, fields full (M) |
| C | **Open interest about every 6 s** | Tardis `openInterest`, from 2020 ([docs](https://docs.tardis.dev/historical-data-details/binance-futures)) | the exchange's REST time + Tardis receive time in Tokyo | 1st of each month free; monthly Solo plan about $700, reaches 4 months back ([page](https://tardis.dev/)); GB a day of all coins: about 2 (G) | 1.10 answers, a row every 6 s, each 4 - 9 s old when it arrives (10 rows, verifier); the vendor's own file is 5-min rows (M) |
| D | **Index parts, weights, their prices** | Tardis `indexConstituents`, 1 a minute, from 23.04.2026 (D) | REST time, ms | raw replay only: Professional, $1 000 a month; free on the 1st of a month; about 0.6 KB a coin-minute (M) | AKE 1.10 00:00: five parts with weights and prices, no key (M); that row was 35 s old when it arrived (one row, verifier) |
| E | **Binance announcements** (delisting, listing, margin tiers, index changes) | Binance CMS list, the whole history (delisting: 458 items, M) | `releaseDate` in ms | $0, KB | answered from srv with ms stamps (M) |
| F | Leverage bracket changes | Tardis `!contractInfo`, from 24.07.2023 (D) | ms | the same Professional plan (raw only) | not probed |
| G | Mark rows and liquidations with arrival times in Tokyo | Tardis `markPrice`, `forceOrder` (D) | receive time of a recorder in GCP Tokyo | free on 1.10, 1.11, 1.12 | not probed |
| H | Insurance fund | Tardis `insuranceBalance`, 1 a minute, from 17.03.2026 (D) | ms | the same Professional plan (raw only) | REST gives the current balance only (M) |
| I | MEXC, KuCoin spot prints | Tardis: MEXC from 25.06.2026, KuCoin from 2022 (exchange list, M) | ms | Spot plan $900 or all exchanges $1 200 a month (page, verifier) | MEXC 1.10 free file: HTTP 400, symbol name not checked — **not proven** |
| J | Gate futures statistics: liquidations $, open interest, long / short users | Gate public REST `contract_stats` | 1-min buckets, s | $0; about 1 KB a row (M) | 1.10 served (M) |
| K | Funding of other exchanges | their public REST | 4 - 8 h stamps | $0 | Bitget AKE answered (M) |
| L | Long / short ratios of large accounts | already held (metrics, 5 min); Tardis 1 min (D) | s | — | — |
| M | On-chain pools under Alpha | the chain; public BSC RPC | block time | archive needs a token | **not probed: refused** (publicnode) |
| N | Liquidations of OKX from the exchange | public REST | ms | $0, recent only (D, G) | live row answered (M); history not probed |
| O | Every Binance liquidation (not one a second) | **nobody**: the stream itself is a snapshot (D) | — | — | — |
| P | Unlock calendars | paid services (G) | days | not checked | not probed |
| Q | **Tardis free trial**: all exchanges, raw replay included | Tardis, days 1 - 10 of the calendar month before (begun in December: 1 - 10 November; in January: 1 - 10 December) | as C, D | $0, no payment details, once per account (D, verifier); **needs an account: the owner's word** | not tried |

Index weight of the venues (M, `mark-spot/sources.tsv`, today's parts of the 316 chosen coins): Binance Alpha on 72 coins, mean weight 0.31; MEXC 235, 0.12; Gate 247, 0.13; KuCoin 152, 0.12; Bitget 177, 0.15; Bybit 136, 0.15; Coinbase 46, 0.18.

## 3. What exists only from the day we record it

| what | endpoint | limit (docs) | changes | a day | where |
|---|---|---|---|---|---|
| bounds: `marketTakeBound`, `PERCENT_PRICE`, `triggerProtect`, liquidation fee, tick | `fapi/v1/exchangeInfo` | public, small weight (G) | on the exchange's notices | 1.2 MB a snapshot (M) | srv or a new machine |
| ADL risk label | `fapi/v1/symbolAdlRisk` | public | about every 30 min (G) | < 5 MB (G) | srv or a new machine |
| arrival times of prints, mark, liquidations in a rush | websockets | 1 024 streams a connection (D) | every message | GBs for all coins (G) | our future place; srv is a proxy only |
| arrival time of an Alpha trade (when its price is known) | Alpha websocket (not probed) | not checked | every trade | small (G) | our future place (G) |
| index parts finer than a minute | `fapi/v1/constituents` | weight a call not checked: all coins about every 30 s (G) | each second | at 30 s about 0.8 GB raw, 0.1 GB packed (G) | srv or a new machine (G) |
| leverage brackets as numbers | `fapi/v1/leverageBracket` needs a key | — | — | — | **not probed: needs our key**; changes are in F |

`fapi` answered from srv. Not Sofia (`В-153`, `В-374`: no collectors and no exchange probes there).

## 4. One hypothesis per source

«Stick» = 5 % from the last print within a second. «No if» is read on days 1.10 – 18.12 with bands by days.

| source | when X is seen at t | Y within Z s | who is forced | no if | our data cannot say | bank |
|---|---|---|---|---|---|---|
| A Alpha | a stick on a coin with Alpha weight ≥ 0.2, Alpha traded in the last 5 s and moved under a third of the futures' way | the futures give back half within 10 s more often than where Alpha went along | the index holds the mark, liquidations stop, holders of the gap sell it | ≥ 200 sticks in the two cells and the band of the difference holds 0 | what the heaviest part did | H-558 (in work); H-535 read the index as a whole; H-555 lacked spot tapes |
| B Bybit liq | in the 1 s before t − 0.2 s Bybit liquidated, stick's side, above the coin's own 99th second of the days before | the Binance stick goes 1 % further within 10 s | Bybit's holders, closed by Bybit's mark; arbitrage carries it over | the same share at equal Bybit price move, ≥ 100 a cell | whether forced flow elsewhere feeds the stick | not tried (H-309 / 310: Binance's own, on breakouts, do not work). `В-373`: between exchanges only OKX, orders 60 ms late. Bybit's liquidations may explain a stick, they are no signal to trade on |
| C fine OI | the last snapshot received by t is ≥ 1 % under the one 60 s before | more is given back within 30 s than with flat OI | the closing is forced and ends | equal at equal eaten depth, ≥ 100 a cell | OI at the send: 5-min rows are read after the fact | `open-interest.md`: at equal depth the fall was not told apart (+ 0.05 R [− 0.14; 0.27]); H-187, H-299, H-300, H-155. A row is 4 - 9 s old when it arrives (10 rows, 1.10): it tells what was closed before the stick, not inside it |
| D index parts | the last snapshot (≤ 60 s) holds our futures at weight ≥ 0.25 (a part held: a label read afterwards) | less is given back in 10 s than at weight 0 | the stick drags its own mark into its own holders | the band of the difference holds 0, ≥ 100 a cell | the weights of that day (today's are used) | H-546 (new), H-554, H-551 |
| E, F announcements, brackets | a margin-tier cut takes effect at T, announced before | sticks on that coin in T … T + 30 min are ≥ 2 × the same window of other days | positions over the new tier are cut by the exchange | under 30 events, or ratio < 2 | which sticks had a notice behind them | not tried (H-326 delisting notice on breakouts; H-349 funding interval) |
| G arrival | a mark row arrives > 250 ms after its stamp in a rush | a measurement, not a hypothesis: the protocol's question 2 | — | — | how late we are in a rush | H-544 |
| bounds by day | a coin's bound is 10 % not 15 % | the stick stops short of mark × (1 + bound) | buyers may not pay above it | the stops do not cluster there | the bound of a past day | H-534, H-537: tried, this only fixes their input |
| I MEXC / KuCoin | as A, with all parts seen | as A | as A | as A | 0.12 of the weight each | completes H-555, F3 |
| J Gate 1-min liq | Gate liquidations in the last full minute | — too coarse for a second | — | — | — | bottom |

**No hypothesis, bottom:** insurance fund (nobody is forced within seconds by a 1-min balance), ADL label (30-min class), funding elsewhere (hours), long / short ratios (held; H-336, H-339, H-518), on-chain pools (H-168 … H-181, mostly does not work; past refused), unlock calendars (days), every-liquidation feed (does not exist).

## 5. Rank: value for the stick × how soon ÷ price and GB

**To do first:**
1. **Alpha trades** around the stored sticks: $0, past, megabytes; closes the largest hole of the index.
2. **Bybit liquidations**: the key is paid for, past, about 4 KB a coin-hour; a forced seller we never looked at.
3. **Tardis fine open interest (Solo, $700) and index parts (Professional, $1 000):** first the three free days (1.10, 1.11, 1.12; also Tokyo arrival times; about 3 / 79 of the sticks, G), then the free trial (days 1 - 10 of the month before, once, needs an account: the owner's word), and only then a paid month.

Then E (announced tier cuts), then I. **A deadline:** a monthly Tardis plan reaches 4 months back (D): 1 October leaves about 1.02.2027.

**To start recording (the owner's word needed; nothing started):**
1. a daily snapshot of `exchangeInfo` + ADL labels: 1 MB, never to be had later;
2. arrival times of our feeds and of Alpha's at our future place (with Test 0): no vendor stands where we will;
3. `constituents` every 30 s, only if A or D shows something: a minute's history exists at Tardis.

Also, not a recording: **copy the mark rows and venue tapes from `/dev/shm` to disk** or accept a refetch after a restart.

## 6. Attack on this list

- **Docs only:** every Tardis date, all prices, the free trial, `!contractInfo` carrying brackets, Bitget and OKX liquidations at the vendor. Tardis probed by one line of index parts and, by the verifier, 10 rows of open interest.
- **Alpha:** one hour of one coin. Not checked: that it reaches all 79 days and coins, its rate limit, that the index takes Alpha's **last trade** (the 1.10 part price of AKE has 8 decimals and may be an average: compare first); an answer holds 1 000 trades at most: busy hours are read in pages. The site may cut history at any time: fetch soon.
- **Site may have changed:** Binance's `bapi` paths are not a promised API; Tardis prices read from page text, the tier columns by my reading.
- **A wrong yes, 1:** Alpha is thin; «did not move» = «nobody traded». Freshness must be a condition and a cell of its own.
- **A wrong yes, 2:** Bybit's liquidations mirror the size of the move: compare at equal Bybit price move; its stream's lag to us is unmeasured. `В-373`: between exchanges only OKX, orders 60 ms late. Bybit's liquidations may explain a stick, they are no signal to trade on.
- **A wrong yes, 3:** an OI row read after the stick is lookahead: use the receive time, not the stamp; three days are a few market moods, not a sample.
- **Counts not made:** how many sticks sit on Alpha-weighted coins, how many tier-cut notices lie in the 79 days. Each is the first step of its row.
