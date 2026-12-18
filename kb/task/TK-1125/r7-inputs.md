# TK-1125 R7 — the inputs of month B (14.09 – 14.10.2026) prepared on srv (executor, 18.12.2026)

Owner words: «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». Label: измерено (counts on files; no strategy cell, no null, no entry engine was run; no fill, money or drawdown of the month exists).
Pipeline = the base month's: `tools/p42/tk1125/wick_entry_export.py ctx` (glue; computes nothing the engines compute) from the stored fit files that cover the whole seen span (`coin-fit/s1/attrs.npz`, `setups/tape/events.npz`, `levers/watch/watch.npz`, `wick-k1/{frozen,skipped}.npz`). Only the month bounds changed (env `R7_MS0` / `R7_MS1`, default = the base month); `ONLY` = the 71 base coins.

## What is on srv (`/data/tk1125/r7-month-b/`, built with `systemd-run` under `flock /data/p42-engine.lock`, `Nice=19`, `MemoryMax=14G`, ≤ 3 threads, no `pkill`)

| item | value |
|---|---|
| context dir | `/data/tk1125/r7-month-b/ctx` = `windows.tsv`, `tk.tsv`, `rank.tsv`, `natr/<SYM>.f32` |
| month | ms0 = 1 789 344 000 000 (14.09.2026 00:00 UTC), ms1 = 1 791 936 000 000 (14.10.2026 00:00 UTC) |
| windows | **883** (src 0 frozen 426, src 1 stood aside 448, src 2 not decided 9); the base month: 1 835 (706 / 1 129 / 0) |
| coins with windows | **43** of the 71 base coins (the base month: 71) |
| windows straddling the month end | 4 (1000RATS, APR, GTC, Q: the same four windows that start before the base month) |
| tick-store day files the slices need (`[D − 7 200 000 ms, wend + 660 000 ms]`) and missing | **0** |
| NATR at the minute of each window start, NaN or no file | **0** of 883 |
| `tk.tsv` / `rank.tsv` / `natr/` coins | 43 / 43 / 43 files; every coin of the windows is in each |
| md5 | windows.tsv `25b355e0302e24f3aeecb003d1b76a70` · tk.tsv `f337dc0d9ae8c9df8de44e3d625e3eca` · rank.tsv `8bcd9b395e78e22d714ff46514c5fb00` · natr/ (names + file md5s) `362a36e5dadff2482043437e73acdf02` |
| capitals | `r7-capitals.csv` (the base month's, 62 coins, md5 `5b40064cf5201f2ee225d44a79281f29`); the 9 coins without a row take 5 000 $ |
| wall | export 15 s (3 threads allowed, one Python process), check 25 s |

**Blind check of the exporter:** with the month constants moved to env, the exporter run with its defaults and no `ONLY` reproduces the stored base-month context byte for byte (`diff -rq` of `windows.tsv`, `tk.tsv`, `rank.tsv`, `natr/`: empty; 71 coins, 1 835 windows). So month B was cut by the same code that cut the base month.

**Coins of the 71 with NO window in B (28):** ACT ARIA AVA BLUAI B DODOX DUSK EPIC ESPORTS HAEDAL HMSTR HOT ICNT INIT IRYS LAB LIGHT ON PARTI TAG THE TLM TRUTH TST XAN XNY XPIN ZEREBRO. They trade nothing in B. Of the coins named in the base month's episodes: PTB (14 windows), UAI (43), Q (45), LYN (43), AGT (47), SIREN (4) are in B; IRYS and EPIC are not.
**With windows (43):** 1000RATS 4 AGT AIN AIOT AKE APR ARC BEAT BLESS BR BTR BULLA CLO CROSS CYBER ERA EVAA FOLKS GTC G HANA IDOL JCT KOMA LYN MITO MOVR NIL NOM ONE PLAY PROM PTB Q SIREN SOLV SOPH TA TOWNS UAI VELVET ZIL (each + `USDT`).

## Files in this directory (`kb/task/TK-1125/r7/`)

`windows-b.tsv` (copy of the windows, md5 above), `inputs-check.out` (output of `r7_inputs_check.py` for B, the stored base context and the regeneration check), `export.sh`, `check.sh` (the two srv scripts, as run). Glue: `tools/p42/tk1125/wick_entry_export.py` (month from env), `r7_inputs_check.py`, `r7_month_avail.py`.

## Not prepared (listed for the run brief, not done here: this task prepared inputs only)

1. `alpha-wickentry` writes `MS0` / `MS1` as constants (`src/wickentry/run.rs:28-29`) into the fills file's `#meta`; the walker reads them (`src/wickwalk/run.rs:360-363`). They must be parameters before B can run (the day constants `DAY0` / `DAY1` stay: B lies inside them).
2. Entries dated at or after ms1 (the four straddling windows, up to 14.10.2026 01:21 UTC) are dropped before the walker; the base month's 2 fills with `t_in` < ms0 stay in the base month.
3. The second line's (R2 W60 / 2 %) entry engine is not in Rust.
4. The binaries for the run (built from `t3/tk1125-mtm-selection-null-ci`, md5 recorded), and the base-month equality re-check through them (prereg § 7).
