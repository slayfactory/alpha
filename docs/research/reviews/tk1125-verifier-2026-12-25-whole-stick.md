# TK-1125 / TK-1127, verifier: the records of 25 December (cards, В-376, new-days rows, H-573, H-574, life-flight)

Branch `t3/tk1125-whole-stick` @ ca78db3228f0d476d7b56e0fbc4c031dcfa330ff. Docs, look codes and scripts; no `src/`, no `looks/src`. 25.12.2026.

**RETURN, texts only. Three sentences say what their sources do not: В-376 on the mark at the entry, the card's «other 95 lots», the bar of the fast stick in the new-days page. All other numbers of the card's key-task line, items 51 - 52, В-376 and the TK-1127 lines agree with their sources. The eight texts of `life-flight.md` are in. No table, no run, no code to change.**

- Scope vs owner words: «убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались» - the records say it is not reached and what was tried; «хотяб верхнюю/нижнюю треть четверть пятую» - the measure stands in В-376, with one tip only; «поискать выходы, входы или места, где можно срезать убыток с помощью Марка» - both results are told, the one at the entry wrongly (text 1). His five sentences in В-376 are verbatim (local session log).
- Speed first: reading only, sources compared by grep; no run, no rebuild; `kb.py check` 8 s.

## 1. `life-flight.md`: the eight texts of the RETURN @ 59ee57cb2
All eight are in: headline, the lead by flight, the lots, the choice, the -32.2 $ lot, the bands of place, the clock of the life, the lost lots. The rest of the page does not contradict them. Two small things:
- «At live's drawdown 230 / 217 / 81 / 157: The -32.2 $ lot is …» lost its joint: the 81 is that lot.
- Tip B of the 1 s life at 4 ms is **67** on the page (`place.tsv` 67.36, live 63.20), 68 in the verifier's own reader (416 lots, not 411). The card and the new-days page quote 68, the latter with `life-flight.md` as its source (text 4).

## 2. The card's key-task line and В-376

| told | source | |
|---|---|---|
| 65 / 72 / 77 of 100 | `mark-in-live/results.md` 64.9 / 71.5 / 77.2 | right |
| last third + 281 R, **the other 95 lots - 91 R** | the same and `mark-open-lot-result.md`: + 281.1, rest **92.75 lots**, - 91.3 | **93, not 95**; 95 lots are the set before the deposit, - 84 R (`burst-order-draft.md`) |
| 110 of 406 stopped within 1 s, - 91 % (В-376) | `still-flying.md` 109.75, - 91.1 R | right; at H-571's prices - 102.1. Not the same lots as the - 91 R above |
| H-573 put away; H-574 87 against 76, 173 of 222 R, 6.7 against 10.5; 1 s 198 R at 6.3 | critic's record, § 1, § 2, Development | right |
| H-572: + 396 / - 849 $; a row known a second earlier loses too | L1; L-1156: L1 - 177 [- 402; + 45], L2 - 287 | right, L1's band holds zero |
| В-376: «loses twice what it saves» | 2.1 / 2.1 / 2.8 / 2.6 / 2.2 times; L-1156 «two to three times» | loose (text 7) |
| H-571: 888 / 954, 34 / 52, five sixths, 24 of 77 against 21, off the fine step, own tape | L-1157, results; lead 414 $, without the evening 67 $ | right |
| **В-376: «takes out good and bad alike»** | L-1157, results: kept + 0.60 R, taken out + 0.12 R, + 0.49 [+ 0.16; + 0.84]; without the evening + 0.41 [+ 0.07; + 0.83] | **wrong on the fine step** |
| 1 s: 178 at 8.2 against 191 at 10.5; 941 against 994 | `life-flight.md` | right; the second pair is grid 0 alone, the first four grids |
| + 0.13 against + 0.64 «at 4, 5, 6 and 8 ms» | page, verifier § 3 | the numbers are 4 ms; at 5 / 6 / 8 ms + 0.39 / + 0.40 / + 0.39, all above zero |
| H-539: + 226 % at 8.7, not told from live, + 38 % at 8 ms | `quick-small.md` | right; not said: live has 115 % there, H-539 is behind by 382 $, better in 0.01 of the draws |

Items 51 and 52 agree with L-1150, L-1151 and their pages.
В-376's place row «87 of 100 against 76» is tip A; by tip B + 8 [+ 3; + 13].

## 3. `new-days-freeze.md`
- The two additions change no rule, no bar, no day. They are the texts of the two reviewers and stand before any new day is opened.
- The order's life: its cell has no fill later than 1 s, so «the later ones» can only be fills of the live cell. The row does not say it, nor that the seen numbers are of lots before the deposit (290 and 126). «Read once, as written» needs both (text 5).
- **A third row is new on this branch, not named in the brief: «The fast stick that still stands» (H-568).** Its numbers agree with L-1151. It says «Yes = 10 points and more under 0 with the band under 0: the page's bar, not moved». The page's bar has a third condition, «and fewer in each month» (`fast-stick-draft.md`, last section). Dropped, the bar is a softer one (text 3).

## 4. TK-1127
- H-567, H-569, H-570 agree with L-1153, L-1154, L-1155 and the pages (9 up and 6 down of 16; 15 of 73, - 2.30 %; 12 of 39, - 0.35 %; - 1.75 % a pair, 19 pairs, 10 posts; 93 / 198 / 23). H-567's line lacks its L-1153.
- **H-575 «Not run yet» was true when written:** the line is of 14:29:29, the registration PS-1572 of 14:28, the reader's first commit of 14:35, the result of 14:43. It is false now, and its page `futures-delist-draft.md` lies on the run's branch only. Text 8.
- «One request in 12 s passes, faster is refused» has no file behind it in the repository; the pages hold the interval, not the refusal.

## 5. Checks
- `kb.py check` on the head: 0 errors, 5 warnings, all of `PLAN.md`'s age.
- Merges clean with origin/master 961d430d9, with 138de37c4 and with the run's 6664f7153.
- GC and Quality: success on ca78db3228f0d476d7b56e0fbc4c031dcfa330ff.

## Texts
**Needed:**
1. В-376, for «an entry held back after a mark row takes out good and bad alike, its smaller drawdown is one evening (H-571, L-1157)»: «an entry held back after a mark row takes out the poorer lots on the fine step (+ 0.12 R a lot against + 0.60 kept) and the better ones off it, earns less than live (888 $ against 954) and does not know a flying stick (24 of 77 against 21 by chance); five sixths of its lead at an equal drawdown is one evening (H-571, L-1157)».
2. Card, for «the other 95 lots - 91 R»: «the other 93 lots - 91 R».
3. New-days page, fast stick, for «Yes = 10 points and more under 0 with the band under 0»: «Yes = 10 points and more under 0, the band under 0, and under 0 in each month».

**Better:**
4. Card and new-days page, tip B: «67 against 63» (the page's), or «68 against 63 (the verifier's reader)».
5. New-days page, the order's life, after «less that of the later ones»: «, both of the live cell on one clock (3404), before the deposit».
6. Card, after «941 $ against 994 at an equal one»: «(grid 0)»; after «+ 38 % left at 8 ms of flight»: «, live 115 there»; before «+ 0.13 R against + 0.64»: «at 4 ms».
7. В-376: «an exit by the mark loses two to three times what it saves».
8. TK-1127, H-575, for «Not run yet.» until its own LAND: «Opened once on 25.12, in repair on `t3/tk1127-futures-delist-run`; the result follows its LAND.» H-567: add «L-1153».

## Not checked
The look at Alpha's live prices in `chain-pools.md` (13 rows; its files are on srv) and row 21 of `mark-study.md` beyond its page and the bank; the coordinator's own table in `burst-order-draft.md` beyond the critic's gate (ten rows the same to a point); the critics' codes were not rerun.

Development: what stands of the day is the late fill, + 0.13 R a lot against + 0.64, a difference of + 0.51 and + 0.49 without the evening; the new-days row now asks it first.

## Re-check @ 83efc90ffdcb92ed523887a54e8c153352fc72e0: LAND
- **Texts:** all eight are in. 1, 2, 3, 5, 6, 7 as written, tip B as the page's 67 in both places (text 4), L-1153 on H-567's line. Nothing else in the card, В-376 or the new-days page was touched (word diff ca78db322 .. head).
- **H-575 line** agrees with `futures-delist.md` and L-1159: no word, 8 posts with a trade of 15 asked, - 1.01 % a post, 3 of 8 above zero, 12 of 21 up. Its page is on the branch now.
- **Rust:** `looks/src/notices/` is tree 12e4e894 in the head, in 6664f7153 and in 616501388. Merged into master 5ccea63d1, the head and 6664f7153 give the same `looks`, `src` and `tools/p42/tk1127` trees: outside docs and cards this branch adds only the four `life-flight` scripts. 616501388 is 6664f7153 plus eleven lines of the colleague's record.
- **Checks:** `kb.py check` 0 errors; merges clean with master 5ccea63d1 and with 6664f7153; GC and Quality success on the head.
- Not checked again: the numbers behind H-575 (the colleague's LAND), the rows that did not change.

Scope vs owner words: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались» - the records now say in every place what was tried, what is not reached and what stands.
Speed first: word diff and tree hashes, no run.
