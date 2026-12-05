"""Автоматизация bb «R2 день вперёд» (TK-803): сутки вперёд на srv за вчера UTC, отчёт — координатору.

Запускается несколько раз в сутки (расписание — в bb automation): Binance выкладывает минутки позже сделок,
подготовка отказывает, пока сутки не опубликованы целиком. Скрипт молчит, если сутки уже посчитаны или ещё не
опубликованы (кроме последней попытки суток); координатору уходит только новый отчёт или настоящий сбой.
"""
import datetime
import os
import shutil
import subprocess
import sys

COORD = "thr_ty6ae9r46y"
LAST_HOUR = 23  # последняя попытка суток (час по часам ПК, GMT+4): с неё «не опубликовано» — уже сбой
H = os.path.expanduser("~")
SSH = ["ssh", "-i", os.path.join(H, ".ssh", "id_rsa"), "-o", "UserKnownHostsFile=" + os.path.join(H, ".ssh", "known_hosts"),
       "-o", "BatchMode=yes", "root@5.231.25.224"]

day = (datetime.datetime.now(datetime.timezone.utc).date() - datetime.timedelta(days=1)).isoformat()
cmd = ("systemd-run --unit=tk803-day-%s --wait --collect -p Nice=10 -p CPUQuota=600%% -p MemoryMax=40G "
       "bash /data/p42-tk803/code/tk803_day.sh %s >/dev/null 2>&1; echo rc=$?; tail -n 1 /data/p42-tk803/day.log; "
       "echo ---; head -c 1800 /data/p42-tk803/report-latest.md") % (day, day)
r = subprocess.run(SSH + [cmd], capture_output=True, text=True, encoding="utf-8", timeout=1800)      # 30 min: the day run waits on the engine lock (the paper bot's pass)
out = r.stdout or ""
head = out.split("---", 1)[0]
sys.stdout.reconfigure(encoding="utf-8")

if "rc=0" in head and "уже посчитано" in head:
    print("fwd day %s: already computed" % day)
    sys.exit(0)
not_published = "опубликованы не полностью" in head or "дерево неполное" in head
if not_published and datetime.datetime.now().hour < LAST_HOUR:
    print("fwd day %s: not published yet — next attempt later" % day)
    sys.exit(0)

msg = "fwd day %s (TK-803 automation):\n%s%s" % (day, out[-2000:], (r.stderr or "")[-300:])
BB = shutil.which("bb.cmd") or shutil.which("bb") or "bb"
subprocess.run([BB, "thread", "tell", COORD, "--message-file", "-"], input=msg, capture_output=True, text=True, encoding="utf-8")
print(msg[:400])
