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

# Third reading

**RETURN `t3/tk1129-page` @ `c026afcbe8819c518ac901851edebc2605c19fc7`, for one fault that can stop the page's reader and one rounded price.** Read against `9f2827874` (the second reading). The two live pages are this head's files (sums equal, 20:03 GMT+4) and may stay up: no lot of the kind in A1 stands in the runs now.

- **Scope vs owner words:** the brief gives no words of the owner for this part; «Выкатывай дашборд» covers the page. The phone layout of `index.html` goes beyond that page; it changes no number there.
- **Speed first:** n/a - reading, three live files and one chart file fetched; nothing run.

## A. To repair

**A1. The chart of a lot that no row ever closes never ends** (`looks/botpage/src/chart.rs`, `Job::window`). The page itself knows such lots: «оборвана перезапуском» (a run without money, after each restart with a lot open) and «закрыта мимо записи бота». For them the window runs to *now* for ever: the reader asks the exchange for the coin's prints without end, keeps them all in memory and in one file. At 10 pages a minute that is up to 10 000 prints a minute, ≈ 0.6 GB in a day for a busy coin (reckoned); the unit has `MemoryMax=1G`, so it is killed, starts again, reads the same file and is killed again: the numbers of the page stop with it. With money such a lot also goes before every other chart.

```rust
/// A lot no row ever closes (a restart, a sale beside the record) is drawn to this long after its last row.
const OPEN_MOST_MS: i64 = 3_600_000;
```

and in `window`:

```rust
                if l.filled > 0 && l.open_coins() > 0 {
                    now_ms.min(l.last_ms + OPEN_MOST_MS)
                } else {
```

Test for `tests.rs`:

```rust
#[test]
fn a_lot_no_row_closes_has_an_end_on_its_chart() {
    let send = DAY + 3_600_000;
    let mut run = crate::Run::default();
    let text = lot("COINUSDT", send);
    text.lines()
        .filter(|l| !l.contains("\texit\t"))
        .for_each(|l| run.row(l));
    let jobs = jobs("dry", &run, &Days::default());
    let (one, two) = (send + 86_400_000, send + 2 * 86_400_000);
    assert_eq!(jobs[0].window(one), jobs[0].window(two));
}
```

**A2. Prices on the chart are cut to five digits** (`bot.html`, `price_`). The first live trade: bought 3,33576, sold 3,34131 in the list; the chart's labels and its close-up say 3,3358 and 3,3413. 76 349 of that chart's 86 527 prints are shown rounded under the pointer (measured on its file). Replace:

```js
price_=v=>String(+v.toPrecision(9)).replace('.',',')
```

**A3. A lot sold in part reads as finished** (`bot.html`, `facts`): after the third is sold the line says «бот +0,80 % от своей заявки» while two thirds are open. In `chart.rs`, `marks`, after `"send_ms": l.send_ms,`: `"open": l.filled > 0 && l.open_coins() > 0,`. In `facts`:

```js
  const one=(name,m)=>m.pct==null?name+': не закрыта в записях':name+' '+pct(m.pct)+(m.open?' с проданного, остальное не закрыто':''),parts=[];
```

**A4. The price axis of `index.html` on a phone** has a fixed 56 px; a price of ten characters («0,00012345») loses its last digit at the edge of the screen (reckoned from the letter widths, not seen). As `bot.html` already does:

```js
R=W-(W<700?Math.max(56,g.measureText(price_(p[0])).width+16):80)
```

**A5. `page.md` says what is no longer so:**

| now | replace by |
|---|---|
| «Staged `…/stage-bot/bot.html`; live (…) only after a verifier's PUBLISH.» | «Live: `http://5.231.25.224:8090/bot.html`; a new version is staged first at `/stage-bot/bot.html`.» |
| «and `index.html` is republished by another chain and had to stay as it is» | «and `index.html` is republished by another chain» |
| «must keep the link `<a href="bot.html">Бот</a>`: it is in …» | «must keep the link `<a href="bot.html">Бот</a>` and the phone layout (the `max-width:800px` block, the button «Настройки»): both are in …» |
| «`same.js`: … `index.html` differs from the live one by one line.» | add «That was before the phone layout (`7b6af10cd`), which changes only what stands where under 800 px and the chart's labels under 700 px.» |
| «74 checks, 0 failed» | add «(head `9f2827874`, before the charts and the phone layout)» |

## B. Right

- **The live chart against its own file:** 86 527 prints in time order, both fills on prints of their milliseconds' range, +0.166 % = 3.34131 / 3.33576 - 1, 17 ms, no hole, 960 bars of the MACD.
- **The exchange is asked little:** one page of weight 20 in 6 s = 200 a minute of 2 400, 10 minutes of quiet after 429 / 418, no key, from srv's address and not the bot's.
- **A slow exchange does not hold the numbers:** the charts have their own thread; files are written beside and renamed.
- **Nothing foreign gets in:** a name from the address line is encoded, every text goes in as text, a coin's name is checked before it goes to `curl`.
- **Differences** are bot minus backtest, each result in % of its own order, before commission, and the line says so.
- **Merges into master `44f6f75b8` with no conflict;** no other unmerged branch with a commit since 30.12 touches `index.html`. Until this lands, a publication of the site from master takes the link «Бот» and the phone layout off.

- **The two last commits (`3c3732d38`, `c026afcbe`, both pages; read, not tried on a phone):** a double tap no longer zooms, fields are 16 px under 800 px of width. One finger moves the window, two stretch it round the point between them, never under 1 ms and never wider than before; a finger lifted hands over to the other one without a jump. The close-up's own window stays near the trade, «Вся сделка» brings both back. The list is rebuilt when a trade in it or the chosen one changes; the numbers under an open chart are not redrawn and are made anew when it is closed. None of these lines touches A1 - A5: `chart.rs` and `price_` are as they were, and the close-up's new tag shows the rounded price too.

## C. To know, not to repair now

- `tape/` and `charts/` are never cleaned: 1 MB a chart, some tens of MB of prints for a busy coin.
- The close-up is now a kept picture, made anew when the length of the trade's file changes, not its content: marks that change with the same length would show late. A counter of loads in the key instead of `body.length` closes it.
- «MACD позже» stays for ever on a coin with no print in the first minute of the 1 040 s before the window.
- Under 700 px of chart width the labels «стоп», «выход», «слом» are off in `index.html`; a desktop window under ≈ 1 040 px has such a chart too.

**Not checked:** the MACD against the core's own log; the photographs; the click test on this head.

# Fourth reading: `61e4a978342042151745c0c792277bc0ff001f7c` against `c026afcbe`

One commit, five files, nothing beside A1 - A5:

- **A1 closed.** The window ends at the last row + 1 h, and the new test holds it. An exit row that comes later changes the job's mark, so the chart is made anew with the whole window (`maker.rs`, `step`).
- **A2 closed** (`toPrecision(9)`). **A4 closed** (the measured width). **A5 closed**, all five texts.
- **A3 closed but for one word:** a lot with no sale and no end still reads «ещё открыта», also when a restart cut it off; my text was «не закрыта в записях». Not a reason to hold.
- The kept close-up picture now goes by a counter of loads, so marks that change with the same file length show at once (the second point of C).

Both live pages equal this head by sha256 (20:13). Not tried on a phone; the reader on srv was not compared with this head's build.

Scope vs owner words: as in the third reading; this commit adds nothing of its own.
Speed first: n/a, the commit changes no run; the cap takes the endless requests away.
