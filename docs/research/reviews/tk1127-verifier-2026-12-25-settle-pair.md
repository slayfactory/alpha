# TK-1127 / H-578 verifier: the one read of the last half hour (PS-1574) - RETURN for texts, every number stands

Branch `t3/tk1127-settle-pair` @ cdae71f7a9fd53b11762789984590eada1112ea9, result `kb/task/TK-1127/settle-pair-result.md`. 25.12.2026. $ on 500 $ a leg, x 8 %, after fees. GC and Quality are green on this SHA (read by me); origin/master is an ancestor.

**Verdict: RETURN. The word «the pair pays» is right: 84 of 84 contracts come out the same by my own code, and it holds under every settlement price and delay I tried. Returned are texts only: one sentence is false (SNT), one reads its rows wrongly («one side carries it»), one registered row is missing, two minute stories are loose, the ways on are not written. No run, no rule and no table has to change.**

Scope vs owner words: «либо где огромный винрейт типа 90%+» - the page says plainly it is not reached (22 of 48); «если сджелки реально охуевше приносят» - 13 $ a contract, 47 $ a month (model), said; «не забывай проверять себя в спеке на хуйню» - the attack section is there and its counts are right. No extra work in the branch.
Speed first: the past was fetched and read in 169 s; my rebuild loads 1.6 GB in place and runs 84 contracts x about 30 variants in 11 s on 4 threads (measured).

## 1. Order of events: clean
| moment (UTC + 4) | what |
|---|---|
| 19:39:10 | page commit 8af947fda |
| 19:52 | PS-1574; the row, the named trade, the word, the rows beside, the traps are the page's text word for word (diff). Its tables of the seen, the blind counts and the money model are left out |
| 19:53:31 - 19:56:20 | the read (file times on srv) |
| 19:56:46 | raw output, 1dceef902 |
| 20:00 - 20:01 | second run, for `minutes.tsv` and `index.tsv`: the seven raw tables equal byte for byte (cmp on srv, md5 against git) |
| 20:03:35 | the text, cdae71f7a |

- 8af947fda to cdae71f7a in code: a tape written beside the run and its printer. No rule, word or list line changed. The page itself is unchanged.
- The word by my own sum: + 867.9 without the best T, + 23.15 a T, + 11.45 after t x error, t 1.678. Same.
- The first condition of the word can never decide: when the bets without the best sum to zero or less, mean / error is at most 1, so the second fails too. For the next page.
- The list: the exchange's public list holds no USDT perpetual closed in the read days that is missing from the 84. All bans are T - 30.

## 2. Rebuild
Own Rust, `kb/task/TK-1127/settle-pair-verify/v.rs`, nothing from `looks/src/settle`. Compared per contract: $, both filled shares, first fill minute of each side, dollars beyond each limit, orders on the bound, both entry prices, their delay, settlement price, index average, window. **84 of 84 equal.** Also rebuilt and equal: x 2, 3, 5, 12 %, rejected at x 8 %, long only and short only at x 8 %. Half years, rule, window, late, thin, no fill, the fall, the capital: added up by me, equal. **Not rebuilt, only added up from the raw tables (equal): lone leg 1 %, T - 240, legs of 1 000 and 5 000 $, placebo, limits before the ban, second form.**

## 3. Nothing from ahead; how fresh F must be
- F, the mark and both limits use minutes closed by the start of the minute; a fill needs a print at least 1 s later. Entry a minute before the ban, own side, taker.
- The index is public only by minutes, so «F by the second» cannot be rebuilt. The limit already moves only once a minute.

| the limit | legs filled, of the 36 | sum | mean - t x error |
|---|---|---|---|
| live 1 s after the minute (page) | 36 | + 1 111 | + 11.45 |
| live 3 s after (F 2 - 3 s old when it goes live) | 36 | + 1 111 | + 11.41 |
| 10 s / 20 s after | 36 / 36 | + 1 072 / + 923 | + 10.5 / + 5.5 |
| F a whole minute older | 35 | **+ 702** | **+ 1.3** |

- **An F one minute old costs over a third of the money:** SKATE + 90 to - 50, LEVER - 22 to - 179, BSW + 83 to + 33. Seconds do not matter, a minute does.
- Entry worse by 0.1 / 0.2 / 0.5 % on each leg: + 1 027 / + 943 / + 691, still «pays». So the 43 late entry prints do not carry the word.
- A print at least 0.5 % beyond the limit asked: 35 legs, + 1 286; 1 %: 30 legs, + 1 040.
- Bound of 10, 5 or 3 % for all, moved or rejected: + 898 to + 1 139, «pays» each time.
- STMX is entered 64 s late, after its ban: it could not be entered. - 2 $, no effect.

## 4. By hand
- **AMB 21.02.2025 (+ 245).** Entry 08:29:00: 0.002294 / 0.002292. 08:30:59.542 a buy of 20 551 at 0.002443 against our 0.0024415: 9 % of the long. 08:31:01.066 and .563, 0.002389 and 0.00239 against 0.0022878: the rest, booked 4 % under the market. The index went 0.00226 to 0.00088; settled at the average 0.0011723, the mark's last 0.0011763.
- **NEIROETH 26.09.2025 (- 78).** Entry 0.00747 / 0.00738 (1.2 % of spread, 6 $). 08:31:03.791 a buy sweep to 0.0076 against 0.0075738: all sold. The index then rose from 0.0067 to 0.0085. Page 0.00863, my average 0.0078305, **the mark's last 0.0085793**: here the mark left the plain average between 08:42 and 08:45.
- **BNX 17.03.2025 (- 71).** 08:31:01.009 - .031, prints 1.8044 - 1.8049 against 1.7430645: all sold in 22 ms. The page settles it at 2.000: 1.45 M $ of ordinary trades at a round price in the two minutes after T. The mark's last 1.8104, the average 1.8232. At the mark: - 20.

## 5. The settlement price: the mark at T is right, the «block» only from 10.12.2025
- **A real settlement block exists on 5 of the 48:** FIS, REI, SKATE, VOXEL (10.12.2025), AIA (11.12.2025). One price finer than the tick, 0.96 - 7.5 M $, equal to the mark's last close within 0.01 %. That is why the seen contracts of autumn 2026 looked right.
- **The other 43 are ordinary trades of the seconds after T:** PERP under 1 $, RAD 5 $, AUDIO 15 $, 26 of 43 under 10 k $, up to 64 prices (ALPACA 754). All 32 that differ by over 0.3 % except AIA are of this kind.
- The mark's last close before T is within 0.3 % of the index average on 80 of 84; off: NEIROETH + 9.56, BNX - 0.70, AIA - 0.42 (its true block says the same), AMB + 0.34 %.

| settled at | sum | without the best T | mean - t x error | word |
|---|---|---|---|---|
| block, else average (page) | + 1 111 | + 868 | + 11.45 | pays |
| **mark at T** | **+ 1 236** | **+ 993** | **+ 14.40** | pays |
| index average | + 1 282 | + 1 039 | + 15.41 | pays |
| last print before T | + 1 082 | + 842 | + 10.93 | pays |

At the mark with F a whole minute older: + 826, + 4.1. The word does not depend on the definition; the page's is the harsher of the three defensible ones.

## 6. The sentences - what to change
1. **False: «SNT has no futures files and is not in the 84».** SNT of 13.05.2024 is in the 84 (`rows.tsv`, and it stands in `word.txt`). Out is the second line, SNT of 14.04.2025. Ready: «One post line is out: SNT of 14.04.2025; its contract had already closed on 13.05.2024, which is in the 84.»
2. **«One side carries it: long only + 12, short only + 1 099» does not follow from these rows.** They measure the fall of the contracts: from entry to settlement - 2.7 % on average, + 1 125 $ to any short, - 1 125 $ to any long. The pair does not hold that. What each limit brought is its fills against the settlement: **sells over F + 1 209 $ (22 contracts filled), buys under F + 46 $ (14)**, costs - 143. So one side does carry it, and it is the sell that closes the LONG, the opposite of what the rows suggest. Ready: «One limit carries it: the sell over F + 1 209 $ on 22 contracts, the buy under F + 46 $ on 14. Long only (+ 12) and short only (+ 1 099) say another thing: the contracts themselves fell 2.7 % on average into the settlement.»
3. **Missing: start T - 60**, registered in PS-1574 among the rows beside and in the raw tables: x 3 % + 567 (49 of 84), x 8 % + 1 158 (26), the furthest against a lone leg 60 % (AMB). Long / short only at x 3 % too: - 27 (46) / + 886 (51).
4. **«Price stayed 9 % over F to T» (NEIROETH), «stayed 6 - 9 %» (BNX):** at the minutes' ends it was + 2 to + 16 % and + 5 to + 21 %. True of the last nine minutes only (8.7 - 10.3 and 5.5 - 8.8 %).
5. **The settlement line:** say why. Ready: «Only 5 of the 48 prints are the exchange's settlement (from 10.12.2025, one price finer than the tick, equal to the mark); the other 43 are ordinary trades after T. At the mark at T: + 1 236, without the best T + 993, mean - t x error + 14.40.»
6. **Losses in two lines and the ways on (RULEBOOK 4 and 5), neither is there.** 26 above zero + 1 341; 3 losers with a fill - 171 (NEIROETH, BNX, LEVER); 55 with no fill - 59. Ways on that the numbers point at: a fresh F each second (section 3); what tells NEIROETH and BNX (index turning up after the sell) from AMB; the closed days with a real block; one live hour.

Right as written: «not reached», 22 of 48, 26 of 84, 55 without a fill, the half-year table, both signs around 6.08.2025 (before it + 1.25 after t x error, thin), + 1 415 / - 161 / - 143, the capital row, 47 $ a month (12 of 20 calendar months with a closing are above zero).

## 7. Land checks
- 56 files, all the task's own but one sentence in `docs/COMMANDS.md` (it leaves out the stage `past-read`), the card, `main.rs` and `parse.rs`.
- `looks/src/notices/parse.rs`: two functions become `pub(crate)`, not a line of behaviour. H-568 and H-575 cannot change.
- Tests: 11 of the 13 run alone against 15 broken copies. 10 are caught. One is no fault (the condition of section 1). **Four live:** the word with «or» instead of «and», the word without its error, the funding sign, the mark taken from the minute still open. The first two fall to one line: `assert_eq!(word(&[10.0, 10.0, 10.0, -15.0]), Word::NotShown);` (run: right code says not shown, both broken ones say pays). Numbers here are not touched: the word is recomputed, funding paid is 0, the mark's bound touched one order.
- `settle_result.py` groups and adds; what the page takes from it is confirmed by my Rust, so not returned under В-367.
- The bank row H-578 still says «the 51 pairs» and has no outcome; no result entry in the Chronicle yet. The coordinator's step.

## Not checked
What the exchange booked per contract (NEIROETH above all); ADL, queue and own size; the bound of the day; the texts of the posts beyond time and list; 8 of the 19 contracts at 15 % are in today's list under a later closing (two at 3 %), covered by the bound rows above. The critic's monthly files for H-575 on srv hold some closing days; its record names only the hour after the post.

Opened: the 84 contracts' files of T and T - 1, nothing else of the past, no closed day.

# Second reading @ 0e33d0e4802c1e8eea53f252a6a9ebb898e7294b

**Verdict: RETURN for one label. The row I asked for came in under a wrong name: «entry T - 60» is «start T - 60», another trade. Everything else is in and right, every sensitivity number is confirmed.** Read: the diff cdae71f7a..0e33d0e48 of the result page, the card, `docs/COMMANDS.md`, `tests.rs`. Code and output: `settle-pair-verify/v2.rs`, `second.txt` (12 s on srv).

Scope vs owner words: «если сджелки реально охуевше приносят» - 26 of 29 filled, a miss 1 $, no stop, the honest leg and «never moved: + 124» now stand at the top. No extra work.
Speed first: one build, one pass of 12 s, files read in place.

## Must change
1. **`settle-pair-result.md:49` and `:56`: «entry T - 60» → «start T - 60 (limits over the whole last hour, entry T - 61)».** The table's «entry T - 240» moves the entry only, with limits in the last 30 minutes; this row also lets the limits stand in the half hour before the ban. The registered page calls it «start T - 60». Mine, x 3 / 8 %: start T - 60 as in the raw table + 567 / + 1 158; a real entry at T - 60 with limits from T - 30 + 894 / + 1 118. The 60 % against a lone leg (AMB) belongs to the start row too.
   - The same row enters PORT3 and AIA at T - 61, before their posts (32 and 31 min before T): it could not be done. Without the two + 1 211 on 46 half hours, so it flatters nothing. One clause.

## Numbers against their source
| what | source | mine |
|---|---|---|
| never moved | + 124, word lost | + 123.8, - 8.78, 22 contracts above zero |
| every 10 / 5 / 2 min | + 404 / 770 / 959 | + 403.7 / 770.3 / 959.0; the word is lost at 10 (- 5.80), holds at 5 (+ 3.98) and 2 |
| 5 000 $ at a tenth of each print | + 7 381 | + 7 380.8 |
| worst own-side print of 5 / 15 / 55 s | + 1 009 / 851 / 474 | + 1 009.5 / 850.8 / 474.2, the last - 0.95 |
| spread of late / on-time entries | 0.04 / 0.39 % | 0.039 (43) / 0.388 (41) |
| one side under 5 000 $ in the entry minute | 38 of 84 | 38 |
| entry T - 240 | + 930 / + 1 138 | + 930 / + 1 138, rebuilt |
| 14 of 22 sells with F down 4.5 - 23.5 % | `sens.txt` | 14 with AMB at its mean fill (- 7.0; its first tenth filled at - 1.4) |
| ADL + 862 to + 1 021 | `sens.txt` | read: + 861.8 / 906.0 / 969.1 / 1 021.4, all above + 10 |
| cover + 1 272, 29 of 29, worst half hour - 3 | `tables.txt`, `word.txt` | read: 1 272.4, 29, - 2.9 |
| 82 $ a month, 12 of 24 months, + 52 $ a plus | `tables.txt` | 1 060 / 13; 12; 51.6 |

- The first record's six texts and the critic's seven: all in, but for the label above. «4.7 %», the SNT line, «one side carries it» and «stayed 9 %» are gone.
- Test line and `COMMANDS.md`: as asked.

## Optional, in the same edit
2. **`:13` «seconds do not matter (verifier)» is my own loose phrase.** 3 - 5 s do not; 10 s gives + 1 008 to + 1 072, 20 s + 808 to + 923, 40 s + 673 (the critic's counts with no order in between, mine with the old one standing). Ready: «up to 5 s late nothing changes, 20 s costs 190 - 300 $».
3. **`:93` «entry hours ahead avoids it (T - 240: + 1 138)».** It softens it: at T - 240 55 of 84 prints are late too. At the worst print of 55 s it gives + 845 (+ 3.6): the word holds there, at T - 31 it does not. Ready: «Entry hours ahead softens it: T - 240 at the worst print of 55 s + 845, the word holds (verifier)».
4. **The card, the line on H-579:** «1 - 4 % beside the nearly known average» (Bybit) and OKX's «1 % in the last half hour», «few contracts are closed in 2026» stand in no record or table I can open; the branch `t3/tk1127-bybit-close` holds code only. Give the source or mark them as a guess. They concern another hypothesis.
5. `:91`: at the mark NEIROETH shrinks only from - 78 to - 74; the sentence is true of BNX.

CI on 0e33d0e48: GC and Quality completed with success (read by me after the run). Nothing but the label stands before LAND.
