#!/usr/bin/env python3
"""TK-789 (P-42 §13.88, PS-1102): защиты от стопа 4 % на R2 — прогоны движка и таблица «стопов задето / рабочих задето / Δ $». Только srv, stdlib.
  python3 tk789_run.py run <bin> <out> <набор>            — один вызов `breakout tick --graph` на окно, все варианты набора (6 потоков)
  python3 tk789_run.py gate <out>                          — вариант `r2` (ключи по умолчанию) = TK-800 out-fix1 байт в байт
  python3 tk789_run.py report <out> <json> [<facts>]       — таблица по PS-1102 (+ фильтр lo24 ≥ 10 % по фактам базы)
Наборы: old — ключи, что уже есть в движке (tu, nx, zs, zs+zn); new — новые ключи TK-789 (lt, av, sx, ax); thesis — ls, cw (PS-1103).
  Каталоги: <out> (old), <out>-new, <out>-thesis.
Деньги — на позицию 1 500 $ (В-238: net движка × 3), проценты — от маржи 500 $; компаундинг 100 % — по суткам (п. 39)."""
import csv
import datetime
import filecmp
import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk800_run as T8  # noqa: E402  (окна, движок, граф — как TK-800)

D = datetime.date
DAY_MS = 86_400_000
K, MARGIN = 3.0, 500.0
R2 = T8.R2
WINS = ("m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb")
REF = "/data/p42-tk800/out-fix1"
SETS = {
    "old": [("r2", R2)] + [(f"tu{t}", f"{R2} tu={t}") for t in (5, 15, 30, 60)] + [(f"nx{x}", f"{R2} nx={x}") for x in (1, 2, 3)]
    + [(f"zs{z}", f"{R2} zs={z}") for z in (1, 2, 3)] + [(f"zs{z}zn", f"{R2} zs={z} zn=1") for z in (2, 3)],
    "new": [("r2", R2)] + [(f"lt{t}", f"{R2} lt={t}") for t in (5, 15, 30)] + [(f"av{x}", f"{R2} av={x} aw=60") for x in (100, 150, 200)]
    + [("sx10", f"{R2} sx=10 sxk=3 sxw=10")] + [(f"ax{x}", f"{R2} ax={x}") for x in (0.5, 1, 1.5, 2, 3)],
    # поправка PS-1103: «тезис отменён» ключами, что уже есть в движке — верх зоны (`ls`) и хай подхода (`cw`)
    "thesis": [("r2", R2)] + [(f"ls{k}", f"{R2} ls={k}") for k in (0.5, 1, 2)]
    + [(f"cw{w}", f"{R2} cw={w} cl=0 ch=1000 cm=0.5") for w in (15, 60)],
}
HALVES = (("П1", "2026-01-01", "2026-04-30"), ("П2", "2026-05-01", "2026-09-24"))


def run(binp, out, name):
    for w in WINS:
        T8.engine(binp, out, w, SETS[name])


def gate(out):
    ok = True
    for w in WINS:
        a, b = f"{out}/{w}/r2/short-trades.csv", f"{REF}/{w}/r2/short-trades.csv"
        same = os.path.exists(a) and filecmp.cmp(a, b, shallow=False)
        ok &= same
        print(f"{w} r2: {'=' if same else '≠'} {b}")
    print("ГЕЙТ", "ПРОШЁЛ" if ok else "НЕ ПРОШЁЛ")
    return ok


def trades(root, lab):
    res = {}
    for w in WINS:
        t0, lo, hi = T8.WIN[w][0], T8.WIN[w][4], T8.WIN[w][5]
        p = f"{root}/{w}/{lab}/short-trades.csv"
        if not os.path.exists(p):
            return None
        d0, dlo, dhi = D.fromisoformat(t0), D.fromisoformat(lo), D.fromisoformat(hi)
        for r in csv.DictReader(open(p)):
            day = d0 + datetime.timedelta(days=int(r["entry_ms"]) // DAY_MS)
            if dlo <= day <= dhi:
                res[(w, r["sym"], r["level"], r["sig_ms"])] = {"day": day, "net": float(r["net"]) * K, "kind": r["kind"]}
    return res


def metrics(tr, lo="2026-01-01", hi="2026-09-24"):
    dlo, dhi = D.fromisoformat(lo), D.fromisoformat(hi)
    days = [dlo + datetime.timedelta(days=i) for i in range((dhi - dlo).days + 1)]
    pnl = {d: 0.0 for d in days}
    n = 0
    for t in tr.values():
        if dlo <= t["day"] <= dhi:
            pnl[t["day"]] += t["net"]
            n += 1
    s = [pnl[d] for d in days]
    eq, pk, dd, comp = 0.0, 0.0, 0.0, 1.0
    gaps, last_hi = [], 0
    for i, x in enumerate(s):
        eq += x
        comp *= 1 + x / MARGIN
        if eq > pk + 1e-9:
            gaps.append(i - last_hi)
            pk, last_hi = eq, i
        dd = max(dd, pk - eq)
    gaps.append(len(s) - 1 - last_hi)
    m = sum(s) / len(s)
    sd = math.sqrt(sum((x - m) ** 2 for x in s) / (len(s) - 1)) if len(s) > 1 else 0
    return {"n": n, "sum": round(sum(s), 2), "pct": round(100 * sum(s) / MARGIN, 1), "comp": round(100 * (comp - 1), 1), "dd": round(dd, 2),
            "dd_pct": round(100 * dd / MARGIN, 1), "sharpe": round(m / sd * math.sqrt(365), 2) if sd else None,
            "hh_max": max(gaps), "hh_mean": round(sum(gaps) / len(gaps), 1)}


def compare(base, var):
    st = {"n": 0, "d": 0.0}
    wk = {"n": 0, "d": 0.0}
    new = {"n": 0, "d": 0.0}
    for k, b in base.items():
        v = var.get(k)
        dn = (v["net"] if v else 0.0) - b["net"]
        hit = v is None or abs(dn) > 0.01
        grp = st if b["kind"] == "stop" else wk
        if hit:
            grp["n"] += 1
            grp["d"] += dn
    for k, v in var.items():
        if k not in base:
            new["n"] += 1
            new["d"] += v["net"]
    return {"stops_hit": st["n"], "stops_d": round(st["d"], 2), "work_hit": wk["n"], "work_d": round(wk["d"], 2), "new_n": new["n"], "new_d": round(new["d"], 2)}


def label(r):
    ok_h = all(r["halves"][h]["d"] > 0 for h in r["halves"])
    if r["work_hit"] > 9 or r["work_d"] < -5:
        return "режет рабочие"
    return "защита" if r["d"] > 0 and ok_h else "не помогает"


def report(out, outj, facts=None):
    base = trades(REF, "r2")
    bm = metrics(base)
    rows = []
    labs = []
    for name in SETS:
        for lab, _ in SETS[name]:
            if lab != "r2" and lab not in labs:
                labs.append(lab)
    for lab in labs:
        var = None
        for root in (out, out + "-new", out + "-thesis"):
            var = var or trades(root, lab)
        if var is None:
            continue
        r = {"lab": lab, **metrics(var), **compare(base, var)}
        r["d"] = round(r["sum"] - bm["sum"], 2)
        r["halves"] = {h: {"d": round(metrics(var, lo, hi)["sum"] - metrics(base, lo, hi)["sum"], 2)} for h, lo, hi in HALVES}
        r["label"] = label(r)
        rows.append(r)
    if facts:
        # фильтр lo24 ≥ 10 %: выбрасывание сделок базы (без каскада портфеля) — lo24 из tk789_stops.pre по сырью фактов
        sys.path.insert(0, HERE)
        import gzip
        import tk789_stops as S
        drop = set()
        for w in WINS:
            fl = [json.loads(x) for x in open(f"{facts}/{w}.jsonl", encoding="utf-8")]
            raw = json.load(gzip.open(f"{facts}/{w}-raw.json.gz", "rt", encoding="utf-8"))
            for f, R in zip(fl, raw):
                lo24 = S.pre(R).get("lo24")
                if lo24 is not None and lo24 >= 1000:
                    drop.add((w, R["sym"], str(R["level"]), str(R["sig_ms"] - R["T0"])))
        var = {k: v for k, v in base.items() if k not in drop}
        r = {"lab": "f_lo24_10", **metrics(var), **compare(base, var)}
        r["d"] = round(r["sum"] - bm["sum"], 2)
        r["halves"] = {h: {"d": round(metrics(var, lo, hi)["sum"] - metrics(base, lo, hi)["sum"], 2)} for h, lo, hi in HALVES}
        r["label"] = label(r)
        rows.append(r)
    json.dump({"base": bm, "rows": rows}, open(outj, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("база", bm)
    print("вариант N Σ$ Δ$ П1 П2 стопов(Δ) рабочих(Δ) новых(Δ) просадка Шарп перехай метка")
    for r in rows:
        print(r["lab"], r["n"], r["sum"], r["d"], r["halves"]["П1"]["d"], r["halves"]["П2"]["d"], f"{r['stops_hit']}({r['stops_d']})",
              f"{r['work_hit']}({r['work_d']})", f"{r['new_n']}({r['new_d']})", r["dd"], r["sharpe"], r["hh_max"], r["label"])


if __name__ == "__main__":
    c = sys.argv[1]
    if c == "run":
        run(sys.argv[2], sys.argv[3], sys.argv[4])
    elif c == "gate":
        sys.exit(0 if gate(sys.argv[2]) else 1)
    elif c == "report":
        report(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None)
