---
id: srv
type: machine
status: running
title: "srv 5.231.25.224 — runs, downloads, G-022 collectors, builds, pages"
date: 2026-11-20
links: [TK-902, srv-pages, srv-no-pkill, docs/COMMANDS.md, sofia, storage-box, srv-offload, G-022, page-8088-health, page-8090-ml]
supersedes: []
---

## What this is

Debian 13, 8 vCPU, 62 GB RAM, NVMe 394 GB. Runs, downloads, G-022 collectors (`/data/bnws`, `/data/bbws`, metrics `/data/health/<биржа>.json`), builds.

## Access

ssh from the owner's PC — always with `-i` and `-o UserKnownHostsFile=…` (Cyrillic in HOME): `ssh -i /c/Users/Георгий/.ssh/id_rsa -o UserKnownHostsFile=/c/Users/Георгий/.ssh/known_hosts root@5.231.25.224`.

## Page ports

8088 — collector health, 8090 — the П-42 page (8091, the knowledge-base site, was removed in TK-1019; read the cards with `python tools/kb.py`). How they are brought up — [[srv-pages]].

## Pitfalls

- No `pkill` / `killall` by name — [[srv-no-pkill]].
- `find` / `du` over big directories — only inside `systemd-run`: a dropped ssh session leaves them running.
- Market data downloads (exchange API, archives), even a one-off table, run on srv and write under `/data/` (one-off tables: `/data/market/`), never on the owner's PC (В-330).
- The tick store `/data/p42-tk599/tick-store` is proven — do not re-verify.

Since 06.12 (TK-895): only `collect-binance` runs; Binance closed days are pruned hourly by `collector-prune-binance.timer` (`tools/collector/prune_binance.py`); the data of the other exchanges is deleted, disk 67 %. Since 06.12 (TK-927) the same service first runs `keep_book.py` (ExecStartPre): the best bid / ask ±60 s around every paper-bot signal / exit / level touch → `/data/book-keep/<day>/`; prune deletes a closed day only with `/data/book-keep/<day>.done` (held ≤ 7 days otherwise). Pre-TK-927 copies: `/opt/day-upload/prune_binance.py.pre-tk927`, `/root/collector-prune-binance.service.pre-tk927`.

## /box — the Storage Box as a disk (since 06.12, [[TK-902]])

`box-mount.service` (enabled, `Restart=on-failure`) mounts the whole [[storage-box]] at `/box` via rclone v1.76 (`/usr/local/bin/rclone`, config `/etc/rclone/box.conf`), VFS cache `/data/box-cache` ≤ 60 G, keeps ≥ 40 G free. Use `/box` for cold data only; never for tick stores, window caches, engine inputs, bot trees, SQLite DBs. Bulk moves — `rclone move` straight to `box:`; units using `/box` — `Requires=`/`After=box-mount.service`. Speeds, limits and the full runbook — [[storage-box]] «/box on srv». Stop / start only this unit (`systemctl restart box-mount`); `/data/box-cache` is part of the disk budget (up to 60 G).

Commands and runbooks — [[docs/COMMANDS.md]].
