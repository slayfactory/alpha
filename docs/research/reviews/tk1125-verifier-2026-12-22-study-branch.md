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

# Re-check @ c49a29a25, 22.12.2026

Verdict: **RETURN**, the same rule (`В-339`). Everything I listed in B1 is out; my list was too short, and the bank now says a pass is out of the trunk that is still in the branch.

Scope vs owner words: his order «я писал всё в раст» is met for the 34 files and not for the 27 below; § 7.3 follows «нет тут надо конкретно разобраться как убрать лавины» and says plainly that it does not remove avalanches.
Speed first: no run on srv or on the PC; the prints were read, each check under a minute.

## Blocking

**R1. Python passes left in the branch. My miss:** in round one I searched only for the tick store and what imports it. The rule also names a pass over the tape, a walker and a backtest. By that measure 27 more files belong out. All 27 are in the tag `archive/tk1125-python-scans-20261222`, equal to the branch, so one `git rm` loses nothing:
- raw market data, 8 files in `bank/scripts/`: `obq.py`, `obq_b.py` (replay of the vendor's full order book, message by message), `tard1.py`, `fullbook.py`, `fullbook2.py`, `ob_cmp.py` (Tardis quotes and depth), `slip.py`, `feat4.py` (Binance depth archives);
- entries and exits replayed bar by bar on saved price paths, 19 files: `exit-scan/` ex, ex1 – ex8, exw; `turn-entry/` imp, late, real, stops, trig, trig2; `bank/scripts/` med_ctl, side_read, trig2.

May stay: the critic's scripts (`idea-scan-critic/`), download glue (`chft.py`, `micro.py`), cell generators, the two readers, and scripts that only tabulate stored results (`*_read.py`, `*_real.py`, `*_list.py`, `dep*.py`, `creep*.py`, `lastbook.py`, `bookpx.py` and the like). This is the whole list; I will not add to it for the files of this head.

**R2. `hypothesis-bank.md:9` is not true as written.** It names «the book walk `obq.py` / `bookpx.py`» among the passes and then says «The 38 files are out of the trunk». `obq.py`, `obq_b.py` and `bookpx.py` are in the branch. After R1 only `bookpx.py` stays: say so and correct the count.

## In order

- **B1 as listed:** all 34 files gone; 37 scripts and 2 prints deleted, `react10.py` never in this head; 39 of 39 deleted files are in the pushed tag, equal to c327a7238. No file outside `idea-scan-critic/` names the tick store or imports one that does.
- **B2:** the `В-339` line stands at the top of the bank, with the tag, the srv path and the Rust path.
- **Small fixes:** all five applied (the state line, the landed code, `dist.out` and `skip2.out`, the two prints with the rung-order bug, 12–23 %). `skip2.out` also gives the −7 … +5 % I had left open (10th and 90th percentile −6.75 and +4.94).
- **Removed files named in the text:** the READMEs point to the tag. The bank names `react4`, `react5`, `react7`, `react7b`, `react9`, `ladder1`, `lstop`, `brk`, `skip2` as sources in their sections; line 9 covers them.
- **§ 7.3 and A1c against the prints:** every number is in `react10_real.out`, `react10_read.out` or `creep2.out`; the table rows were read in their own row. «Every X from 0.5 to 1.5 % is better in all five books, with one limit, three and all»: 60 of 60 differences are above 0 as points. § 7.3 says «not reviewed» in its title, and line 5 says it has no record.
- **Merge:** `origin/master` e1bd00282, no conflict, 236 files added, 0 changed, 0 deleted, all inside the four named places. `kb.py check` on the merged tree: 1 109 cards, 0 errors. No secret value, largest file 57 KB.
- **CI on c49a29a25:** GC and Quality were still running when this was written, so not judged.

## Not blocking, wording of § 7.3 (for the critic and the same commit)

- **A1c: «difference +1 828 [946..2 676], three months of three».** True for the level (+576 +530 +532), not for the difference: +1 143 +754 **−68**. In December the rule at 1 % earns less than the standing ladder in all five books with all rungs (−68, −211, −181, −329, −292).
- «The 200-ms distance earns more in every step»: `creep.out` (model) has two steps down, −0.85 → −0.99 $ and 5.52 → 2.54 $ a position.
- Months are cut by the date of the first fill here and by the run's block in § 7.1 and § 8.2, so the same row reads −567 −416 +793 there and −567 −224 +600 here. One sentence is missing.

## Not checked

`lastbook.out` and the text on it, the method of § 7.3 (the critic has it), CI to its end.

# Re-check @ ab9f87501, 22.12.2026

Scope: the diff c49a29a25..ab9f87501, references, merge, `kb.py check`, CI. Nothing else was read again.

Scope vs owner words: his order «я писал всё в раст» is met: no research pass, walker or backtest in Python is left in the branch outside the critic's check scripts; the bank says in his words what was done against it.
Speed first: n/a — nothing ran but the text checks; each under a minute, CI waited for in the background.

- **R1: done.** 27 files deleted, exactly the list, 27 of 27 equal to the pushed tag; 3 files changed, all text. A search of the remaining 72 non-critic scripts for the tick store, vendor hour files, Tardis windows, depth archives, saved price paths and compiled loops finds only `chft.py` and `micro.py`, which fetch files.
- **R2: done.** `hypothesis-bank.md:9` names the three kinds of passes, 64 scripts (37 + 27) out of the branch, the tag and the srv path, and why `bookpx.py` stays.
- **Wording: done.** A1c gives level and difference apart (+576 +530 +532; +1 143 +754 −68); the two steps down, the month rule and the December line of the five books equal `creep.out` and `react10_real.out`.
- **References: done.** Every removed script still named in a README or in the bank stands beside the tag. `blow-entry-prereg.md:74` names `obq.py`; it is the registered text of PS-1464 and must stay as it is.
- **Merge: done.** `origin/master` e1bd00282, no conflict, 209 files added, 0 changed, 0 deleted, all inside the four named places. `kb.py check` on the merged tree: 1 109 cards, 0 errors.
- **CI: done.** GC (run 50970893661) and Quality (run 50970893580): success on exactly ab9f875015cc6720711b5145b61406359db0df1c. Master and the branch head had not moved when they ended.

Verdict: **LAND** `t3/tk1125-two-set-run` ab9f875015cc6720711b5145b61406359db0df1c. It covers the documents and prints as a record of scans on seen days, not the trading conclusions; § 7.3, the real-book table of § 8.2 and the distance table of § 2.5 have no critic record yet and say so.
