#!/usr/bin/env python3
"""TK-1053 reader of the 35 engine cells (protocol v2, PS prereg): per cell and reading (A = label of record, B = leverage row, A-pre for the P cells) the monthly table, the robustness block, the profile bars P1-P8,
the money-axis label M (section 10), paired intervals, the nulls (N3t-S engine draws for H1 / H2, the affected-Δ null for H3 / C1), the per-touch contrast K - T, the vessel lines by far kind with n.
Everything «seen only»: 16 months 2025-08-01 .. 2026-11-13, % of the deposit, position = deposit, no leverage (readings B and the equal-risk line are leverage rows), $ = pp x 5 on $500, VIP 3, 4 ms.

  srv: PYTHONPATH=/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python read53.py <run root with <window>/<cell>> <out dir (xe53.csv, res_n3t_*.json)> <report dir>
"""
import csv
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

import lib as L
import lib53 as Z
import read45 as RD

RD.N_ALL = 134
BASE = "x_e25_cn"
M = 16.0
MON = {"2025": 5.0, "2026": 11.0, "pooled": 16.0}
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 11, 13)
NDAY = (D1 - D0).days + 1
CAP = Z.CAP
QUARTERS = [("Q3-25 (Aug-Sep)", "2025-08", "2025-09"), ("Q4-25", "2025-10", "2025-12"), ("Q1-26", "2026-01", "2026-03"), ("Q2-26", "2026-04", "2026-06"), ("Q3-26", "2026-07", "2026-09"), ("Q4-26 (Oct-Nov 13)", "2026-10", "2026-11")]
HEADS = {"H1": "s10k6", "H2": "k10n30", "H3": "p10k6"}
SHARES, KS, NS = (10, 20, 33), (4, 5, 6, 8), (20, 25, 30, 40)
G = {}


def registry():
    c = {}
    for s in SHARES:
        c[f"h0_{s}"] = dict(fam="H0", fp=s)
        for k in KS:
            c[f"s{s}k{k}"] = dict(fam="S", fp=s, k=k)
        for n in NS:
            c[f"k{s}n{n}"] = dict(fam="K", fp=s, n=n)
    for n in NS:
        c[f"t10n{n}"] = dict(fam="T", fp=10, n=n)
    c["c1"] = dict(fam="C", fp=10)
    c["c2"] = dict(fam="C", fp=10)
    c["p10k6"] = dict(fam="P", fp=10)
    c["p10h0"] = dict(fam="P", fp=10)
    return c


def comparators(nm, reg):
    f, s = reg[nm]["fam"], reg[nm]["fp"]
    if f == "H0":
        return []
    if nm == "s10k6":
        return ["h0_10", "c1", "c2"]
    if nm == "k10n30":
        return ["h0_10", "t10n30"]
    if nm == "p10k6":
        return ["h0_10", "p10h0"]
    if f == "K" and s == 10:
        return [f"h0_{s}", f"t10n{reg[nm]['n']}"]
    return [f"h0_{s}"]


# ---------------------------------------------------------------- metrics (definitions of tk1036/robust36.py, reused as functions)
def day_idx(ms):
    return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date() - D0).days


def daily(rr):
    a = np.zeros(NDAY)
    for r in rr:
        i = day_idx(r["ext"])
        if 0 <= i < NDAY:
            a[i] += r["pnl"] / 25.0
    return a


def rehigh_and_dd(d):
    eq = np.cumsum(d)
    hi, last, gap = 0.0, -1, 0
    for i, v in enumerate(eq):
        if v > hi + 1e-12:
            gap, hi, last = max(gap, i - last), v, i
    gap = max(gap, NDAY - 1 - last)
    peak, pk_i, dd, dd_pk, dd_tr = 0.0, -1, 0.0, -1, -1
    for i, v in enumerate(eq):
        if v > peak + 1e-12:
            peak, pk_i = v, i
        if peak - v > dd + 1e-12:
            dd, dd_pk, dd_tr = peak - v, pk_i, i
    rec = None
    pv = eq[dd_pk] if dd_pk >= 0 else 0.0
    for j in range(dd_tr + 1, NDAY):
        if eq[j] >= pv - 1e-12:
            rec = j - dd_tr
            break
    return gap, dd, dd_tr - dd_pk, rec


def monthly(rr, months):
    out = {}
    for m in months:
        x = sorted((r for r in rr if r["mo"] == m), key=lambda r: r["ext"])
        cum = peak = dd = 0.0
        for r in x:
            cum += r["pnl"] / 25.0
            peak = max(peak, cum)
            dd = max(dd, peak - cum)
        st = [r for r in x if r["kind"] == "stop"]
        mi = [r for r in x if r["kind"] != "stop" and r["pnl"] <= 0]
        out[m] = dict(pnl=sum(r["pnl"] for r in x) / 25.0, n=len(x), wr=100.0 * sum(1 for r in x if r["pnl"] > 0) / len(x) if x else float("nan"), stops=len(st), stops_d=sum(r["pnl"] for r in st) / 5.0,
                      minus=len(mi), minus_d=sum(r["pnl"] for r in mi) / 5.0, dd=dd)
    return out


def paired_month(c, b, months):
    cs, bs = {L.skey(r): r for r in c}, {L.skey(r): r for r in b}
    d = {m: 0.0 for m in months}
    for k in set(cs) | set(bs):
        r0 = bs.get(k) or cs.get(k)
        d[r0["mo"]] += ((cs[k]["pnl"] if k in cs else 0.0) - (bs[k]["pnl"] if k in bs else 0.0)) / 25.0
    return d


def block(rr, base_mon, months, mon, dm):
    v = [mon[m]["pnl"] for m in months]
    r3 = [sum(v[i:i + 3]) for i in range(len(v) - 2)]
    i3 = int(np.argmin(r3))
    gap, dd, dd_len, rec = rehigh_and_dd(daily(rr))
    srt = sorted(rr, key=lambda r: -r["pnl"])
    coin = {}
    for r in rr:
        coin[r["sym"]] = coin.get(r["sym"], 0.0) + r["pnl"]
    top5c = sorted(coin, key=lambda s: -coin[s])[:5]
    tot = sum(r["pnl"] for r in rr)
    sv = sorted(v, reverse=True)
    sd = float(np.std(v, ddof=1))
    qd = [sum(dm[m] for m in months if a <= m <= z) for _, a, z in QUARTERS]
    return dict(v=v, tot=tot / 25.0 / M, nonneg=sum(1 for x in v if x >= 0), beat=sum(1 for m in months if mon[m]["pnl"] > base_mon[m]["pnl"]), worst=min(v), worst_m=months[v.index(min(v))],
                w3=r3[i3], w3_m=f"{months[i3]}..{months[i3 + 2]}", gap=gap, dd=dd, dd_len=dd_len, rec=rec, mean=float(np.mean(v)), sd=sd, sh=float(np.mean(v) / sd * np.sqrt(12)) if sd > 0 else float("nan"),
                no5=(tot - sum(r["pnl"] for r in srt[:5])) / 25.0 / M, no10=(tot - sum(r["pnl"] for r in srt[:10])) / 25.0 / M, no5c=(tot - sum(coin[s] for s in top5c)) / 25.0 / M, top5c=top5c,
                own1=(sum(v) - sum(sv[:1])) / (M - 1), own2=(sum(v) - sum(sv[:2])) / (M - 2), own3=(sum(v) - sum(sv[:3])) / (M - 3), qd=qd, q_pos=sum(1 for x in qd if x > 0), n=len(rr),
                wr=100.0 * sum(1 for r in rr if r["pnl"] > 0) / max(1, len(rr)), stops=sum(1 for r in rr if r["kind"] == "stop"), stops_d=sum(r["pnl"] for r in rr if r["kind"] == "stop") / 5.0,
                minus=sum(1 for r in rr if r["kind"] != "stop" and r["pnl"] <= 0), minus_d=sum(r["pnl"] for r in rr if r["kind"] != "stop" and r["pnl"] <= 0) / 5.0, daily_sd=float(np.std(daily(rr))),
                nw=sum(1 for r in rr if r["pnl"] > 0), aw=(sum(r["pnl"] for r in rr if r["pnl"] > 0) / 5.0 / max(1, sum(1 for r in rr if r["pnl"] > 0))),
                nl=sum(1 for r in rr if r["pnl"] <= 0), al=(sum(r["pnl"] for r in rr if r["pnl"] <= 0) / 5.0 / max(1, sum(1 for r in rr if r["pnl"] <= 0))))


def bars(b):
    """profile P1..P8 against the base's measured values (set in the protocol before the run): returns (count, list of failed bar names)."""
    ok = {"P1 Sharpe >= 3.12": b["sh"] >= 3.12, "P2 перехай <= 61": b["gap"] <= 61, "P3 DD <= 12.0": b["dd"] <= 12.0, "P4 worst month >= -4.2": b["worst"] >= -4.2,
          "P5 months>=0 >= 12 and beat >= 9": b["nonneg"] >= 12 and b["beat"] >= 9, "P6 own-best-2 cut >= 2.26": b["own2"] >= 2.26, "P7 quarters > 0 >= 5 of 6": b["q_pos"] >= 5,
          "P8 no top5 coins >= 2.19 and no top10 >= 1.66": b["no5c"] >= 2.19 and b["no10"] >= 1.66}
    return sum(ok.values()), [k for k, v in ok.items() if not v]


# ---------------------------------------------------------------- nulls
def load_null(d):
    ys = {"A": {"2025": [], "2026": []}, "B": {"2025": [], "2026": []}, "pt": {"2025": [], "2026": [], "all": []}}
    n = 0
    for p in sorted(glob.glob(f"{d}/res_n3t_*.json")):
        for nm, v in json.load(open(p)).items():
            n += 1
            ys["A"]["2025"].append(v[0]); ys["A"]["2026"].append(v[1]); ys["B"]["2025"].append(v[2]); ys["B"]["2026"].append(v[3])
            ys["pt"]["2025"].append(v[4]); ys["pt"]["2026"].append(v[5]); ys["pt"]["all"].append(v[6])
    return ys, n


def aff_null(cell_all, ctrl_all, base_fc, nd=400, seed=0):
    """affected-Δ null (RULEBOOK section 3): affected = base first-come setups whose outcome differs between the cell and its H0 control; Δ_aff = sum (cell - control) over them (pp a month per year);
    null = nd draws of the same count of distinct setups per entry month from the month's base first-come pool, the same Δ over them. Returns (aff by year, null {year: draws}, count by year)."""
    cm, hm = {L.skey(r): r for r in cell_all}, {L.skey(r): r for r in ctrl_all}
    ks = [L.skey(r) for r in base_fc]
    mo = {L.skey(r): r["mo"] for r in base_fc}
    per = {L.skey(r): r["period"] for r in base_fc}
    d = {k: ((cm[k]["pnl"] if k in cm else 0.0) - (hm[k]["pnl"] if k in hm else 0.0)) / 25.0 for k in ks}
    aff = [k for k in ks if abs(d[k]) > 1e-9]
    pool_m, cnt_m = {}, {}
    for k in ks:
        pool_m.setdefault(mo[k], []).append(k)
    for k in aff:
        cnt_m[mo[k]] = cnt_m.get(mo[k], 0) + 1
    rng = np.random.default_rng(seed)
    out = {"2025": [], "2026": []}
    for _ in range(nd):
        s = {"2025": 0.0, "2026": 0.0}
        for m, c in cnt_m.items():
            idx = rng.choice(len(pool_m[m]), size=min(c, len(pool_m[m])), replace=False)
            y = "2025" if m < "2026" else "2026"
            s[y] += sum(d[pool_m[m][i]] for i in idx)
        for y in s:
            out[y].append(s[y] / MON[y])
    ya = {y: sum(d[k] for k in aff if per[k] == y) / MON[y] for y in ("2025", "2026")}
    return ya, out, {y: sum(1 for k in aff if per[k] == y) for y in ("2025", "2026")}


def pct(a, q):
    return float(np.percentile(a, q))


def boot_mean(vals_by_day, nd=4000, seed=7):
    """90 % interval of a per-touch mean by 7-day-block bootstrap over entry days: vals_by_day = {day index: [values]}."""
    s = np.zeros(NDAY)
    c = np.zeros(NDAY)
    for d, v in vals_by_day.items():
        if 0 <= d < NDAY:
            s[d] += sum(v)
            c[d] += len(v)
    rng = np.random.default_rng(seed)
    k = -(-NDAY // 7)
    st = rng.integers(0, NDAY - 7 + 1, (nd, k))
    idx = (st[:, :, None] + np.arange(7)[None, None, :]).reshape(nd, -1)[:, :NDAY]
    ss, cc = s[idx].sum(1), c[idx].sum(1)
    ok = cc > 0
    m = ss[ok] / cc[ok]
    return pct(m, 5), pct(m, 95)


# ---------------------------------------------------------------- the far kind of a merged row
def far_kind(c, b, nm, xe):
    if c["kind"] == "stop":
        return "base stop (no far effect)" if (b is not None and b["kind"] == "stop" and c["ext"] <= b["ext"] + 1000) else "far stop"
    if c["ext"] - c["ent"] >= CAP - 90_000:
        return "far cap"
    if b is not None and c["ext"] <= b["ext"] + 1000:
        return "no far effect"
    if nm in ("p10k6", "p10h0"):
        t41, t42 = xe.get((41, c["sym"], c["sig"])), xe.get((42, c["sym"], c["sig"]))
        if nm == "p10h0" or (t41 is not None and t41 == t42):
            return "far pre-empted"
    return "far take"


def main(root, outd, rep):
    os.makedirs(rep, exist_ok=True)
    reg = registry()
    base_all = Z.all_rows(root, BASE)
    base = Z.reading_a(base_all)
    months = sorted({r["mo"] for r in base})
    assert len(months) == 16 and all(r["day"] <= "2026-11-13" for r in base)
    bmon = monthly(base, months)
    xe = {}
    for r in csv.DictReader(open(f"{outd}/xe53.csv")):
        if int(r["cell"]) in (41, 42):
            xe[(int(r["cell"]), r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
    touched = {tuple(x) for x in json.load(open(f"{outd}/touched_keys.json"))}
    bfc_map = {(r["sym"], r["sig"]): r for r in base if r["fc"]}
    G["bfc"], G["xe"] = bfc_map, xe
    nullv, nnull = load_null(outd)
    bb = block(base, bmon, months, bmon, {m: 0.0 for m in months})
    bb["beat"], bb["q_pos"] = None, None
    rd, R_ = {}, {}
    for nm in reg:
        al = Z.all_rows(root, nm)
        if reg[nm]["fam"] == "P":
            a, lost, ov = Z.reading_apre(al, base_all)
            strict = Z.reading_a(al)
            rd[nm] = dict(all=al, A=a, B=None, lost=len(lost), ov=ov, strict_n=len(strict))
        else:
            rd[nm] = dict(all=al, A=Z.reading_a(al), B=Z.reading_b(al, base_all), lost=None, ov=None, strict_n=None)
    # per cell reads
    for nm in reg:
        R_[nm] = {}
        for rdg in ("A", "B"):
            rr = rd[nm][rdg]
            if rr is None:
                continue
            res = RD.cell_read(nm, rr, base, "long", {}, None, None)
            mon = monthly(rr, months)
            dm = paired_month(rr, base, months)
            b = block(rr, bmon, months, mon, dm)
            cnt, fails = bars(b)
            kinds = {}
            for r in rr:
                kk = far_kind(r, bfc_map.get((r["sym"], r["sig"])), nm, xe)
                o = kinds.setdefault(kk, {"n": 0, "d": 0.0, "n25": 0, "n26": 0})
                bb_ = bfc_map.get((r["sym"], r["sig"]))
                o["n"] += 1
                o["d"] += (r["pnl"] - (bb_["pnl"] if bb_ else 0.0)) / 5.0
                o["n25" if r["period"] == "2025" else "n26"] += 1
            R_[nm][rdg] = dict(res=res, mon=mon, dm=dm, b=b, bars=(cnt, fails), kinds=kinds)
    # holm over the family p of reading A
    names = list(reg)
    hp = RD.holm([R_[n]["A"]["res"]["pooled"]["p_boot"] for n in names])
    for n, h in zip(names, hp):
        R_[n]["A"]["holm"] = h
    # nulls for the headlines
    affn = {}
    for nm in ("s10k6", "k10n30", "p10k6", "c1", "c2"):
        ctrl = "p10h0" if nm == "p10k6" else "h0_10"
        affn[nm] = aff_null(rd[nm]["all"], rd[ctrl]["all"], [r for r in base if r["fc"]], 400, 1053 + len(nm))
    # labels (section 10)
    def take_n(nm, rdg):
        k = R_[nm][rdg]["kinds"]
        t = {y: sum(v[f"n{y[2:]}"] for kk, v in k.items() if kk == "far take") for y in ("2025", "2026")}
        return t

    def label(nm, rdg):
        r = R_[nm][rdg]["res"]
        P, pl = r["paired"], r["pooled"]
        fam = reg[nm]["fam"]
        if fam == "H0":
            return "control (structure price at the share), no label", ""
        tn = take_n(nm, rdg) if fam in ("S", "K", "T", "C", "P") else None
        rate = {y: tn[y] * 12.0 / MON[y] for y in ("2025", "2026")}
        ratep = (tn["2025"] + tn["2026"]) * 12.0 / MON["pooled"]
        why = f"take-fired far parts {tn['2025']} · {tn['2026']} (rate a year pooled {ratep:.1f} · 2025 {rate['2025']:.1f} · 2026 {rate['2026']:.1f}); affected setups {pl['aff']} (rate {pl['aff_rate']:.0f})"
        if nm != "p10h0" and (ratep < 20 or any(rate[y] < 20 for y in rate)):
            return "мало сделок", why
        comps = comparators(nm, reg)
        beaten = bool(comps) and all(all(P[p]["d"] > R_[c][rdg]["res"]["paired"][p]["d"] for p in L.PER) for c in comps if rdg in R_[c])
        pos = all(P[p]["d"] > 0 for p in L.PER)
        nl = None
        if rdg == "A" and nm in ("s10k6", "k10n30"):
            nl = {y: (pct(nullv["A"][y], 50), pct(nullv["A"][y], 95)) for y in ("2025", "2026")} if nnull >= 1 else None
        elif rdg == "A" and nm in affn:
            nl = {y: (pct(affn[nm][1][y], 50), pct(affn[nm][1][y], 95)) for y in ("2025", "2026")}
        elif rdg == "B" and nm in ("s10k6", "k10n30") and nnull >= 1:
            nl = {y: (pct(nullv["B"][y], 50), pct(nullv["B"][y], 95)) for y in ("2025", "2026")}
        dv = {y: P[y]["d"] for y in ("2025", "2026")}
        if nm in ("s10k6", "k10n30") and nnull < 400 and pos and beaten:
            return "нулевая неполная (lead)", why
        if nl is None:
            if pos and beaten:
                return "lead — null not evaluated", why
            if pos:
                return "плюс, не отличим от волатильности", why + "; comparator not beaten"
        else:
            hi_one = (dv["2025"] > nl["2025"][1] and dv["2026"] > nl["2026"][0]) or (dv["2026"] > nl["2026"][1] and dv["2025"] > nl["2025"][0])
            if pos and hi_one and beaten:
                return "candidate", why
            if pos and not beaten:
                return "плюс, не отличим от волатильности", why + "; comparator not beaten"
        if all(P[p]["d"] < 0 for p in L.PER) and pl["hi"] < 0:
            return "no money at this definition", why
        if nl is not None and all(dv[y] <= nl[y][0] for y in dv):
            return "no money at this definition", why + "; Δ <= null p50 in both years"
        if (P["2025"]["d"] > 0) != (P["2026"]["d"] > 0):
            return "unclear (year split)", why
        return f"unclear (sees >= {(pl['hi'] - pl['lo']) / 2 * 2.8 / 1.645:.2f} pp a month)", why

    for nm in names:
        for rdg in R_[nm]:
            R_[nm][rdg]["label"] = label(nm, rdg)
    json.dump(dict(base=bb, cells={n: {g: dict(label=R_[n][g]["label"], bars=R_[n][g]["bars"], b={k: v for k, v in R_[n][g]["b"].items() if k != "qd"}, qd=R_[n][g]["b"]["qd"],
                                              paired=R_[n][g]["res"]["paired"], pooled=R_[n][g]["res"]["pooled"], kinds=R_[n][g]["kinds"]) for g in R_[n]} for n in names}),
              open(f"{rep}/read53.json", "w"), indent=1, default=float)
    write_reports(rep, reg, names, R_, rd, base, bb, bmon, months, nullv, nnull, affn, base_all, touched, root)


f2 = lambda x, w=2: f"{x:+.{w}f}"      # noqa: E731


def write_reports(rep, reg, names, R_, rd, base, bb, bmon, months, nullv, nnull, affn, base_all, touched, root):
    # ---- grids
    for rdg, ttl in (("A", "reading A = one place, whole deposit, no leverage (label of record; the P cells = A-pre, base's 615 keys)"), ("B", "reading B = a LEVERAGE row (the place released at the base exit, gross <= 1 + 3 x fp / 100); information only")):
        L_ = [f"# TK-1053 grid, {ttl} — seen only, 16 months 2025-08..2026-11-13, % of the deposit, $ on $500 = pp x 5, VIP 3, 4 ms; Δ = cell − base `x_e25_cn` (paired, 90 % 7-day-block interval)\n",
              f"Base: перехай {bb['gap']} days · DD {bb['dd']:.1f} % · WR {bb['wr']:.0f} % · Sharpe {bb['sh']:.2f} · worst month {bb['worst']:+.1f} · months >= 0 {bb['nonneg']} · {bb['tot']:+.2f} pp a month · n {bb['n']} · stops {bb['stops']} · {bb['stops_d']:+.0f} $ · small minuses {bb['minus']} · {bb['minus_d']:+.0f} $ · avg win {bb['aw']:+.1f} $ ({bb['nw']}) / avg loss {bb['al']:+.1f} $ ({bb['nl']}) · own-best-2 cut {bb['own2']:+.2f} · no top 5 coins {bb['no5c']:+.2f} · no top 10 trades {bb['no10']:+.2f}.\n",
              "| cell | label (M · profile) | Δ 2025 / 2026 | Δ pooled [90 %] | pp a month | перехай | DD % | WR % | Sharpe | worst month | months ≥ 0 · beat | n | stops n · $ | small minuses n · $ | avg win $ (n) / avg loss $ (n) | max stops in a row | far take n | profile fails | Holm | DSR |",
              "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
        for nm in names:
            if rdg not in R_[nm]:
                continue
            x = R_[nm][rdg]
            b, P, pl = x["b"], x["res"]["paired"], x["res"]["pooled"]
            ds = x["res"]["extra"]["dsr"]
            tk = x["kinds"].get("far take", {}).get("n", 0)
            L_.append(f"| {nm} | {x['label'][0]} (seen only) · {x['bars'][0]} / 8 | {f2(P['2025']['d'])} / {f2(P['2026']['d'])} | {f2(pl['d'])} [{f2(pl['lo'])}; {f2(pl['hi'])}] | {b['tot']:+.2f} | {b['gap']} | {b['dd']:.1f} | {b['wr']:.0f} | {b['sh']:.2f} | "
                      f"{b['worst']:+.1f} | {b['nonneg']} · {b['beat']} | {b['n']} | {b['stops']} · {b['stops_d']:+.0f} | {b['minus']} · {b['minus_d']:+.0f} | {b['aw']:+.1f} ({b['nw']}) / {b['al']:+.1f} ({b['nl']}) | {x['res']['extra']['mstop_all']} | {tk} | {'; '.join(s.split(' ')[0] for s in x['bars'][1]) or '—'} | "
                      f"{x.get('holm', float('nan')):.2f} | {(format(ds['N51']['dsr'], '.2f') if ds else '—')} |")
        open(f"{rep}/grid_{rdg}.md", "w").write("\n".join(L_) + "\n")
    # ---- headline monthly tables + robustness
    heads = [("H1", "s10k6"), ("H2", "k10n30"), ("H3", "p10k6"), ("C1", "c1"), ("C2", "c2"), ("H0@10", "h0_10")]
    L_ = ["# TK-1053 monthly tables, reading A (label of record), by ENTRY month: P&L % of the deposit · Δ vs base · WR · n · far stops n · merged stops n · $ · small minuses n · $ · max DD in the month % (position = deposit, no leverage; $ = pp × 5)\n"]
    for lab, nm in heads:
        x = R_[nm]["A"]
        L_ += [f"\n## {lab} `{nm}`: {x['label'][0]} (seen only) · profile {x['bars'][0]} / 8\n", "| month | base P&L % | cell P&L % | Δ | WR % | n | far stops n | merged stops n · $ | small minuses n · $ | max DD in month % |", "|---|---|---|---|---|---|---|---|---|---|"]
        fs = {}
        for r in rd[nm]["A"]:
            if far_kind(r, G["bfc"].get((r["sym"], r["sig"])), nm, G["xe"]) == "far stop":
                fs[r["mo"]] = fs.get(r["mo"], 0) + 1
        for m in months:
            c = x["mon"][m]
            L_.append(f"| {m} | {bmon[m]['pnl']:+.1f} | {c['pnl']:+.1f} | {x['dm'][m]:+.2f} | {c['wr']:.0f} | {c['n']} | {fs.get(m, 0)} | {c['stops']} · {c['stops_d']:+.0f} | {c['minus']} · {c['minus_d']:+.0f} | {c['dd']:.1f} |")
        b = x["b"]
        L_.append(f"| all 16 | {bb['tot']:+.2f} pp a month | {b['tot']:+.2f} | {x['res']['pooled']['d']:+.2f} | {b['wr']:.0f} | {b['n']} | {sum(fs.values())} | {b['stops']} · {b['stops_d']:+.0f} | {b['minus']} · {b['minus_d']:+.0f} | {b['dd']:.1f} (daily) |")
    L_.append("\n# Monthly P&L % of the leverage row (reading B), H1 and H2: " + "\n")
    L_ += ["| month | base | H1 B | H2 B |", "|---|---|---|---|"]
    for m in months:
        L_.append(f"| {m} | {bmon[m]['pnl']:+.1f} | {R_['s10k6']['B']['mon'][m]['pnl']:+.1f} | {R_['k10n30']['B']['mon'][m]['pnl']:+.1f} |")
    open(f"{rep}/monthly_heads.md", "w").write("\n".join(L_) + "\n")
    L_ = ["# TK-1053 robustness block (measured; reading A unless marked B = leverage row; seen only; pp a month over 16 months)\n"]
    cols = [(lab, nm, "A") for lab, nm in heads] + [("H1 B", "s10k6", "B"), ("H2 B", "k10n30", "B")]
    L_.append("| measure | base | " + " | ".join(f"{lab} `{nm}`" for lab, nm, _ in cols) + " |")
    L_.append("|---|---|" + "---|" * len(cols))
    defs = [("pp a month", lambda b: f"{b['tot']:+.2f}"), ("перехай days (first number)", lambda b: str(b["gap"])), ("max DD % (daily, exit day)", lambda b: f"{b['dd']:.1f}"), ("DD length days · recovery days", lambda b: f"{b['dd_len']} · {b['rec']}"),
            ("WR %", lambda b: f"{b['wr']:.0f}"), ("monthly Sharpe", lambda b: f"{b['sh']:.2f}"), ("monthly mean / std", lambda b: f"{b['mean']:+.2f} / {b['sd']:.2f}"), ("months ≥ 0 of 16", lambda b: str(b["nonneg"])),
            ("months beating the base", lambda b: "—" if b["beat"] is None else str(b["beat"])), ("worst month", lambda b: f"{b['worst']:+.1f} ({b['worst_m']})"), ("worst 3-month window", lambda b: f"{b['w3']:+.1f} ({b['w3_m']})"),
            ("mean a month without own best 1 / 2 / 3 months (÷ 15 / 14 / 13; the base's +2.66 / +2.26 / +1.87)", lambda b: f"{b['own1']:+.2f} / {b['own2']:+.2f} / {b['own3']:+.2f}"), ("without top 5 / top 10 trades", lambda b: f"{b['no5']:+.2f} / {b['no10']:+.2f}"),
            ("without top 5 coins", lambda b: f"{b['no5c']:+.2f}"), ("top 5 coins", lambda b: ", ".join(b["top5c"])), ("n · stops n · $ · small minuses n · $", lambda b: f"{b['n']} · {b['stops']} · {b['stops_d']:+.0f} · {b['minus']} · {b['minus_d']:+.0f}")]
    for nm_, f in defs:
        L_.append(f"| {nm_} | {f(bb)} | " + " | ".join(f(R_[nm]['A' if g == 'A' else 'B']['b']) for _, nm, g in cols) + " |")
    L_.append("\n## Equal-risk side line (LEVERAGE rows, never the headline): the cell scaled to the base's daily SD and to the base's max DD (factor > 1 = leverage); pp a month\n")
    L_ += ["| cell | pp a month | scaled to the base's daily SD: factor · pp | scaled to the base's max DD: factor · pp |", "|---|---|---|---|"]
    for lab, nm, g in cols:
        b = R_[nm][g]["b"]
        fs, fd = bb["daily_sd"] / b["daily_sd"], bb["dd"] / b["dd"]
        L_.append(f"| {lab} `{nm}` | {b['tot']:+.2f} | {fs:.2f} · {b['tot'] * fs:+.2f} | {fd:.2f} · {b['tot'] * fd:+.2f} |")
    L_.append("\n## Each quarter: Δ vs base (pp of the deposit summed over the quarter's entry months; the quarters Q3-25 and Q4-26 are partial)\n")
    L_.append("| quarter | " + " | ".join(f"{lab}" for lab, _, _ in cols) + " |")
    L_.append("|---|" + "---|" * len(cols))
    for qi, (qn, _a, _z) in enumerate(QUARTERS):
        L_.append(f"| {qn} | " + " | ".join(f"{R_[nm][g]['b']['qd'][qi]:+.1f}" for _, nm, g in cols) + " |")
    L_.append("\n## Profile bars P1–P8 (reading A; thresholds fixed in the protocol: Sharpe ≥ 3.12; перехай ≤ 61; DD ≤ 12.0 (strict 10.0); worst month ≥ −4.2; months ≥ 0 ≥ 12 and beat ≥ 9; own-best-2 cut ≥ +2.26; Δ > 0 in ≥ 5 of 6 quarters; no top 5 coins ≥ +2.19 and no top 10 trades ≥ +1.66)\n")
    L_.append("| cell | held | failed |\n|---|---|---|")
    for nm in names:
        c, fl = R_[nm]["A"]["bars"]
        L_.append(f"| {nm} | {c} / 8 | {'; '.join(fl) or '—'} |")
    open(f"{rep}/robustness.md", "w").write("\n".join(L_) + "\n")
    # ---- nulls, per-touch, K - T
    L_ = ["# TK-1053 nulls and per-touch contrasts (seen only)\n", f"## N3t-S, H1 = s10k6 (engine draws: {nnull}; the label of the null: {'complete 400' if nnull >= 400 else 'нулевая неполная'})\n"]
    if nnull:
        L_ += ["| statistic | 2025 p5 / p50 / p95 | 2026 p5 / p50 / p95 | H1 cell 2025 / 2026 |", "|---|---|---|---|"]
        h1 = R_["s10k6"]
        for ttl, key in (("Δ pp a month, reading A", "A"), ("Δ pp a month, reading B (leverage row)", "B")):
            rdg = key
            L_.append(f"| {ttl} | " + " / ".join(f"{pct(nullv[key]['2025'], q):+.2f}" for q in (5, 50, 95)) + " | " + " / ".join(f"{pct(nullv[key]['2026'], q):+.2f}" for q in (5, 50, 95)) + f" | {h1[rdg]['res']['paired']['2025']['d']:+.2f} / {h1[rdg]['res']['paired']['2026']['d']:+.2f} |")
        al = rd["s10k6"]["all"]
        pt = Z.per_touch(al, base_all, touched, 10)
        L_.append("| per-touch mean net (cell − base), bps of far notional | " + " / ".join(f"{pct(nullv['pt']['2025'], q):+.0f}" for q in (5, 50, 95)) + " | " + " / ".join(f"{pct(nullv['pt']['2026'], q):+.0f}" for q in (5, 50, 95)) +
                  f" | {np.mean(pt['2025']) if pt['2025'] else float('nan'):+.0f} (n {len(pt['2025'])}) / {np.mean(pt['2026']) if pt['2026'] else float('nan'):+.0f} (n {len(pt['2026'])}) |")
        allpt = pt["2025"] + pt["2026"]
        L_.append(f"\nPer-touch pooled: H1 {np.mean(allpt):+.0f} bps (n {len(allpt)}); null pooled p5 / p50 / p95 {pct(nullv['pt']['all'], 5):+.0f} / {pct(nullv['pt']['all'], 50):+.0f} / {pct(nullv['pt']['all'], 95):+.0f}; share of draws >= H1: {float((np.asarray(nullv['pt']['all']) >= np.mean(allpt)).mean()):.3f}.")
    L_.append("\n## Affected-Δ null (400 same-count month-stratified draws of base first-come setups; Δ over setups whose outcome differs from the H0 control of the same structure; pp a month)\n")
    L_ += ["| cell (control) | affected n 2025 · 2026 | Δ_aff 2025 / 2026 | null 2025 p5 / p50 / p95 | null 2026 p5 / p50 / p95 |", "|---|---|---|---|---|"]
    for nm, (ya, nd, cnt) in affn.items():
        L_.append(f"| {nm} ({'p10h0' if nm == 'p10k6' else 'h0_10'}) | {cnt['2025']} · {cnt['2026']} | {ya['2025']:+.2f} / {ya['2026']:+.2f} | " + " / ".join(f"{pct(nd['2025'], q):+.2f}" for q in (5, 50, 95)) + " | " + " / ".join(f"{pct(nd['2026'], q):+.2f}" for q in (5, 50, 95)) + " |")
    L_.append("\n## Exit-type contrast K − T per touch (same NATR level, same share 10): paired difference of the trade net on the same key, bps of far notional; touches = base first-come setups with a market-twin row at the level and a row in both cells\n")
    L_ += ["| N | touches n (2025 · 2026) | mean K − T bps | 90 % interval (7-day blocks) | 2025 mean | 2026 mean | K per-touch vs base | T per-touch vs base |", "|---|---|---|---|---|---|---|---|"]
    bfc = {(r["sym"], r["sig"]): r for r in base if r["fc"]}
    for n in NS:
        k_, t_ = {(r["sym"], r["sig"]): r for r in rd[f"k10n{n}"]["all"]}, {(r["sym"], r["sig"]): r for r in rd[f"t10n{n}"]["all"]}
        tx_rows = {(r["sym"], r["sig"]) for r in rd[f"t10n{n}"]["all"] if r["kind"] == "tx" and bfc.get((r["sym"], r["sig"])) is not None and r["ext"] > bfc[(r["sym"], r["sig"])]["ext"] + 1000 and r["ext"] - r["ent"] < CAP - 90_000}
        dd, byd, y = [], {}, {"2025": [], "2026": []}
        for k in tx_rows:
            if k in k_ and k in t_ and k in bfc:
                v = (k_[k]["pnl"] - t_[k]["pnl"]) / 25.0 / 0.10 * 100.0
                dd.append(v)
                y[k_[k]["period"]].append(v)
                byd.setdefault(day_idx(k_[k]["ent"]), []).append(v)
        kb = [(k_[k]["pnl"] - bfc[k]["pnl"]) / 25.0 / 0.10 * 100.0 for k in tx_rows if k in k_ and k in bfc]
        tb = [(t_[k]["pnl"] - bfc[k]["pnl"]) / 25.0 / 0.10 * 100.0 for k in tx_rows if k in t_ and k in bfc]
        lo, hi = boot_mean(byd) if dd else (float("nan"), float("nan"))
        L_.append(f"| {n} | {len(dd)} ({len(y['2025'])} · {len(y['2026'])}) | {np.mean(dd) if dd else float('nan'):+.1f} | [{lo:+.1f}; {hi:+.1f}] | {np.mean(y['2025']) if y['2025'] else float('nan'):+.1f} | {np.mean(y['2026']) if y['2026'] else float('nan'):+.1f} | "
                  f"{np.mean(kb) if kb else float('nan'):+.1f} | {np.mean(tb) if tb else float('nan'):+.1f} |")
    open(f"{rep}/nulls_pertouch.md", "w").write("\n".join(L_) + "\n")
    # ---- vessel lines by far kind, A-pre overlap, neighbourhood
    L_ = ["# TK-1053 vessel lines by far kind (reading A; n · Σ paired net cell − base in $ on $500; classified by exit time and kind against the base row of the same key; a model split of merged rows) and neighbourhood\n"]
    order = ["far take", "far pre-empted", "far stop", "far cap", "no far effect", "base stop (no far effect)"]
    L_ += ["| cell | " + " | ".join(order) + " | lost / displaced vs base n · base net $ |", "|---|" + "---|" * (len(order) + 1)]
    for nm in names:
        k = R_[nm]["A"]["kinds"]
        have = {(r["sym"], r["sig"]) for r in rd[nm]["A"]}
        lostr = [r for r in base if r["fc"] and (r["sym"], r["sig"]) not in have]
        L_.append(f"| {nm} | " + " | ".join(f"{k.get(o, {}).get('n', 0)} · {k.get(o, {}).get('d', 0.0):+.0f}" for o in order) + f" | {len(lostr)} · {sum(r['pnl'] for r in lostr) / 5.0:+.0f} |")
    L_.append("\n## A-pre (P cells): the base's 615 keys; overlap of the far exit with the NEXT first-come entry (G0-h)\n")
    L_ += ["| cell | rows of the 615 | lost (engine refused) | strict first-come n of the cell's own rule | overlap n (exit later than the next entry) | overlap seconds p50 / p90 / max |", "|---|---|---|---|---|---|"]
    for nm in ("p10k6", "p10h0"):
        ov = rd[nm]["ov"]
        L_.append(f"| {nm} | {len(rd[nm]['A'])} | {rd[nm]['lost']} | {rd[nm]['strict_n']} | {len(ov)} | " + (" / ".join(f"{v / 1000:.2f}" for v in (pct(ov, 50), pct(ov, 90), max(ov))) if ov else "—") + " |")
    L_.append("\n## Parameter neighbourhood, reading A: Δ pooled pp a month · monthly Sharpe (S cells: share × k; K cells: share × N)\n")
    L_ += ["| share \\ k | " + " | ".join(f"k {k} ({k * 2.5:g} %)" for k in KS) + " | H0 |", "|---|" + "---|" * (len(KS) + 1)]
    for s in SHARES:
        L_.append(f"| fp {s} | " + " | ".join(f"{R_[f's{s}k{k}']['A']['res']['pooled']['d']:+.2f} · {R_[f's{s}k{k}']['A']['b']['sh']:.2f}" for k in KS) + f" | {R_[f'h0_{s}']['A']['res']['pooled']['d']:+.2f} · {R_[f'h0_{s}']['A']['b']['sh']:.2f} |")
    L_ += ["", "| share \\ N | " + " | ".join(f"N {n}" for n in NS) + " | twin T (share 10) |", "|---|" + "---|" * (len(NS) + 1)]
    for s in SHARES:
        L_.append(f"| fp {s} | " + " | ".join(f"{R_[f'k{s}n{n}']['A']['res']['pooled']['d']:+.2f} · {R_[f'k{s}n{n}']['A']['b']['sh']:.2f}" for n in NS) + (" | " + " / ".join(f"{R_[f't10n{n}']['A']['res']['pooled']['d']:+.2f}" for n in NS) if s == 10 else " | —") + " |")
    L_.append("\n## The exact-linear share model (falsifier G0-f): Δ(fp 20) vs 2 × Δ(fp 10), Δ(fp 33) vs 3.3 × Δ(fp 10), reading A pooled pp a month\n")
    L_ += ["| cell | Δ10 | Δ20 | 2 × Δ10 | |Δ20 − 2Δ10| | Δ33 | 3.3 × Δ10 | |Δ33 − 3.3Δ10| |", "|---|---|---|---|---|---|---|---|"]
    for pre in [f"s{{}}k{k}" for k in KS] + ["h0_{}"] + [f"k{{}}n{n}" for n in NS]:
        d10, d20, d33 = (R_[pre.format(s)]["A"]["res"]["pooled"]["d"] for s in SHARES)
        L_.append(f"| {pre.format('·')} | {d10:+.2f} | {d20:+.2f} | {2 * d10:+.2f} | {abs(d20 - 2 * d10):.2f} | {d33:+.2f} | {3.3 * d10:+.2f} | {abs(d33 - 3.3 * d10):.2f} |")
    open(f"{rep}/vessels_neighbourhood.md", "w").write("\n".join(L_) + "\n")
    # ---- MODEL rows for development (found after the look, NOT engine cells): the A-pre cell at other shares by the per-trade linear share model (verified in the engine at G0-f)
    bp = {L.skey(r): r["pnl"] for r in base}
    L_ = ["# TK-1053 development rows (MODEL, found after the look, seen only; NOT engine cells): the A-pre cells at the shares 20 / 33 by the per-trade linear share model net_i(s) = base_i + s / 10 × (cell10_i − base_i) "
          "(per-trade deviation in the engine at G0-f: mean 0,004 pp, pooled −0,02 / −0,05 pp a month); same rows, same exit times, the base's 615 keys\n",
          "| cell | share | pp a month | Δ vs base | monthly Sharpe | перехай | DD % | worst month | months ≥ 0 · beat | own-best-2 mean a month | profile held / 8 | failed bars |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for nm in ("p10k6", "p10h0"):
        for sh in (10, 20, 33):
            f = sh / 10.0
            rr = [dict(r, pnl=bp[L.skey(r)] + f * (r["pnl"] - bp[L.skey(r)])) for r in rd[nm]["A"] if L.skey(r) in bp]
            mon = monthly(rr, months)
            dm = paired_month(rr, base, months)
            b = block(rr, bmon, months, mon, dm)
            c, fl = bars(b)
            L_.append(f"| {nm} (model) | fp {sh} | {b['tot']:+.2f} | {b['tot'] - bb['tot']:+.2f} | {b['sh']:.2f} | {b['gap']} | {b['dd']:.1f} | {b['worst']:+.1f} | {b['nonneg']} · {b['beat']} | {b['own2']:+.2f} | {c} | {'; '.join(x.split(' ')[0] for x in fl) or '—'} |")
    open(f"{rep}/model_apre_shares.md", "w").write("\n".join(L_) + "\n")
    print("reports written to", rep)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
