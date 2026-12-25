# TK-1127 verifier: the exchange's notices (H-559) and the notice trade stopped blind (H-562)

Object: `t3/tk1127-notice-trade` @ b626965f7933cdc0aab77dc37a28f02d2a52af4b, 30 files, against master a827d0844. 25.12.2026.
**Verdict: RETURN. Every headline number holds in a recount of my own. It does not merge (conflict in the card), the fetcher takes an empty 202 for the end of the list, and seven texts need a word, the first of them before landing.**
Scope vs owner words: «отложенные задачи для поиска - выяснить какие данные еще можно собрать чтобы построить на них гипотезы» - met: one free source, counted against our sticks. «поверхностные выводы ложно положителные ложноотрицательные не нужны» - the yes is attacked below by the tape and by any coin, the no (POWER) by other spellings. «не забывай проверять себя в спеке на хуйню» - text 6: a rule said to be live stands in no spec.
Speed first: own code, 8 s a pass on 3 threads; the stored bodies and tapes, no request to the exchange, no engine run.

## 1. The headline (own parser, own join, own tape reader)
| claim | mine | word |
|---|---|---|
| 376 notices; 3 970 blows, 1 625 lots | the same | holds |
| 31 blows within 60 s behind 13 notices; 60 s before 0; 4 lots | 31 / 13 / 0 / 4, by a strict and by a wide rule of names (any capital word equal to a ticker) | holds |
| by title 23 behind 11 | two posts «Multiple ...» carry 8 | holds |
| 147 touch a trading contract | 159 by my rule; the 14 that differ are read: see text 5 | holds within its rule |
| 38 notices reach 1 % in 60 s | 38; tenth 0.92 s; in the 60 s before the stamp 8 | holds |

- **Nothing is missed by the names.** Blows of **any** coin near any stamp that my join does not tie to it: 29 in the 60 s after, 21 in the 60 s before. That is chance; none of those coins stands in the text of its notice.
- **By the tape alone** (furthest print from the price at the stamp, no list of blows): 5 % within 60 s on 27 pairs, before the stamp on 0. The 23 pairs of the note, LYNUSDT (- 19.3 %), and three slower moves (text 4).
- **By hand:** the 13 posts name their coins in the body or title, all right. 15 at random of the 229 «touch none» (seed 25122026): stock tokens, earn, referral, stock futures, broker upgrades; 15 of 15 right (BTC and BNB only as a fee).
- **The list is whole:** each catalogue in use reaches back to 1 - 2 October; both runs gave the same pages and counts; all 10 contracts whose tape ends in these days and the one that begins after 2 October are named.

## 2. The floor
Fair. It rests on three blows, each on one of 78 other days (Q, UAI, BULLA): 3 / 78 = 0.0385. Other floors, same pairs: any minute of the other days 0.039; any minute of the 3 days on each side 0.064; the other minutes of the same day 0.066. None changes the word. The band is drawn over notices rightly; its upper end is infinite because about 5 of 100 draws miss all three. The 31 itself is 10 - 52 by posts (model).

## 3. POWER and the ten rises
- All ten rises and POWER repeat to the ms and the per cent. I did not rank the 41 311 coin-days again.
- Searched in titles and bodies, any case: Power Protocol, POWER, Powerloom, Irys, JCT / Janction, EVAA, AKE / Akedo, Fight, AT / APRO, Q / Quack, Portal, `龙虾` / lobster. POWER appears only as «computing power», «spending power» and NuScale Power (a stock). For the other nine nothing new; AT also stands in a withdrawal list of 5 November.
- Notices of 7 December: 02:00, 09:45, 11:00, 13:00 (a quiz, stock futures, GLMR and PORTO off margin, a referral). None is about POWER.
- **The larger day was the 6th: + 226 % from 00:28 to 18:25. On that day Binance stamped nothing at all** (5.12 08:08, then 7.12 02:00). The note stops at the 7th.

## 4. The critic's seven texts
All seven stand where he put them. Measured again on his 24 pairs of 14 posts:
- first print 1 % away 892 - 3 243 ms after the stamp; coins of a post at most 2 ms apart; half of the way in 1 ms at the middle, within 5 ms on 21 of 24: hold;
- bans: 21.10 09:30 (stamp 09:30:01.9), 15.12 11:15 (stamp 11:14:51), 5.10 08:30: read in the bodies, hold; 169 blows of my count under the futures bans, with his 6 of the other contracts 175 against his 176; 0 lots;
- **+ 0.3 % at 5 ms is counted from each coin's own first print, not from «the first jump of the post» as he defines the hearing.** By his definition 0.7 at the middle, 0.9 on average, further on 15 of 24; by the coin's own print 0.3 / 0.7, 14 of 24. The decision stands: it rests on the hearing.
- No sentence says money can be earned. H-562 is postponed, no $ was opened.

## 5. Checks
- Rust: GC and Quality success at 5c99225a2; no built code changed since. At the head Quality success, GC running when read. `kb.py check` 0 errors, 5 old warnings.
- **Merge with master a827d0844: conflict in `kb/task/TK-1127.md`** (master replaced the list under «Next»). `looks/src/main.rs` merges by itself.
- **Fetcher, run against a made-up server:** HTTP 429: one wait as long as the server asks, the same address, then stop; 403: stop. An empty 202 or a 500 on a page of the list: **the catalogue ends there and the run says «done»** (3 of 9 kept); on bodies it goes on asking. One host always. The stored list did not suffer (1), the next one may.

## 6. To put in
Stopping:
1. **Card:** merge master, keep its «Next» whole, put the two paragraphs of the branch after it. In the second: «5 ms later 0.3 - 0.7 % is left»; at its end: «Left to count: Korean listings (25.12: Upbit refused the first request, Bithumb's list did not open; not gone round).»
2. **`notices_fetch.py`, `get`:** any HTTP error but the first 429, no answer, an empty or broken body, a status other than 200: `sys.exit` with the code, as for 403; no `return None`. A new start goes on by id. No new fetch is needed.
3. **`notices.md`, Result, after the first line:** «LYNUSDT is out (В-356). For reference: the futures post of 15.12 names it too, it fell 19.3 % in the same minute.» The drop is named nowhere now.

Not stopping:
4. **Kinds:** «Slower than a blow, 5 % from the price at the stamp within 60 s: BULLA 28.10 - 5.7 % and 10.11 + 7.3 % (its last-price protection begins / ends), PREDICT 10.12 + 7.9 % (listing resumed).»
5. **Coins by text:** «One of the 147 is false (30.11, letters A - D of a table). Eight that name coins in running text are missed (1.10, 30.10, 31.10, 10.11, 14.11 with 87 networks, 16.11, 9.12, 14.12). No blow behind any.» And in «Which notices»: the updates of the security incident do name coins.
6. **Filter:** in place of «and goes into the live rules»: «and belongs in the live rules; `spec-v8-draft.md` has no such row yet».
7. **POWER:** add «Its larger day was the 6th, + 226 % (00:28 - 18:25): no notice of any kind that day.»
8. **Attack, first point:** replace by «The stamp is not the publication: the market hears 0.9 - 3.2 s later (critic).» «The time left is smaller» is said of a time nobody has. **The other side:** in place of «history before 1.10 is on the same list»: «more posts would not make us hear earlier».
9. **`notice-trade-draft.md`, on top:** «5 ms after a coin's own first print + 0.3 % is left at the middle (0.7 from the first print of the post)». **What for:** strike «Yes: ...» and «No, or a zero before 300 ms»; no $ is asked any more.

## 7. A direction
Two notices change the mark's own rule on one coin (BULLA, last-price protection on 28.10, off on 10.11), and the coin moved 5.7 and 7.3 % within the minute (on 28.10 it was already running, 39 prints a second). For the mark study: two dated switches of the rule on one tape.

## Not checked
Whether an older list would show other kinds; the ranking of all rises; the outsider's study; Bybit's list of the critic; the tape against the exchange's own archive.

Reproduce: `kb/task/TK-1127/notices-verifier/recount.rs` (input: the jsonl as one line a notice, `notices/list.tsv`, the critic's `events.tsv`), `recount.txt`.
