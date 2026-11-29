#!/usr/bin/env python3
"""TK-770: прогоны «Эквити» страницы :8090 без пересборки — data/equity/runs.json [{tag, name, v}] + data/equity/runs/<tag>.json на srv.
Страница рисует главный график и таблицу линий по прогонам из runs.json (первый — по умолчанию; можно выбрать несколько — линии на одном графике).

  python tools/p42/eq_runs.py add <tag> "<короткое имя>" [--first] [--review /data/p42-review]
  python tools/p42/eq_runs.py rm <tag>
  python tools/p42/eq_runs.py ls

add: читает <review>/<tag>/res/trades.json и meta.json (lo, hi — окно прогона) на srv, пишет runs/<tag>.json — {tag, lo, hi, start_ms, days, n, sum, t (закрытие, мс, по возрастанию), d (сутки входа от lo, UTC), v (pnl $ после комиссий)};
добавляет запись в runs.json (уже есть — обновляет данные и имя, место не меняет; --first — поставить первой = по умолчанию). Запись атомарная (tmp → mv); без пересборки страницы.
Сделка вне окна [lo, hi] или pnl != gross − fees — остановка. Печатает число сделок и сумму для сверки с карточкой прогона."""
from __future__ import annotations

import argparse
import base64
import os
import re
import subprocess
import sys

HOST = os.environ.get("EQ_HOST", "root@5.231.25.224")
ROOT = os.environ.get("EQ_ROOT", "/data/pages/ml/data/equity")
HOME = os.path.expanduser("~")
SSH = ["ssh", "-i", os.path.join(HOME, ".ssh", "id_rsa"), "-o", "UserKnownHostsFile=" + os.path.join(HOME, ".ssh", "known_hosts"), "-o", "BatchMode=yes", "-o", "ConnectTimeout=15", HOST]

REMOTE = r'''
import datetime as dt, json, os, sys
root, cmd, tag, name, first, review = sys.argv[1:7]
os.makedirs(os.path.join(root, "runs"), exist_ok=True)
lp = os.path.join(root, "runs.json")
def put(path, data):
    tmp = path + ".tmp"
    open(tmp, "w", encoding="utf-8").write(data)
    os.replace(tmp, path)
lst = json.load(open(lp, encoding="utf-8")) if os.path.exists(lp) else []
if cmd in ("add", "put"):      # TK-776 M2: put — только runs/<tag>.json, без записи в runs.json (пробный прогон «Конструктора»)
    d = os.path.join(review, tag)
    meta = json.load(open(os.path.join(d, "meta.json"), encoding="utf-8"))
    tr = json.load(open(os.path.join(d, "res", "trades.json"), encoding="utf-8"))
    day = lambda s: dt.datetime.combine(dt.date.fromisoformat(s), dt.time(), dt.timezone.utc)
    start = int(day(meta["lo"]).timestamp() * 1000)
    days = (dt.date.fromisoformat(meta["hi"]) - dt.date.fromisoformat(meta["lo"])).days + 1
    rows = []
    for x in tr:
        assert abs(x["pnl"] - (x["gross"] - x["fees"])) < 1e-4, ("pnl != gross - fees", x["i"])
        di = (x["entry_ms"] - start) // 86400000
        assert 0 <= di < days, ("сделка вне окна", x["i"], x["entry_ms"])
        rows.append((x["exit_ms"], x["entry_ms"], int(di), round(x["pnl"], 6)))
    rows.sort()
    out = dict(tag=tag, lo=meta["lo"], hi=meta["hi"], start_ms=start, days=days, n=len(rows), sum=round(sum(r[3] for r in rows), 6),
               t=[r[0] for r in rows], d=[r[2] for r in rows], v=[r[3] for r in rows])
    put(os.path.join(root, "runs", tag + ".json"), json.dumps(out, ensure_ascii=False, separators=(",", ":"), allow_nan=False))
    v = int(os.path.getmtime(os.path.join(root, "runs", tag + ".json")) * 1000)
    ent = dict(tag=tag, name=name, v=v)
    ix = [i for i, e in enumerate(lst) if e["tag"] == tag]
    if ix: lst[ix[0]] = ent
    else: lst.append(ent)
    if first == "1": lst.sort(key=lambda e: e["tag"] != tag)
    print("%s: %d сделок, Σ %+.6f $, окно %s–%s (%d сут.)" % (tag, out["n"], out["sum"], meta["lo"], meta["hi"], days))
elif cmd == "rm":
    lst = [e for e in lst if e["tag"] != tag]
if cmd != "put":
    put(lp, json.dumps(lst, ensure_ascii=False, separators=(",", ":")))
for i, e in enumerate(lst if cmd != "put" else []):
    print("%s %-12s %s" % ("*" if i == 0 else " ", e["tag"], e["name"]))
'''


def remote(cmd, tag="-", name="-", first=0, review="/data/p42-review"):
    code = base64.b64encode(REMOTE.encode("utf-8")).decode()
    args = [ROOT, cmd, tag, name, str(first), review]
    q = " ".join("'" + a.replace("'", "'\\''") + "'" for a in args)
    r = subprocess.run(SSH + ["python3 -c \"import base64;exec(base64.b64decode('%s'))\" %s" % (code, q)], capture_output=True)
    sys.stdout.write(r.stdout.decode("utf-8", "replace"))
    sys.stderr.write(r.stderr.decode("utf-8", "replace"))
    return r.returncode


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sp = ap.add_subparsers(dest="cmd", required=True)
    p = sp.add_parser("add")
    p.add_argument("tag")
    p.add_argument("name")
    p.add_argument("--first", action="store_true")
    p.add_argument("--review", default="/data/p42-review")
    sp.add_parser("rm").add_argument("tag")
    sp.add_parser("ls")
    a = ap.parse_args(argv)
    if a.cmd in ("add", "rm") and not re.fullmatch(r"[\w.-]{1,40}", a.tag):
        raise SystemExit("tag: латиница, цифры, _ . - (до 40)")
    if a.cmd == "add":
        return remote("add", a.tag, a.name, int(a.first), a.review)
    return remote(a.cmd, getattr(a, "tag", "-"))


if __name__ == "__main__":
    sys.exit(main())
