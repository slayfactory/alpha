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

## Trigger dummies (`trigger_dummies N`, 1 - 200 a UTC day; no line = off)

**What.** A coin that has moved 4 % inside the blow window (the core's stick ring), with no lot or order of ours on that
coin and side, gets one conditional order: `STOP` BUY after a fall (position `LONG`, SELL `SHORT` after a rise), trigger =
furthest print 2 % back (at least two ticks beyond the last print, else `trigger too near`), limit = furthest print 3 %
further, `IOC`, 5 - 25 $; triggered at 2 % back, a buy priced 3 % under the low finds nothing and expires. It is not
updated if the price goes further. Not triggered in 2 s: cancelled. One a coin in 60 s, one alive a coin, 8 at once; no
dummy 1 s after a real order, and a real entry of the coin cancels it.

**Door.** The resting stop's and the probe's: `POST` / `DELETE /fapi/v1/algoOrder`, signed by the lane of what rests,
behind the real stops and countdowns. Nothing of the road is new; the one value the probe never sent is `timeInForce=IOC`
(it sent `GTC`, which would leave a limit resting after the trigger). Refused for it, two in a row end the triggers.

**Safety**, as the dummies': a fill is sold at once by market and ends both kinds; two refusals in a row end the triggers
(`-2021`, would trigger at once, is no refusal); a position of the coin and side while one waits untriggered is someone
else's: triggers off, cancelled, the word goes to the core; held ones make no connection suspect; the guard is told the
coin first; with no setting no byte differs. The dummies' two repairs hold: a filled one hides its position word for 10 s,
an empty one 2 s; a word of nothing held is never the trigger's. A trigger left on the exchange by a crash cannot fill (a buy under its trigger,
a sale above it).

**Files** (`run/`): `trigger-dummies-DATE.tsv`, one line when its end is known (10 s past the cancel at most): coin, side (of
the lot), blow bps at the send, why (`-` = sent), signal ms, our send ns (the hand-off to the lane), offset, trigger, limit, size, the reply
(heard; the lane tells no exchange stamp), `NEW` (stamp, heard), the touching print (first at or past the trigger after `NEW`: stamp, heard),
`TRIGGERED`, the order's first stamp in the matching engine, `EXPIRED`, status, code, the cancel's code, the coin's prints in
the 10 ms before the touch and the reading (`calm` up to 10, `quiet` to 83, `middle` to 294, `crowd` over).
`trigger-prints-DATE.tsv`: the prints from 0.1 s before the touch (the send if none) to 1 s after.

**Read:** `alpha-bot-replay dummies` prints a second table by reading: `new` = send to the `NEW` stamp (less half the calm
round trip of the ordinary dummies' road, not the lane's: read `new` only against itself), `engine` = touch to the order's stamp (two exchange stamps, whole ms), p50 / p90 / max, n; then the pairs of one
bounce (an ordinary dummy of the coin sent in the 12 s after the trigger): a new order's door wait beside the wait after a
trigger.

**The pair.** The ordinary dummy's rule is untouched: it goes on the stick's or the unentered bounce's own signal, within its
count, and the trigger is in no ledger, so neither stops the other. Both go into the same coin's queue: at a bounce the
dummy is one more order there, about 1 ms at most in a crowd (estimate, not measured). A bounce
the bot enters gives no dummy: the real order is the other half.

**Repairs of the night verifier** (`tk1129-verifier-2027-01-01-night.md`): the live path (`Live::on`) calls the triggers
(test `a_move_of_four_percent_through_the_live_path_sends_one_trigger_dummy`, Linux); one trigger dummy in the air on the
lane at most; a cancel with no answer or refused goes again each 2 s, five in all; a 5xx to the `POST` is no refusal; none is
sent or cancelled while the exchange asks for a pause (429, 418).

## Crowd dummies (`crowd_dummies N`, 1 - 200 a UTC day; no line = off)

**What.** The same dummy, without a stick: a pool coin whose raw prints stamped in the last 10 ms (its own included) reach 715 (295 aggregates at 0.413) or 1 600 (660). Sold above after a fall of those 10 ms, bought below after a rise.
**Levels.** Half of N each; a coin that had a low one takes only a high one for an hour. One a coin in 60 s (a stick's dummy counts), one in all in 1 s, N / 12 an hour. A stick's own dummy and a real order go first; every other "not sent" and safety rule is the dummies'.
**Files.** `dummies-DATE.tsv`, moment `crowd`, and with the setting a last column `prints_10ms` on every line. Cost: +19 - 33 ns a print (srv, 500 coins, four runs), one check when off.
**Read:** `alpha-bot-replay dummies` (kind `crowd`). A band = `prints_10ms` 715 - 1 599 or 1 600 and more; share of waits over 3 ms.
**Enough per band:** 42 dummies tell "under 1 of 4 over 3 ms" (15 or fewer) from "over half" (16 or more), 5 % error either way; at 10 % error 26 (10 or more).
`xlive` (branch `t3/tk1129-live-door`) calls a `crowd` line `dummy-stick`: give it its own kind before reading that door.

**How many a day** (stored aggregates 7 - 13.12.2026, 519 coins, levels 295 / 661, the bot's paces; `looks/src/bin/xcrowdn.rs`): at N = 200 about 122 a day, both bands pass 42 in two days.

| N | low a day | high a day | sent a day |
|---|---|---|---|
| 24 | 12 | 11 | 23 |
| 100 | 50 | 23 | 73 |
| 200 | 100 | 22 (12 - 42) | 122 |
| no day or hour cap | 130 | 21 | 151 |
