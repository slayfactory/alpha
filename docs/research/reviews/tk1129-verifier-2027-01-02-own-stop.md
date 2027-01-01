# TK-1129 verifier: the lot's own stop on the exchange, 2 January 2027

**RETURN `t3/tk1129-own-stop` @ `c37d1b2e11e5f581088bd6b6a329fd398f7211e0`: three repairs, each a few lines, all only with the setting on.** With `off` or no line the branch sends the same bytes as `fab8f4f72`. No way was found to turn a position over or to lose a lot. GC (53196874078) and Quality (53196874124) are green on exactly this head; the merge with master is clean.

- Scope vs owner words: «Аааа нихуя себе прогрессивно. Делаем.» · «Блин ну прогнозы крутые. Делай»: an own stop with the entry, off by default. No rule of an entry changes. The market order at the level is an exit that version 4 was not counted with (the page says so itself).
- Speed first: n/a — reading, the CI result and my own walks on srv (each under a minute, the byte comparison about 3 min).
- How checked: the code read in full; the whole program (core, hands, guard) against a made exchange **that fires own stops as the probe measured them** (the branch's own fake never triggers one, so no test of the branch runs touch, sale and flat through the hands). Attack: `kb/task/TK-1129/own-stop-attack.rs.txt`, its exchange `own-stop-attack-fake.rs.txt`. All numbers below are measured on that made exchange, not on Binance.

## The three repairs

| # | what is wrong | measured |
|---|---|---|
| **1** | **An entry the hands hold back starts a flood of requests about its two stops, which never left.** | one limit word, no other fault: **110 held entries gave 2 425 requests (22 each), 1 135 in the first 10 s, 2 287 in 60 s**; with `off` none |
| **2** | **A stop the core has given up is never cancelled** (its `NEW` was lost in a cut). | with repair 1 in (without it the walks hardly trade): 3 of 9 walks end with stops left, 2, 6 and 6; the longest stood 276 s with no lot; **1 sold coins of a later lot** |
| **3** | **A timeout (408, -1006, -1007) is read as «refused».** The exchange may have taken the stop. | the stop stands until the next list: 140 ms in the walk, where lists are constant; up to a minute live (by reading) |

**1, the cause.** The hands answer three acts in a row: entry refused, stop refused, stop refused. The core hears the first and cancels both stops. Then it hears the stops' own refusals and takes them for refusals of the cancel, so it cancels and asks about orders that do not exist for about 3 s, longer when answers are lost. They go by the order connections, because the hands have no row of them.

It strikes in a crowd, when our order limit holds entries back (with own stops that limit comes at 80 entries in 10 s, not 240). The address may use 2 400 a minute by the repository's own number, and these requests are in no count of ours. Past it the exchange refuses everything, closes too. In the walks with random faults the bot was nearly shut out: 45 and 17 lots with own stops, 630 with `off`; after the repair 521 and 542.

`bot/src/exits.rs`, `rejected`, after the `in_doubt` check (line 1475):

```rust
        // the hands' word that the stop never left: it may come after the cancel that the refused entry made
        if s.kind == Kind::OwnStop && !s.accepted && matches!(code, 0 | -1015) {
            return self.dead_unsent(i, code, at, out);
        }
```

Measured after it: 2 requests a held entry (the first two cancels), none later.

**2.** `bot/hands/src/own.rs`, `own_listed` (line 301): a row of the book is no proof that anybody still wants the stop.

```rust
        // the core may have given it up: nobody else would cancel it
        let open = self.ledger.row(OrderId(client.n)).is_some_and(|r| r.open);
        let alive = open
            && client.start == self.writer.start()
            && self.own.row(client.n).is_some_and(|r| !r.dead);
```

**3.** `bot/hands/src/own.rs`, `own_answered` (line 257):

```rust
            // 408, -1006, -1007: the exchange may have taken it
            let silent = status == 408 || matches!(code, -1006 | -1007);
            let refused = (400..500).contains(&status) && code != TWICE && !silent;
```

**With all three, every walk ends flat with nothing standing** (9 with own stops, about 1 500 entries each); the longest stop without a lot 20 s, none sold another lot. The branch's own tests of core, hands and wire pass on the repaired copy (312).

Tests to add: the core told `Rejected` for the entry and then for both stops sends nothing after its first cancels; the made exchange of the repository triggers own stops (mine may be taken as it is); a walk with own stops on that ends with none standing.

## 1. Money safety

| case | what happens | proof |
|---|---|---|
| (a) stop and our sale together | no turnover: in hedge mode a close only reduces, the excess is refused or cut. A taken stop holds its coins back from our own sale for 60 ms, then cancel, 60 ms more, then market | probe `b-race`, `b-over`; walks: up to 16 cut. The made exchange refuses and cuts as the probe saw it, so the walks alone prove no more than that |
| (b) stop fires before the fill is heard | the lot is marked stopped; at most a third more is sent at market and is refused or cut | `stopped_out`, `close`; walks |
| (c) part fill, cancel; the third sold while 2/3 fires | the stops take what is there; only the 1/3 stop goes off | branch test, walks with part fills |
| (d) MACD exit while a limit stop rests | the exit stays a stop; cancel 100 ms after the trigger, the rest at market | `fired`; calm walk: touch to flat 117 ms at the median, 122 at most |
| (e) no answer, 429, `NEW` lost | our sale at the level stays armed. Repairs 2 and 3 | `worse_*`, `timeout_*` |
| (f) restart, death | restart: gone in 76 ms, with and without a lot, setting on or off. Killed bot: guard leaves 0 stops and 0 coins within 4 s | `restart`, `killed` |
| (g) stop left, then a new lot of the coin and side | no new lot while a stop is unconfirmed; the hole is repair 2 | `Lot::done`, `stale_fired` |
| (h) 10 % stop, guard | both as before; guard never fired in the walks | 0 guard orders |

**Whole machine dead:** with `market` both lots were closed at their level. With `limit` the price jumped over the level, the order stayed unfilled, and one lot, filled just before, had no 10 % stop yet: its coins stayed. `limit` therefore needs a living bot; `market` does not.

## 2. Off = as before

The repository's eight whole-program tests on both heads, every request printed: **55 909 requests, 12.5 MB, byte for byte the same.** Signatures and ids are in the comparison.

## 3. `limit`, rounding, small thirds

Trigger = limit = the plan's stop price, rounded towards the fill (long up, short down), for both modes. The rest goes at market 100 ms after the trigger's stamp. A third is rounded down to the step; if it is zero or under the smallest order, **one** stop for all coins is sent. At 20 $ a third is about 6.3 - 6.7 $, over the 5 $. With one stop and the third already sold, the stop is larger than what is held: `market` is cut (probe, 2 of 2); `limit` was never measured, a refusal leads to our market sale.

## 4. Counts

- An entry costs 3 orders. Entries stop at 240 in 10 s and 960 a minute of the exchange's 300 and 1 200: **80 entries in 10 s, 320 a minute**. Above that no own stop leaves. Trigger dummies already stop at 150 and 600.
- Cancels cost no order. An entry makes 2 `POST` and up to 2 `DELETE`; they are not in our own weight count. The flood of repair 1 is not either.
- Two REST requests at a time: for 10 entries at once the last stop leaves about 100 ms later (model, 10 ms a request); until `NEW` our own sale is armed.
- Hot path: no allocation with the setting on (the branch's join test, green in CI). Each answer, cancel and question scans 256 rows, a few us (model).

## 5. Before it is switched on

**Neither `drill` nor `probe` runs the whole road.** `probe` line a4 sends a market entry with one stop by its own code, not the hands'. `drill` uses the hands but never turns own stops on and throws their words away (`Told::Own(_) => {}`). A live run refuses `--coins`, and a calm coin gives no signal.

**Missing: one step of `drill`** (with the repairs; about 60 lines, a guess), on when the settings file says `own_stop market` or `limit`:

1. `hands.own_stop(settings.own_stop)`; `Told::Own` goes to the record.
2. A post-only long of 20 $ and, in the same turn, two `Kind::OwnStop` (1/3, 2/3) 3 - 5 ticks under it; after the fill the third's sale at +2.5 % rests too (a stop firing beside it was never measured).
3. Both `NEW` within 5 s; fill; touch within 10 min; both triggered and filled under our id; nothing held; no order, no conditional order of the coin on the exchange's lists.
4. The same 3 % away, cancelled unfilled: both stops gone from the list.

Command, as for the drill now, bot stopped and account flat, on one calm coin, then a second one; first `market`, then `limit`:

`alpha-bot-live drill --settings FILE --key FILE --coin SYMBOL --dir NEW_DIR` with the same flag for real orders as the probe.

**First 10 minutes with all coins on** (`own-stops-DATE.tsv`, `events-*.log`):

1. Every filled entry has two lines; `code` 0, `new_ms` filled within 50 ms of `sent_ns`. Without `NEW` on more than 1 of 20: off.
2. An entry that ended unfilled: both lines `canceled`. No `-2011` alarm in series (that is repair 1's sign).
3. A touched stop: `triggered_ms` and `match_ms` close to `touch_ms`, status `filled`, nothing held after it. `rejected` with coins held: off.
4. The exchange's list of conditional orders against our lots, at minute 2, 5 and 10: **no own stop for a coin and side without a lot or a resting entry.**
5. No `Paused`, no «our order limit», guard silent.

**Way back:** the **same build** with `own_stop off` and a restart: the start cancels what stands (76 ms in the walk) and sells the lot, as every restart does. Do not go back to the older build directly: it refuses the line `own_stop`, and a `state.txt` with a row `own` reads as not whole.

## Small, no RETURN

- `mechanics.md`, «Not measured: the triggered order's `clientOrderId`»: measured since, 8 of 8 in the probe's log, the same id.
- `mechanics.md`, «a stop rejected before the fill … one new stop per part at the first fill»: not if the refusal is heard after the fill; then only the bot's own sale remains, as today.
- A stop on the list that never heard its `NEW` could be told to the core as taken: no second pair would be sent. Before the repairs four stops stood for one lot 3 - 5 times in three of the walks, after them at most once (the excess is refused or cut).

## Not checked

Nothing here ran on the exchange. Not measured: a stop firing while the third's sale rests, `limit` over what is held, `DELETE` under load, the wait of 60 ms in a rush. How many entries a real crowd makes us hold back: not counted.
