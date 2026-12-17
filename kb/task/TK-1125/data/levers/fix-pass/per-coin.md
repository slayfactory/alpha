# TK-1125 levers PER COIN, FROZEN variant column (seen data 12.12.2025 - 13.11.2026, measured; nothing registered)

Owner (17.12.2026): «в рамках одной монеты смотрим стратегию» · «не приводить средние числа». One row per coin; coins with at least 5 episodes with a fill first (the rest are in the csv). An EPISODE = a chain of catalogue wicks of the coin armed 24 h (the unit of the casebook), counted when the base or any setting of the family has a fill in it. For each episode from the third on, the setting is chosen from the coin's EARLIER episodes only (the largest sum of $ over them, the base if none beats it), and its $ in this episode is read against the base's $ in the same episode: `usd_chosen_later` against `usd_base_later`. `usd_base_all` = the coin's base over all its episodes. No pooled mean is a result; the one cross-coin line is a count.

## The cross-coin counts (coins where the setting chosen on the coin's own earlier episodes beat the coin's base on its later episodes)

| family | settings | coins_with_a_later_episode | beat_own_base | equal | worse | coins_ge5_episodes | ge5_beat | ge5_equal | ge5_worse |
|---|---|---|---|---|---|---|---|---|---|
| exit clock (close at once if not back within T) | 6 | 65 | 9 | 26 | 30 | 44 | 7 | 14 | 23 |
| exit clock with the side standing aside after a break exit | 7 | 65 | 10 | 25 | 30 | 44 | 6 | 15 | 23 |
| exit target and hold | 8 | 65 | 19 | 9 | 37 | 44 | 13 | 2 | 29 |
| stops | 10 | 65 | 6 | 32 | 27 | 44 | 5 | 15 | 24 |
| ladder depth | 5 | 68 | 35 | 1 | 32 | 49 | 23 | 0 | 26 |
| Kalman gain / sigma window, ladder in its own sigma | 8 | 75 | 39 | 3 | 33 | 54 | 27 | 0 | 27 |
| arming gate (burst side, moving) | 10 | 65 | 8 | 18 | 39 | 44 | 5 | 11 | 28 |
| re-arm of a rung | 7 | 65 | 12 | 23 | 30 | 44 | 9 | 13 | 22 |
| return reaction | 4 | 65 | 13 | 35 | 17 | 44 | 9 | 21 | 14 |
| cancel-and-exit | 3 | 65 | 5 | 38 | 22 | 44 | 2 | 25 | 17 |


## exit clock (close at once if not back within T)

Settings: exit at 1 s if not back; exit at 3 s if not back; exit at 10 s if not back; exit at 30 s if not back; exit at the coin's own p50 return time; exit at the coin's own p90 return time.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 9 of 65 (equal 26, worse 30); of the coins with at least 5 episodes 7 of 44 (equal 14, worse 23).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 | 350 | 664 | 9 | 9 | exit at 30 s if not back | 20 | exit at 30 s if not back | 985 |
| ESPORTSUSDT | 22 | 453 | 676 | 20 | 681 | 532 | 2 | 6 | base | 9 | exit at 30 s if not back | 158 |
| BULLAUSDT | 21 | 293 | 578 | 19 | 449 | 246 | 4 | 8 | exit at 30 s if not back | 13 | exit at 30 s if not back | 625 |
| BRUSDT | 18 | 244 | 1 552 | 16 | 1 712 | 1 371 | 0 | 5 | base | 5 | exit at 30 s if not back | 1 165 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 2 100 | 0 | 0 | base | 0 | exit at 30 s if not back | 1 118 |
| UAIUSDT | 18 | 181 | -264 | 16 | -466 | 256 | 6 | 4 | exit at the coin's own p90 return time | 11 | exit at the coin's own p90 return time | 687 |
| AKEUSDT | 17 | 535 | 936 | 15 | 886 | 669 | 5 | 9 | exit at the coin's own p90 return time | 15 | exit at the coin's own p90 return time | 1 157 |
| SKYAIUSDT | 17 | 599 | 703 | 15 | 529 | 529 | 0 | 0 | base | 0 | exit at 30 s if not back | 26 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 142 | 0 | 0 | base | 0 | exit at the coin's own p90 return time | -94 |
| LABUSDT | 15 | 133 | 179 | 13 | 466 | 214 | 0 | 5 | base | 5 | exit at 3 s if not back | -57 |
| BTRUSDT | 13 | 265 | 353 | 11 | 516 | 478 | 5 | 6 | exit at 30 s if not back | 11 | exit at 30 s if not back | 480 |
| AGTUSDT | 11 | 143 | 70 | 9 | 50 | 497 | 5 | 3 | exit at 30 s if not back | 9 | exit at 30 s if not back | 595 |
| EVAAUSDT | 11 | 76 | 57 | 9 | 30 | 55 | 2 | 2 | exit at the coin's own p90 return time | 4 | exit at the coin's own p90 return time | 128 |
| JCTUSDT | 11 | 67 | 62 | 9 | 45 | -26 | 0 | 1 | base | 1 | exit at 30 s if not back | 2 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 403 | 0 | 0 | base | 0 | exit at 30 s if not back | 332 |
| XNYUSDT | 11 | 57 | 188 | 9 | 129 | 129 | 0 | 0 | base | 0 | exit at 30 s if not back | 76 |
| BEATUSDT | 10 | 54 | -50 | 8 | -59 | -87 | 3 | 3 | exit at 30 s if not back | 6 | exit at 30 s if not back | 176 |
| CLOUSDT | 10 | 71 | 265 | 8 | 244 | 244 | 0 | 0 | base | 0 | exit at 30 s if not back | 89 |
| NAORISUSDT | 10 | 82 | 320 | 8 | 236 | 236 | 0 | 0 | base | 0 | exit at 30 s if not back | 178 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -198 | 2 | 0 | exit at 30 s if not back | 2 | exit at 10 s if not back | 239 |
| FHEUSDT | 9 | 52 | 849 | 7 | 369 | 369 | 0 | 0 | base | 0 | exit at 30 s if not back | 817 |
| MUSDT | 9 | 60 | 258 | 7 | 267 | 178 | 2 | 2 | exit at 30 s if not back | 4 | exit at 30 s if not back | 273 |
| ZEREBROUSDT | 9 | 49 | 686 | 7 | 677 | 677 | 0 | 0 | base | 0 | exit at 30 s if not back | 258 |
| 4USDT | 8 | 37 | 130 | 6 | 75 | 47 | 0 | 1 | base | 1 | exit at 30 s if not back | 117 |
| HUSDT | 7 | 42 | 349 | 5 | 292 | 261 | 0 | 1 | base | 1 | exit at the coin's own p90 return time | 324 |
| PLAYUSDT | 7 | 50 | 180 | 5 | 74 | -55 | 0 | 2 | exit at 30 s if not back | 2 | exit at 30 s if not back | 191 |
| TAKEUSDT | 7 | 58 | -309 | 5 | -83 | 29 | 2 | 3 | exit at 30 s if not back | 5 | exit at 30 s if not back | 95 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 122 | 0 | 4 | exit at 30 s if not back | 4 | exit at 30 s if not back | 490 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 320 | 0 | 1 | base | 1 | exit at the coin's own p90 return time | -101 |
| BASUSDT | 6 | 41 | 2 | 4 | 26 | -52 | 2 | 2 | exit at 30 s if not back | 4 | exit at 30 s if not back | 40 |
| BLESSUSDT | 6 | 27 | 26 | 4 | 18 | -8 | 0 | 2 | exit at the coin's own p90 return time | 2 | exit at 10 s if not back | 36 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 4 | 275 | 275 | 0 | 0 | base | 0 | exit at 30 s if not back | 252 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -538 | 0 | 3 | exit at 30 s if not back | 3 | exit at 30 s if not back | -165 |
| HANAUSDT | 5 | 20 | 99 | 3 | 33 | 21 | 0 | 1 | base | 1 | exit at 30 s if not back | 68 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | 90 | 0 | 0 | base | 0 | exit at the coin's own p90 return time | 77 |
| IRYSUSDT | 5 | 46 | 533 | 3 | 531 | 865 | 2 | 1 | exit at 30 s if not back | 3 | exit at 30 s if not back | 895 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 9 | 0 | 1 | base | 1 | exit at 30 s if not back | 84 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 133 | 0 | 0 | base | 0 | exit at 30 s if not back | 87 |
| MYXUSDT | 5 | 36 | 52 | 3 | 47 | 45 | 2 | 1 | exit at 30 s if not back | 3 | exit at 30 s if not back | 106 |
| PROMUSDT | 5 | 46 | 27 | 3 | 10 | 10 | 0 | 0 | base | 0 | exit at 1 s if not back | -25 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | 234 | 0 | 2 | base | 2 | exit at 1 s if not back | -31 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 34 | 0 | 1 | base | 1 | exit at 30 s if not back | 91 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | -132 | 0 | 0 | base | 0 | exit at 30 s if not back | 432 |
| TAUSDT | 5 | 28 | 78 | 3 | 20 | 1 | 0 | 1 | base | 1 | exit at the coin's own p90 return time | 76 |

## exit clock with the side standing aside after a break exit

Settings: base (600-s time-out) + the side stands aside after a break exit; exit at 1 s if not back + the side stands aside after a break exit; exit at 3 s if not back + the side stands aside after a break exit; exit at 10 s if not back + the side stands aside after a break exit; exit at 30 s if not back + the side stands aside after a break exit; exit at the coin's own p50 return time + the side stands aside after a break exit; exit at the coin's own p90 return time + the side stands aside after a break exit.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 10 of 65 (equal 25, worse 30); of the coins with at least 5 episodes 6 of 44 (equal 15, worse 23).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 | 350 | 847 | 7 | 10 | exit at 30 s if not back + the side stands aside after a break exit | 19 | exit at 30 s if not back + the side stands aside after a break exit | 1 087 |
| ESPORTSUSDT | 22 | 453 | 676 | 20 | 681 | 563 | 3 | 8 | base (600-s time-out) + the side stands aside after a break exit | 17 | base (600-s time-out) + the side stands aside after a break exit | 780 |
| BULLAUSDT | 21 | 293 | 578 | 19 | 449 | 380 | 0 | 1 | base | 1 | base (600-s time-out) + the side stands aside after a break exit | 544 |
| BRUSDT | 18 | 244 | 1 552 | 16 | 1 712 | 1 481 | 0 | 4 | base | 4 | base (600-s time-out) + the side stands aside after a break exit | 1 240 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 2 100 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 1 516 |
| UAIUSDT | 18 | 181 | -264 | 16 | -466 | 268 | 6 | 4 | exit at the coin's own p90 return time + the side stands aside after a break exit | 16 | exit at the coin's own p90 return time + the side stands aside after a break exit | 595 |
| AKEUSDT | 17 | 535 | 936 | 15 | 886 | 217 | 4 | 9 | exit at 30 s if not back + the side stands aside after a break exit | 14 | exit at 30 s if not back + the side stands aside after a break exit | 1 043 |
| SKYAIUSDT | 17 | 599 | 703 | 15 | 529 | 529 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 510 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 129 | 0 | 1 | base (600-s time-out) + the side stands aside after a break exit | 4 | base (600-s time-out) + the side stands aside after a break exit | 191 |
| LABUSDT | 15 | 133 | 179 | 13 | 466 | 366 | 1 | 6 | base (600-s time-out) + the side stands aside after a break exit | 13 | base (600-s time-out) + the side stands aside after a break exit | 528 |
| BTRUSDT | 13 | 265 | 353 | 11 | 516 | 123 | 1 | 2 | base | 3 | base (600-s time-out) + the side stands aside after a break exit | 313 |
| AGTUSDT | 11 | 143 | 70 | 9 | 50 | 536 | 5 | 3 | exit at 30 s if not back + the side stands aside after a break exit | 9 | exit at 30 s if not back + the side stands aside after a break exit | 601 |
| EVAAUSDT | 11 | 76 | 57 | 9 | 30 | 17 | 1 | 3 | exit at 3 s if not back + the side stands aside after a break exit | 4 | exit at 3 s if not back + the side stands aside after a break exit | 83 |
| JCTUSDT | 11 | 67 | 62 | 9 | 45 | -42 | 0 | 2 | base (600-s time-out) + the side stands aside after a break exit | 3 | base (600-s time-out) + the side stands aside after a break exit | 176 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 403 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 859 |
| XNYUSDT | 11 | 57 | 188 | 9 | 129 | 127 | 1 | 1 | base (600-s time-out) + the side stands aside after a break exit | 7 | base (600-s time-out) + the side stands aside after a break exit | 200 |
| BEATUSDT | 10 | 54 | -50 | 8 | -59 | -40 | 3 | 3 | exit at 10 s if not back + the side stands aside after a break exit | 6 | exit at 10 s if not back + the side stands aside after a break exit | 120 |
| CLOUSDT | 10 | 71 | 265 | 8 | 244 | 244 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 234 |
| NAORISUSDT | 10 | 82 | 320 | 8 | 236 | 236 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 322 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -108 | 2 | 0 | exit at 30 s if not back + the side stands aside after a break exit | 2 | exit at 10 s if not back + the side stands aside after a break exit | 241 |
| FHEUSDT | 9 | 52 | 849 | 7 | 369 | 369 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 849 |
| MUSDT | 9 | 60 | 258 | 7 | 267 | 144 | 1 | 2 | base | 3 | exit at 30 s if not back + the side stands aside after a break exit | 227 |
| ZEREBROUSDT | 9 | 49 | 686 | 7 | 677 | 677 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 686 |
| 4USDT | 8 | 37 | 130 | 6 | 75 | 75 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 130 |
| HUSDT | 7 | 42 | 349 | 5 | 292 | 292 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 332 |
| PLAYUSDT | 7 | 50 | 180 | 5 | 74 | -71 | 0 | 1 | base | 1 | base (600-s time-out) + the side stands aside after a break exit | 130 |
| TAKEUSDT | 7 | 58 | -309 | 5 | -83 | 0 | 2 | 3 | exit at 10 s if not back + the side stands aside after a break exit | 5 | exit at 10 s if not back + the side stands aside after a break exit | 84 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 183 | 0 | 4 | base (600-s time-out) + the side stands aside after a break exit | 4 | base (600-s time-out) + the side stands aside after a break exit | 344 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 352 | 0 | 1 | base | 1 | base (600-s time-out) + the side stands aside after a break exit | 369 |
| BASUSDT | 6 | 41 | 2 | 4 | 26 | -21 | 1 | 2 | base | 3 | exit at 3 s if not back + the side stands aside after a break exit | 18 |
| BLESSUSDT | 6 | 27 | 26 | 4 | 18 | -18 | 0 | 2 | exit at 1 s if not back + the side stands aside after a break exit | 2 | exit at the coin's own p90 return time + the side stands aside after a break exit | 20 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 4 | 275 | 275 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 270 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -580 | 0 | 3 | exit at 30 s if not back + the side stands aside after a break exit | 3 | exit at 30 s if not back + the side stands aside after a break exit | -2 |
| HANAUSDT | 5 | 20 | 99 | 3 | 33 | 25 | 0 | 1 | base | 1 | base (600-s time-out) + the side stands aside after a break exit | 99 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | 90 | 0 | 0 | base | 0 | exit at the coin's own p90 return time + the side stands aside after a break exit | 136 |
| IRYSUSDT | 5 | 46 | 533 | 3 | 531 | 294 | 1 | 1 | base | 2 | exit at 30 s if not back + the side stands aside after a break exit | 314 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 11 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 89 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 133 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 305 |
| MYXUSDT | 5 | 36 | 52 | 3 | 47 | 42 | 1 | 2 | exit at 30 s if not back + the side stands aside after a break exit | 3 | exit at 30 s if not back + the side stands aside after a break exit | 97 |
| PROMUSDT | 5 | 46 | 27 | 3 | 10 | -5 | 0 | 1 | base (600-s time-out) + the side stands aside after a break exit | 3 | base (600-s time-out) + the side stands aside after a break exit | 29 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | -166 | 0 | 3 | exit at 3 s if not back + the side stands aside after a break exit | 3 | base (600-s time-out) + the side stands aside after a break exit | 309 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 45 | 0 | 1 | base | 1 | base (600-s time-out) + the side stands aside after a break exit | 119 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | -132 | 0 | 0 | base (600-s time-out) + the side stands aside after a break exit | 3 | base (600-s time-out) + the side stands aside after a break exit | 577 |
| TAUSDT | 5 | 28 | 78 | 3 | 20 | 20 | 0 | 0 | base | 0 | base (600-s time-out) + the side stands aside after a break exit | 72 |

## exit target and hold

Settings: exit to the centre; exit half way; exit fixed 50 bps; exit fixed 100 bps; exit fixed 200 bps; time-out 30 s; time-out 120 s; exit target on the live centre.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 19 of 65 (equal 9, worse 37); of the coins with at least 5 episodes 13 of 44 (equal 2, worse 29).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 | 350 | 945 | 9 | 9 | exit fixed 100 bps | 20 | exit fixed 100 bps | 1 381 |
| ESPORTSUSDT | 22 | 453 | 676 | 20 | 681 | 338 | 3 | 12 | exit to the centre | 20 | exit to the centre | 791 |
| BULLAUSDT | 21 | 293 | 578 | 19 | 449 | 757 | 5 | 3 | exit half way | 19 | exit half way | 1 373 |
| BRUSDT | 18 | 244 | 1 552 | 16 | 1 712 | 1 582 | 3 | 5 | exit to the centre | 16 | exit to the centre | 1 740 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 1 835 | 6 | 9 | exit fixed 50 bps | 16 | exit fixed 50 bps | 3 179 |
| UAIUSDT | 18 | 181 | -264 | 16 | -466 | -190 | 9 | 6 | time-out 30 s | 16 | time-out 30 s | 583 |
| AKEUSDT | 17 | 535 | 936 | 15 | 886 | 356 | 5 | 7 | time-out 120 s | 15 | time-out 120 s | 1 200 |
| SKYAIUSDT | 17 | 599 | 703 | 15 | 529 | 470 | 1 | 5 | base | 6 | exit fixed 200 bps | 617 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 230 | 8 | 4 | exit fixed 100 bps | 13 | exit fixed 100 bps | 275 |
| LABUSDT | 15 | 133 | 179 | 13 | 466 | 76 | 0 | 4 | base | 5 | exit half way | 103 |
| BTRUSDT | 13 | 265 | 353 | 11 | 516 | 517 | 7 | 3 | time-out 30 s | 11 | exit fixed 200 bps | 586 |
| AGTUSDT | 11 | 143 | 70 | 9 | 50 | 386 | 3 | 6 | time-out 30 s | 9 | time-out 30 s | 594 |
| EVAAUSDT | 11 | 76 | 57 | 9 | 30 | -4 | 2 | 5 | exit fixed 100 bps | 9 | exit fixed 100 bps | 87 |
| JCTUSDT | 11 | 67 | 62 | 9 | 45 | -41 | 1 | 3 | exit target on the live centre | 4 | exit target on the live centre | 79 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 349 | 1 | 4 | exit half way | 9 | exit half way | 1 041 |
| XNYUSDT | 11 | 57 | 188 | 9 | 129 | 129 | 0 | 0 | base | 0 | exit half way | 175 |
| BEATUSDT | 10 | 54 | -50 | 8 | -59 | -99 | 3 | 4 | time-out 30 s | 7 | time-out 30 s | 175 |
| CLOUSDT | 10 | 71 | 265 | 8 | 244 | 218 | 3 | 1 | exit half way | 8 | exit half way | 383 |
| NAORISUSDT | 10 | 82 | 320 | 8 | 236 | 167 | 1 | 1 | base | 2 | exit fixed 50 bps | 327 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -266 | 5 | 3 | time-out 30 s | 8 | time-out 30 s | 144 |
| FHEUSDT | 9 | 52 | 849 | 7 | 369 | 354 | 0 | 1 | base | 1 | time-out 120 s | 837 |
| MUSDT | 9 | 60 | 258 | 7 | 267 | 203 | 2 | 1 | time-out 120 s | 7 | time-out 120 s | 366 |
| ZEREBROUSDT | 9 | 49 | 686 | 7 | 677 | 815 | 1 | 0 | exit to the centre | 7 | exit to the centre | 832 |
| 4USDT | 8 | 37 | 130 | 6 | 75 | 62 | 1 | 1 | time-out 120 s | 6 | time-out 120 s | 191 |
| HUSDT | 7 | 42 | 349 | 5 | 292 | 271 | 3 | 2 | exit fixed 200 bps | 5 | exit fixed 200 bps | 449 |
| PLAYUSDT | 7 | 50 | 180 | 5 | 74 | 181 | 1 | 2 | exit fixed 200 bps | 5 | exit fixed 200 bps | 382 |
| TAKEUSDT | 7 | 58 | -309 | 5 | -83 | -78 | 2 | 3 | exit fixed 50 bps | 5 | exit fixed 50 bps | 128 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 242 | 1 | 3 | exit target on the live centre | 4 | exit target on the live centre | 732 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 276 | 0 | 3 | time-out 120 s | 4 | time-out 120 s | 429 |
| BASUSDT | 6 | 41 | 2 | 4 | 26 | 96 | 2 | 0 | time-out 120 s | 3 | time-out 120 s | 158 |
| BLESSUSDT | 6 | 27 | 26 | 4 | 18 | 40 | 1 | 2 | time-out 120 s | 4 | time-out 120 s | 65 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 4 | 275 | 241 | 1 | 1 | exit fixed 200 bps | 2 | exit fixed 200 bps | 327 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -538 | 0 | 3 | time-out 30 s | 3 | time-out 30 s | -166 |
| HANAUSDT | 5 | 20 | 99 | 3 | 33 | 18 | 0 | 1 | base | 1 | exit half way | 92 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | -24 | 0 | 3 | exit target on the live centre | 3 | time-out 120 s | 148 |
| IRYSUSDT | 5 | 46 | 533 | 3 | 531 | 878 | 3 | 0 | exit fixed 200 bps | 3 | exit fixed 200 bps | 1 192 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 7 | 0 | 2 | exit fixed 200 bps | 3 | exit fixed 200 bps | 120 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 129 | 1 | 1 | exit to the centre | 2 | exit to the centre | 407 |
| MYXUSDT | 5 | 36 | 52 | 3 | 47 | 40 | 1 | 2 | time-out 30 s | 3 | time-out 120 s | 125 |
| PROMUSDT | 5 | 46 | 27 | 3 | 10 | 0 | 1 | 1 | exit fixed 100 bps | 2 | exit fixed 50 bps | 56 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | -615 | 1 | 2 | exit to the centre | 3 | exit half way | 202 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 52 | 0 | 3 | exit fixed 50 bps | 3 | exit fixed 100 bps | 132 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | -132 | 0 | 0 | base | 0 | exit target on the live centre | 678 |
| TAUSDT | 5 | 28 | 78 | 3 | 20 | 24 | 2 | 1 | time-out 120 s | 3 | time-out 120 s | 106 |

## stops

Settings: hard stop 4 sigma; hard stop 8 sigma; hard stop 16 sigma; price stop 1 x the fill's own distance from the centre past the fill; price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit; price stop 2 x the fill's own distance from the centre past the fill; price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit; side stop at 1.25 x the depth of the deepest rung (from the centre); side stop at 1.5 x the depth of the deepest rung (from the centre); side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 6 of 65 (equal 32, worse 27); of the coins with at least 5 episodes 5 of 44 (equal 15, worse 24).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 | 350 | -1 231 | 0 | 2 | base | 5 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 366 |
| ESPORTSUSDT | 22 | 453 | 676 | 20 | 681 | 629 | 3 | 4 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 18 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 701 |
| BULLAUSDT | 21 | 293 | 578 | 19 | 449 | 536 | 1 | 1 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 14 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 786 |
| BRUSDT | 18 | 244 | 1 552 | 16 | 1 712 | 1 634 | 0 | 1 | base | 4 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 1 357 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 2 100 | 0 | 0 | base | 0 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 1 613 |
| UAIUSDT | 18 | 181 | -264 | 16 | -466 | -41 | 3 | 5 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 16 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 202 |
| AKEUSDT | 17 | 535 | 936 | 15 | 886 | -2 832 | 1 | 4 | base | 5 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 646 |
| SKYAIUSDT | 17 | 599 | 703 | 15 | 529 | 529 | 0 | 0 | base | 0 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 649 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 142 | 0 | 0 | base | 0 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 161 |
| LABUSDT | 15 | 133 | 179 | 13 | 466 | 128 | 0 | 3 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 13 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 320 |
| BTRUSDT | 13 | 265 | 353 | 11 | 516 | 129 | 1 | 8 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 11 | price stop 2 x the fill's own distance from the centre past the fill | 370 |
| AGTUSDT | 11 | 143 | 70 | 9 | 50 | -154 | 0 | 3 | base | 3 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 18 |
| EVAAUSDT | 11 | 76 | 57 | 9 | 30 | 24 | 1 | 1 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 4 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 100 |
| JCTUSDT | 11 | 67 | 62 | 9 | 45 | 31 | 0 | 1 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 2 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 176 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 403 | 0 | 0 | base | 0 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 162 |
| XNYUSDT | 11 | 57 | 188 | 9 | 129 | 43 | 1 | 2 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 7 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 200 |
| BEATUSDT | 10 | 54 | -50 | 8 | -59 | -56 | 1 | 0 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 6 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | -9 |
| CLOUSDT | 10 | 71 | 265 | 8 | 244 | 244 | 0 | 0 | base | 0 | side stop at 1.5 x the depth of the deepest rung (from the centre) | 265 |
| NAORISUSDT | 10 | 82 | 320 | 8 | 236 | -755 | 0 | 2 | base | 2 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 271 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -260 | 2 | 1 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 8 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 153 |
| FHEUSDT | 9 | 52 | 849 | 7 | 369 | 369 | 0 | 0 | base | 0 | price stop 2 x the fill's own distance from the centre past the fill | 837 |
| MUSDT | 9 | 60 | 258 | 7 | 267 | 254 | 0 | 1 | base | 2 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 111 |
| ZEREBROUSDT | 9 | 49 | 686 | 7 | 677 | 677 | 0 | 0 | base | 0 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 552 |
| 4USDT | 8 | 37 | 130 | 6 | 75 | 94 | 3 | 0 | hard stop 16 sigma | 6 | hard stop 16 sigma | 163 |
| HUSDT | 7 | 42 | 349 | 5 | 292 | 274 | 0 | 1 | base | 3 | side stop at 1.5 x the depth of the deepest rung (from the centre) | 349 |
| PLAYUSDT | 7 | 50 | 180 | 5 | 74 | -37 | 0 | 1 | base | 1 | side stop at 1.5 x the depth of the deepest rung (from the centre) | 180 |
| TAKEUSDT | 7 | 58 | -309 | 5 | -83 | -33 | 1 | 2 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 5 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | -95 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | -53 | 0 | 4 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 4 | side stop at 1.25 x the depth of the deepest rung (from the centre) | 316 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 333 | 0 | 2 | base | 2 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 239 |
| BASUSDT | 6 | 41 | 2 | 4 | 26 | -1 996 | 1 | 1 | base | 2 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | -83 |
| BLESSUSDT | 6 | 27 | 26 | 4 | 18 | 18 | 0 | 0 | base | 0 | price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | -8 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 4 | 275 | 275 | 0 | 0 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 1 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 326 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -544 | 1 | 2 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 3 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | -95 |
| HANAUSDT | 5 | 20 | 99 | 3 | 33 | 33 | 0 | 0 | base | 0 | side stop at 1.25 x the depth of the deepest rung (from the centre) | 99 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | 46 | 1 | 2 | side stop at 1.5 x the depth of the deepest rung (from the centre) | 3 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 184 |
| IRYSUSDT | 5 | 46 | 533 | 3 | 531 | 83 | 0 | 1 | price stop 2 x the fill's own distance from the centre past the fill | 2 | price stop 2 x the fill's own distance from the centre past the fill | 607 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 9 | 0 | 1 | hard stop 16 sigma | 3 | price stop 1 x the fill's own distance from the centre past the fill | 89 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 133 | 0 | 0 | base | 0 | price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 206 |
| MYXUSDT | 5 | 36 | 52 | 3 | 47 | 47 | 0 | 0 | base | 0 | price stop 2 x the fill's own distance from the centre past the fill | 52 |
| PROMUSDT | 5 | 46 | 27 | 3 | 10 | 10 | 0 | 0 | base | 0 | hard stop 4 sigma | -22 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | 197 | 0 | 1 | hard stop 16 sigma | 3 | side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 215 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 30 | 0 | 1 | base | 1 | side stop at 1.25 x the depth of the deepest rung (from the centre) | 131 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | -132 | 0 | 0 | base | 0 | side stop at 1.5 x the depth of the deepest rung (from the centre) | 429 |
| TAUSDT | 5 | 28 | 78 | 3 | 20 | 20 | 0 | 0 | price stop 2 x the fill's own distance from the centre past the fill | 1 | price stop 2 x the fill's own distance from the centre past the fill | 79 |

## ladder depth

Settings: ladder x0.75; ladder x1.25; ladder x1.5; deepest 3 rungs only; shallowest 3 rungs only.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 35 of 68 (equal 1, worse 32); of the coins with at least 5 episodes 23 of 49 (equal 0, worse 26).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 23 | 567 | 551 | 21 | 350 | 118 | 11 | 10 | ladder x0.75 | 21 | ladder x0.75 | 892 |
| ESPORTSUSDT | 23 | 453 | 676 | 21 | 681 | -56 | 2 | 15 | base | 18 | deepest 3 rungs only | 666 |
| BRUSDT | 22 | 244 | 1 552 | 20 | 1 712 | 1 925 | 13 | 7 | ladder x0.75 | 20 | ladder x0.75 | 1 953 |
| BULLAUSDT | 22 | 293 | 578 | 20 | 449 | 603 | 12 | 8 | ladder x0.75 | 20 | ladder x0.75 | 825 |
| UAIUSDT | 22 | 181 | -264 | 20 | -466 | -925 | 6 | 10 | shallowest 3 rungs only | 20 | shallowest 3 rungs only | -23 |
| AKEUSDT | 19 | 535 | 936 | 17 | 886 | 705 | 1 | 4 | base | 5 | ladder x0.75 | 759 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 2 825 | 11 | 5 | ladder x0.75 | 16 | ladder x0.75 | 3 059 |
| SKYAIUSDT | 18 | 599 | 703 | 16 | 529 | 482 | 1 | 3 | base | 11 | shallowest 3 rungs only | 676 |
| AGTUSDT | 17 | 143 | 70 | 15 | 55 | 250 | 7 | 6 | ladder x1.5 | 15 | ladder x1.5 | 403 |
| LABUSDT | 17 | 133 | 179 | 15 | 466 | -9 | 0 | 10 | base | 12 | ladder x1.5 | 201 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 215 | 7 | 4 | ladder x0.75 | 11 | ladder x1.5 | 271 |
| BEATUSDT | 14 | 54 | -50 | 12 | -55 | -96 | 4 | 6 | ladder x0.75 | 12 | ladder x0.75 | 17 |
| BTRUSDT | 14 | 265 | 353 | 12 | 516 | 508 | 9 | 3 | ladder x0.75 | 12 | ladder x0.75 | 486 |
| EVAAUSDT | 13 | 76 | 57 | 11 | 36 | -45 | 3 | 5 | base | 9 | deepest 3 rungs only | 68 |
| NAORISUSDT | 13 | 82 | 320 | 11 | 293 | 502 | 10 | 1 | ladder x0.75 | 11 | ladder x0.75 | 574 |
| XNYUSDT | 13 | 57 | 188 | 11 | 145 | 249 | 7 | 4 | ladder x0.75 | 11 | ladder x0.75 | 316 |
| CLOUSDT | 12 | 71 | 265 | 10 | 244 | 401 | 9 | 1 | ladder x0.75 | 10 | ladder x0.75 | 494 |
| JCTUSDT | 12 | 67 | 62 | 10 | 45 | 25 | 4 | 6 | ladder x0.75 | 10 | ladder x0.75 | 75 |
| ZEREBROUSDT | 12 | 49 | 686 | 10 | 678 | 807 | 5 | 5 | ladder x0.75 | 10 | ladder x0.75 | 931 |
| FHEUSDT | 11 | 52 | 849 | 9 | 369 | 276 | 3 | 3 | base | 6 | ladder x0.75 | 812 |
| MUSDT | 11 | 60 | 258 | 9 | 252 | 22 | 2 | 7 | ladder x0.75 | 9 | ladder x0.75 | 384 |
| PLAYUSDT | 11 | 50 | 180 | 9 | 187 | 449 | 7 | 2 | ladder x0.75 | 9 | ladder x0.75 | 484 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 385 | 0 | 1 | base | 1 | ladder x0.75 | 832 |
| 4USDT | 10 | 37 | 130 | 8 | 75 | 37 | 1 | 2 | ladder x0.75 | 3 | ladder x0.75 | 150 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -204 | 1 | 4 | ladder x0.75 | 5 | ladder x0.75 | 136 |
| TAKEUSDT | 9 | 58 | -309 | 7 | -83 | -82 | 1 | 4 | ladder x1.5 | 7 | ladder x1.5 | -112 |
| BASUSDT | 8 | 41 | 2 | 6 | 68 | 0 | 2 | 3 | ladder x1.5 | 6 | ladder x1.5 | 91 |
| BROCCOLIF3BUSDT | 8 | 74 | 316 | 6 | 275 | 362 | 3 | 0 | ladder x0.75 | 3 | ladder x0.75 | 418 |
| HUSDT | 8 | 42 | 349 | 6 | 292 | 178 | 0 | 3 | base | 4 | ladder x1.25 | 333 |
| BLESSUSDT | 7 | 27 | 26 | 5 | 20 | 113 | 2 | 3 | ladder x0.75 | 5 | ladder x0.75 | 125 |
| IRYSUSDT | 7 | 46 | 533 | 5 | 531 | 335 | 1 | 2 | ladder x0.75 | 5 | ladder x0.75 | 1 576 |
| MYXUSDT | 7 | 36 | 52 | 5 | 51 | 29 | 1 | 2 | base | 4 | ladder x1.25 | 46 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 455 | 0 | 4 | ladder x0.75 | 4 | ladder x0.75 | 322 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 34 | 0 | 3 | ladder x1.5 | 3 | ladder x1.5 | 479 |
| HANAUSDT | 6 | 20 | 99 | 4 | 53 | 59 | 2 | 2 | ladder x0.75 | 4 | ladder x0.75 | 117 |
| HEIUSDT | 6 | 12 | 30 | 4 | -4 | 218 | 3 | 1 | ladder x0.75 | 4 | ladder x0.75 | 318 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -722 | 1 | 3 | deepest 3 rungs only | 4 | shallowest 3 rungs only | -229 |
| PROMUSDT | 6 | 46 | 27 | 4 | 10 | -5 | 2 | 1 | ladder x1.25 | 4 | ladder x1.25 | 101 |
| TAUSDT | 6 | 28 | 78 | 4 | 20 | 53 | 2 | 1 | ladder x0.75 | 3 | ladder x0.75 | 122 |
| AIOTUSDT | 5 | 27 | 326 | 3 | 103 | 94 | 2 | 1 | ladder x0.75 | 3 | ladder x0.75 | 362 |
| EPICUSDT | 5 | 130 | 137 | 3 | 318 | 305 | 0 | 1 | ladder x0.75 | 3 | ladder x0.75 | 405 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | 125 | 1 | 2 | ladder x0.75 | 3 | ladder x0.75 | 270 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 34 | 2 | 1 | ladder x0.75 | 3 | ladder x0.75 | 191 |
| KOMAUSDT | 5 | 39 | 364 | 3 | 365 | 408 | 3 | 0 | ladder x0.75 | 3 | ladder x0.75 | 428 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 239 | 3 | 0 | ladder x0.75 | 3 | ladder x0.75 | 427 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | 112 | 0 | 3 | deepest 3 rungs only | 3 | ladder x1.25 | 241 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 17 | 0 | 1 | base | 1 | shallowest 3 rungs only | 131 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | 117 | 3 | 0 | ladder x0.75 | 3 | ladder x0.75 | 1 167 |
| TRUTHUSDT | 5 | 38 | 61 | 3 | 77 | 177 | 2 | 0 | ladder x1.5 | 3 | ladder x1.5 | 178 |

## Kalman gain / sigma window, ladder in its own sigma

Settings: Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma; Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma; Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma; Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma; Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma; Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma; Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma; Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 39 of 75 (equal 3, worse 33); of the coins with at least 5 episodes 27 of 54 (equal 0, worse 27).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 27 | 567 | 551 | 25 | 500 | 664 | 14 | 11 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 25 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 1 205 |
| ESPORTSUSDT | 25 | 453 | 676 | 23 | 681 | 119 | 7 | 11 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 23 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 877 |
| LABUSDT | 23 | 133 | 179 | 21 | 144 | 135 | 12 | 8 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 21 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 763 |
| BRUSDT | 22 | 244 | 1 552 | 20 | 1 712 | 1 753 | 10 | 8 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 20 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 2 081 |
| BULLAUSDT | 22 | 293 | 578 | 20 | 449 | 666 | 11 | 9 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 20 | Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 922 |
| UAIUSDT | 22 | 181 | -264 | 20 | -466 | -572 | 6 | 11 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 20 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | -137 |
| AKEUSDT | 21 | 535 | 936 | 19 | 886 | 651 | 5 | 11 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 17 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 1 289 |
| AGTUSDT | 20 | 143 | 70 | 18 | 70 | -314 | 6 | 8 | Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 18 | Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 164 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 2 070 | 5 | 11 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 16 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 2 465 |
| SKYAIUSDT | 18 | 599 | 703 | 16 | 529 | -90 | 7 | 8 | Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 16 | Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 804 |
| BLUAIUSDT | 17 | 181 | 158 | 15 | 142 | 213 | 10 | 3 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 15 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 382 |
| PLAYUSDT | 17 | 50 | 180 | 15 | 187 | 322 | 10 | 5 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 15 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 380 |
| CLOUSDT | 15 | 71 | 265 | 13 | 252 | 434 | 9 | 3 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 13 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 626 |
| EVAAUSDT | 15 | 76 | 57 | 13 | 36 | 125 | 7 | 4 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 13 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 358 |
| JCTUSDT | 15 | 67 | 62 | 13 | 45 | -11 | 7 | 6 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 13 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 98 |
| BEATUSDT | 14 | 54 | -50 | 12 | -55 | 106 | 6 | 6 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 12 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 137 |
| BTRUSDT | 14 | 265 | 353 | 12 | 516 | 394 | 5 | 7 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 12 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 425 |
| NAORISUSDT | 14 | 82 | 320 | 12 | 236 | 245 | 7 | 3 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 12 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 622 |
| XNYUSDT | 14 | 57 | 188 | 12 | 145 | 257 | 9 | 3 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 12 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 377 |
| 4USDT | 13 | 37 | 130 | 11 | 69 | 24 | 2 | 5 | Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 11 | Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 170 |
| HUSDT | 13 | 42 | 349 | 11 | 194 | -370 | 3 | 4 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 11 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 453 |
| BASUSDT | 12 | 41 | 2 | 10 | 2 | 190 | 5 | 3 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 10 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 321 |
| BROCCOLIF3BUSDT | 11 | 74 | 316 | 9 | 272 | 22 | 2 | 3 | base | 6 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 307 |
| FHEUSDT | 11 | 52 | 849 | 9 | 369 | 276 | 4 | 4 | Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 9 | Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 884 |
| MUSDT | 11 | 60 | 258 | 9 | 252 | 268 | 5 | 4 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 9 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 406 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 337 | 5 | 4 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 9 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 1 312 |
| ZEREBROUSDT | 11 | 49 | 686 | 9 | 678 | 764 | 4 | 4 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 8 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 883 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -323 | 3 | 5 | Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 8 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 129 |
| TAKEUSDT | 10 | 58 | -309 | 8 | -83 | 16 | 4 | 2 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 8 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 49 |
| HEIUSDT | 8 | 12 | 30 | 6 | -4 | -91 | 1 | 2 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 6 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 230 |
| IRYSUSDT | 8 | 46 | 533 | 6 | 531 | 522 | 2 | 1 | Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | 6 | Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | 2 362 |
| LYNUSDT | 8 | 74 | 313 | 6 | 133 | 78 | 1 | 2 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 6 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 392 |
| TACUSDT | 8 | 44 | 577 | 6 | 271 | 310 | 1 | 2 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 4 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 809 |
| TAUSDT | 8 | 28 | 78 | 6 | 20 | 28 | 3 | 3 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 6 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 146 |
| AIOTUSDT | 7 | 27 | 326 | 5 | 326 | 224 | 3 | 1 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 5 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 451 |
| BLESSUSDT | 7 | 27 | 26 | 5 | 20 | 69 | 3 | 2 | Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | 5 | Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | 118 |
| KOMAUSDT | 7 | 39 | 364 | 5 | 364 | 415 | 3 | 2 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 5 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 460 |
| MYXUSDT | 7 | 36 | 52 | 5 | 51 | 84 | 2 | 2 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 5 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 169 |
| PTBUSDT | 7 | 108 | 202 | 5 | 263 | 216 | 0 | 2 | base | 3 | Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | 320 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 530 | 1 | 3 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 4 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 746 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 457 | 3 | 1 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 4 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 457 |
| HANAUSDT | 6 | 20 | 99 | 4 | 53 | 57 | 2 | 2 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 4 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 144 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -494 | 1 | 3 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 4 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 20 |
| PROMUSDT | 6 | 46 | 27 | 4 | 10 | 39 | 2 | 1 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 4 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 145 |
| TSTUSDT | 6 | 10 | -56 | 4 | -56 | -116 | 1 | 1 | Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 4 | Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 9 |
| 币安人生USDT | 6 | 7 | 47 | 4 | 47 | 58 | 2 | 2 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 4 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 130 |
| EPICUSDT | 5 | 130 | 137 | 3 | 318 | 323 | 2 | 1 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 3 | Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 525 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | 124 | 2 | 1 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 3 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 168 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 23 | 2 | 1 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 3 | Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 138 |
| QUSDT | 5 | 136 | 128 | 3 | 115 | 119 | 2 | 1 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 3 | Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 363 |
| RESOLVUSDT | 5 | 17 | 43 | 3 | 40 | 27 | 2 | 1 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 3 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 87 |
| SWARMSUSDT | 5 | 110 | 188 | 3 | -92 | -220 | 1 | 2 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 3 | Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 269 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | -43 | 0 | 2 | base | 2 | Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 102 |
| TRUTHUSDT | 5 | 38 | 61 | 3 | 77 | -270 | 1 | 2 | Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 3 | Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 132 |

## arming gate (burst side, moving)

Settings: arm only the burst side (the side of the last wick); arm only while the coin moves (60-s range >= 30 sigma); arm only while the coin moves (60-s range >= 60 sigma); arm only while the 60-s range >= 0.5 x the distance of rung 1; arm only while the 60-s range >= 1 x the distance of rung 1; arm only while the 60-s range >= 3 x the coin's rest 60-s range; arm only while the 60-s range >= 6 x the coin's rest 60-s range; burst side only and moving (>= 30 sigma); burst side only and the 60-s range >= 1 x the distance of rung 1; burst side only and the 60-s range >= 3 x the coin's rest 60-s range.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 8 of 65 (equal 18, worse 39); of the coins with at least 5 episodes 5 of 44 (equal 11, worse 28).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 | 350 | 1 | 1 | 4 | base | 5 | arm only the burst side (the side of the last wick) | 291 |
| ESPORTSUSDT | 22 | 453 | 676 | 20 | 681 | 776 | 4 | 16 | arm only while the coin moves (60-s range >= 30 sigma) | 20 | arm only while the coin moves (60-s range >= 30 sigma) | 818 |
| BULLAUSDT | 21 | 293 | 578 | 19 | 449 | 449 | 0 | 0 | base | 0 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 463 |
| BRUSDT | 18 | 244 | 1 552 | 16 | 1 712 | 1 336 | 1 | 6 | base | 7 | arm only the burst side (the side of the last wick) | 1 115 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 1 728 | 0 | 1 | base | 1 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 1 950 |
| UAIUSDT | 18 | 181 | -264 | 16 | -466 | -442 | 5 | 9 | burst side only and the 60-s range >= 3 x the coin's rest 60-s range | 16 | burst side only and the 60-s range >= 3 x the coin's rest 60-s range | -147 |
| AKEUSDT | 17 | 535 | 936 | 15 | 886 | 525 | 2 | 10 | arm only the burst side (the side of the last wick) | 13 | arm only the burst side (the side of the last wick) | 1 213 |
| SKYAIUSDT | 17 | 599 | 703 | 15 | 529 | 511 | 5 | 5 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 14 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 715 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 134 | 0 | 2 | base | 2 | arm only while the 60-s range >= 1 x the distance of rung 1 | 194 |
| LABUSDT | 15 | 133 | 179 | 13 | 466 | 258 | 2 | 9 | arm only the burst side (the side of the last wick) | 13 | arm only the burst side (the side of the last wick) | 441 |
| BTRUSDT | 13 | 265 | 353 | 11 | 516 | 469 | 3 | 6 | arm only the burst side (the side of the last wick) | 11 | arm only the burst side (the side of the last wick) | 541 |
| AGTUSDT | 11 | 143 | 70 | 9 | 50 | -199 | 2 | 3 | burst side only and moving (>= 30 sigma) | 6 | burst side only and moving (>= 30 sigma) | 135 |
| EVAAUSDT | 11 | 76 | 57 | 9 | 30 | 26 | 0 | 1 | base | 1 | arm only while the coin moves (60-s range >= 60 sigma) | 51 |
| JCTUSDT | 11 | 67 | 62 | 9 | 45 | 19 | 0 | 2 | arm only the burst side (the side of the last wick) | 2 | arm only the burst side (the side of the last wick) | 164 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 403 | 0 | 0 | base | 0 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 856 |
| XNYUSDT | 11 | 57 | 188 | 9 | 129 | 129 | 0 | 0 | base | 0 | arm only the burst side (the side of the last wick) | 131 |
| BEATUSDT | 10 | 54 | -50 | 8 | -59 | -67 | 0 | 1 | arm only the burst side (the side of the last wick) | 6 | arm only the burst side (the side of the last wick) | 11 |
| CLOUSDT | 10 | 71 | 265 | 8 | 244 | 244 | 0 | 0 | base | 0 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 250 |
| NAORISUSDT | 10 | 82 | 320 | 8 | 236 | 211 | 0 | 1 | base | 1 | arm only while the coin moves (60-s range >= 30 sigma) | 262 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -257 | 0 | 0 | base | 0 | arm only the burst side (the side of the last wick) | 22 |
| FHEUSDT | 9 | 52 | 849 | 7 | 369 | 369 | 0 | 0 | base | 0 | arm only the burst side (the side of the last wick) | 677 |
| MUSDT | 9 | 60 | 258 | 7 | 267 | 15 | 1 | 4 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 5 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 269 |
| ZEREBROUSDT | 9 | 49 | 686 | 7 | 677 | 605 | 0 | 1 | base | 1 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 391 |
| 4USDT | 8 | 37 | 130 | 6 | 75 | 67 | 1 | 3 | arm only while the 60-s range >= 6 x the coin's rest 60-s range | 5 | arm only while the 60-s range >= 6 x the coin's rest 60-s range | 159 |
| HUSDT | 7 | 42 | 349 | 5 | 292 | 96 | 0 | 3 | base | 3 | arm only the burst side (the side of the last wick) | 169 |
| PLAYUSDT | 7 | 50 | 180 | 5 | 74 | 14 | 0 | 3 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 4 | arm only while the 60-s range >= 6 x the coin's rest 60-s range | 181 |
| TAKEUSDT | 7 | 58 | -309 | 5 | -83 | 0 | 2 | 3 | arm only while the coin moves (60-s range >= 60 sigma) | 5 | arm only while the coin moves (60-s range >= 60 sigma) | 0 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 140 | 0 | 4 | arm only while the 60-s range >= 6 x the coin's rest 60-s range | 4 | arm only while the 60-s range >= 1 x the distance of rung 1 | 232 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 273 | 1 | 3 | arm only while the coin moves (60-s range >= 60 sigma) | 4 | arm only while the coin moves (60-s range >= 60 sigma) | 564 |
| BASUSDT | 6 | 41 | 2 | 4 | 26 | -14 | 1 | 3 | arm only while the coin moves (60-s range >= 60 sigma) | 4 | arm only while the coin moves (60-s range >= 60 sigma) | 49 |
| BLESSUSDT | 6 | 27 | 26 | 4 | 18 | 18 | 0 | 0 | arm only while the 60-s range >= 3 x the coin's rest 60-s range | 1 | arm only while the 60-s range >= 1 x the distance of rung 1 | 65 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 4 | 275 | 257 | 0 | 2 | base | 2 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 242 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -586 | 1 | 2 | burst side only and moving (>= 30 sigma) | 3 | arm only the burst side (the side of the last wick) | -153 |
| HANAUSDT | 5 | 20 | 99 | 3 | 33 | 33 | 0 | 0 | base | 0 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 69 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | -44 | 1 | 2 | arm only the burst side (the side of the last wick) | 3 | arm only the burst side (the side of the last wick) | 30 |
| IRYSUSDT | 5 | 46 | 533 | 3 | 531 | 285 | 0 | 3 | arm only while the 60-s range >= 1 x the distance of rung 1 | 3 | arm only while the 60-s range >= 1 x the distance of rung 1 | 545 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 11 | 0 | 0 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 3 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 90 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 115 | 0 | 1 | base | 1 | arm only while the 60-s range >= 3 x the coin's rest 60-s range | 311 |
| MYXUSDT | 5 | 36 | 52 | 3 | 47 | 10 | 1 | 2 | arm only while the 60-s range >= 6 x the coin's rest 60-s range | 3 | arm only while the 60-s range >= 6 x the coin's rest 60-s range | 67 |
| PROMUSDT | 5 | 46 | 27 | 3 | 10 | 13 | 2 | 1 | arm only while the 60-s range >= 1 x the distance of rung 1 | 3 | arm only while the coin moves (60-s range >= 30 sigma) | 64 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | 366 | 1 | 1 | arm only the burst side (the side of the last wick) | 3 | arm only the burst side (the side of the last wick) | 433 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 76 | 0 | 0 | base | 0 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 94 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | -132 | 0 | 0 | base | 0 | arm only while the 60-s range >= 0.5 x the distance of rung 1 | 656 |
| TAUSDT | 5 | 28 | 78 | 3 | 20 | 4 | 0 | 1 | base | 1 | arm only the burst side (the side of the last wick) | 72 |

## re-arm of a rung

Settings: re-arm cool-down: a rung stays off 60 s after a break exit; re-arm cool-down: a rung stays off 300 s after a break exit; re-arm cool-down: a rung stays off until the price is back at the centre; exit at 10 s if not back + the rung stays off until the price is back at the centre; exit at 30 s if not back + the rung stays off until the price is back at the centre; no re-arm of a rung within the window (one fill per rung and window); one fill per side and window.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 12 of 65 (equal 23, worse 30); of the coins with at least 5 episodes 9 of 44 (equal 13, worse 22).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 | 350 | 792 | 8 | 10 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 20 | exit at 10 s if not back + the rung stays off until the price is back at the centre | 1 180 |
| ESPORTSUSDT | 22 | 453 | 676 | 20 | 681 | 748 | 4 | 7 | re-arm cool-down: a rung stays off 300 s after a break exit | 20 | re-arm cool-down: a rung stays off 300 s after a break exit | 779 |
| BULLAUSDT | 21 | 293 | 578 | 19 | 449 | 151 | 3 | 6 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 14 | re-arm cool-down: a rung stays off until the price is back at the centre | 582 |
| BRUSDT | 18 | 244 | 1 552 | 16 | 1 712 | 1 472 | 1 | 2 | base | 7 | re-arm cool-down: a rung stays off 60 s after a break exit | 1 546 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 1 640 | 0 | 1 | base | 1 | re-arm cool-down: a rung stays off until the price is back at the centre | 2 280 |
| UAIUSDT | 18 | 181 | -264 | 16 | -466 | -194 | 6 | 2 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 16 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 849 |
| AKEUSDT | 17 | 535 | 936 | 15 | 886 | 675 | 5 | 9 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 15 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 1 226 |
| SKYAIUSDT | 17 | 599 | 703 | 15 | 529 | 529 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 697 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 202 | 1 | 4 | no re-arm of a rung within the window (one fill per rung and window) | 7 | no re-arm of a rung within the window (one fill per rung and window) | 259 |
| LABUSDT | 15 | 133 | 179 | 13 | 466 | 110 | 0 | 9 | re-arm cool-down: a rung stays off 300 s after a break exit | 13 | exit at 10 s if not back + the rung stays off until the price is back at the centre | 347 |
| BTRUSDT | 13 | 265 | 353 | 11 | 516 | 249 | 3 | 6 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 9 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 433 |
| AGTUSDT | 11 | 143 | 70 | 9 | 50 | 538 | 5 | 3 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 9 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 603 |
| EVAAUSDT | 11 | 76 | 57 | 9 | 30 | -0 | 0 | 3 | one fill per side and window | 4 | exit at 10 s if not back + the rung stays off until the price is back at the centre | 109 |
| JCTUSDT | 11 | 67 | 62 | 9 | 45 | 112 | 1 | 1 | no re-arm of a rung within the window (one fill per rung and window) | 3 | no re-arm of a rung within the window (one fill per rung and window) | 153 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 403 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 932 |
| XNYUSDT | 11 | 57 | 188 | 9 | 129 | 129 | 0 | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 3 | re-arm cool-down: a rung stays off 60 s after a break exit | 200 |
| BEATUSDT | 10 | 54 | -50 | 8 | -59 | -70 | 3 | 3 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 6 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 164 |
| CLOUSDT | 10 | 71 | 265 | 8 | 244 | 244 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 265 |
| NAORISUSDT | 10 | 82 | 320 | 8 | 236 | 236 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 320 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -117 | 2 | 0 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 2 | exit at 10 s if not back + the rung stays off until the price is back at the centre | 266 |
| FHEUSDT | 9 | 52 | 849 | 7 | 369 | 369 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 849 |
| MUSDT | 9 | 60 | 258 | 7 | 267 | 177 | 2 | 2 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 4 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 281 |
| ZEREBROUSDT | 9 | 49 | 686 | 7 | 677 | 677 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 686 |
| 4USDT | 8 | 37 | 130 | 6 | 75 | 75 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 130 |
| HUSDT | 7 | 42 | 349 | 5 | 292 | 292 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 349 |
| PLAYUSDT | 7 | 50 | 180 | 5 | 74 | -45 | 0 | 1 | base | 1 | re-arm cool-down: a rung stays off 60 s after a break exit | 180 |
| TAKEUSDT | 7 | 58 | -309 | 5 | -83 | 109 | 2 | 3 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 5 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 129 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 116 | 0 | 4 | no re-arm of a rung within the window (one fill per rung and window) | 4 | no re-arm of a rung within the window (one fill per rung and window) | 341 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 210 | 0 | 2 | re-arm cool-down: a rung stays off 300 s after a break exit | 3 | re-arm cool-down: a rung stays off 300 s after a break exit | 433 |
| BASUSDT | 6 | 41 | 2 | 4 | 26 | -20 | 1 | 2 | base | 3 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 25 |
| BLESSUSDT | 6 | 27 | 26 | 4 | 18 | -8 | 0 | 1 | base | 1 | re-arm cool-down: a rung stays off 60 s after a break exit | 26 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 4 | 275 | 275 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off until the price is back at the centre | 316 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -521 | 0 | 3 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 3 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 5 |
| HANAUSDT | 5 | 20 | 99 | 3 | 33 | 33 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 99 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | 65 | 0 | 1 | base | 1 | one fill per side and window | 129 |
| IRYSUSDT | 5 | 46 | 533 | 3 | 531 | 666 | 2 | 1 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 3 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 697 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 9 | 0 | 1 | base | 1 | re-arm cool-down: a rung stays off 60 s after a break exit | 89 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 133 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 313 |
| MYXUSDT | 5 | 36 | 52 | 3 | 47 | 42 | 1 | 2 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 3 | exit at 30 s if not back + the rung stays off until the price is back at the centre | 103 |
| PROMUSDT | 5 | 46 | 27 | 3 | 10 | 0 | 0 | 1 | no re-arm of a rung within the window (one fill per rung and window) | 3 | no re-arm of a rung within the window (one fill per rung and window) | 35 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | -25 | 0 | 1 | one fill per side and window | 3 | re-arm cool-down: a rung stays off 60 s after a break exit | 202 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 42 | 0 | 1 | base | 1 | re-arm cool-down: a rung stays off 60 s after a break exit | 129 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | -132 | 0 | 0 | base | 0 | re-arm cool-down: a rung stays off 60 s after a break exit | 577 |
| TAUSDT | 5 | 28 | 78 | 3 | 20 | 2 | 0 | 1 | base | 1 | re-arm cool-down: a rung stays off 60 s after a break exit | 78 |

## return reaction

Settings: reaction: turn 10 %; reaction: turn 50 %; reaction: volume repeat; reaction: tape decay.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 13 of 65 (equal 35, worse 17); of the coins with at least 5 episodes 9 of 44 (equal 21, worse 14).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 | 350 | 363 | 3 | 5 | reaction: tape decay | 20 | reaction: tape decay | 715 |
| ESPORTSUSDT | 22 | 453 | 676 | 20 | 681 | 791 | 5 | 5 | reaction: tape decay | 19 | reaction: tape decay | 1 225 |
| BULLAUSDT | 21 | 293 | 578 | 19 | 449 | 539 | 4 | 1 | reaction: volume repeat | 5 | reaction: volume repeat | 761 |
| BRUSDT | 18 | 244 | 1 552 | 16 | 1 712 | 1 717 | 1 | 1 | reaction: volume repeat | 16 | reaction: volume repeat | 1 869 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 2 100 | 0 | 0 | base | 0 | reaction: turn 10 % | 2 319 |
| UAIUSDT | 18 | 181 | -264 | 16 | -466 | -520 | 2 | 3 | reaction: volume repeat | 16 | reaction: volume repeat | -225 |
| AKEUSDT | 17 | 535 | 936 | 15 | 886 | 861 | 0 | 1 | reaction: turn 50 % | 14 | reaction: turn 50 % | 1 030 |
| SKYAIUSDT | 17 | 599 | 703 | 15 | 529 | 479 | 1 | 4 | reaction: turn 50 % | 6 | reaction: turn 10 % | 730 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 114 | 4 | 4 | base | 10 | reaction: turn 10 % | 163 |
| LABUSDT | 15 | 133 | 179 | 13 | 466 | 485 | 1 | 0 | reaction: turn 10 % | 13 | reaction: turn 10 % | 227 |
| BTRUSDT | 13 | 265 | 353 | 11 | 516 | 303 | 1 | 1 | base | 2 | reaction: turn 10 % | 349 |
| AGTUSDT | 11 | 143 | 70 | 9 | 50 | 50 | 0 | 0 | base | 0 | reaction: turn 10 % | 70 |
| EVAAUSDT | 11 | 76 | 57 | 9 | 30 | 11 | 0 | 2 | base | 8 | reaction: turn 10 % | 49 |
| JCTUSDT | 11 | 67 | 62 | 9 | 45 | 45 | 0 | 0 | reaction: volume repeat | 6 | reaction: volume repeat | 62 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 319 | 1 | 3 | reaction: turn 10 % | 9 | reaction: turn 10 % | 962 |
| XNYUSDT | 11 | 57 | 188 | 9 | 129 | 45 | 1 | 1 | base | 3 | reaction: turn 50 % | 105 |
| BEATUSDT | 10 | 54 | -50 | 8 | -59 | -66 | 0 | 1 | base | 5 | reaction: turn 10 % | -49 |
| CLOUSDT | 10 | 71 | 265 | 8 | 244 | 244 | 0 | 0 | reaction: turn 10 % | 8 | reaction: turn 10 % | 276 |
| NAORISUSDT | 10 | 82 | 320 | 8 | 236 | 248 | 1 | 0 | reaction: turn 50 % | 2 | reaction: turn 50 % | 371 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -258 | 0 | 1 | reaction: turn 50 % | 2 | reaction: turn 50 % | 229 |
| FHEUSDT | 9 | 52 | 849 | 7 | 369 | 369 | 0 | 0 | base | 0 | reaction: turn 10 % | 849 |
| MUSDT | 9 | 60 | 258 | 7 | 267 | 272 | 1 | 1 | reaction: volume repeat | 7 | reaction: turn 10 % | 268 |
| ZEREBROUSDT | 9 | 49 | 686 | 7 | 677 | 668 | 0 | 1 | reaction: turn 10 % | 2 | reaction: turn 10 % | 683 |
| 4USDT | 8 | 37 | 130 | 6 | 75 | 75 | 0 | 0 | base | 0 | reaction: turn 10 % | 130 |
| HUSDT | 7 | 42 | 349 | 5 | 292 | 292 | 0 | 0 | base | 0 | reaction: turn 10 % | 349 |
| PLAYUSDT | 7 | 50 | 180 | 5 | 74 | 74 | 0 | 0 | base | 0 | reaction: turn 10 % | 180 |
| TAKEUSDT | 7 | 58 | -309 | 5 | -83 | -83 | 0 | 0 | reaction: volume repeat | 3 | reaction: volume repeat | -306 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 578 | 0 | 0 | base | 0 | reaction: turn 10 % | 209 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 223 | 1 | 2 | reaction: volume repeat | 4 | reaction: volume repeat | 466 |
| BASUSDT | 6 | 41 | 2 | 4 | 26 | 26 | 0 | 0 | base | 0 | reaction: turn 10 % | 2 |
| BLESSUSDT | 6 | 27 | 26 | 4 | 18 | 18 | 0 | 0 | base | 0 | reaction: turn 10 % | 26 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 4 | 275 | 275 | 0 | 0 | reaction: turn 10 % | 4 | reaction: turn 10 % | 331 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -447 | 0 | 0 | base | 0 | reaction: turn 10 % | -418 |
| HANAUSDT | 5 | 20 | 99 | 3 | 33 | 37 | 1 | 0 | reaction: turn 10 % | 2 | reaction: turn 10 % | 105 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | 71 | 0 | 1 | base | 1 | reaction: turn 50 % | 69 |
| IRYSUSDT | 5 | 46 | 533 | 3 | 531 | 531 | 0 | 0 | base | 0 | reaction: turn 10 % | 533 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 11 | 0 | 0 | base | 0 | reaction: tape decay | 95 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 133 | 0 | 0 | base | 0 | reaction: turn 10 % | 313 |
| MYXUSDT | 5 | 36 | 52 | 3 | 47 | 26 | 0 | 1 | reaction: turn 10 % | 3 | reaction: turn 10 % | 57 |
| PROMUSDT | 5 | 46 | 27 | 3 | 10 | 37 | 2 | 1 | reaction: volume repeat | 3 | reaction: volume repeat | 128 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | 263 | 0 | 0 | base | 0 | reaction: turn 50 % | 364 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 76 | 0 | 0 | base | 0 | reaction: turn 10 % | 131 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | -132 | 0 | 0 | reaction: tape decay | 3 | reaction: tape decay | 589 |
| TAUSDT | 5 | 28 | 78 | 3 | 20 | 20 | 0 | 0 | base | 0 | reaction: turn 10 % | 78 |

## cancel-and-exit

Settings: cancel-and-exit 50 ms; cancel-and-exit 200 ms; cancel-and-exit 1000 ms.

Coins where the setting chosen on the coin's earlier episodes beat the coin's own base on its later episodes: 5 of 65 (equal 38, worse 22); of the coins with at least 5 episodes 2 of 44 (equal 25, worse 17).

| coin | episodes | fills_base | usd_base_all | later_episodes | usd_base_later | usd_chosen_later | later_up | later_down | chosen_for_the_last_episode | times_not_base | best_setting_over_all_episodes | usd_best_setting_over_all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567 | 551 | 20 | 350 | 350 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 133 |
| ESPORTSUSDT | 22 | 453 | 676 | 20 | 681 | 67 | 1 | 2 | base | 3 | cancel-and-exit 1000 ms | -677 |
| BULLAUSDT | 21 | 293 | 578 | 19 | 449 | 449 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 86 |
| BRUSDT | 18 | 244 | 1 552 | 16 | 1 712 | 1 387 | 2 | 4 | base | 7 | cancel-and-exit 1000 ms | 1 019 |
| SIRENUSDT | 18 | 526 | 2 319 | 16 | 2 100 | 2 100 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 1 301 |
| UAIUSDT | 18 | 181 | -264 | 16 | -466 | -300 | 4 | 6 | cancel-and-exit 1000 ms | 11 | cancel-and-exit 1000 ms | 148 |
| AKEUSDT | 17 | 535 | 936 | 15 | 886 | 254 | 1 | 4 | base | 5 | cancel-and-exit 1000 ms | 508 |
| SKYAIUSDT | 17 | 599 | 703 | 15 | 529 | 529 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 300 |
| BLUAIUSDT | 16 | 181 | 158 | 14 | 142 | 132 | 0 | 2 | base | 3 | cancel-and-exit 200 ms | 90 |
| LABUSDT | 15 | 133 | 179 | 13 | 466 | 398 | 0 | 2 | base | 2 | cancel-and-exit 1000 ms | 46 |
| BTRUSDT | 13 | 265 | 353 | 11 | 516 | 464 | 5 | 4 | cancel-and-exit 1000 ms | 11 | cancel-and-exit 1000 ms | 437 |
| AGTUSDT | 11 | 143 | 70 | 9 | 50 | 50 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | -32 |
| EVAAUSDT | 11 | 76 | 57 | 9 | 30 | 20 | 2 | 4 | cancel-and-exit 1000 ms | 8 | cancel-and-exit 1000 ms | 193 |
| JCTUSDT | 11 | 67 | 62 | 9 | 45 | 45 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | -33 |
| TRADOORUSDT | 11 | 187 | 946 | 9 | 403 | 403 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 53 |
| XNYUSDT | 11 | 57 | 188 | 9 | 129 | 129 | 0 | 0 | base | 0 | cancel-and-exit 50 ms | 177 |
| BEATUSDT | 10 | 54 | -50 | 8 | -59 | -69 | 2 | 2 | cancel-and-exit 1000 ms | 6 | cancel-and-exit 1000 ms | -36 |
| CLOUSDT | 10 | 71 | 265 | 8 | 244 | -68 | 0 | 1 | base | 2 | cancel-and-exit 1000 ms | 159 |
| NAORISUSDT | 10 | 82 | 320 | 8 | 236 | -288 | 0 | 2 | base | 2 | cancel-and-exit 1000 ms | 209 |
| PIPPINUSDT | 10 | 111 | 7 | 8 | -257 | -257 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | -45 |
| FHEUSDT | 9 | 52 | 849 | 7 | 369 | 369 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 792 |
| MUSDT | 9 | 60 | 258 | 7 | 267 | 267 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 180 |
| ZEREBROUSDT | 9 | 49 | 686 | 7 | 677 | 677 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 444 |
| 4USDT | 8 | 37 | 130 | 6 | 75 | 75 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 73 |
| HUSDT | 7 | 42 | 349 | 5 | 292 | 292 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 232 |
| PLAYUSDT | 7 | 50 | 180 | 5 | 74 | 52 | 0 | 1 | base | 1 | cancel-and-exit 1000 ms | 143 |
| TAKEUSDT | 7 | 58 | -309 | 5 | -83 | -83 | 0 | 0 | cancel-and-exit 1000 ms | 1 | cancel-and-exit 1000 ms | -302 |
| ARIAUSDT | 6 | 461 | 209 | 4 | 578 | 578 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | -295 |
| BANKUSDT | 6 | 78 | 378 | 4 | 444 | 358 | 0 | 1 | base | 1 | cancel-and-exit 50 ms | 290 |
| BASUSDT | 6 | 41 | 2 | 4 | 26 | -51 | 1 | 3 | cancel-and-exit 1000 ms | 4 | cancel-and-exit 1000 ms | 21 |
| BLESSUSDT | 6 | 27 | 26 | 4 | 18 | 18 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 32 |
| BROCCOLIF3BUSDT | 6 | 74 | 316 | 4 | 275 | 225 | 1 | 1 | cancel-and-exit 200 ms | 3 | cancel-and-exit 200 ms | 320 |
| POWERUSDT | 6 | 121 | -418 | 4 | -447 | -528 | 0 | 3 | cancel-and-exit 1000 ms | 3 | cancel-and-exit 1000 ms | -423 |
| HANAUSDT | 5 | 20 | 99 | 3 | 33 | 33 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 93 |
| ICNTUSDT | 5 | 114 | 82 | 3 | 90 | 100 | 2 | 1 | cancel-and-exit 1000 ms | 3 | cancel-and-exit 1000 ms | 139 |
| IRYSUSDT | 5 | 46 | 533 | 3 | 531 | 265 | 0 | 1 | base | 1 | cancel-and-exit 200 ms | 269 |
| JELLYJELLYUSDT | 5 | 17 | 89 | 3 | 11 | 11 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 85 |
| LYNUSDT | 5 | 74 | 313 | 3 | 133 | 133 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 178 |
| MYXUSDT | 5 | 36 | 52 | 3 | 47 | -72 | 0 | 2 | cancel-and-exit 200 ms | 3 | cancel-and-exit 1000 ms | 28 |
| PROMUSDT | 5 | 46 | 27 | 3 | 10 | 10 | 0 | 0 | base | 0 | cancel-and-exit 200 ms | -31 |
| PTBUSDT | 5 | 108 | 202 | 3 | 263 | 263 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 443 |
| SYNUSDT | 5 | 100 | 131 | 3 | 76 | 76 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 89 |
| TACUSDT | 5 | 44 | 577 | 3 | -132 | -132 | 0 | 0 | base | 0 | cancel-and-exit 1000 ms | 296 |
| TAUSDT | 5 | 28 | 78 | 3 | 20 | 20 | 0 | 0 | base | 0 | cancel-and-exit 200 ms | 57 |
