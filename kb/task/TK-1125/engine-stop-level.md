# TK-1125: the stop on its exact level; a delay of the stop's order alone

Owner: «нет тут надо конкретно разобраться как убрать лавины» · «все долэно быть на раст за исключением мелких скриптов».

## Changed (branch `t3/tk1125-stop-level`)
- One trigger, `walk::stop_hit` / `stop_edge`: at or through the level within 1e-12 of it. Asked by the base walk (also its second-skip), the MACD exit (and its test reference), the `sr=a` early check and the risk exits (`rx`, moved and stepped stops included). `rx` level labels (`touches`) keep their own 1e-9.
- Key `sl` = ms added to the stop's order only (0 .. 10000, default 0). The trigger does not move; a signal whose order fills before the stop's fill wins (the stop's order fills at the first print of its own side from the time it is in the book). If the stop's order had left before that signal was decided, «the order is sent» reads the stop's time (`Shape::stop_sent`, the earlier of the two): a later rung does not walk the lot again. `sl` = 0: unchanged.
- `sl` is refused: without a stop (`ihs` = 0 and no `rx`), and with `rx` other than `b` (those forms rest a target or move the stop; the delayed order is not raced against them).
- With `mx=0|2` a resting take that fills inside the wait wins, as it did with `ml`.
- Old tests: two expected triggers read `stop_hit`; the walk fingerprint is now `c31ad6c75913b4b1` (their synthetic stops are products that sit on a print's level).

- Tests added on the verifier's remarks (`stop_line_*`, five): a level off by the last bit under `rx=b` and at the check before the exit order's arrival; a stop crossed after a break keeps `sl`; a break inside the wait of an early stop wins; a ladder of two lots whose first stop order left before the second fill. Red check: see `event-bars.md` § 6.

## Probe (srv `/data/tk1125/stop-level/`, unit `tk1125-stoplevel`, 2026-12-22)
Cells `q-be4-w1000`, `a-be4-w1000` of the blow map, four grids, binary `bin/stop.75eeb57a` (md5 `75eeb57a29e5cc86816fc0dac3c8f208`, built at `b9e2350d0`; later commits touch tests and this note only). Wall 55 / 34 / 51 / 54 s (grids 0 / 500 / 250 / 750), four rows each.

**`sl` = 0 against the stored run: 0 lots changed** of 1 588 (two cells x four grids); all 22 tsv tables of both cells are equal row for row. So no lot of these two cells was missed by the last bit: the fix is shown by the tests, not by these data (the PARTIUSDT case is in another set, not re-run).

$ (sum of four grids / 4):

| cell | side | stored = `sl` 0 | `sl` 150 |
|---|---|---|---|
| q-be4-w1000 | long | 131.53 | 149.62 |
| q-be4-w1000 | short | 344.67 | 376.91 |
| q-be4-w1000 | both | 476.21 | 526.54 |
| a-be4-w1000 | long | 22.01 | 57.38 |
| a-be4-w1000 | short | 437.77 | 466.63 |
| a-be4-w1000 | both | 459.78 | 524.01 |

`sl` 150: lot-grids with another exit: q 770, a 802 of 1 588 (the same entries); in 5 (q) and 5 (a) of them the signal filled inside the wait.

md5: `run-stop.sh` `ab7f9f947eb9ec00550fcbd3b283801b`, `compare.py` `1e764f5d116f15ca3fe2b7369adc70ff`, `compare.txt` `1ff7d1470e99fb10ff03ad4ccecd106b`; `cells-p{0,250,500,750}.tsv` `cb089cfe…`, `b7402a9c…`, `3a2472b1…`, `c899cbd6…`; `run/p{0,250,500,750}/fills.tsv` `f4ca113d…`, `31b3c702…`, `420149d6…`, `2e1da598…`.
