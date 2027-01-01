# TK-1129: the bot's own road, from the print's receive stamp to the order's write (В-407, 1.01.2027)

## The split before the cuts (commit 87b36c076; srv, loopback, spinning thread, n 1 000, load 5: under load; µs p50 / p99, measured)

- stamp → read 12.3 / 45 · record opened 1.5 / 4.3 · WebSocket + JSON 1.1 / 2.9 · core 1.4 / 4.3
- hands' checks + order text 7.7 / 31 · frame + seal 3.2 / 6.4 · write syscall 29 / 132 · **whole 59 / 177**
- Loopback's own receiving side, inside the write, no network card has it: ≈ 23 µs (write 38.5 → 15.5 with it moved to another CPU).

The split above and the dropped cuts below were read **under load**; the table below on a quiet server. Also measured: one turn of the spinning thread 5.0 µs (6.2 with a warm-up in every turn); a read of a socket with nothing
0.63 µs, one `poll` of five 0.90 µs. Tools: `bot/live/tests/road.rs` (`--features probe` = stages; `ROAD_BURST`, `ROAD_AT`),
`bot/live/tests/cost.rs`.

## Before and after, by stage (1.01.2027 04:43 - 04:57 UTC, quiet server, the same build flags, alternated, measured)

"Before" = the head with the connection, WebSocket and record files of 87b36c076. µs, p50 / p99 / p99.9, the median of 3
rounds; lone: 1 000 prints a round, load 0.5 - 4.5; bursts of 500: 200 a round, load 4.2 - 6.6 (other work had started).

| stage, a lone print | before | after |
|---|---|---|
| stamp → read | 18.5 / 55 / 178 | 17.9 / 57 / 191 |
| record opened | 1.5 / 4.3 / 23 | 1.2 / 3.5 / 13 |
| WebSocket + JSON | 1.0 / 3.4 / 17 | 1.0 / 2.9 / 16 |
| core | 1.5 / 4.7 / 15 | 1.5 / 4.4 / 17 |
| hands' checks + order text | 5.6 / 17 / 28 | 5.6 / 18 / 140 |
| frame + seal | 3.5 / 7.3 / 23 | **0.92 / 2.6 / 4.0** |
| write syscall (loopback's receive inside) | 28 / 69 / 128 | 28 / 65 / 139 |
| **whole: stamp → written** | 62 / 130 / 326 | **57 / 135 / 370** |
| ours: read → write asked | 13.5 / 33 / 104 | **10.1 / 30 / 158** |

| whole: stamp → written, burst of 500 | before | after |
|---|---|---|
| the order on the 1st print | 430 / 877 / 899 | **233 / 498 / 628** |
| on the 100th | 452 / 996 / 1 055 | **263 / 646 / 745** |
| on the 500th (last) | 873 / 2 149 / 2 445 | 870 / 2 375 / 2 518 |

- **The first aim, 29 / 53 µs, is not met.** A lone print is ≈ 57 µs at the middle; ≈ 45 of it is the kernel's receive and
  send (loopback's own ≈ 23 µs inside), so the honest base without loopback is ≈ 34 µs, of which ≈ 10 µs is ours.
- These lone figures are for a print every 0.25 ms. After silence the road is longer (verifier, whole / ours at p50):
  0.25 ms 47 / 9, 2 ms 73 / 15, 10 ms 92 / 29; on 28.12 a print of any coin came every 1.7 ms on average.
- With the hands' branch merged (`t3/tk1129-full` @ fdd93a231), lone, load 4.5 - 8.5: whole 56.7 → 57.4, hands 5.6 → 5.4: unchanged.
- The tail (p99, p99.9) did not move over the noise: it is the kernel's and the shared machine's.
- Nothing stands before the 1st print of a burst: its ≈ 175 µs over a lone one are cold memory and one large read (record 16,
  JSON 29, core 37, hands 18 µs against 1.2, 1.0, 1.5, 5.6). The 100th adds ≈ 30, the 500th ≈ 640 over the 100th: the
  reading and judging of the prints before it.
- The 500th row above is **one feed**. With two, as the program runs, it got slower: 914 → 1 023 µs (verifier, 10 of 12
  pairs); the second pass below.

## Second pass (1.01.2027, `t3/tk1129-road-2`)

**Before a real send there is no silence.** Stored prints of all coins, the 27 sends of 28.12 and 41 of 14.04, exchange ms
(`road-before.txt`): the print before the triggering ms came 1 ms earlier at the median, 2 ms at p90 (most 11); in that
1 ms stood 24 / 13 prints (p90 147 / 93), and 26 / 12 others shared the trigger's ms (their order beside it is not stored).
So the row that matters is **the 100th print of a burst**, not the lone one and not the last.

**Whole road, kernel stamp → order written, µs p50 / p90 / p99** (srv, cores 5-7 of its own, variants in alternation, the
median of 3 rounds; `road-timings.sh`, `road-timings.log`, `road-table.py`; bursts of 500, 100 orders a block; master without the marks):

| case | master cc683640d | last pass bbb93d036 | head |
|---|---|---|---|
| two feeds, order on the 1st | 278 / 346 / 581 | 132 / 194 / 259 | **138 / 185 / 288** |
| two feeds, on the 100th | 321 / 512 / 825 | 270 / 410 / 665 | **219 / 325 / 520** |
| two feeds, on the 500th | 981 / 1 431 / 2 006 | 902 / 1 401 / 2 185 | **830 / 1 074 / 1 726** |
| one feed, on the 1st | 443 / 754 / 1 155 | 137 / 192 / 363 | **91 / 133 / 202** |
| one feed, on the 100th | 397 / 533 / 929 | 232 / 324 / 405 | 241 / 310 / 463 |
| one feed, on the 500th | 800 / 1 111 / 1 734 | 731 / 1 112 / 2 040 | 753 / 1 067 / 1 968 |
| one feed, a lone print every 0.25 ms | 62 / 95 / 196 | 61 / 89 / 121 (the run above) | **59 / 108 / 248** |
| one feed, a lone print every 2 ms | 85 / 124 / 184 | 81 / 116 / 157 | **79 / 116 / 207** |
| one feed, a lone print every 10 ms | 129 / 180 / 245 | 118 / 163 / 221 | **105 / 150 / 188** |

In the three rounds, blocks whose deciding thread waited more than 30 ms for its core are left out (3). The 0.25 ms figures
of master and head are six more rounds with marks in both, all kept (`road-stages-250.log`). "head" is the branch before
master's hands changes of 1.01 were merged in; the merge is not timed.

- **At the median head is not worse than master in any row.** p90 / p99 of the lone rows move both ways (0.25 ms: 95 / 196
  against 108 / 248): the server was shared (load 2 - 17 on 8 cores), and the tail is the shared machine's.
- Ours of a lone print (read → write asked), marks in both (`road-stages.sh`, `road-stages.log`, `road-stages.py`):

| a lone print every | master p50 / p90 / p99 | head |
|---|---|---|
| 0.25 ms (six rounds) | 15 / 21 / 45 | 11 / 28 / 53 |
| 2 ms (two rounds) | 17 / 23 / 37 | 12 / 18 / 44 |
| 10 ms (two rounds) | 31 / 41 / 58 | 21 / 27 / 70 |

- In a burst, from the first read's return to the write (queue included), p50 / p90 / p99: 1st 237 / 322 / 440 → 95 / 159 / 250;
  100th 292 / 385 / 423 → 281 / 445 / 736 (the same case gained 100 µs whole in the alternation above: this row is noise);
  500th 1 046 / 1 780 / 2 671 → 765 / 1 185 / 1 991.

| cut of this pass | found | kept |
|---|---|---|
| a feed read until it has no more, before the next one's copies | with two feeds the second's copies of the whole burst stood before the end of the first: reads of 64 KB (first feed), 83 KB (second), then the first's last 18 KB | yes |
| a read takes 16 KB at most | the 1st print: one feed 137 → 91; with two feeds no gain seen (132 → 138) | yes |
| a dry print through record, frame and JSON on an idle feed, every 50 µs | after 10 ms of silence records 5.9 → 2.2, JSON 4.5 → 1.6 µs; after 2 ms ≈ 2 µs in all; after 0.25 ms nothing | yes |
| the hands' checks read without writing, every turn | lone print 70 / 81 / 106 against 66 / 79 / 105: nothing | no |
| the hands and the core take their turn every 10 µs while the feeds are quiet | no gain above the noise (lone 66 / 78 / 109) | no |

- The dry print cannot change anything by its shape: it calls `parse::frame` (reads the symbol table only), never the core,
  and writes only its own copy in the connection (tape `a_dry_print_is_the_first_print_and_leaves_the_connection_as_it_was`).
- Both days' orders through a real connection (`road-days.sh`, the verifier's form): 27 and 41 sends, replay / dry / live
  files the same as the last pass's, 124 and 172 requests.
- Also in: a fresh connection that is dead already no longer replaces the living one; what came with the upgrade's answer
  is given at once (tapes `bot/live/tests/handover.rs`, red before).

**Left, for the case of the real sends** (gains over 1 µs; none taken):

| cut | gain, µs | why not |
|---|---|---|
| a dry order through the whole of `act` → limits → put | not over what is kept warm already, by measurement | the order's text is written every turn (`desk.warm`), frame and seal every 50 µs, the checks read every turn gave nothing; what is left writes state. The stage `hands' checks + text` does not grow with silence: 6.2 - 6.4 µs at 0.25, 2 and 10 ms |
| a dry print through the core too | ≈ 7 after 10 ms of silence, ≈ 1 after 2 ms (core 9.0 and 2.8 against 1.6) | no proof without a second core state |
| a look at the feeds between the hands' three sockets | ≤ 1.25 (model: half a 5 µs turn) | the core is borrowed during its turn: the turn would have to be cut in three |
| a second core that opens and parses | up to 200 on a burst's last print | needs a larger machine (the owner's decision) |

## The cuts kept

| cut | measure | before | after |
|---|---|---|---|
| one record opened, its messages done, then the next | 1st and 100th print of a burst of 500 → written | table above | table above |
| a connection with nothing to read frames and seals its last request by a key of zeros every 50 µs, writing nothing (`bot/net`) | frame + seal, p50 µs | 3.5 | 0.92 |
| the WebSocket mask 8 bytes at a time | an order without a socket: instructions | 11 117 | 8 842 |

- What is sent: the three-door day (28.12 27 sends, 14.04 41, files identical) does not pass through `bot/net`, so it is
  no proof of these cuts. The proof is the verifier's form (`tk1129-verifier-2027-01-01-road.md` § 2): both days' orders sent
  through the head's `Conn`, TLS and a socket, the same files (124 and 172 requests).
- Without a socket, warm, after: a print record → core's judgement ≈ 0.85 µs (minimum 0.79), 4 589 instructions; an order
  ≈ 2.3 µs (minimum 1.75 - 2.25), 8 842 instructions.

## Tried and dropped (no gain over the noise, or under 1 µs)

| tried | found |
|---|---|
| 8 bytes at a time for the parser's next quote | parse alone 244 → 237 ns (minimum), 60 instructions a print: nothing |
| locked memory / huge pages | 0 page faults and 0 preemptions in the order calls sampled (10 of 500): nothing to take |
| a parser that stops at the last field; the requests' free row without a pass over 64; AES-128 | nothing behind the last field; ≈ 0.1 µs; tens of ns (the server picks) |
| fat LTO + one codegen unit | instructions: print 4 589 → 4 158, order 8 842 → 8 706; ≈ 0.08 µs: under 1 |
| the same + `target-cpu=native` | print 4 122, order 8 529; joined p50 63/57/122 µs against 70/63/72: noise |
| the same + PGO (trained on the road test) | print 3 964, order 8 031; joined 66/61/64: noise. Worth a build profile for Tokyo's own CPU |

## The next pieces (measured, not taken)

| piece | found | what would cut it |
|---|---|---|
| hands' checks + text, 5.4 - 5.6 µs | cold memory: act → sealed without a socket p50 2.5 - 3.2 µs back to back, 4.7 - 6.9 after 4 MB of other writes (load 6.5) | a dry order through the hands every few ms, ≈ 3 µs (estimate): in `bot/hands`, **not this branch's** |
| stamp → read, 17 - 18 µs | a turn of 5 µs, half of it waited on average; one `poll` for the quiet sockets takes ≈ 0.8 µs off (estimate) | under 1; busy poll and the interrupt's core: loopback has no interrupt, not measurable here |
| write, 28 µs | `send` 3.5 - 5.5 against `write` 3.6 - 5.7 µs, call by call on loopback; io_uring's polling thread saves one syscall entry, ≈ 0.6 µs | under 1; the rest is the kernel's TCP |

## What needs a machine of ours in Tokyo (offers: nothing rented, nothing built)

«угу все верно ничего дополнительного без согласования не берем». Gains are **estimates** unless marked.

| step | what it takes off | gain, µs | source of the number |
|---|---|---|---|
| a newer CPU, no shared host load | every stage of ours and the kernel's send | 30 - 60 % of the figures above | estimate: this srv is a 2016 Broadwell with PTI + MDS clearing, load 4 - 9 |
| cores of our own (`isolcpus`, `nohz_full`), interrupts moved away | the 4 ms spikes in p99.9 and the worst | the tail only: ms → tens of µs | measured here: spikes of 4 - 8 ms under load; their removal estimate |
| C-states off (`processor_state_control`: bare metal, some virtual sizes) | the wake of a sleeping core | 0 - 50 on a wake | estimate; the spinning thread does not sleep |
| `mitigations=off` | the price of each system call (5 in a turn, 1 in the write) | 2 - 5 | estimate from 0.6 µs a call measured here |
| `SO_BUSY_POLL` on ENA | the wait for the card's interrupt | 2 - 10 on the read | estimate; **not measurable on loopback** |
| AF_XDP zero-copy, or DPDK on ENA, with our own TCP and TLS over it | the kernel's receive and send paths | 10 - 20 of the road | estimate: the send alone is ≈ 15 µs here (measured); weeks of work, our own TCP |

- AF_XDP zero-copy: the [ENA driver README](https://github.com/amzn/amzn-drivers/blob/master/kernel/linux/ena/README.rst) says
  native AF_XDP with zero copy; older drivers lack it. DPDK: the [ENA poll mode driver](https://doc.dpdk.org/guides/nics/ena.html)
  covers the ENA virtual function, which the Nitro sizes have (SR-IOV on all current families but T2).

| Tokyo, Linux, on demand | vCPU | $ an hour | $ a month (730 h) |
|---|---|---|---|
| c7i.large | 2 | 0.1124 | 82 |
| c6in.large (network-optimised) | 2 | 0.1428 | 104 |
| c7i.xlarge (two cores to spare for isolation) | 4 | 0.2247 | 164 |
| c7i.metal-24xl (bare metal: C-states and interrupts ours) | 96 | 5.3928 | 3 937 |

Prices read 1.01.2027 from Amazon's public list ([on-demand page](https://aws.amazon.com/ec2/pricing/on-demand/), its data file
`b0.p.awsstatic.com/pricing/2.0/meteredUnitMaps/ec2/...`, measured).

## The network: what we already know (no new probe)

The whole road is about 2.3 ms at the middle (news 1.6, order 0.6 one way, our program with the kernel's send and receive 0.06).
From `TK-1125/delay-tail.md`, AWS Tokyo `apne1-az4`, 29.12, three connections, measured, ms from the trade to heard:

| prints of the coin in 24 ms | lines | p50 | p99 |
|---|---|---|---|
| all | one | 1.65 | 10.6 |
| all | the first of three | 1.60 | 7.1 |
| 300 and more (a blow) | one | 2.13 | 75.8 |
| 300 and more | the first of three | 2.04 | 57.7 |

- So copies give **0.05 ms at the middle and 3.5 ms (all prints) / 18 ms (blows) at p99**. Most lateness is common to all three:
  83 % of the crowd's coin-ms over 8 ms late on one line are late on all.
- Nearest: only one place was measured, zone `apne1-az4` (order to the gate 0.37 ms one way in bursts, 0.6 in quiet; feed 1.60).
  No other zone and no choice of the exchange's address has been compared.
- Unknown without a machine: whether another zone or address is nearer; the order's way in a blow at the touch; the account's
  stream; whether the late line is the exchange's sending (no place takes it away) or the road.

## With the line log (1.01.2027, `road-lines.log`)

srv, cores 5 - 7, spinning, two feeds, whole road frame → written, µs p50 / p99, measured; before = ac2cdd8be, after = 090aeea18
(the hot path the same in the head). Quiet round 1 (load 2.7 - 4.4), ed25519 / hmac:

| | before | after |
|---|---|---|
| lone print (1 000) | 76 / 228 · 75 / 241 | 73 / 236 · 70 / 251 |
| the 500th of a burst (200) | 865 / 2 025 · 786 / 1 984 | 788 / 1 429 · 654 / 1 298 |

No slowdown is seen. Rounds 2 and 3 ran beside other work (load up to 10): round 3, both under it, lone p50 140 before, 144 / 106
after; round 2 after (170 against 77) met a rising load and says nothing.
