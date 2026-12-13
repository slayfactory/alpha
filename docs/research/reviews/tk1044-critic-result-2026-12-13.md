# TK-1044 critic — RESULT of PS-1386 (L-953), 13.12.2026

Verdict: **FIX** (reading only). The measurement holds: the run follows PS-1386, the per-cell labels stand, no rerun needed. The card's prose and L-953 put three cells in the wrong place: BT1 «halves the stops», C4's DD «not confirmed by the engine», and «post-hoc overstates the skip cost». Ten FIX lines are at the end. Material: `kb/task/TK-1044.md` @ `0d9455770`, `r2_cells.md`, `r3_bt.md`, `g4_xk.md`, the verifier record, the engine outputs on srv (`/data/tk1044/p/bt2/run`, `/data/tk1044/p/xk2/run`, read with `lib.rows`), `src/breakout/tick/{xe.rs,entry.rs,run.rs,settle.rs}`.

Owner words (verbatim): В-301 «остальное в целом делай прикольное» (H-381 / H-382, H-389, H-394 as the entry trigger); В-299 «меня слабо интересуют метрики авг меня интересуют устойчивость стратегии и помесячные метрики».

## 1. Run vs PS-1386

- The cells, cuts (sha256 committed before any join), nulls, labels and headline set are as registered. BT-D2 and the neighbour cells run only for a cell that reaches «partial» (protocol `:105`, `:123`). None reached it, so not running them follows the protocol and is not a deviation; no label depends on them.
- Deviations (1)–(5) of the card are technical and named. One more, minor: 7 BT1 fires are dropped by `t2 < ms` (`run.rs:842`, `xe[1]`; the base fill came later than the burst print). 7 of 458 rows, direction unknown, changes nothing.
- The chron check 24 vs 22 (TK-1048 links) is a merge matter for the coordinator, not this record.

## 2. `xea` late entry — stop, fill side, fee (checked in code and in the outputs)

| item | what the run does | evidence | holds? |
|---|---|---|---|
| stop | own 2,5 % from the BT entry | the cells carry no `sw*` key (`run44.sh` guard, `cells_bt.txt`); BT1 stop costs −62,87 / 23 = −2,73 % vs −2,66 on the comparator (full stake, 2,5 % + fees + slip from the later fill) | yes |
| fill side | short = the first seller-aggressor print at or after arrival, within 1 s | `xe.rs` `fill_next` (`bm == short`) | yes |
| fee | taker on the entry, the same as the base | `run.rs:541` `maker = mk > 0 \|\| e1t != 0` = false for these lines → `settle_tick(.., !maker)` taker; measured Σ Δ fees bt0 − cmp_e20 = −0,02 % | yes. **But the protocol's premise «BT pays taker 3,5 against the base's maker 1,4» (`protocol-draft.md:171`, `:183`; card `:141`) is false: the base entry is a taker too.** |
| base fill | taker at the LAST seller print ≤ arrival (window `ent_w`) | `entry.rs:186-221` (`entry_at` → `tape_last_side`) | — |

**The +4,71 bps of BT0 over the comparator is not «BT optimism».** Both lines are market sells. They differ only in the print used as a proxy for the bid at arrival: the base takes the last seller print before arrival (often the bottom of the trigger sweep), BT takes the first seller print after it (the book after it refills). Neither proxy is checked against a book, so which one is closer to a real fill is unknown. It is a fill uncertainty of about ±1,1 pp a month on every П-42 money line (615 × 4,71 bps), not a bias of BT alone. The fair BT figure is BT1 − BT0 (same fill): −17,33 bps, −3,16 pp a month. The card says the same in `:98`, but its reason («a market sell would hit the bid and pay the spread») applies to the base just as much.

**Stale-fill sign.** Σ (TK-951 fill − `fill_next`) = −1,74 pp a month: the TK-951 worse-of fill would make BT1 1,74 pp a month WORSE. The card `:104` says it «would gain +1,74» — wrong sign. As written, the fill-sensitive rule is a one-sided guard against a false plus, and it holds. The other way is open: under the TK-951 fill BT1's Δ is ≈ −2,68, below the null p5 (−1,07) if the null does not move. So the minus side of the label depends on the fill. No decision changes, because nothing is adopted.

## 3. C4: DD 4,9 vs 7,69 — which is right

**4,91 % is the DD of the rule; 7,69 % belongs to another object.** C4 says: last 3 closed trades all ≤ 0 → do not enter. `xk` skipped a fixed list of 54 base setups, and the freed slots took 26 other setups. My count (srv, base-path state from the 615): **26 of 26 refills enter while the state is ON** (25 of 26 by the engine's own path). The rule would skip them too. Engine line without them: 561 trades, NET +47,74 %, DD 4,91 %, trough 10.10.2025. That is identical to the post-hoc line, with 0 other trades changed. The refills are +3,47 % with 1 stop (−2,59), and they put the DD back.

The DD trim is **one episode**:
- DD 2025: 7,98 → 4,91 %. DD 2026: 4,65 → 4,72 %.
- Of the 54 trades in the set, 19 fall in Sep–Oct 2025 (−1,90 %) and 32 in 2026 (+5,52 %).
- The random same-count null gives DD p5 4,8 (P 0,05) in a family of 59.

C4's Δ label stays **not distinguishable**. The DD reading is «seen only, one episode in the Aug–Oct 2025 losing regime», not «not confirmed by the engine» (that framing would be a false−).

The same check on the other `xk` cells:

| cell | refills n · % · stops | refills in the stop-state ON | rule's engine line |
|---|---|---|---|
| C1 | 40 · +9,60 · 2 | 40 of 40 | = post-hoc: NET +40,26, −0,64 pp, DD 8,44 |
| C2 | 20 · +7,63 · 0 | 20 of 20, Q not scored | between −0,17 (+2,98 pp) and +0,31 (+3,46) |
| A1 | 62 · +13,70 · 2 | grade not scored | between −1,12 and −0,26 |
| B1 | 85 · +18,46 · 3 | grade not scored | between −1,51 and −0,35 |

So «post-hoc overstates the skip cost 2–5×» (card `:92`, Next 5, L-953) is **wrong for C1 / C4** and **unproven for A1 / B1 / C2**: the engine kept setups that the same rule might skip. C2's «+3,46, 15 of 16 months, Sharpe 3,65» (`:93`, `:156`) is an upper bound.

## 4. BT1 — the sum opened (vs the comparator without `e2`, the fair Δ line; Σ % of the deposit, 16 months)

| class | cmp_e20 | BT1 | Δ |
|---|---|---|---|
| stops | 42 · −111,89 | 23 · −62,87 | +49,02 |
| small minuses | 201 · −23,47 | 163 · −57,02 | −33,55 |
| wins | 372 · +192,14 | 266 · +161,61 | −30,53 |
| NET | +56,82 | +41,76 | −15,06 = −0,94 pp a month |

Against the traded base `x_e25_cn` the stop money barely moves: 42 · −65,31 → 23 · −62,87 (+2,44 % over 16 months = +0,15 pp a month). `e2` already halves the base's stop cost (−1,55 per stop vs −2,73). **«Stops 42 → 23» is a count, not money, against what we trade.**

**Where the 19 avoided stops come from (setup by setup, cmp → BT1):**

| cmp class → BT1 | n | cmp % | BT1 % | Δ |
|---|---|---|---|---|
| stop → no fire | 18 | −46,45 | 0 | +46,45 |
| stop → stop | 23 | −62,61 | −62,87 | −0,26 |
| stop → win | 1 | −2,83 | +0,12 | +2,95 |
| win → no fire | 74 | +31,54 | 0 | −31,54 |
| win → win | 225 | +143,72 | +146,82 | +3,10 |
| **win → small minus** | **73** | +16,88 | −38,61 | **−55,49** |
| small → no fire | 71 | −6,83 | 0 | +6,83 |
| small → win | 40 | −5,14 | +14,67 | +19,81 |
| small → small | 90 | −11,50 | −18,41 | −6,91 |

- **The late entry saves no stop.** 23 of 23 stops that fire stay stops at the same money. Every stop avoided is a setup with **no seller burst in 60 s**: 163 setups (26,5 % of the trades) hold 18 of the 42 stops (11,0 % vs 6,8 %, 1,6×), Σ −21,74 % in cmp. Against a random removal of 163 (−15,06) the no-fire set is worth +36,8 % = +2,30 pp a month. But it is chosen by the first minute AFTER D, which is the first minute of the outcome, so it cannot be a skip at D. Only 50 of the 163 exit within 60 s; 113 are still open at D + 60 s.
- **The price of the trigger** is the fired set, −36,80 %: 73 small wins become small minuses on a 17 bps worse sell, and 74 wins never fire. Long wins are not the cost: of cmp's top 10 wins BT1 keeps 6 whole and cuts 4 (2,97 → 0,53; 2,22 → 1,40; 2,17 → 1,57; 2,13 → 1,50).
- **By quarter** (stops n · % | small minuses % | wins % | NET; cmp → BT1):

| quarter | stops | small minuses | wins | NET Δ |
|---|---|---|---|---|
| Q3-25 | 9 · −23,04 → 5 · −12,40 | −2,43 → −5,84 | +16,75 → +11,42 | +1,9 |
| Q4-25 | 11 · −28,42 → 4 · −10,05 | −7,54 → −18,58 | +57,57 → +54,27 | +4,0 |
| Q1-26 | 7 · −18,49 → 4 · −10,65 | −3,01 → −9,62 | +33,17 → +24,55 | −7,4 |
| Q2-26 | 9 · −26,56 → 7 · −21,97 | −4,24 → −9,70 | +46,62 → +37,35 | −10,1 |
| Q3-26 | 5 · −12,77 → 3 · −7,80 | −4,07 → −8,47 | +27,32 → +24,36 | −2,4 |
| Q4-26 | 1 · −2,61 → 0 | −2,17 → −4,80 | +10,71 → +9,67 | −1,1 |

  Stop money saved: 2025 +29,0, 2026 +20,1. The small-minus and win cost runs every quarter. The year split (+1,19 / −1,91) is where the stops were (the 2025 Aug–Oct losing regime), not a change in the trigger.

## 5. Push the other way — could the trigger work with another fill?

- **Maker at the level after the burst:** a resting sell at the base price fills only on a retrace to the level. That is adverse selection toward the stop on a short; it would not fill on the 225 win → win setups that run. Measured analogue: TK-1036's retest re-sell family (pays on seen data; A8 L1 reversed on 27 unseen days). The variant belongs there as «burst seen + retest → maker re-sell», not as a new line.
- **The trigger as a hold condition (the push that the counts support):** keep the base entry at D (no 17 bps cost) and exit at market at D + N s if no seller burst ≥ the B2 cut has come by then. This is a different question with a smaller ceiling than +2,30: the 113 still-open no-fire trades exit at their D + 60 s price, not at zero. Exit-side, with V11 «На замедлении ленты» (TK-1045's side).

## 6. Labels — two axes (RULEBOOK §4)

All cells are «unclear» (no unseen day). Per-cell labels as in the card: agree.

| claim | the cell it claims | my placement |
|---|---|---|
| BT1 «halves the stops», «the stop side works» | TP-like (part works) | **FP framing**: the trigger entry cuts 0 stops; the no-fire set does, and it is outcome-window selection |
| C4 «DD gain not confirmed by the engine» | TN-like | **FN framing**: the engine line of the rule = post-hoc (DD 4,91); still one episode, seen only → unclear |
| «post-hoc overstates the skip cost 2–5×» | TP for the engine reading | **FP** for C1 / C4, unclear for A1 / B1 / C2 |
| A1 / B1 «the weak third is not where the stops are» | measured description | holds (5 and 8 of 42 stops; 0,44× / 0,63×) |
| BT0 «fill optimism» | — | unclear in direction: both lines are taker, two bid proxies differ by 4,71 bps |

## Development (relay uncut)

What works and why: the reading machinery (G0 615 / 615, frozen cuts, the family null, BT1 − BT0 on the same fill) and one real stop-enriched set: **«no seller burst within 60 s after the signal»**. It holds 18 of the 42 stops at 1,6× their share, and it costs the late entry nothing when used as an exit. C4 and C1 as pause rules have engine lines equal to post-hoc, so the cheap stored-row reading is valid for state rules.

Next variants, cheapest first:
1. **H-394 as a hold / exit check:** base entry at D unchanged, market exit at D + N s if no burst ≥ the B2 cut (N = 60 as registered; 10 / 30 as neighbours). Rows via the existing `xx` key (TK-951), one engine pass, no Rust. Control: the price-only twin «exit at D + N s if price is not below entry». Own prereg, seen only, the TK-1045 exit row.
2. **The burst as an add-on, not the entry:** keep the base lot at D, add a second lot on the burst print (the existing external second entry `x2`, TK-953). The base fill is kept, size grows only on confirmation; leverage if the stake exceeds the deposit (owner question for that part only).
3. **Skip cells in the engine done right:** score A / B / Q for the refill setups (cuts frozen; computable at D for any setup), add the weak ones to `xk`, rerun to a fixed point (2–3 passes) → the true A1 / B1 / C2 lines, then a slot-aware null.
4. **C4 / C1 as pause rules on forward days** (L = 2 / 4 neighbours); the DD trim is the Aug–Oct 2025 episode only.
5. **Fill model, rigid measurement for every П-42 line:** where the 4,71 bps comes from — the per-row distribution (a few sweep rows or broad), then a book check if a bid / ask record exists for these coins and months. Worth about ±1,1 pp a month on the base itself.
6. A for fresh coins (17 % of 2025 is blind) and Q without its coin-size part (r 0,81 with vol30).

Outsiders kept alive: retest after the burst as a maker re-sell (TK-1036 row); the ×1,5-after-stop-cluster lead (+0,32 vs p95 +0,37 replayed; leverage = owner question); «a stop in the last 24 h» state; IM-R01 day-drawdown stop; the grade pyramid C … AAA; tape death at the level (H-385); BT2's DD 7,4 % at 160 trades (too few to read, alive); ML on all candidate events.

## FIX list (file:line → change)

1. `kb/task/TK-1044.md:3` (title) «the BT1 trigger as a stop-cutter» → «the no-burst-in-60-s set holds 18 of 42 stops (an exit-side lead); the late entry itself cuts no stop».
2. `kb/task/TK-1044.md:89` item 2 → the transition table of §4: the 19 avoided stops are all no-fire setups; 23 of 23 fired stops stay stops (−62,61 → −62,87); the cost is 73 wins → small minuses (−55,49) and 74 wins not fired (−31,54).
3. `kb/task/TK-1044.md:91` item 4 → «C4's DD trim is reproduced by the engine once the rule also skips the 26 refills (26 of 26 enter in the ON state): 561 trades, NET +47,74, DD 4,91 = post-hoc; 7,69 % is a list-skip with refills during the streak; one episode (DD 2025 7,98 → 4,91, 2026 4,65 → 4,72)».
4. `kb/task/TK-1044.md:92` item 5 → «engine list-skip vs post-hoc»: C1 / C4 refills all in ON (40 / 26) → the rule's line = post-hoc; A1 / B1 / C2 refills (62 / 85 / 20) unscored → the engine line is an upper bound, an interval [post-hoc, engine].
5. `kb/task/TK-1044.md:93` and `:156` → C2 +3,46 is an upper bound (20 refills +7,63 %, all in ON, Q not scored); its floor is +2,98.
6. `kb/task/TK-1044.md:98` → the base is a taker entry too (`entry.rs:186-221` last seller print ≤ arrival; `run.rs:541`; Δ fees −0,02 %): the 4,71 bps lies between two bid proxies, direction unchecked; «optimism» → «fill uncertainty of every line, ±≈1,1 pp a month».
7. `kb/task/TK-1044.md:104` → the sign: the TK-951 fill would COST BT1 1,74 pp a month; under it Δ ≈ −2,68 (below null p5 if the null holds); the plus guard holds, the minus side is fill-dependent.
8. `kb/task/TK-1044.md:141`, `kb/task/TK-1044/protocol-draft.md:171`, `:183` «taker fee 3,5 against 1,4» → «the base already enters as a taker; measured Δ fees −0,02 %» (a note, the prereg text stays; amend in the Chronicle).
9. `kb/task/TK-1044.md:150`, `:152` (Next 5, 7) → as FIX 3 / 4, and «BT1's stop halving … is the part that works» → «the no-fire set is the part that works, usable only as an exit at D + N s (development 1)».
10. Chronicle L-953 → an amendment entry (`chron.py add`) carrying FIX 2, 3, 4, 6. Its text says «the base limit fill», «halves the stops», «the engine confirm gives DD 7,69 %», «post-hoc overstates the skip cost».
