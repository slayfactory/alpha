---
id: storage-box
type: machine
status: running
title: "Storage Box u677479@u677479.your-storagebox.de:23 — холодное хранилище сырья"
date: 2026-11-20
links: [srv, srv-offload, TK-900, TK-902, В-258, tools/box/box-mount.service, tools/box/box.conf.example, AGENTS.md, docs/archive/findings/srv-offload-2026-11-18.md]
supersedes: []
---
## Что это

`u677479@u677479.your-storagebox.de`, порт 23, вход по ключу. Урезанный набор команд: `ls`, `du`, `df`, `rsync`, `sftp`.

## Что лежит

- `alpha/collect/<биржа>/` — **empty since 06.12 (TK-895, owner: collector data of all exchanges and of Binance deleted; upload timers disabled)** — [[srv-offload]].
- **Binance public raw deleted 06.12 (TK-900, В-258):** `alpha/aggtrades/binance`, `alpha/klines/binance` (only own top-level json/csv left), `offload-srv-2026-11-23/*/{aggtrades,klines,klines-csv}` (only logs + zipstub manifests left), `offload-srv-2026-11-22/{p42-book/zip, p42-holdout/{aggtrades,klines}, p42v2/src12, tk594/aug/klines, tk592/klines}`; box 38 % → 10 % — [[TK-900]].
- `srv-cold/<name>` (= `/box/srv-cold/<name>` on srv) — **157 cold `/data/<name>` dirs of srv, 12,38 GiB, 311 809 files, moved 06.12 ([[TK-902]])**; manifest `/data/srv-cold-MOVED.tsv` on srv; bring back: `rsync -a -H box:srv-cold/<name>/ /data/<name>/`. No links at the old srv paths.
- `/home/offload-srv-2026-11-18/<каталог>` — холодные каталоги `/data/<имя>`, снятые с [[srv]] 18.11; манифест — [[docs/archive/findings/srv-offload-2026-11-18.md]].
- Датасеты на srv и боксе удалять по слову владельца ([[В-131]], [[В-132]]); без слова — не удалять (`preferences.md` п. 3).

## /box on srv (since 06.12, [[TK-902]], [[В-258]])

The whole box home is mounted on [[srv]] at `/box` (`box-mount.service`, rclone sftp mount, VFS cache `/data/box-cache` ≤ 60 G on NVMe, keeps ≥ 40 G free on the disk). Programs on srv read and write `/box/...` like a local disk. Unit and config — [[tools/box/box-mount.service]], [[tools/box/box.conf.example]].

- Speed (measured 06.12 under load): cold read 36,5 MiB/s one file, 128,5 MiB/s eight files in parallel; a file already in the cache 185 MiB/s (628 MiB/s with 4 readers); write lands in the cache at 100–400 MiB/s and reaches the box at 37 (1 file) – 80–117 (8 files) MiB/s within `--vfs-write-back 10s` + upload time; `ls` of 10 000 files 6,6 s cold, 0,2 s warm.
- What lives on `/box`: cold data — finished task outputs, research-only datasets, years not under research, `offload-srv-*`.
- **What must never live on `/box`:** tick stores (`.tk`), window caches / merged caches, run-engine inputs, bot trees (`/data/tk855`, `p42-live`), SQLite DBs (Chronicle, kb — SQLite locking over FUSE is unsafe), collector output, anything the engine reads per event.
- Bulk moves (many GB): `rclone --config /etc/rclone/box.conf move /data/<dir> box:<path>` directly (no FUSE, 44–70 MiB/s, resumable), not `cp`/`mv` into `/box`. One big file fast: `rclone copyto box:<file> <dst> --multi-thread-streams 8` (85 MiB/s).
- A unit that uses `/box`: `Requires=box-mount.service` + `After=box-mount.service`. When the mount is down `/box` refuses writes (`chattr +i` on the empty dir).
- State: `systemctl status box-mount`, `rclone rc --url 127.0.0.1:5573 vfs/stats` (cache size, uploads queued), log `/var/log/box-mount.log`. Pending uploads survive a restart (re-uploaded from the cache at start); do not delete `/data/box-cache` while `uploadsQueued` > 0.
- A network blip is survived (in-flight read retried, upload retried after 20 s); an rclone crash → systemd restarts it, `/box` back in 12 s. Do not set `--vfs-read-chunk-streams` > 0: with 8 a read hung after a blip ([[TK-902]]).
- Hetzner limits connections per box; the mount uses ≤ 8 (`--sftp-connections 8`), leaving room for `chron-backup` and manual `ssh box`.
