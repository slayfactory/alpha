# TK-1125: the delay from a machine in Google Cloud Tokyo, without orders (В-378, 26.12.2026)

Owner: «ну ладно давай попробуй. че делать гугл клауд есть» · «Там же не колокация» · «и 4мс даже длинная задержка для колокации» · «а и еще попробуй сэмулировать задержку на сигнал уже сетевую».

The engine lets the entry order stand 4 ms after the bounce print, news included. `feed-lateness.md` has the news (a recorder in Google's Tokyo). Missing: the way of the order. The machine is not beside the exchange (GCP `asia-northeast1`, the exchange AWS `ap-northeast-1`): **what is measured there is an upper edge**.

## What is measured
| what | how |
|---|---|
| way there and back / 2 | two kept-alive lines, public and unsigned: REST `GET /fapi/v1/time`; websocket API `ws-fapi` `ticker.price` of BTCUSDT |
| one way to the gate's clock | `serverTime` less the send stamp (REST only: `ticker.price` carries none) |
| the same in the rush | a burst of 20 requests in the next second on each line |
| lateness of trades and quotes | arrival less the trade time, the rows of `feed-lateness.md`: prints from the probe's own stamps of the raw `@trade` stream (`prints-*.tsv.zst`: coin, T, E, arrival; no price), best quotes from the recorder's files |
| the recording | `alpha collect run`: aggregate trades (`aggTrade`) and best quotes |
| clock | chrony against Google's time server, the offset logged once a minute |

- Why `ticker.price`: the futures websocket API documents three public methods, `depth`, `ticker.book` (weight 2) and `ticker.price` (weight 1, one symbol); no `ping` or `time` (method list of Binance's own connector, `binance-connector-js`, `derivatives-trading-usds-futures/src/websocket-api`, 26.12; the docs page itself does not open to a script).
- Stamps: send = the machine's clock just before the write; receive = the kernel's stamp of the first byte of the answer.
- A burst starts from the same machine's raw-trade stream: a print 2 % and more from the last print at least 1 s old, or 300 prints and more in 24 ms on one coin; at most one burst in 10 s over all coins.
- Why the raw stream: the exchange sends `aggTrade` in batches (measured 26.12 from srv, 30 s, BTC and ETH: event time behind the trade 61 ms at 75 of 100 and 150 at 90; the raw `@trade` 1 and 1). `@trade` is not in the futures documentation; it is what `feed-lateness.md`'s files hold.
- The first REST answer of a connection is left out: the TLS session ticket that follows the handshake would be stamped as its first byte (seen in the dry run: 1.9 ms for a 230 ms trip).
- Weight, REST: 2 a second = 120 a minute, at most 6 bursts add 120, weight 1 each: 240 of 2 400 a minute (10 %). The websocket line the same, plus 5 a handshake; even counted together 480 of 2 400. A line never sends more than 300 in any minute; an exchange count of 1 200 or more holds the line to the next minute; **403, 418, 429 or 451 stops all sending for good** (a marker file keeps a restart from asking again).
- No order endpoint, no key, no signature.

## What this way holds and does not
Holds: our stack, the road, whatever stands before the exchange's gate, the gate and its own queue, the road back. Does not hold: the signature and risk checks of an order, the queue before the matching engine, the engine, the account's stream (the news of our own fill).

## The reading rule, fixed before the run
1. A moment = a burst: the coin and the ms of the print that started it.
2. S = news + way. News = the lateness of the last print of that ms in the recorder's file. Way = the middle of the burst's there-and-back / 2.
3. The line of the reading is `ws` (an order may go by `ws-fapi`), `rest` stands beside it; the faster one is not picked after.
4. A flight of d ms in the engine covers an arrival before d + 1 (as `feed-lateness.md`). The half of S names the row of `life-flight.md`: under 5 ms = 191 % of the deposit, under 6 = 163, under 7 = 130, under 9 = 105; later = below 105, no row. The shares of moments inside each are printed beside.

## What it cannot say
- Nothing about a place beside the exchange beyond "not worse than this from there".
- Half of the way there and back takes the two ways as equal.
- The trade time is cut to a whole ms (news too long by 0 - 1 ms); `serverTime` too (`serverTime` less send too short by 0 - 1 ms, and it carries the clock's offset).
- The moments are jumps and crowds of the live market, not our sends; 3 days.
- The first request of a burst leaves after the print has been heard, so "the rush" is the second after the stick's print.
- Days after 18 December: the clock and the lateness alone, no price read for a strategy number (В-358); the recorded quotes stay unread.

## How to run
- `tools/p42/build-srv.sh /data/tk1125/tokyo-probe/alpha` (the binary), then from the PC `bash tools/p42/tk1125/tokyo-probe/setup.sh <address>`.
- `bash tools/p42/tk1125/tokyo-probe/read.sh <address>` once, before the machine deletes itself: tables to `tokyo-probe/out.txt`, the probe's rows, events and clock log beside. **The recorder's files are not copied off and go with the machine.**

## Dry run on srv, 26.12 (3 minutes; srv stands in Europe: **its numbers mean nothing for Tokyo**)
- Both lines answered, no row without a 200 and two stamps; the fed test print fired a burst; the reader printed its four tables (there and back / 2: rest 117, ws 125 ms at the middle; prints 115 ms).
- The way of the two lines differs: `fapi.binance.com` goes through CloudFront (a near edge, `x-cache: Miss`, so each request goes on to the origin), `ws-fapi.binance.com` resolves to an AWS Tokyo address. What it is from Tokyo the events file will say (`rest_headers`, `connect`).
- Load of 174 coins (a Saturday night, quiet): recorder 12 % of one core, probe 3 %; disk 1.6 GB a day recorder, 0.13 GB prints' stamps. A rush was not measured; 3 days are 5 GB at this rate of the 55 free.
- The coins (`pool.json`, made by `make_pool.py`): the 64 live ones whose median price step is under 0.01 %, the 150 with the most sticks of 2.5 %, BTCUSDT: 174, 89 % of the sticks of the live coins in `marks25.tsv`.
- The binary asks for glibc 2.39, Debian 12 has 2.36: `setup.sh` ships the build side's loader, `libc`, `libm`, `libgcc_s` and the units run the binary through them (checked on srv: no library of the host is loaded). Not run on a Debian 12 machine; `setup.sh` and `read.sh` as a whole wait for the machine's address.
