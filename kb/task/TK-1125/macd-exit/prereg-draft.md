# TK-1125 MACD exit: pre-registration DRAFT of the joint grid (21.12.2026) — NOT registered in the Chronicle; the critic reads it first

Branch `t3/tk1125-macd-prereg` (from master fbc30df4a). Card: `kb/task/TK-1125/macd-exit.md` and `kb/decision/В-351.md` (both on branch `t3/tk1125-macd-exit` @ ae1050af8, not yet on master). Input record: `docs/research/reviews/tk1125-turbo-critic-2026-12-21-macd-exit.md` (copied in as is; its § 8 is the base of this text, its § 9 FIX list items 1 – 9 are carried or named in § 7).

Owner words: «давай внедрять выход по макди … 0.25 … дефолт 2 39 15 … перебор … по виду гистограммы» · «попробовать разные варианты с новым приколом с макди» · «везде ли так. надо проверять» · earlier: «выход по первому грасному на гистаграме, либо при смене тренда на зеленых» · «а можно использовать макди как трейл! … Но если идёт дальше в другую сторону то тянем!!» · «портит наверно если по закрытым свечам, верно?»

Scope vs owner words: the joint grid of rule × mode × closed / intrabar × the three periods around 2 / 39 / 15 on 0.25-s bars, the baselines it must beat, two host books («везде ли так»), money AND the look of the histogram (labels). No bar-length axis (0.25 is his number), no new entry lever, no stage 3, no verdict.
Speed first: base 37 s = one engine pass of one cell (измерено, MACD smoke on srv); lever = one driver pass per (host, stage, phase) carries every exit row of that host, the memoised base walk and the tape are shared (§ 8: ≈ 1.8 h modelled against ≈ 71 h with one pass per row).
Drop basis: bars (a), (e), (p) of L-1049 reject a book; (b), (c), (d), (h) and the rest are labels; three rows of the record are dropped because they are not built (§ 7). No position, coin or cell leaves any table.

## 0. What this entry is, and what was read before it

- A protocol for labels (В-282, В-350): tune months only — Oct 1 – 31, Nov 1 – 30, Dec 1 – 18 2026 (the blocks of run J; 31 / 30 / 18 days); Feb – Jul are not read; no merge, no pass 2, no finer grid by this entry. A result is a label with its trial count, never «works / does not».
- Route: a Chronicle amendment (kind amend, linked PS-1432, L-1049, TK-1125, В-351) recorded BEFORE the first grid row is read; the critic's FIX applied; this text then entered as is. The binary is `alpha-wickentry` built after `t3/tk1125-macd-exit` has its verifier LAND, plus the code of § 9; the run does not start on an unlanded binary.
- **Read before this entry (disclosed looks; they are in § 4's counter):**
  1. One trade, NAORISUSDT short (wk-rh 1673, 18.12.2026 19:56:00.292 GMT+4), by the turbo-critic's Python grids (20 539 settings × 2 rules, § 2 of its record) and by the coordinator's brief grid (14 812 settings × 2 rules, § 8.1 of its record; the two figures differ in the record and overlap) — and its timers.
  2. The smoke on host H-H (§ 1), phase 0, Oct 1 – Dec 18, 2/39/15, mode macd-only, live ledger (`kb/task/TK-1125/macd-exit.md`, измерено): net $ OFF 10 131 (871 positions, 73 end-of-tape lots) · R closed 1 933 (990; 0) · T closed 1 380 (985; 0) · T intrabar 1 723 (999; 0); two trades by hand (NAORIS short 1673, TAKEUSDT long 1676). Nothing else: no other cell, phase or host, no other month.
  3. So the first look already says: **the default macd-only exit earns 14 – 19 % of the base's net on phase 0 under the live ledger** (измерено, one cell, one phase). The expectation written here before the grid (ours, догадка, not a result): most macd-only cells will have Z < 0 on money in stage A; what can show a gain is the race with the take (mode 2), the tail (open lots, drawdown) and net per $ of open notional (label (h)), because an early exit frees capital. The grid is there to say where that holds and where not.

## 1. Host books (item 1)

| id | what | run J row | E6 s | E1 s | K2 f | K3 σ | positions (median phase) | net $ | peak open $ | S | S_own |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **H-J** | run J's best by S (= run I's `edge:36`) | `edge:0` | 0.25 | 120 | 0.125 | 2 | 1 557 | 13 433 | 8 000 | 41.85 | 52.31 |
| **H-H** | run H's best (stored in layer `wk-rh`; the smoke host) | `edge:32` | 0.5 | 120 | 0.125 | 2 | 874 | 9 853 | 5 000 | 29.01 | 58.02 |

(`kb/task/TK-1125/retune/result/run-j/run-j.md` § 2, измерено.) Both pass the reject bars (a), (e), (p) of run J and both carry labels (d), (h) there; the exit rows below inherit the host's base and canon strings from `cells-j.tsv` rows 0 and 32 with the exit tail appended, as `tools/p42/tk1125/macd_smoke.sh` does. Why two: «везде ли так» is not answered by one book; a cell labelled on one host only is printed «one book only» (§ 5). Both hosts were picked from the same three tune months out of 48 133 base strings (§ 4); the paired measure Z (exit row minus the host's own OFF row on the same lots) removes most of that selection but not all of it, and the label line says so.
Gate: the OFF row of each host equals run J's book rows (S recomputed to 4 digits: 41.8515 / 29.0108); H-H's OFF fills are byte-equal to the earlier `wk-rh` dump (done in the smoke for phase 0).

## 2. The axes, jointly (item 2)

| axis | key | levels | n |
|---|---|---|---|
| rule | `mr` | R (first red bar after the entry) · G (first green bar lower than the green before) · T (trail: wait for red, hold while red, exit when back at ≥ 0) | 3 |
| mode | `mx` | 1 macd-only (the take is replaced; the record's X) · 2 macd-or-take (the earlier print wins; the record's W) | 2 |
| bar reading | `mi` | 0 closed bars (decision at the bar END) · 1 intrabar (every print, the forming bar's provisional close) | 2 |
| fast | `mf` | 2 · 3 · 6 | 3 |
| slow | `ms` | 26 · 39 · 52 | 3 |
| signal | `mg` | 9 · 15 · 21 | 3 |
| bucket offset | `mo` | 0 · 62 · 125 · 187 ms — paired with the four engine phases (+0 / 250 / 500 / 750 ms are all 0 mod 250 ms, so phases alone cannot see the bar phase): phase j runs with `mo` = 62 j | 4 (noise axis) |

- **Cells.** The three periods × rule × mode × bar reading are crossed (joint, not one at a time): 27 lattice settings × 12 = 324 cells; plus the textbook 12 / 26 / 9 off the lattice × 12 = 12; plus the unions at the default 2 / 39 / 15 only: {RG, RT, GT, RGT} × 2 modes × 2 readings = 16 (RG is his «либо»; a union is «whichever first»). **352 exit cells per host** (измерено by count).
- **Pre-named: the default 2 / 39 / 15 × {R, G, T} × 2 modes × 2 readings = 12 cells**, the owner's own setting; they are read against the 12-cell null (§ 4), not against the 352.
- Fixed: bar 0.25 s on the epoch grid shifted by `mo`; bar value = last print, forward-filled; a bar counts from its END and the fill's own bar never signals (`mb` = 0); order delay 4 ms (`LAT`); taker fee 3.5 bps; entry maker as the book has it; EMA warm-up 40 × max(slow, signal) bars from the tape, never reset at the fill (the engine's value; the record asked for ≥ max(60 s, 6 × slow bars): ours is longer, equality-tested in `macd_tests`).
- **Bucket-offset table (stage A only, label):** the 12 pre-named cells at the 3 unpaired offsets in every phase (36 extra rows per host), shown as a 4 × 4 offset × phase table beside the paired row.
- Longs are the mirror (R′ first green, G′ first red less negative, T′ mirrored); longs and shorts are printed apart and never summed before both are shown.

## 3. Baselines, as cells in the same pass (item 3)

Each baseline runs in both modes (mode 1 replaces the take, mode 2 races it), so every exit cell has a baseline of its own mode.

| baseline | key | levels | cells |
|---|---|---|---|
| timer T_k: market exit at the END of the bar k bars after the fill's bar | `mk=t`, `mn` | k = 0, 1, 2, 3, 4, 6, 8, 10 (0.25 – 2.75 s) and 20, 40, 120, 240 (5 s – 60 s) | 12 × 2 = 24 |
| first lower close: first bar close below (short) / above (long) the close of the fill's bar | `mk=d` | — | 2 |
| fixed target: maker limit `mp` % from the fill in the position's favour (live centre gone in mode 1, raced in mode 2) | `mk=p`, `mp` | 0.5 · 1 · 2 | 3 × 2 = 6 |
| **the live centre exit** = the host's own book (`mx=0`) | — | — | 1 (the OFF row; the reference of every Z) |

32 baseline cells + OFF per host. The long timer rows (5 s – 60 s) are there because T and the take hold longer than 2.75 s; the short ones are the owner's «0.25 – 2.7 s» where the turbo-critic's one trade lives (a plain timer 0.25 – 2.7 s earned +1.66 … +2.13 % net on it). Beside every table the plain statement: «a clock with the same hold» (§ 4) is the null, a timer is the competitor.

## 4. Trials, the best-of-N null (item 4)

**Counter (the line every label carries).**
- New in this entry, per host: 352 exit cells + 32 baseline cells = **384 cells**; plus 36 bucket-offset rows and ≤ 60 cost rows (§ 5 (g): the finalists' cells re-run at `ml` 100 / 250 ms and `mt` 1 / 2 ticks), counted as distinct base strings too: ≤ 480 per host, **≤ 960 for two hosts** (OFF rows are existing trials, not counted). A bucket offset paired with a phase is noise, not a trial.
- Prior base strings: **48 133** = 45 145 through run J (L-1049, recounted from the cell files) + 2 988 run K (its amendment draft, registered as L-1055; the realised book count follows in its measure entry). Total ≤ 49 093 (измерено by count; the number entered is re-counted from the cells files before the first row is read).
- Prior looks on one trade: ≥ 41 078 (20 539 settings × 2 rules, turbo-critic) and up to 70 702 with the brief's grid (14 812 × 2); the two overlap, so the range is the honest count. These are looks at NAORISUSDT 1673 only, not base strings.
- Label sentence (every label ends with it): «best of 352 exit cells on one host (12 pre-named), 2 hosts, 4 phases with paired bucket offsets, after ≤ 960 new and 48 133 prior base strings and ≥ 41 078 looks on one trade, 3 tune months, 0 untuned days, both hosts picked from the same three months».

**Best-of-N null (the hold re-deal; stage A, rule written now).** 1 000 seeded draws (splitmix64, seed 1125 xor draw index; the draw index is shared by the 4 phases). In a draw, for each exit cell, the holds (fill → exit) of the lots that the SIGNAL closed are permuted over those lots inside month × side × phase; each lot exits at the first print at or after (its fill print + the permuted hold + `lat`), at that print's price with the same taker fee; in mode 2 the permuted clock still races the take; lots closed by the take keep their take exit. The cell's null money is the paired Z of that clock (net of the permuted exits minus the host's OFF net on the same lots). The draw's statistic = the largest over the host's 352 exit cells of the median-phase Z of that clock (3-month sum). A cell passes bar (b) of § 5 if its own median-phase Z (3-month sum) exceeds that statistic in ≥ 950 of 1 000 draws. For the 12 pre-named cells the statistic is the largest over those 12 only (their own family); both results are printed for them. The null is stage A only (a permutation has no live ledger). Code is Rust (§ 9), wall ≤ 10 min modelled.

## 5. The read rule, written now (item 5)

Z of a cell = its net $ minus the host's OFF net on the same lots (stage A, § 6), per month and phase; the month of a lot is its ENTRY month (a lot keeps its month under every exit); S, S_own, peak open and the reducer's other columns use the reducer's exit-day rule as in run J, and the month-edge difference is printed. «3-month Z» = the sum of the three months; «median-phase Z» = the median over the 4 paired phases; «4-phase band» = max − min of the 3-month Z over the 4 phases. Beside each row: positions, lots, win rate, the worst position, hold (median, p90), share closed by the take first (mode 2), share of exits in a silent bar, marked drawdown and end-of-tape lots (the base's open tail), the three fill-depth parts (L4), M1 – M4, longs and shorts apart, net per position and per lot (§ 6), S and S_own and the (h) column; the trade-by-trade list of the pre-named default cell R / mode 1 / closed (no median as the headline, RULEBOOK § 5).

**Reject bars (L-1049, unchanged):** a book (a cell's stage-A or stage-B book) is rejected by (a) net $ < 0 in a tune block of some phase, (e) peak open notional above D0 = 10 000 $, (p) a phase the header lists has no rows. A rejected cell stays in every table with its flags; it cannot carry a label word. **Labels only (L-1049):** (b) positions per 30 days < 100 in some block, (c) net $ without the 3 best coins < 0, (d) end-of-tape exits > 5 % of fills or > 10 % of |net|, (h) net $ per 1 000 $ of mean open notional < 0.9 × the live control's. The margin labels of L-1049 (cross mmr 1 % / 2.5 %; isolated L = 2, 3, 5, 10) are printed for the stage-B books of the pre-named cells and the labelled ones.

**The label word of a cell** (the record's (a) – (g), lettered X-a … X-g here so that they do not collide with the L-1049 bars):
- X-a: Z > 0 in each of the 4 phases (stage A, 3-month Z).
- X-b: its median-phase Z exceeds the re-deal statistic of § 4 in ≥ 950 of 1 000 draws.
- X-c: it exceeds the best baseline of ITS mode (largest median-phase Z among the 32 baseline cells of that mode) by more than the larger of the two 4-phase bands.
- X-d: every one-step neighbour on the lattice (fast, slow, signal; the other axes fixed) has Z > 0. 12 / 26 / 9 is off the lattice: X-d is «not testable», so it carries no label word, only its row.
- X-e: Z > 0 in each calendar month alone (median phase), and the grid-level leave-one-month-out holds for the host: the cell with the largest median-phase Z over two months has Z > 0 in the third, 3 of 3 splits (adapted by ours: the record's wording speaks of the leader only; the per-cell month test is ours).
- X-f: its stage-B cell (live ledger) has net $ ≥ the host's OFF net in 3 of 3 months at the median phase.
- X-g: X-a holds at `ml` = 250 ms and at `mt` = 1 tick (the cost rows; evaluated for the finalists: a cell that passes X-a … X-f, plus the top 3 by median-phase Z per rule R / G / T and per host, ≤ 15 per host, filled in that order — a list fixed by this rule, not a pass 2; `mt` = 2 and `ml` = 100 ms are printed, not read).

**Words.** «**times the exit**» = X-a … X-g all, not rejected by (a), (e), (p) in either stage. «**cuts the tail**» = the same with Z′ (month net / month drawdown, the drawdown floored as PS-1434 (iii′)) and the marked drawdown below the host's in 3 of 3 months. «**a clock**» = X-a, X-d, X-e, X-g without X-b or X-c: the book earns from closing early and the histogram adds nothing measurable to the timer — then the timer rows are the result to develop. «**one side only**» = the word on shorts and not on longs, or the reverse. «**one book only**» = the same cell string carries the word on one host and not on the other. «**improves on D0 / holds on own peak open**» = the stage-B S and S_own against the host's, as run J § 4 (a label). A cell whose first-on-money place comes with a silent-flip share above 50 % also carries «clock-driven look». Anything else: «not distinguishable at this step». The word is printed per host; the pre-named cells carry the same words by the same bars with the null of the 12.

**Shape (M1 – M4, labels only; ours for his word «вид»; none checked against his eye).** M1 sign changes of the histogram per minute over the lot's life and the share of them in bars with no print; M2 median length of a same-sign run and the share of 1-bar runs; M3 capture = (fill − exit) / (fill − the best print of the first pullback, ≤ 60 s), per lot, the list of lots with capture < 0; M4 lag = time from that best print to the signal, signed (negative = exit before the extreme), and the hold. M3 and M4 read the future as a measure only, never in the decision. For baselines M1 / M2 are n/a (no series read), M3 / M4 are the same price-path measures. Shape enters three ways and removes nothing: every row carries M1 – M4 beside the money; a second list — the cells whose median-phase Z lies within the larger 4-phase band of the best cell, ordered by M3, then M1 — is printed beside the money-ordered list; «clock-driven look» as above. To let shape SELECT it must first be checked as a detector: the owner marks ≥ 20 histograms of stored lots (settings hidden) good / bad; a metric that agrees in ≥ 16 of 20 becomes a criterion by an amendment. That question goes to him through the coordinator after stage A, with the tables.

## 6. The confound found in the smoke, and the two stages (item 6)

An exit frees its slot sooner, so the live book takes more entries: positions 871 → 985 – 999 (измерено, phase 0, smoke). Net of the live book is then not the exit's effect alone. Two stages, one cell each, read together:
- **Stage A, frozen entries (the exit's own effect).** Option `mh=1` (to build, § 9): the lot's money follows the signal exit, but its slot, re-arm and the ledger follow the BASE exit. The set of lots is then the stored book's by construction (gate: the keys coin / side / entry print / rung equal the OFF row's for every row of every phase; `mh=1` with `mx=0` equals the OFF row). Z, the nulls, bars X-a … X-e, X-g and the shape tables read stage A.
- **Stage B, live ledger (the book as it would run).** The same cells without `mh`. Bar X-f, the reject bars on the live book, S / S_own, the (h) label and the margin labels read stage B.
- **Reported in both, per cell and host: net per position, net per lot, net per $ of mean open notional (L-1049 (h)), positions and lots.** In stage B the lots are split by key against the stored book into common, new (not in the stored book) and lost (stored, not taken now): lots and net $ of each, net per lot of the new ones. The sentence a table may print: «the exit changed X $ on the stored lots (stage A); the live book took N more / fewer lots with Y $ per lot (stage B)». Slot turnover is never read as exit skill.

## 7. Drops (item 7)

**None beyond L-1049**: only (a), (e), (p) reject, and only a book from the label word, never from a table. (b), (c), (d), (h), «open tail», the margin labels and the record's L1 – L9 are labels. **Named, because not built (the record asked for them): D-1** clock E (an exit may fire only in a bar with a print) and **D-2** G2 (two lower green bars in a row) — not in the grid; the share of exits in a silent bar is printed as a label (L2) instead; **D-3** the exit order's side: the tape holds no aggressor side, so a print of either side fills an exit — a bias in favour of the exit by up to half the spread (3 – 5 ticks on the plateau of the one trade), bracketed by the cost rows (X-g) and the 2-tick row, never removed. The record's «mode X» is `mx=1` here (the card line «mode X not built» is read as stale; to confirm at the critic).

| id | condition | whose | checked as a detector | removes |
|---|---|---|---|---|
| L1 | «cold» position (first fill earlier than the warm-up) | ours | not checked | 0; label |
| L2 | silent exit / silent flip (the signal bar holds no print) | ours | not checked | 0; label |
| L3 | rule G | ours for «при смене тренда на зеленых»; R, G, T, RG, … all shown | not checked | 0 |
| L4 | fill depth: top filled rung passed by ≥ 2 ticks / by less | ours | not checked | 0; the result for both parts and the whole |
| L5 | thin exit (exit quantity above the same-side quantity printed in the next 1 s) | ours | not checked | 0; label |
| L6 | cost rows `ml` 100 / 250, `mt` 1 / 2 | ours | n/a | 0; decides X-g |
| L7 | shape M1 – M4, «clock-driven look» | ours for «вид гистограммы (вид ряда)» | not checked; his marking of ≥ 20 histograms pending | 0; label |
| L8 | re-deal bar ≥ 950 of 1 000, baseline bar X-c | ours | n/a | 0; decides a word |
| L9 | phases, neighbours, leave-one-month-out, stage-B net | ours (the month reset is his) | n/a | 0; decides a word |

## 8. Cells and wall, from the base above (item 8, with the numbers)

Base: **37 s = one engine pass of one cell**, phase 0, 3 blocks, `--dump-fills` (измерено, smoke). Second measured point: run J 33 cells × 4 phases in one driver pass = 135.1 s (4.09 s a cell). Two-point fit (модель): wall of a pass ≈ **36 s fixed + 0.75 s per row-phase**.

| | rows per pass | passes | wall (модель) |
|---|---|---|---|
| stage A (frozen), per host and phase: 385 (384 cells + OFF) + 36 offset + ≤ 60 cost | 481 | 2 hosts × 4 phases = 8 | 8 × (36 + 0.75 × 481) = 3 174 s |
| stage B (live), per host and phase | 385 | 8 | 8 × (36 + 0.75 × 385) = 2 598 s |
| the re-deal null, Rust (1 000 draws × 352 cells × lots × 4 phases) | — | 2 hosts | ≤ 600 s (догадка; counted from ≈ 1 700 lots in H-H) |
| total | | 16 passes + null | **≈ 6 400 s = 1.8 h** |

- **Unshared: 2 hosts × 4 phases × (481 + 385 rows) × 37 s ≈ 71 h.** The lever is therefore the grouping, not the cores: one driver pass per (host, stage, phase), 8 threads, the memoised base walk and the tape decoded once.
- Bound on the model (догадка): the smoke's MACD pass took 35 – 40 s against 34 s base; if +6 s were per ROW instead of once, the same plan would take ≈ 12 h. The speed pilot (§ 9 step 2) decides which; **stop and re-plan if its wall is more than 2 × the model** (SPEC § 4.3 rule). No row is cut by the executor's judgement.
- Disk (модель): a dump of ≈ 1 700 – 3 000 lots × ≈ 200 B × 481 rows × 4 phases per host-stage ≈ 0.7 – 1.2 GB plus the shape file; `MemoryMax=40G`, one engine at a time under `/data/p42-engine.lock`. RSS: run J's 33 cells took 2.96 GB (измерено); the pilot's RSS per row replaces any model.

## 9. Order, gates, stop points; code before the run (executor, Rust; Python is cells-file glue and md formatting only, В-339)

Code to build (none of it exists on `t3/tk1125-macd-exit` @ ae1050af8): (i) option `mh` of § 6 — the base exit's kx and time for `slot.from` and `led.push`, the signal exit for the lot's own money; (ii) a cells-file generator (glue: the tails of § 2 – 3 appended to the host's base and canon columns, per-phase `mo`, an id map); (iii) `alpha-wickentry retune macd-tables` (Rust, as run K's `ladder-tables`): Z by month / phase / side, bands, baselines, neighbours, leave-one-month-out, the A / B split of § 6, M1 – M4, bars, labels; (iv) the re-deal of § 4 in Rust.

1. **Gates, before any money is read:** unit tests (the 11 of `macd_tests` + the engine's `signal_exit` pass on the branch, измерено; new: `mh` key equality, re-deal reproducibility); the OFF rows of both hosts (§ 1); the no-look-ahead test and the decision time of wk-rh 1673 = 19:56:02.000 (the bar END; met in the smoke); every row's lot keys equal the OFF row's in stage A.
2. **Speed pilot, no money printed:** OFF + the 12 pre-named cells, host H-H, phase 0, with `--dump-fills` — prints only wall, rows, cores, load line, RSS and the distinct share of fill sets; compared with § 8.
3. **Stage A, baselines and the pre-named cells first:** the timer table and the trade-by-trade list of the pre-named default cell are written before the grid is read.
4. The grid, the offset table, the re-deal; the finalists of X-g and their cost rows.
5. Stage B.
6. Report in the form of run J (`run-j.md`): § 0 checks, § 1 bars, tops, months, by-level tables (rule, mode, reading, fast, slow, signal: median and best Z), edge-of-lattice check, the attack on the result (seven moves), each with the counter line of § 4.
7. The critic reads the tables before any sentence reaches the owner (В-282; no verdict by the coordinator without a critic record).

## 10. Attack on this draft (the seven moves; ours, no critic record yet)

1. **Speaker off the sentence:** the counts (352, 32, 384, 481 rows, 6 400 s) are my arithmetic on the lists above, not an engine output; the smoke nets are the engine's.
2. **The question the number answers:** Z answers «does the exit beat the stored exit on the same lots», not «does the histogram beat a clock» — that is X-b / X-c; a cell can pass X-a and fail both (the word «a clock»).
3. **Object the data see:** two hosts out of 48 133 strings, both picked on these months; three tune months; 18.12 and the one trade are inside the tune block and already looked at.
4. **Whose words:** «2 39 15», 0.25 s, R / G / T, «либо», trail, closed vs intrabar are his; the lattice levels (2, 3, 6 / 26, 39, 52 / 9, 15, 21), the baseline levels, bars X-a … X-g and M1 – M4 are ours.
5. **What the bar could see:** no aggressor side (D-3), no book depth (the store's `bk` is empty), no queue for the maker fill; the exit prices are tape prints.
6. **Open the sum:** per month, per phase, per side, per fill-depth part, without the 3 best coins, positions vs lots, A vs B — all in § 5 – 6.
7. **Push the other way:** the smoke says the default macd-only cell loses most of the base's money live; a grid of 352 cells will find some cell above zero by chance in some phase — which is why X-b is the best-of-352 null and a «winner» is never named. The null permutes holds; it cannot see a signal that times the exit by price only through the take-race of mode 2: that case can be missed (a false negative of the null), and the stage-B read (X-f) is its second witness.

Next (executor, after the critic): FIX → register the amendment → build § 9 (i) – (iv) → gates → pilot → stages.
