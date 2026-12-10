# TK-956 step 2 — step-1 eat score at the signal as a skip on K5N setups (money), 2026-12-09

Source (srv): **2b main** `/data/tk956/xs2b/read2b.md` + `read.json`, `/data/tk956/sig2b/sigcond.md`; **2a side** `/data/tk956/xs/read2a-l.md` (= `read2a.md` + step label). `read_sig.py` @ 034e0f941. Protocol: PS-1240 step 2, PS-1286 / PS-1288 (amendments 9 / 9b), PS-1294, PS-1298, PS-1311, **PS-1312 (amendment 15: 2b = main look)**, **PS-1313 (amendment 16: empty watch history → ΔZL = 0; error counted)**, **PS-1316 (amendment 17: P = 0 frame not scored)** — 16 and 17 filed before any 2b output. Engine = TK-954 binary, batch gates passed (`/data/tk956/s2b.log` «done; gates passed» 21:42 UTC). Money 500 $, lev 5, 4 ms. Base = K5N (c5n of the same batch). В-267: affected setups vs a 400-draw chain-pattern null (rng 1288), per year.

## Verdict (step 2b = main look, PS-1312)

**«не работает»**: the step-1 eat score at the signal does not give a skip that beats the random null in both years. All 4 wf lines are **«degenerate (flat θ)»** in 2025 (θ from earlier months flags 36 / 47 / 9 / 18 % of the scored candidates vs q 20 / 30 / 20 / 30 %); their rank fallbacks (q by rank inside the month, θ not causal) are **«не работает»** on all 4. 2026 alone: the HIGH-score skip is **Δ ≈ 0 $** (+26 rank / +10 wf) against a NEGATIVE null (p50 −144 / −175): the skipped setups are break-even, there is no $ gain over K5N, and the Sharpe rise comes from fewer trades. The excess over the null is consistent in 2026 (+77 … +185 over rank / wf / clean / hour-weighted / Jun–Nov; some lines «null pulled», which biases toward false−) → **a 2026-only lead for option (b) below, not a candidate**. 2025 goes the other way (rank high q20 Δ −133 $, excess −148).

**2025 wf lines are void (cold start):** their degeneracy sits in 2025-10, the first acting month, whose θ comes from the 56 Sep candidates only (low q20 flags 78 / 149, high q20 6 / 149). The 2025 reading is the rank lines.

| line (2b, full set) | year | affected n | Δ $ | null p50 / p95 | CI 95 % | stops removed n · $ | small removed n · $ | wins removed n · $ | verdict |
|---|---|---|---|---|---|---|---|---|---|
| skip low q20 (rank) | 2025 | 42 | −61 | +1 / +134 | −188 … +51 | 1 · +32 | 8 · +18 | 13 · −111 | |
| | 2026 | 65 | −60 | −24 / +94 | −213 … +80 | 2 · +62 | 10 · +19 | 17 · −141 | не работает |
| skip low q30 (rank) | 2025 | 57 | −35 | −35 / +121 | −184 … +133 | 4 · +127 | 11 · +25 | 18 · −187 | |
| | 2026 | 99 | −144 | −90 / +66 | −324 … +27 | 2 · +62 | 20 · +58 | 33 · −264 | не работает |
| skip high q20 (rank) | 2025 | 51 | −133 | +15 / +144 | −378 … +55 | 3 · +96 | 9 · +36 | 19 · −265 | |
| | 2026 | 82 | +26 | −144 / −9 | −177 … +260 | 3 · +167 | 21 · +74 | 24 · −215 | не работает |
| skip high q30 (rank) | 2025 | 86 | −106 | −12 / +142 | −366 … +89 | 4 · +127 | 16 · +65 | 24 · −298 | |
| | 2026 | 101 | −119 | −200 / −48 | −375 … +135 | 4 · +207 | 26 · +87 | 37 · −413 | не работает |
| skip high q20 (wf θ, degenerate 2025: 9 % flagged) | 2025 | 24 | +25 | +23 / +99 | −87 … +160 | 3 · +95 | 2 · +3 | 13 · −73 | |
| | 2026 | 78 | +10 | −175 / −20 | −233 … +269 | 4 · +206 | 21 · +66 | 25 · −263 | degenerate (flat θ) |

(«removed» = removed − added in the affected set; the wf low / high q30 lines and the clean / Jun–Nov subsets in `read2b.md`, same picture: clean 2025 rank lines Δ −31 … −93, 2026 high lines excess +68 / +159 over a negative null.)

Key metrics of the full lines (K5N base vs the lines; 2025 = Sep–Dec, 2026 = Jan–Nov):

| line | year | n | перехай d | win rate % | Sharpe | max stops row | max minuses row | stops n · $ | small n · $ | R:R |
|---|---|---|---|---|---|---|---|---|---|---|
| K5N | 2025 | 215 | 43 | 55,3 | 1,28 | 2 | 8 | 24 · −864 | 72 · −217 | 0,94 |
| skip high q20 (rank) | 2025 | 184 | 43 | 54,3 | 0,40 | 2 | 8 | 21 · −768 | 63 · −181 | 0,88 |
| skip high q20 (wf, degenerate) | 2025 | 197 | 43 | 53,8 | 1,42 | 2 | 8 | 21 · −769 | 70 · −214 | 1,04 |
| skip low q20 (wf, degenerate) | 2025 | 184 | 43 | 56,0 | 1,75 | 2 | 6 | 19 · −704 | 62 · −193 | 0,98 |
| K5N | 2026 | 325 | 39 | 61,2 | 3,68 | 2 | 6 | 18 · −701 | 108 · −295 | 1,31 |
| skip high q20 (rank) | 2026 | 277 | 43 | 63,2 | 4,10 | 2 | 5 | 15 · −533 | 87 · −221 | 1,42 |
| skip high q20 (wf, degenerate) | 2026 | 275 | 44 | 63,3 | 4,10 | 2 | 5 | 14 · −494 | 87 · −229 | 1,44 |
| skip low q20 (wf, degenerate) | 2026 | 298 | 40 | 60,7 | 3,66 | 1 | 5 | 16 · −639 | 101 · −279 | 1,35 |

- No line beats K5N on перехай in either year (43 = 43 in 2025, 40–44 vs 39 in 2026).
- Trials: 4 wf looks (step-2 family, PS-1312 item 5) + 4 rank fallbacks; family chance of «кандидат» or better 0,127 (wf) / 0,073 (rank). Rule lines dropped (rule score ties at the signal 98 %).
- Traded keys outside the candidate set: 0 / 0 on every line.

## Coverage and domain (PS-1312 item 3, PS-1313, PS-1316)

- T1 gate: 569 coin-days = 554 ok + 7 nobook + 8 source missing; candidates 1 095: no store 23, no frame 142 (2025 78 / 2026 64), no wall at L (P = 0) 5 (1 / 4), errors 0, **scored 925** (364 / 561) — vs 289 in 2a.
- **Outside the step-1 frame domain (dist_bps > 30 or dist_ticks < −3): 270 / 364 = 74 % (2025), 433 / 561 = 77 % (2026).** Signal frame dist_bps p10 / p50 / p90: 21 / 34 / 63 (2025), 23 / 35 / 70 (2026). The step-1 model was trained and validated on 17–30 bps (dist_ticks ≥ −3); three quarters of the 2b scores are extrapolation.
- Dirty episodes among the scored signal frames: 150 / 364 = 41 % (2025), 144 / 561 = 26 % (2026) (flag = the episode's dirty state at its end, so an upper bound for «dirty at the signal»). **Step 1 trained on clean episodes only** (the default path emits no frame once an episode is dirty, `walls.py` line 470) → a dirty frame is out of domain too. Of the dirty frames, 102 (2025) / 109 (2026) are also outside the distance domain; so **outside the step-1 domain by distance or dirt: 270 + 48 = 318 / 364 = 87 % (2025), 433 + 35 = 468 / 561 = 83 % (2026)**; in-domain (≤ 30 bps, dist_ticks ≥ −3, clean): 46 / 93.
- Score at the signal vs step-1 frames 17–30 bps (sigcond): s_wf p50 0,0002 / 0,0003 vs 0,0000 / 0,0001, p90 0,0023 / 0,0030 vs 0,0005 / 0,0031.
- Wall at L: P_norm ≥ 3 share 80 % / 73 % — forced episodes at L are mostly, not always, K ≥ 3 walls.
- PS-1312 sample (critic review 23 ask, nfdiag on the 45 former «no frame» checked before the run): 38 / 45 get a 2b frame (mostly 30–70 bps from L, 1 of 38 ≤ 30 bps), 7 none (whole-day unverified book); categories: first frame after the signal 24 (4 dirty), last frame > 60 s old 12 (5 dirty), no frame at all 9 (3 dirty).

## Step 2a — side look only (PS-1312 item 4)

«2a: subset with a frame ≤ 60 s before the signal, 289 / 1 095, not a first approach.» Affected n 2–9 per year on every line → «мало сделок» (wf high q30 «degenerate (flat θ)»; rank line high q30 «мало сделок»); null pulled to the action on all lines; family chance 0,087 (wf) / 0,032 (rank). Adds no look to the 2b verdict.

## 4-cell check (В-264)

Cell: **true−** for «skip by the 2-s eat score at the signal» (critic review 24 PASS), **with a domain caveat** (false− attack):
- Opposite direction tested: both tails (low / high), q 20 / 30; the 2026 high-tail gain flips sign in 2025.
- Untested variant: the score inside its own domain. 74–77 % of the signal frames lie 30–70 bps from L, where the eat model was never trained; the in-domain part (139 signals: 46 / 93, distance and clean) was not read separately (not pre-registered). So the result is «the step-1 score, applied at the signal, does not sort our setups», not «wall-eating information does not help the setup».
- Σ $ only? No: affected Δ vs null per year, stops / small / wins split, key metrics above.
- Old data? Same K5N batch as the base (c5n), engine TK-954, the whole read window (Sep 2025 … Nov 2026).

## Not computed / what next (for the coordinator)

- Development (owner rule «если находишь что то - не рубишь гипотезу а развиваешь» — step 1 is true+, step 2 is the transfer that fails), critic review 24 order: **(b) first** — a signal-domain model: frames 30–70 bps from L, label «L eaten / broken before price reaches it»; new protocol + critic before any fit; the 2026 high-tail lead above is its motivation. (c) the score after the entry, when price is ≤ 30 bps = TK-968 PS-1282 / PS-1283 family (running there). (a) the in-domain subset (46 / 93 signals) — underpowered and post-hoc after the full read: dropped (if ever read, labelled «post-hoc, after the full read»).
- Read_s1 bootstrap speed-up (TK956_BOOT_THREADS): bit-equal on synthetic (5 rngs, values and rng state); the on-pool old-vs-new check (rng 956 / 1284 / 1278 / 1297; unit `tk956-bootchk`) is running and stays a condition before any read_s1 rerun uses the threaded path.
