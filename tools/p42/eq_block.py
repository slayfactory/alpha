#!/usr/bin/env python3
"""TK-760: блоки вкладки «Эквити» страницы :8090 без пересборки — data/equity/blocks/<id>.json + index.json на srv (страница читает их при каждом открытии, no-cache + ETag).

  python tools/p42/eq_block.py push <файл|-> [--id X] [--title T] [--type config|table|chart] [--order N] [--collapsed 0|1] [--note T]
  python tools/p42/eq_block.py rm <id>
  python tools/p42/eq_block.py ls

Вход push: .json — готовый блок (поля ниже, ключи --… поверх); иначе текст: config — как есть (строки `ключ = значение  # пояснение`, `[Раздел]`, `#` — заголовок;
строки с `!` в конце — видны в свёрнутом виде, `!` не показывается); table — CSV/TSV, первая строка — заголовки; chart — CSV/TSV: первый столбец x (числа или даты), остальные — ряды,
столбец с именем, начинающимся на «база», рисуется пунктиром.
Блок: {id, title, type, order, collapsed, note?, text? (config), cols+rows (table), x+series[{name,y,base?}] (chart)}. Запись атомарная (tmp → mv), index.json пересобирается по каталогу.
"""
from __future__ import annotations

import argparse
import base64
import csv
import io
import json
import os
import re
import subprocess
import sys

HOST = os.environ.get("EQ_HOST", "root@5.231.25.224")
ROOT = os.environ.get("EQ_ROOT", "/data/pages/ml/data/equity/blocks")
HOME = os.path.expanduser("~")
SSH = ["ssh", "-i", os.path.join(HOME, ".ssh", "id_rsa"), "-o", "UserKnownHostsFile=" + os.path.join(HOME, ".ssh", "known_hosts"), "-o", "BatchMode=yes", "-o", "ConnectTimeout=15", HOST]

# srv side: write a block (stdin) atomically and rebuild the inventory; rm; ls
REMOTE = r'''
import json, os, sys, glob
root, cmd, arg = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(root, exist_ok=True)
def put(path, data):
    tmp = path + ".tmp"
    open(tmp, "w", encoding="utf-8").write(data)
    os.replace(tmp, path)
if cmd == "push":
    b = json.loads(sys.stdin.read())
    put(os.path.join(root, b["id"] + ".json"), json.dumps(b, ensure_ascii=False, separators=(",", ":")))
elif cmd == "rm":
    p = os.path.join(root, arg + ".json")
    if not os.path.exists(p):
        print("нет блока " + arg); sys.exit(3)
    os.remove(p)
idx = []
for f in sorted(glob.glob(os.path.join(root, "*.json"))):
    if os.path.basename(f) == "index.json":
        continue
    b = json.load(open(f, encoding="utf-8"))
    idx.append(dict(id=b["id"], title=b.get("title", b["id"]), type=b["type"], order=b.get("order", 100), v=int(os.path.getmtime(f) * 1000)))
idx.sort(key=lambda x: (x["order"], x["id"]))
put(os.path.join(root, "index.json"), json.dumps(dict(blocks=idx), ensure_ascii=False, separators=(",", ":")))
for x in idx:
    print("%-24s %-6s %4d  %s" % (x["id"], x["type"], x["order"], x["title"]))
'''


def remote(cmd, arg="", data=""):
    code = base64.b64encode(REMOTE.encode("utf-8")).decode()      # the script is base64 on one line: no quotes and no $ in the srv shell
    r = subprocess.run(SSH + ["python3 -c \"import base64;exec(base64.b64decode('%s'))\" %s %s %s" % (code, ROOT, cmd, arg or "-")], input=data.encode("utf-8"), capture_output=True)
    sys.stdout.write(r.stdout.decode("utf-8", "replace"))
    sys.stderr.write(r.stderr.decode("utf-8", "replace"))
    return r.returncode


def num(s):
    try:
        return float(s.replace("−", "-").replace(" ", "").replace(",", ".")) if re.fullmatch(r"[\s−+\-]?[\d\s]*[.,]?\d+(e[+-]?\d+)?", s.strip(), re.I) else None
    except ValueError:
        return None


def read_table(text):
    dia = "\t" if "\t" in text.splitlines()[0] else ","
    rows = [r for r in csv.reader(io.StringIO(text), delimiter=dia) if r]
    return rows[0], rows[1:]


def build(a, text):
    b = {}
    if a.file.endswith(".json") or text.lstrip().startswith("{"):
        b = json.loads(text)
    else:
        t = a.type or "config"
        b["type"] = t
        if t == "config":
            b["text"] = text.rstrip("\n")
        elif t == "table":
            b["cols"], rows = read_table(text)
            b["rows"] = [[(num(c) if num(c) is not None else c) for c in r] for r in rows]
        elif t == "chart":
            cols, rows = read_table(text)
            xs = [r[0] for r in rows]
            b["x"] = [num(x) if num(x) is not None else x for x in xs]
            b["series"] = [dict(name=c, y=[num(r[i]) if i < len(r) else None for r in rows], base=c.lower().startswith("база")) for i, c in enumerate(cols) if i > 0]
        else:
            raise SystemExit("тип: config | table | chart")
    for k in ("id", "title", "type", "note"):
        if getattr(a, k, None):
            b[k] = getattr(a, k)
    if a.order is not None:
        b["order"] = a.order
    if a.collapsed is not None:
        b["collapsed"] = bool(a.collapsed)
    if not b.get("id"):
        b["id"] = re.sub(r"[^a-z0-9_-]+", "-", os.path.splitext(os.path.basename(a.file))[0].lower()).strip("-") if a.file != "-" else None
    if not b.get("id") or not re.fullmatch(r"[a-z0-9_-]{1,64}", b["id"]) or b["id"] == "index":      # index.json — inventory of blocks
        raise SystemExit("--id: латиница, цифры, _ и - (до 64), не index")
    b.setdefault("title", b["id"])
    b.setdefault("order", 100)
    b.setdefault("collapsed", b["type"] == "config")
    if b["type"] not in ("config", "table", "chart"):
        raise SystemExit("тип: config | table | chart")
    return b


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sp = ap.add_subparsers(dest="cmd", required=True)
    p = sp.add_parser("push")
    p.add_argument("file")
    p.add_argument("--id")
    p.add_argument("--title")
    p.add_argument("--type", choices=["config", "table", "chart"])
    p.add_argument("--order", type=int)
    p.add_argument("--collapsed", type=int, choices=[0, 1])
    p.add_argument("--note")
    r = sp.add_parser("rm")
    r.add_argument("id")
    sp.add_parser("ls")
    a = ap.parse_args(argv)
    if a.cmd == "push":
        text = sys.stdin.read() if a.file == "-" else open(a.file, encoding="utf-8").read()
        b = build(a, text)
        rc = remote("push", b["id"], json.dumps(b, ensure_ascii=False))
        if rc == 0:
            print("выложен %s → http://5.231.25.224:8090/#equity" % b["id"])
        return rc
    if a.cmd == "rm" and (not re.fullmatch(r"[a-z0-9_-]{1,64}", a.id) or a.id == "index"):      # id goes into the ssh string and into a path on srv
        raise SystemExit("id: латиница, цифры, _ и - (до 64), не index")
    return remote(a.cmd, getattr(a, "id", ""))


if __name__ == "__main__":
    sys.exit(main())
