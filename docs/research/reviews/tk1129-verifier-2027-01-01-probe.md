# TK-1129 verifier: the probe of five exchange mechanics, 1.01.2027

`RETURN t3/tk1129-mechanics 599365660b3b64930c1d741fd25cf6db240fcea5`: the page's commands take the safety program away before it has sold; the probe can say «flat» too early after a lost connection. Both are a few lines, below.
**Fit to run tonight: yes, this binary, all lines**, if `guard: Flat` is waited for after step 1 and after the probe's end. `c2` and the «send or match» part of `d` will probably give nothing in a calm market.

CI of the head, read by me: GC 53156568044 and Quality 53156568121, success. Read, not run: no order, no build.
Scope vs owner words: «Поищи еще прогрессивные механик вот такого рода взлома» -> five questions, 20 $ orders, a page; the stop itself is not coded. No more than asked.
Speed first: n/a - reading only.

## 1. Money

| what happens | what is left |
|---|---|
| any refusal, silence or half fill in a1 - e | every repetition is bounded; `flatten` cancels conditional, then plain orders of the coin, reads `positionRisk`, `openOrders`, `openAlgoOrders`, sells what the exchange says is held, at most 4 rounds |
| «probe end: flat» | from those three lists, not from the probe's own count |
| `flatten` cannot reach the exchange | «NOT FLAT», the process ends, the safety program fires 1 s after the last pulse |
| the process dies anywhere | the same: it cancels plain orders at once, sells, then cancels conditional ones from its own list; after `Flat` it looks at the positions every 10 s |
| one HTTPS request hangs over 1 s (its limit is 20 s) | no pulse is sent meanwhile: the safety program fires, the probe hears `Fired` and ends |
| the machine or its network dies | **nobody sells**: up to two orders (≈ 40 $) stay, in `c2` a trailing entry may still open. The page does not say so |

- At most at once: 2.1 orders by `may_open` = 42 $; by the code's own steps never over two orders. In hedge mode no sale of the probe can open a short.
- No loop: `arm` 4 tries, a level 2 tries, `flatten` 4 rounds. Orders ≈ 40 in the busiest 10 s (limit 300), weight ≈ 600 in the busiest minute + the safety program's ≈ 300 (limit 2 400): my count from the waits in the code, not measured.

**F1 (page, the largest).** Steps 1 and 2 pasted together kill the safety program before its 1 s of silence is over; the new one starts with a cleared mark and sells nothing until it hears a pulse. The **bot's own lots** then stand with the 10 % stop only, until step 3 is started (its first pulse names only the probe's coin, so the safety program sells the rest and the probe ends). Between 3 and 4 nothing starts it again: what F2 leaves stays, and the bot's start stops at it.

**F2 (`probe.rs`, `flatten`).** With a connection lost, `until` returns at once, so the pauses of 150 and 400 ms are 0. An order sent just before the loss (the exchange held ours 8 - 11 ms) can match after the look: «flat» is said, a position stands. The safety program sells it, unless step 4 kills it first (F1).

**F3 (`probe.rs`, `may_open`).** After `Fired` or a loss in the middle of a repetition of `b`, its second try still buys (up to two orders), then flattens. Nothing should open after that.

**F4 (tests).** The made exchange has `NoGuard`, no lost connection, no failed request, no half fill: no bad end is tested. The table above is by reading.

Not a fault, to know when reading the log: `Real::ask` sends a `POST` again after a cut answer. A conditional order that was taken then reads «refused 400 code -4116»; the same line's `stream NEW` shows it was taken. It is cancelled by `flatten` all the same.

### Code for F2, F3 (format checked with rustfmt; not compiled)

In `may_open`, first line of the body:

```rust
        // after a lost connection or a firing nothing opens, in the middle of a repetition too
        self.alive()?;
```

Before `fn alive`:

```rust
    /// Waits the whole of `ms`, a connection lost or not: an order sent just before the loss has its time to match.
    fn sit(&mut self, ms: i64) {
        let end = self.now() + ms * NS_IN_MS;
        while self.now() < end {
            self.pump();
            self.idle();
        }
    }
```

In `flatten`: `self.wait(150);` -> `self.sit(150);` and `self.wait(400);` -> `self.sit(400);`.

## 2. Does each line answer

«Taken» and «refused <status> code <n>» are told apart on every line, and the whole body is in the log. The times of `b` and `c` are differences of the exchange's own stamps (`T` of the print, of the trigger, of the fill), 1 ms coarse.

| line | in a calm XRPUSDT |
|---|---|
| a1, a2, a5, e | answer does not need the market |
| a3, b, b-over | the level is the best bid, the next sale touches it; 5 s, twice. «level not touched» is a word of its own, so nothing is not read as an effect |
| b-race | 2 repetitions: shows what can happen, not how often |
| c1 | answers |
| c2 | **likely nothing**: 0.1 % back within 15 s, and every 15 s the extreme starts anew |
| d, which price | answers |
| d, price set at the send or at the match | **likely nothing**: only repetitions in which the bid moved within ≈ 10 ms count, out of 5. «moved in 0» = no answer, not «no difference» |

In `b`, a print that came during an HTTPS request is read late; take our sale from «print … read …» in the line, not from the median alone.

Cheapest changes. `c2`: one pair stands for the whole 75 s. Delete `TRAIL_MS` and its comment; in `trailing`:

```rust
            let left = TRAIL_ALL_MS - (self.now() - from) / NS_IN_MS;
            self.until(left, |p| done(p, &buy.cid) || done(p, &sell.cid));
```

`d`: sent right after a move of the bid, and the order that never takes asked 20 times (≤ 28 s). In `price_match`, `for rep in 1..=REPS {` … `self.wait(50);` becomes:

```rust
            // the one that never takes is asked more often: the book must move while the order is in the queue
            let reps = if (how, tif) == ("QUEUE", "GTX") {
                4 * REPS
            } else {
                REPS
            };
            for rep in 1..=reps {
                if !self.time()? {
                    break;
                }
                // sent on a move of the bid: the next one is likeliest then
                let was = self.book_now().bid;
                self.until(1_000, |p| p.book_now().bid != was);
```

## 3. The bot's next start

- **Foreign trades**: without the flag it ends with `NotOurs`. With `--accept-trades-not-in-the-state-file` it does not look at newer trades at all. Enough; safe, because sales of lots the state file holds are still counted (`away.rs`) and an unknown position still stops the start (`preflight::judge`).
- **«this once» is not exact**: the mark in the state file moves only with a fill or a sale of the bot's own (`hands/src/lib.rs:1847`, `:1888`). A restart before the first one needs the flag again.
- **One trap**: if the state file holds an XRPUSDT lot at the stop, the start takes the newest sales of that side, the probe's, for the lot's, and the brake gets a wrong sum. Then another coin for the probe.
- **Conditional orders**: none after «flat». One left over (`pa…`, `ps…`) is nobody's of the bot's: entries stay closed with an alarm.
- **Counters**: at most ≈ 100 of 1 200 orders in the last minute; the bot reads the exchange's own count in every reply.
- Order numbers cannot meet: `pb / pa / pc / ps` against `r / s`, the safety program `g`.

## 4. The page: exact replacements

**Commands, steps 1 - 4** (F1):

```
# before 1: if state.txt in the bot's directory names XRPUSDT, take another quiet coin for the probe
pkill -INT -x alpha-bot-live                   # 1. the bot stops; its silence fires the safety program: all cancelled and sold
#    WAIT for the line «guard: Flat» of the safety program. Without it do not go on: the bot's lots are still being sold
pkill -x alpha-bot-guard                       # 2. only after «guard: Flat»: the safety program anew, its mark cleared
ALPHA_BINANCE_KEY_FILE=bot.key ./alpha-bot-guard /home/bot/guard.sock /home/bot/guard.mark 500 --clear-the-fired-mark   # own terminal or unit
./alpha-bot-live-probe probe --coin XRPUSDT --settings settings --key bot.key --dir probe --send-orders-to-the-real-exchange   # 3.
#    WAIT for «guard: Flat» again, also after «probe end: flat»
pkill -x alpha-bot-guard                       # 4. the probe's silence has fired it: anew, as in 2
```

**Step 5**: «plus, this once:» -> «plus, at every start until the bot's first own fill:».

**«A run is under 6 min by its own clock (no new repetition after that)»** -> «No new repetition starts after 6 min; the last one and the closing come on top».

**After «sells all if the probe dies»**: «If the machine or its network dies, nobody sells: up to 40 $ of the coin and its orders stay until a person closes them.»

**`-4509`** (stronger than `hands.md` 9): «one sent 13 ms after the fill was refused `-4509` («Time in Force (TIF) GTE can only be used with open positions»), the next, also 13 ms after its fill, was taken (n = 2). The words are about `GTE`, which a stop with a quantity and `GTC` does not use.»

**`-2022`** («what is over the position is refused», «the excess is refused»): not known, open question 3 of `wire.md`. -> «what is over the position is refused, cut or expired: not known (`wire.md`, open 3); `b-race` and `b-over` show it. It never opens a short.»

### The design of the own stop: three holes

1. **The stop is refused or unanswered while the entry is taken** (`-2021`, a cut answer, a limit): Form A has no line for it; the lot would be bare. Add to Form A: «Until the stream says `NEW` for the stop, the bot's own sale at the level stays armed; a stop refused or unheard is sent again on the first news of a fill, as in Form B.»
2. **The third sold, or a part fill, with a second lot on the side.** «New first, then cancel the old»: for that moment 2/3 + 3/3 of the lot stand over 2/3 held; if the level is touched, one whole lot's worth of the **other** lot is sold. The exception («nothing is sent while the side holds this lot only») breaks as soon as a second lot joins: the old stop is a third too large. Replace by: «Two stops leave with the entry, 1/3 and 2/3 of it, at the same level. When the third is sold, only the 1/3 stop is cancelled: the lot is never bare, and at most a third of another lot is at risk until the cancel is answered.» Cost: one more order per entry; a third of 20 $ is above the 5 $ minimum. Not counted against `ORDERS`.
3. **«A wait without news»** has no length. Add: «the wait is a number, set from line `b` (its longest trigger to match), before any code».

## Not checked

The exchange's own pages (parameter names `activatePrice`, `callbackRate`, `priceMatch`); the units on the Tokyo machine; that the replacement code compiles.

# Second reading: `6e8c87613d013927bc1257905f0c6e2213d40f01` against `599365660`

`probe.rs` holds my texts for F2, F3, `c2`, `d` word for word and nothing else; fit to run with real 20 $ orders, all lines. Time: `e` stands **before** `d`; after `d` come a3, b, b-over, c. By the waits in the code `d` takes ≤ 55 s, and with every level untouched `c` still starts at ≈ 295 s of 360 (reckoned, not measured): the 6 min hold for every line. `bash /root/launch.sh guard` is in no file of the repository, and `live.md` on `t3/tk1129-quiet` starts the same program otherwise (`/run/bot-guard.env`): before step 3 `run/guard.log` must end with «the mark is cleared»; if it does not, the probe hears `Fired`, sends no order and ends.
Texts only, before any code of the stop (not a reason to hold the head): three and six requests are right, «with this doubling» -> «with this»; Form A still says one stop with the entry's quantity -> «two `STOP_MARKET`s (1/3 and 2/3 of the entry's quantity, …)»; and the joined point lost the part fill beside a second lot -> add «An entry that ends part filled while another lot stands on the side: new stops of the filled coins first, then the two old ones are cancelled; until then the excess can sell the other lot.»
