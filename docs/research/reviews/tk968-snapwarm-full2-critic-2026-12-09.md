# TK-968 — live critic: P-2 snapwarm read (968-A) and the full2 rows gate, 09.12.2026

## 1. P-2 — warm (2025-format) vs snapshot-anchored book, 360 exact 2026 windows

Inputs: srv `/data/tk968/snapwarm/report.md` (rerun 16:24 UTC with the #7 print; `report.pre7.md` beside, every other table identical), `/data/tk968/snapwarm-ctl/report.md`.

**Verdict: the 2025 book format does not change the park features or Q1 at the signal. The 2025 «at the signal» reads stand as measured; P-2 gives no ground for «не ясно: данные» on format grounds.** Cell: true− for a format effect, attacked for false− below.

| rule | what the report shows | reading |
|---|---|---|
| 5(a) wall at L | largest of the six lines at signal − 3 min, θ 3, f 0,5 = 5 % (the upper line, 5 stored walls with no warm frame); misses and phantoms 0 %; at the signal ≤ 8 % (θ 10) | < 20 % → the warm book stands for the wall at L |
| 5(a) worst case (critic) | the 6 dropped windows counted as missed walls: (5 + 6) ÷ (96 + 6) = 11 %; at the signal θ 10: (9 + 6) ÷ (115 + 6) = 12 % | still < 20 % |
| 5(b) families / flags | every family «stable» at the signal (median share \|Δ\| > 20 % ≤ 3 %; min ρ 0,967 `bmax_bps`); flags flip ≤ 1 % | no format-dependent family; nothing removed in H |
| T5 Spearman | min ρ 0,967, ratios 1,000 | no family below 0,8 |
| table G (U8, unselected line) | loss vs win: corr 0,999, mean \|ΔAUC\| 0,001; stop: corr 0,998, 0,002; #7 informative subset: loss 50 features, corr 1,000, 0,001; stop 93, corr 0,998, 0,003 | not format-dependent (the stop label only «no difference seen») |
| 5(c) | no stored AUC CI excludes 0,5 (H3, G) | nothing to read |
| θ check H1 (2026 fit → 2025) | the stored 2026 stop fit already blows up on 2025 (A ×2,96, A-liq ×2,87 at q 5 %); swapping the exact windows to warm does not remove it (A ×2,87, A-liq ×4,70) | the blow-up is NOT the data format (the reverse case of 5(c)); loss label: no blow-up either way |
| H2 (2025 fit → 2026) | fired shares stored vs swapped equal within 1 setup | no format effect |
| extractor control (PS-1290 FIX 1) | 11 setups, 2 599 564 cells, 100 % bit-equal | the stored side is reproducible; warm − stored = the snapshot only |

**Tape gate (U9): 1 % (rule: 0 %).** Not blocking: a noise floor above 0 can only ADD to the B–F differences; all of them are already far below their thresholds (5 % vs 20 %, ≤ 3 % vs 50 %), so no decision can flip. Required line in the card: the setups behind the 1 % (feature, moment) with their warm status (chain break / partial / unverified span). If any of them shows warm features taken from the stored store, the read is void.

### False− attack (why «no difference» is not a broken pipeline)

The warm pass is a different book: snapshot messages dropped per window p50 3 (max 73); 16 warm frames missing at the signal (bad flag) where stored has them; 27 partial windows, 63 with a chain break before the signal; 7 of 112 trades lost from the warm fit (train 314 vs 321); far-book walls move (`bmax_bps` ρ 0,967). The equality near the price has a mechanism: on these coins every level near the price is rewritten by diffs well within 90 min, so a book rebuilt from empty matches the snapshot-anchored one there; only far levels (walls family, max distance) keep stale differences.

Card line required: setups with all 188 features bit-equal at the signal, warm vs stored (n of 344).

Limits stay as stated in PS-1289 § 7: exactly 90 min of warm-up (≈ 40 % of the 2025 windows warmed longer, so the shares are an upper bound for 2025); the exact set is the coins / months with snapshots (85 % Aug–Dec 2026), not a random 2026 sample; 6 stops → the stop cells are blind.

H1 note for the card: the stop-label fits (20 positives) move their fired share ×1,6–2 between two training sets whose features differ by ρ ≥ 0,999 and by 7 rows — the stop models are unstable, not format-driven.

Code note: the snapwarm compare runs on `code/sw/tk968/lib968.py` (md5 396cd398…, the pre-amendment-13 `fit` returning 2 values). For H this is the same θ (inner 75 / 25 hold-out, probability scale, the full model scores another year); no rerun needed. Card line.

## 2. full2 rows gate (`full2/.critic-ok`) — PASS, touched 16:25 UTC

Input: `kb/task/TK-968/out/rows.log` @ 3ecc4a463 (batch A, after the q3b batch-skip fix 603ef54cf).

- Delay gate: all 6 jobs |Δ p50| = 0 s (slot-wise draws). Skip has no delay (0 s, the gate is trivial there).
- Short draws: 0, except exit|2025 1 of 400 (0,25 % ≤ 5 %).
- R5 plan: skip both directions null (stops and small both cut); exit and cut keep their nulls (stop class, amendment 13); boost its own null.

| family | pick → read | read-year affected n | Δ $ (stops · small · wins) |
|---|---|---|---|
| skip | 2025 → 2026 `vxk6` | 118 | −252 (+33 · +51 · −336) |
| skip | 2026 → 2025 `vxk12` | 117 | −61 (+128 · +37 · −226) |
| exit | 2025 → 2026 `vxx27` | 19 | −63 (+302 · −296 · −69) |
| exit | 2026 → 2025 `vxx31` | 37 | −293 (+348 · −478 · −164) |
| cut | 2025 → 2026 `vx2c42` | 8 | −41 (0 · +3 · −44) |
| cut | 2026 → 2025 `vx2c31` | 12 | −30 (0 · +12 · −42) |
| boost | 2025 → 2026 `boost5` | 28 | +84 (−17 · −11 · +112) |
| boost | 2026 → 2025 `boost5` | 22 | +102 (−16 · −20 · +138) |

Notes for the read (not gates):
1. «fired 0 · non-traded fired 0» is printed on every pick line but applies to the entry family only — print it for entry only.
2. Delay p90 differs where p50 is equal (exit|2025: cell 1014 s vs null 1314 s, 19 rows) — print beside, the gate is p50 as written.
3. Cut affected n 8 / 12 → expected «мало сделок»; its null is cheap, keep it.
4. Boost is the one family positive in both read years (same pick `boost5` both directions); its stops and small losses grow (−17 / −16, −11 / −20) — the read gives stops n · $ and small n · $ as separate lines per month.
5. Entry / lot 2 are batch B (`eng2b`): a separate rows gate.
