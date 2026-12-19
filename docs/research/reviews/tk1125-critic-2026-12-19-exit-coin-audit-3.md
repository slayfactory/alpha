# TK-1125 critic, third reading: exit and coin SPEC rev 3 and the T1 code (В-345) — 19.12.2026

Read: `t3/tk1125-exit-target-coin-audit` @ f28c58c74 (code 439dba1f5), `git diff db22e2a35 f28c58c74`: `SPEC.md` rev 3, `src/wickwalk/position.rs` (`position_walk_with`), `exitcarry.rs`, `exitwin.rs` (headers, draw), `exitarith.rs::first_beyond`, `io.rs` (cell mark). Second record: `tk1125-critic-2026-12-19-exit-coin-audit-2.md` (98da0acdf). Nothing was run.

**Verdict: AMEND (four code items, two text items). Then T1 may run without the raw tape.** N1 is closed. N2 is closed in the design but not yet in the code: the carry marks a position with no later window at its own entry, the floor test in later windows has no centre, and R1′ still holds the forced close that N2 removed from T1.

Scope vs owner words: T1 answers «а почему достижение тейков ниже входа любого? а тейк тут достижение калмана чтоли?». T2 and T3 answer «за пару минут» and «отрыв от калмана» by arithmetic: no cell clears its bar and no sign holds in both months. That is a count on one part (r0-ph0), not a closure. «вот тебе тейки на тесты» is read as the four tests. Any concrete take levels in his message are still for the coordinator to check (SPEC § 6). «ты сразу титруешь варианты?»: yes, three margins of T1 in one run, and nothing else is walked.
Speed first: T2, T3, «rest of the window» and T4 are now arithmetic on stored rows, so only T1 is a walker cell. The raw-tape loader is not needed before the run (§ 2). It would be a new Rust reader. Only one result would make it worth writing: V0 or «not decided» with the open positions inside the bound of § 2.

False positive: R1′ can make T1 look better than it is in three ways. Its per-coin pool of one gives a constant draw, which shrinks the variance of the null (C3b). Its window-end forced close books losses that T1 carries open (C3). And when a coin has no later window, the carry marks the position at its own entry, which hides its loss (C1). The size is not counted: the count is how many touched coins have a pool of one, and how many carried positions have `n_windows = 0`.
False negative: a floor print inside a gap is invisible to the cache, so T1's money is biased down. The bound is not counted: it is Σ (floor `$` − open `$`) over the positions still open at the end, out of the 29 / 27 «never» positions at m = 0. That bound is the trigger for reading the raw tape (§ 2).

## 1. N1 and N2

| item | state | line |
|---|---|---|
| N1 arithmetic | **closed** | T2 and T3 are dropped as walker cells. «Rest of the window» and T4 are per-window arithmetic (`exitwin.rs`) with R1 / R4 draws of 500 each. Best z: A 0.14, B 1.59, against bars of 2.68 – 2.80. The removed `$` is positive in 13 of 13 cells in A and in 9 of 13 in B. Every B cell with a negative removed `$` is positive in A. N stays 18 (§ 4). |
| N2 T1 end | **design closed, code AMEND (C1 – C3)** | The floor exists (`position_walk_with`, `onepos-t1m<m>`). `None` reproduces the base walk, and a test checks it. The window end is no longer a result: `exitcarry::carry` re-reads the position on later windows. Three defects remain, below. |

## 2. The raw tape: not needed before the run

* **Size:** a carried position spans at least one gap by construction, because it did not reach the floor inside its own window. At m = 0 that is 29 of 29 in A and 27 of 27 in B. At m = 5 / 10 it is 31 / 33 in A and 29 / 30 in B, the «never» counts of § 1.1. «Not counted»: how many of them cross the floor only inside a gap. That count needs the tape.
* **Case 1: the floor is crossed in a gap and the next window opens beyond it.** The code already catches this. `first_beyond(…, i64::MIN)` takes the first print of the window, so the exit is at the floor. The money is exact. The exit time is an upper bound.
* **Case 2: the floor is crossed in a gap and the price comes back before the next window.** This exit is missed. The position exits later at the same floor `$`, with more capital-hours, or it stays open, marked below the floor. **Money: biased against T1.** Hold and capital-hours: overstated.
* **Case 3: an excursion in a gap.** It is invisible, so the MAE and the drawdown are biased in favour of T1: they understate the risk.
* **Rule (A5, text):** run on the cache.
  * Write beside the label: «money biased against T1, MAE a lower bound».
  * A V1 on the cache stands.
  * If the label is V0 or «not decided», report the bound: Σ over the positions still open at the end of (floor `$` − open `$`). If adding that bound in any choice would put T1 over the R1′ bar, the raw tape is read before any reading. The tick store on srv is a candidate source (a guess: whether it covers the gaps is not checked).
  * Whatever the label, the MAE or drawdown line is printed as «≥».

## 3. The T1 floor code: fees and look-ahead

* **Fees: correct for a maker exit.** The floor is `A·(1 + sd·(2·MK + m)/1e4)`, with A = `cost / q`, the coin-weighted average of 500 $ lots. It is rounded away from the entry (`tick_round`: ceil for a long, floor for a short). So an exit at the floor nets at least m bps after two maker fees. The exit fee on a notional slightly above the cost is a second-order term.
* **It moves with later adds: yes.** A is re-read at every print, so a lower add lowers a long's floor. Nothing else moves it, and the centre can only lift the order.
* **The taker exits are not floored (A6, text plus one count).** On the arrival test (`position.rs`, `k == g.arrj`), the walker compares `prev_p` with the floor but fills at `pk`, at MK + TK. That fill can sit below the floor. The end-of-tape close is also a taker, but that row is replaced by the carry. The «never below the entry plus fees» claim therefore holds for maker exits only. Print the number of T1 arrival-taker exits and how many of them are below the floor.
* **C4, look-ahead by `lat`:** `flr` reads `cur.cost / cur.q` after the admissions of print k. Two things are wrong.
  * The new A includes lots admitted at k and lots whose orders have not arrived (`arrj > k`). It is applied at once to the covered lots' resting order, which is a re-price with no latency. The centre, by contrast, is read at `tk − lat`, and an add is covered only `lat` after the fill.
  * The covered lots can leave at a floor set by an uncovered lot's price.
  * The size is probably near zero: the add fills at a deeper rung, so a print above the new floor within 4 ms is rare. But it breaks the walker's own latency rule.
  * **Fix:** compute the floor from the covered lots (Σ POS and Σ q over `open` with `arrj ≤ k`). That is exactly the resting order. Add a test: an add at print k must not move the floor of the order before `t_add + lat`.

## 4. Carry and R1′: code defects

* **C1 (money, must fix).** In `carry`, `last_p` and `end_price` start at `avg_in`. A position whose coin has no later window in the month (`n_windows = 0`) is therefore marked open at its own average entry: −MK × cost, and the loss is hidden. The MAE also starts at 0, not at the in-window MAE. **Fix:** pass the base window's last print, and the in-window worst mark from the first fill, and start from them. Add a test with `later = []`.
* **C2 (rule, must fix or declare).** In later windows the carry tests the floor alone. The T1 rule is `max(centre, floor)`, and the `Tape` holds no centre. When the price has come back in a gap, the later window's centre can sit above the floor. Then the carry exits at a price below the order T1 would hold, and more often than that order would fill. The bias can go either way. **Fix:** carry the window's centre grid and apply the same `lift` as the walker. Or declare «floor only after the window» as the rule of the cell before the run, and count the carried exits where the centre was above the floor.
* **C3 (control, must fix).** `r1p_usd` delays the centre exit inside the base window only. With no exit there, it closes as a taker at the window's last print: the hidden time-out that N2 took out of T1. Its delay pool is T1's extensions, which for a never position now reach across windows. As written, T1 is carried while its control is forced closed. That is not like for like.
  * **Fix:** R1′ uses the same carry. That means the delayed centre exit on the later windows, or open MTM at the same end as T1.
  * Its pool for a never position is the T1 carry length.
* **C3b (control, text plus one count).** `r1p_draw` draws per coin, from that coin's own extensions. A coin with one touched position has a pool of one, so its draw is constant. That shrinks the variance of the null and inflates T1's z.
  * **Fix:** draw from the pool of the whole part. Keep the RNG nesting per (draw, coin, part).
  * Or print the coins with a pool below 5 and their share of the touched positions.
* **R1′ arrival (note, no fix needed).** The delayed order fills as a maker at the first print through the centre, even when the market is already beyond the centre at placement. The walker would book a taker there. This favours the control, so it is conservative for T1.

## 5. The label rule and the controls

* **The label rule is fixed:** SPEC § 5 is unchanged in its steps since rev 1. The only changes are on the T1 side: R1′ only, best-of-3, «not decided» on a sign flip, and the «without» arm only flags.
* **One gap to close in the text (A5 above):** «m̃ on the carried end» must say that an open position enters at its open MTM `$` (entry fee paid, no exit fee). It must also name which end counts. Month B ends on 13.10 and month A starts on 14.10, so a B position could be carried into A. Fix it as «the end of the position's own month, no carry across the month boundary», or the reverse, before the run.
* **R1′ is well formed after C3 and C3b.** It answers «more than holding longer?» with the same positions and the same lengths of hold. The arithmetic R1 / R4 of `exitwin.rs` match SPEC § 1.3: windows per coin, own offsets, circular shift, and a best-of-15 bar over both controls.

## 6. Amendments (before the T1 run; the runner `alpha-wick exitt1` is not written yet)

1. C4: the floor from the covered lots only, plus a latency test.
2. C1: the carry starts from the base window's last price and MAE, plus a test with no later window.
3. C2: `lift(centre)` in later windows, or a declared «floor only», with the count.
4. C3 / C3b: R1′ carries like T1, its pool is the part, or the small pools are printed.
5. A5 (text): the gap bias line, the bound rule of § 2, the open-MTM end and the month boundary.
6. A6 (text): the count of T1 arrival-taker exits below the floor. The claim «never below entry + fees» is for maker exits.

After 1 – 6 the critic needs only a diff check of these items, not a fourth full reading. Then comes the run (one `systemd-run` unit under the engine lock), and the registration before it (SPEC § 7.4).
