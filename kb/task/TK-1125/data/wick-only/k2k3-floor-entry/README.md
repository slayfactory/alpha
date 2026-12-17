# TK-1125 K2 + K3 — floor scale and entry mode of h6c as per-coin switches (month 14.10–13.11.2026)

Owner words: «реакцию на возврат» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «свобода выбора индикатора … лимитки виртуальные или реальные. реакция или без и как угодно» · «помнишь что главное турбо скорость везде всегда?» · scope: «причем тут 9 месяцев если я говорил вообще про один?» — **every result column below is the month 14.10–13.11.2026 (entries, UTC) only**; the fills before 14.10.2026 are used for nothing but the walk-forward history of the picks.

Thesis (the brief): picking, per coin and in the moment from its own earlier fills, the floor scale (× 0.5 / × 1 / × 2) and the entry mode (resting maker vs reaction) beats h6c per coin; BR and AIN gain from × 0.5, PTB from × 2 or the reaction. Seen data, one month, nothing registered: every number is a description. Source of the two hypotheses: K2 and K3 of `docs/research/reviews/tk1125-turbo-critic-2026-12-18-h6c.md` (branch `t3/tk1125-h6c-turbo-critic-review`).

## What was run

- **Base = h6c** (setting 13 of `wick_h6.py`: leg-speed depth V_10, W 10 s, 10 rungs a side, the coin's OWN floor p15, no rung rule, exit at the live centre, 500 $, 4 ms) on the **same 5 713 frozen windows** (88 coins with a fill) as `h6-fills.csv.gz`.
- `wick_k23.py` re-runs the window once per **cell** = floor scale × entry mode, one pass per window (tape decoded once, features built once, `wick_burst_kernel.machines4`, only the floor `dfl × scale` and the forced mode differ): `h6c` (× 1, the window's frozen mode), `f0.5`, `f2` (frozen mode), `maker`, `react` (× 1, forced), and the four crosses `f0.5-maker`, `f0.5-react`, `f2-maker`, `f2-react` (settings 150–158). A fill of a cell is a **virtual (paper) fill** unless the switch picks that cell for that window.
- `wick_k23_agg.py` makes the **walk-forward switches** from those fills. At the start `D` of a window, per coin: if the coin has fewer than **MINF = 10** earlier closed h6c fills → the h6c cell (the general approach first); else the candidate whose fills **closed strictly before `D`** (`t_out < D`, any earlier window of the coin since 12.2025, virtual or not) earned the most $; a tie → h6c. The window is then traded with the fills of the picked cell. Tape data used = only fills already closed + the floor / ladder of `known_mask` (the coin's earlier armed hours): no look-ahead (`test_wick_k23.py`: a fill closing at or after `D` changes no pick).
  - **K2** (floor scale): candidates h6c (× 1), f0.5, f2 at the window's frozen entry mode.
  - **K3** (entry mode): candidates maker, react at floor × 1.
  - **K23** (both): candidates maker, react at floor × 0.5 / × 1 / × 2 (six cells).
  - One rule per switch, MINF fixed before the run, nothing tuned: **3 switch rules + 4 fixed settings = 7 rows compared with h6c** on 26 coins; no registered trial.
- **Null** (per coin and switch, `null-by-coin.csv`): the same windows, the h6c cell where the switch had too little evidence, a uniformly random candidate elsewhere, 1 000 draws (seed 1125), p5 / median / p95 of the month's $. "Above its null p95" is a reading aid, not a test.
- Capital = the most positions open at once × 500 $ **of the variant itself**; `net % of h6c cap` = the same $ over h6c's capital on that coin. Drawdown = the largest fall of the running realised $ by exit time. Worst fill = % of its own 500 $ position (× 5 = $). Losses in a row = the longest run of fills with net < 0 in the exit order. No pooled sum, no average anywhere.

## Reconcile (before anything is read)

- Cell h6c of this run against the stored `h6-fills.csv.gz`: 3 907 / 3 907 fills, 88 coins, only-in-run 0, only-in-stored 0, max |Δnet| 0.0 bps, max |Δt_out| 0 ms (`reconcile.csv`).
- Cells f0.5 / f2 / maker / react against the turbo-critic's probe `probe-fills.csv.gz` (same kernel): 11 085 / 1 182 / 4 155 / 3 537 fills, both sides equal, max |Δnet| 0.0 (`reconcile-vs-critic-probe.csv`).

## Result — per coin, month 14.10–13.11.2026, net $ per 500 $ position (the 26 coins with an h6c fill; best h6c first)

Columns: h6c · four fixed settings · the three switches with the coin's own random-pick p95 in brackets. Every coin, every variant (also the four cross cells), with capital, net %, drawdown, worst fill, losses in a row: `tables-month.md` (33 coins), `risk-month.csv`, `risk-with-null-month.csv`; the named coins: `key-coins-month.md`.

| coin | h6c | f×0.5 | f×2 | maker | react | **K2** (null p95) | **K3** (null p95) | **K23** (null p95) |
|---|---|---|---|---|---|---|---|---|
| AIN | +980 | +1051 | +331 | +1000 | +894 | +1051 (+1053) | +1000 (+1045) | +1125 (+1036) |
| BULLA | +201 | +43 | +153 | +263 | +99 | +43 (+270) | +263 (+259) | +71 (+250) |
| ARIA | +141 | +103 | +140 | +141 | +74 | +93 (+194) | +141 (+141) | +93 (+163) |
| AGT | +119 | +82 | +170 | +119 | +271 | +170 (+310) | +188 (+312) | +4 (+406) |
| Q | +110 | -17 | +207 | +110 | -7 | -11 (+357) | +110 (+150) | -15 (+343) |
| BR | +84 | +365 | – | +84 | +45 | +365 (+240) | +45 (+83) | +249 (+205) |
| EPIC | +68 | +127 | +41 | +76 | +68 | +127 (+125) | +68 (+79) | +127 (+120) |
| TRUTH | +59 | +37 | +92 | +48 | +98 | +73 (+125) | +71 (+78) | +60 (+118) |
| TOWNS | +46 | +66 | +23 | +46 | +51 | +46 (+46) | +46 (+46) | +46 (+46) |
| IRYS | +45 | +266 | +149 | +45 | -106 | -72 (+293) | +45 (+49) | -72 (+261) |
| ARC | +41 | +73 | – | +41 | +37 | +41 (+41) | +41 (+41) | +41 (+41) |
| BTR | +36 | +66 | – | +36 | +24 | +36 (+66) | +36 (+36) | +66 (+69) |
| ONE | +33 | +95 | – | +33 | +24 | +33 (+80) | +33 (+33) | +33 (+74) |
| AKE | +30 | +64 | – | +19 | +30 | +64 (+55) | +30 (+33) | +51 (+55) |
| XNY | +10 | +27 | – | +15 | +1 | +10 (+10) | +10 (+10) | +10 (+10) |
| ZEREBRO | +8 | +27 | – | +8 | +3 | +8 (+8) | +8 (+8) | +8 (+8) |
| TST | +6 | -4 | – | +6 | -3 | +6 (+6) | +6 (+6) | +6 (+6) |
| TLM | +1 | -0 | – | +1 | – | +1 (+1) | +1 (+1) | +1 (+1) |
| 4 | -1 | +2 | – | -1 | -4 | +2 (+2) | -1 (-1) | +2 (+2) |
| NIL | -4 | -1 | -4 | -4 | -7 | -4 (-4) | -4 (-4) | -4 (-4) |
| ESPORTS | -14 | -5 | – | +4 | -14 | – | +4 (+3) | – |
| BLESS | -25 | -113 | – | -25 | – | -25 (-15) | -25 (-25) | -25 (-17) |
| ICNT | -35 | +35 | -59 | +20 | -21 | +18 (+13) | -35 (+37) | +18 (+91) |
| LIGHT | -61 | -76 | -59 | -240 | -61 | -61 (-61) | -61 (-61) | -61 (-61) |
| PTB | -265 | -586 | +8 | -299 | +18 | +8 (+46) | +18 (+127) | +13 (+111) |
| UAI | -1469 | -1412 | -1477 | -1454 | -1204 | -1412 (-1328) | -1204 (-1194) | -1145 (-1127) |

Counts of coin rows (not a sum of $; equal = within 0.5 $):

| variant | $ above h6c | equal | below | coins with no fill | above its null p95 | below its null p5 |
|---|---|---|---|---|---|---|
| f0.5 | 16 | 0 | 10 | 0 | - | - |
| f2 | 9 | 1 | 16 | 12 | - | - |
| maker | 7 | 15 | 4 | 0 | - | - |
| react | 7 | 4 | 15 | 2 | - | - |
| K2 | 11 | 11 | 4 | 1 | 4 | 0 |
| K3 | 7 | 18 | 1 | 0 | 2 | 1 |
| K23 | 11 | 10 | 5 | 1 | 3 | 0 |

The named coins with capital, drawdown, worst fill and losses in a row (h6c vs the three switches):

| coin | variant | fills | net $ | capital $ | net % | net % of h6c cap | drawdown % | worst fill % | losses in a row |
|---|---|---|---|---|---|---|---|---|---|
| AIN | h6c | 165 | +980 | 5000 | +19.6 | +19.6 | 1.3 | -7.5 | 9 |
| AIN | K2 | 374 | +1051 | 5000 | +21.0 | +21.0 | 2.8 | -10.3 | 10 |
| AIN | K3 | 177 | +1000 | 5000 | +20.0 | +20.0 | 1.3 | -7.5 | 6 |
| AIN | K23 | 397 | +1125 | 5000 | +22.5 | +22.5 | 2.8 | -10.3 | 10 |
| BR | h6c | 7 | +84 | 1000 | +8.4 | +8.4 | 0.0 | 0.9 | 0 |
| BR | K2 | 68 | +365 | 2500 | +14.6 | +36.5 | 0.3 | -1.3 | 1 |
| BR | K3 | 5 | +45 | 1000 | +4.5 | +4.5 | 0.0 | 0.5 | 0 |
| BR | K23 | 53 | +249 | 2500 | +10.0 | +24.9 | 0.4 | -1.7 | 2 |
| PTB | h6c | 23 | -265 | 2500 | -10.6 | -10.6 | 11.9 | -13.4 | 3 |
| PTB | K2 | 7 | +8 | 1000 | +0.8 | +0.3 | 3.3 | -6.6 | 2 |
| PTB | K3 | 14 | +18 | 1000 | +1.8 | +0.7 | 1.4 | -2.1 | 3 |
| PTB | K23 | 13 | +13 | 1000 | +1.3 | +0.5 | 3.3 | -6.6 | 2 |
| BULLA | h6c | 43 | +201 | 2500 | +8.0 | +8.0 | 1.6 | -4.4 | 3 |
| BULLA | K2 | 120 | +43 | 5500 | +0.8 | +1.7 | 2.6 | -9.4 | 6 |
| BULLA | K3 | 46 | +263 | 2500 | +10.5 | +10.5 | 1.6 | -4.4 | 3 |
| BULLA | K23 | 124 | +71 | 5500 | +1.3 | +2.8 | 2.7 | -9.4 | 7 |
| AGT | h6c | 47 | +119 | 3000 | +4.0 | +4.0 | 4.5 | -7.1 | 4 |
| AGT | K2 | 19 | +170 | 2500 | +6.8 | +5.7 | 1.1 | -4.0 | 3 |
| AGT | K3 | 38 | +188 | 2500 | +7.5 | +6.3 | 4.7 | -7.6 | 4 |
| AGT | K23 | 59 | +4 | 2500 | +0.1 | +0.1 | 6.0 | -10.5 | 3 |
| Q | h6c | 98 | +110 | 4000 | +2.8 | +2.8 | 12.5 | -19.0 | 9 |
| Q | K2 | 171 | -11 | 5000 | -0.2 | -0.3 | 11.1 | -13.9 | 10 |
| Q | K3 | 98 | +110 | 4000 | +2.8 | +2.8 | 12.5 | -19.0 | 9 |
| Q | K23 | 171 | -15 | 5000 | -0.3 | -0.4 | 11.0 | -13.9 | 10 |
| IRYS | h6c | 23 | +45 | 2000 | +2.2 | +2.2 | 9.2 | -8.3 | 7 |
| IRYS | K2 | 20 | -72 | 4000 | -1.8 | -3.6 | 3.9 | -6.2 | 6 |
| IRYS | K3 | 23 | +45 | 2000 | +2.2 | +2.2 | 9.2 | -8.3 | 7 |
| IRYS | K23 | 20 | -72 | 4000 | -1.8 | -3.6 | 3.9 | -6.2 | 6 |
| UAI | h6c | 38 | -1469 | 5000 | -29.4 | -29.4 | 31.4 | -33.5 | 10 |
| UAI | K2 | 94 | -1412 | 5000 | -28.2 | -28.2 | 31.4 | -33.5 | 10 |
| UAI | K3 | 31 | -1204 | 4500 | -26.8 | -24.1 | 31.2 | -31.2 | 9 |
| UAI | K23 | 86 | -1145 | 4500 | -25.4 | -22.9 | 31.5 | -31.2 | 11 |
| ARIA | h6c | 143 | +141 | 3000 | +4.7 | +4.7 | 2.8 | -5.6 | 5 |
| ARIA | K2 | 183 | +93 | 3000 | +3.1 | +3.1 | 4.9 | -5.6 | 9 |
| ARIA | K3 | 143 | +141 | 3000 | +4.7 | +4.7 | 2.8 | -5.6 | 5 |
| ARIA | K23 | 183 | +93 | 3000 | +3.1 | +3.1 | 4.9 | -5.6 | 9 |
| EPIC | h6c | 28 | +68 | 2000 | +3.4 | +3.4 | 0.8 | -0.8 | 7 |
| EPIC | K2 | 58 | +127 | 3000 | +4.2 | +6.3 | 0.6 | -0.9 | 5 |
| EPIC | K3 | 28 | +68 | 2000 | +3.4 | +3.4 | 0.8 | -0.8 | 7 |
| EPIC | K23 | 58 | +127 | 3000 | +4.2 | +6.3 | 0.6 | -0.9 | 5 |
| TRUTH | h6c | 21 | +59 | 2500 | +2.4 | +2.4 | 0.4 | -1.3 | 3 |
| TRUTH | K2 | 13 | +73 | 2500 | +2.9 | +2.9 | 0.4 | -0.9 | 3 |
| TRUTH | K3 | 21 | +71 | 2500 | +2.8 | +2.8 | 0.4 | -0.9 | 3 |
| TRUTH | K23 | 19 | +60 | 2500 | +2.4 | +2.4 | 0.4 | -0.9 | 5 |
| ICNT | h6c | 15 | -35 | 3000 | -1.2 | -1.2 | 3.5 | -6.1 | 6 |
| ICNT | K2 | 45 | +18 | 3500 | +0.5 | +0.6 | 3.1 | -6.1 | 6 |
| ICNT | K3 | 15 | -35 | 3000 | -1.2 | -1.2 | 3.5 | -6.1 | 6 |
| ICNT | K23 | 45 | +18 | 3500 | +0.5 | +0.6 | 3.1 | -6.1 | 6 |

## Reading (a direction, not a verdict)

- **Gains, named coins.** BR +84 → +365 (K2; above its random p95 +240; K23 +249 above +205). AIN +980 → +1 051 (K2, at the edge of its p95 +1 053) and +1 125 (K23, above its p95 +1 036). PTB −265 → +8 (K2) / +18 (K3) / +13 (K23) — all three **inside their nulls** (p95 +46 / +127 / +111; 24 windows, 7–14 fills). EPIC +68 → +127 (K2, K23; just above p95 +125 / +120). UAI −1 469 → −1 412 (K2) / −1 204 (K3) / −1 145 (K23): still a 31 % drawdown, 9–11 losses in a row in every variant.
- **Losses, named coins.** BULLA +201 → +43 (K2), +71 (K23); K3 +263. Q +110 → −11 (K2), −15 (K23); K3 equal. IRYS +45 → −72 (K2, K23). ARIA +141 → +93 (K2, K23). AGT +119 → +170 (K2), +188 (K3), but **+4 under K23**. The critic's against-list (BULLA × 0.5, Q × 0.5) reappears as the switch's own picks.
- **Not "in the moment".** K2 kept one cell for all windows of the month on AGT (f2 84 / 84), AIN (f0.5 82 / 82), BR (55 / 55), BULLA (42 / 42), EPIC (12 / 12), PTB (f2 24 / 24), UAI (71 / 71); it moved only on ARIA, ICNT, IRYS and, after the thin-evidence start in h6c, on Q and TRUTH (`picks-month-by-coin.csv`). With a cumulative-$ score a coin's pick is a per-coin constant after its first ~10 fills; K3 moved inside the month only on AGT (69 react / 15 maker) and ICNT (11 maker / 1 react).
- **Counts.** K2 is above h6c on 11 of 26 coins, equal 11, below 4; K3 7 / 18 / 1; K23 11 / 10 / 5. Above their own null p95: K2 on 4 coins (AKE, BR, EPIC, ICNT), K3 on 2 (BULLA by +4 $, ESPORTS by +1 $), K23 on 3 (AIN, BR, EPIC); a pure random pick puts about 1.3 of 26 coins above a p95. Fixed: f × 0.5 above h6c on 16 coins and below on 10; react 7 above / 15 below; maker 7 / 4 (15 equal); f × 2 9 / 16 with no fill on 12 coins.
- **Capital moves with the floor.** f × 0.5 takes more fills (BR 7 → 68, capital 1 000 → 2 500 $; AIN 165 → 374), so BR is +14.6 % of its own capital and +36.5 % of h6c's; AIN's drawdown goes 1.3 → 2.8 % and BULLA's 1.6 → 2.6 % under K2.
- So: the thesis holds in the month for **BR and AIN** (K2 / K23, above their nulls) and for **PTB** in sign only; as a rule for every coin it does not (4–5 coins lose under K2 / K23, the gain on the others is mostly equal or inside the null).

## What is not checked

- The windows are the 5 713 of 11 689 armed windows that the base ladder's stand-aside rule kept; the coin's own book deciding when to stand aside is **K1** (another executor), not here.
- The reaction (taker) fills use the tape only; the book check (turbo-critic A5) is not done, so react / K3 / K23 fills on thin coins (PTB, EPIC, TRUTH) are not money yet.
- A fill counts 500 $, no queue position, no capacity check, one month, seen data; the null is a random pick, not an out-of-sample test; a run on the unopened window 14.11–13.12 is not done.
- Scores are cumulative since 12.2025 (no decay); a decaying or windowed score would make the pick move "in the moment" — not tried (one rule per switch).

## Files

`fills.csv.gz` (all nine cells `variant` = h6c … f2-react and the three switches K2 / K3 / K23, columns of the h6c fills; **all history**, the result columns are cut to the month), `picks-by-window.csv.gz` (per coin and window: thin flag and the picked cell of each switch, all history), `picks-month-by-coin.csv`, `risk-month.csv`, `risk-with-null-month.csv`, `null-by-coin.csv`, `tables-month.md`, `key-coins-month.md`, `counts-month.md`, `reconcile.csv`, `reconcile-vs-critic-probe.csv`, `run.log`, `agg.log`.
Code: `tools/p42/tk1125/wick_k23.py` (run), `wick_k23_agg.py` (switches, null, tables, layer), `run_wick_k23.sh`, `test_wick_k23.py` (5 tests). Rerun (srv, niced): `STAGE=all NPROC=3 systemd-run --unit=tk1125-k23 --property=Nice=19 bash run_wick_k23.sh`.

## Wall

Run 468 s on 3 niced shards of a shared srv (K1 and K8 ran beside; load 7–8 of 8): 5 713 windows × 9 cells, 47 960 fills, 103 coins. Base: the turbo-critic's probe, 433 s on 4 processes for 11 variants over the same windows — 1.0× per cell; smoke (3 coins, 577 windows) 105 s; aggregation + null 32 s; tests 1.6 s.
