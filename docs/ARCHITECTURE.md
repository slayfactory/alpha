# Architecture

State after TK-981 (10.12.2026, В-270): the crate keeps the П-42 breakout engine and the market collectors. The former
design of the Bybit density pipeline (`lob`, `book`, `feed`, `binlog`, decisions A1–A9) — [archive/ARCHITECTURE-2026-12-10.md](archive/ARCHITECTURE-2026-12-10.md);
the code — in git before the tag `archive/tk-981-v1` (`43f1ba3e7`).

A cargo workspace: the library `alpha` with its binaries (`src/`) and `looks/` — the study readers (`alpha-look`), a crate of their own so that a new study does not recompile the library (TK-1057). The finished studies (`wickfit`, `wickwin`, `wicknull`, most of `wickentry`, `wickwalk` and `looks/`, four `alpha-wick*` binaries) left in TK-1128: `git show archive/before-clean-2026-12-30:<path>`.

## Layout

```
src/
  breakout/       П-42: breakout of an hourly level on Binance USD-M (the only strategy; header — `breakout/mod.rs`)
    data, store*, sigcache   minute bars → `.b42` cache; daily trade store (zip → binary, `store_fill`); phase-1 signal cache
    levels, signals, jline   levels from pivots / `lx` sources; minute signal pass; sloped line `jw`
    tick/                    production path `breakout tick`: `src` trade tape (zip, LRU, parse) · `ticksize` price step ·
                             `ctr` phase-1 counters · phase 1: `fresh`, `cands`, `sigs` · phase 2: `plan`, `stops`, `pos`, `sim` ·
                             `entry`, `maker` entry decisions · `settle` trade settlement · `run` portfolio (`run_tick`) ·
                             `stuck` stuck-position exit `sk` (state machine `SkCtx`, busy flag, arming, the re-entry signal at the entry line `reentry_sig`; TK-999)
    tick_cli/                CLI `breakout tick`: root (`run`, `Ctx`) · `compute` phase 1 and variants · `out` writers
    params, graph/           variant keys (`Params::set` / `validate`), block graph; `keys.tsv`, `presets.json` → `breakout keys --json`
    funnel, universe/, switches, orders, memo   reason funnel, «Воронка» universe, rule switches, order log, outcome memo
    grid, serve, ftab, volstop, feat/   joint grid §13.84, resident window engine, candidate features, volatility stop
    portfolio, trade, cli    the older minute path `breakout run` and `convert`, `hand`
    costs                    leg fees (maker / taker, rebate) — moved from `lob::costs` in TK-981
  collector/      Rust WebSocket market collectors (G-022, on hold; Linux only, run on srv); format — `docs/collector-ws-format.md`
  bin/            `alpha-feat` (П-42 features by trades)
  alloc_count.rs  allocation counter on the global allocator (allocation gate on the hot path)
  lib.rs, main.rs crate root and CLI `alpha breakout | collect`
```

`breakout` and `collector` do not import each other. Commands and pitfalls — [COMMANDS.md](COMMANDS.md); hot-path rules — `AGENTS.md`.
