# П-42 backtester / researcher: spec of master `302825a02` (17.12.2026)

Owner words: «собрать спеку … нашего быктестера-тире-ресерчера … освежить знания в каком-то таком бодром виде, … но не с неизбыточным текстом» · «что такое всё-таки вот эти 16 окон? Они как-то влияют хоть на что-то?». Read from code and cards, nothing run. Labels: измерено / модель / не проверено.

## 1. Glossary

| term | one line |
|---|---|
| variant | one config line `<id> key=value …` (keys: `src/breakout/keys.tsv`) |
| level set | level-defining keys (`tf k d n_bounce tau l_days`, fresh-level keys): which levels exist per coin |
| signal / entry | signal = first trade of a minute inside the zone of a live level (`tick/sigs.rs:113`); entry = the lot's fill after latency (`e e2 ez …`) |
| exit | take ladder, stop `s`, breakeven, trail, rule columns; replayed on each lot's tick tape |
| portfolio keys | `c m mm s_glob w ww p busy reentry fu`: what the book refuses (cooldown, pauses, slots, spent level) |
| pass over ticks («build») | one `breakout tick` per window: bars → phase 1 → phase 2 → `xcols`; ≈158 s a value (измерено) |
| window | one of 16 data passes (§3) |
| table (superset) | per-window file of all signals of N entry configs with lot tapes; a config is a mask (`en`) over it |
| xgrid sweep | `breakout xgrid`: exit × portfolio spec over tables, equal-result boxes walked once, nulls built in |
| grid screen | `breakout grid`: levels once per level set, a cell = filter + portfolio pass; summaries, no tables |
| list lane | `idea.sh`: signals (`--ext-entries`) or a feature column (`--from-ftab`) from a file, no rebuild |
| row cache | per-signal records keyed by values + data stamps (`rowcache.rs`) |
| bench | В-324: variants/s over the full window, with variants, wall, cores beside it |
| Chronicle / kb card | verdict DB (`chron.py`) / `kb/task/TK-N.md` = result, status, «Next» |

## 2. Pipeline

```
tick store ─► bars ─► levels ─► signals ─► lot tables ─► native cols ─► xgrid sweep ─► nulls ─► card ─► Chronicle
 (zips)      (80 d)   └ phase 1 ┘          phase 2       xcols         exits+portfolio  (in xgrid)  report   verdict
             └────────── breakout tick: one pass per window (key classes B1, B2) ──────────┘
```

| stage | reads → outputs | command | forces a new pass |
|---|---|---|---|
| bars, ticks | zips, `.b42` → window data | in `breakout tick` (`--sig-cache`, row cache) | paid by every build (1.80 of 8.08 h, модель) |
| phase 1 | bars, ticks → signals | `breakout tick` | **B1-LS** level keys · **B1-SIG** `natr_p color f r ban` · **B1-CA** `e e2 natr_min t1h t24` (can be masks) |
| phase 2 | signals, ticks → table | `P42_XBATCH`, `build_set.sh` | **B2** exit key outside the supported set (`ls sn sg sb sr sd tt tb rs tj natr_exit_p`): same signals |
| native columns | table → `xcols.bin`, cube | `breakout xcols --table` | with each table; a new feature = file column; **F** `fa fo fv` = mask, no pass |
| exits, portfolio | table, spec → `top.csv` | `breakout xgrid --table --spec` | **X** none (exit keys, portfolio keys, `fu`); **V** `track` vacuous |
| nulls | sweep panel → p | `--null-draws`, `--signal-null-draws`, family null + `HOLD` (`idea.sh`) | none |
| report, verdict | numbers → card → Chronicle | RULEBOOK §5; `chron.py add` after a critic record | none |

398 first-generation variants = 209 distinct configs: X 78, F 24, V 2, B2 27, B1-CA 48, B1-SIG 10, B1-LS 20 → **105 build keys + 3 base builds** (`count_build_keys.py`).

## 3. The 16 windows

**Cut.** 16 owned-day ranges tile 2025-08-01…2026-12-10 (`tools/p42/tk1108/batch_bench.sh:21-23`): y08–y12 and m01–m06 calendar months; wa 56 d, wb 30 d, wc 50 d, n1 11 d, fwd 16 d. A window = one engine pass over an 80-day cache from T0 (`data.rs:19`), signals on days 14–73 (`data.rs:22-24`). A month window has T0 = own start − 20 d: its table also holds 6 days before and 23–26 after its own days, flagged not-owned and counted nowhere (`xgrid/table.rs:777`, `xgrid/walk.rs:915`). Days before own start: 6 (13 windows), wa 0, wb 18, wc 10.
**Not the same 16 as the month buckets:** results are summed by entry-day calendar month 2025-08…2026-11 plus a 17th bucket 14.11–10.12 (n1 + fwd, read days) (`xgrid/walk.rs:17-19,125-141`). `idea.sh HOLD` also holds back wb wc n1 fwd.

| edge | changes results? | code |
|---|---|---|
| level state at start | **no.** Closed past bars; pivots live `l_days` 7 (sweep max 14); warm-up 14 d, own start 20 d in | `levels.rs:1`, `params.rs:968`, `axes.py:12`, `data.rs:22` |
| 24 h / 60 min filters | no: look-back ≤ 1 day | `keys.tsv:22-26` |
| book (cooldown, slots, spent levels) | **yes, size не проверено.** Book empty at the table's first row (day 14); wa has 0 warm-up days | `xgrid/walk.rs:833,915,933-946` |
| position open at own end | **not cut:** tape runs 72 h from entry past the edge, the book keeps walking later signals, the trade counts in its entry month; no exit in 72 h = unresolved, counted; at the data end (12-10, fwd) `Forced` at the last tick | `xgrid/table.rs:625`, `kernel.rs:715-721` |
| month split wa / wb / wc | yes: one month summed from two books, size не проверено | `xgrid/walk.rs:125-141` |
| nulls | per window: stratum = window × month; sign-flip null runs on the 16 month buckets | `xgrid/signull.rs:11,13,47`, `nullrun.rs:10-12` |

**Answer.** Windows are data pieces for passes, not neutral: levels and filters ignore an edge; the portfolio book is cold at each window's first signal day (6 warm-up days, wa none) and month seams come from different books. **Deciding measurement:** `breakout xgrid --parity` of one cell on y10 and y11 tables (set `u16`, `sets/u16.sh`); compare accepted trades entered 11-01…11-23 (y10's book is 37+ days old there, y11's 6–28): rows accepted in one, refused in the other.

## 4. Speed state

| clock | start | now (измерено unless noted) | source |
|---|---|---|---|
| engine rate | 0.71 variants/s (140 cells × 16 windows, 193 s, whole `tick --jobs`) | spec C 3.5–3.8e8 variants/s, spec E 6.0e3–7.3e3 exit configs/s (rung 8, tables built; targets 1e9 / 2.4e4 not reached) | TK-1108, В-324 |
| sweep end to end, spec E | 5.53 s | 1.46 s (mapped tables) | TK-1108 |
| idea → answer, 16 windows | 158–371 s | 13.2–22.0 s nulls on, 7.3–12.2 s off | TK-1115 |
| extra value in one pass | ≈ 51 s one value built alone (4 small windows) | ≈ 9.8 s inside a batch (измерено); 2.25× at N = 3, 2.99× at N = 5 | TK-1116 |
| re-run of everything tried | 26.1 h | 13.3 h (модель): builds 8.08 h (184 × 158 s), rest 5.3 h (grid items 1.59, xgrid 1.36, lists 1.18, features 0.55, calls 0.49) | TK-1116 plan v4 |

Rows 1–2 are not like for like: 0.71 is a whole engine run, 3.5e8 is evaluation over built tables where portfolio keys rarely bind. **Landed:** count by key (26.1 → 13.3 h), batched values, grid screen. **In flight:** grid cell list (`--cells`), parallel key-value builds (`WIN_PAR`, ≈ 10.6 h модель). Not measured: screen + batching ≈ 6.8–7.1 h (догадка), then tail ≈ 4.5 h (модель). No wall gain beyond noise, not landed: minute-bar cache, plain tick cache, phase-2 tail.

## 5. Known defects

| defect | status | results touched |
|---|---|---|
| `grid` ignored `fa fo fv fu` (night skip) and `nc24` | fixed, landed; 768 of 768 cells byte-equal to the engine on 4 of 16 windows | earlier `grid` runs with those keys ran unfiltered: не посчитано |
| `grid` zone slot: `e` steps shared one slot with the smaller zone (`ez = 2`) | fixed + test; latent since TK-790; one trade in 144 cells differed (n1, CYBERUSDT, +4 ms vs +1 076 ms) | past grids on bases with `ez` / `sk`: не посчитано |
| `grid` ignores or refuses `ev pl=3 swb ap reentry zn sre pr pw keep_orders` | open; none in the K0N line | a level value that switches one is not screened |
| family null drew the same numbers for all features | fixed; false family p ≤ 0.05 was ≈ 12 % at K = 5, 50 % at K = 57 | any family p before the fix |
| list lane: a candidate with no key passes a filter | guarded: WARN above 1 %, FAIL if none has a key | — |
| list lane: a new level whose `sig_ms` is not a print in its band hardly enters (10 % and 0.2 %, two rehearsals) | open limit | such list rows |
