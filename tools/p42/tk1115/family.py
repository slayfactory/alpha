#!/usr/bin/env python3
"""TK-1117 part W — the family ledger and the family-wide null of the idea lane (`idea.sh`).

A loop of seconds raises the number of features looked at by orders; a screened «yes» is then the best of K, with K unknown to the reader (record `tk1108-turbo-critic-idea2answer`, part W). This module is
the counter and the correction:

  ledger   one line per run, appended to ONE file (the family ledger, all sets): the family name, the hash of the feature code, the signal-set key, the plan mode, the held-back windows, and per judged
           cell its statistic and ALL its null draws (in draw order, float32, base64). A family is rebuilt from the file alone.
  null     the family-wide null of the same-count signal null of the engine (`signull.rs`, TK-1114 part N): the number of a draw is by (stream, draw, window, table row), and the stream is by (feature code hash,
           column) since the TK-1117 fix: draw d of two features is INDEPENDENT random numbers, so their null statistics T_f,d are independent and the max over the features of the draw d is the max the family
           would have reached under the null. (Before the fix every feature drew the SAME numbers: the T_f,d of 56 noise features moved together at correlation 0.88 and the max-T null came out too LOW,
           median 2.01 and p95 3.18 against 3.18 and 3.89 for independent draws: a positive dependence between the null statistics lowers the max, so the family p is too SMALL and the false family p <= 0.05
           was 12 % at K = 5 and 50 % at K = 57. The dependence is anti-conservative, not conservative; `draw_dependence` below checks it on every answer.)

The statistic of a judged cell is its z: (score - mean of its own draws) / sd of its own draws, so a cell of a wide null and a cell of a narrow one weigh the same. A feature (set, code hash, column) has the
statistic T_f = the best z over its judged cells (the real best against the same cells' best under every draw: exact for the cells, as the engine's blind sample is). The family null is M_d = max over the
features f of T_f,d. Per answer, for each feature of the run: p_feature = (1 + #{d: T_f,d >= T_f}) / (D + 1) and p_family = (1 + #{d: M_d >= T_f}) / (D + 1) (max-T, Westfall–Young). K is the count of features
the family has screened, signal sets counted: (set key, code hash, column) once each; a saved edit of the code is a new feature.

What it does not do (printed with every report): a feature that no judged cell carries (the blind sample missed it, the mask is degenerate) is counted in K and is NOT in the max (the null is then smaller than
the family's: the label says how many); the draws of two signal sets are different random numbers on different rows, taken as independent (a coin-day overlap between sets makes the REAL statistics of two features dependent while the null
draws are not: that makes the max-T null too high, the family p too large: conservative); records with different seeds do not make one family null (refused, the per-feature p stays); the stake-weight mode has 19 shuffled controls instead of draws, no common numbers: its
features are counted in K and carry the Bonferroni bound min(1, p x K) only.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import math
import os
import sys
import time

import numpy as np

try:
    import fcntl  # srv (Linux): the ledger is appended under a lock; the PC runs the tests only
except ImportError:  # pragma: no cover
    fcntl = None

V = 1
MIN_SD = 1e-9  # a null with no spread (a cell whose draws are all the same) has no z


class FamilyError(Exception):
    """A refusal with a message (the CLI exits 2)."""


# ───────────────────────────── the ledger ─────────────────────────────


def sha_text(*parts) -> str:
    h = hashlib.sha256()
    for p in parts:
        h.update(p if isinstance(p, bytes) else str(p).encode("utf-8"))
        h.update(b"\x00")
    return h.hexdigest()


def set_key_of(stamp_text: str) -> str:
    """The key of a signal set: its windows, the `rows_key` of each (the hash of the signal rows) and the signal count; not the native columns (a new column on the same rows is the same signals)."""
    rows = []
    for ln in stamp_text.splitlines():
        f = ln.split()
        if len(f) >= 3:
            rows.append(" ".join(f[:3]))
    return sha_text("set", *sorted(rows))[:16]


def run_key_of(entries_txt: str, spec_txt: str, null_cfg: dict) -> str:
    """What fixes the cells of a run and its draws: the entries (thresholds included), the spec, the null settings. The same key is the same run (a rerun replaces the older line, it is not a new trial)."""
    return sha_text("run", entries_txt, spec_txt, json.dumps(null_cfg, sort_keys=True))[:16]


def enc_f32(a) -> str:
    return base64.b64encode(np.ascontiguousarray(a, dtype="<f4").tobytes()).decode("ascii")


def dec_f32(s: str, shape) -> np.ndarray:
    return np.frombuffer(base64.b64decode(s), dtype="<f4").reshape(shape).astype(np.float64)


def f32(x: float) -> float:
    return float(np.float32(x))


def line_of(rec: dict) -> str:
    """One compact JSON line, `family` first (a reader skips the other families without parsing them)."""
    return json.dumps({"family": rec["family"], **{k: v for k, v in rec.items() if k != "family"}}, separators=(",", ":"), ensure_ascii=False)


def append_record(path: str, rec: dict) -> None:
    """Append one line under an exclusive lock (two answers may finish at the same moment)."""
    d = os.path.dirname(path)
    if d:
        os.makedirs(d, exist_ok=True)
    data = (line_of(rec) + "\n").encode("utf-8")
    with open(path, "ab") as f:
        if fcntl:
            fcntl.flock(f, fcntl.LOCK_EX)
        try:
            f.write(data)
            f.flush()
        finally:
            if fcntl:
                fcntl.flock(f, fcntl.LOCK_UN)


def read_records(path: str, family: str) -> list:
    """The records of one family, file order. A line of another family is skipped by its prefix, not parsed."""
    if not os.path.exists(path):
        return []
    pre = '{"family":' + json.dumps(family, ensure_ascii=False) + ","
    out = []
    with open(path, "r", encoding="utf-8") as f:
        for ln in f:
            if ln.startswith(pre):
                out.append(json.loads(ln))
    return out


# ───────────────────────────── the record of a run ─────────────────────────────


def judged_cells(draws_json: dict, entries: dict) -> tuple[list, np.ndarray, np.ndarray]:
    """The judged cells of an engine run (`signull-draws.json`) as ledger cells: (meta list, real [n], draws [n, D]). `entries` = {entry id: {col, op, q}} of the plan; a cell whose action is not a mask
    entry of the plan is refused (the family cannot say which feature it judges)."""
    meta, real, rows = [], [], []
    for c in draws_json.get("cells", []):
        act = c.get("action", "")
        if not act.startswith("mask en="):
            raise FamilyError(f"cell {c.get('variant_id')}: action `{act}` is not a mask entry")
        eid = act[len("mask en="):]
        e = entries.get(eid)
        if e is None or e.get("col") is None:
            raise FamilyError(f"cell {c.get('variant_id')}: entry `{eid}` is not a column entry of the plan")
        ds = c["draw_scores"]
        if len(ds) != draws_json["draws"]:
            raise FamilyError(f"cell {c.get('variant_id')}: {len(ds)} draw scores, {draws_json['draws']} draws")
        meta.append({"col": e["col"], "op": e.get("op"), "q": e.get("q"), "entry": eid, "id": c["variant_id"], "label": c.get("label", "ok"), "need": c.get("need"), "pool": c.get("pool")})
        real.append(f32(c["real_score"]))
        rows.append(ds)
    d = np.array(rows, dtype=np.float64).reshape(len(rows), int(draws_json["draws"]))
    return meta, np.array(real, dtype=np.float64), d


def make_run_record(*, family, ts, tag, set_name, set_key, code_sha256, feature_file, mode, run_key, windows, held, columns, screened, null, seed, draws, cells=None, real=None, draw_scores=None, wt=None, stream=None) -> dict:
    """The record of one run. `cells` (meta), `real` and `draw_scores` ([n, D]) of the judged cells go in as they are (float32); `wt` carries the stake-weight features with their controls."""
    rec = {
        "family": family, "v": V, "kind": "run", "ts": ts, "tag": tag, "set": set_name, "set_key": set_key, "code_sha256": code_sha256, "feature_file": feature_file, "mode": mode, "run_key": run_key,
        "windows": list(windows), "held_back": list(held), "columns": list(columns), "screened": screened, "null": null, "seed": seed, "draws": draws,
    }
    if stream is not None:
        rec["stream"] = stream  # the code identity the engine mixed into the draw streams (TK-1117): absent in a record of the older shared stream
    if cells:
        a = np.asarray(draw_scores, dtype=np.float64)
        rec["cells"] = cells
        rec["real"] = [f32(x) for x in real]
        rec["draws_shape"] = [int(a.shape[0]), int(a.shape[1])]
        rec["draws_b64"] = enc_f32(a)
    if wt:
        rec["wt"] = wt
    return rec


def make_promote_record(*, family, ts, tag, set_name, set_key, code_sha256, held, reveal_no, cell, result) -> dict:
    return {"family": family, "v": V, "kind": "promote", "ts": ts, "tag": tag, "set": set_name, "set_key": set_key, "code_sha256": code_sha256, "held_back_revealed": list(held), "reveal_no": reveal_no, "cell": cell, "result": result}


# ───────────────────────────── the family null ─────────────────────────────


def zcells(rec: dict, d_use: int, stat: str = "z"):
    """(z_real [n], z_draws [n, d_use], keep [n] bool) of the judged cells of a run record; a cell with no spread in its draws is not kept."""
    if not rec.get("cells"):
        return np.zeros(0), np.zeros((0, d_use)), np.zeros(0, dtype=bool)
    n, d = rec["draws_shape"]
    dr = dec_f32(rec["draws_b64"], (n, d))[:, :d_use]
    re_ = np.array(rec["real"], dtype=np.float64)
    if stat == "raw":
        return re_, dr, np.ones(n, dtype=bool)
    mu = dr.mean(axis=1)
    sd = dr.std(axis=1, ddof=1) if d_use > 1 else np.zeros(n)
    keep = sd > MIN_SD
    sd1 = np.where(keep, sd, 1.0)
    return (re_ - mu) / sd1, (dr - mu[:, None]) / sd1[:, None], keep


def dedupe_runs(records: list) -> list:
    """Run records, the later line of the same run key replacing the earlier."""
    by = {}
    for r in records:
        if r.get("kind") == "run":
            by[r["run_key"]] = r
    return list(by.values())


def feature_id(r: dict, col: str) -> tuple:
    return (r["mode"], r["set_key"], r["code_sha256"], col)


def family_null(records: list, stat: str = "z", matrix: bool = False) -> dict:
    """The family report from the records of one family. Returns features (one dict each), the max-statistic null and the counts; `ok` False with `why` when the draws cannot be put together.
    `matrix`: also `T_matrix` [judged features, D] (the best z of each feature under every draw) and `T_real` [judged features], in feature order, for the calibration checks."""
    runs = dedupe_runs(records)
    promos = [r for r in records if r.get("kind") == "promote"]
    feats: dict = {}  # id -> dict(sets, code, col, mode, cells..., runs)
    for r in sorted(runs, key=lambda r: (r["set_key"], r["code_sha256"], r["run_key"])):
        for col in r.get("columns", []):
            f = feats.setdefault(feature_id(r, col), {"mode": r["mode"], "set": r["set"], "set_key": r["set_key"], "code": r["code_sha256"], "col": col, "runs": [], "cells": 0, "z": [], "zd": []})
            f["runs"].append(r["run_key"])
    seeds = sorted({r["seed"] for r in runs if r.get("cells")})
    drawn = [r for r in runs if r.get("cells")]
    out = {
        "stat": stat, "K": len(feats), "K_sets": len({f["set_key"] for f in feats.values()}), "K_runs": len(runs), "K_variants": sum(int(r.get("screened", {}).get("variants", 0)) for r in runs),
        "reveals": len(promos), "lean_runs": sum(1 for r in runs if (r.get("null") or {}).get("kind") == "best_rows"), "ok": True, "why": "", "draws": 0, "seed": None, "features": [],
    }
    if not drawn:
        out.update(ok=False, why="no run of the family has judged cells with draws")
    elif len(seeds) > 1:
        out.update(ok=False, why=f"runs with different signal-null seeds {seeds} cannot make one family null (their draws are not the same random numbers)")
    else:
        d_use = min(int(r["draws"]) for r in drawn)
        out.update(draws=d_use, seed=seeds[0])
        out["unstreamed"] = sum(1 for r in drawn if r.get("stream") is None)  # runs of an engine older than the per-feature stream (TK-1117): drawn from ONE shared stream
        for r in drawn:
            zr, zd, keep = zcells(r, d_use, stat)
            for i, c in enumerate(r["cells"]):
                f = feats.get(feature_id(r, c["col"]))
                if f is None:
                    continue
                f["cells"] += 1
                if keep[i]:
                    f["z"].append(zr[i])
                    f["zd"].append(zd[i])
    judged = []
    for fid in sorted(feats):
        f = feats[fid]
        t_real = max(f["z"]) if f["z"] else None
        t_d = np.max(np.array(f["zd"]), axis=0) if f["zd"] else None
        item = {k: f[k] for k in ("mode", "set", "set_key", "code", "col", "cells", "runs")}
        item.update(usable=len(f["z"]), T=None if t_real is None else float(t_real))
        if t_d is not None and out["ok"]:
            judged.append(t_d)
            item["_td"] = t_d
        out["features"].append(item)
    if out["ok"] and judged:
        m = np.max(np.array(judged), axis=0)
        out["max_null"] = m
        if matrix:
            out["T_matrix"] = np.array(judged)
            out["T_real"] = np.array([it["T"] for it in out["features"] if it["T"] is not None and it.get("usable")])
        dd = out["draws"]
        for it in out["features"]:
            if it["T"] is None or "_td" not in it:
                it["p_feature"] = it["p_family"] = None
                continue
            it["p_feature"] = float((1 + int((it["_td"] >= it["T"]).sum())) / (dd + 1))
            it["p_family"] = float((1 + int((m >= it["T"]).sum())) / (dd + 1))
        out["K_in_max"] = len(judged)
        out["dependence"] = draw_dependence(np.array(judged))
    elif out["ok"]:
        out.update(ok=False, why="no feature has a judged cell with a spread in its draws")
        out["K_in_max"] = 0
    else:
        out["K_in_max"] = 0
    for it in out["features"]:
        it.pop("_td", None)
        it["bonferroni"] = None if it.get("p_feature") is None else min(1.0, it["p_feature"] * out["K"])
    # the stake-weight features: counted, control p x K only
    for r in runs:
        for w in (r.get("wt") or {}).get("features", []):
            fid = (r["mode"], r["set_key"], r["code_sha256"], w["col"])
            it = next((x for x in out["features"] if (x["mode"], x["set_key"], x["code"], x["col"]) == fid), None)
            if it is not None:
                it["p_feature"] = w.get("p_ctrl")
                it["p_family"] = None
                it["bonferroni"] = None if w.get("p_ctrl") is None else min(1.0, w["p_ctrl"] * out["K"])
                it["controls"] = w.get("k")
    return out


CORR_WARN = 0.15  # mean pairwise correlation of the features' null statistics: independent draws give 0 +- 0.02 at 400 draws (1 / sqrt(D) per pair, averaged over pairs); 0.15 is 7 sd away
P95_WARN = 0.30   # z: the p95 of the family max against the p95 of the same matrix with every feature's draws permuted independently (D = 400: the sd of a p95 is about 0.1)


def draw_dependence(t_matrix: np.ndarray, seed: int = 1117) -> dict | None:
    """The check that the family null is not built from dependent draws (TK-1117, the verifier's finding): the null statistics T_f,d of the features must not move together across d. Two numbers, both from the
    null draws alone and NOT the null against itself: the mean pairwise correlation of the rows of `t_matrix` [features, D], and the family max of the matrix against the family max of the SAME matrix with the
    draws of each feature permuted on their own (the independent version of this very null; a shared stream makes the first max lower than the second). `ok` False when the correlation is over CORR_WARN or
    the p95 of the shared max is below the independent one by more than P95_WARN. None for fewer than 3 features or 50 draws."""
    k, d = t_matrix.shape
    if k < 3 or d < 50:
        return None
    sd = t_matrix.std(axis=1)
    live = sd > 1e-12
    n = int(live.sum())
    if n < 3:
        return None
    x = t_matrix[live]
    x = x - x.mean(axis=1, keepdims=True)
    x = x / np.sqrt((x * x).sum(axis=1, keepdims=True))
    c = np.einsum("id,jd->ij", x, x)  # the correlation matrix without BLAS (a thread pool of 8 on a loaded host costs more than the 1.3 M flops)
    mean_corr = float((c.sum() - n) / (n * (n - 1)))
    out = {"ok": mean_corr <= CORR_WARN, "mean_corr": mean_corr, "p95_shared": None, "p95_independent": None, "median_shared": None, "median_independent": None, "features": n}
    if mean_corr > CORR_WARN / 3:  # the second leg costs about as much as the first: only when the correlation is not clearly zero (independent draws give 0 +- 0.02)
        perm = np.random.default_rng(seed).permuted(t_matrix, axis=1)  # every row shuffled on its own
        m_sh, m_ind = t_matrix.max(axis=0), perm.max(axis=0)
        q = lambda x: float(np.quantile(x, 0.95))  # noqa: E731
        out.update(p95_shared=q(m_sh), p95_independent=q(m_ind), median_shared=float(np.median(m_sh)), median_independent=float(np.median(m_ind)))
        out["ok"] = out["ok"] and out["p95_independent"] - out["p95_shared"] <= P95_WARN
    return out


def fwer_leave_one_out(t_matrix: np.ndarray, alpha: float = 0.05, step: int = 1) -> float:
    """Calibration of the family null by exchangeability: take each draw j in turn as the «real» vector (its T_f,j for every feature), the other draws as the null, and count how often the smallest family
    p of the features is <= alpha. Under a null that is what it claims, this share is about alpha (the chance that any feature of the family looks good)."""
    k, d = t_matrix.shape
    hits = trials = 0
    for j in range(0, d, step):
        rest = np.delete(t_matrix, j, axis=1)
        m = rest.max(axis=0)
        tf = t_matrix[:, j]
        p = (1 + (m[None, :] >= tf[:, None]).sum(axis=1)) / (rest.shape[1] + 1)
        hits += int(p.min() <= alpha)
        trials += 1
    return hits / trials


def fmt_p(x) -> str:
    return "-" if x is None else f"{x:.4f}"


def render(rep: dict, mine: list | None = None, name: str = "") -> list:
    """The family block of an answer card. `mine` = [(mode, set_key, code, col)] of the run being answered (printed first, marked); None = every feature."""
    L = []
    k, kin = rep["K"], rep.get("K_in_max", 0)
    unj = k - kin
    L.append(
        f"FAMILY {name}: K = {k} feature(s) screened ({rep['K_sets']} signal set(s), {rep['K_runs']} run(s), {rep['K_variants']} variants); {kin} in the max-statistic null"
        + (f", {unj} counted but not judged (no judged cell with a spread: the null is smaller than the family)" if unj else "")
        + f"; holdout looked at {rep['reveals']} time(s)"
    )
    if not rep["ok"]:
        L.append(f"  family null: «не посчитано» — {rep['why']}; per-feature p and K stand, no family-adjusted p")
    else:
        mx = rep["max_null"]
        L.append(
            f"  family null: max over the features of the draw, {rep['draws']} draws of seed {rep['seed']}, statistic {rep['stat']}; its median {float(np.median(mx)):.2f}, p95 {float(np.quantile(mx, 0.95)):.2f}, max {float(mx.max()):.2f}"
            + ("  (z = score standardised by the cell's own draws)" if rep["stat"] == "z" else "")
        )
    if rep.get("unstreamed"):
        L.append(
            f"  WARNING shared stream: {rep['unstreamed']} run(s) were drawn by an engine without the per-feature stream (TK-1117): every such feature drew the same numbers, their null statistics move together "
            "and the family null is too LOW (p family too small); rerun them with the current engine"
        )
    dep = rep.get("dependence")
    if dep is not None and not dep["ok"]:
        L.append(
            f"  WARNING calibration: the null statistics of the {dep['features']} features move together (mean pairwise correlation {dep['mean_corr']:.2f}, family max p95 {dep['p95_shared']:.2f} against {dep['p95_independent']:.2f} "
            "with every feature's draws independent): the family null is too LOW and p family too SMALL, do not read it (records drawn from one shared stream, before the TK-1117 per-feature stream)"
        )
    if rep.get("lean_runs"):
        L.append(f"  LEAN: {rep['lean_runs']} run(s) judged the best rows of their sweep (chosen by the real score), not a blind sample: their p is too small and the family null built from them is not valid; rerun with a sample")
    feats = rep["features"]
    if mine is not None:
        ms = set(mine)
        feats = [f for f in feats if (f["mode"], f["set_key"], f["code"], f["col"]) in ms]
    L.append(f"  {'feature':<28} {'cells':>5} {'T (z)':>7} {'p feature':>10} {'p family':>9} {'p x K':>7}")
    for f in feats:
        t = "-" if f["T"] is None else f"{f['T']:.2f}"
        why = "" if f["usable"] else "  not judged"
        if f["mode"] == "wt":
            why = f"  stake weight: {f.get('controls', '?')} shuffled controls, no common draws, Bonferroni only"
        L.append(f"  {f['col'][:28]:<28} {f['cells']:>5} {t:>7} {fmt_p(f.get('p_feature')):>10} {fmt_p(f.get('p_family')):>9} {fmt_p(f.get('bonferroni')):>7}{why}")
    L.append("  p feature: the feature's best judged cell against the draws of the same cells; p family: against the largest statistic any screened feature reached in the same draw (K counts every code hash and signal set once).")
    return L


# ───────────────────────────── CLI ─────────────────────────────


def cmd_report(a):
    recs = read_records(a.ledger, a.family)
    if not recs:
        print(f"family {a.family}: no records in {a.ledger}")
        return 1
    rep = family_null(recs, a.stat)
    print("\n".join(render(rep, None, a.family)))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sp = ap.add_subparsers(dest="cmd", required=True)
    r = sp.add_parser("report", help="the family null of a ledger file")
    r.add_argument("--ledger", required=True)
    r.add_argument("--family", required=True)
    r.add_argument("--stat", default="z", choices=["z", "raw"])
    r.set_defaults(fn=cmd_report)
    a = ap.parse_args(argv)
    try:
        return a.fn(a)
    except FamilyError as e:
        print(f"family: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
