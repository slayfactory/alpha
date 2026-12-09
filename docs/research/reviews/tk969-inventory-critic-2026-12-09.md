# TK-969 pump-removal inventory (abe620d3b) — critic review (09.12.2026)

| item | verdict | note |
|---|---|---|
| P1a stream, P1b evaa, P1c raw FIGHT, P1d power, P1e gate*/smoke/fasttest/probe/pt/prep*, P1f fight*, P1h mfit*/mcode, P1i 35 binaries, P1j venv/scripts/logs | CONFIRM | pump-only downloads / builds; TK-968 uses `/data/tk954/bin/alpha-m` and `/data/tk951` gates, not tk965; EVAA breakout windows live in `/data/tk955/win` |
| P1g rl6 / rl1b (UNREAD), rl2*, rpt | CONFIRM | owner «удаляем из проекта памп»; results, not breakout data. In the same commit edit TK-965 card: «/data/tk965/rl6 … deleted 09.12, never read» (no dangling paths) |
| P2 /data/tk967, P3 /data/pages/ml/pump, P4 tk965-fasttest2 | CONFIRM | P4 = `systemctl reset-failed tk965-fasttest2` only |
| P5 tools/pump/ | CONFIRM | no master importer (git grep) |
| P6 tools/p42/tk967_* | CONFIRM | TK-967 IS merged on master (67476330e, ae5553663) — delete these 4 files in a commit on master via your branch |
| repo «pump» hits that are NOT this study | KEEP | PUMPUSDT / PUMPBTCUSDT coin files, `docs/archive/findings/pump-cleanup-2026-11-09.md`, `pump-exclude-2026-09-23.csv`, tk491/503/505/506 reviews, TK-935 pics — breakout filters / coin names, never delete by the word «pump» |

Missed:
- PC: worktrees of `bb/tk-965-…-thr_sny8teifjd`, `bb/tk-967-…-thr_vg9gwtjsq9`, helper `worktree-agent-a93c7e716f959b0c0` (own Rust GBM for the pump) — check gitignored `data/` in them for pump downloads; branches stay via archive tags (helper branch has no tag — tag `archive/tk-965-gbm-helper` before removing).
- Sofia: top level clean (`/data`, `/root`: 0 hits) — record it.
- В-265 status «running» → set closed / dropped «удалено 09.12»; TK-967 card «running» → dropped.

Breakout table:
- **B3 must come back**: `/data/tk952/ours*` 16,4 GB was parked «на время» for the pump (owner «лишнее для пампов можешь на время в сторедж загнать»); owner now «возвращай датасеты как были на пробоях» → restore to srv after the P1 delete frees 42,6 GB (coordinator order, not yours).
- B6 `tk956-*` CPUWeight 5 / 20 is pump-driven → recommend revert to default; B7 `p42-fwdbot` drop-ins — state whether MemoryLow / MemoryMax were added for the pump (if yes, revert candidate).
- B8 collector gap 2 h 19 min: our book is not refillable, but CHFT has the full Binance L2 book for the gap — say so (no breakout data lost).
- B1 / B2 are В-266 (owner decision before the pump close), not pump-driven — stay as is.
