### TK-989 prereg — which fill line is true (engine fills vs order-book replay), question 1 only

Filed before any number of the new comparison. Owner 10.12 (verbatim): «основная задача вытянуть пробои в 2-3-4% в месяц без плечей» · «да сокращать объём нельзя было а он сокращался». В-272 (11.12): «нельзя гонять бессмысленные хуёвины рассчитывая на то что прокнет». Audit: `docs/research/reviews/tasks-audit-2026-12-11.md` finding 1, § 2.6. Question 2 (resting limit exit at the return to the level) is NOT in this prereg: it gets its own prereg and critic PASS after question 1 is read.

**Seen before this prereg (disclosed).** TK-984 tables (500 $ book line 9 / 24 bps a trade below the engine in 2025 / 2026, I2 FAIL, ≈ 97 % market exits on a stale book — amendments 1–4 of TK-984). Structure counts of `/data/tk984/trades-p1.jsonl` (1 177 trades; order roles; trade kinds rt 839 / trail 261 / stop 77) and the order log of two rt trades (no price compared with any tape). Nothing of the new comparison (public tape vs engine vs book per leg) was computed or seen.

**Why money comes from this test (one line, В-272).** A market order of our side and size, arriving at A = engine fill ms (trigger + 4 ms, В-162), fills against the real book at A; the engine says «the last print before A», the replay says «the walk of a book frozen at the last 25–100-ms row»; the real same-side taker prints after A (public aggTrades, complete, the engine's own source) are the only observed prices that real takers of our side and size got at that moment — so they decide which of the two guesses is closer, leg by leg. The data SEES the object (prints + the vendor L2 book at A); no proxy, no new strategy rule.

#### 1. Sample, legs, sizes

- Trades: `/data/tk984/trades-p1.jsonl`, one per (sym, sig), both cells (K0N + e = x_e25_cn, K5N + e = k5n_e25; K5N + e ⊂ K0N + e, a trade of both is replayed once and counted in each cell line); period as TK-984 (2025 Aug–Dec 5 months, 2026 Jan–Nov 11 months; trades with day > 2026-11-30 excluded as in the TK-984 tables); covered = `status ok` in `/data/tk984/book/meta.jsonl` (book + tape windows `/data/tk984/book/b/*.npz`). Uncovered trades have no book line: they enter no line comparison (only the E-vs-prints table, flagged).
- Sizes S = 500 $ and 2 500 $ (position = both lots, k = S / 500). A leg = one walk of `sim984`: entries grouped by ms (e1, e2), market exits grouped by ms (class from the order-log note: rt / trail / stop), the buy-back of unfilled take quantity (class bb, counted, not compared). Takes (maker) are not legs; their fill share is read from `cap-p1.csv` (TK-984: 98–100 %).
- Leg notional N = engine lot share × k × 250 $ (entries), engine qty × price (exits).
- Isolation: the sample is the TK-984 trade list; no new trades, no selection of legs by outcome.

#### 2. Prices of a leg (all signed so that + = worse for us than the reference)

dev(x, ref) = side × (x − ref) / ref × 1e4 bps, side = +1 for a buy (exit), −1 for a sell (entry).
- p_E: the engine fill price of the leg (order log, qty-weighted in the group).
- p_B: the prereg book line of TK-984 (sim984, `simulate(k)`, no exit anchor): the walk VWAP of the fresh book at A (book at the last captured row, brought forward with vendor prints in [tb, A)); top_B = best fresh ask (exit) / bid (entry) of that book; age = A − cap_tb (ms); fresh spread at A (bps).
- Real prints (public tape = `.tk` day files, `/data/tk901/tick-store` then `/data/p42-tk599/tick-store`, reader = `read_day_file` of `tools/p42/tk986/ev_tape.py` without its 14.11 isolation line (that line belongs to TK-985); same side = taker buy prints for exits, taker sell for entries; a print is an aggregate stamped at its FIRST fill, order inside a ms = file order):
  - p_R0 = the price of the first same-side print with t > A; g = t − A (ms). Contemporaneous when g ≤ 10 ms.
  - p_R1 = VWAP of the first N $ of same-side prints in (A, A + 50 ms], the last print used pro rata; NA («thin») if the window holds < N $.
  - p_R2 = the same in (A + 50, A + 250 ms] (an order that arrives 50 ms late); p_R3 = the same in (A, A + 1 000 ms] (flow-limited).
  - The vendor raw-trade tape inside the npz gives p_R1^V where it covers (cross-check of the public tape, counted, not used for the verdict).
- The engine price is a function of the public tape only. Gate G1 measures how: for each leg class the share of legs where p_E = (a) the last same-side print ≤ A, (b) the first same-side print > A, (c) either ± the cell's slip (1 bp), to one tick. Not pass / fail by itself; if < 90 % of legs of a class fall in (a)–(c), that class is reported «engine price is not a print rule» and carries no E-vs-prints verdict.

#### 3. Gates before any read

- G2 identity: the leg pass replays every covered trade at S = 500 with the unchanged `sim984` / `cap984` code and reproduces `net` of `cap-p1.csv` to 1e-5 $ for every trade; else stop and report.
- G3 coverage: the share of covered-trade coin-days with a readable public tape file; missing coin-days listed, legs on them dropped.
- G-plant (before the real read; the check must see an effect of plausible size, otherwise «check is blind», п. 45): (a) synthetic unit tests `tools/p42/tests/test_tk989.py`: window edges (t = A excluded, A + 50 included), size match by $, thin → NA, partial print, side filter, dev signs, closer-line labels, day-block bootstrap on a known set; (b) planted truth on the real legs at S = 500: the public prints after A are replaced by synthetic prints at p_R = p_E + λ (p_B − p_E) with enough flow, λ ∈ {0, 0.5, 1, 1.5}; the pipeline must return dev(p_E, p_R1) = −λ (p_B − p_E) and dev(p_B, p_R1) = (1 − λ)(p_B − p_E) within 0.5 bp on the mean, the closer-line counts must flip (λ = 0 → engine closer on ≥ 95 % of legs with |p_B − p_E| > 2 bps; λ = 1 → book closer on ≥ 95 %), and the bracket label must follow: λ = 0.5 → β = 2 → «book excluded», λ = 1.5 → β = 0.67 → «book inside». Fail → the check is blind, no read.
- Minimum detectable difference (MDE) of the mean dev(p_B, p_E) vs 0 for each class × size, from the SD and day-clusters of the sample itself (no outcome of the comparison), printed before the verdict is read.

#### 4. The ceiling first (В-273, before the leg pass; stored files only: `trades-p1.jsonl`, `cap-p1.csv`)

- Gap split of the book line vs the engine by exit kind (rt / trail / stop trades) and by year, S = 500 and 2 500: Σ xgap_mkt, xgap_bb (cap-p1) as $ and pp a month.
- Ceiling of a limit exit at the return to the level: every rt exit (class rt legs, each cell, year, S) filled at the engine's own rt trigger price (the standing rt price at fill time, order log `place` / `reprice`) at the maker fee, zero give-ups, no fill risk: C1 = Σ(engine fill px − trigger px) × qty (signed; and the positive-only part) + the taker → maker fee difference, in pp a month of the deposit. On the book line C2 = C1 + Σ xgap_mkt of rt trades. The same for all market exits (stop + trail + rt) as context.
- Against the next rung of В-271 at the same cell / S (gap = next rung − the level of TK-984 primary). Gate to question 2: write its prereg only if C (on the line question 1 selects, both shown) ≥ the gap at 500 $ or 2 500 $ in both years; otherwise question 2 is not run and the card says «ceiling below the rung».

#### 5. Outputs (per size S, per class, per year; counts first)

T1 legs: n by class; shares with p_R0 (g ≤ 10 ms), p_R1, p_R2, p_R3; thin shares; vendor-vs-public disagreement count.
T2 per class: mean and day-block 90 % CI of dev(p_E, p_R1), dev(p_B, p_R1), dev(p_B, p_E) on the SAME legs; same for R2, R3; the 9 / 24 bps gap split by leg class and exit kind; by age bucket (≤ 25 / 25–100 / > 100 ms), by fresh spread (≤ 10 / > 10 bps), by liquidity bucket.
T3 top of book on legs with g ≤ 10 ms: dev(top_B, p_R0), dev(p_E, p_R0) (the stale-ask test of TK-984 amendment 3: is the replay's top above the real top after a sweep); depth part = dev(p_B, top_B) vs the real sweep cost dev(p_R1, p_R0).
T4 «of 100 legs»: among legs with p_R1: N where |dev(p_E, p_R1)| < |dev(p_B, p_R1)| − 1 bp, N where the book is closer by the same margin, N ties; by class, age, spread, year.
T5 control (generic latency drift, no trigger): 5 random moments M per covered trade inside [ent, ext], not within ±1 s of an engine fill, same side as the class (entry control: 5 moments in the 30 min before the signal), size N as the class mean; d_ctrl = mean dev(last same-side print ≤ M, p_R1(M)) per class — the part of E → R1 that exists at ANY moment.
T6 lines, month % of the deposit S at S = 500 / 2 500, per cell × year, with day-block 90 % CI: E-line (engine × S / 500), P-line (TK-984 primary: engine × S / 500 + book_S − book_500 × S / 500), B-line (prereg book line), R-line = every compared market leg at p_R1 (else p_R3 if flow-limited, else at p_B — the lower bound — and again at p_E for R-high), takes and uncompared legs (bb) as in E, entries at p_R1 too (class entry); coverage % of notional shown. Stops (n · $) and small losses (n · $) as separate lines per line per year; key metrics of В-264.

#### 6. Verdict rules (fixed now)

p_R1 is a PESSIMISTIC reference for our cost: the prints after A come from later takers and on a stop / return / breakdown the price keeps running (T5 sizes the generic part). The engine price (last print ≤ A, p_E) is the OPTIMISTIC reference. So the true fill of a trending leg lies between E and R1: the level is quoted as an INTERVAL [R-line, E-line], never as a point. Per class × S × year (legs with p_R1, n ≥ 30 legs a year, day-block 90 % CI):
- Bracket position of the book: β = Σ dev(p_B, p_E) / Σ dev(p_R1, p_E) (ratio of sums; only where the denominator's CI excludes 0). β > 1 with CI_low > 1 in each year → «book excluded: costlier than even the pessimistic reference»; CI ⊂ [0, 1] → «book inside the bracket»; β < 0 → «book cheaper than the engine» (not expected). Else «undecided».
- Top check on legs with g ≤ 10 ms: engine top confirmed if CI of dev(p_E, p_R0) ⊂ [−2, +2] bps; «engine optimistic at the top» if CI_high < −2 (E cheaper than the real top); «engine pessimistic» if CI_low > +2. Same for top_B. 
- Which line (N of 100): T4 counts, as the owner's question; a class is called «engine closer» / «book closer» only if the share differs from 50 % by more than 10 pp in each year (binomial on day-clusters via the bootstrap).
- Quote: the level at S is the interval [R-line, E-line] (each end with its CI); the lower end is the number to call a rung. If the book is excluded in the classes that carry ≥ 80 % of the B-vs-E gap (T2) the book line is dropped from the quote; if inside, it is printed inside the interval. A rung of В-271 is called reached at a deposit only if the LOWER end ≥ the rung in both years. Width E-line − R-line > the gap to the next rung → «undecided on history»; then the card states the real fills that would decide: n legs per class from the measured SD (n = (1.96 SD / 3 bps)², lots of 250 $ and 1 250 $), order type (market buy at the return / stop, market sell entry), venue, and the number of trades (≈ n / 1.5 legs per trade).
- R-adj (R1 shifted by the generic drift d_ctrl of T5) is printed as a sensitivity; the rung call uses R, not R-adj.
- No «works / fails» on the strategy is written here.

#### 7. Attacks, trials, limits (п. 45–48, В-263 / В-264)

- 4 cells. «E true» false+ attacks: E is the optimistic bound by construction, so the test can never confirm E as a point (only the top check T3 and the interval); part of E → R1 is generic drift (T5). «B true» false+ attacks: vendor rows 25–100 ms behind; freshening cannot add quotes (TK-984 amendment 3); the top test T3 reads exactly that. False− on «B excluded»: thin legs missing from p_R1 are the sweep legs (flow-limited), so the sample may be biased to calm legs → thin shares by class, R3 and the bounds beside.
- Limits stated: public aggregates are stamped at the first fill (the last fill up to 100 ms later); prints after A are other takers (we do not move the book); our own impact on the later tape is not modelled; 2025 Jan–Jul has no book (В-266); alts only as present in the 293 coins of the sample.
- Trial count: 2 sizes × 5 classes × 3 windows × 4 lines read as descriptive tables; no parameter is selected; the thresholds (2 bps, 10 ms, 30 legs, 90 % CI, 50 / 250 / 1 000 ms, 5 control moments) are fixed above before the read. Observation = a day (block bootstrap by day, 2 000 draws, seed 989); no t-statistic over trades.
- Algorithm (п. 6): variants — re-run the full book replay per leg (chosen: only 2 sizes, existing npz + code, reuses `sim984`) vs read `cap-p1.csv` (cannot: no per-leg prices); tape — numba `.tk` reader per coin-day (≈ 0.03 core-s each); chosen because both exist and no download is needed.

#### 8. Compute

srv only, `systemd-run` units `tk989-*`, ≤ 2 cores, MemoryMax 8G, Nice 10, `uptime` first, one run engine at a time (no engine batch is needed: the trade list and book windows exist); no downloads (disk 90 %). Ceiling (§ 4) first, then G2 / G-plant / G3, then the leg pass, then the tables. Code `tools/p42/tk989/`, tests `tools/p42/tests/test_tk989.py`, outputs `/data/tk989/`.
