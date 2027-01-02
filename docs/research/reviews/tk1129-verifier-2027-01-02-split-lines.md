# TK-1129 verifier: `lines split 2+ours`, third reading, 2 January 2027

**LAND `t3/tk1129-split-lines` @ `f84d104aad8f3523b35f03595f78422aed4f2f12`.** The third copy stood every attack: no print taken twice, none lost in silence, and a trade goes on unchanged when its group's pair dies under `ours`. Two things to add to the page, neither holds the landing: which line the pair rule means (section 2) and the cause of the 233 ms (section 2, found).

- Scope vs owner words: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил» - the fifth line is the yardstick for the queue; it adds no rule to the trade, and the setting stays off until it is written.
- Speed first: base 41 min, the executor's pass. Only `be55b018c..f84d104aa` was read. Attacks ran side by side on srv, 1 - 2 min a seed block; the joined walks took 6.3 min in one piece. CI was read, not rerun. Nothing was touched in Tokyo.
- GC 53239995208 and Quality 53239995075: success on the head. Merging with master `5865ba332` gives no conflict.

## 1. The third copy

Attacks: `kb/task/TK-1129/split-three-attack.rs.txt` (made exchange, real sockets) and `split-three-joined.py.txt` (the whole program, its order hands and the safety program).

**Random cuts.** Each line says the same prints at its own pace, is cut with what it has not said yet, and comes back. 20 seeds, 2 and 4 groups, 4 300 - 5 200 prints each, 59 - 87 cuts, 1 to 1 000 prints of a coin in one millisecond, `ours` slow in every second seed.

| what | count |
|---|---|
| a print taken twice, by the log or by the core | 0 |
| a coin's prints given to the core backwards in time | 0 |
| a print nobody said, not inside a told hole | 0 |
| a print come too late and withheld, not inside a told hole | 0 |
| a coin open while all three of its lines are gone | 0 |
| a mark left on at the end | 0 |
| said by a line, not taken | 0, but for the two cases below |

- **Older than the first print heard of the coin** (7 prints, one seed): by design, all coins are in their warm-up then.
- **My harness, not the program** (10 prints, two seeds): it handed over a new line in the same millisecond the old one was cut, before that was read out. Four of the ten were traced: inside a told hole, so the coin was blind and said so (the other six came before I counted that). A test of this one move loses 5 of 16 with `ours` and without it alike, in a told hole both times. With the old line read out first: 0. In life a new connection takes a TLS handshake, and the old one is read every turn.

**The moments asked about:**

| moment | what happens |
|---|---|
| `ours` alone dies | nothing is said, nothing is shut |
| then a pair | its group is shut, alarm |
| a line of the pair returns, `ours` still gone | open |
| `ours` returns with the pair gone | open, the plain line |
| all three gone with a hole open, `ours` back within 2 s | the coin stays marked; at 2 s the hole is told, then it is open |
| `ours` stands first, no pair yet | the plain line «both its own lines are gone», for lines that never stood. Not an alarm. The slots open in order 0 - 4, so it comes only if a group's line fails to open at the start |
| the pair gone, `ours` stands and says nothing | 14.6 s until the group is shut, as for a silent pair |

**A whole trade** with the pair cut at 20.0, 52.2, 53.18, 53.195, 53.196, 53.197, 53.198, 53.2 and 53.24 s (entry, fill, hold), cut and back within 2 and 60 ms, `ours` alone cut, `ours` cut after the pair came back: **17 of 17 give the same four orders, the same stops taken off, no alarm.**

**Without `+ours`:** the built programs, old and new, over the made exchange with one line cut. `split 2` against `be55b018c`; `full+ours` and `ours` against Tokyo's build (`0ce6b0f88`): the same requests and the same subscriptions in all three (18, 15, 15), the same words at the end. By reading, every new branch needs a slot after the groups', which an even number of lines does not have.

Their own new tests pass: 2 in `split.rs`, 3 in `lines.rs`, 5 in `no_alloc.rs`.

## 2. The page

**My text was taken rightly**, the 14.8 s repair and the page's phrase («входы по ней закрыты, пока линия не вернётся») too.

**The pair rule can be read from the file as written.** Tried on the executor's own five-line file (`split-three-read.py.txt`): no column is missing. `late_p50_ms` is of all prints of a line, not of the first copies, so `first_share` with its third copy does not enter. `first_share` is right there: in 293 of 293 seconds the groups' two parts and `ours` add up within the rounding.

**But the text leaves two choices open, and an open choice is made after the numbers are seen.** They are fixed here, before the first storm; put them into § 5 at the next touch:

> - **Which line is the one:** lines 0 and 2 against line 4, the two weighed by their `prints` of that second; then the same with lines 1 and 3. **Both must pass.** A storm second has `first` summed over the five lines of 7 000 or more. A line's usual is its middle `late_p50_ms` in that day's seconds with `first` under 1 500.
> - **The blank inside the same file:** line 0 against line 1, and line 2 against line 3, by the same count. They ask for the same names, so if they too part by 8 of 10 and 10 ms, it is the address and not the bytes, and there is no word. `ours` sits on one address for a day, and a slow one would pass for a gain in all ten storms.

**The 233 ms is not «one print in five minutes», and its cause is now known.** In the first minute 1 % of the prints were over 221 ms (`inside_p99_us` 221 337). Over the five runs 96 line-seconds have a print over 100 ms in the socket, and **all 96 have segments out of order** (`ooo` above 0); of the other 6 121 only 52 have any. A segment lost on the road from Japan to Germany holds all behind it for one more round trip, about 230 ms. So it is the road, neither the program nor the third line. Tokyo's longest in 914 minutes is 52 ms, none over 100.

**One cost the page does not say.** In the four full minutes side by side `inside_p50_us` is 1.05 - 1.15 of `full+ours`, and `inside_p99_us` 1.15 - 1.93 (middle 1.7). Microseconds against the 16 ms of a refused entry, but it moves the limits below.

## 3. The switch in Tokyo, `lines split 2+ours` with `own_stop limit`

**Ready**, in a quiet hour, no lot held, after the crowd-dummies branch has its own reading. The settings line goes in with the new build: an older program refuses it.

**The first 10 minutes** (whole list; **bold** = changed since the last one):

1. At the start, on stdout: `group 0: N coins, M trades in the last 24 h` and the same for group 1, the two M near each other, none `0 trades`; **`5 connections`**. `DIR/groups.tsv` is new.
2. Minute 1, in `events-DATE.log`: **five** times `connection … Up`, 0 to 4. No line `alarm` + `group 0|1: both lines gone`, nothing about «обе линии одной группы» on the page.
3. **The plain line `group g` + `both its own lines are gone: its coins are open on the line ours`** is no reason to go back: entries go on. `a line stands again` must follow in some 2 s. **No return in 60 s = look at the addresses; go back only if it repeats in the first 10 minutes.** The alarm itself now means all three lines are gone: no return in 60 s = go back.
4. `lines-DATE.tsv`: **five rows a second**: `g0` twice, `g1` twice, `ours` once; **five different addresses if the name gives as many**. **`first_share` of a pair no longer adds up to 1:** what is missing is what `ours` brought first (11 % on srv). Write down `bytes` of `g0` against `g1`; **`ours` near their sum**.
5. `minutes-DATE.tsv`: `inside_p50_us` **45 - 76 since 21:00 UTC, 50 - 85 expected**, back if over 100 three minutes running. `inside_p99_us` **127 - 577 now, up to about 1 000 expected, back if over 1 000 three minutes running** (was 700). `missing`, `ring_lost`, `bad` 0. **`again` is twice `prints`**, not once: two spare copies.
6. Memory of the bot 156 MB (**some 5 MB more by srv**), back if over 250 MB or swap grows.
7. The processor, command below, at minute 1 and minute 11.
8. Minute 18 and later: the warm-up is over and entries come again.

```
P=$(pgrep -x alpha-bot-live); T=$(dirname $(grep -lx bot-engine /proc/$P/task/*/comm)); date -u +%T; cut -d' ' -f14,15 $T/stat
```

Twice, 600 s apart; the growth of the two numbers together, over 600, is the share in per cent.

| the first thread's share of a core | share | growth in 600 s |
|---|---|---|
| now, `full+ours`: a calm minute, and the mean of 2.5 h | 6.9 %, 8.5 % | 4 150, 5 100 |
| **expected, by srv's ratio of these very two settings, 1.42** | **10 - 12 %** | **5 900 - 7 300** |
| **write down and measure again at minute 21** | **15 - 18 %** | **9 000 - 10 800** |
| **go back** | **over 18 %** | **over 10 800** |

The old limit of 15 % was for `split 2` without `ours` and would sit 3 points over the expected. 18 % is mine: half as much again as the upper expected. It holds for an ordinary flow. In a storm the thread reads no more than today: 1.44 of `full`'s bytes against 1.48.

**Processor credits:** some 3 points of one core more are 2 credits an hour, so the loan grows by about 6 an hour instead of 4 and reaches the paid 288 in about a day and a half. By my memory of the price list that is some 0.1 $ a day. The mode stays `unlimited`; never `standard`.

**The way back:** `lines full+ours` and one restart, no lot held; 17 minutes without entries. Back to an older program: the settings line first.

---

# Second reading, of `be55b018c` (2 January 2027)

**RETURN `t3/tk1129-split-lines` @ `be55b018cab2d30c0219bd993fe36c9d1da0449b`, for one paragraph of its page.** The new reading rule calls it a gain with no split at all: in 11 of 11 storms. The code, the alarm and the switch need nothing more; the text to put in is below.

- Scope vs owner words: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил» - the queue is measured right only if the yardstick is. This one measures the road from Japan to Germany.
- Speed first: base 8 min of CI, read and not rerun. Only the diff from `ba6ce1b19` was read; the rule was tried on files that exist already (under a minute). Two reads of Tokyo's processor counters, 20 and 60 s, and Amazon's credit figures; nothing changed there.

## 2. The rule, tried where there is nothing to find

The same program stood in Tokyo and on srv in the same hour (1 January, 14:04 - 15:02 UTC, 3 463 common seconds), with the same unsplit lines of our 482 coins (`kb/task/TK-1129/split-control.py.txt`). The page's rule, word for word, needs «Tokyo's excess the smaller in 8 of 10, the middle difference 10 ms»:

| storms by prints a second | Tokyo's excess the smaller | middle difference | excess, Tokyo / srv |
|---|---|---|---|
| 3 000 and more | **11 of 11** | **56 ms** | 0.3 / 56 ms |
| 5 000 and more | **8 of 8** | **147 ms** | 8 / 187 ms |

- **Why:** the excess is not the same quantity there. A burst has to cross a road of 270 ms and back, and srv's lines break on it. In the evening's seven storm minutes srv lost ids in every one, 8 - 385 000 each; the dry bot wrote 199 connection events that day.
- The evening says the same by minutes (late at 90 of 100): Tokyo the smaller in 10 of 11 storms, no split anywhere.
- «8 of 10 and 10 ms» itself is a fair bar: a coin passes 8 of 10 in 5.5 % of cases. Only the control is wrong.

**The better control, in one line: an `ours` line beside the split in the same process, compared in the same second.** It is 5 connections and no more bytes than now: in storms `ours` is 0.48 of `full`, so 3 x 0.48 = 1.44 against today's 1.48. It needs a little code, so it may come after the switch.

**What is known without it.** Tonight's `full` and `ours` are such a pair already:

| storms | `ours`, with half the bytes, the quicker | middle difference |
|---|---|---|
| `full` over 15 000 a second | 11 of 14 | 18 ms |
| `first` over 15 000 a second | 5 of 5 | 38 ms |

A coin gives 11 of 14 in 3 % of cases. The two lines stood on different addresses, which this does not part. That is the ground for trying the split; the split's own storms cannot be read for a gain yet.

**Text for § 5, in place of the bullet «So a control in the same seconds» and its rule:**

> - **No word on the gain from split storms alone.** srv is no control: with no split on either side Tokyo's excess was the smaller in 11 of 11 storms, by 56 ms in the middle (the verifier's count). The ground for the split is the pair of one machine and one second, tonight's `full` and `ours`: half the bytes were quicker in 11 of 14 storms, 18 ms in the middle.
> - **The control to build:** an `ours` line beside the split in the same process. Each storm gives one pair: the late middle of that line against the groups' lines, each less its own usual, **one line against one line, not the quicker of two**. The split pays if it is the quicker in at least 8 of the first 10 storms and the middle difference is 10 ms or more.

**One wrong number beside it:** «How long a group is shut: … up to 14.8 s when two lines stand and say nothing». The 14.8 s pass **before** it is shut: nothing tells of it, its coins are open and hear no print. The longest time shut, by reading the code, is some 40 s a round, when two addresses do not answer.

The rest of repair 3 stands as measured: the sale by empty bars, a split only with `own_stop limit | market`, 65 blind coins.

## 1. The alarm

- **The page takes it.** The line is `{ns} alarm group 0: both lines gone: …` with tabs between the three; `run.rs` passes the kind `alarm` to `words`, and the new phrase is found inside the text. Read, not run: no test holds the page's side.
- **The return reads right:** kind `group 0`, «a line stands again: its coins are open, each after its own gap». The page does not show it, so «входы по ней закрыты» stays there alone after a shut of one second. Better, whenever the file is next touched: «входы по ней закрыты, пока линия не вернётся».
- **No false alarm at a start:** a group counts only once a line of it has stood (`born`).
- The list of coins in trouble (the live-day branch) skips it, as it names no coin. An entry refused meanwhile carries the word `Gap`; the live-day comparison calls that unexplained and stops, so look for this alarm first.

## 3. The switch in Tokyo

GC 53234918762 and Quality 53234918603: success on the head, all legs. Merging with master `3be454636` and with the live-day branch gives no conflict. **The switch itself is ready**, in a quiet hour, no lot held, `own_stop` `limit` or `market`, `lines split 2`.

**The first 10 minutes** (this replaces the list of the first reading; the changed words are in 2 and 3):

1. At the start, on stdout: `group 0: N coins, M trades in the last 24 h` and the same for group 1; the two M near each other, none `0 trades`. `DIR/groups.tsv` is new.
2. Minute 1, in `events-DATE.log`: four times `connection … Up`. **No line `alarm` + `group 0|1: both lines gone`**, no `ALARM: group` on stderr, nothing about «обе линии одной группы» on the owner's page.
3. If one came: the line `group 0` + `a line stands again` must follow within some 2 s. No return in 60 s = go back.
4. `lines-DATE.tsv`: `g0` and `g1`, each on two different addresses, each with prints; `first_share` of a pair adds up to 1. Write down `bytes` of `g0` against `g1`.
5. `minutes-DATE.tsv`, each minute: `inside_p50_us` 51 - 58 now, back if over 100 three minutes running; `inside_p99_us` 169 - 330 now, back if over 700 three minutes running; `missing`, `ring_lost`, `bad` 0.
6. Memory of the bot 156 MB, back if over 250 MB or swap grows.
7. The processor, below, at minute 1 and minute 11.
8. Minute 18 and later: the warm-up is over and entries come again.

**The one processor number: the share of a core the first thread takes.** One thread reads every line, so this decides whether it keeps up in a storm.

```
P=$(pgrep -x alpha-bot-live); T=$(dirname $(grep -lx bot-engine /proc/$P/task/*/comm)); date -u +%T; cut -d' ' -f14,15 $T/stat
```

Twice, 600 s apart (tried tonight, it works). The growth of the two numbers together, over 600, is the share in per cent.

| | share of a core | growth in 600 s |
|---|---|---|
| tonight, two lines, 2.5 h | 8.5 % | 5 100 |
| tonight, one calm minute (02:37 UTC, 1 900 prints a second over both lines) | 6.9 % | 4 150 |
| expected with `split 2`: at most srv's ratio of split to unsplit, 1.44 | 7 - 12 % | 4 200 - 7 300 |
| **go back** | **over 15 %** | **over 9 000** |

The limit is mine, about twice a calm minute of tonight, and holds for an ordinary flow (1 500 - 3 000 prints a second over all lines). It replaces «its share of a core over 25 %» of the first reading, which was too loose. Time for one print would be a worse yardstick: 27 µs over the night, 36 in the calm minute. In a storm the split should help the thread: 0.96 of `full`'s bytes to read instead of 1.48.

**Not a reason to go back, but to know:** the machine's processor credits have been at **0 since 14:00 UTC on 1 January**. It earns for 10 % of both cores and uses 13 - 14 % by Amazon's count, so it lives on borrowed credits: 58 so far, about 4 more an hour. Its mode is `unlimited`, so nothing slows down. By my memory of the price list they are paid for beyond 288, in some 2 days, at under 0.1 $ a day. **Never set that mode to `standard`:** the cores would be cut to 10 % at once.

**The way back:** `lines full+ours` in the settings and one restart, no lot held; 17 minutes without entries.

---

# First reading, of `ba6ce1b19`, and the bot's CI in legs (2 January 2027)

**RETURN `t3/tk1129-split-lines` @ `ba6ce1b19c85b1bcd11c2cecd0639e651ee0ad1a`, for its page, not for its code.** The rule that is to judge the first storms would pass tonight's lines as they are, with no split at all: it holds the **middle** second against numbers that are **means**. The code stood every attack; the repair is § 5 of `lines.md` and one word in `disk.rs`.

**LAND `t3/tk1057-bot-ci-split` @ `a6dfe7f2fe5afb1a9552674cfdb5212951e5ecb2`** (last section). Landing it first makes the repair's CI 8 minutes instead of 27 - 31.

- Scope vs owner words: «Ну то есть дохуя лишнего слушае и из за этого в тч бекпреша был» · «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать хотяб»: a setting, off when absent, that parts our coins over more connections; no extra rule or service, so «ничего дополнительного без согласования не берем» is kept. Switching it on in Tokyo is not part of the branch. CI legs: «Все равно долго ускорь».
- Speed first: n/a - reading, the CI results, and my own runs on srv (one test 15 - 60 s, six at once at most); one read of Tokyo's line log (235 rows) and one of its settings, memory and last minutes; nothing changed there.

## Repairs

| # | what is wrong | measured |
|---|---|---|
| **1** | **The reading rule passes without a split.** 117 and 132 ms are means over seconds; the rule compares the middle second. | The page's table comes out to the digit as means (38 and 15 seconds, 216 / 117 and 185 / 132). The middles of the same seconds on `ours` are **46 and 109**. The rule word for word on tonight's unsplit lines: 19 seconds, **104 ms, «pays»**. |
| **1a** | «`first` is some 0.8 - 0.9 of what `full` counted» is wrong. | **0.46** in the middle, 0.36 - 0.60 for eight seconds of ten (68 seconds with 15 000 or more on `full`). So «`first` over 15 000» means some 33 000 on `full`, and the bucket «over 30 thousand» was empty all night. |
| **1b** | The seconds are not separate trials. | 10 storms, and the middle of a storm runs from 2 to 102 ms. 95 % range of that 104: 42 - 152 ms (bootstrap over seconds, too narrow because seconds of one storm go together). |
| **2** | **The owner's page is silent when a group is shut.** | The line's kind is `group 0`; the page (`looks/botpage/src/run.rs:242`) takes `alarm`. The safety program does not see it either: the pulse goes on, it fired in none of my runs. |
| **3** | «Its open lots are not sold» is true only sometimes. | See below: the lot's colour exit runs on empty bars and often sells it. |

**1, a rule that compares like with like.** Same formula on both sides (per group the smaller `late_p50_ms`, weighed by `first`), same statistic, buckets by `first`. Tonight without a split:

| `first` a second | seconds | middle, ms | mean, ms |
|---|---|---|---|
| 7 000 - 15 000 | 52 | 27 | 74 |
| over 15 000 | 19 | 104 | 137 |

The unit is a storm, not a second. With 10 storms spread over 2 - 102 ms the first few cannot decide alone: a control in the same seconds is needed. The cheapest: srv's dry bot on this build with `lines ours`, whose line log is then read second by second beside Tokyo's. It is an older build tonight and writes no line log, so this pairing is not tested.

Dealing by 24 h trades is fair in itself. Whether the groups are even **inside a storm** is not counted; the log shows it (`bytes` of `g0` against `g1`), and the reading should name the heavier group.

**2.** In `disk.rs`, `Rec::Group`: the kind `alarm` for «both lines gone» (`{at_ns}\talarm\tgroup {group}: both lines gone …`), and `ALARM:` to stderr as for `Deaf`. The return may stay as it is.

## Without the line `lines split` it is the build of Tokyo

Head `ba6ce1b19` against `0ce6b0f88`; `core`, `hands`, `wire` and `guard` are the same files by git, so only `live` and `net` were to be compared.

| | result |
|---|---|
| seven joined tapes of the old test file (trade, own stops, feed cut, order lines cut, kill and restart, new tick, held entry), every request told, twice each | the same requests with the same numbers, times and signatures apart, but for the one run below; two tapes the same to the byte |
| the built program, `lines ours` and `lines full+ours`, first line cut half way | the same requests and the same `SUBSCRIBE` texts |
| the only difference found | a renewed line passes over the last 12 addresses of the name instead of 4 (`addr.rs`, `APART`) |

**One failure I cannot explain.** `a_kill_and_a_restart_with_a_lot_open_end_flat` (old test file) failed once on the head: the trade's entry was never sent. In all: head 1 of 63 runs, Tokyo's build 0 of 63, which shows no difference between them. It fell in the busiest minute of srv (28 s instead of 9). Two guesses, a stalled process and threads sharing one core, were tried on both builds and did not bring it back. With no `lines split` the changed code returns at once, so I do not hold it against the branch. Cheap help for the next time: let that assert print `w.told.rows`, which names the reason.

## Both lines of a group dead, a lot held

A made exchange whose stops fire; a short from 103.479, own stop 104.799, far stop 113.826; the other group goes on printing.

| at the cut | own stop | what happened |
|---|---|---|
| price jumps past the stop to 108 | `limit` | closed 104 ms after the jump, **the same as with the lines alive** |
| the same | `market` | closed at once |
| the same | off | closed after 17.8 s (with the lines alive: 104 ms) |
| price climbs 0.4 % a second | `market` | out at 104.800 |
| the same | off | out after 17.9 s at 107.100, 2.2 % worse: 0.4 $ on 20 $, 5.6 $ on 250 $ |
| entry rests, is filled unheard | `market` | both stops stand 9 ms after the fill |
| price stays | any | sold by our own colour exit after 1.6 - 17.9 s (six moments of one trade) |

- **The smaller evil: yes, with `own_stop` on, at 20 $ and at 250 $.** The stops live on the account's stream, not on the feed. What a dead group costs is the profit side: no take led, no colour read on real prints; at worst the way to the stop, 1.3 % here (0.26 $ or 3.2 $ a lot).
- **With `own_stop off` it is worse than today:** now two dead lines sell all after 1 s. The page should say: a split only with `own_stop market` or `limit`. Tokyo stands on `limit` now.
- **The empty bars.** With no prints the bars of 0.25 s repeat the last close, the histogram turns by itself and may sell. In a model (random walks, 5 770 lots held at the cut) 42 % are sold so, half of them within 11 s and all within 88 s; 58 % are held until a line stands. The test of the branch looks at 3 s only.

**How long.** Measured on the public feed from srv, both sockets killed by the kernel, four times: the group was shut **0.95 - 1.03 s**, its second line came 1.0 - 1.3 s later. Two lines that stand but say nothing: shut after 14.8 s (rule: 15), until then nothing tells it. By reading, the worst: two addresses that do not answer, 10 s to connect, up to 10 s for the handshake, 1 s of pause, one line after the other: some 40 s a round.

**After it.** Each coin that lost a print is blind for 1 040 s: 65 coins after one cut of a half, 51 holes after three cuts of a quarter, in a quiet hour. In a storm it would be most of the group. Without a split the same two cuts blind every coin.

## The start

| answer of `/fapi/v1/ticker/24hr` | what the program does |
|---|---|
| 500, 418, not JSON | ends in 0.3 s with the reason; nothing was sent |
| `[]`, or rows without `count` | starts, coins dealt by number, told only as «0 trades in the last 24 h» |

**A storm cannot leave a lot this way by itself:** `bot-live` has no automatic restart, and a bot that dies silences its pulse: the safety program sells within about a second. A lot is left only if a man clears the safety program's mark and starts with the lot held; then a refused start leaves it on its stops, as with any other request of the start. To switch in a storm is therefore the one thing not to do.

## The rest

- **Random cuts** (12 runs with 2 and 4 groups, 132 cuts in bursts, 32 shuts and returns): no print twice, none lost that a line had said, every mark of a missing id taken back.
- A new listing put into a shut group is shut too. A coin left out and taken back while its group is shut keeps the mark, and after the return starts afresh, blind for a warm-up.
- Coins never move between groups while it runs; a woken coin or a listing renews the two lines of its group only, one after the other. Listings go to the lightest group until the next start.
- No allocation on the first thread: the branch's test covers a shut group; the mark is a pass over one array.
- CI of the head: GC 53230233132 and Quality 53230233134, success. Merge with master `ea30fe72e` is clean.

**The largest hole left:** the cost inside on Tokyo's two cores is not measured, and nobody knows whether the exchange's lateness follows a connection's bytes at all. Tonight `ours`, with 0.46 of the prints, was the quicker in 48 of 57 late seconds; runs 1 - 3 of the same page found no gain from fewer coins.

The attacks: `kb/task/TK-1129/split-attack.rs.txt`.

## Switching it on in Tokyo: the first 10 minutes (replaced by the list above)

Before: a quiet hour, no lot held, `own_stop` is `limit` or `market`, the new build is in. The older build refuses the line `lines split`, so the way back to an older binary begins with the settings. Tonight without a split (01:58 - 02:00 UTC), to compare with:

| | now | stop and go back if |
|---|---|---|
| `inside_p50_us` / `inside_p99_us` | 51 - 58 / 169 - 330 | p50 over 100 or p99 over 700 in three minutes running |
| `inside_p999_us` | 820 - 1 916 | over 5 000 in three minutes running |
| `delay_p50_ms` / `delay_p99_ms` | 1.8 - 2.1 / 4.6 - 12.1 | p50 over 3 in a calm minute |
| `missing`, `ring_lost`, `bad` | 0 | anything but 0 that does not end |
| memory of the bot / free | 156 MB / 519 MB | the bot over 250 MB, or swap grows |
| its share of a core | 10.5 % | over 25 % |

The limits are mine, about twice tonight's numbers; the page has none.

1. At the start: «group 0: n coins, m trades», the same for each group, the sums near each other, **not «0 trades»**; `DIR/groups.tsv` is written.
2. Minute 1: 2 N times `connection … Up` in the events, no `group … both lines gone`.
3. `lines-DATE.tsv`: `g0` and `g1` each on two different addresses, each with prints; `first_share` of a pair adds up to 1.
4. Minutes 2 - 10: the table above, each minute.
5. Minute 18 and later: the blindness of the warm-up is over and entries come again.
6. Start with `split 2`: 4 connections. `split 4` only after a day of `split 2`.

**The way back:** `lines full+ours` in the settings and one restart, no lot held. It costs one warm-up, 17 minutes without entries.

## `t3/tk1057-bot-ci-split` @ `a6dfe7f2f`

**LAND.** One file, `.github/workflows/gc.yml`. The first head, `419e4e60c`, was red: it asked for a test program of `bot/wire`; the new one lists the four packages only.

| | passed |
|---|---|
| before, run 53226169290 | 273 |
| now, run 53231285102 | 246 + 12 + 1 + 6 + 8 = **273** |

The names were compared one by one: the same. GC took 8 minutes (the longest leg 7.9) against 27 for the old job, inside the landing's wait of 20.

- **The landing asks for all legs:** `tools/land.sh` takes the workflow's own result (`GC` and `Quality`, whole runs), and a red or missing leg makes it red.
- **A new test program** in `bot/{live,net,hands,guard}/tests/*.rs` is taken by itself. If the list were empty, cargo would run everything: slower, nothing lost.
- **What would fall out unnoticed:** a program as a folder (`tests/x/main.rs`), one named in `Cargo.toml` with a path of its own, or a fifth package. There is none today. A new test named like the brake one, or the brake one renamed, still runs in one of the two legs.
- Quality 53231285052 is green.
