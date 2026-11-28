#!/usr/bin/env python3
"""TK-754: упаковка вселенной интерактивной «Воронки» (:8090) — файлы движка `P42_UNIVERSE` → `universe.json` для браузера. Только srv; движок не запускает.

  python3 tk754_pack.py <корень прогонов> <id вселенной> <выходной каталог> [<id>-метка]

Вход: `<корень>/<id>/trades/<id>-sel/wc/*-universe.csv` (+ `-universe-setups.csv`) и `<id>-n1/n1/…`; `t0.json` рядом — начало окна (мс UTC).
Сделка засчитывается по суткам входа: wc — 26.10…13.11, n1 — 14.11…24.11 (как «30 дней» TK-749); строки с входом вне этих суток остаются в файле (`d = −1`):
они нужны, чтобы знать, что уровень уже торговался до периода (в движке уровень расходуется сделкой), сами в итог не входят.
Сетка осей и ступеней зоны — из движка (`src/breakout/universe.rs`), здесь повторена и сверяется по числу столбцов файла.
"""
from __future__ import annotations

import csv
import glob
import json
import os
import sys
from datetime import datetime, timezone

# оси: ключ, название, единица, ступени (как NATR / T1H / T24 / WAIT / SHARE в universe.rs); касание и закрытие — да / нет
AXES = [
    ("natr", "NATR монеты", "%", [0.05, 0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45, 0.5, 0.55, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0]),
    ("t1h", "Оборот за час", "k$", [100, 200, 300, 500, 750, 1000, 2000]),
    ("t24", "Оборот за сутки", "M$", [3, 6, 12, 24, 48]),
    ("wait", "Ожидание после постановки", "мин", [5, 10, 15, 30, 60, 120]),
    ("share", "Доля проторговки за 30 мин", "%", [10, 25, 50]),
    ("touch", "Касание уровня за 30 мин", "", [1]),
    ("close", "Нет закрытия на уровне или за ним за 30 мин", "", [1]),
]
ZONES = [0.05, 0.1, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.75, 1.0, 1.5, 2.0]
KINDS = ["stop", "be", "trail", "forced", "tx", "rt", "nt", "tu", "takes"]
# окна: имя, первые и последние сутки зачёта (ISO)
SCOPE = {"wc": ("2026-10-26", "2026-11-13"), "n1": ("2026-11-14", "2026-11-24")}
DAY0 = datetime(2026, 10, 26, tzinfo=timezone.utc)
NDAYS = 30


def day_idx(ms, win):
    d = datetime.fromtimestamp(ms / 1000, tz=timezone.utc).replace(hour=0, minute=0, second=0, microsecond=0)
    a, b = (datetime.fromisoformat(x).replace(tzinfo=timezone.utc) for x in SCOPE[win])
    return (d - DAY0).days if a <= d <= b else -1


def pack_q(q):
    """Вектор осей в одно число: по 5 бит на ось (ступеней не больше 20)."""
    v = 0
    for i, x in enumerate(q):
        v |= int(x) << (5 * i)
    return v


def find(root, rid, part, win, suffix):
    g = glob.glob("%s/%s/trades/%s-%s/%s/*-%s" % (root, rid, rid, part, win, suffix))
    if len(g) != 1:
        raise SystemExit("нет единственного файла %s в %s/%s/trades/%s-%s/%s: %s" % (suffix, root, rid, rid, part, win, g))
    return g[0]


def main(root, rid, outdir, label=""):
    syms, symi = [], {}
    S = dict(w=[], s=[], l=[], f=[], q=[], r0=[])
    R = dict(t=[], z=[], q=[], d=[], n=[], x=[], m=[], e=[])
    rows_total = 0
    for win, part in (("wc", "sel"), ("n1", "n1")):
        t0 = json.load(open("%s/%s/trades/%s-%s/t0.json" % (root, rid, rid, part), encoding="utf-8"))[win]
        by = {}
        with open(find(root, rid, part, win, "universe.csv"), encoding="utf-8", newline="") as f:
            for r in csv.DictReader(f):
                by.setdefault((r["sym"], int(r["level"])), []).append(r)
        first = {}
        with open(find(root, rid, part, win, "universe-setups.csv"), encoding="utf-8", newline="") as f:
            for r in csv.DictReader(f):
                first[(r["sym"], int(r["level"]))] = r
        for key in sorted(first, key=lambda k: (int(first[k]["first_t"]), k)):
            sym, lv = key
            rows = sorted(by.get(key, []), key=lambda r: (int(r["t"]), int(r["sig_ms"])))
            if not rows:
                continue
            fr = first[key]
            if sym not in symi:
                symi[sym] = len(syms)
                syms.append(sym)
            S["w"].append(0 if win == "wc" else 1)
            S["s"].append(symi[sym])
            S["l"].append(lv)
            S["f"].append(t0 // 60000 + int(fr["first_t"]))
            S["q"].append(pack_q([int(fr[a[0]]) for a in AXES]))
            S["r0"].append(len(R["t"]))
            for r in rows:
                d = day_idx(t0 + int(r["entry_ms"]), win)
                R["t"].append(t0 // 60000 + int(r["t"]))
                R["z"].append(int(r["kmask"]))
                R["q"].append(pack_q([int(r[a[0]]) for a in AXES]))
                R["d"].append(d)
                if d >= 0:   # сделки вне периода в итог не входят — подробности не нужны
                    R["n"].append(round(float(r["net"]) * 100))
                    R["x"].append(KINDS.index(r["kind"]))
                    R["m"].append((int(r["exit_ms"]) - int(r["entry_ms"])) // 60000)
                    R["e"].append((t0 + int(r["entry_ms"])) // 1000)
                else:
                    R["n"].append(0)
                    R["x"].append(0)
                    R["m"].append(0)
                    R["e"].append(0)
            rows_total += len(rows)
    S["r0"].append(len(R["t"]))
    obj = dict(v=1, label=label or "найдено на этих данных · набор «30 дней» 26.10–24.11 (окна wc + n1), шорт, Binance", day0=int(DAY0.timestamp()), days=NDAYS, stake=500, margin=250,
               axes=[dict(key=k, name=n, unit=u, steps=st) for k, n, u, st in AXES], zones=ZONES, kinds=KINDS, syms=syms, S=S, R=R)
    os.makedirs(outdir, exist_ok=True)
    p = outdir + "/universe.json"
    json.dump(obj, open(p, "w", encoding="utf-8"), separators=(",", ":"), allow_nan=False)
    print("universe.json %d КБ: сетапов %d, строк %d, монет %d" % (os.path.getsize(p) // 1024, len(S["w"]), rows_total, len(syms)))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
