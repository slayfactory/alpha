# TK-1126 — srv disk inventory (17.12.2026 01:00–01:30 UTC)

Owner words: «все стопаем кроме задачи вот новой по шпилям. и чистим сервер от барахла».

Measured on srv by `du -sk --one-file-system` inside `systemd-run` units (`tk1126-du`, `tk1126-du2`; 6 readers side by side, nice 10, idle I/O class; whole inventory 25 s + 30 s). Start state: `/` 394 GB, 365 GB used, 13 GB free (97 %). Sizes in GB (GiB, `du`), rows under 0.2 GB are not listed one by one.

How each row was decided (evidence, not memory):
- code: `grep` of `tools/`, `src/`, `.claude/` on master AND of the six unmerged branches that are still open (`t3/tk1115-phase2-tail-v2`, `…-plain-tick-cache`, `…-minute-bar-cache`, `t3/tk1116-full-screen-pass`, `t3/tk1123-lever1-run`, the WIP worktree) for every `/data/<path>`;
- cards: `grep` of the open cards' text (TK-1123, 1116, 1115, 1114, 1110, 1107, 1055, 1056, 1054, 1057, 1031, 1007, 989, 939) for the same paths;
- units: `systemctl cat` of the live timers (`tk891-c5n`, `tk861-b25`, `p42-daily-day`, `chron-backup`, `collector-prune-binance`) and the open files of the one live job (TK-1125 `wick_sample.py`: `/data/tk592/venv`, `/data/p42-tk599/tick-store`, `/data/tk904/w`, `/data/tk960/code`, `/data/tk931/liq`);
- symlinks: one `find -type l` over `/data` (1 285 896 links, ticks / tick-store / collect farms pruned): only `/data/tk1108/xcols/neg/y08/x_e25_cn/xtable.*` points into a DELETE row (`/data/tk1108/run4/tables/y08`) → that window stays; no link inside a KEEP row points at any other DELETE row.

Actions: KEEP · DELETE (regenerable: a rebuild, a re-run of a script in the repo, or a re-download on srv, В-330) · PARK (not cheaply regenerable, nothing needs it now → Storage Box, size-checked, then removed on srv) · UNKNOWN (not attributed; not touched).

## KEEP (always, by the brief)

| path | GB | what | task | reason |
|---|---:|---|---|---|
| `/data/p42-tk599/tick-store` (+ `metrics-jun-jul`) | 53.4 | futures tick store, proven | TK-599 | the brief; TK-1125 reads it now |
| `/data/tk901/tick-store` | 29.4 | futures tick store, 28.06–31.12.2025 | TK-901 | `/data/tk1055/r/tk904w/ticks` is a farm of symlinks into it (627 day files used by every 2025 window) |
| `/data/collect` | 14.5 | collector output, Binance | G-022 | the brief (collectors, never touched) |
| `/data/p42-sigcache`, `/data/market`, `/data/tk1054/p2b/bin`, `/data/p42-engine.lock*`, `.queue`, `.shared` | < 0.1 | signal cache, market tables, PGO engine in use, engine lock | — | the brief |
| `/data/chron/chron.sqlite` (+ `-shm`, `-wal`, `chron.py`, `kb.py`, `backup/` except the row below) | 9.6 | the Chronicle DB | — | live DB, `chron-backup.timer` |
| `/data/tk1055` (`r/` window trees `tk947w`, `tk904w`, `tk897`, `tk1024code`, …) | 6.9 | per-window cache / aggtrades / tick links of the 16 engine windows | TK-1055 | every window script (`windows55.sh`, `batch_build.sh`, `stage2.sh`, …) and the TK-1123 lever 1 protocol read it |
| `/data/tk855` (`bot/tree`, `bot/cache`, `bin/alpha-live.tk885`) | 6.9 | paper-bot tree | TK-855 | `tk891-c5n.timer` runs `bin/alpha-live.tk885` every 5 min |
| `/data/tk891`, `/data/tk861`, `/data/tk856` | 0.3 | paper-bot code and roots | TK-891 / 861 / 856 | `tk891-c5n`, `tk861-b25` timers |
| `/data/p42-daily` (`win/cache` 2.2) | 2.3 | daily forward day | TK-868 | `p42-daily-day.timer` |
| `/data/pages` | 2.3 | ML page data | — | `ml-page-8090.service` serves it |
| `/data/netwatch`, `/data/book-keep`, `/data/box-cache`, `/data/turbo-probe`, `/data/upload-state` | 0.9 | collectors' side outputs, page, box VFS cache | G-022 / TK-927 / TK-902 | live services (`alpha-netwatch`, `collector-prune-binance`, `box-mount`, `health-page-8088`) |
| `/data/tk1115/sets/u16` (+ `work/u16`, `work/vf5`, `sets/*.sh` inputs) | 2.1 | the idea lane's table set u16 and its work root | TK-1115 | default `SET_BATCH` / `WORKROOT` of `idea.sh`, `prove.sh`, `planted_corr.py` |
| `/data/tk1116/cube/u16` | 9.5 | per-signal cube of u16 | TK-1116 | default `SET_CUBE` of `sets/u16.sh`; card «kept for the morning»; read by 5 branches |
| `/data/tk1116/reh/{alpha-m490,feat,lists,keep,logs,code}`, `/data/tk1116/par`, `/data/tk1116/fp`, `/data/tk1116/gcl` | 0.7 | binaries, features, the rehearsal's lists, the stopped full pass' partial outputs | TK-1116 | `timing_ls.sh` / `rs_timing.sh` / `par_final.py` defaults; `fp/run` is the partial output of the stopped `tk1116-fp-all` |
| `/data/tk1112/vf` | 0.6 | vf5 set | TK-1112 | `sets/vf5.sh`, `pools_check.sh`, `walls_pair.sh` (TK-1114) |
| `/data/tk1108/run5`, `/data/tk1108/run7`, `x_entry*.txt`, `rule_cols.txt`, `x_cells_rule_grid.txt`, `/data/tk1108b/sigcache`, `/data/tk1108/xcols` | 5.6 | xgrid tables and entries (defaults `TB`, `ENT`, `SIGC`) | TK-1108 | defaults of `g3.sh`, `sweep.sh`, `gate_pair.sh`, `pr_check.sh`, `pools_check.sh`, `batch_bench.sh` |
| `/data/tk1110/runs`, `/data/tk1110/equiv`, `g2`, `g3`, `s2`, `xsel*` | 0.3 | cell lists, equivalence records | TK-1110 | `cells-x_e25_cn.txt` default of `gate_pair.sh`, `pr_check.sh` |
| `/data/tk1115/alpha-*`, `/data/tk11xx*/alpha-*` (all engine binaries of finished tasks) | 3.0 | release binaries cited by md5 in the cards | TK-1108 … 1117 | defaults (`alpha-l-plain`, `alpha-ls*-plain`, `alpha-x`, `alpha-w`); small |
| `/data/tk1115pc/plain` | 6.9 | plain tick cache (decoded columns per coin-day) | TK-1115 part P | read by the UNMERGED `t3/tk1115-plain-tick-cache` and its verifier; regenerable on a cold run (owner may drop: 6.9 GB) |
| `/data/tk1115p/eq/plain-cache` | 4.0 | same cache for the equality proof | TK-1115 part P | same reason (owner may drop: 4.0 GB) |
| `/data/tk1054` (`p2b`, `tk1054p2` incl. `tgt-*` build trees) | 3.5 | PGO build trees of the engine in use | TK-1054 | card running; `build-pgo.sh` rebuild path of `p2b/bin` (owner may drop the 2.9 GB of `tgt-*`) |
| `/data/tk1107`, `/data/tk1107c` (`code/windows1107.sh`, `r/fwdtree`) | 1.1 | window helper scripts, forward tree | TK-1107 | sourced by every `batch_build.sh` / `stage2.sh` / TK-1123 lever 1 |
| `/data/tk592` (venv), `/data/tk1125`, `/data/tk1123`, `/data/tk904`, `/data/tk960`, `/data/tk931`, `/data/liq-vendor` | 1.2 | python venv, TK-1125 code and out, liq data | — | the open files of the live TK-1125 job |
| `/data/p42-review/fx300rk-jw33-0221/graph.json` (`p42-review`) | 0.3 | feature graph | — | default `GRAPH` of `sweep.sh`, `pgo-xgrid.sh`, `gate_pair.sh` |
| `/opt/rbuild` (rustup 0.8, cargo 0.55, `target-srv*` 1.4, `src-srv*` 0.4, `in`) | 3.4 | build host cache of `vps-check.sh CHECK_HOST=srv` | — | build locks stamped 16.12 21:51; a delete makes the next srv build a cold compile; not touched |
| `/root/.rustup`, `/root/.cargo`, `/root/tk966`, `/root/alpha-restore.sh`, `/root/bnws-venv`, `/root/.chft.env`, `/var/log/sysstat`, `/var/log/journal`, `/usr`, `/var/lib` | 5.0 | toolchain, В-266 deletion records, collector venv, logs | — | OS / service state |

## DELETE (regenerable) — executed by `/root/tk1126/del.sh` (srv, `tk1126-del` unit)

| # | path | GB | what | task (status) | reason |
|---|---|---:|---|---|---|
| D01 | `/data/tk1117/sets/*` (27 sets: `g16*`, `g4*`, `t_A_*`, `t_B_*`, `u16p4`) | 41.1 | per-run table-set copies of the row-cache gate and timing proofs | TK-1117 (done) | scratch of finished proofs; `rowcache_gate.sh` rebuilds them (`SETS_ROOT` default only) |
| D02 | `/data/tk1117/{rc-gate16,rc-gate4,rc-tA,rc-tB}` | 4.6 | row-cache dirs of the same proofs | TK-1117 | same |
| D03 | `/data/tk1117/work/u16` | 2.8 | lane work root (`WORKROOT` default of `family_calib.sh`) | TK-1117 | lane setup rebuilds it (6.9 s, TK-1115 card) |
| D04 | `/data/tk1117/prof` | 0.2 | profile run | TK-1117 | scratch |
| D05 | `/data/tk1116/reh/sets/*` (`rh8_*`, `rh9_*`) | 23.8 | table sets of the rerun-everything rehearsal | TK-1116 | rehearsal done, numbers in `kb/task/TK-1116/rehearsal-2026-12-16.md`; `lists/` kept |
| D06 | `/data/tk1116/reh/work/*` | 3.7 | work roots of the rehearsal | TK-1116 | same |
| D07 | `/data/tk1116/cube/u4v` | 2.6 | cube of the 4-window verification set | TK-1116 | `cube_build.sh` rebuilds in one pass; no code path names it |
| D08 | `/data/tk1115/sets/{ll_one3,u16ll,u16ll2}` | 5.8 | list-lane equality sets | TK-1115 part LL | no code path names them; `build_set.sh` rebuilds |
| D09 | `/data/tk1115x/*-y10`, `*-m03` (29 table dirs) | 5.2 | part X table variants for byte compare | TK-1115 part X | compared and recorded; `cmp_tables.py` + scripts stay |
| D10 | `/data/tk1115p/eq/{fwd,wb,y08}` | 1.4 | equality outputs | TK-1115 part P | md5s kept in `/data/tk1115m/eq-*.md5` |
| D11 | `/data/tk1115pc/sets` | 2.1 | set copies r0 / r1 | TK-1115 part P | scratch (logs, md5, summary files beside them stay) |
| D12 | `/data/tk1108/run4/tables/*` except `y08`, `run6`, `h8`, `src-r8`, `tgt-plain`, `tgt-prof` | 4.7 | old table runs, profile dirs, build trees | TK-1108 (done) | `run5` / `run7` stay; `y08` kept for the `xcols/neg` links |
| D13 | `/data/tk1108b/r/*` (188 batch-bench outputs) | 7.6 | batch-bench / parity outputs | TK-1108 (done) | `sigcache` (default `SIGC`) stays |
| D14 | `/data/tk1108r12/{h,tgt-*,src*}` | 3.5 | profile data, 5 build trees | TK-1108 | build trees |
| D15 | `/data/tk1108t/{h,src-*,tgt,tgt-test}` | 2.1 | build trees, 7 source copies | TK-1108 | old git checkouts |
| D16 | `/data/tk1108e/{rec,src,tgt,o}` | 1.4 | recordings, source copy, build tree | TK-1108 | same |
| D17 | `/data/tk1110/{batch,pgo,src-g0}` | 4.5 | batch outputs, PGO build trees, source copy | TK-1110 (running) | results are in `kb/task/TK-1110/results/`; `runs`, `equiv`, binary `alpha-sweep-pgo` stay |
| D18 | `/data/tk1112/{bench,null}`, `/data/tk1112c/{h,src,tgt-*}` | 2.0 | bench, null outputs, build trees | TK-1112 (done) | `vf` stays |
| D19 | `/data/tk1113x/{h,src,src-cg,tgt-*}` | 5.0 | perf / callgrind data, source copies, 5 build trees | TK-1113 (done) | build trees |
| D20 | `/data/tk1114/f4/eng_mask*`, `f4/eng_rule`, `/data/tk1114/mut-target` | 4.0 | engine mask / rule outputs, mutation build tree | TK-1114 (running) | no open card or code path names them; card parts N / S / P hold their numbers in `kb/task/TK-1114/` |
| D21 | `/data/chron/backup/chron-full-2026-12-13.sqlite` | 9.5 | weekly full copy of the Chronicle | `chron-backup.timer` | the same file (name and 9 536 000 000 bytes) is already on `box:chron/`; local copy removed only after the size check; the next full copy (Sunday 20.12 04:21) needs 9.5 GB free |
| D22 | `/data/spot/klines` | 7.0 | raw Binance spot 1m kline zips (`*-1m-<day>.zip`) | TK-907 / 966 (done) | re-downloadable on srv (В-258, В-330); only done cards read it |
| D23 | `/tmp` top-level entries older than 24 h (23 111 removed; 1.87 -> 0.10 GB) | 1.8 | stale tmp (thousands of `xselect-test-*` dirs of the TK-1110 / 1112 tests) | various | not touched: entries of the last 24 h, dot-names, `systemd-private-*` (PrivateTmp of running chrony / logind — the dry run caught them), `tmux-*`, `ssh-*` |
| D24 | `/root/.debug`, `/root/{xgbench,tk686,tk694,perf711,tk675,p40pgo526,bnws-smoke16,bnws-smoke64}` | 1.3 | perf build-id cache, Nov scratch dirs | TK-675 … 711 | old scratch |
| — | `/root/tk1126/du*.out`, `paths.*`, `mt.txt` | < 0.01 | this task's measurements | TK-1126 | removed at the end; copies in the card dir |

## PARK (Storage Box `alpha/srv-park-2026-12-17/`)

| # | path | GB | what | task (status) | reason |
|---|---|---:|---|---|---|
| P01 | `/data/spot/tick-store` | 19.9 | spot tick store, 11 symbols, 28.06.2025 → | TK-911 / 913 / 986 / 1037 (done) | derived format, not cheap to rebuild; no open card or live code reads it; stored as ONE tar (`spot-tick-store.tar`, restore: `rclone cat box:alpha/srv-park-2026-12-17/spot-tick-store.tar \| tar x -C /data/spot`) |
| P02 | `/data/tk926/shadow/cache` | 2.2 | bar cache of the disabled shadow bot 926 | TK-926 (done) | `p42-shadow926.timer` disabled; rebuild path unknown → parked, not deleted |
| P03 | `/data/tk962/shadow/cache` | 2.2 | same for shadow bot 962 | TK-962 (done) | same |

## UNKNOWN / left alone (not attributed to a task that is finished, or tied to something live)

| path | GB | note |
|---|---:|---|
| `/data/tk955` | 1.5 | two live shell loops (pids 235870 / 496613, `while pgrep validate955.py`) have it as cwd; not mine to stop |
| `/data/p42-tk803` | 2.3 | holds `tk803*.sqlite` (paper-bot state, not regenerable); owner's |
| `/data/bars/m42` | 3.8 | 639 minute-bar files; read by old `tools/p42/*` scripts (h368, tk1001, tk1003, tk1028, tk1040); TK-966 left it by design |
| `/data/klines`, `/data/aggtrades`, `/data/perf`, `/data/tk1040`, `/data/tk1048`, `/data/p42-tk621`, `/data/land-remote`, `/data/p42-live`, `/data/t3rel` and 130 more dirs | 9.6 in all (139 dirs under 0.7 GB, 26 of them over 0.1 GB) | each below 0.7 GB; not attributed one by one |

## Executed (17.12.2026 01:17–01:28 UTC)

Every DELETE and PARK row was executed as written; D12 was split in two log lines (D12, D12b = `run4` without `tables/y08`). Per-row `du` before removal and free space after it: `del-1.log`, `del-2.log`, `del-3.log`, `park.log` beside this file; scripts `del.sh`, `park.sh`; the raw size tables of the inventory `du-top.txt` (top level of `/data`, `/root`, `/opt`, `/var`) and `du-depth2.txt` (depth 2 of the 35 large dirs). Free space on `/`: 13 GB -> 176 GB. Result and checks: [[TK-1126]].
