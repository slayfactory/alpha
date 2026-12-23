# TK-1125 verifier: re-check of `t3/tk1125-next-extreme` @ 816133d43 against the RETURN of bcbec7aae

RETURN for one thing, new since the last check: `t3/tk1125-new-highs` has landed (master ae73fe299), and the merged tree does not compile. Git shows no conflict, CI is green on a head without that code. The repairs of the last list are all made.

Scope vs owner words: «в общем разберись с импульснымит перехаями. как будто мы их пособираем как нибудь» - the note now says plainly that the second try is not shown to help, and that five of its sums are a ceiling, not money.
Speed first: merge trees, diffs and the stored log, seconds; no engine run, no build, no lock.

## 1. To repair
**`src/wickentry/newhighs/entries.rs`, `bounce_order` (master) uses two things this branch changes:**
- line 269 calls `flight_fill(…, &cfg, &ctx, order)` with 8 arguments; here it takes 10 (`pass`, `passed` before the order). Repair: `None, &mut None,` before `order`;
- line 249 builds `BlowOrder { … }` by all its fields; here it has four more. Repair: `i_blow: j, i_ref: j, blow_move: f64::NAN, way_move: f64::NAN`.

With `None` the function walks the old way (`hold` 0, `cut` never), so the lots of new-highs do not move. No other caller, and no other literal of a changed struct, in the merged tree: `BlowCfg` in `newhighs/events.rs` is filled up from `OFF`, `BlowCtx` is unchanged.

To do: merge master ae73fe299, the two lines, GC and Quality of the new head. Master's `engine.rs` also changed (`wave_end` through `wave_end_on`, the same values by my reading), so run the byte gate on grid 0 once more (55 s) and **keep its files**: `merged.sh` deletes every output after its own `cmp`.

The same break waits in every branch that carries `wx`: `t3/tk1125-meta` @ a542a6ddc, `t3/tk1125-who-blow` @ f6403c379, `t3/tk1125-all-coins` @ 0002d293f, `t3/tk1125-recheck-map` @ eb4ed5332, `t3/tk1125-calm-before` @ 8c7afacd0. Repaired here and landed first, it reaches them with the next merge of master. My records of new-highs and meta said «no conflict» from `git merge-tree` alone; this call was not seen there.

## 2. The last list
1. **Merge of master 1cf78b57c: done.**
   - (a) `border.rs`, `joint.rs`, `flight_lots.rs`, `wait.rs` are master's files byte for byte, so are the calls of `priced`; `flight.rs` differs from master only by the row `Price::Tape` and the switch to `next.rs`.
   - (b) at the pass `t_bounce`, `t_order`, `rejected`, `old_ext`, `max1s` and `drops` are emptied; `next_order` goes through the same place. The test `wx_2_the_second_order_does_not_carry_the_dropped_sends_of_the_let_go_one` has a first order rejected once (1 dropped) and a second with 0.
   - (c) the line-wait code and its choice table are master's side. After the merge commit the source changes only in one comment and one comparison of a test.
2. **Byte gate: equal by the log, not compared by me.** The outputs are gone (`rm -rf` in the script), so there is no stored file to compare. What I checked: the script on srv is the committed one; it compares by `cmp`, cutting only the new column `dropped`; the row counts of the log are those of the references on four grids (`fills.tsv` 1 084 / 1 084 / 1 085 / 1 081 and `blow-orders.tsv` 2 541 of `line-flight`; 10 288 / 10 297 / 10 281 / 10 281 of `run/`); the references are older than the run; the binary 9759ef42 carries both the `wx` and the `dropped` columns; the unit used 39 minutes of processor time. By reading, a cell with `wx=1` takes the old way.
3. **The note: done.** `own print` in place of `tape_cap` in the three tables, «a ceiling, not money» with the five sums, the capped walk named missing; both halves of the gate with «after the money was read», the stale line gone; «The second try helps: not said» with +0.09 R (0.31), +0.27 (0.40), -0.09 (0.43); +32 $ [-559..528], and the table's own row +33 $ [-573..549] (equal to the committed table), drawdown 149 -> 277 $.
4. **After new-highs: no file conflict, does not compile**, section 1.

CI: GC and Quality are a success on 816133d43 (read by me).

RETURN t3/tk1125-next-extreme 816133d43fb020b0ba16d930e33f4e0e85cc1f45
