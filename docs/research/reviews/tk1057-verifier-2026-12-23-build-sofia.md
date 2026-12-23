# TK-1057 verifier: builds go to Sofia first (В-374)

Branch `t3/tk1057-build-sofia` @ 6250bb3e4f6cf9404ebf3dcfc373202897d3368d, base origin/master 8692f9eb5. Verdict: **RETURN**, for item 1 below; items 2 and 3 go into the same commit.

Scope vs owner words: «собирать можно в софии» is met: srv cache, then Sofia, then the srv queue; nothing of Solta or docker is called; her build lock and `sweep.sh run` are kept.
Speed first: tests in two halves in parallel; the failure paths ran on a harness with fake ssh and a fake compiler, 8 scenarios in parallel; no real build was used.

## How it was checked

The real `build-srv.sh`, `srv-build-run.sh`, `rbuild-install.sh`, `rbuild-cache.sh` and `vps-sweep.sh` ran in a temp directory on srv; only ssh, scp, rustc and cargo were fakes. The directories are removed.

| scenario | result @ 6250bb3e4 | with the texts below |
|---|---|---|
| normal | installed, nothing left | same |
| Sofia unreachable | loud, srv queue, installed; `in/pre-<pid>` stays on srv | nothing left |
| older request fails late on Sofia, a newer one (other tree, same `<BIN_OUT>`) is installed meanwhile | **the link goes back to the older tree** | link stays on the newer tree |
| the same two requests with `BUILD_ON=srv` | link stays on the newer tree | same |
| client killed while Sofia builds | her build runs to its end; `bin-out/<name>-<pid>` stays there, `pre-`, `p42-`, `p42cmd-` stay on srv | `bin-out/*`, `pre-*`, `p42bin-*` go by age at a later call |
| two callers, two trees | one on Sofia, the other gets 98 and the srv queue; each has its own binary | same |
| both md5 calls fail | accepted as equal (empty = empty), installed | srv queue |
| rc 101 from a killed compiler | loud, final, no fallback | same (remark) |

## Findings

1. **An old request can overwrite a newer binary** (`tools/p42/build-srv.sh:85`, `tools/srv-build-run.sh:27`). After a failure on Sofia the runner stamps the request with a new arrival time, so `rb_install` takes the older tree for the newer one. This is the case the time stamp rule was written for (v3, 19.11). It needs two trees with one `<BIN_OUT>` and a late failure on Sofia (lost connection, broken transfer); after 98 or 75 the shift is seconds.
2. **Leftovers nobody sweeps.** `build-srv.sh:61` returns before the cleanup of line 74: `/opt/rbuild/in/pre-<pid>` (`src` is 14 MB) stays on each call with Sofia unreachable. A killed client leaves about 27 MB in `/opt/alpha-compute/bin-out`; `sweep.sh` cleans `bin`, not `bin-out`.
3. **Empty md5 = empty md5** passes (`build-srv.sh:69`). It needs two failed ssh calls around a good transfer, so it is unlikely; the fix is one condition.

## Texts to change (tried on a copy with the same harness)

`tools/srv-build-run.sh:27`
```
T0="${RBUILD_T0:-$(date +%s.%N)}"; TNS=$(date +%s%N)
```
`tools/p42/build-srv.sh`
- line 54: take `T0` out of the `local` list; before line 79 add `T0=`
- line 56, at the start of the remote command: `find $RB/in -maxdepth 1 \( -name 'pre-*' -o -name 'p42bin-*' \) -mmin +240 -exec rm -rf {} +; `
- line 61:
```
  ssh "${K[@]}" "$S" "mkdir -p $D/bin-out && find $D/bin-out -type f -mmin +120 -delete; rm -rf $SRC && mkdir -p $SRC && tar -xzf - -C $SRC" < "$ARC" || { ssh "${K[@]}" "$H" "rm -rf $PRE" < /dev/null; return 1; }
```
- line 69: `if [ $RC -eq 0 ] && [ -n "$M1" ] && [ "$M1" = "$M2" ]; then`
- line 85: `"RBUILD_T0=$T0 RBUILD_ID=$$ …`

A test for item 1: with `FAKE_SOFIA_RC` 98 the queue call carries `RBUILD_T0=1.0`.

## Checked and fine

- A second build in the shared target cannot swap the file: the copy to `bin-out/<name>-<pid>` is inside the lock. `-n` right after the `touch` leaves no window for a stale «fresh».
- The key names Debian gcc 14.2.0, the binary carries Ubuntu gcc 13.3.0 (`.comment`). rustc is the same 1.93.1 (01f6ddf75) on both; no RUSTFLAGS or cargo config is set on either. Sofia's glibc 2.39 is below srv's 2.41, the binary needs at most 2.39 and starts on srv.
- Same pid on two machines: the paths would collide, as they did before the branch; all callers use the owner's PC key path.
- `binrel` to Sofia with the build inputs only: the same list as on srv, which already builds from it.
- `alpha-wickentry` on srv is 4fcd721b, its cache entry e9a24016 has the same md5.
- CI on the head SHA: GC and Quality are green. `kb.py check`: 0 errors.
- Tests: 21 of 21 pass (5 of the Sofia lane 41 s, 16 others 405 s on a loaded PC).

## Reading of the measured times

521 s against 973 s and 1 515 s is one build each, of other trees, on a machine loaded by an engine run. It shows that Sofia works, not how many times faster she is.

## Remarks, no change required

- rc 101 also covers a killed compiler or a full disk on Sofia; it is loud, but В-374 says that anything except a compile error falls back. A hint «BUILD_ON=srv builds on srv» in that line would do.
- The header of `build-srv.sh` (lines 2-3) and `docs/COMMANDS.md:44` still describe the srv route only; `cancel.sh` does not reach a build on Sofia.
- Older than this branch: `vps-check.sh` touches the sources before it waits for the lock (`flock -w 7200`). A waiter may then find another tree's build «fresh». By reading, not reproduced; the new lane adds holders of that lock.

## Not checked

The 521 / 507 / 973 / 1 515 s themselves, the engine and grid timings in the TK-1057 line, a real lost connection, equal engine output of a Sofia and a srv build of one tree.

---

# Second look @ c15297e263e0ce49938ad1739d1119041cab2c87

Verdict: **LAND**. Read: the diff 6250bb3e4..c15297e26 only (4 files, +12 / -9, no Rust).

Scope vs owner words: unchanged, «собирать можно в софии»; the commit holds the three findings, two remarks and nothing else.
Speed first: the same harness, 8 scenarios in parallel; the full tests were not repeated, as the brief asks.

| scenario | 6250bb3e4 | c15297e26 |
|---|---|---|
| older request fails late on Sofia, a newer one is installed meanwhile | link went back to the older tree | **link stays on the newer tree** |
| Sofia unreachable | `in/pre-<pid>` stayed | nothing left |
| both md5 calls fail | installed | srv queue |
| rc 101 | final, no hint | final, the line names `BUILD_ON=srv` |
| normal; two callers with two trees; `BUILD_ON=srv` for both | right binaries | same |
| client killed while Sofia builds | leftovers for good | left at once, removed by age at a later call (240 min on srv, 120 min on Sofia; the sweep itself was read, not run) |

`p42-<pid>.tgz` and `p42cmd-<pid>.sh` (about 3 MB) of a killed client still stay in `/opt/rbuild/in`, as before the branch: a remark, no change required.

Not checked: the full tests on this head (the author's count: 5 + 16 passed); CI of this head was still running when read (no Rust in the branch, so it is not a gate here); a real lost connection.
