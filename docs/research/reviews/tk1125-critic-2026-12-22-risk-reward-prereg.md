# TK-1125 critic: protocol «exits whose profit matches the risk» before its run — FIX, 8 items; this is the run to make, the blow run folds into it

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/risk-reward-prereg.md` at b24282a18 (`rr` below); keys at 4ec6e73cf (`t3/tk1125-risk-reward`). Counts: my stored replay `/data/tk1125/critic-blow/rp-*.pkl` (b4, bounce 2 %, 50 ms, wave life, 366 trades a grid, four grids / 4), scripts `/data/tk1125/critic-dist/rr.py`, `rr2.py`. Seen days 1 Oct – 18 Dec 2026, LYN out. **With the eight texts below in place it is a PASS; no second reading by me is needed.**

## The four attacks

| attack | answer |
|---|---|
| § 2 recounted | **Every row repeats** (1 %: +450 [30..916], 2.8 SE 634, L +133, S +317, ten best +397). Through the real book the same row is **+392 [−14..830]**, 2.8 SE 603, and without its ten best trades **+0 $** |
| a stop read off the worst move when the MACD may have left first | **Honest in the order of events.** The stored worst move ends at the bar where the MACD exit is decided, so a touch in it always came first. What is assumed is the loss: 0.22 % over the stop. Measured at 2 / 3 / 5 % through the real book, fees in: +0.01 / −0.08 / −0.04 % on average, one in twenty 1.3 – 1.8 % over, worst 5.5 %. So the 0.22 leans to the safe side; at 1 % nobody has measured it |
| can MAIN 1 be seen | **Only if leading about doubles the base.** Expect a visible step of 350 – 500 $ (0.2 – 0.27 of the risk a trade); the base itself makes 0.21. Below |
| the bar of § 5 | **Strict, not impossible:** it asks for about 0.4 of the risk a trade on one side. One condition works against his own words and one leg is dead text here. Item 7 |

### MAIN 1, `s` − `b`: what the stores say and what they cannot
- Changing only the MACD rule on the same trades with the same 1 % stop has a 2.8 SE of 159 – 254 $ (6/52/21 against 12/104/42: −260 [−450..−91], 254; the led exit against 12/104/42: −119 [−253..3], 180). Leading touches far more trades.
- **What it can save, at most:** 226 trades a phase end at the full stop. At most 165 of them had been 0.5 of the risk in plus and 132 a full risk (upper bounds: the best move may have come after the stop). Sure from the stores: 18 trades leave below their own locked level, +58 $.
- **What it can cost:** 109 winners of one risk and more carry +1 740 $, all of the result and more.
- With one or two of five such winners shaken out the 2.8 SE of the difference is 504 or 366 $ (a scenario, not a measurement).
- **What is needed:** the time of the first touch of −1, −0.5, 0, +0.5, +1, +2, +3 risks in every trade. No stored table has it; the engine's walk does. So the run must print the noise of the difference and the number of trades that differ before its sum.
- `s` differs from `b` in **two** things, not one: the stepped stop, and a MACD break in plus below +1 risk that `s` holds and `b` takes (20 trades, +53 $ a phase). Unsplit, the difference does not say which vessel moved.

### MAIN 3 is the best question of the three
Target 2 risks, share needed 41 % at a cost of 0.22. On the stored holds: 30.5 % reach the target without the stop, 28.4 % the stop without the target, 33.3 % both (order unknown), 7.8 % neither. The answer lies anywhere between 30 and 72 %, so nothing is known in advance. Noise 7.3 points: visible from about **48 %**. Longs 25 % sure, shorts 35 %.

## What else is wrong
- **`b` does not exist.** The keys take `t`, `m`, `r`, `h`, `s` (`riskexit.rs`, `set`); no cell of `cells-rr-p*.tsv` is called `b`, and MAIN 1 stands on it. The file has 600 cells, `rr:24` says at most 300.
- **No row without a stop,** so nobody will see what the stop itself costs or saves. That is the fold of PS-1464 (record `tk1125-critic-2026-12-22-blow-amend-1.md`).
- **«On the same trades» is false under one deposit:** `s` and `b` hold for different times, so the 500 $ refuses different trades.
- `rr:21` (b): recounted, shorts at 1.5 % need 236 and have +232, at 2 % need 207 and have +208; through the real book 225 against +209 and 195 against +187. They do not reach it.
- The gates have not run: `gate.log` of 05:05 UTC ends with rc 2, «unrecognized subcommand 'retune'»: the binary was built without that command.
- In favour: 1 % with 12/104/42 is also the pick of any two months for the sum (+180 +119 +92 on the month left out); by side the pick is worth +196 for shorts and +63 for longs.

## FIX list (exact text)

1. `rr:24`, replace «`b` stop + MACD break and nothing else (the base)» and the last two sentences →
> `b` stop + MACD break and nothing else (the base; form `rx=b`, still to be written, so that it stands in the same tables and accounts as the others).

> The cell file is cut to at most 300 rows before the start; its md5 and the names of the three main cells stand here: MAIN 1, 2 `blow-s2-s1-w0-n0-p0`, its base `blow-b2-s1`, MAIN 3 `blow-t-s1-k2-q1`. **Block «base», the same blows without a stop, from PS-1464, which is not run on its own:** its rows 117 (6/52/21), 102 (plus is led to three weaker bars), 104 (12/104/42), 111 and 112 (delay 100 and 200 ms), 116 (blow within 10 s), and 0 (5 % stop, control). Known from the replay, real book: 117 +700 [247..1 174], ratio 0.86; 102 +837 [395..1 332], 1.07; 104 +1 181 [729..1 668], 1.01. They are compared at equal size in $ only; a row without a stop has no risk to size from and is never a candidate.

2. `rr:21` →
> Said before the run, recounted by the critic: (a) **the best row rests on ten trades: 397 of 450 $; through the real book +392 [−14..830], and +0 $ without them** (longs −254, shorts +4 without the ten best of the side); (b) no row reaches what these days can see, neither side at any stop (shorts at 2 %: +187 against 195); (c) the choice of 1 % with 12/104/42 holds on the month left out for the sum (+180 +119 +92), for longs hardly (+63); (d) the stop is read off the worst move before the MACD exit, so the order is right; the 0.22 % over the stop is a guess: measured at 2, 3, 5 % it is about 0, one in twenty 1.3 – 1.8 %. The days are read hundreds of times; no other month is opened (В-358).

3. `rr:27` →
> - **MAIN 1: `s` (default steps, `rn3=0`, `rp=0`) − `b`,** on the `planned` account, where both take the same entries; `capped` beside it. **Printed first, before the sum: the 2.8 SE of the difference and the number of trades that differ.** Expected 350 – 500 $ = 0.2 – 0.27 of the risk a trade, about as much as the base makes (0.21); so «across 0» means «these days cannot tell», never «leading adds nothing». Then the difference in four lines: stops at −1 risk that became smaller; breaks in plus below +1 risk that `s` holds; winners of one risk and more that were shaken out; the rest. Beside it: the share of trades by first touch of −1, −0.5, 0, +0.5, +1, +2, +3 risks.

4. `rr:28` →
> - **MAIN 2: the level of `s`,** `capped`. Longs and shorts apart. The base for scale, real book: longs +103, visible from 356; shorts +288, visible from 362. Both are «not visible» in advance unless leading adds.

5. `rr:29` →
> - **MAIN 3: `t`, target 2 risks.** Share of wins against the share it needs: (1 + a) / (3 + a − w), a = loss beyond the stop in risks, w = costs of a win in risks, both measured in the run. At 0.22 and 0.05 it is 38 %, at equal costs of 0.22 41 %. The stores leave it open: 30.5 % sure wins, 28.4 % sure losses, 33.3 % touched both, 7.8 % neither. Visible from about 7 points above the need. The form has no MACD exit: hold and seconds in minus stand in its first line.

6. `rr:35` →
> - (c) `b` at 1 % on **all four grids** against the critic's replay (`/data/tk1125/critic-blow/rp-*.pkl`; no pass over the tape): (1) ≥ 97 % of its trades by coin, side, fill within 100 ms, same price; (2) every trade of the engine alone stands on a blow whose order the replay had taken away unfilled, and fills after that moment; one that does not is named and stops the reading; (3) such trades are at most 12 % of the list (8.3 % seen on grid 500); (4) the share that ends at the stop within 3 points of 61.7 % on the paired trades. The dollars at the stop are gate (d), not this one.

`rr:33` add «The first start ended with rc 2 (a binary without `retune`); nothing is read before a full gate log.»

7. `rr:44` →
> - **His bar (В-369).** A side of a cell is brought to him as a candidate if all hold: the widened band is above 0 (for the 1 % stop about +390 $ on a side = 0.4 of the risk a trade; the look has 0.29 for shorts, 0.12 for longs); the ratio is ≥ 1.5; without its best 3 coins it is above 0; its neighbours in stop (and target, where there is one) have the same sign. **The ten best trades are printed as a share and do not reject:** a short stop with few large wins is what he described («убожеском винрейте»), and such a rule lives on few trades by design. If the rest without them is below 0, the first sentence says «всё заработали 10 сделок из N», and he decides. The leg of 90 % of wins cannot be reached here (no stop of 0.3 – 2 % has more than 50 % in the look): it is not tested by this run, and the sentence «таких сделок здесь нет» is said only of the first leg. Expected: no cell passes.

8. `rr:63`, add rows; `rr:54`, add →
> | ten best trades | ours | — | rejects nothing (label) |
> | widened band | ours | — | cells, not trades; the family = all cells and sides of the run + the 24 side rows of § 2 (sup-t of those alone 3.0) |
> | volume cap (`fc=100`), coin list and armed hours, one blow a minute | ours, the engine's | no | see `blow-entry-prereg.md` § 8 |

> The seven base rows add 5 seconds a grid; the trials of PS-1464 count here.

`rr:36`, `rr:43`, `rr:45-47`, `rr:51` stand. `rr:45` is the right print for «в ЛЮБОМ случае ослабить убыток».

## Record lines

- Scope vs owner words: «соответствующий риску профит должен быть» is the object of the run for the first time. «ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток» is MAIN 1. «если сджелки реально охуевше приносят»: the look has 12 % of trades at three risks and more, 4 % at five, and +0.21 of the risk a trade; that is not it yet, and the protocol says so. «огромный винрейт типа 90%+» is not tested here (item 7). «таймер мне совсем не нравится»: no clock in any form. «лонги надо отделить от шортов»: met.
- Speed first: about 18 minutes for 300 cells; the cheap order is the three main cells, `b` and the base rows on one grid first (about 45 s), with the noise of MAIN 1, and the map after the gates. My counts took under a minute of stored tables.
- Drop basis: 5 conditions, 0 checked as detectors, 1 only label (the ten best, after item 7); 3 more were missing. The 1 % stop turns 226 of 366 trades a phase into full losses.
- False positive: the 1 % row, real book +392: ten best 391 of it; best month 46 % (October); longs +103 of it.
- False negative: «without its ten best trades not below 0» would have rejected the shorts at +4 $ by a hair and the longs at −254, and any rule with 35 % of wins and few large ones; «across 0» in MAIN 1 would be read as «leading does not help» although a gain of 0.2 of the risk cannot be seen.
- Stability (VESSELS § 7): the 1 % row by month, real book, +180 +119 +92: three of three, falling.

## Development

**What works and why.** The ratio of 2.35 at 35 % of wins is there in all three months: a second prick that holds within 1 % runs on, 12 % of the trades to three risks and more. The shorts carry it (0.29 of the risk a trade against 0.12).
1. **The first touches** (item 3). One table says which steps can save the 132 trades that may have been a full risk in plus, before any step is tuned.
2. **Leading that does not touch the runners:** the stop to entry only after +1 risk and no step after it (`w1`), against the default; 109 winners carry everything.
3. **Fewer full stops through the entry:** the distance rule raised wins from 57 to 63 % on the ladder without changing the exit; the same `kd` on the first rung with a 1 % stop is one cell pair.
4. **Blows of 4 – 6 %** and the move with the blow (`bs=f`): В-369 has both; as an axis here, as a run of their own after MAIN 1.
5. Outsiders that stay: 1.5 % (+283 real, narrower band), the shorts at 0.7 %, 6/52/21 at 1 % for shorts (+166).

Not checked: the engine's gates (not run yet), the stop's real cost at 1 %, the order of touches, the first rung of the ladder with these exits, months outside October – December.
