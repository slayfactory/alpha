# TK-1129, verifier: the page «Бот» and its reader (`t3/tk1129-page`)

**RETURN `t3/tk1129-page` @ `4c25d9651457076c869f13f3d62ad634e08a4328`, for two numbers a reader takes wrongly and one open way for a key file to reach srv (§ 1).** Everything else the page shows is right by my own count. CI of this head: GC and Quality green. The page may stay up meanwhile.

- **Scope vs owner words:** «Выкатывай дашборд» · «С дашборда воду прибери»: one page and its reader, nothing beyond. Two of the repairs make it shorter still. The shortening took off the words that said what the day's $ are.
- **Speed first:** reading only; a fill is on the page some 4 - 9 s after the bot writes it (the executor's measure; the age of the pull was 2.0 - 2.3 s in my eight looks).

Measured on srv unless marked «read». No key file was opened, `/root/tk1129-dry` only read, the exchange not asked. Probes: srv `/root/tk1129-verify-key/page`.

## 1. To repair
| what is shown | what is true | smallest repair |
|---|---|---|
| The day's row: «Иначе 10» beside «Совпало заявок 13 из 14» | Of the 10, 7 are moments where **neither** side sent an order. 3 concern orders: MAGMA twice (the bot did not send), KOMA (sent, and alike; an old build wrote no row). `day-2026-12-31.md` names the cause of all ten | drop the column |
| The day's row: «Бот +20,87 · Бектест +18,50» | Both are before commission and the row no longer says so; the same 8 trades add up to **+19,74** in the table above it. And 18,50 is the replay of the bot's core; the site's own backtest gives +15,94 for these 8 | say «до комиссии» in the head; the engine's number, or another word than «Бектест» |
| Money: «Работает · 100,00 $» from the first second | The drill read **101,02 $** free. The page's number is a fixed 100 + the bot's own count: no real start, no deposit, no funding | show that number only without money; «Всего» carries the result |
| A key file under `/home/bot/run/` would be copied to srv | The puller takes every file but six patterns. Only the words of `first-day.md` stand against it | `--exclude=*.key --exclude=*.pem`, or take only `rows-*`, `events-*`, `minutes-*`, `ticks-*` |

## 2. The run without money: right
My own count of the raw rows (76 rows, all of 13 fields, none skipped):

| | page | mine |
|---|---|---|
| trades equal in coin, time, both prices, $, fee, net | 15 | 15 of 15 |
| today and in all, $ | 38,05 | 38.046 |
| largest fall | 12,82 $, 2,56 % | 12.820, 2.564 % |
| risk / reward; wins | 1,69; 9 of 15 | 1.685; 9 |
| sent, filled | 25, 15 | 25, 15 |

- Every trade closed after 20:00 UTC on 31.12, so «Сегодня» = «Всего» is right today.
- **Said once:** 3 of the 15 carry «отказ биржи» (the exchange would have refused the entry) and are inside the totals: +8,67 $ of the +38,05. Without them it is +29,38.

## 3. The money run
- **Empty state:** `live.json` says «absent», the page «Ещё не запускался»: true at 11:38 UTC (no `run/live`). The page opens on «без денег» until the folder exists; a tab open from before stays there until it is loaded anew.
- **First rows:** I gave the installed reader a made folder with an entry in two fills, a third taken, a stop in two pieces, a restart that sells with no send named, a sale by the safety program, a sale while the bot was off, a part fill, a refusal, a held order, a lot gone without a word, a coin only the state file knows. All five closed results equal mine to the cent, nothing twice, nothing lost; the lot gone without a word is shown with «—» and left out of the total.
- **Commission:** the bot counts 0.014 / 0.035 %, after the broker's 30 %. The exchange takes 0.02 / 0.05 % at once, about 0.4 cent more on a 20 $ trade (reckoned), until the 30 % comes back.
- **The folder:** the page reads `run/live` only. The drill went to `run/drill`, so the money run must be given `--dir run/live`; `first-day.md` still says `--dir live`, and with that the page would say «Ещё не запускался» over real trades.
- **Never empty `run/live` in place:** the pull only adds to the ends of files, so a file begun anew would be mixed with the old one. A new run gets a new folder on srv too.
- **Up to a minute late:** the stop of an open position and the alarms, as the bot writes its events to disk once a minute. Until then the stop is «—».
- «Чем» is empty for a sale found after a restart by an order of the bot's or of no known one (`bot`, `unknown`).

## 4. Old or broken data
- A hung bot: the minutes come from prints that pass through the deciding thread (read), so they stop with it; «Молчит» comes at most 150 s after the last minute. Seen live: Tokyo's dry run was stopped at 11:32 and shows so.
- A dead pull is told after 15 s, a stopped reader after 20 s, both dim the numbers (read; the executor's 74 checks cover them, not run again).

## 5. Keys and secrets
- **The page: none found.** The JSON holds named fields only. A bot's alarm that has no Russian text goes out as written; these texts are kinds and numbers, no request (read).
- **srv: none found.** In the ten files pulled from Tokyo, the real drill's log of 124 KB with them: 31 of 31 signatures, 23 of 23 API keys and the listen key are starred; no other long text but the program's commit.
- **The reading key** sees only the `run/` folder: `..` refused, writing refused (tried without writing), no shell.
- The site is open to anyone who knows the address, and with money it shows open positions and their stops. That is as the site was, but now it is his real account.

## 6. Around it
- `quality.yml`, `Cargo.toml`, `Cargo.lock`: only the new crate. No file of the bot is touched. The live `bot.html` is this head's.
- The link «Бот» is in the site's head on this branch alone. A publication of the site from master before this lands would take it off.
- Not measured: the weight of the pulls on the Tokyo machine beside the running bot.

# Second reading

**LAND `t3/tk1129-page` @ `9f282787437fcdaa955954f4dd50ef201f08e705`.** The four points of § 1 are closed in the code and on the live page; the repair brought nothing wrong. GC and Quality are green on this head; it merges into master `e9071cd5c` with no conflict.

- **Scope vs owner words:** «С дашборда воду прибери»: one column and one number fewer, no new part.
- **Speed first:** a small diff read, the live files compared by hash, my made folder of § 3 run again with the new reader.

## A. The four points
The live `bot.html` is this head's file. The running reader was put in at 11:42 UTC and carries the new lines.

| point | now | checked |
|---|---|---|
| «Иначе» | gone from the page (the JSON keeps `unexplained`, not shown) | live file |
| the day's $ | «Бот, до комиссии» +20,87, «Бектест, до комиссии» **+15,94** | my own count from `rows-2026-12-31.tsv` and `engine.tsv`: +20.872 and +15.944 over the same 8 trades, the same $ bought in each |
| the sum with money | not shown; without money 538,05 as before | live file |
| key files | `--exclude=*.key`, `--exclude=*.pem` in the running program | read from the running program; none was ever pulled |

- «Совпало заявок 13 из 14» still counts against the replay of the bot's core, the $ against the engine: the card says so. On 31.12 both hold all 14.
- The other numbers of the run without money stay as in § 2. My made money folder gives the same five results to the cent.
- The two fails of the click test are true: Tokyo's dry run wrote its last minute at 11:33 UTC and the page says «Молчит» since then.

## B. When the money run starts
**The page needs no edit.** The reader looks for `run/live` at each round. Lots, fall and age come from that folder alone (made folder, this reader). By hand:
1. Start it with `--dir run/live` from `/home/bot`. `first-day.md` still says `--dir live` (also `drill`, `leave`) on every branch; with that the page stays at «Ещё не запускался».
2. In a tab open from before, or a browser where «без денег» was chosen once, choose «деньги». A new visitor gets it by himself.
3. For the first two minutes or so the page says «Молчит с —» in red: the first minute is not written yet. Not a fault.
4. **Do not link a compared day into `cmp/live` as it is:** `day.sh` has no setting for 20 $ orders, so the row would set 20 $ trades beside the engine's of 250 - 380 $.

- The percents and the fall's share are of a fixed 100 $; with 101 $ on the account that is 1 % of the number itself, nothing to see.
- As in § 3: the stop and the alarms come up to a minute late, and `run/live` is never emptied in place.
