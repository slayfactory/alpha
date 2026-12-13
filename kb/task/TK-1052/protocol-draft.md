# TK-1052 protocol DRAFT v1 — the no-burst-in-N-seconds EXIT (H-394, exit reading), 13.12.2026

**Status.** DRAFT for the critic. No run, no srv call, no Chronicle write (no `psec`, no `hyp set`, no prereg). One look is already made and counted: `data/precount.md` (stored rows only; the label-blind cuts `data/cuts52.json` sha256 `7072c2ab3bfd59bc44174891391d7012cf02974fcee0d793400ad89ea908360e` were committed in `757004bbe` BEFORE the outcome join). Units: % of the deposit, position = deposit, no leverage; deposit $500 (1 % = $5); pp a month = Σ / 16 (2025 / 5, 2026 / 11); fee Bybit VIP 3 futures maker 1,4 / taker 3,5 bps per leg by order type (the engine applies the 10 % rebate), delay 4 ms; windows and base as TK-1044.

## 1. Owner words | our definition | decides?

| his word | our definition | decides? |
|---|---|---|
| В-301 «остальное в целом делай прикольное» (five third-party levers; H-394 is one) | the exit reading of H-394 found by the TK-1044 result critic | yes: the object |
| В-299 «меня слабо интересуют метрики авг меня интересуют устойчивость стратегии и помесячные метрики» | monthly table + robustness block first, averages a side column (§10) | yes |
| SRC-002 V10 «Лента зависла перед хаем / Ускорение», exit «на замедлении ленты» (V11) | OURS: exit at D + N when NO seller burst ≥ the B2-type cut has come in (D, D + N]. HIS exit is on SLOWING after an acceleration (H-385 / H-386 rows) — a different event; his word is not borrowed for ours | partly: the object is ours, credited to his idea; H-385 / H-386 are not run here |

## 2. Question and decision

Among the trades still open at D + N, does exiting those whose tape has not accelerated cut stops at a smaller price in wins, beyond a same-count random exit set of open trades and beyond the price-only twin, in both years? Decision it feeds: whether an exit row enters the ledger (§5 of VESSELS) and which price form (market / break-even stop / maker at entry) is worth a forward read. A label with development paths (В-282), never a closure.

## 3. Thesis, VESSELS row, priors

**Thesis (one line).** We see, N seconds after the break at D, that the taker-sell print rate did not rise to the B2-type burst level; we exit the position (market at D + N, or the stop moved to the entry price); money comes (guess) because a short is carried by sell flow that keeps coming after the break, and a break whose flow stays flat gives back to the 2,5 % stop more often.

| field | content |
|---|---|
| vessel | stops (cut) · wins and small minuses (the price) |
| reason | as the thesis: a break not carried by flow returns; measured prior below says the stop share on the reachable set does not differ |
| size of the move | never-errs oracle on the 15 stops open at D + 60 s: +1,37 pp a month ($6,9 on $500); the tape set exited at the entry price (0 %, fee-free): +0,47 pp ($2,4), taking 47 wins · +19,27 % and returning 49 small minuses · −4,80 % (counted, `precount.md` §B) |
| ceiling | +0,47 pp a month = 15 % of the base +3,15; > 0,2, so not a «small lever» by VESSELS §2 |
| opposite direction | hold / add on burst: the fired-open set (169 trades at N = 60, Σ base +9,20 %) is read from the P0 table (exit it instead: Δ post-hoc printed); the add-on `x2` is a development path |
| data | ticks with the taker side (`ev_tape.Store`), the engine tick store: SEES the object at D + N |
| tail read (В-293) | own life, open no-burst (N = 60, 111) vs fired (458): MAE mean 1,05 vs 0,50 %, MFE 0,73 vs 1,00 % (censored by the stop); raw 24 h MFE / MAE 0,75 vs 0,82, MAE ≥ 6 % share 56 vs 52 %: the raw tails do not differ, the own-life gap is the first-minute outcome |

**Priors.** TK-1044 BT1: the late entry cuts 0 stops; 18 of 42 stops sit in the no-burst set (critic record, 163 in the comparator without `e2`; **157** by the stored fire flag on the traded base, the 6 differ by the engine drop `t2 < ms`). H-110 «не работает» (pre-P-42, Bybit densities, early exit 1–3 s, harm −$122…−$194 a month): a different engine and a horizon 10–40× shorter; its label is not carried over (В-282), its harm is a prior for N = 30. H-243 (burst BEFORE the break) no stop enrichment.

## 4. Pre-counts on stored rows (committed, `data/precount.md`; 615 trades of `x_e25_cn`: NET +50,47 % = +3,15 pp a month, stops 42 · −65,31, small minuses 239 · −29,51, wins 334 · +145,29)

| item | measured |
|---|---|
| no-burst set (BT1 fire = 0) | 157 trades, stops 18 · −25,85 · small minuses 82 · −9,45 · wins 57 · +20,38; NET −14,92 % (−0,93 pp); stop share 11,5 % vs 6,8 % = **1,68×**; holds 42,9 % of the stops |
| fired set | 458 trades, NET +65,39 % (+4,09 pp); stops 24 |
| reachable set (open at D + N; the only trades an exit can touch), N = 30 / 60 / 120 | open all 332 / 280 / 227; open no-burst 118 / 111 / 96; its stops 16 / 15 / 14 (3 of the 18 end before 60 s) |
| **stop share on the reachable set: no-burst-open vs fired-open** | 13,6 vs 11,2 % (1,21×, Fisher p 0,32) / 13,5 vs 14,2 % (**0,95×**, p 0,63) / 14,6 vs 17,6 % (0,83×, p 0,78) |
| Σ base of the open no-burst set | −9,19 / −7,51 / −7,28 % (classes at N = 60: stops 15 · −21,97, small minuses 49 · −4,80, wins 47 · +19,27) |
| wins in that set | 14 with hold ≥ 10 min · +4,64 % (of 38 such wins in the base, Σ +17,24); 2 of the top 20 wins; 6 wins ≥ 1 % · +8,25 %; the largest +1,63 % |
| MFE before the stop | the 15 open no-burst stops: mean MFE 0,09 %, 0 of 15 ever ≥ 1 % in profit; 14 of 47 open no-burst wins first went ≥ 1 % into loss |
| where the base money is made | trades closed within 120 s: 388 · +54,34 %; trades open at D + 120 s: 227 · −3,87 % (−0,24 pp) |
| random-removal null of the ceiling form (N = 60, 111 open no-burst, 2000 draws, month-stratified, seed 1052) | p5 −0,67 · p50 −0,04 · p95 **+0,65** pp a month; the set's +0,47 sits at P 0,112 |
| affected setups per year at N = 30 / 60 / 120 (2025 / 2026) | 49 / 69 · 48 / 63 · 43 / 53; stops 9 / 7 · 9 / 6 · 9 / 5; 6,9 setups and 0,94 stops a month at N = 60 |

**Reading of the counts (моё рассуждение, не вердикт).** The 1,68× enrichment of the BT1 set is made by the first minute: a trade that fires a burst is mostly a fast winner (it leaves within 60 s), so the no-fire complement is stop-rich by construction. On the set an exit can reach, the tape does not mark the stops (0,95×, 0,83× at N = 60 / 120). The premise «stops are cut more than wins» holds only against LONG wins (14 · +4,64 %); against all wins it is 21,97 vs 19,27. So the registered expectation is «not distinguishable (sees ≥ 0,65 pp a month)». The run is still worth its cost: the count cannot see the price at D + N (the exit may realize part of the win and part of the loss), the break-even form (§6) and the price-only twin (the stops were never in profit: MFE 0,09 %) are untested, and all of it is seen data.

## 5. What exists / new / cost (RULEBOOK §2, revision first)

| piece | state |
|---|---|
| exit at a time per setup (market) | **exists**: `xx=<cell>` + `P42_XE` rows `cell,sym,sig_ms,t_ms` (`keys.tsv:104`, `params.rs:391`, `tick/pos.rs:339` the `tz_due` path, kind `tx`, taker): every lot exits on the first print ≥ `t_ms`; an earlier exit stands; no row = as before. No Rust |
| stop to the entry price per setup | **exists**: `xbe=<cell>` (`keys.tsv:107`, TK-968, mode `xbm=0`): the stop of every open lot goes to its entry price from `t_ms + lat`; a lot already beyond its entry price exits at that first print (= `xx` for lots under water, a break-even stop for lots in profit). No Rust |
| maker limit at the entry price after `t_ms` | **no key** (`rm` / `fz` are level / ladder limits). A key `xl` (≈ 60 lines on the `xbe` + limit-fill path, 4 tests, byte-equal gate) = a code task; cells PE1–PE3 stay registered-not-run until it lands |
| burst flags `t*_q` on ticks | `tools/p42/tk1044/probe_tape.py` (`bt` function, on the TK-1044 branch, lands first): reuse with `--win` and `--cut`, a wrapper `tools/p42/tk1052/rows52.py` ≈ 40 lines, no copy |
| null / nulls / readers | `affected.stratified_draw`, `tools/p42/tk1044/{read_bt44,robust44}.py`: reuse |
| binary | the TK-1051 build (master at the run's SHA, srv, plain release; no PGO builder for `breakout tick`: the known breach of RULEBOOK §3, as TK-1044 / TK-1051), G0 byte-equal to the stored base |
| unit cost (guess, the smoke slice measures) | tape probe 615 rows × ≤ 3 spans ≈ 10–30 min on one thread; one engine batch = 26 variants × 14 windows (§9) ≈ 15–80 s a window = ≤ 20 min; ≤ 3 refill passes ≈ 1 h; nulls (2000 draws, 1000 permutations) minutes; **srv ≈ 1,5 h, one engine at a time (flock)**. Engine fills of the 1,1 pp a month fill uncertainty (TK-1044 critic): side row |

## 6. Definitions (frozen with `cuts52.json` + the probe commit SHA)

- **BURST(t)** as TK-1044 §6.3: (taker-sell prints in (t − 10 s, t] ÷ 10 + ε) ÷ (taker-sell prints in (t − 70 s, t − 10 s] ÷ 60 + ε), ε = 0,01 prints / s; counts, not notional. **Cuts** (rank cuts of BURST(D) on the label-blind 615-row marginal, TK-1044 rule k = ⌊q n + 0,5⌋, ties included): q20 **4,0171** (k 123), **q30 = B2 = 3,0956** (k 185, reproduces `cuts.json`), q40 **2,4565** (k 246).
- **t\*_q(i)** = the first taker-sell print t in (D, D + 120 s] with BURST(t) ≥ cut_q (+∞ if none). **NB(N, q)_i = [t\*_q(i) > D + N]**: «no burst by D + N». Causal: the flag at D + N uses prints ≤ D + N; the stored `fire` flag of BT1 is NB(60, q30) = 0 inverted (gate G1b). A burst already present at D counts: 184 of the 185 rows with BURST(D) ≥ the cut fire at the first print, so the lever acts only on low-BURST(D) rows (156 of 430 are no-burst) — this is TK-1044's BT1 definition, kept («burst threshold as in TK-1044»).
- **Rows** `cell,sym,sig_ms,t_ms = sig_ms + 1000 N` for every setup with NB = 1, written before any outcome join (G2). **PM** = `xx` market exit of all lots at D + N. **PB** = `xbe` (mode 0): lots under water at D + N exit at market, lots in profit get the stop at their entry price (taker stop; «at or near the entry price, before the stop»). **PE** = a resting maker buy limit at the lot's entry fill for lots under water, base exits for the rest (stage 2, key needed).
- **Price-only twin TW(N)**: `xx` rows for the open trades whose price at the first print ≥ D + N is at or above their entry fill (the short is not in profit), the same N, no tape. **P0(N)**: `xx` rows for ALL 615 setups at D + N (exit-all) and **P0b(N)**: `xbe` rows for all 615: per-trade tables Δ_i(N) = outcome_i − base_i, the common ground of every null.

## 7. Cells and trial counter (written before the run)

| group | cells | n |
|---|---|---|
| PM: N 30 / 60 / 120 × q 20 / 30 / 40 (`xx`) | **H1 = (60, q30, PM)** the headline (critic's N = 60 as registered); the 8 others are its titration (N: how long the tape needs; q: what counts as acceleration) | 9 |
| PB: N 30 / 60 / 120 at q30 (`xbe`) | the «at or near the entry price» form | 3 |
| TW(N) twins, N 30 / 60 / 120 | controls, family members, never levers | 3 |
| PE1–PE3: N 30 / 60 / 120 at q30 | registered, **not run** until the key exists | (3) |

**Counter on entering the run = 66**: the TK-1044 family 59 (25 cells + 34 looks) + the critic's no-fire look (1) + this pre-count's six sets (open no-burst and fired-open at N = 30 / 60 / 120). **After the run 81 (84 with PE).** P0 / P0b, the empty-row controls, the xp = 2 side rows, the null and the opposite-set reading are info rows, not trials. Holm over the 15 run cells (18 with PE), DSR (`selection_bias.py`, trials = 81) printed as columns, never a filter. Hypotheses: H-394 (exit reading) = 1; H-110 is its older twin (credited).

## 8. Nulls, twin, fills

1. **Random-exit null of the same count and timing (headline):** 2000 draws (≥ 400), seed 1052, month-stratified at the cell's monthly counts of affected setups, drawn from the base trades OPEN at D + N (same N = same timing), Δ = Σ Δ_i(N) from P0 / P0b. The cell's observed post-hoc Σ Δ_i is read against its own p5 / p50 / p95, pooled and per year. Refills (slots freed earlier) are outside both sides; the engine line is printed as an interval [post-hoc, engine] (TK-1044 critic's form, no «overstates ×»).
2. **Family null:** 1000 within-month permutations of the flag triple (t\*_q20, t\*_q30, t\*_q40) across trades; per permutation the 9 PM cells are recomputed from P0 Δ_i; the best cell's excess over its own p50 is compared with the observed best (TK-1037 form).
3. **Twin beside every PM / PB cell:** the cell must beat TW(N) in pooled Δ, else «плюс, не отличим от цены»; the twin that reads well is printed and not entered into the ledger.
4. **Stop enrichment on the reachable set** (stops affected ÷ affected setups against the base rate of the open set 12,0 / 13,9 / 16,3 %) and the vessel lines (stops n · %, small minuses n · %, wins n · %) separately, always (RULEBOOK §4, В-263).
5. **Fill side row:** the headline cell and the base with `xp=2` (worse-of exit fill, TK-834): the label is «fill-sensitive» if it flips; the base entry/exit proxy uncertainty (±1,1 pp a month, TK-1044) is carried as a caveat on every line.
6. **Day-block bootstrap** (7 days) CI for the pooled Δ; observation = a day (RULEBOOK §3).

## 9. Gates and run order (one engine at a time on srv, `/data/p42-engine.lock`)

R0 smoke slice (20 rows, one window) → **G0** the base control reproduces the 615 stored rows byte for byte, the empty-row `xx` / `xbe` cells equal the base byte for byte → **G1** causality unit tests: a planted burst print at D + N + 1 ms must not change NB(N, q), at D + N − 1 ms must; **G1b** NB(60, q30) = 1 − `fire` of `bt_rows.csv` on 615 of 615 rows; brute-force check of the flags on 40 random rows → **R1** label-blind probe: flags + rows, counts per cell per year printed before any join, **G2** (cuts sha256 committed; the row files written before the join) → **R2** one engine batch: base, 2 empties, P0 × 3, P0b × 3, PM × 9, PB × 3, TW × 3, xp = 2 pair (base + H1) = **26 lines** (3 controls, 6 P0 / P0b, 9 PM, 3 PB, 3 TW, 2 xp) × 14 windows (`y08 … y12 m01 … m06 wa wb wc`, entries 01.08.2025–13.11.2026, ticks ≤ 14.11.2026 00:01 UTC + the N span; the 24 setups of 14.11–10.12 are TK-1036's spent window and are not read) → **G3** engine counters `xx[0..1]` / `xbe` per pass and year (rows with an earlier exit, rows fired) agree with R1 within the boundary rule; affected n per cell = the open count (111 at H1, ± 2 for ms boundaries) → **G4** non-affected trades byte-equal to the stored base (`affected.check_identity`), refill passes: rows for refill setups are added and the batch re-run to a fixed point, ≤ 3 passes, refill n · % · stops printed per cell → R3 readers (cells, nulls, В-299 blocks) → card, critic on the RESULT, verifier on gates.

## 10. Metrics (RULEBOOK §5 + В-299)

Report opens with a data sheet (source, symbols 290, bounds, gaps, `okd` tape flags, G0–G4, the raw series looked at). Line 1: its line in trading words + the number. **First number = перехай** (exit-day axis, named), beside it DD $ and %, WR, monthly Sharpe, max stops and minuses in a row, n of each, R:R, against the base (49 days, 7,98 %, 54,3 %, 3,12, 2, 9). Stops n · %, small minuses n · %, wins n · %, NET, by year and month; avg win and avg loss each with its count; no median. **В-299 form for the base, H1, every PM / PB cell with a label ≥ «partial», and the twins:** the monthly table (P&L %, Δ vs base, WR, n, stops, small minuses, max DD in month), months ≥ 0 and months beating the base, worst month and worst 3-month window, перехай and the longest recovery after the max DD, Sharpe and std, the result without the best month and without the top 3 trades and top coin, the parameter neighbourhood (the 9 PM cells' sign plateau), by quarter. Money: pp a month on the whole $500, no leverage; $ = pp × 5. Every label «seen only».

## 11. What the bar can see (stored rows, `precount.md` §G; the real null adds price noise, so it is wider)

Ceiling-form null at N = 60 (111 affected): p5 / p50 / p95 = −0,67 / −0,04 / +0,65 pp a month. **A cell must show ≥ ≈ 0,65 pp a month over its own p50 pooled to be seen; the ceiling is +0,47 and the exit is not at 0**, so «not distinguishable (sees ≥ 0,65)» is the expected H1 label (stored-row ceiling already inside the null at P 0,11). Affected setups: ≥ 20 in both years for all PM cells at q30 (2025 / 2026 at N = 60: 48 / 63); q20 larger, q40 smaller (flags not computed before R1). Stops reachable: 15 at N = 60 (9 / 6 by year) — **«мало сделок» for the stop count itself**: a 7-day-block CI on 15 stops is wide.

## 12. Reading rule (written before the run; labels apply as written; none kills or crowns a variant, В-282)

**Seen only:** every label carries «seen only — rows read ≥ 5×, no unseen day»; Chronicle class **unclear** + label; no TP / TN from this pass; «работает» (В-267) unreachable here; the year split is an internal check, never out-of-sample. The lead was found after the look (TK-1044 critic), so the whole pass is a preparation of the forward read (§13).
- **«кандидат (seen only)»**: post-hoc Δ > 0 in both years, > null p95 in one and > p50 in the other, **and** above its twin TW(N) pooled, **and** the engine line [post-hoc, engine] has its lower end > 0 → forward days (not a decision).
- **«partial»**: pooled Δ > pooled null p95, one year fails; **«reversed»**: the opposite set (exit the fired-open set, or the opposite sign of the cell) meets «кандидат»: a lead for its own prereg, never a pick.
- **«плюс, не отличим от цены»**: Δ > 0 but not above TW(N). **«мало сделок»**: < 20 affected setups in a year (described, not labelled). **«not distinguishable (sees ≥ X)»**: the rest, X = that cell's own p95 − p50. **«fill-sensitive»**: the label flips under `xp=2`.
- A cut that only trims DD / small minuses is «safe to adopt» only if the lower bound of the monthly day-difference ≥ −$1 a month (X = 0,2 pp, set now); short of it a direction.
- Group: the number of cells with ≥ «partial» against the family-null expectation (5–95 %); at or below p95 = «not above the noise».
- Falsifier with numbers at THIS definition: in either year the Δ post-hoc of H1 ≤ its null p95 (the stored-row ceiling is already +0,47 vs p95 +0,65) OR the stop share on the reachable set < 1,4× the base rate of the open set (counted 0,95×) → «not distinguishable»; a label, not a closure; the idea stays open for another definition (§15).

## 13. Forward check (frozen now)

The same `cuts52.json`, the probe at its SHA, the cell lines and the binary hash are run on days **D0 = the first day after the prereg timestamp, never before 14.12.2026** (11–12.12 are reserved for the PS-1384 gauge and are not read; 13.12 publishes on 14.12); windows from the TK-1047 timer (`P42_FW=/data/p42-daily/win`, ticks `.tk`, 1m bars). Order per read: base pass on the new days → probe → cells → tally. **Read at counts, not on the calendar, and on the owner's word (В-185):** checkpoint 1 at ≥ 30 affected setups of H1 (≈ 4,3 months at 6,9 a month), checkpoint 2 at ≥ 60 (≈ 8,6 months); nothing is read between (an unseen day is used up once read). Forward stops: 0,94 a month, so ≥ 10 affected stops ≈ 11 months: the first forward reads are a tally with «мало сделок», not a bar; its smallest visible effect is stated at the checkpoint from the then-null.

## 14. Weak points

1. **All seen data**: the 615 trades are read for the 6th time; the lead is a complement set chosen by the outcome's first minute; TK-1036's seen-data candidate reversed on 27 unseen days.
2. **The premise fails on the reachable set** (0,95× at N = 60, Fisher p 0,63); the ceiling +0,47 is inside the same-count null (P 0,11); the exit is not at 0, and 111 market exits pay taker fees the base partly pays as maker.
3. **Fill model**: the exit proxy and the base's bid proxy differ by 4,71 bps (TK-1044): ±1,1 pp a month on every line, larger than the ceiling; `xp=2` is a side row, not a fix.
4. **BURST(t) just after D contains the break sweep itself**: «acceleration after the break» is partly the burst already at D (184 of 185 fire); the lever is a low-BURST(D) lever, and a strictly post-break definition would be a new cell family.
5. **Refills** (slots freed earlier) change the engine line; the post-hoc null cannot see them; interval printed, fixed-point passes.
6. **Power**: 15 reachable stops in 16 months; per year 9 / 6; day-block CI wide; forward 0,94 stops a month.
7. **Dependency**: the probe `probe_tape.py` lives on the TK-1044 branch (not landed); the run waits for TK-1044 v5 → land. Overlap with TK-1045's exits (H-383 time exit by class, H-418) not checkable from this branch: the critic compares.
8. **The H-110 harm prior** (early exits cost money, Bybit era) is a different engine; it may be the truth here for N = 30.

## 15. Development paths (relay, nothing closed)

What works: the reading machinery of TK-1044; the 157-trade set is real money-negative (−0,93 pp a month) and holds 18 of 42 stops; the pre-count shows where it comes from (first-minute selection), which is itself a result: the burst is the move of the fast winners. Next, cheapest first: (1) **the price-only twin as a lever**: the 15 open stops were never in profit (MFE 0,09 %); «exit at D + N if not in profit» is a price rule, its twin is the tape; (2) **PB** (market out if under water, break-even stop if in profit): exists, no Rust; (3) the burst as a hold / add-on on the fired set (`x2`, TK-953; leverage = an owner question for that part only); (4) PE with the key `xl`; (5) a strictly post-break acceleration (rate after D against the rate before D), the pre-D burst removed; (6) the time exit for all trades: the 227 trades open at D + 120 s sum to −3,87 %, P0 prints the line (TK-1045's side); (7) per-class N, the class split of H-381. Outsiders kept alive: H-385 / H-386 (tape death at the level, a single big actor) as their own exit rows; BT2 (hang then burst) as an exit.

## 16. Points for the critic

(a) Is NB defined on «burst ≥ cut at ANY print after D» the right acceleration, given it is the BT1 definition with the pre-D burst inside? (b) Is the reachable-set premise count a sufficient reason to still run (price path unseen)? (c) PB as the thesis-literal form vs the brief's «maker at entry» (PE needs a key): keep PB in the first batch? (d) Counter 66 → 81 with 9 PM + 3 PB + 3 twins: too many for a lead whose ceiling is inside the null? (e) Forward checkpoints at 30 / 60 affected setups: agree? (f) 157 vs the critic's 163.
