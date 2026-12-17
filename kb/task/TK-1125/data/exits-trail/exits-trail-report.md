# TK-1125 trailing stops and exits at the live Kalman centre - the result PER COIN (executor, 17.12.2026)

Seen data 12.12.2025 - 13.11.2026, a description, nothing registered. One coin at a time: the same 8 533 fills as `breaks.py` (frozen variant, 500 $, maker 1.4 / taker 3.5 bps, latency 4 ms), the 600-s hold = the base. The setting of a coin is chosen at the START of each of its episodes from the coin's EARLIER closed fills only (>= 20 closed fills; the gain over the 600-s base, margin 0 $), among all 1 519 options (600-s and no time-out), margin 0 $; all fills of the episode use it. `later` = the episodes that had a fit (>= 20 closed earlier fills of the coin); the first episodes of a coin stay on the 600-s base and are not in the `later` columns. No sums over coins, no averages.

Setting labels: `600s` = cut by the 600-s time-out, `noTO` = no time-out (held to the target or the end of the armed episode); `Tq` = target at q % of the way from the fill to the live Kalman centre (T10 .. T75 short of it, T100 at it, T110 .. T200 past it); `fix xX YY AA` = trail armed at X of the way to the live centre, YY of the best profit given back, age >= AA s; `centre Z..` = trail Z sigma behind the live centre (ratchet); `cross Y..` = armed when the live centre is crossed; `Tq + trail` = half at the target, the rest on the trail.

## Per coin (coins with >= 5 armed episodes first)

| coin | episodes | fills | $ 600-s base, all | episodes later (up / down / same) | setting used most (episodes) | settings used | $ base, later | $ own choice, later | change, later | worst episode, base | worst episode, choice |
|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 (12 / 8 / 0) | 600s T125 (6) | 8 | 350 | -6978 | -7328 | -316 | -6990 |
| ESPORTSUSDT | 22 | 453 | 676 | 19 (8 / 11 / 0) | noTO T200 (18) | 2 | 1172 | -960 | -2132 | -266 | -2357 |
| BULLAUSDT | 21 | 293 | 578 | 18 (12 / 6 / 0) | noTO T200 (16) | 3 | 411 | 1679 | 1268 | -213 | -244 |
| BRUSDT | 18 | 244 | 1552 | 17 (12 / 3 / 2) | noTO hold (17) | 1 | 1713 | 2237 | 525 | -174 | -238 |
| SIRENUSDT | 18 | 526 | 2319 | 17 (8 / 9 / 0) | 600s T200 (8) | 3 | 2195 | 1909 | -286 | -2 | -353 |
| UAIUSDT | 18 | 181 | -264 | 17 (9 / 6 / 2) | noTO hold (8) | 6 | -410 | 474 | 884 | -389 | -336 |
| AKEUSDT | 17 | 535 | 936 | 16 (9 / 7 / 0) | noTO T200 (10) | 4 | 898 | 1628 | 731 | -387 | -575 |
| SKYAIUSDT | 17 | 599 | 703 | 16 (7 / 7 / 2) | noTO hold (11) | 3 | 581 | 435 | -146 | -79 | -276 |
| BLUAIUSDT | 16 | 181 | 158 | 11 (5 / 3 / 3) | noTO hold (7) | 2 | 103 | -5 | -108 | -15 | -192 |
| LABUSDT | 15 | 133 | 179 | 14 (5 / 3 / 6) | noTO hold (13) | 2 | 144 | 248 | 104 | -322 | -377 |
| BTRUSDT | 13 | 265 | 353 | 11 (8 / 2 / 1) | noTO hold (10) | 2 | 516 | 931 | 415 | -125 | -53 |
| AGTUSDT | 11 | 143 | 70 | 7 (3 / 4 / 0) | noTO T10 + fix x0.1 Y0.75 A0 (2) | 6 | 1 | -253 | -254 | -202 | -816 |
| EVAAUSDT | 11 | 76 | 57 | 5 (3 / 2 / 0) | noTO hold (3) | 3 | -29 | -245 | -216 | -45 | -166 |
| JCTUSDT | 11 | 67 | 62 | 5 (5 / 0 / 0) | noTO hold (5) | 1 | -41 | 641 | 682 | -79 | 20 |
| TRADOORUSDT | 11 | 187 | 946 | 9 (6 / 3 / 0) | noTO T200 (9) | 1 | 403 | 958 | 555 | 4 | 2 |
| XNYUSDT | 11 | 57 | 188 | 7 (5 / 2 / 0) | noTO T200 (5) | 2 | 122 | 296 | 175 | -7 | -0 |
| BEATUSDT | 10 | 54 | -50 | 6 (6 / 0 / 0) | noTO hold (6) | 1 | 20 | 197 | 177 | -31 | 10 |
| CLOUSDT | 10 | 71 | 265 | 6 (4 / 2 / 0) | noTO T200 (6) | 1 | 125 | 77 | -48 | -10 | -79 |
| NAORISUSDT | 10 | 82 | 320 | 7 (4 / 3 / 0) | 600s T110 (5) | 3 | 216 | 182 | -34 | -57 | -35 |
| PIPPINUSDT | 10 | 111 | 7 | 9 (2 / 7 / 0) | noTO T200 (8) | 2 | -226 | -1092 | -866 | -194 | -792 |
| FHEUSDT | 9 | 52 | 849 | 7 (2 / 3 / 2) | 600s T75 (2) | 4 | 369 | 424 | 55 | -14 | -14 |
| MUSDT | 9 | 60 | 258 | 5 (2 / 3 / 0) | noTO T200 (5) | 1 | 47 | 134 | 88 | -150 | -191 |
| ZEREBROUSDT | 9 | 49 | 686 | 5 (3 / 2 / 0) | noTO T150 (3) | 2 | 418 | 698 | 280 | 40 | 2 |
| 4USDT | 8 | 37 | 130 | 4 (1 / 3 / 0) | noTO T200 (4) | 1 | 45 | 102 | 57 | 1 | -31 |
| HUSDT | 7 | 42 | 349 | 2 (2 / 0 / 0) | noTO T110 (2) | 1 | 74 | 117 | 43 | 20 | 24 |
| PLAYUSDT | 7 | 50 | 180 | 4 (1 / 3 / 0) | noTO cross Y0.5 A0 (2) | 3 | 144 | 99 | -46 | -65 | -42 |
| TAKEUSDT | 7 | 58 | -309 | 5 (2 / 3 / 0) | noTO fix x0.5 Y0.25 A0 (3) | 3 | -83 | 62 | 145 | -157 | -62 |
| ARIAUSDT | 6 | 461 | 209 | 4 (0 / 4 / 0) | 600s T125 (2) | 3 | 578 | 400 | -178 | 12 | -39 |
| BANKUSDT | 6 | 78 | 378 | 4 (3 / 1 / 0) | noTO T200 (2) | 3 | 444 | 653 | 209 | 20 | 30 |
| BASUSDT | 6 | 41 | 2 | 2 (2 / 0 / 0) | noTO fix x0.5 Y0.25 A30 (1) | 2 | -2 | 46 | 48 | -18 | 18 |
| BLESSUSDT | 6 | 27 | 26 | 1 (0 / 1 / 0) | noTO T110 (1) | 1 | 9 | -0 | -9 | 9 | -0 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 2 (2 / 0 / 0) | noTO T200 (2) | 1 | 163 | 362 | 199 | 17 | 35 |
| POWERUSDT | 6 | 121 | -418 | 3 (1 / 1 / 1) | noTO hold (3) | 1 | 131 | 302 | 171 | -3 | -48 |
| HANAUSDT | 5 | 20 | 99 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| ICNTUSDT | 5 | 114 | 82 | 2 (1 / 1 / 0) | noTO hold (2) | 1 | 72 | 211 | 139 | -17 | 54 |
| IRYSUSDT | 5 | 46 | 533 | 1 (0 / 1 / 0) | noTO T150 (1) | 1 | 41 | 19 | -22 | 41 | 19 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| LYNUSDT | 5 | 74 | 313 | 2 (2 / 0 / 0) | 600s T125 (1) | 2 | 62 | 209 | 146 | -48 | 36 |
| MYXUSDT | 5 | 36 | 52 | 3 (1 / 2 / 0) | 600s fix x0.1 Y0.25 A30 (3) | 1 | 47 | 31 | -16 | 7 | -3 |
| PROMUSDT | 5 | 46 | 27 | 3 (2 / 1 / 0) | 600s fix x0.1 Y0.5 A30 (3) | 1 | 10 | -3 | -13 | -29 | -10 |
| PTBUSDT | 5 | 108 | 202 | 2 (1 / 1 / 0) | noTO T200 + fix x0.1 Y0.75 A1 (2) | 1 | 258 | 350 | 92 | 42 | 12 |
| SYNUSDT | 5 | 100 | 131 | 4 (2 / 2 / 0) | noTO T200 (3) | 2 | 85 | 76 | -8 | 8 | 1 |
| TACUSDT | 5 | 44 | 577 | 3 (2 / 1 / 0) | noTO hold (3) | 1 | -132 | -645 | -513 | -156 | -690 |
| TAUSDT | 5 | 28 | 78 | 1 (1 / 0 / 0) | noTO T200 (1) | 1 | 1 | 4 | 3 | 1 | 4 |
| DEXEUSDT | 4 | 185 | 134 | 3 (2 / 1 / 0) | noTO hold (3) | 1 | 152 | 142 | -10 | -113 | -341 |
| EPICUSDT | 4 | 130 | 137 | 2 (0 / 2 / 0) | 600s T200 + fix x0.1 Y0.25 A30 (1) | 2 | 318 | 153 | -165 | 157 | 58 |
| HEIUSDT | 4 | 12 | 30 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| HEMIUSDT | 4 | 408 | 199 | 3 (1 / 2 / 0) | noTO hold (1) | 3 | 120 | 178 | 58 | -19 | 16 |
| KOMAUSDT | 4 | 39 | 364 | 1 (1 / 0 / 0) | 600s T200 (1) | 1 | 101 | 149 | 48 | 101 | 149 |
| NFPUSDT | 4 | 176 | -73 | 1 (0 / 1 / 0) | noTO hold (1) | 1 | -180 | -5745 | -5565 | -180 | -5745 |
| QUSDT | 4 | 136 | 128 | 1 (1 / 0 / 0) | noTO T200 (1) | 1 | -55 | 33 | 88 | -55 | 33 |
| SWARMSUSDT | 4 | 110 | 188 | 3 (3 / 0 / 0) | 600s T200 (2) | 2 | -65 | -16 | 49 | -121 | -86 |
| TLMUSDT | 4 | 31 | 19 | 3 (2 / 1 / 0) | noTO hold (3) | 1 | -20 | 16 | 36 | -15 | -32 |
| TRUTHUSDT | 4 | 38 | 61 | 1 (0 / 0 / 1) | noTO hold (1) | 1 | 94 | 94 | -0 | 94 | 94 |
| 1000RATSUSDT | 3 | 11 | -20 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| AIOTUSDT | 3 | 27 | 326 | 1 (0 / 1 / 0) | noTO T150 (1) | 1 | 105 | 20 | -85 | 105 | 20 |
| ARCUSDT | 3 | 10 | 114 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| BARDUSDT | 3 | 36 | -31 | 2 (0 / 2 / 0) | noTO T100 (1) | 2 | 6 | -5 | -11 | 2 | -7 |
| ONEUSDT | 3 | 94 | 22 | 2 (2 / 0 / 0) | noTO hold (2) | 1 | 38 | 82 | 44 | 2 | 22 |
| RESOLVUSDT | 3 | 17 | 43 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| TUTUSDT | 3 | 62 | 171 | 2 (2 / 0 / 0) | noTO hold (2) | 1 | 254 | 423 | 169 | 44 | 46 |
| USELESSUSDT | 3 | 26 | 25 | 1 (1 / 0 / 0) | noTO hold (1) | 1 | -2 | 22 | 24 | -2 | 22 |
| VELVETUSDT | 3 | 15 | 84 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| XPINUSDT | 3 | 10 | 10 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| 币安人生USDT | 3 | 7 | 47 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| ACTUSDT | 2 | 4 | 27 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| AIOUSDT | 2 | 16 | -8 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| APRUSDT | 2 | 15 | -111 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| ASRUSDT | 2 | 7 | -40 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| BUSDT | 2 | 39 | 60 | 1 (1 / 0 / 0) | noTO T200 (1) | 1 | -3 | 12 | 15 | -3 | 12 |
| CUSDT | 2 | 8 | -23 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| MITOUSDT | 2 | 3 | -5 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| ONGUSDT | 2 | 26 | 14 | 1 (1 / 0 / 0) | noTO hold (1) | 1 | 1 | 20 | 19 | 1 | 20 |
| RIFUSDT | 2 | 13 | -13 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| SCRUSDT | 2 | 7 | -4 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| SOPHUSDT | 2 | 4 | 31 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| TOWNSUSDT | 2 | 9 | 29 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| TSTUSDT | 2 | 10 | -56 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| UBUSDT | 2 | 80 | 81 | 1 (0 / 1 / 0) | noTO hold (1) | 1 | 7 | -49 | -56 | 7 | -49 |
| VANRYUSDT | 2 | 13 | 60 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| VICUSDT | 2 | 5 | 15 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| ZILUSDT | 2 | 10 | -23 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| 1000000BOBUSDT | 1 | 6 | -29 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| AERGOUSDT | 1 | 1 | -0 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| ALLOUSDT | 1 | 3 | 5 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| AVAAIUSDT | 1 | 6 | 38 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| BANUSDT | 1 | 3 | 6 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| COAIUSDT | 1 | 2 | 4 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| CTSIUSDT | 1 | 1 | 2 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| GTCUSDT | 1 | 2 | -9 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| HMSTRUSDT | 1 | 1 | -3 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| LIGHTUSDT | 1 | 4 | -9 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| LSKUSDT | 1 | 4 | 32 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| LUMIAUSDT | 1 | 1 | -22 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| NILUSDT | 1 | 5 | 49 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| PIXELUSDT | 1 | 3 | -8 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| PORTALUSDT | 1 | 2 | 0 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| SCRTUSDT | 1 | 10 | 187 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |
| STORJUSDT | 1 | 22 | 67 | 0 (0 / 0 / 0) | the 600-s base only (0) | 0 | 0 | 0 | 0 |  |  |

**Coins where the coin's own choice beat its base on its later episodes: 34 of 59** (lost to it: 24; the same: 1). Of the 42 coins with >= 5 armed episodes that had a later episode: 24 beat their base, 18 lost to it.

Blind check (a random setting per episode from the same options, no fit, 200 draws; same coins, same later episodes): coins beating their base = 22 / 26 / 31 (5th / 50th / 95th percentile of the draws) of 59; with the 600-s options only 18 / 22 / 27; draws with at least the observed 34: 0 of 200. This is the weaker null; the verifier's blind check, the chosen settings shuffled across the episodes (1 000 draws), gives 30 / 35 / 39 coins beating the base (p5 / p50 / p95), so 34 of 59 sits at the median: the per-coin choice shows no signal over a shuffle.

Casebook (episode by episode in time order, every coin): `casebook-all-m0.csv`; coins with >= 5 episodes in `casebook.md`. Other choices: `percoin-all-m100.csv` (margin 100 $), `percoin-600s-m0.csv` (600-s options only). Rule-level sums (the 1 805, wins cut, at a wick vs far): `rules-detail.md`, `rules-h600.csv`, `rules-hend.csv`.

## Reconcile (the replay against what is stored)

| check | value |
|---|---|
| fills | 8533 |
| tape ok (entry print found, path read) | 8533 |
| path ends: episode end / tape end / gap | 8396 / 20 / 117 |
| filter warm-up < 1 h before the fill | 0 |
| base net recomputed from p_in / p_out / how: max |diff| bps | 0.0 |
| time-out fills (how 2): my 600-s print equals the stored exit time and price | 3127 of 3127 |
| fills with the best open profit >= +10 bps after fees that closed in minus (1 805 in breaks.py) | 1805, -31571.70 $ |
| fills that reached +10 bps after fees (8 222 in breaks.py) | 8222 |
| resting fills: my live centre of the fill second equals the stored centre within 1 tick | 5840 of 5840 |
| resting fills: ... within 1e-6 of the price | 5831 of 5840 |
| virtual fills: ... within 1 tick (the decision second can be earlier) | 1824 of 2693 |
| fills without a way to the live centre at the fill (D <= 0: no x-trail, no target at arming) | 16 |
| earliest target exit after the fill, ms (>= 4 by construction) | 4.0 |
| earliest stop exit after the fill, ms (>= 8: the decision print >= 4 ms, the order 4 ms later) | 8.0 |
| target exits within 20 ms of the fill, all q: taker (marketable when placed) / maker | 3416 / 3841 |
| stop exits within 20 ms of the fill, all trails | 23831 |
| base exits within 20 ms of the fill (600-s base: how 0 maker / how 1 taker) | 382 / 175 |
| target exits that were marketable when placed (taker) / maker, all q | 21991 / 51527 |
| target exits per q (maker + taker, within the path) | 0.1: 8435, 0.25: 8350, 0.5: 8265, 0.75: 8222, 1: 8192, 1.1: 8182, 1.25: 8148, 1.5: 8018, 2: 7706 |
