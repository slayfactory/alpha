---
id: tokyo
type: machine
status: running
title: "Tokyo 18.178.158.100 — the bot's own machine, beside the exchange"
date: 2027-01-01
links: [srv, В-408, TK-1129]
supersedes: []
---
## What it is

Amazon `t3a.micro` in Tokyo, zone `apne1-az4` ([[В-408]]): 2 virtual cores of an EPYC 7571, 943 MB of memory + 2 GB swap (the warm-up's peak
is above the memory), 10 GB disk, Debian 13 (glibc 2.41, the same as [[srv]]: its binaries run as they are). Fixed address.
≈ 13.5 $ a month (0.0122 $ an hour, 0.005 $ an hour for the address, ≈ 1 $ for the disk; public price list, 1.01.2027). The account's spending
line `guard` is 20 $ a month; it has no address to write to, so the sum is looked at by hand (`aws budgets describe-budget`).

Only the bot and its safety program run here. No builds, no downloads, no pages, no second program.

## Commands

ssh is open from [[srv]] only (security group `bot-ssh`), so from the PC it goes through it, with the PC's usual key:

```bash
K=<the PC's key>; H=<known_hosts>
ssh -i $K -o UserKnownHostsFile=$H -o "ProxyCommand=ssh -i $K -o UserKnownHostsFile=$H -W %h:%p root@5.231.25.224" admin@18.178.158.100
```

`admin` has `sudo`; the bot is the user `bot` (`/home/bot`, closed to others). Binaries are built on srv and copied in.
Amazon from the PC: profile `claude`, region `ap-northeast-1`, instance tag `Name=bot`.

## Pitfalls

- The key's private half was made here (`/home/bot/ed.pem`) and never leaves the machine; only the public text goes to the exchange.
- The cores are shared in bursts: a core held at full load spends the credits, so no `--spin` here.
- The clock is Amazon's own (`169.254.169.123` in `/etc/chrony/conf.d/amazon.conf`), the public pool is off.
- Updates by themselves are removed: a reboot is made by hand, with nothing held.
