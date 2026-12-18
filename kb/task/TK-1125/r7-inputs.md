# TK-1125 R7 — the inputs of month B (14.09 – 14.10.2026) prepared on srv for every coin the selector arms (executor, 18.12.2026)

Owner words: «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». Label: измерено (counts on files; no strategy cell, no null, no entry engine was run; no fill, money or drawdown of the month exists).
Revised after the critic's F2 (`docs/research/reviews/tk1125-critic-2026-12-18-r7-prereg.md`, branch `t3/tk1125-r7-prereg-critic`): the first export kept the base month's 71 coins (883 windows, 43 coins: a filter fixed by the FOLLOWING month); this one has no filter.
Pipeline = the base month's: `tools/p42/tk1125/wick_entry_export.py ctx` (glue; computes nothing the engines compute) from the stored fit files that cover the whole seen span (`coin-fit/s1/attrs.npz`, `setups/tape/events.npz`, `levers/watch/watch.npz`, `wick-k1/{frozen,skipped}.npz`). Only the month bounds are parameters (env `R7_MS0` / `R7_MS1`, default = the base month); `ONLY` is unset.

## What is on srv (`/data/tk1125/r7-month-b/`, built with `systemd-run` under `flock /data/p42-engine.lock`, `Nice=19`, `MemoryMax=14G`, ≤ 3 threads, no `pkill`)

| item | value |
|---|---|
| context dir (the thesis input) | `/data/tk1125/r7-month-b/ctx` = `windows.tsv`, `tk.tsv`, `rank.tsv`, `natr/<SYM>.f32` |
| month | ms0 = 1 789 344 000 000 (14.09.2026 00:00 UTC), ms1 = 1 791 936 000 000 (14.10.2026 00:00 UTC) |
| windows | **1 291** (src 0 frozen 570, src 1 stood aside 708, src 2 not decided 13); the base month: 1 835 (706 / 1 129 / 0) |
| coins with windows | **86** (the base month: 71) = 43 of the base month's 71 (883 windows) + 43 not armed in the base month (408 windows) |
| windows crossing the month edges | 4 end after ms1 (1000RATS, APR, GTC, Q); 2 start before ms0 (POWER 13.09.2026 23:33, VTHO 13.09.2026 23:00) |
| tick-store day files the slices need (`[D − 7 200 000 ms, wend + 660 000 ms]`) and missing | **0 days, 0 coins** (the check lists every missing day per coin with the windows it hits; the list is empty) |
| NATR at the minute of each window start, NaN or no file | **0** of 1 291 |
| `tk.tsv` / `rank.tsv` / `natr/` coins | 86 / 86 / 86 files; every coin of the windows is in each |
| md5 | windows.tsv `25bbb659acd7ade36b45c275e9cb3e1d` · tk.tsv `ddcac59ca1268b7088e75da852e5bda8` · rank.tsv `d03b696f9610f3d13afc7f4efabff2de` · natr/ (names + file md5s) `6b8442be6bbeb7f665465c229ef7e402` |
| beside (description): the 71-coin filter | `/data/tk1125/r7-month-b/ctx-71sub`: 883 windows, 43 coins, md5 windows.tsv `25b355e0302e24f3aeecb003d1b76a70` (the first export of this task, moved from `ctx`) |
| capitals | none prepared: by the prereg (F3) each coin's capital = the most `ctrl-live` positions open at one instant × 500 $, computed from B's own fills before any dd or money is read; the base month's capitals (`r7-capitals.csv`, 62 coins) are a beside line only |
| wall | export 35 s (one Python process, 3 threads allowed), check 26 s |

**Blind check of the exporter:** with the month constants moved to env, the exporter run with its defaults and no `ONLY` reproduces the stored base-month context byte for byte (`diff -rq` of `windows.tsv`, `tk.tsv`, `rank.tsv`, `natr/`: empty; 71 coins, 1 835 windows). So month B was cut by the same code that cut the base month, and the 86-coin context is the base month's rule (all armed windows of the month) on B.

**Coins missing in tape: none.** Counted per coin by `r7_inputs_check.py`: 0 of 86 coins need a tick-store day file that is absent, 0 windows are affected. Windows per coin: `inputs-check.out` (the largest: BR 135, AKE 107, AIN 70, AGT 47, BULLA 46, Q 45, LYN 43, MOVR 43, UAI 43, LUMIA 34, SAGA 33). **The 43 new coins (408 windows):** 1000000BOB ACE AGLD AIO ALCH ARPA ASR B2 BEL C F FF FHE FLOCK FORM GRIFFAIN GUN H HEI HEMI IOTX KERNEL KGEN LSK LUMIA M MYX NAORIS PIXEL PORTAL POWER PROMPT PUMPBTC RESOLV SAGA SCR SYN TAKE UB USELESS VTHO YB 币安人生. **Coins of the base month's 71 with NO window in B (28):** ACT ARIA AVA BLUAI B DODOX DUSK EPIC ESPORTS HAEDAL HMSTR HOT ICNT INIT IRYS LAB LIGHT ON PARTI TAG THE TLM TRUTH TST XAN XNY XPIN ZEREBRO. They trade nothing in B. Of the coins named in the base month's episodes: PTB (14 windows), UAI (43), Q (45), LYN (43), AGT (47), SIREN (4) are in B; IRYS and EPIC are not.

## Files in this directory (`kb/task/TK-1125/r7/`)

`windows-b.tsv` (copy of the 86-coin windows, md5 above), `inputs-check.out` (output of `check-all.sh`: the 86-coin context, the 71-coin subset, the stored base context, B by the base coin list, the regeneration check), `export-all.sh`, `check-all.sh` (the two srv scripts, as run). The first export's files, kept: `windows-b-71sub.tsv`, `inputs-check-71sub.out`, `export-71sub.sh`, `check-71sub.sh` (`export-71sub.sh` wrote `ctx`; the directory is now `ctx-71sub`). Glue: `tools/p42/tk1125/wick_entry_export.py` (month from env), `r7_inputs_check.py` (now lists every missing day per coin), `r7_month_avail.py`.

## Not prepared (listed for the run brief, not done here: this task prepared inputs only)

1. `alpha-wickentry` writes `MS0` / `MS1` as constants (`src/wickentry/run.rs:28-29`) into the fills file's `#meta`; the walker reads them (`src/wickwalk/run.rs:360-363`). They must be parameters before B can run (the day constants `DAY0` / `DAY1` stay: B lies inside them) — the work of the engine-merge task.
2. Entries dated at or after ms1 (the four straddling windows, up to 14.10.2026 01:21 UTC) are dropped before the walker; the base month's 2 fills with `t_in` < ms0 (1000RATSUSDT, seen) stay in B by the prereg § 7; B's own fills with `t_in` < ms0 (the POWER and VTHO windows) stay, as in the base month.
3. The second line's (R2 W60 / 2 %) entry engine is not in Rust: «not run: entry engine not ported».
4. The binaries for the run (built from `t3/tk1125-mtm-selection-null-ci`, now on master), their md5, and the base-month equality re-check through them (prereg § 7).
5. The capital count (open `ctrl-live` positions at one instant per coin) is not in Rust; the entries run in two passes (prereg § 7, blocker 4). **Done 18.12.2026:** `alpha-wick capital` (`r7/capital-count.md`); the entries still run in two passes.
