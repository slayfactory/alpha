# TK-1129: five leads of the developers' chats (SRC-010 rows 3, 6, 10, 11, 12), 2.01.2027
Owner: «надо разобрать выяснить что нам может помочь хоть где то». Live files: srv `/root/bot-page/run/`, 1.01 - 2.01 04:08 UTC (the take and colour exit of § 1: 04:33), read only.
**Found: in one burst (2.01 00:13 UTC) the public feed was 0.5 - 0.6 s behind our own account stream; lots' losses come in runs in February - July only.**
## 1. Which exit and failure paths have run (code against records)
Live = the bot trading (1 - 2.01). Drill = drill or probe on the real exchange. Made = tests on the made exchange only.
| path | ran | record |
|---|---|---|
| entry post-only, cancelled after its 1 s life / refused (-5022) | live / drill | PLAY, JELLYJELLY / step (iv) |
| the bot's own limit sale at the stop's level | live | MAGMA, 1.01 14:08 |
| own stop on the exchange: placed, cancelled / triggered and filled | live / drill | `own-stops-`, `own-limit-000321`, `own-market-000427` |
| take (a plain limit); colour exit | live | MAGMA's second lot, 2.01 04:33 UTC, `rows-2027-01-02.tsv`: 2 coins `take`, 4 `market colour` |
| a stop not filled, then market / all lines silent | drill long (2.01 05:37), short not reached / made | `exit-drill/` / `live/tests/dry.rs`, `join.rs` |
| spare stop 10 % (close-all): placed and cancelled / fires | drill, live / drill short (3 ticks), long not reached | step (ix); `exit-drill/` |
| safety program sells a held lot | drill (2.01, a hand's lot) | `guard.log`: `Fired(Silence)`, `Flat` |
| restart with a lot open: sold by market / with lists failing | drill / made | `leave/rows-`, `market restart` |
| -2022, -4116 / -2021 | drill answered, handling made / live on a trigger dummy only | probe / COAI |
| -4130, -1021 and resend, -1008, 429, 418, lost reply, full disk | made | `hands/tests/tapes.rs`, `guard/tests` |
| one feed line lost and made again / both lines of orders or feed | live / made | `events-` / `join.rs`, `lines.rs` |

No listed path is without any test. **Run on the exchange 2.01 05:37 - 05:43 UTC** ([mechanics.md](mechanics.md), last section). Still open, the price did not come in 60 s: stop-unfilled short, spare-stop long. The three as listed before the run (cost of a run: model, fees on 5 - 20 $):
1. The safety program selling a held lot (all lots depend on it). Run: the table below, **the bot stopped first**: with the bot alive the bot itself sells what it did not buy (made exchange: 788 ms, 10 of 10). About 0.01 $ and 20 minutes without entries; no code.
2. A stop that is reached and not filled, then market (a gap in a storm). Run: a drill flag that puts the limit out of reach. About 0.02 $; a few lines in `drill/own.rs`.
3. The 10 % spare stop firing (the only cover of a dead machine). 10 % cannot be forced: a drill flag that lays the same close-all 3 ticks under. About 0.02 $.
### Path 1's run

With the bot alive the guard stays silent (it wants the strange coin in two reads a second apart): the bot says `Foreign` and
`Differs`, shuts entries and goes on. If the bot's questions are slow the guard may fire `Unknown` instead and sell **every**
position, the bot's lots too. Stopped, on the made exchange: `Fired(Silence)`, `Flat`, the hand's coin sold by the guard 7.9 s
after the buy, 2 of 2.

| step | do | must be seen |
|---|---|---|
| 0 | the exchange's page: no position, no order. With a lot open, wait | flat |
| 1 | as root `systemctl stop bot-live`; leave `bot-guard` running | `guard.log`: `guard: Fired(Silence)`, then `guard: Flat` |
| 2 | by hand, same sub-account: XRPUSDT, hedge mode, open LONG, **market**, 8.4 XRP ≈ 6 $ (0.7214 $ at 04:27 UTC; least order 5 $); no stop, no limit | the position stands |
| 3 | wait, touch nothing | gone within about 10 s; order history: SELL, LONG, market, the same quantity, client id `g<13 digits>-1`; a second `guard: Flat` (by the code); no `guard: Failing` |
| 4 | still there after 20 s: close it by hand | that is the finding; keep `guard.log` |
| 5 | [live.md](live.md), «The restart with the list», step 6 (stop `bot-guard`) and step 8 (start it with the mark cleared) | `guard: the mark is cleared` |
| 6 | start `bot-live` **once** with `--accept-trades-not-in-the-state-file` | no `NotOurs`, no `Foreign`; entries after 17 min 20 s |

- Without the flag in step 6 the start ends with `NotOurs` (the two XRP trades are newer than the state's mark). Take the flag
  out again after that start.
- XRP stands in the live «left out» list and the bot knows it. Not one of the five contracts with Chinese names: whether the
  guard's request can carry such a name is not checked.
- It does not run `Fired(Unknown)` on the exchange: with the bot alive that is reached only when the bot is slower than the guard.

## 2. Account stream against public prints (`tools/p42/tk1129/chat-private.sh`, needs `gawk`; srv has none)
Measured on the bot's clock, order events of trigger dummies and own stops against the public print of the same exchange ms.
| feed | pairs | account stream minus public print, ms |
|---|---|---|
| on time (median print delay < 10 ms) | 18 | -1.35 to +1.05, median -0.33 |
| late (24 - 630 ms) | 5 (3 orders, 2 moments) | -56 to -629: the stream first |

- 00:13 UTC 2.01: print delay p99 579 ms (`minutes-`), full line up to 1.1 s; socket wait stayed under 2.4 ms, so the prints arrived late. The stream told of our orders in 4 - 23 ms. Minutes with p99 > 100 ms: 6 of 698 on 1.01, 1 of 246 on 2.01.
- The stream's `NEW` also beat the order's own reply by 1 - 13 ms (13 algo orders). **Our fills against the public trade: not measured.** No live record keeps the ns a fill was heard (one lot filled, rows keep ms).
- **Which exits wait for the slower one:** the colour exit and the bot's own sale at the level act on public prints only. The own stop triggers at the exchange, and the stream's `Triggered` starts its wait (`bot/src/exits.rs`); the take follows the fill's news. Next: write the heard ns of every fill into the record; count late-feed minutes with a lot open as days add up. The stream carries no price of others, so a late feed has no other source here.
## 3. A periodic stall of the Tokyo machine (`chat-stall.sh`)
Test: how often a second of the minute (a minute of the hour) is in the worst 1 % (5 %) against all, binomial, 60 tries, so z > 3.3 (p < 0.0008).
- Minute of the hour (944 minutes, `inside_p99`, `inside_max`): nothing; smallest p 0.007.
- Second 00: socket wait maximum in the worst 1 % 14 times of 492 against 5 (z 4.1). Prints there are double (z 7.3), but at 1 500 - 5 000 prints the median maximum is still 925 against 480 µs; p99 of it is the same (3.9 / 3.7 ms).
- No other second stands out. `inside` worst exists by minute only, so not tested by second. 02:41: no step (414 against 460 µs, median of each second's worst). 03:50: 377 → 666 µs in the 18 minutes after, at equal prints; 5-minute bins range 330 - 1 022, so not read as a step. Neither stop made the wait smaller.
- Next: nothing to do for a host timer. Second 00 is the market's minute-open burst or our own minute work (guess); ≈ 0.4 ms on one second a minute.
## 4. Do bad lots come in runs (`alpha-rows --runs`, `chat-runs.sh`)
Door 4 / 11 ms, engine's exits, one deposit a span with the launch brake (its $ equal `money-by-ms.md`: 3 096 | 6 368, 738 | 880). A loss counts once closed before the next lot's fill. % ± error by day. Backtest.
| chance a lot loses | v4 Feb - Jul | C Feb - Jul | v4 Oct - 18 Dec | C Oct - 18 Dec |
|---|---|---|---|---|
| any lot | 40.1 ± 1.6 | 35.4 ± 1.1 | 44.3 ± 2.6 | 47.6 ± 2.0 |
| after 1 loss | 41.8 ± 2.5 | 38.2 ± 1.7 | 43.2 ± 3.8 | 47.0 ± 2.9 |
| after 2 | 44.9 ± 4.1 | 40.2 ± 2.6 | 48.6 ± 5.7 | 46.8 ± 3.9 |
| after 3 | 51.4 ± 5.9 | 44.8 ± 4.0 | 45.6 ± 7.7 | 47.1 ± 5.5 |
| after 4 | 59.4 ± 7.0 | 50.6 ± 4.9 | 42.7 ± 12.5 | 52.1 ± 7.8 |
| a loss closed in the last hour / none | 46.2 / 37.5 | 38.1 / 33.9 | 37.5 / 46.7 | 47.7 / 47.5 |

Pause of 1 h after k losses in a row: $ | largest fall $ (mean of the grids, lots removed, the deposit not dealt anew; the pause
acts at the fill here, while a live bot decides at the send).
| k | v4 Feb - Jul | C Feb - Jul | v4 Oct - 18 Dec | C Oct - 18 Dec |
|---|---|---|---|---|
| none | 3096 \| 36 | 6368 \| 38 | 738 \| 40 | 880 \| 39 |
| 1 | 2402 \| 37 | 4420 \| 47 | 450 \| 50 | 491 \| 34 |
| 2 | 2745 \| 36 | 5509 \| 39 | 534 \| 37 | 668 \| 47 |
| 3 | 3020 \| 36 | 6180 \| 27 | 663 \| 37 | 712 \| 43 |
| 4 | 3086 \| 36 | 6308 \| 32 | 711 \| 38 | 739 \| 39 |

- Runs show in February - July, not in October - December. **A pause always costs $; the fall moves both ways.** Nothing chosen. Next: nothing to do; the money brake stays.
## 5. Minute of the hour and hour of the day (same lots, UTC; rows `chat-checks/*.tsv`)
$ a lot ± error by day | won %:
| minute | v4 Feb - Jul | C Feb - Jul | v4 Oct - 18 Dec | C Oct - 18 Dec |
|---|---|---|---|---|
| 00 - 04 | 1.46 ± 0.48 \| 52 | 2.01 ± 0.29 \| 63 | 1.05 ± 0.80 \| 54 | 1.57 ± 0.62 \| 53 |
| 05 - 54 | 2.58 ± 0.22 \| 61 | 2.35 ± 0.13 \| 65 | 2.10 ± 0.38 \| 56 | 1.51 ± 0.29 \| 52 |
| 55 - 59 | 2.36 ± 0.61 \| 64 | 2.37 ± 0.41 \| 66 | 2.71 ± 1.20 \| 60 | 1.04 ± 0.78 \| 57 |

- Version 4 earns about half a lot in the first 5 minutes of the hour, both spans (-1.1 $, about 2 and 1.2 errors); C does not. Every cell still earns, so cutting them would lose $.
- Hour of the day: no hour loses in both spans. C's negative hours of October - December (05, 13, 18) earn 1.8 - 3.1 $ a lot in February - July.
- H-200 (pumps, «не работает») and H-477 («не ясно»): nothing here moves them. Next: nothing to do. Not read: August, September, days after 18 December. Row 12's 2.5 bps in the last 3 minutes is another object (their price), not tested.
