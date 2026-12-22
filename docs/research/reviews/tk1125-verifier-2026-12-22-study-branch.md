# TK-1125 verifier: t3/tk1125-two-set-run @ c327a7238 (study branch: bank, readings, protocols, scans), 22.12.2026

Verdict: **RETURN**, one blocking reason: `В-339`. The branch brings new Python research passes over the tick store, and two FIX items of the critic about exactly that are not in the bank. Merge, secrets, numbers, the registered copy, the readers, `kb.py check` and CI are in order.

Owner words: «агрегируй банк гипотез. я пошел. не скупись на гипотезы и тесты» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «500 одна лимитка» · «лонги отделить от шортов» · «нет тут надо конкретно разобраться как убрать лавины» · on code: «я не писал переделываем в раст. я писал всё в раст».

Scope vs owner words: the bank, the avalanche question, МПП / МПУ, sides and the 500 $ order are all answered in the documents; no page, no engine change, nothing beyond his words. The language of the scans is against his order «я писал всё в раст».
Speed first: no engine run; the two readers ran side by side on srv, 11 s (ladder) and 52 s (state exit); every other check took under a minute.

## Blocking

**B1. New Python computing code (`В-339`; rule of `.claude/agents/verifier.md`: a new research pass over the tape / tick store in Python is a RETURN finding).** Found by text search and import closure over the 139 new `.py` files, not by reading each one: 14 name the tick store or its day windows themselves, 24 more import one that does. Four of the 38 are the critic's check scripts (`idea-scan-critic/`), which the rule allows as analysis. The other 34:
- `tools/p42/tk1125/idea_scan_feats.py`, `idea_scan_exits.py`, `top_loss_feats.py`. `tools/p42/` is glue only by `AGENTS.md`.
- `macd-exit/bank/scripts/`: ava3x, avexit, book, brk, exreal, feat3, flowall, flowallr, gapchk, gside, hole, ladder1, lstop, oto, react, react2 – react9, react9r, sim2, skip2, spot, storm. `react9r.py` and `ava3x.py` are full trade simulators in numba (entry, stop, exit, fees).
- `macd-exit/exit-scan/grid.py`, `turn-entry/g50.py`, `turn-entry/tik.py`.

**B2. FIX items not in the text, same subject.** Round 3 item 10 (`react9.py`, `flowall.py`) and blow-entry item 19 (`ava3x.py`, `avspeed.py`, `obq.py`: scan only) ask for the `В-339` line. `hypothesis-bank.md` does not contain `В-339`, «Python» as a limit, or a port. `idea-scan/README.md` shows the wording that is missing: «a look; no figure of it goes into a protocol before the Rust port». `blow-entry-prereg.md:74` names the deviation for the book walk (`obq.py`, `bookpx.py`), not for `react9r.py`, on which its § 2 and gate (a) rest.

**Two ways to clear it.** (a) Take the 34 files out of the branch, keep documents, printed outputs, readers and cell generators, and put the `В-339` line with the srv path into the bank. 84 of the 87 files in `bank/scripts/` are byte-equal in `/data/tk1125/top-loss/`; copy `dist.py`, `skip2.py` and `avban.py` there first, and check the srv copies of the files outside `bank/scripts/`, which I did not compare. (b) The owner's own word that scan scripts may stay in the trunk as a record; then only B2 is needed.

## The six questions

1. **Merge: PASS.** `origin/master` re-fetched after `t3/tk1125-site-books` landed (e1bd00282). No conflict; the merged tree differs from master by 262 added files, 0 changed, 0 deleted. All paths are inside the four named places; decision cards are `В-360`, `В-361`, `В-363`, `В-364`, none of them exists in master.
2. **Secrets and size: PASS.** Only the name `CRYPTOHFTDATA_API_KEY` and the path of its file on srv; the key goes to curl through a header file (`chft.py`). No token-like string, no private data of the owner. Largest file 57 KB.
3. **Numbers: PASS.** Every number of three and more digits in the six sections was searched in its outputs and the critics' records: 918, of them 10 without a direct hit. Four belong to the distance table (below), six are sums, rounded ranges or a cell count, recomputed and right. Read in their own row, 29 (more than the 25 asked):

| section | value | source |
|---|---|---|
| § 2.5 | +1 355 on 579 · +1 110 on 364 · +1 173 on 597 | `react9_read.out:275`, `:279`, `:243` |
| § 2.5 | +918 [479..1 420] · +819 on 208 · +1 537 on 528 lots | `react9_real.out:56`, `:58`, `:57` |
| § 2.5 | E1 real +531 [141..962] | critic, blow entry, main table |
| § 7.1 | −190 [−2 484..1 980] · +896 [303..1 529] on 439 | `react9_real.out` |
| § 7.1 | +2 065 [1 020..3 252] · +41 [−1 826..2 207] · −1 751 [−3 204..−264] | `react9r_ov.out` |
| § 7.1 | AKE −348 → −47 · 80 worst −3 675 → −2 909 / −919 / −240 | `react9r_case.out` |
| § 7.2 | +1 646, −361 · +3 016, +1 008 | `ava3x_read.out:15`, `:17` |
| § 7.2 | 53 % within 5 ms · −2 834 at 0 ms | `avspeed.out` |
| § 8.1 | flow +1 038 [173..2 108] · state, three bars +747 [31..1 552] · +169 | `react8_read.out`, critic round 3 |
| § 8.2 | +2 168 [558..3 827] · +4 153 [2 325..6 065] | `flowall.out` |
| § 8.2 | +852 [424..1 282] · +1 049 [335..1 859] | `flowall2.out`, critic round 3 |
| state § 6 | +1 009 [423..1 588] · +717 [345..1 076] · +2 290 [119..4 299] · long B2 +1 540 [35..2 903] | `obqs_read.out` |

4. **FIX items: all in the text except round 3 item 10 and blow-entry item 19 (B2).** PS-1464 equals `blow-entry-prereg.md` line for line; the only extra is the link footer the tool prints.
5. **Readers: PASS.** Both ran on srv on the stored results with the branch's code, exit 0. `state_exit_read.py` = `state-exit-read.txt` byte for byte (379 lines); `ladder_read.py` = `bank/out/ladder-read.out` byte for byte (115 lines), its gate prints PASS. My temporary folder on srv is removed.
6. **Checks: PASS.** `kb.py check` on the merged tree: 1 109 cards, 0 errors, 5 warnings (all the age of the plan queue). GC and Quality: success on exactly c327a7238.

**The two passages after the last critic round, not reviewed by a critic.**
- § 8.2 «Through the vendor's real book»: all ten model → real pairs, bands, months, sides and the minus / plus split equal `flowall_real.out`.
- § 2.5 «How far the order stands from the 4-minute average price»: **it is not in `flowall_real.out`, and the branch holds no print of it.** I ran the branch's `dist.py` on the stored `skip2.pkl`: all four rows and the 96 trades at 6.99 $ are equal. The «−7 … +5 %» between his average and the engine's centre comes from `skip2.py` and was not rerun.

## Not blocking, fix on the same pass

- `hypothesis-bank.md:5` says § 7.1 and § 8.1 «have no record»; round 3 has reviewed both and their titles say so.
- `state-exit-reading.md:3` says the code waits for the verifier; `t3/tk1125-state-exit` landed at c0f2ed76e.
- Store the print of `dist.py` and `skip2.py` in `bank/out/`.
- `react9_ov.out` and `react9_case.out` are the prints with the rung-order bug (+2 514 where the repaired one has +2 078), and `react9.py:87`, `:105` still carry it; neither output says it is replaced by `react9r_*`.
- § 2.5 «loses 13–23 % of its money in the real book»: the 3 % row loses 12.4 % (+935 → +819), so 12–23.
- The local branch in `macd-two-set` is one commit ahead (b000b977a, not pushed, not judged here).

## Not checked

The study's method and conclusions (critics' rounds), sections of the bank outside the six named, the printed outputs of the other scans, the first page's summary table (§ 1) against its sections.
