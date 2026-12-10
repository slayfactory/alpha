"""TK-985 amendment 10: the read of the event rules — tables of PS-1347 §3 per line-period and month (written BEFORE any count; run only after the critic passes the code).

  python3 ev_read.py <ev out dir> <out.md>        (rows.csv + samples.npz of ev_twin.run; numpy only)

Per rule x line (K0N, K5N) x period (Aug-Dec 2025, Jan-13 Nov 2026):
1. Signal: firings n (of N eligible trades), «of 100 firings N before a stop / before a minus (stop + small) / before a plus» + the same shares over the eligible trades (base rate),
   the twin's shares at the same count, ΔAUC over price alone (logistic of excursion + minutes + state, fitted on the other period, with vs without the flag «the rule has fired by this
   second»; labels stop / minus; paired cluster bootstrap by trade, 200 draws), n with / without L2 book, n cut (C2 / C4).
2. Action: vessels (stops / small / wins: n a month, Σ % of deposit a month) base -> rule -> twin; Δ month % of each vessel; class changes on the trades touched (base -> rule: n, Δ $);
   WR, R:R, months < 0, days to a new high, max DD, max stops / minuses in a row, Sharpe (TK-983 metrics, `lib.metrics`, whole deposit, L1, first-come as extracted); ex-stop loss vs the
   amendment 6 budget (T 3 / 4 / 5); paired Δ net per trade vs the base and vs the twin with its paired SE and MDE = 2 x SE (C3).
«Real» = Δ vs the twin >= 2 SE and Δ vs the base >= 2 SE in all 4 line-periods (the vessels budget beside). Holm over the 12 rules is printed for information. E6 / E9 twins are the random draw
of the same count (exact expectation), their vessel columns are not printed.
"""
from __future__ import annotations

import csv
import datetime as dt
import math
import os
import sys

import numpy as np

import lib as L
from ev_twin import auc, fit_logit
from ev_cf import ANCHOR_XS
from ev_rules import RULES

PERIODS = {"Aug–Dec 2025": ("2025", "2025-08-01", "2026-01-01"), "Jan–13 Nov 2026": ("2026", "2026-01-01", "2026-11-14")}
L.YEARS.update({k: (v[1], v[2]) for k, v in PERIODS.items()})
LINES = ("K0N", "K5N")
BUD = {("K0N", "2025"): {3: 1.49, 4: 1.24, 5: 0.99}, ("K0N", "2026"): {3: 1.75, 4: 1.25, 5: 0.75},
       ("K5N", "2025"): {3: 1.69, 4: 1.40, 5: 1.10}, ("K5N", "2026"): {3: 2.27, 4: 1.54, 5: 0.80}}
NAMES = dict(E1="absorption", E2="exhaustion", E3="stop-hunt spike", E4="leader against", E5="break with fuel (add)", E6="no fuel (half size)", E7="flow flip (BE)", E8="liquidations end",
             E9="wall (skip)", E10="stall", E11="trap after break", E12="sweep (no book)")
INT = ("fired", "ent", "ext", "sig", "t_fire", "px_fire_e8", "cf_ext", "twin_t", "twin_cf_ext", "tape_cut", "cut", "changed", "elig")
FLT = ("base_pnl", "cf_pnl", "cf_pnl_eq", "twin_cf_pnl", "exc_bps", "sec_in_trade")


def read_rows(path: str) -> list[dict]:
    out = []
    for r in csv.DictReader(open(path, encoding="utf-8")):
        for k in INT:
            if k in r:
                r[k] = int(float(r[k]))
        for k in FLT:
            if k in r:
                r[k] = float(r[k])
        out.append(r)
    return out


def day_of(ms: int) -> str:
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date().isoformat()


def ylds(rows: list[dict], which: str) -> list[dict]:
    """rows -> lib.Year rows of the base / the rule / the twin (skipped trades and expectation twins dropped)."""
    out = []
    for r in rows:
        pnl, cl, ext = {"base": (r["base_pnl"], r["base_cl"], r["ext"]), "rule": (r["cf_pnl"], r["cf_cl"], r["cf_ext"]),
                        "eq": (r["cf_pnl_eq"], r["cf_cl"], r["cf_ext"]), "twin": (r["twin_cf_pnl"], r["twin_cf_cl"], r["twin_cf_ext"])}[which]
        if cl not in ("win", "small", "stop"):
            continue
        d = day_of(r["ent"])
        out.append(dict(sym=r["sym"], ent=r["ent"], ext=ext, day=d, mo=d[:7], pnl=pnl, cl=cl, notional=2500.0, kind="x"))
    return out


def metrics_of(rows: list[dict], which: str, pname: str):
    yr = ylds(rows, which)
    if len(yr) < 3:
        return None
    Y = L.Year(yr, pname)
    if len(Y.x) < 3 or len(Y.mos) < 2:
        return None
    m = L.metrics(Y)
    x = Y.x * 100
    nm = len(Y.mos)
    for k, c in (("w", 0), ("sm", 1), ("st", 2)):
        v = x[Y.c == c]
        m["n_" + k], m["s_" + k] = len(v), float(v.sum()) / nm            # Σ % of deposit a month
        m["a_" + k] = float(v.mean()) if len(v) else 0.0
    m["month"] = float(x.sum()) / nm
    return m


def paired(d: np.ndarray) -> tuple[float, float, float]:
    """mean, SE (paired, ddof 1), MDE = 2 SE."""
    n = len(d)
    if n < 2:
        return (float(d.mean()) if n else 0.0, float("nan"), float("nan"))
    se = float(d.std(ddof=1) / math.sqrt(n))
    return float(d.mean()), se, 2 * se


def holm(p: dict) -> dict:
    items = sorted(p.items(), key=lambda kv: kv[1])
    out, mx, m = {}, 0.0, len(items)
    for i, (k, v) in enumerate(items):
        mx = max(mx, min(1.0, (m - i) * v))
        out[k] = mx
    return out


def share(rows: list[dict], key: str = "base_cl") -> tuple[int, float, float, float]:
    n = len(rows)
    if n == 0:
        return 0, float("nan"), float("nan"), float("nan")
    s = sum(r[key] == "stop" for r in rows)
    w = sum(r[key] == "win" for r in rows)
    return n, 100.0 * s / n, 100.0 * (n - w) / n, 100.0 * w / n


def f(v, d=2):
    return "n/a" if v is None or (isinstance(v, float) and (math.isnan(v) or math.isinf(v))) else f"{v:+.{d}f}"


def u(v, d=1):
    return "n/a" if v is None or (isinstance(v, float) and (math.isnan(v) or math.isinf(v))) else f"{v:.{d}f}"


def delta_auc(S: np.ndarray, rule_i: int, line_i: int, per_i: int, label_col: int, draws: int = 200, seed: int = 985):
    """ΔAUC (with flag - price alone) on the sampled seconds of this line-period; both logistics fitted on the other period; paired bootstrap by trade."""
    sel = (S[:, 1] == rule_i) & (S[:, 10] == line_i)
    tr, te = S[sel & (S[:, 9] != per_i)], S[sel & (S[:, 9] == per_i)]
    if len(tr) < 50 or len(te) < 50:
        return None

    def X(a, flag):
        st = a[:, 4]
        cols = [np.ones(len(a)), a[:, 3], a[:, 2], st == 0, st == 1, st == 2]
        if flag:
            cols.append(a[:, 5])
        return np.column_stack(cols).astype(np.float64)
    w0, w1 = fit_logit(X(tr, False), tr[:, label_col]), fit_logit(X(tr, True), tr[:, label_col])
    if w0 is None or w1 is None:
        return None
    s0, s1, y, ids = X(te, False) @ w0, X(te, True) @ w1, te[:, label_col], te[:, 0]
    a0, a1 = auc(s0, y), auc(s1, y)
    rng = np.random.default_rng(seed)
    uid = np.unique(ids)
    groups = {i: np.flatnonzero(ids == i) for i in uid}
    ds = []
    for _ in range(draws):
        pick = rng.choice(uid, len(uid))
        ix = np.concatenate([groups[i] for i in pick])
        d = auc(s1[ix], y[ix]) - auc(s0[ix], y[ix])
        if not math.isnan(d):
            ds.append(d)
    if len(ds) < 20:
        return (a0, a1, a1 - a0, float("nan"), float("nan"))
    return (a0, a1, a1 - a0, float(np.percentile(ds, 2.5)), float(np.percentile(ds, 97.5)))


def read(rows: list[dict], S: np.ndarray | None = None) -> str:
    W: list[str] = []
    o = W.append
    o("### Event rules E1–E12 (PS-1347 / amendment 10), counterfactual on the tick path — position = deposit, L1, first-come as extracted, Bybit VIP 3 taker 3.15 bp\n")
    o("Rules tried: 12 × 1 value. Counterfactual = labelled approximation (PS-1347 §4, `ev_cf.py`). MDE = 2 × paired SE of the Δ beside every delta (C3). «Real» = Δ vs twin ≥ 2 SE and Δ vs base ≥ 2 SE in all 4 line-periods.\n")
    real: dict = {}
    zmin: dict = {}
    for rule in RULES:
        R = [r for r in rows if r["rule"] == rule]
        if not R:
            continue
        o(f"\n#### {rule} — {NAMES[rule]}\n")
        o("| line · period | N eligible | fires n | of 100 fires: stop / minus / plus | base rate (eligible) stop / minus / plus | twin: stop / minus / plus | with / without book (E8: liquidation data) (all · fired) | cut (tape / cf) | ΔAUC stop [CI] | ΔAUC minus [CI] |")
        o("|---|---|---|---|---|---|---|---|---|---|")
        verdict = []
        for ln in LINES:
            for pn, (per, _a, _b) in PERIODS.items():
                G = [r for r in R if r["line"] == ln and r["period"] == per]
                if not G:
                    continue
                el = [r for r in G if r["elig"] == 1]
                fi = [r for r in G if r["fired"] == 1]
                tw = [r for r in G if r["twin_t"] > 0]
                a, b, c = share(fi), share(el), share(tw)
                # E8 needs the CHD liquidation hours, E9 / E12 the L2 book; the others read the tape only (the same column is printed, the coverage of the data the rule needs)
                good = (lambda r: r.get("liq") == "ok") if rule == "E8" else (lambda r: r["book"] == "ok")
                bk_all = (sum(good(r) for r in G), sum(not good(r) for r in G))
                bk_fi = (sum(good(r) for r in fi), sum(not good(r) for r in fi))
                da = ["n/a", "n/a"]
                if S is not None and rule not in ("E6", "E9", "E12"):
                    for j, col in enumerate((6, 7)):
                        d = delta_auc(S, RULES.index(rule), LINES.index(ln), 1 if per == "2026" else 0, col)
                        if d:
                            da[j] = f"{f(d[2], 3)} [{f(d[3], 3)}; {f(d[4], 3)}] ({u(d[0], 3)} → {u(d[1], 3)})"
                o(f"| {ln} · {pn} | {len(el)} | {len(fi)} | {u(a[1], 0)} / {u(a[2], 0)} / {u(a[3], 0)} | {u(b[1], 0)} / {u(b[2], 0)} / {u(b[3], 0)} | {u(c[1], 0)} / {u(c[2], 0)} / {u(c[3], 0)} (n {len(tw)}) | "
                  f"{bk_all[0]} / {bk_all[1]} · {bk_fi[0]} / {bk_fi[1]} | {sum(r['tape_cut'] for r in G)} / {sum(r['cut'] for r in G)} | {da[0]} | {da[1]} |")
                db = np.array([r["cf_pnl"] - r["base_pnl"] for r in G])
                dt_ = np.array([r["cf_pnl"] - r["twin_cf_pnl"] for r in G])
                verdict.append((ln, pn, per, G, paired(db), paired(dt_)))
        o("\nAction (per trade, simple, % of the 2 500 $ deposit):\n")
        o("| line · period | trades | touched | Δ vs base % / trade [SE · MDE] | Δ vs twin % / trade [SE · MDE] | z base | z twin | Δ month % vs base | stops base → rule → twin (n a month · % a month) | small | wins |")
        o("|---|---|---|---|---|---|---|---|---|---|---|")
        zs = []
        for ln, pn, per, G, pb, pt in verdict:
            mb, mr, mt = metrics_of(G, "base", pn), metrics_of(G, "rule", pn), (metrics_of(G, "twin", pn) if rule not in ("E6", "E9") else None)
            zb = pb[0] / pb[1] if pb[1] and pb[1] > 0 else float("nan")
            zt = pt[0] / pt[1] if pt[1] and pt[1] > 0 else float("nan")
            zs.append((zb, zt))

            def vs(k):
                if not mb or not mr:
                    return "n/a"
                tw = f" → {u(mt['n_' + k] / len(mt['months']), 1)}·{f(mt['s_' + k])}" if mt else ""
                nm = len(mb["months"])
                return f"{u(mb['n_' + k] / nm, 1)}·{f(mb['s_' + k])} → {u(mr['n_' + k] / nm, 1)}·{f(mr['s_' + k])}{tw}"
            dm = f(mr["month"] - mb["month"]) if mb and mr else "n/a"
            o(f"| {ln} · {pn} | {len(G)} | {sum(r['changed'] for r in G)} | {f(pb[0] / 25.0, 3)} [{u(pb[1] / 25.0, 3)} · {u(pb[2] / 25.0, 3)}] | {f(pt[0] / 25.0, 3)} [{u(pt[1] / 25.0, 3)} · {u(pt[2] / 25.0, 3)}] | "
              f"{f(zb)} | {f(zt)} | {dm} | {vs('st')} | {vs('sm')} | {vs('w')} |")
        real[rule] = len(zs) == 4 and all(z[0] >= 2 and z[1] >= 2 for z in zs)
        zmin[rule] = min((z[1] for z in zs if not math.isnan(z[1])), default=float("nan")) if len(zs) == 4 else float("nan")
        o("\nOwner metrics (base → rule): WR %, R:R, months < 0, days to a new high, max DD %, stops / minuses in a row, Sharpe:\n")
        o("| line · period | WR | R:R | months < 0 | days to new high | max DD | st × / − × | Sharpe | ex-stop avg loss % (n) vs budget T3 / T4 / T5 |")
        o("|---|---|---|---|---|---|---|---|---|")
        for ln, pn, per, G, _pb, _pt in verdict:
            mb, mr = metrics_of(G, "base", pn), metrics_of(G, "rule", pn)
            if not mb or not mr:
                o(f"| {ln} · {pn} | n/a |||||||")
                continue
            ex = [r["cf_pnl"] / 25.0 for r in G if r["changed"] and r["base_cl"] == "stop" and r["cf_cl"] != "stop"]
            bud = BUD[(ln, per)]
            exs = f"{u(sum(ex) / len(ex), 2)} ({len(ex)}) vs {bud[3]} / {bud[4]} / {bud[5]}" if ex else f"— (0) vs {bud[3]} / {bud[4]} / {bud[5]}"
            o(f"| {ln} · {pn} | {u(mb['wr'], 1)} → {u(mr['wr'], 1)} | {u(mb['rr'], 2)} → {u(mr['rr'], 2)} | {mb['neg']} → {mr['neg']} | {u(mb['gap'], 0)} → {u(mr['gap'], 0)} | {u(mb['dd'], 1)} → {u(mr['dd'], 1)} | "
              f"{mb['ss']}×{mb['mm']} → {mr['ss']}×{mr['mm']} | {u(mb['sharpe'], 2)} → {u(mr['sharpe'], 2)} | {exs} |")
        o("\nClass changes on the trades touched (base → rule: n, Δ $):\n")
        o("| line · period | " + " | ".join(f"{a}→{b}" for a in ("stop", "small", "win") for b in ("stop", "small", "win", "skip") if a != b) + " |")
        o("|---|" + "---|" * 8)
        for ln, pn, per, G, _pb, _pt in verdict:
            cells = []
            for a in ("stop", "small", "win"):
                for b in ("stop", "small", "win", "skip"):
                    if a == b:
                        continue
                    x = [r for r in G if r["changed"] and r["base_cl"] == a and r["cf_cl"] == b]
                    cells.append(f"{len(x)} · {f(sum(r['cf_pnl'] - r['base_pnl'] for r in x), 0)}" if x else "0")
            o(f"| {ln} · {pn} | " + " | ".join(cells) + " |")
        if rule == "E5":
            o("\nE5 at equal max exposure (all lots × 0.8, C1): Δ vs base % / trade [SE · MDE]:\n")
            for ln, pn, per, G, _pb, _pt in verdict:
                p = paired(np.array([r["cf_pnl_eq"] - r["base_pnl"] for r in G]))
                o(f"- {ln} · {pn}: {f(p[0] / 25.0, 3)} [{u(p[1] / 25.0, 3)} · {u(p[2] / 25.0, 3)}]")
        o("\nBy month (Δ month % vs base of the rule · of the twin; fires n):\n")
        o("| line · period | " + " | ".join(sorted({r['month'] for r in R})) + " |")
        o("|---|" + "---|" * len({r['month'] for r in R}))
        months = sorted({r["month"] for r in R})
        for ln, pn, per, G, _pb, _pt in verdict:
            cells = []
            for mo in months:
                x = [r for r in G if r["month"] == mo]
                cells.append(f"{f(sum(r['cf_pnl'] - r['base_pnl'] for r in x) / 25.0)} · {f(sum(r['twin_cf_pnl'] - r['base_pnl'] for r in x) / 25.0)}; {sum(r['fired'] for r in x)}" if x else "—")
            o(f"| {ln} · {pn} | " + " | ".join(cells) + " |")
    o("\n#### Verdict table (read after the critic; nothing is called a setup from the counterfactual)\n")
    pv = {r: 0.5 * math.erfc(zmin[r] / math.sqrt(2)) for r in zmin if not math.isnan(zmin[r])}
    hp = holm(pv) if pv else {}
    o("| rule | real (≥ 2 SE above twin AND base in all 4) | min z vs twin over the 4 | p (one-sided) | Holm p (12, info) |")
    o("|---|---|---|---|---|")
    for r in RULES:
        if r in real:
            o(f"| {r} {NAMES[r]} | {'yes' if real[r] else 'no'} | {f(zmin[r])} | {u(pv.get(r, float('nan')), 3)} | {u(hp.get(r, float('nan')), 3)} |")
    return "\n".join(W) + "\n"


def read_anchor(A: list[dict]) -> str:
    """critic round 12 item 1: b_x = stops ÷ trades reaching −x (MAE >= x) and the trivial rule «exit at −x» (r = share of stops reached, p = b_x) — the price-alone anchor of every
    event rule that exits at −x; on the rules' window (2026 to 13.11, round 12 item 4)."""
    W: list[str] = []
    o = W.append
    o("\n### Price-alone anchor «exit at −x» (critic round 12 item 1; same window as the rules: Aug–Dec 2025, Jan–13 Nov 2026)\n")
    o("Reach −x = MAE (bar high over the lot's life vs the lot entry, 1-s path) >= x % of price. b_x = stops among the trades that reach −x (the base of a rule exiting at −x; "
      "of 100 firings of «exit at −x» b_x are future stops). Anchor action = every lot's stop at entry × (1 + x %) from the entry, fill stop + 1 bp (as E1 / E2). "
      "An event rule exiting at −x is worth something only above this anchor (its p > b_x at its recall).\n")
    o("| line · period | x % | trades | stops | reach −x n | stops reaching (r = of all stops) | b_x % | reaching: win / small n | avg win of reaching % | "
      "anchor Δ vs base % / trade [SE · MDE] | Δ month % | anchor stops → n a month |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for ln in LINES:
        for pn, (per, _a, _b) in PERIODS.items():
            G = [r for r in A if r["line"] == ln and r["period"] == per]
            if not G:
                continue
            nm = len({r["month"] for r in G})
            st = [r for r in G if r["base_cl"] == "stop"]
            for x in ANCHOR_XS:
                re_ = [r for r in G if float(r["mae_bps"]) >= 100.0 * x]
                rs = [r for r in re_ if r["base_cl"] == "stop"]
                rw = [r for r in re_ if r["base_cl"] == "win"]
                rsm = [r for r in re_ if r["base_cl"] == "small"]
                d = np.array([float(r[f"a{x}_pnl"]) - float(r["base_pnl"]) for r in G])
                pm = paired(d)
                n_st = sum(r[f"a{x}_cl"] == "stop" for r in G)
                bx = 100.0 * len(rs) / len(re_) if re_ else float("nan")
                aw = sum(float(r["base_pnl"]) for r in rw) / len(rw) / 25.0 if rw else float("nan")
                o(f"| {ln} · {pn} | {x} | {len(G)} | {len(st)} | {len(re_)} | {len(rs)} ({u(100.0 * len(rs) / len(st), 0) if st else 'n/a'} %) | {u(bx, 1)} | {len(rw)} / {len(rsm)} | "
                  f"{f(aw)} | {f(pm[0] / 25.0, 3)} [{u(pm[1] / 25.0, 3)} · {u(pm[2] / 25.0, 3)}] | {f(d.sum() / 25.0 / nm)} | {u(len(st) / nm, 1)} → {u(n_st / nm, 1)} |")
    return "\n".join(W) + "\n"


def main(d: str, out: str):
    rows = read_rows(f"{d}/rows.csv")
    S = np.load(f"{d}/samples.npz")["S"]
    txt = read(rows, S)
    if os.path.exists(f"{d}/anchor.csv"):
        txt += read_anchor(list(csv.DictReader(open(f"{d}/anchor.csv", encoding="utf-8"))))
    open(out, "w", encoding="utf-8").write(txt)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
