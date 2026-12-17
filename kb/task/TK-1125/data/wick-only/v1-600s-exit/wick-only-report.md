# TK-1125 the wick-only ladder: the result PER COIN (executor, 17.12.2026)

> **v1: this run's exits are the 600-s exit of the variant and the live-centre / 75 % targets that still carry the 600-s time-out.** The owner's 17.12 remark «короче. нужно четкое обоснование для таймаута. он не может просто так быть» came after this run: the time-out is not justified here by a measurement; v2 (no time-out, and the coin's own p90 time to half back as a reasoned one, per coin with and without) is NOT DONE, see the card section «Wick-only ladder» and Next.


Seen data 12.12.2025 - 13.11.2026, a description, nothing registered. One coin at a time; a count of coins is the only cross-coin line, no total and no average is a headline. Selector as the levers base (top 20 by 3-h NATR, 24-h volume >= 1 M$, armed 24 h after a catalogue wick), the FROZEN variant of each armed window, 500 $ a position, maker 1.4 / taker 3.5 bps, latency 4 ms. Owner: «я сколько раз сказал не приводить средние числа и что мы в рамкых одной монеты смотрим стратегию?» · «надо хотя бы последний или предпоследний месяц» · «рисунок монеты не должен повторяться. если на монете были всплески они с какой то вероятностю да будут в будущем».

The settings are LIVE rules: rungs at fixed multiples of the live MAD sigma below / above the live Kalman centre (re-pegged every second), armed while the range of the last 1 s / 10 s of prints is >= k x the live sigma (the same numbers for every coin), exits at the 600-s base, at the live centre, at 75 % of the way to it. Nothing is chosen from the coin's earlier bursts or from money; one row (the reference) keeps the earlier-bursts idea. 32 settings in `settings.csv` (every one counted as a trial). Headline setting (the first live row, fixed before the run): **live: ladder A (40, 55, 80) sigma, moving (1-s range >= 1.5 sigma), 600-s exit**.

## The count over coins (the only cross-coin line)

- All fills, 12.12.2025 - 13.11.2026: coins with a headline fill 66 of 99 in the table; up 48, down 18; episodes up 155, down 65; beat their own base 13. At a wick: 20 coins, 18 up / 2 down; far from a wick: 63 coins, 45 up / 18 down. Reference row (the earlier bursts): 44 coins up / 19 down.
- Null (a random setting of the 24 live rows per episode, 1000 draws, p5 / p50 / p95): coins up 48 of 66 (null 39 / 43 / 47, draws with at least this 34 of 1000); beat their base 13 of 66 (null 11 / 13 / 15, draws with at least this 590 of 1000)
- Last two months 14.09 - 13.11.2026: coins with a headline fill 25 of 53; up 19, down 6; episodes up 35, down 16; beat their own base 6. At a wick: 4 coins, 4 up / 0 down; far: 22 coins, 16 up / 6 down; reference 17 up / 4 down.
- Null, last two months: coins up 19 of 25 (null 13 / 15 / 18, draws with at least this 22 of 1000); beat their base 6 of 25 (null 3 / 4 / 6, draws with at least this 86 of 1000)

## Per coin, all fills (coins with >= 5 headline episodes first)

Columns: episodes = the coin's armed episodes with a fill under any setting / under the base / under the headline; at a wick = fills within 2 s of a catalogue wick extreme (fills, $), near = 2 s - 10 min, far = farther than 10 min; null p5 / p50 / p95 = the coin's $ when each of its episodes gets a random setting of the live rows (the share of the draws at or above the headline is the last column); base / reference = the same coin's $ under the 5-rung base and the earlier-bursts row.

| coin | episodes (any / base / headline) | fills | $ headline | episodes up / down | worst episode $ | worst fill $ | at a wick: fills, $ | near: fills, $ | far: fills, $ | base fills, $ | reference fills, $ | null p5 / p50 / p95 | null draws >= headline |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ESPORTSUSDT | 22 / 22 / 12 | 64 | 484 | 8 / 4 | -196 | -122 | 5, 172 | 5, 109 | 54, 204 | 453, 676 | 73, 625 | -6 / 156 / 336 | 0.00 |
| AINUSDT | 22 / 22 / 11 | 68 | 122 | 6 / 5 | -167 | -71 | 3, 28 | 13, -180 | 52, 274 | 567, 551 | 99, 169 | -77 / 64 / 216 | 0.26 |
| UAIUSDT | 18 / 18 / 11 | 36 | -142 | 5 / 6 | -318 | -146 | 7, 256 | 4, 70 | 25, -467 | 181, -264 | 26, -372 | -316 / -154 / -12 | 0.45 |
| AKEUSDT | 17 / 17 / 10 | 105 | 337 | 7 / 3 | -107 | -85 | 1, 8 | 53, 107 | 51, 222 | 535, 936 | 141, 137 | 97 / 304 / 514 | 0.39 |
| BRUSDT | 18 / 18 / 10 | 45 | 520 | 7 / 3 | -82 | -82 | 7, 125 | 13, 133 | 25, 262 | 244, 1552 | 54, 614 | 145 / 324 / 503 | 0.03 |
| LABUSDT | 15 / 15 / 10 | 47 | 116 | 8 / 2 | -167 | -120 | 0, 0 | 11, -148 | 36, 265 | 133, 179 | 26, -164 | -234 / -69 / 95 | 0.03 |
| SKYAIUSDT | 17 / 17 / 10 | 34 | 148 | 7 / 3 | -16 | -14 | 3, 26 | 0, 0 | 31, 122 | 599, 703 | 28, 74 | 19 / 64 / 112 | 0.00 |
| BULLAUSDT | 21 / 21 / 9 | 28 | 145 | 7 / 2 | -62 | -62 | 3, -61 | 5, 64 | 20, 142 | 293, 578 | 42, 148 | 28 / 150 / 268 | 0.53 |
| AGTUSDT | 11 / 11 / 8 | 39 | 56 | 6 / 2 | -107 | -65 | 0, 0 | 7, 126 | 32, -70 | 143, 70 | 42, 206 | 15 / 101 / 197 | 0.80 |
| SIRENUSDT | 18 / 18 / 7 | 36 | 862 | 7 / 0 | 23 | -10 | 6, 178 | 11, 368 | 19, 316 | 526, 2319 | 42, 714 | 313 / 500 / 813 | 0.01 |
| CLOUSDT | 10 / 10 / 5 | 11 | 110 | 5 / 0 | 0 | -5 | 1, 29 | 1, 0 | 9, 81 | 71, 265 | 12, 76 | 33 / 66 / 106 | 0.03 |
| JCTUSDT | 11 / 11 / 5 | 11 | -55 | 3 / 2 | -62 | -26 | 0, 0 | 0, 0 | 11, -55 | 67, 62 | 16, -21 | -57 / 2 / 23 | 0.93 |
| LYNUSDT | 5 / 5 / 5 | 19 | 92 | 4 / 1 | -51 | -30 | 1, 12 | 6, -12 | 12, 92 | 74, 313 | 14, 120 | 22 / 76 / 125 | 0.30 |
| PIPPINUSDT | 10 / 10 / 5 | 10 | -78 | 2 / 3 | -48 | -43 | 0, 0 | 3, -60 | 7, -18 | 111, 7 | 20, -107 | -80 / -28 / 7 | 0.94 |
| BASUSDT | 6 / 6 / 4 | 9 | -15 | 1 / 3 | -37 | -24 | 0, 0 | 3, 44 | 6, -59 | 41, 2 | 7, -17 | -4 / 25 / 53 | 0.99 |
| BLUAIUSDT | 16 / 16 / 4 | 13 | 193 | 4 / 0 | 3 | -5 | 0, 0 | 0, 0 | 13, 193 | 181, 158 | 14, 118 | 71 / 118 / 177 | 0.01 |
| NAORISUSDT | 10 / 10 / 4 | 10 | 59 | 4 / 0 | 1 | -23 | 2, 38 | 0, 0 | 8, 22 | 82, 320 | 17, 123 | -9 / 25 / 63 | 0.07 |
| PROMUSDT | 5 / 5 / 4 | 9 | 73 | 3 / 1 | -2 | -12 | 0, 0 | 1, -2 | 8, 76 | 46, 27 | 5, 50 | 27 / 46 / 68 | 0.02 |
| ZEREBROUSDT | 9 / 9 / 4 | 9 | 186 | 4 / 0 | 20 | 6 | 2, 78 | 4, 64 | 3, 45 | 49, 686 | 11, 230 | 81 / 122 / 170 | 0.01 |
| BANKUSDT | 6 / 6 / 3 | 12 | 317 | 3 / 0 | 17 | -11 | 1, 12 | 0, 0 | 11, 305 | 78, 378 | 7, 209 | 141 / 231 / 305 | 0.03 |
| BEATUSDT | 10 / 10 / 3 | 14 | -7 | 1 / 2 | -16 | -28 | 0, 0 | 0, 0 | 14, -7 | 54, -50 | 14, -29 | -41 / 17 / 44 | 0.67 |
| BTRUSDT | 13 / 13 / 3 | 7 | 5 | 2 / 1 | -39 | -34 | 0, 0 | 0, 0 | 7, 5 | 265, 353 | 26, -10 | -107 / -36 / 16 | 0.10 |
| FHEUSDT | 9 / 9 / 3 | 4 | 43 | 3 / 0 | 7 | -0 | 0, 0 | 0, 0 | 4, 43 | 52, 849 | 5, 50 | 4 / 18 / 43 | 0.06 |
| IRYSUSDT | 5 / 5 / 3 | 16 | 638 | 2 / 1 | -11 | -26 | 0, 0 | 0, 0 | 16, 638 | 46, 533 | 10, 301 | 166 / 212 / 637 | 0.02 |
| MYXUSDT | 5 / 5 / 3 | 4 | 13 | 1 / 2 | -3 | -3 | 0, 0 | 0, 0 | 4, 13 | 36, 52 | 8, 44 | -3 / 10 / 27 | 0.42 |
| TAKEUSDT | 7 / 7 / 3 | 6 | 21 | 1 / 2 | -26 | -24 | 0, 0 | 0, 0 | 6, 21 | 58, -309 | 9, -153 | -9 / 47 / 101 | 0.83 |
| TRADOORUSDT | 11 / 11 / 3 | 43 | 287 | 3 / 0 | 23 | 2 | 3, 22 | 20, 150 | 20, 116 | 187, 946 | 45, 322 | 160 / 235 / 312 | 0.14 |
| 4USDT | 8 / 8 / 2 | 5 | 47 | 2 / 0 | 22 | 7 | 0, 0 | 0, 0 | 5, 47 | 37, 130 | 2, 20 | 15 / 31 / 51 | 0.10 |
| AIOTUSDT | 3 / 3 / 2 | 7 | 154 | 2 / 0 | 55 | 14 | 0, 0 | 5, 99 | 2, 55 | 27, 326 | 10, 176 | 25 / 76 / 131 | 0.03 |
| ASRUSDT | 2 / 2 / 2 | 3 | 2 | 1 / 1 | -4 | -6 | 0, 0 | 0, 0 | 3, 2 | 7, -40 | 1, -10 | -4 / 9 / 19 | 0.77 |
| BROCCOLIF3BUSDT | 6 / 6 / 2 | 4 | -35 | 1 / 1 | -56 | -28 | 2, 22 | 0, 0 | 2, -56 | 74, 316 | 13, 39 | -35 / 4 / 30 | 0.95 |
| DEXEUSDT | 4 / 4 / 2 | 7 | 91 | 2 / 0 | 11 | 6 | 1, 27 | 2, 26 | 4, 38 | 185, 134 | 5, 95 | 40 / 65 / 95 | 0.07 |
| EPICUSDT | 4 / 4 / 2 | 5 | -69 | 1 / 1 | -98 | -50 | 0, 0 | 3, -98 | 2, 28 | 130, 137 | 8, -59 | -85 / -8 / 36 | 0.85 |
| EVAAUSDT | 11 / 11 / 2 | 9 | -11 | 1 / 1 | -19 | -27 | 0, 0 | 0, 0 | 9, -11 | 76, 57 | 14, 30 | -13 / 27 / 59 | 0.93 |
| HUSDT | 7 / 7 / 2 | 3 | 53 | 2 / 0 | 11 | 5 | 2, 11 | 1, 42 | 0, 0 | 42, 349 | 4, 101 | 0 / 10 / 51 | 0.04 |
| ICNTUSDT | 5 / 5 / 2 | 8 | -49 | 1 / 1 | -54 | -35 | 0, 0 | 0, 0 | 8, -49 | 114, 82 | 20, -38 | -78 / -37 / -18 | 0.63 |
| JELLYJELLYUSDT | 5 / 5 / 2 | 2 | 29 | 2 / 0 | 14 | 14 | 0, 0 | 0, 0 | 2, 29 | 17, 89 | 0, 0 | -1 / 14 / 28 | 0.03 |
| MUSDT | 9 / 9 / 2 | 5 | 48 | 2 / 0 | 24 | 5 | 0, 0 | 0, 0 | 5, 48 | 60, 258 | 5, 76 | 19 / 34 / 107 | 0.30 |
| NFPUSDT | 4 / 4 / 2 | 7 | -112 | 0 / 2 | -108 | -53 | 1, 38 | 0, 0 | 6, -150 | 176, -73 | 8, -118 | -138 / -70 / -6 | 0.88 |
| PLAYUSDT | 7 / 7 / 2 | 7 | 71 | 2 / 0 | 31 | 7 | 0, 0 | 0, 0 | 7, 71 | 50, 180 | 6, 56 | 31 / 58 / 101 | 0.26 |
| POWERUSDT | 6 / 6 / 2 | 10 | -209 | 1 / 1 | -220 | -63 | 0, 0 | 2, -111 | 8, -98 | 121, -418 | 10, -282 | -179 / -86 / -23 | 0.97 |
| PTBUSDT | 5 / 5 / 2 | 14 | -89 | 0 / 2 | -53 | -42 | 0, 0 | 0, 0 | 14, -89 | 108, 202 | 10, -61 | -100 / -44 / 2 | 0.90 |
| QUSDT | 4 / 4 / 2 | 38 | 61 | 1 / 1 | -7 | -91 | 0, 0 | 0, 0 | 38, 61 | 136, 128 | 34, 61 | -62 / -8 / 78 | 0.10 |
| TACUSDT | 5 / 5 / 2 | 7 | 244 | 2 / 0 | 112 | 7 | 0, 0 | 5, 212 | 2, 33 | 44, 577 | 9, 278 | 0 / 90 / 199 | 0.01 |
| TRUTHUSDT | 4 / 4 / 2 | 7 | 28 | 2 / 0 | 7 | -26 | 0, 0 | 1, 21 | 6, 7 | 38, 61 | 14, 100 | -0 / 45 / 84 | 0.72 |
| XNYUSDT | 11 / 11 / 2 | 4 | 21 | 2 / 0 | 3 | -1 | 0, 0 | 0, 0 | 4, 21 | 57, 188 | 1, 3 | 0 / 5 / 21 | 0.07 |
| 1000RATSUSDT | 3 / 3 / 1 | 1 | -1 | 0 / 1 | -1 | -1 | 0, 0 | 0, 0 | 1, -1 | 11, -20 | 2, -2 | -10 / 0 / 5 | 0.80 |
| ARCUSDT | 3 / 3 / 1 | 1 | 3 | 1 / 0 | 3 | 3 | 0, 0 | 0, 0 | 1, 3 | 10, 114 | 0, 0 | 0 / 0 / 16 | 0.50 |
| ARIAUSDT | 6 / 6 / 1 | 2 | 54 | 1 / 0 | 54 | 20 | 0, 0 | 0, 0 | 2, 54 | 461, 209 | 23, 61 | 0 / 15 / 54 | 0.12 |
| BARDUSDT | 3 / 3 / 1 | 1 | 6 | 1 / 0 | 6 | 6 | 0, 0 | 0, 0 | 1, 6 | 36, -31 | 1, 3 | -0 / 0 / 6 | 0.12 |
| BLESSUSDT | 6 / 6 / 1 | 1 | -4 | 0 / 1 | -4 | -4 | 0, 0 | 0, 0 | 1, -4 | 27, 26 | 1, -1 | -4 / 2 / 2 | 1.00 |
| BUSDT | 2 / 2 / 1 | 2 | 32 | 1 / 0 | 32 | 15 | 0, 0 | 0, 0 | 2, 32 | 39, 60 | 2, 32 | 0 / 0 / 32 | 0.09 |
| HEMIUSDT | 4 / 4 / 1 | 1 | -12 | 0 / 1 | -12 | -12 | 0, 0 | 0, 0 | 1, -12 | 408, 199 | 10, 6 | -12 / 0 / 2 | 0.96 |
| KOMAUSDT | 4 / 4 / 1 | 5 | 137 | 1 / 0 | 137 | -4 | 0, 0 | 0, 0 | 5, 137 | 39, 364 | 4, 172 | 65 / 98 / 151 | 0.16 |
| LIGHTUSDT | 1 / 1 / 1 | 3 | 69 | 1 / 0 | 69 | 22 | 0, 0 | 3, 69 | 0, 0 | 4, -9 | 1, 24 | -45 / 0 / 69 | 0.09 |
| SCRTUSDT | 1 / 1 / 1 | 8 | 195 | 1 / 0 | 195 | 15 | 5, 133 | 3, 63 | 0, 0 | 10, 187 | 5, 134 | 65 / 163 / 196 | 0.34 |
| SOPHUSDT | 2 / 2 / 1 | 1 | 8 | 1 / 0 | 8 | 8 | 0, 0 | 0, 0 | 1, 8 | 4, 31 | 1, 8 | 0 / 0 / 8 | 0.10 |
| STORJUSDT | 1 / 1 / 1 | 4 | 10 | 1 / 0 | 10 | -7 | 2, -6 | 0, 0 | 2, 16 | 22, 67 | 0, 0 | -7 / 1 / 38 | 0.37 |
| SWARMSUSDT | 4 / 4 / 1 | 18 | 134 | 1 / 0 | 134 | 3 | 0, 0 | 16, 115 | 2, 18 | 110, 188 | 12, 101 | 63 / 120 / 166 | 0.43 |
| SYNUSDT | 5 / 5 / 1 | 1 | 7 | 1 / 0 | 7 | 7 | 0, 0 | 0, 0 | 1, 7 | 100, 131 | 1, 7 | 0 / 0 / 10 | 0.24 |
| TAUSDT | 5 / 5 / 1 | 1 | 16 | 1 / 0 | 16 | 16 | 0, 0 | 0, 0 | 1, 16 | 28, 78 | 3, 41 | 0 / 0 / 16 | 0.12 |
| TSTUSDT | 2 / 2 / 1 | 4 | -28 | 0 / 1 | -28 | -22 | 0, 0 | 0, 0 | 4, -28 | 10, -56 | 3, -22 | -32 / -14 / 1 | 0.91 |
| UBUSDT | 2 / 2 / 1 | 3 | 15 | 1 / 0 | 15 | -13 | 0, 0 | 0, 0 | 3, 15 | 80, 81 | 3, 19 | 0 / 15 / 32 | 0.53 |
| USELESSUSDT | 3 / 3 / 1 | 1 | -11 | 0 / 1 | -11 | -11 | 0, 0 | 0, 0 | 1, -11 | 26, 25 | 3, -10 | -11 / 0 / 0 | 1.00 |
| VELVETUSDT | 3 / 3 / 1 | 1 | -2 | 0 / 1 | -2 | -2 | 0, 0 | 0, 0 | 1, -2 | 15, 84 | 2, -5 | -51 / 0 / 9 | 0.76 |
| 币安人生USDT | 3 / 3 / 1 | 2 | 12 | 1 / 0 | 12 | 5 | 0, 0 | 0, 0 | 2, 12 | 7, 47 | 1, 6 | 0 / 0 / 14 | 0.12 |

Coins with no headline fill (a fill under the base or another setting only): 1000000BOBUSDT, ACTUSDT, AERGOUSDT, AIOUSDT, ALLOUSDT, APRUSDT, AVAAIUSDT, BANUSDT, COAIUSDT, CTSIUSDT, CUSDT, GTCUSDT, HANAUSDT, HEIUSDT, HMSTRUSDT, LSKUSDT, LUMIAUSDT, MITOUSDT, NILUSDT, ONEUSDT, ONGUSDT, PIXELUSDT, PORTALUSDT, RESOLVUSDT, RIFUSDT, SCRUSDT, TLMUSDT, TOWNSUSDT, TUTUSDT, VANRYUSDT, VICUSDT, XPINUSDT, ZILUSDT.

## Per coin, the last two months 14.09 - 13.11.2026 (fills with an entry in the period)

| coin | episodes (any / base / headline) | fills | $ headline | episodes up / down | worst episode $ | worst fill $ | at a wick: fills, $ | near: fills, $ | far: fills, $ | base fills, $ | reference fills, $ | null p5 / p50 / p95 | null draws >= headline |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 11 / 11 / 8 | 63 | 137 | 4 / 4 | -167 | -71 | 3, 28 | 13, -180 | 47, 288 | 432, 364 | 90, 161 | -66 / 78 / 216 | 0.25 |
| UAIUSDT | 7 / 7 / 6 | 19 | -122 | 3 / 3 | -318 | -146 | 5, 219 | 4, 70 | 10, -411 | 86, 64 | 13, -329 | -270 / -109 / 18 | 0.56 |
| AGTUSDT | 5 / 5 / 4 | 28 | 68 | 3 / 1 | -107 | -65 | 0, 0 | 5, 116 | 23, -48 | 109, 181 | 34, 249 | -7 / 75 / 157 | 0.55 |
| BULLAUSDT | 10 / 10 / 4 | 13 | 173 | 4 / 0 | 2 | -0 | 0, 0 | 1, 7 | 12, 166 | 119, 135 | 14, 153 | 33 / 79 / 149 | 0.00 |
| BRUSDT | 7 / 7 / 3 | 19 | 302 | 2 / 1 | -82 | -82 | 6, 104 | 6, 116 | 7, 81 | 116, 1156 | 18, 399 | 68 / 183 / 377 | 0.43 |
| LYNUSDT | 3 / 3 / 3 | 14 | 30 | 2 / 1 | -51 | -30 | 0, 0 | 3, -51 | 11, 81 | 59, 133 | 7, 27 | -5 / 42 / 88 | 0.67 |
| AKEUSDT | 5 / 5 / 2 | 5 | 165 | 2 / 0 | 14 | 14 | 0, 0 | 0, 0 | 5, 165 | 74, 242 | 3, 34 | 100 / 134 / 172 | 0.09 |
| IRYSUSDT | 2 / 2 / 2 | 15 | 649 | 2 / 0 | 11 | -26 | 0, 0 | 0, 0 | 15, 649 | 36, 552 | 10, 301 | 166 / 389 / 637 | 0.02 |
| QUSDT | 2 / 2 / 2 | 38 | 61 | 1 / 1 | -7 | -91 | 0, 0 | 0, 0 | 38, 61 | 131, 132 | 34, 61 | -60 / -8 / 78 | 0.11 |
| TRUTHUSDT | 2 / 2 / 2 | 7 | 28 | 2 / 0 | 7 | -26 | 0, 0 | 1, 21 | 6, 7 | 32, 77 | 14, 100 | -0 / 46 / 87 | 0.72 |
| AIOTUSDT | 2 / 2 / 1 | 2 | 55 | 1 / 0 | 55 | 19 | 0, 0 | 0, 0 | 2, 55 | 8, 103 | 3, 55 | 0 / 23 / 55 | 0.16 |
| ARIAUSDT | 2 / 2 / 1 | 2 | 54 | 1 / 0 | 54 | 20 | 0, 0 | 0, 0 | 2, 54 | 278, 466 | 15, 166 | 0 / 15 / 54 | 0.11 |
| ASRUSDT | 1 / 1 / 1 | 1 | 5 | 1 / 0 | 5 | 5 | 0, 0 | 0, 0 | 1, 5 | 4, 6 | 0, 0 | 0 / 0 / 5 | 0.13 |
| BLESSUSDT | 3 / 3 / 1 | 1 | -4 | 0 / 1 | -4 | -4 | 0, 0 | 0, 0 | 1, -4 | 14, -15 | 1, -1 | -4 / 2 / 2 | 1.00 |
| EPICUSDT | 1 / 1 / 1 | 2 | 28 | 1 / 0 | 28 | 7 | 0, 0 | 0, 0 | 2, 28 | 59, 161 | 4, 76 | 0 / 19 / 28 | 0.11 |
| ESPORTSUSDT | 3 / 3 / 1 | 2 | 18 | 1 / 0 | 18 | 6 | 1, 12 | 1, 6 | 0, 0 | 30, 86 | 2, 13 | 9 / 9 / 18 | 0.07 |
| FHEUSDT | 1 / 1 / 1 | 2 | 7 | 1 / 0 | 7 | -0 | 0, 0 | 0, 0 | 2, 7 | 6, 0 | 3, 11 | 4 / 4 / 7 | 0.31 |
| ICNTUSDT | 1 / 1 / 1 | 7 | -54 | 0 / 1 | -54 | -35 | 0, 0 | 0, 0 | 7, -54 | 39, -17 | 11, -98 | -78 / -26 / -21 | 0.76 |
| LIGHTUSDT | 1 / 1 / 1 | 3 | 69 | 1 / 0 | 69 | 22 | 0, 0 | 3, 69 | 0, 0 | 4, -9 | 1, 24 | -45 / 0 / 69 | 0.08 |
| MYXUSDT | 1 / 1 / 1 | 1 | -3 | 0 / 1 | -3 | -3 | 0, 0 | 0, 0 | 1, -3 | 7, 7 | 2, 23 | -3 / 0 / 10 | 1.00 |
| PROMUSDT | 1 / 1 / 1 | 1 | -2 | 0 / 1 | -2 | -2 | 0, 0 | 1, -2 | 0, 0 | 5, -11 | 0, 0 | -5 / 0 / 1 | 0.81 |
| PTBUSDT | 2 / 2 / 1 | 6 | -37 | 0 / 1 | -37 | -38 | 0, 0 | 0, 0 | 6, -37 | 88, 258 | 6, -27 | -72 / -38 / -11 | 0.50 |
| SOPHUSDT | 2 / 2 / 1 | 1 | 8 | 1 / 0 | 8 | 8 | 0, 0 | 0, 0 | 1, 8 | 4, 31 | 1, 8 | 0 / 0 / 8 | 0.12 |
| XNYUSDT | 2 / 2 / 1 | 1 | 17 | 1 / 0 | 17 | 17 | 0, 0 | 0, 0 | 1, 17 | 10, 62 | 0, 0 | 0 / 0 / 17 | 0.08 |
| ZEREBROUSDT | 1 / 1 / 1 | 1 | 24 | 1 / 0 | 24 | 24 | 0, 0 | 0, 0 | 1, 24 | 6, 75 | 0, 0 | 0 / 0 / 24 | 0.13 |

Coins of the last two months with no headline fill: 4USDT, ACTUSDT, ARCUSDT, BTRUSDT, CUSDT, GTCUSDT, HANAUSDT, HEIUSDT, HEMIUSDT, HMSTRUSDT, LSKUSDT, LUMIAUSDT, NILUSDT, ONEUSDT, PIXELUSDT, PLAYUSDT, PORTALUSDT, POWERUSDT, RESOLVUSDT, SCRUSDT, SYNUSDT, TLMUSDT, TOWNSUSDT, TSTUSDT, UBUSDT, USELESSUSDT, VELVETUSDT, ZILUSDT.

## Does the burst chance repeat? Per coin, after an armed start (the start of a chain of catalogue wicks, each known within 24 h of the previous)

`new wick in 24 h: a of n` = of the n armed starts whose 24 h are over by 13.11.2026, a were followed by another catalogue wick within 24 h of the start (72 h likewise); `on the list` = the starts at which the coin was on the top-20 list.

| coin | armed starts | new wick in 24 h | new wick in 72 h | on the list: 24 h | on the list: 72 h |
|---|---|---|---|---|---|
| ESPORTSUSDT | 33 | 13 of 33 | 22 of 33 | 6 of 16 | 12 of 16 |
| AINUSDT | 43 | 16 of 43 | 28 of 42 | 5 of 14 | 11 of 14 |
| UAIUSDT | 35 | 14 of 35 | 21 of 34 | 8 of 16 | 12 of 15 |
| AKEUSDT | 43 | 15 of 43 | 24 of 42 | 6 of 17 | 10 of 16 |
| BRUSDT | 31 | 11 of 31 | 20 of 31 | 6 of 18 | 13 of 18 |
| LABUSDT | 33 | 11 of 33 | 21 of 33 | 3 of 12 | 8 of 12 |
| SKYAIUSDT | 21 | 10 of 21 | 14 of 21 | 3 of 7 | 4 of 7 |
| BULLAUSDT | 43 | 20 of 42 | 26 of 41 | 8 of 13 | 10 of 13 |
| AGTUSDT | 59 | 32 of 59 | 42 of 58 | 7 of 10 | 8 of 9 |
| SIRENUSDT | 34 | 10 of 34 | 17 of 34 | 3 of 11 | 6 of 11 |
| CLOUSDT | 29 | 5 of 29 | 11 of 28 | 2 of 7 | 3 of 7 |
| JCTUSDT | 31 | 5 of 30 | 11 of 30 | 0 of 7 | 2 of 7 |
| LYNUSDT | 18 | 3 of 18 | 5 of 16 | 0 of 3 | 1 of 3 |
| PIPPINUSDT | 24 | 7 of 24 | 12 of 24 | 4 of 8 | 5 of 8 |
| BASUSDT | 21 | 6 of 21 | 9 of 21 | 1 of 3 | 1 of 3 |
| BLUAIUSDT | 38 | 15 of 38 | 24 of 37 | 2 of 4 | 4 of 4 |
| NAORISUSDT | 32 | 6 of 32 | 12 of 32 | 0 of 7 | 3 of 7 |
| PROMUSDT | 10 | 6 of 10 | 7 of 10 | 3 of 4 | 4 of 4 |
| ZEREBROUSDT | 26 | 9 of 26 | 17 of 26 | 3 of 9 | 7 of 9 |
| BANKUSDT | 9 | 4 of 9 | 6 of 9 | 3 of 6 | 4 of 6 |
| BEATUSDT | 26 | 5 of 26 | 9 of 25 | 0 of 7 | 2 of 7 |
| BTRUSDT | 32 | 8 of 32 | 19 of 32 | 1 of 8 | 4 of 8 |
| FHEUSDT | 22 | 4 of 22 | 8 of 22 | 1 of 7 | 3 of 7 |
| IRYSUSDT | 16 | 5 of 16 | 8 of 16 | 1 of 2 | 1 of 2 |
| MYXUSDT | 28 | 6 of 28 | 13 of 28 | 1 of 4 | 1 of 4 |
| TAKEUSDT | 22 | 7 of 22 | 8 of 22 | 3 of 6 | 3 of 6 |
| TRADOORUSDT | 21 | 9 of 21 | 11 of 21 | 1 of 3 | 1 of 3 |
| 4USDT | 25 | 7 of 25 | 10 of 25 | 2 of 5 | 3 of 5 |
| AIOTUSDT | 26 | 9 of 25 | 12 of 25 | 1 of 5 | 1 of 5 |
| ASRUSDT | 5 | 1 of 5 | 1 of 5 | 0 of 1 | 0 of 1 |
| BROCCOLIF3BUSDT | 22 | 5 of 22 | 9 of 22 | 0 of 3 | 1 of 3 |
| DEXEUSDT | 14 | 3 of 14 | 5 of 14 | 1 of 4 | 1 of 4 |
| EPICUSDT | 10 | 3 of 10 | 5 of 10 | 0 of 4 | 2 of 4 |
| EVAAUSDT | 33 | 12 of 33 | 22 of 33 | 2 of 8 | 4 of 8 |
| HUSDT | 26 | 4 of 26 | 11 of 26 | 1 of 6 | 2 of 6 |
| ICNTUSDT | 9 | 0 of 9 | 1 of 9 | 0 of 5 | 0 of 5 |
| JELLYJELLYUSDT | 13 | 3 of 13 | 5 of 13 | 0 of 4 | 2 of 4 |
| MUSDT | 16 | 5 of 16 | 6 of 16 | 2 of 4 | 2 of 4 |
| NFPUSDT | 9 | 4 of 9 | 5 of 9 | 1 of 2 | 2 of 2 |
| PLAYUSDT | 48 | 10 of 48 | 28 of 48 | 3 of 10 | 7 of 10 |
| POWERUSDT | 14 | 6 of 14 | 9 of 14 | 2 of 6 | 4 of 6 |
| PTBUSDT | 27 | 4 of 27 | 6 of 27 | 1 of 7 | 2 of 7 |
| QUSDT | 25 | 12 of 25 | 14 of 24 | 5 of 9 | 4 of 8 |
| TACUSDT | 25 | 6 of 25 | 12 of 25 | 3 of 12 | 6 of 12 |
| TRUTHUSDT | 13 | 3 of 13 | 4 of 13 | 1 of 6 | 2 of 6 |
| XNYUSDT | 28 | 5 of 28 | 13 of 28 | 0 of 3 | 1 of 3 |
| 1000RATSUSDT | 12 | 3 of 12 | 5 of 12 | 0 of 3 | 0 of 3 |
| ARCUSDT | 11 | 4 of 11 | 5 of 11 | 0 of 2 | 0 of 2 |
| ARIAUSDT | 13 | 4 of 13 | 5 of 13 | 2 of 5 | 2 of 5 |
| BARDUSDT | 8 | 2 of 8 | 3 of 8 | 1 of 2 | 2 of 2 |
| BLESSUSDT | 16 | 1 of 16 | 2 of 16 | 0 of 3 | 0 of 3 |
| BUSDT | 27 | 7 of 27 | 12 of 27 | 4 of 6 | 6 of 6 |
| HEMIUSDT | 8 | 2 of 8 | 2 of 8 | 0 of 2 | 0 of 2 |
| KOMAUSDT | 24 | 3 of 24 | 5 of 24 | 1 of 5 | 2 of 5 |
| LIGHTUSDT | 11 | 3 of 11 | 4 of 11 | 1 of 3 | 1 of 3 |
| SCRTUSDT | 5 | 1 of 5 | 1 of 5 | 0 of 1 | 0 of 1 |
| SOPHUSDT | 9 | 1 of 9 | 2 of 9 | 1 of 4 | 1 of 4 |
| STORJUSDT | 4 | 1 of 4 | 2 of 4 | 1 of 3 | 2 of 3 |
| SWARMSUSDT | 14 | 3 of 14 | 5 of 14 | 0 of 4 | 2 of 4 |
| SYNUSDT | 20 | 3 of 20 | 8 of 20 | 0 of 6 | 4 of 6 |
| TAUSDT | 26 | 5 of 26 | 10 of 26 | 0 of 3 | 2 of 3 |
| TSTUSDT | 14 | 3 of 14 | 3 of 14 | 1 of 5 | 1 of 5 |
| UBUSDT | 10 | 2 of 10 | 2 of 10 | 1 of 3 | 1 of 3 |
| USELESSUSDT | 10 | 1 of 10 | 2 of 10 | 0 of 2 | 1 of 2 |
| VELVETUSDT | 32 | 8 of 31 | 16 of 31 | 4 of 15 | 8 of 15 |
| 币安人生USDT | 19 | 6 of 19 | 6 of 19 | 1 of 5 | 1 of 5 |
| 1000000BOBUSDT | 9 | 3 of 9 | 3 of 9 | 0 of 1 | 0 of 1 |
| ACTUSDT | 6 | 0 of 6 | 0 of 6 | 0 of 0 | 0 of 0 |
| AERGOUSDT | 5 | 1 of 5 | 1 of 5 | 0 of 0 | 0 of 0 |
| AIOUSDT | 12 | 1 of 12 | 2 of 12 | 0 of 1 | 0 of 1 |
| ALLOUSDT | 5 | 1 of 5 | 2 of 5 | 0 of 2 | 1 of 2 |
| APRUSDT | 19 | 5 of 19 | 6 of 19 | 1 of 4 | 1 of 4 |
| AVAAIUSDT | 16 | 2 of 16 | 8 of 16 | 2 of 4 | 4 of 4 |
| BANUSDT | 15 | 1 of 15 | 3 of 15 | 0 of 4 | 0 of 4 |
| COAIUSDT | 12 | 4 of 12 | 4 of 12 | 0 of 0 | 0 of 0 |
| CTSIUSDT | 5 | 2 of 5 | 2 of 5 | 0 of 0 | 0 of 0 |
| CUSDT | 5 | 1 of 5 | 2 of 5 | 0 of 0 | 0 of 0 |
| GTCUSDT | 15 | 3 of 15 | 7 of 15 | 1 of 7 | 2 of 7 |
| HANAUSDT | 21 | 6 of 21 | 11 of 20 | 1 of 4 | 2 of 4 |
| HEIUSDT | 19 | 7 of 19 | 9 of 19 | 1 of 4 | 1 of 4 |
| HMSTRUSDT | 8 | 1 of 8 | 2 of 8 | 0 of 2 | 0 of 2 |
| LSKUSDT | 2 | 1 of 2 | 1 of 2 | 1 of 1 | 1 of 1 |
| LUMIAUSDT | 11 | 1 of 11 | 4 of 11 | 0 of 2 | 1 of 2 |
| MITOUSDT | 17 | 2 of 17 | 7 of 17 | 0 of 1 | 1 of 1 |
| NILUSDT | 12 | 1 of 12 | 2 of 12 | 0 of 1 | 0 of 1 |
| ONEUSDT | 9 | 3 of 9 | 3 of 9 | 1 of 3 | 1 of 3 |
| ONGUSDT | 6 | 1 of 6 | 3 of 6 | 0 of 2 | 1 of 2 |
| PIXELUSDT | 4 | 2 of 4 | 2 of 4 | 0 of 1 | 0 of 1 |
| PORTALUSDT | 13 | 5 of 13 | 6 of 13 | 1 of 3 | 1 of 3 |
| RESOLVUSDT | 11 | 0 of 11 | 2 of 11 | 0 of 3 | 1 of 3 |
| RIFUSDT | 7 | 1 of 7 | 3 of 7 | 1 of 3 | 2 of 3 |
| SCRUSDT | 6 | 0 of 6 | 0 of 6 | 0 of 0 | 0 of 0 |
| TLMUSDT | 9 | 1 of 9 | 2 of 9 | 0 of 1 | 0 of 1 |
| TOWNSUSDT | 12 | 2 of 12 | 2 of 12 | 1 of 3 | 1 of 3 |
| TUTUSDT | 10 | 2 of 10 | 4 of 10 | 0 of 2 | 0 of 2 |
| VANRYUSDT | 8 | 1 of 8 | 3 of 8 | 0 of 0 | 0 of 0 |
| VICUSDT | 13 | 7 of 13 | 8 of 13 | 2 of 3 | 2 of 3 |
| XPINUSDT | 12 | 3 of 12 | 7 of 12 | 0 of 2 | 2 of 2 |
| ZILUSDT | 6 | 1 of 6 | 1 of 6 | 0 of 0 | 0 of 0 |

## The settings (counts only; `settings.csv` has every column)

| id | family | setting | coins_with_fills | coins_up | coins_down | eps_up | eps_down | coins_at | coins_at_up | coins_at_down | coins_far | coins_far_up | coins_far_down |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | base | base: 5 known rungs, always armed, 600-s exit | 99 | 76 | 23 | 412 | 151 | 38 | 36 | 2 | 96 | 69 | 27 |
| 1 | ref | reference: earlier-wick rungs 50/70/85 %, 1-s gate at the coin's own earlier p50, 600-s exit | 72 | 51 | 21 | 171 | 70 | 21 | 20 | 1 | 69 | 48 | 21 |
| 2 | control | control: live ladder A (40, 55, 80) sigma, always armed, 600-s exit | 71 | 58 | 13 | 191 | 72 | 30 | 28 | 2 | 68 | 55 | 13 |
| 3 | control | control: live ladder A (40, 55, 80) sigma, always armed, target at the live centre | 71 | 53 | 18 | 195 | 68 | 29 | 29 | 0 | 68 | 49 | 19 |
| 4 | control | control: live ladder A (40, 55, 80) sigma, always armed, target 75 % to the live centre | 71 | 59 | 12 | 202 | 61 | 29 | 29 | 0 | 68 | 51 | 17 |
| 5 | control | control: live ladder B (55, 80) sigma, always armed, 600-s exit | 60 | 50 | 10 | 130 | 44 | 23 | 22 | 1 | 53 | 43 | 10 |
| 6 | control | control: live ladder B (55, 80) sigma, always armed, target at the live centre | 60 | 45 | 15 | 131 | 43 | 23 | 23 | 0 | 53 | 39 | 14 |
| 7 | control | control: live ladder B (55, 80) sigma, always armed, target 75 % to the live centre | 60 | 49 | 11 | 136 | 38 | 23 | 23 | 0 | 53 | 41 | 12 |
| 8 | live | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 1.5 sigma), 600-s exit | 66 | 48 | 18 | 155 | 65 | 20 | 18 | 2 | 63 | 45 | 18 |
| 9 | live | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 1.5 sigma), target at the live centre | 66 | 51 | 15 | 162 | 58 | 19 | 19 | 0 | 63 | 46 | 17 |
| 10 | live | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 1.5 sigma), target 75 % to the live centre | 66 | 51 | 15 | 166 | 54 | 19 | 19 | 0 | 63 | 47 | 16 |
| 11 | live | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 5 sigma), 600-s exit | 59 | 44 | 15 | 125 | 54 | 14 | 14 | 0 | 55 | 41 | 14 |
| 12 | live | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 5 sigma), target at the live centre | 59 | 44 | 15 | 130 | 49 | 14 | 14 | 0 | 55 | 40 | 15 |
| 13 | live | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 5 sigma), target 75 % to the live centre | 59 | 45 | 14 | 133 | 46 | 14 | 14 | 0 | 55 | 41 | 14 |
| 14 | live | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 8 sigma), 600-s exit | 66 | 48 | 18 | 155 | 71 | 23 | 22 | 1 | 63 | 45 | 18 |
| 15 | live | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 8 sigma), target at the live centre | 66 | 50 | 16 | 169 | 57 | 22 | 22 | 0 | 63 | 46 | 17 |
| 16 | live | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 8 sigma), target 75 % to the live centre | 66 | 50 | 16 | 172 | 54 | 22 | 22 | 0 | 63 | 46 | 17 |
| 17 | live | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 20 sigma), 600-s exit | 61 | 41 | 20 | 132 | 59 | 17 | 17 | 0 | 58 | 41 | 17 |
| 18 | live | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 20 sigma), target at the live centre | 61 | 48 | 13 | 138 | 53 | 17 | 17 | 0 | 58 | 45 | 13 |
| 19 | live | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 20 sigma), target 75 % to the live centre | 61 | 47 | 14 | 141 | 50 | 17 | 17 | 0 | 58 | 45 | 13 |
| 20 | live | live: ladder B (55, 80) sigma, moving (1-s range >= 1.5 sigma), 600-s exit | 53 | 40 | 13 | 101 | 37 | 15 | 14 | 1 | 47 | 34 | 13 |
| 21 | live | live: ladder B (55, 80) sigma, moving (1-s range >= 1.5 sigma), target at the live centre | 53 | 43 | 10 | 105 | 33 | 15 | 15 | 0 | 47 | 37 | 10 |
| 22 | live | live: ladder B (55, 80) sigma, moving (1-s range >= 1.5 sigma), target 75 % to the live centre | 53 | 43 | 10 | 106 | 32 | 15 | 15 | 0 | 47 | 36 | 11 |
| 23 | live | live: ladder B (55, 80) sigma, moving (1-s range >= 5 sigma), 600-s exit | 46 | 31 | 15 | 78 | 34 | 8 | 8 | 0 | 42 | 27 | 15 |
| 24 | live | live: ladder B (55, 80) sigma, moving (1-s range >= 5 sigma), target at the live centre | 46 | 35 | 11 | 80 | 32 | 8 | 8 | 0 | 42 | 32 | 10 |
| 25 | live | live: ladder B (55, 80) sigma, moving (1-s range >= 5 sigma), target 75 % to the live centre | 46 | 35 | 11 | 80 | 32 | 8 | 8 | 0 | 42 | 31 | 11 |
| 26 | live | live: ladder B (55, 80) sigma, moving (10-s range >= 8 sigma), 600-s exit | 54 | 41 | 13 | 105 | 37 | 16 | 16 | 0 | 47 | 34 | 13 |
| 27 | live | live: ladder B (55, 80) sigma, moving (10-s range >= 8 sigma), target at the live centre | 54 | 42 | 12 | 106 | 36 | 16 | 16 | 0 | 47 | 36 | 11 |
| 28 | live | live: ladder B (55, 80) sigma, moving (10-s range >= 8 sigma), target 75 % to the live centre | 54 | 42 | 12 | 107 | 35 | 16 | 16 | 0 | 47 | 35 | 12 |
| 29 | live | live: ladder B (55, 80) sigma, moving (10-s range >= 20 sigma), 600-s exit | 50 | 34 | 16 | 88 | 34 | 13 | 13 | 0 | 44 | 30 | 14 |
| 30 | live | live: ladder B (55, 80) sigma, moving (10-s range >= 20 sigma), target at the live centre | 50 | 39 | 11 | 91 | 31 | 13 | 13 | 0 | 44 | 33 | 11 |
| 31 | live | live: ladder B (55, 80) sigma, moving (10-s range >= 20 sigma), target 75 % to the live centre | 50 | 39 | 11 | 91 | 31 | 13 | 13 | 0 | 44 | 33 | 11 |

## Reconcile (this run's base setting against the stored fills)

| item | fills | usd |
|---|---|---|
| stored base fills of the frozen variant | 8533 | 16765.9092 |
| this run, base setting | 8533 | 16765.9092 |
| matched on (coin, side, rung, entry time) | 8533 | 16765.9092 |
| only in this run | 0 | 0.0000 |
| only in the stored set | 0 | 0.0000 |
| max |net bps difference| over the matched | 8533 | 0.0000 |
| max |exit time difference| ms over the matched | 8533 | 0.0000 |
| windows run / not run (status != 0) | 5713 | 0.0000 |

Windows by status (0 ok, 1 gap, 2 short, 4 no ladder): {0.0: 5713}.

