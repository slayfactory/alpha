#!/usr/bin/env python3
"""TK-1115 part L — idea → answer, the no-build lane (the Python half of `idea.sh`).

A new feature enters the grid engine as a per-signal value column through the importer that exists (`breakout xcols --from-ftab`), so no engine build stands between the saved code and the answer.
This module has the four steps that are not the engine's:

  feat    the feature (`feature.py` function over the per-window signal arrays | `values.csv` | the output of the `.rs` host) → the engine's ftab files `sym,sig_ms,<name>…[,asof_ms]` per window;
          the prefix probe (look-ahead): a value of a row must not change when the rows after it are cut away.
  plan    the entries file (the base config + one `from=` mask line per threshold of the feature) and the spec (the screening spec + `en = all`) of the masked sweep.
  answer  the table read from the sweep's own files (`run.json`, the dump of every box, `signal_null.txt`): per mask entry the exit configs it improves of the total, the best row against the base at the
          same exit config, trades kept, months below zero, the share of the best month in the gain, the nulls the sweep carries.
  ledger  one line per idea (the hash of the feature code, the columns, the spec, the cells) appended to the set's idea ledger.

The engine does the keys (`sym`, `sig_ms` in the engine's ms from the grid start of the window), the fixed point (round(value × scale) into an `i32`), the look-ahead refusals of `asof_ms` and the mask; this file adds
nothing to a decision of a trade. Money numbers of the answer are the engine's own (percent of the deposit); nothing here computes one.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import math
import os
import re
import sys
import time

import numpy as np

REC = 112  # one box of the dump (`eval::DUMP_BYTES`)
NM = 17  # month buckets of a record: 16 selection windows + the last one
PORT_KEYS = {"c", "m", "mm", "s_glob", "w", "ww", "p", "busy", "reentry", "fu", "en", "wt"}  # `spec::PORT_KEYS`
NAME_RE = re.compile(r"^[A-Za-z][A-Za-z0-9_]*$")
RESERVED = {"sym", "sig_ms", "asof_ms", "window"}
I32_LIM = 2_000_000_000


class LaneError(Exception):
    """A refusal of the lane with a message for the author of the feature (the exit code of the CLI is 2)."""


# ───────────────────────────── the signals of a window ─────────────────────────────


class Win:
    """The signals of one window as numpy arrays: one row per distinct `(sym, sig_ms)` key of the table, sorted by `(sig_ms, sym)`.

    window       the name of the window (`y08`, `wa`, …)
    t0_ms        epoch ms of the grid start; `sig_ms` below is relative to it, the engine's way
    sym          str array, the coin of each row
    sig_ms       int64 array, the signal moment in ms from the grid start
    sig_epoch_ms int64 array, `t0_ms + sig_ms`
    cols         name → float64 array, NaN = unknown: the value columns of the table that are known at the signal (`known_at = signal`); a column known later is not handed over
    A feature may use only data that end at `sig_epoch_ms` of its own row; the prefix probe checks what can be checked from outside (`probe`)."""

    def __init__(self, window, t0_ms, sym, sig_ms, cols):
        self.window = window
        self.t0_ms = int(t0_ms)
        self.sym = sym
        self.sig_ms = sig_ms
        self.cols = cols
        self.n = len(sig_ms)

    @property
    def sig_epoch_ms(self):
        return self.sig_ms + self.t0_ms

    def take(self, idx):
        """A sub-window of the rows `idx` (an index array or a boolean mask), same order."""
        return Win(
            self.window,
            self.t0_ms,
            self.sym[idx],
            self.sig_ms[idx],
            {k: v[idx] for k, v in self.cols.items()},
        )


def read_ftab_text(path):
    """An engine ftab file → (header, rows as lists of str). A header must start `sym,sig_ms`."""
    with open(path, newline="", encoding="utf-8") as f:
        rd = csv.reader(f)
        head = next(rd, None)
        if not head or head[0] != "sym" or head[1] != "sig_ms":
            raise LaneError(f"{path}: the header must start with `sym,sig_ms`")
        rows = [r for r in rd if r]
    return head, rows


def _num(s):
    s = s.strip()
    if s == "" or s.lower() in ("na", "none", "null"):
        return math.nan
    return float(s)


def load_window(path, window, t0_ms, signal_cols):
    """The exported signals of a window (`xcols --ftab-cols` output) → `Win`. Only the columns named in `signal_cols` (the ones known at the signal) are handed over."""
    head, rows = read_ftab_text(path)
    pos = {h: i for i, h in enumerate(head)}
    seen = set()
    keep = []
    for r in rows:
        k = (r[0], int(r[1]))
        if k in seen:  # the same key on several rows of a superset table: the value is the key's, one row here
            continue
        seen.add(k)
        keep.append(r)
    keep.sort(key=lambda r: (int(r[1]), r[0]))
    sym = np.array([r[0] for r in keep], dtype=object)
    sig_ms = np.array([int(r[1]) for r in keep], dtype=np.int64)
    cols = {}
    for c in signal_cols:
        if c in pos:
            cols[c] = np.array([_num(r[pos[c]]) if pos[c] < len(r) else math.nan for r in keep], dtype=np.float64)
    return Win(window, t0_ms, sym, sig_ms, cols)


# ───────────────────────────── the feature ─────────────────────────────


def load_feature_module(path):
    """The feature file as a fresh module, compiled from the text every time: no `.pyc` is read, so a file saved twice within the same second (same size, same mtime second) is still the file as saved."""
    import types

    src = open(path, encoding="utf-8").read()
    m = types.ModuleType("idea_feature")
    m.__file__ = path
    try:
        exec(compile(src, path, "exec"), m.__dict__)
    except SyntaxError as e:
        raise LaneError(f"{path}: {e}")
    if not callable(getattr(m, "feature", None)):
        raise LaneError(f"{path}: define `def feature(w):` returning {{name: array}} (one value per row of `w`, NaN = unknown)")
    return m


def call_feature(fn, w):
    """`fn(w)` → {name: float64 array of len w.n}, plus the optional `asof_ms` (int array). Names and values are checked."""
    out = fn(w)
    if not isinstance(out, dict) or not out:
        raise LaneError("feature(w) must return a non-empty dict {name: array}")
    res = {}
    for k, v in out.items():
        if k != "asof_ms" and (not NAME_RE.match(k) or k in RESERVED):
            raise LaneError(f"column name `{k}`: letters, digits, `_`, starting with a letter, not one of {sorted(RESERVED)}")
        a = np.asarray(v, dtype=np.float64 if k != "asof_ms" else np.int64)
        if a.shape != (w.n,):
            raise LaneError(f"column `{k}` of window {w.window}: {a.shape} values for {w.n} rows")
        if k != "asof_ms" and np.isinf(a).any():
            raise LaneError(f"column `{k}` of window {w.window} has an infinite value (use NaN for unknown)")
        res[k] = a
    return res


def probe(fn, w, full, fracs=(0.5, 0.25)):
    """The prefix probe (look-ahead, array level): `feature` on the first k rows must give, for those rows, what it gave on all rows. A value that depends on a LATER row changes when the later rows are cut.
    Returns a list of messages (empty = passed). It cannot see a datum read from outside the arrays (a file of prices): that stays with the author, `asof_ms` is the machine check for it."""
    bad = []
    for fr in fracs:
        k = int(w.n * fr)
        if k < 2:
            continue
        sub = call_feature(fn, w.take(np.arange(k)))
        for name, a in full.items():
            if name == "asof_ms":
                continue
            b = sub.get(name)
            if b is None:
                bad.append(f"{w.window}: column `{name}` missing when the last {w.n - k} rows are cut")
                continue
            ok = np.isclose(a[:k], b, rtol=1e-9, atol=1e-12, equal_nan=True)
            if not ok.all():
                i = int(np.argmin(ok))
                bad.append(
                    f"{w.window}: `{name}` of row {i} ({w.sym[i]} sig_ms {w.sig_ms[i]}) is {float(a[i])!r} with all {w.n} rows and {float(b[i])!r} with the first {k}: it reads a later row (look-ahead); {int((~ok).sum())} of {k} rows differ"
                )
    return bad


def choose_scale(arrs, given=None):
    """The fixed-point scale of a column: the author's (`SCALE = {name: int}` in the feature file) or the largest power of ten ≤ 1e6 that keeps `round(value × scale)` inside an `i32`."""
    if given:
        return int(given)
    mx = 0.0
    for a in arrs:
        f = a[np.isfinite(a)]
        if f.size:
            mx = max(mx, float(np.abs(f).max()))
    if mx == 0.0:
        return 1000
    sc = 1
    while sc < 1_000_000 and mx * sc * 10 < I32_LIM:
        sc *= 10
    if mx * sc >= I32_LIM:
        raise LaneError(f"the largest value {mx:g} does not fit an i32 even at scale 1: scale the feature down")
    return sc


def fmt_val(x):
    return "" if not math.isfinite(x) else repr(float(x))


def write_ftab(path, w, cols, asof=None):
    """The engine's ftab text of a window: `sym,sig_ms,<names…>[,asof_ms]`, one row per signal row of `w` (unknown = empty cell)."""
    names = list(cols)
    with open(path, "w", newline="", encoding="utf-8") as f:
        f.write("sym,sig_ms," + ",".join(names) + ("," + "asof_ms" if asof is not None else "") + "\n")
        for i in range(w.n):
            f.write(f"{w.sym[i]},{int(w.sig_ms[i])}," + ",".join(fmt_val(cols[n][i]) for n in names))
            if asof is not None:
                f.write(f",{int(asof[i])}")
            f.write("\n")


def file_sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        h.update(f.read())
    return h.hexdigest()


def read_tables(path):
    """`window<TAB>t0_epoch_ms<TAB>signal cols (comma list)` per line → [(window, t0, [cols])]."""
    out = []
    for ln in open(path, encoding="utf-8"):
        ln = ln.rstrip("\n")
        if not ln:
            continue
        w, t0, cols = (ln.split("\t") + [""])[:3]
        out.append((w, int(t0), [c for c in cols.split(",") if c]))
    return out


HERE = os.path.dirname(os.path.abspath(__file__))


def make_rs_compute(snippet, workdir, signal_cols):
    """A `feature.rs` snippet → a function `fn(win) -> dict` that runs the compiled host (`rs_host.rs`, std only, `rustc -O`, no cargo and no engine crate). The host binary is kept by the hash of the source."""
    import shutil
    import subprocess

    src = open(os.path.join(HERE, "rs_host.rs"), encoding="utf-8").read().replace("// @@SNIPPET@@", open(snippet, encoding="utf-8").read())
    h = hashlib.sha256(src.encode()).hexdigest()[:12]
    os.makedirs(workdir, exist_ok=True)
    exe = os.path.join(workdir, f"rs-host-{h}")
    if not os.path.exists(exe):
        import glob

        rustc = os.environ.get("RUSTC") or shutil.which("rustc")
        for cand in ["/root/.cargo/bin/rustc", os.path.expanduser("~/.cargo/bin/rustc")] + sorted(glob.glob("/opt/rbuild/rustup/toolchains/*/bin/rustc")):
            if not rustc and os.path.exists(cand):
                rustc = cand
        if not rustc:
            raise LaneError("rustc not found: set RUSTC=<path> (the host of a .rs snippet is compiled with `rustc -O`, once per source)")
        sp = exe + ".rs"
        with open(sp, "w", encoding="utf-8") as f:
            f.write(src)
        r = subprocess.run([rustc, "-O", "--edition", "2021", "-o", exe, sp], capture_output=True, text=True)
        if r.returncode != 0:
            raise LaneError("rustc refused the snippet:\n" + "\n".join(r.stderr.splitlines()[:25]))
    cnt = [0]

    def fn(w):
        cnt[0] += 1
        base = os.path.join(workdir, f"job{os.getpid()}-{cnt[0]}")
        names = [c for c in signal_cols if c in w.cols]
        with open(base + ".tsv", "w", encoding="utf-8") as f:
            f.write("sym\tsig_ms" + "".join("\t" + c for c in names) + "\n")
            for i in range(w.n):
                f.write(f"{w.sym[i]}\t{int(w.sig_ms[i])}" + "".join("\t" + fmt_val(w.cols[c][i]) for c in names) + "\n")
        with open(base + ".jobs", "w", encoding="utf-8") as f:
            f.write(f"{base}.tsv\t{base}.csv\t{w.window}\t{w.t0_ms}\n")
        r = subprocess.run([exe, base + ".jobs"], capture_output=True, text=True)
        if r.returncode != 0:
            raise LaneError("the .rs host failed: " + "\n".join((r.stderr or r.stdout).splitlines()[-8:]))
        head, rows = read_ftab_text(base + ".csv")
        out = {}
        for j, n in enumerate(head[2:], start=2):
            out[n] = np.array([_num(r_[j]) if j < len(r_) else math.nan for r_ in rows], dtype=np.float64)
        for ext in (".tsv", ".jobs", ".csv"):
            os.remove(base + ext)
        return out

    return fn


def cmd_feat(a):
    tabs = read_tables(a.tables)
    os.makedirs(a.out, exist_ok=True)
    kind = os.path.splitext(a.feature)[1].lower()
    t_start = time.time()
    meta = {"feature": os.path.abspath(a.feature), "sha256": file_sha256(a.feature), "kind": kind, "windows": {}}
    if kind == ".csv":
        names, scales = convert_values_csv(a.feature, tabs, a.out, meta)
        meta.update({"names": names, "scales": scales, "known_at": "signal", "probe": "n/a (a file of values)", "probe_findings": 0})
    elif kind in (".py", ".rs"):
        scale_given = {}
        if kind == ".py":
            m = load_feature_module(a.feature)
            scale_given = dict(getattr(m, "SCALE", {}) or {})
            fn = m.feature
        else:
            fn = make_rs_compute(a.feature, os.path.join(a.out, "rs"), sorted({c for _, _, cs in tabs for c in cs}))
            for mm in re.finditer(r"^//\s*SCALE:\s*(.+)$", open(a.feature, encoding="utf-8").read(), re.M):  # `// SCALE: name=1000, other=1`
                for kv in mm.group(1).split(","):
                    if "=" in kv:
                        k_, v_ = kv.split("=")
                        scale_given[k_.strip()] = int(v_)
        wins = [(w, load_window(os.path.join(a.indir, f"ftab-{w}.csv"), w, t0, cols)) for w, t0, cols in tabs]
        outs, problems = [], []
        for w, win in wins:
            full = call_feature(fn, win)
            names = [k for k in full if k != "asof_ms"]
            if outs and names != outs[0][2]:
                raise LaneError(f"window {w}: columns {names} differ from the first window's {outs[0][2]}")
            if a.probe != "off":
                problems += probe(fn, win, full)
            if "asof_ms" in full:
                late = np.where(full["asof_ms"] > win.sig_ms)[0]
                if late.size:
                    i = int(late[0])
                    raise LaneError(
                        f"window {w}: row {i} ({win.sym[i]} sig_ms {win.sig_ms[i]}) has asof_ms {int(full['asof_ms'][i])} after the signal: look-ahead, refused ({late.size} rows)"
                    )
            outs.append((w, win, names, full))
        if problems:
            msg = "prefix probe: " + "; ".join(problems[:6]) + (f" … ({len(problems)} findings)" if len(problems) > 6 else "")
            if a.probe == "error":
                raise LaneError(msg + "  [PROBE=warn to go on, PROBE=off to skip]")
            print("WARNING " + msg, file=sys.stderr)
        names = outs[0][2]
        native = {c for _, _, cs in tabs for c in cs}
        clash = [n for n in names if n in native]
        if clash and not a.allow_native_names:
            raise LaneError(f"column name(s) {clash} are native columns of the tables; name the feature differently")
        scales = {n: choose_scale([o[3][n] for o in outs], scale_given.get(n)) for n in names}
        for w, win, _, full in outs:
            write_ftab(os.path.join(a.out, f"ftab-{w}.csv"), win, {n: full[n] for n in names}, full.get("asof_ms"))
            meta["windows"][w] = {"rows": win.n, "known": {n: int(np.isfinite(full[n]).sum()) for n in names}}
        meta.update({"names": names, "scales": scales, "known_at": getattr(m, "KNOWN_AT", "signal") if kind == ".py" else "signal", "probe": a.probe, "probe_findings": len(problems)})
    else:
        raise LaneError(f"{a.feature}: expected .py, .csv or .rs")
    meta["feature_s"] = round(time.time() - t_start, 3)
    with open(os.path.join(a.out, "feature.json"), "w", encoding="utf-8") as f:
        json.dump(meta, f, indent=1)
    with open(os.path.join(a.out, "names.arg"), "w", encoding="utf-8") as f:  # the importer's `--ftab-names`
        f.write(",".join(f"{n}:{meta['scales'][n]}:{meta.get('known_at', 'signal')}" for n in meta["names"]))
    print(f"feat: {len(meta['names'])} column(s) {','.join(meta['names'])} over {len(tabs)} windows in {meta['feature_s']} s (probe {meta['probe']}, {meta['probe_findings']} findings, sha256 {meta['sha256'][:12]})")


def convert_values_csv(path, tabs, out, meta):
    """`values.csv`: `window,sym,sig_ms|sig_epoch_ms,<names…>[,asof_ms]` (engine ms from the grid start, or epoch ms) split into the per-window ftab files. Returns (names, scales)."""
    with open(path, newline="", encoding="utf-8") as f:
        rd = csv.reader(f)
        head = next(rd)
        rows = [r for r in rd if r]
    pos = {h: i for i, h in enumerate(head)}
    if "window" not in pos or "sym" not in pos:
        raise LaneError(f"{path}: the header needs `window,sym` and `sig_ms` or `sig_epoch_ms`")
    tcol = "sig_ms" if "sig_ms" in pos else ("sig_epoch_ms" if "sig_epoch_ms" in pos else None)
    if tcol is None:
        raise LaneError(f"{path}: the header needs `sig_ms` (engine ms from the grid start) or `sig_epoch_ms`")
    names = [h for h in head if h not in RESERVED and h != "sig_epoch_ms"]
    for n in names:
        if not NAME_RE.match(n):
            raise LaneError(f"column name `{n}`: letters, digits, `_`, starting with a letter")
    asof = "asof_ms" in pos
    t0s = {w: t0 for w, t0, _ in tabs}
    byw = {w: [] for w, _, _ in tabs}
    for r in rows:
        w = r[pos["window"]]
        if w in byw:
            ms = int(float(r[pos[tcol]]))
            if tcol == "sig_epoch_ms":
                ms -= t0s[w]
            ao = None
            if asof:
                if not r[pos["asof_ms"]].strip():
                    raise LaneError(f"{path}: an empty asof_ms (window {w}, {r[pos['sym']]}): give it on every row or drop the column")
                ao = int(float(r[pos["asof_ms"]]))
                if tcol == "sig_epoch_ms":
                    ao -= t0s[w]
            byw[w].append((r[pos["sym"]], ms, [r[pos[n]] for n in names], ao))
    if not any(byw.values()):
        raise LaneError(f"{path}: no row of a window of this set ({sorted(byw)})")
    arrs = {n: [] for n in names}
    for w, rs in byw.items():
        with open(os.path.join(out, f"ftab-{w}.csv"), "w", newline="", encoding="utf-8") as f:
            f.write("sym,sig_ms," + ",".join(names) + (",asof_ms" if asof else "") + "\n")
            for sym, ms, vals, ao in rs:
                f.write(f"{sym},{ms}," + ",".join(vals) + ("," + ("" if ao is None else str(ao)) if asof else "") + "\n")
                for n, v in zip(names, vals):
                    arrs[n].append(_num(v))
        meta["windows"][w] = {"rows": len(rs)}
    meta["asof"] = asof
    return names, {n: choose_scale([np.array(v, dtype=np.float64)]) for n, v in arrs.items()}


# ───────────────────────────── the plan: entries and spec ─────────────────────────────


def spec_counts(text):
    """(exit configs E, portfolio variants P without `en`) of a spec text — the axes in `spec::PORT_KEYS` are the portfolio ones."""
    e = p = 1
    for ln in text.splitlines():
        ln = ln.split("#")[0].strip()
        if not ln or "=" not in ln:
            continue
        k, v = ln.split("=", 1)
        k = k.strip()
        toks = v.split()
        if len(toks) == 1 and toks[0].count(":") == 2:
            lo, hi, st = (float(x) for x in toks[0].split(":"))
            n = int(math.floor((hi - lo) / st + 1e-9)) + 1
        else:
            n = len(toks)
        if k == "en":
            continue
        if k in PORT_KEYS:
            p *= n
        else:
            e *= n
    return e, p


def passes(v, hi, fv):
    """`ftab::passes`: no value passes; `hi` drops value > fv, `lo` drops value < fv."""
    if v is None or (isinstance(v, float) and math.isnan(v)):
        return True
    return not (v > fv if hi else v < fv)


def read_import_values(ftab_dir, tabs, name, scale):
    """The fixed-point values of a column over all windows as the engine will hold them (`round(x × scale)`, half away from zero) → int64 array of the known rows."""
    vals = []
    for w, _, _ in tabs:
        head, rows = read_ftab_text(os.path.join(ftab_dir, f"ftab-{w}.csv"))
        j = head.index(name)
        seen = set()
        for r in rows:
            k = (r[0], r[1])
            if k in seen:
                continue
            seen.add(k)
            x = _num(r[j]) if j < len(r) else math.nan
            if math.isfinite(x):
                y = x * scale
                vals.append(int(math.floor(abs(y) + 0.5)) * (1 if y >= 0 else -1))
    return np.array(vals, dtype=np.int64)


def mask_lines(name, scale, ivals, qs, ops, base_keys, fu):
    """One `from=` entry line per (op, quantile) of the column. The threshold is a value of the column itself (`i / scale`), so the engine's float compare has no edge. Returns [(id, line, info)]."""
    out = []
    seen = {}
    if ivals.size == 0:
        raise LaneError(f"column {name}: no known value in any window")
    n = ivals.size
    for op in ops:
        for q in qs:
            thr_i = int(np.quantile(ivals, q / 100.0, method="lower"))
            fv = thr_i / scale
            hi = op == "hi"
            kept = int((ivals <= thr_i).sum() if hi else (ivals >= thr_i).sum())  # `passes` on the quantised value: hi drops value > fv, lo drops value < fv
            if kept == n or kept == 0:
                continue  # a mask that drops nothing or everything
            key = (op, thr_i)
            if key in seen:
                continue
            seen[key] = True
            eid = f"{name}_{'le' if hi else 'ge'}{q:g}".replace(".", "p")
            line = f"{eid} from=a {base_keys} fa={name} fo={op} fv={fv!r} fu={fu}"
            out.append((eid, line, {"col": name, "op": op, "q": q, "fv": fv, "kept_known": kept / n}))
    return out


def cmd_plan(a):
    rc = import_stats(a.run, read_tables(a.tables))
    if rc:
        return rc
    meta = json.load(open(os.path.join(a.run, "ftab", "feature.json"), encoding="utf-8"))
    tabs = read_tables(a.tables)
    base_line = next(ln for ln in open(a.base_line_file, encoding="utf-8") if ln.strip() and not ln.lstrip().startswith("#")).strip()
    bid, _, base_keys = base_line.partition(" ")
    if bid != "a":
        raise LaneError(f"{a.base_line_file}: the first line must be the unfiltered config `a …` (it is `{bid}`)")
    qs = [float(x) for x in a.qs.replace(",", " ").split()]
    ops = [x for x in a.ops.replace(",", " ").split()]
    ents = [("a", base_line, {"col": None})]
    for name in meta["names"]:
        sc = meta["scales"][name]
        iv = read_import_values(os.path.join(a.run, "ftab"), tabs, name, sc)
        ents += mask_lines(name, sc, iv, qs, ops, base_keys, a.fu)
    ids = [e[0] for e in ents]
    if len(set(ids)) != len(ids):
        raise LaneError(f"entry ids are not unique: {ids}")
    with open(os.path.join(a.run, "entries.txt"), "w", encoding="utf-8") as f:
        for _, ln, _ in ents:
            f.write(ln + "\n")
    spec = [ln for ln in open(a.spec, encoding="utf-8").read().splitlines() if not re.match(r"^\s*en\s*=", ln)]
    spec.append("en = all")
    with open(os.path.join(a.run, "spec.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(spec) + "\n")
    e, p = spec_counts("\n".join(spec))
    plan = {"entries": [{"id": i, **inf} for i, _, inf in ents], "exit_configs": e, "port_variants": p, "variants": e * p * len(ents)}
    with open(os.path.join(a.run, "plan.json"), "w", encoding="utf-8") as f:
        json.dump(plan, f, indent=1)
    print(f"plan: {len(ents)} entries (base + {len(ents) - 1} masks), {e} exit configs x {p} portfolio x {len(ents)} = {plan['variants']} variants")


# ───────────────────────────── the answer ─────────────────────────────


def read_dump(run):
    """Every box of the dump: arrays id, cells, net[NM] (percent of the deposit), n[3], sum[3], unres."""
    d = os.path.join(run, "dump")
    bufs = []
    for fn in sorted(os.listdir(d)):
        if fn.startswith("dump-") and fn.endswith(".bin"):
            b = open(os.path.join(d, fn), "rb").read()
            if len(b) % REC:
                raise LaneError(f"{fn}: {len(b)} bytes are not whole boxes of {REC}")
            bufs.append(np.frombuffer(b, dtype=np.uint8).reshape(-1, REC))
    if not bufs:
        raise LaneError(f"{d}: no dump files (run xgrid with --dump)")
    a = np.concatenate(bufs)
    rid = a[:, 0:8].copy().view("<u8").ravel()
    cells = a[:, 8:16].copy().view("<u8").ravel()
    net = a[:, 16:84].copy().view("<f4").reshape(-1, NM).astype(np.float64)
    n3 = a[:, 84:96].copy().view("<u4").reshape(-1, 3)
    order = np.argsort(rid, kind="stable")
    return rid[order], cells[order], net[order], n3[order]


def answer(run, entries, spec_text, top_note=""):
    """The answer table of a masked sweep (text, dict). Per exit config e and entry k the best box over the portfolio cells is the value; ids are `e * N * P + k * P + rest`."""
    js = json.load(open(os.path.join(run, "run.json"), encoding="utf-8"))
    E, P = spec_counts(spec_text)
    N = len(entries)
    total = js["variants"] + js.get("invalid_variants", 0)
    if E * N * P != total:
        raise LaneError(f"the grid {E} exit x {N} entries x {P} portfolio = {E * N * P} variants, run.json counts {total}: the id layout is not what this reader expects")
    rid, cells, net, n3 = read_dump(run)
    if int(cells.sum()) != js["variants"]:
        raise LaneError(f"the dump's boxes cover {int(cells.sum())} variants, run.json {js['variants']}")
    e_i = rid // (N * P)
    k_i = (rid // P) % N
    sum16 = net[:, :16].sum(axis=1)
    trades = n3.sum(axis=1)
    key = k_i.astype(np.int64) * E + e_i.astype(np.int64)
    ordr = np.lexsort((sum16, key))  # by key, then by sum16 ascending: the last of a key is its best box
    ks = key[ordr]
    last = np.r_[ks[1:] != ks[:-1], True]
    pick = ordr[last]
    if len(pick) != N * E:
        raise LaneError(f"{len(pick)} (entry, exit config) pairs in the dump, expected {N * E}")
    best = np.full((N, E), -np.inf)
    best_box = np.full((N, E), -1, dtype=np.int64)
    best[k_i[pick], e_i[pick]] = sum16[pick]
    best_box[k_i[pick], e_i[pick]] = pick
    rows = []
    base = best[0]
    for k, ent in enumerate(entries):
        b = best[k]
        ek = int(np.argmax(b))
        j = int(best_box[k, ek])
        jb = int(best_box[0, ek])
        r = {
            "id": ent["id"],
            "kept": ent.get("kept_known"),
            "best_exit": ek,
            "best_net": float(b[ek]),
            "months_lt0": int((net[j, :16] < 0).sum()),
            "trades": int(trades[j]),
            "base_net_same_exit": float(base[ek]),
        }
        if k > 0:
            d = b - base
            r["improved"] = int((d > 1e-9).sum())
            r["worse"] = int((d < -1e-9).sum())
            r["median_delta"] = float(np.median(d))
            dm = net[j, :NM] - net[jb, :NM]
            tot = float(dm.sum())
            pos = float(dm[dm > 0].sum())
            r["delta_best"] = float(b[ek] - base[ek])
            r["best_month_share"] = float(dm.max() / tot) if tot > 1e-9 else None  # > 1: without the best bucket the gain is below zero
            r["trades_kept"] = float(trades[j] / trades[jb]) if trades[jb] else None
            r["delta_months"] = [float(x) for x in dm]
            r["pos_gain"] = pos
        r["net_months"] = [float(x) for x in net[j, :NM]]
        rows.append(r)
    return rows, js, {"E": E, "P": P, "N": N, "boxes": int(len(rid))}


def fmt_pct(x):
    return "-" if x is None else (">100%" if x > 1.0 else f"{100 * x:.0f}%")


def render(rows, js, dims, head):
    L = []
    L.append(head)
    L.append(
        f"grid: {dims['E']} exit configs x {dims['P']} portfolio x {dims['N']} entries = {js['variants']} variants in {dims['boxes']} boxes; sweep wall {js.get('wall_s', float('nan')):.2f} s, {js.get('threads', '?')} threads"
    )
    L.append(
        "unit: net = percent of the deposit (engine money), sum over the 16 window buckets; value of an exit config = its best box over the portfolio cells; in-sample, the best of K entries x exit configs (read the null lines below)"
    )
    L.append("")
    hdr = f"{'entry':<24}{'known kept':>12}{'exits better':>16}{'median d':>10}{'best row net':>14}{'d vs base':>11}{'trades kept':>12}{'months<0':>9}{'best-month share':>17}"
    L.append(hdr)
    L.append("-" * len(hdr))
    for r in rows:
        if r["id"] == "a":
            L.append(f"{'a (base)':<24}{'100%':>12}{'-':>16}{'-':>10}{r['best_net']:>14.3f}{'-':>11}{'-':>12}{r['months_lt0']:>9}{'-':>17}")
        else:
            imp = f"{r['improved']} of {dims['E']}"
            L.append(
                f"{r['id']:<24}{fmt_pct(r['kept']):>12}{imp:>16}{r['median_delta']:>+10.3f}{r['best_net']:>14.3f}{r['delta_best']:>+11.3f}{fmt_pct(r['trades_kept']):>12}{r['months_lt0']:>9}{fmt_pct(r['best_month_share']):>17}"
            )
    L.append("")
    cand = [r for r in rows if r["id"] != "a"]
    if cand:
        b = max(cand, key=lambda r: r["best_net"])
        L.append(f"best entry by its best row: {b['id']} (exit config {b['best_exit']}); net by bucket m01..m16,b17 (percent of the deposit), entry vs base at the same exit config:")
        L.append("  entry " + " ".join(f"{x:7.2f}" for x in b["net_months"]))
        base_m = [x - d for x, d in zip(b["net_months"], b["delta_months"])]
        L.append("  base  " + " ".join(f"{x:7.2f}" for x in base_m))
        L.append("  delta " + " ".join(f"{x:+7.2f}" for x in b["delta_months"]))
        L.append("")
    return "\n".join(L)


def null_lines(run, js):
    """The nulls the sweep carries, as text: the sign-flip null with re-selection and the signal-level null of the mask axis (the best-of-cells line and the first rows; the file has all)."""
    out = []
    nl = js.get("null")
    if isinstance(nl, dict) and "best_row" in nl:
        br = nl["best_row"]
        wf = ", ".join(f"{w.get('procedure')} p {w.get('p_sum'):.4f}" for w in nl.get("walk_forward", []) if "p_sum" in w)
        out.append(f"sign-flip null with re-selection ({nl.get('draws')} draws, {nl.get('label')}): p of the best row {br.get('p_best_row'):.4f}; walk-forward picks: {wf}")
    elif isinstance(nl, dict) and "status" in nl:
        out.append(f"sign-flip null: {nl['status']}")
    elif nl is None:
        out.append("sign-flip null: not run")
    p = os.path.join(run, "signal_null.txt")
    if os.path.exists(p):
        txt = [x.strip() for x in open(p, encoding="utf-8").read().splitlines() if x.strip()]
        out.append("signal-level null of the mask axis (the same count of signals per window and month drawn at random, the action = the mask):")
        head = [x for x in txt if x.startswith("signal-level null")]
        rank = [x for x in txt if x.startswith("rank ")]
        best = [x for x in txt if x.startswith("best of")]
        out += ["  " + x[:230] for x in head + rank[:3] + best]
        if len(rank) > 3:
            out.append(f"  ({len(rank) - 3} more judged rows in {p})")
        if not rank:
            out += ["  " + x[:230] for x in txt[:3] if x not in head]
    else:
        out.append("signal-level null: not run")
    return out


def cmd_answer(a):
    plan = json.load(open(os.path.join(a.run, "plan.json"), encoding="utf-8"))
    meta = json.load(open(os.path.join(a.run, "ftab", "feature.json"), encoding="utf-8"))
    spec_text = open(os.path.join(a.run, "spec.txt"), encoding="utf-8").read()
    xr = os.path.join(a.run, "xgrid")
    rows, js, dims = answer(xr, plan["entries"], spec_text)
    head = f"IDEA ANSWER  feature {os.path.basename(meta['feature'])} sha256 {meta['sha256'][:12]}  columns {','.join(meta['names'])}  set {a.set}  windows {a.windows}"
    txt = render(rows, js, dims, head) + "\n" + "\n".join(null_lines(xr, js)) + "\n"
    with open(os.path.join(a.run, "answer.txt"), "w", encoding="utf-8") as f:
        f.write(txt)
    with open(os.path.join(a.run, "answer.json"), "w", encoding="utf-8") as f:
        json.dump({"rows": rows, "dims": dims, "ledger": js.get("ledger")}, f, indent=1)
    print(txt)


def cmd_ledger(a):
    meta = json.load(open(os.path.join(a.run, "ftab", "feature.json"), encoding="utf-8"))
    plan = json.load(open(os.path.join(a.run, "plan.json"), encoding="utf-8"))
    try:
        js = json.load(open(os.path.join(a.run, "xgrid", "run.json"), encoding="utf-8"))
    except OSError:
        js = {}
    ld = js.get("ledger") or {}
    line = {
        "ts": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "tag": a.tag,
        "set": a.set,
        "feature_file": meta["feature"],
        "feature_sha256": meta["sha256"],
        "columns": meta["names"],
        "entries": len(plan["entries"]),
        "variants": plan["variants"],
        "spec_fnv64": ld.get("spec_fnv64"),
        "engine_cells": ld.get("cells"),
        "walks": ld.get("walks"),
        "stage_s": json.loads(a.stages) if a.stages else None,
    }
    with open(a.file, "a", encoding="utf-8") as f:
        f.write(json.dumps(line) + "\n")
    print(f"ledger: line appended to {a.file} (feature sha256 {meta['sha256'][:12]})")


def cmd_inspect(a):
    """The set's tables: `window<TAB>t0<TAB>signal-known native columns` → tables.tsv, and the stamp (the rows_key of every window) that tells whether the cached export is still the tables'."""
    lines, stamp = [], []
    for item in a.supers.split(","):
        w, d = item.split("=", 1)
        t = json.load(open(os.path.join(d, "xtable.json"), encoding="utf-8"))
        cols, rk = [], "none"
        xp = os.path.join(d, "xcols.json")
        if os.path.exists(xp):
            x = json.load(open(xp, encoding="utf-8"))
            cols = [c["name"] for c in x["cols"] if c.get("kind") == "i32" and c.get("known_at", "signal") == "signal"]
            rk = x.get("rows_key", "?")
        lines.append(f"{w}\t{t['t0_epoch_ms']}\t{','.join(cols)}")
        stamp.append(f"{w} {rk} {t.get('n_sig', '?')} {','.join(cols)}")
    with open(a.out, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    with open(a.stamp, "w", encoding="utf-8") as f:
        f.write("\n".join(stamp) + "\n")
    cols = lines[0].split("\t")[2] if lines else ""
    print(cols)


IMP_RE = re.compile(r"file rows (\d+) matched (\d+) unmatched (\d+) repeated (\d+), table rows without a value (\d+), asof (\w+)")


def import_stats(run, tabs):
    """The importer's lines of the windows → one coverage line; a window that matched nothing is refused (the keys do not meet: units of sig_ms?). Returns an exit code."""
    tot = dict(file=0, matched=0, unmatched=0, rep=0, without=0)
    bad = []
    for w, _, _ in tabs:
        p = os.path.join(run, f"import-{w}.log")
        txt = open(p, encoding="utf-8").read() if os.path.exists(p) else ""
        m = IMP_RE.search(txt)
        if not m:
            bad.append(f"{w}: no import line ({txt.strip()[-200:]})")
            continue
        f_, ma, un, rp, wo = (int(m.group(i)) for i in range(1, 6))
        tot["file"] += f_
        tot["matched"] += ma
        tot["unmatched"] += un
        tot["rep"] += rp
        tot["without"] += wo
        if ma == 0 and f_ > 0:
            bad.append(f"{w}: {f_} file rows, none matched a signal of the table (sig_ms in the engine's ms from the grid start?)")
    if bad:
        print("idea: import problem: " + " | ".join(bad), file=sys.stderr)
        return 2
    print(f"import: file rows {tot['file']}, matched {tot['matched']}, unmatched {tot['unmatched']}, repeated {tot['rep']}, table rows without a value {tot['without']}")
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sp = ap.add_subparsers(dest="cmd", required=True)
    f = sp.add_parser("feat")
    f.add_argument("--tables", required=True, help="tab file: window, t0_epoch_ms, signal-known columns")
    f.add_argument("--indir", required=True, help="the exported signals ftab-<window>.csv")
    f.add_argument("--feature", required=True)
    f.add_argument("--out", required=True)
    f.add_argument("--probe", default="error", choices=["error", "warn", "off"])
    f.add_argument("--allow-native-names", action="store_true", help="a feature column may carry the name of a native column (the byte-equality proof does)")
    f.set_defaults(fn=cmd_feat)
    p = sp.add_parser("plan")
    p.add_argument("--run", required=True)
    p.add_argument("--tables", required=True)
    p.add_argument("--base-line-file", required=True)
    p.add_argument("--spec", required=True)
    p.add_argument("--qs", default="25 50 75")
    p.add_argument("--ops", default="hi lo")
    p.add_argument("--fu", default="1")
    p.set_defaults(fn=cmd_plan)
    r = sp.add_parser("answer")
    r.add_argument("--run", required=True)
    r.add_argument("--set", default="?")
    r.add_argument("--windows", default="?")
    r.set_defaults(fn=cmd_answer)
    g = sp.add_parser("ledger")
    g.add_argument("--run", required=True)
    g.add_argument("--set", default="?")
    g.add_argument("--tag", required=True)
    g.add_argument("--file", required=True)
    g.add_argument("--stages", default="")
    g.set_defaults(fn=cmd_ledger)
    i = sp.add_parser("inspect")
    i.add_argument("--supers", required=True, help="w=dir,w=dir: the superset table directory of each window")
    i.add_argument("--out", required=True)
    i.add_argument("--stamp", required=True)
    i.set_defaults(fn=cmd_inspect)
    a = ap.parse_args(argv)
    try:
        rc = a.fn(a)
        if isinstance(rc, int):
            return rc
    except LaneError as e:
        print(f"idea: {e}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
