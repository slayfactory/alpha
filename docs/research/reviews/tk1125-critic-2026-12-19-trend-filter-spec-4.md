# TK-1125 critic, fourth reading: trend filter spec v4 (`kb/task/TK-1125/trend-filter/SPEC.md`, branch `t3/tk1125-trend-filter-rust` @ d8fd9e513, decision В-343) — 19.12.2026

Owner words: «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит» · «у нас конвенция скорости».

Read: the v3 → v4 diff of SPEC.md (`git diff 27335efb3 d8fd9e513`), the v4 lines it touches and their neighbours (§ 5, § 6, § 8, § 10, § 12, § 13, § 16), my third record (`t3/tk1125-trend-filter-spec-critic` @ fb6858708), and `src/wickwalk/blocknull.rs:400, 875 – 889` at d8fd9e513 for one fact (how R2 seeds its draws). The Rust of `regime*.rs` was not read: out of scope.

**Verdict: FIX** (4 text items; no rule, no cell, no walk changes). The four items of the third record are in the text in substance; the edits leave one stale sentence that contradicts the new § 5 (5), one conditional that the code already decides, one place where the new bar rule is not stated, and the item order unchanged. Nothing new looks ahead. A label, not a closure. If the next diff touches only these lines, the coordinator may register without a fifth reading.

Scope vs owner words: the spec still titrates his list (ten concepts, 94 cells, R3 / R3b as controls); v4 adds no concept, no cell, no walk: in scope. «на новые все штуки проверит»: the four new rules are checked below.
Speed first: n/a for this review (nothing ran). v4 changes no count: walks 1 568 + 160 + 160 + 64, ≈ 47 – 64 min on srv (модель, the spec's § 11); the per-cell permutation of item 1 is a re-indexing of the existing 500 draws, cost ≈ 0 (модель).
False positive: n/a — no result yet. Protocol-level: closed for R1 (`π_c` makes the best-of-94 bar strict again). Left open: R2's draws DO share the seed across cells (`blocknull.rs:879`: `seed = seed0 + d`, no cell in it; a block's start is a function of (seed, coin, j), `:400`), so two cells with similar block lists get near-identical re-placements in draw `d`; § 5 (2) says «if they share a seed» — a fork the code has already decided, and the best-of-10 text of the split (`SPEC.md:70`) still reads `z^A_c(d)` without `π_c` (items 2, 3).
False negative: n/a — no variants run. Protocol-level: none new.

## 1. The four items of the third record

| F | item | v4 | state |
|---|---|---|---|
| 1 | R1 max-bars from independent per-cell permutation; nested draws kept for `bar_p`, `b_M`, `z`, chance count | § 5 (2) `max_c z_c(π_c(d))`, seed in `CONSTS`, nested kept for the per-cell uses; § 16 | closed for best-of-94; best-of-10 not stated at § 5 split (`:70`) → item 3; R2 conditional → item 2 |
| 2 | one «size unmatched» rule | § 6 R2 (`:77`) and § 8 `a_M` (`:98`), `b_M` (`:99`): neither | closed |
| 3 | chance mean and p95 separately; no «lower bound» | § 5 (5): larger mean, separately larger p95, element-wise; R2 p95 narrower, nested R1 possibly wider | closed in § 5; § 12 (10) still says «a lower bound» (`:152`) → item 1 |
| 4 | R3b in § 8 / § 10 / § 13; short coin-parts; one «isolated»; order | § 8 `:102` «BOTH»; § 10 `:123`; § 13 `:161`; R3 `r3-short` (`:78`), R3b count printed (`:79`); § 5 (4) points to § 8 | closed except the order: § 12 still lists 10 before 9 (`:152 – 153`), § 16 claims it done → item 4 |

## 2. New defects introduced by the edits

* `:152` § 12 (10) keeps «The chance p95 of § 5 (5) is a lower bound of the true spread», now contradicting § 5 (5) («neither proven strict nor lenient»). Two registered readings of one number.
* § 5 (2) «R2's draws, if they share a seed across cells, get the same permutation»: an unregistered branch; `blocknull.rs:879` shows they share it. The bar must be fixed in text, not decided at run time.
* No new look-ahead: `π_c` re-pairs draws only; the R3b short-count is a print; the «size unmatched» rule only removes parts from counting.
* The R3b paragraph (`:79`) says «does not beat R3 OR R3b», § 8 (`:102`) «does not beat BOTH»: the same rule in two wordings (fails either → «vol-proxy»); consistent, no FIX.

## FIX (numbered; `file:line → change`)

1. `SPEC.md:152` → delete «The chance p95 of § 5 (5) is a lower bound of the true spread.» (or replace by «see § 5 (5): neither proven strict nor lenient»).
2. `SPEC.md:69 (2)` → replace «R2's draws, if they share a seed across cells, get the same permutation» by «R2's draws share the seed across cells (`blocknull`: seed = seed0 + draw), so the R2 max-bars use `π_c` too».
3. `SPEC.md:70` → the best-of-10 bar = p95 over `d` of `max over the ≤ 10 chosen cells of z^A_c(π_c(d))`, the same `π_c` as § 5 (2), for both controls; `:76` R1 paragraph → one clause: «the two max-bars of § 5 re-pair these draws by `π_c`».
4. `SPEC.md:152 – 153` → item 9 before item 10 (or renumber); § 16 item 4 then holds as written.

Cell count unchanged (94); walks unchanged; cost unchanged (≈ 47 – 64 min on srv, модель).

## Development (relay uncut)

* Works as designed: all twenty FIX items of three readings have a home in the text; every feature causal; pick-on-B / read-on-A and the two-control `z` fixed before the run.
* The remaining four are wording, cost 0; none changes a cell, a walk or a number.
* Next, by chance × cost: (1) items 1 – 4, then register without a fifth reading if the diff touches only these lines; (2) in `regimelabels`, one test that the R1 and R2 max-bars use `π_c` (e.g. two identical cells: the bar must equal the independent-cells bar, not the one-cell p95); (3) as before: E1 / E2 tests in `regime_tests.rs` before the run.
