# TK-968 sanity — critic FIX 1–3 and 8 (09.12.2026)

Review: `docs/research/reviews/tk968-sanity-critic-2026-12-09.md` @ ff1a0e8f1 (thr_54iehchbse). Code `tools/p42/tk968/{fix1,fix2,fix2b,fix2c,scan,sanity_sum,cmp_year,test968}.py`; srv outputs `/data/tk968/smoke/fix*.txt`, `/data/tk968/fix/`.

## FIX 1 — code vs data: the code is exact

The refactored `park.compute` (this branch) on the OLD TK-954 input (`/data/tk930/run/w`, liquidations `/data/tk931/liq`) for the 9 smoke trades that are in `park.npz`: **554 958 / 554 958 cells exactly equal** (NaN = NaN), τ grids equal, `extra=True` leaves the 129 columns unchanged. Every difference vs TK-954 is data.

## FIX 2 — the data causes

Swap one piece of the TK-955 window into the TK-930 dict at a time (same ±60 s, same code), share of park cells within 2 % of `park.npz` (9 smoke trades, `fix2.txt`):

| piece swapped | 2025 (2 setups) | 2026 (7 setups) | families that move |
|---|---|---|---|
| trades | 1,0000 | 1,0000 | none |
| normals | 0,6784 | 0,9716 | walls, flow, blink, spoof, tape (÷ normal) |
| book rows | 0,9580 | 0,9132 | layering, blink, flow, stuffing |
| all three (= the smoke pass) | 0,6637 | 0,8876 | |

**BEATUSDT ×32 is not a different trade stream.** Trades in [t, t + 60 s): binance.vision aggTrades 8 039 aggregates = **17 894 trades by id**, sell qty 374 665, buy qty 290 185; TK-955 **17 894**, same quantities; TK-930 17 896 (2 more prints at equal quantities). Trades are right in both. The ×32 comes from the **tick**: TK-955 takes the tick as the gcd of every replayed price → 1e-5 (24 off-grid book rows of 3 978 909, 8 off-grid trades, 1 in the vision minute), while the book lives on 1e-4 (TK-930's tick). With a 10× too fine tick the per-distance normal is 0 at 9 of 10 distances (norm1 bid d 0…5: TK-930 76,7 · 35,9 · 72,3 · 86,5 · 132,8 · 135,4; TK-955 78,1 · 0 · 0 · 0 · 0 · 0), so every «÷ normal at its distance» feature, the L ± 2 ticks wall and the «3 / 10 ticks» bounds are off. **This is a defect of the TK-955 path, not a valid difference.** Fixed (`feat.py` `eff_k` / `rebin`, amendment 2 item 1): BEAT smoke setup within-2 % share vs TK-954 **0,433 → 0,904** (the rest = the row stream below). Scope over all setups: see «Effective tick» below.

**The systematic blink / ladder shift is the row stream (mechanism, `fix2c.txt`).** TK-930 rows = every raw diff row within ±3 % of L, including rows that repeat the current quantity; TK-955 rows = the net change of the ±1,5 % mid view per ms. Over the 8 smoke trades with equal ticks: TK-930 300 586 rows, TK-955 283 345; TK-930-only rows = outside ±1,4 % of L 19 028 · no-change rows 15 097 · other 5 162; TK-955-only = view-edge entries 14 231 · other 7 815. blink_bids = blink cycles ÷ book rows (30 s): the cycles hardly move (median ratio ×0,99…1,04 on 7 of 8 setups; SPACEUSDT ×1,27), the denominator is smaller (×0,86…0,98) → blink_bids ×1,02…1,41 (median ×1,09). Example frame PLAYUSDT 02.06.2026, τ = t + 29,75 s: rows in [τ − 30 s, τ) TK-930 30 712 / TK-955 27 924, blink_bids 0,0292 / 0,0318. Ladders (no zone filter) also count view-edge entries. Consequence: the fixed TK-935 cuts of S9 / S10 / S18 fire more often → recomputed by the TK-935 rule on these setups (amendment 2 item 2).

**Per-year equal share** — see «Per year vs TK-954» below (full pass, k = 1 and fixed k > 1 separately).

## Effective tick (scope, `/data/tk968/fix/scan.tsv`, `sanity_sum.txt`)

Per setup the largest k with ≥ 99,9 % of the window's book rows on the k·g grid ([t − 4 min, max(t + 3 min, exit)], ≥ 500 rows):

| year | setups | k > 1 | k values | by class | stops with k > 1 |
|---|---|---|---|---|---|
| 2025 | 883 | 53 (6,0 %), 11 coins | 2: 1 · 10: 52 | touch 33 · win 10 · small 5 · no-fill 3 · stop 2 | 2 of 31 |
| 2026 | 1 132 | 64 (5,7 %), 11 coins | 2: 5 · 5: 2 · 10: 57 | touch 38 · win 9 · small 7 · no-fill 7 · stop 3 | 3 of 20 |

Coins: BEAT 11, GUA 10, BTW 9, MYX 8, VELVET 8, LAB 7, AKE 7, EVAA 6, SIREN 6, AVNT 6, XVG 6, SOON 4 … The TK-930 ticks are not a reference either (gcd of a short sample: 2e-5, 3e-5, 5e-5 seen where the exchange grid is 1e-5 / 1e-4). norm5 for k > 1 is rebuilt as a sum of medians: on the 1 853 k = 1 setups that formula gives p10 0,47 · median 0,84 · p90 0,96 of the stored median of sums → `normL` of the k > 1 setups is biased low; hence the sensitivity line without them (amendment 2 item 1). Side note: the TK-930 / TK-955 «[d − 2, d + 2]» window is computed as [d − 1, d + 3] (`cumsum(pad(2, 3))[5:] − [:-5]`); kept as is (definitions unchanged), noted.

## FIX 3 — the no-normal drops (45; `sanity_sum.txt` has the per-setup table)

| year | month | n | coins | class | reason (every one: status partial, the whole 63 min window unverified) |
|---|---|---|---|---|---|
| 2025 | 06 (28–30.06) | 3 | H, 1000000BOB, DMC | touch 3 | book chain broken Jun–Jul 2025 (TK-952 flag); H also 2 missing book hours |
| 2025 | 07 | 10 | MYX, 1000000BOB, DMC | touch 4 · no-fill 2 · win 2 · small 2 | book chain broken Jun–Jul 2025 (TK-952) |
| 2025 | 10 | 20 | RVV 12, 币安人生 6, RIVER, LAB | touch 12 · small 3 · win 3 · no-fill 2 | 2 orderbook hours missing in CHFT (no book → no normal sample) |
| 2026 | 03 | 3 | SIREN | touch 2 · small 1 | 2 orderbook hours missing; 03.2026 trade-loss month (TK-952) |
| 2026 | 04 | 9 | SIREN, BANK, JOE, NAORIS | touch 6 · win 3 | 2–3 orderbook hours missing |

Stops dropped: **0 of 31 (2025), 0 of 20 (2026)** → the 10 % rule does not trigger. Trades dropped: 2025 small 5 · win 5; 2026 small 1 · win 3. The 13 June–July ones are in y06 / y07, which amendment 2 item 12 drops anyway (В-266). Link to В-266: the 13 June–July drops are the TK-952 broken book chains at the start of the CHFT history (28.06.2025), not an effect of the deletion; the October / March / April drops are missing CHFT book hours.

Dropped setups have no feature row → no fire in any Q3 cell → the base trade (amendment 2 item 3).

## FIX 8 — synthetic test (`test968.py`, srv `/data/tk968/test/`)

100 synthetic setups (per year 10 stops · 15 small · 15 wins · 10 touches), frames every 250 ms, closed-form price paths.

| check | result |
|---|---|
| Q1a planted stop feature | AUC 1,000 / 1,000 — PASS |
| Q1a noise / shuffled-label features | median of 36 noise AUCs 0,482; shuffled 0,450 / 0,483 — PASS |
| FIX 4 post_max only for trades open at + 3 min | 20 / 20 stops, 0 others — PASS |
| Q1d planted stop-coming / small-coming (set A) | AUC 1,000 / 1,000 both — PASS |
| Q2 SR(1; 0,1) first fires vs hand count | 30 / 30 at t + 38 500 ms = hand — PASS |
| Q2 adverse first fires vs hand count (mid up) | d 10 / 20 / 30 bps at t + 10 250 / 20 250 / 30 250 ms = hand; 0 fires on non-stops — PASS |
| Q2 θ matching | model firing setups on the hold-out = SR's (18 = 18) in all 6 cases — PASS |
| Q2 shuffled (TK-950 rows permuted) | median of 36 set AUCs 0,498 (0,461…0,536) — PASS |
| **Q2 planted eat feature: AUC ≈ 1 and precision ≈ 1** | **AUC 0,993 but first-fire precision 5,9 % / 4,3 % (set T), 9,1 % / 20,0 % (A) — FAIL** |

The failure is the model rule, not the code (`test_minchild.py`, same planted data): with PS-1267's min_child_samples = max(15, 1 % of the training ROWS) no leaf can hold only positives when positives are < 1 % of the frames (here 200 positives vs 600 min rows per leaf), so the perfect feature is never isolated and the first frame-level false positive of every setup fires first. With max(15, 1 % of the POSITIVE rows): AUC 1,000 and precision 100 % (25 / 25) in both years, sets T and A. FIX 5 (all rows, no negative subsample) makes the positive share 4× smaller, so the old rule would bite harder on the real eat frames (TK-954 trained on all positives + ¼ negatives). Proposed as amendment 2 item 13.

**Re-run with the final code (item 13 in, `/data/tk968/test.log`, 09.12 02:10 UTC): ALL PASS** — Q2 planted eat feature (set A, W) AUC 1,000 / 1,000, first-fire precision 100 % / 100 %; every other line as above (shuffled Q2: median of 36 set AUCs 0,496, range 0,458…0,544; θ matching 18 = 18 in all 6 cases).

## Per year vs TK-954 (critic step-0 re-check FIX 1, `tk968-step0-critic-2026-12-09.md` @ 0841d500e)

**Normal scale by year** (`normratio.py`, srv `/data/tk968/fix/normratio.txt`): per setup, the TK-955 normals as the feature pass uses them (rebinned to k·g when k > 1) ÷ the TK-930 normals of the same setup; Σ over both sides and distances 0…9 (norm1, norm5) or both sides (normsum). 1 732 setups in both inputs (2 without a normal file).

| year | group | n | norm1 p10 / med / p90 | norm5 p10 / med / p90 | normsum med |
|---|---|---|---|---|---|
| 2025 | k = 1 | 705 | 0,992 / 1,000 / 1,005 | 0,994 / 1,000 / 1,004 | 1,000 |
| 2026 | k = 1 | 921 | 0,993 / 1,000 / 1,005 | 0,995 / 1,000 / 1,003 | 1,000 |
| 2025 | k > 1, TK-930 tick = k·g | 19 | 0,994 / 1,001 / 1,026 | 0,558 / 0,720 / 0,921 | 1,000 |
| 2026 | k > 1, TK-930 tick = k·g | 16 | 0,923 / 0,999 / 6,511 | 0,474 / 0,876 / 3,266 | 1,000 |
| 2025 | k > 1, TK-930 tick finer | 30 | 6,7 / 27,8 / 79,2 | 5,2 / 33,9 / 65,9 | 1,000 |
| 2026 | k > 1, TK-930 tick finer | 41 | 3,5 / 20,6 / 78,8 | 2,3 / 23,9 / 41,4 | 1,000 |

On k = 1 the normals are the same data (median 1,000 both years) → the year medians do not differ by > 10 % → **no per-year rescaling sensitivity line**. The 0,68 of the 2025 normals swap (FIX 2 table) came from the k > 1 BEAT setup. On 71 of the 117 k > 1 setups the TK-930 tick was too fine as well (= g, or a gcd 2e-5 / 3e-5 / 5e-5 of a short sample), so TK-954's own per-distance normals there were ×3…×80 too small; the k > 1 norm5 sum-of-medians bias (≈ 0,72 / 0,88 where the ticks agree) is the one stated in amendment 2 item 1. All k > 1 setups carry the sensitivity line without them.

**Park cells vs TK-954 per year** (`cmp_year.py`, srv `/data/tk968/fix/cmp_year.txt`; engine trades also in `park.npz`, τ ∈ [t, t + 59,5 s], within 2 %), after the k > 1 delta:

| year | group | trades | cells within 2 % | families that differ most |
|---|---|---|---|---|
| 2025 | k = 1 | 234 | 0,878 of 7,2 M | layering, blink, flow, walls, spoof, stuffing |
| 2026 | k = 1 | 304 | 0,873 of 9,4 M | blink, flow, layering, walls, spoof, stuffing |
| 2025 | k > 1 (fixed tick) | 17 | 0,547 of 0,5 M | flow, blink, tape, spoof, iceberg, layering |
| 2026 | k > 1 (fixed tick) | 19 | 0,494 of 0,6 M | flow, blink, tape, iceberg, depth, spoof |

The k = 1 share is the same in both years (0,878 vs 0,873): the row-stream difference (FIX 2) is not year-dependent, so the cross-year models do not read a year-shifted input. k > 1 differs by construction (TK-954 itself used too-fine ticks on most of them, table above).

**Full pass state** (`/data/tk968/full`, 2 015 setups): 1 969 with features · 45 «no normal» (FIX 3 table) · 1 error: EVAAUSDT 16.11.2025 touch (i 71, k = 10: its normal file holds only 20 fine distances → 2 coarse ones, IndexError) → no feature row, base action like the no-normal setups. Pass time 9 009 s (6 jobs, old code) + k > 1 delta 543 s.

**Truncated normals (found while checking the delta, `dchk.py` / `kchk.py`).** TK-955 sizes the normal's distance range D from the mid of the first normal sample; on 10 k > 1 setups that first mid is broken (D < half of 1 % of L): BLESS 29.10.2025, BULLA 04.12.2026 (the only trade: a small minus), GUA 16.06 / 21.06.2026, MYX 28.06.2026, GWEI 25.07.2026 and others, all touches except the BULLA trade → fewer than 10 coarse distances, the features past D are NaN. Every k = 1 setup has a full D: the 6 with < 10 distances are coins where 1 % of L is 7–9 ticks (ALICE, KDA), so they are not truncated. All of them are inside the k > 1 group, which already carries the sensitivity line; no recompute. A TK-955 source fix (`tk955-fixtick`, dominant tick in `extract955.py`, the 21 k > 1 coins → `/data/tk955/fixtick/win`) is running in another thread; TK-968 does not wait for it.

**Delta re-run check (FIX 2):** the new `feat.py` (eff_k / rebin, + `k`, `k_share` in `info.jsonl`) on 24 k = 1 setups already in the running pass (`/data/tk968/smoke20`, 12 per year: 5 trades · 5 touches · 2 no-fills, seed 968): **every array of every `f/<i>.npz` byte-equal (24 / 24; tau, X, XE, X9, bad)**; `info.jsonl` differs only in the new `k` / `k_share` and the timing field `s`. → only the 117 k > 1 setups are recomputed.


