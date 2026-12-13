#!/usr/bin/env bash
# TK-1047: run on srv from a checkout copy of this directory: code -> /data/p42-daily/code, units -> systemd, timer enabled.
set -euo pipefail
H=$(cd "$(dirname "$0")" && pwd)
mkdir -p /data/p42-daily/code
cp "$H/daily_day.py" "$H/funding_fill.py" /data/p42-daily/code/   # LF: deploy from a git checkout / `git show`, never from a Windows working copy (TK-1049)
cp "$H/../tk899/fwd_pack.py" /data/p42-daily/code/ 2>/dev/null || cp "$H/fwd_pack.py" /data/p42-daily/code/
cp "$H/p42-daily-day.service" "$H/p42-daily-day.timer" /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now p42-daily-day.timer
systemctl list-timers p42-daily-day.timer --no-pager
