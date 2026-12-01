#!/usr/bin/env python3
"""TK-815: раунд «вытягивание R:R» — ключ e2x, разработка m01…m06 (20 вариантов), механизм по сделкам (п. 43), правило финалистов Q1–Q5, подтверждение.
srv, stdlib. Предрегистрация — летопись (раздел протокола P-42), карточка kb/task/TK-815.md. Структура — как tk813.py (TK-813).
  BIN=<бинарь> python3 tk815.py check      — разбор ключей всех вариантов на одной монете окна m01 (результат не читается)
  BIN=<бинарь> python3 tk815.py dev        — пакет разработки (R2 + 17 вариантов), P42_DETAIL=1
  python3 tk815.py mech [метки…]            — механизм по сделкам против R2 (группы, переходы выхода, новые стопы) → dev/mech.md
  python3 tk815.py devrep                   — метрики, Q1–Q5, ранжирование, C1–C3, финалисты → dev/report.md, dev/report.json, dev/stage1.json
  BIN=<бинарь> python3 tk815.py c           — второй короткий прогон разработки: C1–C3 (по stage1.json) + R2
  BIN=<бинарь> python3 tk815.py conf        — финалисты + R2 на wa, wb, wc, n1, n2
  python3 tk815.py confrep                  — правило подтверждения, ДИ с поправкой Холма → conf/report.md, conf/report.json
  python3 tk815.py w2ctx                    — контекст: сетка w2 (готовое /data/p42-coord/w2), без пересчёта (В-213)"""
import csv
import datetime
import filecmp
import json
import math
import os
import random
import sys

sys.path.insert(0, "/data/p42-tk800")
import tk800_run as T  # noqa: E402

BIN = os.environ.get("BIN", "")
ROOT = "/data/p42-tk815"
REF = "/data/p42-tk800/out-fix1"
R2 = T.R2
K, MARGIN = 3, 500.0  # позиция 1 500 $ = net (ставка 500 $) × 3 (В-238); % — от маржи 500 $
SEED = 815
DEVW = ["m01", "m02", "m03", "m04", "m05", "m06"]
CONFW = ["wa", "wb", "wc", "n1", "n2"]
DEV = ("2026-01-01", "2026-06-30")
CP = [("подтверждение-1 01.07–24.09", "2026-07-01", "2026-09-24"), ("подтверждение-2 25.09–24.11 (подбор R2)", "2026-09-25", "2026-11-24"),
      ("вперёд 25–29.11 (наблюдение)", "2026-11-25", "2026-11-29")]
MONTHS = [("m01", "2026-01-01", "2026-01-31"), ("m02", "2026-02-01", "2026-02-28"), ("m03", "2026-03-01", "2026-03-31"),
          ("m04", "2026-04-01", "2026-04-30"), ("m05", "2026-05-01", "2026-05-31"), ("m06", "2026-06-01", "2026-06-30")]
# 17 вариантов блоков T, R, X, E, M (метки блока R — RR1…RR3, чтобы не путать с базой R2); добавка к ключам R2
V1 = [
    ("T1", "t_low=0.75"), ("T2", "t_low=0.5"), ("T3", "t_low=0.75 t_high=3"), ("T4", "t_low=0.75 t_high=3 q=75"), ("T5", "q=75"),
    ("T6", "n_tp=4 t_low=0.75 t_high=3"),
    ("RR1", "rr=1.5"), ("RR2", "rr=1"), ("RR3", "a=1.5 rr=1.5"),
    ("X1", "rs=15"), ("X2", "rs=30"), ("X3", "rf=0.3"), ("X4", "rf=0.3 rs=15"),
    ("E1", "e2x=15"), ("E2", "e2x=20"), ("E3", "e2x=15 rs=15"),
    ("M1", "mk=2"),
]
BLOCK = {**{k: "T" for k in ("T1", "T2", "T3", "T4", "T5", "T6")}, **{k: "R" for k in ("RR1", "RR2", "RR3")},
         **{k: "X" for k in ("X1", "X2", "X3", "X4")}, **{k: "E" for k in ("E1", "E2", "E3")}, "M1": "M", "C1": "C", "C2": "C", "C3": "C"}
NEIGH = {"T1": ["T2"], "T2": ["T1"], "T3": ["T1"], "T4": ["T3"], "T5": ["T4"], "T6": ["T3"], "RR1": ["RR2"], "RR2": ["RR1"], "RR3": ["RR1"],
         "X1": ["X2"], "X2": ["X1"], "X3": ["X4"], "X4": ["X1"], "E1": ["E2"], "E2": ["E1"], "E3": ["E1"]}
GROUPS = [("win_rt", "плюс, выход возвратом rt"), ("win_tr", "плюс, прочие (трейл / тейки)"), ("small", "мелкие минусы (не стоп)"), ("stop", "стопы 4 %")]
GN = dict(GROUPS)


def kv_map(s):
    return dict(x.split("=", 1) for x in s.split())


def merge_extra(parts):
    """Сочетание добавок к R2: одинаковый ключ с разным значением — сочетание не считается (None)."""
    out = {}
    for p in parts:
        for k, v in kv_map(p).items():
            if k in out and out[k] != v:
                return None
            out[k] = v
    return " ".join(f"{k}={v}" for k, v in out.items())


def variants(extra_only=False):
    base = [] if extra_only else [("R2", R2)]
    return base + [(lab, f"{R2} {x}") for lab, x in V1]


def stage1():
    p = f"{ROOT}/dev/stage1.json"
    return json.load(open(p)) if os.path.exists(p) else {"C": {}}


def cvariants():
    c = stage1()["C"]
    return [(lab, f"{R2} {x}") for lab, x in c.items() if x]


# ───────────────────────────── ряды и метрики ─────────────────────────────

def boot(delta, seed=SEED, block=4, nb_=10_000, alpha=0.05):
    rnd = random.Random(seed)
    n = len(delta)
    nb = -(-n // block)
    sums = []
    for _ in range(nb_):
        acc = 0.0
        for _ in range(nb):
            st = rnd.randrange(n)
            acc += sum(delta[(st + j) % n] for j in range(block))
        sums.append(acc * n / (nb * block))
    sums.sort()
    lo = sums[max(0, int(alpha / 2 * nb_))]
    hi = sums[min(nb_ - 1, int((1 - alpha / 2) * nb_) - 1)]
    p2 = 2 * min(sum(1 for x in sums if x <= 0), sum(1 for x in sums if x >= 0)) / nb_
    return lo, hi, min(1.0, p2), sums


def grp_of(kind, net):
    if kind == "stop":
        return "stop"
    if net > 0:
        return "win_rt" if kind == "rt" else "win_tr"
    return "small"


def trades(out, lab, wins):
    """Сделки варианта: сутки входа, net × 3, комиссия × 3, вид, группа, лот 2 (вошёл / net × 3), ключ уровня и сделки."""
    res = []
    for w in wins:
        t0, _, _, _, lo, hi = T.WIN[w]
        p = f"{out}/{w}/{lab}/short-trades.csv"
        if not os.path.exists(p):
            continue
        lots = {}
        pl = f"{out}/{w}/{lab}/short-lots.csv"
        if os.path.exists(pl):
            for r in csv.DictReader(open(pl)):
                lots[(r["sym"], r["level"], r["sig_ms"])] = r
        d0, dlo, dhi = T.D.fromisoformat(t0), T.D.fromisoformat(lo), T.D.fromisoformat(hi)
        for r in csv.DictReader(open(p)):
            day = d0 + datetime.timedelta(days=int(r["entry_ms"]) // T.DAY_MS)
            if dlo <= day <= dhi:
                net = float(r["net"]) * K
                lt = lots.get((r["sym"], r["level"], r["sig_ms"]))
                l2 = bool(lt and lt["lot2"] not in ("0", ""))
                res.append({"day": day, "net": net, "fees": float(r["fees"]) * K, "kind": r["kind"], "grp": grp_of(r["kind"], net),
                            "lot2": l2, "net2": float(lt["net2"]) * K if l2 else 0.0, "lv": (w, r["sym"], r["level"]),
                            "id": (w, r["sym"], r["level"], r["entry_ms"]), "w": w, "takes": int(r["takes"]), "hold": (int(r["exit_ms"]) - int(r["entry_ms"])) / 60000.0})
    return res


def series(tr, lo, hi):
    lo, hi = T.D.fromisoformat(lo), T.D.fromisoformat(hi)
    s = [0.0] * ((hi - lo).days + 1)
    for t in tr:
        if lo <= t["day"] <= hi:
            s[(t["day"] - lo).days] += t["net"]
    return s


def gaps(s):
    """Сутки между новыми максимумами кумулятивного P&L: самый долгий, средний, p90 (по ближайшему рангу), хвост (после последнего максимума)."""
    c = pk = 0.0
    last, gs = -1, []
    for i, x in enumerate(s):
        c += x
        if c > pk + T.M.EPS:
            if i - last > 1:
                gs.append(i - last)
            last, pk = i, c
    tail = len(s) - 1 - last
    allg = gs + ([tail] if tail > 0 else [])
    if not allg:
        return {"longest": 0, "mean": 0.0, "p90": 0, "tail": tail}
    srt = sorted(allg)
    return {"longest": max(allg), "mean": sum(allg) / len(allg), "p90": srt[min(len(srt) - 1, math.ceil(0.9 * len(srt)) - 1)], "tail": tail}


def gstat(xs):
    n = len(xs)
    return {"n": n, "sum": sum(xs), "avg": sum(xs) / n if n else 0.0}


def metrics(tr, lo, hi):
    sel = [t for t in tr if T.D.fromisoformat(lo) <= t["day"] <= T.D.fromisoformat(hi)]
    s = series(tr, lo, hi)
    comp, c, pk, dd = 1.0, 0.0, 0.0, 0.0
    for x in s:
        comp *= 1 + x / MARGIN
        c += x
        pk = max(pk, c)
        dd = max(dd, pk - c)
    g = {k: gstat([t["net"] for t in sel if t["grp"] == k]) for k, _ in GROUPS}
    win = gstat([t["net"] for t in sel if t["grp"] in ("win_rt", "win_tr")])
    los = gstat([t["net"] for t in sel if t["grp"] in ("small", "stop")])
    rr_w = win["avg"] / -los["avg"] if los["n"] and los["avg"] < 0 else None
    rr_wo = win["avg"] / -g["small"]["avg"] if g["small"]["n"] and g["small"]["avg"] < 0 else None
    # исполнение лота 2 по группам, Σ net лота 2, комиссии
    l2 = {k: (sum(1 for t in sel if t["grp"] == k and t["lot2"]), g[k]["n"]) for k, _ in GROUPS}
    gp = gaps(s)
    return {"n": len(sel), "sum": sum(s), "pct": sum(s) / MARGIN * 100, "g": g, "win": win, "los": los, "rr": rr_w, "rr_wo": rr_wo,
            "dd": dd, "ddp": dd / MARGIN * 100, "sharpe": T.M.sharpe(s), "comp": (comp - 1) * 100, **{k: gp[k] for k in ("longest", "mean", "p90", "tail")},
            "l2": l2, "net2": sum(t["net2"] for t in sel), "fees": sum(t["fees"] for t in sel),
            "fees_small": sum(t["fees"] for t in sel if t["grp"] == "small"), "series": s}


def f2(x, d=2):
    return "—" if x is None else f"{x:.{d}f}"


def mrow(lab, m, d=None):
    g = m["g"]
    dd = "—" if d is None else f"{d[0]:+.2f} [{d[1]:+.2f}; {d[2]:+.2f}]"
    sh = "—" if m["sharpe"] is None else f"{m['sharpe']:.2f}"
    return (f"| {lab} | {m['n']} | {m['win']['n']} / {m['win']['avg']:+.2f} | {g['small']['n']} / {g['small']['avg']:+.2f} | {g['stop']['n']} / {g['stop']['avg']:+.2f} | "
            f"{f2(m['rr'])} / {f2(m['rr_wo'])} | {m['sum']:+.2f} ({m['pct']:+.1f} %) | {dd} | {sh} | {m['comp']:+.1f} | {m['dd']:.2f} ({m['ddp']:.1f} %) | "
            f"{m['longest']} / {m['mean']:.1f} / {m['p90']} |")


MHDR = ["| вар. | сделок | плюсовые n / средний $ | мелкие минусы n / средний $ | стопы n / средний $ | R:R со стопами / без | Σ $ (% маржи) | Δ к R2 $ [95 % ДИ] | Шарп | "
        "компаунд % | просадка $ (%) | перехай долг. / сред. / p90, сут |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]


def gtable(lab, m):
    g = m["g"]
    return " ; ".join(f"{k}: {g[k]['n']} / {g[k]['avg']:+.2f} / Σ {g[k]['sum']:+.2f}" for k, _ in GROUPS)


# ───────────────────────────── механизм по сделкам (п. 43) ─────────────────────────────

def mech_levels(tv, tb, lo, hi):
    """Против R2 по уровню (окно · монета · номер): общие, новые, снятые; стоп появился / ушёл."""
    D = T.D.fromisoformat

    def agg(tr):
        m = {}
        for t in tr:
            if D(lo) <= t["day"] <= D(hi):
                a = m.setdefault(t["lv"], [0.0, 0, False])
                a[0] += t["net"]
                a[1] += 1
                a[2] |= t["kind"] == "stop"
        return m

    v, b = agg(tv), agg(tb)
    com = [k for k in v if k in b]
    new = [k for k in v if k not in b]
    rem = [k for k in b if k not in v]
    eps = 0.005
    d = {"com_n": len(com), "com_v": sum(v[k][0] for k in com), "com_b": sum(b[k][0] for k in com),
         "com_better": sum(1 for k in com if v[k][0] > b[k][0] + eps), "com_worse": sum(1 for k in com if v[k][0] < b[k][0] - eps),
         "new_n": len(new), "new_sum": sum(v[k][0] for k in new), "new_stops": sum(1 for k in new if v[k][2]),
         "new_stop_sum": sum(v[k][0] for k in new if v[k][2]), "rem_n": len(rem), "rem_sum": sum(b[k][0] for k in rem),
         "rem_stops": sum(1 for k in rem if b[k][2])}
    sp = [k for k in com if v[k][2] and not b[k][2]]
    sm = [k for k in com if b[k][2] and not v[k][2]]
    d.update({"stop_new_n": len(sp), "stop_new_d": sum(v[k][0] - b[k][0] for k in sp), "stop_gone_n": len(sm),
              "stop_gone_d": sum(v[k][0] - b[k][0] for k in sm)})
    d["delta"] = d["com_v"] - d["com_b"] + d["new_sum"] - d["rem_sum"]
    return d


def transitions(tv, tb, lo, hi):
    """Сделки с одним входом (окно · монета · уровень · вход): группа R2 → группа варианта, число и Δ $; сделки только в варианте / только в R2."""
    D = T.D.fromisoformat
    v = {t["id"]: t for t in tv if D(lo) <= t["day"] <= D(hi)}
    b = {t["id"]: t for t in tb if D(lo) <= t["day"] <= D(hi)}
    tab = {}
    for k in v.keys() & b.keys():
        a = tab.setdefault((b[k]["grp"], v[k]["grp"]), [0, 0.0])
        a[0] += 1
        a[1] += v[k]["net"] - b[k]["net"]
    only_v = [v[k] for k in v.keys() - b.keys()]
    only_b = [b[k] for k in b.keys() - v.keys()]
    return tab, only_v, only_b


def lines_mech(lab, tv, tb, lo, hi):
    tab, ov, ob = transitions(tv, tb, lo, hi)
    L = [f"#### {lab}", ""]
    mv, mb = metrics(tv, lo, hi), metrics(tb, lo, hi)
    L += ["| группа | R2: n / средний $ / Σ $ | " + lab + ": n / средний $ / Σ $ |", "|---|---|---|"]
    for k, nm in GROUPS:
        a, b = mb["g"][k], mv["g"][k]
        L.append(f"| {nm} | {a['n']} / {a['avg']:+.2f} / {a['sum']:+.2f} | {b['n']} / {b['avg']:+.2f} / {b['sum']:+.2f} |")
    L += ["", "Переходы по сделкам с общим входом (группа R2 → группа варианта): n, Δ $", "", "| из \\ в | " + " | ".join(GN[k] for k, _ in GROUPS) + " | Σ из группы |",
          "|---|" + "---|" * (len(GROUPS) + 1)]
    for k, nm in GROUPS:
        cells, tot = [], 0.0
        for k2, _ in GROUPS:
            a = tab.get((k, k2))
            cells.append("—" if not a else f"{a[0]}: {a[1]:+.2f}")
            tot += a[1] if a else 0.0
        L.append(f"| {nm} | " + " | ".join(cells) + f" | {tot:+.2f} |")
    sv = sum(t["net"] for t in ov)
    sb = sum(t["net"] for t in ob)
    L += ["", f"Сделки только в варианте: {len(ov)}, Σ {sv:+.2f} $ (стопов {sum(1 for t in ov if t['grp'] == 'stop')}, {sum(t['net'] for t in ov if t['grp'] == 'stop'):+.2f} $); "
              f"только в R2: {len(ob)}, Σ {sb:+.2f} $ (стопов {sum(1 for t in ob if t['grp'] == 'stop')})."]
    d = mech_levels(tv, tb, lo, hi)
    L += [f"По уровням: общих {d['com_n']} — Σ {d['com_v']:+.2f} против {d['com_b']:+.2f} (лучше {d['com_better']} / хуже {d['com_worse']}); новых {d['new_n']} — {d['new_sum']:+.2f} "
          f"(стопов {d['new_stops']}, {d['new_stop_sum']:+.2f}); снятых {d['rem_n']} — {d['rem_sum']:+.2f} (стопов {d['rem_stops']}); новые стопы на общих уровнях {d['stop_new_n']} "
          f"({d['stop_new_d']:+.2f} $), ушедшие стопы {d['stop_gone_n']} ({d['stop_gone_d']:+.2f} $).", ""]
    # лот 2: исполнение по группам, комиссии
    L.append("Лот 2 (вошёл / сделок) по группам: " + "; ".join(f"{GN[k]} {mv['l2'][k][0]} / {mv['l2'][k][1]}" for k, _ in GROUPS) +
             f"; Σ net лота 2 {mv['net2']:+.2f} $; комиссии Σ {mv['fees']:+.2f} $ (мелкие минусы {mv['fees_small']:+.2f} $); у R2: Σ net лота 2 {mb['net2']:+.2f}, комиссии {mb['fees']:+.2f} (мелкие {mb['fees_small']:+.2f}), "
             "лот 2 по группам " + "; ".join(f"{mb['l2'][k][0]} / {mb['l2'][k][1]}" for k, _ in GROUPS) + ".")
    L.append("")
    return L


def mech_cmd(labs=None):
    V = [lab for lab, _ in variants()][1:] + [lab for lab, _ in cvariants()]
    labs = labs or [lab for lab in V if os.path.exists(f"{ROOT}/dev/{DEVW[0]}/{lab}/short-trades.csv")]
    data = {lab: trades(f"{ROOT}/dev", lab, DEVW) for lab in ["R2"] + labs}
    lo, hi = DEV
    base = metrics(data["R2"], lo, hi)
    L = ["## Механизм по сделкам, разработка 01.01–30.06 (m01…m06), позиция 1 500 $ (до сравнения по правилу)", "",
         "R2 (контроль): " + gtable("R2", base) + f"; всего {base['n']} сделок, Σ {base['sum']:+.2f} $; плюсовые {base['win']['n']} / {base['win']['avg']:+.2f}; "
         f"R:R со стопами {f2(base['rr'])}, без стопов {f2(base['rr_wo'])}.", ""]
    for lab in labs:
        L += lines_mech(lab, data[lab], data["R2"], lo, hi)
    open(f"{ROOT}/dev/mech.md", "w").write("\n".join(L) + "\n")
    print("\n".join(L))


# ───────────────────────────── прогоны ─────────────────────────────

def run_check():
    """Разбор ключей всех вариантов: одна монета окна m01 в рабочий каталог чека; результат не читается и не сохраняется для отчёта."""
    t0, cache, trd, symf = T.WIN["m01"][:4]
    sym = open(symf).read().strip().split(",")[0]
    out = f"{ROOT}/chk"
    os.makedirs(out, exist_ok=True)
    vf = f"{out}/v.txt"
    with open(vf, "w") as f:
        f.write("".join(f"{lab} {kv}\n" for lab, kv in variants() + [("CHK", f"{R2} t_low=0.75 t_high=3 rr=1.5 e2x=15 rs=15")]))
    import subprocess
    env = dict(os.environ, P42_T0=t0, P42_SIDES="short")
    cmd = [BIN, "breakout", "tick", "--cache", cache, "--trades", trd, "--variants", vf, "--out", f"{out}/o", "--symbols", sym, "--threads", "2", "--cap-gb", "4",
           "--tick-store", "/data/p42-tk599/tick-store", "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5", "--graph", T.GRAPH]
    rc = subprocess.run(cmd, env=env, stdout=open(f"{out}/chk.log", "w"), stderr=subprocess.STDOUT).returncode
    print("check rc", rc, "(0 — все ключи разобраны)", sym)


def run_dev():
    os.environ["P42_DETAIL"] = "1"
    for w in DEVW:
        T.engine(BIN, f"{ROOT}/dev", w, variants(), threads=6)
    print("DONE")


def run_c():
    cv = cvariants()
    if not cv:
        print("C: сочетаний нет")
        return
    os.environ["P42_DETAIL"] = "1"
    for w in DEVW:
        T.engine(BIN, f"{ROOT}/dev", w, [("R2", R2)] + cv, threads=6)
    ok = all(filecmp.cmp(f"{ROOT}/dev/{w}/R2/short-trades.csv", f"{REF}/{w}/r2/short-trades.csv", shallow=False) for w in DEVW)
    print("C DONE; R2 второго прогона = out-fix1:", ok)


# ───────────────────────────── разработка: Q1–Q5, ранжирование ─────────────────────────────

def dev_eval(labs, data):
    lo, hi = DEV
    base = metrics(data["R2"], lo, hi)
    res = {"R2": base}
    for lab in labs:
        if lab == "R2":
            continue
        m = metrics(data[lab], lo, hi)
        dl = [a - b for a, b in zip(m["series"], base["series"])]
        l_, h_, p2, _ = boot(dl)
        m["delta"], m["ci"], m["p"] = sum(dl), (l_, h_), p2
        m["months"] = {mn: metrics(data[lab], a, b)["sum"] - metrics(data["R2"], a, b)["sum"] for mn, a, b in MONTHS}
        m["mech"] = mech_levels(data[lab], data["R2"], lo, hi)
        res[lab] = m
    for lab, m in res.items():
        if lab == "R2":
            continue
        m["Q1"] = m["sum"] > base["sum"]
        m["Q2"] = m["dd"] <= base["dd"]
        m["Q3"] = sum(1 for x in m["months"].values() if x > 0) >= 4
        m["Q5"] = bool(m["rr"] is not None and base["rr"] is not None and m["rr"] > base["rr"] and
                       (m["win"]["avg"] >= base["win"]["avg"] or (m["g"]["small"]["n"] and m["g"]["small"]["avg"] > base["g"]["small"]["avg"])))
    for lab, m in res.items():
        if lab == "R2":
            continue
        nb = NEIGH.get(lab)
        m["Q4"] = None if not nb else any(res[x]["delta"] > 0 for x in nb if x in res)  # None — не применяется (C, M1)
        m["pass"] = bool(m["Q1"] and m["Q2"] and m["Q3"] and m["Q5"] and m["Q4"] is not False)
    return res


def ranked(res, block):
    c = [lab for lab, m in res.items() if lab != "R2" and BLOCK[lab] == block and m["pass"]]
    return sorted(c, key=lambda x: -res[x]["ci"][0])


def load(out, labs, wins):
    return {lab: trades(out, lab, wins) for lab in labs}


def c_defs(res):
    """C1 = лучший T × лучший E; C2 = лучший T × лучший R; C3 = лучший T × лучший R × лучший E (нет E — лучший X). «Лучший» — первый по ранжированию среди прошедших Q1–Q5."""
    kv = dict(V1)
    best = {b: (ranked(res, b) or [None])[0] for b in ("T", "R", "E", "X")}
    ex = {b: kv[best[b]] if best[b] else None for b in best}

    def comb(*bs):
        if any(ex[b] is None for b in bs):
            return None
        return merge_extra([ex[b] for b in bs])

    e_or_x = "E" if best["E"] else "X"
    return best, {"C1": comb("T", "E"), "C2": comb("T", "R"), "C3": comb("T", "R", e_or_x)}


def devrep():
    labs = [lab for lab, _ in variants()]
    cv = [lab for lab, _ in cvariants()]
    st_p = f"{ROOT}/dev/stage1.json"
    stage_first = not os.path.exists(st_p) or not stage1().get("done")
    all_labs = labs + cv
    data = load(f"{ROOT}/dev", all_labs, DEVW)
    ctl = all(filecmp.cmp(f"{ROOT}/dev/{w}/R2/short-trades.csv", f"{REF}/{w}/r2/short-trades.csv", shallow=False) for w in DEVW)
    res = dev_eval(all_labs, data)
    kv = dict(variants() + cvariants())
    L = [f"## Разработка 01.01–30.06 (m01…m06); контроль R2 = out-fix1: {ctl}", ""] + MHDR
    for lab in all_labs:
        m = res[lab]
        L.append(mrow(lab, m, None if lab == "R2" else (m["delta"], *m["ci"])))
    L += ["", "### Δ Σ $ к R2 по месяцам", "", "| вар. | " + " | ".join(x for x, _, _ in MONTHS) + " | > 0 |", "|---" * 8 + "|"]
    for lab in all_labs[1:]:
        mm = res[lab]["months"]
        L.append(f"| {lab} | " + " | ".join(f"{mm[x]:+.2f}" for x, _, _ in MONTHS) + f" | {sum(1 for v in mm.values() if v > 0)} |")
    base = res["R2"]
    L += ["", f"База R2 в этом прогоне: плюсовые {base['win']['n']} / {base['win']['avg']:+.2f}; мелкие минусы {base['g']['small']['n']} / {base['g']['small']['avg']:+.2f}; "
          f"стопы {base['g']['stop']['n']} / {base['g']['stop']['avg']:+.2f}; R:R со стопами {f2(base['rr'])}, без {f2(base['rr_wo'])}; Σ {base['sum']:+.2f}; просадка {base['dd']:.2f}.", "",
          "### Правило финалистов (Q1 Σ > R2; Q2 просадка ≤ R2; Q3 Δ > 0 в ≥ 4 из 6 мес.; Q4 у соседа Δ > 0; Q5 R:R со стопами > R2 и (средний плюс ≥ R2 или средний мелкий минус дешевле R2))", "",
          "| вар. | блок | Q1 | Q2 | Q3 | Q4 | Q5 | проходит | нижняя граница ДИ Δ |", "|---|---|---|---|---|---|---|---|---|"]
    yn = lambda b: "—" if b is None else ("да" if b else "нет")  # noqa: E731
    for lab in all_labs[1:]:
        m = res[lab]
        L.append(f"| {lab} | {BLOCK[lab]} | {yn(m['Q1'])} | {yn(m['Q2'])} | {yn(m['Q3'])} | {yn(m['Q4'])} | {yn(m['Q5'])} | **{yn(m['pass'])}** | {m['ci'][0]:+.2f} |")
    passed = sorted([lab for lab in all_labs[1:] if res[lab]["pass"]], key=lambda x: -res[x]["ci"][0])
    fin, per = [], {}
    for lab in passed:
        if len(fin) < 3 and per.get(BLOCK[lab], 0) < 2:
            fin.append(lab)
            per[BLOCK[lab]] = per.get(BLOCK[lab], 0) + 1
    best, cd = c_defs({k: v for k, v in res.items() if k in ["R2"] + [lab for lab, _ in V1]})
    L += ["", f"**Финалисты:** {', '.join(fin) if fin else 'нет — «края нет на разработке», подтверждение не считается'}",
          f"Лучшие по блокам (прошли Q1–Q5, первый по нижней границе ДИ): {best}; сочетания по правилу: {cd}"]
    open(f"{ROOT}/dev/report.md", "w").write("\n".join(L) + "\n")
    for m in res.values():
        m.pop("series", None)
    json.dump({"ctl": ctl, "res": res, "fin": fin, "keys": kv, "best": best, "C": cd}, open(f"{ROOT}/dev/report.json", "w"), ensure_ascii=False, indent=1, default=str)
    # stage1.json: определения C фиксируются по первому прогону (17 вариантов); второй вызов (с C) его не меняет
    if not os.path.exists(st_p):
        json.dump({"C": {k: v for k, v in cd.items()}, "best": best, "done": False}, open(st_p, "w"), ensure_ascii=False, indent=1)
    print("\n".join(L))


# ───────────────────────────── подтверждение ─────────────────────────────

def fin_list(rep):
    """Финалисты по правилу или список из FIN=X1,X4 (поправка PS-1113: пост-хок подтверждение)."""
    return os.environ["FIN"].split(",") if os.environ.get("FIN") else rep["fin"]


def run_conf():
    rep = json.load(open(f"{ROOT}/dev/report.json"))
    V = [("R2", R2)] + [(lab, rep["keys"][lab]) for lab in fin_list(rep)]
    os.environ["P42_DETAIL"] = "1"
    for w in CONFW:
        T.engine(BIN, f"{ROOT}/conf", w, V, threads=6)
    print("DONE")


def holm(ps):
    m = len(ps)
    order = sorted(range(m), key=lambda i: ps[i])
    a = [0.0] * m
    for r, i in enumerate(order):
        a[i] = 0.05 / (m - r)
    return a


def confrep():
    rep = json.load(open(f"{ROOT}/dev/report.json"))
    fin = fin_list(rep)
    labs = ["R2"] + fin
    data = load(f"{ROOT}/conf", labs, CONFW)
    ctl = all(filecmp.cmp(f"{ROOT}/conf/{w}/R2/short-trades.csv", f"{REF}/{w}/r2/short-trades.csv", shallow=False) for w in CONFW)
    L = [f"## Подтверждение финалистов; контроль R2 = out-fix1: {ctl}", ""]
    js = {}
    for pn, lo, hi in CP:
        L += [f"### {pn}", ""] + MHDR
        base = metrics(data["R2"], lo, hi)
        for lab in labs:
            m = metrics(data[lab], lo, hi)
            d = None
            if lab != "R2":
                dl = [a - b for a, b in zip(m["series"], base["series"])]
                l_, h_, _, _ = boot(dl)
                d = (sum(dl), l_, h_)
                m["mech"] = mech_levels(data[lab], data["R2"], lo, hi)
            L.append(mrow(lab, m, d))
            m.pop("series")
            js.setdefault(lab, {})[pn] = m
        L.append("")
        for lab in fin:
            L += lines_mech(lab, data[lab], data["R2"], lo, hi)
    lo, hi = CP[0][1], CP[1][2]
    base = series(data["R2"], lo, hi)
    ps, dls = [], {}
    for lab in fin:
        dl = [a - b for a, b in zip(series(data[lab], lo, hi), base)]
        dls[lab] = dl
        ps.append(boot(dl)[2])
    al = holm(ps) if fin else []
    L += ["### Правило подтверждения", "", "| вар. | подтв.-1 Σ > R2 | подтв.-1 просадка ≤ R2 | подтв.-1 R:R > R2 | подтв.-2 Σ > R2 | подтв.-2 просадка ≤ R2 | подтв.-2 R:R > R2 | "
          "Δ 01.07–24.11 [ДИ Холма] | итог |", "|---|---|---|---|---|---|---|---|---|"]
    yn = lambda b: "да" if b else "нет"  # noqa: E731
    for i, lab in enumerate(fin):
        c = []
        for pn, _, _ in CP[:2]:
            a, b = js[lab][pn], js["R2"][pn]
            c += [a["sum"] > b["sum"], a["dd"] <= b["dd"], bool(a["rr"] is not None and b["rr"] is not None and a["rr"] > b["rr"])]
        l_, h_, _, _ = boot(dls[lab], alpha=al[i])
        better = all(c)
        noise = l_ <= 0
        verdict = ("лучше R2" + (" — не отличим от шума" if noise else "")) if better else "не лучше R2"
        js[lab]["rule"] = {"conds": c, "delta": sum(dls[lab]), "ci_holm": (l_, h_), "alpha": al[i], "verdict": verdict}
        L.append(f"| {lab} | " + " | ".join(yn(x) for x in c) + f" | {sum(dls[lab]):+.2f} [{l_:+.2f}; {h_:+.2f}] (α {al[i]:.4f}) | **{verdict}** |")
    open(f"{ROOT}/conf/report.md", "w").write("\n".join(L) + "\n")
    json.dump({"ctl": ctl, "res": js}, open(f"{ROOT}/conf/report.json", "w"), ensure_ascii=False, indent=1, default=str)
    print("\n".join(L))


def xmech(stage, labs):
    """Механизм по виду выхода (п. 43, PS-1113): сделки с одним входом, вид выхода R2 → вариант; только чтение сделок.
    stage dev: окна m01…m06; stage conf: wa, wb | wc, n1 | n2 по периодам CP."""
    import statistics as st
    wins = DEVW if stage == "dev" else CONFW
    periods = [("разработка 01.01–30.06", *DEV)] if stage == "dev" else CP
    D = T.D.fromisoformat
    data = {lab: trades(f"{ROOT}/{stage}", lab, wins) for lab in ["R2"] + labs}
    sg = lambda t: t["kind"] + ("+" if t["net"] > 0 else "-")  # noqa: E731
    L = [f"## Механизм по виду выхода: {', '.join(labs)} против R2 ({stage}), позиция 1 500 $", ""]
    for lab in labs:
        for pn, lo, hi in periods:
            b = {t["id"]: t for t in data["R2"] if D(lo) <= t["day"] <= D(hi)}
            v = {t["id"]: t for t in data[lab] if D(lo) <= t["day"] <= D(hi)}
            tab = {}
            for k in b.keys() & v.keys():
                e = tab.setdefault((sg(b[k]), sg(v[k])), [0, 0.0, 0.0, [], []])
                e[0] += 1
                e[1] += b[k]["net"]
                e[2] += v[k]["net"]
                e[3].append(b[k]["hold"])
                e[4].append(v[k]["hold"])
            L += [f"#### {lab} · {pn}", "", "| выход R2 → выход " + lab + " | n | средний net R2 $ | средний net " + lab + " $ | Σ Δ $ | удержание R2 / " + lab + " мин (медиана) |", "|---|---|---|---|---|---|"]
            for key in sorted(tab, key=lambda x: -tab[x][0]):
                n, sb, sv, hb, hv = tab[key]
                L.append(f"| {key[0]} → {key[1]} | {n} | {sb / n:+.2f} | {sv / n:+.2f} | {sv - sb:+.2f} | {st.median(hb):.1f} / {st.median(hv):.1f} |")
            moved = [k for k in b.keys() & v.keys() if b[k]["kind"] == "rt" and v[k]["kind"] != "rt"]
            kept = [k for k in b.keys() & v.keys() if b[k]["kind"] == "rt" and v[k]["kind"] == "rt"]
            ns = [k for k in b.keys() & v.keys() if v[k]["kind"] == "stop" and b[k]["kind"] != "stop"]
            gs = [k for k in b.keys() & v.keys() if b[k]["kind"] == "stop" and v[k]["kind"] != "stop"]
            L += ["", f"rt-выходы R2 (возврат за линию): {len(moved) + len(kept)}; ушли с rt в вариант: {len(moved)} (R2 Σ {sum(b[k]['net'] for k in moved):+.2f} → {sum(v[k]['net'] for k in moved):+.2f} $), остались rt: {len(kept)} "
                  f"(Δ {sum(v[k]['net'] - b[k]['net'] for k in kept):+.2f} $); новые стопы: {len(ns)} ({sum(v[k]['net'] for k in ns):+.2f} $, R2 по ним {sum(b[k]['net'] for k in ns):+.2f}); ушедшие стопы: {len(gs)}; "
                  f"только в варианте {len(v.keys() - b.keys())} / только в R2 {len(b.keys() - v.keys())}.", ""]
    open(f"{ROOT}/{stage}/xmech.md", "w").write("\n".join(L) + "\n")
    print("\n".join(L))


def w2ctx():
    """Контекст: сетка w2 из готового /data/p42-coord/w2 (r2, r2_w67, r2_w75, r2_w80), без пересчёта (В-213)."""
    labs = ["r2", "r2_w67", "r2_w75", "r2_w80"]
    allw = DEVW + ["wa", "wb", "wc", "n1"]
    data = load("/data/p42-coord/w2", labs, allw)
    L = ["## Контекст: сетка w2 (готовое, /data/p42-coord/w2; не пересчитывалось)", ""] + MHDR
    per = [("разработка 01.01–30.06", *DEV), CP[0], CP[1]]
    for pn, lo, hi in per:
        L.append(f"| **{pn}** |" + " |" * 11)
        base = metrics(data["r2"], lo, hi)
        for lab in labs:
            m = metrics(data[lab], lo, hi)
            d = None
            if lab != "r2":
                dl = [a - b for a, b in zip(m["series"], base["series"])]
                l_, h_, _, _ = boot(dl)
                d = (sum(dl), l_, h_)
            L.append(mrow(lab, m, d))
    open(f"{ROOT}/w2ctx.md", "w").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "mech":
        mech_cmd(sys.argv[2:] or None)
    elif cmd == "xmech":
        xmech(sys.argv[2], sys.argv[3:])
    else:
        {"check": run_check, "dev": run_dev, "devrep": devrep, "c": run_c, "conf": run_conf, "confrep": confrep, "w2ctx": w2ctx}[cmd]()
