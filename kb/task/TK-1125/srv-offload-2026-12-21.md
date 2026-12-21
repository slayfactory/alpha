# srv offload 2026-12-21 (TK-1125): 4 cold /data dirs to the Storage Box

Tool `tools/srv-offload-paths.py --delete` (copy, verify, delete only what was moved), run on srv in 3 `systemd-run` units (Nice=19, IOSchedulingClass=idle), one spec per unit. Runbook: `kb/runbook/srv-offload.md`. Box path = `/home/<dest>`.

| srv path | box path | files | links | bytes | verify |
|---|---|---|---|---|---|
| /data/tk1116 (last modified 16.12) | /home/offload-srv-2026-12-21/tk1116 | 63959 | 204 | 14124328321 | box ls -lAR = local before = after; rsync -aHn 0 diff lines; sha256 sample 20 of 20 equal; deleted, 0 files and 0 links left |
| /data/tk1115pc (last modified 16.12) | /home/offload-srv-2026-12-21/tk1115pc | 907 | 2 | 7418568238 | box ls -lAR = local before = after; rsync -aHn 0 diff lines; sha256 sample 20 of 20 equal; deleted, 0 files and 0 links left |
| /data/tk1115p (last modified 16.12) | /home/offload-srv-2026-12-21/tk1115p | 650 | 0 | 4483690986 | box ls -lAR = local before = after; rsync -aHn 0 diff lines; sha256 sample 20 of 20 equal; deleted, 0 files and 0 links left |
| /data/tk1054 (last modified 14.12) | /home/offload-srv-2026-12-21/tk1054 | 87018 | 8 | 3725170420 | box ls -lAR = local before = after; rsync -aHn 0 diff lines; sha256 sample 20 of 20 equal; deleted, 0 files and 0 links left |

Total moved and deleted: 29751757965 bytes (27.7 GiB). Measured: `df /` free 11 GB before (df -h), 38,823,936,000 bytes = 36.2 GiB after (df -B1). The target was 40 GB: short by 3.8 GiB.

## Refused (not copied, not deleted)

Preflight on all 7 candidates found 27,820 symlinks from dirs that stay on srv into the moved part, so moving the targets would leave them dangling:

| not moved | size | linked from (links) |
|---|---|---|
| /data/tk1055 | 6.9 GB | /data/tk1107c (25118) |
| /data/tk855 | 6.9 GB | /data/tk1107c (1044), /data/tk926 (1044) |
| /data/tk1108 | 6.7 GB | /data/tk1114 (448), /data/tk1112 (116), /data/tk1115 (32), /data/tk1108crit (18) |

## Options to reach 40 GB (not run: outside the brief's list)

- Closed set, preflight 0 links (checked 21.12 with the four moved dirs counted as gone): tk1108 + tk1114 + tk1112 + tk1115 + tk1108crit ≈ 12.2 GB (spec `/root/offload-2026-12-21/spec-ext.json` on srv, minus the four done). Free would be ≈ 47 GiB (model). Cards TK-1114 and TK-1115 are `running`.
- tk1055 + tk855 need /data/tk1107c (44 GB, last modified 15.12, card TK-1107 `running`) moved with them, ≈ 58 GB in all.

Run files on srv: `/root/offload-2026-12-21/` (per-unit logs `a2.log b2.log c2.log`, manifests `man-*.jsonl`, preflight logs).
