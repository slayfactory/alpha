# TK-1125 per-coin protocol v6 — run result (PS-1423 / L-1021)

Owner words: «задача стояла такая что каждая монета индивидуальна» · «Центр, как сейчас» · «чето долго» · «у нас конвенция скорости».
Protocol: `kb/task/TK-1125/per-coin-prereg.md` (v6, Chronicle PS-1423 / L-1021, registered before the run). Reading by § 11, labels only (В-282). This README is the executor's record; the reading below is «моё чтение, не вердикт» (a critic record is still to come).
Every number is measured on srv (`/data/tk1125/percoin/run/`; copies of the outputs in this directory); all tables are in **% of the coin's capital, dollars last, no average over coins** (the one «mean over the 8 parts» column is the coin's OWN mean, as § 7 fixes).

## Result (label by the registered rule)

| test month | role | label | n_fit (bar 20) | \|R\| (bar 10) | n_hold | n_worse | q_hold | q_sel | frozen picks sha256 |
|---|---|---|---|---|---|---|---|---|---|
| 2026-09-14 … 2026-10-13 (P) | primary, forward | **BLIND** | 33 | 1 | 1 | 0 | 1.000 | 0.259 | `808ef7e95b2837187774dec457d5d1c64d2a58f94ab9970a7983ef51383a54ae` |
| 2026-10-14 … 2026-11-13 (X) | secondary, seen, read apart | **BLIND** | 45 | 1 | 0 | 0 | 1.000 | 1.000 | `139e507073d587ee4bf2be39afb76cd042fb8ceccddd91937ca0e623302edca2` |

BLIND = \|R\| < 10: the bar sees an effect only on ≥ 10 readable coins; the rule says «the per-coin tables are printed, no label beyond it». The question of § 2 (does the per-coin fit carry on more coins than the null) is **not answered** by this run; it is «unclear» → the development path of § 2 is named at the end of this section; no forward month is opened on this result.

Why \|R\| is 1 (counts, the funnel; `picks-<month>.csv`):

| month | coins in the test month | fitted (rule (i)+(ii)) | pick ≠ off | in R (fitted, pick ≠ off, median test-month S fills over the 8 parts ≥ 5, § 6.5) |
|---|---|---|---|---|
| P | 87 | 33 | 1 | 1 |
| X | 110 | 45 | 4 | 1 |

In X three picked coins fall out of R by the test-month S fill count: POWERUSDT (C3, k 14 of 16), SAGAUSDT (N1) and UBUSDT (C3) have **no S fill at all** in 2026-10-14 … 2026-11-13 (0 rows in the 8 parts; none is in `X/coins-S-*.csv`), so only QUSDT (median 181 S fills) is in R. In P the one pick, POWERUSDT, has a median of 7 S fills in the test month (6, 7, 8, 8, 5, 5, 7, 8), above the bar 5.

32 of 33 fitted coins of P (41 of 45 of X) got `off` from the pick rule of § 6.3, so the coin keeps S. Step 0b (before any pick) had counted 14 readable and pickable coins by the J1 bar; the picks themselves leave 1 — the protocol said the label is decided on the true counts after rule (ii) and the picks (§ 11 BLIND row, § 2 «unclear»). That gap between the step-0b count and the real count is the finding of this run, not a defect (measured: 14 vs 1).

**The fit funnel by reason** (`P/funnel-*.md`, `X/funnel-*.md`, `.csv` per coin; fit months only, no test-month number; the frozen picks files are unchanged, sha256 as above). Best share k / (8 n_m) of each fitted coin's best eligible option, P / X: < 3/8: 27 / 36 coins, 3/8 to < 4/8: 3 / 3, 4/8 to < 5/8: 2 / 2, ≥ 5/8 (the pick): 1 / 4. The condition that keeps most parts of the best option out, for the coins that stay off: gain < 1 pp 27 / 39 coins, money rule 5 / 1, LOFO range 0 / 1. So the bar is not what kills most picks: for 27 of 32 (P) and 36 of 41 (X) off coins the best option reaches less than 3/8 of the parts, i.e. no option of the grid cuts that coin's drawdown by 1 pp in most of its own fit parts; only 5 coins of P and 5 of X sit between 3/8 and 5/8, where a looser bar or a longer history could change the pick. At 4 picks of 45 fitted coins (8.9 %) and 1 of 4 in R, |R| ≥ 10 would need about 450 fitted coins against 87 – 110 coins with fills a month (модель), so more fit months alone do not reach the bar; the paths are in the card's Next. A_fit (rule A of PS-1420, over the fit parts): c* D4 = 11 (P, 2 months × 8 = 16 parts) and D2 = 16 (X, 24 parts); **NS (N1) A_fit = 0 (P) and 1 (X)**, so dropping NS from c* did not change c*.

Nulls (1 000 draws each; `null-<month>.csv`): P — SH draws n_hold = 1 in 1000 of 1000 (every random assignment of the same pick set labels the same coin HOLDS: with one picked coin the SH null cannot differ from the observed), SEL n_hold = 0 in 741 and 1 in 259; X — n_hold = 0 in all 1000 draws of both nulls. With \|R\| = 1 neither null has power; q_hold = 1.000 is the arithmetic of one coin, not a finding about the nulls.

## Per-coin tables

Registered coin table (the coins of R; `tables-<month>.md`, `coin-table-<month>.csv`):

| month | coin | pick | label | parts hold / worse (of 8) | affected fills | S dd % | pick dd % | S net % | pick net % | AP | c* (D4 in P, D2 in X) label |
|---|---|---|---|---|---|---|---|---|---|---|---|
| P | POWERUSDT | C3 | HOLDS (one window) | 6 / 0 | 9 | 6.61 | 4.19 | -4.76 | -3.32 | L1 (EMPTY) | EMPTY |
| X | QUSDT | C3 | MIXED | 0 / 0 | 108 | 13.19 | 11.98 | 5.37 | 0.11 | L1 (MIXED) | MIXED |

**POWERUSDT HOLDS is one window** (critic, counted on `refused-2026-09-14_2026-10-13.csv`): all 9 affected fills sit in one burst, `window_D_ms` 1789342380000, entries 1789343602595 … 1789344008925 = within 406 s; the 6 holding parts of 8 are that one burst seen by 6 phase / base parts, about one independent unit, so 100 % of the month's «hold» is one window of one coin. S net there is -4.76 %: the C3 cut on a losing stack reads as less size (§ 11; the $-seconds exposure is not counted). The label stays HOLDS by the registered rule; this sentence says what it is.

(dd = MTM max drawdown in % of the coin's capital, mean over the 8 parts of that coin; QUSDT: the cut shortens the drawdown by 1.2 pp and gives up 5.3 pp of net — a cut that holds only by holding less size reads as less size, § 11.)

The other non-`off` picks, not in R (so no label; `picks-<month>.csv` has every coin):

| month | coin | pick | k fit months | n_m | share of parts | fit mean gain pp | AP |
|---|---|---|---|---|---|---|---|
| X | POWERUSDT | C3 | 14 | 2 | 0.875 | 2.35 | L1 |
| X | SAGAUSDT | N1 | 5 | 1 | 0.625 | 3.54 | L3 |
| X | UBUSDT | C3 | 7 | 1 | 0.875 | 4.41 | D1 |

Metric set of S and of the pick for the R coin, part r3-ph0 (phase +0), % of the coin's capital, net $ last (`tables-<month>.md`): P POWERUSDT S 2 trades, net -4.50 %, MTM dd 6.51 %, -89.94 $ vs pick C3 net -3.17 %, MTM dd 3.94 %, -63.45 $; X QUSDT S 78 trades, net 3.33 %, MTM dd 12.04 %, 133.40 $ vs pick C3 net 0.97 %, MTM dd 9.28 %, 38.73 $ (win, Sharpe, best / worst, MFE / MAE, forced closes in the file).

**Every coin of the test month, S alone** (part r3-ph0): `coins-S-<month>.csv` (P 57 coins, X 54), columns trades, net %, gross profit / loss %, max dd % (realised and MTM), Sharpe, best / worst %, max losses in a row, win %, MFE / MAE median, forced closes, net $; beside each the frozen pick (`off` = S itself).
**Refused fills** of the pick, per coin: `refused-<month>.csv` (window, entry time; P 9 fills of POWERUSDT, X 108 of QUSDT; the fill's own net % is not in the list, see deviations).
**Equity curve per coin**: `equity-<month>.csv` = columns `coin, base, t_ms, eq_S, eq_PC, eq_cstar`, % of the coin's capital, one row at every fill exit of the coin (P 57 coins / 1 321 rows, X 55 / 1 576), S, the per-coin pick PC and the one config c*; for a coin with `off` PC equals S.

## Controls (srv, `run/wall.txt`; all by cell, rows and m bit for bit)

E2: S of 2026-09-14 … 2026-10-13 equals R7's stored S, 8 of 8 parts. E1a: S and NS equal the stored size-lever cells (r3-ph0, r2-ph0, 3 coins of r3-ph0); E1b: S and the 10 gates of 2026-10-14 … 2026-11-13 equal the stored coin-lever cells, 11 of 11. E7: 0 how-3 closes in 88 walk directories (no time-out acts). E5 by construction (the records read each coin's own option column).
**E1a / E3 cut cells (settled):** the six cut cells differed from the stored size-lever cells only because the stored walk used the FULL cut-caps file, which has a median fallback row for coins with no capital in the month before, while this run's walks use the cut caps of coins WITH a capital (J7: the fallback is dropped on purpose). Re-walked with the full file (`ctrl2`): E1a-cuts equal in 12 of 12 (6 cells × r3-ph0 and r2-ph0, rows 1 335 / 1 497, m 54 / 55) and E3-cuts equal in 6 of 6 (rows 284, 3 coins). Cause named, not a defect.
**E6 (S of walk A against S of walk G): the printed `e6_diff` for 2026-10-14 … 2026-11-13 (X, every coin-part of all 8 parts) is a defect of the CHECK, not of the data:** it compared the whole row including column 0, the cell's index in its own walk (S is cell 10 of the stored size-lever walk and cell 0 of the gate walk). Re-read ignoring column 0, rows and m of S are equal in 8 of 8 parts (python, `/data/tk1125/percoin/run`), 0 of 8 differ. The code now compares columns 1 …; the stored records were made by the earlier binary, their content does not use E6.

## Deviations (named)

1. c* is chosen over the 16 gate and cut options, NS left out (registered § 6.4: 16 + NS + off); the reason is that NS is a size rule with its own K per coin and has no gate-style part count to compare; its A_fit is printed beside (0 in P, 1 in X, against 11 and 16 for c*), so the narrowing changes no c* and no label (n_hold(c*) = 0, labels EMPTY / MIXED). 2. Leave-one-fill-out is the SYMMETRIC removal: S and the option both re-walked without the fill, on every flagged fill, where § 6.3 G4 registers `gain' = dd_{S, f*→o} − dd_o` (S keeps the share 1 − f of a cut fill; the option's own walk is kept) with f\* the single most effective fill. The direction of the difference is **не посчитано**: it moves k, hence the picks and |R|, so it is upstream of the label; both are recorded as an amendment to L-1021 in the Chronicle. The one fill whose P&L subtraction is off by 74.89 $ is a `how` 19 leg (the stack's stop; window 1789573800000, entries 143702 and 191391 both `how` 19, own net -37.45 $ = 74.89 / 2): § 6.7(d) «the thinning is exact when how ≠ 19» is not contradicted, the run re-walks every flagged fill anyway. 3. The `refused` list carries window and entry time only (the fill's S net % is not in the records). 4. N1 is re-walked with the coin's own K_x (no scaling), so E4 is not needed; E1, E3 of the registered list were run as E1a / E1b / E3 above. 5. Step 0c has no how = 19 count (every flagged fill is re-walked) and no same-side-across-windows count (the K1 residue: **не посчитано**). 6. `equity-<month>.csv` is the realised equity at exits (no 60-s marked grid: the stored walks carry no marked series); the all-8-parts 1-s marks stay in `equity.f64` on srv. 7. The step-0b prediction (14 readable, pickable coins) is not what the picks gave (1 in each test month): named in the Result section. 8. The secondary month was read apart, the labels are not pooled (§ 11). 9. A one-coin-part check (`percoin lofo-check`, below) ran on srv in its own unit beside the engine lock (one thread, < 2 GB), not under it. 10. `PYTHONUTF8=1` is needed for `chron.py` on this PC.
Not printed (not computed in this run, **не посчитано**): the coins where the pick beats / loses to c* by ≥ 1 pp (exact sign p), the sign agreement between fit gain and test gain, the part-level secondary counts for PC, AP, c*, the $-seconds exposure per coin, the how-3 columns beyond zeros: with \|R\| = 1 none of them can change the label.

## Speed (owner «чето долго», «у нас конвенция скорости»)

**Why the records were slow (measured).** The records re-walk the WHOLE coin (every window of the month) once for every affected fill and every option that is not a gate: S without the fill, N1 without the fill, a cut cell without the fill. Gate options need no walk (the option already lacks the fill).

**1. Where the seconds go (old method, 8 parts of 2026-09-14 … 2026-10-13, 8 processes × 1 thread, `lofo` coin mode, total re-walk time 2 470.0 s):**

| cells | walks | seconds | share | per walk |
|---|---|---|---|---|
| S cell (S without a fill) | 4 235 | 711.8 | 28.8 % | 0.168 s |
| NS cell (N1 observed 299 + without a fill 2 475) | 2 774 | 527.8 | 21.4 % | 0.19 s |
| cut cells C1 – C6 without a fill | 5 196 | 1 230.4 | 49.8 % | 0.237 s |

S / NS 50.2 %, cut cells 49.8 %: both halves are the same kind of cost (one full-coin walk per removed fill); no cell class is cheap enough to leave.

**2. Is leave-one-out exact by subtracting the removed fill's P&L? No for S.** On one coin-part (r3-ph0 of 2026-09-14 … 2026-10-13; AKEUSDT 40 fills, BRUSDT 30 fills; `speed/lofo-check-r3-ph0.txt`): net by subtraction (`net_S − net_fill`) against the re-walk differs by **74.89 $** on 1 of 40 AKEUSDT fills (BRUSDT 0 of 30). Cause (my reading of the `kernel.rs` module header, not isolated by a separate test): the rung stop is one level for the stack and fires on the nearest leg, and S has the ladder off after a stop (`offw`); removing the fill that sets the stack's stop moves the stop, hence the exit of the other fills, so «every fill of a stack exits at one print» does not make the others independent of the removed fill. The drawdown cannot be subtracted at all (it is a path property of the 1-s series). So the subtraction is not used.
**What is exact and fast instead (implemented, Rust `src/wickwalk/percoinrun.rs`, `WinBase`):** the windows of a coin do not depend on one another (S has `P_OFFD` −1: off for the rest of the window), so a removal re-walks ONE window (the removed fill's) and replays the stored tapes of the others into the 1-s series with the sparse drawdown scan (the same additions in the same order as `sizenull::reuse_coin`). Check on the same coin-part, every removed fill, every cell class: diff **0.00 $** — max |dd diff| 0.000000 $ and max |net diff| 0.000000 $, bit-equal 40 of 40 and 30 of 30 for S, N1, C1 – C6 (AKEUSDT S: whole-coin re-walk 14.18 s for 40 fills, window replay 0.59 s including the 0.45 s base build, 24×; BRUSDT S 2.57 s → 0.29 s, 8.9×).

**3. Did the srv load slow the records? Yes, but it is not the main cost, and it was ours.** The chain ran 8 processes × 2 threads = 16 threads on 8 cores (load average 13 – 14); the kernel's per-thread counters (`/proc/<pid>/task/*/schedstat`, sampled on the running processes) show the three worker threads of one sampled process were on CPU 121.1 / 119.3 / 120.7 s and waiting in the run queue 97.8 / 95.0 / 93.6 s (44 – 45 % of their time waiting), measured. Oversubscription alone cannot explain the wall: with 8 processes × 1 thread on the idle box the OLD method still needs 441.7 s for 8 parts (56 parts are 7 such rounds, not run); the algorithm is the cost. The speed lever to take is the window replay, and `-P 8 × 1 thread` instead of `-P 8 × 2 threads`.

**Before / after (measured, same binary family, same parts):**

| run | records wall | note |
|---|---|---|
| before: the chain, coin re-walk, 8 processes × 2 threads (oversubscribed) | **1 605.5 s** for 56 parts | `run/wall.txt` «recpar all» |
| old method, 8 processes × 1 thread, 8 parts of one month | 441.7 s | re-walk seconds 2 470.0, slowest process 427.5 s |
| **after: window replay, 8 processes × 1 thread, 56 parts** | **121.5 s** | 13.2× the chain; re-walk seconds 903.0 over 56 processes |
| like for like, the same 8 parts: re-walk seconds old → window | 2 470.0 → 192.8 s (12.8×) | slowest process 427.5 → 29.2 s (14.6×) |

**Equiv:** `Equiv: records window-mode vs the chain's records (r3, coin re-walk): 56 of 56 part files byte-identical` (`cmp`, all 56 files of the 7 (variant, month) pairs); `Equiv: records coin-mode r5 vs the chain's records: 8 of 8 parts byte-identical`. The fit ran on the chain's records; as the files are byte-identical, the fit, the labels and the frozen picks need no rerun.

**Reproducibility by the branch head (critic item 6; `speed/r6-wall.txt`).** Binary `alpha-wick-r6` (md5 `14e9b4558f93914401948a2dfd83ee91`, built from the branch head with the E6 line, the lint fix, the funnel and the guard) rerun under the engine lock: `Equiv: r6 window-mode records vs the chain's (r3, coin re-walk): 56 of 56 part files byte-identical`; **Wall: 154.3 s** for the 56 parts (8 processes × 1 thread; the earlier r5 run took 121.5 s: the box carried other executors' jobs this time, so the two walls are not the same load); `percoin fit` P and X with r6 on the chain's records: 0.3 s each, and **every output byte-identical to the frozen one** (picks, step0c, coin-table, refused, null, labels, fit.json: 7 of 7 SAME per month), so the frozen picks sha256 stand. The funnel files are new and sit beside, not inside, the picks file.

**Window-mode guard (critic item 6, `WinBase::build`):** a cell whose ladder-off time is carried across windows (`P_OFFD` > 0) is refused (`window_ok`: an error naming `--lofo coin`; `records` refuses up front, `Lofo::walk` falls back to the whole-coin re-walk for such a cell); S (`P_OFFD` −1) and the plain cells pass. Unit test `window_mode_refuses_a_cell_whose_ladder_off_time_crosses_windows`.

**Speed next (what is left, by the measured split of the window run, re-walk seconds 903.0 over 56 processes):** cut cells 396.0 s (44 %); base builds (each cell class walks every window once per coin) 226.7 s (25 %); S-minus 157.2 s (17 %); N1 123.1 s (14 %). (a) The six cut cells share the same stacks until the cut fires: a base build for C1 … C6 could reuse the S tape of the windows where no cut triggers (the null's `reuse_coin` already does this), the expected saving is most of the 6 × base builds; not built. (b) The drawdown scan after a removal starts at the first touched second of the changed window with the state checkpointed at that second (the part before it is unchanged), not from the coin's first second; not built. (c) The process time is now almost all re-walk: 121.5 s × 8 / 56 = 17.4 s per part against 16.1 s of timed re-walk (93 %), so a faster startup is not the lever. None of (a), (b) is built: the whole records stage is 2 minutes now, so a next change must beat 121.5 s by a measured number to be worth the code.

## Files

`P/`, `X/`: `picks-*.csv` (frozen, sha256 above), `step0c-*.md`, `labels-*.md`, `coin-table-*.csv`, `tables-*.md`, `coins-S-*.csv`, `refused-*.csv`, `null-*.csv`, `equity-*.csv`, `fit.json`. `speed/`: `lofo-check-r3-ph0.txt`, `recwin-wall.txt`. `run-wall.txt`: every wall and control line of the run. Code: `src/wickwalk/percoinrun.rs` (records, `WinBase`, `lofo-check`), `percoinfit.rs`, `percoineq.rs`, `run.rs` (`walk_window`), `tools/p42/tk1125/percoin_report.py` (formatting only). Binaries on srv: `/data/tk1125/percoin/bin/alpha-wick-r3` (walks, chain records), `-r4` (equitycsv), `-r5` (window records, lofo-check; md5 `6c61efab5d03a2daaacc31311684b6bd`).
