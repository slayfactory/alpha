## Plateau of the O2 sign threshold (post-hoc; ×1,5 where d24h ≥ x; ΔΣ A1 / A2 / excess over random A1 / A2; dd A1 / A2)

| x (bp) | set n | ΔΣ A1 | ΔΣ A2 | excess A1 | excess A2 | dd A1 | dd A2 |
|---|---|---|---|---|---|---|---|
| -1000 | 266 | +322.9 | +240.4 | +63.6 | +28.7 | 97.5 | 96.5 |
| -500 | 219 | +291.7 | +242.0 | +74.8 | +72.2 | 97.5 | 96.5 |
| -250 | 200 | +268.8 | +259.0 | +63.7 | +111.2 | 97.5 | 64.3 |
| 0 | 177 | +227.0 | +250.7 | +52.4 | +108.8 | 90.6 | 64.3 |
| 250 | 154 | +203.4 | +246.0 | +55.9 | +118.2 | 88.7 | 64.3 |
| 500 | 131 | +194.4 | +180.9 | +65.6 | +75.0 | 88.7 | 64.3 |
| 1000 | 93 | +88.8 | +154.1 | -4.5 | +78.2 | 90.2 | 64.3 |
| 2000 | 60 | +68.3 | +103.5 | +10.7 | +51.5 | 87.5 | 64.3 |

## Plateau of the O1 skip (d24h < x & lvl7 < y; ΔΣ A1 / A2, stops cut, cut n)

| x | y | cut n | stops cut | ΔΣ A1 | ΔΣ A2 | dd A1 | dd A2 |
|---|---|---|---|---|---|---|---|
| -500 | -500 | 41 | 4 | +50.0 | +5.8 | 66.4 | 64.3 |
| -500 | 0 | 52 | 5 | +45.2 | +11.7 | 66.4 | 64.3 |
| -500 | 500 | 61 | 6 | +17.6 | +39.7 | 66.4 | 64.3 |
| 0 | -500 | 56 | 6 | +69.6 | +76.3 | 66.4 | 33.2 |
| 0 | 0 | 72 | 8 | +4.7 | +68.9 | 66.4 | 33.2 |
| 0 | 500 | 86 | 10 | +13.1 | +79.7 | 44.0 | 30.4 |
| 500 | -500 | 60 | 6 | +64.5 | +68.3 | 69.0 | 33.2 |
| 500 | 0 | 85 | 8 | -9.7 | +44.3 | 69.0 | 33.2 |
| 500 | 500 | 105 | 10 | -25.8 | +31.5 | 58.0 | 31.2 |

## Is d24h just price context? Spearman-like correlation (rank) of d24h with 3-day move m3, NATR30, range rg3

- rank corr(d24h, m3) = -0.07 on 321 trades
- rank corr(d24h, natr30) = +0.06 on 326 trades
- rank corr(d24h, rg3) = -0.19 on 321 trades
- rank corr(d24h, lvl7) = +0.49 on 320 trades

## Strata controls: inside each stratum, d24h ≥ 0 vs d24h < 0 (n, stops of 19, Σ; A1 / A2 Σ)


**m3** terciles cut -1.985 / 22.706

| stratum | d24h ≥ 0 | d24h < 0 |
|---|---|---|
| m3 low | n 53, stops 0, Σ +268.9 (A1 +160.5 / A2 +108.4) | n 54, stops 6, Σ +57.4 (A1 +185.7 / A2 -101.7) |
| m3 mid | n 68, stops 3, Σ +359.6 (A1 +146.2 / A2 +218.5) | n 39, stops 4, Σ -51.5 (A1 -79.0 / A2 +30.8) |
| m3 high | n 51, stops 3, Σ +261.0 (A1 +119.5 / A2 +174.5) | n 56, stops 3, Σ +149.8 (A1 +52.0 / A2 +72.9) |

**natr30** terciles cut 2.679 / 3.620

| stratum | d24h ≥ 0 | d24h < 0 |
|---|---|---|
| natr30 low | n 57, stops 1, Σ +294.2 (A1 +149.5 / A2 +147.9) | n 52, stops 7, Σ -77.0 (A1 +2.8 / A2 -48.1) |
| natr30 mid | n 57, stops 4, Σ +196.5 (A1 +86.8 / A2 +144.6) | n 51, stops 1, Σ +188.3 (A1 +94.0 / A2 +64.3) |
| natr30 high | n 63, stops 1, Σ +426.6 (A1 +217.7 / A2 +208.8) | n 46, stops 5, Σ +44.4 (A1 +61.9 / A2 -14.1) |

## Coin concentration

- O1 set: 72 trades on 55 coins of 186; largest |Σ| coins SIRENUSDT -71.8, BSBUSDT +53.1, LYNUSDT +41.1, AKEUSDT -33.8
- O2 set: 177 trades on 133 coins of 186; largest |Σ| coins GWEIUSDT +71.9, HEMIUSDT +62.0, 4USDT +56.6, GUNUSDT +53.3

## O1 without the two largest stops (both sit in the O1 set)

- two largest stops: SIRENUSDT 2026-02-27 -76.2 (d24h -2986, lvl7 -3242), AKEUSDT 2026-07-31 -64.3 (d24h -420, lvl7 -2671)
- ΔΣ A1 of O1 if those two stops were not in the data: -71.5 (with them +4.7)
- ΔΣ A2 of O1 if those two stops were not in the data: +4.6 (with them +68.9)

## O1 set: other stops (not the two largest) — count and mean

- 6 other stops in O1, mean -31.8 $; stops outside O1: 11, mean -32.5

## O3 by quarter (Σ K5N vs O3)

| quarter | K5N n · Σ | O3 n · Σ | Δ |
|---|---|---|---|
| Q1 | 81 · +272.9 | 67 · +373.8 | +100.9 |
| Q2 | 111 · +378.0 | 82 · +508.8 | +130.8 |
| Q3 | 81 · +410.7 | 66 · +689.0 | +278.3 |
| Q4 | 54 · +49.5 | 40 · +95.8 | +46.2 |

## Calendar: does the OI sign depend on time of day? (entry hour GMT+4 buckets 04–12 / 12–20 / 20–04): share d24h < 0

- 04–12: n 159, share d24h<0 42 %
- 12–20: n 120, share d24h<0 49 %
- 20–04: n 48, share d24h<0 48 %
