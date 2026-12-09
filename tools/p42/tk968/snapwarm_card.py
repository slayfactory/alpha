#!/usr/bin/env python3
"""TK-968 968-A card lines asked by the live critic (P-2 read, `docs/research/reviews/tk968-snapwarm-full2-critic-2026-12-09.md` § 1): computed from the
srv outputs of the snapwarm run, nothing is re-extracted and no feature is recomputed.

  python3 snapwarm_card.py <stored feat dir (full2)> <warm feat dir> <warm win dir> <stored win dir> <out md>

(a) the setups behind the tape-gate share of table A2: setup, signal time, feature, moment, stored / warm value, |Δ| / stored; the warm status of each
    (partial = a chain break inside the window and the 30 min unverified span after it, chain break between the replay start and the moment,
    unverified span over the moment, bad flag of the warm frame) and an explicit check that its warm features are NOT taken from the stored store
    (the warm window files are regular files inside the warm tree with bytes that differ from the stored hours, the warm feature file belongs to the
    same meta line, the warm frames cache holds exactly that file's rows, and the warm arrays differ from the stored ones).
(b) the number of setups with ALL feature columns (the 164 features and the 24 shape flags) bit-equal at the signal, warm vs stored.
"""
import collections
import datetime
import hashlib
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import snapwarm as S  # noqa: E402


# ---------------------------------------------------------------- pure helpers (tested in test_snapwarm_card.py)
def offenders(Xs, Xw, ix, names=S.TAPE_FEATS, tol=S.TOL):
    """the rows behind the share of `cmp_stats` (same rule): both finite and |warm − stored| > tol·|stored| (stored = 0: any change)
    -> [(feature, row, stored, warm, |Δ| ÷ |stored| or inf)], n both finite per feature {name: n}."""
    out, n = [], {}
    for f in names:
        if f not in ix:
            continue
        a, b = np.asarray(Xs[:, ix[f]], float), np.asarray(Xw[:, ix[f]], float)
        ok = np.isfinite(a) & np.isfinite(b)
        n[f] = int(ok.sum())
        d = np.where(a != 0, np.abs(b - a) > tol * np.abs(a), b != 0)
        for r in np.flatnonzero(ok & d):
            out.append((f, int(r), float(a[r]), float(b[r]), float(abs(b[r] - a[r]) / abs(a[r])) if a[r] != 0 else float("inf")))
    return out, n


def bit_equal_cols(xs, xw):
    """per column: bit-equal (NaN against NaN counts as equal), rows × cols bool."""
    xs, xw = np.asarray(xs), np.asarray(xw)
    return (xs == xw) | (np.isnan(xs.astype(float)) & np.isnan(xw.astype(float)))


def all_equal_counts(Xs, Xw, both, ncols, nflags):
    """setups with a frame on both sides: n, n with all `ncols` columns bit-equal, n with the first ncols − nflags (the features without the shape
    flags) bit-equal, the number of differing columns per such setup (list), and per column the number of setups where it differs."""
    rows = np.flatnonzero(both)
    eq = bit_equal_cols(Xs[np.ix_(rows, range(ncols))], Xw[np.ix_(rows, range(ncols))])
    nd = (~eq).sum(1)
    return dict(n=len(rows), all_eq=int((nd == 0).sum()), feat_eq=int(((~eq[:, :ncols - nflags]).sum(1) == 0).sum()), ndiff=nd.tolist(), per_col=(~eq).sum(0).tolist())


def warm_status(m, t, off=0):
    """the warm window's status at the moment t + off from its meta line: partial (the extractor's flag: a chain break inside the window and the
    30 min unverified span after it), chain breaks between the replay start and the moment (also before the window start), unverified span
    over the moment, the age of the warm book at the moment (minutes since the replay start or the last chain break), snapshots ignored."""
    c = m.get("cov") or {}
    w0 = int(m.get("w0", 0))
    tm = t + off
    st0 = w0 + c.get("replay_start_rel_w0", 0)
    brk = [w0 + g for g in c.get("gaps_segment_rel_w0") or [] if w0 + g <= tm]
    spans = [(w0 + a, w0 + b) for a, b in c.get("unverified_spans_rel_w0") or []]
    over = [(a, b) for a, b in spans if a <= tm <= b]
    return dict(status=m.get("status"), partial=m.get("status") == "partial", n_break=len(brk), unverified_s=c.get("unverified_s") or 0.0, over=over,
                age_min=(tm - max([st0] + brk)) / 60_000, snaps=len(c.get("snaps_ignored_rel_w0") or []), nosnap=bool(c.get("nosnap")))


def status_label(ws, bad):
    """one word set: clean, or the list of what is not clean."""
    bits = []
    if ws["partial"]:
        bits.append(f"partial (unverified {ws['unverified_s']:.0f} s)")
    if ws["n_break"]:
        bits.append(f"chain break before the moment ×{ws['n_break']}")
    if ws["over"]:
        bits.append("unverified span over the moment")
    if bad:
        bits.append("warm frame bad-flagged")
    return "; ".join(bits) if bits else "clean"


# ---------------------------------------------------------------- the checks against the stored store
def md5(p, chunk=1 << 22):
    h = hashlib.md5()
    with open(p, "rb") as f:
        while True:
            b = f.read(chunk)
            if not b:
                return h.hexdigest()
            h.update(b)


def inside(path, root):
    return os.path.realpath(path).startswith(os.path.realpath(root) + os.sep)


def own_file(path, root, lo, hi):
    """a file the warm run wrote itself: a regular file (no symlink, one hard link, so no link to a stored file), inside the warm tree, with an
    mtime between the run's marks lo and hi (epoch s, ± 5 s)."""
    if not os.path.isfile(path) or os.path.islink(path) or not inside(path, root):
        return False
    st = os.stat(path)
    return st.st_nlink == 1 and lo - 5 <= st.st_mtime <= hi + 5


def stored_store_check(P, i, wfeat, wwin, swin, smeta_by_key, marks):
    """the explicit check for setup row i of the pair: -> (ok, [lines]). Every `ok` / `FAIL` line is a fact that decides; ok is False when a fact says
    the warm side may carry stored data. `marks` = mtimes (epoch s) of the run's `.done-prep` / `.done-extract` / `.done-feat`: the warm hour files and
    normals must have been written between prep and the end of the extraction, the warm feature file between the end of the extraction and the end of
    the feature pass. Lines starting with `note` are neutral: identical bytes of an hour file to the stored one only say that the hour's replay output
    is the same (an hour whose book the snapshot did not change); they do not decide."""
    js, jw = P.pairs[i]
    rs, rw = P.rs[i], P.rw[i]
    wm = P.wmeta[i]
    key = (rs["sym"], int(rs["anchor"]))
    out, ok = [], True

    def fact(cond, text):
        nonlocal ok
        ok &= bool(cond)
        out.append(("ok  " if cond else "FAIL ") + text)
    c = (wm or {}).get("cov") or {}
    fact(bool(wm) and c.get("nosnap") is True and "snaps_ignored_rel_w0" in c, "warm meta line carries the extractor's marker (`nosnap`, `snaps_ignored_rel_w0`)")
    fact(wm is not None and (wm["sym"], int(wm["t"])) == (rw["sym"], int(rw["t"])), f"warm meta line = warm feature row (i = {rw['i']}: {rw['sym']} {rw['t']})")
    sm = smeta_by_key.get(key)
    lo, hi = marks["prep"], marks["extract"]
    for f in (wm or {}).get("files") or []:
        wp = os.path.join(wwin, "h", f)
        fact(own_file(wp, wwin, lo, hi), f"warm hour file {f}: written by the warm run (regular file, one link, inside the warm tree, mtime between prep and the end of the extraction)")
        stem = f.split("~")[0].replace(".tk955", "")
        sp = next((os.path.join(swin, "h", g) for g in (sm or {}).get("files") or [] if g.replace(".tk955", "") == stem), None)
        if os.path.isfile(wp) and sp and os.path.exists(sp):
            same = md5(wp) == md5(sp)
            out.append(f"note {f}: bytes {'identical to' if same else 'differ from'} the stored hour file {os.path.basename(sp)} ({os.path.getsize(wp)} / {os.path.getsize(sp)} bytes)")
        else:
            out.append(f"note {f}: the stored hour file was not found under {swin}/h — the bytes are not compared")
    npath = os.path.join(wwin, "n", f"{rs['sym']}-{int(rs['anchor'])}.npz")
    fact(own_file(npath, wwin, lo, hi), f"warm normals n/{rs['sym']}-{int(rs['anchor'])}.npz: written by the warm run (same conditions)")
    fp = os.path.join(wfeat, "f", f"{rw['i']}.npz")
    fact(own_file(fp, wfeat, marks["extract"], marks["feat"]), f"warm feature file f/{rw['i']}.npz: written by the warm feature pass (regular file, one link, inside the warm "
                                                               "feature tree, mtime between the end of the extraction and the end of the feature pass)")
    zw = np.load(fp)
    zs = np.load(os.path.join(P.Fs.d, "f", f"{rs['i']}.npz"))
    Xw_file = np.hstack([zw["X"], zw["XE"], zw["X9"]]).astype(np.float32)
    Xs_file = np.hstack([zs["X"], zs["XE"], zs["X9"]]).astype(np.float32)
    a, b = P.Fw.start[jw], P.Fw.start[jw + 1]
    cache = P.Fw.X[a:b, :Xw_file.shape[1]]
    fact(cache.shape == Xw_file.shape and bool(bit_equal_cols(cache, Xw_file).all()) and np.array_equal(P.Fw.tau[a:b], zw["tau"]),
         "the warm frames cache holds exactly the rows of that warm feature file (same τ, every cell)")
    same_grid = Xw_file.shape == Xs_file.shape and np.array_equal(zw["tau"], zs["tau"])
    nd = int((~bit_equal_cols(Xs_file, Xw_file)).sum()) if same_grid else -1
    fact(nd != 0, f"warm feature cells differ from the stored ones ({nd} of {Xw_file.size} cells; τ grid equal: {same_grid}) — not the stored store")
    return ok, out


# ---------------------------------------------------------------- the report
def card(sdir, wdir, wwin, swin, outp):
    P = S.Pair(sdir, wdir, os.path.join(wwin, "meta.jsonl"))
    smeta = {(m["sym"], int(m["anchor"])): m for m in map(json.loads, open(os.path.join(swin, "meta.jsonl")))}
    W = ["# TK-968 968-A — card lines for the critic's P-2 read (computed from the srv outputs, nothing recomputed)\n"]
    G = {}
    for nm, off in S.MOMENTS:
        G[nm] = P.grab(off, False, "trade" if off == 4 else None) + (off,)
    # --- (a)
    W.append("## (a) The setups behind the tape-gate share (table A2): |Δ| > 20 % of the stored value, both frames finite\n")
    rows, per_set = [], collections.defaultdict(list)
    cnt = {}
    for nm, (Xs, Xw, gs, gw, idx, off) in G.items():
        off_, n = offenders(Xs, Xw, P.ix)
        for f, r, a, b, rel in off_:
            i = int(idx[r])
            rows.append((nm, off, f, i, a, b, rel, n[f]))
            per_set[i].append((nm, f))
        for f in S.TAPE_FEATS:
            cnt[(nm, f)] = (sum(1 for x in off_ if x[0] == f), n.get(f, 0))
    W.append("Per feature and moment: setups beyond 20 % / n both finite (share). Zero cells omitted.\n")
    W.append("| feature | moment | setups beyond 20 % | n both | share |\n|---|---|---|---|---|")
    for (nm, f), (k, n) in cnt.items():
        if k:
            W.append(f"| {f} | {nm} | {k} | {n} | {S.pct(k / n)} |")
    W.append(f"\nDistinct setups: {len(per_set)}; setup × feature × moment cells: {len(rows)}.\n")
    W.append("| setup (symbol · signal t ms · UTC) | class | moment | feature | stored | warm | \\|Δ\\| ÷ stored | warm status at the moment | warm age, min | snapshots ignored | "
             "frame used: lag behind the moment, s (stored / warm) |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for nm, off, f, i, a, b, rel, n in sorted(rows, key=lambda x: (x[3], x[0], x[2])):
        rs, wm = P.rs[i], P.wmeta[i]
        ws = warm_status(wm, rs["t"], off)
        k = S.frame(P.Fw, P.pairs[i][1], rs["t"] + off, True)
        bad = bool(k >= 0 and P.Fw.bad[k])
        utc = datetime.datetime.fromtimestamp(rs["t"] / 1000, datetime.timezone.utc).strftime("%d.%m %H:%M:%S")
        cls = rs["ev"] if rs["ev"] != "trade" else rs["out"]
        ks_, kw_ = P.Fs.at(P.pairs[i][0], rs["t"] + off), P.Fw.at(P.pairs[i][1], rs["t"] + off)  # the last GOOD frame at or before the moment (the rule of the whole report)
        lag = " / ".join(f"{(rs['t'] + off - F.tau[k_]) / 1000:.2f}" if k_ >= 0 else "—" for F, k_ in ((P.Fs, ks_), (P.Fw, kw_)))
        W.append(f"| {rs['sym']} · {rs['t']} · {utc} | {cls} | {nm} | {f} | {a:.6g} | {b:.6g} | {S.pct(rel) if np.isfinite(rel) else '∞'} | {status_label(ws, bad)} | "
                 f"{ws['age_min']:.1f} | {ws['snaps']} | {lag} |")
    W.append("\nWarm status in the whole warm pass (360 windows): " + ", ".join(f"{k} {v}" for k, v in sorted(collections.Counter(
        (m or {}).get("status") for m in P.wmeta).items(), key=str)) + "; with a chain break between the replay start and the signal: "
        f"{sum(1 for i, r in enumerate(P.rs) if warm_status(P.wmeta[i], r['t'])['n_break'])}.\n")
    W.append("### Check: the warm features of these setups are not taken from the stored store\n")
    root = os.path.dirname(os.path.abspath(wwin.rstrip(os.sep)))
    marks = {k: os.path.getmtime(os.path.join(root, f".done-{k}")) for k in ("prep", "extract", "feat")}
    W.append("Marks of the run (UTC): " + ", ".join(f"{k} {datetime.datetime.fromtimestamp(v, datetime.timezone.utc):%d.%m %H:%M:%S}" for k, v in marks.items()) + ".\n")
    allok = True
    for i in sorted(per_set):
        rs = P.rs[i]
        ok, lines = stored_store_check(P, i, wdir, wwin, swin, smeta, marks)
        allok &= ok
        W.append(f"**{rs['sym']} {rs['t']} — {'no stored data on the warm side' if ok else 'FAIL: THE WARM SIDE MAY CARRY STORED DATA — THE READ WOULD BE VOID'}**\n")
        W += [f"- {x}" for x in lines]
        W.append("")
    W.append(f"**Result: {len(per_set)} setups checked, " + ("none has warm features taken from the stored store." if allok else
             "AT LEAST ONE FAILS — THE P-2 READ IS VOID UNTIL THE CAUSE IS FOUND.") + "**\n")
    # --- (b)
    W.append("## (b) Setups with ALL feature columns bit-equal, warm vs stored (NaN against NaN counts as equal; setups with a frame on both sides)\n")
    W.append("| moment | setups | frame on both sides | all 188 columns bit-equal | all 164 features bit-equal (shape flags aside) | differing columns per setup p50 / p90 / max |\n|---|---|---|---|---|---|")
    sig = None
    for nm, (Xs, Xw, gs, gw, idx, off) in G.items():
        r = all_equal_counts(Xs, Xw, gs & gw, P.nF, S.NSH)
        nd = np.array(r["ndiff"])
        W.append(f"| {nm} | {len(idx)} | {r['n']} | **{r['all_eq']}** | {r['feat_eq']} | {int(np.median(nd))} / {int(np.percentile(nd, 90))} / {int(nd.max())} |")
        if nm == "signal":
            sig = r
    W.append(f"\nAt the signal: **{sig['all_eq']} of {sig['n']}** setups with a frame on both sides have all {P.nF} columns bit-equal "
             f"({sig['n']} of the {len(G['signal'][4])} compared; the others have no warm frame at the signal, bad-flagged). Columns that differ in most setups at the signal "
             "(feature · setups where it differs):\n")
    top = np.argsort(-np.array(sig["per_col"]))[:8]
    W.append("| feature | family | setups where it differs |\n|---|---|---|")
    for c in top:
        W.append(f"| {P.Fs.names[c]} | {P.Fs.fam[P.Fs.names[c]]} | {sig['per_col'][c]} |")
    os.makedirs(os.path.dirname(os.path.abspath(outp)), exist_ok=True)
    open(outp, "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("card done", flush=True)


if __name__ == "__main__":
    if len(sys.argv) != 6:
        raise SystemExit(__doc__)
    card(*sys.argv[1:])
