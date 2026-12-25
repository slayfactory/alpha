# TK-1125 verifier: the exit by the colour against a clock (H-553), `t3/tk1125-exit-clock` @ 698fd4a02 - LAND

25.12.2026. Owner words: «таймер мне совсем не нравится» · «не забывай проверять себя в спеке на хуйню» · «поверхностные выводы ложно положителные ложноотрицательные не нужны».

Scope vs owner words: the clock stays a placebo in every text; nothing proposes a timer; the word is attacked both ways (is it luck, is it only the length of the hold).
Speed first: no engine run; my reader 59 s, the clocks dealt at the book's price 57 s, the head built in 59 s and its five rows priced in under 6 min beside it (his pass: 65 min).

**How.** A reader of my own (`/data/tk1125/vq-ck/main.rs`; outputs `out.txt`, `short.txt`, `bookm.txt`), no crate of the project: tick store, MACD, stop, clocks, and the exit swept level by level through the stored books (his price spreads a band's money evenly). Not a draw: all 1 652 lot rows (418 fills, 183 coin-days). Sums are $ of four grids / 4; bands are the wider of coin-days and 3-day blocks, 4 000 draws. My sums take every fine lot, his the 1 625 rows the 500 $ deposit takes, so mine are larger; both are marked.

**It reproduces.** Stops 749 of 749, colour exits 901 of 903 to the ms and the price. The two are one fill (CTUSDT, 1 October), whose tape begins 3.75 s before it: the averages are not warm, 3 $ at most.

## 1. The word
By the page's line it is right: + 85 [15; 162], and above more than 95 of 100 dealt clocks. My recount, live less the clock:

| clock | book, mine (1 633 rows) | tape, mine (1 652 rows) | his, book |
|---|---|---|---|
| 8 s | +110 [-2; 224] | +120 [24; 220] | +97 [-58; 230] |
| 10 s | **+106 [29; 189]** | +98 [26; 176] | +85 [15; 162] |
| 12 s | +32 [-77; 140] | +33 [-76; 143] | +41 [-87; 157] |
| 2/39/15 | +414 [215; 642] | +440 [216; 715] | +377 [200; 571] |

- **Every whole second from 1 to 30 was tried on the tape: live is above all thirty.** The nearest is 12 s (1 341 against 1 374). The band is above 0 for 1 - 6, 8 - 11 and 21 - 30 s, not for 7 and 12 - 20 s. So «one clock carries the word» is a little too hard on it; «beats the best clock» stays not shown.
- Too strong for the owner as a bare «цвет зарабатывает». The sentence I would give:

> «Выход по цвету даёт не только длину, но и момент: он лучше таймера в 10 с на 85 $ (950 против 865, от 15 до 162). Лучше ли он таймера в 12 с, не доказано: +41 $, от -87 до 157. Всё на уже виденных днях.»

## 2, 3. The dealt clocks: right word, too sure a count
- Dealt are the turn times of all lots, stopped ones too, as if there were no stop; the lot's own stop still acts. No lot gets its own future; the pool holds turns that a stopped lot never lived to see. With turns of colour exits only: the same (1 986 of 2 000).
- The shape of the times is held, their tie to the lot is what is tested.
- **Each grid is shuffled by itself, so one fill gets four different times and the noise averages out.** The live way has nearly one time in all four. Dealt once a fill, the spread is twice as wide:

| book price, 2 000 deals | mean | sd | live above | a plain 12 s clock above |
|---|---|---|---|---|
| each grid by itself (as his) | 871 | 28 | 2 000 | 2 000 |
| once a fill | 871 | 52 | **1 985** (99 of 100) | 1 922 |

- A plain 12 s clock, which knows nothing of the lot, also passes «200 of 200» (his 909 against the maximum 898). So that row alone does not show the tie.
- What shows it: live less the mean deal, paired by lot, **+126 [47; 212]** at the book, +124 [50; 201] on the tape. Both sides are ahead: long +51 [-3; 111], short +75 [9; 149].

## 4. 954, 948.87, 950.20
- 950.20 against 948.87: 18 rows with no book at the exit, their charge. For the word: these rows hold -0.8 $ of the live way and +1.5 $ of the 10 s clock (19 rows), 2 $ of 85, against the colour.
- 954 is another reader. My sweep is a third one: on the same rows it is under his by 3.8 $ (live), 5.0 (10 s), 5.2 (12 s), 3.4 (2/39/15). Readers part by 3 - 5 $ on every way alike, the difference moves by about 1 $. The word is not touched.

## 5. His 2/39/15
- 572.9970 $ again from the head; by my own MACD 1 483 of 1 652 exits equal cell 1714 to the ms. The other 169 are stops: the old map sent them without the 4 ms of news; the look rightly gives them the live stop.
- **It is a clock of 3 seconds:** its colour exits last 3.2 s at the middle (live 10.3), and it is worth what a plain clock of 1, 2 or 3 s is (tape 934 against 946, 956, 956).
- Against the 10 s clock, the band the note lacks: **-309 [-505; -128]** at the book.

## 6, 7. Head, code, form
- The head was built once (`alpha-look` 7f694b2f): `turns.tsv` and `replay.tsv` equal byte for byte; 948.8675, 950.1954, 865.1358, 909.1476 and 572.9970 equal to the last digit. The lint fix and the merge changed nothing.
- The four committed tables equal srv's by md5. Page = PS-1560 with PS-1563, both registered before the read.
- GC and Quality: success on 698fd4a02. The merge with master 3807e3b51 is clean; 15 files, all of the topic. `kb.py check`: 0 errors.
- Ledger: H-553 is in the bank, «in work», no verdict; the entry is the coordinator's after the landing.
- No test covers the deal itself (`deal`) or the 2/39/15 way; my recount stands in for them. Not a reason to hold.

## Texts to change (none moves a number a decision rests on)
1. Note, «How it was made», dealt clock, add: `Each grid is dealt by itself, so one fill gets four times; dealt once a fill the live way is above 1 985 of 2 000 (verifier).`
2. Note, «All of the colour's margin is on shorts.» → `All of the margin over the 10 s clock is on shorts; against the dealt times both sides are ahead (verifier: long +51 [-3; 111], short +75 [9; 149]).`
3. Note, «Attack», first point, add: `The 12 s clock is itself above all 200 deals, so that row alone does not show the tie; live less the mean deal does: +126 [47; 212] (verifier).`
4. Note, «His 2/39/15 less the 10 s clock is -292 $ (no band computed)» → `... -292 $ (verifier, all fine lots: -309 [-505; -128])`; drop «A band for 2/39/15 against the clock» from «Not checked».
5. Card, item 42, after «one clock carries the word»: `2/39/15 leaves after 3.2 s at the middle and is worth a plain clock of 1 - 3 s.`
6. Card, item 41, «The exit is in practice a clock of 10 s» → `The exit has the times of a 10 s clock, but its moment is tied to the lot (item 42).`

## Not checked
- The dealt clocks with the 500 $ deposit (mine take every fine lot). 2 273 of about 343 600 dealt moments had no stored book and took the tape less the lot's own gap.
- Thirty clocks are thirty tries on seen days: a map, not a choice.
- For the live spec: what the bot does when a coin's tape is shorter than the warm-up (one fill of 418 here).

LAND t3/tk1125-exit-clock 698fd4a02d6eb768d3a3e21d36dd325313d61506
