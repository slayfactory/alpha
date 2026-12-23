# TK-1125: the order short of the extreme (PS-1515, H-508)

Owner: «пока продолжай покать перекапывать» · «500 одна лимитка» · «проверь еще с ебаным шагом цены монеты» · «запрещено пользоваться пересидкой как взломом системы».

## Blind first (written and pushed before any $ was opened)
Run `tools/p42/tk1125/short/run.sh` on srv, binary `86e118ae` (commit `8cbdf80ab`), four grids, every contract without LYNUSDT, 1 Oct - 18 Dec 2026, step of the day before. Cell 1504 = `thin-window/run-db` byte for byte on 4 of 4 grids (1 325 / 1 317 / 1 323 / 1 318 lots). All numbers a grid (measured).

| fine step | base 0 | 0.1 (main) | 0.3 | 0.5 | 1.0 |
|---|---|---|---|---|---|
| orders live | 879.5 | 879.5 | 880.5 | 881.5 | 879.5 |
| filled / never filled | 413 / 466.5 | 438.75 / 440.75 | 463 / 417.5 | 491.5 / 390 | 579 / 300.5 |
| post-only sends refused | 117 | 255 | 266 | 282 | 385 |
| lots kept / new / lost | 413 / - / - | 408 / 30.75 / 5 | 407 / 56 / 6 | 404 / 87.5 / 9 | 390 / 189 / 23 |
| new less lost (gate) | - | **25.75** (>= 10; break-even 13) | **50** (>= 31; 38) | 78.5 | 166 |
| new in Oct / Nov / Dec | - | 20.75 / 4 / 6 | 36.25 / 8.25 / 11.5 | 53 / 16.75 / 17.75 | 100.5 / 44.75 / 43.75 |
| lots with no room in 500 $ (new ones) | 6.75 | 8.75 (1) | 9 (1) | 7 (1) | 10.5 (2.5) |

- **Gate passed for 1731 and 1732**: the $ are opened.
- Every contract: 1 320.75 lots; 0.1 % adds 122.25 and loses 12 (new in Nov 28.25, Dec 51.5); the price does not move after rounding in 249.25 of 3 311 orders (7.5 %), fine step none.
- How far short of the extreme the 466.5 unfilled fine-step orders of the base turned: a third within 0.75 %, two thirds within 1.59 % (other steps 0.89 / 1.80 %); under 0.1 / 0.3 / 0.5 / 1.0 %: 44.75 / 75.25 / 105.25 / 209.
- All tables: `short-of-extreme/short-blind-*.tsv`.
