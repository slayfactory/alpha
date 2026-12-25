# TK-1127 verifier: Binance's notices from h + 30 s, and the past counted blind (H-570), `t3/tk1127-binance-past` @ 1d73aac97, 25.12.2026

**RETURN: the head does not merge with master (`looks/src/upbit/mod.rs`), and three texts. The seen days are right: my own reader gives all 120 rows, 19 pairs, 10 posts, - 1.75 % at 60 min. The past count opened no price at all, but its title rules missed three posts: 93 posts and 198 pairs, not 90 and 192; enterable 76 / 159, not 73 / 153. Futures delisting is 23 posts, all enterable, yet two of them settle inside the hour: a way of 60 min exists for 21.**

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - another speaker, stops in the bars; no page and no yes is claimed.
Speed first: 30 pair-days and 15 control days read by my own program in under 3 min on srv with 3 threads; the past is titles and file names only; no engine run.

Own code on Binance's public daily aggTrades: `kb/task/TK-1127/binance-past/verifier/` (`seen.rs`, `seen.tsv`, `control.tsv`).

## 1. The seen days
- **120 of 120 rows equal** (30 pairs x 4 starts) and all 480 bar results.
- Thesis, h + 30 s, 60 min: 19 pairs / 10 posts, - 1.75 % by pair, - 3.04 % by post, 2 posts of 10 over zero; 10/10 3 / 4 / 12, - 2.16 %.
- The six banned: 4 posts, + 18.75 %; 10/10 4 / 0 / 2, + 7.00 %.
- **The bans are right by the texts:** PTB and MITO from 21.10 09:30:00, the post came at 09:30:01.9; GUA and PNUT from 15.12 11:15:00, the post at 11:14:51.2, so open at h + 5 s and shut at h + 30 s. All six are named in the note.
- **"Went on" is true of five of the six:** PNUT after the margin post is at - 0.51 % at 60 min.

## 2. The control jumps
- Rebuilt for the spot kind (EPIC, HEI, MOVR): 15 moments, 10/10 2 / 0 / 13, + 1.03 %, by pair + 1.02, way 60 + 2.20: equal. Read: the first 1 % one-second jump within 30 min of the clock time, other days, no notice on the coin, the same trade rule.
- Not size-matched, as the note says: control 1.0 %, notices 5 - 15 %. It carries no sentence of the result.

## 3. The past count
- **No price was opened, before or after h + 30 s.** The code reads titles, bodies and the list of file names; no tape of these days lies in its folder.
- From its own table: 90 posts, 192 pairs, 87 days; enterable 73 / 153 / 72. As told.
- **Three posts are missing** (`parse::kind`: the word "alpha" sends a title to Binance Alpha, "futures" is found inside "SynFutures"):

| day, title | kind | contracts in the archive |
|---|---|---|
| 2025-06-26 «Binance Will Delist ALPHA, BSW, KMD, LEVER, LTO on 2025-07-04» | spot delisting | ALPHA, BSW, LEVER |
| 2025-09-17 «Binance Futures Will Delist USDⓈ-M ALPHAUSDT Perpetual Contract (2025-09-23)» | futures delisting | ALPHA |
| 2025-10-25 «Binance Will List Giggle Fund (GIGGLE) and SynFutures (F) with Seed Tag Applied» | listing | GIGGLE, F |

| enterable, posts / pairs | told | right |
|---|---|---|
| all | 73 / 153 | 76 / 159 |
| futures delisting | 22 / 50 | 23 / 51 |
| spot delisting | 14 / 31 | 15 / 34 |
| spot listing | 17 / 25 | 18 / 27 |

- Winners needed at one-sided 5 %: all 46 of 76, futures 16 of 23.
- **Settlement inside the hour:** PORT3 (post 2025-11-23 05:57:34, ban 06:00, settled 06:30) and AIA (post 2025-12-11 11:43:47, ban 11:45, settled 12:15). Both can be bought, neither can be held for 60 min. For the 60-min way 21 posts are left: 15 of 21 needed.
- Four settlement moments in `past-past.tsv` are a day early (by the texts CVX, RAD 2024-05-14; AUDIO, MDT 2024-05-16). The count does not use them; a page would.
- Launchpool, HODLer airdrop and Megadrop posts (94 titles of catalog 48) announce listings too and are not counted.
- The other kinds hold by reading the titles; no post stands under a wrong kind.

## 4. False yes, false no
- - 1.75 % comes from 10 posts, 1 - 3 a kind: the note calls no kind, right.
- Futures delisting + 11.5 % is **one post**; the banned ones went the same way, so the kind is the best next page, not a result.
- The ban began 2 s before the post in October and 9 s after it in December: the past "enterable" takes stamp + 32 s; a coin whose h comes later may be shut.

## 5. Gates
- GC and Quality: success on 1d73aac97. No key, address or name in the diff; public endpoints.
- **Conflict with master 5c97fceb2 in `looks/src/upbit/mod.rs`.** With H-569 (`t3/tk1127-upbit-past`) it conflicts in `looks/src/main.rs` and `looks/src/upbit/mod.rs`: merge one, then the other.

## 6. Texts
Stopping:
1. **Merge with master**, all modules kept.
2. **«The past has the posts to count: 90 posts, 192 pairs; 73 posts / 153 pairs could be entered at h + 30 s ... Futures delisting: 22 posts, 50 pairs, all enterable.»** → «The past has the posts to count: 93 posts, 198 pairs; 76 posts / 159 pairs could be entered at h + 30 s (contract 24 h before, no ban). Futures delisting: 23 posts, 51 pairs, all enterable, but PORT3 (23.11.2025) and AIA (11.12.2025) settle 31 - 32 min after the post: a 60-min way exists for 21 posts.» Better: mend the two title rules with a test each and make the past tables again; until then a line under the table: «Three posts are missing here (the verifier's record § 3).»
3. **«The six banned pairs all sit in delisting posts and went on»** → «The six banned pairs all sit in delisting posts; five went on, PNUT after the margin post did not (- 0.51 % at 60 min)».

Useful, not stopping:
4. «What to try next» 1: «on the 23 past posts (all enterable, 21 with a full hour)»; the winners needed: 16 of 23, for the hour 15 of 21. Item 2: 35 posts, not 34.
5. «Not checked»: «Launchpool, HODLer airdrop and Megadrop posts are not counted as listings.»
6. The four settlement moments a day early, before a page reads them.

## Not checked
The control of the other kinds, the power column (a model), "same ticker, same coin" in the past, funding, the book.

## Re-check @ 2598919a470b8195e9c93782285f07f5d30b5c2c (branch `t3/tk1127-upbit-past`, H-569 and H-570 together): LAND
- **The two title rules move three titles of 1 812, the three named in § 3, and no other.** On the 376 notices of H-559, already landed, they move none: the 3 "alpha" removals there say "Binance Alpha".
- The past again: 93 posts / 198 pairs, enterable 76 / 159 on 75 days; futures 23 / 51, 21 with a full hour; spot 15 / 34, listing 18 / 27. Winners needed 46 of 76, 16 of 23, 12 of 15, 13 of 18: right.
- **No price of the past was opened:** the change adds only names of files (six rows of `past-exists.tsv`), and no tape of these days lies in either folder on srv.
- The texts of § 6 stand as given, 1 - 5; item 6 is named in the note as to be mended before a page.
- Merge, tests and CI: see the re-check in `tk1127-verifier-2026-12-25-upbit-past.md`.

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - unchanged: a count, no page and no yes.
Speed first: titles and tables only, no run.
