#!/usr/bin/env python3
"""TK-754: упаковка вселенной интерактивной «Воронки» (:8090) — файлы движка `P42_UNIVERSE` → `universe.json` для браузера. Только srv; движок не запускает.

  python3 tk754_pack.py <корень прогонов> <main|prior> <выходной каталог>

Вход: `<корень>/<id>/trades/<id>-<часть>/<окно>/*-universe.csv` (+ `-universe-setups.csv`); `t0.json` рядом — начало окна (мс UTC). `main` — «30 дней» (u-sq: wc 26.10…13.11, n1 14.11…24.11) → universe.json;
`prior` — «раньше» (проверка: m02…m06, wa, wb из u-prior и wc 03.10…25.10 из u-base, всего 01.02…25.10) → universe-prior.json.
Сделка засчитывается по суткам входа в зачётных сутках окна; строки с входом вне них остаются в файле (`d = −1`):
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
    # TK-756: сжатие NATR, правило «не больше» (r ≤ R): ступени от мягкой к жёсткой — сданные ступени префикс, как у остальных осей; `RS` в universe.rs
    ("r24", "Сжатие NATR к суткам r24 (r ≤ R)", "R", [1.0, 0.9, 0.8, 0.7, 0.6, 0.5]),
    ("r72", "Сжатие NATR к трём суткам r72 (r ≤ R)", "R", [1.0, 0.9, 0.8, 0.7, 0.6, 0.5]),
    ("rlife", "Сжатие NATR за жизнь сетапа rlife (r ≤ R)", "R", [1.0, 0.9, 0.8, 0.7, 0.6, 0.5]),
]
ZONES = [0.05, 0.1, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.75, 1.0, 1.5, 2.0]
KINDS = ["stop", "be", "trail", "forced", "tx", "rt", "nt", "tu", "takes"]
# наборы: первые сутки (индекс суток 0), число суток, источники (прогон, часть, окно, первые и последние зачётные сутки ISO); окна — как `tk726_seam.WINDOWS`
SETS = {
    "main": dict(day0="2026-10-26", days=30, out="universe.json", label="найдено на этих данных · набор «30 дней» 26.10–24.11 (окна wc + n1), шорт, Binance",
                 src=[("u-sq", "sel", "wc", "2026-10-26", "2026-11-13"), ("u-sq", "n1", "n1", "2026-11-14", "2026-11-24")]),
    "prior": dict(day0="2026-02-01", days=267, out="universe-prior.json", label="раньше (проверка) 01.02–25.10 (окна m02…m06, wa, wb, wc до 25.10), шорт, Binance",
                  src=[("u-prior-sq", "h1", "m02", "2026-02-01", "2026-02-28"), ("u-prior-sq", "h1", "m03", "2026-03-01", "2026-03-31"), ("u-prior-sq", "h1", "m04", "2026-04-01", "2026-04-30"),
                       ("u-prior-sq", "h1", "m05", "2026-05-01", "2026-05-31"), ("u-prior-sq", "h1", "m06", "2026-06-01", "2026-06-30"),
                       ("u-prior-sq", "sel", "wa", "2026-07-01", "2026-08-25"), ("u-prior-sq", "sel", "wb", "2026-08-26", "2026-10-02"), ("u-sq", "sel", "wc", "2026-10-03", "2026-10-25")]),
}


def day_idx(ms, lo, hi, day0):
    """Номер суток входа от `day0`, −1 — вне зачётных суток `lo…hi`."""
    d = datetime.fromtimestamp(ms / 1000, tz=timezone.utc).replace(hour=0, minute=0, second=0, microsecond=0)
    a, b = (datetime.fromisoformat(x).replace(tzinfo=timezone.utc) for x in (lo, hi))
    return (d - datetime.fromisoformat(day0).replace(tzinfo=timezone.utc)).days if a <= d <= b else -1


def pack_q(q):
    """Вектор осей в одно число: по 5 бит на ось (ступеней не больше 20); с TK-756 осей 10 — 50 бит (< 2^53: точное число JSON; разбор на стороне браузера — делением, не `>>`)."""
    v = 0
    for i, x in enumerate(q):
        v |= int(x) << (5 * i)
    return v


def find(root, rid, part, win, suffix):
    g = glob.glob("%s/%s/trades/%s-%s/%s/*-%s" % (root, rid, rid, part, win, suffix))
    if len(g) != 1:
        raise SystemExit("нет единственного файла %s в %s/%s/trades/%s-%s/%s: %s" % (suffix, root, rid, rid, part, win, g))
    return g[0]


def main(root, which, outdir):
    cfg = SETS[which]
    syms, symi, wins = [], {}, []
    S = dict(w=[], s=[], l=[], f=[], q=[], r0=[])
    R = dict(t=[], z=[], q=[], d=[], n=[], x=[], m=[], e=[], g=[], h=[])
    port = os.environ.get("TK759_PORT") == "1"      # TK-759: мс сигнала и выхода — только для гейта оценки портфеля (tk759_port_gate.py); на страницу не идут
    rows_total = 0
    for rid, part, win, lo, hi in cfg["src"]:
        t0 = json.load(open("%s/%s/trades/%s-%s/t0.json" % (root, rid, rid, part), encoding="utf-8"))[win]
        wins.append(win)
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
            S["w"].append(len(wins) - 1)
            S["s"].append(symi[sym])
            S["l"].append(lv)
            S["f"].append(t0 // 60000 + int(fr["first_t"]))
            S["q"].append(pack_q([int(fr[a[0]]) for a in AXES]))
            S["r0"].append(len(R["t"]))
            for r in rows:
                d = day_idx(t0 + int(r["entry_ms"]), lo, hi, cfg["day0"])
                R["t"].append(t0 // 60000 + int(r["t"]))
                R["z"].append(int(r["kmask"]))
                R["q"].append(pack_q([int(r[a[0]]) for a in AXES]))
                R["d"].append(d)
                if d >= 0:   # сделки вне периода в итог не входят — подробности не нужны
                    R["n"].append(round(float(r["net"]) * 10000))
                    R["x"].append(KINDS.index(r["kind"]))
                    R["m"].append((int(r["exit_ms"]) - int(r["entry_ms"])) // 60000)
                    R["e"].append((t0 + int(r["entry_ms"])) // 1000)
                    R["g"].append(int(r["sig_ms"]) - int(r["t"]) * 60000)      # TK-759: мс сигнала внутри минуты `t` — порядок сигналов портфеля в браузере
                    R["h"].append(int(r["exit_ms"]) - int(r["sig_ms"]))        # TK-759: выход позиции от сигнала, мс — занятость монеты и места
                else:
                    R["g"].append(0)
                    R["h"].append(0)
                    R["n"].append(0)
                    R["x"].append(0)
                    R["m"].append(0)
                    R["e"].append(0)
            rows_total += len(rows)
    S["r0"].append(len(R["t"]))
    if not port:
        del R["g"], R["h"]
    d0 = datetime.fromisoformat(cfg["day0"]).replace(tzinfo=timezone.utc)
    obj = dict(v=1, label=cfg["label"], day0=int(d0.timestamp()), days=cfg["days"], stake=500, margin=250, wins=wins,
               axes=[dict(key=k, name=n, unit=u, steps=st) for k, n, u, st in AXES], zones=ZONES, kinds=KINDS, syms=syms, S=S, R=R)
    os.makedirs(outdir, exist_ok=True)
    p = outdir + "/" + cfg["out"]
    json.dump(obj, open(p, "w", encoding="utf-8"), separators=(",", ":"), allow_nan=False)
    print("%s %d КБ: сетапов %d, строк %d, монет %d" % (cfg["out"], os.path.getsize(p) // 1024, len(S["w"]), rows_total, len(syms)))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
