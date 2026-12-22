# TK-1057: srv build cache and the incremental-build probe (21.12.2026)

Owner words: «короче найди все рычаги для ускорения в том числе тупорылые процессы типа - ждём пока вольётся в гитхаб, ждём очереди какой то бессмысленной»; «и это невозможно ускорить?». Audit lever 7: `docs/research/reviews/tk1125-critic-2026-12-21-speed-levers-process.md` (30 release builds 14:00–18:31 UTC = 219 slot-min, 2 identical binaries built twice).
Times are UTC (srv clock). Load on srv during the runs: 2–11 (other executors' builds and runs).

## What was built

- `tools/rbuild-cache.sh` (pasted into the runner command file like `rbuild-install.sh`): `rb_cache_key`, `rb_cache_path`, `rb_cache_put`, `rb_cache_prune`; cache dir `/opt/rbuild/cache/<key>` + `<key>.md5`, newest 40 entries kept (LRU: a hit touches the md5 file); a damaged entry (md5 differs) is dropped and counts as a miss.
- Key = sha256 of the path + content (no mtime) of `Cargo.toml`, `Cargo.lock`, `rust-toolchain*`, `build.rs`, `.cargo/`, `src/` + `rustc -vV` + first line of `cc --version` + the `RUSTFLAGS` / `CARGO_PROFILE_*` / `CARGO_BUILD_*` / `CARGO_INCREMENTAL` environment + the tags (`release`, bin name, `ALPHA_COMMIT` or `unknown`). Not `git rev-parse HEAD^{tree}` (the audit's wording): the tree hash changes with every docs / kb / tools commit (most commits here) and cannot see an uncommitted working tree that `vps-check.sh` / `build-srv.sh` ship; the content of the inputs can. `tools/tests/test_rbuild_cache.py` guards that the input list is complete (no `include_*!` outside `src/`, no `env!` other than `ALPHA_COMMIT` / `CARGO_*` in non-test code, no path dependency).
- Runner probe (`tools/srv-build-run.sh`): a command file carrying the exact line `# rbuild-cache-probe` is run once in the unpacked tree with `RBUILD_CACHE_PROBE=1` before the queue: rc 0 = hit (binary installed, no queue, no slot, no compiler), rc 99 = miss → queue as before, other rc = ignored. A runner of an older version never sees the marker (versioned copies `/opt/rbuild/run-srv.<md5>.sh`).
- Entries: `tools/p42/build-srv.sh <BIN_OUT> build` (all `tools/p42/tk1125/*.sh` build steps) and `CHECK_HOST=srv tools/vps-check.sh . binrel`; same key tags, one shared cache. Not covered: `vps-check.sh bin` (gate binaries, two builds), `build-srv.sh full`, `test`, `all`, and `binrel` on Sofia.
- Extra lever found while timing the hit: the client shipped the whole tree (250 MB, 12.5 k files; 27 s to pack, ≈ 40 s to upload: 80.4 s − 27 s − 14 s runner) for every build. `build` and `binrel` on srv now ship only the build inputs (2.7 MB, 0.7 s).

## Measured (same tree, `alpha-wickentry`, `release`)

| step | wall | note |
|---|---|---|
| 1. miss, whole-tree archive | 832 s | cargo `Finished` 10 m 23 s (3 cores, the neighbour slot busy, target reset), the rest = queue wait + 250 MB upload; md5 `28b2c5e5…` |
| 2. hit, whole-tree archive (`build-srv.sh`) | 80.4 s | runner 14.0 s, the rest = pack + upload |
| 3. hit, build-input archive (`build-srv.sh`) | 7.9 s | runner 0.9 s; same md5 |
| 4. hit, `binrel` whole-tree archive | 96 s | runner 11.1 s |
| 5. hit, `binrel` build-input archive | 17 s | runner 0.7 s (the ssh / bus client overhead is in the rest) |
| 6. real miss, build-input archive (`binrel`, `ALPHA_COMMIT=tk1057miss`) | 358 s | cargo `Finished` 5 m 40 s (4 cores, lone slot, warm target): the 2.7 MB archive is enough for a real build; entry stored |

A hit costs ≈ 8–17 s end to end against 6–14 min (cargo 5.5–10.7 min in the 30 builds of the audit, plus the queue). The hit does not wait for a slot, so it also leaves the two slots to real builds.

## Is the release build incremental? No — and one line does not rebuild in < 2 min

Probe `kb/task/TK-1057/srv-incremental-probe.sh` (one slot, a copy of the slot target, `-j 2`, one added `pub fn` line in `src/lib.rs`; lib crate `alpha` 241 k lines + one bin):

| step | cargo wall | |
|---|---|---|
| A0 sync of the copy to the tree | 542.8 s | non-incremental (the profile as it is) |
| A1 one-line change, non-incremental | 534.3 s | the same as A0: the cost does not depend on the size of the change |
| B0 `CARGO_INCREMENTAL=1`, cold | 628.3 s | first incremental build (+18 %), writes 948 MB of incremental cache |
| B1 one-line change, incremental | 345.5 s | −35 % against A1 |
| B2 one-line change, incremental | 352.8 s | the same |

- The release profile has no `[profile.release]` section: defaults, `incremental = false`, `codegen-units = 16`. Every rebuild of the crate is the full crate (9 min at 2 cores, 5.5–10.7 min in the 30 audit builds).
- With incremental on, a one-line change still takes ≈ 5.8 min (measured, 2 cores): the front end of one 241 k-line crate and the dirty code-generation units dominate. The incremental binary is 7 839 472 bytes against 7 787 928 (+0.7 %); its speed was not measured — do not use it for engine runs without an Equiv.
- What would make one line rebuild in < 2 min (model, not measured here): split `alpha` into a workspace of 3–5 crates along the module boundaries (`collector`, `breakout`, `wickentry` + the five bins), so that a change rebuilds one crate, and give a lone build more cores (`build-srv.sh` passes `SRV_CORES=2` by default; the server has 8 cores and the runner's own lone default is 4). The profile was not changed.
- Disk floor: the runner resets the slot target when free space is below 12 GB (lone) / 14 GB (the neighbour busy) — `/` is 97–98 % full with 11–13 GB free, and the first build printed «свободно 12G < 14G — target слота сброшен», so a busy-neighbour build compiles all ≈ 190 dependencies again (first build: 623 s at 3 cores against 543 s for the crate alone at 2 cores; the dependency share is a model, not a measurement). Freeing about 5 GB on srv (not done; the cache itself takes ≤ 0.35 GB: 8 MB per entry × 40) would stop the resets.

## Checks

- `python -m pytest tools/tests/test_rbuild_cache.py -q`: 19 passed (key stability / sensitivity, hit / miss / damaged / half-written / prune, the command files generated by the real `build-srv.sh` and `vps-check.sh` run locally with a fake ssh and cargo: probe miss rc 99 → build once → probe hit rc 0 without cargo, docs-only change = hit, src change = miss, failed compile stores nothing; guards).
- On srv: steps 1–5 above (the real runner, the real cargo for the miss).
