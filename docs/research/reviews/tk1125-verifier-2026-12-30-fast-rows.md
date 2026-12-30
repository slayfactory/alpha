# TK-1125 verifier: a row of the doubled set in seconds (`alpha-rows`), 30.12

**RETURN t3/tk1125-fast-rows 8f4fb398dedf18c99cffdcb719f781099080450c.** The numbers stand, no row has to be run again. What returns it: values the table does not hold come back as silent numbers (item 3 of the brief), and three texts.

Scope vs owner words: «можно ли то что делается ускорить кратно» -> a table written once and a small program over it; nothing beyond that.
Speed first: rows of 5 s on stored tables, two or three calls at a time at the lowest priority beside `tk1128-gate`; my own replay on the PC reads a range in under 1 s.

FJ = February - July, OD = 1 October - 18 December 2026; $ on 500 $, mean of four grids, FJ | OD; 4 ms unless said. All numbers measured, on stored lots.

**Judged:** the four own commits 39d6960a5, 973cfd751, f26b40c33, 8f4fb398d. **Not its own, not judged:** the 35 files of `t3/tk1125-double-set` up to 05612eace (`double.rs`, `h642.rs`, `item6.rs`, `months.rs`, `sim.rs`, `gas.rs`, `double-set.md` and its tables, the critic's record).
**CI:** GC and Quality are a success on exactly 8f4fb398d (runs 52757143727, 52757143755). No conflict with master 4f77121cf nor with the tip of `t3/tk1125-double-set`. The sources on srv equal the head file by file (`looks/lots`, `looks/sitecount`).

## To fix

1. **Silent numbers.** These should be errors (`looks/lots/src/spec.rs`, the coin in `roads.rs`), with a test each:

| asked | what comes back | why |
|---|---|---|
| `f drop=TACUSD` (misspelt; `drop=TACUSDT` gives 10 828.0) | 10 686.6 \| 2 255.5, f itself | the coin is not looked up. The H-642 rows in work use `drop=` (spelt right) |
| `f big=8 bigmax=none` | 10 700.8 \| 2 387.4, the same as `big=4` | `level` clamps at 4 (`table.rs`) |
| `f big=-2` | OD 1 296.8 | version 4's orders of 0 $ |
| `f life=-5` | 4 779.2 \| 1 645.3 | no stick at all, under f's name |
| `f first=100` | OD 359.8 | the table's lives end at 60 ms |
| `f missed=150` | OD -165.8 | over 100 % |
| `f caps=nan` | OD 2 255.5, f itself | the ceiling is dropped |
| `f brake=off under=100` | 12 323.0 \| 2 679.6, the same as without `under=` | with no brake there is no fall to read, every order is doubled |
| `f: caps=300` | version 4's 4 362.2 \| 1 366.0 under the name «f» | the name is not the preset; refuse a name that is a preset's when no preset follows |

2. **`fast-rows.md`, the gate:** add the table below (what stands beyond version 4, D4, f), and one line: «`caps=` cuts after the brake's share, as item 9 is written; the critic's row «f, still sticks at most 250 $» 9 698 | 2 161 cut before it, `f caps=none,250` gives 9 862 | 2 197».
3. **`fast-rows.md`, the walls:** the base is not on the page, and 5.2 s against 3 726 s is not like for like. 3 726 s is the `cap` stage on FJ alone: two rows, four roads, two stresses and the plain larger orders (`capfj.log`). The same twelve readings at 339 s for 44 rows and the gate are about 90 s on both ranges (model): about 40 times, not 700.

**For the coordinator, not this branch's text.** `double-set.md`, «Every stop sold at the market at once …» (critic): f 9 073 | 1 411 is not that row. In it version 4's doubled orders kept the limit at the stop: replayed so I get 9 072.8 | 1 411.0, falls 12.37 | 10.20, the critic's to the digit. With every stop at the market f makes **8 975 | 1 206 $**, x 2.30 | **x 1.09** of version 4, risk-reward 1.50 | 1.39. On OD **89 %** of f's gain needs that limit, not 66; on FJ 20, not 18. D4 there: 8 469 | 1 271, over f on OD.

## 1. Beyond the gate: independent numbers

Two sources apart from the program: the critic's own reader, and my own replay written from the rule over the same tables (a scratch script, not kept in the repository). The replay gives the program's $ to 0.1 on every row tried at 4 ms.

| row | program | independent |
|---|---|---|
| f, sticks at most 300 $ | 9 324.2 \| 2 016.8, falls 8.58 \| 7.75, bad cases 8.58 \| 8.14 | 9 324 \| 2 017, the same (reader, item 9) |
| f, sticks at most 250 $ | 8 786.4 \| 1 953.2, 8.23 \| 7.84, 8.23 \| 8.18 | 8 786 \| 1 953, the same (reader) |
| f, life 10 / 30 / 40 / 60 ms | 10 418.0 / 10 754.1 / 10 824.4 / 10 840.6 \| 2 103.1 / 2 285.7 / 2 344.3 / 2 371.5 | 10 418 / 10 754 / 10 824 / 10 841 \| 2 103 / 2 286 / 2 344 / 2 372 (critic) |
| D4, life 40 ms | 10 134.2 \| 2 233.7, OD's fall 5.80 | 10 154 \| 2 234, 5.80 (critic) |
| f, order x 3; x 4 (OD) | 10 801.6 \| 2 308.9; 2 336.1 | 10 802 \| 2 309; + 81 = 2 336 (critic) |
| d c; e | 9 929.3 \| 1 950.8; 10 525.4 \| 2 133.8 | 9 929 \| 1 951; 10 525 \| 2 134 (reader) |
| first ms missed: version 4; f | 3 437.2 \| 701.7; 9 050.0 \| 1 367.5 | 3 437 \| 702; 9 050 \| 1 367 (reader) |
| half of the fast winners missed, OD: version 4; f | 657.4; 634.8 | 657; 635 (reader) |
| every stop at once: version 4 | 3 907.7 \| 1 104.5 | 3 909 \| 1 105 (critic) |
| the sticks' stops at once, version 4 with its limit (my replay) | 9 632.7 \| 1 502.1 | 9 633 \| 1 502 (critic) |
| every order at 6 ms, OD: version 4, D4, f | 839.5, 1 068.8, 1 104.0 | 840, 1 069, 1 104 (critic) |
| every order at 8 ms, OD | 684.7, 627.6, 660.2 | 685, 628, 660 (critic) |
| news + 3 ms, OD (60 draws) | 934.5, 1 238.1, 1 272.0 | 951, 1 223, 1 272 (critic, 24 - 40 draws) |

- `first.tsv` against the reader's `join-roads-*.tsv` (3 ms, as in life 0.6 and 1.5; version 4, D4, f; all, long, short): 54 rows, $ within 0.08 %, falls, bad cases, risk-reward and won % equal.
- `first.tsv` against `months-4ms.tsv` of `t3/tk1125-double-set` (D4 at 40 ms among them): 116 months, equal to the table's rounding.
- **As in life with the 40 ms life has no independent number:** the road and the life are each checked, the two together are not.

**The 20 $ of D4** (10 134 against the critic's 10 154) are not the life and not the program. The same 20 $ stand at a life of 20 ms (10 000 against 10 020) and without the two bad sticks (10 227 against 10 246), on FJ alone; OD and every f at 1 000 $ of room agree (f on FJ at 500 and 1 500 $ of room is 9 and 11 $ under the critic's). `double.rs`, the program and my replay give 10 000. The place in the critic's reader is **not found**: 23 other readings of the rule (the order of fills, the room, the brake's moment, the streams' blocking), the brake's marks moved by up to 0.04 point, 0.2 % of noise on every lot (D4 9 999 .. 10 002) and each coin left out do not give it. It is 0.2 % and changes no reading.

## 2. The places named in the brief

- **The take's prints on a resized order:** `Lot::pieces` is `taking` of the reader line for line. The table keeps the prints to 2 000 $, the most an order can be (4 x 500). Right.
- **The exit's walk of a larger order:** no version 4 lot is without a walk, no size asked lies past the last knot. With half of the knots taken away f moves by 0.5 $ at x 2 and x 3: the interpolation costs nothing.
- **One lot a coin and side, room 1 000 $:** as `sim.rs::deal_in`. Other readings move D4 (no blocking 10 385 | 2 399; blocking judged at the send 9 581 | 1 934), so the match above does check the rule.
- **The range's border:** each range starts with a new brake and a new deposit, as in the reader; the redraws' days are cut the same way (bad cases equal). «all ranges» joins the $ paths of the two and prints no bad case, as the page says.

## 3. What is refused rightly

`life=61`, `road=5`, `lfe=40`, preset `d5`, `caps=abc`, `road=life:x`, `streams=s,c`, `missed=` as in life, `brake=no`, a word without `=`: each ends with an error and exit code 1.

## Notes, not blocking

- The tables (11 MB) live in memory only; after a reboot they cost 58 min of dump (763 + 1 282 + 1 410 s) and need the inputs in `/tmp/tk1125-dset`. A copy on a disk is cheap.
- The walls are as logged: 5.2 s, 75.8 s, 338.6 s, cold build 41 s. With other work on srv a row took me 7 - 16 s.

**Not checked:** the engine's cells and stored lots behind the tables; the tables of 6 and 8 ms on FJ apart from the as-in-life rows; `marks=` and `coin=` at values other than the page's; a new dump.

# Second reading, 30.12: the delta 8f4fb398d .. ed969be1b

**LAND t3/tk1125-fast-rows ed969be1b1fb610e34b2ef85f445331bc843fad7, for its own commits only.** All three points are closed; the numbers have not moved.

**What this LAND covers:** 39d6960a5, 973cfd751, f26b40c33, 8f4fb398d, 9cdbd67d0, ed969be1b (and my own record 56de9c746). **What it does not:** the 22 commits of `t3/tk1125-double-set` up to 05612eace that the branch carries (not 1637dbf9b, that one is not in it). They have no LAND, so this branch must not be merged by itself on this line; it goes in with the joined branch, read whole.

Scope vs owner words: «можно ли то что делается ускорить кратно?» -> the same program, now refusing what it cannot answer; no new row or table.
Speed first: 37 trial rows on one table of 4 ms in one call, one row of 12 s for the numbers; nothing rebuilt.

**CI:** GC (52766362468) and Quality (52766362524) are a success on exactly ed969be1b; the new tests ran there on three jobs. 9cdbd67d0 alone is red (clippy), mended by the head. No conflict with master 4f77121cf nor with the tip of `t3/tk1125-double-set` 61e48cb53.

1. **The page.** The independent matches stand as in my table, and so does what has no match (as in life with a 40 ms life; the 20 $ of D4).
2. **The silent values,** on `bin/alpha-rows.ed969be1b`. All nine end with an error that names the key, exit code 1: `drop=TACUSD`, `big=8`, `big=-2`, `life=-5`, `first=100`, `missed=150`, `caps=nan`, `brake=off under=100`, `f: caps=300`. A test each, 36 new ones in all. Of my own, refused as well: `room=nan`, `room=-1`, `under=nan`, `under=-1`, `big=nan`, `bigmax=nan`, `missed=-5`, `first=-1`, `marks=2,4`, `marks=nan,2`, `coin=0,-8`, `coin=4,8`, `road=life:-1`, `road=life:nan`, `drop=`, `v4 caps=300`, `v4 life=40`, `v4 under=2`, `F: life=40`. The row files in work (`h642.rows`, `ten.rows`) still pass.
3. **`caps=` and the base** are on the page as asked: about 40 times a reading, marked a model.

**The numbers:** «D4 life 40 sticks 300, 3ms» on the new program gives its 82 lines of `first.tsv` byte for byte, 9 744.9 | 2 595.9 $, falls 7.47 | 5.17 %; my own replay gives the same four numbers. The whole new `first.tsv` on srv has the md5 of the committed one.

## For the joined branch, not blocking

- **`t3/tk1125-double-days` (f6838c6f5) changes the same program from 8f4fb398d, without the refusals** (`main.rs`, `measure.rs`, `roads.rs`, `tests.rs`), and builds its own binary: its rows go through the old parser until the two are joined. The join has one conflict, `looks/lots/src/tests.rs`; `roads.rs` merges by itself and has to be read. After it the gate and one row of `first.tsv` are due again.
- **`docs/COMMANDS.md` and the page's «Where it is» still name `bin/alpha-rows`, the old program:** it has no refusals (`f big=8` passes its parser). Put the new one in its place, or name `alpha-rows.ed969be1b` in both.
- `check.sh` and `recheck.sh` read the sources from `$W/v2`; no script fills it (`send.sh` fills `$W/src`) and it is gone from srv.
- Three values still pass without a word: a key given twice (`life=40 life=20`, the last one holds), a second ceiling with no still sticks (`set caps=300,250`), and a longer name with no preset (`f, wide: big=2` is version 4 x 2, 1 607.2 $ on OD, as the page's syntax says but not as the name does).

**Not checked:** `first.tsv` anew in full (its md5 only), the binary's own sources (`v2` is gone; its answers and the tests are what I judged), all that stood under «Not checked» above.
