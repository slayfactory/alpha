# Coordinator handoff — READ FIRST

Thread `thr_ty6ae9r46y`. Written in English from 02.12.2026 (В-248); the owner's words — verbatim in Russian; answers to the owner in chat — in Russian. Clock — `date`, GMT+4. Re-read the alpha-research skill before any trading conclusion.

## 02.12 14:50 — TRANSLATION FIRST (В-249)

OWNER 14:35 (verbatim): «продолжим но нужно начать с перевода на англ всего что есть вообще без потери смысла» → В-249: the translation goes first and covers everything (archive, code, pages included); the audit tails below wait. Told to the owner: phase 1 running, inventory 14,4 M Cyrillic characters in 6 021 files (archive 7,8 M), phase 2 launched.

Program (phase = card = branch = Opus verifier = merge; rules and check — `kb/task/TK-836.md`):

| phase | card | what | size (characters total / Cyrillic, measured) | state |
|---|---|---|---|---|
| 1 | TK-836 | inventory, glossary `docs/glossary-ru-en.md`, check `tools/translate_check.py`, `AGENTS.md`, preferences, skills, `kb/README.md`, templates, `CHRONICLE.md`, `COMMANDS.md` | small | executor `thr_n3ar6nkfyf` (Sonnet xhigh, from 14:35, deadline 15:50), brief `brief-tk836-exec.md`; at 14:40 told to commit glossary (with a section of card headings) and check script first |
| 2 | TK-837 | all kb cards | ≈ 700 files, 2,55 M / 1,05 M | executor `thr_hjenk88hrj` «исп · TK-837 · kb-to-english · v1» (Sonnet xhigh, from 14:44, deadline 16:15), brief `brief-tk837-exec.md`; takes glossary and check script from the phase-1 branch; batches ≤ 150 000 characters through in-session helpers, 3 at a time |
| 3 | TK-838 | chronicle DB on srv: English text beside the original (prereg immutable), `chron.py` change | not measured | open |
| 4 | TK-839 | live docs: plan, research, findings, adr, transcripts | 283 files, 9,9 M / 2,3 M | open |
| 5 | TK-840 | comments, then messages in `src/**`, `tools/**`, owner pages, `.autopilot`, `.memory` | ≈ 2 200 files, ≈ 22 M / 2,9 M | open |
| 6 | TK-841 | `docs/archive/**` | 2 726 files, 49,5 M / 7,8 M | open, last |

Outside the repository: the coordinator's memory files are already English (measured: 63 files, 78 973 characters, 7 370 Cyrillic — the owner's quotes); nothing to do.

CHILDREN (3 + coordinator = the limit of 4): executor TK-836, executor TK-837, executor TK-832 (finishing, see below). Both translation executors were spawned with parent notifications `auto`.

ON EACH EVENT:
- Phase-1 report → read the diff of `AGENTS.md` and the preferences yourself, run `python tools/translate_check.py` on them → verifier Opus (new thread «пров · TK-836 · docs-to-english · v1»: sample reading against the original for dropped rules, numbers, caveats; the check script output; hooks still work) → merge → tag `archive/…` → the glossary is on master.
- A slot is free → next phase in the order 3, 4, 5, 6 (brief by the sample of `brief-tk837-exec.md`; phase 5 step 1 «comments only» has the gate «line count unchanged, binary outputs byte-for-byte»). TK-832 frees its slot ≈ 15:20.
- Phase-2 report → verifier Opus → merge (cards changed on master since the branch start are re-translated from master's version).
- After phase 1 is merged: new documents and cards only in English; card section headings — by the glossary.
- Translation cost is not reported to the owner unless asked (preferences п. 4).

## Audit «executioner» of R2 (В-240) — state at 14:35, waits behind the translation

OWNER 12:55 (verbatim): «а сколько вообще осталось до финиша то. у нас же конкретная задача была». Answered then: finish ≈ 17:00 (estimate); the task — the «executioner» audit of R2 (В-240: what is broken, what held, the money range, candidates to strengthen); four tails: (1) verdicts and merges TK-834 / 835 / 832; (2) final R2 range in the exit-price corridor + recount of the keys and К1 / К2; (3) re-break, one pass by the owner's reading; (4) CatBoost audit (TK-828); summary in one message. No new tasks beyond these. The 17:00 finish is moved by В-249; a new time has not been named to the owner.

MERGED after 12:55 (archive tags, kb / chron check 0): TK-834 (de8ddb9c5; verifier PASS on the code, re-check of the fixes at ddd78fed6; judgement L-648: `xc` is a shift of the threshold, not a spike filter, the idea is not confirmed; `xp=2` bottom / `xp=0` top — the corridor of the exit price with the bot's own order; 21 lots «only in the engine» — `entry.rs:277`, no defect); TK-835 (7558e4719; verifier FIX → author's fixes 507ba2e61 → re-check: judgement — the measurement is descriptive, no model is chosen; sweep by the verifier +0,6…+3,5 bp above the ask +200 ms, his estimate of R2 with entry at 200 ms: А +149…+41 $, Б +97…+77 $ — a model; Т0 within ±1 bp of the ask that the exchange stop meets; «spike» = the spread across the threshold); TK-829 (80bd41ac1, on hold). CI of master after these merges is NOT CHECKED (`gh run list --branch master`).

TK-832 (re-break after a sweep), executor `thr_xmkkn2h2gm` (Sonnet, cleared twice; briefs `cont4-tk832.md`, `cont5-tk832.md`):
- Part 1 done (ea529eed9, L-649 / L-650): 6 text fixes by the verdict of verifier `thr_preaaswpdn` (code PASS @ 82cd03780, numbers matched, report srv `/data/p42-tk832/rev/report.md`).
- Third pass by PS-1136 (written 13:04, before the run): key `swb` — the break of `E` of the born level is the entry trigger (the bot's market order, without `Beyond`), stop `max(H, N)` + 1 tick (`swb=1`) or the R2 stop from `E` (`swb=2`); X1 `sw=2 swb=1`, X2 `sw=1 swb=1` (Holm on 10), for reference X3, X1s, X2s; Э200 and Э0, `p=3` / `p=1`. Reason for the pass (verifier): the code had no entry after a re-break (`cands.rs:1055` kills the level); «0 of 104 stops touched `E`» is not the reason (R0 has 0 of 23); the real one: trades without a touch — W1 −3,20 $ per trade against R0 −0,97, with a touch — W1 +656,93 $ (110) against R0 +467,89 (111).
- Third pass DELIVERED @ d22de6aaf (code b1c368634, binary `/data/p42-tk832/bin/alpha-b1c368634`, L-651; gates 90 / 90, tests 21 / 21): ΣΔ А | Б, Э200: X1 −1 113,24 | −338,66 $; X2 −343,91 | −31,86; Э0: X1 −1 329,98 | −350,53; X2 −360,13 | −49,67; both «опровергнут» (refuted) by PS-1136, Holm on 10 = 1,00. Cause by the executor: 80 % of the new trades exit by `rt` (`E` + 0,2 %) within 0–3 min, Σ −2 798 $; the stop fired in 2 of 528.
- VERDICT of verifier v3 (`thr_6q28bcnvvp`, report srv `/data/p42-tk832/rev3/report.md`) @ d22de6aaf: mechanics PASS, numbers matched to the cent, «refuted» holds; card FIX, 3 text items. The coordinator's suspicion «the exit is to blame, not the entry» is WITHDRAWN: the entry itself loses — `rt` works as a stop of ≈ 27 bp, gross −657 $, `rt` has gross ≥ 0 in only 32 of 420; by the tape after the entry 1 NATR down comes first in 47,3 % (from `E` 50,3 %) against 50,0 % for a random one (−2,6 pp [−7,3; +2,0]); ideal execution at `E` gives +3,8 bp in 5 min with fees of 6,3 bp; no fix of the mechanism follows. Weak spot: the entry delay is 200 ms in both modes, an entry without delay (an order resting on the exchange) is not tested — by his estimate at most +557 $.
- The author (deadline 15:20) was ordered: card fixes + an amendment to L-651 + `git merge master` with the conflict resolved by hand (branch @ d22de6aaf conflicts with master — probably `keys.tsv`, the key catalogues, `params.rs` after TK-834; rebuild the catalogues), tests tk832 / tk834 once, build, gate `sw=0` byte-for-byte on the merged tree. After his report: re-check by verifier v3 of the merge and the fixes only (`bb thread tell thr_6q28bcnvvp`) → judgement into the card (three passes: no candidate; (в) and (а) negative, (б) W4 — a tail of 5 trades; the entry on a re-break loses before fees; not tested — entry without delay, long, late «заколы») → merge (keys off) → tag. The owner has been told the v3 verdict. A fourth pass — only by the owner's word (PS-1136).

BINARY with the `xp` keys: the build finished 13:35 (exit 0; the tail of the output was not read — check that `/data/p42-live/bin/alpha-master.a0e1f7a80` exists; build command `CHECK_HOST=srv BIN_OUT=/data/p42-live/bin/alpha-master.a0e1f7a80 bash tools/vps-check.sh . binrel`). NOT DONE: gate `systemd-run --unit=coord-dgate3 --wait python3 /data/p42-tk800/dgate_coord.py <bin>` (8 / 8) → `ln -sfn` to `/data/p42-live/bin/alpha` → `bash tools/p42/publish.sh` → the line «выложено» into card TK-834.

FORWARD DAYS (TK-803, a0e1f7a80) — A DEFECT OF OUR CODE WAS FOUND: the preparation checked the publication of trades only, while Binance publishes the 1-minute bars later; on 01.12 the run went without the minute bars of 60 contracts for 30.11 and lost the trade TAGUSDT −2,05 $ (correct: 25.11–30.11 R2 6 trades −29,86 $, base 3 trades −25,03 $; the engine is not at fault — the old binary on the rebuilt window gives the same); on 02.12 the day 01.12 was computed without the minute bars of 95 contracts — RESULT WITHDRAWN (`w-2026-12-01/out-incomplete`; `report-latest.md` and `tk803.sqlite` returned to the window up to 30.11). Fixed: the preparation refuses when the minute bars are incomplete (`tools/p42/archive/tk794_n2_prep.sh`, copy on srv); automation `auto_w56llfbgyzy` — script `tools/p42/tk803_fwd_auto.py`, every 2 h from 11:30 to 23:30, silent until the data is published or when the day is already computed. First attempt 13:30 — a test of the guard: expected exit 0 and in `/data/p42-tk803/day.log` the line FAIL «минутки опубликованы не полностью» (`bb automation runs auto_w56llfbgyzy --project proj_c9qkb4hzeu`) — not looked at yet. The TK-835 measurement on forward days — after the first complete day.

NEXT FOR THE AUDIT (after the translation, or in the coordinator's own time without a thread slot): (1) finish the binary deploy (above); (2) write the rule before the run (`chron.py psec add P-42 --prereg --amends PS-1132`) and compute the recount: keys of TK-827 (`rnt=100`, `rns=300`, `lvs=300`), К1 `rs=15`, К2 `e=0.2` against R2 in the corridor `xp=2` / `xp=0` at `lat=200 ew=200 latx=200`, `p=3` and `p=1`, А / Б (scripts `tools/p42/tk834/run.sh`, `eval.py` as the sample; self or a Sonnet executor) → the final R2 range and the judgement by the horizon PS-1121; (3) launch TK-828 (CatBoost audit, В-244: `python tools/kb.py show В-244`, `TK-828`; critic Opus, the brief is to be written); (4) TK-832 — above; (5) summary to the owner: what is broken, what held, the range, candidates.

NOT TOLD to the owner: the outcomes of the verdicts TK-834 / TK-835, the forward-days defect (01.12 withdrawn, the lost trade of 30.11), the change of the automation schedule.

## Older

- The Russian original of the section 02.12 13:15–14:45 and the sections 01.12 16:30 … 02.12 12:55 — [[docs/archive/plan/coord-handoff-2026-12-02.md]].
- Sections of 01.12 before 16:30 and everything earlier (28.11–01.12) — [[docs/archive/plan/coord-handoff-2026-11.md]] (TK-820).
