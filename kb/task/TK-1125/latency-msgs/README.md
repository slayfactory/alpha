# TK-1125 latency 6 / 4 / 3 / 2 ms on `ctrl-live` and the order messages against Binance USD-M (executor, 19.12.2026)

Owner words: «титровать до 2 мс»; «лимиток сколько угодно много»; «ага в целом ускоряйся». Registered: Chronicle PS-1422, `kb/task/TK-1125/latency-msgs-prereg.md` v3 (critic FIX applied twice; commit link 42c86f5fc). Run strictly by the registered rules; every deviation is in § Deviations. A count over stored and re-run rows, to be read by the critic before it is called settled (no critic record yet: «моё рассуждение, не вердикт»).

## Result

- **H1 (latency count statement): not finished at this commit** — the entries of both months at 6 / 4 / 3 / 2 ms are run and the stored-fills gate is being read; the count tables follow in the next commit.
- **H2 (messages), at the registered definition (V = place + amend, single calls; a cancel is not counted; per account): `ca` (month A) OVER on both counters, `cb` (month B) OVER on both counters.** In every one of the 16 parts the account's busiest 10 seconds exceeds 300 (A 319–378, B 354–398) and the busiest 60 seconds exceeds 1 200 (A 1 405–1 593, B 1 515–2 013): k = 8 of 8 per layer on V10 and on V60 (`data/h2/{A,B}/reading.csv`). One caveat that changes the reading: the minutes that are over are few — 0–7 calendar minutes of 42 400–42 600 active minutes in A, 1–3 of 36 300–36 700 in B (≤ 0.02 %), and calendar 10-s buckets over 300: 0–2 of ~160 000 in A, 2–7 of ~120 000 in B. The registered label counts the rolling peak, so it reads OVER; how often the venue would refuse is the calendar count, a few minutes a month.
- `d4`, `b1`, `rwb`: **NOT-COUNTED: the stop orders' place / amend seconds and the ladder-off intervals are not in the walker rows** (`rows.f64` carries the dropped fills `how` = −1 and exit times only), so neither a count nor a bound can be derived; an upper bound (`ca` flow + the stop flow) is ≥ `ca`, which is already OVER, so it would add nothing. They stay out of the thesis count.
- Where the peak comes from: amends of resting rungs (re-pegs), not new orders: the peak minute holds 973–1 127 amends of 1 405–1 593 messages in A and 1 253–1 824 of 1 515–2 013 in B; three coins carry about 90 % of B's peak minute (`BULLAUSDT`, `AKEUSDT`, `BRUSDT`, 23–39 % each) at **20.09.2026 10:31–10:32 UTC in all 8 B parts**; A's peak minute is **23.10.2026 19:21–19:24 UTC in 6 of 8 parts** (`AGTUSDT`, `IRYSUSDT`, `QUSDT`, `ARIAUSDT`). No single coin is over alone (largest single-coin V60: 1 009, `QUSDT`, B r3-ph250; range over the 16 parts 585–1 009).
- Batching (up to 5 orders a call) fixes the minute counter but not the 10-s one: V60 batched peaks 312–421 (A parts) and 343–523 (B parts) are under 1 200 (pairs ≤ 839), V10 batched is 360–455 (A) and 390–490 (B) over 300, because a batch call weighs 5 on the 10-s counter whatever its size (prereg § 6, [c15]; the pages that say so are quoted there).
- The unfilled-ratio columns do not bind at the thresholds that could be read: the most orders placed in one 10-minute bucket on one coin is 1 731 (< the 5 000 floor of the search summary); the buckets at or above 1 000 are 1–36 per part (r3 bases 26–36, r2 bases 1–4); thresholds «not confirmed» (prereg § 6).
- One exit order per position (`onepos`, branch `t3/tk1125-wick-one-position`, landed; `kb/task/TK-1125/one-position/README.md`): the exit flow alone falls from 1 641 851 to 782 777 messages (−52.3 %) over the 16 parts and its peak V60 from 1 078 to 239 (peak V10 180 → 40), same money to the cent. **The total, entries + exits, under `onepos`: не посчитано** — this trace books per-fill exits; the `onepos` count there covers the exit flow only (the entry flow, 95–97 % of V in every part, is unchanged), and a total needs the exit flow of this trace replaced, which is new code not written here.
- Speed: month B stage wall 1 640 s, almost all of it waiting for the engine lock held by another chain (the same stage took 46.0 s in the first run, base); month A 42.8 s (first run 120.4 s); both 8 threads.

## What was run

- Binaries (srv, built from this branch): `alpha-wick` md5 `8198a4cb58214e8bb5c385fc36f15b24`, `alpha-wickentry` md5 `2154d4b1…` (`/data/tk1125/latency-msgs/bin/`). Tests (srv, release): `wickentry` 43 passed, 0 failed (the one failure of the previous executor — the lat 3 test of the delay, reworked in 3c8aa6c92 — passes); `wickwalk` 77 passed; clippy `-D warnings` rc 0.
- H2: `tools/p42/tk1125/run_latency_msgs.sh msgsB`, `msgsA`, `gate` in one `systemd-run` unit (`MemoryMax 40G`, 8 threads, engine lock). **Gate: traced fills equal the stored fills 16 of 16** (A against `wick-entries/out7`, B against the R7 stored fills, the `cap` column ignored), `entry_second_unwanted` = 0 in both months. The B run cuts the messages at the month end (`--cut-end`, entries and messages at or after 14.10.2026 00:00 UTC are dropped, 30 fills cut); the first run's 31 shared columns × 12 rows × 2 months are bit-equal to this re-run (0 differences), so the cut changed none of the account-level numbers.
- Trace model, limits and the venue's units: prereg § 6 (quoted from the venue's pages read 19.12.2026). The order counters are per account («The order rate limit is counted against each account»); the request weight (2 400 a minute, cancels weigh 1) is per IP; a sub-account is not mentioned in the pages read («not read»).

## H2 tables (month A = `ca`, month B = `cb`)

Per-fill exits as `ctrl-live` sends them, entry ladder included; every number is an account-level count from `data/h2/{A,B}/account.csv` and `coins.csv` (`tools/p42/tk1125/latency_msgs_tables.py`). No average is taken; the 8 parts are alternatives (2 bases × 4 phases), so each is a row.

#### Layer `ca` (`ctrl-live`, month A): account level, V = place + amend (single calls), per part

Unit: messages (counts). Limits: 300 per 10 s, 1 200 per minute. Peak = busiest rolling window of the part, end time UTC. «mix / sym» = the batched bounds (batch calls of up to 5; mixed over the account, per coin).

| part | V10 peak (end) | V60 peak (end) | peak minute: places / amends / cancels | minutes over 1 200 of active | 10-s buckets over 300 of active | cancel weight peak (of 2 400) | V10 batched mix / sym | V60 batched mix / sym |
|---|---|---|---|---|---|---|---|---|
| r3-ph0 | 340 (10-15T12:30) | 1502 (10-23T19:24) | 433 / 1069 / 415 | 5 of 42618 | 1 of 170134 | 712 | 370 / 435 | 343 / 407 |
| r2-ph0 | 342 (10-15T12:30) | 1405 (10-27T00:32) | 344 / 1061 / 326 | 0 of 42428 | 0 of 157864 | 608 | 375 / 430 | 327 / 357 |
| r3-ph250 | 356 (10-23T19:21) | 1585 (10-23T19:21) | 459 / 1126 / 443 | 6 of 42613 | 2 of 169960 | 709 | 395 / 430 | 358 / 405 |
| r2-ph250 | 319 (10-15T12:30) | 1450 (10-27T00:32) | 323 / 1127 / 305 | 0 of 42415 | 0 of 157704 | 616 | 360 / 430 | 333 / 357 |
| r3-ph500 | 378 (10-23T19:21) | 1593 (10-23T19:21) | 513 / 1080 / 486 | 6 of 42623 | 2 of 169961 | 655 | 415 / 440 | 358 / 414 |
| r2-ph500 | 336 (10-23T19:21) | 1405 (10-23T19:21) | 432 / 973 / 410 | 0 of 42420 | 1 of 157655 | 526 | 360 / 405 | 312 / 366 |
| r3-ph750 | 374 (10-23T19:21) | 1563 (10-23T19:21) | 511 / 1052 / 482 | 7 of 42634 | 2 of 169889 | 765 | 420 / 455 | 354 / 421 |
| r2-ph750 | 347 (10-23T19:23) | 1470 (10-23T19:21) | 439 / 1031 / 436 | 0 of 42421 | 2 of 157601 | 638 | 380 / 455 | 334 / 398 |

Both bases on one account at one phase (pair rows, r3 + r2 flows added second by second), month A:

| pair | V10 peak | V60 peak | minutes over 1 200 of active | 10-s buckets over 300 of active |
|---|---|---|---|---|
| r3-ph0+r2-ph0 | 682 | 2876 | 72 of 42619 | 145 of 170198 |
| r3-ph250+r2-ph250 | 669 | 2962 | 61 of 42613 | 138 of 169992 |
| r3-ph500+r2-ph500 | 714 | 2992 | 64 of 42623 | 140 of 170011 |
| r3-ph750+r2-ph750 | 717 | 3032 | 64 of 42634 | 155 of 169923 |

Who carries the peak minute, per part (five coins with the largest share of the account's peak minute; the largest single coin's own peak, for scale), month A:

| part | top coins, share of the peak minute | largest single coin: V60 / V10 |
|---|---|---|
| r3-ph0 | IRYSUSDT 29 %, QUSDT 26 %, AGTUSDT 17 %, ARIAUSDT 15 % | QUSDT 784 / 175 |
| r2-ph0 | QUSDT 52 %, BULLAUSDT 35 %, AINUSDT 13 %, 1000RATSUSDT 0 % | QUSDT 746 / 175 |
| r3-ph250 | AGTUSDT 35 %, QUSDT 25 %, IRYSUSDT 19 %, ARIAUSDT 8 % | QUSDT 730 / 166 |
| r2-ph250 | QUSDT 52 %, BULLAUSDT 35 %, AINUSDT 14 %, 1000RATSUSDT 0 % | QUSDT 758 / 174 |
| r3-ph500 | AGTUSDT 30 %, QUSDT 27 %, IRYSUSDT 22 %, ARIAUSDT 9 % | QUSDT 783 / 175 |
| r2-ph500 | AGTUSDT 33 %, IRYSUSDT 23 %, QUSDT 20 %, ARIAUSDT 12 % | QUSDT 748 / 175 |
| r3-ph750 | AGTUSDT 31 %, QUSDT 28 %, IRYSUSDT 20 %, ARIAUSDT 8 % | QUSDT 802 / 175 |
| r2-ph750 | AGTUSDT 34 %, IRYSUSDT 24 %, QUSDT 19 %, ARIAUSDT 10 % | QUSDT 766 / 175 |

#### Layer `cb` (`ctrl-live`, month B): account level, V = place + amend (single calls), per part

Unit: messages (counts). Limits: 300 per 10 s, 1 200 per minute. Peak = busiest rolling window of the part, end time UTC. «mix / sym» = the batched bounds (batch calls of up to 5; mixed over the account, per coin).

| part | V10 peak (end) | V60 peak (end) | peak minute: places / amends / cancels | minutes over 1 200 of active | 10-s buckets over 300 of active | cancel weight peak (of 2 400) | V10 batched mix / sym | V60 batched mix / sym |
|---|---|---|---|---|---|---|---|---|
| r3-ph0 | 385 (09-20T10:31) | 2013 (09-20T10:32) | 189 / 1824 / 143 | 3 of 36670 | 7 of 127383 | 642 | 420 / 485 | 441 / 523 |
| r2-ph0 | 377 (09-20T10:31) | 1590 (09-20T10:31) | 260 / 1330 / 212 | 2 of 36329 | 2 of 116785 | 433 | 420 / 475 | 352 / 410 |
| r3-ph250 | 374 (09-20T10:31) | 1905 (09-20T10:32) | 194 / 1711 / 144 | 3 of 36626 | 5 of 127088 | 623 | 405 / 430 | 422 / 454 |
| r2-ph250 | 354 (09-20T10:31) | 1581 (09-20T10:31) | 224 / 1357 / 216 | 1 of 36282 | 3 of 116498 | 430 | 390 / 410 | 355 / 378 |
| r3-ph500 | 398 (09-20T10:31) | 1979 (09-20T10:32) | 189 / 1790 / 138 | 3 of 36632 | 5 of 126785 | 614 | 440 / 490 | 437 / 519 |
| r2-ph500 | 388 (09-20T10:31) | 1582 (09-20T10:31) | 239 / 1343 / 194 | 1 of 36271 | 2 of 116177 | 445 | 430 / 475 | 360 / 422 |
| r3-ph750 | 384 (09-20T10:31) | 1925 (09-20T10:32) | 204 / 1721 / 154 | 3 of 36687 | 4 of 127045 | 626 | 420 / 475 | 425 / 512 |
| r2-ph750 | 370 (09-20T10:31) | 1515 (09-20T10:31) | 262 / 1253 / 217 | 1 of 36338 | 2 of 116355 | 391 | 405 / 455 | 343 / 406 |

Both bases on one account at one phase (pair rows, r3 + r2 flows added second by second), month B:

| pair | V10 peak | V60 peak | minutes over 1 200 of active | 10-s buckets over 300 of active |
|---|---|---|---|---|
| r3-ph0+r2-ph0 | 762 | 3569 | 22 of 36670 | 44 of 127439 |
| r3-ph250+r2-ph250 | 709 | 3434 | 29 of 36626 | 67 of 127121 |
| r3-ph500+r2-ph500 | 781 | 3505 | 20 of 36634 | 64 of 126856 |
| r3-ph750+r2-ph750 | 754 | 3392 | 24 of 36687 | 58 of 127097 |

Who carries the peak minute, per part (five coins with the largest share of the account's peak minute; the largest single coin's own peak, for scale), month B:

| part | top coins, share of the peak minute | largest single coin: V60 / V10 |
|---|---|---|
| r3-ph0 | BULLAUSDT 35 %, AKEUSDT 28 %, BRUSDT 27 %, MUSDT 9 % | LUMIAUSDT 712 / 170 |
| r2-ph0 | AKEUSDT 37 %, BULLAUSDT 30 %, BRUSDT 25 %, MUSDT 8 % | QUSDT 698 / 170 |
| r3-ph250 | BULLAUSDT 36 %, AKEUSDT 30 %, BRUSDT 27 %, MUSDT 8 % | QUSDT 1009 / 192 |
| r2-ph250 | AKEUSDT 39 %, BULLAUSDT 29 %, BRUSDT 24 %, MUSDT 9 % | QUSDT 935 / 191 |
| r3-ph500 | BULLAUSDT 36 %, AKEUSDT 29 %, BRUSDT 25 %, MUSDT 10 % | BULLAUSDT 719 / 162 |
| r2-ph500 | AKEUSDT 36 %, BULLAUSDT 31 %, BRUSDT 23 %, MUSDT 10 % | BULLAUSDT 585 / 162 |
| r3-ph750 | BULLAUSDT 35 %, AKEUSDT 29 %, BRUSDT 26 %, MUSDT 10 % | QUSDT 712 / 164 |
| r2-ph750 | AKEUSDT 36 %, BULLAUSDT 31 %, BRUSDT 24 %, MUSDT 9 % | QUSDT 757 / 166 |

## H1 — latency (count statement)

H1 runs on srv (unit `tk1125-lath1`): entries, gate, walks, then `alpha-wick latency`; the count tables and the LAT-COUNT label follow here.

## Deviations

- The stored A reference of the equality gate is `wick-entries/out7` (the prereg named `wickwalk/in`, an older format); the gate compares the common columns, byte for byte.
- Overlapping windows of one coin are summed (`dup_ms` = 0 in all 16 parts); the R0 gate acts at the fill (not as a mask each second); a cancel is not counted against the order counters (read from the absence of a line in the cancel page; the New Order page and the support page of the unfilled-order rules could not be read; UFR / GCR thresholds not confirmed): V, C1 and C2 bracket it (`account.csv` carries `c1_peak60`, `c2_peak60`).
- `trace.csv` counts the fills before the month cut (B r3-ph0 1 110 vs 1 108 stored rows); the messages are cut at the month end.
- The re-run of month A was not requested («Keep A»); it ran on the same binary for the new columns (peak-minute classes, `reading.csv`) and equals the first run on every shared column.
- Account split over several accounts: asked and then withdrawn by the owner («нахуя тебе делать раскладку по аккаунтам на этапе бектеста?»); nothing of it was written, run or committed.

## Next

1. H1 count tables and LAT-COUNT (in progress). 2. Chronicle result entry and gates after H1. 3. Critic reads the README (TP / FP / TN / FN cells of prereg § 11).
