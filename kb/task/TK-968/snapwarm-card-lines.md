# TK-968 968-A — card lines for the critic's P-2 read (computed from the srv outputs, nothing recomputed)

## (a) The setups behind the tape-gate share (table A2): |Δ| > 20 % of the stored value, both frames finite

Per feature and moment: setups beyond 20 % / n both finite (share). Zero cells omitted.

| feature | moment | setups beyond 20 % | n both | share |
|---|---|---|---|---|
| sell60 | signal − 3 min | 3 | 344 | 1 % |
| buy60 | signal − 3 min | 3 | 344 | 1 % |
| ntr3 | signal | 1 | 344 | 0 % |
| sell60 | signal | 4 | 344 | 1 % |
| buy60 | signal | 4 | 344 | 1 % |
| sell3_ns | signal | 3 | 344 | 1 % |
| bbL_N | signal | 1 | 344 | 0 % |
| imb1_10 | signal | 1 | 343 | 0 % |
| sell60 | entry (signal + 4 ms) | 1 | 105 | 1 % |

Distinct setups: 6; setup × feature × moment cells: 21.

| setup (symbol · signal t ms · UTC) | class | moment | feature | stored | warm | \|Δ\| ÷ stored | warm status at the moment | warm age, min | snapshots ignored | frame used: lag behind the moment, s (stored / warm) |
|---|---|---|---|---|---|---|---|---|---|---|
| AKEUSDT · 1785493630946 · 31.07 10:27:10 | stop | entry (signal + 4 ms) | sell60 | 2247.45 | 1736.24 | 23 % | chain break before the moment ×1 | 62.4 | 1 | 0.00 / 0.00 |
| AKEUSDT · 1785493630946 · 31.07 10:27:10 | stop | signal | sell60 | 2247.45 | 1736.24 | 23 % | chain break before the moment ×1 | 62.4 | 1 | 0.00 / 0.00 |
| AKEUSDT · 1785493630946 · 31.07 10:27:10 | stop | signal − 3 min | sell60 | 6288.48 | 4858.09 | 23 % | chain break before the moment ×1 | 59.4 | 1 | 0.00 / 0.00 |
| BTWUSDT · 1785280783022 · 28.07 23:19:43 | touch | signal | buy60 | 569.15 | 439.492 | 23 % | chain break before the moment ×1 | 42.3 | 1 | 0.00 / 0.00 |
| BTWUSDT · 1785280783022 · 28.07 23:19:43 | touch | signal | sell60 | 1471.86 | 1152.71 | 22 % | chain break before the moment ×1 | 42.3 | 1 | 0.00 / 0.00 |
| BTWUSDT · 1785280783022 · 28.07 23:19:43 | touch | signal − 3 min | buy60 | 53.6695 | 41.4431 | 23 % | chain break before the moment ×1 | 39.3 | 1 | 0.00 / 0.00 |
| BTWUSDT · 1785280783022 · 28.07 23:19:43 | touch | signal − 3 min | sell60 | 85.1158 | 66.6597 | 22 % | chain break before the moment ×1 | 39.3 | 1 | 0.00 / 0.00 |
| INJUSDT · 1794691095761 · 14.11 21:18:15 | touch | signal | bbL_N | 0.121494 | 3.12847 | 2475 % | partial (unverified 1800 s); chain break before the moment ×1; unverified span over the moment; warm frame bad-flagged | 2.7 | 5 | 0.00 / 163.50 |
| INJUSDT · 1794691095761 · 14.11 21:18:15 | touch | signal | buy60 | 28.4324 | 74.7095 | 163 % | partial (unverified 1800 s); chain break before the moment ×1; unverified span over the moment; warm frame bad-flagged | 2.7 | 5 | 0.00 / 163.50 |
| INJUSDT · 1794691095761 · 14.11 21:18:15 | touch | signal | imb1_10 | 0.0731752 | -0.0899592 | 223 % | partial (unverified 1800 s); chain break before the moment ×1; unverified span over the moment; warm frame bad-flagged | 2.7 | 5 | 0.00 / 163.50 |
| INJUSDT · 1794691095761 · 14.11 21:18:15 | touch | signal | ntr3 | 472 | 267 | 43 % | partial (unverified 1800 s); chain break before the moment ×1; unverified span over the moment; warm frame bad-flagged | 2.7 | 5 | 0.00 / 163.50 |
| INJUSDT · 1794691095761 · 14.11 21:18:15 | touch | signal | sell3_ns | 0.0621625 | 0.0287162 | 54 % | partial (unverified 1800 s); chain break before the moment ×1; unverified span over the moment; warm frame bad-flagged | 2.7 | 5 | 0.00 / 163.50 |
| INJUSDT · 1794691095761 · 14.11 21:18:15 | touch | signal | sell60 | 32.5897 | 107.654 | 230 % | partial (unverified 1800 s); chain break before the moment ×1; unverified span over the moment; warm frame bad-flagged | 2.7 | 5 | 0.00 / 163.50 |
| LUMIAUSDT · 1782165038445 · 22.06 21:50:38 | touch | signal | buy60 | 29.6809 | 43.1869 | 46 % | chain break before the moment ×1 | 68.3 | 1 | 0.00 / 0.00 |
| LUMIAUSDT · 1782165038445 · 22.06 21:50:38 | touch | signal | sell60 | 25.7244 | 45.982 | 79 % | chain break before the moment ×1 | 68.3 | 1 | 0.00 / 0.00 |
| LUMIAUSDT · 1782165038445 · 22.06 21:50:38 | touch | signal − 3 min | buy60 | 22.9697 | 33.4218 | 46 % | chain break before the moment ×1 | 65.3 | 1 | 0.00 / 0.00 |
| LUMIAUSDT · 1782165038445 · 22.06 21:50:38 | touch | signal − 3 min | sell60 | 37.1575 | 66.4186 | 79 % | chain break before the moment ×1 | 65.3 | 1 | 0.00 / 0.00 |
| QUSDT · 1778845976386 · 15.05 11:52:56 | touch | signal | sell3_ns | 0.22163 | 0.129252 | 42 % | chain break before the moment ×1 | 55.6 | 2 | 0.00 / 0.00 |
| STARUSDT · 1778826096225 · 15.05 06:21:36 | touch | signal | buy60 | 9156.84 | 16390.9 | 79 % | chain break before the moment ×1 | 61.3 | 1 | 0.00 / 0.00 |
| STARUSDT · 1778826096225 · 15.05 06:21:36 | touch | signal | sell3_ns | 1.14928 | 1.46461 | 27 % | chain break before the moment ×1 | 61.3 | 1 | 0.00 / 0.00 |
| STARUSDT · 1778826096225 · 15.05 06:21:36 | touch | signal − 3 min | buy60 | 2407.76 | 4309.92 | 79 % | chain break before the moment ×1 | 58.3 | 1 | 0.00 / 0.00 |

Warm status in the whole warm pass (360 windows): ok 333, partial 27; with a chain break between the replay start and the signal: 63.

### Check: the warm features of these setups are not taken from the stored store

Marks of the run (UTC): prep 09.12 11:37:21, extract 09.12 14:17:53, feat 09.12 16:14:31.

**AKEUSDT 1785493630946 — no stored data on the warm side**

- ok  warm meta line carries the extractor's marker (`nosnap`, `snaps_ignored_rel_w0`)
- ok  warm meta line = warm feature row (i = 50: AKEUSDT 1785493630946)
- ok  warm hour file AKEUSDT/2026-07-31-10~1785493630946.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note AKEUSDT/2026-07-31-10~1785493630946.tk955: bytes identical to the stored hour file 2026-07-31-10.tk955 (5842912 / 5842912 bytes)
- ok  warm hour file AKEUSDT/2026-07-31-11~1785493630946.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note AKEUSDT/2026-07-31-11~1785493630946.tk955: bytes identical to the stored hour file 2026-07-31-11.tk955 (7648726 / 7648726 bytes)
- ok  warm normals n/AKEUSDT-1785493630946.npz: written by the warm run (same conditions)
- ok  warm feature file f/50.npz: written by the warm feature pass (regular file, one link, inside the warm feature tree, mtime between the end of the extraction and the end of the feature pass)
- ok  the warm frames cache holds exactly the rows of that warm feature file (same τ, every cell)
- ok  warm feature cells differ from the stored ones (364766 of 668136 cells; τ grid equal: True) — not the stored store

**BTWUSDT 1785280783022 — no stored data on the warm side**

- ok  warm meta line carries the extractor's marker (`nosnap`, `snaps_ignored_rel_w0`)
- ok  warm meta line = warm feature row (i = 33: BTWUSDT 1785280783022)
- ok  warm hour file BTWUSDT/2026-07-28-23~1785280740000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note BTWUSDT/2026-07-28-23~1785280740000.tk955: bytes differ from the stored hour file 2026-07-28-23.tk955 (1903347 / 1903590 bytes)
- ok  warm hour file BTWUSDT/2026-07-29-00~1785280740000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note BTWUSDT/2026-07-29-00~1785280740000.tk955: bytes identical to the stored hour file 2026-07-29-00.tk955 (1588403 / 1588403 bytes)
- ok  warm normals n/BTWUSDT-1785280740000.npz: written by the warm run (same conditions)
- ok  warm feature file f/33.npz: written by the warm feature pass (regular file, one link, inside the warm feature tree, mtime between the end of the extraction and the end of the feature pass)
- ok  the warm frames cache holds exactly the rows of that warm feature file (same τ, every cell)
- ok  warm feature cells differ from the stored ones (79452 of 236324 cells; τ grid equal: True) — not the stored store

**INJUSDT 1794691095761 — no stored data on the warm side**

- ok  warm meta line carries the extractor's marker (`nosnap`, `snaps_ignored_rel_w0`)
- ok  warm meta line = warm feature row (i = 264: INJUSDT 1794691095761)
- ok  warm hour file INJUSDT/2026-11-14-21~1794691080000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note INJUSDT/2026-11-14-21~1794691080000.tk955: bytes differ from the stored hour file 2026-11-14-21.tk955 (4449466 / 4451220 bytes)
- ok  warm hour file INJUSDT/2026-11-14-22~1794691080000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note INJUSDT/2026-11-14-22~1794691080000.tk955: bytes differ from the stored hour file 2026-11-14-22.tk955 (3377381 / 3375278 bytes)
- ok  warm normals n/INJUSDT-1794691080000.npz: written by the warm run (same conditions)
- ok  warm feature file f/264.npz: written by the warm feature pass (regular file, one link, inside the warm feature tree, mtime between the end of the extraction and the end of the feature pass)
- ok  the warm frames cache holds exactly the rows of that warm feature file (same τ, every cell)
- ok  warm feature cells differ from the stored ones (122106 of 236324 cells; τ grid equal: True) — not the stored store

**LUMIAUSDT 1782165038445 — no stored data on the warm side**

- ok  warm meta line carries the extractor's marker (`nosnap`, `snaps_ignored_rel_w0`)
- ok  warm meta line = warm feature row (i = 270: LUMIAUSDT 1782165038445)
- ok  warm hour file LUMIAUSDT/2026-06-22-21~1782165000000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note LUMIAUSDT/2026-06-22-21~1782165000000.tk955: bytes differ from the stored hour file 2026-06-22-21.tk955 (1731155 / 1731081 bytes)
- ok  warm hour file LUMIAUSDT/2026-06-22-22~1782165000000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note LUMIAUSDT/2026-06-22-22~1782165000000.tk955: bytes differ from the stored hour file 2026-06-22-22.tk955 (868555 / 868543 bytes)
- ok  warm normals n/LUMIAUSDT-1782165000000.npz: written by the warm run (same conditions)
- ok  warm feature file f/270.npz: written by the warm feature pass (regular file, one link, inside the warm feature tree, mtime between the end of the extraction and the end of the feature pass)
- ok  the warm frames cache holds exactly the rows of that warm feature file (same τ, every cell)
- ok  warm feature cells differ from the stored ones (121834 of 236324 cells; τ grid equal: True) — not the stored store

**QUSDT 1778845976386 — no stored data on the warm side**

- ok  warm meta line carries the extractor's marker (`nosnap`, `snaps_ignored_rel_w0`)
- ok  warm meta line = warm feature row (i = 331: QUSDT 1778845976386)
- ok  warm hour file QUSDT/2026-05-15-11~1778845920000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note QUSDT/2026-05-15-11~1778845920000.tk955: bytes differ from the stored hour file 2026-05-15-11.tk955 (1120418 / 1120763 bytes)
- ok  warm hour file QUSDT/2026-05-15-12~1778845920000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note QUSDT/2026-05-15-12~1778845920000.tk955: bytes differ from the stored hour file 2026-05-15-12.tk955 (1435697 / 1435482 bytes)
- ok  warm normals n/QUSDT-1778845920000.npz: written by the warm run (same conditions)
- ok  warm feature file f/331.npz: written by the warm feature pass (regular file, one link, inside the warm feature tree, mtime between the end of the extraction and the end of the feature pass)
- ok  the warm frames cache holds exactly the rows of that warm feature file (same τ, every cell)
- ok  warm feature cells differ from the stored ones (121252 of 236324 cells; τ grid equal: True) — not the stored store

**STARUSDT 1778826096225 — no stored data on the warm side**

- ok  warm meta line carries the extractor's marker (`nosnap`, `snaps_ignored_rel_w0`)
- ok  warm meta line = warm feature row (i = 339: STARUSDT 1778826096225)
- ok  warm hour file STARUSDT/2026-05-15-06~1778826060000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note STARUSDT/2026-05-15-06~1778826060000.tk955: bytes differ from the stored hour file 2026-05-15-06.tk955 (1163659 / 1163659 bytes)
- ok  warm hour file STARUSDT/2026-05-15-07~1778826060000.tk955: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)
- note STARUSDT/2026-05-15-07~1778826060000.tk955: bytes differ from the stored hour file 2026-05-15-07.tk955 (1278055 / 1278055 bytes)
- ok  warm normals n/STARUSDT-1778826060000.npz: written by the warm run (same conditions)
- ok  warm feature file f/339.npz: written by the warm feature pass (regular file, one link, inside the warm feature tree, mtime between the end of the extraction and the end of the feature pass)
- ok  the warm frames cache holds exactly the rows of that warm feature file (same τ, every cell)
- ok  warm feature cells differ from the stored ones (114551 of 236324 cells; τ grid equal: True) — not the stored store

**Result: 6 setups checked, none has warm features taken from the stored store.**

## (b) Setups with ALL feature columns bit-equal, warm vs stored (NaN against NaN counts as equal; setups with a frame on both sides)

| moment | setups | frame on both sides | all 188 columns bit-equal | all 164 features bit-equal (shape flags aside) | differing columns per setup p50 / p90 / max |
|---|---|---|---|---|---|
| signal − 3 min | 360 | 344 | **286** | 286 | 0 / 67 / 95 |
| signal | 360 | 344 | **279** | 279 | 0 / 77 / 159 |
| entry (signal + 4 ms) | 112 | 105 | **86** | 86 | 0 / 78 / 100 |

At the signal: **279 of 344** setups with a frame on both sides have all 188 columns bit-equal (344 of the 360 compared; the others have no warm frame at the signal, bad-flagged). Columns that differ in most setups at the signal (feature · setups where it differs):

| feature | family | setups where it differs |
|---|---|---|
| park_wall_blink | combo | 52 |
| za_n | depth | 51 |
| da50_m | depth | 49 |
| za_m | depth | 49 |
| add_bnear_30 | flow | 49 |
| cancel_anear_10 | flow | 49 |
| refill_bnear_30 | iceberg | 49 |
| baq | queue | 49 |
