# TK-1125 H2b — H2 with a per-coin, in-the-moment switch on the buy guard (17.12.2026)

**Result (seen data, a description, not a registered trial; label: direction).** The switch keeps the profitable buys H2 cut and keeps part of H2's fixes. Counts of coins, buys only, against v2: of the coins whose v2 buys earned, H2 earned less on **7 of 7** (14.10–13.11) / **12 of 13** (14.09–13.11), H2b on **2 of 7** / **4 of 13**; of the coins whose v2 buys lost, H2 lost less on 6 of 7 / 5 of 8, H2b on **5 of 7 / 5 of 8**. H2b total vs v2 total: above on 5, below on 2, equal on 26 of 33 coins (two months: 5 / 4 / 44 of 53); vs H2: above on 9, below on 5 (two months 12 / 7). The price: the fixes on Q and AIN are mostly given back (Q buys v2 −129 → H2 +68 → H2b −19; AIN −108 → +32 → −78); UAI is kept (−428 → −334 → −284).

Owner words: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?» · «важно адаптироваться к ним в моменте на монете свои рисунки».
Thesis (brief): arming the buy guard per coin, in the moment, only when this coin's own earlier buys in the current regime are under water (walk-forward), keeps H2's fixes on Q / AIN / UAI and stops it from cutting the profitable buys on the 7 coins where v2 buys were in plus. Base: H2 (`../h2-sell-first/`).

## What was run

`tools/p42/tk1125/wick_h2b.py` (run), `wick_h2b_agg.py` (tables), `test_wick_h2b.py` (7 tests + the 6 of `test_wick_h2.py`, 13 passed on srv), `run_wick_h2b.sh`. Machinery = H2 unchanged (kernel `wick_kernel_h2.machines_h2`, v2 headline: ladder A 40 / 55 / 80 σ around the live Kalman centre, 1-s range ≥ 1.5 σ gate, target = the live centre, no time-out, 4 ms, 500 $, maker 1.4 / taker 3.5 bps, the frozen windows). Sells armed as in v2. Only the buy arming differs:

`buy armed at second s = v2 gate(s) AND ( NOT UW(s) OR G1(s) )`

- `G1(s)` = the H2 phase guard: the ~10-min centre (exponential, α 1/600) is not falling over the last 300 s. The same rule on every coin.
- `UW(s)` = one of the coin's OWN earlier buys is under water at u_s (the per-coin, in-the-moment switch). The ledger is the coin's virtual v2 buys (every rung the v2 gate arms; a resting virtual limit). A ledger buy counts when it is known (`t_in + 4 ms < u_s`) and is
  - open (`t_out + 4 ms ≥ u_s`) and marked below its entry (the last print before u_s < the entry price), or
  - closed with a realised loss (net < 0 after fees) and its exit is not older than 600 s (the stack gap of the tables = one break / burst).
- No number is taken from any other coin's money and no pooled value enters the switch; the only constants are the guard of H2 and the 600 s regime memory, the same on every coin. When the ledger is flat or in plus the buy rungs behave exactly as v2; when a ledger buy is under water the H2 guard decides. By construction H2b buys ⊆ v2 buys, ⊇ H2 buys (checked, below).
- `uw_sec` (windows) / `h2b_uw_gate_seconds` (per-coin csv) = seconds a coin was gated and had the switch on.

Reconcile (measured, whole run 12.2025–11.2026, `reconcile.csv`): v2 re-run equals the stored v2 fills 830 / 830 (max |Δ net| 0.0 bps, 0 ms); H2 re-run equals the stored H2 fills 547 / 547 (0.0 / 0 ms); H2b sells equal v2 sells 419 / 419; H2b buys 337 vs v2 buys 411: 337 matched, 0 fills H2b has and v2 has not, 74 v2 buys removed (all 74 are second-or-later fills of a stack, none the first); H2b buys vs H2 buys 128: all 128 H2 buys are in H2b, 209 restored (141 first fills of a stack, 68 later ones; in 14.10–13.11: 36 restored, 25 of them first fills, and 14 v2 buys removed by both, all later fills). Rows base, v2, H2 in the tables are the stored fills of the H2 run (`../h2-sell-first/fills.csv.gz`, base reconciled there to the stored 8 533 fills); this run adds only the H2b row.

## Where the numbers are

- `tables.md` — per coin, by side (buy = long fills, sell = short fills), fills and $, **every coin**, for the last month (entries 14.10.2026 00:00 UTC .. 13.11.2026, 33 coins) and the last two months (from 14.09.2026, 53 coins): base vs v2 vs H2 vs H2b; the 13 coins the critic read with worst stack; counts of coins; the thesis counts. No pooled sum, no average anywhere.
- `per-coin-last-month.csv`, `per-coin-last-2-months.csv` — one row a coin: n / $ by side, total, worst stack for the four rows (+ `h2b_uw_gate_seconds`); `per-coin-by-side-*.csv` the same long (also worst single fill); `counts-of-coins-*.csv`, `counts-of-coins-13-critic-*.csv`, `thesis-counts-*.csv` — counts of coins.
- `fills.csv.gz`, `windows.csv.gz` — the fills of the four rows (setting 0 base, 1 v2, 3 H2, 5 H2b) and the window rows of this run; the Trades-tab layer `wk-h2b` = setting 5 (`wick_page_layers.json` `h2b`, `wick_trades_export.py` `h2b`); `reconcile.csv`, `run.log`.
- A stack = one side of one coin, entries within 600 s of each other (one break / burst); its $ is the worst the coin had. Days are UTC.

## Reading (measured, per coin; last month, buys, $)

| coin | v2 buys | H2 buys | H2b buys | worst stack v2 → H2 → H2b |
|---|---|---|---|---|
| Q | 17 / −129 | 9 / +68 | 15 / −19 | −188 → −62 → −79 |
| AIN | 17 / −108 | 7 / +32 | 15 / −78 | −171 → −114 → −137 |
| UAI | 7 / −428 | 2 / −334 | 5 / −284 | −479 → −334 → −334 |
| AGT | 14 / −108 | 5 / −27 | 11 / −91 | −62 → −27 → −62 |
| PTB | 5 / −41 | 2 / −47 | 5 / −41 | −47 → −47 → −47 |
| BULLA | 5 / +83 | 2 / +1 | 3 / +8 | −5 → −5 → −5 |
| TRUTH | 5 / +63 | 4 / +47 | 5 / +63 | 6 → 6 → 6 |
| ICNT | 2 / +40 | 0 / 0 | 2 / +40 | −74 → −74 → −74 |
| IRYS | 2 / +218 | 1 / +203 | 2 / +218 | −20 → −20 → −20 |
| EPIC | 1 / +8 | 0 / 0 | 1 / +8 | 8 → 19 → 8 |

- The switch restores v2 on the winners H2 cut: TRUTH, ICNT, IRYS, EPIC, ZEREBRO, ARIA (partly), BULLA only in part (83 → 8: BULLA's v2 buys sat in stacks where an earlier buy was under water and the guard cut them). Of the 7 coins whose v2 buys earned, H2b equals v2 on 5.
- It gives back most of H2's fix where H2 cut FIRST fills of a stack in a falling slow centre: of the 36 buys H2b restores vs H2 in 14.10–13.11, 25 are first fills; the restored buys sum on Q −88 $ (6 buys, 3 first fills −90), on AIN −110 $ (8, 3 first fills −26), on AGT −64 $ (6, 5 first fills −29), on UAI +50 $ (3, 2 first fills +5). So part of H2's gain on Q / AIN came from first fills of a stack that an own-buys ledger cannot see (its ledger is empty at the first fill) and from later fills the ledger does not flag.
- Worst stack above v2's on 4 of 33 coins, below on 1, equal on 28; against H2: above on 2, below on 6 (two months 5 / 2 / 46 and 4 / 9 / 40).
- The switch added no fill to v2 (0 of 337, whole run) and cut 74 later fills (14 in 14.10–13.11); the sells are untouched.

## Caveats

- The ledger is the VIRTUAL v2 book, not the real H2b book. Live the bot keeps the virtual limits of the v2 rungs and marks them at no cost; but the real book has fewer fills once the guard blocks, so a real-book version (the ledger = only what was filled) would switch on later and would be between H2b and v2. Not run (a time-ordered kernel across rungs would be needed).
- The rule is fixed in advance and run once (1 switch; v2 and H2 were re-run only as the reconcile), but the thesis was read off the same 14.10–13.11 data that showed the H2 cuts: it is in-sample for the coins named in the thesis. The kill tests of the H2 record are NOT run here: the switch-label shuffle inside the coin (same count of gated seconds) and the unopened window 14.11–13.12.2026 (not in the tick store). Every number rests on 1–17 buys per coin and 1–7 episodes; the 5 / 2 / 26 counts are a description.
- The regime memory (600 s, the stack gap of the tables) and G1 are the same on all coins; a coin-adapted memory (the coin's own typical stack length) was not tried. The first fill of a stack is never blocked (the ledger is empty): UAI keeps its −334 stack.
- Base vs v2 vs H2 is not paired by rung (base 8 533 fills, ladder A 830); H2b is paired with v2 by construction (a subset).
- Wall (measured): run **325 s** on 3 shards, 3 settings (v2, H2, H2b; the H2 run was 415 s on 3 shards with 5 settings), srv shared with one other run (load 2–4 of 8); agg 5 s; the layer export 38 s.
