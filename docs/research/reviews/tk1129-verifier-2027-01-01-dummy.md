# TK-1129, verifier: dummies (`t3/tk1129-dummy`)

**RETURN `t3/tk1129-dummy` @ `347eb4e1fbd8c8137f9efa93a9cbc0faf12ae500`** (base `d8959b7ba`). Seven small repairs, all in one patch:
[dummy-repairs.diff.txt](../../../kb/task/TK-1129/dummy-repairs.diff.txt) (`git apply`; 8 files).
With the patch in and CI green on the new head I have nothing else against tonight.

CI on exactly this head: GC 53168073847 and Quality 53168073835, both success. Everything below is **read** in the code; nothing was run, no request went to the exchange.
The patch applies to this head and passes `rustfmt --check`; **it has not been compiled and its tests (two new, one longer) have not run**: that is the CI's to say.

- **Scope vs owner words:** «Больше всего беспокоит очередь на вход и выход конечно»: the head measures that wait, no more; the margin alarm is the one thing beside it. The quoted «Нормально.» does not itself name orders sent for a measurement; what it answered I was not shown.
- **Speed first:** n/a - reading only.

## What to repair

| | where | what happens | repair |
|---|---|---|---|
| 1 | `bot/hands/src/dummy.rs:424-426` | **A held dummy can shut a real entry.** It is put in the seat's waiting, so one the exchange holds over 0.5 s makes the second connection suspect, and over 4 s drops it (`lib.rs:1437`). If the first is suspect too (a real order held in the same crowd), `route(false)` finds none and the entry is refused «no order connection»; an exit goes by the stuck first one. Without the dummy both would go by the second | the three lines go; a dead connection is still found by its pings |
| 2 | `bot/wire/src/hear.rs:687` | **One refused dummy can stop the bot.** Any code of `STOPS` (-2019 margin, -4087, -4400 …) in its reply is told as `Heard::Stop`: no entry of any coin until a person starts the program again | `if STOPS.contains(&known) && letter != b'd' {` |
| 3 | `dummy.rs:131-137`, `:189`, `:450`, `lib.rs:1831`, `:1851` | **A fill that comes late is not the dummy's any more.** Its place is freed 3 s after the send (2 s after a refusal, a 5xx «not known» included). A later fill: not sold by us, no `DummyFilled`, dummies stay on, and the core takes the position for a lot of its own. Between 2 and 3 s the position word alone does the same | the place is kept until the end is known, 10 s at most; the account's position word itself counts as the fill, so what is hidden is sold |
| 4 | `dummy.rs:146` | The size has no ceiling: a coin with a least order of 100 $ gets a dummy of 100 $. Lots at 420 $ and that one filled = 520 $, over the guard's 505 $: it sells everything and shuts the bot | `MOST_USD` 25 $: 445 $ at most. ETH (20 $) stays, BTC goes out with «no price or too big» |
| 5 | `bot/replay/src/dummies.rs:140`, `road.rs:155` | `allOrders` of a coin lists its dummies too. The table counts each as a «real entry» with wait 0.00, the road table gives it a row | lines whose `clientOrderId` starts with `d` are left out of both |
| 6 | `dummies.rs:51` | A dummy written down unanswered after 3 s may have the stamp of its `NEW` alone: the longest wait can enter the table as the shortest | `unanswered` is only counted below the table |
| 7 | `bot/live/src/disk.rs:483` | Prints are kept 1 s. A dummy answered later than that has lost the prints of its 10 ms: it is counted «0-10» and may enter the calm round trip | kept 4 s; `sends-*.tsv` is unchanged (its own limit of 1 s is at the writing) |

Measured waits so far are 6 - 11 ms (one trade), so 1, 3, 6 and 7 are not tonight's likely case. They are the case the dummies are sent to find.
If there is time for three only: **1, 2, 5**.

### By hand, if not by the patch: 1, 2, 5

1. `dummy.rs`, in `shoot`, delete:
```rust
        if let Some(seat) = self.desk.seats.get_mut(other) {
            seat.waits(b'd', n, now.mono);
        }
```
2. `hear.rs`, in `refusal`: `if STOPS.contains(&known) {` becomes `if STOPS.contains(&known) && letter != b'd' {`.
5. `road.rs`, above `type Prints`:
```rust
/// Is this line of `allOrders` a dummy or the sale of one (`d<run>-<n>`, `dc<run>-<n>`)? It is no order of a lot.
pub(crate) fn of_dummy(line: &str) -> bool {
    let v: Option<Value> = serde_json::from_str(line).ok();
    v.as_ref()
        .and_then(|v| v.get("clientOrderId")?.as_str())
        .is_some_and(|id| id.starts_with('d'))
}
```
and in both tables:
```rust
    let real = |l: &&str| !l.trim().is_empty() && !of_dummy(l);
    for line in orders.lines().filter(real) {
```
with `use crate::road::{of_dummy, order, record, Order, Prints};` in `dummies.rs`.

### The page, `dummies.md`

- «Not sent»: `no price` → `no price or too big` (over 25 $).
- «Position words of that coin are kept from the core for 2 s» → «Until a dummy's end is known (10 s at most) a position of its coin and side is the dummy's: sold at once, not told to the core».
- «Worst case in money», the whole paragraph → «one fill sold at market: a few per cent of 5 - 25 $. A sale that is refused or lost is not sent again: the guard finds a coin nobody names about 7 s later, sells **everything**, and the bot stays shut until a person starts it.»
- «Read», add: «A dummy's wait reads 0.5 ms short on average (the exchange cuts its stamp to the ms, our offset allows for that cut); a real order's does not. `unanswered` below the table = held over 3 s or lost: read them as the longest waits. With no calm dummy in the day give `--rtt-ms`, else half of the wait itself is taken off.»

## 1. Money

| question | answer |
|---|---|
| wrong side | no. Falling stick → `SELL` + `SHORT` above, rising → `BUY` + `LONG` below; the sale is the other way with the same `positionSide` (`send.rs`, `buys`). The test holds both |
| wrong rounding | no. The price goes to the tick away from the market, the size up to the step; both are checked again before the write |
| a jump over 3 % | fills, then sold in the same turn of the loop, dummies off, `DummyFilled` told |
| a fill in part | each new part is sold; a close under 5 $ is taken in hedge mode (3.97 $, `hands.md` 12) |
| the answer lost | the stream's event sells it. Both lost: repair 3 |
| reconnect | as above; the list after the reconnect is a position word, which repair 3 turns into the sale |
| killed between the fill and the state's write | the guard sells it (silence over 1 s); the next start is refused `NotOurs`, rightly |
| killed after the write | the mark holds the fill and its sale: the start passes. If the sale's own event was never heard, its trade is newer than the mark: refused, `--accept-trades-not-in-the-state-file` once |
| a sale refused or lost | `DummyStuck` for a refused one, nothing for a lost one; not sent again; then the guard, see the page's text. Left so: two rare things at once |

**Taken for a lot's order?** State file: no, only the mark moves. Brake, lot rows, `sends-*.tsv`, the comparison with the backtest: no (its files are its own); before repair 3 a late fill is. Order limit: counted, as it must be, and sent only under half of it. Guard: the coin is named before the write. Road table and the real rows of the dummies' table: **yes**, repair 5.

**A real order.** All acts of the core leave first. Held back by a dummy: repairs 1 and 2, nothing else found. An exit, a stop, a cancel of an open lot: no dummy goes on a coin with a lot or an order. The one delay left: the dummy's pulse, signature and write (some tens of µs, as any send) stand before the next print is judged, 300 times a day at most.
Whether the **exchange** makes an order of ours wait behind a dummy of ours in the same coin is not known; a bounce can follow its stick by ms.

**The exchange's rule on expired IOC.** Ours expire all. By the exchange's page the ratio is judged from 5 000 IOC / FOK orders in a cycle; 300 a day is far under it ([Binance, quantitative rules](https://www.binance.com/en/support/faq/4f462ebe6ff445d4a170be7d9e897272), read through a search, not opened).

**False alarm after repair 3:** a stale position word of a lot closed by its stop a moment before could be taken for a fill. Then a sale of nothing is refused, two alarms ring and the dummies end; no money.

## 2. With `dummies` absent

No byte to the exchange changes, and nothing is added before the write of a real order. Left in the path: after the acts one `is_some`; after a real order's write one; one in `tell`, in `beat`, in the turn; the offset is passed on in the clock's periodic check. No file of dummies is made.
The one change of behaviour is the margin alarm, as asked. After the repairs: the prints' memory on the log's thread grows from 1 s to 4 s.

**The `Mode` alarm.** Shares and left-out coins no longer ring. BULLAUSDT is a crypto perpetual, traded and not among the 30 left out (`quiet-2026-12-31.txt`), so it rings on, once an hour, the first time when the past is in and no longer at once. Two limits: the alarm names only the first such coin (as before), and a day whose list leaves BULLAUSDT out is silent.

## 3. Is the wait the right measure

**Stamp - (send + half the calm round trip)** = the way to the exchange over its usual + the hold + the match. It mixes in:

- our line: a resent packet or a slow way that day counts as a hold. Nothing in one dummy tells them apart; many dummies of one ms on several coins do;
- the clock: up to about 2 ms, the same for dummies near in time, so rows of one day compare better than their absolute values;
- the cut of the stamp: -0.5 ms;
- half of the calm round trip holds half of the exchange's own calm work, so a calm wait reads near 0 or a little under it by construction;
- REST / WebSocket: no mix. Dummies and real orders go by WebSocket, but dummies by the second connection, real orders by the first: another address of the exchange may be behind it.

**A better measure is free.** `allOrders` has `time` and `updateTime` for dummies as for real orders (expired ones for three days). `updateTime - time` of a dummy is the very quantity of a real order's row: no clock, no line. Worth a third kind of row later; not for tonight.

**Same place as our real orders?** The same coin, account and road to the matching; the stamp is the matching's own. Not shown to be the same: whether the exchange treats a far IOC, a post-only limit, and a sale that closes a position alike before matching. The real rows beside them are the check, and there are few of them.

**The table will say:** whether the exchange holds orders at sticks, how long, and whether longer with more prints.
**It will not say:** our place in the book's queue or whether we would fill; the wait at 5 %+ sticks we do trade (the dummies go at 3 - 5 % ones and at refused bounces); the sale's wait, 10 - 30 ms later in the same crowd; anything of the crowds where dummies are refused (two in a row, such as «overloaded», end them for the run). A coin gets one in 10 s, so a long crowd is seen once.

## Not checked

That the patch compiles and its tests pass. The exchange's `RESULT` reply of an expired IOC (the documentation says the end is returned at once; the first dummy will show it: `status expired` with both stamps). Whether the exchange holds orders per account.
