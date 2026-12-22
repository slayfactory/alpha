# TK-1125 critic: protocol «a ladder limit that keeps its distance» before its run — FIX, 8 items; the run is worth making

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/distance-prereg.md` at 00b2f8f48 (`dp` below), the cell files `/data/tk1125/keep-distance/cells-d-p*.tsv`, the key card `kb/task/TK-1125/keep-distance-keys.md` at da0d2a363 (`card`). Counts: small scripts over stored tables, srv `/data/tk1125/critic-dist/r2.py`, `r4.py`, `rr2.py`. Days 1 Oct – 18 Dec 2026, LYN out, all seen. **With the eight texts below in place it is a PASS; no second reading by me is needed.**

## 1. My twelve items of round 1: all twelve are in

| item | where | state |
|---|---|---|
| 1 – 9, 12 (the bank) | `hypothesis-bank.md:17`, `:339-376` at 00b2f8f48 | in; MPP / MPU and stops stand as a line, not as columns: fine |
| 10 (twins without a stop) | `mk.py`: 6100 – 6108, 6111, 6112 have neither `ihs` nor `sg`; 6109 / 6110 carry the 5 % stop | in, checked key by key |
| 11 (message peaks) | `msg-peaks.tsv`, moves and first placements counted | in; the strategy's own cancels are not counted, so a peak is a lower bound |
| the draft D0 – D13, gates, way back | `dp:14-23`, `dp:28-31`, `dp:40-45` | in; the way-back share stands without a label until he answers: right |

## 2. The three bars

| bar | arithmetic | derivation |
|---|---|---|
| +530 $ | right: lower edge of the 95 % band of the look's +775 | **wrong kind of bar.** The band is the noise of days; the engine runs the same days, so that noise is common to both. The engine could lose a third of the look and still be called «as the look» |
| +946 $ | right: lower edge of the bank's band of +1 828 | same fault, **and no longer blind**: the gate has printed D9 and D10 on both reading grids |
| +662 $ | right: 313 + 349 | **wrong, and the fault is mine** (round 1 gate table): the base +313 has free resting limits, D1 would carry the cost of the single limit. Like against like is D1 − D0, both with one limit |

**What the gate already shows about the control** (`gate.log`, engine, model price): D10 − D9 = +861 $ on grid 0, +967 $ on grid 500, mean **+914 against the scan's +891**. The 332 lots the scan could not see bring +280 $. So the largest open attack of round 1, the refused lots that return, is answered for the 5 % row: they do not eat the gain. Through the real book the scan has +1 835 $ on these two grids: about half of the ladder's gain is the entry, the other half is a smaller position walking the book. For one order the book adds nothing (model +726, real +746).

## 3. What else is wrong

- **Gate (b) has run and is under its bar on grid 500:** 95.8 %. Its rule contradicts itself: under 90 % «read on its own», from 90 to 97 % «a failed gate = no reading». 144 of the 168 missing lots stand on a rung spent by a lot that left through the 5 % stop; rows without a stop have no such lot.
- **The numbers are of four grids, the reading is of two.** Counted for grids 0 and 500 in item 3. The long side's difference is «not visible» in advance, and `dp:36` does not say it.
- **D1 cannot be sent as written.** Gate run, 5 % row: whole ladder 502 / 453 messages in 10 s, 1 374 in a minute; one limit a coin and side 279 / **304** against 300. D6 is the form with a chance to be sent, and `dp:38` gives it no label of its own.
- **D6 counted from the stored fills** (one order, no stop, real book, grids 0 and 500): level +891 [334..1 445]; **D6 − D0 +557 [362..750], 2.8 SE 276**; longs +140 [−33..304], 239; shorts +417 [299..544], 173. D6 − D1 = −189 [−336..−48]: it keeps three quarters of the effect, and «inside ±349 → carried beside D1» would have called that no difference. (Round 1 had 85 %, at an equal number of limits and with the 5 % stop.)
- **D6 beside D1 or in its place? First, with D1 kept as second.** The reason is the venue, not the money: D6 is the weaker of the two in the look. D1 stays a main question because the scan and the gate stand on it. The level is read on D6. Its messages are not measured yet, so item 7 makes «can be sent» depend on the print.
- **Risk and profit is known in advance** (one order, no stop, real book, four grids): mean win / mean loss D0 0.80, D1 **0.78** (long 0.82, short 0.76); wins 57 → 63 %. The rule buys more wins, not larger ones. It is not В-369's search either; it is an entry filter for the risk run. `dp:46` must say so before the run.

**Is the run worth making?** Yes, unlike the blow run: the lots priced again when there is no stop, the late level (D7) and the messages of D6 exist in no stored table, and it costs about 3 minutes.

## FIX list (exact text)

1. `dp:29` →
> (b) It ran before this protocol was closed (`keep-distance-keys.md`): D9 finds 97.4 % of the scan's lots; D10 96.8 % (grid 0 97.8 %, grid 500 95.8 %, under the bar of 97 %). 144 of the 168 lots D10 misses stand on a rung whose earlier lot left by the 5 % stop: the engine arms a rung again only after a take or a signal. Rows without a percent stop have no such lot. The bar is changed after its result was known, so it is tested where nobody has looked: **grids 250 and 750, rungs spent by the stop set apart (count and $ printed), ≥ 97 % of the scan's lots for D9 and for D10 each** (the same count on 0 and 500: 99.7 and 99.5 %).

2. `dp:32` →
> (a), (c) or (d) failed = no reading. (b) failed = the control D9 / D10 is not quoted and the cause is named first; D0 … D8 have no twin in the scan and are read under (a), (c), (d).

3. `dp:36-37` →
> - **MAIN 1, D6 − D0:** the form that has a chance to be sent (D1 is over the venue's limit, see Messages; the choice was made by the messages, in the look D6 is the weaker one). On grids 0 and 500: 2.8 SE = 276 $ (longs 239, shorts 173); the look has +557 [362..750] (longs +140 [−33..304], shorts +417 [299..544]). The long side's difference is «not visible» in advance.
> - **MAIN 2, D1 − D0:** the mechanism, ties to the scan. 2.8 SE = 357 $ (longs 243, shorts 295); the look has +746 [501..1 002] (longs +210 [39..374], shorts +537 [338..754]). Longs «not visible» in advance.
> - **MAIN 3, level of D6.** 2.8 SE = 802 $ against +891 [334..1 445]; longs 597 against +723 [316..1 151], shorts 793 against +168 [−393..712]: the short side's level is «not visible» in advance. The level of D1 stands beside: 857 against +1 080 [481..1 681].
> Above 0 → «the engine repeats the look»; across 0 → «not visible». The word «earns» is not used: the days are seen. The widened band = the sum ± 2.93 SE (sup-t over the scan's 456 cells). Holm over the three stands beside and decides nothing.

`dp:15` «MAIN» → «MAIN 2»; `dp:18` «the rule without extra messages» → «MAIN 1, 3: the rule without a pull inside a second»; `dp:53` «Two main questions» → «Three main questions»; `dp:46` «D0, D1, D6» stands; `dp:40` «For D0 and D1» → «For D0, D1 and D6».

4. `dp:38`, first sentence →
> D6 − D1 is printed with its paired band (the look: −189 [−336..−48]); «the same» is said only if the lower edge is above minus half of D1 − D0, otherwise «weaker» (band below 0) or «cannot be told apart».

5. `dp:39`, from «Bar for the whole» to the end →
> The label comes from the engine's own differences (D6 − D0, D1 − D0) and their bands. Beside each: the engine's difference minus the look's, block by block on the same days; its band below 0 → «weaker than the look: the lots the scan could not see», with both groups of lots in $. The +530 $ is withdrawn: it was the lower edge of the look's band over days, and the engine runs the same days. **The control is not blind:** the gate has printed D10 − D9 at the model price, +861 and +967 $ (the scan +903 and +879). Open in it is only the walk through the real book (the scan: +1 835 $ on these grids); it gets no bar and no label.

6. `dp:23` and `dp:48` →
> | D13 | D0, D1 and D6 read with one resting limit on the whole account | his 500 $ |

> - **Deposit, D13.** `first-lots.tsv` tells at each first fill how many other coins had a limit resting. The worst case is read: every fill with another limit resting is struck out, in D0, D1 and D6 alike (in the gate run 7.5 / 7.9 % of the fills at `kd=0`, 8.1 / 12.0 % at `kd=1`). Bar: D1 − D0 in this reading, paired, its band above 0 → «stands on his 500 $»; across 0 → «not shown on his 500 $». The level of D1 stands beside. The +662 $ is withdrawn: it held D1 with one limit against a base whose resting limits were free.

7. `dp:46`, add; `dp:47`, add →
> Known in advance from the look: D0 0.80 (longs 0.81, shorts 0.80) at 57 % of wins, D1 0.78 (longs 0.82, shorts 0.76) at 63 %. Both are expected to fail 1 to 1. The rule is an entry filter for `t3/tk1125-risk-reward`, not an answer to В-369, and is not offered to him as a strategy.

> Known from the gate run (the 5 % row): the whole ladder of D1 502 / 453 in 10 s and 1 374 in a minute, over both limits; one limit a coin and side 279 / 304 in 10 s. The strategy's own cancels are not counted, so the peaks are lower bounds. A row over 300 or 1 200 → its sentence says «в таком виде биржа не примет», whatever its dollars; this holds for D6 too, whose messages nobody has measured. If D6 with one limit a coin and side is over as well, no row of this run can be sent, and that is the first sentence of the reading.

8. `dp:62`, add rows →
> | one 500 $ order at a time, first come | his; «first come» is ours | the fill | — | about 12 of 1 242 trades |
> | fills with another coin's limit resting (D13 only) | ours, the worst case | `first-lots.tsv` | — | 7.5 – 12 % of first fills |
> | coin list and armed hours, floor 2.5 %, one price (`np=1`) | ours, the engine's | — | — | the same in every row |
> | volume cap (`fc=100`) | ours | traded volume | fill-cap record | 2.2 % of the lots |
> | a level crossed while the limit was pulled is not put back | the venue's (post-only) | the print | hand tape | 2 lots |

Offered, not required: one more cell, D14 = D11 with the led exit (`hs=1;zn=3;zf=6;zs=52;zg=21`), read only as D14 − D11. It saves the only new question of the blow run (record `tk1125-critic-2026-12-22-blow-amend-1.md`); it needs its own line under § 3 «also printed».

## Record lines

- Scope vs owner words: «возможно кстати причина в наивности выставления лимиток» is tested directly. «500 одна лимитка» is met by the unit and, with item 6, by D13. «стоп 5% нигде не может быть»: the stop is in two control rows only. «соответствующий риску профит должен быть» is not met by any row, and item 7 says it before the run. «запрещено пользоваться пересидкой»: `dp:40-45` stand; the look has a way back of 16 % (long 125 of 762 $, short 48 of 325 $). «нет тут надо конкретно разобраться как убрать лавины» stays unanswered by this rule.
- Speed first: 13 cells x 4 grids is about 3 minutes; my counts took 5 seconds of stored tables; nothing here needs a new pass.
- Drop basis: 5 conditions, 1 checked as detectors, 1 only label; 5 more were missing (item 8). The 1 % distance rejects 2 299 of 4 881 lots and does not remove his AKE and POWER episodes.
- False positive: D1 in the look: best month 43 % (December), way back 16 %, ratio 0.78; half of the ladder's +1 835 is the book, not the entry.
- False negative: «inside ±349» would have called D6 the same as D1 while it is 189 $ weaker; without a label of its own its shorts (+417, visible from 173) would have gone unread; the old gate rule would have stopped the whole reading over 112 lots of a control row on grid 500.
- Stability (VESSELS § 7): one order, D1 by month +345 +280 +463, three of three.

## Development

**What works and why.** The rule changes which strokes are bought: the drift is refused, the stroke is kept, and wins go from 57 to 63 % with no change of the exit. It holds in the engine for the control row, with the returned lots included.
1. **D6 first.** No pull inside a second, three quarters of D1's effect in the look (+557 of +746), and a narrower band. Its messages must be printed before it is called sendable.
2. **D1 / D6 as the entry of the risk run.** Wins rise, the ratio does not; a short stop and a target act on the ratio. The two levers may add up. One cell pair in `t3/tk1125-risk-reward`: the same exit with and without `kd=1;kw=e`.
3. **Longs and shorts with their own X:** the shorts gain +537 of the +746, the longs carry the level.
4. **The book's half:** a smaller position walks the book more cheaply. «At most 3 rungs» would get this half without any distance rule; it is the honest rival of the ladder's row.
5. Outsiders that stay: 0.75 %, 1.5 %, the 4 % floor, the new-impulse pair D11 / D12.

Not checked: D13 on real outputs, D6 and D7 on real data, messages of the rows without a stop, months outside October – December.
