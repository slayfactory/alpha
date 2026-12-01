#!/usr/bin/env python3
"""TK-817 v2: одна партия фильтров R2 на всём периоде 01.01–30.11 (11 окон: m01…m06, wa, wb, wc, n1, n3 = 25–30.11). srv, stdlib; структура и метрики — tk815.py (импорт).
  BIN=<бинарь> python3 v2_batch.py check   — разбор ключей на одной монете (результат не читается)
  BIN=<бинарь> python3 v2_batch.py run     — партия: R2 + 11 вариантов, все окна, один вызов движка на окно
  python3 v2_batch.py report               — метрики, правило финалистов Q1–Q5, ДИ → report.md / report.json
Предрегистрация — летопись (раздел P-42), карточка kb/task/TK-817.md (раздел v2). Найдено на этих данных; вне выборки — только сутки с 01.12."""
import filecmp
import json
import os
import sys

sys.path.insert(0, "/data/p42-tk815")
import tk815 as K  # noqa: E402

T = K.T
ROOT = "/data/p42-tk817/v2/batch"
K.ROOT = ROOT
SEED = 817
BIN = os.environ.get("BIN", "")
ALLW = ["m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc", "n1", "n3"]
T.WIN["n3"] = ("2026-11-05", "/data/p42-tk803/w-2026-11-30/n2/cache", "/data/p42-tk803/w-2026-11-30/n2/tree/aggtrades",
               "/data/p42-tk803/w-2026-11-30/universe/symbols-crypto.txt", "2026-11-25", "2026-11-30")
LO, HI = "2026-01-01", "2026-11-30"
MONTHS = [(f"{m:02d}", f"2026-{m:02d}-01", f"2026-{m:02d}-{d}") for m, d in zip(range(1, 12), (31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30))]
VARS = [  # метка, добавка к R2, блок, сосед
    ("A1", "ra=4 raw=15", "A", "A2"), ("A2", "ra=3 raw=15", "A", "A1"), ("A3", "ra=5 raw=15", "A", "A1"),
    ("T1", "t24=30", "T", "T2"), ("T2", "t24=40", "T", "T1"),
    ("H1", "hr=0 hw=16", "H", "H2"), ("H2", "hr=0 hw=20", "H", "H1"),
    ("S1", "m=1 mm=1440", "S", "S2"), ("S2", "m=2 mm=1440", "S", "S1"),
    ("P1", "p=2", "P", "P2"), ("P2", "p=1", "P", "P1"),
]
LABS = [v[0] for v in VARS]
KEYS = {v[0]: v[1] for v in VARS}
NB = {v[0]: v[3] for v in VARS}
BL = {v[0]: v[2] for v in VARS}


def variants():
    return [("R2", K.R2)] + [(lab, f"{K.R2} {x}") for lab, x, _, _ in VARS]


def run_check():
    t0, cache, trd, symf = T.WIN["m01"][:4]
    sym = open(symf).read().strip().split(",")[0]
    out = f"{ROOT}/chk"
    os.makedirs(out, exist_ok=True)
    with open(f"{out}/v.txt", "w") as f:
        f.write("".join(f"{lab} {kv}\n" for lab, kv in variants()))
    import subprocess
    env = dict(os.environ, P42_T0=t0, P42_SIDES="short")
    cmd = [BIN, "breakout", "tick", "--cache", cache, "--trades", trd, "--variants", f"{out}/v.txt", "--out", f"{out}/o", "--symbols", sym, "--threads", "2", "--cap-gb", "4",
           "--tick-store", "/data/p42-tk599/tick-store", "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5", "--graph", T.GRAPH]
    rc = subprocess.run(cmd, env=env, stdout=open(f"{out}/chk.log", "w"), stderr=subprocess.STDOUT).returncode
    print("check rc", rc, "(0 — все ключи разобраны)", sym)


def run_all():
    for w in ALLW:
        T.engine(BIN, f"{ROOT}/run", w, variants(), threads=6)
    print("DONE")


def yn(b):
    return "—" if b is None else ("да" if b else "нет")


def report():
    data = {lab: K.trades(f"{ROOT}/run", lab, ALLW) for lab, _ in variants()}
    ctl = {}
    for w in ALLW:
        ref = f"{K.REF}/{w}/r2/short-trades.csv" if w != "n3" else "/data/p42-tk803/w-2026-11-30/out/w/r2/short-trades.csv"
        a = f"{ROOT}/run/{w}/R2/short-trades.csv"
        ctl[w] = filecmp.cmp(a, ref, shallow=False) if os.path.exists(ref) else None
    b = K.metrics(data["R2"], LO, HI)
    bid = {t["id"]: t for t in data["R2"]}
    res = {"R2": b}
    for lab in LABS:
        m = K.metrics(data[lab], LO, HI)
        dl = [x - y for x, y in zip(m["series"], b["series"])]
        l_, h_, p2, _ = K.boot(dl, seed=SEED)
        vid = {t["id"]: t for t in data[lab]}
        rem = [bid[k] for k in bid if k not in vid]
        add = [vid[k] for k in vid if k not in bid]
        m["delta"], m["ci"], m["p"] = sum(dl), (l_, h_), p2
        m["months"] = {mn: K.metrics(data[lab], a, c)["sum"] - K.metrics(data["R2"], a, c)["sum"] for mn, a, c in MONTHS}
        m["h1"] = K.metrics(data[lab], "2026-01-01", "2026-06-30")["sum"] - K.metrics(data["R2"], "2026-01-01", "2026-06-30")["sum"]
        m["h2"] = K.metrics(data[lab], "2026-07-01", "2026-11-30")["sum"] - K.metrics(data["R2"], "2026-07-01", "2026-11-30")["sum"]
        m["rem"] = {"n": len(rem), "sum": sum(t["net"] for t in rem), "avg": sum(t["net"] for t in rem) / len(rem) if rem else 0.0,
                    "wins": sum(1 for t in rem if t["net"] > 0), "wins_sum": sum(t["net"] for t in rem if t["net"] > 0),
                    "stops": sum(1 for t in rem if t["grp"] == "stop"), "stops_sum": sum(t["net"] for t in rem if t["grp"] == "stop"),
                    "small": sum(1 for t in rem if t["grp"] == "small"), "small_sum": sum(t["net"] for t in rem if t["grp"] == "small")}
        m["add"] = {"n": len(add), "sum": sum(t["net"] for t in add), "stops": sum(1 for t in add if t["grp"] == "stop")}
        res[lab] = m
    for lab in LABS:
        m = res[lab]
        m["Q1"] = m["sum"] > b["sum"]
        m["Q2"] = m["dd"] <= b["dd"]
        m["Q3"] = sum(1 for v in m["months"].values() if v > 0) >= 7
        m["Q4"] = res[NB[lab]]["delta"] > 0
        m["Q5"] = m["rem"]["n"] > 0 and m["rem"]["sum"] < 0
        m["pass"] = bool(m["Q1"] and m["Q2"] and m["Q3"] and m["Q4"] and m["Q5"])
    passed = sorted([x for x in LABS if res[x]["pass"]], key=lambda x: -res[x]["ci"][0])
    fin, per = [], {}
    for x in passed:
        if len(fin) < 3 and per.get(BL[x], 0) < 2:
            fin.append(x)
            per[BL[x]] = per.get(BL[x], 0) + 1
    L = [f"## Партия фильтров R2, весь период 01.01–30.11 (11 окон), позиция 1 500 $; контроль R2 = эталон по окнам (побайтно): {ctl}", ""] + K.MHDR
    for lab in ["R2"] + LABS:
        m = res[lab]
        L.append(K.mrow(lab, m, None if lab == "R2" else (m["delta"], *m["ci"])))
    L += ["", "### Снятые и добавленные сделки (R2 есть / у варианта нет)", "",
          "| вар. | ключи | снято n / Σ $ / средний $ | из них плюсовых n / Σ | стопов n / Σ | мелких минусов n / Σ | добавлено n / Σ $ (стопов) | Δ H1 / H2 |", "|---|---|---|---|---|---|---|---|"]
    for lab in LABS:
        m = res[lab]
        r, a = m["rem"], m["add"]
        L.append(f"| {lab} | {KEYS[lab]} | {r['n']} / {r['sum']:+.2f} / {r['avg']:+.2f} | {r['wins']} / {r['wins_sum']:+.2f} | {r['stops']} / {r['stops_sum']:+.2f} | {r['small']} / {r['small_sum']:+.2f} | "
                 f"{a['n']} / {a['sum']:+.2f} ({a['stops']}) | {m['h1']:+.2f} / {m['h2']:+.2f} |")
    L += ["", "### Δ Σ $ к R2 по месяцам", "", "| вар. | " + " | ".join(f"{mn}" for mn, _, _ in MONTHS) + " | > 0 из 11 |", "|---" * 13 + "|"]
    for lab in LABS:
        mm = res[lab]["months"]
        L.append(f"| {lab} | " + " | ".join(f"{mm[x]:+.1f}" for x, _, _ in MONTHS) + f" | {sum(1 for v in mm.values() if v > 0)} |")
    L += ["", f"База R2 (весь период): плюсовые {b['win']['n']} / {b['win']['avg']:+.2f}; мелкие минусы {b['g']['small']['n']} / {b['g']['small']['avg']:+.2f}; стопы {b['g']['stop']['n']} / {b['g']['stop']['avg']:+.2f}; "
          f"R:R со стопами {K.f2(b['rr'])}, без {K.f2(b['rr_wo'])}; Σ {b['sum']:+.2f}; просадка {b['dd']:.2f}; перехай долг./сред./p90/хвост {b['longest']} / {b['mean']:.1f} / {b['p90']} / {b['tail']}.", "",
          "### Правило (Q1 Σ > R2; Q2 просадка ≤ R2; Q3 Δ > 0 в ≥ 7 из 11 мес.; Q4 у соседа Δ Σ > 0; Q5 снятые сделки: Σ < 0)", "",
          "| вар. | блок | сосед | Q1 | Q2 | Q3 | Q4 | Q5 | проходит | нижняя граница ДИ Δ |", "|---|---|---|---|---|---|---|---|---|---|"]
    for lab in LABS:
        m = res[lab]
        L.append(f"| {lab} | {BL[lab]} | {NB[lab]} | {yn(m['Q1'])} | {yn(m['Q2'])} | {yn(m['Q3'])} | {yn(m['Q4'])} | {yn(m['Q5'])} | **{yn(m['pass'])}** | {m['ci'][0]:+.2f} |")
    L += ["", f"**Финалисты:** {', '.join(fin) if fin else 'нет — «края нет», сочетания и вперёд-проверка не назначаются'}"]
    open(f"{ROOT}/report.md", "w").write("\n".join(L) + "\n")
    for m in res.values():
        m.pop("series", None)
    json.dump({"ctl": ctl, "res": res, "fin": fin, "keys": KEYS}, open(f"{ROOT}/report.json", "w"), ensure_ascii=False, indent=1, default=str)
    print("\n".join(L))


if __name__ == "__main__":
    {"check": run_check, "run": run_all, "report": report}[sys.argv[1]]()
