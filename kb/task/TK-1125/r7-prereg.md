# TK-1125 R7 — pre-registration DRAFT: the stop cell `stk-rgk0.25-offw` on a second month (executor, 18.12.2026)

**Status: DRAFT, revised by the five edits F1–F5 of the critic record `docs/research/reviews/tk1125-critic-2026-12-18-r7-prereg.md` (verdict FIX; after the edits the draft goes to the Chronicle, `chron.py psec add --prereg`, with a verifier's line-by-line check, no new critic reading). Not in the Chronicle yet. No closure: every outcome below ends in development paths.**
Owner words: «зачем ждать моего да?» (on «Брать ещё один месяц, зафиксированный заранее — да или нет?») · «причем тут 9 месяцев если я говорил вообще про один?» · «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости» · «а нужно чтобы он не денег добавил а идиотизма сократил».
Written BEFORE any entry, stop cell or null was run on the month. What was read of the month: file counts of the tick and minute stores (`r7-month-choice.md`) and the count of windows in the prepared context (§ 8). No fill, no money, no drawdown of month B has been opened by this task.

## 1. VESSELS row and the question

Row: the tail of the wick ladder — vessels: wins = returns to the centre; small minuses = time-outs; the tail = a fall through a stack of fills (`docs/research/VESSELS.md`, spec v3 § 1). The stop cell cuts the tail; the cost is money.
Question: does the ladder-off rung stop `stk-rgk0.25-offw`, picked among 47 cells on 14.10–13.11.2026, cut the largest MTM drawdown on a month it was not picked on, on more than one coin, without paying for it in money beyond random refusal of the same number of fills?
Decision: outcome L1 → the cell goes to the spec as the best working variant with the second month beside it, and the next test is a forward month (A, 14.11–13.12, once the minute store is filled); L2 / L3 / L4 → § 6 paths. Nothing closes.

## 2. Thesis (two sources, both verbatim; leg a follows the second — critic F1)

The brief's: «on a second month fixed before any look, the best stop cell `stk-rgk0.25-offw` has its MTM drawdown below the base's in ≥ 5 of 8 parts, carried by ≥ 3 different coins, with money ≥ p50 of the MTM selection null in ≥ 6 of 8 parts.»

The thesis source, the G56 critic record (`docs/research/reviews/tk1125-critic-2026-12-18-g56-mtm-null.md`, § 4): «on a month not used for the 47-cell pick, `stk-rgk0.25-offw` MTM dd below the uniform null p5 at >= 5 of 8 base-phases with the hits carried by >= 3 distinct worst coins, AND money ex-UAI >= null p50 at >= 6 of 8.»

**The bar for «below the base's» is the uniform null's p5 of the MTM dd, as the record wrote it.** The reading «below `ctrl-live`» passes by construction (8 of 8 on the base month: any thinning of the tail passes it) and tests nothing; it is printed beside (§ 4), not counted (critic record F1).

Written down against the base month (reference, not a result of B): MTM dd below the null p5 at 5 of 8 parts (all coins), the 4 clean hits one coin, PTBUSDT; money ex-UAI ≥ null p50 at 6 of 8; the thesis conjunction at 4 of 8 (the G56 record); `-offw` below `ctrl-live` at 8 of 8 parts (the weak reading).

## 3. The month, the coins, the parts, the cells

- **Month B = 14.09.2026 00:00 – 14.10.2026 00:00 UTC**, chosen by the rule of `r7-month-choice.md` (14.11–13.12 has 0 of 71 coins complete). Held out for the CHOICE OF THE STOP CELL; not a forward month; entries of the ladder family have run on seen days before (label: «second month, held out for the stop-cell choice, not for the entries»).
- **Coins: every coin the main selector arms in B — 86 coins, 1 291 windows** (critic F2; counts, measured: `r7/inputs-check.out`; src 0 / 1 / 2 = 570 / 708 / 13). This is the same rule that produced the base month's 71 coins and 1 835 windows (the base context holds ALL armed windows of its month, 0 outside): the context is re-exported without the `ONLY` filter (`r7/export-all.sh`; `r7/windows-b.tsv`, md5 `25bbb659acd7ade36b45c275e9cb3e1d`). The base month's 71-coin list is NOT a filter: it is the set the selector armed in the month AFTER B (14.10–13.11), so cutting B to it picks B's coins by what happened later (look-ahead in the coin set; it can only make B look more like the base month). **Beside, a description with no label of its own:** the 71-coin subset of B = 883 windows on 43 coins (`r7/windows-b-71sub.tsv`) and the other 408 windows on 43 coins that were not armed in the base month (1000000BOB ACE AGLD AIO ALCH ARPA ASR B2 BEL C F FF FHE FLOCK FORM GRIFFAIN GUN H HEI HEMI IOTX KERNEL KGEN LSK LUMIA M MYX NAORIS PIXEL PORTAL POWER PROMPT PUMPBTC RESOLV SAGA SCR SYN TAKE UB USELESS VTHO YB 币安人生, each + `USDT`; the largest: LUMIA 34, SAGA 33, USELESS 26, B2 24, PUMPBTC 24 windows). Tape: 0 coins and 0 tick-store day files missing for any window's slice, 0 NaN NATR at the 1 291 window starts (§ 8): nothing is dropped. The windows of the month are the main selector's armed windows, as in the base month; no coin is added or dropped after the windows are known. The thesis is read over all 86 coins.
- **8 parts = 2 bases × 4 phases.** Bases: R0's gate cell `r3:0.33:0:1:0` and W10s10 `r2:10:p15:a0.33@1` (entries: `alpha-wickentry`, equal to the stored Python on the base month at 8 of 8). Phases: +0, +250, +500, +750 ms of the grid clock. The four phases are shifts of the same market events, not four samples (spec v3, band): the effective sample is smaller than 8 (догадка); the condition «≥ 3 different coins» is the guard.
- **Cells per part (walker `alpha-wick`, parameter rows exactly as on the base month, none tuned on B):** `ctrl-live` (no stop; «the base»), `stk-rgk0.25` (rung stop at 0.25 × the rung's distance beyond the rung: the control and the pool of the null), `stk-rgk0.25-offw` (the same stop, the ladder off for the rest of the window after a stop that executes).
- **Second line (descriptive, outside the thesis count): the R2 W60 s / floor 2 % of the price / approach share ≥ 0.33 on 5 / 30 s cell** (spec v3 R2 base: «the R2 base»), the same three walker cells on its fills. Its entries are NOT in Rust (`rust-port-entries.md`: floors in %, the depth gate are not ported) and Python computing is closed by В-339. It runs only if a Rust entry for it exists and equals the stored R2 base on the base month before the run; else it is reported «not run: entry engine not ported», nothing replaces it. If run: same phases, same null, counted separately, no label of its own.
- **Capital:** each coin's one capital = `/data/tk1125/g128/capitals.csv` of the base month (62 coins; md5 5b40064cf5201f2ee225d44a79281f29; copy `r7-capitals.csv`), fixed now; a coin without a row (9 of the 71: ACT AIOT AVA CLO LAB NOM SOLV VELVET ZIL) carries 5 000 $, the largest, marked *. No capital is recomputed from B's fills.

## 4. Statistics (my operational readings of the thesis words; the critic confirms or replaces them BEFORE the run)

For each part p: MTM dd(cell) = the largest MTM max-drawdown over coins (1-s marks), % of the coin's one capital, all coins (UAIUSDT included); money ex-UAI = Σ net $ of all coins but UAIUSDT (the base month's definition; the all-coin money is printed beside).
- **a** = number of parts with dd(`-offw`) < p5 of the null's dd (all coins, strict) — «MTM dd below the uniform null p5». The null's dd is the largest MTM dd over coins of the refused-and-walked-again run, as on the base month.
- **b** = number of DISTINCT worst coins of `ctrl-live` (the coin with the largest MTM dd) at the parts counted in a, counted only where THAT coin's own MTM dd falls under `-offw` at the part (critic open point 2) — «hits carried by ≥ 3 distinct worst coins». Printed beside: the coins whose own MTM dd falls by ≥ 1 pp at those parts, and the number of (coin, window) clusters `-offw` removes that change a coin's dd (the «open the sum» line).
- **c** = number of parts with money ex-UAI(`-offw`) ≥ p50 of the MTM selection null's money ex-UAI — «money ≥ p50».
- **Null (as on the base month):** at each part, n = fills(`stk-rgk0.25`) − fills(`-offw`) fills of `stk-rgk0.25`, drawn uniformly over ALL its fills of all coins (UAIUSDT included), refused; the coin is walked again by the same walker (`walk_coin`), nothing subtracted afterwards; **200 draws per part, `Pcg64(7 + draw)`**, `alpha-wick selnull`; p5 / p50 / p95 of dd (all), dd (ex-UAI), `w5` (the sum of the five largest coin dd ex-UAI) and money ex-UAI. If n = 0 at a part, the null equals the cell: dd(`-offw`) = dd(`stk-rgk0.25`) there, not below its p5, so that part is not a hit in a, and it counts in c as equal; the number of such parts is the input of L0 (§ 5).
- **Reported beside, not part of the thesis:** a0 = parts with dd(`-offw`) < dd(`ctrl-live`) (strict; the brief's shorthand «below the base's», 8 of 8 on the base month); the same on `w5` against the null; dd(`-offw`) against dd(`stk-rgk0.25`); money all-coin (UAIUSDT included; if the money leg holds ex-UAI only, the label names it — critic open point 3); fills kept %; the worst coin of every cell at every part; whether PTBUSDT (14 windows in the 71-coin subset of B) is the worst coin of `ctrl-live` and where.

## 5. Reading rule and labels (applied in this order; the first that holds)

| outcome | rule | label of the reading (a direction, not a verdict) |
|---|---|---|
| L4 | a ≤ 4 | «the dd cut below the null p5 does not repeat at this definition and size on month B» |
| L2 | a ≥ 5 and b ≤ 2 | «the cut repeats on one or two coins: the evidence is again one or two falls» |
| L3 | a ≥ 5, b ≥ 3, c ≤ 5 | «the cut repeats on ≥ 3 coins and costs money against random refusal» |
| L1 | a ≥ 5, b ≥ 3, c ≥ 6 | «the cut repeats on ≥ 3 coins at money not below random refusal: held out for the stop-cell choice» |

A label is a label of the reading; the lead and its seen numbers stay. The thesis is met only at L1. a0 (the weak reading) is printed with the label (e.g. «L1, below `ctrl-live` at a0 of 8») and does not change it.

## 6. What each outcome leads to (development paths, none closes)

- L1: spec v3 gets the cell as the best working variant with B beside the base month; the forward month A (14.11–13.12) after the minute store is filled to 13.12 and the engines' day constants move; the depth-cap rival and the time-clustered null (critic § 2) on both months; the cell's size and a shadow.
- L2: the matched-pool null (draws among the fills that follow a rung stop in a window, pool wider than `n`) and the depth-cap rival «refuse re-buys below the same depth with no stop» on both months; which falls carry the cut.
- L3: where the money goes (the fills removed, per coin, against the null's removed fills); the other ladder-off cells (`-off1h`, `-off6h`) as a description on B (not chosen on B).
- L4: what differs between the months (rung stops fired, `n`, the worst coin of `ctrl-live`); the cell stays a lead of the base month; no new cell is chosen on B.

## 7. What is frozen, what is checked before the run

- No parameter, cell or coin is chosen on B. A cell the critic asks to add is added to this draft before the run, not after. B's results are opened once, by the run of this protocol.
- Code: the binaries `alpha-wickentry` and `alpha-wick` (the stop modes, `selnull`) built from branch `t3/tk1125-mtm-selection-null-ci` (not yet on master) with the month as parameters; their md5 is written into the Chronicle entry before the start. **Check before the start:** the base month through the SAME binaries equals the stored base-month results at 8 of 8 parts (fills, MTM dd, money; byte identity of the fills files). A mismatch stops the run.
- **Blockers found while preparing (not in this task's scope, listed for the run brief):** (1) `alpha-wickentry` writes the month as constants `MS0` / `MS1` (`src/wickentry/run.rs:28-29`) into the fills file's `#meta`, which the walker reads (`src/wickwalk/run.rs:360-363`): they need to be parameters (B: ms0 = 1 789 344 000 000, ms1 = 1 791 936 000 000); the tape modules' `DAY0` / `DAY1` stay (all of B lies inside them). (2) 4 windows straddle 14.10.2026 00:00 UTC (1000RATS, APR, GTC, Q; the same four are the 4 windows that start before the base month): entries are dated by `t_in`; the fills of B with `t_in` ≥ ms1 are dropped before the walker (they belong to the base month). 2 more windows start before B (POWER 13.09.2026 23:33, VTHO 13.09.2026 23:00): fills of B with `t_in` < ms0 stay, as the base month kept its own (the number is counted at the run and named in the report). (3) the second line's entry engine (§ 3).
- Speed (В-324): cost estimate by the base month's rates, модель, not measured on B: entries 8 variants on 1 291 windows ≈ 25 s on 3 threads (base month 35 s on 1 835; the critic's 1.5× of the 883-window estimate is the same order); the walker on 3 cells × 8 parts ≈ 15 s; selnull 8 parts × 200 draws ≈ 7 min (base month 582.7 s shared; scales with fills); the report wall and the rate (variants × draws a second) are printed with the result. Measured now: the context export of the 86 coins 35 s on 3 threads (the base month's 15 s was the 43-coin filter), the check 26 s.

## 8. Inputs prepared (counts only, no outcome)

Record: `r7-inputs.md` (counts, md5, the files in `r7/`). On srv `/data/tk1125/r7-month-b/ctx` (every coin the selector arms in B): **1 291 windows, 86 coins** (src 0 / 1 / 2 = 570 / 708 / 13; the base month 1 835 windows, 71 coins), **0 coins and 0 tick-store day files missing** for any window's slice (listed per coin by the check: none), 0 NaN NATR at the window starts, 4 windows end after 14.10.2026 00:00 UTC and 2 start before 14.09.2026 00:00 UTC. The exporter with defaults reproduces the stored base-month context byte for byte (`diff -rq` empty, 71 coins, 1 835 windows). Beside: `ctx-71sub` = the 71-coin filter, 883 windows on 43 coins (the old draft's count); the other 408 windows on 43 coins. No fill, money or drawdown of B exists.

## 9. Open points for the critic

1. CLOSED by F1: a = dd(`-offw`) below the null p5 (§ 2, § 4); «below `ctrl-live`» is printed beside as a0.
2. CLOSED (critic answer): b = distinct worst coins of `ctrl-live` at the hit parts, counted only where that coin's own dd falls under `-offw` at the part (§ 4).
3. CLOSED (critic answer): money ex-UAI stays for comparability, all-coin money beside, and the label names it if the money leg holds ex-UAI only (§ 4).
4. B is not forward and not untouched for the entries (§ 3); 86 coins and 1 291 windows against 71 and 1 835: a smaller sample than the base month.
5. CLOSED (critic answer): the second line stays «not run: entry engine not ported» (В-339).
6. Capital: the base month's capitals for B (fixed, no look at B) against B's own max-open count (needs B's fills).
