# TK-1129, verifier: a system-generated (HMAC) key beside Ed25519 (`t3/tk1129-plain-key` over `1a2980692`)

**Second reading, LAND `t3/tk1129-plain-key` @ `29cb2643c420f8756dee6a5d01559eaa6b0d4874`, on green GC + Quality.** The four repairs are those of § 1 and the key's folder is named as § 5.1 asks. Against `890183289` the programs' sources differ by the test module of `keys.rs` alone. Of § 5 the rest stays open: the puller's `--exclude`, the retry against the hold of -1003.

**First reading:**
**RETURN `t3/tk1129-plain-key` @ `895c4494b1867999576ce213b57514e2c2a625f6`, for its tests only: four of its own tests fail there and GC cannot be green (§ 1, the repair is given).** In the programs' sources I found nothing that loses money or leaves a position bare. They are the same at `890183289` and `895c4494b`. A next head that changes only tests and texts needs no second reading of the sources.

- **Scope vs owner words:** «можно запускать тест»: the key the owner has, accepted by its form; nothing beyond that but the retry of a refused first question (§ 3), which helps both kinds.
- **Speed first:** my warm tree on srv, cores 0-2, the tests side by side. From the record's closed tick to the sealed order: 4.5 us with HMAC, 2.4 us with Ed25519 (median; least 3.2 and 1.7). The 2 us are the signature itself. Allocations 0 with both.

Measured on srv unless marked «read» or «reckoned». No real key, no request to the exchange. Probes: srv `/root/tk1129-verify-key`.

## 1. What to repair: four tests, no program
CI stops at the first red program of tests (`whole` of the guard), so at `890183289` the tests of `bot/hands` never ran there. I ran all of them on srv: 5 red. `895c4494b` repairs one (the made exchange's clock in the guard's test; my own repair was the same line, green). The other four files are unchanged, so they stay red:

| test | why it is red | repair, run by me: green |
|---|---|---|
| `a_key_without_a_session_signs_each_request`, `a_refused_key_shuts_the_entries`, `a_late_stamp_at_the_opening_is_asked_again` (`bot/hands/tests/tapes.rs`, lines 2622, 2636, 2660, 2672) | `h.sent(0)` gives the short form `21ms c0 l`, the test looks for the request's text | `whole_text(&h)` there: `fn whole_text(h: &H) -> Vec<String> { let w = h.w.borrow(); w.sent.iter().map(\|x\| x.2.clone()).collect() }` |
| `anything_else_is_refused_without_a_part_of_it` (`bot/hands/src/keys.rs:136`, test module) | the right message «key file: bad API key» holds the letters `API` | look for `APIKEY` and `API-KEY` in place of `API` |

With the repair the three tapes confirm what they claim: two signed first questions and no logon; a refused signature asked twice (once a connection) and not again; a refused stamp asked four times and entries open.

`git diff 890183289..895c4494b`: tests only; the long walks now run with HMAC alone. With Ed25519 they were green at `890183289`, on CI and here.

## 2. The signature: right
- My check from outside (Python's own HMAC): **27 of 27** requests right. WebSocket: orders LIMIT and MARKET on both sides, cancel, status, positions, the first question. REST: open orders, open algo orders, positions, symbol settings, trades.
- Parameters sorted by name, `apiKey` inside, numbers as sent, no percent-coding, as the exchange's page says. Its own vector and the branch's both reproduce.
- The longest order with a key of 64 characters is 435 bytes; the buffer is 768.
- Not checked from outside: algo order, countdown, commissions, leverage. They sign by the same function (read), and the made exchange checks them in the branch's tests.
- Not confirmed: that `v2/account.balance` weighs 5 (I did not get that page).

## 3. The first question refused, slow or lost
My tapes: a long open, both order connections cut, a close wanted every 100 ms. Both kinds of key gave the same.

| the first question is | the first close on the wire | longest silence of the pulse |
|---|---|---|
| answered | 100 ms | 100 ms |
| refused with -1008, once on each | not measured | 1 042 ms |
| refused with -1008, twice on each | not measured | 2 063 ms |
| refused with -1021, twice in all | 1 100 ms | not measured |
| refused with -1003, -1007 or -1008, six times in all | 3 100 ms | not measured |
| refused with -2015 once | 100 ms; entries shut until a restart | not measured |
| refused with -2015 or -1022 on both | never by the bot | no end: the guard sells |

- The guard sells after 1 000 ms without a pulse. So one refusal on both connections at once, with a position held, already ends in the guard's sale at market (by 42 ms on my tape). That is the safe side, and on master the connection never came back at all.
- One connection silent at its opening: the close goes at once by the other; the silent one is given up after 4 s.
- -1022 on a close in the middle: entries shut, the next close still goes.
- With entries already shut for good, a refused connection is not made again (read: `!self.desk.stopped`). With both so, the pulse stops and the guard sells.
- My tape of a first answer 800 ms late did not hold the answer back (the close went after 51 ms), so a slow answer with no other connection is read, not measured: the close waits for it, 4 s at most, and the guard sells after 1 s.

## 4. The guard, the rest of the exchange's calls, leaks
- **Guard:** signs by the same account; its walks with this key are green here: a killed bot sold out, a dead machine sold by the resting stops, a restart, a thousand lots with cuts. The listen key takes the API key alone, as the exchange's page says.
- **Leaks: none found.** `Debug` shows the kind of key only, an error of the key file no part of it, the drill's record stars `apiKey`, `signature` and `listenKey`, a path is cut at `&signature=`.
- **Stamp and window:** as on master: entries 100 ms, closes and others 1 000 ms, the stamp of the turn's start.
- **Ed25519:** requests as on master; the one change is the retry after a refused logon.

## 5. Small, not blocking
1. `first-day.md`, step of the key: name the folder, `/home/bot/bot.key`, **never under `/home/bot/run/`**. The page's puller copies that folder to srv, a key file with it. In the puller add `--exclude=*.key --exclude=*.pem`.
2. A refusal without an end makes 584 connections in 5 minutes (measured), about 1 170 of weight a minute (reckoned). The retry does not heed the hold of -1003: wait the longer of 1 s and the hold.
3. Later: with HMAC each request is signed, so a close could go on a connection that is up and not yet answered.

Runs at `890183289`, all tests of wire, hands, guard and live: 5 red as in § 1, the others green. CI there: Quality green, GC red by the guard's test. At `895c4494b` both were running when this was written.
