# TK-1125 verifier: `t3/tk1125-distance-prereg` (22.12.2026)

Head `740b054fc8990e596ce013cd7787a6d79cd3ea32` (replaces e3aa4ea62), base master `0f54c1f2f`, 6 files, documents only. **Verdict: RETURN - the reading written before the run lacks two thresholds of the critic's draft; after the run they cannot be added. The numbers of `В-368` and `В-369` hold, two lines need words.**

## Blocking: `distance-prereg.md` § 3 against the critic's record
1. **Lots the scan could not see.** The critic (`tk1125-critic-2026-12-22-distance-ladder.md:79`): expected "above +530 (one order, no percent stop), +946 (ladder, 5 % stop); below that «weaker than the look»". The protocol has only "Above 0 → «the engine repeats the scan»", so +100 $ would carry the same label as +775 $.
2. **Deposit.** The critic (`:83`) refutes the claim when the one-order dollars with one resting limit are "at or below +662 $". The protocol prints the share and D13 with no bar. This is the owner's own case («500 одна лимитка»).
3. **25 % and 50 % of the way back.** The critic (`:132`): "are ours: to the owner before the run". The protocol says they are ours and has no step that asks him. Put the step in, or say why it is dropped.

Fix together with them: the count "came back above that line but stayed in minus" is gone from the list of trades beyond −3 / −5 / −8 %; the hold is given as a median, the critic asked for the mean.

## Words to correct in the cards
4. `В-369`: "62 % of the blows go another 1 % beyond the extreme, 44 % 2 %, 32 % 3 %, 15 % 5 %". The numbers are right (61.7 / 43.9 / 31.9 / 14.7) and measured from the extreme, but the base is **366 of 1 634 blows a phase**: those that bounced 2 % and then broke the extreme, followed until the 12/104/42 exit. Say so; it is the base H-486 needs, not "the blows".
5. `В-368`: "the first lots of the site ladder reach +1 % in 44 %, +2 % in 13 %". I get 42.0 / 11.9 % from the engine's fills (cell 4034, 2 075.5 first lots a phase) and 48.5 / 14.1 % from `first-4034.pkl`. No source gives 44 / 13. The conclusion does not change; name the source or correct it.

## In order
- `В-368`, both tables (stops of 2, 3, 5, 8 % and the short stops with the size from the risk): every value equals my recount from `rp-*.pkl`. The entry line (364 trades, 63.2 % wins, +2.54 / −2.70, ratio 0.94; +2 % in 62.6 %, +5 % in 13.7 %, +10 % in 3 trades) too.
- `В-369`: all 35.5 % wins, +0.246 of the risk, 12.4 % of trades with 3 risks and more, 4.6 % with 5; blows of 4 - 6 %: +0.469, 42.5 %, 200 of 366; blows of 8 % and more: longs 14.6 % wins, −0.48. All as in the card.
- Owner words of both cards are in the coordinator's transcript, two quotes of `В-368` with line breaks joined. The line in `RULEBOOK.md` agrees with them.
- `hypothesis-bank.md` § 7.3 and A1c: of the critic's 12 items ten concern this file and are applied (item 3 as a line under the table, not as columns); items 10 and 11 are engine code on another branch, their content is in the protocol. The figures without a stop equal my rerun: +313 → +1 088 [534..1 635], difference +775, months +366 +311 +98.
- The paragraph at the top of the bank: H-486 and H-487 exist in the DB with the same content.
- The protocol's cells D0 - D13, gates, main questions (349, 239 / 315, 793, 543 / 747), labels and messages equal the draft. On srv `/data/tk1125/keep-distance` holds the cell files and a gate run (04:50 UTC), no result of D0 - D13 seen: there is still time to fix the text.
- Merge with `origin/master` and with `t3/rust-only-hook` 4d1cd6be9: clean, only the expected files; `kb.py check` on the tree of both: 0 errors. `В-368`, `В-369` are free in master. No secret, largest file 56 KB.
- GC and Quality: success on the head SHA.

Scope vs owner words: «соответствующий риску профит должен быть … если 5 стоп, тогда должна быть минимум 5 прибыль» and «тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» - met by `В-368` and by the line on mean win / mean loss in the protocol; «500 одна лимитка» has cell D13 but no bar (item 2).
Speed first: my recounts read stored tables only, each under a minute; the fix is a few lines before a run of about 3 minutes.

RETURN t3/tk1125-distance-prereg 740b054fc8990e596ce013cd7787a6d79cd3ea32: the protocol lacks two thresholds of the critic's draft (+530 / +946 «weaker than the look», +662 for the deposit) and the owner step for 25 / 50 %

## Re-check: head `00b2f8f483ffa6fc26372605867c8f12e1443f81` (delta to 740b054fc, 3 files, +7 −7). Verdict: LAND

- **Bars.** D1 − D0 above +530 $ (one order, no percent stop) and +946 $ (ladder with the 5 % stop, D10 − D9), "above 0 but below it → «weaker than the look»": in. One resting limit at or below +662 $ → "on his 500 $ the rule is not shown": in.
- **25 / 50 %.** "he is asked in the chat before the reading; until he answers the share is printed without a label": in.
- **Counts.** "came back above that line but stayed in minus" and the mean hold: in.
- `В-368`: 42 / 12 % with the source named = my 42.0 / 11.9 %. `В-369`: "366 blows a phase (out of 1 634) that bounced 2 % and then broke the extreme … before the 12/104/42 exit" = my count.
- Not blocking: MAIN 1 still says "Above 0 → «the engine repeats the scan»". Between 0 and +530 $ both labels fit; the reading must print the weaker one. The new sentence in `В-369` starts with a small letter.
- On srv the folder of the run holds gates only (`out-a`, `out-b0`, `out-b500`), no D0 - D13 output: the text is still ahead of the run.
- Merge with `origin/master` 0f54c1f2f, with `t3/rust-only-hook` 0393869a8 and with `t3/tk1125-blow-entry` 30b433c36: clean; `kb.py check` on the tree of all three: 0 errors. GC and Quality: success on the head SHA.

Scope vs owner words: «500 одна лимитка» now has a bar of its own (+662 $); «соответствующий риску профит должен быть» stays in the line on mean win / mean loss.
Speed first: text only, before a run of about 3 minutes.

LAND t3/tk1125-distance-prereg 00b2f8f483ffa6fc26372605867c8f12e1443f81
