# TK-1125 exit and coin: spec of four candidate tests (T1 – T4) — written, NOT registered, nothing run

Status: draft written by the executor on 19.12.2026 before any count of this audit was read. Decision card: `kb/decision/В-345.md`. Rules fixed before the audit run: `RULES-fixed-before-run.md` (committed first). The counts that open the spec (§ 1) are added after the audit run and change none of §§ 2 – 6 (the grids and the labels below were fixed before them).

## 0. Owner words (verbatim)

«написано "лимит на цели", то есть вышли по целям, дошли до тейков. а почему достижение тейков ниже входа любого? а тейк тут достижение калмана чтоли?» · «видишь в сделке конкретный провал. и не за час два, а за пару минут!» · «также отрыв от калмана значительный. ужно проверять» · «+характер монеты надо смотреть. на истории же видно что монета даёт не шпили а палки с выносом стопов без резкого возврата» · «вот тебе тейки на тесты».

Scope vs owner words: four tests, one per thing he named — the target below the entry (T1), the fast drop («за пару минут», T2), the distance from Kalman (T3), the coin character (T4). Nothing else is added. «Тейки на тесты» is read as «takes for the tests» (candidates to titrate), not as «take-profit» (the engine has no take from the entry: the exit is the live centre, `position.rs` header).

## 1. What the audit counted (descriptive; filled after the run — see `README.md`)

Measured on the shown part (r0-ph0) of the stored one-position walks, month A / month B (`README.md`: the cause in the code § 1, tables § 2, the limits § 3):

* **The cause.** The «target» is the base's Kalman centre (`position.rs:284-287`, `kernel.rs:101-153`, gain 0.05, 20-s memory); no take from the entry exists («no take from the average entry», `position.rs:4`). A falling price pulls the centre under every entry.
* **(a)** closed below the average entry: A 195 of 759 (−3 738.10 $), B 179 of 633 (−2 812.44 $); all closed «на цели»; every one of them had the live centre under the average entry before the exit (195 of 195, 179 of 179), none of the 1 004 clear positions did.
* **(b)** a fall of ≥ 4 % from the first fill within 5 min: A 66 of 101 closed below entry (−3 052 $), B 53 of 77 (−2 148 $); under 0.5 %: A 13 of 260, B 24 of 249.
* **(c)** the distance of the first fill from the Kalman centre: no gradient (21 – 32 % closed below entry in every band, both months); the centre's travel after the first fill ≥ 800 bps: A 33 of 37 (89 %), B 21 of 28 (75 %).
* **(d)** coin character by the rule fixed before the `$` (R < 0.5 «stick», ≥ 5 earlier fills): 25 positions in A (11 below entry, −411 $), 36 in B (8, −144 $); the spike class 26 % / 28 % below entry: no separation by this rule.

**Touched sets of the fixed grids** (positions of the shown part, A / B; `$` = their net in the base walk, i.e. the money at stake, not an effect; in brackets the touched positions with ≥ 2 fills, the only ones where «no more adds» can change anything):

| test, cell | A positions (≥ 2 fills), net $ | B positions (≥ 2 fills), net $ |
|---|---|---|
| T1 floor, m = 0 / 5 / 10 bps (exit under entry + 2.8 + m) | 198 (103), −3 739 / 208 (108), −3 737 / 236 (117), −3 718 | 190 (86), −2 813 / 203 (89), −2 811 / 219 (92), −2 804 |
| T2 fall ≥ 0.5 % in 1 / 2 / 5 min | 483 (277), +1 283 / 496 (280), +1 257 / 499 (281), +1 233 | 376 (222), +729 / 384 (224), +694 / 384 (224), +694 |
| T2 fall ≥ 1 % in 1 / 2 / 5 min | 337 (214), +347 / 358 (218), +277 / 360 (219), +253 | 240 (156), −132 / 252 (161), −198 / 253 (162), −204 |
| T2 fall ≥ 2 % in 1 / 2 / 5 min | 189 (129), −756 / 205 (137), −863 / 211 (140), −920 | 129 (87), −672 / 143 (96), −920 / 144 (96), −931 |
| T3 Dk ≥ 100 / 200 / 400 / 800 bps | 578 (256), +2 412 / 351 (150), +2 111 / 138 (45), +1 132 / 28 (5), +310 | 382 (173), +1 630 / 226 (104), +1 284 / 73 (35), +776 / 16 (9), +69 |
| T4 R < 0.25, ≥ 5 / ≥ 10 earlier | 14 (4), +106 / 6 (2), +56 | 8 (2), +3 / 0 |
| T4 R < 0.5, ≥ 5 / ≥ 10 earlier | 25 (9), −189 / 11 (5), +75 | 36 (15), +56 / 11 (7), +82 |
| T4 R < 0.75, ≥ 5 / ≥ 10 earlier | 305 (139), +1 173 / 275 (126), +1 249 | 270 (115), +638 / 223 (100), +513 |

Reading of the table (counts, not a verdict): the T2 cells with X = 2 % touch positions that net lose in both months (−756 … −931 $ over 87 – 140 positions with ≥ 2 fills), the T3 cells touch positions that net WIN in the base (their `Dk` at the first fill does not mark the losers), and the T4 cells with Rc ≤ 0.5 touch 0 – 36 positions per month: **a V-label needs touched counts (§ 5), so those T4 cells will read «not decided» whatever the money; the grid is kept as fixed, and the critic may widen it before registration (the audit only shows its size).**

## 2. Base and parts

Base = `ctrl-live-onepos` (one net position per coin, one exit order at the live Kalman centre «Центр, как сейчас», no time-out В-333). Parts and choices exactly as the trend-filter spec v7 (`kb/task/TK-1125/trend-filter/SPEC-v7.md` on `t3/tk1125-kalman-trend-concepts-v6` § 7): 8 choices = base `r3` / `r2` × phase 0 / 250 / 500 / 750, each with two parts (month A 14.10 – 13.11.2026, month B 14.09 – 13.10.2026). Every test is a cell of the walker (`src/wickwalk/position.rs`, Rust, В-339); nothing changes for the base cell. Money = per coin in % of its capital (В-337), counts per month, no average (В-322).

## 3. The four candidate tests

Common action for the guards T2 – T4 (one action, so the trials are the triggers): **A1 «no more adds»** — at the trigger the unfilled rungs of the coin's window are cancelled (order messages counted by the existing message count); the open position keeps its exit order at the live centre as now. A1 is the minimal version of «не усредняться»; a stop or a taker exit is NOT in this spec (the owner's earlier order В-333 — no time-out; a stop needs his word).

### T1 — the exit target never below the average entry plus fees (the owner's «а почему достижение тейков ниже входа любого?»)
* Rule: the exit order price of a long = `max(centre_tick_rounded, A + (2·MK + m) bps)`, a short = `min(…, A − (2·MK + m) bps)`, `A` = the position's average entry, `MK` = 1.4 bps, re-placed on every add (A moves) and at every second as the centre moves (the floor only lifts the order).
* Grid (fixed now): `m` ∈ {0, 5, 10} bps → 3 cells. The position that never reaches the floor stays open to the walker's forced close at the tape end (`how` 3, taker) — counted, shown per cell (forced closes, `$`, the longest hold), never hidden.
* Touched set: the positions whose centre-exit price was below the floor (count from the audit table a).
* Controls: **R1** = the same floor rule with the floor drawn at random: per coin-part the same number of positions get a floor offset `m'` drawn from the part's own distribution of `(A − centre-exit)` gaps (so the same size of intervention on random positions); **R4** = the touched flags of the coin's positions rotated circularly in entry order by a random shift (the floor rule applied to the positions shifted onto). 500 draws each, nested per (draw, coin, part) as v7 § 7.
* Reads: money change, drawdown, forced closes, hold time. Cannot see: the cost of capital held longer (the walker's equity per position shows it, the tests do not price it).

### T2 — a fast-drop guard (the owner's «и не за час два, а за пару минут!»)
* Trigger: after the first fill of a position, the worst adverse excursion from the FIRST fill's price `p0`, measured over the first `m` minutes and capped at the current time, reaches `X` % → A1 at the first print where it does so.
* Grid (fixed now): `m` ∈ {1, 2, 5} min × `X` ∈ {0.5, 1, 2} % → 9 cells (the same edges as the audit bands, so the audit table is the touched-set count).
* Touched set: the positions with a trigger (≥ 2 fills can only have been added BEFORE the trigger; the later adds are the ones removed). Counted per cell: positions triggered, adds removed.
* Controls: **R1** = the same number of positions per coin-part drawn at random, the trigger instant of each = the offset after the first fill of a real trigger drawn at random from the cell's own offsets (a position already closed at that offset is redrawn among the open ones); **R4** = the trigger flags with their offsets, rotated circularly in the coin's entry order.
* Cannot see: a trigger that fires on a position with no later add changes nothing (printed as «idle triggers»); the adverse excursion from `p0` is partly produced by the ladder itself (an add is a deeper fill), so the cells can be read as «stop averaging into a drop of ≥ X %».

### T3 — a Kalman-distance guard (the owner's «также отрыв от калмана значительный. ужно проверять»)
* Trigger: at the FIRST fill, `Dk = sd·(c − p_in)/p_in·1e4` bps (the live base centre at the exit rule's own reading second) ≥ `D` → A1 at once.
* Grid (fixed now): `D` ∈ {100, 200, 400, 800} bps → 4 cells (the audit bands' edges).
* **Overlap with K2 of the trend-filter spec v7** (`Dk_W = |Σ sd_j| / (60 W)`, the mean signed displacement of the price from the centre in σ over `W` = 1 … 240 min, a gate on NEW entries): both read the price's distance from the SAME centre `c`. They differ in the instant (K2: the minutes BEFORE the arming of an entry, a window mean, in σ, refuses the entry; T3: the instant of the first fill, a point value, in bps, keeps the first fill and removes the adds) and in the action. T3 at `D` is NOT independent of the rung depth: the first fill sits at a rung, a distance under the centre at the decision, so a large `Dk` mostly means a deep rung (the audit prints `Dk` at the decision second beside it). **Rule for the family: T3's 4 cells join the K2 grid of v7 as extra cells (a column `W = 0`, bps threshold) for the best-of-N bar and the E8 overlap check (Jaccard of the touched sets with every K2 cell; and with a rung-depth cap of the same bps), never a separate bar** — otherwise the trials of K2 and T3 are counted twice.
* Controls: as T2 (R1 random positions with the real triggers' (zero) offset, R4 circular shift of the flags).

### T4 — a coin-character filter (the owner's «+характер монеты надо смотреть … палки с выносом стопов без резкого возврата»)
* Rule (from `RULES-fixed-before-run.md`, no look-ahead): at the first fill of a coin's window, the coin's earlier fills with a fully known outcome (`t_in + N < T0`) give `R` = the share that returned half the way to the decision centre within `N` = 120 s; class «stick» when `R` < `Rc` with at least `n_min` earlier fills. Action: refuse the FIRST fill's rung orders of «stick» coins at the arming (no entry at all) — the orders of the coin are not placed while the class holds (the class is re-read at each arming).
* Grid (fixed now): `Rc` ∈ {0.25, 0.5, 0.75} × `n_min` ∈ {5, 10} → 6 cells (the primary cell: 0.5 / 5, the audit's rule).
* Controls: **R1** = the same number of fills per coin-part refused at random; **R4** = the refused flags rotated circularly in the coin's entry order.
* Cannot see: a coin with fewer than `n_min` earlier fills is «unknown» and never refused (counted: month A reads month B as its history, month B has only itself); `R` is computed from the engine's own entries (a selection: fills at the wick levels), not from all wicks of the coin.

## 4. Trials and the bar

Cells: T1 3 + T2 9 + T3 4 (joined to the K2 grid) + T4 6 = **22** new cells (plus the K2 grid of v7 when joined). The best-of-N bar per control uses N = every cell the reading looks at (the 22 and, for the K2 / T3 family, the 21 K2 cells), never a bar per test.

## 5. Label rule (fixed before any run; the same as v7 § 7, steps 1 – 6a; decided by code, a label and no closure)

Per choice `h` (8) and cell `c`: `m̃_{c,h}` = the money change pooled over the two parts (A, B) of `h` in % of the touched coins' capital; `z^{R}` against the cell's own 500 draws of `R` ∈ {R1, R4}; bar = the 95th percentile over draws of the best-of-N `z` per control. «Above in `h`» = above BOTH bars. **V1** = above in ≥ 75 % of `k` ≥ 4 distinct choices AND the same sign of the money change in both months in those choices; **VC** = below the 5th percentile of the min over cells in 75 % of the choices; **V0** otherwise; **VU** when `k` < 4. Counts always beside the label: `k`, the choices above, touched positions and the share per month, coins touched, episodes (maximal runs of consecutive touched positions of a coin), idle triggers (T2 / T3), forced closes (T1). T1 additionally reports the drawdown (the MTM drawdown of the coin, % of its capital). A coordinator states no verdict from these labels: the critic reads the result first («моё рассуждение, не вердикт»).

## 6. What is NOT in this spec

A stop or a taker exit at the trigger; a time-out; a different centre (a slower or a faster Kalman gain; the owner's earlier «Центр, как сейчас» stays); the 30-s centre of the old passes; a per-coin tuned threshold (the grids are global; a per-coin threshold would need its own registration and the per-coin nulls of the per-coin protocol).

## 7. Order of work

1. The critic reads this spec with the audit tables (`README.md`). 2. The cells are added to the walker in Rust with tests (`position.rs`: floor, adds-cancel trigger, coin gate). 3. Registration (`chron.py psec add --prereg`, one hypothesis row per test T1 – T4). 4. The run on srv under `flock /data/p42-engine.lock`, one `systemd-run` unit. 5. The critic on the result. **Nothing is registered or run by this document.**
