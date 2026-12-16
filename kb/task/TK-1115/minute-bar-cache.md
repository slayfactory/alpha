# TK-1115 part M — minute-bar cache (notes)

Owner words: «сперва мы прокачиваем движок сильно» · «уровни должны кешиться если значения не менялись» · «нагружай сервер по максимуму чтобы ускориться».
Type: run (engine speed; the output must be byte-equal; no trading conclusion). Branch `t3/tk1115-minute-bar-cache` (the profile branch `t3/tk1115-engine-window-profile` merged first).

## Answer (измерено, srv, 3 timed runs a cell, engine lock held, quiet machine, outputs and cache on /dev/shm)

**Byte-equal: yes. Wall: no gain beyond noise.** The cache cuts the minute-bar load line of the engine log by 0.8–1.6 s, but the wall of a window does not move by more than the spread of the runs (y08 0.0 s, wb −0.1 s, n1 −0.6 s). Per the brief: not tuned further.

| window | wall m / c / w (median of 3) | load line m / c / w | days read from the cache (w) | cache on disk |
|---|---|---|---|---|
| y08 | 5.9 / 6.6 / **5.9** | 1.9 / 2.0 / 1.1 | 23 749 | 1.37 GB |
| n1 | 5.4 / 5.2 / **4.8** | 2.6 / 1.7 / 1.0 | 16 182 | 0.93 GB |
| wb | 7.8 / 10.8 / **7.7** | 2.4 / 3.2 / 1.5 | 39 487 | 2.28 GB |
| fwd | 8.4 / 9.1 / 7.8 | 1.3 / 2.1 / 1.4 | 0 (full `.b42`, no cache; streamed read only) | 0 |

m = master binary (`/data/tk1115p/alpha-master`, md5 `b4c3fdef126f`); c = new binary `alpha-bars3` (md5 `f17ce92c8261`), cache **cold** (empty directory: every day unpacked and written); w = same binary, cache **warm** (every day read back). `tools/p42/tk1115/bars_proof.sh time`, one unfiltered entry config, no signal cache (as the base 5.5 s of the profile; m on y08 here: 5.9 s, the base met). Runs (wall): y08 m 6.1 5.6 5.9 · c 6.6 7.1 6.6 · w 6.3 5.9 5.8; n1 m 6.5 5.4 5.4 · c 5.2 5.3 4.8 · w 3.8 4.8 4.8; wb m 7.6 7.8 8.3 · c 9.3 11.9 10.8 · w 7.7 6.8 8.2; fwd m 8.1 8.4 8.4 · c 10.3 8.7 9.1 · w 7.8 8.4 7.2. Log `bars/time-final-paired.log`, table by `bars_report.py`.

Where the saved load time went (median seconds, stage = the engine's own lines): load + phase-1 remainder m → w: y08 3.6 → 3.7, n1 3.9 → 2.6, wb 5.0 → 4.3, fwd 3.6 → 3.1; phase 2 and the exit stage the same within noise. On y08 and wb the 0.8–0.9 s gained in the load line comes back as a longer phase 1 after it (y08 1.7 → 2.6 s, wb 2.6 → 2.8 s). **Not traced** (no perf pass on the warm run beside the master); hypotheses, none checked: the load line is the longest of three threads (minute bars, tick-store open, signal-cache open), so the other two set a floor; the page faults of the columns are paid later when the lazy per-coin series are first touched.

## Equality gate (измерено, final binary `alpha-bars3`)

`bars_proof.sh eq`: master binary m, new binary with the switch off a, cold c, warm w; the md5 of `xbatch.json`, `xmask.bin`, `xtable.bin`, `xtable.json` and the phase load counters of all four windows are the same: **m = a = c = w on n1 `7a319032c488`, y08 `df3e438f0d24`, fwd `679cec9c530a`, wb `2dc7a0e1a6c1`** (the same four md5 as the plain-tick-cache proof). Log `bars/eq-final.log`. fwd: the switch only streams its full `.b42` files (522 coins), the cache is not involved (`coins 0`). Not compared: the mapped copy `super/xtable.xm` (carries the mtime). Module tests (srv): `bars42` filter, 11 passed (6 new in `bars42_cache_tests.rs`: cold = warm = plain read; a changed chunk never hits and the others do; damaged / short / long / other-version / other-hash files refused and rewritten; cap stops writing, not reading; two stores of one coin do not share files; streamed full file = whole-file read, cut files error).

## What it is

`P42_BARS=<dir>` (off by default; `P42_BARS_CAP_GB` 4, `P42_BARS_MIN_FREE_GB` 8; code `src/breakout/bars42_cache.rs`, hook in `bars42::read_ref` and `read_b42`). With it: (1) a coin reads its `.m42` by ranges (index, funding rows, the compressed chunks of the window days) instead of the whole file (5–15 MB for 31–80 days of 450–713); (2) a decoded day is kept once as `<dir>/<hash of the .m42 path>/<COIN>/<abs day>.bd` (57 664 bytes, the five columns as `decode_day` gives them); (3) a full `.b42` is read in blocks into the columns (no buffer of the file's size). **Key = the content of the source chunk** (length + CRC-32 + a 64-bit word hash of the compressed bytes + format version), not size or mtime: a changed day can never hit, a touched or rewritten store with the same bytes still hits. Cost of that key: every run reads the window's chunks (~15 KB a day, 5 µs of hashing). Writes: temporary file + `rename`; no checksum of the payload (a flipped bit in a whole, key-correct file is not detected); the cap is the directory size (scanned at the first write) and free space is looked at every 256 writes. The engine log gets one line `bars-cache …: coins, days hit / absent / stale / bad, written, thread-s per stage, dir size`.

## Cold, warm, disk (измерено / модель)

Cold (c) is not faster than master on wall (y08 +0.7 s, wb +3.0 s, n1 −0.2 s): unpacking plus writing 57 KB a day costs more than the ranged read saves. Disk: 1.37 + 0.93 + 2.28 = **4.6 GB for three windows** (57 664 B a coin-day; n1 uses 31 of 80 grid days a coin, y08 49, wb 74: the data end of the window cuts the rest); a cache of all 16 list windows is a model of 10–15 GB (windows share days) and `/data` has 14 GB free, so the default cap 4 GB holds about one big window. All timings read the cache from `/dev/shm` (page cache speed); a disk cache is the same while its files stay in the page cache (not measured: the hook refuses deleting a test cache under `/data`).

## Passes that were wrong (kept in `bars/`, so the next reader does not repeat them)

Passes 1–3 (`time-pass1-compiler-beside.log`, `time-pass2-fixed-order.log`, `time-pass3-rotated-partial.log`) showed w −4…−5 s on y08 / n1 against m. They compared a master run that came right after a run of another variant: the master then loaded in 3.1–6.3 s (y08) against 1.7–2.0 s after a run of its own kind, with the same prewarmed `.m42` files. Pass 1 also had a rustc beside it. The final pass runs every timed cell right after an untimed run of the same variant (`bars_proof.sh` paired protocol, order of the variants rotating by rep, `.m42` prewarmed, a quiet-machine gate: no rustc, busy ≤ 15 %; all 36 timed runs had `quiet=1`).

## Weak points

- Three runs a cell, spreads 0.5–1.5 s (wb c 9.3–11.9); the engine lock was held but other jobs outside the lock ran at 0–13 % busy; load average 4–6 before the chain.
- The cache sits on tmpfs; a disk cache that falls out of the page cache would read at disk speed.
- One entry config, no signal cache, as the base; the list lane (`batch-ext`, 16 windows) and `xcols` were not run through the cache.
- The shift of the saved load time into phase 1 is not explained.

## Next (development paths; a direction, not a closure)

1. Find what phase 1 pays after a warm load (perf of one y08 warm against master, page faults of the columns and the lazy series first touch); if it is the page faults, the lever is memory (reuse of the columns between jobs, a resident engine), not the decode.
2. The restricted universe of the profile (list rows' coins + BTC / ETH: wall 5.6 / 6.7 → 2.6 s on y08, 9.3 / 11.8 → 4.1 s on wb) removes the load for the list lane without any cache; its equality comparator by coin name is still open.
3. Keep `P42_BARS` off by default; the ranged read alone (cold c on n1 −0.2 s, load line 2.6 → 1.7 s) may be worth a switch of its own without the disk.

Repro (srv): `bash tools/p42/tk1115/bars_proof.sh eq <master bin> <new bin> <root on /dev/shm> n1 y08 fwd wb`; `PREWARM=/data/bars/m42 QUIET_MAX=300 bash … time …` (takes the engine lock once for the chain); `python3 tools/p42/tk1115/bars_report.py <log>`; tests `bash tools/vps-check.sh <tree> test bars42`.
