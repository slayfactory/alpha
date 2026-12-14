### Landing

Invoked at the end of every other playbook. «Trunk» = the project's main branch (`main` / `master`; AGENTS.md names it); «project check command» = the command AGENTS.md («Checks») names for the touched module; none named → ask the owner once and write the answer into AGENTS.md.

1. **Branch and worktree.** One topic = one branch in its own worktree (the Agent tool with `isolation: "worktree"`, or `git worktree add`). One writer per branch.
2. **Commits.** Small and ordered, each landable. Stage only your files (`git add <files>`, never `-A`). Subject short and imperative. End every commit message with the attribution line from the session reminder, when there is one.
3. **Gate.** Run the project check command once, for the changed module only. Push the branch if the project has CI and read its result later (a red run is a new task, never a wait). A speedup also needs an equivalence gate against the previous build (output byte for byte or a diff).
4. **Independent verdict.** The `verifier` agent (a different model than the worker) reads the diff and the gate output and says LAND or RETURN with file:line evidence.
5. **Merge.** Only after the gate is green and the verdict is LAND, and only the head SHA the verifier reported. Where AGENTS.md lets the coordinator merge, merge into the trunk and push; where it says nothing, report «ready to merge» with branch + SHA and ask the owner once (a push to the trunk is shared state). A new commit after the verdict voids it: re-verify.

**Weight by size:** a diff whose every path is a handoff file (`*handoff*.md`) in `docs/plan/`, deletes nothing and changes ≤ 40 lines is DOCS WEIGHT: `land.sh` needs no verifier LAND for it, runs `.claude/land-check-docs` instead of `.claude/land-check`, and a LAND for an older head stays valid over such a tail. Any other document (decisions, rules, protocols, research) and the rule files (the `.claude` directory, `tools/`, `AGENTS.md`, `CLAUDE.md`) keep the verifier. The rule is code: no environment variable changes it. A project check may run its tests in parallel: `python "$LAND_PYTEST" -q <tests dir>` (`-n auto`, serial when xdist is absent, tests marked `serial` in a second pass).

**Test selection (optional):** a `.claude/land-test-map` on the trunk (`path regex => test files`, see `land_select.py`) makes `land.sh` run only the test files of the touched modules (`$LAND_TESTS` for the check command); an unmapped code path refuses, a change of the selector / conftest / `land_pytest.py` or `--full` runs everything; a change of the map runs the tests of the rows it adds or changes plus the map's own row (and refuses a deleted row that leaves a file with none); an `@ONLY:` row gates slow tests to the machinery they test.

**Report:** branch, head SHA, gate command and result, verifier verdict, merge SHA or why not merged.

### Programs (many units, several branches or phases)

The coordinator owns the program, never the code; workers and verifiers are child agents. A single task or 1–2 files with an obvious approach is not a program: do it directly.

1. **Frame.** The done predicate is countable («all N units landed, each with a LAND»). A fork an experiment can settle → a throwaway prototype; ask the owner only money / direction / risk. A program over several phases gets a plan file (the plan is the deliverable): one section per branch / phase with `Depends on`, `Files`, `Build`, `Verify`, `Merge`; a box is checked only when its evidence exists (file, log line, test run, SHA).
2. **Queue.** A rolling window ≤ 3 children, refilled as each finishes, never blocking batches. A completion is a queue event: read the report, update the row, spawn the next. Before reporting to the owner account for every child: arrived, respawned, or scope absorbed.
3. **Standing orders.** A directive you restate twice to children goes into that agent file. Never resume-chain a brief; respawn fresh with consolidated scope. If continued spawning would produce garbage (bad upstream output, dead infra), write a stop line, let in-flight work finish, fix the cause.
4. **Branch and merge order.** One writer per branch. Workers never rebase, retarget or merge. A dependent unit branches from its parent's branch or waits for the parent's merge. Land each verified unit at once, in dependency order; the trunk stays green before upper units start.
5. **Verdict and phase gates.** A verdict is keyed by branch + head SHA. CI green is an input, not a verdict. `verifier-blocked` is not a pass — respawn when the environment heals. The first unit goes through the whole path before fan-out. At ~70 % of the time budget stop spawning and land what is verified.
6. **Failure.** Never resume an agent just to check on it; probe the branch and the queue file. Retry by mode: out of resources → smaller scope; network → as is; tool error → another model; unknown → once; after two retries abandon and replan. A late result is reconciled against the current trunk before it is accepted.
7. **Escalation.** To the owner only: money, direction, risk, the irreversible, a standing order contradicting observed reality. Never: retries, rebase mechanics, CI flake triage, format fixes, «should I keep going» — act and log.
8. **Close.** Every child has a terminal row (done / abandoned); the predicate is confirmed on the real artifact; recurring corrections go to the agent files or the project rules.
