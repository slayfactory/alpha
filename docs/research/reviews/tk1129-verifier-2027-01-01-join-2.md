# TK-1129 verifier: `alpha-bot-live`, the final reading before it lands, 1 January 2027

**LAND `t3/tk1129-join` @ `271e21b7977be37c6df2e2ada6ea636491909e45`.** Nothing blocks (a) no orders, (a2) the drill at 20 $, (b) orders of 20 $. J1 - J9 are closed. On no tape did an order go wrong, money pass a limit, a lot stay open while a guard lived, or a row say what was not. § 4 is the list for later.

- **Scope vs owner words:** «Если готов писать бота то начинай» · «Проверяй спеку бота нового» · «Все равно долго ускорь»: the joined program after the first record (`tk1129-verifier-2027-01-01-join.md`, J1 - J9 @ `62cb68f4d`), the 66 files changed since, and by the brief what is new in it. The hands `ab08f2eee` were not read again. Blocks = a wrong order, money over a limit, a lot left open, a record that lies; all else is a list.
- **Speed first:** tapes side by side on srv, two whole days through three doors in 8 min; only the warm-up of 17 min is on the wall clock.
- Read at `33dee3074`; its two faults (§ 1, J4 and J1b) were told at 01:45 UTC and repaired in `271e21b79` (9 files), whose whole change is read and whose tapes ran again. GC and Quality are green on both. No key, no request to the exchange, `tk1129-dry` untouched. Tapes: `kb/task/TK-1129/join-2-tapes.rs.txt`. Figures are measured unless marked «read».

## 1. J1 - J9
| # | now | the tape again |
|---|---|---|
| J1 a send with no end | closed | 28.12: 28 sends of the dry form and 28 of the live, 14.04: 50 and 50; each has exactly one last word (fill and exits, `unfilled`, `refused`, `held`). World: leverage 20x and isolated margin: `held`, «margin or leverage», nothing at the exchange; LYNUSDT, TSLAUSDT, C000USDC: no send |
| **J1b the reason of a held send** | **false at `33dee3074`: every hold by the clock's gate was written «the program is stopping» (7 of 7 in world A, no stop near). Closed in `271e21b79`:** `clock`, `the past is not in yet`, `the program is stopping` | prints 8 ms late, one blow: `held`, «clock», 0 orders; 2 ms again: the next one sent and closed. The other two reasons: the branch's own test, read, green |
| J2 the page leaves the guard fired | closed | the page walked by the built programs: `prepare`, drill 12 lines «as written» in 14.6 s, most out 39.99 $, flat, no stop left, no key in the log; the next command without the word refuses, with it works |
| J3 a refused post-only sent again at once | closed | every post-only refused: 5 tries a second apart, then «DIFFERENT: 5 entries in a row were refused as post-only», flat; 5 - 27 orders a run, 79 in 84 ms before |
| **J4 the clock's gate in the dry form** | **not closed at `33dee3074`:** with the delay line on (always, in dry) the gate heard no print and wrote «entries would be closed: quickest print None» every minute, clock known within 0.14 ms. **Closed in `271e21b79`** | prints 2 ms late, 3 min: no such line after the first part-minute; 8 ms late: one a minute with its figure, 7.7 ms |
| J5 a lot the guard or the stop sold | closed | the resting stop hit beside a living bot: row `sold … stop`, -1.34 $, in the brake at once (0.0372 $ = the sum of the rows). KILL with 19.3 coins sold short: started again, `sold … bot` 6.4 coins (the take the dead bot had not written down) and `sold … guard` 12.9 coins; brake 1.2152 -> 1.9671 $ = the rows; a third start: the same 1.9671, counted once |
| J6 dry beside live | closed | colour exits now at the replay's ms; a row `would` where the exchange would refuse: 1 on 28.12, 5 on 14.04 |
| J7 a stop in the first moments | closed | 20 stops at once: 20 clean; TERM just as a lot is sold: 6 of 6 code 0, nothing held, no temporary file |
| J8, J9 | closed | the guard rehearsed with `--made-exchange`; pages read |

## 2. One stored day through three doors
| | sends: replay / dry / live | the same coin, side, ms, price, coins | sum $ | first record |
|---|---|---|---|---|
| 28.12, 510 coins | 27 / 27 / 27 | 27 of 27 | 3.78 / 3.03 / 3.37 | 3.78 / 3.03 / 3.37 |
| 14.04, 535 coins | 41 / 41 / 41 | 41 of 41 | 4.57 / 4.35 / 3.22 | 4.57 / 4.58 / 3.22 |
| 28.12 on `271e21b79` | 27 / 27 / 27 | 27 of 27 | 3.78 / 3.03 / 3.37 | |

Live: flat at the end, no alarm, most out 19.97 / 39.99 $, each lot with its stop, 0 of 24 hit. Each send has exactly one last word: dry 28 and 50, live 28 and 50 sends, none without.
Exits, dry against replay: 2 of 27 sends on 28.12 (MAGMAUSDT 1798480505269, TAKEUSDT 1798428778267) and 1 of 41 on 14.04 (BLESSUSDT 1776128400935) end otherwise, each because the stop is armed 3 ms earlier (reason 2 of the first record); the dry sum of 14.04 moved because its colour exits are now the replay's (J6). Live ends otherwise in 11 and 20 for the reasons 2 - 5 named there.

**`bot/src` against `3ed09c65f`:** read whole (main loop, exits, sim, size, types). The additions are refusals for foreign orders and gaps, the past's closes, the reason of `Blind`, two waits after an answer (-2022, -4164), `brake_takes`. None is on the path of a day without them: the replay's sends and its sum to the cent are the first record's.

## 3. What is new
- **Rows per act** (`trades.rs`): one last word per send (J1); the $ of the rows add up to the brake in `state.txt` in both worlds; 45 $ of room and three coins at once: two sent, the third has no row, for the core itself refuses it (`NoRoom`, a note), most out 39.94 $.
- **Packing of old `sends-*`** (`pack.rs`): 137 kills over 292 files: none lost, no plain one gone before its packed copy read back; 10 torn temporary files, harmless. 140 MB: 9 - 10 s, 399 MB of memory at the peak.
- **The `hole` line:** one jump of 3 numbers: `lost=3` and the right two prints. Two jumps (2 and 4) 0.8 s apart are one line, `lost=14`, 8 of them heard; with the dry hold of 10 s `lost=68` for 9. Never narrower than the truth, so the comparison tool may trust its edges, not its count. Its parser takes the line as written.
- **Two clocks read apart** (`pair_apart`, `271e21b79`; the question with the new head): a skipped pair leaves the last judged one in place, so a real jump is measured against it at the next judged turn. Tape: jumps of ±25, ±900, ±5 000 ms inside 1, 2, 50, 700 skipped turns: entries shut at the first judged turn in 24 of 24; no jump: open in 4 of 4. In three worlds of 20 min on the new head no `Clock` alarm at load 17 - 45; ten in three worlds of 18 - 32 min on the old one, one of which held an entry.
- **The state's last write:** a file of its own, under the lock, after the writer is shut (read); J7 is its tape.
- **The guard by the page:** step 7 word for word: 9 of 9 lots left are sold by the start in 0.9 - 1.3 s, no guard fired (a tenth drill ended by itself on post-only refusals of my made exchange; my message of 01:45 said 10 of 10). Guard forgotten: the start refuses. Stopped and started with the word beside a living bot: 5 of 5 without a firing. **Followed word by word the page never leaves two guards or none beside a living bot.** Off the page: a second one with the word is deaf and harmless and takes over when the first dies; a second one without the word fires beside the living bot.

## 4. List, blocks nothing now
| # | what | step |
|---|---|---|
| G1 | A guard does not ask whether another answers on its socket (`guard/src/main.rs`): a second one without the word, or an old fired one left alive, sells the bot's lot. Refuse to start when the socket answers. | (c) |
| G2 | The page's reason for `pkill` in step 7 is wrong: `--leave-a-lot` sends no pulse, so no guard would sell that long; and for these minutes only the 10 % stop holds it. | text |
| P1 | A crash between the rename and the removal leaves both files of a day: «a packed file of that day is there already» each minute, and no later day is ever packed. Nothing lost; the disk fills by 140 MB a day. | (c) |
| P2 | Packing holds the slow thread 9 - 10 s after midnight UTC (steps and offsets wait). | (c) |
| A1 | What was sold while no bot listened (`away.rs`, tape J5): commission in BNB or with a minus sign would be counted a little wrong; the entry's commission is not in; 7 days back at most (read). | (c), (d) |
| R1 | A live run may be started in a dry directory that has no `risk.tsv` yet: rows of both in one file. The page uses two. | text |
| R2 | A send still resting when the program stops has no last word; rows over the queue's 256 are counted and not told (read). | (c) |
| R3 | `refused` of a post-only has empty `flags`; `live.md` says 0. Step 4 of the page gives no `--settings`, so dry sizes are not the flat 20 $. | text |
| C1 | The gate shuts under 0 ms too: on loopback, offset known within 0.3 ms, the quickest print read -0.07 to -0.30 ms and a good minute was shut. In Tokyo a print needs about 1 ms, so look at the dry log's lines before (b). | (b), to look at |

**Not checked:** the real exchange's answers (the shapes of `userTrades`, `symbolConfig`, `balance`, its post-only refusal, its countdown): the drill is there for that; the size rule with the brake in force; a full disk.

## 5. The way to the landing: two small diffs, 1 January 2027, 02:35 UTC

**LAND `t3/tk1129-land-map` @ `94dad19f257ee524f836d3efa713143183e00170`.** **LAND `t3/tk1129-bot` @ `ec8959d9527a46977e0892312063dc89775e6d56`**, after the first. GC and Quality are green on both. The comparison tool (`bot/replay`) has its own reading and is not judged here.

- **Scope vs owner words:** «Если готов писать бота то начинай» · «Все равно долго ускорь»: only what opens the landing. **Speed first:** read and run in minutes, no engine run.
- **The map:** one row. With the trunk's map the selector refuses the bot's branch (133 paths without a row); with the new one it takes it: 199 paths, 10 test files. `test_map_covers.py` 8 passed.
- **The merge:** `bot/hands`, `live`, `net`, `wire`, `guard` are `271e21b79` byte for byte; `bot/src` differs by the one `pub` of `stop_order_px`; `bot/replay` is `7ed9dc205` and one line of `builds.tsv`. It merges into master without a conflict; no file of `src/` or `looks/` is touched.
- **A branch without `bot/`, the new scripts:** the packed list is the same file for file (`git ls-files`, `tar` end with 0); `find` ends with 1 for the missing directory, after touching the others, and no script stops on it (`srv-build-run.sh` has no `-e`, the remote lines go on after `;`); the cache key of master's tree is the same by the old and the new script, so the stored binaries are still found. `test_rbuild_cache_inputs.py` 3, `test_alpha_one_build.py` 6, `test_rbuild_cache.py` 24 passed (1 skipped).
- **The engine's binary:** `cargo build --bin alpha` now also selects `bot`, `bot/wire`, `bot/replay`, so their features could have reached it: the 157 packages of `alpha` have the same versions and the same features in both trees (`cargo tree`). The profile and the sources are untouched. Not built twice and compared.
- **The cards** say what the records say (hands-3, replay-3, this one).

**List, blocks nothing:**
1. Two more senders leave `bot/` out: `tools/p42/tk1125/fast-rows/send.sh:7,12` (named in `docs/COMMANDS.md`) and `tools/p42/tk1125/second-order/push.sh:6`. After the landing their builds end with a missing member, aloud. One word each.
2. `builds.tsv`: «the same sends as f3b11dabf on 28.12 and 14.04» is more than was measured. Measured: `271e21b79` against its own replay on 28.12, `33dee3074` on both days. `f3b11dabf` was not run by me; the files that find a blow (`coin.rs`, `types.rs`, `sim.rs`) are the same in both, `main_loop.rs` and `exits.rs` are not. Say it so, or run it.
3. The count: `day.sh` still starts it at `f3b11dabf` by default. For the card's word (the count begins with the joined program) a start line with the new build's ms must be written (`alpha-bot-replay start`, or `START_MS` / `START_BUILD` / `START_WHY`), else the 14 sends before are in it, for both builds are named.
4. A change of `bot/` alone now makes a new key for the engine's stored binary: a rebuild for nothing, no wrong binary.
