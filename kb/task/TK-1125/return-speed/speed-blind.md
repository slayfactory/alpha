# H-587 blind counts (a grid = sum of four / 4; no print after a send was read)

| stratum | orders left out | orders kept | orders no mark | orders refused | lots left out | lots kept | lots no mark | lots refused | different sends filled, left out / kept | lots at the border 0.01, left out / kept | extreme <= 4 ms old, of 100 lots | detectable ratio, 80 % power (model: kept share 0.2; clustering x 1 / x 1.5) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | 1614.8 | 1350.5 | 159.0 | 0.0 | 774.8 | 454.0 | 22.0 | 0.0 | 787 / 467 | 612.5 / 616.2 | 65 | 1.35 / 1.43 |
| long | 856.0 | 708.8 | 72.0 | 0.0 | 394.5 | 221.8 | 7.0 | 0.0 | 399 / 229 | 309.5 / 306.8 | 67 | 1.50 / 1.62 |
| short | 758.8 | 641.8 | 87.0 | 0.0 | 380.2 | 232.2 | 15.0 | 0.0 | 388 / 238 | 303.0 / 309.5 | 63 | 1.50 / 1.61 |
| fine step | 406.0 | 388.2 | 26.0 | 0.0 | 226.2 | 145.8 | 4.0 | 0.0 | 228 / 148 | 195.5 / 176.5 | 75 | 1.64 / 1.79 |
| coarse step | 1208.8 | 962.2 | 133.0 | 0.0 | 548.5 | 308.2 | 18.0 | 0.0 | 559 / 319 | 417.0 / 439.8 | 61 | 1.42 / 1.52 |
| 2026-10 | 601.2 | 512.8 | 47.0 | 0.0 | 297.5 | 182.5 | 6.0 | 0.0 | 301 / 185 | 240.5 / 239.5 | 68 | 1.56 / 1.70 |
| 2026-11 | 395.0 | 408.5 | 50.0 | 0.0 | 163.2 | 117.2 | 6.0 | 0.0 | 164 / 121 | 141.2 / 139.2 | 75 | 1.74 / 1.91 |
| 2026-12 | 618.5 | 429.2 | 62.0 | 0.0 | 314.0 | 154.2 | 10.0 | 0.0 | 322 / 161 | 230.8 / 237.5 | 57 | 1.59 / 1.72 |

The mark over the orders: third borders 0.000 / 0.613, share under 0.244: 54 of 100.
