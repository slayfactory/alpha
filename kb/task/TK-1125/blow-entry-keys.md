# TK-1125: stop from the average entry (`sr=a`) and the entry on a blow (`be` keys), Rust

Branch `t3/tk1125-blow-entry` (base `t3/tk1125-state-exit` @ c0c974c2f). Owner: «агрегируй банк гипотез. я пошел. не скупись на гипотезы и тесты» · «запрещено пользоваться пересидкой как взломом системы» · «500 одна лимитка» · «таймер мне совсем не нравится». No registered comparison, no new dollar result: code, tests, gates.

## Keys (all off by default)

| key | meaning |
|---|---|
| `sr=a` (with `ihs`, `sg`, `sp`) | stop level = size-weighted average entry of the open lots of the coin and side (weights = filled shares, `fc`) x (1 -/+ `ihs` %), read again at every fill; every lot whose exit order is not sent yet is walked again with it; refused with `hl=1` |
| `be=X` | entry on a blow: a move of X % or more within `bw` ms; 0 = off |
| `bw` `bd` `bl` `bo` | window (1000), delay (300), life (5000) ms; offset % beyond the extreme (0) |
| `b2` | second order this % beyond the first, live 100 ms after the first fill, until the first lot's exit order is sent |
| `bq` | quiet ms after a blow of the coin and side (60000) |
| `bb=Z` | bounce form instead of the delay (refused with a non-default `bd`): live 50 ms after the first print Z % back from the running extreme; `bl` counts from the blow |
| `ba=1` | the blow entry alone; `ba=0` = beside the ladder |

Definition and code: `src/wickentry/blow.rs`. Read by `retune run` only (`wickentry run` answers status 6). Refused: `be` with `fc` / `fs` / `cb` / `nlo` / `nhi` (not built for the blow order); `b*` keys without `be`.

## As coded (decisions a reader must know)

- **Output**: blow lots are in `fills.tsv` with `rung` = **100** (first order) / **101** (second); a ladder rung is below 100.
- **Separate positions**: the blow lots have their own ledger (average stop, state handover, cap, one-price rule) and their own `np=1` netting. `positions.tsv` / margin group lots by coin and side as before.
- **Coin choice**: the selector (wicks of the arm window + hour rank `topn`) at the second of the blow print. The range gate `rg` and the approach-share gate filter rungs, not coins, and are not applied.
- **Refusals that remove a blow order** (engine's own, counted in `drops`): one-price rule, same-side cap (`cap_n` of the base). The target guard and the share gate do not apply.
- **Each lot keeps its own rule P**: with `b2`, the second lot's exit is its own, the first's is not restarted (the scan restarts the position's exit at the second fill).
- **`sr=a` at the fill**: the fill print itself can trigger (order sent at once, `ml` / `mt` as for any stop).

## Gates

(filled below)

## State / Next (context handoff)

Code `97ba1bde5` pushed. Next: CI green on the head; binary `CHECK_HOST=srv BIN_OUT=/data/tk1125/blow-entry/bin/new tools/vps-check.sh <tree> binrel`; gate cells and script in `/data/tk1125/blow-entry/` (`mk.py`, `run.sh`: a = Equiv against `state-exit/bin/new`, b/c = 12 blow cells, phase 0, all coins); then pair `out-gate/fills.tsv` (rung 100 / 101) with `top-loss/a1-ref-sleep-stop.tsv`, `a1-ref-avg-stop.tsv`, `critic-bank/q6.pkl`; mutation checks of the tapes; numbers into this card.
