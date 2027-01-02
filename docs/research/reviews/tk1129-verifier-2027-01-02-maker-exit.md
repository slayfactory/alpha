# TK-1129 verifier: the maker's exit and the exit gap (2.01.2027)

RETURN t3/tk1129-maker-exit 0296d204a2a0f8241fd28be7407b90da5162c7f3 - texts only; no code change and no new run is asked.

## Repairs
1. `maker-exit.md:4` says the main cell passes the registered rule. That is on the base this branch itself repairs. On the repaired base (`exit-gap/maker-rows.tsv`) February - July is 3375.6 -> 3372.8 $ (v4) and 6974.4 -> 6964.1 $ (C): PS-1581's «gains $ on both spans» is not met. Neither page says so. Write it in lines 3 - 4, at `exit-gap.md:57` and in the card (`TK-1129.md:109`, whose «Next: split the engine's exit difference» is already done).
   `maker-exit.md:65` calls +74 ... +117 | +105 ... +179 $ «the main cell»: the dealt part is +13 | +3 $, the rest is raw lot $ added by hand, neither dealt nor registered.
2. `money-by-ms.md:5,18` (8334 | 4615 $, the 660 door's rows too) and `live-door.md:101` («The base is 4 615 $, not 5 517») stand on the double count, describe the old anchor and have no pointer. One line on each: superseded by `exit-gap.md`, 9466 | 5289 $.
3. `exit-gap.md:46-55`: three registered cells of PS-1582 are not shown (two halves 50 ms; three thirds 50 and 250 ms). Thirds at 250 ms is the largest for C: +47 $ (fall +0.21), C half +59 $, v4 +20 $. And version 4 passes the rule only with the size bound added (February - July -0.9 $ by time, +2.0 $ bound), while PS-1582 says both that the bound is never added into the verdict and that the rule adds it: name this.
4. `maker-exit.md:68`: at this head `maker-exit.sh` gives the repaired base, not `maker-exit/rows.tsv`. Name the old anchor's commit (7f185f297). The repaired years' lot tables are gone from srv (`/root/tk1129-mk/` holds only `gap/`): say that a re-run is needed to trace 5289 | 9466 $.

Small, not blocking: the model sends the rest at T itself, the bot's list (`:60`) waits for the cancel's answer, about 7 ms more, not named; thirds keep 5 $ of the walk, not «at most 3»; the v4 stop column's «unexplained -1» is 0; the engine and reader prices of the two live lots have no stored row or command.

## What holds
- Code: the quote uses prints stamped 2 ms or more before the decision; a fill needs a taker's print a whole step past the price, from arrival to before T; the cancel's own ms are not counted as fills; the stop is watched from the decision and acts first; refused -> market 3 ms + the door later. Parts: the same stop watch, nothing read ahead. `anchor` reads `ctl-lim`; a money directory without it is refused loudly.
- Old arms: 10 coins of February (exact 11 ms pass) and 15 of 19 - 31 December re-run with the branch's binary: 48 of 48 old arms and 51 of 51 `maker` arms give the stored rows byte for byte, both pieces (57 112 arm-lots). New beside them: `ctl-lim-*`; `near10/20` were not in that stored run.
- Numbers: 57 four-number cells, 56 in the tsv, the other (C half, old base) in srv's stored rows. Gap: 25 447 lots, each one's parts add up to 2e-6 $; the year -1171.7 | -2415.2 $; 902 = 674 + 228; the skip 155.75 lots.
- Files: two tsv just over 100 KB (114 and 102 KB), the pages' own rows: fine. No secret, links whole, `kb.py check` 0 errors. Engine, bot and site untouched. GC 53273128854 and Quality 53273128857 green on the head.

## Not checked
The binary on srv is the executor's (08:33 UTC, before the commit), not rebuilt by me. Maker fills were not recounted from raw prints apart from the code. Whether the skip rule is right is the critic's.

Scope vs owner words: the pages answer where the exit loses and what a better sale would give; nothing beyond it is built.
Speed first: no CI or year re-run; 25 coins, two pieces side by side at one thread each, 26 - 55 s a pass.
