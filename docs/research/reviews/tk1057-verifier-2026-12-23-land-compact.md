# TK-1057 verifier: `t3/tk1057-land-compact` (23.12.2026)

Head `c09ede33b9bf737e576815a090e85de072dca096`, base `8629d71f8`, 2 files, +5 −3: one alternative in `NOT_AGENT_TURN` (`tools/portable-workflow/hooks/workflow_hooks.py`), one test row. It merges into today's master (`9f528b376`) without a conflict. **Verdict: LAND - the cause is confirmed on the real transcript, no owner's turn goes to an agent in my cases, the tests are green**

## 1. The cause, on the real transcript
Session `94c24e2a` in the folder of `t3-9281f455-420d98241375c086` (73 MB): the agent's brief 09:37:42 UTC, the compact boundary 09:41:01, its summary as a user-type record, the LAND of `t3/tk1125-bybit-vendor` d6b120618 at 09:51:12. The stored row is from 10:05, after a resend.

Replay: the transcript cut at the verdict line, the hook's own functions called with the old and the new pattern (temporary state folders; the real records were only read).

| case | speaker, old | child's rules, old | speaker, new | child's rules, new |
|---|---|---|---|---|
| bybit-vendor d6b120618, 23.12 09:51 | the summary | no | the agent's brief | yes |
| stop-hole e1e4cfdcd, 23.12 04:52 | the summary | no | the agent's brief | yes |
| thin-window e5a54bf3e, 23.12 03:28 | the summary | no | the agent's brief | yes |
| records-2 27631cc22, 23.12 05:08 | the summary | no | the agent's brief | yes |
| macd-site-3 d508a8f03, 22.12 00:07 | an image note | no | an image note | **no** |

The run read for the verdict holds one verdict line in each case, old and new. The deeper read-back costs nothing visible: 0.18-0.42 s before, 0.18-0.35 s after, on files of 4-73 MB.

**How often.** All alpha transcripts of 9 days (810 files, 290 verifier sessions): 20 verdicts were given in a run whose last prompt was no agent. 19 of them are a compaction summary, none of the 19 had a row at its stop, the new pattern cures all 19. Five got a row later after a resend; 14 never did (4 LAND, 10 RETURN).

**The card's two losses of 23.12.** The card names no branches. By the hour they are stop-hole (resend asked 04:54, row 04:54:43 UTC) and records-2 (never stored). Both runs hold a compaction summary: the same cause. The match of the two to the card's line is my inference.

## 2. Can an owner's turn go to an agent
Every use of `NOT_AGENT_TURN`: `run_text` (called only from `delegate_stop`, for a verifier) and `on_stop`, behind `if role and …`. The role comes from the first prompt of the transcript, which must be an agent's brief with a `Child:` line. The two other `last_user_text(path)` calls (`send_verdict`, the owner-reply rules) do not take the pattern: unchanged.

My cases, each with the old and the new pattern (30 passed: 4 of mine, 26 inherited):

| case | owner's rules on, old | new | row written |
|---|---|---|---|
| the owner types into the child's thread, then a compaction; also with a notification before or after it, and with text of the child after it | yes | yes | none |
| a compaction, then the owner types | yes | yes | not tried |
| a session that begins with a summary; then nothing, the owner, a notification, or an agent's message | yes | yes, the same answer | not tried |
| the coordinator's own session, compacted after a child's report | yes | yes, the same answer | not tried |

No owner's rule switches off. The skip goes back to the last real speaker, and that is the owner in the first case. No transcript of the 810 begins with a summary.

## 3. Tests
- The touched test with the old pattern: red, 5 rows instead of 6 (`feat-n5` missing), the other 25 of `DelegateChild` green. On this head: 26 passed.
- **GitHub CI cannot confirm the rest: GC and Quality are green on the head SHA, but no workflow runs a Python test.** So I ran the files here:
  - `test_workflow_hooks.py`: 242 passed, 1 skipped (9 min 20 s, two workers, on a loaded PC);
  - `test_alpha_hooks.py`: 173 passed, 3 skipped;
  - `test_slaywf_export.py`, the scan that sent the last branch back: 25 passed, 1 skipped;
  - `test_hook_launch.py`, `Portability` and `Prefilter`: 26 passed, 1 failed. The failed one, `Prefilter.test_the_cap_is_exact_and_a_huge_event_costs_no_match`, was red in my folder with Cyrillic letters in its path in the last round too, on code without this change; this branch does not touch the launcher.

## Not blocking
- **One more kind of the same loss stays.** The harness also writes its own user records marked `isMeta`: «[Image: original …]» when a child looks at a picture, «The previous response failed…». They are still taken for a speaker. 1 of the 20 lost verdicts is of this kind (macd-site-3, a RETURN); a child that reads pictures can lose a LAND the same way. A cure for all of them at once: skip by the flags `isMeta` / `isCompactSummary` of the record, as `agent_prompts` in `shared_checks.py` already does, not by the first words. Not tried.
- The text match would also skip an owner's message that begins with exactly these English words. No such case was seen; the flags would close it too.
- The fix works for a verifier only where its folder holds it: worktrees made before the landing keep the old hook until they take master.

Scope vs owner words: n/a - no owner words in the brief («a defect of our own machinery found today»); the diff does what the brief says and nothing more.
Speed first: the replay on cut transcripts came before the suites; the suites ran in up to four lanes of one worker each, the slowest took 9 min 20 s.

LAND t3/tk1057-land-compact c09ede33b9bf737e576815a090e85de072dca096
