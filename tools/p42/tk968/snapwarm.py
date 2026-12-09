#!/usr/bin/env python3
"""TK-968 Fable 968-A (amendment 10): the warm book as 2025 sees it vs the snapshot-anchored book, on the same windows.

The 366 snapshot-anchored 2026 TK-955 windows (cov.exact) are replayed a second time by `extract955.py --nosnap` (the provider's snapshot rows
dropped, empty book at anchor − 90 min, a chain break restarts the book, nothing repairs it) and run through the same `feat.py`. This script
prepares the window list and writes the raw comparison tables (no reading of them).

  python3 snapwarm.py prep <stored win/meta.jsonl> <stored setups.csv> <out dir> [--smoke | --control]    -> <out>/setups.csv
  python3 snapwarm.py control <stored feat dir (full2)> <control feat dir> <stored win/meta.jsonl> <control win/meta.jsonl> <out report.md>
    (amendment 10a FIX 1: the new extractor WITHOUT --nosnap on 12 exact windows, features vs full2)
  python3 snapwarm.py compare <stored feat dir (full2)> <warm feat dir> <warm win/meta.jsonl> <out report.md> [--no-models]

compare: per setup (key (sym, t)) the frame at signal − 3 min / at the signal / at the entry (= signal + 4 ms, trades only; the entry − signal
gap measured on the TK-956 setups: p10 = p50 = p90 = 4 ms), stored vs warm, as TK-968 reads them (`Frames.at`: the last good frame, a frame
inside an unverified span is missing); beside it the same frames ignoring the bad flag. Shape flags: the warm features take the STORED cuts
(blink / quiet percentiles of the full pass), so a flip is the book's, not the cuts'. Per feature: n with both finite, median warm ÷ stored
(stored > 0), share of setups with |Δ| > 20 % of |stored| (stored = 0: any change), n with one side missing. Wall at L: P (peak since signal −
3 min) = P_norm × normL, ZL (the wall now) = ZL_norm × normL. Q1 on the 2026 exact engine trades: single-feature AUC (sig moment) of the Q1a top
features and of all features, stop vs rest and loss (stop + small) vs win, stored vs warm with a paired bootstrap; Q1c models trained on the
stored 2025 trades (as q1.py: value + pre max, set T / N / A / A-liq, wu_min control), scored on the stored and on the warm 2026 exact rows.
"""
import collections
import csv
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lib968 as L  # noqa: E402

MOMENTS = (("signal − 3 min", -180_000), ("signal", 0), ("entry (signal + 4 ms)", 4))
TOL = 0.20
WALL_TH = (1, 3, 5, 10)
MISS_FRAC = (0.5, 0.8)
KEY_FEATS = ["P", "ZL", "ZL_P", "P_norm", "ZL_norm", "normL", "N"]
NSH = len(L.SHAPES)
DRAWS = 500


# ---------------------------------------------------------------- pure helpers (tested in test_snapwarm.py)
def cmp_stats(xs, xw, tol=TOL):
    """stored vs warm values of one feature over setups -> n (both finite), median warm ÷ stored (stored > 0, ≥ 5 setups), share with
    |Δ| > tol·|stored| (stored = 0: any change), n finite only in stored, n finite only in warm."""
    xs, xw = np.asarray(xs, float), np.asarray(xw, float)
    fs, fw = np.isfinite(xs), np.isfinite(xw)
    ok = fs & fw
    a, b = xs[ok], xw[ok]
    pos = a > 0
    ratio = float(np.median(b[pos] / a[pos])) if pos.sum() >= 5 else np.nan
    d = np.where(a != 0, np.abs(b - a) > tol * np.abs(a), b != 0)
    return dict(n=int(ok.sum()), ratio=ratio, d20=float(d.mean()) if len(d) else np.nan, only_s=int((fs & ~fw).sum()), only_w=int((fw & ~fs).sum()))


def flip_stats(fs, fw):
    """a 0 / 1 flag stored vs warm over the setups where both are finite -> n, on stored, on warm, flips, 0→1, 1→0."""
    fs, fw = np.asarray(fs, float), np.asarray(fw, float)
    ok = np.isfinite(fs) & np.isfinite(fw)
    a, b = fs[ok] >= 0.5, fw[ok] >= 0.5
    return dict(n=int(ok.sum()), on_s=int(a.sum()), on_w=int(b.sum()), flips=int((a != b).sum()), up=int((~a & b).sum()), down=int((a & ~b).sum()))


def wall_miss(ps, pw, theta, frac, gs=None, gw=None):
    """stored walls (gate gs >= theta, both finite; the gate defaults to the measure ps itself): n, measure warm < frac × stored (missed),
    measure warm == 0, gate warm < theta (no longer a wall); and the walls the warm book shows that the stored one does not (gw >= theta >
    gs): n and of the stored non-walls. Amendment 10a: the measure may be P in $ while the wall is gated on P_norm."""
    ps, pw = np.asarray(ps, float), np.asarray(pw, float)
    gs = ps if gs is None else np.asarray(gs, float)
    gw = pw if gw is None else np.asarray(gw, float)
    ok = np.isfinite(ps) & np.isfinite(pw) & np.isfinite(gs) & np.isfinite(gw)
    w = ok & (gs >= theta)
    nw = int(w.sum())
    nn = ok & (gs < theta)
    return dict(n=nw, miss=int((w & (pw < frac * ps)).sum()), zero=int((w & (pw <= 0)).sum()), below=int((w & (gw < theta)).sum()),
                extra=int((nn & (gw >= theta)).sum()), n_non=int(nn.sum()))


def paired_auc(y, a, b, draws=DRAWS, seed=968):
    """y (bool), two scores a (stored) and b (warm) on the same rows (both finite) -> (auc a, auc b, ci a, ci b, ci of b − a); the bootstrap
    resamples the rows (one trade = one setup)."""
    y, a, b = np.asarray(y, bool), np.asarray(a, float), np.asarray(b, float)
    ok = np.isfinite(a) & np.isfinite(b)
    y, a, b = y[ok], a[ok], b[ok]
    n = len(y)
    if n < 6 or y.sum() < 3 or (~y).sum() < 3:
        return (np.nan,) * 2 + ((np.nan, np.nan),) * 3
    rng = np.random.default_rng(seed)
    va, vb = [], []
    for _ in range(draws):
        i = rng.integers(0, n, n)
        if y[i].all() or not y[i].any():
            continue
        va.append(L.auc(y[i], a[i]))
        vb.append(L.auc(y[i], b[i]))
    va, vb = np.array(va), np.array(vb)
    pc = lambda v: (float(np.nanpercentile(v, 2.5)), float(np.nanpercentile(v, 97.5)))  # noqa: E731
    return L.auc(y, a), L.auc(y, b), pc(va), pc(vb), pc(vb - va)


def rank_corr(a, b):
    """Spearman correlation (average ranks for ties)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    if len(a) < 4:
        return np.nan

    def rk(v):
        u, inv = np.unique(v, return_inverse=True)
        c = np.bincount(inv)
        return (np.cumsum(c) - (c - 1) / 2.0)[inv]
    ra, rb = rk(a), rk(b)
    return float(np.corrcoef(ra, rb)[0, 1]) if ra.std() > 0 and rb.std() > 0 else np.nan


def top_features(X, out, yr, contrast):
    """Q1a top 8 by the weaker year (|AUC − 0,5|, the same sign in both years) of a contrast, rows = trades of both years."""
    pos, keep = {"stop vs rest": (lambda o: o == "stop", lambda o: True), "small vs win": (lambda o: o == "loss", lambda o: o != "stop")}[contrast]
    A = {}
    for y in ("2025", "2026"):
        m = (yr == y) & np.array([keep(o) for o in out]) & np.isfinite(X).any(1)
        yy = np.array([pos(o) for o in out[m]])
        A[y] = np.array([L.auc(yy, X[m, c]) for c in range(X.shape[1])])
    st = np.minimum(np.abs(A["2025"] - 0.5), np.abs(A["2026"] - 0.5)) * (np.sign(A["2025"] - 0.5) == np.sign(A["2026"] - 0.5))
    return [int(c) for c in np.argsort(-np.nan_to_num(st)) if np.isfinite(st[c])][:8]


def find_dropped(exact, wm, errs, have):
    """the stored exact windows that have no warm features -> [{sym, cls, anchor, why}]. exact = stored info records (sym, t, anchor, ev, out);
    wm = the warm meta.jsonl lines in order (feat.py's setup index i = the line number); errs = the warm info records with an error (i, err);
    have = {(sym, t)} of the warm setups with features. cls = trade outcome (win / loss / stop), touch or nofill."""
    by = {(m["sym"], int(m["anchor"])): (i, m) for i, m in enumerate(wm)}
    err = {e["i"]: str(e["err"]) for e in errs if "i" in e}
    out = []
    for r in exact:
        if (r["sym"], int(r["t"])) in have:
            continue
        im = by.get((r["sym"], int(r["anchor"])))
        if im is None:
            why = "no warm meta line (the extractor process was killed or never reached it)"
        elif im[1].get("status") == "error":
            why = "extract error: " + str(im[1].get("why"))[:160]
        elif im[0] in err:
            why = "feature error: " + err[im[0]][:160]
        else:
            why = "no features in the warm pass"
        out.append(dict(sym=r["sym"], cls=r["out"] if r["ev"] == "trade" else r["ev"], anchor=int(r["anchor"]), why=why))
    return out


def frame(F, j, t, nobad=False):
    """the last frame with τ <= t of setup j (nobad: whatever the bad flag; else the last good one, as Frames.at); -1 none."""
    if not nobad:
        return F.at(j, t)
    a, b = F.start[j], F.start[j + 1]
    k = a + int(np.searchsorted(F.tau[a:b], t, "right")) - 1
    return k if k >= a else -1


# ---------------------------------------------------------------- prep
CONTROL_MIX = (("trade", 5), ("touch", 5), ("nofill", 2))  # amendment 10a FIX 1: 12 windows, 5 of them engine trades


def prep(meta, setups, outd, smoke=False, control=False):
    M = [json.loads(l) for l in open(meta)]
    keys = {(m["sym"], int(m["anchor"])): m for m in M if (m.get("cov") or {}).get("exact") and m["day"].startswith("2026")}
    rows = list(csv.DictReader(open(setups)))
    sel = [r for r in rows if (r["sym"], int(r["anchor"])) in keys]
    if smoke:  # 4 trades + 4 touches of one month, for a pipeline check only
        tr = [r for r in sel if r["ev"] == "trade"][:4]
        sel = tr + [r for r in sel if r["ev"] == "touch"][:4]
    if control:  # a seeded random draw per class (not picked by looking at the data): 5 engine trades + 5 touches + 2 no-fills
        import random
        rng = random.Random(968)
        pick = []
        for ev, n in CONTROL_MIX:
            pool = sorted((r for r in sel if r["ev"] == ev and (ev != "trade" or r["src"] == "engine")), key=lambda r: (r["sym"], int(r["anchor"])))
            pick += rng.sample(pool, n)
        sel = pick
    os.makedirs(outd, exist_ok=True)
    with open(f"{outd}/setups.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        w.writeheader()
        w.writerows(sel)
    print(f"exact 2026 windows in meta {len(keys)} · written {len(sel)} of {len(rows)} setups · missing {len(keys) - len(sel)}", flush=True)
    if control:
        print("control windows: " + ", ".join(f"{r['sym']} {r['ev']} {r['anchor']}" for r in sel), flush=True)
    if len(sel) < len(keys) and not smoke and not control:
        raise SystemExit("exact windows without a setups.csv row")


# ---------------------------------------------------------------- compare
def f1(x):
    return "—" if x is None or not np.isfinite(x) else f"{x:.1f}".replace(".", ",").replace("-", "−")


def pct(x):
    return "—" if x is None or not np.isfinite(x) else f"{100 * x:.0f} %"


def aci(a, ci):
    return f"{L.f3(a)} [{L.f3(ci[0])}; {L.f3(ci[1])}]"


class Pair:
    """the stored and the warm feature pass on the same setups."""

    def __init__(self, sdir, wdir, wmeta):
        self.Fs = L.Frames(sdir)
        self.Fw = L.Frames(wdir, cuts=self.Fs.cuts)
        key = lambda r: (r["sym"], int(r["t"]))  # noqa: E731
        js = {key(r): j for j, r in enumerate(self.Fs.S) if r.get("exact") and r["yr"] == "2026"}
        jw = {key(r): j for j, r in enumerate(self.Fw.S)}
        self.keys = sorted(k for k in js if k in jw)
        self.n_exact, self.n_warm = len(js), len(jw)
        self.pairs = [(js[k], jw[k]) for k in self.keys]
        self.rs = [self.Fs.S[a] for a, _ in self.pairs]
        self.rw = [self.Fw.S[b] for _, b in self.pairs]
        self.trade = np.array([r["ev"] == "trade" and r["src"] == "engine" for r in self.rs])
        self.out = np.array([r["out"] for r in self.rs])
        self.names = self.Fs.names + ["P", "ZL"]
        self.nF = self.Fs.X.shape[1]
        nl = lambda rr: np.array([float(r["normL"]) if r.get("normL") not in (None, "") else np.nan for r in rr])  # noqa: E731
        self.normL_s, self.normL_w = nl(self.rs), nl(self.rw)
        self.ix = {n: i for i, n in enumerate(self.names)}
        WM = [json.loads(l) for l in open(wmeta)]
        meta = {(m["sym"], int(m["t"])): m for m in WM if m.get("t") is not None}  # error records carry no t
        self.wmeta = [meta.get(k) for k in self.keys]
        # amendment 10 critic note: every exact window the warm pass lost (killed by OOM, extractor / feature error) is listed and
        # removed from both sides: `pairs` holds only the windows present in both passes
        self.dropped = find_dropped([r for r in self.Fs.S if r.get("exact") and r["yr"] == "2026"], WM, self.Fw.err, set(jw))

    def grab(self, off, nobad=False, sel=None):
        """-> Xs, Xw (n, nF + 2: the features, P, ZL), frame found in stored / warm; rows of sel only (default all)."""
        idx = np.flatnonzero(self.trade if sel == "trade" else np.ones(len(self.pairs), bool))
        Xs = np.full((len(idx), self.nF + 2), np.nan)
        Xw = np.full_like(Xs, np.nan)
        gs, gw = np.zeros(len(idx), bool), np.zeros(len(idx), bool)
        for a, i in enumerate(idx):
            js_, jw_ = self.pairs[i]
            t = self.rs[i]["t"] + off
            ks, kw = frame(self.Fs, js_, t, nobad), frame(self.Fw, jw_, t, nobad)
            if ks >= 0:
                Xs[a, :self.nF], gs[a] = self.Fs.X[ks], True
            if kw >= 0:
                Xw[a, :self.nF], gw[a] = self.Fw.X[kw], True
        for X, nl in ((Xs, self.normL_s[idx]), (Xw, self.normL_w[idx])):
            X[:, self.nF] = X[:, self.ix["P_norm"]] * nl
            X[:, self.nF + 1] = X[:, self.ix["ZL_norm"]] * nl
        return Xs, Xw, gs, gw, idx


def dropped_header(P):
    """the report header line: the dropped windows (count, by class, list with the reason), removed from both sides of every table."""
    d = P.dropped
    n_all = P.n_exact
    cnt = collections.Counter(x["cls"] for x in d)
    head = (f"**Dropped windows: {len(d)} of {n_all} stored exact windows** (killed by OOM / extractor or feature error; removed from both sides — "
            f"every table below holds the {len(P.pairs)} windows present in both passes)" +
            (": " + ", ".join(f"{k} {v}" for k, v in sorted(cnt.items())) if d else "") + ".")
    if not d:
        return head + "\n"
    rows = ["", "| class | symbol | anchor | reason |", "|---|---|---|---|"]
    rows += [f"| {x['cls']} | {x['sym']} | {x['anchor']} | {x['why']} |" for x in sorted(d, key=lambda x: (x["cls"], x["sym"], x["anchor"]))]
    return head + "\n" + "\n".join(rows) + "\n"


def tables(P, W):
    Fs, Fw = P.Fs, P.Fw
    n = len(P.pairs)
    ntr = int(P.trade.sum())
    W.append(f"Setups: stored exact 2026 windows {P.n_exact} · warm windows with features {P.n_warm} · compared (in both) {n} · engine trades {ntr} "
             f"({', '.join(f'{k} {v}' for k, v in sorted(collections.Counter(P.out[P.trade]).items()))}) · classes of all {n}: "
             + ", ".join(f"{k} {v}" for k, v in sorted(collections.Counter(r['ev'] if r['ev'] != 'trade' else r['out'] for r in P.rs).items())) + ".\n")
    # --- A. coverage per moment
    W.append("\n## A. Frames found at each moment (stored / warm), with and without the bad flag\n")
    W.append("| moment | setups | stored frame | warm frame | warm frame missing, stored there | stored missing, warm there | both | "
             "ignoring bad: warm frame | ignoring bad: warm bad-flagged at the frame |\n|---|---|---|---|---|---|---|---|---|")
    G = {}
    for nm, off in MOMENTS:
        sel = "trade" if off == 4 else None
        Xs, Xw, gs, gw, idx = P.grab(off, False, sel)
        _, _, gs2, gw2, _ = P.grab(off, True, sel)
        bw = 0
        for a, i in enumerate(idx):
            k = frame(Fw, P.pairs[i][1], P.rs[i]["t"] + off, True)
            bw += int(k >= 0 and Fw.bad[k])
        G[nm] = (Xs, Xw, gs, gw, idx)
        W.append(f"| {nm} | {len(idx)} | {int(gs.sum())} | {int(gw.sum())} | {int((gs & ~gw).sum())} | {int((~gs & gw).sum())} | {int((gs & gw).sum())} | "
                 f"{int(gw2.sum())} | {bw} |")
    same = 0
    for i in np.flatnonzero(P.trade):
        same += int(Fs.at(P.pairs[i][0], P.rs[i]["t"]) == Fs.at(P.pairs[i][0], P.rs[i]["t"] + 4))
    W.append(f"\nEntry frame = signal frame (stored): {same} of {ntr} trades.\n")
    # --- B. wall at L
    for nm, (Xs, Xw, gs, gw, idx) in G.items():
        W.append(f"\n## B. Wall at L — {nm} (stored vs warm; {len(idx)} setups)\n")
        W.append("| feature | n both | median warm ÷ stored | share \\|Δ\\| > 20 % | only stored | only warm |\n|---|---|---|---|---|---|")
        for f in KEY_FEATS:
            if f == "normL":
                a, b = P.normL_s[idx], P.normL_w[idx]
            elif f == "N":
                a = np.array([float(P.rs[i].get("N") or np.nan) for i in idx])
                b = np.array([float(P.rw[i].get("N") or np.nan) for i in idx])
            else:
                a, b = Xs[:, P.ix[f]], Xw[:, P.ix[f]]
            r = cmp_stats(a, b)
            W.append(f"| {f} | {r['n']} | {L.f3(r['ratio'])} | {pct(r['d20'])} | {r['only_s']} | {r['only_w']} |")
    # --- C. wall misses
    W.append("\n## C. Stored walls the warm book misses (wall = P_norm / ZL_norm ≥ θ in the stored frame; measure in normal units or in $ "
             "(P = P_norm × normL, ZL = ZL_norm × normL); missed = warm < fraction × stored; same frame, both finite)\n")
    W.append("| moment | measure | θ (gate) | stored walls | warm < 0,5 × stored | warm < 0,8 × stored | warm = 0 | warm gate < θ | warm walls where stored < θ (of non-walls) |"
             "\n|---|---|---|---|---|---|---|---|---|")
    for nm in (m[0] for m in MOMENTS[:2]):
        Xs, Xw, gs, gw, idx = G[nm]
        for meas, gate in (("P_norm", "P_norm"), ("P", "P_norm"), ("ZL_norm", "ZL_norm"), ("ZL", "ZL_norm")):
            for th in WALL_TH:
                kw = dict(gs=Xs[:, P.ix[gate]], gw=Xw[:, P.ix[gate]])
                a = wall_miss(Xs[:, P.ix[meas]], Xw[:, P.ix[meas]], th, MISS_FRAC[0], **kw)
                b = wall_miss(Xs[:, P.ix[meas]], Xw[:, P.ix[meas]], th, MISS_FRAC[1], **kw)
                W.append(f"| {nm} | {meas + (' ($)' if meas in ('P', 'ZL') else '')} | {th} ({gate}) | {a['n']} | {a['miss']} ({pct(a['miss'] / a['n'] if a['n'] else np.nan)}) | "
                         f"{b['miss']} ({pct(b['miss'] / b['n'] if b['n'] else np.nan)}) | {a['zero']} | {a['below']} | {a['extra']} of {a['n_non']} |")
    W.append("\n### C2. Amendment 10a decision table — stored walls (P_norm ≥ θ), miss share on P_norm and on P in $; the rule reads the LARGER of the two\n")
    W.append("| moment | θ | stored walls | P_norm: warm < 0,5 × stored | P ($): warm < 0,5 × stored | larger share (0,5) | P_norm: < 0,8 | P ($): < 0,8 | larger share (0,8) |"
             "\n|---|---|---|---|---|---|---|---|---|")
    for nm in (m[0] for m in MOMENTS[:2]):
        Xs, Xw = G[nm][0], G[nm][1]
        for th in WALL_TH:
            cells, big = [], []
            for fr in MISS_FRAC:
                kw = dict(gs=Xs[:, P.ix["P_norm"]], gw=Xw[:, P.ix["P_norm"]])
                a = wall_miss(Xs[:, P.ix["P_norm"]], Xw[:, P.ix["P_norm"]], th, fr, **kw)
                b = wall_miss(Xs[:, P.ix["P"]], Xw[:, P.ix["P"]], th, fr, **kw)
                sa = a["miss"] / a["n"] if a["n"] else np.nan
                sb = b["miss"] / b["n"] if b["n"] else np.nan
                cells.append((a["n"], f"{a['miss']} ({pct(sa)})", f"{b['miss']} ({pct(sb)})", pct(np.nanmax([sa, sb])) if a["n"] else "—"))
            W.append(f"| {nm} | {th} | {cells[0][0]} | {cells[0][1]} | {cells[0][2]} | {cells[0][3]} | {cells[1][1]} | {cells[1][2]} | {cells[1][3]} |")
    W.append("\nnormL (the normal at L: the median over the setup's samples of the 5-tick window sum at distance 2 from the best bid) warm ÷ stored per setup "
             "(both finite, stored > 0); it is one number per setup, the same at every moment:\n")
    W.append("| setups | n | median | p10 | p90 |\n|---|---|---|---|---|")
    Xs, Xw, _, _, idx = G["signal"]
    a, b = P.normL_s[idx], P.normL_w[idx]
    wallset = np.isfinite(Xs[:, P.ix["P_norm"]]) & (Xs[:, P.ix["P_norm"]] >= 3)
    for nm, m_ in (("all compared", np.ones(len(a), bool)), ("stored walls at the signal (P_norm ≥ 3)", wallset)):
        ok = m_ & np.isfinite(a) & np.isfinite(b) & (a > 0)
        q = np.percentile(b[ok] / a[ok], [50, 10, 90]) if ok.sum() >= 5 else [np.nan] * 3
        W.append(f"| {nm} | {int(ok.sum())} | " + " | ".join(L.f3(x) for x in q) + " |")
    W.append("\nWarm ÷ stored, P_norm at the signal, quantiles over the setups with stored P_norm ≥ 1 (both finite):\n")
    W.append("| moment | n | p10 | p25 | p50 | p75 | p90 |\n|---|---|---|---|---|---|---|")
    for nm in (m[0] for m in MOMENTS[:2]):
        Xs, Xw = G[nm][0], G[nm][1]
        a, b = Xs[:, P.ix["P_norm"]], Xw[:, P.ix["P_norm"]]
        ok = np.isfinite(a) & np.isfinite(b) & (a >= 1)
        q = np.percentile(b[ok] / a[ok], [10, 25, 50, 75, 90]) if ok.sum() >= 5 else [np.nan] * 5
        W.append(f"| {nm} | {int(ok.sum())} | " + " | ".join(L.f3(x) for x in q) + " |")
    # --- D. depth family
    dep = [f for f in Fs.names[:-NSH] if Fs.fam[f] == "depth"]
    W.append(f"\n## D. Depth family ({len(dep)} features): median warm ÷ stored · share |Δ| > 20 % · n both\n")
    W.append("| feature | " + " | ".join(m[0] for m in MOMENTS) + " |\n|---|" + "---|" * len(MOMENTS))
    for f in dep:
        cells = []
        for nm, _ in MOMENTS:
            Xs, Xw = G[nm][0], G[nm][1]
            r = cmp_stats(Xs[:, P.ix[f]], Xw[:, P.ix[f]])
            cells.append(f"{L.f3(r['ratio'])} · {pct(r['d20'])} · {r['n']}")
        W.append(f"| {f} | " + " | ".join(cells) + " |")
    # --- E. every family, every feature (tsv) + summary
    W.append("\n## E. All park / TK-950 features by family: features n · median over features of the share |Δ| > 20 % · max · features with share > 50 % "
             "(per feature: `features-cmp.tsv`)\n")
    W.append("| family | features | " + " | ".join(m[0] for m in MOMENTS) + " |\n|---|---|" + "---|" * len(MOMENTS))
    rows = []
    fam = collections.defaultdict(list)
    for f in Fs.names[:-NSH]:
        rec = [f, Fs.fam[f]]
        for nm, _ in MOMENTS:
            Xs, Xw = G[nm][0], G[nm][1]
            r = cmp_stats(Xs[:, P.ix[f]], Xw[:, P.ix[f]])
            rec += [r["n"], r["ratio"], r["d20"], r["only_s"], r["only_w"]]
            fam[(Fs.fam[f], nm)].append(r["d20"])
        rows.append(rec)
    for fa in sorted({k[0] for k in fam}):
        cells = []
        for nm, _ in MOMENTS:
            v = np.array(fam[(fa, nm)], float)
            cells.append(f"{pct(np.nanmedian(v))} · {pct(np.nanmax(v))} · {int((v > 0.5).sum())}" if np.isfinite(v).any() else "—")
        W.append(f"| {fa} | {len(fam[(fa, MOMENTS[0][0])])} | " + " | ".join(cells) + " |")
    P.tsv = ["name\tfamily\t" + "\t".join(f"{nm}: {c}" for nm, _ in MOMENTS for c in ("n", "ratio", "d20", "only_stored", "only_warm"))]
    P.tsv += ["\t".join(f"{x:.4g}" if isinstance(x, float) else str(x) for x in r) for r in rows]
    # --- F. flags
    W.append("\n## F. The 24 shape flags (warm features use the stored cuts): setups where the flag flips · on stored / on warm · 0→1 / 1→0\n")
    W.append("| flag | " + " | ".join(m[0] for m in MOMENTS) + " |\n|---|" + "---|" * len(MOMENTS))
    tot = {nm: [0, 0] for nm, _ in MOMENTS}
    for s_, nm_f in enumerate(L.SHAPES):
        c = P.nF - NSH + s_
        cells = []
        for nm, _ in MOMENTS:
            Xs, Xw = G[nm][0], G[nm][1]
            r = flip_stats(Xs[:, c], Xw[:, c])
            tot[nm][0] += r["flips"]
            tot[nm][1] += r["n"]
            cells.append(f"{r['flips']} of {r['n']} ({pct(r['flips'] / r['n'] if r['n'] else np.nan)}) · {r['on_s']} / {r['on_w']} · {r['up']} / {r['down']}")
        W.append(f"| {nm_f} {L.SHAPE_NAMES[nm_f]} | " + " | ".join(cells) + " |")
    W.append("| all 24 flags | " + " | ".join(f"{tot[nm][0]} of {tot[nm][1]} ({pct(tot[nm][0] / tot[nm][1] if tot[nm][1] else np.nan)})" for nm, _ in MOMENTS) + " |")
    return G


def context(P, W):
    rw = P.rw
    W.append("\n## I. Window format and warm-up\n")
    wu_s = np.array([float(r["wu_min"]) if r.get("wu_min") is not None else np.nan for r in P.rs])
    wu_w = np.array([float(r["wu_min"]) if r.get("wu_min") is not None else np.nan for r in rw])
    q = lambda v: " / ".join(f1(x) for x in np.nanpercentile(v, [10, 50, 90]))  # noqa: E731
    W.append(f"- warm-up age at the signal, minutes (p10 / p50 / p90): stored {q(wu_s)} · warm {q(wu_w)}.")
    true_wu, brk = [], 0
    for r, m in zip(rw, P.wmeta):  # the warm book's real age: since the replay start or the last chain break of the segment (also before w0)
        c = (m or {}).get("cov") or {}
        w0 = int((m or {}).get("w0", 0))
        st0 = w0 + c.get("replay_start_rel_w0", 0)
        gs = [w0 + g for g in c.get("gaps_segment_rel_w0") or [] if w0 + g <= r["t"]]
        brk += int(bool(gs))
        true_wu.append((r["t"] - max([st0] + gs)) / 60_000)
    W.append(f"- warm book age at the signal incl. chain breaks before the window start (annot's wu_min counts breaks inside [w0, w1] only), minutes (p10 / p50 / p90): "
             f"{q(np.array(true_wu))}; warm windows with a chain break between the replay start and the signal: {brk}.")
    st = collections.Counter((m or {}).get("status") for m in P.wmeta)
    W.append(f"- warm windows by status: " + ", ".join(f"{k} {v}" for k, v in sorted(st.items(), key=str)) + " (stored: all 366 ok).")
    gp = [len(((m or {}).get("cov") or {}).get("gaps_rel_ms") or []) for m in P.wmeta]
    unv = [((m or {}).get("cov") or {}).get("unverified_s", np.nan) for m in P.wmeta]
    W.append(f"- warm windows with a chain break inside [signal − 3 min, window end]: {sum(1 for g in gp if g)}; with an unverified span inside the window: "
             f"{sum(1 for u in unv if u and u > 0)} (stored 0 of 366).")
    age, inwin, nsn = [], 0, []
    for r, m in zip(P.rs, P.wmeta):
        c = (m or {}).get("cov") or {}
        w0 = int((m or {}).get("w0", 0))
        ts = [w0 + x for x in c.get("snaps_ignored_rel_w0") or []]
        nsn.append(len(ts))
        before = [t for t in ts if t <= r["t"]]
        if before:
            age.append((r["t"] - max(before)) / 60_000)
        inwin += int(any(r["t"] - 180_000 <= t <= r["t"] + 180_000 for t in ts))
    W.append(f"- snapshot messages ignored per warm window (p10 / p50 / p90 / max): " + " / ".join(f1(x) for x in np.percentile(nsn, [10, 50, 90, 100])) +
             f"; age of the last snapshot at the signal, minutes (p10 / p50 / p90): {q(np.array(age)) if age else '—'} ({len(age)} setups with a snapshot before the signal); "
             f"setups with a snapshot message inside [signal − 3 min, signal + 3 min]: {inwin}.")
    W.append(f"- stored errors / missing in the warm pass: stored exact windows {P.n_exact}, warm windows with features {P.n_warm}, compared {len(P.pairs)}.")


def q1_single(P, W, Ms_all, T_all, E):
    """single-feature AUC on the 2026 exact engine trades, sig moment. Ms_all: moments over all stored trades (both years) -> the Q1a top lists;
    E = positions in T_all of the exact 2026 trades."""
    Fs, Fw = P.Fs, P.Fw
    out_all = np.array([Fs.S[j]["out"] for j in T_all])
    yr_all = np.array([Fs.S[j]["yr"] for j in T_all])
    top = {c: top_features(Ms_all["sig"], out_all, yr_all, c) for c in ("stop vs rest", "small vs win")}
    feats = sorted(set(top["stop vs rest"]) | set(top["small vs win"]))
    Tw = [P.pairs[i][1] for i in np.flatnonzero(P.trade)]
    from q1 import moments
    Mw = moments(Fw, Tw)
    Xs, Xw = Ms_all["sig"][E], Mw["sig"]
    out = out_all[E]
    W.append("\n## G. Q1 at the signal — single features on the 2026 exact engine trades: stored vs warm (same trades, rows with both finite; setup bootstrap, "
             f"{DRAWS} draws)\n")
    W.append(f"Trades {len(out)}: " + ", ".join(f"{k} {v}" for k, v in sorted(collections.Counter(out).items())) +
             ". Features = the Q1a top 8 (sig moment, by the weaker year, trades of both years, stored) of «stop vs rest» ∪ «small vs win». AUC = P(score of a loss > score of a "
             "rest trade), raw, not folded.\n")
    labs = {"stop vs rest": out == "stop", "loss vs win": out != "win"}
    for lab, y in labs.items():
        W.append(f"\n### {lab} (positives {int(y.sum())} of {len(y)})\n")
        W.append("| feature | family | in Q1a top | AUC stored [CI] | AUC warm [CI] | warm − stored [CI] | n both |\n|---|---|---|---|---|---|---|")
        for c in feats:
            ok = np.isfinite(Xs[:, c]) & np.isfinite(Xw[:, c])
            a_s, a_w, ci_s, ci_w, ci_d = paired_auc(y[ok], Xs[ok, c], Xw[ok, c])
            tag = "/".join(k.split(" ")[0] for k, v in top.items() if c in v)
            W.append(f"| {Fs.names[c]} | {Fs.fam[Fs.names[c]]} | {tag} | {aci(a_s, ci_s)} | {aci(a_w, ci_w)} | {L.f3(a_w - a_s)} [{L.f3(ci_d[0])}; {L.f3(ci_d[1])}] | {int(ok.sum())} |")
        # all features, no selection
        A_s, A_w = [], []
        for c in range(Xs.shape[1]):
            ok = np.isfinite(Xs[:, c]) & np.isfinite(Xw[:, c])
            if ok.sum() >= 10 and y[ok].sum() >= 3 and (~y[ok]).sum() >= 3:
                A_s.append(L.auc(y[ok], Xs[ok, c]))
                A_w.append(L.auc(y[ok], Xw[ok, c]))
        A_s, A_w = np.array(A_s), np.array(A_w)
        if len(A_s) > 2:
            sep = lambda v: int((np.abs(v - 0.5) >= 0.1).sum())  # noqa: E731
            both = int(((np.abs(A_s - 0.5) >= 0.1) & (np.abs(A_w - 0.5) >= 0.1) & (np.sign(A_s - 0.5) == np.sign(A_w - 0.5))).sum())
            W.append(f"\nAll {len(A_s)} features with ≥ 3 positives and ≥ 3 rest on the common rows: correlation of AUC stored vs warm {np.corrcoef(A_s, A_w)[0, 1]:.3f}; "
                     f"mean |ΔAUC| {np.mean(np.abs(A_w - A_s)):.3f}; max |ΔAUC| {np.max(np.abs(A_w - A_s)):.3f}; features with |AUC − 0,5| ≥ 0,10: stored {sep(A_s)} · "
                     f"warm {sep(A_w)} · both (same sign) {both}.")
    return Mw


def q1c(P, W, Ms_all, T_all, E, Mw):
    """Q1c: models trained on the stored 2025 trades (value at the signal + max over the 3 min before, wu_min control) scored on the stored and
    the warm 2026 exact rows."""
    import q1
    Fs, Fw = P.Fs, P.Fw
    out_all = np.array([Fs.S[j]["out"] for j in T_all])
    yr_all = np.array([Fs.S[j]["yr"] for j in T_all])
    t_all = np.array([Fs.S[j]["t"] for j in T_all], np.int64)
    Tw = [P.pairs[i][1] for i in np.flatnonzero(P.trade)]
    Xa = q1.xmom(Fs, T_all, Ms_all, "sig")
    Xw_e = q1.xmom(Fw, Tw, Mw, "sig")
    have = np.isfinite(Xa).any(1)
    have_w = np.isfinite(Xw_e).any(1)
    wu_a = Fs.wu[T_all].reshape(-1, 1).astype(np.float32)
    wu_w = Fw.wu[Tw].reshape(-1, 1).astype(np.float32)
    nF = Fs.X.shape[1]
    out = out_all[E]
    W.append("\n## H. Q1c at the signal — models trained on the stored 2025 trades, scored on the 2026 exact trades with stored vs warm features\n")
    W.append(f"Training: stored 2025 engine trades with features ({int((have & (yr_all == '2025')).sum())}: stops {int(((out_all == 'stop') & have & (yr_all == '2025')).sum())}, "
             f"loss {int(((out_all != 'win') & have & (yr_all == '2025')).sum())}); PS-1267 parameters, min leaf max(15, 1 % of the rows), value at the signal + max over "
             "[signal − 3 min, signal) + wu_min; θ_q = the (1 − q) quantile of the model's score on a time-ordered inner 25 % hold-out of the training year. "
             f"Scored: the {len(out)} exact 2026 engine trades; common = rows with features in both. AUC with paired bootstrap ({DRAWS} draws).\n")
    W.append("| label | set | n stored / warm / common (pos) | AUC stored [CI] | AUC warm [CI] | warm − stored [CI] | rank corr of scores | wu gain % | "
             "fired at q 2 / 5 / 10 %: stored | warm |\n|---|---|---|---|---|---|---|---|---|---|")
    for lab in ("stop", "loss"):
        y_all = (out_all == "stop") if lab == "stop" else (out_all != "win")
        for st in ("T", "N", "A", "A-liq"):
            c = Fs.cols(st)
            cc = c + [nF + i for i in c]
            tr = have & (yr_all == "2025")
            if y_all[tr].sum() < 5:
                continue
            Xtr = np.hstack([Xa[:, cc], wu_a])
            b, th = L.fit(Xtr[tr], y_all[tr], t_all[tr], qs=(2, 5, 10))
            gi = b.feature_importance("gain")
            Xe_s = np.hstack([Xa[E][:, cc], wu_a[E]])
            Xe_w = np.hstack([Xw_e[:, cc], wu_w])
            ps = np.where(have[E], b.predict(Xe_s), np.nan)
            pw = np.where(have_w, b.predict(Xe_w), np.nan)
            ye = out != "win" if lab == "loss" else out == "stop"
            both = np.isfinite(ps) & np.isfinite(pw)
            a_s, a_w, ci_s, ci_w, ci_d = paired_auc(ye[both], ps[both], pw[both])
            rc = rank_corr(ps[both], pw[both])
            fire = lambda p: " / ".join(f"{int((p[np.isfinite(p)] >= th[q]).sum())}" for q in (2, 5, 10)) + f" of {int(np.isfinite(p).sum())}"  # noqa: E731
            W.append(f"| {lab} | {st} | {int(np.isfinite(ps).sum())} / {int(np.isfinite(pw).sum())} / {int(both.sum())} ({int(ye[both].sum())}) | {aci(a_s, ci_s)} | "
                     f"{aci(a_w, ci_w)} | {L.f3(a_w - a_s)} [{L.f3(ci_d[0])}; {L.f3(ci_d[1])}] | {L.f3(rc)} | {100 * gi[-1] / max(gi.sum(), 1e-12):.1f} | "
                     f"{fire(ps)} | {fire(pw)} |")


def control(sdir, cdir, smeta, cmeta, outp, rtol=1e-4, atol=1e-6):
    """amendment 10a FIX 1 (critic of PS-1289): the NEW extractor WITHOUT --nosnap on a few exact windows, then feat.py, against the stored feature
    pass (full2): frames (τ), every feature cell (X, XE, X9) within eps, the window meta. A difference is the extractor version, not the snapshot."""
    key = lambda r: (r["sym"], int(r["t"]))  # noqa: E731
    S = {key(r): r for r in map(json.loads, open(f"{sdir}/info.jsonl")) if "err" not in r}
    C = {key(r): r for r in map(json.loads, open(f"{cdir}/info.jsonl")) if "err" not in r}
    SM = {key(m): m for m in map(json.loads, open(smeta))}
    CM = {key(m): m for m in map(json.loads, open(cmeta))}
    W = ["# TK-968 968-A — extractor control (amendment 10a FIX 1): new extract955.py WITHOUT --nosnap vs the stored full2 — raw tables, no reading\n",
         f"Cells compared within rtol {rtol:g} / atol {atol:g} (NaN = NaN counts as equal); «exact» = bit-equal. Control windows {len(C)}, found in full2 {sum(k in S for k in C)}, "
         f"engine trades {sum(1 for r in C.values() if r['ev'] == 'trade' and r['src'] == 'engine')}.\n",
         "| setup | class | frames stored / control | τ equal | cells | within eps | bit-equal | NaN in one only | max rel Δ | tick s / c | D s / c | normL s / c | n_norm s / c | status s / c | exact s / c |\n"
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    tot = dict(cells=0, close=0, eq=0, nanm=0, full=0, n=0, tau=0)
    for k in sorted(C):
        rc, rs = C[k], S.get(k)
        cm, sm = CM.get(k) or {}, SM.get(k) or {}
        cls = rc["ev"] if rc["ev"] != "trade" else rc["out"]
        if rs is None:
            W.append(f"| {k[0]} {k[1]} | {cls} | not in full2 | | | | | | | | | | | | |")
            continue
        zs, zc = np.load(f"{sdir}/f/{rs['i']}.npz"), np.load(f"{cdir}/f/{rc['i']}.npz")
        tau_eq = len(zs["tau"]) == len(zc["tau"]) and bool(np.array_equal(zs["tau"], zc["tau"]))
        cells = close = eq = nanm = 0
        mx = 0.0
        if tau_eq:
            for blk in ("X", "XE", "X9"):
                a, b = np.asarray(zs[blk], float), np.asarray(zc[blk], float)
                both_nan = np.isnan(a) & np.isnan(b)
                cells += a.size
                close += int((np.isclose(a, b, rtol=rtol, atol=atol, equal_nan=True) | both_nan).sum())
                eq += int(((a == b) | both_nan).sum())
                nanm += int((np.isnan(a) ^ np.isnan(b)).sum())
                m = np.isfinite(a) & np.isfinite(b)
                if m.any():
                    mx = max(mx, float(np.max(np.abs(a[m] - b[m]) / np.maximum(np.abs(a[m]), 1e-12))))
        tot["n"] += 1
        tot["tau"] += int(tau_eq)
        tot["cells"] += cells
        tot["close"] += close
        tot["eq"] += eq
        tot["nanm"] += nanm
        tot["full"] += int(tau_eq and cells > 0 and close == cells)
        g = lambda d, f: d.get(f)  # noqa: E731
        ex = lambda m: (m.get("cov") or {}).get("exact")  # noqa: E731
        W.append(f"| {k[0]} {k[1]} | {cls} | {len(zs['tau'])} / {len(zc['tau'])} | {'yes' if tau_eq else 'NO'} | {cells} | "
                 f"{pct(close / cells) if cells else '—'} | {pct(eq / cells) if cells else '—'} | {nanm} | {mx:.2g} | {g(sm, 'tick')} / {g(cm, 'tick')} | "
                 f"{g(sm, 'D')} / {g(cm, 'D')} | {rs.get('normL')} / {rc.get('normL')} | {g(sm, 'n_norm')} / {g(cm, 'n_norm')} | "
                 f"{g(sm, 'status')} / {g(cm, 'status')} | {ex(sm)} / {ex(cm)} |")
    W.append(f"\nTotal: setups {tot['n']} · τ equal {tot['tau']} · every cell within eps in {tot['full']} setups · cells {tot['cells']} · within eps "
             f"{pct(tot['close'] / tot['cells']) if tot['cells'] else '—'} ({tot['close']}) · bit-equal {pct(tot['eq'] / tot['cells']) if tot['cells'] else '—'} ({tot['eq']}) · "
             f"NaN in one side only {tot['nanm']}.")
    os.makedirs(os.path.dirname(os.path.abspath(outp)), exist_ok=True)
    open(outp, "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("control done", flush=True)


def compare(sdir, wdir, wmeta, outp, models=True):
    L.PARAMS["num_threads"] = 2
    P = Pair(sdir, wdir, wmeta)
    W = ["# TK-968 968-A — warm vs snapshot-anchored replay of the 366 exact 2026 windows (amendment 10) — raw tables, no reading\n",
         dropped_header(P)]
    tables(P, W)
    context(P, W)
    if models:
        import q1
        T_all = [j for j, r in enumerate(P.Fs.S) if r["ev"] == "trade" and r["src"] == "engine"]
        Ms = q1.moments(P.Fs, T_all)
        keyed = {(P.Fs.S[j]["sym"], P.Fs.S[j]["t"]): a for a, j in enumerate(T_all)}
        E = np.array([keyed[(P.rs[i]["sym"], P.rs[i]["t"])] for i in np.flatnonzero(P.trade)])
        Mw = q1_single(P, W, Ms, T_all, E)
        q1c(P, W, Ms, T_all, E, Mw)
    os.makedirs(os.path.dirname(os.path.abspath(outp)), exist_ok=True)
    open(outp, "w", encoding="utf-8").write("\n".join(W) + "\n")
    open(os.path.join(os.path.dirname(os.path.abspath(outp)), "features-cmp.tsv"), "w", encoding="utf-8").write("\n".join(P.tsv) + "\n")
    print("compare done", flush=True)


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    if a[0] == "prep":
        prep(a[1], a[2], a[3], "--smoke" in sys.argv, "--control" in sys.argv)
    elif a[0] == "control":
        control(a[1], a[2], a[3], a[4], a[5])
    elif a[0] == "compare":
        compare(a[1], a[2], a[3], a[4], "--no-models" not in sys.argv)
    else:
        raise SystemExit(__doc__)
