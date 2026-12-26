# TK-1125 / В-378 verifier: the probe from Google Cloud Tokyo - RETURN: the way there can be measured on `ws` itself, and four small repairs before the machine is made

Branch `t3/tk1125-tokyo-probe` @ 3854079c90f56c61c7d2abd362b6af55313da561, page `kb/task/TK-1125/tokyo-probe.md`, launcher `tools/p42/tk1125/tokyo-probe/`. 26.12.2026. The machine lives once, for 72 h: what the probe does not write there cannot be had afterwards.

**Verdict: RETURN.** No order, no key, the rate is light, the binary runs on Debian 12. To repair before the start:
1. **`ws-fapi` does answer `time`, unsigned, weight 1, with `serverTime`** (6 of 6 from srv today). The page says it has no such method, so the line of the reading has only half of there-and-back. From srv at that hour: there 283 ms, back 115, half 199 - **84 ms off**.
2. The clock's error against Binance is bounded nowhere; with (1) the sum S does not need it.
3. Nothing in the branch makes the machine end after 72 h, or says how it is to be made.
4. `read.sh` empties the good tables of the pass before when the machine does not answer (reproduced: 30 bytes → 0).
5. Three sentences: the reading rule names another file than the code reads; "upper edge" is right for the road only; the weight leaves the recorder out.

Scope vs owner words: «ну ладно давай попробуй. че делать гугл клауд есть» - inside: one machine, public requests, no order. «Там же не колокация» - answered for the road, not for the order's own checks (item 4). Beyond his words: the recording of quotes and trades, which В-378 names.

Speed first: nothing heavy; my passes under a minute each on srv, 1 core. The probe itself 3 % of a core, the recorder 12 % (the page, a quiet Saturday night). 72 h is the wait for moments, not computing.

## 1. No order, no key, the rate, the end
- **Holds.** Requests in the whole module: `GET /fapi/v1/time`, `ticker.price`, `SUBSCRIBE` of `@trade`. No key is read, nothing is signed, no order path.
- Rate: at most 300 requests a line in any minute (`CAP_PER_MIN`), 240 planned; 403 / 418 / 429 / 451 leave a marker file, the process ends with 0 and `Restart=on-failure` does not bring it back; a restart by hand finds the marker.
- **The recorder is left out of the sum.** It asks REST `aggTrades` for lost trades, weight 20, one in 1.5 s: up to 800 a minute (`src/collector/backfill.rs:41`) from the same address. Together 480 + 800 = 1 280 of 2 400: no ban, but over the probe's own hold at 1 200 - it can fall silent to the end of the minute in the very rush that broke the recorder's stream. A `weight_backoff` event shows it. Say it on the page; if seen on the first day, the recorder's stream matters less than the bursts.
- After a refusal the probe stops and the recorder does not (it pauses its REST by itself on 418 / 429).
- **72 h: not in the branch.** `--duration-s` is 0 (till killed), the units are enabled at boot, no creation command, no `max-run-duration`, no timer; "deletes itself" is said by the card, the page and `read.sh` and rests on whoever makes the machine.

## 2. Does the measure answer the question
**The way there.** `serverTime` less the send stamp exists for REST only, and REST goes through CloudFront; the reading's line is `ws`. From srv, six calls of each on two connections, the middle one:

| method on `ws-fapi`, unsigned | there and back, ms | there | back | weight |
|---|---|---|---|---|
| `ticker.price` (what the probe sends) | 398 | - | - | 1 |
| `time` | 398 | 283 | 115 | 1 |
| `session.status` | 398 | 283 | 115 | 2 |
| REST `/fapi/v1/time`, the same minutes | 234 | 118 | 116 | 1 |

- srv's clock stood within 4 ms by its own bound (root delay / 2 + dispersion), so the 168 ms between the two ways are the road. The TCP handshake alone took 400 ms; in the branch's dry run earlier that night the same line had 250 there and back. A road can be uneven, and it changes. In Tokyo it will be a few ms, but the rule's rows are 1 ms wide (5 / 6 / 7 / 9).
- **Better, and simpler: S = news + (`serverTime` - send).** News carries the machine's clock error with a plus, the way there with a minus: it cancels. The cuts to a whole ms cancel on average too (T makes the news up to 1 ms too long, `serverTime` makes the way up to 1 ms too short). No equal ways, no clock bound needed; what is left is Binance's own two clocks, the trade's and the gate's.
- `time` is not in the method list of Binance's connector (the page is right there), so it may stop answering: on a status other than 200 go back to `ticker.price` and write an event.
- Its weight is counted apart from `ticker.price` (1, 2, 3 ... beside 6 ... 25 on one connection): the two may be answered by different services. Which of them stands nearer to the order gate is not known; both took the same time from srv.

**The clock.** `clock.csv` keeps `chronyc tracking` whole; the reader prints column 5, the correction still to be made against Google's server. It is small by construction, is no bound (that is columns 11 / 2 + 12), and says nothing of Binance's clock. The bound against Binance is in the probe's own rows: `serverTime - recv` ≤ Binance's clock less ours < `serverTime + 1 ms - send`, the tightest over an hour's rows. For the rows that stand alone (news by itself, `serverTime - send` by itself) the reader should print it; with 2 ms there and back it is about ± 1 - 2 ms (reckoned, not measured).

**Rush and calm** are apart (`rush` / `steady`), the burst's requests carry the moment. In my run of 45 s the fed jump and one live crowd (BTCUSDT) both fired.

**Lateness** as in `feed-lateness.md`: last, first and latest print of the 24 ms, T to the kernel's stamp, every 20th print of the run. But **rule 2 of the page takes the news from "the recorder's file"; the code takes the probe's own raw `@trade` stamps** (`read.rs`, `read_stamps`; the recorder holds batched `aggTrade`). The code is right, the rule has to say so before the run.

**Cold and warm.** The first REST answer after every connect is left out; on `ws` the upgrade is before the first request. A request that failed or ran out of time (5 s) leaves no row, only an event; "rows without a 200 and two stamps: 0" therefore does not mean that none was lost, and `read.sh` shows the first 60 events only. The reader should print the count of `request_failed` by line.

## 3. `setup.sh` / `read.sh` on a bare Debian 12
Tried on the official Debian 12.15 root (glibc 2.36) by `chroot` on srv, the shipped `lib/` beside the binary:
- without the loader the binary does not start (`GLIBC_2.39 not found`); **with it `--help`, 45 s of `collect probe` and `probe-read` work**: names, TLS, both lines, 174 coins, 28 925 prints read back.
- `*.sh`, `*.json` come out with LF (`.gitattributes`); a rerun of `setup.sh` unpacks over the running binary, restarts the units, appends to `probe.tsv`.
- User: `ssh probe@…` with `sudo` without a password works on a Google image when the key is in the metadata as `probe:<key>`, not with OS Login. The page does not say it.
- Disk: 1.7 GB a day → 5 GB of 55; the guard stops the recorder under 5 GB free. Ten times the rate would just fill it (51 GB), then the guard acts; the probe goes on.
- **`read.sh`** writes by `| tee out.txt` and `> probe-rows.tgz`: the old file is emptied before the new one comes. Run against an address that does not answer: exit 255, `out.txt` 30 bytes → 0; a dropped ssh does the same to the rows. After the machine is gone one careless rerun destroys the only copy.
- "Once, before the machine deletes itself" is remembered by nobody. A pass a day costs nothing and leaves at most a day to lose.
- The rows (~0.13 GB a day of stamps) land in `kb/task/TK-1125/tokyo-probe/`, not ignored by git: → `data/tk1125/tokyo-probe/`.

Not tried: systemd units, `apt` and chrony on the machine itself (the bare root has no `gpgv`, srv's AppArmor does not let `chronyd -p` read a foreign file). The chrony file is four usual lines, by reading.

## 4. What the page says of the place
"An upper edge" holds for **the road**: beside the exchange it is shorter. It does not hold for S against an order: the signature, the risk checks and the queue before the engine come on top and are not in it (the page lists them, but the rule then names a row of `life-flight.md`). So a row named by S is **the best an order from that machine could reach**, not what it would get. One sentence, ready below.
Not said either: how many moments three days bring. 26 - 29 December are a weekend and the days before New Year; the rule should name the least number it reads (30 is enough for a half, not for a 90 % column).

## 5. Tests and CI
- GC and Quality are success on 3854079c9; the merge with master e7a7ef876 is clean; `kb.py check` 0 errors.
- Tests cover the jump and crowd triggers, the burst gate, the rate cap, the refusals, the split and chunked HTTP answers, raw against batched trades, the reading rule. None covers the reconnect, a timed-out request or the scripts.

## Ready repairs
1. `src/collector/probe/lines.rs:133`: send `{"id": id, "method": "time"}`, `server_ms: v.pointer("/result/serverTime").and_then(Value::as_i64)`; a status other than 200 → `ticker.price` from then on + event `ws_time_refused`. Reader: `ways` of the rule = `serverTime - send` where present, else half of there-and-back; both printed.
2. Reader: a line "Binance's clock less ours: from … to … ms" (the tightest over each hour), a count of `request_failed` by line.
3. Page, "How to run", first line (the flags are from my knowledge, not tried): `gcloud compute instances create tk1125-tokyo --zone asia-northeast1-b --machine-type e2-standard-2 --image-family debian-12 --image-project debian-cloud --boot-disk-size 60GB --max-run-duration 72h --instance-termination-action DELETE --metadata "enable-oslogin=FALSE,ssh-keys=probe:$(cat ~/.ssh/tokyo_probe.pub)"`. After the start read the deletion time back with `gcloud compute instances describe`; beside it `--duration-s 259200` for the probe (`install.sh` takes it from `PROBE_ARGS`, `setup.sh` does not pass that through `sudo`: write it into the unit line).
4. `read.sh`: write to `out.txt.part` / `probe-rows.tgz.part`, `mv` after success; target of the rows `data/tk1125/tokyo-probe/`; the page: "once a day and at hour 66".
5. Texts:
   - Rule 2: «News = the lateness of the last print of that ms by the probe's own stamps of the raw `@trade`. Way = `serverTime` less send, the middle of the burst.»
   - Rule 4, end: «The row is the most an order from that machine could reach: signature, checks and queue come on top. Fewer than 30 moments: no row is named.»
   - «Why `ticker.price`»: «The connector lists no `time`; the live endpoint answers it (26.12, weight 1).»
   - Weight: «The recorder's refetch of lost trades may add 800 a minute: 1 280 of 2 400 together; over 1 200 the probe holds to the next minute.»
   - Opening: «what is measured there is an upper edge **of the road**».

Must before the start: 1, 3, 4, 5. (2) can be done after, from the copied rows.

## Not checked
- Anything from Tokyo; whether `time` and `ticker.price` answer equally fast there.
- The recorder under a real rush, its disk rate on a busy day.
- The dry run's own files: not kept on srv, so its numbers are the page's word; my run gave the same for REST (117) and another road for `ws` (199 against 125).

# Re-check @ d920d1e5b3161c3c31754c5ed3fdbb535c833e69 - LAND, nothing stands in the way of the start

Only the diff from 3854079c9 (11 files, + 358 - 107). **Every must of the first reading is in.** Two one-line code notes below are better taken in before the start if there is half an hour; otherwise `setup.sh` run again puts a new binary on the running machine and nothing is lost for good.

Scope vs owner words: unchanged, inside «ну ладно давай попробуй. че делать гугл клауд есть»; «Там же не колокация» is now answered in the rule itself ("the most an order from that machine could reach").

Speed first: my passes 25 - 45 s each on srv, one core; no engine run.

1. **S = news + (`serverTime` - send): holds.** The test moves our clock by - 50 / 0 / + 50 ms: S stays 5.0, the half-sum moves with the clock. On live rows from srv, 40 moments laid on real prints, my own count against the reader: `rest` 233.30 = 233.30, `ws` 399.69 = 399.69, 2 moments without `serverTime` counted as 2; news + half would have said 314.78. Under 30 moments no row is named.
2. **The end after 72 h: holds.** `clock.sh` run with stand-in `systemctl`: at the set second it stops recorder and probe and disables all three units; a second start after the end stops them again; without `stop-at` it fails loudly. A rerun of `setup.sh` does not move the end. Google's pages (by search, not opened whole) confirm `--max-run-duration` with `--instance-termination-action=DELETE`, 30 s - 120 days, and that a user made from a key in the metadata has sudo, unless OS Login is on. The command itself nobody has run.
3. **No refetch: holds, one word short.** The flag is off by default, so the ordinary collector is unchanged; with a pool file and no refetch no other REST call is left in the recorder. "A gap in its trades stays" is said. **It is not counted either:** without the refetch the search for missing trade numbers is not started at all (`shard.rs:609`, `writer.rs:571`), `health.json` says `backfill: enabled false`, only pauses of 3 s and more are counted. S does not use these trades; the numbers in the files show the gaps to whoever needs them.
4. **`read.sh` keeps the earlier passes.** Five cases: address dead, tables cut, rows cut half-way → exit 255, "READ FAILED", the old file whole, a `.part` left; two good passes → two directories. `data/` is not in git. It lies in the worktree the script is run from: run it from the main checkout, or the passes go when the worktree is removed.
5. **Texts:** all five are in and read right.
6. GC and Quality are success on d920d1e5b; the binary on srv (03:02) is of the last code commit and has the flag; the merge with master is clean; `kb.py check` 0 errors.

## Two code notes (not a condition)
- **One answer other than 200 turns `ws` to `ticker.price` for good** (`lines.rs:298`). That was my own wording, and it is too wide: over about 500 000 requests one passing 5xx would leave the rest of the run without `serverTime`. An unknown method answers **404** (tried today). So: `&& matches!(a.status, 400 | 404)`. Until then: if a pass prints `ws_time_refused`, `sudo systemctl restart tk1125-tokyo-way` on the machine; make the first pass an hour after the start.
- **The first `ws` answer after a connect can carry a foreign receive stamp** (1 of 3 runs: 0.9 ms for a 356 ms trip; the REST line leaves its first answer out for the same reason). S does not use the receive stamp. The printed clock bound does: in my rows it came out as "from 283.01 to 116.18 ms", crossed. `warm_up` for both lines mends it; the copied rows can also be read again without the first row after each `connect`.

## For the person at the console (from my knowledge, not tried)
- On a new project `gcloud services enable compute.googleapis.com` first: `-q` answers "no" to the question whether to turn it on.
- After the start see that the end is set: `gcloud compute instances describe tokyo-probe --zone=asia-northeast1-b | grep -i terminationTimestamp`.

Not checked: the scripts on a real Google machine, systemd and chrony there; a day of real rush.
