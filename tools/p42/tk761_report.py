#!/usr/bin/env python3
"""TK-761: сводка прогонов `tk761_srv.sh` (метки a, b) по периодам D30 / SEL / N1 — метрики В-169, кривые эквити, подход к уровню за 15 и 60 мин (строки `approach` в setup.csv), исходы уровней `fq` (журнал движка). Только srv.

  python3 tk761_report.py <каталог прогонов> <выход> a=<подпись> b=<подпись> …   → <выход>/{metrics,approach,kills,trades}.tsv, eq-<период>.tsv
Описательно, без вердикта; «найдено на этих данных».
"""
from __future__ import annotations

import csv
import glob
import os
import re
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk741_lib as T  # noqa: E402
from review_cells import CID  # noqa: E402

PERIODS = [("D30", ("wc", "n1"), "2026-10-26", "2026-11-24"), ("SEL", ("wa", "wb", "wc"), None, None), ("N1", ("n1",), None, None)]
BUCKETS = [(-1e9, 0, "< 0 (от уровня)"), (0, 0.5, "0–0,5"), (0.5, 1, "0,5–1"), (1, 2, "1–2"), (2, 3, "2–3"), (3, 5, "3–5"), (5, 10, "5–10"), (10, 1e9, "≥ 10")]
KILL = ["кандидат", "прокол после проторговки", "прокол без проторговки", "отрыв > полосы после проторговки", "отрыв без проторговки", "жив, fq не дал входа", "жив, без отсева fq"]


def days(p):
    name, wins, lo, hi = p
    if lo:
        return T.sm.day_of(lo), T.sm.day_of(hi)
    return T.SCOPES[name][1], T.SCOPES[name][2]


def load(root, tag, wins):
    parts = [T.read_win("nt", w, d="%s/%s/trades/%s-%s" % (root, tag, tag, "n1" if w == "n1" else "sel"), cid=CID) for w in wins]
    a = T.A.concat(parts)
    ap = {}
    for w in wins:
        f = "%s/%s/trades/%s-%s/%s/%d-setup.csv" % (root, tag, tag, "n1" if w == "n1" else "sel", w, CID)
        for r in csv.DictReader(open(f, encoding="utf-8", newline="")):
            if r["role"] == "approach":
                kv = dict(x.split("=", 1) for x in r["reason"].split(";"))
                ap[(w, r["sym"], int(r["level"]), int(r["sig_ms"]))] = kv
    n = len(a["pnl"])
    a15, a60 = np.full(n, np.nan), np.full(n, np.nan)
    for i in range(n):
        kv = ap.get((a["win"][i], a["sym"][i], int(a["level"][i]), int(a["sig_ms"][i]) - int(a["t0"][i])))
        if kv:
            a15[i] = float(kv["a15_pm"]) / 1000 if kv["a15_pm"] != "na" else np.nan
            a60[i] = float(kv["a60_pm"]) / 1000 if kv["a60_pm"] != "na" else np.nan
    a.update(a15=a15, a60=a60)
    return a


def sub(a, m):
    return {k: v[m] for k, v in a.items()}


def fmt(x, d=2):
    return "—" if x is None or (isinstance(x, float) and not np.isfinite(x)) else ("%.*f" % (d, x)).replace(".", ",")


def kills(root, tag, part):
    tot = np.zeros(9, np.int64)
    for f in glob.glob("%s/%s/trades/%s-%s/*/engine-*.log" % (root, tag, tag, part)):
        for line in open(f, encoding="utf-8", errors="replace"):
            if line.startswith("TK-761:"):
                tot += np.array([int(x) for x in re.findall(r"\s(\d+)(?=[,;]|$)", line.strip())][:9])
    return tot


def main(root, out, *labs):
    os.makedirs(out, exist_ok=True)
    labs = [x.split("=", 1) for x in labs]
    met = [["период", "прогон", "сделок", "Σ $", "средн. $", "выигр.", "R:R", "стопов", "убыток на стоп $", "Шарп"]]
    apr = [["прогон", "окно подхода", "подход к уровню, %", "сделок", "Σ $", "средн. $", "выигр.", "стопов"]]
    trs = [["прогон", "период", "монета", "вход UTC", "подход 15 мин, %", "подход 60 мин, %", "выход", "P&L $"]]
    allp = {}
    for p in PERIODS:
        lo, hi = days(p)
        eq = {}
        for tag, lab in labs:
            a = load(root, tag, p[1])
            m = (a["eday"] >= lo) & (a["eday"] <= hi)
            s = sub(a, m)
            mt, pday, _ = T.metrics(s, lo, hi)
            met.append([p[0], lab, mt["trades"], fmt(mt["sum"]), fmt(mt["per_trade"], 3), int((s["pnl"] > 0).sum()), fmt(mt["rr"]), mt["stops"], fmt(mt["loss_per_stop"]), fmt(mt["sharpe"])])
            eq[lab] = np.cumsum(pday)
            if p[0] != "D30":
                allp.setdefault(tag, []).append(s)
            if p[0] != "D30":
                for i in np.argsort(s["entry_ms"]):
                    ms = int(s["entry_ms"][i])
                    trs.append([lab, p[0], s["sym"][i], np.datetime64(ms, "ms").astype("datetime64[m]").astype(str).replace("T", " "), fmt(s["a15"][i]), fmt(s["a60"][i]), s["kind"][i], fmt(float(s["pnl"][i]))])
        with open("%s/eq-%s.tsv" % (out, p[0]), "w", encoding="utf-8", newline="\n") as f:
            f.write("\t".join(["сутки"] + [lab for _, lab in labs]) + "\n")
            for k in range(hi - lo + 1):
                d = (np.datetime64("2026-01-01") + int(lo + k)).astype(str)
                f.write("\t".join([d] + ["%.2f" % eq[lab][k] for _, lab in labs]) + "\n")
    for tag, lab in labs:
        s = T.A.concat(allp[tag])
        for col, wn in (("a15", "15 мин"), ("a60", "60 мин")):
            v = s[col]
            for b0, b1, bl in BUCKETS:
                m = np.isfinite(v) & (v >= b0) & (v < b1)
                pn = s["pnl"][m]
                apr.append([lab, wn, bl, int(m.sum()), fmt(float(pn.sum())), fmt(float(pn.mean()) if m.any() else None, 3), int((pn > 0).sum()), int((s["kind"][m] == "stop").sum())])
            nn = int((~np.isfinite(v)).sum())
            if nn:
                apr.append([lab, wn, "нет значения", nn, "", "", "", ""])
    kl = [["прогон", "окна", "отсев минут fq", "отсев минут ra"] + KILL]
    for tag, lab in labs:
        for part, wl in (("sel", "SEL (wa, wb, wc)"), ("n1", "N1")):
            k = kills(root, tag, part)
            if k.any():
                kl.append([lab, wl] + [int(x) for x in k])
    for name, rows in (("metrics", met), ("approach", apr), ("kills", kl), ("trades", trs)):
        with open("%s/%s.tsv" % (out, name), "w", encoding="utf-8", newline="\n") as f:
            for r in rows:
                f.write("\t".join(str(x) for x in r) + "\n")
    for r in met:
        print("\t".join(str(x) for x in r))
    for r in kl:
        print("\t".join(str(x) for x in r))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
