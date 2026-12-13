# Handoff to another harness — 13.12.2026 (GMT+4)

Owner, 13.12: «мне нужно написать передачу дел для другого харнеса. Это какая то невозможная хуйня этот орка». The coordinator session ran inside Orca; Orca closed the Claude process twice today («evict» of an idle session, and a «user-stop» the owner did not press — 4.7 s after a repeated rewind-snapshot timeout; 83 git worktrees slow git). Background child agents die with the process. This file is the whole state a new harness needs.

## Read first (in this order)

1. `AGENTS.md` (project rules; the Orca lines — `orca-runtime.md`, Orca workers — do not apply in another harness; the rest does).
2. `~/.claude/CLAUDE.md` (the owner's workflow, portable; installed from `tools/portable-workflow/`), `.claude/preferences.md`, the memory digest `~/.claude/projects/C--visual-projects-alpha/memory/MEMORY.md`.
3. `docs/plan/PLAN.md` (route M1–M5 + queue), `docs/plan/coord-handoff.md` (latest blocks at the bottom: «13.12 evening», «13.12 late»).
4. Hooks: `.claude/hooks/alpha_hooks.py` (Claude Code hooks: answer length / event-silent warn the next turn; go-question; owner-order; spawn title, «Owner words:», «Thesis:», «Split:», «Speed:» lines). If the new harness has no hooks, follow these rules by hand.

## Owner rules that bite most (13.12)

- Reply in Russian, number first, ≤ 5 lines; write only a result with a number or a decision of his; no process notes («запустил», «проверяет»), no task ids, no jargon.
- Speed is an axiom (В-305): every run uses the fastest path — `breakout tick --jobs <file>` (one process per campaign), the TK-1051 binary; report wall time and engine idle share.
- No verdict without a critic record; labels «seen only» (unseen window spent; days 11.12–13.12 are reserved for the PS-1384 gauge and must not be read by other runs).
- One engine run at a time on srv; no pkill / killall; no find / du outside systemd-run; no --store-verify.

## Landed today (master `ac4886613`)

TK-1040, TK-1044, TK-1045, TK-1046, TK-1047, TK-1048, TK-1049, TK-1050, TK-1051, TK-1052, TK-1053, TK-1054 part 1 (tags `archive/tk-NNNN`). Decisions В-303 (retests: break level first, then below), В-304 (runs ultra fast), В-305 (speed is an axiom). Results in one line each: no lever beats the base (+3.15 pp a month, перехай 49 d) beyond noise; best lead = A-pre far-part sleeve +4.27 vs +3.15, Δ +1.11 [−0.34; +2.51], 80 % of the gain in 10 trades (TK-1053); engine: 34 cells 32.9 → 8.3 s with `--jobs`, byte-equal.

## Stopped mid-work by the Orca close (nothing lost on srv; uncommitted files in the worktrees)

| task | worktree (`C:/visual projects/alpha/.claude/worktrees/…`) | state | next |
|---|---|---|---|
| TK-1054 part 2: PGO default + continuous cell-queue driver + engine-lock priority for speed work | `agent-a2c545eff293f2ad2` (branch `worktree-agent-a2c545eff293f2ad2`) | uncommitted: `kb/runbook/p42-fast-run.md`, `kb/task/TK-1054/`, `tools/p42/tk1054/` | finish, prove byte-equal + wall + two-waiter priority test, verifier, merge (card conflicts with part 1's `kb/task/TK-1054.md` — merge by hand) |
| TK-1055: A-pre sleeve size sweep + leave-top-N-out | `agent-a60461d42d30f5215` (head `56347def9`, critic FIX record committed) | uncommitted `tools/p42/tk1055/`; not registered (no PS) | apply the critic's 6 text-only fixes, `chron.py psec add --prereg`, run with `--jobs`, critic, verifier |
| TK-1056: retest below the level (В-303) | `agent-a8ffb1591ffb039b7` | uncommitted `kb/task/TK-1056/`, `tools/p42/tk1056/` | finish the depth distribution + protocol draft, critic, run |

## Queue after that (PLAN.md section C)

Calm coins at half size as a forward row (TK-1048 Next); the return-exit gauge PS-1384 on new days; the other third-party rows as one batch (one protocol, one critic, one run). Daily data: srv timer `p42-daily-day` appends yesterday's Binance day (trades, 1m bars, funding).

## srv state at 16:05 UTC

Only `tk1035-move2` runs (move of old run outputs to the Storage Box, 6 of 189 dirs at 14:04 UTC, 155 GB free). No engine unit. Collectors stopped (owner 09.12).

## Housekeeping the owner was offered (not done, waits for his yes)

Remove the 83 finished agent worktrees (`git worktree remove`; branches and `archive/*` tags stay) — they slow git and Orca's snapshots.
