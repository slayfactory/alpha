"""TK-985 Part 2 (PS-1332 §2) + Part 1d (§1d): measured exchange rates of the four lines vs the random-removal line; few trades × big size.

  PYTHONUTF8=1 python tools/p42/tk985/part2.py data/tk985/fmap.json data/tk985/part2.md data/tk985/part2.json
Input: srv /data/tk974/fmap.json (TK-974 load 3, stored rows; per item-year base class counts base_st / base_sm / base_w and the four Δ lines).
"""
import json
import math
import statistics as stt
import sys

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402


def items(fm):
    for r in fm["rows"]:
        for it in r.get("items") or []:
            if not isinstance(it, dict) or not any(isinstance(it.get(y), dict) for y in ("2025", "2026")):
                continue
            yield r["id"], it


def yrow(it, y):
    s = it.get(y)
    if not isinstance(s, dict) or not s.get("n0"):
        return None
    n0, n1 = s["n0"], s["n1"]
    bw, bsm, bst = s["base_w"][0], s["base_sm"][0], s["base_st"][0]
    dn = n1 - n0
    pw, pst, psm = bw / n0, bst / n0, bsm / n0
    out = dict(n0=n0, n1=n1, dn=dn, aff=s["aff"], dw=s["w_n"], dst=s["st_n"], dsm=s["sm_n"], usd=s["usd"], sz=s["sz_usd"], dst_usd=s["st_usd"], dsm_usd=s["sm_usd"],
               dw_usd=s["w_usd"], pw=pw, pst=pst, psm=psm, base_usd=s["base_w"][1] + s["base_sm"][1] + s["base_st"][1])
    if dn < 0:
        k = -dn
        fpc = (n0 - k) / (n0 - 1) if n0 > 1 else 0
        for nm, p, d in (("w", pw, out["dw"]), ("st", pst, out["dst"]), ("sm", psm, out["dsm"])):
            e = dn * p
            sd = math.sqrt(k * p * (1 - p) * fpc) if p * (1 - p) > 0 else float("nan")
            out["e_" + nm] = e
            out["z_" + nm] = (d - e) / sd if sd and sd == sd and sd > 0 else float("nan")
    # 1d: months base / variant $
    mon = [m for k_, m in sorted(it["months"].items()) if k_.startswith(y)]
    b = [m["b_usd"] for m in mon]
    v = [m["v_usd"] for m in mon]
    if len(b) >= 3 and stt.pstdev(b) > 0 and stt.pstdev(v) > 0:
        shb, shv = stt.mean(b) / stt.stdev(b), stt.mean(v) / stt.stdev(v)
        out.update(q=n1 / n0, sh_b=shb, sh_v=shv, sum_b=sum(b), sum_v=sum(v), k=stt.stdev(b) / stt.stdev(v))
    return out


def main():
    fm = json.load(open(sys.argv[1], encoding="utf-8"))
    out_md, out_js = sys.argv[2], sys.argv[3]
    rows = []
    for hid, it in items(fm):
        r = dict(id=hid, label=it.get("label", ""), kind=it.get("kind", ""), y={})
        for y in ("2025", "2026"):
            s = yrow(it, y)
            if s:
                r["y"][y] = s
        if r["y"]:
            rows.append(r)
    json.dump(rows, open(out_js, "w", encoding="utf-8"), indent=1)
    W = []
    o = W.append
    nly = sum(len(r["y"]) for r in rows)
    skips = [r for r in rows if any(s["dn"] < 0 for s in r["y"].values())]
    o(f"Items with stored trades: {len(rows)} ({nly} item-years); with fewer trades than the base (skip-type) in at least one year: {len(skips)}.\n")
    o("### 2. Skip-type levers: observed Δ wins vs the random-removal line (z = (Δ − E) ÷ sd, hypergeometric)\n")
    o("| item | year | trades base → var (ΔN) | Δ stops obs / random | Δ small obs / random | Δ wins obs / random | z wins · stops · small | Δ $ | real? |")
    o("|---|---|---|---|---|---|---|---|---|")
    real = []
    for r in rows:
        zs = {}
        for y, s in r["y"].items():
            if s["dn"] >= 0:
                continue
            zs[y] = s
            o(f"| {r['id']} {r['label'][:48]} | {y} | {s['n0']} → {s['n1']} ({s['dn']}) | {s['dst']} / {L.u(s['e_st'])} | {s['dsm']} / {L.u(s['e_sm'])} | {s['dw']} / {L.u(s['e_w'])} | "
              f"{L.f(s['z_w'], 1)} · {L.f(s['z_st'], 1)} · {L.f(s['z_sm'], 1)} | {L.f(s['usd'], 0)} | |")
        if len(zs) == 2:
            a, b = zs["2025"], zs["2026"]
            for nm in ("w", "st", "sm"):
                if abs(a["z_" + nm]) >= 2 and abs(b["z_" + nm]) >= 2 and a["z_" + nm] * b["z_" + nm] > 0 and a["aff"] >= 20 and b["aff"] >= 20:
                    real.append((r["id"], r["label"], nm, a["z_" + nm], b["z_" + nm]))
    o(f"\n«Real» (|z| ≥ 2 same sign both years, ≥ 20 affected each year): {len(real)}\n")
    for x in real:
        o(f"- {x[0]} {x[1]} — {x[2]}: z {L.f(x[3], 1)} / {L.f(x[4], 1)}")
    o("\n### 2′. «−1 stop costs k wins» per skip lever-year (Δ stops < 0) vs random k₀ = p_win ÷ p_stop\n")
    o("| item | year | Δ stops | Δ wins | k obs | k₀ random | Δ small | k_small obs (wins per −1 small) | k₀ small |")
    o("|---|---|---|---|---|---|---|---|---|")
    pool = {y: dict(dw=0, dst=0, dsm=0, ew=0, est=0, esm=0, vw=0) for y in ("2025", "2026")}
    for r in rows:
        for y, s in r["y"].items():
            if s["dn"] >= 0:
                continue
            P = pool[y]
            P["dw"] += s["dw"]
            P["dst"] += s["dst"]
            P["dsm"] += s["dsm"]
            P["ew"] += s["e_w"]
            P["est"] += s["e_st"]
            P["esm"] += s["e_sm"]
            k = -s["dn"]
            P["vw"] += k * s["pw"] * (1 - s["pw"]) * ((s["n0"] - k) / (s["n0"] - 1))
            if s["dst"] < 0:
                o(f"| {r['id']} {r['label'][:48]} | {y} | {s['dst']} | {s['dw']} | {L.u(s['dw'] / s['dst'], 2)} | {L.u(s['pw'] / s['pst'], 2)} | {s['dsm']} | "
                  f"{L.u(s['dw'] / s['dsm'], 2) if s['dsm'] < 0 else '—'} | {L.u(s['pw'] / s['psm'], 2)} |")
    o("\nPooled over skip lever-years (items overlap — the same trades enter several items, so the pooled sd is a lower bound):\n")
    o("| year | Σ Δ stops obs / random | Σ Δ small obs / random | Σ Δ wins obs / random | pooled k obs (wins per −1 stop) / random | wins residual ÷ sd |")
    o("|---|---|---|---|---|---|")
    for y, P in pool.items():
        o(f"| {y} | {P['dst']} / {L.u(P['est'])} | {P['dsm']} / {L.u(P['esm'])} | {P['dw']} / {L.u(P['ew'])} | {L.u(P['dw'] / P['dst'], 2) if P['dst'] else '—'} / "
          f"{L.u(P['ew'] / P['est'], 2) if P['est'] else '—'} | {L.f((P['dw'] - P['ew']) / math.sqrt(P['vw']), 1) if P['vw'] else '—'} |")
    o("\n### 2″. Exit / size levers (ΔN = 0 or more trades): Δ per class\n")
    o("| item | year | ΔN | Δ stops n · $ | Δ small n · $ | Δ wins n · $ | size on wins $ | Δ $ |")
    o("|---|---|---|---|---|---|---|---|")
    for r in rows:
        for y, s in r["y"].items():
            if s["dn"] < 0:
                continue
            o(f"| {r['id']} {r['label'][:48]} | {y} | {s['dn']:+d} | {s['dst']:+d} · {L.f(s['dst_usd'], 0)} | {s['dsm']:+d} · {L.f(s['dsm_usd'], 0)} | {s['dw']:+d} · {L.f(s['dw_usd'], 0)} | "
              f"{L.f(s['sz'], 0)} | {L.f(s['usd'], 0)} |")
    o("\n### 1d. Few trades × big size (every item-year with month rows; q = trades kept ÷ base)\n")
    o("| item | year | q | 1 ÷ √q | Sharpe of months base → var (ratio) | (a) Sharpe ↑ | (b) month Σ ↑ at cap 1× | Σ $ base → var | (d) size k for equal month sd |")
    o("|---|---|---|---|---|---|---|---|---|")
    cnt = dict(a=0, b=0, both=0, n=0)
    for r in rows:
        for y, s in r["y"].items():
            if "q" not in s:
                continue
            cnt["n"] += 1
            a_ = s["sh_v"] > s["sh_b"]
            b_ = s["sum_v"] > s["sum_b"]
            cnt["a"] += a_
            cnt["b"] += b_
            cnt["both"] += a_ and b_
            ratio = s["sh_v"] / s["sh_b"] if s["sh_b"] else float("nan")
            o(f"| {r['id']} {r['label'][:48]} | {y} | {L.u(s['q'], 2)} | {L.u(1 / math.sqrt(s['q']), 2) if s['q'] > 0 else '—'} | {L.u(s['sh_b'], 2)} → {L.u(s['sh_v'], 2)} ({L.u(ratio, 2)}) | "
              f"{'yes' if a_ else 'no'} | {'yes' if b_ else 'no'} | {L.f(s['sum_b'], 0)} → {L.f(s['sum_v'], 0)} | {L.u(s['k'], 2)} |")
    o(f"\nItem-years read: {cnt['n']}; (a) Sharpe up {cnt['a']}; (b) month Σ up {cnt['b']}; both {cnt['both']}.")
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
