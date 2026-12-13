# TK-1044 — verifier record (landing: result PS-1386 → L-953 + L-955), 13.12.2026

Branch `worktree-agent-ae7b6d8329116ee9b`, head `ccaa7604f`. Material: `git diff master...ccaa7604f` (43 files, +9307 / −6), `git diff 4a691ab0c ccaa7604f -- kb/task/TK-1044.md` (the FIX commit), `docs/research/reviews/tk1044-critic-result-2026-12-13.md` (FIX list 1–10), Chronicle `L-953`, `L-955`, `PS-1386` (`chron.py show`), stored tables `kb/task/TK-1044/{sets_trades.csv,r2_cells.md,r3_bt.json}`. No test or engine rerun (AGENTS.md «Checks»).

**Verdict: LAND** (`ccaa7604f`), with one non-blocking count fix below.

## Critic FIX list vs the head

| FIX | where | applied? |
|---|---|---|
| 1 title | `kb/task/TK-1044.md:5` | yes: «the no-burst-in-60-s set … the late entry itself cuts no stop»; C4 «one 2025 episode, seen only» |
| 2 BT1 transition table | `:89` | yes: 23 of 23 fired stops stay (−62,61 → −62,87), 19 avoided all no-fire, 73 wins → small minuses −55,49, 74 not fired −31,54, +0,15 pp vs traded base |
| 3 C4 engine = post-hoc | `:91` | yes: 26 of 26 refills ON, 561 · +47,74 · DD 4,91, one episode (7,98 → 4,91 / 4,65 → 4,72) |
| 4 list-skip interval | `:92` | yes: C1 / C4 rule line = post-hoc; A1 / B1 / C2 in [post-hoc, engine] |
| 5 C2 upper bound | `:93`, `:156` | yes: floor +2,98 in both places |
| 6 base is a taker | `:98` | yes: two bid proxies, ±≈1,1 pp a month on every line, not «BT optimism» |
| 7 stale-fill sign | `:104` | yes: TK-951 fill costs BT1 1,74 pp; Δ ≈ −2,68; plus guard holds, minus side fill-dependent |
| 8 fee premise | `:141`; `protocol-draft.md:171`, `:183` | card yes; protocol-draft left as registered — see below |
| 9 Next 5 / 7 | `:150–:157` | yes: Next renumbered; «stop halving is the part that works» replaced by the no-fire set as an exit |
| 10 L-953 amendment | Chronicle | yes: `L-955` (вид amend, «исправляет L-953»), carries FIX 2, 3, 4, 6 and the stale-fill sign; links L-953, PS-1386, the critic record, TK-1044 |

No leftover of the corrected phrasings in the card (grep «halve» / «optimism» / «overstat» / «not confirmed» / «3,5 against»: only the quoted corrections and the unrelated `e2` «halves the DD» at `:99`).

**`protocol-draft.md:171`, `:183` unedited — acceptable.** The critic's FIX 8 itself says «(a note, the prereg text stays; amend in the Chronicle)». `protocol-draft.md` is the registered text of PS-1386 (immutable, «неизменяем» in the Chronicle); editing it after the run would make the repo copy diverge from the registration. The correction lives in L-955 item 4 (names `protocol-draft.md:171, :183`) and the card `:141`.

## Labels, run, spot-check

- Per-cell labels: the FIX commit touches prose only; the label table and L-953's label line are unchanged; the critic's §6 agrees with every per-cell label. Card = critic record.
- PS-1386: header unchanged (`до счёта 2026-12-13T15:48+04:00 · неизменяем`); the critic's §1 checked cells, cuts (sha256 before join), nulls and labels against it.
- Spot-check from stored rows (`sets_trades.csv`, recomputed): A1 167 trades, Σ +17,92 %, 5 stops → −1,12 pp a month (`r2_cells.md:32`, card `:88`) — match. B1 185, +24,12, 8 stops → −1,51 — match. C4 54, +2,73 → −0,17, 3 stops — match; Sep–Oct 2025 19 trades −1,91 — match. BT1 (`r3_bt.json`): pooled Δ −0,94, `gap_pp` −1,745 (negative = the TK-951 fill is worse, the corrected sign), fires 187 + 271 = 458 — match.

## Deviations (non-blocking)

1. **C4 count in 2026: card `:91` says «32 in 2026 (+5,52 %)»; the stored rows give 28 (+5,53 %)** (`sets_trades.csv`, `r2_cells.md:53` «54 / 26 / 28»). Inherited from the critic record `:32`. The money and the reading («one episode») stand; fix «32» → «28» at merge or in the next card edit. L-955 does not carry the count.
2. Card `:141`: the rewrite dropped the clause «the BT null decomposes into the skip part and the entry-delay part, BT0 keeps the entry-style effect apart» and ends with «;». Cosmetic; the decomposition is in `r3_bt.md`.

## Diff scope and checks

- Engine code: `git diff <merge-base> <sha> -- src tools/p42/engine_keys.json tools/p42/trades-app docs/COMMANDS.md` hashes the same at `7a4cf5ca0` and `ccaa7604f` → the `xea` key is byte-for-byte the LAND of `tk1044-verifier-2026-12-13.md`. After it: only `kb/task/TK-1044*`, `tools/p42/tk1044/`, `tools/p42/tests/test_tk1044.py`, `docs/research/reviews/tk1044-*`.
- Merge: `git merge-tree master ccaa7604f` clean (master `5a7fdeb23`; one shared file `src/breakout/tick_tests.rs`, mod lines).
- `kb.py check`: 969 cards, 0 errors, 3 warnings (MEMORY.md, not this branch).
- `chron.py check`: 25 errors, all «нет в git» file links: TK-975 family (L-556, L-864 … L-883, PS-1321, PS-1324), L-952 / PS-1387 → `kb/task/TK-1048.md`, L-954 → `kb/task/TK-1045.md`. None from L-953, L-955 or PS-1386; none points to a file of this branch.

## Not checked

The engine outputs on srv (`/data/tk1044/p/*`) and the critic's refill-state counts (26 of 26, 40 of 40) — taken from the critic record; the BT null and family null; the transition table of §4 row by row; tests (run by the executor).
