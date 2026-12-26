# TK-1057 verifier: a build on srv keeps 6 jobs beside a run - RETURN, texts only

Branch `t3/tk1057-build-jobs` @ eec34204c42436439cfa890665b7d4491e254c3e, 5 files, + 26 - 15; one line of code. 26.12.2026.

**Verdict: RETURN for five sentences. The code is right, no new measurement is asked for.**
1. "3 + 3" is not what happens: a build started beside another gets 3, **the first keeps its 6** - 6 + 3, 9 jobs on 8 cores (tried).
2. The measured loss is of CPU time only. A shell loop does not touch memory; a run does. That hole is named nowhere.
3. One line still speaks of 2 cores (the card's own "Next").

Scope vs owner words: «у нас все быстро делается?» · «почему сервер не был загружен но мог? у нас же скорость аксиома?» - inside: the build no longer stays at 2 jobs after a run has ended. What the card should add: beside a run that fills all 8 cores the build is **not** faster (it got 9 - 10 % of the CPU with 2, 4 and 6 jobs alike); the gain is where the run leaves cores idle or ends.

Speed first: my trial of the runner took under a minute on srv, builds replaced by `sleep`; nothing was measured beside the run.

## 1. The diff
- **Holds.** The runner of the branch in a directory of its own on srv, `sleep` in place of cargo:

| case | jobs | quota | weight |
|---|---|---|---|
| one build | 6 | 600 % | 10 |
| a second beside it | 3 | 300 % | 10 |
| a third, from the queue, one slot still busy | 3 | 300 % | 10 |
| engine lock held, master's runner | 2 | 200 % | 10 |
| engine lock held, this runner | 6 | 600 % | 10 |

- The scopes stand in `system.slice`, where runs by `systemd-run` stand too, so the weight counts between them.
- Cancel: a waiting request and two running ones, rc 73 each, no result stored. Cache probe: a hit without queue or slot, a miss goes on to the build. Neither path is in the diff.
- `bash -n` passes on the three scripts. `test_rbuild_cache_inputs.py`: 3 passed. `test_rbuild_cache.py`: 24 passed, 1 skipped (rsync, not on Windows).
- Neither test file looks at the number of jobs (`JOBS` is set to 2 by hand); `.claude/land-test-map` says "no test" for this script.
- CI: GC and Quality are success on eec34204c.. The merge with master is clean, `kb.py check` 0 errors.
- No unit or unit file `p40-*` on srv: right.

## 2. The numbers
**7.1 against 6.7 is not a difference, and neither is 4.7.** Eight rounds, single rounds scattering "by about 10 %": two such means differ by chance by 3 points (if 10 % is the whole range) to 10 (if it is the usual deviation). Four jobs coming out better than two says the same. The rounds themselves are not kept, only the means, so I could not count them again.

**The conclusion holds by another way:** with weight 100 against 10 a build scope can take at most 10 of 110 parts = 9.1 % of a full machine whatever its job count, two scopes 16.7 %. Measured: 4.7 - 7.1 and 18 - 19. Most launchers of TK-1125 give the run weight 1000: then 1 and 2 %. A run from an ssh session shares half and half with `system.slice`: 43 - 47 % fits. All of them in the journal since 24.12 were `systemd-run` units.

**The hole.** The loops measure the share of cores, not memory. srv has 8 virtual cores with one cache of 16 MB between them; an engine walks books through memory, and so does rustc.
- With the run on all 8 cores the hole is small: the build gets under one core's worth of time with 2 jobs or with 6, so it cannot push more memory.
- With a run that leaves cores free it is open. By the journal grids take 6.8 - 6.9 cores, the reading passes after them 2.8 - 4.6. There 6 jobs fill what is free, 2 did not. The weight does not guard memory.
- The past runs do not settle it: four grids of `wait-engine` with two light builds beside took 81 - 83 s, four of `life-flight` 77 - 85, but with other rows in them.
- A cheap answer when srv is free: one grid of `life-flight` (about 80 s, script and binary are there) alone, beside 2 jobs and beside 6 of a cold library build. Not a condition; `SRV_CORES=2` puts the old number back without a commit.

**Other numbers.** "Two builds cost a run about 19 %": 151.0 → 123.0 is 18.5; the script says 18, the card 19. Measured at 3 + 3, not at the 6 + 3 that occurs; by the weights it is the same bound. Real build: id 2358614, 8 min 29 s of CPU, peak 2.1 GB - as the journal has it. The memory line is wrong at its edge: scope 2336777 ended 26.12 01:51 UTC with a peak of **11 GB**, inside the window for which the card says 1.9 - 6.1.

## 3. Who still promises 2 cores
- `kb/task/TK-1057.md`, "Next": «give a lone `build-srv.sh` build more than 2 cores» - done since 24.12, to strike out.
- Nothing else: searched `tools/`, `.claude/`, `AGENTS.md`, `docs/`, `kb/runbook`, `kb/machine`, `kb/decision`. В-374 (builds go to Sofia first) stands as it is.

## Ready texts
1. In `docs/COMMANDS.md:48`, `tools/srv-build-run.sh:6`, `tools/p42/build-srv.sh:2`, `tools/vps-check.sh:9` and the card's lines 57 and 85, for "3 + 3": «6 jobs; a build that starts beside another gets 3, the first keeps its 6 (6 + 3)».
2. Card and the comment in `srv-build-run.sh`: «CPU time only: the loops do not load memory. A run that leaves cores idle now has up to 6 rustc beside it, not 2; what that costs it in memory speed is not measured.»
3. Card: «2, 4 and 6 jobs do not differ within the scatter; the bound is the weight: 10 of 110 = 9 % for one build, 17 % for two. Beside a run on all 8 cores a build is no faster than before; it is where the run leaves cores idle or ends.»
4. Card, memory: «1.9 - 6.1 G, one 11 G (01:51 UTC)».
5. Card, "Next": strike out «give a lone `build-srv.sh` build more than 2 cores».

## Not checked
A real build beside a real run (a run was on); the rounds of the CPU trial (not kept).
