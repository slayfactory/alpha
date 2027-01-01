# TK-1125 / TK-1129 verifier: two text branches, 1.01.2027

- RETURN t3/tk1125-new-variant-text 11b9ea34a07b8952405e2b8d314949919c156ff1: every number holds; two of the three statements asked for are missing in C's section.
- RETURN t3/tk1129-tokyo-next 9da471100c8eb09391ae3a19b4f5d75ca4433bdb: GC is red by the branch's own edit, and one conflict with `t3/tk1129-queues`.

Scope vs owner words: «перепроверь спеку» -> C's section and its numbers; «3 - да мощности пока не наращиваем…» and «давай лучше проблный деньб на минимальный объем» -> the quotes and the page; no more.
Speed first: reading; one re-run of the critic's replay over the stored 4 ms tables, 8 cases in parallel, 5 s.

## 1. `t3/tk1125-new-variant-text` @ 11b9ea34a (GC and Quality green on this head)

- F1 - F5 are in; F6 is in but for the 2025 table, which has no row of B. F7 (a blind rebuild before any order of C) is not in.
- Year, against `rows/held/year.tsv`: C 7.27 / 1.85 / 11 910.2 / 5 432.8 lots, version 4 7.17 / 2.01 / 7 158.0 / 2 612.5. The split by its month rows: 9 393 | 2 517 and 5 088 | 2 070 (x 1.85, x 1.22; the critic's x 1.21 was a rounding).
- B 12 622, the 3 / 6 ms and market rows, the six rows of origins, 550 lots, 5 399 $, 534 orders, +1 984 $: equal to the critic's record. B 12 442 and C 11 731: equal to `room-left.md`.
- 10.08 | 14.19 % (ROBOUSDT let in beside the full room) had no stored source: my re-run gives 10.08 | 14.19, worst lots -36.2 | -57.5 $. 9.34 | 13.21 is the critic's only, as the text says.
- The branch is not text only: `bot/replay/src/sticks.rs` (a count over a log, no order, no hot path). Read, no finding.

**Missing:** «a candidate, not the first robot» stands there, but not that C has no order code, nor that the owner has not chosen it (only the card and `launch.md` say so).

Replace in `kb/task/TK-1125/spec.md`, section C, end of «Figures (backtest)», the sentence `Version 4 stays the first robot.` by:

```
**The bot trades version 4. C has no order code yet:** the bot only notes the 3 - 5 % sticks it sees (`Note::Stick`, `bot/src/main_loop.rs:740`); the 300 $ ceiling, the 40 ms cancel, the shared room and the refusal are not written. **C is not chosen by the owner:** whether it joins is his word, none is given (`launch.md`, «Ladder»). Before any order of C: a blind rebuild from this section alone (critic, F7).
```

In the table «2025», after the row of C (`double-2025/result.md`, F6):

```
| B (registered; too few to judge) | 10.17 | 1.76 | 3 007 | 13.0 |
```

## 2. `t3/tk1129-tokyo-next` @ 9da471100

**Red:** GC, job «GC (bot/live, bot/net, bot/hands, bot/guard)», `bot/live/tests/day.rs:155`: «the page has no «--dir live»». Step 8 of `first-day.md` now says `--dir run/live`. Red since 57d4b87d4, master is green. Replace the end of step 8 by:

```
then the command of 7 with `--dir live` (on the small machine `--dir run/live` and without `--spin`).
```

**Quotes:** all four are verbatim against the thread's messages. Two hours are off, in `В-408.md`:

```
## GO the same day, ≈ 15:12 (GMT+4)
## No larger machine for now, the same day, ≈ 16:51 (GMT+4)
```

(messages of 11:11:52 and 12:50:41 UTC).

**Secrets:** none in the diff: no key, no content of a key file.

**The live start:** `live.md` says nothing of it on master or on the eight TK-1129 branches I searched, so I held the page against the run's own logs (the copy on srv). Equal: 12:20:34 UTC, build c5b132d00, 1 040 s of warm-up, the drill's steps on a5d746674, a close of 3.97 $, the left long sold 0.58 s after the start. 100.88 $ stands only in the coordinator's thread. The size and `max_out_usd` are not in the logs; the one trade so far is 5 MAGMAUSDT at 3.336 $ = 16.7 $.

**Two facts to repair** in `first-day.md`, «The trial day's start»:

- Not all 515 trade: 510 have a step of the day before (`with_step: 510`, `not_traded: 323` of 833). The five without one are those with Chinese names, which the program itself calls «NOT TRADED» at the start.
- The `Mode` alarm is `Coin(73)` = BTCDOMUSDT (row 74 of the run's `ticks-2027-01-01.tsv`), by the exchange's `exchangeInfo` an INDEX, not a share; it came again at 13:20:34 UTC.

Replace `all coins,` and the sentence on the alarm by:

```
all coins of ours but the five with Chinese names, which the requests cannot carry (510 of 515),
One `Mode` alarm at the start and again an hour later is BTCDOMUSDT (an index), not a coin of ours.
```

`В-408.md` names `TK-1129/page.md`, which is on `t3/tk1129-page` only: a dead pointer until that branch lands.

## 3. Merges (`git merge-tree`, in the order evening, road-2, queues, text, tokyo-next on 6e2b9585e)

All clean but the last: `kb/task/TK-1129.md`, «Next», item 5 (tokyo-next) against items 5 - 6 (queues). Keep tokyo-next's item 5 and queues' item 6:

```
5. The owner's words for step (b) are given (В-408): machine, key, 101 $ on the account, 20 $ orders on all coins. Larger sizes need their own word.
6. The queues that widen the round trip (`t3/tk1129-queues`, [queues.md](TK-1129/queues.md), counted): next — price lines on two addresses, `tcp_rmem`, the per-line log; the split probe decides splitting; verifier before landing.
```

## Not checked

The critic's stressed rows (3 / 6 ms, market, neighbours) were compared with its record, not run again; the account itself was not asked.
