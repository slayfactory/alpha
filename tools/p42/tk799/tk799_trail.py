#!/usr/bin/env python3
"""TK-799: замер адаптивного трейла R2 (ключи `tw`) на периоде отбора 25.09–24.11 по протоколу PS-1099 (P-42 §13.85). Только srv.
  python3 tk799_trail.py run <bin> <out>        — один вызов `breakout tick` на окно (wc, n1), все варианты сразу
  python3 tk799_trail.py gate <out>             — база R2 этим бинарём = эталон TK-790 (8c153de94) байт в байт
  python3 tk799_trail.py report <out> [json]    — таблица по М1 / М2 / периоду, Δ к базе (бутстреп по суткам, Холм)
TK-801 (PS-1101, P-42 §13.87): S1, C14, W3 вне отбора, исправленный движок TK-800, окна и метрики `tk800/tk800_run.py`:
  python3 tk799_trail.py oos-run <bin> <out>     — база R2 + 3 замороженных кандидата, все 11 окон (6 потоков)
  python3 tk799_trail.py oos-gate <out>          — база = `/data/p42-tk800/out-fix1/<окно>/r2` байт в байт (→ out/gate.txt)
  python3 tk799_trail.py oos-report <out> [json] — период и месяц × вариант, Δ к базе, парный бутстреп по сделкам, Холм, вердикт PS-1101
Окна и сутки — как `tools/p42/archive/tk790_check.py`: wc (T0 01.09) сутки 24…73, n1 (T0 25.10) сутки 20…30 со сдвигом +54; период 24…84, М1 24…53, М2 54…84.
Метрики — `tools/p42/tk684_metrics.py` (суточный ряд по дню входа). В-238 (01.12): $ — на позицию 1 500 $ (net движка × 3 при чтении, `position.py`), % — от маржи 500 $;
компаундинг 100 % — счёт_0 = 500 $, счёт × (1 + P&L суток / 500 $) (preferences п. 39). Числа отчётов до 01.12 — в номинале 500 $ / марже 250 $."""
import csv
import filecmp
import json
import math
import os
import random
import subprocess
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk800"))
import tk684_metrics as M  # noqa: E402
import position as P  # noqa: E402
import tk800_run as R  # noqa: E402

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
                res.append({"d": d + shift, "net": P.usd(float(r["net"])), "kind": r["kind"], "key": (w, r["sym"], r["entry_ms"])})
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


# --- TK-801: проверка вне отбора (PS-1101) ---
OOS = [("base", R2)] + [(lab, f"{R2} {dict(VARIANTS)[lab]}") for lab in ("S1", "C14", "W3")]
OOS_REF = "/data/p42-tk800/out-fix1"
OOS_SEED, OOS_ALPHA, MONTHS_MIN = 801, 0.025, 6


def oos_run(binp, out):
    for w in R.WIN:
        R.engine(binp, out, w, OOS, threads=6)


def oos_gate(out):
    lines, ok = [], True
    for w in R.WIN:
        a, b = f"{out}/{w}/base/short-trades.csv", f"{OOS_REF}/{w}/r2/short-trades.csv"
        same = filecmp.cmp(a, b, shallow=False)
        ok &= same
        lines.append(f"{w}: {'=' if same else '≠'} {sum(1 for _ in open(a)) - 1} сделок против {sum(1 for _ in open(b)) - 1} ({b})")
    lines.append("ГЕЙТ " + ("ПРОШЁЛ" if ok else "НЕ ПРОШЁЛ"))
    print("\n".join(lines))
    with open(f"{out}/gate.txt", "w") as f:
        f.write("\n".join(lines) + "\n")
    return ok


def pair(var, base, lo, hi):
    """Δ_i по сделкам (ключ: монета, сутки входа, entry_ms); сделка только в одном прогоне — с нулём с другой стороны."""
    lo, hi = R.D.fromisoformat(lo), R.D.fromisoformat(hi)
    a = {t["key"]: t["net"] for t in var if lo <= t["day"] <= hi}
    b = {t["key"]: t["net"] for t in base if lo <= t["day"] <= hi}
    return {k: a.get(k, 0.0) - b.get(k, 0.0) for k in a.keys() | b.keys()}, len(a.keys() & b.keys()), len(a.keys() - b.keys()), len(b.keys() - a.keys())


def boot_trades(dl):
    """Парный бутстреп по сделкам: выборка Δ_i с возвращением, 10 000 повторов; отсортированные суммы и односторонний p (доля ΣΔ ≤ 0)."""
    rnd = random.Random(OOS_SEED)
    vals = sorted(dl.values())
    sums = sorted(sum(rnd.choices(vals, k=len(vals))) for _ in range(NBOOT)) if vals else [0.0] * NBOOT
    return sums, sum(1 for x in sums if x <= 0) / NBOOT


def pctl(sums, q):
    return sums[min(len(sums) - 1, max(0, int(q * len(sums))))]


def oos_report(out, jpath=None):
    labs = [lab for lab, _ in OOS]
    data = {lab: R.trades(out, lab) for lab in labs}
    res = {lab: {} for lab in labs}
    print("| вариант | период / месяц | N | Σ $ | % маржи | компаунд % | просадка $ (%) | Шарп | перехай: долг. / сред. / хвост, сут | Δ к базе $ |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for pname, lo, hi in R.PERIODS:
        cells = [(f"**{pname}**", lo, hi)] + ([] if pname == "25–29.11" else list(R.months(lo, hi)))
        for lab in labs:
            for name, a, b in cells:
                s = R.stats(data[lab], a, b)
                d = s["sum"] - R.stats(data["base"], a, b)["sum"]
                res[lab][name.strip("*")] = {**s, "delta": d}
                sh = "—" if s["sharpe"] is None else f"{s['sharpe']:.2f}"
                dd = "—" if lab == "base" else f"{d:+.2f}"
                print(f"| {lab} | {name} | {s['n']} | {s['sum']:+.2f} | {s['pct']:+.1f} | {s['comp']:+.1f} | {s['dd']:.2f} ({s['ddp']:.1f} %) | {sh} | "
                      f"{s['longest']} / {s['mean']:.1f} / {s['tail']} | {dd} |")
    print()
    trial = labs[1:]
    for pname, lo, hi in R.PERIODS:
        for lab in trial:
            dl, ncom, nvar, nbase = pair(data[lab], data["base"], lo, hi)
            sums, p = boot_trades(dl)
            top = sorted(dl.values(), reverse=True)[:3]
            tot = sum(dl.values())
            mon = [res[lab][m]["delta"] for m, _, _ in R.months(lo, hi)] if pname != "25–29.11" else []
            dser = [x - y for x, y in zip(R.series(data[lab], lo, hi), R.series(data["base"], lo, hi))]
            blo, bhi, bp = boot(dser)
            res[lab][pname]["test"] = {"dsum": tot, "ci": (pctl(sums, 0.025), pctl(sums, 0.975)), "p": p, "sums": sums, "n_delta": len(dl),
                                       "n_nonzero": sum(1 for x in dl.values() if abs(x) > M.EPS), "common": ncom, "only_var": nvar, "only_base": nbase,
                                       "top3": top, "top3_share": (sum(top) / tot) if abs(tot) > M.EPS else None,
                                       "months_pos": sum(1 for x in mon if x > M.EPS), "months": len(mon), "day_ci": (blo, bhi), "day_p": bp}
    prim = R.PERIODS[0][0]
    ps = [res[lab][prim]["test"]["p"] for lab in trial]
    adj = holm(ps)
    order = sorted(range(len(trial)), key=lambda i: ps[i])
    for rank, i in enumerate(order):
        t = res[trial[i]][prim]["test"]
        t["holm"] = adj[i]
        t["holm_lo"] = pctl(t["sums"], OOS_ALPHA / (len(trial) - rank))
        ok_sum, ok_mon, ok_ci = t["dsum"] > M.EPS, t["months_pos"] >= MONTHS_MIN, adj[i] < OOS_ALPHA
        t["rule"] = (ok_sum, ok_mon, ok_ci)
        t["verdict"] = "держит" if ok_sum and ok_mon and ok_ci else ("не ясно" if ok_sum else "не держит")
    print("| вариант | период | ΔΣ $ [95 % по сделкам] | p | p Холм | граница Холма $ | мес. Δ > 0 | доля ΔΣ от топ-3 сделок | Δ ≠ 0 сделок | "
          "общие / только вар. / только база | справочно: по суткам [95 %] | вердикт |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for pname, _, _ in R.PERIODS:
        for lab in trial:
            t = res[lab][pname]["test"]
            sh = "—" if t["top3_share"] is None else f"{t['top3_share'] * 100:.0f} %"
            hp = f"{t['holm']:.3f}" if "holm" in t else "—"
            hl = f"{t['holm_lo']:+.2f}" if "holm_lo" in t else "—"
            mp = f"{t['months_pos']} из {t['months']}" if t["months"] else "—"
            print(f"| {lab} | {pname} | {t['dsum']:+.2f} [{t['ci'][0]:+.2f}; {t['ci'][1]:+.2f}] | {t['p']:.3f} | {hp} | {hl} | {mp} | {sh} | {t['n_nonzero']} | "
                  f"{t['common']} / {t['only_var']} / {t['only_base']} | {t['dsum']:+.2f} [{t['day_ci'][0]:+.2f}; {t['day_ci'][1]:+.2f}] | "
                  f"{t.get('verdict', 'описательно')} |")
    for lab in trial:
        for pname, _, _ in R.PERIODS:
            res[lab][pname]["test"].pop("sums")
    if jpath:
        with open(jpath, "w") as f:
            json.dump(res, f, ensure_ascii=False, indent=1, default=str)


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "run":
        run(sys.argv[2], sys.argv[3])
    elif cmd == "gate":
        sys.exit(0 if gate(sys.argv[2]) else 1)
    elif cmd == "report":
        report(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
    elif cmd == "oos-run":
        oos_run(sys.argv[2], sys.argv[3])
    elif cmd == "oos-gate":
        sys.exit(0 if oos_gate(sys.argv[2]) else 1)
    elif cmd == "oos-report":
        oos_report(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
    else:
        sys.exit(__doc__)
