# TK-1125 verifier: `t3/tk1125-runs` (22.12.2026)

Head `a3ba7cfab239ba39d19e6abcc281359d242e17d8`, 50 files, +3 931 -23. **Verdict: RETURN, two items of one line each, both in documents. The numbers of the five readings stand: more than 20 on each page compared with their tables, one is off (a remark).**

## To fix
1. **`blow-elsewhere-prereg.md` does not say that it is not registered.** It is headed «protocol», «Written 22.12.2026 before any money of these trades was read». The only hint is a half sentence in § 4 («is written here before the registration»). The registered protocols beside it (`blow-map-prereg.md`, `touch-prereg.md`, `blow-follow-prereg.md`) carry no PS number in their heads either, so a reader cannot tell this one from them, and the card calls it «Running». One line under the title is enough: a draft, not registered, no PS number, the count of N is missing.
2. **`spec-v6-reading.md` line 34 has two Russian sentences of our own, outside quotes** («со стопом 1 % от средней лестница даёт …», «Ни один вариант лестницы не проходит планку 1 к 1 в деньгах»). Repository documents are English (В-248). Their numbers are right. It is the only such place in the added lines of the branch.

## 1. The numbers against the tables

| page | table on srv | compared | off |
|---|---|---|---|
| `blow-map-reading.md` | `map-read/out/` own, slow, five, rings | both mains, the centre, the mean of the eight, all 24 ring figures, five rings of time, «5 % and more» with its sides | 0 |
| `touch-reading.md` | `touch/read/` d, rule | F5, F14, F7, the second look, the ways to -3 %, § 3 at both stops | 0 |
| `blow-follow-reading.md` | `follow-read/step1/` cells, delay, pair | the six main rows whole, 0 of 444, 18 bands, the one end above +0.2 R, 40 % wins, the delays, `r12` against `e12` | 1 |
| `pause-reading.md` | `pause/read/levels.tsv`, `pause/split.txt`, `walk.tsv` | both mains, the nine rows of § 3, the four shares of § 4, the 1.5 % rows, the loss at the stop, the untouched trades | 0 |
| `spec-v6-reading.md` | `spec6/read/levels.tsv` | both mains, X5, X7, X9, X11, X14 - X13, the six rows of the stops, the ladder and `1×500` with 1 % and 3 % | 0 |

- The one off: «The loss is 0.13 - 1.40 % of the planned lot a trade». The table gives 0.12 - 1.35 % of the planned lot, 0.13 - 1.36 % at a fixed 500 $. The medians (0.32 - 0.44 %) are right.
- Figures the pages credit to the critic (sales at 0.25 - 1 s, middle to middle, the 336 $ of the 5 s window) stand in the critic's records, not in a table: not counted again here.

## 2. The scripts
All six compile, no key, no path of a secret, no tape or tick store read.
- `bare_cells.py`, `blowmap_cells.py`, `pause_cells.py` write cell files. `pause_gates.py` and `rr_gate_c.py` compare stored lists and print counts, no dollar.
- **`pause_split.py` is not «glue nothing rests on»:** § 3 of the pause page takes from its `split.txt` the mean / 95 % / worst loss at the stop, the column «at 5 $ a mean stop» and the money of the untouched trades. It is a table of a stored walk, which В-339 leaves to Python, so it is no finding. I counted the loss at the stop (eight rows, shorts) and the untouched trades (four rows, both sides) again from `walk.tsv` with my own lines: equal.

## 3. The rest
- `blow-elsewhere-prereg.md` claims no result: its figures are those of the listed coins and the critic's estimate of the power; the three answers are open.
- `python tools/kb.py check` on the merge with master: 0 errors, 5 warnings.
- CI on exactly this head: GC success, Quality success. The Rust of the head equals master with map-read (30030b4c4) in it: 0 lines of difference.
- Merge without a conflict: on origin/master 56a2bf9d0, on a local landing of map-read, and after touch b88d16190 as well.

Remarks, none is a condition:
- `touch-reading.md`: «win / loss 0.75 on A» of the -3 % stop is the shorts' figure; the longs' is 0.77.
- `pause-reading.md`: the 95 % loss of `a1-p3` (8.5) is a nearest rank on 355 stops; interpolated it is 6.5. The other rows do not depend on the way.

Not checked: the critic's own counts; `risk-reward-reading.md` (outside the five); the protocols beyond their status lines.

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» - the readings answer the forms with a stop and leave the other place to a protocol; no strategy is claimed
Speed first: seconds from stored tables; no engine run, no lock, nothing built or downloaded

RETURN t3/tk1125-runs a3ba7cfab239ba39d19e6abcc281359d242e17d8
