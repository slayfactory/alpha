# TK-1129: the bot's core - the borders of the modules

The rule is `kb/task/TK-1125/spec.md`; its section 16A wins over 0 - 15. This page only says which file holds which sentence and what it hands on. Types: `bot/src/types.rs` (if a type is wrong or short, change it there, say so in the report, push at once: others read it).

## Laws of the core (`bot/`, no dependency)

- One thread, one state machine: `Timed` in, `Out` out. No clock, file, socket, `async`, log line or thread inside. Time comes only from `Timed::at` and the stamps.
- After the warm-up no allocation: rings and arrays of fixed length, made at the start. No `HashMap` / `BTreeMap`. Coins are indices.
- Prices, coins, dollars: integers of 1e-8, products through `i128`. `f64` only in the MACD and for the stop's share (a ratio). «5 %» and «2 %» are integer comparisons, equality counts (spec 2.2, 4.1).
- No `unwrap`, `expect`, `panic!`, no `[i]` on the hot path without a bound that the compiler sees (the lint budget of `quality.yml` must not grow); a broken inner promise sets a loud flag that stops the bot.
- Each file: a head comment with the spec's paragraph numbers, tests in `bot/src/<module>/tests.rs` or a `mod tests`; each paragraph of the spec that the file holds has a test, the borders (equal counts, strictly more) first. Copy no engine code that carries keys or settings of dead variants: read it, write the one form of version 4.

## Modules

| M | file | takes | gives |
|---|---|---|---|
| 2 | `coin.rs` | D-1's prints of a coin; minute closes; the exchange's file (`tickSize`, `stepSize`, smallest order, `TRADING`, settlement date) | `StepCount` (one pass over a day's prints → `Option<Px>`, spec 1.1); `Rules { tick, step80, lot, min_usd, traded }`; `listed(step80, our price)` (1.3); `Still`: ring of the closes of 240 whole minutes, fed by prints, `quiet(stick's ms) -> bool` (1.6); rounding: `toward_extreme`, `take_px`, `lots(qty)` |
| 3 | `bars.rs` | prints, the clock | `Bars` (0.25 s, start offset 0 - 249 ms, a silent bar keeps the close): `on_print`, `close_until(ms)`, `next_end_ms`; `Macd` (12/104/42 and 6/52/21, warm after 40 x the longest) → `BarEnd`; `Colour { side, from_ms }`: `on_bar(&BarEnd) -> bool` = armed by the cross, true on the first weaker bar (11.2 - 11.3) |
| 4 | `blow.rs` | prints, the clock, `BarEnd` of 6/52/21 | `Blow` a coin: ring of milliseconds (last, low, high, stamp) over 1 s plus the reference; per side the blow, the extreme, 60 s of quiet; `on_print` / `on_clock` → `Bounce { side, sig_ms, reference, extreme, blow_ms }`; `deadline() -> Option<Ns>` (1 ms of silence, 4.2); no bounce after the end of the wave (12.1 - 12.2) and none after the first one of a blow (16A.8) |
| 5 | `size.rs` | reference, extreme, our price, the dollars of the book between extreme and stop (`Option<Usd>`), closed pieces | `stop_share` (9.1), `full_usd` (8.1), border factor x1 / x2 (8.3), `Brake` (14), `Room` (13, 16A.5: open + resting + this one ≤ 500 $ at the send), `Launch` (15), `coins(usd, px)` down to the lot step |
| 6 | `exits.rs` | answers, prints, `BarEnd` of 12/104/42, the clock | `Lot` from the send to position zero: entry with 1 s of life from the exchange's stamp (16A.9), all fills one lot (10), stop from the first fill's price, armed by the first print past our price (11), take a third (10), limit at the stop 100 ms then market (12), colour exit; every exit first cancels the entry's rest and the take; what is left unsold goes again; closed pieces with fees 0.014 / 0.035 % |
| 7 | `sim.rs` | `Act`s, prints, the list of refused sends, a book (`trait Book`) | `Answer`s with their time: the exchange of spec 6, 7, 9A, 10.2, 11.4; `Road { order_ms, news_ms }` = 4, 4; arrival = `sig_ms` + order; an answer is heard at its stamp + news |
| 8 | `bot/replay/` (crate `alpha-bot-replay`, may depend on `alpha`, `alpha-looks`) | the tick store, the engine's stored sends, fills, exits of the same days | runs the core over the tape, writes the table of differences: `send`, `fill`, `exit`, each named allowed difference counted apart (`launch.md` §5 and spec 16A.8, .9, .11) |
| 9 | `main_loop.rs` | `Timed` | the table of coins, order and lot slots of fixed number, who is asked in which order: answers before prints before clock at one `at`; the checks before a send in this order: blind, late, not traded, not ours, busy, room, too small; `deadline()` |

## The account (what `exits.rs` asks of it)

- Closes of orders in doubt may add up to more than the lot holds; the exchange in hedge mode is what refuses the excess (`-2022`). A one-way account would take it and turn the position round: it must be refused at the start.
- A coin on the account that the bot did not buy is sold by market after two words of the account that say the same, asked at least 500 ms apart. The account must be the bot's own.
- `Event::Position.asked` = our clock when the question was written, 0 for a word of the stream: that one only starts `AskPosition`. The row's `updateTime` is the last change, not the time of asking. Every fill message is passed on, also after the `State` / `Cancelled` that already counted it.

In the comparison the feed has no delay (`at` = the print's ms), the order's way is 4 ms and the news 4 ms: the engine's 4 ms row.

## Branches

`t3/tk1129-bot` is the trunk of the bot until it lands on master. Each writer has a branch of their own from it and touches only their own files (`lib.rs` already names all modules):

| branch | files |
|---|---|
| `t3/tk1129-signal` | `bars.rs` first (push at once, others read it), `blow.rs` |
| `t3/tk1129-lot` | `coin.rs`, `size.rs`, `exits.rs` |
| `t3/tk1129-tape` | `sim.rs`, `bot/replay/` |
| `t3/tk1129-loop` | `main_loop.rs`, after the first two |
| `t3/tk1129-live` | `bot/live/`: feed, orders, account, disk |

Speed: `cargo test -p alpha-bot` has no dependency to build: seconds. Build on srv in your own directory (`/root/tk1129-<name>`), never on the owner's PC; CI on the head SHA is the gate.
