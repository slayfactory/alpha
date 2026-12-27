# TK-1125 H-619: the forward of the levers - chosen on October - December, read on February - July

Owner (an order): «ну кстати чтобы это не было подгоном признаков ты можешь подогнать на октябрь декабрь и форвард сделать на февраль июль. сравним данные». Older: «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

## Result so far: OLD POST-ONLY RULE (27.12; run stopped by order before the forward of the chosen set)

**What the set chosen on October - December makes on February - July: not computed.** The run was stopped by the coordinator's order (the server goes to the engine's validation; «нужна максимальная правдоподобность движка»). Every number below is on lots made under the old post-only rule, which is wrong (`bounce-grid.md` @ 66ade9ccc, «The quote at the arrival»): none of it is a result about live.

**The choice on October - December alone** (greedy, the score of the rule below; live 954):

| step | added | score on Oct - Dec | gain, 95 % by 3-day blocks |
|---|---|---|---|
| 1 | step before coarsening (Ke) | 1 360 | +406 [188; 656] |
| 2 | limit at the stop 0.25 % better, 100 ms | 1 879 | +519 [329; 757] |
| 3 | still 8 h under 10 % | 2 211 | +332 [99; 600] |
| 4 | short: the whole lot at 3 % | 2 548 | +337 [109; 576] |
| past the stop | long 1/3 at 2.5 %, then the size by the book | 2 582 | +7 [-65; 73], +27 [-41; 81] |

The mirror (chosen on February - July, not read on October - December): still 4 h under 15 %, near limit, long half way to the saw's edge, short 2/3 at 1 R; score 8 266 against live's 2 102.

**Each slot alone: its best variant on October - December, read on February - July.** Fall in % of the 500 $ deposit and risk / reward first; $ at one size as it is.

| slot: variant chosen on Oct - Dec | Feb - Jul: fall % / R:R / $ | Oct - Dec: fall % / R:R / $ | score on Feb - Jul (live 2 102) | gain a day kept | median variant's score | place on Feb - Jul |
|---|---|---|---|---|---|---|
| live | 13.6 / 1.57 / 2 102 | 10.5 / 1.53 / 954 | 2 102 | | | |
| near limit 0.05 % | 13.5 / 1.62 / 3 060 | 10.3 / 1.56 / 1 033 | 3 084 | 4.60 | 3 084 | 1 of 1 |
| still 4 h under 10 % | 15.0 / 1.56 / 3 370 | 10.7 / 1.57 / 1 242 | 3 079 | 1.60 | 2 749 | 3 of 20 |
| step before coarsening | 13.4 / 1.63 / 2 481 | 8.6 / 1.59 / 1 093 | 2 512 | 0.44 | 2 512 | 1 of 1 |
| long part 2.5 % 1/2 | 11.7 / 1.45 / 2 147 | 8.4 / 1.41 / 877 | 2 496 | 1.41 | 2 336 | 10 of 46 |
| short part 2 R all | 13.6 / 1.53 / 2 321 | 8.1 / 1.49 / 1 010 | 2 331 | 0.28 | 2 102 | 3 of 46 |
| size by the book | 14.5 / 1.60 / 1 973 | 10.0 / 1.61 / 994 | 1 846 | -1.28 | 1 846 | 1 of 1 |
| order life 1 s | 16.3 / 1.60 / 2 041 | 9.2 / 1.56 / 881 | 1 708 | -3.87 | 1 708 | 1 of 1 |
| resting stop, the next print | 23.3 / 1.54 / 2 308 | 9.5 / 1.49 / 1 084 | 1 627 | -0.85 | 2 185 | 10 of 11 |

The chosen path's own levers, each alone on February - July (fall % / R:R / $ / score): Ke 13.4 / 1.63 / 2 481 / 2 512; limit 0.25 % better 11.6 / 1.70 / 2 270 / 2 601; still 8 h under 10 % 14.6 / 1.59 / 3 150 / 2 946; short 3 % all 14.2 / 1.47 / 2 200 / 2 112. Each is above live's score alone; their sum in one deposit is not computed. All 127 variants: `forward-old-rule/variants.tsv`; the slots: `slots.tsv`; the paths: `path.tsv`.

**One caveat.** The lots are of the wrong post-only rule, so both the choice and the forward can change on the new lots.

**True forward against re-choice** (February - July opened 27.12 01:05 GMT+4, commit ee9c32d80; the date of a family is its page's first commit or its Chronicle entry).

| class | rule | written | Feb - Jul: fall % / R:R / $ (live 13.6 / 1.57 / 2 141) | Oct - Dec (live 10.5 / 1.53 / 954) |
|---|---|---|---|---|
| true forward | live (base) | frozen before | as live | as live |
| true forward | near limit 0.1 % short (PS-1515) | 23.12 | 14.4 / 1.60 / 3 024 | 10.6 / 1.53 / 1 013 |
| true forward | risk set (life 1 s, size, half at 2.5 %) | 26.12 22:36 | 10.6 / not computed / 2 012 | 5.0 / not computed / 905 |
| re-choice | near limit 0.05 % (the value) | 27.12 06:10 | above | above |
| re-choice | long on a still coin | 27.12 06:14 | above | above |
| re-choice | limit at the stop | 27.12 06:47 | above | above |
| re-choice | parts taken early; the saw's edge | 27.12 04:44; 06:37 | above | above |
| re-choice | step before coarsening | 27.12 05:23 | above | above |

The near limit 0.1 % and the risk set are stored numbers (`bounce-grid/fj2/rows.tsv`, `oct2/rows.tsv`; `assembly.md` row A0), old rule too.

**The assembly critic's sets (his numbers, not mine; `reviews/tk1125-critic-2026-12-27-assembly.md` § 6 @ 4b176f3ef; 2 496 sets, $ at live's fall by a straight line, old rule).** Picked on October - December, read on February - July: 6 374 (best there 7 807, median 4 548, live 2 102); the mirror 2 097 (best 3 059, median 1 594, live 954); A3 stands 17th and AM on A4 73rd on February - July.

**Not done** (the run stopped): the chosen sets on the other range against live, A3, AM on A4, S2 (months, long / short, SIRENUSDT, 8 ms, bands); the owner's smallest-fall row and its mirror; the rolling line. The reader's gate passed: A3, AM on A4, S2 equal `assembly.md` on both ranges. Variants not computed are listed in the rule; the largest stored one is a part at the histogram's zero (Z1+ 2/3, linear score 2 025 on Oct - Dec, not comparable with the re-dealt score).

## The same reading on new lots: one command

```
systemd-run --unit=tk1125-fwd --collect -p MemoryMax=24G bash all.sh <LOTS> <OUT> "<fj live: usd lots fall>" "<oct live: usd lots fall>"
```

- `all.sh` = `tools/p42/tk1125/forward/all.sh`. It walks the new lots with the extra stop times and runs `alpha-look assembly --forward`; no engine run.
- `LOTS`: the new assembly pass's work directory, `fj/` and `oct/`, each with `in/p<grid>/fills.tsv` (`assembly --gaps`), `sn/`, `store/` warmed at exits and sends; cells 3404, 3408, 7101, 7108 with the same ids. `OUT`: a new directory; tables in `OUT/out`.
- Build first (the binary on srv is older than the branch head): `BIN_NAME=alpha-look bash tools/p42/build-srv.sh /data/tk1125/forward/alpha-look build`, from this branch (about 20 min when the library recompiles, measured).
- Wall time, measured on the old lots, 3 threads: walk 31 min (604 + 1 260 s); each variant alone 22 min; the two paths 2 min. The smallest-fall search ran 20 min and had not finished; it, the set tables and the rolling line: not measured. It comes before `sets.tsv`, so cut or speed it first (each set clones its lots) if the tables are urgent.
- The page's gate (A3, AM, S2) is applied only when `--range`'s live equals the old rule's; on new lots it prints.

**Written before the first number on the repaired lots (28.12).** (1) Lots: `/tmp/tk1125-po/{fj,oct}/new4` (H-621, final crossed list), 4 ms only (the 8 ms lots are not made): every 8 ms line of the rule is not read. (2) A reader fault found before the run: the "stick's largest 1 s move" places were joined to their order by the send, the order file is keyed by the arrival, so **no lot had them** (old run's log: "without the stick's move 12445 of 12445") and those 24 variants equalled live in `forward-old-rule/`. Repaired (the arrival); the run stops if no lot joins. The variants are the rule's own, none is added. (3) "Version 4" (take a third) joins the named sets beside A3 (the same set taking half); the reader's gate asks A3, S2 (= version 3) and version 4 of `post-only/final/versions.tsv`. (4) The second rule's search is written last, into `calm.tsv`.

## Written before any number of this page (27.12)

**Thesis.** A lever that repairs a real leak is chosen again on October - December alone and still pays on February - July; one that fits noise is chosen and loses there.

**Seen before the rule** (from stored tables, said so): the still 4 h under 10 % is the best still row on October - December and gives 3 370 / 75 against live's 2 102 / 68; the near limit by plain income 0.15 % with bounce 1.6 gives 3 014 / 87; by the score no near limit; the risk set with the resting stop 2 059 / 91 against 2 141 / 68. The coordinator's quick look and mine; the choice below is made by code, not by hand.

**Ranges.** Fit F = 1 October - 18 December 2026; forward G = 1 February - 31 July 2026 (both seen). Closed days stay closed. The walk and books are the assembly's (`assembly.md`); lots of 1 February are out, as there.

**Score** (one for every family): $ of the set with every size times one factor at which its largest fall equals live's on the same days, in one 500 $ deposit a grid (at most 500 $ a lot), 4 ms, mean of the four grids.

**Choice.** Start from live. In each step every variant whose slot is still empty is added alone to the set; the one with the largest gain in the score on F is taken if the gain is above 0. Its 95 % band is by 3-day blocks of the daily $ difference of the two sized books on F (4 000 draws). The path **stops** at the first step whose best gain's lower edge is at or below 0; the path **without the stop** goes on until no variant gains, and is printed too. No February - July number is used in the choice.

**Slots and variants** (one variant a slot; a variant that is not computable is named below, not replaced silently):

| slot | variants |
|---|---|
| entry price | the limit 0.05 % short of the extreme in place of live's (bounce 2 %) |
| long on a still coin | 1 / 2 / 4 / 8 / 24 h x range under 5 / 10 / 15 / 20 % (20) |
| the stop's sale | limit at the stop price, waiting 20 / 100 / 500 ms then market; 100 ms with the price 0.25 / 0.5 / 1 % better or worse; the resting stop (the print of the crossing / the next one) |
| order life | filled within 1 s of the order (the risk set's L, read as a filter of the lots, as `assembly.md` does) |
| size | x min(1, $ in the book behind the extreme / border) (the risk set's S) |
| coin judged by its step | before the exchange coarsened it, known the evening before (Ke) |
| part taken early, long | a limit standing from the fill + 2 flights: 1.5 / 2 / 2.5 / 3 %, 1 / 1.5 / 2 / 3 R, the stick's largest 1 s move x 1 / 1/2 / 1/3, each for 1/3, 1/2, 2/3 or all of the lot, the rest keeps its stop; the saw's edge (all / half way, `ms-saw.md`, all lots) |
| part taken early, short | the same list for short lots |

**Added before any number (the reader being written).** As in `assembly.md`, the line's lots stay whole: the order life, the size by the book and the parts apply to the list's own lots only. The near limit, the stop's sale and Ke apply to both. The reader must first give A3, AM on A4 and S2 of `assembly.md` on both ranges (its gate).

**Added before its number (the owner: «меня интересует всегда просадка и риск ревард», «13% просадка мне не нравится»).** (1) Every table gives first the largest fall as % of the 500 $ deposit and risk / reward (the mean winning lot over the mean losing lot, $), then income; on both ranges. The score of the choice above stays. (2) **A second rule, one more row:** among all sets of up to three levers (one a slot), sizes as they are (no factor), whose income on F is not under live's on F, the one with the smallest largest fall on F (a tie: the larger income). The same rule on G is the mirror row. No forward number is used in the choice; the number of sets looked at is printed.

**Dropping conditions.** Drops: none new. The order life (L) removes lots (the risk set's own lever, H-601 / H-619 "ours"); the page prints how many with and without. The book size labels nothing and removes nothing but lots of size 0.

**Not computable from the stored lots** (their stored score on F is printed beside the path, linear rescale to live's fall): every near-limit / bounce cell but the 0.05 % one (the engine's lots of the other cells are deleted: the second limit 0.15 % short among them); the limit where the spread is wide; half of the stop on a jumping print; sizes by marks other than the book; parts whose rest goes to break-even or waits for the MACD histogram (Z1 / W / Z2), thirds plans, walked-book readings. A variant of that kind with a stored score above the step's best gain is named as "the next best taken".

**The forward.** The chosen set (the stop rule; and the path without it) on G against live and against the sets chosen by eye: A3, AM on A4, S2 (`assembly.md`): $, largest fall, $ at live's fall, won %, worst lot, months, long / short, SIRENUSDT, 8 ms, bands of the set less live by 3-day blocks and coins. Then the mirror: choose on G, read on F.

**How much is kept.** For the set and each slot alone (its best variant on F): (score(G) - live(G)) / days of G over (score(F) - live(F)) / days of F; beside it the median variant of the slot on G (does choosing beat a blind draw) and the place of the chosen variant on G among all the slot's variants.

**Rolling.** For each month from March to July, and October to December: choose by the same rule on all months read before it (October's choice: February - July; March's: February), trade that month; one line of $ and fall for the nine months against live.

**"Born when."** For each family the date and the days on which it was first read (git log, Chronicle); what was written from October - December only before February - July opened (26 - 27.12, В-382) is a true forward, what was born after is a re-choice.
