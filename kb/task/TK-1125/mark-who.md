# TK-1125 / H-550: who is thrown out by the mark (result)

Page: `mark-who-draft.md` (= PS-1568). Critic of the page: `docs/research/reviews/tk1125-critic-2026-12-25-mark-who.md`. 1 October - 18 December 2026 (question 1: to 10 December 20:00 UTC, the end of the vendor's list). Money: none. No price after a stamp, no lot: $ of prints only. No critic of this result yet.

## Result first
- **Question 2.** When a row of the mark crosses a round price, the flow of its first 300 ms is 3 % larger (+ 0.032 [+ 0.024; + 0.040], all 1 000 deals under), on both sides (the other + 0.019) and only in the wave's window. By the letter of the page the word is «stops by the mark stand at round prices»; what is shown is «orders called by the row stand there, on both sides». With no liquidation the one-sided part is not seen (+ 0.005 [- 0.005; + 0.015]). **Not of use for the size** (the line is 0.22).
- **Where the level is untouched (the mark at its hour's new extreme) it is + 0.153 [+ 0.119; + 0.187], where the mark was there within the hour + 0.017 (verifier, seen days, a lead without a word).** His cut: the mark stands at its own hour's new extreme, so the round price was not reached within that hour; one of about 35 cuts he printed.
- **Question 1.** By the letter «others act with the wave». True where a liquidation stands: the rest without the known order + 0.53 [+ 0.47; + 0.60] over the window half a second later. Where none stands the rows do not rise (+ 0.02), the twins fall (- 0.18); the wave's own part is + 0.08 [+ 0.05; + 0.11], and none where the futures went under 0.3 % (- 0.00 [- 0.03; + 0.03]) (verifier). Where exactly one liquidation order is known, it is 13 % of the forced side's mean $ in the first 300 ms (2 761 of 21 469 $). A row's share: median 16 %, half and more in 16 of 100 rows (verifier). Rows with a liquidation hold 87 % of the forced side's $.
- **Beside, without a word:** the mark crossing the last hour's / the day's high or low looks large (+ 0.24 / + 0.23), and it is **not the crossing**: among rows whose last price already stands beyond that level it is + 0.04 [- 0.00; + 0.08] / + 0.01 [- 0.04; + 0.06].

y = log of ($ of the forced side in [0; + 300) ms of the stamp + u) over (the same in [- 400; - 100) + u), u = 0.2 % of the $ of the last minute + 10 $.

## Question 2: round prices (`mark-who/q2.tsv`, `q2-attack.tsv`)
741 337 rows of 0.3 % and more with a way, 114 735 crossed on 5 272 coin-days, 522 coins. Size = the statistic less the mean of the wider zero; band from its deals.

| rows | crossed | size [band] | deals under | later window |
|---|---|---|---|---|
| **all (the word)** | 114 735 | **+ 0.032 [+ 0.024; + 0.040]** | 1 000 | + 0.002 |
| kind «none» alone, to 10 Dec | 65 289 | + 0.010 [+ 0.002; + 0.018] | 993 | + 0.004 |
| 1 % and more | 15 236 | + 0.055 [+ 0.030; + 0.081] | 1 000 | + 0.010 |
| up / down | 52 244 / 62 491 | + 0.029 / + 0.035 | 1 000 / 1 000 | + 0.003 / + 0.002 |
| October / November / December | 38 790 / 33 485 / 42 460 | + 0.036 / + 0.040 / + 0.023 | 1 000 each | - 0.002 / + 0.010 / + 0.001 |
| half the step | 191 125 | + 0.020 [+ 0.013; + 0.026] | 1 000 | - 0.001 |
| level: last hour's high / low | 17 478 | + 0.236 [+ 0.205; + 0.266] | 1 000 | - 0.007 |
| level: UTC day's high / low | 10 572 | + 0.232 [+ 0.197; + 0.268] | 1 000 | - 0.004 |

$ beside y, mean: crossed 6 852 in the window against 3 487 before, not crossed 5 314 against 3 323 (means are not binned; the word is y).

Rows out (`q2-outs.tsv`): 918 817 rows of 0.3 % and more; the half hour before a delisting 323, no print before 2, no way 171 842, step finer than the way 5 313; used 741 337. Not among them: after a silence of the mark 9 770, the mark 15 % off the index 21 149.

## Question 1: who trades with the wave (`q1.tsv`)
Rows of 1 % and more; excess = y less the mean y of five nearest quiet seconds with no order; each bin of the row's size weighted by its rows of the kind «one»; band = the wider of 3-day blocks and coin-days.

| kind | rows / coin-days | excess [band] | less the other side's | futures under 0.3 % in 10 s | $ in the window / before / twins |
|---|---|---|---|---|---|
| none | 20 958 / 2 471 | + 0.214 [+ 0.170; + 0.271] | + 0.108 [+ 0.081; + 0.143] | + 0.154 [+ 0.121; + 0.211] | 4 166 / 4 373 / 3 367 |
| one | 13 432 / 2 151 | + 0.924 [+ 0.872; + 0.972] | + 0.584 [+ 0.540; + 0.631] | + 0.861 [+ 0.717; + 0.968] | 21 469 / 9 337 / 5 755 |
| one, the rest | the same | + 0.690 [+ 0.642; + 0.751] | | + 0.554 [+ 0.492; + 0.715] | |
| more | 6 630 / 1 302 | + 1.248 [+ 1.155; + 1.329] | + 0.766 [+ 0.676; + 0.870] | + 1.222 [+ 0.965; + 1.413] | 47 671 / 14 902 / 7 797 |

- The band of «none» sees 0.072 in y (the page's guess 0.034).
- **«none» is weak evidence:** its $ in the window (4 166) are not above its own window before (4 373). The excess says the flow does not die as it does in matched quiet seconds (mean log before 7.63 against 7.64, in the window 7.65 against 7.45, `q1-balance.tsv`).
- **With no run before, both sides alike:** «none», futures under 0.3 %, less the other side - 0.028 [- 0.055; + 0.023].
- By month the excess in «none» is + 0.24 / + 0.29 / + 0.12; without the coin with most rows (BULLAUSDT) + 0.22, without 4 December + 0.24.
- The known order against the rest (`q1-known.tsv`), mean $, median in brackets:

| row | rows | known order | the rest |
|---|---|---|---|
| 1 - 1.5 % | 8 064 | 2 340 (973) | 15 109 (4 707) |
| 1.5 - 2 % | 2 641 | 2 884 (1 389) | 20 460 (6 046) |
| 2 - 2.9 % | 1 660 | 3 636 (2 079) | 28 104 (8 962) |
| cap | 1 067 | 4 277 (2 849) | 28 255 (9 527) |

- By 10 ms (`q1-ms.tsv`), $ of the rows per 10 ms: «one» goes from about 270 to 900 - 970 at + 50 ... + 150 ms, «more» from about 450 to 1 700 - 1 900, «none» from about 125 to 160 - 175.

## What it changes
- The size of the row foretells the push, the round price adds 3 %. H-550 rests, but for one place with its own reason: a round price the mark has not touched for an hour, on new days.
- A lead, not a finding: rows whose last price stands beyond the hour's extreme carry large $ whether the mark crosses it or not (mean 15 450 $ in the window where it does not, 5 393 $ in all rows not crossed). The state is known before the row. It needs its own page and new days. The state is where liquidations are: 51 of 100 rows against 17; with size, $ and the 10 s move held 1.8 times the $; with no liquidation it adds nothing (verifier).

## What it cannot say
- Whether anyone is called by the mark or reads it: a stamp of our tape is early by up to 100 ms, and the row can be counted from the spot before its stamp.
- Stops or new entries: both buy when the price rises.
- Whether liquidations the vendor lost or the insurance fund's orders stand in «none».
- Anything about money.

## Attack on the word
- Without the coin with most crossed rows (EVAAUSDT) + 0.032; without 4 December + 0.034; same size in the same coin-day + 0.028 [+ 0.021; + 0.035].
- A round price exactly at the end of the way not counted: + 0.034 [+ 0.027; + 0.042].
- The other side's $: + 0.019 [+ 0.012; + 0.025]; rows of 1 % and more + 0.022 [- 0.000; + 0.042]; «none» alone + 0.005 [- 0.002; + 0.012].
- The forced side less the other: all + 0.014 [+ 0.006; + 0.021], 1 % and more + 0.034 [+ 0.008; + 0.059], «none» alone + 0.005 [- 0.005; + 0.015].
- The same for the hour level: + 0.146 [+ 0.120; + 0.169], but among rows already beyond the level + 0.006 [- 0.031; + 0.041].
- False «yes» on a false grid dealt 200 times (`q2-false.tsv`; right is 0.025): dealt a coin-day 0.020 / 0.015 the other way, a coin 0.025 / 0.030, **one shift for all 0.190 / 0.270**. The first two are right by construction (the same deals).

## The gate: counts beside the critic's (`gate.tsv`)
| count | here, his coins | critic | cause of the difference |
|---|---|---|---|
| rows of 1 % and more to 10 Dec | 46 945 | 46 819 | 126 rows that moved exactly 1.000 % by the integers: his float division reads them under 1 |
| of them «none» / «one» / «more» | 21 007 / 13 434 / 6 633 | 20 891 / 13 430 / 6 633 | the same 126 (116 + 4 + 0; 5 without a file, 1 silent) |
| all coins of both mark stores | 47 015 | - | 18 coins stand only in the second store: 70 rows |
| 0.3 % rows on his days, his kinds | 694 672 | 694 679 | the window from the stamp (0 - 19 ms after the second), his from the second |
| crossed | 90 049 | 88 683 | exact integers: a level exactly at the end counts; by his floating arithmetic here 88 722 (+ 39 = the window) |
| shown orders with a print in [T - 100; T + 5] | 21 966 of 22 130 (99.3 %) | 99 of 100 | - |

The page's cut (the half hour before a delisting) takes 156 rows of 1 % and more; the critic did not make it.

## Choices made here (not fixed by the page)
1. Windows are counted from the stamp; the vendor's «second» is the whole second of the stamp.
2. Crossed in exact integers: the row before is not in the way, its far end is.
3. The level = high / low of the 60 whole minutes (of the UTC day) ending at least 60 s before the stamp; its zero moves it by a dealt part, - 1/2 ... + 1/2, of the hour's range.
4. Twins: not every quiet second. Every other coin-day by a hash and one in eight of its quiet seconds (no order, a print in the second before): 2 406 017. The first walk took 1/64 of 1/8 (72 011); widened on that count, before any table was read.
5. Rows added after the first tables were seen, as attacks, no word: the other side, forced less other, the end not counted, «last price beyond the level», «none» alone for the levels, the twins' balance. The page's words and lines were not moved.

## Not checked
- A critic of this result. Verifier: `docs/research/reviews/tk1125-verifier-2026-12-25-mark-who.md` (every number reproduced; the words above are his).
- Twins from all quiet seconds; twins of the same coin.
- Days after 18 December (question 2) or after 10 December (question 1).
- Levels with other windows (only the two named).

## Reproduce
On srv: `BIN_NAME=alpha-look bash tools/p42/build-srv.sh /data/tk1125/mark-who/alpha-look build`; then `alpha-look mark-who --mode walk --dump /dev/shm/tk1125-mw --out /data/tk1125/mark-who --threads 4` and the same with `--mode read`. Code `looks/src/markwho/`. Walk about 4.4 min of CPU (about 70 s on 4 threads), read about 6 min.

Hand check, 3 rows a question from raw prints, a script that shares no code with the reader: `mark-who/hand.py` (`hand.txt` beside it).

## Tries
Two words. Beside them without a word: question 2 - 13 lines of `q2.tsv`, 22 of `q2-attack.tsv`, 3 zeros of false grids; question 1 - 4 tables, 5 cuts.
