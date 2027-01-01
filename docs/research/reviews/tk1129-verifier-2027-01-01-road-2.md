# TK-1129, verifier: the road's second pass (`t3/tk1129-road-2` over `e9071cd5c`)

**LAND `t3/tk1129-road-2` @ `5ab58b22e15a1531c622601290a5448ccf9fa718`, on green GC + Quality.** I found no print lost, taken twice or judged otherwise because of the change. Two limits on what it is worth:
- Over today's master the gain deep in a burst of 500 is 8 - 24 % (executor: 19 % on the 100th print, 8 % on the 500th; mine: 17 and 24 %), and nothing on its first print. The card's «278 → 138» is the FIRST pass, landed already.
- Without `--spin`, as the bot runs in Tokyo today, both builds are 1.3 - 2.2 times slower, and the gain deep in a burst is 7 - 11 % (§ 3).

It does not merge by itself, neither into `t3/tk1129-drill-mode` nor into master `8069c38aa`: one line of `road.rs`, given in § 4. The joined head is a new SHA: it needs its own green CI and a short look at that line.

- **Scope vs owner words:** «сократить вдвое микросеки»: both passes together do it for a burst's first print only (executor's table: 278 → 138 us). The 100th print, which the page takes for the real sends, went 321 → 219, a third less. «hft»: nothing was added beyond the road.
- **Speed first:** my timings ran on srv cores 5-7, in alternation with master, beside other children's builds (load 2.7 - 7.2). Everything else ran on the other cores.

Measured on srv unless marked «read» or «reckoned». No key, no request to the exchange. Probes: srv `/root/tk1129-verify-road2`.

## 1. Behaviour: the same, but for the order of two feeds after a jam
The core, the hands, the wire and the guard are not touched (read). What changed is how the prints reach them.

| check, head beside its merge base | amount | faults of the change |
|---|---|---|
| one connection: pieces, cuts, closes, alerts, new keys, dry prints between | 4 899 scripts, 232 267 messages, 219 000 dry prints | 0 |
| the requests it writes, 3 ciphers | 2.65 MB | 0 bytes differ |
| two feeds through the engine: lag, misses, cuts, coins swapped | 1 596 rounds, 2.48 M prints (master 1 672 and 2.61 M) | 0 |

- No print was taken twice and each coin stayed in order.
- One kind of loss exists on both builds: a print that one feed missed is not taken if the other brings it more than 4 096 ids of that coin later. One feed may now run about 5 000 prints ahead instead of 1 250 (reckoned), so the head comes nearer to it. I measured no difference.
- **Seen later than before, only after a jam.** A new print on the second feed waits for the heap on the first: 500 old prints 1.0 → 1.0 ms, 3 000 old 2.6 → 5.5 ms, 9 000 old 2.5 → 10.2 ms.
- The executor's order files of both days through a real connection (28.12 and 14.04: replay, dry, live) equal mine of the first pass, 6 of 6. I compared them and did not run the days again.

## 2. Unsafe, loops, memory, starving
- No new `unsafe`, no new thread, no allocation in the dry print (read). Each loop is bounded: 64 reads of 16 KB a connection a turn.
- The dry print costs about 2 - 4 us every 50 us for each idle feed.
- **The hands wait longer for their turn after a jam.** Orders that a print triggers still leave at once. Answers, and the stops that follow a fill, wait.

| longest wait of the hands, median (worst), ms | master | head | head with `READS = 16` |
|---|---|---|---|
| a burst of 500 | 0.22 | 0.07 | not measured |
| 20 000 prints waiting on each feed, 1.6 us a print | 9.7 (20) | 31.5 (44) | 10.3 |
| the same, 5 us a print | 15.0 (23) | 53.5 (65) | 14.9 |

The guard fires after 1 000 ms of silence, so it stays far off. **Repair, one number:** `READS` 64 → 16 in `engine.rs`. It gives master's bounds back, also for the late print of § 1 (2.6 ms). A burst of 500 is about 90 KB and still fits in one turn. It does not block the landing.

## 3. Timings
**The executor's table is honest, its summary is not.** `road-table.py` gives the page's numbers from the log. But the card's «against master» means `cc683640d`, before the first pass. Against today's master the second pass gives, by the same table (two feeds, median us): 1st 132 → 138, 100th 270 → 219, 500th 902 → 830.

My own runs: the merge base (it holds the first pass) beside the head, the same test, two feeds, in alternation. No block is left out.

| order on | with `--spin`: master → head, median us | rounds | without `--spin`: master → head | rounds |
|---|---|---|---|---|
| 1st of 500 | 136 → 142 | 10 | 214 → 198 | 10 |
| 25th of 50 | 232 → 224 | 3 | 297 → 303 | 3 |
| 100th of 500 | 353 → 292 | 4 | 516 → 479 | 3 |
| 500th of 500 | 970 → 738 | 4 | 1 784 → 1 596 | 3 |

- The 1st print was also timed in the 4 rounds of the other cases: 166 → 292 there. Slow blocks (median over 250 us) came 5 times of 14 on the head and once of 14 on master. In three of the five, master's blocks beside them were slow too, so I take it for the server's load. It is not proven: look at this row again in Tokyo.
- The tails (p99) move both ways, most of all without `--spin`, where the deciding thread waited 38 - 200 ms in all for its core.

- **Tokyo runs without `--spin`** (`kb/machine/tokyo.md`, line 40: shared cores, credits), and every timing of the branch is with it. `first-day.md` lines 3, 25 and 38 still say `--spin`. One of the two must be corrected before the first day.
- The dropped cut «the hands' turn every 10 us» was judged by lone prints. The executor's own log gives it 624 / 951 / 1 387 us on the 500th print, against 830 / 1 074 / 1 726 for the head. It is worth a second look.
- The page calls the 100th print of a burst the row that matters. By `road-before.txt` the median send has 24 and 13 prints in the ms before it, so the 25th of a burst of 50 is nearer. I added that case: no gain shown, in 3 rounds of wide spread.

## 4. The merge with `t3/tk1129-drill-mode` @ `c5b132d00`
One conflict, one `println!` in `bot/live/tests/road.rs`; everything else merges by itself. My joined tree is `6537b5f1423b3319f309ca381a15204585bd8dbc`. On srv its tests are green: net, hands, live (tapes, loopback, handover, drill, dry, day, join, full log). The line:

```rust
"joined, frame to the order's bytes written, us: p50 {:.1} p90 {:.0} p99 {:.0} max {:.0} (n {}, spin {spin}, HMAC {})",
at(50), at(90), at(99), at(100), took.len(), made_key::hmac()
```

The joined text must keep:
- from drill-mode and master: the word HMAC, `made_key::both` and `made_key::api_key()`;
- from road-2: p90, two feeds (`ROAD_CONNS`, `ROAD_AT`, `ROAD_GAP_US`) and the line «waited for the core».

`road-timings.sh` takes the first line only. After the merge that is Ed25519, while the live key is HMAC: take the HMAC line.

## 5. Faults in order of weight
1. All timings are with `--spin`, the machine in Tokyo runs without it, and two pages contradict each other (§ 3).
2. The card names the gain against a master before the first pass (§ 3).
3. `READS` 64 → 16 (§ 2).
4. `road-timings.sh` reads the Ed25519 line after the merge (§ 4).
5. The dropped «turn every 10 us» was judged on the wrong case (§ 3).
6. The window of 4 096 ids comes nearer: theory, nothing measured (§ 1).

None of them blocks the landing.

## 6. To be seen in Tokyo before the live bot takes this build
Decide first whether the live bot spins. Then run both builds side by side without money, in that mode, through at least one busy hour:
- `minutes-*.tsv`: `inside_p50 / p99 / p999 / max_us` and `own_p999 / own_max_us` not above the old build's;
- `again` near `prints`; `missing`, `filled_late` and `withheld` not above the old build's; `ring_lost` 0;
- the deciding thread's share of a core (7 % before) and the CPU credits not falling;
- no more «Silent» or «Lost» connections than before, and the guard quiet.
