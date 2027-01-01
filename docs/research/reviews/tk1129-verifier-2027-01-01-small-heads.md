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

# Second look, 1 January ≈ 19:40 (GMT+4)

| head | verdict |
|---|---|
| `t3/tk1129-quiet` @ 816557a85c8bbc663c49c8b2be2da369281792a4 | LAND; GC + Quality green. **The code is fit to run tonight; the restart list (steps 6, 8, 9) is not: use the text below** |
| `t3/tk1129-tokyo-next` @ ddc268ce67ba8db3d8bffebb2c89edc9fdf11e5d | the content is right; the CI's word is in the final report |
| `t3/tk1129-first-trade` @ 5897ac7891bde745818bcbda1f90fbcadab73315 | RETURN: does not compile, one line lost in the merge |

Scope vs owner words: «почему не сделать полноценный?» - the repair does only what the RETURN asked (F1, F2), nothing beyond.
Speed first: nothing new on the hot thread; the diff touches `warm.rs`, `zip.rs`, tests and texts only.

## 6. The quiet head: `git diff 91815e56c 816557a85`

**F1 is repaired.** Measured on srv with the head's own program (`warm`, all coins, the 31 December archives) in a unit held to Tokyo's
943 MB with no swap:

- **Same numbers:** 510 of 510 steps byte for byte those the live bot (the old program) took this morning.
- **Memory:** 265 MB at the peak with four threads; nothing was killed. Only the packed file is held: the largest of the day is 194 MB
  (MAGMAUSDT), all 510 are 765 MB. After the start one file at a time.
- **Tonight's start downloads nothing:** `steps-of-2026-12-31.tsv` with all 510 coins is already in `run/live`.
- **A broken or cut file** (by reading, and the CI's tests): a line in the terminal, no step for that coin, asked again in 10 min; no panic.
- **The archive hour of 2 January** (a bound, not a measurement): Tokyo's start took 131 s with four threads, at least 51 s of it the closes
  (515 at 100 ms), so the archives took at most 80 s and one thread at most 5.3 min. Entries open at most ≈ 16 min after the files are out
  (10 min to the next ask + the pass): ≈ 07:39 UTC at the 31 December hour. The closes asked for after a silence wait behind that pass.
- srv took 343 s for the same start at a load of 20 - 30; not a measure of Tokyo.

**F2, the list followed literally, stops a good start.** Two lines it forbids come at every start (the live log of 12:20 UTC):
`alarm Mode(Coin(73))` (BTCDOMUSDT, not ours; again each hour) and `clock entries closed … None` (26 s later `entries open`). And both
programs are units there by the coordinator's start script (`Restart=always` for the guard; the machine itself was not entered): a guard
ended by hand is up again in 1 s, with the old file and the mark not cleared. The running build prints no `listened to`, so «29 fewer» has nothing beside it.

The way back holds: state, risk, mark and steps files have the same code in both builds; only `settings` must go back first, as step 11 says.

Replacements in `kb/task/TK-1129/live.md`. Steps 6, 8, 9, 10:

```
6. As root: `systemctl stop bot-live`, wait for `inactive` and its last line in `run/live.log`. The guard fires at the silence: that is normal. `systemctl stop bot-guard` (not `kill`: the unit starts it again in a second). The account: flat, no stop left.
```
```
8. As root: `echo 'CLEAR=--clear-the-fired-mark' > /run/bot-guard.env; systemctl start bot-guard; rm /run/bot-guard.env`; `run/guard.log` ends with «the mark is cleared». Then `systemctl start bot-live`: the same command and the same `--dir run/live` as before (there are the state, yesterday's steps and `woken.tsv`).
```
```
9. The first five minutes, only the lines after this start (both logs are appended to). `run/live.log`: «833 coins, 486 listened to» (515 of ours less 29; a few more or less if the exchange listed or stopped a coin); no `NotOurs`; no `ALARM` but `Mode(Coin(73))`, which is BTCDOMUSDT, not ours, at the start and once an hour. `events-*.log`: `left out day=2026-12-31` with 30 names, `connection 0 Up`, `connection 1 Up`; no `alarm` but the same one; no `wake reading failed`; `clock entries closed … None` once at the start, then `entries open` within two minutes (26 s on 1 January) and not closed again (the gate goes by the quickest print of each minute, and the large coins' are gone). `free -m`: some memory free.
```
```
10. No entry for 17 min 20 s. On 2 January none from 00:00 UTC until ≈ 16 min at most after the exchange's files of 1 January are out (those of 31 December came at 06:40 - 07:30 UTC): a day begun in its middle has no steps of its own.
```

The comment of `unstepped` in `warm.rs`, «nothing waits for theirs»: the rules of all coins go to the core after the whole pass, the left-out
coins' files included. Harmless (they are in the 5.3 min above); to be put right when the file is next touched.

## 7. The Tokyo notes: ddc268ce6

Against a plain merge of 2d2f5f77b + f9b21149b only `В-409.md`, `В-410.md`, `TK-1129.md` and `first-day.md` differ; all four texts and «Next» 5 - 7
are in as given, no conflict marker is left. Nothing to change.

## 8. The first trade: 5897ac789 - RETURN

The stop search, its test and the five texts are in as given. The merge lost the end of `road_day` (`bot/replay/src/main.rs:582`), so the
program does not compile (E0308; Quality and three of the four GC jobs are red). My first reading of the merge missed it, the CI found it. The exact text:

```
    print!("{}", road::table(&sends, &events, &orders)?);
    Ok(())
}
```

No test of the joined head has run yet; the CI of the repaired SHA is their first run. With this line and a green CI it lands, no third look.

## Not checked in the second look

Tokyo was not entered: the units' text was read in the coordinator's script, not on the machine. The time of a one-thread pass there is a
bound, not a measurement. A real broken file from the exchange was not met.

## 9. The repaired heads, 1 January ≈ 19:40 (GMT+4)

- `t3/tk1129-quiet` @ 4a94a1f2a1996d8d3a7d72fac4397af2e7d36a54: against 816557a85 only steps 6, 8, 9, 10 of the list in `live.md`, word for word
  the texts of § 6. The program is the one built at 816557a85. The list can be followed as it stands.
- `t3/tk1129-first-trade` @ 63dc24e0eaf9cfc0867b792ba116228b1ad49f3b: against 5897ac789 only the line of § 8.

Both are right in content; they land with GC + Quality green on these SHAs (the final report has the CI's word).
