# TK-1125 verifier: the page that opens February - July (27.12.2026)

Branch `t3/tk1125-open-feb-jul` @ ee9c32d80698d2289bd361e3bf8c1cfbdd77e47b, base origin/master ab02685fd. Five text files, no file of `src/` or `tools/`. Verdict: **LAND**, with four text repairs that do not hold the run.

Owner words: «ну давай глянем палки. если дед энд то поштормим куда идти» · «нахуй писать что модель если мы не выходили за контур беков»

## Checked

1. **The line opens that stretch only.** `lock_test.sh`: 14 of 14 as expected, exit 0. `newdays_lock` with the page text of ee9c32d80: `2026-02-01 2026-07-31` passes; nine others are refused (26 December - 5 April, 19 December - 5 April, from 1 January, to 31 August, to 30 June, the three reserve pieces, 1 February - 18 December). One `OPEN` line, LF, exact. The real lock today refuses the stretch: the page is not on origin/master yet.
2. **В-382 is inside his words and § 1.** The stretch is (a) of § 1, one reading, seen days after it. The reserve (12 December - 31 January, August, 1 - 13 September) equals `retune/SPEC.md:199`; days after 25 December stay closed, as in В-380. «No repair on the opened months» is § 7 of the frozen page. No words of the stretch were read before: `new-days-run/` holds the seen days only.
3. **В-381 says what he said in both rule lines:** no «модель» beside a backtest number in a text to him. No hook, test or tool reads the wording of `.claude/preferences.md` item 9 or of the RULEBOOK § 5 label line (searched in `.claude/hooks`, `tools/*.py`, `tools/tests`); `kb.py` reads RULEBOOK for card ids only.
4. `python tools/kb.py check` on ee9c32d80: exit 0, 0 errors, 5 old warnings of `docs/plan/PLAN.md`.

## Findings, none holds the run

1. **В-380 is now false in one line and В-382 does not declare it.** `kb/decision/В-380.md:20` says «Everything else stays closed (В-358): February - July 2026 …». `kb/decision/В-382.md:9` has `amends: [В-358]`; it should be `[В-358, В-380]`, and by `kb/README.md` rule 4 both older cards get the line «Partially superseded by В-382».
2. **The task card is behind:** `kb/task/TK-1125.md:18` «closed until the owner's word» and `:74` (item 22, «Not decided by the owner … one honest look»). AGENTS.md has nothing false.
3. **Ours, not marked as ours.** В-382, third line of the summary: «breakouts, boosting as a search over the whole tape» are not in the quoted words. В-381, lines 2 - 4 of the summary, and in `.claude/preferences.md:19` «only a forecast, a rough count, a guess or an unchecked number is marked»: he spoke of the word «модель» alone; «only» would also drop «измерено». Mark as «our reading, not his word», as В-358 does.
4. **The coordinator's own label line is unchanged:** `tools/portable-workflow/CLAUDE.md:10`, under «How you talk to the owner», still asks for «измерено / модель / догадка». No hook enforces В-381, so the old habit can come back.

**Order of landing.** `t3/tk1125-risk-row` @ b31213b49 changes `new-days-freeze.md` (§ 4, a new row) and is not in this branch. § 4 takes rows only before a new day is opened: if that row is wanted in this look, it lands before the launcher starts.

## Lines

Scope vs owner words: the minimal version - one stretch, one line, two cards, two rule lines; the extra sentences are finding 3.
Speed first: n/a - texts only; the lock test and `kb.py check` ran on the PC in seconds, nothing on srv.

Not checked: the launcher itself (landed before, not in this diff); the CI of ee9c32d80 was still running (GC, Quality) and the diff has no Rust; the two quotes were compared with the brief, not with the chat.

LAND t3/tk1125-open-feb-jul ee9c32d80698d2289bd361e3bf8c1cfbdd77e47b
