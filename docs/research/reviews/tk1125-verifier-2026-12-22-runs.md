# TK-1125 verifier: `t3/tk1125-runs` (22.12.2026)

Head `a3ba7cfab239ba39d19e6abcc281359d242e17d8`, 50 files, +3 931 -23. **Verdict: RETURN, two items of one line each, both in documents. The numbers of the five readings stand: more than 20 on each page compared with their tables, one is off (a remark).**

## To fix
1. **`blow-elsewhere-prereg.md` does not say that it is not registered.** It is headed «protocol», «Written 22.12.2026 before any money of these trades was read». The only hint is a half sentence in § 4 («is written here before the registration»). The registered protocols beside it (`blow-map-prereg.md`, `touch-prereg.md`, `blow-follow-prereg.md`) carry no PS number in their heads either, so a reader cannot tell this one from them, and the card calls it «Running». One line under the title is enough: a draft, not registered, no PS number, the count of N is missing.
2. **`spec-v6-reading.md` line 34 has two Russian sentences of our own, outside quotes** («со стопом 1 % от средней лестница даёт …», «Ни один вариант лестницы не проходит планку 1 к 1 в деньгах»). Repository documents are English (В-248). Their numbers are right. It is the only such place in the added lines of the branch.

## 1. The numbers against the tables

| page | table on srv | compared | off |
|---|---|---|---|
| `blow-map-reading.md` | `map-read/out/` own, slow, five, rings | both mains, the centre, the mean of the eight, all 24 ring figures, five rings of time, «5 % and more» with its sides | 0 |
| `touch-reading.md` | `touch/read/` d, rule | F5, F14, F7, the second look, the ways to -3 %, § 3 at both stops | 0 |
| `blow-follow-reading.md` | `follow-read/step1/` cells, delay, pair | the six main rows whole, 0 of 444, 18 bands, the one end above +0.2 R, 40 % wins, the delays, `r12` against `e12` | 1 |
| `pause-reading.md` | `pause/read/levels.tsv`, `pause/split.txt`, `walk.tsv` | both mains, the nine rows of § 3, the four shares of § 4, the 1.5 % rows, the loss at the stop, the untouched trades | 0 |
| `spec-v6-reading.md` | `spec6/read/levels.tsv` | both mains, X5, X7, X9, X11, X14 - X13, the six rows of the stops, the ladder and `1×500` with 1 % and 3 % | 0 |

- The one off: «The loss is 0.13 - 1.40 % of the planned lot a trade». The table gives 0.12 - 1.35 % of the planned lot, 0.13 - 1.36 % at a fixed 500 $. The medians (0.32 - 0.44 %) are right.
- Figures the pages credit to the critic (sales at 0.25 - 1 s, middle to middle, the 336 $ of the 5 s window) stand in the critic's records, not in a table: not counted again here.

## 2. The scripts
All six compile, no key, no path of a secret, no tape or tick store read.
- `bare_cells.py`, `blowmap_cells.py`, `pause_cells.py` write cell files. `pause_gates.py` and `rr_gate_c.py` compare stored lists and print counts, no dollar.
- **`pause_split.py` is not «glue nothing rests on»:** § 3 of the pause page takes from its `split.txt` the mean / 95 % / worst loss at the stop, the column «at 5 $ a mean stop» and the money of the untouched trades. It is a table of a stored walk, which В-339 leaves to Python, so it is no finding. I counted the loss at the stop (eight rows, shorts) and the untouched trades (four rows, both sides) again from `walk.tsv` with my own lines: equal.

## 3. The rest
- `blow-elsewhere-prereg.md` claims no result: its figures are those of the listed coins and the critic's estimate of the power; the three answers are open.
- `python tools/kb.py check` on the merge with master: 0 errors, 5 warnings.
- CI on exactly this head: GC success, Quality success. The Rust of the head equals master with map-read (30030b4c4) in it: 0 lines of difference.
- Merge without a conflict: on origin/master 56a2bf9d0, on a local landing of map-read, and after touch b88d16190 as well.

Remarks, none is a condition:
- `touch-reading.md`: «win / loss 0.75 on A» of the -3 % stop is the shorts' figure; the longs' is 0.77.
- `pause-reading.md`: the 95 % loss of `a1-p3` (8.5) is a nearest rank on 355 stops; interpolated it is 6.5. The other rows do not depend on the way.

Not checked: the critic's own counts; `risk-reward-reading.md` (outside the five); the protocols beyond their status lines.

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» - the readings answer the forms with a stop and leave the other place to a protocol; no strategy is claimed
Speed first: seconds from stored tables; no engine run, no lock, nothing built or downloaded

RETURN t3/tk1125-runs a3ba7cfab239ba39d19e6abcc281359d242e17d8

# Re-check: `49434928e` (22.12.2026)

Head `49434928ed1c277e31d3bc8fdfc8a7bc33e78e74`, only the difference from `a3ba7cfab` read (7 files, documents). **Verdict: RETURN, two items in `blow-elsewhere-prereg.md`: the power line counts 754 trades of 5 % and more, its own gate file 623; and «Gate, passed» names the price step of a day, the passed gate had the step of a block.**

Done: the DRAFT line under the title; the ladder paragraph of `spec-v6-reading.md` in English, its numbers unchanged; 0.12 - 1.35 %; 0.77 (long) and 0.75 (short); the card says «Draft, before the critic». No Russian sentence outside quotes in the added lines. `kb.py check` on the merge with master 6ad665f7c: 0 errors; the merge is clean.

## To fix 1: § 4 «Power»
Source: `/data/tk1125/blow-elsewhere/gate2/gate-counts.txt`, and my own join of every fill of `C-p0/fills.tsv` with its order in `C-p0/blow-orders.tsv` (1 475 of 1 475 at the order's price).

| grid 0, outside | page | gate file | my count |
|---|---|---|---|
| fills; N on coins; H on coins | 1 078; 371 on 134; 707 on 115 | the same | 1 078 |
| one deposit, any size | 823 | - | 823 |
| **5 % and more when the order stands** | **754** | **623 (219 + 404)** | **623** (`max1s_pct`) |
| the same on one deposit | 620 | - | 512 |
| inside, the same mark | 316 of 397 | - | 229 of 397 |
| months of the 5 % trades on one deposit | 36 / 29 / 35 % | - | 33 / 27 / 40 % |

- 754 and 316 come out of no column I tried (the whole move: 688 and 260). `max1s_pct` is the mark behind the known 226 trades: 229 on this grid, 226 as the mean of four. It already ends when the order stands; by the critic of the map the step back to the bounce print costs 3 of 226 trades. So the factor 0.71 has no ground, and about **510** trades are to be expected, not 440.
- The conclusion moves a little to the better: with 8.8 $ of spread 2.8 SE is about 1.1 $ instead of 1.2, the inside effect is seen in about 98 %, half of it in about 54 %. The figure for N alone («about 150 trades») hangs on the same factor: N has 219 fills of 5 % and more before the deposit.
- Either these counts, or the column and the command that give 754.

## To fix 2: § 2 «Gate, passed»
The page says «One price step a coin and day (first tried a block)» and gives the counts of a passed gate. Those counts (gate file of 11:33 UTC, binary 1d33ee1e of 11:24) were made with **one step a coin and block**, as `run-gate3.sh` says; the step of a day came with f4741e4a3 (binary 483af678). At 11:46 UTC the list and `gate2/ctx-old-step/` were being written again with the new binary, so the gate of the day step was still running. «397 of 397», 353 of 1 588, +19 $ and every count of § 4 have to come from that second run, or the page says that they belong to the step of a block. My counts above were read before the rewriting, from the same files as the page's.

Remarks, none is a condition:
- «One event»: 253 fills are the whole 4 December; 22:46 - 23:10 has 233. One deposit takes 52 of the event and 72 of the day (page: 50).
- `../blow-elsewhere.md`, named three times as the source of the counts, is on no pushed branch yet (master, `t3/tk1125-blow-elsewhere`, `t3/tk1125-elsewhere-read`): it has to land with or before the registration.

Equal to `gate2/diffs.txt` (step of a block): 353 of 1 588 lots, +74.31 $ on four grids = +19 $.

Not checked: «92 s»; the number of N on one deposit; CI of this head was still running when the item was found.

Scope vs owner words: «нет тут надо конкретно разобраться как убрать лавины» - only the changed lines were judged; the draft claims no result
Speed first: seconds from stored files; no engine run, no lock, nothing built or downloaded

RETURN t3/tk1125-runs 49434928ed1c277e31d3bc8fdfc8a7bc33e78e74

# Re-check: `4fd460185` (22.12.2026)

Head `4fd4601853f1655af8b0a5ed87909fd5e4cb8da9`, only the difference from `49434928e` read. **Verdict: RETURN, one item of one sentence: the decision card В-370 states a rule the owner did not say.**

## To fix
**`kb/decision/В-370.md`, Summary, second sentence: «Only what shows a direction there goes to the whole range.»** His words are «только если пробуешь не упарывайся жестко. сначала мвп собирай на неделю или 2 или 3 или месяц. не на год и не на 2 месяца»: first a small version, on a short stretch. That a version without a direction goes no further is the coordinator's addition. By `kb/README.md` the Summary is «what was decided», and consent he did not give is not written there; В-273 was corrected for the same thing. It also contradicts the draft beside it, where «не видно на 18 днях» leaves a month more open, and В-282 (no result closes). Drop the sentence or mark it as the coordinator's reading. In the first sentence «A new approach» is wider than «если пробуешь», which was said about the event-driven ones: «such an approach».

## What holds
- **His words:** all three quotes stand in his own messages of 22.12, letter for letter (looked up in the thread).
- **My two items are in.** Counted again on the present gate files (gate counts of 11:50 GMT, step of a day): 1 078 outside, 397 of 397 inside, 5 % and more 623 (219 / 404), 512 by the first fill, 476 lots by the first order (page: about 480), months 33 / 27 / 40 %, sides 260 / 252, 233 of 253 on 4 December.
- 247 of 1 588 lots and +38.61 $ on four grids = +10 $: as `gate2/diffs.txt` says.
- **The critic's ten edits:** all in the text; one with a hole, remark 1.
- `run-elsewhere.sh`: a start script, equal to the file on srv; it stops when a cell has no `topn=25` or a grid has not 6 cells. Its head says «start only after the registration».
- `event-bars-prereg.md`: says it is a draft and not registered, claims no result. 34 rows = 2 entries x 17 clocks, 31 rows of map, 6 blocks, 108 trades of X3: right. 18 days fit «на неделю или 2 или 3 или месяц».
- `touch-count.md` is the file of the touch branch. No code of its own: 0 lines against master c44345044.
- `kb.py check`: 0 errors, 5 warnings. No Russian sentence outside quotes. CI: GC and Quality success on this head. The merge is clean.

Remarks, none is a condition of the merge:
1. Before the registration: «where this is shown is named in `../blow-elsewhere.md`» (the critic's edit 2) points to a page that is on no pushed branch. The proof that the old windows can be known at their second has to be there.
2. `event-bars-prereg.md` § 4: «a time barrier is not wanted by the owner» without a source; name the card (В-192 is the nearest I found, another strategy).
3. В-370 does not link В-273, where he already asked for event-driven rules in place of fixed ones.

**After the check.** The gate files were written again at 12:19 GMT with the refined step: gate counts the same, but now **232 of 1 588 lots and -16.07 $ on four grids (about -4 $ a grid)** in place of 247 and +10 $; the page's numbers are those of `gate2/diffs-gcdday.txt`. The newer head `036dffb1b` replaces the sentence of В-370 by his own words and links В-273, and names a source for remark 2; its two new quotes are in his messages. Not judged: its CI was running, and its table by price step (+313 $ on 102 trades, +112 on 77, -13 on 52) names no file.

**Said openly:** for the row «about 550 stops a grid» I loaded the column `how` of the outside fills of grid 0 and counted the stops. The critic had kept that column closed. The number is not written here or in the report, so whoever registers has not seen it. No money of an outside trade was printed.

Not checked: «about 730 coin-hours, 18 GB», «up to 40» orders, 168 trades of 70 M$ and more by its own account (165 inside the common account), MAIN 2's +0.42 $: the critic's counts.

Scope vs owner words: «сначала мвп собирай на неделю или 2 или 3 или месяц. не на год и не на 2 месяца» - the draft asks for 18 days and 34 rows; the card adds one rule he did not give
Speed first: seconds from stored files; no engine run, no lock, nothing built or downloaded for this branch

RETURN t3/tk1125-runs 4fd4601853f1655af8b0a5ed87909fd5e4cb8da9

# Re-check: `036dffb1b` (22.12.2026)

Head `036dffb1bfb5e61f940e3addd7e3a56a48d54475`, only the difference from `4fd460185` (3 documents, +8 -7). **Verdict: LAND.**

- **My item is in.** The Summary of В-370 now says only what he said; В-273 is linked; the timer sentence of `event-bars-prereg.md` has its source («таймер мне совсем не нравится», his message of 21.12, 23:25 GMT).
- His words on the price step stand in his message of 22.12, letter for letter.
- **The table by price step, counted again** from the three files (X3, `max1s_pct` >= 5, real price, a grid; own join: 3 176 of 3 176 lots of cells 12 and 40 found their order, price equal):

| step / price | page | own, step file as it was (99 % of the prints) | own, step file of 12:33 GMT (80 %) |
|---|---|---|---|
| under 0.01 % | 102 trades, +313 [111..607], 59 % wins | 101, +308, 59 % | **92, +299 [104..598], 60 %** |
| 0.01 - 0.03 % | 77, +112 [-26..270] | 77.5, +107 | **86.5, +116 [-25..282]** |
| 0.03 % and more | 52, -13 | 51.5, -13 | 51.5, -13 [-80..53] |

  The page was right for the step file of its time; the file was replaced three minutes after the commit. Only 3 of 94 coin-days have another step now (AGTUSDT 29.10, BULLAUSDT 27.10 and 13.11). My own step from the tape by the 80 % rule: 94 of 94 coin-days equal to `days.tsv`. The rest, one trade and 5 $ between two bands, I did not find; no sign or label hangs on it. The band of under 0.03 %, the one the question for O reads: +415 $ [163..715] on 178.5 trades.
- POWER, IRYS and Q: 62 % of the trades of the finest band, as the page says («more than half»); 59 % of its money.
- `event-bars-prereg.md`: 112 of 112, 832 of 832, 36 of 112 cold, about 4 cold with 1 040 bars, 109 of 112 and 791 of 832 shared, 27 s: all as in the note of `t3/tk1125-event-bars`. The rest of the seed after 1 040 bars at 104: e^-20, right. Both drafts still say «not registered».
- CI: GC and Quality success on the head. Merge with master c44345044 clean. `kb.py check` on the merged tree: 0 errors, 5 warnings.

Remarks, none is a condition of the merge; all for the text before the registration:
1. **Put in the numbers of the final step file:** the table above, and § 2: 236 of 1 588 lots and -21.77 $ on four grids (about -5 $ a grid; `gate2/diffs.txt` of 12:39 GMT) in place of 247 and +10 $. Name the three files and the step rule beside the table; the page names none.
2. **His sentence is about paper against reality («на бумаге давать будут хорошо»); the cut prints the real price only.** Put the model's $ beside it. On the inside trades: +319 against +299, +131 against +116, -13 against -13. The coarse step does not pay on paper here either, so his fear is not seen inside the list; outside it is open.
3. The page has two sums for the same trades: +363 $ on 226 (one deposit, § 4) and +412 $ on 231 (this table, no deposit). Say which account each is.

Not checked: the clocks other than the dry run's; the 72 h limit of the history.

Scope vs owner words: «проверь еще с ебаным шагом цены монеты. туда в любом случае не получится ни заходить ни выходить хорошо, но на бумаге давать будут хорошо» - the cut is in with its entry numbers; the paper side is remark 2
Speed first: seconds from stored files, 47 s in four parts for the steps of 94 coin-days; no engine run, no lock, nothing built or downloaded

LAND t3/tk1125-runs 036dffb1bfb5e61f940e3addd7e3a56a48d54475
