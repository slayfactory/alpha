# TK-762 — project audit (read-only), 29.11.2026

Owner's words: «проект надо почистить и пооптимизировать? раунд ревью короче провести?» / «добавь туда же аудт дизайна кода, консистенция, когнитивная сложность, смешивание ответственностей».

Tree: master 0f8d97e6b. No heavy computation was run; srv — only `ls`/`md5sum`/`systemctl list-units`. Measurement scripts — `a762-tmp/fnscan.py`, `a762-tmp/keys.py` (next to it).

In total **27 findings**: A dead weight — 8, B site :8090 — 4, C speed — 3, D code design — 11, E hot path — 1.

---

## A. Dead weight

**A1. Engine keys: of 123, 47 were set in the latest runs (TK-740…761), another 67 — only in closed experiments, 7 were never set.**
- Where: `src/breakout/params.rs:771–915` (`set`), `params.rs:635` (`base`). Script — `a762-tmp/keys.py`, search for `ключ=число` (key=number) across `tools/p42/**` and `kb/**`.
- Live: 40 keys from the files tk74x–76x, `review_*`, `eq_config*`, plus the V0nt anchor `tools/p42/tk718_cells.py:63` (`bm e e2 ew fh fm lat latx pb pk rf rs s t24 tb tt`).
- Never set: `vb vp v0 vm vz vr` (extra stop on volatility, TK-676; the branch `bb/tk-676-vol-stop-v1-…` is not merged) and `fg` (TK-669).
- Only in closed experiments: `mk` (TK-616), `ek` (TK-660), `xb` (TK-669), `tl` (TK-652), `tpg tpk` (TK-650), `nx sl sm cw cl ch cm` (§13.31, TK-680/684), `sn sb sr sd tj` (§13.21), `tn tno lk ld lsl` (TK-697 D), `nf ev ea el eh` (TK-681), `vx hr hw` (TK-738), `pr pw` (TK-679), `tu tpp trp e1t w2 e2t s2 ls fv reentry mm ww` and others.
- Cost if kept: a key is added in ≈ 10 places (see D4), the «Config» («Конфиг») hints (157 lines) are 2/3 about what is not switched on, the branches on the path of `run_tick_xb` and `Pos` (D2) are kept for the sake of switched-off options.
- Fix: after the coordinator and the critic decide (each key has a card with a verdict), delete the keys of closed experiments with the answer «no edge». For reproducing old runs, the binaries on srv and the tags `archive/*` remain.
- Risk: medium — old cell rows (`tk*_runs.tsv`, the DB `mass.sqlite`) will no longer be parsed by the new binary. Size L. Byte-for-byte: **yes** — the deleted keys have defaults in live runs, and `Debug` prints such fields only when they differ from the default.

**A2. `tools/p42` — 545 files: 425 with the prefix `tk<N>_`, 47 `test_*`, about 120 `.sh`. Of 417 Python modules, 62 are in the import closure of the live entry points.**
- Live entry points: `review_cells.py`, `review_rows.py`, `tk754_recalc_res.py`, `tk741_pagedata.py`, `tk593_page.py`, `ml_page_server.py`, `eq_*`, `tk749_*`, `tk754_pack.py`, `tk756_report.py`, `tk747_tick_report.py`, `tk745_orders.py`, `tk753_book.py`, `tk751_binance_ticks.py`.
- The live pipeline rests on «one-off» modules: `tk700_mass.py`, `tk700_cells.py`, `tk718_cells.py`, `tk674_axes.py`, `tk741_lib.py`, `tk736_lib.py`, `tk727_lib.py`, and through `lib.py`/`sigfeat_*` — also tk604…tk643.
- About 355 modules and almost all `.sh` (tk6xx–tk7xx, `tk706/` — 50 files pgo/ws-патчей (PGO / ws patches)) are dead.
- Cost: `review_loop.sh:28` packs `*.py *.sh *.json *.js` (the whole directory) on every round — that is 11 s of 59 (C1). A person cannot find where the core is. `check-sprawl.py` does not catch this.
- Fix: (а) the core modules get names by meaning (`tk700_mass` → `mass`, `tk718_cells` → `cells`, `tk674_axes` → `axes_def`); the old names stay as thin re-exports for one cycle. (б) About 355 dead ones — into `tools/p42/archive/` in one commit. (в) Code deployment — by an explicit closure list.
- Risk: low, if the run on srv takes the list from the same file. Size M. Byte-for-byte: **yes**.

**A3. Branches: 157 local, of them 118 merged and not deleted; 39 not merged.**
- Not merged (by `git branch --no-merged master`): TK-761 (running), TK-759 (stopped, but deployed — B1), TK-756 (1 commit after the merge), TK-740 (3), TK-739 (6; the broken Chronicle link L-556 is on it), TK-716 (11; cancelled by the owner; broken link L-449), TK-715 (13), TK-711 ×9 sub-branches, TK-712…714, TK-732, TK-693 (10), TK-700, TK-707, TK-708, TK-692, TK-676, TK-660-662 critic, TK-628, TK-620, TK-588, TK-584, TK-582, g-022 ×4, `klines-1m-v1`, `page-8090-audit`, `critic-viking-map`, `42-excl22-walkforward`.
- Cost: the coordinator has to work out anew each time what is deployed and what is alive. Two broken links in `chron check` hang «until the merge».
- Fix: a table «branch → merge / tag `archive/<имя>` + delete / keep» (per `playbooks/landing.md`). Delete the 118 merged ones (no tag needed — the commits are in master). For TK-716 and TK-739 — a decision on the links L-449 and L-556 (move the file into master or fix the link).
- Risk: low, no force-push. Size S. Byte-for-byte: does not touch the code.

**A4. Worktrees: 66, of them 13 left over from T3 (`alpha/t3-*`, T3 itself was removed on 27.11), plus `Temp/eng671` and `thread-storage/thr_jdcqnpc46i/base-tree`.**
- Where: `git worktree list`.
- Cost: space on the PC, confusion about «which tree the edit is in».
- Fix: `git worktree remove` for the T3 trees and the trees of merged branches of closed threads, then `git worktree prune`.
- Risk: low; first check `git status` in each. Size S. Byte-for-byte: does not touch the code.

**A5. srv: disk 97 % (13 GB free). In `/data/p42-*/bin` 182 binaries (≈ 16 MB each, ≈ 3 GB). Two test stands are up: `ml-page-stage` :8095 (TK-696) and `tk749-stage` :8097 (TK-749); `tk700-cpulog.service` is also running.**
- Where: `ls /data/p42-*/bin`, `systemctl list-units`.
- Cost: the test stands contradict standing order п. 37 («no test stands»). The disk is near the threshold at which the watchdog cuts builds.
- Fix: stop the three units (`systemctl stop <юнит>`, by unit name, no pkill). Keep the binaries that cards and live scripts refer to (tk706pgo-plain, tk743, tk747, tk756u), move the rest to the Storage Box. The list — to the owner before deletion (irreversible).
- Risk: medium (deletion). Size S. Byte-for-byte: does not touch the code.

**A6. Statuses in `kb/task` lie: 22 cards `running` and 7 `open`, although the work is merged or stopped.**
- Where: TK-747, 749, 750, 751, 752 are merged but `running`; TK-681, 684, 697, 708, 698–705 have long been stopped.
- The cards TK-711…716, 739, 740, 759, 761 are not in master: they are in unmerged branches.
- Cost: «Next» in cards is the source of state (AGENTS.md); now it is wrong. `kb.py check` sees 0 errors, because it does not compare the status against the merge.
- Fix: correct the statuses; add to `kb.py check` a warning «`running`, but the task's branch is merged into master».
- Risk: low. Size S. Byte-for-byte: does not touch the code.

**A7. Documents contradict the code.**
- The code has 187 references of the form `§13.N` / `§5.2` / `P-42-level-breakout.md`. For example, `params.rs:770`: «keys — in `docs/research/P-42-level-breakout.md` §5.2». The file itself is an 8-line stub (the protocol moved into the Chronicle, TK-646).
- `docs/ARCHITECTURE.md:56` describes breakout as «data → levels → signals → portfolio / trade». In fact the path `breakout tick` (`tick.rs` 4631 lines, `tick_cli.rs`, `universe.rs`, `funnel.rs`, `sigcache.rs`, `store*`) is not mentioned there; the file has not been edited since 24.11.
- Cost: a new executor follows the link into the stub; the module map is wrong.
- Fix: in the header of `params.rs` one line «§N → Chronicle, protocol section П-42 `chron.py psec show`»; rewrite the breakout section in `ARCHITECTURE.md` to match the facts (after D1).
- Risk: none. Size S. Byte-for-byte: **yes**.

**A8. Python tests `tools/p42/test_*.py` (47) and `tools/p42/tests/` are not run by any gate.** `vps-check.sh` and `lint-gate.sh` run only cargo.
- Cost: the tests of the live pipeline (`test_tk718`, `test_tk741`, `test_tk735`) rot silently. Example — the red `test_tk606::engine_keys` had to be fixed by a separate task TK-750.
- Fix: `bash tools/vps-check.sh … py` runs `pytest` over the tests of the modules from the A2 closure; the tests of dead modules go to the archive together with them.
- Risk: low. Size S. Byte-for-byte: **yes**.

## B. Site :8090

**B1. Right now the code of three branches is live on :8090.**
- md5 on srv against git:
  - `ml_page_server.py` = the unmerged branch TK-759 (`74955e90…`).
  - `trades-app/funnel.js|css` (11:00) = TK-759.
  - `tk593_template.html` (`6b982325…`) matches neither master (`edcdcd7d…`) nor TK-759 (`c2671aed…`): it is master + one line of TK-759.
  - `tk741_trades.js` (`f8cd1a77…`) matches none of the commits among the last 60 edits of the file — edited by hand or from a working tree.
  - `trades.js` (04:20) = master (TK-758).
- Cost: «что видит владелец» ("what the owner sees") cannot be reproduced from git. The next deployment from master will silently remove TK-759 (the owner's stop, but «Воронка на всю ширину» ("Funnel at full width") remained). The stopped work lives in production.
- Fix: see B2. Now — decide the fate of TK-759: move the remaining line into master in a separate commit, remove the rest by a deployment from master.
- Risk: low. Size S. Byte-for-byte: does not touch the engine.

**B2. There are four deployments, each with its own subset of files: `tk749_publish.sh`, `tk754_publish.sh`, `tk758_publish.sh`, `tk760_publish.sh`, plus `review_loop.sh --app`.**
- What each one deploys:
  - 749 — funnel.* + data/funnel, without the server, there is a «stage» branch;
  - 754 — funnel.* + universe + server;
  - 758 — trades.* + server;
  - 760 — template only;
  - `review_loop.sh:24` with `--app` — `rm -f /data/pages/ml/trades-app/*` and the whole dist (a trap from the handoff: «publishing with --app erases trades-app/*»).
- Cost: a mixed production page (B1); every new task writes a fifth deployment.
- Fix: one `tools/p42/publish.sh`:
  - deploys only from a clean tree where HEAD contains master;
  - deploys everything: app, template, server, page.py, bridges;
  - writes `/data/pages/ml/VERSION` (branch SHA + md5 of the files);
  - restarts the unit;
  - `--data` for data separately.
- Old `tk7xx_publish.sh` — to the archive.
- Risk: low. Size S. Byte-for-byte: **yes** (the page = the build of the same SHA).

**B3. In the «Trades» («Сделки») tab there are two strategies and three engine binaries.**
- D30 — `alpha-tk747` (md5 7587c7bd, v1-own).
- FJ / SEL / JAN / N1 — V0nt on `alpha-tk706pgo-plain` (pk=1 ban=1 pb=1 fh=4 fm=50).
- «Recalculate with the engine» («Пересчитать движком») in «Funnel» («Воронка») — `alpha-tk756u` (`tools/p42/tk754_recalc.sh:10`).
- Default of `review_loop.sh:5` — `alpha-tk743`, a binary older than v1-own: a run without `--bin` computes with the old engine.
- Cost: the sums of the periods are incomparable; the owner sees «сделки, которые должны были отсечься» (TK-760 «Найдено» — "Finding").
- Fix: one engine binary for the page (`/data/p42-live/bin/alpha` → a link to the md5, the md5 itself is recorded in VERSION). Recalculating all periods with one config — already proposed by the coordinator (handoff 29.11). The default of `review_loop` — the same link.
- Risk: the recalculation changes the numbers on the page. This is expected, but the owner's word is needed if the strategy of the other periods changes. Size S (code) + run. Byte-for-byte: **no** for the other periods (new strategy), **yes** for D30.

**B4. The web server of the page launches the computation itself.** `ml_page_server.py` (POST `/api/recalc` → `systemd-run tk754_recalc.sh`) holds both the whitelist of keys and the base `BASE_KEYS` (`ml_page_server.py:33`, the set line — `:49`).
- Cost: mixing of responsibilities (HTTP + orchestration of the run + definition of the strategy base). The v1-own base is written in a fifth place (D5).
- Fix: the key string is assembled by the common module from D5; the server only accepts θ and queues the task.
- Risk: low. Size S. Byte-for-byte: **yes** (the same set hash → the same `result.json`).

## C. Speed (from the cards, without new measurements)

**C1. A `review_loop.sh` round — 59 s:** code 11 s, engine wc + n1 24 s, rows 1 s, packing and deployment 29 s; with `--app` — 101 s (TK-745).
- Cost: more than half of the round is not computation. «Code» = tar of the whole `tools/p42` (A2), «packing» = a rebuild of `index.html` and of the page data in full.
- Fix: synchronize by the closure list with rsync (≈ 1 s); rebuild only the changed period `data/trades/<n>.json` and the inventory. Expected 59 → ≈ 30 s (estimate).
- Risk: low. Size S. Byte-for-byte: **yes** (the page output is the same).

**C2. Build:** a cold binary on srv — 4 min 27 s (target was being reset when free space < 25 GB). The `all` check on Sofia: clean 599 s, incremental 370 s — because `vps-check` does `touch` on all `.rs` (TK-755).
- Cost: 6 min per check even when one Python file is edited; srv is now at 97 % — target will be reset again.
- Fix: (а) instead of touch of all `.rs` — rsync preserving mtime (`-t`) or `--checksum`; the incremental check will cost «as much as the changed part». (б) A5 frees disk for a warm target. (в) An edit without `.rs` → `vps-check … py` (A8) without cargo.
- Risk: low; mtime is a classic cargo trap, a before/after measurement is needed. Size S. Byte-for-byte: **yes**.

**C3. The engine on 30 days — 13 s on 6 threads (TK-760), 24 s in a round with two windows.** There is no bottleneck. There is headroom only in the `Debug` fingerprint and `sigcache::cfg_key_text` (D3) — per cell, not per event. There is nothing to speed up now. Fix: none. Size —. Byte-for-byte: —.

## D. Code design

**D1. `tick.rs` — 4631 lines, one module for everything.**
- What is inside, by section:
  - parsing and I/O: `parse_px` :148, `parse_trades` :251, `ZipSrc` :392 (zip reading, LRU :341, `day_bytes` :380);
  - global static counters: `PK_MINUTE_KILLED` :41, `FW_REJECT` :43;
  - rules of levels and freshness: `fresh_ok` :776, `fresh_fw_ok` :818, `candidates_*` :918–1577;
  - signals: `signals_for_coin` :1628;
  - position model: `Pos` :2011–2587, `sim_*` :2638–3006;
  - entry decisions: `entry_*`, `lot2_*`, `ek_` / `xb_` / `mk_` / `e1_decision` :3104–3842;
  - format of the price ticks file: `GcdSteps`, `GCD_MAGIC` :3451–3593;
  - calculation and portfolio: `settle_*` :3866, `TickResult` :3998, `run_tick*` :4161–4631.
- Tests — `tick_tests.rs`, 6184 lines.
- Cost: any edit of a rule means reading 4,6 k lines. Static counters make parallel runs in one process incompatible. Merge conflicts between branches (TK-747/751/756 edited one file).
- Fix — split without changing the logic: `tick/{src.rs (zip, LRU, parse), ticksize.rs (GcdSteps, tick_at), cands.rs (уровень → кандидаты, свежесть, воронка), pos.rs (Pos, sim_*), entry.rs (все *_decision), run.rs (run_tick, settle, TickResult)}`; statics — into `TickCtr`, passed explicitly.
- Risk: low with a one-to-one move. Size L. Byte-for-byte: **yes**.

**D2. Flags are appended as function suffixes instead of an options struct.**
- `run_tick` → `run_tick_mk` → `run_tick_ek` → `run_tick_xb` (`tick.rs:4161–4202`, each has `#[allow(clippy::too_many_arguments)]`).
- `candidates` / `_fg` / `_group` / `_tr` / `_fun` (:918–1190).
- `sim_fill` / `_lc` / `_lc_e` / `_lc_s` (:2659–2738).
- `lot2_decision` / `_d` / `_mk` / `_mk_d` (:3186–3715).
- `settle_tick` / `_n` / `_mk` (:3866–3876).
- Outside code calls mostly the latest version; the early ones live for the sake of tests: `run_tick` — 22 references from tests, 2 outside; `sim_fill` — 10 and 1.
- Cost: every new flag adds another wrapper level. The reader cannot see which version is the «real» one.
- Fix: `struct RunOpts { mk, ek, xb, … }` / `&Params` — one function per step; tests call it with `RunOpts::default()`.
- Risk: low. Size M. Byte-for-byte: **yes**.

**D3. The configuration fingerprint is tied to the `Debug` format.**
- Hand-written `impl Debug` for `LevelCfg` (`params.rs:61`), `SigCfg` (:170) and others print a field only when it differs from the default — «so that `meta.json` matches the version before TK-668/669».
- Separately `sigcache::cfg_key_text` (`sigcache.rs:67`, 127 lines) — a second exhaustive text of the same fields.
- Cost: two ways of serializing one config. An edit of `Debug` breaks the comparison of runs, and only the byte-for-byte gate catches it.
- Fix: keep one explicit canonical text (the `cfg_key_text` style, with destructuring — the compiler will not let a field be forgotten). Write `meta.json params` with it too; compatibility with the old text — by a function that prints it without `Debug`.
- Risk: medium — the `params` string in `meta.json` changes. A comparison «old text == new for the live set» is needed. Size M. Byte-for-byte: **yes** for trades; `meta.json` — yes, if the old text is kept.

**D4. A new engine key — edits in ≈ 10 places.**
- Example `nq` (TK-756): `params.rs` (field, `Debug`, `base`, `set`, `validate_*`), `sigcache.rs`, `tick.rs`, `universe.rs`, `cli.rs`; then Python: `tk674_axes.py` (`DEFAULTS` — a copy of `base()`), `eq_config_keys.py` (`ALLOWED`), `config_tips.json`, `ml_page_server.py`; then TS: `universe.ts` (`NAX`, `BASE_Q`).
- `tk674_axes.DEFAULTS` has already diverged: 114 keys against 123 — it lacks `vx hr hw fv pr pw xb`.
- Cost: the divergences are found by the verifiers (7 wrong hints in TK-760).
- Fix: `alpha breakout keys --json` (name, field, unit, default, allowed values from `validate`, on/off). `DEFAULTS`, `ALLOWED`, the skeleton of the hints and the axes of the page are built from it; the gate compares the json with `base()`.
- Risk: low. Size M. Byte-for-byte: **yes**.

**D5. The v1-own base is written in at least five places.**
- `tools/p42/tk749_runs.tsv:5`, `tk754_runs.tsv:2–9`, `ml_page_server.py:33` (`BASE_KEYS` + `fk=30 fb=1`, which are absent in 749), `trades-app/src/lib/universe.ts:21` (`BASE_Q`), a string from the card TK-760 for `review_loop.sh --keys`.
- The V0nt anchor is one more string (`tk718_cells.py:63`), and `review_cells.py:43` replaces `tt=0` in it.
- Cost: the «base» on the page and in the engine can drift apart unnoticed (TK-754: 37/+21,41 against 38/+23,23 at `busy=0 c=0 …`).
- Fix: the file `tools/p42/presets.toml` (`V0nt`, `v1-own`, `D30` — keys and binary); all places read it.
- Risk: low. Size S. Byte-for-byte: **yes**.

**D6. The units of keys are mixed up.** The header of `params.rs:1–4` promises «percent ×1000 (pm), NATR ×1000 (m)»; in fact:
- `nr` = `f.round()` — the user already writes ×1000 (`params.rs:894`), the other `_m` keys go through `pm(f)`;
- `fh`, `hr`, `hw` — hours → minutes (`:823`, `:896–897`); `fw`, `fk` — minutes;
- `fm` — whole %, while `fb` — % ×1000;
- `t1h`, `t24` — M $ → 1e-5 units (`:794`);
- `ex`, `ek` — bps; `slip` — bps; `ew`, `lat` — ms; `q`, `w2`, `tn` — whole %;
- `xb` — «thousandths of NATR» through `pm`.
- AGENTS.md requires distances in bps; the engine holds fractions of % ×1000 (= 0,1 bps), the page shows %.
- Cost: input errors by a factor of 1000 (`nr=0.7` silently = 1 → the rule lets almost nothing through). The «Config» hints are forced to explain every unit.
- Fix: in `keys --json` (D4) the unit is a field; accept `nr` as a fraction (`pm(f)`) with a transitional `validate` that rejects `nr < 10` (an explicit error, not a silent meaning).
- Risk: medium — old cell rows with `nr=700` must give the same result; a comparison is needed. Size S. Byte-for-byte: **yes** with the transitional rule.

**D7. Input errors are swallowed silently.**
- `let u = f.round() as usize` (`params.rs:789`): negative → 0 = «off» (`fw=-30` switches the rule off).
- `u.min(255) as u8` (11 keys): `ft=300` → 255.
- `b = f != 0.0`: `pp=0.4` → switched on.
- Cost: a typo does not crash, it changes the strategy.
- Fix: in `set` — reject negatives for unsigned ones, > 255 for `u8`, values other than 0/1 for flags.
- Risk: low — it may crash old rows with garbage (this is good, but check the live set). Size S. Byte-for-byte: **yes**.

**D8. The engine configuration goes through two channels: the variant keys and environment variables.**
- 12 `P42_*` variables in `tick_cli.rs` and across modules: `P42_FUNNEL`, `P42_UNIVERSE`, `P42_SIGSX`, `P42_SIGSX_ONLY`, `P42_SIDES`, `P42_WIDE`, `P42_MEMO*`, `P42_EXC`, `P42_DETAIL`, `P42_LEVELS`, `P42_T0` — the last is read in 9 files: `data.rs`, `store.rs`, `funnel.rs`, `feat/*` …
- Plus `TK743_ORDERS`, `TK700_*` in scripts.
- Cost: a run is not described by the variant string; TK-760 had to add an `engine.json` with the environment. `P42_T0`, read in 9 places, is a hidden global.
- Fix: the environment is read once in `tick_cli::run` into `struct RunEnv`, then passed explicitly; `engine.json` is written from it.
- Risk: low. Size M. Byte-for-byte: **yes**.

**D9. Modules mix parsing, computation, I/O and reporting.**
- `tick_cli.rs` (1132 lines): `run` :562 — 571 lines, 141 branches; plus 10 CSV/JSON writers (`write_orders` :109 … `write_detail` :493) and `mem_line` :546.
- `universe.rs` (584): choice of the grid `quant` :115, I/O `flush`/`local` :197–206, Pareto :215, network `free_port` :236, jobs `jobs` :253, computation `coin` :370.
- `cli.rs`: `dispatch` + the old path `breakout run` + caches `cached` :218 + `write_outputs` :273.
- `review_cells.py`: builds a cell through 4 foreign modules (`tk718_cells`, `tk674_axes`, `tk700_cells`, `tk700_mass`) and writes the SQL schema itself (`:56–59`).
- Duplicates: `fn mean` — `cli.rs:311` and `tick_cli.rs:31`; `fn pm` — `params.rs:544` and `universe.rs:74`; the shell function `mass()` — a copy in `review_srv.sh` and `tk754_recalc.sh`; `selection_bias.py` is copied to srv from a foreign directory `/data/p42-tk743/code` (`review_srv.sh:20`, `tk754_recalc.sh:23`), although it lies in the repo in `.claude/skills/alpha-research/scripts/`.
- Cost: an edit of the output touches a function of 571 lines; a breakage of `/data/p42-tk743` brings the live pipeline down.
- Fix: `tick_cli.rs` → `tick_cli/{args.rs, out.rs (писатели), run.rs}`; `universe.rs` — computation separate from jobs and I/O; a common `review_lib.sh` with `mass()`; `selection_bias.py` — into the deployment from the repo.
- Risk: low. Size M. Byte-for-byte: **yes**.

**D10. The logic of the portfolio and of the rules is duplicated in the browser.**
- `trades-app/src/lib/universe.ts:28` (`entries`) selects the entry minute anew by the grid of axes; there is no portfolio there (busy coin, pause, limit of places).
- Hence the gap: the page +80,71 $ against the engine −27,94 $ with NATR switched off (crit-759), 227/200 (TK-756), 38/37 (TK-754). Now the gap is labelled in the UI and reconciled by gate 2.4 (`tk754_core_check.mjs`) — this is a deliberate approximation.
- Cost: every new rule is written twice (Rust and TS), and the sign of the sum on the page can be opposite to the engine.
- Fix: (а) at minimum — generate the axes and thresholds from D4, so that TS does not hold a copy of the rules; (б) optionally — a portfolio model `busy` / `c` / `p` in TS on the engine data (`R.x/m/e` already exist) with a gate «TS portfolio = engine» on g1–g7. (б) is a new direction, the coordinator decides.
- Risk: medium. Size M/L. Byte-for-byte: **yes** for the engine; the page changes for (б).

**D11. Cognitive complexity — top-15 functions by length (lines · max nesting · branches; `a762-tmp/fnscan.py`).**

| № | function | location | lines | nesting | branches |
|---|---|---|---|---|---|
| 1 | `run` | `src/breakout/tick_cli.rs:562` | 571 | 6 | 141 |
| 2 | `run_tick_xb` | `src/breakout/tick.rs:4202` | 430 | 8 | 87 |
| 3 | `candidates_group_fun` | `src/breakout/tick.rs:1190` | 384 | 9 | 119 |
| 4 | `rows` | `src/breakout/orders.rs:259` | 324 | 5 | 38 |
| 5 | `build_levels_impl` | `src/breakout/levels.rs:399` | 323 | 8 | 67 |
| 6 | `TradeChart` | `tools/p42/trades-app/src/components/TradeChart.tsx:56` | 280 | 6 | 194 |
| 7 | `Builder` | `tools/p42/trades-app/src/components/Builder.tsx:119` | 262 | 6 | 291 |
| 8 | `simulate` | `src/breakout/trade.rs:77` | 174 | 5 | 38 |
| 9 | `Pos::new` | `src/breakout/tick.rs:2063` | 167 | 5 | 32 |
| 10 | `sim_tail_e` | `src/breakout/tick.rs:2856` | 150 | 6 | 31 |
| 11 | `set` | `src/breakout/params.rs:771` | 146 | 4 | 133 |
| 12 | `coin` | `src/breakout/universe.rs:370` | 141 | 4 | 13 |
| 13 | `cfg_key_text` | `src/breakout/sigcache.rs:67` | 127 | 2 | 17 |
| 14 | `run` | `src/breakout/store_fill.rs:279` | 121 | 7 | 21 |
| 15 | `coin_rows` | `src/breakout/feat/tox.rs:436` | 117 | 10 | 28 |

Nearby: `validate` (`params.rs:918`, 114/68), `portfolio::run` (`portfolio.rs:145`, 109), `write_exc` (`tick_cli.rs:352`, 100, nesting 8), `App`/`Detail` (`App.tsx:193/271`).
- Cost: № 1–3 and 5 are the places where the executors of TK-747 made mistakes (verifier's D1/D3: touch, cache); nesting 8–9 is hard to read without a debugger.
- Fix: № 1 — per D9 (argument parsing, environment, loop over variants, writers). № 2–3 — steps into named functions (funnel-reason → `gate_stage` already exists, pull further). № 6–7 — split into subcomponents: overlays, legend, panels; rows of rules, presets, the «engine» row. № 11 — the table of keys (D4).
- Risk: low with a move. Size L in total. Byte-for-byte: **yes**.

## E. Hot-path rules (AGENTS.md)

**E1. No violations in substance.** The rules are written for the live strategy (`lob::strategy::on_event`), while breakout is a backtest. Checked:
- `HashMap`/`BTreeMap` in `tick.rs` — at the level of day and coin (`:339`, `:344`, `:1636–1640`, `coinday` `:4582` — per trade), not per event;
- in `candidates_group_fun` (:1190–1575) there is no `format!`, `clone`, `to_string`;
- `Instant::now` — only the load measurement (`tick.rs:617`, `universe.rs:524`);
- `f64` — in the portfolio money (`portfolio.rs:28–56`: gross, fees, net), prices and sizes are integers;
- no `async`/`tokio`.

The only thing worth noting: the static counters `tick.rs:41–49` — global mutable state (D1). Fix — per D1. Size —. Byte-for-byte: **yes**.

---

## Work plan — 6 independent branches

The common engine gate: **a fixed set of runs** (srv, one engine at a time, each ≈ 13–24 s). Compare with the reference on the current master binary: the trades CSV + `meta.json params` + `engine.json` byte-for-byte, sums to 6 digits.
1. D30 v1-own: `review_loop.sh --keys "fh=0 lm=1 lz=1 pp=1 li=1 pb=0 ban=0 pk=0 lr=1 fw=30 ft=0 fm=0 fc=0" --nopage`, reference 37 trades / +21,315827 $.
2. V0nt on wc + n1 (`nt-params/v.txt`, FJ/SEL/JAN/N1).
3. `tk754_runs.tsv` g1–g7.
4. `tk756_runs.tsv`.
5. One run with `P42_FUNNEL` (funnel reasons).

Plus `bash tools/vps-check.sh <дерево> all`.

| № | branch (one topic) | findings | size | gate |
|---|---|---|---|---|
| 1 | `tk-cleanup-git-srv` — branches, worktrees, test stands, kb statuses, the fate of TK-716/739/759 | A3, A4, A5, A6 | S | no code; `kb.py check`, `chron.py check` without the broken L-449/L-556; the list of binaries to delete — to the owner before deletion |
| 2 | `tk-publish-one` — a single deployment + VERSION + one page binary + a fast round | B1, B2, B3 (code), C1 | S | md5 of all files of :8090 = the build of the branch SHA; Sofia click tests `tk758_perf.js`, `tk760_check.js`, `tk754_check.js` — without failures; the `review_loop` round < 35 s; the D30 numbers byte-for-byte |
| 3 | `tk-keys-one-source` — `breakout keys --json`, presets, units of `nr`, strict `set`, documents | D4, D5, D6, D7, A7, B4 | M | the set of runs byte-for-byte; `DEFAULTS` / `ALLOWED` / tips generated = the current ones, except for the 7 added keys; params tests |
| 4 | `tk-p42-tools-layout` — Python core by names, ≈ 355 scripts to the archive, deployment by list, pytest in the gate, `selection_bias` from the repo | A2, A8, D9 (py/sh) | M | the sets of runs 1–3 byte-for-byte through the new pipeline; `vps-check … py` green; `check-sprawl.py` |
| 5 | `tk-engine-opts-dead-keys` — `RunOpts` instead of suffixes, `RunEnv`, deletion of the keys of closed experiments (the list — the decision of the coordinator + the critic by the cards) | D2, D8, A1, D3 | L | the set of runs byte-for-byte; `cargo test` (tick_tests, lx_tests, sigcache_tests); the old cell rows of the live set are parsed |
| 6 | `tk-tick-split` — `tick.rs` and `tick_cli.rs` by modules, statics into `TickCtr`, top functions into steps, `ARCHITECTURE.md` | D1, D9 (rs), D11, E1 | L | move only: the set of runs byte-for-byte; `cargo test` + clippy `-D warnings`; a diff without a change of logic (the verifier reads the move) |

**Order.**
- At once and in parallel: **1** and **2** (they do not touch the engine; 2 removes the mixed production) and **4** (Python/sh only).
- Then **3** (the common source of keys is needed by 5 and TS).
- Then **5**, after it **6**: both edit `tick.rs`, and the move after deleting the keys is smaller and does not conflict.
- D10 (б) — the portfolio model in the browser — is not in the plan: a new direction, the coordinator decides.
- Recalculating the other periods with one binary (B3) is also separate: this is a new strategy on the page, the owner's word is needed.
