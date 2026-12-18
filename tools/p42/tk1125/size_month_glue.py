#!/usr/bin/env python3
"""TK-1125 size levers (PS-1421 / L-1017): glue that READS the Rust outputs of the month run, no engine computation (В-339).
  marks   <R>   the add-up check of prereg § 10 item 2, before any count is read: for every cell and part, the walk's own files (`m.f64`, `rows.f64`) re-read here give the statistics
                the null path (`sizenull --draws 0`, an independent walk of the same cell in memory) printed (`size-null-parts.csv`): dd all / ex / w5 (% of the coin's capital) and money ex-UAI ($).
  report  <R>   the pre-registered label of each lever cell (prereg § 11) from the counts (`counts/`), the nulls (`null/`), `size.tsv` (exposure) and `size-coin.tsv` (multipliers), written as `labels.csv` / `labels.md`.
The thesis rule (§ 6) is evaluated per part from `size-null-parts.csv` here only to name WHICH condition failed (the label order of § 11 needs it); its count must equal sizenull's own `k_cell` (checked, printed).
"""
import csv
import math
import os
import sys

import numpy as np

UAI = "UAIUSDT"
POS = 500.0
PARTS = ["r3-ph0", "r2-ph0", "r3-ph250", "r2-ph250", "r3-ph500", "r2-ph500", "r3-ph750", "r2-ph750"]
HOST_OF_PREFIX = (("stk-rgk0.25-offw-", "stk-rgk0.25-offw"), ("ctrl-live-", "ctrl-live"))
Q_BAR = 0.003          # prereg § 7 / § 11: the family bar of 18 trials
Q_NOMINAL = 0.05
MONEY_KEEP = 0.90
CARRIERS = 3
MARGIN_PP = 1.0


def read_fills(path):
    """coin id -> (symbol, capital $) from the fills file (line 1 `#meta`, line 2 the column names)."""
    with open(path, encoding="utf-8") as fh:
        fh.readline()
        names = fh.readline().rstrip("\n").split("\t")
        ic, isym, icap = names.index("coin"), names.index("sym"), names.index("cap")
        out = {}
        for ln in fh:
            f = ln.rstrip("\n").split("\t")
            if len(f) > icap:
                out[int(float(f[ic]))] = (f[isym], float(f[icap]))
    return out


def part_stats(R, part, cells):
    """Per cell: (dd_all, dd_ex, w5_ex in % of capital, money_ex $, money_all $) from the walk's m.f64 and rows.f64."""
    fills = read_fills(f"/data/tk1125/wickwalk/in/fills-{part}.tsv")
    names = [x for x in open(f"{R}/out/{part}/cells.txt", encoding="utf-8").read().split("\n") if x]
    m = np.fromfile(f"{R}/out/{part}/m.f64", dtype="<f8").reshape(-1, 7)
    rows = np.fromfile(f"{R}/out/{part}/rows.f64", dtype="<f8").reshape(-1, 13)
    out = {}
    for ci, name in enumerate(names):
        if name not in cells:
            continue
        mm = m[m[:, 0] == ci]
        dd = []
        for r in mm:
            sym, cap = fills.get(int(r[1]), ("?", 0.0))
            if cap > 0:
                dd.append((sym == UAI, r[2] / cap * 100.0))
        all_ = max((d for _, d in dd), default=0.0)
        ex_v = sorted((d for u, d in dd if not u), reverse=True)
        rr = rows[rows[:, 0] == ci]
        mon_all = mon_ex = 0.0
        for r in rr:
            sym = fills.get(int(r[1]), ("?", 0.0))[0]
            v = POS * r[9] / 1e4
            mon_all += v
            if sym != UAI:
                mon_ex += v
        out[name] = (all_, ex_v[0] if ex_v else 0.0, sum(ex_v[:5]), mon_ex, mon_all)
    return out


def read_parts_csv(path):
    """size-null-parts.csv: {part: {'host': row, 'cell': row}} with the float columns."""
    d = {}
    with open(path, encoding="utf-8") as fh:
        for r in csv.DictReader(fh):
            if r["draw"] in ("host", "cell"):
                d.setdefault(r["part"], {})[r["draw"]] = {k: (float(v) if k not in ("part", "draw") else v) for k, v in r.items()}
    return d


def host_of(cell):
    for pre, h in HOST_OF_PREFIX:
        if cell.startswith(pre):
            return h
    return None


def lever_cells(R):
    names = [ln.split("\t")[0] for ln in open(f"{R}/cells-size.tsv", encoding="utf-8") if not ln.startswith("#") and ln.strip()]
    return names, [n for n in names if host_of(n)]


def marks(R):
    names, levers = lever_cells(R)
    worst_dd = worst_money = 0.0
    n_pairs = 0
    bad = []
    for part in PARTS:
        st = part_stats(R, part, set(names))
        for cell in levers:
            for tag, d in (("own", cell), ("vs-ctrl", f"{cell}-vs-ctrl")):
                p = f"{R}/counts/{d}/size-null-parts.csv"
                if not os.path.exists(p):
                    continue
                pr = read_parts_csv(p).get(part)
                if not pr:
                    bad.append((part, d, "no part rows"))
                    continue
                for who, nm in (("cell", cell), ("host", "ctrl-live" if tag == "vs-ctrl" else host_of(cell))):
                    a, b = st[nm], pr[who]
                    dd = max(abs(a[0] - b["dd_all"]), abs(a[1] - b["dd_ex"]), abs(a[2] - b["w5_ex"]))
                    mo = abs(a[3] - b["money_ex_usd"])
                    worst_dd, worst_money = max(worst_dd, dd), max(worst_money, mo)
                    n_pairs += 1
                    if dd > 2e-6 or mo > 0.006:
                        bad.append((part, d, who, nm, f"dd diff {dd:.3g}", f"money diff {mo:.3g}"))
    print(f"marks: {n_pairs} (part, run, side) pairs compared, max |dd diff| {worst_dd:.3g} pp, max |money diff| {worst_money:.3g} $, mismatches {len(bad)}")
    for b in bad[:20]:
        print("  MISMATCH", *b)
    return len(bad) == 0


def read_summary(path):
    with open(path, encoding="utf-8") as fh:
        return next(csv.DictReader(fh))


def exposure(R, cell, host):
    tot_c = tot_h = 0.0
    per = []
    for part in PARTS:
        ds = {}
        with open(f"{R}/out/{part}/size.tsv", encoding="utf-8") as fh:
            for r in csv.DictReader(fh, delimiter="\t"):
                ds[r["cell"]] = float(r["dollar_seconds"])
        c, h = ds.get(cell, float("nan")), ds.get(host, float("nan"))
        tot_c += c
        tot_h += h
        per.append(c / h if h else float("nan"))
    return (tot_c / tot_h if tot_h else float("nan")), min(per), max(per), per


def conds(host, cell, carriers_key="low5"):
    """The three conditions of § 6 for one part (+ the material variant) from the host / cell rows of size-null-parts.csv."""
    out = {}
    for mat in (False, True):
        def lower(h, c):
            return (h - c >= MARGIN_PP) if mat else (c < h)
        car = cell["low5_mat"] if mat else cell["low5"]
        c1 = lower(host["dd_all"], cell["dd_all"]) and lower(host["dd_ex"], cell["dd_ex"])
        c2 = host["money_ex_usd"] > 0 and cell["money_ex_usd"] >= MONEY_KEEP * host["money_ex_usd"]
        c3 = car >= CARRIERS and lower(host["w5_ex"], cell["w5_ex"])
        out["mat" if mat else "thesis"] = (c1, c2, c3)
    return out


def label_of(cell, host, summ, parts, expo, null):
    """§ 11, the first that applies; returns (label, detail dict)."""
    per = {p: conds(parts[p]["host"], parts[p]["cell"]) for p in PARTS}
    k = sum(all(per[p]["thesis"]) for p in PARTS)
    kmat = sum(all(per[p]["mat"]) for p in PARTS)
    n_dd = sum(per[p]["thesis"][0] for p in PARTS)
    by_base = {b: sum(all(per[p]["thesis"]) for p in PARTS if p.startswith(b)) for b in ("r2", "r3")}
    dd_ok = [p for p in PARTS if per[p]["thesis"][0]]
    money_fail = sum(1 for p in dd_ok if not per[p]["thesis"][1])
    ddm_ok = [p for p in PARTS if per[p]["thesis"][0] and per[p]["thesis"][1]]
    carry_fail = sum(1 for p in ddm_ok if not per[p]["thesis"][2])
    n_c2 = sum(per[p]["thesis"][1] for p in PARTS)
    n_c3 = sum(per[p]["thesis"][2] for p in PARTS)
    detail = dict(k=k, kmat=kmat, n_dd=n_dd, n_c2=n_c2, n_c3=n_c3, r2=by_base["r2"], r3=by_base["r3"], money_fail_of_dd=money_fail, n_dd_money=len(ddm_ok), carry_fail=carry_fail)
    if int(summ["k_cell"]) != k:
        detail["COUNT_MISMATCH"] = f"sizenull k_cell {summ['k_cell']} vs glue {k}"
    q = null["q_c"] if null else None
    if expo < 0.9:
        return "LESS-SIZE", detail
    if expo > 1.1:
        return "MORE-SIZE", detail
    if k >= 5 and kmat >= 5 and q is not None and q <= Q_BAR and by_base["r2"] >= 2 and by_base["r3"] >= 2:
        return "SIGNAL-BY-COUNT", detail
    if k >= 5 and kmat >= 5 and q is not None and Q_BAR < q <= Q_NOMINAL:
        return "NULL-NOMINAL", detail
    if k >= 5:
        return "COUNT-ONLY", detail
    if n_dd >= 5 and money_fail >= 4:
        return "DD-BOUGHT-WITH-MONEY", detail
    if len(ddm_ok) >= 5 and carry_fail >= 4:
        return "CARRIED-BY-FEW", detail
    if n_dd >= 5:
        return "MIXED", detail
    return "NO-DD-EFFECT", detail


def ratios_of(parts):
    """mean over the 8 parts of cell / host: dd all, dd ex, w5, and the money ex-UAI range (min - max), as one text field."""
    def mean(key):
        v = [parts[p]["cell"][key] / parts[p]["host"][key] for p in PARTS if parts[p]["host"][key]]
        return sum(v) / len(v) if v else float("nan")
    mon = [parts[p]["cell"]["money_ex_usd"] / parts[p]["host"]["money_ex_usd"] * 100 for p in PARTS if parts[p]["host"]["money_ex_usd"]]
    return f"dd_all {mean('dd_all'):.3f}; dd_ex {mean('dd_ex'):.3f}; w5 {mean('w5_ex'):.3f}; money % {min(mon):.1f} - {max(mon):.1f}"


def per_unit_of(parts, ex_per):
    """mean over the 8 parts of (dd all ratio) / (exposure ratio) and (money ratio) / (exposure ratio): the reading the LESS-SIZE / MORE-SIZE label asks for first (1 = the change a proportional size change alone would give)."""
    dd, mo = [], []
    for p, e in zip(PARTS, ex_per):
        h, c = parts[p]["host"], parts[p]["cell"]
        if e and h["dd_all"] and h["money_ex_usd"]:
            dd.append(c["dd_all"] / h["dd_all"] / e)
            mo.append(c["money_ex_usd"] / h["money_ex_usd"] / e)
    return f"dd {sum(dd) / len(dd):.3f}; money {sum(mo) / len(mo):.3f}"


def part_table(R, cell, host, parts):
    """one line per part: host and cell dd all / ex / w5, money, the three conditions (thesis rule)."""
    out = []
    for p in PARTS:
        h, c = parts[p]["host"], parts[p]["cell"]
        c1, c2, c3 = conds(h, c)["thesis"]
        out.append(dict(cell=cell, host=host, part=p, host_dd_all=h["dd_all"], cell_dd_all=c["dd_all"], host_dd_ex=h["dd_ex"], cell_dd_ex=c["dd_ex"], host_w5=h["w5_ex"], cell_w5=c["w5_ex"],
                        host_money=h["money_ex_usd"], cell_money=c["money_ex_usd"], carriers=int(c["low5"]), c1_dd_lower=int(c1), c2_money_ok=int(c2), c3_carriers_w5=int(c3)))
    return out


def report(R):
    names, levers = lever_cells(R)
    rows, detail_rows = [], []
    fam_sum, n_null = 0.0, 0
    for cell in levers:
        host = host_of(cell)
        summ = read_summary(f"{R}/counts/{cell}/size-null.csv")
        parts = read_parts_csv(f"{R}/counts/{cell}/size-null-parts.csv")
        nullp = f"{R}/null/{cell}/size-null.csv"
        null = None
        if os.path.exists(nullp):
            ns = read_summary(nullp)
            null = dict(q_c=float(ns["q_c"]), q_c1=float(ns["q_c_plus1"]), q_mat=float(ns["q_c_mat"]), n_ge=int(ns["n_draws_ge"]), draws=int(ns["draws"]), k=int(ns["k_cell"]), wall=float(ns["null_wall_s"]))
            fam_sum += null["q_c"]
            n_null += 1
        detail_rows += part_table(R, cell, host, parts)
        ex, ex_lo, ex_hi, ex_per = exposure(R, cell, host)
        lab, det = label_of(cell, host, summ, parts, ex, null)
        vs = None
        if host != "ctrl-live":
            s2 = f"{R}/counts/{cell}-vs-ctrl/size-null.csv"
            if os.path.exists(s2):
                vs = int(read_summary(s2)["k_cell"])
        flags = summ["parts_counted"]
        rows.append(dict(cell=cell, host=host, label=lab, k=det["k"], k_sizenull=int(summ["k_cell"]), k_mat=det["kmat"], k_r2=det["r2"], k_r3=det["r3"], dd_lower=det["n_dd"], money_ok=det["n_c2"], carriers_ok=det["n_c3"], ratios=ratios_of(parts), per_unit=per_unit_of(parts, ex_per),
                         money_fail_in_dd=det["money_fail_of_dd"], carry_fail=det["carry_fail"], k_vs_ctrl=("" if vs is None else vs), parts_counted=flags,
                         q_c=("" if not null else f"{null['q_c']:.5f}"), q_c_plus1=("" if not null else f"{null['q_c1']:.5f}"), q_c_mat=("" if not null else f"{null['q_mat']:.5f}"),
                         n_draws_ge=("" if not null else null["n_ge"]), draws=("" if not null else null["draws"]),
                         exposure=f"{ex:.4f}", exposure_min=f"{ex_lo:.4f}", exposure_max=f"{ex_hi:.4f}", mismatch=det.get("COUNT_MISMATCH", "")))
    os.makedirs(f"{R}/labels", exist_ok=True)
    cols = list(rows[0].keys())
    with open(f"{R}/labels/labels.csv", "w", encoding="utf-8", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=cols)
        w.writeheader()
        w.writerows(rows)
    with open(f"{R}/labels/parts.csv", "w", encoding="utf-8", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(detail_rows[0].keys()))
        w.writeheader()
        w.writerows(detail_rows)
    lines = ["| cell | label | k / 8 | k material | r2 / r3 (of 4) | dd lower / money ok / carriers+w5 ok (of 8) | k vs ctrl-live (H1) | q_c | exposure (min - max per part) | mean cell / host | per unit of exposure (dd; money) |", "|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        lines.append(f"| {r['cell']} | {r['label']} | {r['k']} | {r['k_mat']} | {r['k_r2']} / {r['k_r3']} | {r['dd_lower']} / {r['money_ok']} / {r['carriers_ok']} | {r['k_vs_ctrl']} | {r['q_c'] or 'not nulled'} | {r['exposure']} ({r['exposure_min']} - {r['exposure_max']}) | {r['ratios']} | {r['per_unit']} |")
    nominal_bar = 0.05 / len(rows)
    lines.append("")
    lines.append(f"Cells {len(rows)}; nulled {n_null}; family: Bonferroni bar 0.05 / {len(rows)} = {nominal_bar:.5f} (the protocol bar {Q_BAR}); sum of q_c over the nulled cells {fam_sum:.5f}; cells with k >= 5: {sum(1 for r in rows if r['k'] >= 5)}; sizenull-vs-glue count mismatches: {sum(1 for r in rows if r['mismatch'])}.")
    open(f"{R}/labels/labels.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines))


def multipliers(R):
    """prereg § 10 item 4: multiplier range per coin of every -natrsz cell and part, named when above 5 or below 0.2 (size-coin.tsv; coin ids -> symbols)."""
    out = []
    for part in PARTS:
        fills = read_fills(f"/data/tk1125/wickwalk/in/fills-{part}.tsv")
        with open(f"{R}/out/{part}/size-coin.tsv", encoding="utf-8") as fh:
            for r in csv.DictReader(fh, delimiter="\t"):
                if r["cell"].endswith("-natrsz") and float(r["fills"]) > 0:
                    lo, hi = float(r["min_size"]), float(r["max_size"])
                    if hi > 5 or lo < 0.2:
                        out.append((part, r["cell"], fills.get(int(float(r["coin"])), ("?",))[0], lo, hi, float(r["mean_size"])))
    print(f"multipliers: {len(out)} (part, cell, coin) rows with a multiplier above 5 or below 0.2")
    for o in out:
        print("  ", *o)
    return out


if __name__ == "__main__":
    cmd, R = sys.argv[1], sys.argv[2]
    {"marks": marks, "report": report, "multipliers": multipliers}[cmd](R)
