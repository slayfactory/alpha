# TK-1125 wick-only v3, lever 1: the exit decided by the price's return reaction (17.12.2026)

**Result (seen data, a description, not a registered trial; label: direction).** No return-reaction exit beats the v2 exit (a maker limit at the live Kalman centre, no clock) per coin: the best of seven on counts, the tape rule `p`, is above it on 14 of 66 coins and below on 23 (sign test p 0.094); in the last two months 1 of 25 above, 8 below. Literally, «beats on more coins than the shuffle p95» holds against null A (random fills, each cut at a random time of its hold) for 3 of 7 rules on all data (`s75` 6 against p95 4, `s90` 7 against 5, `p` 14 against 9) and for none in the last two months (2 against 2, 2 against 3, 1 against 3). Against null B (the rule's own cut fills, random time) `s75` and `s90` fail (881 and 661 of 1 000 draws reach their count); only `p` clears both. Null A lowers the bar: a random time can fall BEFORE the bounce, where no reaction rule can fire (every rule is unarmed until the price is above the entry limit), so null A cuts at moments the rules cannot, and every rule is below rule a on more coins than it is above; the sign test against rule a is the plain bar.

Multiple testing: seven rules on one headline row (g75 / g90 added post hoc), two nulls, two periods; at p95 about 0.35 of seven rules clear a null by chance, 3 cleared null A (`s75` and `s90` are nested cuts of one stall, close to one look), one clears null B (`p`) and it does not repeat in the last two months (1 above against null p95 3) — one rule of seven looks, uncorrected, in one sample: a direction, not a finding.

Owner words: «… можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться нупример реакцией может быть повторяющийся объём или скорость ленты или затухание … важно адаптироваться к ним в моменте на монете свои рисунки» · «короче. нужно четкое обоснование для таймаута. он не может просто так быть».
Thesis (brief): an exit decided by the price's return reaction beats the v2 live-Kalman exit per coin on more coins than the shuffle p95.

## What was run

Base: branch `t3/tk1125-wick-only-live-target` @ 39b28f80a (v2 machinery); bars: `docs/research/reviews/tk1125-critic-2026-12-17-wick-v2.md` (bars (i)–(iii) and Next 1). Same frozen windows, selector, 11 rows of the block of rule a, live Kalman centre, 500 $ a position, maker 1.4 / taker 3.5 bps, 4 ms order delay, seen days 2025-12-12 … 2026-11-13: 5 713 windows, 103 coins, **6 768 fills of the 11 rows; rule a of this run reproduces the stored v2 fills of the same rows exactly** (6 768 matched, only-in-one 0, max net difference 2.3e-13 bps, max exit-time difference 0 ms: `reconcile.csv`). Headline row = v2's headline (ladder A 40 / 55 / 80 sigma, 1-s range ≥ 1.5 sigma): 830 fills on 66 coins; all 830 reach the centre under rule a (hold p50 147 s, p90 378 s, p99 787 s).

**Same fills for every rule.** The kernel (`wick_kernel4.py`) scans the next fill of a rung after RULE A's exit, so every reaction rule is run on exactly the fills of rule a: a paired comparison, no re-fill after a cut (the mix of exit and entry that blurred v2's b75 is gone; the cost: a freed rung is not re-used, not simulated).

**No clock, 4 ms.** A reaction rule is decided at the START of a grid second after the fill's own second, from the prints BEFORE that second only; the taker order arrives 4 ms later and fills at the first print at or after (tests: a new best printed at the decision instant is not seen; a print through the resting target wins over a rule that fires on the same print). Armed only after the price has made a best above the entry limit (the stops of the card's item 3 lost their money in the first second after the fill). Seven rules (`rules.csv`, each reason written before the run):

| rule | the reaction | size / reference | coin-own? |
|---|---|---|---|
| a | none: the v2 exit, the reference | — | — |
| s75, s90 | stall: no new best price for X | X = p75 / p90 of the longest pause between two new bests of the coin's earlier fills of the same row that reached the centre (≥ 5, else no rule) | yes |
| t8, t20 | trail from the best price | 8 / 20 live sigma (pooled p50 / p75 of the 10-s range at the extreme of earlier bursts, v2 stage `stats`, no money) | no |
| g75, g90 | trail from the best price | the coin's own p75 / p90 of the largest give-back (live sigma) of its earlier fills that reached the centre (≥ 5, else no rule) | yes |
| p | tape speed back at its pre-burst level | prints in the last 10 s ≤ the median of that count over the 1 800 s that ended 1 800 s before the fill | the fill's own |

g75 / g90 were added after the first run (5 rules) showed t8 / t20 losing: a post-hoc variant, counted: **7 rules on one headline row** (the counts of the five first rules are identical in both runs). The coin-own measures use only fills closed before the window start (walk-forward) and only fills that reached the centre (winners): by construction about 25 % / 10 % of the winners lie beyond the p75 / p90.

**Bars (critic record).** (iii) against rule a on the same fills: coins above / below / equal, the plain sign test, and two shuffle nulls of 1 000 draws; (ii) against the base's deep fills (≥ 38 sigma) on the same episodes — rule a itself reproduces the critic's 25 of 66; (i) the row up on its own coin. Null A (random cut): for each coin k random fills of the coin's headline fills, k = the number the rule cut there, each cut at a random time uniform over the fill's own holding time (a taker, 4 ms), the rest as rule a. Null B (same fills, random time): the fills the rule actually cut, each at a random time of its holding time. Null A asks whether the rule's choice of fills AND time beats random cuts; null B whether its cut TIME beats a random time on the same fills. Both nulls keep the coin's own fills in every draw (a draw only moves which of them is cut and when), so no draw can be empty: the empty-draw-counts-as-a-beat flaw the verifier found in the v2 null (a coin whose base lost money, a draw that fills nothing) cannot arise (`test_null_has_no_empty_draw_every_draw_carries_the_coin_fills`). Last two months = fills from 14.09.2026 (25 coins, 225 fills). No pooled sum is used anywhere: counts of coins only.

## Counts of coins (headline row)

### all: 66 coins with a headline fill, 830 fills

| rule | coins with a cut | cuts (fills) | above rule a / below / equal | sign test, p(at most this many above) | random-cut null of 'above', p5 / p50 / p95 (draws with at least this) | same fills, random time: p5 / p50 / p95 (draws with at least this) | coins above their own null p95 | coins up (rule a: 51) ; null p95 | above the base's deep fills (rule a: 25) ; null p95 |
|---|---|---|---|---|---|---|---|---|---|
| s75 | 20 | 139 | 6 / 14 / 46 | 0.058 | 0 / 2 / 4 (4) | 5 / 7 / 10 (881) | 6 | 50 ; 51 | 26 ; 24 |
| s90 | 16 | 72 | 7 / 9 / 50 | 0.402 | 0 / 2 / 5 (2) | 5 / 7 / 9 (661) | 5 | 51 ; 52 | 27 ; 26 |
| t8 | 63 | 752 | 14 / 49 / 3 | 0.000 | 7 / 11 / 14 (109) | 8 / 12 / 15 (184) | 11 | 42 ; 44 | 17 ; 21 |
| t20 | 56 | 519 | 9 / 47 / 10 | 0.000 | 6 / 9 / 13 (643) | 10 / 13 / 16 (987) | 7 | 38 ; 47 | 18 ; 22 |
| g75 | 18 | 140 | 3 / 15 / 48 | 0.004 | 0 / 2 / 4 (307) | 2 / 4 / 5 (926) | 3 | 49 ; 51 | 23 ; 25 |
| g90 | 17 | 82 | 4 / 13 / 49 | 0.025 | 0 / 2 / 4 (181) | 2 / 4 / 6 (744) | 3 | 50 ; 51 | 25 ; 26 |
| p | 37 | 136 | 14 / 23 / 29 | 0.094 | 3 / 6 / 9 (0) | 5 / 8 / 10 (0) | 11 | 52 ; 51 | 27 ; 26 |

| rule | cut fills | share of the fills | hold to the cut p50 / p90, s | cut vs rule a, fill by fill: better / worse | cuts on fills rule a would have won | cuts on fills rule a would have lost |
|---|---|---|---|---|---|---|
| s75 | 139 | 16.7% | 164 / 315 | 50 / 89 | 39 | 100 |
| s90 | 72 | 8.7% | 270 / 414 | 29 / 43 | 12 | 60 |
| t8 | 752 | 90.6% | 3 / 27 | 195 / 557 | 527 | 225 |
| t20 | 519 | 62.5% | 7 / 74 | 132 / 387 | 309 | 210 |
| g75 | 140 | 16.9% | 15 / 110 | 37 / 103 | 67 | 73 |
| g90 | 82 | 9.9% | 19 / 80 | 21 / 61 | 42 | 40 |
| p | 136 | 16.4% | 96 / 201 | 52 / 84 | 91 | 45 |

### last-2-months: 25 coins with a headline fill, 225 fills

| rule | coins with a cut | cuts (fills) | above rule a / below / equal | sign test, p(at most this many above) | random-cut null of 'above', p5 / p50 / p95 (draws with at least this) | same fills, random time: p5 / p50 / p95 (draws with at least this) | coins above their own null p95 | coins up (rule a: 18) ; null p95 | above the base's deep fills (rule a: 11) ; null p95 |
|---|---|---|---|---|---|---|---|---|---|
| s75 | 8 | 46 | 2 / 6 / 17 | 0.145 | 0 / 1 / 2 (310) | 2 / 3 / 5 (956) | 2 | 18 ; 19 | 12 ; 11 |
| s90 | 7 | 24 | 2 / 5 / 18 | 0.227 | 0 / 1 / 3 (366) | 3 / 4 / 5 (999) | 2 | 18 ; 19 | 12 ; 11 |
| t8 | 21 | 203 | 4 / 17 / 4 | 0.004 | 1 / 3 / 6 (474) | 1 / 3 / 6 (495) | 3 | 14 ; 17 | 7 ; 9 |
| t20 | 19 | 148 | 2 / 17 / 6 | 0.000 | 1 / 3 / 5 (863) | 2 / 3 / 5 (974) | 2 | 15 ; 18 | 7 ; 9 |
| g75 | 7 | 58 | 1 / 6 / 18 | 0.062 | 0 / 1 / 2 (509) | 1 / 1 / 1 (978) | 1 | 17 ; 18 | 10 ; 11 |
| g90 | 6 | 33 | 1 / 5 / 19 | 0.109 | 0 / 1 / 2 (601) | 1 / 1 / 2 (987) | 1 | 17 ; 19 | 10 ; 11 |
| p | 9 | 30 | 1 / 8 / 16 | 0.020 | 0 / 1 / 3 (815) | 0 / 1 / 3 (865) | 0 | 17 ; 18 | 10 ; 11 |

| rule | cut fills | share of the fills | hold to the cut p50 / p90, s | cut vs rule a, fill by fill: better / worse | cuts on fills rule a would have won | cuts on fills rule a would have lost |
|---|---|---|---|---|---|---|
| s75 | 46 | 20.4% | 215 / 298 | 17 / 29 | 7 | 39 |
| s90 | 24 | 10.7% | 300 / 414 | 12 / 12 | 2 | 22 |
| t8 | 203 | 90.2% | 3 / 24 | 52 / 151 | 137 | 66 |
| t20 | 148 | 65.8% | 10 / 75 | 31 / 117 | 88 | 60 |
| g75 | 58 | 25.8% | 20 / 76 | 14 / 44 | 31 | 27 |
| g90 | 33 | 14.7% | 29 / 141 | 5 / 28 | 18 | 15 |
| p | 30 | 13.3% | 97 / 230 | 6 / 24 | 18 | 12 |


Column «coins up» = the row's own coin total above zero; «above the base's deep fills» = the row's $ on the coin above the base's fills of ≥ 38 sigma on the same episodes (rule a: 25 of 66, 11 of 25); nulls A for these two columns.

## Reading

**Best working variant first: the tape rule `p`.** It is the only rule above BOTH nulls on all data: above rule a on 14 coins against null A p95 9 and null B p95 10 (0 of 1 000 draws reach 14 in either), 11 coins above their own null p95 (chance ≈ 2 of 37). It cuts 136 fills (16 %) at a median 96 s of a 147 s median hold. But it does not win against holding: of the 136 cuts 91 fall on fills rule a would have won and 45 on fills it would have lost; per coin 14 above, 23 below, 29 unchanged (sign p 0.094 against it); in the last two months 1 above, 8 below (sign p 0.020 against it).

**The one caveat that changes the decision:** against holding to the live centre every rule is below on more coins than above, on all data and in the last two months (above / below: s75 6 / 14, s90 7 / 9, t8 14 / 49, t20 9 / 47, g75 3 / 15, g90 4 / 13, p 14 / 23; last two months 2 / 6, 2 / 5, 4 / 17, 2 / 17, 1 / 6, 1 / 5, 1 / 8). The same sign holds on the other ten rows of the block on all data (`rows-by-rule-all.csv`: in none of the 11 rows does any rule have more coins above than below; one tie, s90 row 8, 4 / 4; for `p` the median over 11 rows is 11 above, 23 below, s90 6 / 8). In the last two months only s90 is above on more coins in 4 of 11 rows (3 against 1–2 coins, rows of 16–20 coins). No rule is a replacement for the v2 exit; none gives a measured reason to cut.

**What part works, and why.**
- The stall rules flag the failing returns. `s90` cuts 72 fills: 60 are fills rule a would lose, 12 would win; `s75` cuts 139: 100 / 39. Of the 75 fills that lose more than 20 $ under rule a, `s75` cuts 42, `s90` 29, `g75` 34; the tape rule only 8. Mechanism: a return that pauses longer than 90 % of the coin's own earlier winners ever paused is a loser in 5 of 6 cases.
- That is selection, not timing: null A (random fills) is cleared by s75 / s90 (6 / 7 coins above against p95 4 / 5; 4 and 2 of 1 000 draws), null B (same fills, random time) is not (881 and 661 of 1 000 draws reach their count). The stall knows WHICH fills fail; the moment of its cut is no better than a random moment of the hold.
- It is a thin result: the stall rules act on 20 / 16 of 66 coins (X is set in 2 724 of 5 713 windows, 48 %, and on 38 of 103 coins: p10 / p50 / p90 of X75 = 83 / 212 / 374 s, X90 p50 349 s); `s90` changes 16 coins: 7 above, 9 below, led by ESPORTS (+194 $ on that coin), LAB (+186 $), AIN (+97 $), UAI (+95 $) above and AKE (−119 $), AGT (−44 $) below; in the last two months 2 above, 5 below.
- The cuts that hit winners (17 % of s90's, 28 % of s75's) cost the taker fee and the part of the way left to the centre: a stall cut is a taker at 3.5 bps against the resting maker at 1.4 bps, so even the 83 %-right s90 flag does not win per coin (7 coins above, 9 below).

**Why the trails lose.** t8 cuts 91 % of the fills (median 3 s after the fill), t20 63 %: 8 and 20 sigma are the size of a burst's own noise, the returns are 40–80 sigma long, so the trail fires on the bounce itself (t8: 527 of its 752 cuts fall on fills rule a would have won, 225 on fills it would have lost; above rule a on 14 coins, below on 49). The coin-own size (g75 / g90, median 53 / 82 sigma) cuts fewer (17 / 10 % of the fills) but about half of its cuts are winners (g75: 67 of 140 cuts; above rule a on 3 coins, below on 15): winners give back as much as losers do before they return.

**No pooled dollars.** The reading rests on counts of coins; a sum over coins hides which coins carry it (`per-coin.csv` has the dollars of each coin). The stall rules cut more fills rule a loses than fills it wins (60 / 12 and 100 / 39), yet per coin they are not above rule a (7 / 9 and 6 / 14, sign test p 0.40 and 0.058 against).

## What to try next (not run)

1. Keep the maker fee: on a stall or a tape fade re-peg the RESTING limit to the best price (a maker exit short of the centre) instead of a taker cut: the 83 %-correct stall flag then costs no 2.1 bps and no market order, and the cut winners lose only the part of the way left. Count against rule a on the same fills, by coin.
2. Two reactions that agree (stall AND tape back at the pre-burst level) as the flag, to drop the false cuts on winners; the stall as a flag for the deep rungs only.
3. The tape in volume (`nv`) and a reference that is not a lagged median (the window's own pre-burst hour): one more variant each, counted.

## Not checked

- Re-fills after a cut (the rung is freed by an early exit): not simulated, fills are the v2 fills.
- Null A and B cut at a time uniform over the hold; the hold is long-tailed (p99 787 s against a median 147 s), so a random cut lands mid-hold; a null that matches the rule's own cut-time distribution was not run.
- The `armed` rule (best above the entry limit) and the tape reference (median over 1 800 … 3 600 s before the fill) are one choice each; nothing about them was varied. A fill that never gets above its entry limit is never touched by any rule (the tail that does not bounce).
- The coin-own X and give-back are measured on winners only (survivors); fills still open at the window start are not used.
- The live sigma, the Kalman centre, the frozen variant and the selector are v2's, not re-audited here (reconcile exact on the stored fills).
- Seen data only; no registered protocol, no engine run, no Chronicle entry; the critic has not seen this record.

## Files

`run.log`, `agg.log` (run 341 s on 8 shards on srv under load 15–20 from other children, agg 7 s; v2: 199 s idle with fewer rules and no null) · `rules.csv` · `reconcile.csv` · `counts-all.csv`, `counts-last-2-months.csv` (the table above, all columns) · `cut-effects-*.csv` · `per-coin.csv`, `per-coin-last-2-months.csv` (per coin: fills, $ of rule a, per rule cuts, $, difference, null A p5 / p50 / p95, null B) · `rows-by-rule-*.csv` (the 11 rows × 7 rules, counts) · `stall-coverage.csv` · `fills.csv.gz` (6 768 fills, one row per fill, the exit of every rule in columns `t_out_/p_out_/how_/net_/usd_<rule>`; how 7 stall, 8 trail, 9 tape) · `windows.csv.gz` · `tables.md`.
Code: `tools/p42/tk1125/wick_kernel4.py` (kernel), `wick_v3.py` (run), `wick_v3_agg.py` (tables, nulls), `test_wick_v3.py` (19 tests on srv), `run_wick_v3.sh`. Rerun: `STAGE=all OUT=<dir> bash run_wick_v3.sh` on srv (code copy `/data/tk1125/code-wo3`, run `/data/tk1125/wick-v3-exit-return`).
