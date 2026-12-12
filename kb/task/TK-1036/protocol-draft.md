# TK-1036 — retests, FIXED family: pre-registration protocol DRAFT (not in the Chronicle yet; no run)

**Status.** Draft for the critic. After a critic PASS the sections go to the Chronicle (`chron.py protocol new P-42-retest-fixed`, `chron.py psec add … --prereg`); until then nothing here is immutable. Parallel executor TK-1037 writes the event-driven family (its own draft); the shared items are marked «shared» (§13). Everything below is **seen data** (the 615 base trades were read by TK-1024 / 1026 / 1028 / 1029); counts quoted from `kb/task/TK-1036/counts.txt` (measured on the stored rows of `kb/task/TK-1029/retests.csv`, no engine run).

**Owner words (verbatim).** «я думаю что помимо тупых тейк стопов и трейлов надо потестить ретесты» · «для ретестов на время можно выключить или ослабить выход по возврату за уровень» · «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков … сообщающиеся сосуды» · «ретесты как раз надо посчитать не только фиксированные но и ивен дривен. то есть разные» (H-375 note) · «я думаю что ретесты длинные не будут работать типа как у твоего примера arp» → «это надо проверить» (TK-1029).

| his word | our definition | decides? |
|---|---|---|
| «потестить ретесты» | retest = after our lot-0 fill the price prints ≤ L × 0.99 (break), then returns to the band entry L × 0.997 (TK-1029 definition, so counts compare) | yes: the object |
| «выключить или ослабить выход по возврату на время» | arm A: rt off / loosened / held 30 s / half the lot never returns (engine params) and a PAUSE of W minutes after the touch (needs code) | yes. «на время» = a window; the engine has no window key (§6.1); the global versions are the nearest it has and act on every trade, not only on retests |
| «увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков» | wins vessel (n × W) up, small minuses (n × S) down, read as TWO lines beside the stops line; «чуть» sets no number | yes: no single net > 0 bar (the TK-1028 Amendment 2 reading); he named no size |
| «не только фиксированные но и ивен дривен» | this card = fixed (distance from the level, time window); event sensors = TK-1037 | frame |
| «ретесты длинные не будут работать» | time in the band: share failed 30 % for ≥ 60 s (9 of 30) against 9 % overall (TK-1029); not known at entry, so it is a cutoff EXIT (model cells Bx30 / Bx60), never an entry filter | a split read after the look, not a rule |

## 1. VESSELS row

| field | content |
|---|---|
| vessel | long profit (wins, WIN) up, small minuses (SM) down; stops are the price (they go UP in arm A and arm B) |
| reason | a short that stays in, or is added / re-entered, on the retest of the broken level sits at the point where the stop can be put just past the level (small risk), and the move after a held retest is far: TK-1029 measured 236 held retests at or after an rt exit with the price's 24 h minimum −14.9 / −9.3 / −5.8 % (p25 / p50 / p75) from our exit fill, so 75 % fell ≥ 5.8 % (measured; re-computed in `counts.txt` §4). The rt exit now cuts exactly that fall: it ends 441 of the 615 base trades. This is a reason, not a condition on who is forced |
| size of the move | not given as a pp number (§1.2: the hindsight bound sizes nothing); target = a share of the gap to the next rung (4 % a month, base +3.05 / +3.20 % at $500, TK-1024) |
| ceiling (counted) | §1.2 |
| opposite direction | counted in the same pass: tighter return exit (A7: rf 0.1); buy the failed retest (descriptive count from the 33 failed rows, §1.2); do-not-trade = the base |
| data | the tick store (aggTrades prints, ms; `/data/p42-tk599/tick-store`, 2025 via `/data/tk904/w/ticks`) sees the retest at event level; no book needed for the fixed family. Wall rows H-040 / H-052 / H-090 / H-113 / H-166 need the book and belong to TK-1037 |
| tail read | §1.3, before any run |

### 1.1 What was read first (old retest rows: directions, not closures)

H-040 (new wall at the broken level), H-052 (false breaks with retest after long-closing moves), H-090 (retest of a level with a wall), H-113 (hold while the bounce confirms step by step), H-166 (retest of the broken level 5–30 min after a big-wall break continues the break): all pre-P-42, Bybit densities, status dropped by В-56 as a wall direction and **never computed** (no wall journal / book): they say nothing about price-only retests; H-166's «5–30 min» lag is the same quantity as our lag table (76 of 367 retests, §1.2) and is kept as a split of arm B. H-204 (after a pump, failed retests above the mid-move → dump within 6 h; N ≥ 1 failed retests lift 0.87–1.04, CIs cross 1; 9 months, pump era, other object): label «не работает» pre-В-282 = a direction; read as the nearest old number for the FAILED class (no lift at that definition), not reused. L_mk2 (TK-641 / TK-691): the maker «retest at the level price» entry for the LONG side; in-sample +180.8 $ / 327 trades, Sharpe 3.41, gate g3 not passed on c539 (0.634 $ per trade against L_base 1.021) — «found on these data»; a short mk2 cell was not looked up (to be read before the run: `chron.py find mk2`). TK-992: one re-entry after the return exit on the engine's OWN later signal: ceiling 5 of 454 exits, 0.14 pp a month — a different trigger (the retest band fires 268 times, §1.2), so that ceiling does not transfer. TK-886 H1 (maker return exit `rm` 1 / 2): printed −23.0 / −0.1 and −26.1 / −4.4 (units not re-read) on the K0N base of TK-886. TK-989 / L-910: the engine rt exit fills at the trigger print; the quote «our order, zero delay, no impact» (E + Δ) is 2.55 / 2.38 pp a month against the engine's 3.26 / 3.25 on K0N and the true line is at or below it on return exits (the order-book replay line is itself wrong: rt exits 16 / 36 bps worse than real takers' fills, cause not established). So **every cell that removes rt exits also removes an optimistic engine fill: the engine line understates arm A's true gain** (fill-line caveat, §7).

### 1.2 Counted ceiling (stored rows, measured; `counts.txt`)

Base `x_e25_cn`, 615 trades, 01.08.2025–13.11.2026 (470 days ≈ 15.45 months), Σ % of the deposit: wins 334 · +145.29 · small minuses 239 · −29.51 · stops 42 · −65.31 · NET +50.47. **By exit kind:** rt 441 trades = 239 small minuses (−29.51, avg −0.123) + 202 small wins (+29.68, avg +0.147), net +0.17 over 16 months; trail 132 wins (+115.60, avg +0.876); stop 42 (−65.31, avg −1.555). All 239 small minuses are rt exits; the rt vessel is a net-zero pot of 441 trades that the owner's lever opens.

Retest pools (D 1 %, band, turn 0.3 % as TK-1029; held / failed are look-ahead labels used ONLY for description, never inside a rule): retest exists in 367 of 615 (held 334 + failed 33; 72 break without a return, 176 no 1 % break in 60 min).
- **K pool** (band entry before our exit, the trade is open at the retest): 72 (2025: 30, 2026: 42), held 68 / failed 4; by exit kind 27 rt (26 held), 45 trail. Touched by arm A at the retest; ≈ 4.5 a month.
- **R pool** (band entry at or after our exit, one position at a time): 295 (2025: 110, 2026: 185), held 266 / failed 29 (rt 230, trail 58, stop 7); ≈ 18 a month. Touched by arm B.
- **Fills by entry distance d and life W** (R pool, sell limit at L × (1 − d), life W min from the break; n failed / held, 2025 / 2026): d 0.3 %, W 15: 27 / 241 (11 / 91 · 16 / 150), 268 fills; d 0.3 %, W 3: 19 / 168; d 0 (price must reach L), W 15: **27 / 77** (11 / 26 · 16 / 51), 104 fills, failed share 26 % against 10 % at d 0.3 %; d 0, W 3: 19 / 51. **A limit AT the level (d 0, the literal H-376 form) fills only 30 % of the held retests (the others turn below L) and nearly all of the failed: adverse selection by construction** — it is cell B3 / B4 / B5 on purpose, with the d 0.3 % cells beside it.
- Lag break → band entry (all 367): < 1 min 198 · 1–5 min 85 · 5–15 min 57 · 15–30 min 19 · ≥ 30 min 8: W 15 covers 340 of 367 (93 %); W 5 would cover 77 %. W 15 is **chosen after the look** (labelled; W 3 / 60 counts above were looked at).
- Held falls are not retest-specific: fall ≥ 6 % within 24 h of the retest peak: 192 of 266 held R (72 %); the base entries' own raw 24 h MFE ≥ 6 %: 65.6 / 71.1 % (2025 / 2026) and the same-coin random-time twin 50.5 / 44.5 % (TK-1026). The thesis number «3 of 4» is 75 % (n 236) against the base entry's 69 %: a **hindsight** bound (the label «held» is the turn itself) and nearly the base's own tail.
- Hindsight bound with the always-fires number beside it: «every held R retest banks a 1 % take» = 241 × 1 % = 241 % over 16 months ≈ 15.6 pp a month = 5× the whole base: sizes nothing. The always-fires number (every fill, stops included) is the stage-M output (R3) and replaces it.
- Opposite count (buy the failed retest): 33 failed rows, 4 h run-up from the peak +1.8 / +3.4 / +5.3 % (p25 / p50 / p75), 24 h +3.0 / +5.5 / +16.8 % (TK-1029); a long side is a separate line, listed as a direction only.

### 1.3 Tail read first (В-293; a stop / take lever is read against MFE / MAE before the run)

Levers: the return exit relaxed (arm A, the stop `s` 2.5 % / 6 % is the cap), a stop just past the level (arm B: L × 1.005 or L + 1 NATR). TK-1026 (615 base entries, raw 24 h, no stop, no take): MAE ≥ 2.5 % in 79.8 / 78.7 % (2025 / 2026), ≥ 6 % in 59.5 / 51.0 %, ≥ 10 % in 43.7 / 34.3 %; MFE ≥ 2.5 % in 85.8 / 91.0 %. **Reading for arm A:** with rt off, a trade that used to leave at L + 0.2 % is exposed to a rise that exceeds 2.5 % in ~80 % of raw 24 h windows; arm A on line L1 (stop 2.5 %) is expected to move small minuses into stops unless the trail or the ladder closes first; line L2 (stop 6 %) is the line where the lever can pay (MAE ≥ 6 % in ~55 %), and the tail goes to a few parabolic coins (top-3 removed, §7). **Reading for arm B:** the lever distances are 0.5–1 %; TK-1026's table starts at 2.5 %, so **step R0 recomputes the tail table with the retest fill as anchor** (X = 0.5, 0.8, 1, 1.5, 2.5, 4, 6, 10 %; own life and raw 24 h; log form; twin T2; saved / crossed split of the trades that end on the stop; worst MAE by coin without the top 3) with `tools/p42/tk1026/collect.py`. Guidance, not a gate (В-282): an ugly tail row is developed (a cap on the tail), never closed.

## 2. Question and decision

- Question: on the 615 base setups, does keeping or adding a short at the retest of the broken level raise the wins vessel and lower the small-minuses vessel at a stop price (stops vessel) that the two together pay for, in both years?
- «Yes» (label «works» / «candidate», §11): that variant goes to the unseen days once, then to the ledger with its overlaps (far take, wide stop: arm A is also read ON TOP of the S 6 × M 2 plateau, line L2). «No» at this definition: the part that moved is named by vessel (e.g. wins up and stops up by more), the next cell is its nearest neighbour on the axis the thesis names (stop distance, entry distance, window), and the outsiders stay. «Unclear» (blind bar): the cell goes to the unseen window (27 days) only as a sign check and waits for the owner's word on new data. Every outcome ends in development paths; none closes the idea (В-282).

## 3. Thesis (one line)

We see the price break our short's level by ≥ 1 % and come back to the band under it → we keep (arm A), re-enter or add (arm B, stage 2) a short with the stop just past the level → money comes from the long profit the return exit cuts today, paid by one small stop per failed retest.

The thesis numbers re-read (RULEBOOK §5: the sum, not the sentence): 334 held of 367 retests is 91 % only by the turn label; the stop-first share is what the engine measures. Stop-first at the band top is the failed class BY CONSTRUCTION (TK-1029 depth table: failed = went above L × 1.005 first), so a stop at L × 1.005 separates held from failed perfectly on that label and says nothing yet; the real test is the stop-first share after the turn (a held retest can rise again above L × 1.005 while the lot is open) and the take-first share, both first-passage quantities (R3).

## 4. Hypotheses and refutation (at THIS definition; labels of the reading, not closures)

- H-A (H-375 keep, owner's return exit): relaxing rt (A1–A6) raises Σ wins pp a month and lowers Σ small minuses in both years on L1 and on L2, and the stops line grows by less than the two together gain. Shown wrong at this definition if, in both years, ΔNET ≤ 0 and the pooled 16-month 90 % day-block interval of ΔNET is not above 0 (the vessel lines are printed anyway).
- H-B (H-375 fixed re-entry, H-376): a limit sell on the retest band (B1–B5) earns E > 0 per fill after fees in both years. Shown wrong if E ≤ 0 in both years with the pooled 90 % interval not above 0, **or** the stop-first share of fills is ≥ 20 % in either year at d 0.3 %, W 15 (twice the TK-1029 failed share of 10 %: then «one small stop per failed retest» is not the price).
- H-C (H-377 / H-378 / H-392, stage 2, §6.3): an add into a winner after a sold-back bounce, sized from the worst case, or a scale-out / re-sell loop, adds to H-A / H-B without raising the stops line by more than the added wins, exposure-neutral (§6.2). Shown wrong if the added lots' own E ≤ 0 in both years.

## 5. Data

- Object: the 615 base trades of the cell `x_e25_cn` (K0N: first-come, one position; 2025: 247, 2026: 368; entries 01.08.2025–13.11.2026; the TK-999 freeze, amendment 6). Symbols = the c539 universe of the windows (539 crypto contracts; 522 live on 10.12.2026). Windows (stored, 16): y08…y12 (2025), m01…m06, wa, wb, wc, n1 (2026), roots `/data/tk1024/run/`, run script `tools/p42/tk1024/run.sh`; tick store as above; funding stamps by the engine.
- **Seen / unseen.** Seen = all 615 (read by TK-1024 / 1026 / 1028 / 1029; the retest definitions D 1 %, turn 0.3 % and W 15 are mine and were chosen after the TK-1029 pictures and tables). Pick year ↔ check year **both ways**: every label needs the sign in 2025 AND 2026; a cell is never picked on one year and read on the same. **Unseen** = entries 14.11–10.12.2026 (27 days, window `fwd` of TK-1000: `/data/tk1000/w`, tree to 10.12; base 24 trades, 4 stops, −5.36 %; ≈ 21 retest events by the 367 / 470 rate): «not used in the choice of the rules» (TK-1000), but the base outcome of those days is known and it is a bad stretch; the unseen window is read **once** for the whole retest family (this card + TK-1037) after both freezes, on the cells that earned «works» / «candidate» (and the base); a second rule read on it is in-sample (RULEBOOK §3). No days after 10.12 exist (collectors stopped 09.12). With ≈ 21 events the pass is a sign check: «expected unclear».
- Gates before any number: G-off (every control byte-equal to the stored cell in 16 of 16 windows; for a new build the `off` values of the new keys too), G-reader (affected Δ = raw csv Δ, `affected.py check_identity`), G-causal (the producer, the model and the new keys use prints ≤ the decision time; a truncation test: recompute with the tape cut at the decision moment), G-count (fills = §1.2 counts: 268 / 104 / 70 within the engine's lat 4 ms effect; a larger gap is explained before reading), G-model-engine (the model's fill time / price against the engine's on the same retest events, before arm B is read).

## 6. What is frozen

### 6.1 Revision: what `src/breakout/tick/` already supports (exists / param / code)

| need | state | where |
|---|---|---|
| return exit: depth, hold, level after take | **exists** (keys `rf` %, `rs` s, `rk`); base = `rf 0.2 rs 0 rk 1` in `/data/p42-review/fx300rk-jw33-0221/graph.json` (the `return` block), not in the key line; armed after the TOUCH (first print ≤ L), threshold L + rf, after the first take (`rk`) the level itself, exit at the trigger print; `rk` needs `rf > 0` | `params.rs:280` (rt_f_pm), `:282` (rt_s), `:505` (rt_k), setters `:1399 / :1400 / :1480`, check `:1690`; logic `tick/pos.rs:974-984`, `rt_dist` `:585-591`; keys `keys.tsv:144 / 145 / 198` |
| rt off / wider / hold / tighter (A1–A4, A7) | **param** (global, every trade; not a window) | as above; far part `sim.rs:285-318` (`fp`, `fzf −1` = no return for the far part; `q·100/(100−fp)` = 100 integer for `fp 50, q 50`) `params.rs:448 / :456`, `keys.tsv:212 / 216` |
| return exit paused W min after the touch (A5, A6) | **needs code**: new key `rw` (minutes, 0 = off); gate in `pos.rs:974` (`ms ≥ touched_ms + rw`, reset `below_since`), the order-log places at `pos.rs:537-548 / 700-717 / 923-938` (`--keep-orders` replay must show the conditional order only after the pause), the maker-return path `sim.rs:650-660` (`rm`) must honour it; plumbing `params.rs` (field next to `:280`, setter `:1399`, validation `:1690`), `graph.rs:643`, `keys.tsv`, `fingerprint.rs:412 / :550`, test in `tick_tests/` — guess ≈ 40–70 lines + a test | |
| retest entry as a limit AT the broken level | **exists as a replacement entry**: `mk=2` — limit = L rounded down to the tick grid, working after the first print ≤ L plus `lat`, fills on the first print strictly above it; maker; needs `ew > 0`; excludes `ek xb e1t jw pl pw` | `maker.rs:33-84` (`mk_order`), `:87-110` (`mk_decision`), `params.rs:673 / :1519 / :1620-1624`, call `run.rs:767`, `keys.tsv:228`. **Life = to the end of the SIGNAL minute** (`maker.rs:107 minute_end(t)`): a life of 3 min or 15 min after the break needs one new key (code ≈ 10 lines). It REPLACES the base entry: a different line, not an addition. **H-376's note «a post-break limit retest entry is not a key» is wrong: it is `mk 2`** |
| retest entry AFTER our exit as an extra trade (arm B, R pool) | **needs code**: new keys `rre` (0 / 1), `rrd` (entry distance % below L), `rrw` (life, min after the break), `rrz` (stop % above L) / `rrn` (stop NATR); the lot has its own stop and rt OFF; modelled on the stuck-exit re-entry (`run.rs:402-419`, `stuck.rs:266 reentry_sig`), the level is re-opened for ONE re-entry, the slot / cool-down / series logic of `run.rs:1428-1445` applies — guess ≈ 120–200 lines + tests. Existing `reentry 1 / 2` and `zn` re-open the level for the engine's OWN signal (TK-992: 5 of 454), not for a retest band | `params.rs:633-642`, `run.rs:413-419`, `:1428-1431` |
| stop just past the level | **exists**: `zs` (single price L × (1 + zs %) for ALL lots), `sl` (L + k NATR), `s` stays the cap; applying `zs` to the base lot 1 would move the BASE stop, so arm B's lot needs its own stop (in `rre`) | `pos.rs:159-166`, `params.rs:312 / :314`, `keys.tsv:166 / 205` |
| add-on lot at an external time (C1, C2a, C3) | **exists**: `x2`, `x2m 3`, `x2f` (% of lot 1, 1…200), file `P42_XE` rows `cell,sym,sig_ms,t_ms`, order at `t_ms + lat` while lot 1 is open, own exits from its own fill (the base `rt` included), one row per setup and cell; a **producer script** computes the rows from ticks (≈ 70 s, as `tools/p42/tk1029/retests.py`) | `params.rs:412-417`, `tick/xe.rs`, `graph.rs:315-335`, `keys.tsv:109-111` |
| second add, common stop at the bounce high (H-377 A2), size per row (H-378), loop with re-sell (H-392) | **needs code**: `xbe` moves each lot's stop to its OWN entry price, not to a shared bounce extreme (`params.rs:404`); `x2f` is a cell constant (a per-row size = a size column in `P42_XE` or a two-cell union with rows pre-split by the worst-case test — no code but the common stop is still missing); one external lot per setup; the take ladder is one-way (no re-sell) | `xe.rs`, `params.rs:404-423`; guess ≥ 200 lines for the loop |
| model of the bracket on ticks (stage M) | **exists**: `tools/p42/tk1028/fp_kernel.py` / `fp_collect.py` (single lot, take T, stop S, 24 h cap, twins T0 / T2, 543.9 s), `tools/p42/tk1026/collect.py` (tail table), `tools/p42/tk1029/retests.py` (retest scanner, 70.5 s) | reuse, no copies |

Binary: all param-only cells run on the frozen `alpha-tk999.65dcbf12` (md5 65dcbf12); the code cells (`rw`, `rre`, C-arm) need a new build; RULEBOOK §3 asks for a PGO build equal to the plain one and `breakout tick` has no PGO builder now (the TK-738 practice breaches the line; stated, as in TK-1024); gate G-off decides byte equality of the old cells.

### 6.2 Definitions (fixed family «F»; written before the run)

- Level L = the setup's support level (`level_e8`), short side. **Break** = first print ≤ L × 0.99 after the lot-0 fill (within 60 min of it). **Retest band entry** = first later print ≥ L × (1 − d), within W min of the break print, d ∈ {0.3 %, 0}. No «held / failed» label inside any rule; no look at the turn.
- Arm A acts on the base trades through the return exit only; everything else is the base line. Arm B opens a NEW trade only if the base trade of that setup is closed (K0N: one position) and then occupies the slot (displaced later base setups are counted: n and $ in the reader's first-come logic, `affected.py` knock-on). Arm B's lot: sell limit at L × (1 − d), life W min from the break print, fills on the first print strictly above the limit (the `mk` rule; maker 1.4 bps), one fill per setup; stop = L × 1.005 (`zs`-type) or L + 1 NATR (`sl`-type), `s` 2.5 % the cap; rt OFF on this lot; the base ladder (8 takes 1…5 NATR, q 50) and trail (a 2, rr 2) on its exits; fee Bybit VIP 3 (maker 1.4 / taker 3.5 bps), slip 1 bp, delay 4 ms.
- **Exposure rule (В-274; VESSELS §3 «an add at position = deposit is leverage»).** Arm A and arm B (R pool: nothing else open) are leverage-free. Add-ons (arm C) are read **exposure-neutral**: P&L_total = (P_lot1 + f × P_add) / (1 + f) on ALL setups (f = add size as a fraction of lot 1: the reserve is paid on every trade, the real price of room for an add); the leverage row (× (1 + f) on the affected setups) only on request, with its leverage named.
- «Bar» = the engine's 1 bar = 1 minute for the literal H-376 («lives 3 bars»): my reading, the trader's chart timeframe is unknown.

### 6.3 Variants table (columns in trade order; values = run arguments, relative to the base key line)

Base key line `x_e25_cn`: `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1` on graph `fx300rk-jw33-0221` (entry `ew 5 lat 4 latx 4 slip 1`, lot 2 `e2 0.05 w2 50`, return `rf 0.2 rs 0 rk 1`, ladder `n_tp 8 t_low 1 t_high 5 q 50`, trail `a 2 rr 2`, `be 1 bm 1`). Line L2 = `cn_s6p0_m2` = the same with `s=6 t_low=2 t_high=10` (the TK-1024 S 6 × M 2 plateau, stored). Arm A runs on L1 and L2; arm B on L1 (the re-entry rides after the base exit; L2 as a later overlap row).

| id | arm / pool | entry | stop | return exit (rf / rs / rk) | extra | engine args | support | cells |
|---|---|---|---|---|---|---|---|---|
| A0 | control | base | s 2.5 / 6 | 0.2 / 0 / 1 | — | stored cells | exists (byte gate) | 0 new |
| A1 | A keep | base | base | **off** | — | `rf=0 rk=0` | param | 2 |
| A2 | A keep | base | base | 0.2 / 0 / **0** (after the take the threshold stays L + 0.2 %) | — | `rk=0` | param | 2 |
| A3 | A keep | base | base | 0.2 / **30 s** / 1 (wick filter: 15 of 26 rt-before-exit retests were wicks inside 1 s, TK-1029) | — | `rs=30` | param | 2 |
| A4 | A keep | base | base | half the lot: far part never returns | `fp 50`, far part: no take, trail as the lot, own stop `s` | `fp=50 fz=0 fza=0 fzr=0 fzf=-1` | param | 2 |
| A5 | A keep | base | base | **paused 5 min after the touch**, then 0.2 / 0 / 1 | — | `rw=5` | **code** | 2 |
| A6 | A keep | base | base | **paused 15 min after the touch** | — | `rw=15` | **code** | 2 |
| A7 | A opposite | base | base | **tighter**: 0.1 / 0 / 1 | — | `rf=0.1` | param | 2 |
| B1 | B re-enter (R) | limit L × 0.997, W 15 | L × 1.005 | off on the lot | — | `rre=1 rrd=0.3 rrw=15 rrz=0.5` | **code** | 1 |
| B2 | B re-enter (R) | limit L × 0.997, W 15 | L + 1 NATR | off | — | `rre=1 rrd=0.3 rrw=15 rrn=1` | **code** | 1 |
| B3 | B re-enter (R) | limit **L**, W 15 | L × 1.005 | off | — | `rre=1 rrd=0 rrw=15 rrz=0.5` | **code** | 1 |
| B4 | B re-enter (R) | limit **L**, W 15 | L + 1 NATR | off | — | `rre=1 rrd=0 rrw=15 rrn=1` | **code** | 1 |
| B5 | B literal H-376 | limit **L**, **W 3** | L + 1 NATR | off | — | `rre=1 rrd=0 rrw=3 rrn=1` (or `mk=2` + life key, replacement) | **code** | 1 |
| Mx | B model (stage M) | B1–B4 × take T ∈ {1, 2, 4 %} | as B | — | bracket model, 24 h cap | python on ticks | exists (tools) | 12 readings |
| Bx30 / Bx60 | B model cutoff | B1, T ∈ {1, 2, 4 %} | L × 1.005 | exit at market if still in the band T s after the fill | the owner's «длинные ретесты» | python | model only | 6 readings |
| C1 | C add (K pool) | add-on lot at the B1 event while lot 1 is open, f = 50 % | base `s` (rt at L + 0.2 % acts first) | base | exposure-neutral read | `x2=<c> x2m=3 x2f=50` + producer rows | exists + producer | 1 |
| C2a | C H-377 first add | rows at «after the first take, a bounce ≥ 0.5 % (= 0.2 R, R = 2.5 %) from the running low, then a 0.3 % turn down»; f = 50 % | base `s` | base | never in minus | `x2 x2m=3 x2f=50` + producer | exists + producer | 1 |
| C2b | C H-377 second add | after C2a and +3 R-equivalent (7.5 %), f = 25 %, common stop at the bounce high + 0.3 R only toward profit | common | base | max 2 adds | needs second lot + common stop | **code** | 1 |
| C3 | C H-378 sized add | rows split by the worst-case test: ×2 → ×1 → none (new common stop at once: whole trade ≥ −0.5 R after A1) | common | base | size per row | two cells + producer; common stop = code | **code** | 1 |
| C4a / C4b | C H-392 loop | scale out a unit at **0.5 % / 0.7 %** fall, re-sell the unit on the band entry, repeat ≤ 3 times, last unit rides | L × 1.005 | base | the SRC-002 sheet «Сбор волы / Отскок от плотности» ends of 0.5–0.7 % | needs a re-sell lot | **code (large)** | 2 |

Cells per support: param-only 10 (A1–A4, A7 × 2 lines) + code 13 (A5 / A6 × 2 lines = 4, B1–B5 = 5, C2b + C3 + C4a + C4b = 4) + exists with a producer 2 (C1, C2a) = **engine cells 25** (A 14, B 5, C 6) + **model readings 18** (Mx 12 + cutoff 6; B5 is engine-only) → trial budget §8.

## 7. Metrics (RULEBOOK §5; per cell, per year, per month)

Money: month % of the whole deposit, **position = deposit, no leverage, deposit $500** (the TK-1024 reader's $500 = % × 5), $ on that deposit; **first number = перехай** (max days to a new P&L high, exit-day axis named), then DD $ and %, WR, Sharpe by day, max stops in a row, max minuses in a row, n of each, R:R, always against the base cell of the same line; a multi-place or leverage row only on request. **The vessel split of every cell** (as TK-1028 §2.1): wins n × avg = Σ pp a month · small minuses n × avg = Σ · stops (+ tails) n × avg = Σ · NET, with g = this cell minus the base per vessel, 90 % day-block (7 d) intervals; no median or mixed per-trade mean. Monthly table with WR, Sharpe, %, months ≥ 3 %; the trade list of every group and the sum without its top 3 and without the best month and coin. Fee: Bybit VIP 3 maker 1.4 / taker 3.5 bps per leg by order type (the engine's 10 % rebate where it applies it), slip 1 bp, delay 4 ms headline. Fill lines named: engine fills (headline). **Direction of the fill-line bias:** engine rt fills are optimistic (E + Δ is −0.7 … −0.9 pp a month below the engine line on K0N, L-910), so arm A's engine Δ is conservative; engine maker fills (first print strictly above the limit, no queue) are optimistic for arm B and C: a result that rests on B is «at most» from the engine line; a rung is not called «reached» while the two lines disagree (В-271, В-274). Reader and nulls: `tools/p42/tk1024/{lib,read,cells,monthly}.py`, `tools/p42/affected.py` (shared, no copies).

## 8. Trial budget

Engine cells 25 + model readings 18 = **43 planned trials** (+ the controls, byte gates). Looked at before this draft and counted as descriptive reads on stored rows, not as grid cells: the (W 3 / 15 / 60 × d 0.3 / 0) fills table (6), lag bins (5), fall-share thresholds 1 / 2 / 4 / 6 % × K / R (8) — W 15 is chosen after those. Hypotheses for the Holm / DSR info columns: 6 (H-375 keep, H-375 fixed re-entry, H-376, H-377, H-378, H-392); methods (A1–A7, window) are not hypotheses. The counter lives in the journal; a variant added later is counted and amended in, never slipped in.

## 9. What the bar can see

- Day noise of the base (measured, `counts.txt` §5): σ_day = 0.81 % (2025, 153 days) / 0.71 % (2026, 317 days), pooled 0.74 % (470 days, zero days included). Minimal distinguishable full-line effect ≈ 2.8 σ / √n_days: **5.6 pp a month (2025), 3.4 (2026), 2.9 pooled** for an unpaired comparison.
- Arm A is paired on the same trades: the nearest measured paired width is TK-1024's «both S 6 × M 2», Δ +2.08 pp a month, 90 % day-block [+0.78; +3.39] (K0N, 16 months), i.e. a half-width of ± 1.3 pp a month (= 1.645 SE, so SE ≈ 0.8 and the 2.8-SE minimal effect ≈ 2.2); arm A touches 441 of 615 trades, so **it sees ≥ ~2.2 pp a month pooled (model, borrowed from a lever on the same trades)**; per year about ×1.4.
- Arm B and C are NEW streams: ≈ 17 fills a month (268 fills / 15.45 months) at a per-trade SD of 0.5–1.0 % (the base's own per-trade SD ≈ 0.5 %, a retest lot with a take ≥ 1 % is wider) → SE of the monthly sum 0.5–1.1 pp, the 2.8-SE minimal effect **1.5–3.0 pp a month pooled; 2.9 from the day-σ formula** (model; the two routes agree). The ledger levers are 0.2–2.3 pp a month: **expected unclear for any single B / C cell below ~3 pp a month**, and for a year alone below ~3.4–5.6.
- Dumb rules beside every cell: (i) the base itself and the wide-stop lever alone (L2 on the same trades: arm A must add to it, not repeat it: tails are the same); (ii) the same-count month-stratified null of `affected.py` (400 draws; a short or incomplete null → «нулевая неполная», never «works»); (iii) for arm B and the model, the **local twin T2** of TK-1028 (same coin, random time 25–72 h before, the same bracket) and the month twin T0; plus a **shape twin N3** to be defined by the executor before the run (a pseudo-retest of the same shape — a ≥ 1 % fall from the 60-min high and a bounce into the band — on the same coin at a random time) used only if T2 is blind; (iv) the always-fires number beside every hindsight bound.

## 10. Analysis plan (run order; every step is frozen here, the order is cost, not a guillotine)

| step | what | where | cost |
|---|---|---|---|
| R0 | tail table at the lever distances with the retest fill as anchor (§1.3) | srv, python, one process | ≈ 1–2 min (TK-1029 scan: 70.5 s, 1.2 GB) |
| R1 | arm A param cells A1–A4, A7 × L1 / L2 (10) + control byte gate | srv, frozen binary, `tools/p42/tk1024/run.sh` style, one engine at a time | ≈ 5 min per ≤ 100 cells (TK-1024: 96 cells × 16 windows, 01:06:33–01:11:03 UTC, 0.45 GB); 10 cells ≈ 1–2 min, ≈ 0.05 GB |
| R2 | model Mx + cutoff + twins T0 / T2, G-model-engine inputs | srv, python, `fp_collect` style | ≈ 9 min (TK-1028: 543.9 s, 289 cells) |
| R3 | build `rw`, `rre` (+ tests on the touched module once; `tools/vps-check.sh`), new binary, G-off, cells A5 / A6 (4) and B1–B5 (5) | srv build + engine | build ≈ 15–25 min (guess); engine ≈ 3 min; the coordinator's word for the build |
| R4 | reading: vessel tables, `affected.py` null, day-block intervals, T2 twin, monthly, top-3, best month / coin | srv | minutes |
| R5 | stage 2 (C1 … C4): producer rows, then code for C2b / C3 / C4; own critic round on the code before the run | srv | producer ≈ 70 s; code guess ≥ 200 lines |
| R6 | unseen window, ONCE, after the freeze of the surviving cells and TK-1037's | srv, `tools/p42/tk1000/run.sh` style, `fwd` 27 days | seconds (6 s per 4 cells in TK-1000) |

Unit cost × count: **engine cells 25 × 16 windows ≈ 3 batches ≈ 15 min engine time, ≈ 0.15 GB** (srv free 50 GB, one engine at a time, lock `/data/p42-engine.lock`, `MemoryMax 40G`, `--cap-gb 8 --threads 3`); **model ≈ 10 min, ≈ 2 GB**; nothing heavy on the PC (python ≤ 2, only table reads). Readings by affected-null: 400 draws × 25 cells × 2 years, numpy, minutes. Code, builds and tests are the main cost, in tokens: `rw` small, `rre` medium, C-arm large (guess).
Three stages of a rule (RULEBOOK §3): alone on K0N and on the current base (A0 = L1) · + each lever (L2 plateau under arm A; B on top of L1) · × lever combinations (A × B, A × far take) — combinations are trials and are counted when opened; best-of-many flagged.

## 11. Reading rule (written before the run; labels, none kills or crowns a variant, В-282)

Counted per cell and year on the K0N reader: ΔNET pp a month against the base cell of the same line; the three vessel lines with n; affected Δ against the null p50 / p95 (400 draws, month-stratified); the pooled 90 % day-block interval; months with ≥ 3 affected setups; without the best month and best coin; перехай; max stops in a row. Unpaired new streams (arm B, C): the affected set = all new trades + the knock-on trades of freed / taken slots.

1. **«works at this definition» (the В-267 bar for adopting, not for keeping the idea)** = both years affected Δ > 0 and > null p95; pooled 90 % interval above 0 (CI > 0 in one year); Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month and best coin; перехай ≤ base × 1.25; max stops in a row ≤ base + 1. Next: the unseen window once.
2. **«candidate»** = Δ > 0 in both years, > p95 in one year and > p50 in the other → unseen days, not a decision.
3. **«few trades»** = < 20 affected setups in a year (K pool: 30 / 42; R pool at d 0: 37 / 67; the K-pool cells and C2 are likely here).
4. **«plus, not distinguishable from volatility»** = net > 0 in both years and the twin (T2 / the wide-stop dumb rule) not beaten.
5. **«unclear (sees ≥ X)»** = interval contains 0 and X from §9; relabelled only by amendment.
6. **«no money at this definition»** = ΔNET < 0 in both years with the pooled interval below 0 (arm A), or E ≤ 0 in both years (arm B); says nothing about the idea or the neighbours; the nearest cell on the thesis axis is next.
The family is read **by vessel**, independent of the net label: «long profit up» = Σ wins pp a month up in both years beyond the null p95; «small minuses down» = Σ small minuses less negative in both years; the stops line is printed beside; a cell can be «wins up, stops up more» — then the paths name which vessel to pay from (stop distance, take distance, the K-pool only). Ranking of cells for development: affected Δ − null p50 (orders the work, cuts none). Each reading sits in one of the cells TP / FP / TN / FN with its checks; found after the look (a better step, a split) is labelled and developed on days not yet seen.

## 12. Weak points of this protocol (for the critic)

- The thesis numbers use the look-ahead label «held»; the unconditional 24 h fall at the base entry is 69 % (≥ 6 %), the held-after-rt 75 %: the lift over the base's own tail is ≈ 4–6 pp and no random-moment null was made yet (R2).
- D 1 %, turn 0.3 %, W 15 min, the stop values and the 3-minute «bar» are mine; W 15 was chosen after the lag table; the stop-first share of B cells is not known (TK-1029 counts the failed class by construction).
- A limit at the level (d 0, H-376 literal) is adverse by construction (failed share 26 % against 10 %): kept so that the literal form is measured and the d 0.3 % cells stand beside it.
- Arm A is a GLOBAL param on 441 trades, not a window; the window `rw` needs code; the engine-line rt fill is optimistic (L-910).
- Minimal effects seen (2.8 SE): ≈ 2.2 pp (A) / 1.5–3.0 pp (B, C) a month pooled; ledger levers are 0.2–2.3: most single cells will read «unclear».
- K pool is 72 setups (4 failed), the unseen window ≈ 21 events: the check is a sign.
- Code estimates (rw 40–70, rre 120–200, loop ≥ 200 lines) are guesses; the order-log replay (`--keep-orders`) can break on a pause.
- The R pool trades occupy the single slot: displaced base setups are counted but their number is not known before the run.

## 13. Questions for the critic and shared items with TK-1037

1. Is a retest while the base trade is open (K pool, 72) worth cells at all, or is arm A's global param the whole honest object there? 2. Is W 15 / d 0.3 % a fair fixed definition, or should the entry be a taker print at the band (no non-fill)? 3. Is the exposure-neutral read the right price of an add? 4. Is the shape twin N3 needed up front? 5. TK-1037 shares: the object (615, 16 windows), lines L1 / L2, the reader, the unseen window (ONE shared pass, sequenced by the coordinator), the trial counter of H-375 (this card 43 + its own), and the code build (`rw`, `rre` are mine; sensors are theirs; one new binary if possible).

## 14. Deviations

(none yet; filled along the way: date · what · why · effect.)
