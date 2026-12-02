#!/usr/bin/env python3
"""TK-800: исправления движка (сторона выхода `xs`, верх зоны `ez`, `rp=1` — B2) и D1 (`rd`, PS-1100) — R2 и база графа 0221 на всех периодах. Только srv, stdlib.
  python3 tk800_run.py run <bin> <out> <окно>[,<окно>…]   — один вызов `breakout tick --graph` на окно, все варианты сразу (6 потоков)
  python3 tk800_run.py decomp <bin> <out> <окна>          — разложение: каждое исправление по одному (метки r2_xs, r2_ez, r2_rp, base_*)
  python3 tk800_run.py ref <bin799> <out> <окно>[,…]       — эталон бинарём TK-799 (база и R2), где готового нет
  python3 tk800_run.py gate <out>                          — варианты «*_old» (xs=0 ez=0 rp=0) = эталону байт в байт
  python3 tk800_run.py report <out> [json] [окна]          — таблица: период и месяц × вариант (N, Σ $, % маржи, компаунд %, просадка, Шарп, перехай)
  python3 tk800_run.py d1 <out>                            — правило PS-1100 на 25.09–24.11 (R2, rd 0/1): М1, М2, просадка, перехай, бутстреп
  python3 tk800_run.py fix1 <bin> <out> <пред_out> <окна>  — критик FIX-1 (окно ez=2 вперёд без потолка ew): только base, r2, base_d1, r2_d1;
                                                             прежние base / r2 из <пред_out> — ссылками base_pre / r2_pre (пары в report)
Окна: m01…m06, wa, wb — как `archive/tk793_oos.py`; wc, n1 — как `tk799/tk799_trail.py`; n2 — как `archive/tk794_fwd.py`. Сутки — по дню входа UTC.
Метрики — `tk684_metrics` (суточный ряд, нули в сутки без сделок). В-238 (01.12): $ — на позицию 1 500 $ (net движка × 3 при чтении, `position.py`), % — от маржи 500 $;
компаундинг 100 % — счёт_0 = 500 $, счёт × (1 + P&L суток / 500 $) (preferences п. 39). Числа отчётов до 01.12 — в номинале 500 $ / марже 250 $."""
import csv
import datetime
import filecmp
import json
import math
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
import tk684_metrics as M  # noqa: E402
import position as P  # noqa: E402

D = datetime.date
DAY_MS = 86_400_000
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
R2 = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"
OLD = "xs=0 ez=0 rp=0"
VARIANTS = [
    ("base_old", OLD), ("r2_old", f"{R2} {OLD}"),
    ("base", ""), ("r2", R2),
    ("base_d1", "rd=1"), ("r2_d1", f"{R2} rd=1"),
    ("base_ez1", "ez=1"), ("r2_ez1", f"{R2} ez=1"),
]
T621 = "/data/p42-tk621"
# window: (T0, cache, trades, coin file, first and last entry days)
WIN = {
    "m01": ("2025-12-12", f"{T621}/m01/cache", f"{T621}/m01/aggtrades", "/data/p42-tk700/universe/m01.txt", "2026-01-01", "2026-01-31"),
    "m02": ("2026-01-12", f"{T621}/m02/cache", f"{T621}/m02/aggtrades", "/data/p42-tk700/universe/m02.txt", "2026-02-01", "2026-02-28"),
    "m03": ("2026-02-09", f"{T621}/m03/cache", f"{T621}/m03/aggtrades", "/data/p42-tk700/universe/m03.txt", "2026-03-01", "2026-03-31"),
    "m04": ("2026-03-12", f"{T621}/m04/cache", f"{T621}/m04/aggtrades", "/data/p42-tk700/universe/m04.txt", "2026-04-01", "2026-04-30"),
    "m05": ("2026-04-11", f"{T621}/m05/cache", f"{T621}/m05/aggtrades", "/data/p42-tk700/universe/m05.txt", "2026-05-01", "2026-05-31"),
    "m06": ("2026-05-12", f"{T621}/m06/cache", f"{T621}/m06/aggtrades", "/data/p42-tk700/universe/m06.txt", "2026-06-01", "2026-06-30"),
    "wa": ("2026-06-17", f"{T621}/wa/cache", f"{T621}/wa/aggtrades", f"{T621}/wa/symbols-crypto.txt", "2026-07-01", "2026-08-25"),
    "wb": ("2026-07-25", f"{T621}/wb/cache", f"{T621}/wb/aggtrades", f"{T621}/wb/symbols-crypto.txt", "2026-08-26", "2026-09-24"),
    "wc": ("2026-09-01", f"{T621}/wc/cache", f"{T621}/wc/aggtrades", "/data/p42-tk790/syms-wc.txt", "2026-09-25", "2026-11-13"),
    "n1": ("2026-10-25", f"{T621}/n1/cache", f"{T621}/n1/aggtrades", "/data/p42-tk790/syms-n1.txt", "2026-11-14", "2026-11-24"),
    "n2": ("2026-11-05", "/data/p42-tk794/n2/cache", "/data/p42-tk794/n2/tree/aggtrades", "/data/p42-tk794/universe/symbols-crypto.txt", "2026-11-25", "2026-11-29"),
}
# reference (binary before TK-800): window → {label of the new run: reference directory}
REF = {w: {"base_old": f"/data/p42-tk793/out/{w}/base", "r2_old": f"/data/p42-tk793/out/{w}/r2"} for w in ("m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb")}
REF["n2"] = {"base_old": "/data/p42-tk794/out/n2/base", "r2_old": "/data/p42-tk794/out/n2/r2"}
for _w in ("wc", "n1"):
    REF[_w] = {"base_old": f"REF799/{_w}/base", "r2_old": f"/data/p42-tk790/check-ps1096/{_w}/x50_4_2_3_3_0_1"}
PERIODS = [("01.01–24.09", "2026-01-01", "2026-09-24"), ("25.09–24.11", "2026-09-25", "2026-11-24"), ("25–29.11", "2026-11-25", "2026-11-29")]
SEL = ("2026-09-25", "2026-10-24", "2026-11-24")   # PS-1100: selection, М1 until 24.10, М2 from 25.10
BLOCK, NBOOT, SEED = 4, 10_000, 800
FIX1 = [("base", ""), ("r2", R2), ("base_d1", "rd=1"), ("r2_d1", f"{R2} rd=1")]
# breakdown: each fix on its own (the rest as before TK-800)
DECOMP = [
    ("r2_xs", f"{R2} ez=0 rp=0"), ("r2_ez", f"{R2} xs=0 rp=0"), ("r2_rp", f"{R2} xs=0 ez=0"),
    ("base_xs", "ez=0 rp=0"), ("base_ez", "xs=0 rp=0"), ("base_rp", "xs=0 ez=0"),
]


def engine(binp, out, w, variants, threads=6):
    t0, cache, trades, symf = WIN[w][:4]
    os.makedirs(out, exist_ok=True)
    vf = f"{out}/variants-{w}.txt"
    with open(vf, "w") as f:
        f.write("".join(f"{lab} {kv}".rstrip() + "\n" for lab, kv in variants))
    syms = open(symf).read().strip()
    env = dict(os.environ, P42_T0=t0, P42_SIDES="short")
    cmd = [binp, "breakout", "tick", "--cache", cache, "--trades", trades, "--variants", vf, "--out", f"{out}/{w}", "--symbols", syms,
           "--threads", str(threads), "--cap-gb", "20", "--tick-store", "/data/p42-tk599/tick-store", "--tick-store-cap-gb", "3",
           "--tick-store-min-free-gb", "5", "--graph", GRAPH]
    t = datetime.datetime.now()
    rc = subprocess.run(cmd, env=env, stdout=open(f"{out}/{w}.log", "w"), stderr=subprocess.STDOUT).returncode
    with open(f"{out}/run.time", "a") as f:
        f.write(f"{w} T0={t0} rc={rc} {(datetime.datetime.now() - t).total_seconds():.0f}s\n")
    if rc != 0:
        raise SystemExit(f"engine rc={rc} on {w}")


def gate(out):
    ok = True
    for w in WIN:
        for lab, ref in REF[w].items():
            ref = ref.replace("REF799", f"{out}/ref799")
            a, b = f"{out}/{w}/{lab}/short-trades.csv", f"{ref}/short-trades.csv"
            if not os.path.exists(a):
                print(f"{w} {lab}: нет прогона")
                ok = False
                continue
            same = filecmp.cmp(a, b, shallow=False)
            ok &= same
            print(f"{w} {lab}: {'=' if same else '≠'} {sum(1 for _ in open(a)) - 1} сделок против {sum(1 for _ in open(b)) - 1} ({b})")
    print("ГЕЙТ", "ПРОШЁЛ" if ok else "НЕ ПРОШЁЛ")
    return ok


def trades(out, lab, wins=None):
    res = []
    for w, (t0, _, _, _, lo, hi) in WIN.items():
        if wins and w not in wins:
            continue
        p = f"{out}/{w}/{lab}/short-trades.csv"
        if not os.path.exists(p):
            continue
        d0, dlo, dhi = D.fromisoformat(t0), D.fromisoformat(lo), D.fromisoformat(hi)
        for r in csv.DictReader(open(p)):
            day = d0 + datetime.timedelta(days=int(r["entry_ms"]) // DAY_MS)
            if dlo <= day <= dhi:
                res.append({"day": day, "net": P.usd(float(r["net"])), "kind": r["kind"], "key": (r["sym"], day.isoformat(), r["entry_ms"])})
    return res


def series(tr, lo, hi):
    lo, hi = D.fromisoformat(lo), D.fromisoformat(hi)
    s = [0.0] * ((hi - lo).days + 1)
    for t in tr:
        if lo <= t["day"] <= hi:
            s[(t["day"] - lo).days] += t["net"]
    return s


def gaps(s):
    c = pk = 0.0
    last, gs = -1, []
    for i, x in enumerate(s):
        c += x
        if c > pk + M.EPS:
            if i - last > 1:
                gs.append(i - last)
            last, pk = i, c
    tail = len(s) - 1 - last
    allg = gs + ([tail] if tail > 0 else [])
    return {"longest": max(allg) if allg else 0, "mean": sum(allg) / len(allg) if allg else 0.0, "tail": tail}


def stats(tr, lo, hi):
    s = series(tr, lo, hi)
    n = sum(1 for t in tr if D.fromisoformat(lo) <= t["day"] <= D.fromisoformat(hi))
    comp = 1.0
    for x in s:
        comp *= 1 + x / M.MARGIN
    dd = M.maxdd(s)
    return {"n": n, "sum": sum(s), "pct": sum(s) / M.MARGIN * 100, "comp": (comp - 1) * 100, "dd": dd, "ddp": dd / M.MARGIN * 100,
            "sharpe": M.sharpe(s), **gaps(s)}


def months(lo, hi):
    a, b = D.fromisoformat(lo), D.fromisoformat(hi)
    res = []
    while a <= b:
        nxt = D(a.year + (a.month == 12), a.month % 12 + 1, 1)
        res.append((a.strftime("%Y-%m"), a.isoformat(), min(b, nxt - datetime.timedelta(days=1)).isoformat()))
        a = nxt
    return res


def row(lab, name, s):
    sh = "—" if s["sharpe"] is None else f"{s['sharpe']:.2f}"
    return (f"| {lab} | {name} | {s['n']} | {s['sum']:+.2f} | {s['pct']:+.1f} | {s['comp']:+.1f} | {s['dd']:.2f} ({s['ddp']:.1f} %) | {sh} | "
            f"{s['longest']} / {s['mean']:.1f} / {s['tail']} |")


def report(out, jpath=None, wins=None):
    labs = [lab for lab, _ in VARIANTS if not lab.endswith("_old")] + [lab for lab, _ in VARIANTS if lab.endswith("_old")] + ["r2_pre", "base_pre"]
    data = {lab: trades(out, lab, wins) for lab in labs}
    js = {}
    print("| вариант | период / месяц | N | Σ $ | % маржи | компаунд % | просадка $ (%) | Шарп | перехай: долг. / сред. / хвост, сут |")
    print("|---|---|---|---|---|---|---|---|---|")
    for pname, lo, hi in PERIODS:
        for lab in labs:
            if not data[lab]:
                continue
            s = stats(data[lab], lo, hi)
            js.setdefault(lab, {})[pname] = s
            print(row(lab, f"**{pname}**", s))
            for mname, mlo, mhi in months(lo, hi) if pname != "25–29.11" else []:
                s = stats(data[lab], mlo, mhi)
                js[lab][f"{pname} {mname}"] = s
                print(row(lab, mname, s))
    print()
    print("| пара | период | Δ Σ $ | общие входы N | Δ на общих $ | только в новом N / $ | только в старом N / $ |")
    print("|---|---|---|---|---|---|---|")
    for new, old in (("r2", "r2_old"), ("base", "base_old"), ("r2", "r2_pre"), ("base", "base_pre"), ("r2_d1", "r2"), ("base_d1", "base")):
        if not data[new] or not data[old]:
            continue
        for pname, lo, hi in PERIODS:
            inp = lambda tr: {t["key"]: t["net"] for t in tr if D.fromisoformat(lo) <= t["day"] <= D.fromisoformat(hi)}  # noqa: E731
            a, b = inp(data[new]), inp(data[old])
            com = a.keys() & b.keys()
            on, oo = a.keys() - b.keys(), b.keys() - a.keys()
            print(f"| {new} − {old} | {pname} | {sum(a.values()) - sum(b.values()):+.2f} | {len(com)} | {sum(a[k] - b[k] for k in com):+.2f} | "
                  f"{len(on)} / {sum(a[k] for k in on):+.2f} | {len(oo)} / {sum(b[k] for k in oo):+.2f} |")
    if jpath:
        with open(jpath, "w") as f:
            json.dump(js, f, ensure_ascii=False, indent=1, default=str)


def boot(delta):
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


def d1(out):
    """PS-1100: правило выбора на 25.09–24.11 (R2): Δ > 0 в М1 и М2, просадка ≤ выкл. + 5 $ номинала 500 $ (= 15 $ позиции), самый долгий перехай ≤ выкл. + 7 сут."""
    on, off = trades(out, "r2_d1", ("wc", "n1")), trades(out, "r2", ("wc", "n1"))
    lo, m1hi, hi = SEL
    m2lo = (D.fromisoformat(m1hi) + datetime.timedelta(days=1)).isoformat()
    res = {}
    for name, a, b in (("М1", lo, m1hi), ("М2", m2lo, hi), ("период", lo, hi)):
        dl = [x - y for x, y in zip(series(on, a, b), series(off, a, b))]
        ci = boot(dl)
        res[name] = {"on": stats(on, a, b), "off": stats(off, a, b), "delta": sum(dl), "ci": ci[:2], "p": ci[2]}
        print(f"{name}: вкл {res[name]['on']['sum']:+.2f} / выкл {res[name]['off']['sum']:+.2f}, Δ {sum(dl):+.2f} [{ci[0]:+.2f}; {ci[1]:+.2f}] p {ci[2]:.3f}")
    p_on, p_off = res["период"]["on"], res["период"]["off"]
    rule = (res["М1"]["delta"] > 0 and res["М2"]["delta"] > 0, p_on["dd"] <= p_off["dd"] + 5 * P.SCALE, p_on["longest"] <= p_off["longest"] + 7)
    print(f"просадка вкл {p_on['dd']:.2f} / выкл {p_off['dd']:.2f}; перехай вкл {p_on['longest']} / выкл {p_off['longest']} сут")
    print("условия (Δ М1 и М2 > 0, просадка, перехай):", rule, "→ ВЫБОР:", "вкл. (rd=1)" if all(rule) else "выкл. (rd=0)")
    with open(f"{out}/d1-select.json", "w") as f:
        json.dump({"res": res, "rule": rule, "choice": "on" if all(rule) else "off"}, f, ensure_ascii=False, indent=1, default=str)


def d1check(out):
    """PS-1100, проверка замороженного выбора на 01.01–24.09: Δ (вкл − выкл) за период и число месяцев с Δ > 0 из 9; 25–29.11 — наблюдение."""
    on, off = trades(out, "r2_d1"), trades(out, "r2")
    _, lo, hi = PERIODS[0]
    pos = 0
    for mname, a, b in months(lo, hi):
        dl = sum(series(on, a, b)) - sum(series(off, a, b))
        pos += dl > 0
        print(f"{mname}: Δ {dl:+.2f}")
    tot = sum(series(on, lo, hi)) - sum(series(off, lo, hi))
    _, nlo, nhi = PERIODS[2]
    print(f"01.01–24.09: Δ {tot:+.2f}, месяцев с Δ > 0: {pos} из 9; 25–29.11: Δ {sum(series(on, nlo, nhi)) - sum(series(off, nlo, nhi)):+.2f}")
    print("выбор «выкл.» подтверждён" if tot <= 0 or pos < 5 else "выбор «выкл.» НЕ подтверждён (вкл. лучше на проверке)")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "run":
        for w in sys.argv[4].split(","):
            engine(sys.argv[2], sys.argv[3], w, VARIANTS)
    elif cmd == "fix1":
        for w in sys.argv[5].split(","):
            engine(sys.argv[2], sys.argv[3], w, FIX1)
            for lab in ("base", "r2"):
                dst = f"{sys.argv[3]}/{w}/{lab}_pre"
                if not os.path.lexists(dst):
                    os.symlink(f"{sys.argv[4]}/{w}/{lab}", dst)
    elif cmd == "decomp":
        for w in sys.argv[4].split(","):
            engine(sys.argv[2], sys.argv[3], w, DECOMP)
    elif cmd == "dsum":
        for lab, _ in DECOMP:
            tr = trades(sys.argv[2], lab)
            print(lab, " | ".join(f"{p}: {stats(tr, lo, hi)['n']} {stats(tr, lo, hi)['sum']:+.2f}" for p, lo, hi in PERIODS))
    elif cmd == "d1check":
        d1check(sys.argv[2])
    elif cmd == "ref":
        for w in sys.argv[4].split(","):
            engine(sys.argv[2], f"{sys.argv[3]}/ref799", w, [("base", ""), ("r2", R2)])
    elif cmd == "gate":
        sys.exit(0 if gate(sys.argv[2]) else 1)
    elif cmd == "report":
        report(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None, sys.argv[4].split(",") if len(sys.argv) > 4 else None)
    elif cmd == "d1":
        d1(sys.argv[2])
    else:
        sys.exit(__doc__)
