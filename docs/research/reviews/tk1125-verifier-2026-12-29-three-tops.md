# TK-1125 verifier: the validation runs of version 4 (`kb/task/TK-1125/neighbours.md`) - RETURN, text only

Branch `t3/tk1125-three-tops` @ 9c4dbb17b67046758dd1f18a52b4db6e790c7ccb. **Every row, month, gate and rule of the page stands. Two side figures are wrong (T1, T2) and one sentence is wider than its count (T3). No run and no code change is needed.** The brief lets a text repair pass without a RETURN only when no number is wrong; two are.

Scope vs owner words: the three items answer «пока собираешь параллельно спеку провалидируй» and «ну давай сдеаем задержку 3 мс, что в целом тоже более менее реально»; every row carries the fall and the risk-reward («меня интересует всегда просадка и риск ревард»). Nothing is chosen, nothing is added beyond the items.

Speed first: engine 7 197 s of 24 960 s, idle 71 % (recounted). The cause is named on the page but not sized. By `wall.tsv`: crossed-book passes 9 270 s (more than the engine), book warm 3 233, reads 2 592 (418 of them the October read made twice again after RAM stops), walks 2 051, news 162; some of it ran beside the engine. The lever left unused: 9101, 9115, 9135, 9181 and 9182 differ in the exit alone and made the same sends in all three passes (29 205 / 29 317 / 29 329), yet each was judged against the book, in passes of 4 880 s.

## What was checked

| # | check | result |
|---|---|---|
| 1 | rules before numbers | written in 16f65601b, 10:52 UTC; first engine lock in the logs 11:12 UTC. The diff to the head is one added block after the rules, no line removed. Item 1, item 3's gate and item 2's 15 % rule for all three levers are applied as written |
| 2 | tables | 24 tsv byte-equal to the reader's stored output; the 66 table rows of the page equal the tsv, laid out again by `table.sh` |
| 2 | own count from the stored lots (own deposit of 500 $, own brake, four grids / 4) | all 13 cells: fall, risk-reward, $, won, worst, trades equal in every row; one difference of 0.12 $ (stop 0.15, brake: my half lots scale the part filled at +2.5 % linearly) |
| 3 | delay | cells carry `bf` = `ml` = 2 and 3; an order not refused arrives exactly 2 / 3 ms after its send; the reader takes the stop's sales at f and 100 + 2f, the take from the fill + 2f; no version 4 lot lacks a later sale |
| 3 | crossed list | its own: 0 rows in common with the 4 ms list; its arrivals stand 1 - 3 ms before the 4 ms ones; every order with a refusal (84, 108, 68, 104) has a row in it. Third pass by the 10 % rule: February - July 10 of 86 yes, October 4 of 71 no |
| 3 | the charge pool | see below: under 4 $ |
| 4 | the base's 72 rows | shown, see below |
| 5 | flags | see below |
| 6 | CI | GC and Quality success on the head SHA |
| 7 | days | sends 2 February - 31 July and 1 October - 18 December 2026; no LYNUSDT |

**Item 1, wider than the page:** fills, orders, stop shares and walk rows of February are equal in *every* column, cells 7101 and 1504. Two reader rows differ, in the money alone (AZTECUSDT, no book, -2.31 / -3.76 $).

**What the charge choice is worth.** Lots charged without a book, a grid: 56 at 2 ms and 51 at 3 ms of February - July, 3.75 in October - December. The charge itself takes 150 | 137 | 16 | 16 $ without the brake. The pool of the delay's own cell in place of the 4 ms one moves the $ by +1.8 (2 ms) and +3.4 (3 ms) in February - July, -1.0 and +1.5 in October - December. The steps between delays are 313 - 695 $: the choice carries nothing. (First order: the charge on the whole lot.)

**Item 2's base.** Engine columns differ on 0 of 14 031 walk rows, book columns on 246 (35 coins); 72 version 4 lots differ in money. Both md5 of the page hold. My own run: the pass's lots of those 35 coins on a copy of the stored book store, 4 216 rows - 0 differ from the stored walk, while the pass's own walk differs on 246. The store is the cause. The stored AGTUSDT hour of 22 March holds two windows; the pass's store is deleted, so its one window is taken from the page.

**Flags.** `--no-crossing-ok` is not new: it is on master since a34268a60; the branch adds the printed name and the chain's use of it. Without it the writer stopped («1 of 13138 stopped lots have no crossing print», `tops.log`); items 1 and 3 ran without it. With it one lot passes, DENTUSDT 21 April, once a grid, in cell 7115 alone. **It is not a lot of version 4, so it is worth 0 $ in every row.** `--brake-cell` is optional and leaves the other modes as they were; a word without `:`, or a cell without lots, stops.

Not blocking, for a later change: `--brake-cell` does not check that the cell flies at the delay it is given. `4:7102` over the 2 ms directory would find its columns (the walk holds 4 and 108) and read on. The rows here are named «2 ms 7102» and «3 ms 7103», so it did not happen.

## Texts

**T1, wrong number** (item 1). 122 s is the resumed tail, news to read; the page's own last section gives February 550 s of engine.
- old: `- Wall 122 s for the whole chain. Not tested:`
- new: `- Wall 13 min, 11:12 - 11:25 UTC (engine passes 550 s, the three crossed lists 87 s, news to read 122 s). Not tested:`

**T2, wrong number** (item 2, stop 0.15). Version 4's lots give 384 / 283 / 212 $, the engine's 448 / 301 / 218; no plain set of lots gives 482 / 331 / 241.
- old: `(mean lot 482 / 331 / 241 $ at 0.15 / 0.25 / 0.35)`
- new: `(mean lot 384 / 283 / 212 $ at 0.15 / 0.25 / 0.35)`
- for the critic's part, not read here: per 1 000 $ traded, with the brake, the three make 9.9 / 11.1 / 11.6 $.

**T3, wider than its count** (item 3). True at 4 ms. At 2 and 3 ms the falls are other days and more coins: October - December with the brake, 18 - 21 October at 2 ms (largest coin 6.7 of 23.8 $) and 17 - 18 December at 3 ms (6.2 of 24.6 $); February - July at 3 ms is 7 July in one grid and 9 April, two coins, in another.
- old: `It is one coin's evening on each range (critic, 29.12), so it does not rank neighbours.`
- new: `At 4 ms it is one coin's evening on each range (critic, 29.12); at 2 and 3 ms it falls on other days and several coins. So it does not rank the delays.`

**T4, optional** (the DENTUSDT lot).
- old: `only its later-sale columns count from its exit.`
- new: `only its later-sale columns count from its exit. It is not a lot of version 4: no row holds it.`

**T5, optional** (the idle share).
- old: `The rest is the crossed-book passes, the walks, the reads, waits for RAM and restarts.`
- new: `The rest: crossed-book passes 9 270 s, book warm 3 233, reads 2 592, walks 2 051, news 162 (some beside the engine), waits for RAM and restarts.`

## Not checked

- The meaning of the 15 % rule and the stop's slope: the critic's.
- The engine was not run again; the reader's binary was not rebuilt (its rows are reproduced from its lots, the lots are its own).
- The sends still crossing after the last pass (8 in February - July, 4 in October, 6 in the tops) stay unrefused, as in the stored 4 ms run; their money is not counted.
- My falls by coin are of grids 0 and 250 only.

RETURN t3/tk1125-three-tops 9c4dbb17b67046758dd1f18a52b4db6e790c7ccb

# Second reading, @ e4b41fd5fc94ba9467e32e77882a91d89fb368c0 - LAND

Scope vs owner words: «провалидируй» and «надо доебаться» - the page now says what its own rule could not see. Speed first: n/a - a text diff; the recount read stored lots, under two minutes.

- **The diff:** six files, text only. The trees of `looks/`, `src/`, `tools/` and `.github/` and all 24 tsv are those of 9c4dbb17b. The rules written before the numbers are untouched.
- **The texts:** T1 - T5 are in as given. The critic's five for `neighbours.md`, the row of `spec-v10.md` and the line of the critic's own spec record are in as given, each in its place; both records are unchanged.
- **The card bullet** agrees with the page: 3 ms, 2 ms, +1.0 % and its interval, about 1 190 for 1 372 $.

Own count from the stored lots, own deposit and brake:

| figure on the page | mine |
|---|---|
| stop 0.15: size +1 759, exit -544, together -166 | +1 759 / -544 / -166, on 6 042 lots held under both |
| at the base's lot 5.8 / 2.40 / 3 965; base's exits at 0.15's lot 9.0 / 2.03 / 5 859 | 5.8 / 2.40 / 3 965; 9.0 / 2.03 / 5 859 |
| $ per 100 $ of lot 0.97 / 1.08 / 1.15; 38 % at the full 500 $ | 0.972 / 1.075 / 1.149; 37.6 % |
| six neighbours +1.0 % [-2.7 .. +5.2] | +1.0 % [-2.7 .. +5.0], blocks of 3 days, the brake not dealt again |
| half of the first-ms fills missed: 4 848 \| 1 479, 4 255 \| 1 263, 3 882 \| 1 046 | 4 841 \| 1 483, 4 275 \| 1 277, 3 921 \| 1 061: means of 12 draws, whose spread is 160 - 300 $ |
| first-ms share of the gain, 4 to 3 ms: 51 \| 45 % | 48 \| 46 % |
| the same, 3 to 2 ms: 58 \| 85 % | 58 \| 86 % |
| 300 ms: without TACUSDT of 7 - 12 July 5.7 against 5.2 | 5.7 against 5.2 |

The small differences are the draw and how a lot is matched between two roads (mine: coin, side, grid, send within 1 s). With every first-ms fill missed my $ equal the critic's in all six cells.

**Outside the branch:** the page gives H-638 the label «описательно», the Chronicle row has no verdict yet (read 29.12, 18:48 UTC). The critic's text for it is in section 6 of that record; it goes in before the merge.

Not checked: the critic's detector counts (at what top the 15 % rule fires), the redraws of the fall at 300 ms, and the 0.864 of October - December, which is read from version 1's stored cells.

LAND t3/tk1125-three-tops e4b41fd5fc94ba9467e32e77882a91d89fb368c0
