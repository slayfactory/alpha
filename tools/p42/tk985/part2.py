"""TK-985 Part 2 (PS-1332 §2 as amended by PS-1333 items 4–7) + Part 1d: measured exchange rates of the four lines vs random removal; few trades × big size.

  PYTHONUTF8=1 python tools/p42/tk985/part2.py data/tk985/fmap985.json data/tk985/fmap.json data/tk985/part2.md data/tk985/part2.json

fmap985.json = tools/p42/tk985/fmap985.py on srv (TK-974 rows + per-month base class counts / $ / Σ pnl², per-year DD, streaks, worst month);
fmap.json = TK-974 load 3 (used only for the items whose cells are no longer on srv: H-293 / H-294 — year level only, flagged).
"""
import json
import math
import sys

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

DEP = 2500.0
SEL = {"H-295": "2026", "H-296": "2026", "H-298": "2026", "H-299": "2026", "H-300": "2026", "H-302": "2026", "H-214": "2025", "H-212": "2026"}
K_OF = {"×1,5": 1.5}


def sel_year(hid, label):
    lb = label.lower()
    if "pick on 2026" in lb or "picked on 2026" in lb:
        return "2026"
    if "pick 2025" in lb or "picked on 2025" in lb or "pick on 2025" in lb:
        return "2025"
    return SEL.get(hid, "in-sample")


def k_of(label):
    return 1.5 if "×1,5" in label or "x1.5" in label.lower() else None


def null_months(it, y):
    """month-stratified random-removal / addition null: E and var per class (PS-1333 item 5)."""
    E = dict(w=0.0, st=0.0, sm=0.0)
    V = dict(w=0.0, st=0.0, sm=0.0)
    for mo, m in it["months"].items():
        if not mo.startswith(y) or "base_cls" not in m:
            continue
        n0, dn = m["n0"], m["n1"] - m["n0"]
        if n0 == 0 or dn == 0:
            continue
        k = abs(dn)
        for c in ("w", "st", "sm"):
            p = m["base_cls"][c][0] / n0
            E[c] += dn * p
            V[c] += k * p * (1 - p) * (((n0 - k) / (n0 - 1)) if dn < 0 and n0 > 1 else 1.0)
    return E, V


def yrow(hid, it, y, old):
    s = it.get(y)
    if not isinstance(s, dict) or not s.get("n0"):
        return None
    n0, n1 = s["n0"], s["n1"]
    cls = dict(w=s["base_w"], st=s["base_st"], sm=s["base_sm"])
    out = dict(n0=n0, n1=n1, dn=n1 - n0, aff=s["aff"], d=dict(w=s["w_n"], st=s["st_n"], sm=s["sm_n"]), du=dict(w=s["w_usd"], st=s["st_usd"], sm=s["sm_usd"]),
               usd=s["usd"], sz=s["sz_usd"], p={c: cls[c][0] / n0 for c in cls}, avg={c: (cls[c][1] / cls[c][0] if cls[c][0] else 0.0) for c in cls},
               mean=sum(cls[c][1] for c in cls) / n0, gap0=s["gap0"], gap1=s["gap1"], old=old)
    out["gross_unknown"] = out["dn"] < 0 and s["aff"] > abs(out["dn"])
    # critic round 6 item 4: removed R and added A trades (aff = R + A, ΔN = A − R); near-pure skip = A ≤ 10 % of R
    out["rem"], out["add"] = (s["aff"] - out["dn"]) // 2, (s["aff"] + out["dn"]) // 2
    out["near_pure"] = out["gross_unknown"] and out["add"] <= 0.1 * out["rem"]
    if not old:
        E, V = null_months(it, y)
        out["E"], out["sd"] = E, {c: math.sqrt(V[c]) for c in V}
        out["z"] = {c: ((out["d"][c] - E[c]) / out["sd"][c] if out["sd"][c] > 0 else float("nan")) for c in E}
        out["zb"] = dict(out["z"]) if out["dn"] < 0 and not out["gross_unknown"] else None
        if out["near_pure"]:
            # null of removing R trades (month-level E, var scaled by R ÷ |ΔN|); the A adds are assigned per class to shrink |z| (a bound)
            sc = out["rem"] / abs(out["dn"])
            out["zb"] = {}
            for c in E:
                er, sr = E[c] * sc, math.sqrt(V[c] * sc)
                lo, hi = (out["d"][c] - out["add"] - er) / sr, (out["d"][c] - er) / sr
                out["zb"][c] = 0.0 if lo <= 0 <= hi else (lo if lo > 0 else hi)
        # $ per class: avg of the net removed trades of the class vs the base avg, SE = base sd ÷ √removed
        out["zusd"] = {}
        for c in ("w", "st", "sm"):
            k = -out["d"][c]
            nb = cls[c][0]
            if k >= 3 and nb > 1:
                ss = s["base_ss"][c]
                var = max(ss / nb - (cls[c][1] / nb) ** 2, 0.0) * nb / (nb - 1)
                rem = -out["du"][c] / k
                out["zusd"][c] = (rem - out["avg"][c]) / (math.sqrt(var / k)) if var > 0 else float("nan")
                out.setdefault("rem_avg", {})[c] = rem
        out["dd0"], out["dd1"] = s["ddss0"]["dd"], s["ddss1"]["dd"]
        out["ss0"], out["ss1"] = s["ddss0"]["ss"], s["ddss1"]["ss"]
        out["worst0"], out["worst1"] = s["ddss0"]["worst_mo"], s["ddss1"]["worst_mo"]
        mon = [m for k_, m in sorted(it["months"].items()) if k_.startswith(y)]
        out["mo_b"] = [m["b_usd"] for m in mon]
        out["mo_v"] = [m["v_usd"] for m in mon]
    k = k_of(it.get("label", ""))
    if k and out["aff"]:
        out["sz_ref_w"] = (k - 1) * out["p"]["w"] * out["avg"]["w"] * out["aff"]
        out["sz_ref_all"] = (k - 1) * out["mean"] * out["aff"]
    return out


def load(fm_new, fm_old):
    rows = []
    old_items = {r["id"]: r["items"] for r in fm_old["rows"]}
    for r in fm_new["rows"]:
        its = [(it, False) for it in r["items"] if isinstance(it, dict)]
        if len(old_items.get(r["id"], [])) > len(its):
            have = {it.get("label") for it, _ in its}
            its += [(it, True) for it in old_items[r["id"]] if isinstance(it, dict) and it.get("label") not in have]
        for j, (it, old) in enumerate(its):
            ys = {y: yrow(r["id"], it, y, old) for y in ("2025", "2026")}
            ys = {y: v for y, v in ys.items() if v}
            if ys:
                rows.append(dict(id=r["id"], label=it.get("label", ""), kind=it.get("kind", ""), decisive=(j == 0), old=old, y=ys,
                                 sel=sel_year(r["id"], it.get("label", ""))))
    return rows


def main():
    fm_new = json.load(open(sys.argv[1], encoding="utf-8"))
    fm_old = json.load(open(sys.argv[2], encoding="utf-8"))
    out_md, out_js = sys.argv[3], sys.argv[4]
    rows = load(fm_new, fm_old)
    json.dump(rows, open(out_js, "w", encoding="utf-8"), indent=1)
    W = []
    o = W.append
    fams = sorted({r["id"] for r in rows})
    nly = sum(len(r["y"]) for r in rows)
    o(f"Items with stored trades: {len(rows)} in {len(fams)} families (hypothesis ids), {nly} item-years; "
      f"{sum(r['old'] for r in rows)} items from load 3 only (cells gone from srv; no month null).\n")
    # ---- 2. count plane
    o("### 2. Fewer trades than the base: observed Δ per class vs random removal (month-stratified; z = (obs − E) ÷ sd)\n")
    o("| item | year | trades base → var (ΔN) · affected | Δ stops obs / E · z | Δ small obs / E · z | Δ wins obs / E · z | z$ removed avg win · stop · small | Δ $ | flag |")
    o("|---|---|---|---|---|---|---|---|---|")
    real, real_b, gross_unk, read, npure, mixed = [], [], 0, 0, 0, 0
    for r in rows:
        zs = {}
        for y, s in r["y"].items():
            if s["dn"] >= 0 or s["old"]:
                continue
            read += 1
            gross_unk += s["gross_unknown"]
            npure += s["near_pure"]
            if s["gross_unknown"] and not s["near_pure"]:
                mixed += 1
                continue
            zs[y] = s
            zu = s["zusd"]
            fl = (f"near-pure ({s['add']} added ÷ {s['rem']} removed); z bound st · sm · w {' · '.join(L.f(s['zb'][c], 1) for c in ('st', 'sm', 'w'))}"
                  if s["near_pure"] else "")
            o(f"| {'**' if r['decisive'] else ''}{r['id']}{'**' if r['decisive'] else ''} {r['label'][:46]} | {y} | {s['n0']} → {s['n1']} ({s['dn']}) · {s['aff']} | "
              + " | ".join(f"{s['d'][c]:+d} / {L.f(s['E'][c], 1)} · {L.f(s['z'][c], 1)}" for c in ("st", "sm", "w"))
              + f" | {' · '.join(L.f(zu[c], 1) if c in zu else '—' for c in ('w', 'st', 'sm'))} | {L.f(s['usd'], 0)} | {fl} |")
        if len(zs) == 2 and r["decisive"]:
            a, b = zs["2025"], zs["2026"]
            for c in ("w", "st", "sm"):
                if a["aff"] < 20 or b["aff"] < 20:
                    continue
                if (abs(a["z"][c]) >= 2 and abs(b["z"][c]) >= 2 and a["z"][c] * b["z"][c] > 0
                        and not a["gross_unknown"] and not b["gross_unknown"]):
                    real.append((r["id"], r["label"], c, a["z"][c], b["z"][c]))
                za, zb_ = a["zb"][c], b["zb"][c]
                if abs(za) >= 2 and abs(zb_) >= 2 and za * zb_ > 0:
                    real_b.append((r["id"], r["label"], c, za, zb_))
    nf2 = len({r["id"] for r in rows if r["decisive"] and sum(1 for y, s in r["y"].items() if s["dn"] < 0 and not s["old"]) == 2})
    o(f"\nSkip-type item-years read: {read}; «gross unknown» (affected > |ΔN|, knock-on additions): {gross_unk}, of them near-pure (added ≤ 10 % of removed; "
      f"z bound = adds assigned per class to shrink |z|, null of removing the R trades) {npure} — kept here; mixed (adds > 10 %: conversion / knock-on) {mixed} — moved to 2‴. "
      f"Families with a decisive skip item in both years: {nf2}; chance of ≥ 1 null pass ≈ {L.u(100 * (1 - (1 - 3 * 2 * 0.0228 ** 2) ** max(nf2, 1)), 1)} % (3 classes).\n")
    o(f"«Real» (decisive item, |z| ≥ 2 same sign both years, ≥ 20 affected, gross known): {len(real)}\n")
    for x in real:
        o(f"- {x[0]} {x[1]} — {x[2]}: z {L.f(x[3], 1)} / {L.f(x[4], 1)}")
    o(f"\n«Real» with the near-pure skips back in, read on their z bound (same rule): {len(real_b)}" + (" — «0 real» unchanged\n" if not real_b else "\n"))
    for x in real_b:
        o(f"- {x[0]} {x[1]} — {x[2]}: z bound {L.f(x[3], 1)} / {L.f(x[4], 1)}")
    # ---- exchange rate pooled
    o("\n### 2′. «−1 stop costs k wins»: per decisive pure-skip item-year (gross known) with Δ stops < 0, vs random k₀ = E[Δ wins] ÷ E[Δ stops]\n")
    o("| item | year | Δ stops | Δ small | Δ wins | k = wins per −1 stop obs / random | wins per −1 loss (stop + small) obs / random |")
    o("|---|---|---|---|---|---|---|")
    def pure(s):
        return s["dn"] < 0 and not s["old"] and not s["gross_unknown"]

    both = {r["id"] for r in rows if r["decisive"] and all(y in r["y"] and pure(r["y"][y]) for y in ("2025", "2026"))}
    PK = [("all decisive pure skips", "2025", lambda r: True), ("all decisive pure skips", "2026", lambda r: True),
          ("2026 without the 2026-picked items", "2026", lambda r: r["sel"] != "2026"),
          ("same families both years", "2025", lambda r: r["id"] in both), ("same families both years", "2026", lambda r: r["id"] in both),
          ("same families, without the 2026-picked", "2025", lambda r: r["id"] in both and r["sel"] != "2026"),
          ("same families, without the 2026-picked", "2026", lambda r: r["id"] in both and r["sel"] != "2026")]
    pool = {(nm, y): dict(dw=0, dst=0, dsm=0, ew=0.0, est=0.0, esm=0.0, vw=0.0, vst=0.0, n=0, ids=[]) for nm, y, _ in PK}
    for r in rows:
        if not r["decisive"]:
            continue
        for y, s in r["y"].items():
            if not pure(s):
                continue
            for nm, yy, fn in PK:
                if yy != y or not fn(r):
                    continue
                P = pool[(nm, y)]
                P["n"] += 1
                P["ids"].append(r["id"] + ("*" if r["sel"] == "2026" else ""))
                for c, kk in (("w", "dw"), ("st", "dst"), ("sm", "dsm")):
                    P[kk] += s["d"][c]
                    P["e" + c] += s["E"][c]
                P["vw"] += s["sd"]["w"] ** 2
                P["vst"] += s["sd"]["st"] ** 2
            if s["d"]["st"] < 0:
                dl, el = s["d"]["st"] + s["d"]["sm"], s["E"]["st"] + s["E"]["sm"]
                o(f"| {r['id']} {r['label'][:46]} | {y} | {s['d']['st']:+d} | {s['d']['sm']:+d} | {s['d']['w']:+d} | {L.u(s['d']['w'] / s['d']['st'], 2)} / "
                  f"{L.u(s['E']['w'] / s['E']['st'], 2) if s['E']['st'] else '—'} | {L.u(s['d']['w'] / dl, 2) if dl < 0 else '—'} / {L.u(s['E']['w'] / el, 2) if el else '—'} |")
    o("\nPooled over decisive skip items (one per family; items still share base trades across families, so sd is a lower bound):\n")
    o("| set | year | items (* = picked on 2026) | Σ Δ stops obs / E | Σ Δ small obs / E | Σ Δ wins obs / E | wins per −1 stop obs / random | wins residual ÷ sd | stops residual ÷ sd |")
    o("|---|---|---|---|---|---|---|---|---|")
    for (nm, y), P in pool.items():
        o(f"| {nm} | {y} | {P['n']}: {', '.join(P['ids'])} | {P['dst']:+d} / {L.f(P['est'], 1)} | {P['dsm']:+d} / {L.f(P['esm'], 1)} | {P['dw']:+d} / {L.f(P['ew'], 1)} | "
          f"{L.u(P['dw'] / P['dst'], 2) if P['dst'] else '—'} / {L.u(P['ew'] / P['est'], 2) if P['est'] else '—'} | "
          f"{L.f((P['dw'] - P['ew']) / math.sqrt(P['vw']), 1) if P['vw'] else '—'} | {L.f((P['dst'] - P['est']) / math.sqrt(P['vst']), 1) if P['vst'] else '—'} |")
    # ---- size line
    o("\n### 2″. Size line (extra $ on trades that win in both cells) vs references: random ×k on the same affected count — wins only (k − 1)·p_win·avg win·aff and all classes (k − 1)·mean·aff\n")
    o("| item | year | affected | Δ stops $ | Δ small $ | size on wins $ | ref wins-only $ | ref all-class $ | Δ $ total |")
    o("|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        for y, s in r["y"].items():
            if "sz_ref_w" not in s:
                continue
            o(f"| {r['id']} {r['label'][:46]} | {y} | {s['aff']} | {L.f(s['du']['st'], 0)} | {L.f(s['du']['sm'], 0)} | {L.f(s['sz'], 0)} | {L.f(s['sz_ref_w'], 0)} | "
              f"{L.f(s['sz_ref_all'], 0)} | {L.f(s['usd'], 0)} |")
    o("\n### 2‴. Exit / entry levers with ΔN ≥ 0, and mixed skips (ΔN < 0 with adds > 10 % of removes: conversion / knock-on, critic round 6 item 4): "
      "Δ per class (the count plane has no random-removal line here)\n")
    o("| item | year | ΔN · affected (removed / added) | Δ stops n · $ | Δ small n · $ | Δ wins n · $ | size on wins $ | Δ $ |")
    o("|---|---|---|---|---|---|---|---|")
    for r in rows:
        for y, s in r["y"].items():
            mixed_ = s["dn"] < 0 and s["gross_unknown"] and not s["near_pure"]
            if (s["dn"] < 0 and not mixed_) or "sz_ref_w" in s:
                continue
            ra = f" ({s['rem']} / {s['add']}, mixed skip)" if mixed_ else ""
            o(f"| {r['id']} {r['label'][:46]} | {y} | {s['dn']:+d} · {s['aff']}{ra} | {s['d']['st']:+d} · {L.f(s['du']['st'], 0)} | {s['d']['sm']:+d} · {L.f(s['du']['sm'], 0)} | "
              f"{s['d']['w']:+d} · {L.f(s['du']['w'], 0)} | {L.f(s['sz'], 0)} | {L.f(s['usd'], 0)} |")
    # ---- measured stop removal (PS-1335 item 2 + critic note D)
    o("\n### 2⁗. Measured side of «remove stops»: every lever-year with Δ stops < 0 — per removed stop, on its own base\n")
    o("Primary: net $ per removed stop ≥ 0 (the joint budget). Split beside: (a) small + wins paid ≤ stops saved; (b) small within the saving, total over (paid in wins); "
      "(c) small losses alone over the saving. Random-skip reference per removed stop (critic D): a random skip that removes 1 stop also removes p_win ÷ p_stop wins and "
      "p_small ÷ p_stop small losses and changes $ by −mean ÷ p_stop — class (b) is where a free exchange lands by construction.\n")
    groups = {"skip (trades removed, gross known)": [], "exit / entry change or mixed (trades stay or knock-on)": []}
    for r in rows:
        for y, s in r["y"].items():
            k = -s["d"]["st"]
            if k <= 0:
                continue
            g = "skip (trades removed, gross known)" if s["dn"] < 0 and not s["gross_unknown"] else "exit / entry change or mixed (trades stay or knock-on)"
            groups[g].append((r, y, s, k))
    for g, lst in groups.items():
        cnt = {y: dict(pos=0, neg=0, a=0, b=0, c=0) for y in ("2025", "2026")}
        o(f"\n**{g}**\n")
        o("| item | year | stops removed · $ saved | per removed stop: small n · $ | wins n · $ | net $ per stop | random skip per stop: small n · wins n · $ | net ≥ 0 | split | flag |")
        o("|---|---|---|---|---|---|---|---|---|---|")
        for r, y, s, k in lst:
            saved = s["du"]["st"]
            sm_cost = -s["du"]["sm"]
            w_cost = -(s["du"]["w"] + s["sz"])
            cl = "a" if sm_cost + w_cost <= saved else ("b" if sm_cost <= saved else "c")
            pos = s["usd"] >= 0
            cnt[y][cl] += 1
            cnt[y]["pos" if pos else "neg"] += 1
            pst = s["p"]["st"]
            ref = f"−{L.u(s['p']['sm'] / pst, 1)} · −{L.u(s['p']['w'] / pst, 1)} · {L.f(-s['mean'] / pst, 1)}" if pst else "—"
            o(f"| {r['id']} {r['label'][:46]} | {y} | {k} · {L.f(saved, 0)} | {L.f(s['d']['sm'] / k, 1)} · {L.f(-sm_cost / k, 1)} | {L.f(s['d']['w'] / k, 2)} · {L.f(-w_cost / k, 1)} | "
              f"{L.f(s['usd'] / k, 1)} | {ref} | {'yes' if pos else 'no'} | {cl} | {'gross unknown' if s['gross_unknown'] else ''} |")
        o("\nCount: " + "; ".join(f"{y}: net ≥ 0 {c['pos']} of {c['pos'] + c['neg']}; a {c['a']}, b {c['b']}, c {c['c']}" for y, c in cnt.items()))
    # ---- 1d
    o("\n### 1d. Few trades × big size on the owner's month % (position = deposit, Σ $ ÷ 2 500; λ chosen to equalise the base worst month / the base max DD; λ > 1 = leverage, owner «без плечей»)\n")

    def shr(v):
        m_ = sum(v) / len(v)
        sd = math.sqrt(sum((x - m_) ** 2 for x in v) / (len(v) - 1))
        return m_ / sd if sd else float("nan")

    def lam(x, pv):
        return "—" if not x else (("leverage " if x > 1 else "") + L.u(x, 2) + " → " + L.f(x * pv))
    lines = []
    cnt = {k: dict(n=0, l1=0, lw=0, ldd=0) for k in ("oos", "ins")}
    for r in rows:
        if not r["decisive"]:
            continue
        for y, s in r["y"].items():
            if s["old"] or "mo_b" not in s or len(s["mo_b"]) < 3:
                continue
            if r["sel"] == y:
                continue
            g = "ins" if r["sel"] == "in-sample" else "oos"
            C_ = cnt[g]
            C_["n"] += 1
            nm = len(s["mo_b"])
            pb = sum(s["mo_b"]) / nm / DEP * 100
            pv = sum(s["mo_v"]) / nm / DEP * 100
            lw = (s["worst0"] / s["worst1"]) if s["worst1"] < 0 and s["worst0"] < 0 else None
            ldd = (s["dd0"] / s["dd1"]) if s["dd1"] > 0 else None
            q = s["n1"] / s["n0"]
            ratio = shr(s["mo_v"]) / shr(s["mo_b"]) if shr(s["mo_b"]) else float("nan")
            C_["l1"] += pv > pb
            C_["lw"] += bool(lw) and lw * pv > pb
            C_["ldd"] += bool(ldd) and ldd * pv > pb
            lines.append((g != "oos", f"| {r['id']} {r['label'][:44]} | {r['sel']} → {y} | {L.u(q, 2)} | {L.f(pb)} → {L.f(pv)} | {lam(lw, pv)} | "
                          f"{lam(ldd, pv)} | {s['gap0']} → {s['gap1']} | {s['ss0']} → {s['ss1']} | {L.u(ratio, 2)} vs {L.u(1 / math.sqrt(q), 2) if q > 0 else '—'} |"))
    o(f"In-sample except {cnt['oos']['n']} rows: {cnt['oos']['n']} item-years are read on the year they were NOT chosen on (shown first); "
      f"{cnt['ins']['n']} are in-sample (chosen on both years or found on the same data) — description only.\n")
    o("| item | sel. year → read | q = trades kept | month % base → var at L1 | λ (worst month) → month % | λ (max DD) → month % | days to new high base → var | max stops in a row base → var | Sharpe of months ratio vs 1 ÷ √q |")
    o("|---|---|---|---|---|---|---|---|---|")
    for _, ln in sorted(lines, key=lambda t: t[0]):
        o(ln)
    for g, nm in (("oos", "out-of-sample"), ("ins", "in-sample")):
        C_ = cnt[g]
        o(f"\n{nm}: {C_['n']} item-years; month % up at L1: {C_['l1']}; at λ equalising the worst month: {C_['lw']}; at λ equalising max DD: {C_['ldd']}.")
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
