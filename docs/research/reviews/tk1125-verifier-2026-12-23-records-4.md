# TK-1125 / TK-1057 verifier: the records branch of 23 December (`t3/tk1125-records-4`)

Object: f9dcd07d289e5a46cd123c17a99b3d5f6c04d2da, 36 files, base = master 10adda2e3. 23.12.2026.
**Verdict: RETURN, for one number.** `spec-v8-draft.md` row 6 says «2 ms gives 206 %». That is 1 028 $, the sum of the short walk; L-1105 and `delay-curve.md` corrected it to 1 056 $ = 211 %. The reading («the gain is gone») does not change. Everything else asked for stands.
Scope vs owner words: «ну оставляй окекс тогда» - the branch keeps OKX alone between exchanges and starts nothing else; the 60 ms bar is ours and `В-373` says so, the rulebook line and item 24 do not (texts 3 and 4).
Speed first: reading only; no engine, srv touched for one `ls` and one small script.

## 1. Diff and checks
- 29 files added, 7 changed, none deleted or renamed, all under `kb/` and `docs/`; the merge with the present master is clean.
- `kb.py check` in the branch's own worktree: 0 errors, 5 warnings (`PLAN.md`, stale queue items).
- `chron.py check`: 6 broken links (L-979, L-980, L-992, L-1008), the same 6 on master, none new and none named by the branch. It crashes with `WinError 267` in a worktree under a Cyrillic path unless `PYTHONUTF8=1` is set (`repo_root`, `tools/chron.py:2967`): an old fault of the tool, not of the branch.
- CI on the head: Quality success, GC still running when I ended (no code in the diff).

## 2. `В-373` and the rulebook
- Four quotes against the coordinator's transcript, 23.12, 12:16 - 13:29 UTC: word for word. «ну оставляй окекс тогда» answers the message that said only OKX can be proven, as the card says.
- The 60 ms, the days and the lateness stand under «The coordinator's reading (not his words)». 7.6 ms and 39.5 ms are those of PS-1523 (both at 90 %; the second on 22 blows).

## 3. Item 24
Every number equal to its source: S1 (L-1107, `quiet-state.md`), S2 (L-1109, `quiet-state-2.md`), 441 / 1 070 / 377 / 4.30 M$ (L-1106), 68.5 lots, 42 $, 8.3 against 55.5 %, +0.121 R (`bybit-venue.md` and its record), 33 - 37 and 0 - 1 ms (L-1108), the 100 $ gate (PS-1525). Items 19 and 23, changed too: 857 / 640 $, 304 / 200 / 115 / 48 %, 812 / 670 $, 25 of 622, 340 orders, 14 $: equal.

## 4. The four notes
By script: all texts of the three verifier records are in the notes word for word. One text of `late-venues.md` has an addition («OKX alone goes on, as H-515 …, `В-373`»), true and later than the record. 57.0 % is in both quiet-state notes.

## 5. Drafts
- `okx-late-draft.md` = PS-1525, no line differs. The drafts of PS-1518, 1519, 1521, 1522, 1524 also equal their sections (amendments apart, registered as PS-1520 and PS-1523).
- `spec-v8-draft.md`: the live rule is cell 1504, no key moved; no gain is called a profit. The critic's 12 texts are in, 819 / 164 % rightly replaced by 812 / 162 %. The same record (`tk1125-verifier-2026-12-23-delay-note.md`, re-check) also corrected 1 028 to 1 056 $; that one was missed.

## 6. `TK-1057.md`
Both landings are on master (ee0c0f9a7, 730d8f15d); 19 of 20 lost verdicts and the image note are those of the record.

## Texts
**Stops the landing:**
1. `spec-v8-draft.md` row 6: «2 ms gives 206 %: the gain is gone» becomes «2 ms gives 211 % (1 056 $, +56 [-391 .. +533] over 4 ms): the gain is gone».

**Do not stop it, best in the same commit:**
2. `spec-v8-draft.md` row 3, state: «Its replacement is not counted: … a row.» is out of date. → «Its replacement was counted the same evening (S1 PS-1521, S2 PS-1524): no gain at an equal drawdown, under 1504 without IRYSUSDT. The 60 s stay and are called a timer.»
3. `RULEBOOK.md` § 3, the new clause → «a trade between two exchanges only with one measured to stand beside Binance on the very days read, now OKX alone (`В-373`: «ну оставляй окекс тогда»); ours, not his: it must still pay with feeds as late as they can be in a burst;»
4. `TK-1125.md` item 24: «(1 - 2 ms both ways on nine days)» → «(1 - 2 ms there, 0 - 2 back, on nine days)»; after «60 ms after Binance's print counts» add «(our bar, not his)».
5. `В-373`: after «(Hong Kong before)» add «by the press and third-party probes, not an OKX source».
6. L-1107 still says 57.1 % won; the notes now say 57.0. One line in the next amendment.

## Not checked
«A few minutes a landing» (the record times one call, not a landing); the cause of the verdict lost in the evening; the raw nine-day distance of OKX (only its script was read); the other critic and verifier records of the branch beyond the lines used here.

RETURN t3/tk1125-records-4 f9dcd07d289e5a46cd123c17a99b3d5f6c04d2da
