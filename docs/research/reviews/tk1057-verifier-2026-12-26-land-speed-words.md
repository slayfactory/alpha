# Verifier: TK-1057, gate 3 leaves `kb/` and `docs/` out - `t3/tk1057-land-speed-words` @ 9e6b225184871b99fe5818dbc159effdd509564c

**LAND.** Every real speedup I tried is still refused; the record that stopped `t3/tk1125-enter-at-once` no longer arms the gate.

Diff: `tools/land.sh` (the two halves of one condition and a comment), two tests, a card section. No Rust in it, so CI is not a condition of the landing; GC and Quality of the head were still running at 07:53 UTC.

**Scope vs owner words:** owner words n/a, our own tool. The change is the one condition; nothing else of the script moves.

**Speed first:** tests cut over 3 - 6 processes; my 32 cases 105 s, `test_land_select` 53 s, the gate 3 tests 75 s. The executor's 614 s run was not repeated.

## 1. Slipping a speedup past the gate: not managed with the code we have

Own cases, each in its own small repository through the whole script (`kb/task/TK-1057/land-speed-words-verify/slip_gate3.py`; 32 of 32 as expected on the new script).

- **Still refused (24):** a speed word over `src/`, `looks/`, a table under `src/`, `Cargo.toml` (root, `looks/`, nested), `Cargo.lock`, `build.rs`, Rust under `tools/`; the same in one commit with a kb file, before one or after one; a branch named `speed-` / `pgo-` / `perf-` over engine code, alone or with a kb file; folders called `kb` and `docs` inside `src/` or a crate; folders whose names only begin with them; a file moved from `src/` to `kb/` or back; the speed commit behind a merge; the script started from a subfolder.
- **One new gap, empty today:** engine code that includes a Rust file of `kb/`, with the speed word on the kb commit and none on the `src/` commit. Master's script refused that, the new one passes it. No engine file includes Rust from there (item 2).
- **Two old gaps, the same before and after:** a speed commit that touches only `rust-toolchain.toml` or `.cargo/config.toml`; a file with non-Latin letters in its name (git prints it in quotes, the pattern misses it). Not this branch's matter.
- A diff wholly under `kb/` and `docs/` already skipped gates 3 - 5 before (`land_weight.py docs-only`). The new rule says the same of the mixed diff.
- Of the last 300 landings none would have been judged otherwise.

## 2. Rust from `kb/` or `docs/` in a build: none

- The workspace is the root and `looks`; no path dependency, `#[path]` or `include!` points into `kb/` or `docs/`.
- One test takes a table from there: `include_str!` of `retune/v4/t2_exposure.tsv` in `src/wickwalk/retune_tests.rs`; three more read kb tables at run time. Data of tests, not code.
- Two crates live in `kb/task/TK-1125/` (`mark-anatomy/critic`, `mark-fade/anatomy-zero`), each its own workspace, no link to ours. So the card's «no crate builds Rust there» means «no crate of ours».

## 3. Tests

- On master's script the first new test fails with the «Equiv» refusal, as it must. The second passes on both: it guards the refusal, it does not show the change.
- In the first test the part `pgo-f` (only kb and docs files) passes on the old script too, by the docs-only rule; the part `eng-e` is the one that tells.
- On the new script: gate 3 and the record-only tests 8 of 8, `test_land_select` 39 of 39.

## 4. Dry run of the real script (`--check`, main checkout)

| branch | new script | master's |
|---|---|---|
| `t3/tk1125-enter-at-once` @ 48345d536 | preconditions ok, exit 0 | refused, «Equiv» |

- Of its 16 commits with engine code none has a speed word; the one that did is the record 010848854.
- `t3/tk1125-thin-book`, `t3/tk1125-missing-dollars` and `t3/tk1125-thin-hold` hold the same record and are freed the same way at gate 3.
- **`t3/tk1125-thin-book` meets another refusal: the tag `archive/t3/tk1125-thin-book` exists since 23 December (another branch of that name).** It needs a new branch name on the same commit, and a LAND for that name.

## Not checked

The other 100-odd tests of `test_land.py` (the executor's 137 of 137); the gate on srv.
