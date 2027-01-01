# TK-1129: dummies — the exchange's wait, measured for nothing

**What.** At a stick the bot does not trade, an order that cannot fill: `LIMIT IOC`, the smallest size (5 $ or the coin's
minimum, on its step), 3 % from the last print. Falling stick: SELL SHORT above. Rising: BUY LONG below. Id `d<run>-<n>`,
by the order connection that is not the entry's, after every act of the core has left. In no ledger, brake or row.

**Turn on:** settings line `dummies N` (1 - 300 a UTC day; the day's sent ones are counted again after a restart). No line = off.

**Sent on:** every 3 - 5 % stick; every bounce with no entry (`sent: Err`).
**Not sent** (the why is written): `off`, `day cap`, `pool`, `lot`, `real order` (1 s after one), `coin pace` (10 s),
`entries shut`, `order limit` (150 in 10 s, 600 a minute), `no second connection`, `no price or too big` (over 25 $), `too many unanswered`.
A real order that comes within 1 s *after* a dummy is not held: nothing waits for a dummy.

**Safety.** Any fill: market sale at once, alarm `DummyFilled`, dummies off. Two refusals in a row: `DummiesOff`.
A refused sale: `DummyStuck`. Off lasts until the program starts again (an automatic restart too).
The guard is told the coin in the pulse before the write. Until a dummy's end is known
(10 s at most), and for 10 s after one that filled, a position of its coin and side is the dummy's: sold at once, not told to the core; a word that nothing is held is always the core's. A refusal of a dummy shuts no entry, a held one makes no connection suspect.

**Worst case in money:** one fill sold at market: a few per cent of 5 - 25 $. A sale that is refused or lost is not sent again: the
guard finds a coin nobody names about 7 s later, sells **everything**, and the bot stays shut until a person starts it.

**Files** (`run/`): `dummies-DATE.tsv`, one line a moment: coin, side (of the dummy's position), stick|bounce, why (`-` =
sent), signal stamp ms, our send ns (our clock), clock offset ns (exchange less ours), the exchange's stamp ms by the
answer and by the stream, answer's arrival ns, connection, status (expired, filled, refused, unanswered), code.
`dummy-prints-DATE.tsv`: the coin's prints from 0.1 s before the send to 1 s after.

**Read:** `alpha-bot-replay dummies --live run --day DATE [--orders allOrders.jsonl] [--rtt-ms X]`.
A dummy's wait = the exchange's stamp - (our send + half the calm round trip). The calm round trip = the middle one of the
dummies whose coin had 10 prints at most in the 10 ms after the send, unless given.
The table: stick, bounce, real entry, real exit × prints of the coin in those 10 ms (0-10, 10-50, 50-200, 200-500, >500):
n, wait p50 / p90 / max, ms. A real order's wait = match - receipt; one that rested: receipt to the last print through its
price (a lower bound). The exchange's stamps are whole ms and our clock is good to about 1 ms.
A dummy's wait reads 0.5 ms short on average (the exchange cuts its stamp to the ms, our offset allows for that cut); a real
order's does not. `unanswered` below the table = held over 3 s or lost: read them as the longest waits. With no calm dummy in the
day give `--rtt-ms`, else half of the wait itself is taken off.
