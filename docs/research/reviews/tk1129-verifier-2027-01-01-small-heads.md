# TK-1129 / TK-1125 verifier: four small heads, 1 January 2027

- RETURN t3/tk1129-first-trade 5043c0ac6561b47a6e14a2b1b7fc522b29ac870e: the trade repeats to the ms; the reader gives a wrong road for a take and for a dip before the fill; the page calls an inference "the queue" and does not say it is one trade.
- LAND t3/tk1129-queues f9b21149b77ac78c6a670c287f9c9d5191ede76b
- LAND t3/tk1125-new-variant-text 4b7fe0c69c116101c5765db44fdcc5ae2373c0d7
- RETURN t3/tk1129-tokyo-next 2d2f5f77b3916e39bbd87d2eab1469ffa9713045: four texts, no code; "Not documented" stands on pages that came empty.

Scope vs owner words: «на основе одной сделки можно анализировать rtt и поведение кода» -> one trade, one reader, one page; «Делаем. Поищи еще» -> an order and five ideas, nothing built; «перепроверь спеку» -> C's section only. No more than asked.
Speed first: reading and green CI; the reader alone was built on srv (17 s) and its tests run twice (under 1 s each).

GC and Quality are green on exactly these four heads.

## 1. `t3/tk1129-first-trade` @ 5043c0ac6

**The trade, recounted from the copy on srv by my own script:** entry received +2, 935 taker sells below 3.33576 at stamps 2 - 10 and none at 11 - 12, our 5 coins +13 (trade 317470061), the only print at or through 3.29404 is 3.29395 at +22, sale received +24, our 5 coins at 3.34131 at +30 (trade 317471001). No id is missing and no stamp runs backwards. 75 / 484 / 28 / 51 prints, both pauses, 48 reads and the bench's figures repeat.

**Is "the exchange's queue" the right name?** The wait is measured, the queue is a reading.

| what else could make the gap | state |
|---|---|
| the order stood in the book | no for the entry: 935 sells passed below it. No for the sale: a limit 1.4 % under the market |
| two clocks at the exchange | no: 0 ms on XRPUSDT; and MAGMAUSDT's prints were as old as all coins' that minute (2.35 against 2.3 ms at the middle) |
| a constant delay of every order | no: the two stamps are equal in calm |
| a slow check of account, position or `reduceOnly` under load | **not excluded** |
| the order's kind | **not excluded**: all calm takers were MARKET, ours here are a post-only and a crossing limit. 60 resting post-only limits in calm: 0.12 ms at the middle, 5 at 99 % (`delay-tail.md`) |
| this coin's engine, slow in calm too | **not excluded**: never measured |

**The XRPUSDT orders are 9, not 10** (9 MARKET orders, 13 fills, all with equal stamps; the coordinator's own list of 14:25 UTC). The chat and two briefs say 10 of 10. The page does not name them at all, so its "queue" has no support on it.

**Does one trade support a sentence about all sticks? No.** The page has no such sentence, but does not say so either.

**Two faults of the reader** (shown on a made day; the live trade's two rows do not change):
- a **take** (the third at +2.5 %) gets the first print after the entry as "its" print: road 3 ms where there is none. The trial day's 20 $ orders do have takes;
- a print through the stop **before the fill** is taken as the stop's: road 36 ms in place of 2. In this very trade the price was 3.30 at +10, 0.2 % over the stop.

In `bot/replay/src/road.rs` replace the first five lines of the stop's search by:

```rust
            // a stop (its price is on the losing side of the entry's): the first print through it from the fill on
            let losing = |e: &&Order| if o.buy { o.px > e.px } else { o.px < e.px };
            let stop = entry.filter(|_| o.px > 0).filter(losing).and_then(|e| {
                coin_prints().find(|p| {
                    p.t_ms >= e.updated
```

At the end of `bot/replay/src/road/tests.rs` (fails as pushed, `["6", "10", "0-"]`; passes with the repair, the two old tests too):

```rust

/// A print through the stop before the entry was filled did not ask for the sale; a take has no print that asked for it.
#[test]
fn a_stop_is_read_from_the_fill_on_and_a_take_has_no_print() {
    let mut sends = format!(
        "send\t1\tAUSDT\t{BASE}\t{}\tShort\n",
        (BASE + 4) * 1_000_000
    );
    sends += &print_row("AUSDT", 6, "204000000", 1, 1);
    sends += &print_row("AUSDT", 13, "200000000", 2, 1);
    sends += &print_row("AUSDT", 40, "203000000", 3, 1);
    let orders = order_line(1, "SELL", "GTX", "FILLED", "2.00000000", "1", [2, 13])
        + &order_line(2, "BUY", "GTC", "NEW", "1.95000000", "0", [16, 16])
        + &order_line(3, "BUY", "GTC", "FILLED", "2.03000000", "1", [42, 48]);
    let r = rows(&table(&sends, "", &orders).unwrap());
    assert_eq!(road(&r[1]), ["-", "-", "0-"]);
    assert_eq!(road(&r[2]), ["40", "2", "0-6"]);
}
```

**Texts of `first-trade.md`:**

1. «Where each ms went», from the table's first row to the sentence of the 30 ms:

```
| signal print → entry at the exchange | 2 | the road: the exchange's publishing, the news to us, our program, the order's way |
| entry received → in the book | 8 … 11 | held at the exchange |
| filled → stop print | 9 | the market |
| stop print → sale at the exchange | 2 | the road, the same parts |
| sale received → matched | 6 | held at the exchange |

Of the 30 ms: the road 4 (our program some tens of µs a send, bench below), held at the exchange 14 … 17, the market 9 … 12.

**That the exchange held the two orders is measured; that it was a queue is our reading.** 935 taker sells went below our price
while the entry was already received. In calm nothing is held: 9 of 9 XRPUSDT market orders of 20 $ the same day have `time` equal
to the match. The likeliest cause is the coin's own line of orders: 1 228 trades of it were matched at stamps 2 … 10. Not excluded: a
check of the account, the position or `reduceOnly` that is slow under load; the order's kind (market orders in calm, limits here);
this coin in calm, never measured. "Queue" below and in the reader's column is short for this wait.

**It is one trade.** It shows that such a wait exists and how long it was for two orders at 14:08:00. It says nothing of its length or
frequency on other sticks, nor whether it grows with the crowd: that needs this row for every order of the trial days.
```

2. «Our clock …», the sentence on the offset: `The run measured its offset at -0.1 … 1.0 ms (127 readings) from round trips of 1.4 … 2.3 ms, so ±1 ms is its own limit.`
3. First pause, last cell: `the entry had left at +2.74; one read (75 prints, +3.71) came normally after it`.
4. The bullet on the lump's age: `The lump of +7.17 was 3 … 5 ms old when read; that minute's prints of all coins were 2.3 ms old at the middle, 3.6 at 99 of 100 (the run's middle minute: 2.0 and 3.4). The second pause's prints were 2 … 4 ms old.`
5. The bullet «It is not one read's work», add: `The 3.01 ms is nearly the whole first pause, so a wait inside our machine is not excluded by it; it is ordinary for the run (the middle minute's worst is 3.5).`

"About 1 ms late" of our clock holds: both orders together allow 0.5 - 1.3 ms with an order's way of 0.4 - 0.6.

**Conflict with head 3** once that is landed: `bot/replay/src/lib.rs` and `main.rs`. Keep both sides:

```
//! [`live`] sets the dry run's record beside them; [`sticks`] counts how late an order would have reached the variant C's sticks;
//! [`road`] sets the live record beside the exchange's stamps.
```

The command lists end with `| spoil | sticks | road`; `use alpha_bot_replay::{engine, live, road, spoil, sticks, Core, Stub};`; both help lines, both functions (`late_sticks`, `road_day`) and both arms of the `match` stay.

## 2. `t3/tk1129-queues` @ f9b21149b

All twelve texts are in `queues.md`, by a comparison of the words. Since my record only that file changed: the twelve, a line at the top that names the record, and «State and Next». Nothing else.

Stale by now, no reason to wait: «the bot today takes the name's first for both» and § 6 item 1. Each line on its own address is on master since 3a993664f.

## 3. `t3/tk1125-new-variant-text` @ 4b7fe0c69

Both texts of § 1 are in `spec.md` letter for letter; nothing else changed since 11b9ea34a. `launch.md` «Ladder» and `main_loop.rs:740` say what the text points at.

## 4. `t3/tk1129-tokyo-next` @ 2d2f5f77b

- § 2's texts are all in, and the red test is green.
- Quotes: `В-409` (two new) and `В-410` (four) are verbatim, the hours right (13:41 and 13:43; 14:38 - 14:40 UTC).
- The first trade's lines equal item 1. +0.0161 $ = 0.0278 less 0.02 % and 0.05 %; the bot's +0.0196 is in its `Closed` note.
- "Back at once" (10 s, 2 %, 60 s) equals `live.md` of `t3/tk1129-quiet`. `quiet.md` is a dead pointer until that branch lands.
- **33 + 1 - 5 is 29, not 30:** the list also holds LYNUSDT.
- **"Not documented" has nothing behind it:** six pages of the exchange came empty (202, 0 bytes), two searches returned titles only.

Replacements. `В-409.md`:

```
The program's own count through 31 December gives **30 names** (`kb/task/TK-1129/quiet.md`): against the 33 below + ID and LYN (the one name
the program holds itself), - AVNT, PROVE, ZEN, JUP
```

`В-410.md`, the head of the list, the end of 1, and 4:

```
**Put together from our own notes and the titles of two searches (no page of the exchange opened), each a hypothesis until measured** (a measurement = 20 $ orders on XRPUSDT in Tokyo while the trading bot is down for a
```
```
one with a quantity and `GTC` may stand before it. Whether it is taken is not known: the exchange's pages came empty to us.
```
```
4. **The exchange sets the price when the order comes out of its queue** (`priceMatch`): ours is 10 - 13 ms old by then (one trade). Whether it is set then or at the receipt is not known.
```

`first-day.md`, the last sentence of the first trade:

```
The wait at the exchange (8 - 11 and 6 ms; one trade, a queue by our reading) is counted over the year on `t3/tk1129-exchange-queue`.
```

With these texts and a green CI the head lands; only the diff to this record needs a look.

## 5. Merges (2, 3, 4, 1 on b7413d6e2)

2 and 3 are clean. 4 conflicts in `kb/task/TK-1129.md`, «Next». Keep:

```
5. The owner's words for step (b) are given (В-408): machine, key, 101 $ on the account, 20 $ orders on all coins. Larger sizes need their own word.
6. The lot's own stop on the exchange and the other mechanics of В-410: the probe in Tokyo in a restart's window, the year's count with the exchange's queue (`t3/tk1129-exchange-queue`), then the bot.
7. The queues that widen the round trip ([queues.md](TK-1129/queues.md), counted and verified): next — an open lot on late news, `tcp_rmem`, the per-line log; the split probe decides splitting. Two addresses for the price lines are on master.
```

1 conflicts with 3 as said in § 1.

## Not checked

The burst bench was not run again (its log was read); the 0.5 % of stolen processor and the 853 segments are the executor's (Tokyo not entered); the commission rows of the account; the exchange's documentation itself.
