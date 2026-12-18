# Frozen-centre rules — how the fills end (month, the 1 998 base fills; the same fills under the live-centre exit for comparison)

| rule | how | fills | mean net bps rule | sum net $ rule | mean net bps same fills, base | sum net $ same fills, base |
|---|---|---|---|---|---|---|
| ctrfrz10s | 0 target (frozen level) | 1337 | 309 | 20631 | 78 | 5242 |
| ctrfrz10s | 1 taker at arrival | 1 | 404 | 20 | 404 | 20 |
| ctrfrz10s | 3 end of tape | 660 | -612 | -20191 | -151 | -4987 |
| ctrfrz30s | 0 target (frozen level) | 1274 | 328 | 20921 | 81 | 5148 |
| ctrfrz30s | 1 taker at arrival | 8 | 55 | 22 | 70 | 28 |
| ctrfrz30s | 3 end of tape | 716 | -561 | -20101 | -137 | -4900 |
| ctrfrz60s | 0 target (frozen level) | 1217 | 345 | 21020 | 80 | 4865 |
| ctrfrz60s | 1 taker at arrival | 26 | 14 | 18 | 46 | 59 |
| ctrfrz60s | 3 end of tape | 755 | -545 | -20590 | -123 | -4648 |

| rule | hold median s (base) | hold median s (rule) | p90 s (rule) | max s (rule) |
|---|---|---|---|---|
| ctrfrz10s | 70 | 849 | 5677 | 7856 |
| ctrfrz30s | 70 | 1004 | 5809 | 7856 |
| ctrfrz60s | 70 | 1196 | 5864 | 7856 |

| rule | coin | side | entered (GMT+4) | entry | exit (GMT+4) | exit price | how | net bps (rule) | net bps (base) |
|---|---|---|---|---|---|---|---|---|---|
| ctrfrz10s | AGTUSDT | short | 11.11 12:13:15 | 0.030265 | 11.11 14:10:59 | 0.05753 | 3 | -9014 | -6 |
| ctrfrz10s | AGTUSDT | short | 11.11 12:13:15 | 0.0304 | 11.11 14:10:59 | 0.05753 | 3 | -8929 | 39 |
| ctrfrz10s | AGTUSDT | short | 11.11 12:13:15 | 0.030535 | 11.11 14:10:59 | 0.05753 | 3 | -8846 | 83 |
| ctrfrz10s | IRYSUSDT | short | 23.10 19:18:30 | 0.05059 | 23.10 20:46:59 | 0.09063 | 3 | -7920 | -548 |
| ctrfrz10s | IRYSUSDT | short | 23.10 19:18:30 | 0.05099 | 23.10 20:46:59 | 0.09063 | 3 | -7779 | -466 |
| ctrfrz10s | IRYSUSDT | short | 23.10 19:18:30 | 0.05138 | 23.10 20:46:59 | 0.09063 | 3 | -7644 | -386 |
| ctrfrz30s | AGTUSDT | short | 11.11 12:13:15 | 0.030265 | 11.11 14:10:59 | 0.05753 | 3 | -9014 | -6 |
| ctrfrz30s | AGTUSDT | short | 11.11 12:13:15 | 0.0304 | 11.11 14:10:59 | 0.05753 | 3 | -8929 | 39 |
| ctrfrz30s | AGTUSDT | short | 11.11 12:13:15 | 0.030535 | 11.11 14:10:59 | 0.05753 | 3 | -8846 | 83 |
| ctrfrz30s | IRYSUSDT | short | 23.10 19:18:30 | 0.05059 | 23.10 20:46:59 | 0.09063 | 3 | -7920 | -548 |
| ctrfrz30s | IRYSUSDT | short | 23.10 19:18:30 | 0.05099 | 23.10 20:46:59 | 0.09063 | 3 | -7779 | -466 |
| ctrfrz30s | IRYSUSDT | short | 23.10 19:18:30 | 0.05138 | 23.10 20:46:59 | 0.09063 | 3 | -7644 | -386 |
| ctrfrz60s | AGTUSDT | short | 11.11 12:13:15 | 0.030265 | 11.11 14:10:59 | 0.05753 | 3 | -9014 | -6 |
| ctrfrz60s | AGTUSDT | short | 11.11 12:13:15 | 0.0304 | 11.11 14:10:59 | 0.05753 | 3 | -8929 | 39 |
| ctrfrz60s | AGTUSDT | short | 11.11 12:13:15 | 0.030535 | 11.11 14:10:59 | 0.05753 | 3 | -8846 | 83 |
| ctrfrz60s | IRYSUSDT | short | 23.10 19:18:30 | 0.05059 | 23.10 20:46:59 | 0.09063 | 3 | -7920 | -548 |
| ctrfrz60s | IRYSUSDT | short | 23.10 19:18:30 | 0.05099 | 23.10 20:46:59 | 0.09063 | 3 | -7779 | -466 |
| ctrfrz60s | IRYSUSDT | short | 23.10 19:18:30 | 0.05138 | 23.10 20:46:59 | 0.09063 | 3 | -7644 | -386 |
