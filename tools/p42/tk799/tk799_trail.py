#!/usr/bin/env python3
"""TK-799: замер адаптивного трейла R2 (ключи `tw`) на периоде отбора 25.09–24.11 по протоколу PS-1099 (P-42 §13.85). Только srv.
  python3 tk799_trail.py run <bin> <out>        — один вызов `breakout tick` на окно (wc, n1), все варианты сразу
  python3 tk799_trail.py gate <out>             — база R2 этим бинарём = эталон TK-790 (8c153de94) байт в байт
  python3 tk799_trail.py report <out> [json]    — таблица по М1 / М2 / периоду, Δ к базе (бутстреп по суткам, Холм)
Окна и сутки — как `tools/p42/archive/tk790_check.py`: wc (T0 01.09) сутки 24…73, n1 (T0 25.10) сутки 20…30 со сдвигом +54; период 24…84, М1 24…53, М2 54…84.
Метрики — `tools/p42/tk684_metrics.py` (суточный ряд по дню входа, маржа 250 $); компаундинг 100 % — счёт × (1 + P&L суток / 250 $) (preferences п. 39)."""
import csv
import filecmp
import json
import math
import os
import random
import subprocess
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import tk684_metrics as M  # noqa: E402

GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
REF = "/data/p42-tk790/check-ps1096"
REF_LAB = "x50_4_2_3_3_0_1"
R2 = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"
VARIANTS = [   # PS-1099: база + 7 испытаний, ключи R2 + одна правка
    ("base", ""),
    ("W3", "rr=3"),
    ("G33", "tw=1 tg=0.33"),
    ("G50", "tw=1 tg=0.5"),
    ("S5", "tw=2 tbm=5 tk=2 tsx=0.5"),
    ("S1", "tw=2 tbm=1 tk=3 tsx=0.5"),
    ("C14", "tw=3 tbm=1 tan=14"),
    ("T25", "tw=4 tsd=0.25"),
]
WIN = {"wc": ("2026-09-01", 0, (24, 73)), "n1": ("2026-10-25", 54, (20, 30))}
LO, M1HI, HI = 24, 53, 84
PERIODS = (("М1", LO, M1HI), ("М2", M1HI + 1, HI), ("период", LO, HI))
BLOCK, NBOOT, SEED = 4, 10_000, 799


def run(binp, out):
    os.makedirs(out, exist_ok=True)
    vf = f"{out}/variants.txt"
    with open(vf, "w") as f:
        f.write("".join(f"{lab} {R2} {kv}".rstrip() + "\n" for lab, kv in VARIANTS))
    for w, (t0, _, _) in WIN.items():
        syms = open(f"/data/p42-tk790/syms-{w}.txt").read().strip()
        env = dict(os.environ, P42_T0=t0, P42_SIDES="short")
        cmd = [binp, "breakout", "tick", "--cache", f"/data/p42-tk621/{w}/cache", "--trades", f"/data/p42-tk621/{w}/aggtrades", "--variants", vf,
               "--out", f"{out}/{w}", "--symbols", syms, "--threads", "7", "--cap-gb", "20", "--tick-store", "/data/p42-tk599/tick-store",
               "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5", "--graph", GRAPH]
        with open(f"{out}/{w}.log", "w") as log:
            subprocess.run(cmd, env=env, check=True, stdout=log, stderr=subprocess.STDOUT)


def gate(out):
    ok = True
    for w in WIN:
        a, b = f"{out}/{w}/base/short-trades.csv", f"{REF}/{w}/{REF_LAB}/short-trades.csv"
        same = filecmp.cmp(a, b, shallow=False)
        ok &= same
        print(f"{w}: {'=' if same else '≠'} {sum(1 for _ in open(a)) - 1} сделок против {sum(1 for _ in open(b)) - 1}")
    print("ГЕЙТ", "ПРОШЁЛ" if ok else "НЕ ПРОШЁЛ")
    return ok


def trades(out, lab):
    res = []
    for w, (_, shift, (lo, hi)) in WIN.items():
        for r in csv.DictReader(open(f"{out}/{w}/{lab}/short-trades.csv")):
            d = int(r["entry_ms"]) // 86_400_000
            if lo <= d <= hi:
                res.append({"d": d + shift, "net": float(r["net"]), "kind": r["kind"], "key": (w, r["sym"], r["entry_ms"])})
    return res


def series(tr, lo, hi):
    s = [0.0] * (hi - lo + 1)
    for t in tr:
        if lo <= t["d"] <= hi:
            s[t["d"] - lo] += t["net"]
    return s


def gaps(s):
    """Перехай: зазоры между новыми максимумами накопленного ряда (сут.), хвост после последнего максимума, доля суток под водой."""
    c = pk = 0.0
    last, gs, under = -1, [], 0
    for i, x in enumerate(s):
        c += x
        if c > pk + M.EPS:
            if i - last > 1:
                gs.append(i - last)
            last, pk = i, c
        else:
            under += 1
    tail = len(s) - 1 - last
    allg = gs + ([tail] if tail > 0 else [])
    return {"longest": max(allg) if allg else 0, "mean": sum(allg) / len(allg) if allg else 0.0, "tail": tail, "under": under / len(s)}


def stats(tr, lo, hi):
    s = series(tr, lo, hi)
    t = [x for x in tr if lo <= x["d"] <= hi]
    comp = 1.0
    for x in s:
        comp *= 1 + x / M.MARGIN
    tl = [x["net"] for x in t if x["kind"] == "trail"]
    return {"n": len(t), "sum": sum(s), "pct": sum(s) / M.MARGIN * 100, "comp": (comp - 1) * 100, "sharpe": M.sharpe(s), "dd": M.maxdd(s),
            "ddp": M.maxdd(s) / M.MARGIN * 100, **gaps(s), "ntrail": len(tl), "trail": sum(tl)}


def boot(delta):
    """Блочный бутстреп Σ Δ по суткам (кольцевые блоки): 95 % интервал и односторонний p (доля повторов с Σ ≤ 0)."""
    rnd = random.Random(SEED)
    n = len(delta)
    nb = math.ceil(n / BLOCK)
    sums = []
    for _ in range(NBOOT):
        acc = 0.0
        for _ in range(nb):
            st = rnd.randrange(n)
            acc += sum(delta[(st + j) % n] for j in range(BLOCK))
        sums.append(acc * n / (nb * BLOCK))
    sums.sort()
    return sums[int(0.025 * NBOOT)], sums[int(0.975 * NBOOT) - 1], sum(1 for x in sums if x <= 0) / NBOOT


def holm(ps):
    order = sorted(range(len(ps)), key=lambda i: ps[i])
    adj, run_max = [0.0] * len(ps), 0.0
    for r, i in enumerate(order):
        run_max = max(run_max, min(1.0, (len(ps) - r) * ps[i]))
        adj[i] = run_max
    return adj


def fmt_delta(x):
    return f"{x['sum']:+.2f} [{x['lo']:+.2f}; {x['hi']:+.2f}]"


def report(out, jpath=None):
    base = trades(out, "base")
    bkey = {t["key"]: t["net"] for t in base}
    rows = {}
    for lab, kv in VARIANTS:
        tr = base if lab == "base" else trades(out, lab)
        r = {"keys": kv, "per": {p: stats(tr, lo, hi) for p, lo, hi in PERIODS}}
        if lab != "base":
            r["delta"] = {}
            for p, lo, hi in PERIODS:
                dl = [a - b for a, b in zip(series(tr, lo, hi), series(base, lo, hi))]
                ci_lo, ci_hi, pv = boot(dl)
                r["delta"][p] = {"sum": sum(dl), "lo": ci_lo, "hi": ci_hi, "p": pv}
            common = [(t["net"] - bkey[t["key"]]) for t in tr if t["key"] in bkey]
            r["same_entry"] = {"n": len(common), "delta": sum(common), "n_var": len(tr), "n_base": len(base)}
        rows[lab] = r
    labs = [lab for lab, _ in VARIANTS if lab != "base"]
    adj = holm([rows[lab]["delta"]["период"]["p"] for lab in labs])
    bp = rows["base"]["per"]["период"]
    for lab, a in zip(labs, adj):
        r = rows[lab]
        per, d = r["per"]["период"], r["delta"]
        r["holm"] = a
        r["candidate"] = d["М1"]["sum"] > 0 and d["М2"]["sum"] > 0 and per["dd"] <= bp["dd"] + 10 and per["longest"] <= bp["longest"] + 7
        r["strong"] = r["candidate"] and a < 0.05
    for fam in (("G33", "G50"), ("S5", "S1")):
        sg = {lab: math.copysign(1, rows[lab]["delta"]["период"]["sum"]) for lab in fam}
        for lab in fam:
            rows[lab]["plateau"] = len(set(sg.values())) == 1
    print("| вариант | период | N | Σ $ | % маржи | компаунд % | Шарп | просадка $ (%) | перехай: долг. / сред. / хвост / под водой | трейл N / $ |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for lab, _ in VARIANTS:
        for p, _, _ in PERIODS:
            s = rows[lab]["per"][p]
            sh = "—" if s["sharpe"] is None else f"{s['sharpe']:.1f}"
            print(f"| {lab} | {p} | {s['n']} | {s['sum']:+.2f} | {s['pct']:+.1f} | {s['comp']:+.1f} | {sh} | {s['dd']:.2f} ({s['ddp']:.0f} %) | "
                  f"{s['longest']} / {s['mean']:.1f} / {s['tail']} / {s['under'] * 100:.0f} % | {s['ntrail']} / {s['trail']:+.2f} |")
    print()
    print("| вариант | Δ М1 $ [95 %] | Δ М2 $ [95 %] | Δ период $ [95 %] | p | p Холм | общие входы: N, Δ $ | кандидат | сильный | плато |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for lab in labs:
        r = rows[lab]
        se = r["same_entry"]
        plat = "—" if "plateau" not in r else ("да" if r["plateau"] else "одна клетка")
        print(f"| {lab} | {fmt_delta(r['delta']['М1'])} | {fmt_delta(r['delta']['М2'])} | {fmt_delta(r['delta']['период'])} | "
              f"{r['delta']['период']['p']:.3f} | {r['holm']:.3f} | {se['n']} из {se['n_var']} / {se['n_base']}, {se['delta']:+.2f} | "
              f"{'да' if r['candidate'] else 'нет'} | {'да' if r['strong'] else 'нет'} | {plat} |")
    if jpath:
        with open(jpath, "w") as f:
            json.dump(rows, f, ensure_ascii=False, indent=1, default=str)


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "run":
        run(sys.argv[2], sys.argv[3])
    elif cmd == "gate":
        sys.exit(0 if gate(sys.argv[2]) else 1)
    elif cmd == "report":
        report(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
    else:
        sys.exit(__doc__)
