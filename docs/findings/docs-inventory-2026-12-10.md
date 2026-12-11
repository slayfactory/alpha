# Docs and excess files inventory — 2026-12-10 (TK-982)

Owner 10.12: «надо провести инвентаризацию доки и файлов лишних». Continues [repo-cut-2026-12-10.md](repo-cut-2026-12-10.md) (TK-980) and TK-981 (dead Rust); nothing removed there is re-listed here. Base: master @ 25f6bb812; restore anything with `git checkout 25f6bb812 -- <path>`.

«Dead» test (all must hold): no caller in tracked live code, no srv unit (read-only `systemctl list-unit-files` + `ExecStart`, 10.12), no Chronicle `file:` link (`chron.py links_all`), no kb `[[…]]` link, last edit ≥ 14 days ago or the task card closed.

## Totals (tracked tree, master → branch)

| area | files | lines | MB |
|---|---|---|---|
| docs (live) | 449 → 395 | 245,810 → 239,709 | 25.4 → 24.5 |
| docs/archive | 2,167 → 2,204 | 232,171 → 238,046 | 55.2 → 56.1 |
| kb | 2,018 → 2,019 | 441,558 → 441,582 | 52.1 → 52.1 |
| .claude | 37 → 34 | 2,677 → 2,639 | 0.2 → 0.2 |
| tools (other than p42) | 1,142 → 983 | 115,079 → 103,657 | 8.1 → 7.5 |
| root + .memory + data | 38 → 13 | 6,838 → 2,332 | 0.7 → 0.1 |
| **total (whole repo)** | 7,125 → 6,922 | 1,313,507 → 1,297,339 | 155.6 → 154.5 |

What a reader of live docs sees: −54 live docs files, `coord-handoff.md` 1 069 → 24 lines, 19 stubs gone, 3 AGENTS clauses shorter. The big remaining weight is listed below (kb attachments 46.7 MB, `tools/compute` + `tools/registry` + `docs/archive/registry` 27.8 MB, `tools/arb_stats` 14.5 k lines).

## Applied on the branch

| # | what | size | evidence | action | risk |
|---|---|---|---|---|---|
| A1 | `docs/plan/coord-handoff.md` older blocks 02.12 – 10.12 04:40 | 1 048 lines | 26 stacked «READ FIRST» blocks; only the last is current; no Chronicle link to the file | latest block kept; rest → [docs/archive/plan/coord-handoff-2026-12-02-to-12-10.md](../archive/plan/coord-handoff-2026-12-02-to-12-10.md); rule line «a new handoff replaces this block» | low; coordinator appends at the end — merges cleanly |
| A2 | Chronicle / bank / registry stubs: `docs/research/JOURNAL.md`, `docs/plan/EXPERIMENTS.md`, 9 `docs/research/P-0x/P-10/P-18-*.md`, `docs/plan/HYPOTHESES.md`, `p42-hypotheses-plan-2026-12-05.md`, `docs/research/hypothesis-pool-2026-09-25.md`, `g016` / `g017` csv, `docs/plan/SETTLED.md`, `SETTLED-index.md`, `.claude/decisions.md` | 19 files, 3–8 lines each | content in the DB / kb since 20.11 and 09.12; snapshots in `docs/archive/` | deleted; 67 Chronicle `file:` links relinked to the snapshots (`chron.py relink`, 21 pairs); 209 path refs in 84 md files (kb protocol cards, runbooks, findings) rewritten to the snapshots; AGENTS / alpha-research skill / CHRONICLE.md / kb README reworded; `chron.py` reads the snapshot when the stub file is absent | low — `chron.py check` 124 = base 124 (identical lines), `kb.py check` 0, `test_chron.py` 62 passed |
| A3 | `docs/research/P-42-level-breakout.md` stub | 8 lines | pointer to the live П-42 protocol; named in 40 code docstrings and `tools/p42/ml_features.json` (page 8090 data) | **kept** (AGENTS now says it is the only pointer) | — |
| A4 | `docs/archive/research/g015/g016/g017-*.csv` | 3 files, 115 KB | removed by TK-980 but still the target of the hyp-bank stubs, CHRONICLE.md and 3 Chronicle links | restored from 2e8054bea | — |
| A5 | 17 Sept–Oct findings listed only by `docs/findings/README.md` (audit-2026-09-18, roadmap, recording, practitioners, latency, binlog-format, backtest-speed, tk014 / tk025 design …) | 17 entries | `findings_archive.py plan`: the README line was their only live reference; Bybit-density era | `git mv` → `docs/archive/findings/`, README lines dropped, 14 files relinked, 2 Chronicle links relinked; missing README line for `btc-break-0-3-tk973` added | low |
| A6 | `docs/adr/0001…0012` | 12 files, 500 lines | 0 inbound links; ADRs of the Bybit LOB design (tokio channel, sessions, H3) removed by TK-981 | → `docs/archive/adr/` | low |
| A7 | `docs/plan/review-fixes-2026-09-24.md` | 111 lines | 0 live refs; prose ref in S-102 | → `docs/archive/plan/`, S-102 path fixed | low |
| A8 | `docs/research`: `P-17-g81-coverage-f2.csv`, `P-18-s67-dist.csv`, `P-19-scope.json`, `P-24-scope-proposed-2026-10-22.json`; `g015-event-scan-spec`, reviews `t26-dsr-plan`, `tk020-collector-mode` | 7 files | 0 references anywhere, no Chronicle link, Oct density protocols | data deleted; the 3 md → `docs/archive/research/` | low |
| A9 | calc-era units and scripts: `tools/alpha-{archive-box,disk-guard,grid-nightly-wait,gridq,pull,q,sb-*}.*` (17), `disk-guard.sh`, `sb-{move,night,push,push-day}.sh`, `prune-pulled.sh`, `sync-{from-collector,to-compute}.sh`, `verify-day.sh`, `tools/systemd/{alpha-grid-nightly,alpha-sched,alpha-sync,alpha-verify}.*`, `tools/systemd/deck/` | 36 files, 0.9 k lines | calc / Deck units (В-102, В-104); none installed on srv; callers only each other and dead `tools/compute/run-grid.sh` | deleted | low |
| A10 | `tools/grid` (TK-729…731), `tools/srv_incident`, `tools/health_red`, `tools/indep_ab`, `tools/server` (old Bybit collector unit), `tools/tk077`, `tk086`, `tk217`, `tools/shot.py`, `tools/rs-dups.py` | 123 files, 10.5 k lines | cards done; 0 callers; 0 Chronicle / kb links; last edit ≤ 24.11 | deleted | low |
| A11 | `.memory/` (pre-bb memory, Sept), root `data/` (judge notes Oct), root `instruments.csv` (Bybit H3 calibration of `lob`) | 25 files, 4.5 k lines | no reader; replaced by bb memory / kb; `lob` removed (В-270) | deleted | low |
| A12 | `.claude/launch.json` | 11 lines | serves `data/titration-dashboard` (density era, gone) | deleted | — |
| A13 | hooks `child_silence.py` + `report_length.py` | 128 lines → 1 file | both police the child report (TK-980 5.3); `no_go_question.py` imported from `report_length` | merged into `.claude/hooks/child_report.py` (dispatch on `hook_event_name`), settings / AGENTS / bb-runtime / import fixed; synthetic transcript test: Stop blocks Russian text, PostToolUse warns on narration | low |
| A14 | stale paths in live instructions | 6 refs | AGENTS `playbooks/landing.md` (no such path), «`lob probe` places real orders» (module gone), perf-issue → missing `playbooks/hillclimb.md`, alpha-research → upstream `scripts/region_pool.py` / `sizing.py` not shipped | fixed / marked «not shipped in this copy» | — |
| A15 | `tools/check-sprawl.py` red on master | 1 base file | `tools/p42` root 228 > 226: the 2 extra are `affected.py` (В-267 module imported by tk864, tk955, tk956) + `test_affected.py` — both live; root 10 → 9 after `instruments.csv` | `tools/sprawl-base.txt`: `p42_root_files=228`, `root_files=9`, reasons inline | — |
| A16 | kb card TK-980 | status | merged 2b1f9035a, tag `archive/tk-980-v1`, still `running` | → `done` | — |

## Listed, not applied

| # | what | size | evidence | action | risk |
|---|---|---|---|---|---|
| L1 | kb task attachments (`kb/task/TK-NNN/…`): png 283 · 18.8 MB, csv 207 · 13.5 MB, json 34 · 5.3 MB; heaviest TK-935 6.3, TK-930 3.9, TK-943 2.3 MB | 1 148 files, 46.7 MB of kb's 52.1 MB (cards themselves 5.5 MB) | data tables belong in the srv DB (В-179); they are research evidence linked from cards / the 8091 page | rule «no attachment > 200 KB in kb» + move the 41 files > 200 KB (19 MB) to the Storage Box with a `*.where.md` pointer | **Owner decision: research evidence** — verdict artifacts |
| L2 | `tools/compute` + `tools/registry` + `tools/analyze` + `docs/archive/registry` | 455 files, 44.8 k lines + 24 MB | old density / bounce research of the removed `lob`; 367 of 455 files under Chronicle `file:` links (dir-level), so a delete raises `chron check` | delete together after the Chronicle «removed-in» fallback (L5) | medium |
| L3 | `tools/arb_stats` (127 files, 14.5 k), `tools/p40ref` + `p40stats` (1.3 k), `tools/dashboard` (arb tab) | 136 files | srv units `arb-live` / `arb-stats` / `arb-turnover` exist (inactive); П-40 paused, not closed | keep | **Owner decision: direction** (arb, П-40) |
| L4 | `tools/collector-perf`, `collect_gap`, `collector_health`, `upload`, `tools/bus` (+ `alpha-bus*.service`; `vps-check.sh` posts to it, `|| true`) | 189 files, 14.3 k lines | collectors on hold (В-166); `collector_health` / `upload` run on srv; `bus` has no daemon anywhere | keep until collectors resume or close; `bus` → delete with the `vps-check.sh` line | low |
| L5 | Chronicle `chron.py check` errors 124 (base): 42 → Rust removed by TK-981, 45 → `tools/p42` one-offs removed earlier, 28 → TK-975 / TK-979 cards not merged yet | 124 | `file_present` accepts only the current tree; relink needs a new path in git | `chron.py`: a link whose path has a deletion commit in git history counts as «removed at <sha>», not broken | low (check semantics — coordinator) |
| L6 | owner rules in 4 places: `.claude/preferences.md` (49 items, 17 KB) + `.claude/preferences-why.md`, AGENTS.md, `kb/decision` (465 cards), user memory (~90) | — | same rule restated (e.g. «launch next step» = AGENTS «Permission 27.11» = memory = hook `no_go_question.py`) | one source per rule: enforced ones → the hook, AGENTS links it; preferences keep the rest | **Owner decision: owner rules** |
| L7 | `docs/archive/plan/PLAN.md` (649 lines) + `candidates.csv` (762) | 2 files, 123 KB | the Bybit LOB plan; linked from `BUSINESS-TASK.md` (not editable) and `.github/workflows/gc.yml` comments | archive with BUSINESS-TASK | **Owner decision: BUSINESS-TASK.md** |
| L8 | `docs/efficiency-register.md` | 91 lines | no live link; named by decision S-132 as the register | keep / archive with S-132 | **Owner decision: S-132** |
| L9 | `docs/mockups/` (TK-855 bot) | 16 files, 5.2 MB | TK-855 done; card links the html + click-test txt | move into `kb/task/TK-855/` or Storage Box with L1 | low |
| L10 | `docs/findings/` 113 live entries; `findings_archive.py` counts README itself as a live source | 14.9 MB | 3 «BACK» entries (archive copies referenced again) | rerun the tool with README excluded; dedupe the 3 | low |
| L11 | open cards with stale status: TK-836 / 837 / 839 / 840 / 841 (translation phases, open since 02.12), TK-973 `running` (merged twice, Fable third pass on master) | 6 cards | no commits on 839–841; TK-973 verdict merged | coordinator sets status | **Owner decision: research verdict** (TK-973) |
| L12 | `.git` pack 382 MB | — | TK-980 3.3 | unchanged | **Owner decision: irreversible history rewrite** |
| L13 | `tools/build-release.sh`, `docs_archive.py`, `bb_ctx_watchdog.py`, `chron_metrics.py`, `chron_rebuild_cmp.py`, `token-usage.py`, `vps-sweep.sh`, `kb_import_decisions.py`, `findings_archive.py` | 9 files | 0 code callers but tools run by hand (named in runbooks / memory / cards) | keep | — |
| L14 | code splits from TK-980 «Next»: `tick_tests.rs`, `params.rs`, `chron.py` | 7.1 k / 2.5 k / 4.3 k lines | not docs; need `vps-check` on Rust | separate executor task | low |

## Checks

`python tools/kb.py check` — 0 errors; `python tools/chron.py check` — 124 = base 124, identical lines; `pytest tools/tests/test_chron.py` — 62 passed; `tools/check-sprawl.py . master` — rc 0; grep of AGENTS.md / CLAUDE.md / `.claude/**` paths — all exist except the intentional historical «formerly …» names.
