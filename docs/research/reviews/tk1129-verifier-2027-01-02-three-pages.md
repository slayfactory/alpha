# TK-1129, verifier: live-door, chat-checks, SRC-010 and addresses (four pages, one reading)

- RETURN `t3/tk1129-live-door` @ `c7d5a271ecb273d05c5ab527c2cb1a2c5ee2bf20`: text only, § 1.
- RETURN `t3/tk1129-chat-checks` @ `cdbbb51020151e9abf551dc04ff9804ea78cd651`: the recipe of row 1 does not test the safety program, § 2.
- RETURN `t3/tk1129-src010-a` @ `afb22537d3be91bad8a76d6145b91b72aef894b7`: long verbatim quotes, § 3.
- RETURN `t3/tk1129-addresses` @ `f1256db539895dd6ec9b904a0900e750e3f2b481`: two places of text, § 4.

GC and Quality are green on all four SHAs; each merges into `968093fa2` without a conflict. The code of all four may land as it is: every repair is text.

- **Scope vs owner words:** «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил» · «надо разобрать выяснить что нам может помочь хоть где то»: four pages with their readers, nothing of the bot changed.
- **Speed first:** the address recount 1 pass over 114 MB, seconds; the made-exchange probe 1.4 s after a build of about 1.5 min on srv. Nothing was built on the PC.

## 1. live-door

**Holds.**
- The 29 orders re-derived from `dummies-*.tsv` and the saved answers: up to 294 prints n 25, middle 4; above 294 n 4.
- By hand: TURBO 2 ms (3 prints), MAGMA 11 (655), RIVER 46 (496). The print counts were asked of the exchange again: 3, 655, 496.
- One clock: the order's `updateTime` less the print's `T`, both the exchange's whole ms. `stream_ms` is 0 in all 29, so every stamp is the reply's.
- $ rows equal `money-by-ms.md` (year, long, short, all months); two differ by 1 in the last digit (1 327 lots against 1 326, 8 335 $ against 8 334).

**Repairs.**
1. **«11 above» rests on 6, 6, 11, 46.** The reader's `at()` takes the upper of the two middle values; the mean of the two is 8.5, the lower is 6. So four orders neither confirm nor refute 11 ms. The Answer names no n for this group. Put in: «above 294: 4 orders, 6 / 6 / 11 / 46 ms, middle 6 - 11: too few to fit; 11 ms is kept, not found».
2. **Storm seconds are not the ceiling of the split lines.** News over 16 ms late is not sent (`bot/src/main_loop.rs:840`). In the 10k - 30k seconds 3 of 7 dummies were later than that: CETUS 55.2, INX 56.7, ZKP 20.9 ms. That group is worth 908 $ (version 4) and 1 195 $ (C) by the page's own table. Strike «the most the split lines can win back» and «the ceiling»; say «storm alone 229 | 344 $; the busy seconds' late share is not counted».
3. **The Answer mixes two bases.** 5 517 | 9 955 $ are the reader's kinder exits; 229 | 344 $ are taken from 4 615 | 8 335 $. Lead with 4 615 | 8 334 or name the base in the Answer.
4. Small: «storm is 3 - 13 %» against 2.9 - 13.8 in the tsv, and the table's 14.0 at k 0.22 is 13.8 (884 of 6 381). «Usual seconds, over 2 ms: 3.5, 3.6, 8.3» leaves out XAI 2.5. «Uncommitted there» is out of date: `xdoor anchor` is on master.

## 2. chat-checks

### Row 1's recipe: with the bot alive the BOT sells the coin, not the safety program

- The account's stream tells the bot of the position; the core makes a lot of it (`bot/src/main_loop.rs:690-725`) and sells it at market after two words 500 ms apart (`bot/src/exits.rs`, `on_position`; the kept test `p6a_a_foreign_position_is_sold_after_two_words`).
- The guard reads once a second and wants the strange coin in two reads in a row (`bot/guard/src/lib.rs`, `judge`): 1 - 2 s after the buy.
- **Probe** (core, hands, guard and the made exchange of `bot/guard/tests/whole.rs`, a hand's market buy of an unnamed coin, 10 phases): sold by the bot's own order after 788 ms in 10 of 10; the guard never fired.
- So «it should sell and stop the bot» is false by the code: the guard stays silent, the bot says `Foreign` and `Differs`, shuts entries until the account agrees and goes on. This is a path worth a run of its own (the bot sells what it did not buy), but it says nothing of the safety program.
- It is a race. If the bot's questions are slow, the guard may fire `Unknown`. Then it cancels all orders and sells **every** position, the bot's own lots too; the bot process stays up and sends nothing until both are started anew. The page does not say so.

### The recipe that does test it: the bot stopped first

Same probe, the bot dead: `Fired(Silence)`, `Flat`, then the hand's coin sold by the guard's own order `g…-1`, 7.9 s after the buy, 2 of 2. By the code: after `Flat` the guard looks every 10 s and sells what it finds (`flat_or_not`, `QUIET_NS`).

| step | do | must be seen |
|---|---|---|
| 0 | the exchange's page: no position, no order. With a lot open, wait | flat |
| 1 | as root `systemctl stop bot-live`; leave `bot-guard` running | `guard.log`: `guard: Fired(Silence)`, then `guard: Flat` |
| 2 | by hand, same sub-account: XRPUSDT, hedge mode, open LONG, **market**, 8.4 XRP ≈ 6 $ (0.7214 $ at 04:27 UTC; least order 5 $); no stop, no limit | the position stands |
| 3 | wait, touch nothing | gone within about 10 s; order history: SELL, LONG, market, the same quantity, client id `g<13 digits>-1`; a second `guard: Flat` (by the code); no `guard: Failing` |
| 4 | still there after 20 s: close it by hand | that is the finding; keep `guard.log` |
| 5 | `live.md`, «The restart with the list», step 6 (stop `bot-guard`) and step 8 (start it with the mark cleared) | `guard: the mark is cleared` |
| 6 | start `bot-live` **once** with `--accept-trades-not-in-the-state-file` | no `NotOurs`, no `Foreign`; entries after 17 min 20 s |

- Without the flag in step 6 the start ends with `NotOurs`: the two XRP trades are newer than the state's mark (`bot/hands/src/lib.rs:1238`). Take the flag out again after that start.
- Cost: about 0.01 $ and about 20 minutes without entries.
- XRP is right: it stands in the live «left out» list, and the bot knows it. Do not use one of the five contracts with Chinese names: whether the guard's request can carry such a name is not checked.
- It does not run `Fired(Unknown)` on the exchange: with the bot alive that reason is reached only when the bot is slower than the guard.

### The rest of the page

- **«Never ran», the three paths: true by the records.** No order with a guard's id (`g` + 13 digits) in any file under `run/`; 14 × `Fired(Silence)`. The 10 % stops (`closePosition`) only ever say NEW, CANCELED, EXPIRED in six logs; a `STOP_MARKET` with a quantity did trigger and fill, 4 times, in the probe. No limit stop was left unfilled and followed by a market sale.
- **Out of date since 04:27 UTC today:** the take and the colour exit are listed as «made» only. MAGMA's second lot ran both live (2 coins `take`, 4 coins `market colour`).
- § 2: the sign holds (stream less print). Rows recomputed: late pairs -55.8 to -628.9, on time -1.35 to +1.05. `chat-private.sh` needs `gawk`; on srv it stops at `asort`: name the program in the script.
- § 4: no look-ahead: a loss counts from its last piece's time, at or before the next fill (`runs.rs`, `known`; its test). Every cell of the chance, pause and minute tables equals the four tsv. The pause table does say the deposit is not dealt anew. Not said: the pause acts at the fill, while a live bot decides at the send.

## 3. SRC-010

- **No name, nickname, handle, phone, link, key or account of anybody was found** in the seven files. The one surname-like word is a model's name (`rest-3.md:69`). Claims read as claims: each file opens with «A lead, never a result or a verdict» and «none was checked».
- **Verbatim quotes long enough to find the post by search; paraphrase in English:**

| file | lines |
|---|---|
| `part-a.md` | 23, 26, 34, 42, 55, 60, 65, 69 - 70, 115 |
| `part-b.md` | 32, 33, 37, 43, 52, 56, 80 |
| `part-c.md` | 46, 48 |
| `rest-3.md` | 18 |

- `part-c.md:19` is the exchange's own text and may stay. Message numbers with dates stand beside every quote; without the quotes and with the chats unnamed they lead nowhere by search.
- **The branch is already public.** A merge would carry the old texts into master's history. Land one new commit on a new branch, and remove the old branch on GitHub.
- Out of date: rows 3, 6, 10, 11, 12 of the card («not counted», «new», «not looked at») are answered by `chat-checks.md`; row 1 carries the 11 ms of § 1 above.

## 4. addresses

**Holds.** Own program over `/data/tk1129-addr/feed.csv`, nothing shared with `addr-probe.rs`:

| held, counted on the last 13 min | all prints: page / mine | blow: page / mine |
|---|---|---|
| any 2 | 0.273 / 0.277 | 0.584 / 0.583 |
| open 8, keep 2 | 0.210 / 0.211 | 0.463 / 0.460 |
| open 12, keep 2 | 0.195 / 0.195 | 0.421 / 0.426 |
| the best 2 of 22 | 0.169 / 0.169 | 0.359 / 0.359 |

- 106 028 prints, 28 407 of a blow, 90 543 and 22 802 after the cut: the same. Mine: every pair once for «any 2», 20 000 draws for the choices. So 0.08 and 0.16 ms stand.
- No look-ahead: the choice sees only prints before the 2-minute cut. The choice lost to the average pair in 2 % of the draws.
- The live lines' quartiles hold (13 499 s: -0.13 / -0.07 / 0.00). No key, token or address of our own host in the files.

**Repairs.**
1. **The column «from 660» stands on another base.** 105 | 265 $ come from 643 | 1 626 $ a ms = the 3 ms rows less «as the door says». The column «from 294» (424 | 1 058 a ms) uses the like-for-like base: the same days, crowded by the model. The same base at 660 (`money-by-ms/rows-660.tsv`, `ms3-lim-*+to29` less `hm-lim-*+to29`) gives 919 | 1 798 $ a ms: feed **150 | 293** (all prints 72 | 140), order road 39 | 76. Name the file: `money-by-ms.md` itself has no such row.
2. **«The smallest change» describes another rule than the one measured.** Measured: the second line is the one that adds most beside the first. Described: the two best means. By the described rule open 12, keep 2 gives 0.203 | 0.445, a gain of 0.07 | 0.14 ms, not 0.08 | 0.16 (from all 22: 0.05 | 0.10). Write the measured rule into that section.

## Not checked

The year's passes of `xlive year` and `xlive cut`, `alpha-rows --runs` itself and § 3 of chat-checks were read, not run again; the order road's table was read only. The guard's sale on the real exchange is what the recipe is for. Probes: srv `/root/tk1129-v3p` (`ac.rs`, `ws/bot/guard/tests/v3p.rs`, `run.log`). Python was used only to re-add small tables.

# The drill's two exit cases (`t3/tk1129-drill-exits`)

**LAND `t3/tk1129-drill-exits` 9fcd6741b706e4055601b6c12fbb48d6830030f0.** GC 53249658469 and Quality 53249658488: success on this SHA; merges with master 968093fa2 cleanly.

Scope vs owner words: «Ух ты какие дырки большие. Чини» · «Понял механику надо обкатать»: the two paths that never ran on the exchange get a run with 6 $; nothing of the live road is touched; nothing added beyond it.
Speed first: no speed lever; the hot path is not in the diff.

Probe: the branch's own test file with faults added, the bot's hands, the made exchange and the safety program in made time (srv `/root/tk1129-v3p/ws2/bot/live/tests/v3de.rs`, logs `de-*.log`).

## 1. Can something be left standing?

| what was done to it | runs | left at the drill's end | left 30 s after its death |
|---|---|---|---|
| lost requests and replies, refusals, cut connections and stream, entries filled in part, lost words of the stop (1.5 - 8 % each), stop late by up to 200 ms | 916 (458 a case) | 0 | 0 |
| the pulse unheard for 1 s with the lot held, the level reached 700 - 1 300 ms in, or never | 64 | 0 | 0 |
| the moved limit fills; the close-all flag missing; the exchange drops the stops | 5 | 0 | 0 |

- **Killed:** the guard's silence rule sells and cancels (every end of the drill fires it). **A dead machine:** in `--stop-unfilled` the moved limit protects nothing, the 10 % stop does; up to 0.60 $ of a 6 $ lot.
- `Unknown` does not interfere: the hands name the coin while its order is open or its coins are held, as in the live road.
- `clean` looks at positions and plain orders, not at stops. Where a stop is left, the line says `NOT FLAT, close by hand: flat, and a stop … is left` and the last line may still say «all cancelled and closed»: trust the first. Not met in the 916.

## 2. Whose code acts

- Outside the drill's files the diff is the flag line, the doc line and one call in `drill()` of `main.rs`. `Tap` and `wrong_limit` are used by `drill()` only; `run --live` gives the hands the plain maker.
- `Triggered` → `Lot::fired` → `on_clock` (cancel after 100 ms) → `cancelled` → `close` by market: `bot/src/exits.rs`, untouched. The drill replaces only the loop that carries news to the lot (`rig.rs`).
- **Not covered:** the lot is never given a print (`on_print`), so the live road that starts from our own print is not in this drill.

## 3. Does PASS mean it

| what happened | the line |
|---|---|
| the limit filled | `FAIL the moved limit filled …: the market had nothing to do` |
| the guard sold, before, in or after the 100 ms | FAIL in every stall run where it sold; never PASS |
| the guard sold in place of the spare stop | `FAIL the lot is gone and no sale of the spare stop was heard` |
| PASS in 443 of the 916 runs (both sides) | in none had the moved limit filled, in none was a spare stop's sale missing |

Two readings to know, neither a reason to wait:

- **A false FAIL is possible in `--spare-stop`.** PASS wants `"cp":true` in the exchange's `TRADE` word. The made exchange says it; of the real one we have never seen a fired close-all stop. Without the flag the same good run says «no sale of the spare stop was heard» (2 of 2). Then look in the log for the `TRADE` word: `"c":"s…"` = the spare stop sold; `"c":"g…"` = the guard.
- **The clock offset is added twice** (`exits.rs:143` and `:508`: `now()` holds it already, `main.rs:283`; `own.rs:204` has the same on master). `known`, `position zero` and the wait are off by the offset that line (ii) prints. In Tokyo it was -0.04 to 1.04 ms on 1 - 2 January, so 0 or 1 ms. With 7 ms the page would say +108 where 101 passed. Repair at the next touch.

## 4. Tokyo

Before: the bot stopped, the account flat with no order and no stop (else the drill says so and sends nothing). **A new program file:** the old `alpha-bot-live-probe` does not know these flags, says nothing about it and runs the old whole drill with larger orders. From the folder of today's own-stop drill:

```
./alpha-bot-live-exits drill --coin XRPUSDT --settings settings-own-limit --key bot.key --dir exit-drill --stop-unfilled --send-orders-to-the-real-exchange
./alpha-bot-live-exits drill --coin XRPUSDT --settings settings-own-limit --key bot.key --dir exit-drill --spare-stop --send-orders-to-the-real-exchange
```

- `alpha-bot-live-exits` = the build of this SHA under its own name, the same `sha256sum` on both machines. `settings-own-limit` serves: these cases do not read `own_stop`. One folder serves both, the log carries the start second.
- **Before each command** the safety program anew with its mark cleared (`live.md`, «The restart with the list», steps 6 and 8, the guard only): each end fires it, and with the mark up nothing is sent. Once more before the bot, whose first start needs `--accept-trades-not-in-the-state-file`.
- **To be seen:** `(i)`, `(ii)`, then `stop-unfilled long: PASS` and `short: PASS`, `market sent +100` to about `+115`; in the second `spare-stop long: PASS` and `short: PASS`, `the bot sent no sale`; exit code 0; on the exchange no position, order or stop. A line `(iii)` after `(ii)` = the old program.
- **Run again, no fault:** «the level was not touched in 60 s», «no entry was bought in 60 s», «the spare stop did not sell the lot in 60 s», an alarm `Unguarded` (the price passed the level before the stop stood).

Not checked: the exchange's own words for a fired close-all stop; both flags in one command (the code allows it, no test does it); which files lie in Tokyo.

# The repairs of the four pages on one branch (`t3/tk1129-pages-0201`)

**LAND `t3/tk1129-pages-0201` 94dfe8683c89a4cf394fea9788197864e34708d4.** GC 53250199000 and Quality 53250198997: success on this SHA; merges with master ba0c4fbdd cleanly.

Scope vs owner words: «надо разобрать выяснить что нам может помочь хоть где то»: the four pages with the repairs of §§ 1 - 4 above, the second real fill and the Tokyo card; nothing of the bot's road changed (`addr-probe.rs` is a program of its own).
Speed first: no speed lever; text, a reader's label and glue.

- **Repairs:** every one of §§ 1 - 4 is in the text. 919 | 1 798 $ a ms re-read from `rows-660.tsv` (7 706.3 - 6 787.6; 14 293.8 - 12 495.9).
- **`first-trade.md`, last section** against `rows-`, `own-stops-`, `events-`, `trigger-prints-2027-01-02.tsv` (order 7): sent +2.4 ms, stops +11 and +8, fill +17, take +441, colour +17 080, 0.4376 $; 1 146 raw prints in -9 … 0; 43 613 coins below 3.26692 in +3 … +9, none at or below it in +10 … +16. The `sends-` file it names lies in Tokyo only; the prints are also in `trigger-prints-`.
- **`money-by-ms.md`, «42 % against 46 %»** recounted from the stored lots of the door: 3 - 5 % sticks 4 765 of 11 339 = 42.0 %, version 4 4 209 of 9 154 = 46.0 %.
- **`crowd` in `xlive.rs`:** a kind of its own, counted in the entry's door, with a test; no other place reads the kinds of the dummies.
- **SRC-010:** all 20 listed lines rewritten; the longest quotes left are 5 - 6 words, besides the exchange's own text. None of the 9 commits of the old branch is an ancestor, and five of the old quotes searched for are in no commit of this one.

Not blocking, for the next text commit: SRC-010 row 4 («not written in our pages») against `tokyo.md`, which now has the timers and the updates; row 8 against `addresses.md`, which has ranked the connections; a double comma at `rest-3.md:18`. The old branch `t3/tk1129-src010-a` is still public with the long quotes.

Not checked: Amazon's figures in `tokyo.md` (13 - 14 %, credits at 0 since 14:00 UTC); only their sum was re-added.
