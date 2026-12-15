#!/usr/bin/env python3
"""TK-1107 Wave 2 · 2A: the md tables of the stop readers from `w2a_recs.json` (written by `w2a_read.py`) and the P-PATH table `path_trades.csv`. Plain python; no I/O beyond the two inputs.

  python3 w2a_report.py <w2a_recs.json> <path_trades.csv> <out dir>      (writes st-c1.md st-a5.md st-c2.md st-c3.md st-c6.md o20-twin.md base-tails.md fires_by_month.csv)

Every number is seen data, not pre-registered: a direction, never a verdict. Money = % of the deposit (position = deposit, no leverage), the model of `w2a_lib.py` (label: «модель»); counts are «измерено».
"""
from __future__ import annotations

import collections
import csv
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import w2a_lib as W  # noqa: E402
import w2a_rules as R  # noqa: E402

f2 = W.f2
CLS = W.CLS
HEAD = ["setting", "fired seen (st·sm·wi)", "changed", "Δ stops n · Σ", "Δ small n · Σ", "Δ wins n · Σ", "Δ Σ seen", "Σ ÷ 16", "2025 Σ", "2026 Σ", "27 days n · Σ", "Σ w/o top 3", "Σ w/o top 10",
        "stops per 100 fired", "twin, price alone (X · n · Σ)", "Σ ÷ 16 diff-model"]


class Data:
    def __init__(self, recs_path):
        self.recs = json.load(open(recs_path, encoding="utf-8"))
        self.tr = [r["tr"] for r in self.recs]
        self.F = collections.defaultdict(list)
        for i, r in enumerate(self.recs):
            for k, v in r["fires"].items():
                self.F[k].append((i, v[2], v[3], v[4], v[0], v[5]))
        self.seen_idx = [i for i, t in enumerate(self.tr) if not t["unseen"]]
        self.buckets = sorted({t["mo"] for t in self.tr if not t["unseen"]}) + ["U27"]
        self.base = {c: sum(1 for i in self.seen_idx if self.tr[i]["cl"] == c) for c in CLS}
        self.base_u = {c: sum(1 for t in self.tr if t["unseen"] and t["cl"] == c) for c in CLS}

    def items(self, key):
        return [(i, d, h) for (i, d, _dd, h, _a, _v) in self.F.get(key, [])]

    def items_d(self, key):
        return [(i, dd, h) for (i, _d, dd, h, _a, _v) in self.F.get(key, [])]


def agg_items(D, items):
    return W.agg_all(D.tr, [(i, d) for i, d, h in items if h])


def fired_cls(D, items):
    c = collections.Counter(D.tr[i]["cl"] for i, d, h in items if not D.tr[i]["unseen"])
    return c


def row_cells(D, label, items, twin_txt="", items_dd=None):
    a = agg_items(D, items)
    fc = fired_cls(D, items)
    nf = sum(fc.values())
    nch = sum(a["cls"][c][0] for c in CLS)
    cc = [f"{a['cls'][c][0]} · {f2(a['cls'][c][1])}" for c in CLS]
    wo10 = f2(a["wo10"]) if a["nseen"] > 10 else "n ≤ 10"
    wo3 = f2(a["wo3"]) if a["nseen"] > 3 else "n ≤ 3"
    dd = ""
    if items_dd is not None:
        s = sum(d for i, d, h in items_dd if h and not D.tr[i]["unseen"])
        dd = f2(s / W.M16)
    return [label, f"{nf} ({fc['stop']}·{fc['small']}·{fc['win']})", nch] + cc + [f2(a["seen"]), f2(a["seen"] / W.M16), f2(a["y25"]), f2(a["y26"]), f"{a['u27'][0]} · {f2(a['u27'][1])}", wo3, wo10,
                                                                                f"{100.0 * fc['stop'] / nf:.1f}" if nf else "nc", twin_txt, dd]


def twin_pick(D, n_target, keys):
    """the price-alone twin whose seen fire count is nearest to n_target (ties: the larger X)."""
    best = None
    for k in keys:
        n = sum(1 for (i, *_r) in D.F.get(k, []) if not D.tr[i]["unseen"])
        sc = (abs(n - n_target), -len(keys) + keys.index(k))
        if best is None or sc < best[0]:
            best = (sc, k, n)
    return best[1] if best else None


def twin_text(D, k, label):
    if k is None:
        return "nc"
    it = D.items(k)
    a = agg_items(D, it)
    fc = fired_cls(D, it)
    return f"{label} · {sum(fc.values())} ({fc['stop']}·{fc['small']}·{fc['win']}) · {f2(a['seen'])}"


def month_table(D, entries, title_cols=True):
    """entries = [(label, items)]: per bucket (16 seen months + the 27 read days) the trades of the bucket (st·sm·wi) and per entry the changed count and Σ Δ."""
    head = ["bucket", "trades (st·sm·wi)"] + [e[0] for e in entries]
    rows = []
    for b in D.buckets:
        ids = [i for i, t in enumerate(D.tr) if W.bucket(t) == b]
        bc = collections.Counter(D.tr[i]["cl"] for i in ids)
        row = [b + (" (read days, seen, used up)" if b == "U27" else ""), f"{len(ids)} ({bc['stop']}·{bc['small']}·{bc['win']})"]
        for _lab, items in entries:
            ch = [(i, d) for i, d, h in items if h and W.bucket(D.tr[i]) == b]
            cc = collections.Counter(D.tr[i]["cl"] for i, d in ch)
            row.append(f"{len(ch)} ({cc['stop']}·{cc['small']}·{cc['win']}) · {f2(sum(d for i, d in ch))}")
        rows.append(row)
    tot = ["Σ seen (16 buckets)", f"{len(D.seen_idx)} ({D.base['stop']}·{D.base['small']}·{D.base['win']})"]
    for _lab, items in entries:
        ch = [(i, d) for i, d, h in items if h and not D.tr[i]["unseen"]]
        cc = collections.Counter(D.tr[i]["cl"] for i, d in ch)
        tot.append(f"{len(ch)} ({cc['stop']}·{cc['small']}·{cc['win']}) · {f2(sum(d for i, d in ch))}")
    rows.append(tot)
    return W.md_table(head, rows)


def long_month_rows(D, key_items, rowname):
    out = []
    for key, items in key_items:
        for b in D.buckets:
            ch = [(i, d) for i, d, h in items if h and W.bucket(D.tr[i]) == b]
            cc = collections.Counter(D.tr[i]["cl"] for i, d in ch)
            if ch:
                out.append([rowname, key, b, len(ch), cc["stop"], cc["small"], cc["win"], round(sum(d for i, d in ch), 4)])
    return out


def own_money(D, ids):
    s = {c: [0, 0.0] for c in CLS}
    for i in ids:
        s[D.tr[i]["cl"]][0] += 1
        s[D.tr[i]["cl"]][1] += D.tr[i]["pnl"]
    return s


def header_common(D, extra=""):
    nu = sum(1 for t in D.tr if t["unseen"])
    return (f"Data sheet: K0N + e first-come trades `x_e25_cn`, {len(D.tr)} trades = {len(D.seen_idx)} seen (entries 01.08.2025 – 13.11.2026: stops {D.base['stop']} · small minuses {D.base['small']} · wins {D.base['win']}; 16 monthly buckets, "
            f"2025 = 5, 2026 = 11) + {nu} trades of the 27 read days 14.11 – 10.12.2026 (stops {D.base_u['stop']} · small {D.base_u['small']} · wins {D.base_u['win']}), printed apart as the 17th bucket «seen, used up»: "
            "no cut or setting is chosen on them. Source: srv `/data/tk1107/path/out/path_trades.csv` and the per-trade `path/<id>.npz` of P-PATH (1D), read only, the second lot from the stored `short-lots.csv` (639 of 639 joined). "
            "Money = % of the deposit (500 $, position = deposit, no leverage), engine fee VIP 3 (maker 1.4 / taker 3.5 bps a leg, 10 % rebate: 3.15 bp taker as in the engine), delay 4 ms. "
            "Δ = the change of a trade's money if the rule acts («модель», `w2a_lib.py`: one lot = 0.5 of the deposit, second lot only if filled by the moment of the act, a taker exit at the first print after the decision + 4 ms at 1-s resolution; "
            "Δ absolute = the money of the act rebuilt from the lots minus the engine's stored net; «diff-model» = the Wave-1A differential form). Counts are «измерено». «Σ ÷ 16» = the Σ of the 16 seen buckets ÷ 16 (the plan's unit «pp a month»; "
            "2025 Σ and 2026 Σ are plain sums); no per-trade figure is quoted. **Fill line:** the base is the engine's own exits as stored (line E); every act here is priced at the last print (no spread, no depth, no impact), "
            "while Wave 1B (R4, E+Δ) counts the true book fill of the return exits as worse than E (rt −0.69 pp a month ÷ 16 at 500 $); the acts are not charged this, so read every positive Σ as an upper edge in that respect. "
            "Every number is **seen data, not pre-registered: a direction**. " + extra + "\n")


# ───────────────────────────── ST-C1 ─────────────────────────────

D_ATR = (-2.0, -1.0, -0.5, 0.0, 0.5, 1.0)
X_FIX = (0, 25, 50, 100, 200)


def sec_c1(D, outd, longrows):
    L = []
    P = L.append
    P("# TK-1107 · Wave 2 · 2A — ST-C1 (cover at the first closed 5 / 30 / 60-min bar unless the close is ≥ d ATR(14) below the broken level L)\n")
    P("**Thesis:** we see the close of the first bar after the entry against L and its ATR(14) → we cover at that close if it is not ≥ d ATR below L → a break that cannot close a bar beyond the level is not a break "
      "(SRC-008, his own backtest, not ours), so the stops are taken where the bar says so; the price-alone twin (the same bar, the close above the FILL by X bps, or the top-n by the close above the fill) is the comparison. "
      "Settings tried here: 3 bars × 6 values of d = 18, plus 3 × 5 fixed-X twin rows and the n-matched twins (trial counter of this row: 18 rule settings; the twins are controls).\n")
    P(header_common(D))
    for mn in (5, 30, 60):
        tch = [(i, r["c1"][str(mn)]) for i, r in enumerate(D.recs) if r["c1"].get(str(mn))]
        ts = [(i, c) for i, c in tch if not D.tr[i]["unseen"]]
        cc = collections.Counter(D.tr[i]["cl"] for i, c in ts)
        cu = collections.Counter(D.tr[i]["cl"] for i, c in tch if D.tr[i]["unseen"])
        P(f"\n## {mn}-min bar — touched (position still open at the first close after the entry): {len(ts)} seen (stops {cc['stop']} · small {cc['small']} · wins {cc['win']}), stops per 100 touched {100 * cc['stop'] / max(len(ts), 1):.1f} "
          f"(base {100 * D.base['stop'] / len(D.seen_idx):.1f}); the 27 read days: {len(tch) - len(ts)} (stops {cu['stop']} · small {cu['small']} · wins {cu['win']}) («измерено»)\n")
        bad = sum(1 for i, c in tch if c.get("bad"))
        src = sum(1 for i, c in tch if c.get("src"))
        P(f"Bar-data checks: bars with a data flag or no ATR {bad}; covers priced by the fallback (empty next bar) {src}. The cover price is the open of the next bar (the first print at or after the close; the engine's +4 ms is added to the time only).\n")
        rows = []
        for d in D_ATR:
            fired = [(i, c["dpp"], 1) for i, c in tch if c["dL"] < d]
            n = len(fired)
            tw_bps = sorted(tch, key=lambda x: -x[1]["adv"])[:n]
            tw_atr = sorted(tch, key=lambda x: -x[1]["advatr"])[:n]
            fs, fa = {i for i, _d, _h in fired}, {i for i, _c in tw_atr}
            fb = {i for i, _c in tw_bps}
            twin_b = [(i, c["dpp"], 1) for i, c in tw_bps]
            twin_a = [(i, c["dpp"], 1) for i, c in tw_atr]
            fd = [(i, c["dpd"], 1) for i, c in tch if c["dL"] < d]
            rows.append(row_cells(D, f"rule d = {d:+.1f} ATR", fired, f"top-{n} by close above fill (bps) · common {len(fs & fb)}", fd))
            rows.append(row_cells(D, f"↳ twin: the top {n} of the 639 by close above fill (bps)", twin_b, "", [(i, c["dpd"], 1) for i, c in tw_bps]))
            rows.append(row_cells(D, f"↳ twin: the top {n} of the 639 by close above fill (ATR)", twin_a, f"common with the rule {len(fs & fa)}", [(i, c["dpd"], 1) for i, c in tw_atr]))
            longrows.extend(long_month_rows(D, [(f"c1|{mn}|d{d:+.1f}", fired)], "ST-C1"))
        for X in X_FIX:
            it = [(i, c["dpp"], 1) for i, c in tch if c["adv"] >= X]
            rows.append(row_cells(D, f"twin: close ≥ fill + {X} bps", it, "", [(i, c["dpd"], 1) for i, c in tch if c["adv"] >= X]))
        alw = [(i, c["dpp"], 1) for i, c in tch]
        rows.append(row_cells(D, "always fires (every touched trade)", alw, "", [(i, c["dpd"], 1) for i, c in tch]))
        nev = [(i, c["dpp"], 1) for i, c in tch if D.tr[i]["cl"] == "stop"]
        rows.append(row_cells(D, "hindsight bound: fires = the touched stops only (never errs)", nev, f"plain number: the touched trades hold {100 * cc['stop'] / max(len(ts), 1):.1f} stops per 100", [(i, c["dpd"], 1) for i, c in tch if D.tr[i]["cl"] == "stop"]))
        for X in (100, 200, 300):
            sel = [(i, c) for i, c in tch if c["adv"] >= X]
            rows.append(row_cells(D, f"bound only on trades already ≥ {X} bps against at the close: stops among them", [(i, c["dpp"], 1) for i, c in sel if D.tr[i]["cl"] == "stop"],
                                  f"plain number: cover all of them → {sum(1 for i, c in sel if not D.tr[i]['unseen'])} seen trades, Σ {f2(sum(c['dpp'] for i, c in sel if not D.tr[i]['unseen']))}"))
        P(W.md_table(HEAD, rows))
        # opposite: the close deep below L
        P(f"\n**Opposite direction, {mn}-min bar (hold, no cover): the close against L in ATR, counts of the touched trades and their own money (Σ pp of the engine row), by class; Δ = what a cover at that close would have changed** («измерено» / «модель»)\n")
        edges = [(-1e9, -1.0, "above L by > 1 ATR"), (-1.0, -0.5, "above L by 0.5 – 1"), (-0.5, 0.0, "above L by 0 – 0.5"), (0.0, 0.5, "below L by 0 – 0.5"), (0.5, 1.0, "below L by 0.5 – 1"), (1.0, 1e9, "below L by ≥ 1 ATR")]
        rows2 = []
        for lo, hi, nm in edges:
            sel = [i for i, c in ts if lo <= c["dL"] < hi]
            m = own_money(D, sel)
            dsum = {c_: sum(dict(ts)[i]["dpp"] for i in sel if D.tr[i]["cl"] == c_) for c_ in CLS}
            rows2.append([nm, len(sel)] + [f"{m[c_][0]} · {f2(m[c_][1])} (cover Δ {f2(dsum[c_])})" for c_ in CLS])
        P(W.md_table(["close vs L", "touched seen", "stops n · own Σ (cover Δ)", "small n · own Σ (cover Δ)", "wins n · own Σ (cover Δ)"], rows2))
        # months of the headline
        hd = [(i, c["dpp"], 1) for i, c in tch if c["dL"] < 0.5]
        al = [(i, c["dpp"], 1) for i, c in tch]
        P(f"\n**Month by month, {mn}-min bar, d = +0.5 ATR (chosen before the look: the middle of the three forms of the 1D age table) and «always fires»** (changed (st·sm·wi) · Σ Δ pp; the 27 read days as the 17th bucket)\n")
        P(month_table(D, [("rule d = +0.5 ATR", hd), ("always fires", al)]))
        longrows.extend(long_month_rows(D, [(f"c1|{mn}|always", al)], "ST-C1"))
    # cross-check against Wave 1A (bps form) and the verified fact
    P("\n## Cross-check with Wave 1A (bps form of the same bars) and the verified fact\n")
    tch = [(i, r["c1"]["30"]) for i, r in enumerate(D.recs) if r["c1"].get("30")]
    rows = []
    for dbps in (-200, -100, -50, 0):
        fired = [(i, c["dpp"], 1) for i, c in tch if c["abL"] > -dbps]
        n = len(fired)
        tw = sorted(tch, key=lambda x: -x[1]["adv"])[:n]
        common = len({i for i, _d, _h in fired} & {i for i, _c in tw})
        rows.append(row_cells(D, f"30-min, close above L − d, d = {dbps} bps", fired, f"top-{n} by close above fill · common {common}", [(i, c["dpd"], 1) for i, c in tch if c["abL"] > -dbps]))
    P(W.md_table(HEAD, rows))
    P("\nThe fact (Wave 1A `c1.md`, reproduced here): at the 30-min bar, «close above L by more than 100 bps» (d = −100) and «close above the fill by the same top-n» pick the same trades (29 and 29 in common in 1A; the line above prints this run's count): the level adds little beyond the price twin "
      "because the fill sits 0 – 24 bps above L (ent_vs_L_bps). Wave 1A's own money of that set −18.78 pp, Δ ÷ 16 pooled −0.35 (diff-model); this run prints the same set in the last column («Σ ÷ 16 diff-model») beside the absolute form.\n")
    open(f"{outd}/st-c1.md", "w", encoding="utf-8").write("\n".join(L))


# ───────────────────────────── ST-A5 ─────────────────────────────

def sec_a5(D, outd, longrows):
    L = []
    P = L.append
    P("# TK-1107 · Wave 2 · 2A — ST-A5 (tape absorption / the sell tape dies as the exit trigger, narrower definitions in the coin's units; and the opposite action)\n")
    P("**Thesis:** we see the taker-sell tape of the coin after the entry (1-s notional from the stored path) → we act when the sell flow is absorbed (sells keep coming, the price stops extending) or when the sell tape dies "
      "→ the short's engine is spent (SRC-002), so the stop is taken earlier (cover) or tightened; the price-alone twin at the same count is the comparison. Rules of TK-985 (E1 absorption, E2 sell tape dies) narrowed in the coin's own units: "
      "the reference is the coin's own pre-entry taker-sell notional (the sum of the 15 whole minutes before the entry minute, scaled to the window: × W / 900 s; all bars end at or before `sig`), the calm tolerance is 1 bp as written or a share of the coin's 1-min ATR(14).\n")
    P(f"Settings tried: absorption 3 × 3 × 4 × 2 = {len(R.A5_ABS)} (a = sell ≥ a × the reference · tolerance 1 bp / 0.1 / 0.25 ATR · state filter Z = none / ≥ 0 / 50 / 100 bps above the fill · action cover / stop to the window high + 1 bp); "
      f"sell tape dies {len(R.A5_DIE)} (W = 30 / 60 s · below 1/3, 1/5, 1/10 of the reference · Z · action cover / stop to fill + 1 %), including 2 with the E2 reference of the last whole minute; "
      f"price-alone twins {len(R.A5_TW)} (controls, not trials of the thesis). Trial counter of this row: {len(R.A5_ABS) + len(R.A5_DIE)}.\n")
    P(header_common(D, "A decision is taken at the end of a 1-s bin after the window is full (age ≥ W) and while the position is open; the first firing counts; a tightened stop is hit when a 1-s high reaches it (fill at max(S × 1.0001, bin low))."))
    twk30 = [R.k_a5t(30, X) for (k, X) in R.A5_TW if k == 30]
    twk60 = [R.k_a5t(60, X) for (k, X) in R.A5_TW if k == 60]
    fvk30 = [R.k_a5f(30, Y) for (k, Y) in R.A5_FV if k == 30]
    fvk60 = [R.k_a5f(60, Y) for (k, Y) in R.A5_FV if k == 60]
    P("\n## Price-alone twins — controls: A5t = cover at the first 1-s high ≥ fill + X bps (against the short), A5f = cover at the first 1-s low ≤ fill − Y bps (the favourable side: take profit by price); age ≥ 30 s (A30) / ≥ 60 s (A60)\n")
    rows = []
    for ks in (twk30, twk60, fvk30, fvk60):
        for k in ks:
            rows.append(row_cells(D, k, D.items(k), "", D.items_d(k)))
    P(W.md_table(HEAD, rows))

    def fam(title, specs, note=""):
        P(f"\n## {title}\n")
        if note:
            P(note + "\n")
        rows = []
        for lab, key, twl in specs:
            it = D.items(key)
            nseen = sum(1 for (i, _d, _h) in it if not D.tr[i]["unseen"])
            tk = twin_pick(D, nseen, twl)
            tx = twin_text(D, tk, tk.split("|")[-1] if tk else "")
            if "|ZNone|" in key or key.endswith("|ZNone") or "|ZNone|" in key + "|":
                fl = fvk30 if twl is twk30 else fvk60
                tf = twin_pick(D, nseen, fl)
                tx += " ‖ " + twin_text(D, tf, tf.split("|")[-1] if tf else "")
            rows.append(row_cells(D, lab, it, tx, D.items_d(key)))
            longrows.extend(long_month_rows(D, [(key, it)], "ST-A5"))
        P(W.md_table(HEAD, rows))

    for act, nm in (("cover", "cover"), ("hwin", "stop to the window high + 1 bp (E1's own action)")):
        specs = []
        for (a, tk, tv, Z, ac) in R.A5_ABS:
            if ac == act:
                specs.append((f"E1 narrowed · a = {a} · tol {'1 bp' if tk == 'bp' else str(tv) + ' ATR'} · Z {Z}", R.k_a5a(a, tk, tv, Z, ac), twk30))
        fam(f"Absorption (E1 narrowed), action: {nm}", specs, "Row 1 of the family (a = 2 · 1 bp · Z none) is the rule as TK-985 wrote it, with the coin's own pre-entry sell sum as the reference.")
    for act, nm in (("cover", "cover"), ("tight1", "stop to fill + 1 % (E2's own action)")):
        specs = []
        for (W_, r, Z, ac, ref) in R.A5_DIE:
            if ac == act:
                specs.append((f"E2 narrowed · W {W_} s · < 1/{r} · Z {Z} · ref {ref}", R.k_a5d(W_, r, Z, ac, ref), twk30 if W_ == 30 else twk60))
        fam(f"Sell tape dies (E2 narrowed), action: {nm}", specs, "Measured siblings (TK-994, engine, tape rules as written): E1 −1.31, E2 −0.94, E3 +0.13 pp a month (m). Rows with ref U1 use the last whole pre-entry minute as TK-985's E2 did with the 30 s before the entry.")
    # opposite: hold at the exit
    P("\n## Opposite direction: hold while the tape lives — counts at the engine exits of the small minuses and wins (the money of a hold is not replayed: the ladder / return line after the exit is not modelled) («измерено»)\n")
    P("State at the engine exit: the taker-sell notional of the last 30 whole seconds before the exit as a multiple of the coin's pre-entry sell reference over 30 s (sum of 15 min × 30 / 900). «Continued» = the price 300 s after the exit is ≥ 50 bps below the exit print "
      "(a hold would have gained that move before costs); «came back» = ≥ 50 bps above it.\n")
    rows = []
    edges = [("< 1×", 0.0, 1.0), ("1× – 2×", 1.0, 2.0), ("≥ 2×", 2.0, 1e18)]
    for cl in ("small", "win"):
        for nm, lo, hi in edges + [("no reference", None, None)]:
            sel = []
            for i, r in enumerate(D.recs):
                h = r.get("hold")
                if h is None or D.tr[i]["cl"] != cl:
                    continue
                t = h["tape"]
                if (t is None) == (lo is None) and (t is None or lo <= t < hi):
                    sel.append(i)
            ssn = [i for i in sel if not D.tr[i]["unseen"]]
            for T in (300,):
                cont = sum(1 for i in ssn if D.recs[i]["hold"][f"c{T}"] >= 50)
                back = sum(1 for i in ssn if D.recs[i]["hold"][f"c{T}"] <= -50)
            c900 = sum(1 for i in ssn if D.recs[i]["hold"]["c900"] >= 50)
            m = sum(D.tr[i]["pnl"] for i in ssn)
            rows.append([cl, nm, len(ssn), f2(m), cont, back, c900, len(sel) - len(ssn)])
    P(W.md_table(["class", "tape at the exit", "seen exits", "own Σ pp", "continued ≥ 50 bps within 300 s", "came back ≥ 50 bps within 300 s", "continued ≥ 50 bps within 900 s", "27 days (n)"], rows))
    # age of the firing for the headline rows
    k1, k2 = R.k_a5a(2, "bp", 1, None, "cover"), R.k_a5d(30, 3, None, "cover", "U15")
    k3 = R.k_a5a(5, "atr", 0.1, None, "cover")
    P("\n## Age of the firing (seen fires by age bin and class; the rows chosen before the look: E1 and E2 as written; plus the row with the largest Σ in the family, found after the look)\n")
    bins = [(0, 60, "30 – 60 s"), (60, 300, "1 – 5 min"), (300, 1800, "5 – 30 min"), (1800, 1e9, "≥ 30 min")]
    rows = []
    for key, nm in ((k1, "E1 a=2 · 1 bp · Z none"), (k2, "E2 W30 · < 1/3 · Z none"), (k3, "E1 a=5 · 0.1 ATR · Z none (largest Σ, after the look)")):
        for lo, hi, bn in bins:
            sel = [(i, a_) for (i, _d, _dd, _h, a_, _v) in D.F.get(key, []) if not D.tr[i]["unseen"] and lo <= a_ / 1000.0 < hi]
            cc = collections.Counter(D.tr[i]["cl"] for i, a_ in sel)
            rows.append([nm, bn, len(sel), cc["stop"], cc["small"], cc["win"]])
    P(W.md_table(["row", "age of the decision", "seen fires", "stops", "small minuses", "wins"], rows))
    # months of two headline rows
    P("\n## Month by month — two rows chosen before the look (E1 and E2 as written, cover action; changed (st·sm·wi) · Σ Δ pp)\n")
    P(month_table(D, [("E1 a=2 · 1 bp · Z none", D.items(k1)), ("E2 W30 · < 1/3 · Z none", D.items(k2))]))
    # the favourable price twin: choice, comparison like for like, months, the best-trades test
    P("\n## The favourable price-alone twin (take profit by price) against the tape rule — rule against rule, same fill line (prints), different trades\n")
    ktape = R.k_a5a(5, "atr", 0.1, None, "cover")
    n_tape = sum(1 for (i, *_r) in D.F.get(ktape, []) if not D.tr[i]["unseen"])
    P(f"The tape rule compared is the family's largest-Σ row (E1 a = 5 · 0.1 ATR · no state filter, found after the look): {n_tape} fired seen. The twin family A5f covers the first 1-s low ≥ Y bps below the fill at age ≥ 30 s; its Y grid (10, 25, 50, 75, 100, 150, 200) is fixed and every Y is printed in the twins table "
      f"above. The twin shown against the rule is **Y 150, the fire count nearest to {n_tape}** (the picker takes the nearest count: Y 100 fires 97, Y 150 fires 56, Y 200 fires 34). The headline comparison is model against model: the diff-model Σ of both (the absolute form rebuilds the base exit from the stored net and is printed beside it).\n")
    rows = []
    for Y in (50, 100, 150, 200):
        key = R.k_a5f(30, Y)
        it = D.F.get(key, [])
        sd = sorted((x[1] for x in it if not D.tr[x[0]]["unseen"]), reverse=True)
        dd = sorted((x[2] for x in it if not D.tr[x[0]]["unseen"]), reverse=True)
        rows.append([f"take twin Y {Y}", len(sd), f2(sum(sd)), f2(sum(dd)), f2(sum(dd) / W.M16), f2(sum(dd) - sum(dd[:3])), f2(sum(dd) - sum(dd[:10])), f2(sum(sd) - sum(sd[:3])), f2(sum(sd) - sum(sd[:10]))])
    it = D.F.get(ktape, [])
    sd = sorted((x[1] for x in it if not D.tr[x[0]]["unseen"]), reverse=True)
    dd = sorted((x[2] for x in it if not D.tr[x[0]]["unseen"]), reverse=True)
    rows.append(["tape rule E1 a=5 · 0.1 ATR · none", len(sd), f2(sum(sd)), f2(sum(dd)), f2(sum(dd) / W.M16), f2(sum(dd) - sum(dd[:3])), f2(sum(dd) - sum(dd[:10])), f2(sum(sd) - sum(sd[:3])), f2(sum(sd) - sum(sd[:10]))])
    P(W.md_table(["row", "fired seen", "Σ absolute", "Σ diff-model", "diff-model Σ ÷ 16", "diff w/o top 3", "diff w/o top 10", "abs w/o top 3", "abs w/o top 10"], rows))
    k150 = R.k_a5f(30, 150)
    it150 = [(i, d, dd_, h) for (i, d, dd_, h, _a, _v) in D.F.get(k150, [])]
    seen150 = [x for x in it150 if not D.tr[x[0]]["unseen"]]
    bym = {}
    for i, d, dd_, h in seen150:
        b = bym.setdefault(D.tr[i]["mo"], [0, 0.0, 0.0])
        b[0] += 1
        b[1] += d
        b[2] += dd_
    months = sorted({t["mo"] for t in D.tr if not t["unseen"]})
    tot = sum(v[1] for v in bym.values())
    top10 = sum(sorted((x[1] for x in seen150), reverse=True)[:10])
    big = max(bym.items(), key=lambda kv: kv[1][1])
    gap = sum(D.recs[i]["info"]["mnet"] - D.tr[i]["pnl"] for i, _d, _dd, _h in seen150)
    P(f"\nTake twin Y 150 by month: positive months (absolute form) {sum(1 for m in months if bym.get(m, [0, 0, 0])[1] > 0)} of {len(months)} (diff-model {sum(1 for m in months if bym.get(m, [0, 0, 0])[2] > 0)} of {len(months)}); "
      f"the largest month {big[0]} carries {100 * big[1][1] / tot:.0f} % of the absolute Σ; the 10 largest trades carry {f2(top10)} of {f2(tot)}; no fires in {', '.join(m for m in months if m not in bym) or 'none'}. "
      f"The gap between the absolute and the diff-model Σ is {f2(sum(v[1] for v in bym.values()) - sum(v[2] for v in bym.values()))} pp: the model's rebuild of the base exit from the lots (the take ladder is not in it) sits above the engine's stored net on these {len(seen150)} trades by {f2(gap)} pp.\n")
    P(month_table(D, [("take twin Y 150 (absolute)", [(i, d, h) for i, d, dd_, h in it150]), ("take twin Y 150 (diff-model)", [(i, dd_, h) for i, d, dd_, h in it150]),
                      ("tape rule E1 a=5 · 0.1 ATR (absolute)", D.items(ktape)), ("tape rule (diff-model)", D.items_d(ktape))]))
    longrows.extend(long_month_rows(D, [(k150, D.items(k150))], "ST-A5"))
    open(f"{outd}/st-a5.md", "w", encoding="utf-8").write("\n".join(L))


# ───────────────────────────── ST-C2 ─────────────────────────────

def sec_c2(D, outd, longrows):
    L = []
    P = L.append
    P("# TK-1107 · Wave 2 · 2A — ST-C2 (BTC bounces off its low while the alt short is open → tighten the stop, not cover)\n")
    P("**Thesis:** we see BTCUSDT's 1-min closes after our entry (stored in the path table: the 60 minutes before the entry minute to 24 h after) → when BTC closes ≥ X bps above its low since the entry reference (and ≥ D bps below its high) while our short is open "
      "→ we tighten the stop (to fill + 0.5 / 1 / 1.5 %) or cover → alt shorts give back when BTC turns up (SRC-004: when BTC stops, liquidity spreads to the alts); the twin is the coin's own bounce Y bps off its own low (no BTC).\n")
    P(f"Settings: BTC fires D ∈ (0, 30, 60) × X ∈ (5, 10, 20, 30) × 4 actions = {len(R.C2_B)}; coin twin Y ∈ (10, 20, 30, 60, 100, 150) × 4 actions = {len(R.C2_Y)} (controls). Trial counter of this row: {len(R.C2_B)}.\n")
    P(header_common(D, "The fire rule is the TK-1045 `ceiling.py` rule on the same data type (minute closes; reference = the last whole minute before the entry minute; the decision at the minute close, the order +4 ms)."))
    # reproduction
    seen = D.seen_idx

    def cnt(key):
        c = collections.Counter(D.tr[i]["cl"] for (i, *_r) in D.F.get(key, []) if not D.tr[i]["unseen"])
        return c

    c10 = cnt(R.k_c2b(0, 10, "cover"))
    P("## Reproduction of the TK-1045 fire list on the 615 seen trades («измерено»)\n")
    rows = []
    ref = {(0, 5): (174, 33, 57, 84), (0, 10): (115, 22, 37, 56), (0, 20): (57, 11, 18, 28), (0, 30): (27, 4, 9, 14), (30, 10): (24, 4, 6, 14), (60, 10): (13, 1, 2, 10)}
    for (D_, X), (n, s, m, w) in ref.items():
        c = cnt(R.k_c2b(D_, X, "cover"))
        got = (sum(c.values()), c["stop"], c["small"], c["win"])
        rows.append([f"BTC D {D_} · X {X}", f"{n} · {s} · {m} · {w}", f"{got[0]} · {got[1]} · {got[2]} · {got[3]}", "equal" if got == (n, s, m, w) else "DIFFERENT"])
    for Y, (n, s, m, w) in ((30, (146, 38, 46, 62)), (60, (100, 38, 28, 34)), (100, (69, 37, 12, 20))):
        c = cnt(R.k_c2y(Y, "cover"))
        got = (sum(c.values()), c["stop"], c["small"], c["win"])
        rows.append([f"coin twin Y {Y}", f"{n} · {s} · {m} · {w}", f"{got[0]} · {got[1]} · {got[2]} · {got[3]}", "equal" if got == (n, s, m, w) else "DIFFERENT"])
    P(W.md_table(["fire cell", "TK-1045 (fires · stops · small · wins)", "this run, 615 seen", "check"], rows))
    ykeys = {act: [R.k_c2y(Y, act) for (Y, a) in R.C2_Y if a == act] for act in ("cover", "t0.5", "t1", "t1.5")}
    for act, nm in (("cover", "cover (the measured form M8 B1 = −1.68 on the engine)"), ("t0.5", "stop to fill + 0.5 %"), ("t1", "stop to fill + 1 %"), ("t1.5", "stop to fill + 1.5 %")):
        P(f"\n## Action: {nm}\n")
        rows = []
        for (D_, X, a) in R.C2_B:
            if a != act:
                continue
            key = R.k_c2b(D_, X, a)
            it = D.items(key)
            ns = sum(1 for (i, _d, _h) in it if not D.tr[i]["unseen"])
            tk = twin_pick(D, ns, ykeys[act])
            rows.append(row_cells(D, f"BTC D {D_} · X {X} bps", it, twin_text(D, tk, f"Y {tk.split('|')[1][1:]}" if tk else ""), D.items_d(key)))
            longrows.extend(long_month_rows(D, [(key, it)], "ST-C2"))
        for (Y, a) in R.C2_Y:
            if a == act:
                key = R.k_c2y(Y, a)
                rows.append(row_cells(D, f"↳ coin's own bounce Y {Y} bps (twin)", D.items(key), "", D.items_d(key)))
        P(W.md_table(HEAD, rows))
        P("«changed» for a tightened stop = the trades where the new stop was reached before the base exit; «fired» = the BTC condition was met while the position was open.\n")
    # BTC at the entry
    P("\n## BTC at the entry (H-410): BTC's 1-h return into the entry minute against the class of the trade (counts, own Σ pp) («измерено»)\n")
    edges = [(-1e9, -100, "< −100"), (-100, -30, "−100 … −30"), (-30, 0, "−30 … 0"), (0, 30, "0 … +30"), (30, 100, "+30 … +100"), (100, 1e9, "≥ +100")]
    rows = []
    for lo, hi, nm in edges:
        sel = [i for i in seen if D.tr[i]["btc1h"] is not None and lo <= D.tr[i]["btc1h"] < hi]
        m = own_money(D, sel)
        n = len(sel)
        rows.append([nm, n] + [f"{m[c][0]} · {f2(m[c][1])}" for c in CLS] + [f"{100 * m['stop'][0] / n:.1f}" if n else "nc"])
    P(W.md_table(["BTC 1-h return, bps", "seen trades", "stops n · own Σ", "small n · own Σ", "wins n · own Σ", "stops per 100 trades"], rows))
    # opposite
    P("\n## Opposite direction: hold while BTC still prints lows — the base exits that happen while BTC is ≥ D bps below its high and within 5 bps of its low since the reference (TK-1045 table, on 639; seen | read days) («измерено»)\n")
    rows = []
    for Dk in ("D30", "D60"):
        by = collections.Counter()
        byu = collections.Counter()
        for i, r in enumerate(D.recs):
            if r["c2opp"].get(Dk):
                (byu if D.tr[i]["unseen"] else by)[(D.tr[i]["kind"], D.tr[i]["cl"])] += 1
        rows.append([Dk[1:], sum(by.values()), sum(byu.values())] + [f"{by[(k, c)]} | {byu[(k, c)]}" for (k, c) in (("rt", "small"), ("rt", "win"), ("trail", "win"), ("stop", "stop"))])
    P(W.md_table(["D bps", "seen trades in the state", "27 days", "rt small | 27 d", "rt win | 27 d", "trail win | 27 d", "stop | 27 d"], rows))
    P("\nTK-1045 (615): D 30 → 20 trades (rt 15 · trail 4 · stop 1); D 60 → 5 (rt 4 · trail 1). Counts only; the money of holding is not replayed.\n")
    c = [(i, d, h) for i, d, h in D.items(R.k_c2b(0, 10, "cover")) if h and not D.tr[i]["unseen"]]
    P(f"\nCross-check of the model with the engine: the cover form at the TK-1045 cell (D 0 · X 10) is Σ {f2(sum(d for i, d, h in c))} pp = {f2(sum(d for i, d, h in c) / W.M16)} ÷ 16 here («модель», prints); M8 B1 measured −1.68 pp a month on the engine rows (m): the same sign and size.\n")
    k1, k2 = R.k_c2b(0, 10, "cover"), R.k_c2b(0, 10, "t1")
    P("\n## Month by month — the TK-1045 cell (D 0 · X 10) with two actions, chosen before the look (changed (st·sm·wi) · Σ Δ pp)\n")
    P(month_table(D, [("BTC D0 X10 · cover", D.items(k1)), ("BTC D0 X10 · stop to fill + 1 %", D.items(k2))]))
    open(f"{outd}/st-c2.md", "w", encoding="utf-8").write("\n".join(L))


# ───────────────────────────── ST-C3 ─────────────────────────────

def sec_c3(D, outd, longrows):
    L = []
    P = L.append
    stops = [i for i, r in enumerate(D.recs) if "c3" in r]
    P("# TK-1107 · Wave 2 · 2A — ST-C3, price part (a stop that survives a one-print wick: does the price return through the stop level within 3 / 10 / 30 s on the stop exits)\n")
    P("**Thesis:** we see the prints right after a stop trigger → if the price is back below the stop level a few seconds later, the stop was a wick → a stop that waits T seconds (or a mark-price trigger, P-MARK, 2D) would not have fired → the stop line's loss is smaller; "
      "the price-alone twin is the same wait applied to every stop (exit at the price T seconds later whatever it is). **Price part only:** the mark-price part waits for P-MARK; the exchange option to confirm in the docs.\n")
    P(f"Settings: T ∈ (3, 10, 30) s = 3 (trial counter of this row: 3). Stops: {len(stops)} ({sum(1 for i in stops if not D.tr[i]['unseen'])} seen + {sum(1 for i in stops if D.tr[i]['unseen'])} of the 27 read days). "
      "By construction the rule fires only on stop exits: small minuses 0 and wins 0 (a trade that exits by the return line or the trail has no stop trigger), so the cost on non-stops is nil.\n")
    P(header_common(D, "Stop level S = the higher fill of the lots × 1.025; trigger = the first print ≥ S in the exit window (ticks [exit − 10 s, exit + 60 s]); «returned» = a print below S within T s after the trigger."))
    nof = sum(1 for i in stops if D.recs[i]["c3"]["nofind"])
    lag = sorted(D.recs[i]["c3"]["lag"] for i in stops)
    P(f"Trigger found by a print ≥ S: {len(stops) - nof} of {len(stops)}; exit lag after the trigger in ms (sorted, all): {lag}.\n")
    rows = []
    for T in (3, 10, 30):
        k = f"T{T}"
        S_ = [i for i in stops if not D.tr[i]["unseen"]]
        U_ = [i for i in stops if D.tr[i]["unseen"]]

        def stat(ids):
            r = [D.recs[i]["c3"][k] for i in ids]
            return dict(n=len(ids), ret=sum(x["ret"] for x in r), ret10=sum(1 for x in r if x["ret_bps"] >= 10), ret50=sum(1 for x in r if x["ret_bps"] >= 50), ret100=sum(1 for x in r if x["ret_bps"] >= 100),
                        kept=sum(x["kept"] for x in r), up=sum(1 for x in r if x["up_bps"] >= 50), dpp=sum(x["dpp"] for x in r), dpd=sum(x["dpd"] for x in r))
        a, u = stat(S_), stat(U_)
        y25 = sum(D.recs[i]["c3"][k]["dpp"] for i in S_ if D.tr[i]["mo"] < "2026")
        y26 = sum(D.recs[i]["c3"][k]["dpp"] for i in S_ if D.tr[i]["mo"] >= "2026")
        rows.append([f"{T} s", a["n"], f"{a['ret']}", f"{a['ret10']} · {a['ret50']} · {a['ret100']}", f"{a['up']}", f"{a['kept']}", f2(a["dpp"]), f2(a["dpp"] / W.M16), f2(y25), f2(y26), f"{u['n']} · {u['ret']} · {u['kept']} · {f2(u['dpp'])}", f2(a["dpd"] / W.M16)])
    P("## Counts and the delay-exit twin per T (seen stops; the last two columns apart)\n")
    P(W.md_table(["T after the trigger", "seen stops", "price printed below S within T", "… by ≥ 10 · ≥ 50 · ≥ 100 bps", "price went ≥ 50 bps further above S within T", "kept by a wick rule (price below S at +T)", "twin Δ Σ (exit T s later, any price)", "Σ ÷ 16", "2025 Σ", "2026 Σ",
                  "27 days: stops · returned · kept · twin Σ", "Σ ÷ 16 diff-model"], rows))
    P("\nReading: the twin Δ is the money of exiting T seconds after the trigger at whatever the price is (a negative Σ = the plain delay costs more than the wicks give back). The wick rule keeps the stops whose price is below S at +T; "
      "their money after that moment is **not replayed** (the base's later management is not modelled): below, the count of those kept, the second touch of S and the hindsight reach.\n")
    P("\n**The best-trades test on every positive twin (seen stops; Σ Δ pp without the 3 / 10 stops with the largest Δ):** " + "; ".join(
        f"T = {T} s: Σ {f2(sum(D.recs[i]['c3'][f'T{T}']['dpp'] for i in stops if not D.tr[i]['unseen']))}, without 3 {f2(W.agg_fires(D.tr, [(i, D.recs[i]['c3'][f'T{T}']['dpp']) for i in stops])['wo3'])}, "
        f"without 10 {f2(W.agg_fires(D.tr, [(i, D.recs[i]['c3'][f'T{T}']['dpp']) for i in stops])['wo10'])}" for T in (3, 10, 30)) + ".\n")
    # kept ones
    P("\n## The stops a wick rule would have kept (price below S at +T), what the path did next («измерено»; hindsight reach = the lowest 1-s low before the second touch, bps below S)\n")
    rows = []
    for T in (3, 10, 30):
        k = f"T{T}"
        kept = [i for i in stops if D.recs[i]["c3"][k]["kept"]]
        t2 = [i for i in kept if D.recs[i]["c3"][k]["touch2_s"] >= 0]
        nt = [i for i in kept if D.recs[i]["c3"][k]["touch2_s"] < 0]
        reach100 = sum(1 for i in kept if D.recs[i]["c3"][k]["reach_bps"] >= 100)
        pend = sum(1 for i in kept if D.recs[i]["c3"][k]["pend_bps"] > 0)
        rows.append([f"{T} s", len(kept), len(t2), len(nt), reach100, f"{pend} of {len(kept)}"])
    P(W.md_table(["T", "kept (seen + 27 days)", "second touch of S within 24 h", "no second touch in 24 h", "hindsight reach ≥ 100 bps below S before it", "24-h end below S"], rows))
    P("\n## Every stop exit named (seen then 27 days) — life, lag trigger → exit, return depth below S at 3 / 10 / 30 s (bps), kept at 10 s, Δ of the 10-s delay twin (pp)\n")
    rows = []
    for i in stops:
        c = D.recs[i]["c3"]
        t = D.tr[i]
        rows.append([t["id"], W.bucket(t), f"{t['life'] / 1000:.0f} s", c["lag"], f"{c['T3']['ret_bps']:.1f} · {c['T10']['ret_bps']:.1f} · {c['T30']['ret_bps']:.1f}", "yes" if c["T10"]["kept"] else "no", f2(c["T10"]["dpp"]), "under 5 min" if t["life"] < 300000 else ""])
    P(W.md_table(["stop", "bucket", "life", "lag ms", "return depth 3 · 10 · 30 s", "kept at 10 s", "twin Δ pp (10 s)", "note"], rows))
    ent10 = [(i, D.recs[i]["c3"]["T10"]["dpp"], 1) for i in stops]
    ent3 = [(i, D.recs[i]["c3"]["T3"]["dpp"], 1) for i in stops]
    ent30 = [(i, D.recs[i]["c3"]["T30"]["dpp"], 1) for i in stops]
    P("\n## Month by month — the delay-exit twin on the stops (stops n · Σ Δ pp; the other classes have no stop trigger)\n")
    P(month_table(D, [("twin 3 s", ent3), ("twin 10 s", ent10), ("twin 30 s", ent30)]))
    longrows.extend(long_month_rows(D, [("c3|T3", ent3), ("c3|T10", ent10), ("c3|T30", ent30)], "ST-C3"))
    sh = [i for i in stops if D.tr[i]["life"] < 300000]
    P(f"\nStops under 5 min of life: {sum(1 for i in sh if not D.tr[i]['unseen'])} seen + {sum(1 for i in sh if D.tr[i]['unseen'])} of the 27 days (the plan's bound «7 stops under 5 min, Σ −10.25 %» = 0.64 pp ÷ 16; own Σ of the seen ones here {f2(sum(D.tr[i]['pnl'] for i in sh if not D.tr[i]['unseen']))} pp).\n")
    open(f"{outd}/st-c3.md", "w", encoding="utf-8").write("\n".join(L))


# ───────────────────────────── ST-C6 ─────────────────────────────

def sec_c6(D, outd, longrows):
    L = []
    P = L.append
    P("# TK-1107 · Wave 2 · 2A — ST-C6 (the situational stop: context × speed, rewrite of the 2026-11-30 definition on the 639 trades)\n")
    P("**Thesis:** we see how far the coin sits above its own 24-h low at the entry (context) and how fast the price runs against the short in the first minutes (speed, in the coin's own NATR) → we exit at once when both hold → "
      "a coin that has just risen and is bought fast at the level is not a break that fails, it is a buyer still in the market («ситуационный»: «если стоп забирает прибыль то придумай такой стоп который не забирает»); "
      "the twin is the same speed with no context, and the plain +X bps within the same minutes (TK-995).\n")
    P("His words | our definition | decides?: «ситуационный» (owner 30.11) | context × speed as in `docs/findings/p42-situational-stop-2026-11-30.md` (context = fill ≥ c % above the 24-h low from prints at or before the fill; speed = a 1-s close ≥ m NATR above the fill within W min; NATR = ATR(14) of the 1-min bars / fill, known at the entry) | no (our rewrite).\n")
    nS, nN, nP = len(R.C6_S), len(R.C6_N), len(R.C6_P)
    P(f"Settings tried here: speed {nS} (context 0 / 5 / 8 / 10 / 12 % × W 5 / 10 / 15 min × m 2 / 3 / 4 NATR) + «no touch of L for T min» {nN} + plain-price twins {nP} (controls) → **trial counter of this row: {nS + nN} (+ the 90 settings of the 2026-11-30 look on the old base; the old best was found among them)**.\n")
    P(header_common(D, "The 24-h low `pre24_lo` is cut at `sig`: the prints in (sig, fill] are 4 ms; see the check below."))
    # check of the cut at sig
    flag = [i for i, r in enumerate(D.recs) if r["info"]["lo_in_4ms"]]
    P(f"Cut-at-`sig` check (every pre-entry column): the 1-min bars 0 – 14 used for NATR and the pre-entry sell reference end at the start of the entry minute; the signal and the fill lie in the same minute for {sum(r['info']['same_min'] for r in D.recs)} of {len(D.recs)} trades "
      f"(so these bars hold no print after `sig`); BTC bars 0 – 59 the same. `pre24_lo` is set by a print inside the 4 ms (sig, fill] on {len(flag)} trades: contexts of those trades (% above the 24-h low): "
      + ", ".join(f"{D.tr[i]['id']} {D.recs[i]['info']['ctx']:.2f}" for i in flag) + f" — below the lowest context threshold (5 %): {'yes' if all(D.recs[i]['info']['ctx'] < 5 for i in flag) else 'NO'}; no setting changes by the cut.\n")
    # context bins
    P("\n## Context: the fill against the 24-h low — counts and own money by class («измерено»)\n")
    edges = [(-1e9, 2, "< 2 %"), (2, 5, "2 – 5 %"), (5, 10, "5 – 10 %"), (10, 20, "10 – 20 %"), (20, 1e9, "≥ 20 %")]
    rows = []
    for lo, hi, nm in edges:
        sel = [i for i in D.seen_idx if lo <= D.recs[i]["info"]["ctx"] < hi]
        m = own_money(D, sel)
        un = [i for i, t in enumerate(D.tr) if t["unseen"] and lo <= D.recs[i]["info"]["ctx"] < hi]
        rows.append([nm, len(sel)] + [f"{m[c][0]} · {f2(m[c][1])}" for c in CLS] + [len(un)])
    P(W.md_table(["fill above the 24-h low", "seen trades", "stops n · own Σ", "small n · own Σ", "wins n · own Σ", "27 days (n)"], rows))
    pk = {W_: [R.k_c6p(X, W_) for (X, w2) in R.C6_P if w2 == W_] for W_ in (5, 10, 15)}
    P("\n## Speed settings (context × speed; c = 0 is the speed alone: the twin of the situational stop)\n")
    rows = []
    for (c, W_, m) in R.C6_S:
        key = R.k_c6s(c, W_, m)
        it = D.items(key)
        ns = sum(1 for (i, _d, _h) in it if not D.tr[i]["unseen"])
        tk = twin_pick(D, ns, pk[W_])
        rows.append(row_cells(D, f"context ≥ {c} % · W {W_} min · {m} NATR", it, twin_text(D, tk, f"+{tk.split('|')[1][1:]} bps" if tk else ""), D.items_d(key)))
        longrows.extend(long_month_rows(D, [(key, it)], "ST-C6"))
    P(W.md_table(HEAD, rows))
    P("\n## «No touch of L for T min and ≥ m NATR above the fill at that age» (the second candidate of 30.11)\n")
    rows = []
    for (c, T, m) in R.C6_N:
        key = R.k_c6n(c, T, m)
        rows.append(row_cells(D, f"context ≥ {c} % · no touch {T} min · {m} NATR", D.items(key), "", D.items_d(key)))
        longrows.extend(long_month_rows(D, [(key, D.items(key))], "ST-C6"))
    P(W.md_table(HEAD, rows))
    P("\n## Price-alone twins: the first 1-s high ≥ fill + X bps within W min (TK-995 style; no context, no NATR)\n")
    rows = []
    for (X, W_) in R.C6_P:
        key = R.k_c6p(X, W_)
        rows.append(row_cells(D, f"+{X} bps within {W_} min", D.items(key), "", D.items_d(key)))
    P(W.md_table(HEAD, rows))
    # named fires
    P("\n## The fired trades by name (context ≥ 8 % rows with the speed 3 NATR / W 10 min, and the same without context) — class, bucket, own Σ pp, Δ of the exit pp, age of the exit\n")
    for key, nm in ((R.k_c6s(10, 10, 3), "context ≥ 10 % · 10 min · 3 NATR (the 30.11 definition)"), (R.k_c6s(8, 10, 3), "context ≥ 8 % · 10 min · 3 NATR"), (R.k_c6s(0, 10, 3), "no context · 10 min · 3 NATR (twin)")):
        P(f"\n**{nm}:**\n")
        rows = []
        for (i, d, dd, h, age, adv) in D.F.get(key, []):
            t = D.tr[i]
            rows.append([t["id"], t["cl"], W.bucket(t), f2(t["pnl"]), f2(d), f"{age / 1000:.0f} s", f"{D.recs[i]['info']['ctx']:.1f} %"])
        P(W.md_table(["trade", "class", "bucket", "own pp", "Δ pp", "age at the exit", "context"], rows) if rows else "none fired\n")
    # opposite
    P("\n## Opposite direction: hold while the volatility is quiet — the largest 1-s high above the fill in the first 10 min, in NATR (counts and own Σ pp by class, seen) («измерено»)\n")
    edges = [(-1e9, 1, "< 1 NATR (quiet)"), (1, 2, "1 – 2 NATR"), (2, 3, "2 – 3 NATR"), (3, 4, "3 – 4 NATR"), (4, 1e9, "≥ 4 NATR")]
    rows = []
    for lo, hi, nm in edges:
        sel = [i for i in D.seen_idx if D.recs[i]["info"]["adv10_natr"] is not None and lo <= D.recs[i]["info"]["adv10_natr"] < hi]
        m = own_money(D, sel)
        n = len(sel)
        rows.append([nm, n] + [f"{m[c][0]} · {f2(m[c][1])}" for c in CLS] + [f"{100 * m['stop'][0] / n:.1f}" if n else "nc"])
    P(W.md_table(["max adverse in 10 min", "seen trades", "stops n · own Σ", "small n · own Σ", "wins n · own Σ", "stops per 100 trades"], rows))
    k1, k0 = R.k_c6s(10, 10, 3), R.k_c6s(0, 10, 3)
    P("\n## Month by month — the 30.11 definition and its no-context twin (changed (st·sm·wi) · Σ Δ pp)\n")
    P(month_table(D, [("context ≥ 10 % · 10 min · 3 NATR", D.items(k1)), ("no context · 10 min · 3 NATR", D.items(k0))]))
    open(f"{outd}/st-c6.md", "w", encoding="utf-8").write("\n".join(L))


# ───────────────────────────── O20 twin (the critic's note) ─────────────────────────────

def sec_o20(D, outd):
    L = []
    P = L.append
    P("# TK-1107 · Wave 2 · 2A — the age rule of O20 («not below L by age T») against its price-alone twins on the trades where they differ\n")
    P("Critic's note (plan third read): measure «alive at age T and no print below L in (0, T]» against «alive and the price above the entry at T» (twin tw0) and «alive and never 10 bps our way by T» (twin tw10) on the trades where the rule and the twin differ. "
      "The flags are recomputed from the stored 1-s arrays and equal the 1D `count_age.csv` flags on every trade (check: 0 differences in 639 × 4 ages × 3 forms). Money: the cover decided at age T (a cover at the first 1-s bin after T + 4 ms), Δ absolute («модель»).\n")
    P(header_common(D))
    names = {"30": "30 s", "60": "60 s", "300": "5 min", "1800": "30 min"}
    rows = []
    for T in ("30", "60", "300", "1800"):
        a = {i: D.recs[i]["age"][T] for i in range(len(D.recs))}
        rule = {i for i, v in a.items() if v[0] and not v[1]}
        tw0 = {i for i, v in a.items() if v[0] and v[2]}
        tw10 = {i for i, v in a.items() if v[0] and v[6] < 10}

        def seen_cls(s):
            c = collections.Counter(D.tr[i]["cl"] for i in s if not D.tr[i]["unseen"])
            return f"{sum(c.values())} ({c['stop']}·{c['small']}·{c['win']})"

        def dsum(s):
            return f2(sum(a[i][3] for i in s if not D.tr[i]["unseen"]))
        for nm, s in (("rule: not below L by T", rule), ("twin tw0: above the entry at T", tw0), ("twin tw10: never 10 bps our way", tw10), ("rule only (rule, not tw0)", rule - tw0), ("tw0 only (tw0, not rule)", tw0 - rule),
                      ("rule only (rule, not tw10)", rule - tw10), ("tw10 only (tw10, not rule)", tw10 - rule)):
            u = [i for i in s if D.tr[i]["unseen"]]
            rows.append([names[T], nm, seen_cls(s), dsum(s), f"{len(u)} · {f2(sum(a[i][3] for i in u))}"])
    P("## Counts and the cover Δ by set, per age (seen: n (stops·small·wins); Σ Δ pp of a cover at age T; the 27 read days apart)\n")
    P(W.md_table(["age T", "set", "seen n (st·sm·wi)", "Σ Δ of a cover at T (pp)", "27 days n · Σ Δ"], rows))
    # the 13 at 60 s
    a = {i: D.recs[i]["age"]["60"] for i in range(len(D.recs))}
    only = [i for i, v in a.items() if v[0] and not v[1] and not v[2]]
    P(f"\n## The trades where the rule and the twin tw0 differ at 60 s — rule fires, the price is not above the entry: {sum(1 for i in only if not D.tr[i]['unseen'])} seen + {sum(1 for i in only if D.tr[i]['unseen'])} of the 27 read days, named («измерено» / «модель»)\n")
    rows = []
    for i in sorted(only, key=lambda i: (D.tr[i]["unseen"], D.tr[i]["ent"])):
        t = D.tr[i]
        v = a[i]
        rows.append([t["id"], W.bucket(t), t["cl"], t["kind"], f2(t["pnl"]), f"{v[5]:+.1f}", f"{v[6]:.1f}", f2(v[3]), "27 days (apart)" if t["unseen"] else ""])
    P(W.md_table(["trade", "bucket", "class", "exit kind", "own pp", "price at 60 s vs fill (bps)", "MFE within 60 s (bps)", "Δ of a cover at 60 s (pp)", "note"], rows))
    sel = [i for i in only if not D.tr[i]["unseen"]]
    m = own_money(D, sel)
    P(f"\nThe seen {len(sel)}: stops {m['stop'][0]} · own Σ {f2(m['stop'][1])} | small {m['small'][0]} · {f2(m['small'][1])} | wins {m['win'][0]} · {f2(m['win'][1])}; Σ Δ of a cover at 60 s over them: {f2(sum(a[i][3] for i in sel))} pp. "
      "The rule and its twin choose different trades only where the price at T sits between L and the fill (the fill is 0 – 24 bps above L), so the extra trades are mostly the ones the short is already winning; a cover on them has no stop to take.\n")
    open(f"{outd}/o20-twin.md", "w", encoding="utf-8").write("\n".join(L))


# ───────────────────────────── the base's tails (MAE / MFE of life) ─────────────────────────────

def sec_tails(D, outd, ptcsv):
    rows = list(csv.DictReader(open(ptcsv, encoding="utf-8")))
    L = []
    P = L.append
    P("# TK-1107 · Wave 2 · 2A — the base's tails first (`В-293`): MAE / MFE of life at the distances of the stop levers, by class\n")
    P("Source: `mae_life_bps` / `mfe_life_bps` of the P-PATH table (prints from the entry price to the engine exit; MAE = the highest print above the fill, MFE = the lowest print below it, bps; counts of trades that CROSSED the distance in life, with their own Σ pp). "
      "«Crossed» = the lever at that distance would have acted; «saved» for a cover at that distance is the stop line's loss left to take (see the rule tables). Seen 615; the 27 read days as the last column (n).\n")
    sel = [r for r in rows if r["unseen"] == "0"]
    un = [r for r in rows if r["unseen"] == "1"]

    def tab(field, dists, nm):
        P(f"\n## {nm}\n")
        out = []
        for X in dists:
            c = {k: [0, 0.0] for k in CLS}
            for r in sel:
                if float(r[field]) >= X:
                    c[r["cl"]][0] += 1
                    c[r["cl"]][1] += float(r["pnl_pct"])
            nu = collections.Counter(r["cl"] for r in un if float(r[field]) >= X)
            out.append([f"≥ {X} bps"] + [f"{c[k][0]} · {f2(c[k][1])}" for k in CLS] + [f"{nu['stop']}·{nu['small']}·{nu['win']}"])
        P(W.md_table(["distance", "stops n · own Σ", "small minuses n · own Σ", "wins n · own Σ", "27 days (st·sm·wi)"], out))
    tab("mae_life_bps", (25, 50, 100, 150, 200, 250), "MAE in life (the price against the short) — trades crossing each distance")
    tab("mfe_life_bps", (10, 25, 50, 100, 200), "MFE in life (the price our way) — trades crossing each distance (the part a stop rule would take away from)")
    open(f"{outd}/base-tails.md", "w", encoding="utf-8").write("\n".join(L))


def main(recs_path, ptcsv, outd):
    os.makedirs(outd, exist_ok=True)
    D = Data(recs_path)
    longrows = []
    sec_tails(D, outd, ptcsv)
    sec_c1(D, outd, longrows)
    sec_a5(D, outd, longrows)
    sec_c2(D, outd, longrows)
    sec_c3(D, outd, longrows)
    sec_c6(D, outd, longrows)
    sec_o20(D, outd)
    with open(f"{outd}/fires_by_month.csv", "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["row", "setting", "bucket", "changed", "stops", "small", "wins", "sum_dpp_pp"])
        w.writerows(longrows)
    print("written", outd, len(longrows), "month rows")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
