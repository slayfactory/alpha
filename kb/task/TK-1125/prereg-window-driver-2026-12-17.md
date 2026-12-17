Amendment of the window protocol (section «1. The window 14.11 – 13.12.2026 — written 17.12.2026 BEFORE the run»). Written 17.12.2026 BEFORE the run: no coin-day of 14.11 – 13.12.2026 has been listed, read or counted by any step (the store listing of the window comes after this registration). It changes no object, row, cap, rule or number of the registered text; it names the code the text leaves open and fixes the universe rule the text calls «the 639-coin universe».

## 1. Why a driver and a report file

The registered § 6 names `pass5.py run` and `pass5.py agg`. `pass5.py draw / run / agg` are tied to the seen sets: `run` asserts every date <= 2026-11-13 and `agg` assembles the sets i, a, b with the stored pass-4 events, so neither can read the window as it stands. The fill / exit machine (`pass5.run` → `wick_armed.scan_armed`, `rearm = 2`, and the stacked `rearm = 0` machine beside it) is NOT changed. The new file `tools/p42/tk1125/window.py` (commit eefbd3a23) holds only
- `draw`: the list of coin-days of the window; `run`: `pass5.run` with its date assert (CUT) set to the last date of the list; `agg`: the report of §§ 7, 10, 11 of the registered text on the stored events (cumulative up to a read date, over one or more run directories), the cap = `critic_pass5.cap_admit` as registered.

## 2. The universe rule (replaces «639-coin universe» as a description; the rule decides, the count is printed in the report header)

Every coin-day (symbol, date) of 2026-11-14 … 2026-12-13 in the tick store `/data/p42-tk599/tick-store` of a coin with >= 60 day files (`wick_sample.day_rows`) whose file is >= 20 000 bytes — the rule of `pass4.coin_days`, used by passes 3 – 5. No pick and no draw; the seeded shuffle (seed 1130) only balances the 8 shards. A coin-day the loader returns as empty (`prep_day` None: no tape or fewer than 5 000 prints) is skipped and counted in the report («planned coin-days not in the events»).

## 3. Frozen code (md5 of the LF form, recorded here before the start)

| file | md5 | state |
|---|---|---|
| `pass5.py` | 70c1e34ae39e99fe106e467e4b3cdc82 | unchanged since 6c8f63cc5 |
| `wick_armed.py` | acc07cd3c9121ae42c936c12ed15b819 | unchanged since f3881b3d0 (the machine, `rearm = 2`) |
| `wick_sample.py` | 7b27bdfdf0859e81deb069f871439872 | imported |
| `pass4.py` | 3b228167395fc1e1b4decc0e2166349e | imported |
| `unpicked.py` | 4483dc2f4f3871d359531b0c056e66a6 | imported |
| `ceiling.py` | 14dfa0ef3812c936f5616d555e5b414e | imported |
| `critic_pass5.py` | 55d296825cc4acd67e2c8425b522e8ca | the cap step |
| `window.py` | 0a9c8d8857b5505599033c13f529ad50 | commit eefbd3a23 |
| `bars42.py` / `ev_tape.py` (tk986) | 357b826b8b28e06e05e3434a312559ea / 182f8482e412199140944d96b1d7d45b | imported by the run as in pass 5 |

Code directory on srv: `/data/tk1125/code-win` (the committed files, LF form). The report header prints the md5 of each file again.

## 4. Checks on seen data made before this registration (`kb/task/TK-1125/data/window/seen-checks.md`; измерено)

- `window.py run` on 46 coin-days of the pass-5 list against the stored events of pass 5: E, E0, X, T, R0 equal on 46 of 46 coin-days.
- `window.py agg` on the 6 580 coin-days of set i: D1 2 531 fills, +0.874 % [+0.636, +1.128], line B at 500 $ +2.33 $ [+1.20, +3.52]; cap 10: 2 496 fills +0.817 %, B sum +5 396 $ (the critic's count: 2 496, +0.817 %, +5 396 $); the cap of 25 does not bind on set i (peak 25). On the 4 597 stacked coin-days of a, b the virtual rows give 719 skipped refills at −3.953 %. Identity check 3 932 of 3 932; stacked fills among the one-position fills 0.
- `test_window.py` 5 passed, `test_pass5.py` 4 passed.

## 5. Run and reads

- Draw, then 8 niced shards, one systemd unit each (`tk1125-win-s0` … `s7`, `MemoryMax=7G`, `Nice=19`, deadline 9 000 s), out `/data/tk1125/out-win` (writes far below 10 GB, no engine lock, no pkill); then `window.py agg /data/tk1125/out-win 2026-12-13` once. A run that fails is repeated with the same options; the report is not re-run with other options or other dates (the 30-date read is the first read of the registered § 11).
- The 60-date and 90-date reads (to 12.01.2027 and 11.02.2027) use the same `window.py draw` on the next dates of the store into a new directory and `window.py agg <dir1>,<dir2>[,<dir3>] <last date>`; they happen when those dates are in the store.
- Rows beside the deciding row: the cap is applied to each row's own fills; the rows at latency 2 ms / 230 ms and at fees 2 / 5.5 print net % a fill only (line A / B exist at L 4 ms); the continuation row is the taker entry with the move of `unpicked.py` § 8 on the capped D1 fills; the twin is the same-depth twin of pass 5. The outcome of § 11 is computed by `window.outcome_label` from line B at 500 $ of the capped row: point and the lower ends of both 90 % intervals; nothing else decides.
- The Bybit companion: `/data/bybit-tape` holds the earlier 20 coin-days and no date of the window; nothing is downloaded in this task; no sentence about Bybit.

## 6. Deviations

Filled in along the way (a new amendment section when it changes anything above).
