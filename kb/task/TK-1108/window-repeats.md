# TK-1108 · part E count — how many per-window walk outcomes repeat across exit configs, and what a walk memo would pay

Brief: «ты уверен что еще x10 чисто из кода, типов чисел, преобразований и алгоритмов не вытащить?», «сперва мы прокачиваем движок сильно». The turbo-critic record (`tk1108-turbo-critic-x10-2026-12-16.md`, part E: «count per-window outcome repeats (1 h) before the walk memo») asks for the count; this file is the count. Row: n/a — an engine measurement, no trading claim. Labels: **измерено** (counted or timed on srv), **модель** (computed from measured parts, not built).

## Answer

- **The repeats are real and large: измерено.** Spec E (5 184 exit configs, 5 832 box walks × 16 windows = 93 312 window walks): 48 749 distinct outcome vectors, so **47.8 % of the window walks repeat** a vector another config has in the same window; a memo that also respects the portfolio keys hits on **47.3 %** (44 119 of 93 312). Spec ER (72 576 configs, 1 171 584 window walks): 375 582 distinct, **67.9 % repeat**, region-checked hits **67.9 %** (795 558).
- **The memo pays little at rung 11, because the walk is only 9–13 % of the evaluation CPU: измерено + модель.** The hits skip **41.8 %** (E) / **65.3 %** (ER) of the walk CPU; that is **×1.038 / ×1.077 as a ceiling** (no cost for the key) and **×1.02 / ×1.05 net** of the hash and the replay, on the evaluation CPU of today. The thesis «×1.1–1.3» does not hold at rung 11. It holds only if the walk becomes 30–60 % of the CPU (after parts A–C shrink the rest): then ×1.08–1.17 net, ×1.15–1.33 ceiling (table below).
- **Most of the repeats are whole exit configs that equal another config in all 16 windows, and they sit on one key: измерено.** E: 3 600 distinct outcome vectors of 5 184 configs (1 584 duplicates = 30.6 %), all of them on the trail-activation axis `a` (when the pullback `rr` is 3: all three `a` values equal; when `rr` is 2: 75 % of the lines have two equal). ER: 45 402 of 72 576 (27 174 duplicates = 37.4 %), on `a` and on the stop `s` under 6 of the 14 rule exits. The walk memo harvests them late, after the whole per-pair work is paid. A key alias made once per run from the run tables (two keys with the same result in every lot are one key) would harvest them before: **≤ ×1.37 (E), ≤ ×1.5 (ER) on the evaluation CPU, модель, upper bound, the cost of the alias test not counted**. After the duplicates are taken out the window-level repeats that remain are 24.8 % (E) and 48.8 % (ER) of the remaining walks.
- **Memory of the memo: измерено (the entries), модель (the byte sizes).** E: 49 193 entries = **41 MB** (a trade packed to 16 B) to 76 MB (the engine's 32-B `Tr`) as one shared table; per thread ≤ 6.3–11.5 MB; per 108-config block ≤ 1.1–2.0 MB. ER: 376 026 entries = **317–583 MB** shared (does not fit a cache; every lookup is a DRAM miss), per thread ≤ 77–141 MB (hit share falls to 42 %), per 512-config block ≤ 4.6–8.5 MB (hit share 36 %).

## What was counted

A **window walk** is one call of `walk_rows` (one window, one box of the portfolio grid of one exit config): 16 windows per box. Three keys of a memo of it, from the loosest to the tightest (`tools/p42/tk1108/walk_repeats.py` header):

| key | content | known before the walk | what it gives |
|---|---|---|---|
| K1 | the window's whole outcome vector (`Wo`: exit time, stop and unresolved flags, net) over all its signal rows | yes (one pass over the config's column) | **the memo that can be built**; with the portfolio keys of the walk (see the region test) |
| K2 | the outcomes of the rows the walk read (row index and `Wo`, in read order), about 50 of ~99 rows | no | what the walk's result really depends on |
| K3 | the trade list the walk made (entry, exit, coin, month, stop flag, net, row) and its unresolved count | no (it is the result) | the floor of distinct walks: no memo can find fewer |

The portfolio keys: a window's walk under the keys `pc` gives the same trade list for every `pc` inside the margin box the walk recorded (`Margin`, `own` in the code), so a stored entry serves a later walk of the same K1 only if its `pc` lies inside the stored box (and the keys outside the margin axes are equal). The count «region test» replays the order of the walks of the run and counts a hit only then; the table «ignoring pc» counts every equal K1.

## Method

- **Build:** an instrumented copy of master `e22c7870d` (rung 11, the default), feature `walkrep`, patch `tools/p42/tk1108/walk_repeats.patch` (walk.rs + one Cargo feature; **never landed**, the engine's outputs are not changed: the window's margin is narrowed from open and merged, which is the same max / min). One 264-byte record per window walk: variant id, window, K1, K2, K3, trade count, rows read, the margin box, the portfolio keys, timers (`rdtsc`: the walk = `decide` + `fold`; the K1 pass; the fold alone; the whole wrapper). `build + run`: `tools/p42/tk1108/walk_repeats_run.sh`; analysis: `tools/p42/tk1108/walk_repeats.py`; outputs `kb/task/TK-1108/window-repeats-data/`.
- **Runs:** srv, `/data/tk1108/mkbench.sh`, the 16 tables `/data/tk1108/run5/tables`, specs E and ER of `/data/tk1112c`, 8 threads, the engine lock (speed priority), 3 plain runs and 3 instrumented runs of each spec. The time of a window walk is the **minimum over the three instrumented runs** (the srv carried other jobs' builds, load 6–12: a single run's wall timers were 3–5× too large in the first smoke run).
- **Why not CPU-clock timers:** a thread-CPU clock is a system call (a few hundred ns) against a 4-µs walk; `rdtsc` with the minimum of three runs removes the preemption.

## Counts

Spec E (exit-bound, 5 184 configs × 2 portfolio cells; the walks are 5 832 boxes, 1.125 a config) and spec ER (72 576 configs, 73 224 boxes):

| spec | scope of the table | K1 distinct (ignoring pc) | repeats K1 | K2 distinct | K3 distinct | region-test hits | hit share |
|---|---|---|---|---|---|---|---|
| E | one shared table | 48 749 of 93 312 | 47.8 % | 47 684 (48.9 %) | 44 541 (52.3 %) | 44 119 | **47.3 %** |
| E | per thread (8) | 52 028 | 44.2 % | 51 761 | 49 454 | 40 840 | 43.8 % |
| E | per block of 108 configs (48 blocks) | 54 126 | 42.0 % | 54 365 | 52 395 | 38 742 | 41.5 % |
| ER | one shared table | 375 582 of 1 171 584 | 67.9 % | 332 743 (71.6 %) | 314 507 (73.2 %) | 795 558 | **67.9 %** |
| ER | per thread (8) | 676 896 | 42.2 % | 643 046 | 607 375 | 494 244 | 42.2 % |
| ER | per block of 512 configs (142 blocks) | 747 816 | 36.2 % | 734 151 | 700 307 | 423 324 | 36.1 % |

- The whole-vector key K1 finds 47.8 % (E) and 67.9 % (ER) repeats; the repeats of the trade lists themselves (K3) are 52.3 % and 73.2 %: 4–5 points more, which are different vectors that give the same list (windows 4, 12, 15 of E carry most). K2 (the read rows) is 1 point above K1. K2 and K3 count a walk under another portfolio cell as another walk, K1 does not, so their distinct counts can be above K1's in a window (window 2 of E: K1 3 552, K3 3 996).
- **The two checks that ran:** (1) the box-level count of distinct trade lists with the portfolio keys, K3 over the 16 windows, is **4 050 (E) and 45 852 (ER) — equal to the engine's own `distinct_result_vectors` counter of the same runs** (4 050; 45 852), an independent count from the output records. (2) **Every hit of the region test returned the same K3 as the walk it would have skipped: 0 mismatches in 44 119 (E) and 795 558 (ER) hits**, and 0 cases where two windows with the same K1 (or K2) and the exact same keys gave different trade lists.
- **Per exit config:** 1.125 box walks (E), 1.009 (ER). The walk reads ~50 of the ~99 rows of a window and makes ~40 trades.

### Per window, spec E (walks = boxes; «distinct» ignores the portfolio keys; walk us = mean over the 5 832 walks, minimum of 3 runs)

| window | rows | walks | distinct K1 | distinct K2 | distinct K3 | repeat share K1 | walk us (mean) | trades (mean) |
|---|---|---|---|---|---|---|---|---|
| 0 | 73 | 5832 | 3504 | 3480 | 3480 | 39.9% | 3.2 | 31 |
| 1 | 100 | 5832 | 3552 | 3552 | 3552 | 39.1% | 3.9 | 42 |
| 2 | 201 | 5832 | 3552 | 3996 | 3996 | 39.1% | 7.9 | 81 |
| 3 | 171 | 5832 | 3552 | 3552 | 3552 | 39.1% | 6.4 | 61 |
| 4 | 95 | 5832 | 3414 | 3414 | 2538 | 41.5% | 3.9 | 42 |
| 5 | 78 | 5832 | 3504 | 3504 | 3408 | 39.9% | 3.3 | 33 |
| 6 | 110 | 5832 | 3504 | 2190 | 2190 | 39.9% | 4.0 | 38 |
| 7 | 82 | 5832 | 3528 | 3520 | 3504 | 39.5% | 3.1 | 30 |
| 8 | 82 | 5832 | 3150 | 3150 | 3108 | 46.0% | 3.6 | 38 |
| 9 | 98 | 5832 | 3456 | 3456 | 3456 | 40.7% | 4.2 | 46 |
| 10 | 105 | 5832 | 3360 | 3264 | 3264 | 42.4% | 4.2 | 44 |
| 11 | 98 | 5832 | 3552 | 3552 | 3552 | 39.1% | 4.4 | 55 |
| 12 | 118 | 5832 | 3408 | 3408 | 2010 | 41.6% | 4.7 | 39 |
| 13 | 115 | 5832 | 2160 | 2130 | 2130 | 63.0% | 4.5 | 46 |
| 14 | 18 | 5832 | 408 | 408 | 306 | 93.0% | 0.8 | 8 |
| 15 | 45 | 5832 | 1145 | 1108 | 495 | 80.4% | 1.6 | 13 |

### Per window, spec ER

| window | rows | walks | distinct K1 | distinct K2 | distinct K3 | repeat share K1 | walk us (mean) | trades (mean) |
|---|---|---|---|---|---|---|---|---|
| 0 | 73 | 73224 | 21078 | 18324 | 17694 | 71.2% | 2.9 | 31 |
| 1 | 100 | 73224 | 36030 | 34848 | 34848 | 50.8% | 3.7 | 42 |
| 2 | 201 | 73224 | 38628 | 39072 | 39072 | 47.2% | 7.4 | 81 |
| 3 | 171 | 73224 | 22200 | 15972 | 15882 | 69.7% | 6.1 | 61 |
| 4 | 95 | 73224 | 19884 | 14658 | 14148 | 72.8% | 3.7 | 42 |
| 5 | 78 | 73224 | 34770 | 32826 | 30606 | 52.5% | 3.1 | 33 |
| 6 | 110 | 73224 | 26112 | 17544 | 15552 | 64.3% | 3.8 | 38 |
| 7 | 82 | 73224 | 35027 | 33624 | 33020 | 52.2% | 3.0 | 30 |
| 8 | 82 | 73224 | 21810 | 21450 | 19434 | 70.2% | 3.4 | 38 |
| 9 | 98 | 73224 | 22464 | 20424 | 20064 | 69.3% | 3.9 | 46 |
| 10 | 105 | 73224 | 21192 | 16566 | 15174 | 71.1% | 3.9 | 44 |
| 11 | 98 | 73224 | 22926 | 20222 | 20222 | 68.7% | 4.2 | 55 |
| 12 | 118 | 73224 | 22542 | 18198 | 16578 | 69.2% | 4.4 | 39 |
| 13 | 115 | 73224 | 18006 | 16878 | 16806 | 75.4% | 4.2 | 46 |
| 14 | 18 | 73224 | 4542 | 4537 | 2742 | 93.8% | 0.8 | 8 |
| 15 | 45 | 73224 | 8371 | 7600 | 2665 | 88.6% | 1.6 | 13 |

- Distinct outcomes of a window are 2 160 – 3 552 of 5 832 (E) in the windows with 70+ rows; the sparse windows 14 and 15 (18 and 45 rows) repeat 93 % and 80 %, and carry 0.8 and 1.6 µs of the walk (the cheapest). The walk CPU lies in the 100–200-row windows, which repeat 39 % (E). That is why the repeat share of the CPU (41.8 %) is lower than the share of the walks (47.3 %).

## CPU share and the factor

| | E | ER |
|---|---|---|
| plain evaluation CPU (3 runs, median) | 4.20 s = 0.81 ms a config (the critic's profile run: 4.02 s, 0.775 ms) | 39.99 s = 0.55 ms |
| walk CPU, the timers (min of 3, `decide` + `fold`) | 0.372 s = **8.8 %**; 3.98 µs a window walk, 63.7 µs a box | 4.39 s = **11.0 %**; 3.75 µs, 60 µs a box |
| walk share in the critic's profile (perf samples, no null) | 13.2 % (0.102 ms a config) | 14.4 % |
| K1 pass (the whole vector hashed, in this build: strided reads of the block matrix) | 0.059 s = 1.4 % of the CPU = 0.18 of the walk | 0.70 s = 1.8 % = 0.19 of the walk |
| hits skip (shared table, region test) | **41.8 %** of the walk CPU = 0.155 s | **65.3 %** = 2.87 s |
| factor, ceiling (the key costs nothing) | **×1.038** | **×1.077** |
| factor net of the K1 pass and the replay of the stored trade list (fold 0.0076 s / 0.139 s) | **×1.022** | **×1.053** |
| the same + a lookup of 100 ns | ×1.019 | ×1.050 |
| per-thread table, net | ×1.020 | ×1.024 |
| per-block table, net | ×1.019 | ×1.018 |

The timers (8.8 / 11.0 %) sit under the profile's 13.2 / 14.4 %; the part of the gap is explained, the part is not: in this build the K1 pass runs first and brings the strided rows into the cache, so the walk after it reads them warm (the misses are on the K1 pass, not in the walk); the minimum of three runs also removes every preemption. **The factor is shown for both:**

| walk share of the evaluation CPU | E ceiling | E net | ER ceiling | ER net |
|---|---|---|---|---|
| 8.8 % / 11.0 % (the timers, rung 11 today) | ×1.038 | ×1.021 | ×1.077 | ×1.053 |
| 13.2 % / 14.4 % (the profile) | ×1.058 | ×1.033 | ×1.104 | ×1.071 |
| 30 % («модель»: rest shrunk 3×) | ×1.143 | ×1.077 | ×1.244 | ×1.161 |
| 50 % | ×1.264 | ×1.136 | ×1.485 | ×1.300 |
| 60 % | ×1.335 | ×1.167 | ×1.645 | ×1.383 |

On the critic's plan (parts A + B + C take the CPU to 0.17–0.23 ms a config while the walk stays at 0.072 ms here, 0.102 ms in the profile) the walk is 31–42 % (timers) or 44–60 % (profile) of it: the memo on the shared table is then **×1.08–1.17 net, ×1.15–1.33 ceiling** («модель»). It is one of the two ways to take the walk down: the other is the rebuilt walk (part D); the two overlap (the memo shortens the same CPU), they do not multiply.

## Memory of the memo («измерено» entries; bytes «модель»: key 16 B + unresolved 4 + margin box 112 + the trade list; the engine's `Tr` is 32 B, a packed trade — month, stop flag, class, net — 16 B)

| spec | scope | entries stored (the misses) | total, packed / `Tr` | the largest unit, packed / `Tr` |
|---|---|---|---|---|
| E | shared | 49 193 | 41.4 / 76.1 MB | 41.4 / 76.1 MB |
| E | 8 thread tables | 52 472 | 42.9 / 78.6 MB | 6.3 / 11.5 MB a thread |
| E | 48 block tables | 54 570 | 43.9 / 80.3 MB | 1.1 / 2.0 MB a block |
| ER | shared | 376 026 | 317 / 583 MB | 317 / 583 MB |
| ER | 8 thread tables | 677 340 | 552 / 1 013 MB | 77 / 141 MB a thread |
| ER | 142 block tables | 748 260 | 604 / 1 106 MB | 4.6 / 8.5 MB a block |

A shared table on E (41–76 MB) is larger than the cache a core can use and a lookup that hits reads its trade list from DRAM (about 40 trades × 16–32 B = 0.6–1.3 KB); on ER it is 0.3–0.6 GB. A per-block table fits the cache but keeps 36–42 % hits.

## Where the repeats sit (E: measured, on this entry config and these 16 windows)

- 3 600 distinct whole-config outcome vectors of 5 184 configs (K1 over the 16 windows); the collapse is on one axis only: `a` (3 values): 1 728 lines of 3, 58.3 % with at least two equal, 33.3 % with all three equal; **`rr` decides it** (rr = 1: 0 % of the lines collapse; rr = 2: 75 % partly; rr = 3: 100 %, fully); `s`, `t_low`, `t_high`, `n_tp`, `rf`, `rr`: 0 % of the lines collapse. 1 152 (rr = 3: 576 lines × 2) + 432 (rr = 2: 432 lines × 1) = 1 584 duplicates: all of them explained by `a`.
- ER (axes `xr` 14, then those of E): the same on `a` (58.5 % of the lines, 33.3 % fully) and a second collapse on the stop `s` (42.9 % of its lines: those under 6 of the 14 rule exits — `bc5m_ms`, `nobelowL_60s`, `dies_W30_r5_Znone_U15`, `stuck_60s`, `timer_sig_60s`, `timer_ent_60s` — where, as a guess («догадка», not checked), the rule exit fires before the small stops and the stop level stops mattering); 27 174 duplicates of 72 576 (37.4 %).
- After one representative of each class is kept (E 3 600 configs, 69.4 % of the walks and 69.7 % of the walk CPU; ER 45 402 configs, 62.6 %): the K1 repeat share left is 24.8 % (E), 48.8 % (ER) — the window-level repeats that a memo still finds (windows 13, 14 and 15, and the rule exits of ER).

## Weak points and what was not checked

- **The factor is a model, not a build.** The parts are measured (the counts, the walk time, the K1 pass, the fold); a memo with a concurrent table, the lookup cost under 8 threads and the DRAM misses of a 41–583 MB table are not built. The lookup is taken at 100 ns a walk; a 583 MB table on ER would cost more.
- **The walk time is the one number with a visible spread:** timers 8.8 % (E) against 13.2 % in the profile. The minimum of three runs is a lower bound of the CPU of a walk; the profile counts the walk's cache misses inside it. The factor table is given for both.
- **K1 hash cost is that of this build** (a strided pass over the block matrix, a 3-instruction mix a row). In the engine the hash can be folded into the scatter that already writes the config's column (`flush_tile`): then its cost is one multiply-add a written outcome, and the net factor moves toward the ceiling. Not built, not measured.
- **The order of the walks decides which of two equal walks pays.** The hit time is the time of the later walk; the first-seen order of a thread file is used (the global order of the shared-table row is by thread, then by position). The mean attribution ((n − 1)/n of a group's time, no order) gives 42.6 % for E (K1 global, ignoring pc): the same within 1 point.
- **Counted on one entry config (`x_e25_cn`), 16 windows, two specs.** The repeat share is a property of the exit axes: `a` is inert under a wide pullback (measured), `s` under early rule exits (a guess, «догадка»). A spec whose axes are not like these (a dense stop grid with a small pullback) repeats less; one with more such axes, more. A different entry config changes the windows' outcomes.
- **The instrumentation is not free:** the instrumented runs' CPU is within noise of the plain ones (E 3.94–4.59 s against 4.04–4.22 s; ER +0–10 %); the timed region excludes the hash passes and the record writes.
- **Not counted:** prefix sharing (two walks that agree on the first rows resume from a stored state), a memo across portfolio cells of one box (the box already merges them), a memo keyed by result ids instead of `Wo` values (the same or more hits; the ids are block-local).

## Development paths (what works, why, what to try next)

1. **The repeats work as a signal, not as a walk memo at rung 11.** They are 30 % (E) / 37 % (ER) whole-config duplicates plus a window-level remainder. At today's walk share the memo's net is ×1.02–1.05; after the rest of the CPU shrinks it becomes ×1.08–1.17. Keep it as the cheap alternative to the walk rebuild (part D) and decide by the measured walk share at that rung, not before.
2. **Try the key alias before evaluation (new, larger than the memo): a once-per-run test of «keys with the same result in every lot are one key»** on the run tables (`gt.rs`), the configs mapped to a class, the class evaluated once, its record copied to the duplicates (every variant's record still goes to the dump and the null). Ceiling ×1.37 (E), ×1.5 (ER) on the evaluation CPU, «модель»; the test is exact on this data and costs a comparison of per-lot columns per key. The first step: count, per key of the run tables, how many keys are equal to another in all lots (no engine change; the E result says the `a` trail keys under `rr = 2, 3` are).
3. **If the walk memo is built anyway:** a per-block table (1–10 MB, 36–42 % hits, no concurrency) with the K1 hash folded into `flush_tile`; the shared table only with the packed trade list and a check that ER's 317 MB is acceptable (583 MB with the 32-B `Tr`). The hit test is the margin box — the 0 mismatches over 840 000 hits show it is exact.
4. **Try prefix sharing of walks** (a trie over the read rows) for the remainder: not counted here.

## Reproduction

`tools/p42/tk1108/walk_repeats_run.sh` (apply `walk_repeats.patch` to a copy of the tree, build with `--features walkrep`, three plain and three instrumented runs of each spec under the engine lock), then `python3 -I tools/p42/tk1108/walk_repeats.py --dirs <3 record dirs> --np-all 2 --blk 108 --axes s=8,t_low=4,t_high=3,a=3,rr=3,n_tp=2,rf=3 --plain-json … --wr-json … --out an_e.json` (ER: `--blk 512 --axes xr=14,s=8,…`). Walls: the two builds 4 min each (srv, shared), the six runs of E 25 s, of ER 2 min, the analysis under a minute each.
