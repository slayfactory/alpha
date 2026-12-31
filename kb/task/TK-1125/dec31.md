# TK-1125: 31 December 2026, and room on srv

Owner words (31.12.2026 / 01.01.2027): «почему по 18 декабря?) ты даун? я сколько раз просил считать по вчера» · «надо догрузить по вчера» · «меня интересует всегда просадка и риск ревард».

Branch `t3/tk1125-dec31`. Nothing is chosen on the new day.

## Room on srv: 13 GB -> 53 GB free

Moved (not deleted) to `box:offload-srv-2027-01-01/tk1125/<path>`, one row each in `/data/tk1125/MOVED.tsv`: `retune-macd/m-macd` 11.1 GB, `retune-macd/stageb` 3.7, `retune-k/dump` 10.2, `g128m` 4.6, `g7-rank` 2.2, `critic-bank3` 2.8, `r7-month-b/run/cache` 7 files 8.1. Before: 3.4 M symlinks of `/data /dev/shm /tmp /root` read, none into them; no open file; no script of `tools/` or `kb/runbook` reads them.

Stays, read by a script: `retune-v3/ctx` (the chain), `wickwalk/cache` (`run_wick_g56.sh`), `r7-month-b/run/cache/r3-ph0.bin` (`monthc_gate.sh`), `retune-macd/combos-grid*`, `offstop*`, `bar100`.

## `/dev/shm`: dead by links and open files, not removed (31.12 23:00 UTC)

No link from outside and no open file; study outputs, last write in brackets: `tk1125-tardis` 4.7 GiB (26.12), `tk1125-dfast` 3.7 (31.12), `tk1125-mark` 1.4 (24.12), `tk1128-gate` 1.4 (30.12), `tk1125-dec30` 1.0 (31.12, the build of 30.12), `tk1125-forced` 0.8 (25.12), `tk1125-critic-w` 0.7, `tk1125-dd` 0.7 (30.12), `tk1125-rows` 0.7 (30.12), `tk1125-dset` 0.6 (30.12), `tk1125-mev-mark` 0.4, `tk1125-tardis-x` 0.4 (26.12), `tk1125-d25` 0.3, `tk1125-mark-in-live` 0.3, `tk1125-sv` 0.3, `tk1125-critic-who` 0.2. Held: `tk1125-day29` 1.3 (links of `dfast`, `d25`, `/tmp/tk1125-dd`), `tk1125-assembly` (`/data/tk1125/forward`).

## The dates

- `new-day/days.sh`: a run takes 26.12.2026 ... yesterday UTC (so no day of 12.12.2025 ... 31.01.2026 and none before 2026); `TODAY=` makes a date for a dry call. Unit cases `bash days_test.sh` (2027-01-01 among them): all pass.
- Programs: `book walk`, `bounce-grid`, `assembly` read to yesterday; `dec28` takes days from 19.12 on over the turn of the year; the page's month number goes on (13 = January 2027), so a lot of 31.12 after 20:00 UTC (January GMT+4) is not counted as February - July.
- `run.sh`: one block a month from December on; `double-days/engine.sh` the same.
- Dry call over 30.12 with the made date 31.12: `run.sh ... gate` EQUAL on the four grids; with the made date 30.12 and with 31.12 on 31.12: refused.
- The new build on 30.12's files: `alpha-rows` rows equal the stored `day.tsv`, `dec28 book` / `sticks` files equal. CI green on `6a460dd1e`.
- Not proven: a run with a January day (no such data yet): `blow-list` with `--ids-ctx` for a 2027-01 block, the exporter's January.
- `alpha-rows --trades` lists a row's lots one by one; `rows.sh` asks it for the last day.

## The day

Unit `tk1125-day31` (`/dev/shm/tk1125-dec31/day31.sh`): from 00:05 UTC 01.01 `wait.sh` -> `day.sh` (to the staged site) -> `rows.sh` -> `page.py`. 6 of 8 cores (`AllowedCPUs=0-5`); run dir `/dev/shm/tk1125-day31`, base `/dev/shm/tk1125-day30`.
