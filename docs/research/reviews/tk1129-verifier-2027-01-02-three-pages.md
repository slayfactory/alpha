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
