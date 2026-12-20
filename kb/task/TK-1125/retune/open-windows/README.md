# TK-1125: the tune windows without the pre-axis filters of ours, and what each one removes

Owner words: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки».
Scope: counts only. No walker, no retune run, no money, Feb – Jul not read. Source of the rows: `tk1125-turbo-critic-2026-12-20-code-drop-audit.md` (C1, D4, D7), master @ 7df58eee9; code: commits 05effbf7c, 8ecde792d on `t3/tk1125-open-tune-windows`.

## Result (измерено; windows that START 01.10 – 18.12.2026, one open build over 12.12.2025 – 18.12.2026)

**Of 12 685 armed windows with tape, the stored rules keep 4 182 (33.0 %) and remove 8 503 (67.0 %): D7 the «top 20, 24 h» selector 6 442 (60.6 % of the 10 624 windows that have ≥ 6 known bursts), D4 the «6 known bursts» rule 2 061, C1 the six-bursts-per-coin floor 0 on its own (it acts only together with D4: 1 628 of the 2 061 sit in 85 coins with < 6 bursts over the run).**
The audit's 6 436 of 10 624 (60.6 %) is reproduced: 6 442 of 10 624 by month of `D` (the audit cut windows that overlap the month, 4 188 kept; here 4 182 by `D`).

| by month of `D` | Oct | Nov | Dec 1–18 | all |
|---|---|---|---|---|
| armed windows (rows) | 5 497 | 4 872 | 3 555 | 13 924 |
| no ladder (status −1: < 2 known depths) | 518 | 108 | 188 | 814 |
| no selector arms a second (−2) | 137 | 121 | 91 | 349 |
| tape missing / short (1 / 2) | 15 / 17 | 0 / 0 | 22 / 22 | 37 / 39 |
| **run (status 0)** | 4 810 | 4 643 | 3 232 | **12 685** |
| run, < 6 known bursts at `D` (D4 removes) | 1 097 | 596 | 368 | 2 061 |
| run, ≥ 6 known bursts | 3 713 | 4 047 | 2 864 | 10 624 |
| … the selector «top 20, 24 h» arms (kept) | 1 517 | 1 636 | 1 029 | **4 182** |
| … it does not (D7 removes) | 2 196 | 2 411 | 1 835 | 6 442 |
| run, coin < 6 bursts over the run (C1) | 886 | 418 | 324 | 1 628 |

### By known bursts at the window start (all three months)

| known bursts | windows | no ladder | no selector | no tape / short | **run** | run, top-20 arms | run, top-20 does not | run, coin < 6 bursts |
|---|---|---|---|---|---|---|---|---|
| 0 | 40 | 40 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1 | 557 | 557 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2 | 506 | 175 | 18 | 11 | 302 | 96 | 206 | 301 |
| 3 | 473 | 27 | 18 | 0 | 428 | 142 | 286 | 397 |
| 4 | 609 | 15 | 24 | 0 | 570 | 191 | 379 | 451 |
| 5 | 793 | 0 | 32 | 0 | 761 | 212 | 549 | 479 |
| 6 + | 10 946 | 0 | 257 | 65 | **10 624** | 4 182 | 6 442 | 0 |
| all | 13 924 | 814 | 349 | 76 | 12 685 | 4 823 | 7 862 | 1 628 |

### The same on known catalogue wicks (strictly before `D`, the candle close `tk`; a burst merges wicks ≤ 10 min apart and is known 20 min after its last wick)

| known wicks | windows | no ladder | no selector | no tape / short | **run** | run, top-20 arms | run, top-20 does not | run, coin < 6 bursts |
|---|---|---|---|---|---|---|---|---|
| 0 | 40 | 40 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1 | 529 | 529 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2 | 488 | 170 | 18 | 11 | 289 | 91 | 198 | 288 |
| 3 | 443 | 41 | 17 | 0 | 385 | 130 | 255 | 356 |
| 4 | 556 | 33 | 22 | 0 | 501 | 159 | 342 | 408 |
| 5 | 681 | 0 | 27 | 0 | 654 | 187 | 467 | 431 |
| 6 + | 11 187 | 1 | 265 | 65 | 10 856 | 4 256 | 6 600 | 145 |
| all | 13 924 | 814 | 349 | 76 | 12 685 | 4 823 | 7 862 | 1 628 |

Per month and for both kinds: `counts.md`, `counts-month.tsv` (month × kind × class, 14 count columns).

### The three rules in every combination (windows that run and stay; D7 = only a window the selector «top 20, 24 h» arms, C1 = coin ≥ 6 bursts over the run, D4 = ≥ 6 known bursts at `D`)

| rules off | Oct | Nov | Dec 1–18 | all | coins with a window |
|---|---|---|---|---|---|
| none (the stored rules) | 1 517 | 1 636 | 1 029 | 4 182 | 133 |
| D7 | 3 713 | 4 047 | 2 864 | 10 624 | 141 |
| C1 | 1 517 | 1 636 | 1 029 | 4 182 | 133 |
| D4 | 1 596 | 1 708 | 1 039 | 4 343 | 134 |
| D7 + C1 | 3 713 | 4 047 | 2 864 | 10 624 | 141 |
| D7 + D4 | 3 924 | 4 225 | 2 908 | 11 057 | 141 |
| C1 + D4 | 1 842 | 1 824 | 1 157 | 4 823 | 206 |
| D7 + C1 + D4 (open) | 4 810 | 4 643 | 3 232 | **12 685** | **226** |

Reading: C1 alone adds 0 (a window with ≥ 6 known bursts needs a coin with ≥ 6 bursts). D4 alone adds 161, D7 alone 6 442; C1 + D4 add 641 windows and 73 coins; the three together +8 503 windows and +93 coins (133 → 226).

### Coins (`counts-coin.tsv`: bursts and wicks over the run, windows that run by known bursts, by known wicks, in / out of the top-20 selector, kept, by month)

388 coins have ≥ 1 burst; 172 have ≥ 6 bursts (the stored C1), 185 have ≥ 6 catalogue wicks. 226 coins have a window that runs in the range; 93 of them keep none under the stored rules: 85 fail C1, 8 pass C1 but lose every window to D7 / D4.

| bursts over the run | coins | coins with a window that runs | windows that run | run, top-20 arms | kept by the stored rules |
|---|---|---|---|---|---|
| 1 | 65 | 0 | 0 | 0 | 0 |
| 2 | 53 | 13 | 144 | 37 | 0 |
| 3 | 29 | 19 | 355 | 94 | 0 |
| 4 | 35 | 25 | 477 | 171 | 0 |
| 5 | 34 | 28 | 652 | 178 | 0 |
| 6 – 9 | 59 | 38 | 1 191 | 417 | 271 |
| 10 – 19 | 56 | 49 | 2 741 | 983 | 968 |
| 20 + | 57 | 54 | 7 125 | 2 943 | 2 943 |

Largest losers (windows that run → kept): AGTUSDT 626 → 313, AKEUSDT 411 → 185, BULLAUSDT 369 → 145, EVAAUSDT 352 → 137, AINUSDT 396 → 200.

### The context of the open build (`alpha-wickwin ctx`, cut by overlap with the month)

Oct 4 816, Nov 4 655, Dec 1–18 3 241 windows (12 712; the stored tune contexts 4 188). **As cut by the first open build** `dfl` (the coin's own floor) was `nan` in 766 / 332 / 205 = 1 303 of them, exactly the windows with 2 – 4 known bursts (src 2, «not decided»; nk 5 carries a floor), and the entry engines skip a window with a `nan` floor (`wickentry/io.rs`, status 4; audit D12): those 1 303 windows would not have run. **Run G fixes this (verifier fix 1, `kb/task/TK-1125/retune/README.md` § Run G): in the open variant the ctx computes the floor from every known burst once a ladder exists (2 or more finite positive depths), the sidecar `windows-open.tsv` gets a label column `fl_n` (the depths the floor is the 15 % quantile of; 0 = no floor), and the retune driver skips only the cells that read the floor, under a counter printed in `run.json`; the stored rule (5 known bursts, no `fl_n`) is untouched without `selmask`.**

## What was built

- `alpha-wickwin build`: `--all-armed` (D7 off: the frozen / skipped sets hold every armed window with tape, `decide::sets_with`), `--coin-min-bursts N` (C1; default 6, `1` = every coin with a burst), `--min-known N` (D4; `0` keeps every armed window, fewer than 2 known = status −1), `--cols` (columns only), `--open` = `--all-armed --coin-min-bursts 1 --min-known 0 --cols`. Defaults unchanged.
- Columns (only with `--cols` / `--open`): `windows.tsv` + `nw` (catalogue wicks before `D`), `nb_run`, `nw_run` (the coin's bursts / wicks over the run), `selmask` (bit i = selector i arms ≥ 1 second; 0 no list 24 h, **1 top 20 24 h = the D7 selector**, 2 top 20 72 h, 3 top 20 60 min, 4 / 5 top 20 with 2 / 3 wicks, 6 own bursts mostly A, 7 last wick returned, 8 top 10, 9 top 40), `sel_nolist`, `sel_top20`, `sel_top40`; `nk` (known bursts at `D`) was already a column, but D4 left no row for a window under the floor. `frozen.tsv` / `skipped.tsv` + `selmask`. `ctx` writes the sidecar `windows-open.tsv` (`coin sym D wend nk nw selmask fl_n`; `fl_n` added in run G, see § The context of the open build); its `windows.tsv` keeps the six columns the entry engines read, and in the open variant its `dfl` is no longer `nan` for 2 – 4 known bursts.
- `alpha-wickwin count --wins DIR --inputs DIR --out DIR --from DAY --to DAY [--base DIR]`: the tables above; with `--base` (the default build of the same inputs) the open table reduced by D4 + C1 + D7 is compared with the default's armed rows and its frozen / skipped sets.
- Flag semantic: D7 off does not widen the arm (D1: a wick's 24 h, or 72 h inside the top 20 of the hour, stays); it stops the context from keeping only the windows in which the main selector arms a second.

## Checks

- Default build byte-identical to the stored `out-c18-v2` on the whole run (12.12.2025 – 18.12.2026): `windows.tsv` 39 813 lines, `frozen.tsv` 6 128, `skipped.tsv` 6 733, `bf.tsv` 9 256 (`wall.txt`; stronger than the one month asked). The code that builds the windows is the same in 05effbf7c (this run) and 8ecde792d (only `count`, its tests and the script changed after).
- The open table reduced by D4 + C1 gives the default's 36 341 armed rows with equal statuses (EQUAL), and reduced by D7 as well its 12 859 frozen + skipped windows with equal decisions (EQUAL): the open build contains the stored build and removes nothing from it.
- Tests: `bash tools/vps-check.sh . test wickwin` 31 passed (05effbf7c and 8ecde792d): switch defaults; D4 off keeps the stored rows in order plus ids 0 – 6 with known counts 0, 1, 2, 2, 3, 4, 4; selector masks for rank 0 / 5 / 15; the mask changes no row and reaches no-ladder windows only when recorded; D7 off keeps a window the selector does not arm with the same decision; the driver's open columns leave the stored ones byte for byte; C1 floors 8 / 7 / 1 / 0; the context sidecar with `windows.tsv` unchanged; the counts on a hand-made table and the check against a default build. `cargo fmt --check` clean.

## Walls (измерено, srv, engine lock, `systemd-run` MemoryMax 40G, 8 threads)

| step | wall |
|---|---|
| default build (byte-compared) | 147.2 s (stored 147.0 s) |
| open build | 131.6 s |
| `count` (with the base check) | 0.4 s (a second run 34.4 s was mostly the lock wait) |
| context cuts Oct / Nov / Dec 1–18 | 3.0 / 2.2 / 2.4 s (NATR files 289 / 252 / 234 MB, deleted after counting: the disk is 94 % full) |
| whole unit | 4 min 47.5 s, peak 7.5 GB |

Speed base 147 – 220 s window build, 59.3 s for 39 context cuts: met (131.6 – 147.2 s; 7.6 s for three cuts).

## Command

```
flock /data/p42-engine.lock systemd-run --unit=tk1125-open-windows --collect --wait --pipe -p MemoryMax=40G -p Nice=19 \
  -E BIN=/data/tk1125/open-windows/alpha-wickwin bash /data/tk1125/open-windows/open_windows.sh   # tools/p42/tk1125/open_windows.sh
alpha-wickwin build --inputs /data/tk1125/win/in-c18 --rank /data/tk1125/win/watch-c18 --out OUT --day1 2026-12-18 --bf --open
alpha-wickwin count --wins OUT --inputs /data/tk1125/win/in-c18 --out COUNTS --from 2026-10-01 --to 2026-12-18 --base DEFAULT_OUT
```

On srv: `/data/tk1125/open-windows/{default,open,counts2,ctx/2026-10,2026-11,2026-12}`; binaries `alpha-wickwin` (md5 d8317ba4…, 05effbf7c, build and ctx) and `alpha-wickwin2` (md5 84c3b1b3…, 8ecde792d, `count`).

## Not counted, not touched

- D1 (the 24 h / 72 h arm) and D2 (≤ 2 h pieces, < 60 s dropped) still shape the windows, so E12 above 1 440 min stays clipped for coins outside the top 20; D8 (tape) removed 37 + 39 windows; the other drops of the audit (A2, A3, B1, B5, G2, H2 …) are not in this table.
- «top-20 arms» = the selector arms ≥ 1 second of the window, not «the coin is in the top 20 at its start».
- Windows with 0 or 1 known bursts (597) have no ladder by construction (D5); they are rows with status −1, never a trade.
- Known wicks are counted strictly before `D` (the wick that opens a window is not history); the burst count is the audit's.
- **D6 (status −2, `windows.rs:349`): 349 windows (137 / 121 / 91 by month) in which none of the 10 candidate selectors arms a second are NOT in the frozen / skipped sets and so not in any context: a remaining drop of ours, derived from the 24 h / 72 h arm (D1) and the selector family (D7): a window nobody could trade under D1's own rule (the audit's row D6 calls it sound; it is counted here, not lifted; lifting it means changing D1). Windows with 0 or 1 known bursts (597, D5) have no ladder by construction (status −1: 814 with the cases of < 2 usable depths).**
- Money, fills, the walker: not run in this report (run G runs them: `kb/task/TK-1125/retune/README.md` § Run G). The retune driver's skip of a `nan` floor and the refusal counters are changed / added on the same branch as run G (see there).
