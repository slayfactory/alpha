#!/usr/bin/env python3
"""TK-960 step 2 (prereg PS-1238): filters re-searched on one year, checked unchanged on the other.
  python3 search.py stage1 <b1 root> <out dir>                 → stage1.md, picks.json (per direction), cells2.txt (engine subsets for batch 2)
  python3 search.py stage2 <b1 root> <b2 root> <out dir>       → stage2.md (greedy sets S25 / S26, both years, months, vs K0 / K5N)
Base K0 = c0. Eligible: trades ≥ 50 % base, Sharpe ≥ base Sharpe. Score: smaller max days to a new high; within 5 d → higher Sharpe.
Plateau for ordered levers: the pick needs an eligible non-base neighbour. Greedy: add a lever if max d falls ≥ 5 d with Sharpe not lower,
or max d within ± 5 d and Sharpe + 0,1; at most 4 levers."""
import bisect, collections, itertools, json, os, sys
import lib as L

DAYMS = L.DAYMS
C0 = "c0 tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
# engine levers: name → ordered settings [(cell, key change)], base marked by cell "c0"
ENG = {
    "nc24": [("nc95", "nc24=95000"), ("c0", None), ("nc285", "nc24=285000"), ("nc380", "nc24=380000"), ("nc570", "nc24=570000")],
    "t24": [("t10", "t24=10"), ("c0", None), ("t30", "t24=30"), ("t40", "t24=40"), ("t60", "t24=60")],
    "stop s": [("s15", "s=1.5"), ("s20", "s=2.0"), ("c0", None), ("s30", "s=3.0"), ("s35", "s=3.5")],
    "entry e": [("e20", "e=0.2"), ("e25", "e=0.25"), ("c0", None), ("e35", "e=0.35"), ("e40", "e=0.4")],
    "lot 2 e2": [("ex0", "e2=0"), ("c0", None), ("ex10", "e2=0.1"), ("ex15", "e2=0.15"), ("ex20", "e2=0.2")],
    "l2s 2": [("c0l", "l2s=2")],
    "night": [("cn", "fa=s0004")],
    "overheated": [("c5", "fa=h3")],
}
SUBK = {"nc24": "nc24=190000", "t24": "t24=20", "stop s": "s=2.5", "entry e": " e=0.3 ", "lot 2 e2": "e2=0.05"}


def post_levers():
    P = {"age skip": [(f"age<{a}", ("age", a)) for a in (30, 60, 90)],
         "young after small (b)": [(f"b<{a}", ("b", a)) for a in (40, 60, 90, 365)],
         "pause after small": [(f"psm{d}", ("psm", d)) for d in (3, 7)],
         "pause after stop": [(f"pst{d}", ("pst", d)) for d in (7, 30)],
         "G3b young": [("G3b", ("g3b", 0))]}
    for k in range(1, 7):
        P[f"R{k} on"] = [(f"R{k}on", ("ron", k))]
        P[f"R{k} off"] = [(f"R{k}off", ("roff", k))]
    return P


POST = post_levers()


def keep_mask(rows, posts):
    """posts: list of (kind, param). Sequential: pauses look at KEPT trades closed before this entry on the same coin."""
    keep = [True] * len(rows)
    last_small = collections.defaultdict(list)
    last_stop = collections.defaultdict(list)
    pend = []  # (ext, i) kept trades not yet closed
    for i, r in enumerate(rows):
        # move closed kept trades into the per-coin history
        while pend and pend[0][0] <= r["ent"]:
            t, j = pend.pop(0)
            q = rows[j]
            if q["cl"] == "small":
                last_small[q["sym"]].append(t)
            elif q["cl"] == "stop":
                last_stop[q["sym"]].append(t)
        ok = True
        for kind, p in posts:
            if kind == "age" and r["A1"] < p:
                ok = False
            elif kind == "b" and r["A1"] < p and last_small[r["sym"]] and r["ent"] - last_small[r["sym"]][-1] <= 7 * DAYMS:
                ok = False
            elif kind == "psm" and last_small[r["sym"]] and r["ent"] - last_small[r["sym"]][-1] <= p * DAYMS:
                ok = False
            elif kind == "pst" and last_stop[r["sym"]] and r["ent"] - last_stop[r["sym"]][-1] <= p * DAYMS:
                ok = False
            elif kind == "g3b" and r["A1"] < 30 and r["G3"] >= 15:
                ok = False
            elif kind == "ron" and r[f"R{p}"]:
                ok = False
            elif kind == "roff" and not r[f"R{p}"]:
                ok = False
        keep[i] = ok
        if ok:
            bisect.insort(pend, (r["ext"], i))
    return keep


CACHE = {}


def cell_rows(root, cell):
    k = (root, cell)
    if k not in CACHE:
        CACHE[k] = L.enrich(L.load_cell(root, cell))
    return CACHE[k]


def evaluate(root, cell, posts, y):
    rows = cell_rows(root, cell)
    return L.metrics(rows, y, keep_mask(rows, posts) if posts else None)


def better(a, b):
    if a["gap"] < b["gap"] - 5:
        return True
    if abs(a["gap"] - b["gap"]) <= 5:
        return a["sh"] > b["sh"]
    return False


def eligible(m, base):
    return m["n"] >= 0.5 * base["n"] and m["sh"] >= base["sh"]


def row_txt(name, m, base):
    return (f"| {name} | {m['n']} | {m['gap']:.0f} | {m['sh']:.2f} | {m['wr']:.0f} | {m['ss']} | {m['ms']} | {m['mn']} | {m['sn']} · {m['st']:+.0f} | "
            f"{m['smn']} · {m['sm']:+.0f} | {m['wn']} · {m['w']:+.0f} | {m['rr']:.2f} | {m['tot']:+.0f} | {m['dd']:.0f} |")


HDR = "| variant | n | max d | Sharpe | WR % | st× | −× | minuses | stops n · $ | small n · $ | wins n · $ | R:R | Σ $ | dd $ |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"


def stage1(b1, out):
    o = ["# TK-960 stage 1 — each lever alone on K0 (c0), both years\n\n"]
    base = {y: evaluate(b1, "c0", [], y) for y in ("2025", "2026")}
    k5n = {y: evaluate(b1, "c5n", [], y) for y in ("2025", "2026")}
    res = {}  # (lever, setting) → {y: m}
    for lev, sets in ENG.items():
        for cell, _ in sets:
            if cell != "c0":
                res[(lev, cell)] = {y: evaluate(b1, cell, [], y) for y in ("2025", "2026")}
    for lev, sets in POST.items():
        for nm, p in sets:
            res[(lev, nm)] = {y: evaluate(b1, "c0", [p], y) for y in ("2025", "2026")}
    picks = {}
    for y in ("2025", "2026"):
        o.append(f"\n## Year {y}\n\n" + HDR)
        o.append(row_txt("K0 base", base[y], base[y]) + "\n")
        o.append(row_txt("K5N (ref)", k5n[y], base[y]) + "\n")
        for (lev, s), m in res.items():
            o.append(row_txt(f"{lev}: {s}" + (" ✓" if eligible(m[y], base[y]) else ""), m[y], base[y]) + "\n")
    # picks per direction
    for ysel, ychk in (("2025", "2026"), ("2026", "2025")):
        pk = {}
        o.append(f"\n## Picks on {ysel} (check {ychk})\n\n| lever | pick | plateau | max d {ysel} | Sh {ysel} | → max d {ychk} (base) | Sh {ychk} (base) | stops {ychk} (base) | small {ychk} (base) |\n|---|---|---|---|---|---|---|---|---|\n")
        for lev, sets in list(ENG.items()) + list(POST.items()):
            names = [s[0] for s in sets]
            cand = []
            for i, nm in enumerate(names):
                if nm == "c0":
                    continue
                m = res[(lev, nm)][ysel]
                if not eligible(m, base[ysel]):
                    continue
                nb = [names[j] for j in (i - 1, i + 1) if 0 <= j < len(names) and names[j] != "c0"]
                plateau = "single" if len(names) == 1 or (len(names) == 2 and "c0" in names) else (
                    "yes" if any(eligible(res[(lev, x)][ysel], base[ysel]) for x in nb) else "peak")
                cand.append((nm, m, plateau))
            ok = [c for c in cand if c[2] != "peak"]
            best = None
            for c in ok:
                if best is None or better(c[1], best[1]):
                    best = c
            if best and better(best[1], base[ysel]):
                mc = res[(lev, best[0])][ychk]
                pk[lev] = best[0]
                o.append(f"| {lev} | {best[0]} | {best[2]} | {best[1]['gap']:.0f} | {best[1]['sh']:.2f} | {mc['gap']:.0f} ({base[ychk]['gap']:.0f}) | {mc['sh']:.2f} ({base[ychk]['sh']:.2f}) | "
                         f"{mc['sn']} ({base[ychk]['sn']}) | {mc['smn']} ({base[ychk]['smn']}) |\n")
            else:
                o.append(f"| {lev} | — | {('eligible, not better than base' if ok else 'peak only') if cand else 'none eligible'} | | | | | | |\n")
        picks[ysel] = pk
    json.dump(picks, open(f"{out}/picks.json", "w"), indent=1)
    # batch 2: all subsets (size ≥ 2) of the engine picks, per direction
    cells = {}
    for ysel, pk in picks.items():
        eng = [(lev, c) for lev, c in pk.items() if lev in ENG]
        for k in range(2, len(eng) + 1):
            for sub in itertools.combinations(eng, k):
                name = "x_" + "_".join(c for _, c in sub)
                line = C0
                for lev, c in sub:
                    ch = dict(ENG[lev])[c]
                    if lev in SUBK:
                        line = line.replace(SUBK[lev], (" " + ch + " ") if lev == "entry e" else ch)
                    else:
                        line = line + " " + ch
                # two fa= filters cannot coexist: night + overheated = h3n
                if "fa=s0004" in line and "fa=h3" in line:
                    line = line.replace(" fa=s0004", "").replace("fa=h3", "fa=h3n")
                if "fa=" in line:
                    line += " fo=hi fv=0.5 fu=1"
                cells[name] = line.replace("c0 ", name + " ", 1)
    with open(f"{out}/cells2.txt", "w") as f:
        f.write(C0 + "\n" + "".join(v + "\n" for v in cells.values()))
    o.append(f"\nBatch 2 engine cells: {len(cells)} ({', '.join(cells)}).\n")
    open(f"{out}/stage1.md", "w").write("".join(o))
    print(json.dumps(picks), len(cells))


def stage2(b1, b2, out):
    picks = json.load(open(f"{out}/picks.json"))
    o = ["# TK-960 stage 2 — greedy sets on one year, checked unchanged on the other\n\n"]
    base = {y: evaluate(b1, "c0", [], y) for y in ("2025", "2026")}
    k5n = {y: evaluate(b1, "c5n", [], y) for y in ("2025", "2026")}
    postmap = {lev: dict(s) for lev, s in POST.items()}
    trials = 0

    def cell_of(eng):
        if not eng:
            return b1, "c0"
        if len(eng) == 1:
            return b1, eng[0][1]
        return b2, "x_" + "_".join(c for _, c in eng)

    final = {}
    for ysel, ychk in (("2025", "2026"), ("2026", "2025")):
        pk = picks[ysel]
        eng_order = [lev for lev in ENG if lev in pk]
        cur_e, cur_p, cur_names = [], [], []
        cur = base[ysel]
        o.append(f"\n## Greedy on {ysel}\n\n| step | added | max d | Sharpe | n | Σ $ |\n|---|---|---|---|---|---|\n| 0 | — (K0) | {cur['gap']:.0f} | {cur['sh']:.2f} | {cur['n']} | {cur['tot']:+.0f} |\n")
        for step in range(1, 5):
            best = None
            for lev, setting in pk.items():
                if lev in cur_names:
                    continue
                if lev in ENG:
                    ne = sorted(cur_e + [(lev, setting)], key=lambda x: eng_order.index(x[0]))
                    root, cell = cell_of(ne)
                    np_ = cur_p
                else:
                    ne, np_ = cur_e, cur_p + [postmap[lev][setting]]
                    root, cell = cell_of(ne)
                m = evaluate(root, cell, np_, ysel)
                trials += 1
                if best is None or better(m, best[0]):
                    best = (m, lev, setting, ne, np_)
            if best is None:
                break
            m = best[0]
            gain = (m["gap"] <= cur["gap"] - 5 and m["sh"] >= cur["sh"]) or (abs(m["gap"] - cur["gap"]) <= 5 and m["sh"] >= cur["sh"] + 0.1)
            o.append(f"| {step} | {best[1]}: {best[2]}{'' if gain else ' (rejected)'} | {m['gap']:.0f} | {m['sh']:.2f} | {m['n']} | {m['tot']:+.0f} |\n")
            if not gain:
                break
            cur, cur_e, cur_p = m, best[3], best[4]
            cur_names.append(best[1])
        sel = [f"{lev}: {pk[lev]}" for lev in cur_names]
        root, cell = cell_of(cur_e)
        final[ysel] = dict(levers=sel, root=root, cell=cell, posts=cur_p)
        o.append(f"\n**S{ysel[2:]} = {', '.join(sel) or 'K0 (nothing added)'}** (engine cell {cell}, post-filters {cur_p}).\n")
    o.append(f"\nGreedy trials: {trials} (+ stage 1: {sum(len(s) for s in ENG.values()) - 5 + sum(len(s) for s in POST.values())} variants × 2 years).\n")
    # both years, months
    for nm, f in final.items():
        S = f"S{nm[2:]}"
        for y in ("2025", "2026"):
            m = evaluate(f["root"], f["cell"], f["posts"], y)
            f[y] = m
            o.append(f"\n### {S} on {y} ({'selection — found on these data' if y == nm else 'check, unchanged'})\n\n" + HDR)
            o.append(row_txt("K0", base[y], base[y]) + "\n" + row_txt("K5N", k5n[y], base[y]) + "\n" + row_txt(S, m, base[y]) + "\n")
            o.append("\n| month | K0: max d · WR · Sh · stops n·$ · small n·$ | K5N: same | " + S + ": same |\n|---|---|---|---|\n")
            for k in m["mon"]:
                cc = []
                for q in (base[y]["mon"][k], k5n[y]["mon"][k], m["mon"][k]):
                    cc.append(f"{q['gap']:.0f} · {q['wr']:.0f} % · {q['sh']:.1f} · {q['sn']}·{q['st']:+.0f} · {q['smn']}·{q['sm']:+.0f} · Σ {q['tot']:+.0f}")
                o.append(f"| {k:02d} | " + " | ".join(cc) + " |\n")
    # how much of the 2026 rise survives
    s25 = final["2025"]["2026"]
    o.append("\n## How much of the 2026 rise survives when filters are chosen on 2025\n\n| 2026 | K0 | K5N (filters shaped on 2026) | S25 (picked on 2025) | share of K5N gain kept |\n|---|---|---|---|---|\n")
    for k, lab in (("sh", "Sharpe"), ("gap", "max d"), ("tot", "Σ $"), ("sn", "stops n"), ("smn", "small n"), ("wr", "WR %")):
        a, b, c = base["2026"][k], k5n["2026"][k], s25[k]
        sh = f"{100 * (c - a) / (b - a):.0f} %" if b != a else "—"
        o.append(f"| {lab} | {a:.2f} | {b:.2f} | {c:.2f} | {sh} |\n")
    json.dump({k: dict(levers=v["levers"], cell=v["cell"], posts=v["posts"]) for k, v in final.items()}, open(f"{out}/final.json", "w"), indent=1)
    open(f"{out}/stage2.md", "w").write("".join(o))
    print("stage2 done", json.dumps({k: v["levers"] for k, v in final.items()}))


if __name__ == "__main__":
    if sys.argv[1] == "stage1":
        stage1(sys.argv[2], sys.argv[3])
    else:
        stage2(sys.argv[2], sys.argv[3], sys.argv[4])
