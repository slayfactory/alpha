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
  (TK-1117 part W) the answer also writes its line to the FAMILY ledger and prints the family-wide null under the table (`family.py`); the last quarter of the set's windows is held back from every
          step until `promote` (feature again, import, sweep on those windows only, the held answer and the pre-registered variant, a `promote` line in the family ledger).

The engine does the keys (`sym`, `sig_ms` in the engine's ms from the grid start of the window), the fixed point (round(value × scale) into an `i32`), the look-ahead refusals of `asof_ms` and the mask; this file adds
nothing to a decision of a trade. Money numbers of the answer are the engine's own (percent of the deposit); nothing here computes one.
"""
from __future__ import annotations

import argparse
import csv
import glob
import hashlib
import json
import math
import os
import re
import sys
import time
import traceback

import numpy as np

REC = 112  # one box of the dump (`eval::DUMP_BYTES`)
NM = 17  # month buckets of a record: 16 selection windows + the last one
PORT_KEYS = {"c", "m", "mm", "s_glob", "w", "ww", "p", "busy", "reentry", "fu", "en", "wt", "ln", "cd"}  # `spec::PORT_KEYS`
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
    try:
        out = fn(w)
    except LaneError:
        raise
    except Exception as e:  # the author's code: say where, not a bare traceback
        tb = traceback.extract_tb(e.__traceback__)
        where = f" at {os.path.basename(tb[-1].filename)}:{tb[-1].lineno}" if tb else ""
        raise LaneError(f"feature(w) of window {w.window} raised {type(e).__name__}: {e}{where}") from e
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


def shuffle_controls(out_dir, tabs, names, k, seed_text):
    """The placebo of a stake weight: `k` copies of each column in which the values are permuted among the signals of the same window and 30-day stratum (the distribution of the weight per month is kept, its tie to the
    signal is cut). Written into the same ftab files (before `asof_ms`); returns {name: [control names]}. Same seed, same controls."""
    ctl = {n: [f"{n}_sh{j + 1}" for j in range(k)] for n in names}
    for wi, (w, t0, _) in enumerate(tabs):
        path = os.path.join(out_dir, f"ftab-{w}.csv")
        head, rows = read_ftab_text(path)
        pos = {h: i for i, h in enumerate(head)}
        ncol = len(head)
        rows = [r + [""] * (ncol - len(r)) for r in rows]
        strata = {}
        for i, r in enumerate(rows):
            strata.setdefault((t0 + int(r[1])) // (30 * 86_400_000), []).append(i)
        new = {c: [""] * len(rows) for n in names for c in ctl[n]}
        for n in names:
            j = pos[n]
            for si, (_, idx) in enumerate(sorted(strata.items())):
                known = [i for i in idx if rows[i][j].strip() != ""]
                for c_i, c in enumerate(ctl[n]):
                    rng = np.random.default_rng([int(hashlib.sha256(seed_text.encode()).hexdigest()[:8], 16), wi, si, c_i, j])
                    perm = rng.permutation(len(known))
                    for a_i, p_i in zip(known, perm):
                        new[c][a_i] = rows[known[int(p_i)]][j]
        asof = pos.get("asof_ms")
        base_cols = [i for i in range(ncol) if i != asof]
        extra = [c for n in names for c in ctl[n]]
        with open(path, "w", newline="", encoding="utf-8") as f:
            f.write(",".join([head[i] for i in base_cols] + extra + (["asof_ms"] if asof is not None else [])) + "\n")
            for i, r in enumerate(rows):
                f.write(",".join([r[c] for c in base_cols] + [new[c][i] for c in extra] + ([r[asof]] if asof is not None else [])) + "\n")
    return ctl


def cmd_feat(a):
    tabs = read_tables(a.tables)
    os.makedirs(a.out, exist_ok=True)
    kind = os.path.splitext(a.feature)[1].lower()
    t_start = time.time()
    meta = {"feature": os.path.abspath(a.feature), "sha256": file_sha256(a.feature), "kind": kind, "windows": {}}
    forced = json.load(open(a.scales_json, encoding="utf-8"))["scales"] if getattr(a, "scales_json", None) else {}  # promote: the scales of the screening run, so a threshold means the same on the held-back windows
    unchecked = []  # why the look-ahead of this run was not checked (empty = checked); only `--allow-unchecked` lets one in
    if a.probe != "error" and not a.allow_unchecked:
        raise LaneError(
            f"PROBE={a.probe}: the prefix probe would no longer stop a look-ahead feature; refused. Keep PROBE=error, or add ALLOW_UNCHECKED=1 to run it marked «UNCHECKED known_at»"
        )
    if kind == ".csv":
        names, scales = convert_values_csv(a.feature, tabs, a.out, meta)
        scales.update({n: v for n, v in forced.items() if n in scales})
        if meta.get("asof"):
            check = "asof_ms column of the file, checked by the engine's importer against the signal (the file's own claim of the last datum used)"
        elif a.allow_unchecked:
            unchecked.append("values.csv without an asof_ms column: nothing shows each value was known at the signal")
            check = "none"
        else:
            raise LaneError(
                f"{a.feature}: no asof_ms column, so nothing shows each value was known at the signal (a value computed from a later bar looks like a win); refused. "
                "Add `asof_ms` (the time of the last datum used, same ms as sig_ms; the importer refuses one after the signal), or ALLOW_UNCHECKED=1 to run it marked «UNCHECKED known_at»"
            )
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
        has_asof = all("asof_ms" in o[3] for o in outs)
        if problems:
            msg = "prefix probe: " + "; ".join(problems[:6]) + (f" … ({len(problems)} findings)" if len(problems) > 6 else "")
            if a.probe == "error":
                raise LaneError(msg + "  [to go on anyway: ALLOW_UNCHECKED=1 PROBE=warn; the run is then marked «UNCHECKED known_at»]")
            print("WARNING " + msg, file=sys.stderr)
            unchecked.append(f"prefix probe findings overridden ({len(problems)}): {'; '.join(problems[:3])}")
        if a.probe == "off":
            unchecked.append("prefix probe off")
        if a.probe == "off" and not has_asof:
            check = "none"
        elif has_asof:
            check = ("asof_ms, checked by the engine's importer against the signal" + ("" if a.probe == "off" else " + prefix probe over the signal arrays"))
        else:
            check = "prefix probe over the signal arrays only (a datum the code reads from a file outside them is not seen: give asof_ms)"
        names = outs[0][2]
        native = {c for _, _, cs in tabs for c in cs}
        clash = [n for n in names if n in native]
        if clash and not a.allow_native_names:
            raise LaneError(f"column name(s) {clash} are native columns of the tables; name the feature differently")
        scale_given.update({n: v for n, v in forced.items() if n in names})
        scales = {n: choose_scale([o[3][n] for o in outs], scale_given.get(n)) for n in names}
        for w, win, _, full in outs:
            write_ftab(os.path.join(a.out, f"ftab-{w}.csv"), win, {n: full[n] for n in names}, full.get("asof_ms"))
            meta["windows"][w] = {"rows": win.n, "known": {n: int(np.isfinite(full[n]).sum()) for n in names}}
        meta.update({"names": names, "scales": scales, "known_at": getattr(m, "KNOWN_AT", "signal") if kind == ".py" else "signal", "probe": a.probe, "probe_findings": len(problems)})
    else:
        raise LaneError(f"{a.feature}: expected .py, .csv or .rs")
    if a.wt_controls > 0:
        real = list(meta["names"])
        ctl = shuffle_controls(a.out, tabs, real, a.wt_controls, meta["sha256"])
        for n in real:
            for c in ctl[n]:
                meta["scales"][c] = meta["scales"][n]
            meta["names"] += ctl[n]
        meta["controls"] = ctl
        meta["real_names"] = real
    meta["known_at_check"] = check
    meta["unchecked_known_at"] = unchecked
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


_FTAB_TEXT = {}  # path -> ((mtime_ns, size), (head, rows)): one parse of a window's ftab file for ALL the columns asked of it (the weight mode asks 20 x (1 + controls) columns: re-parsing the wide file per column was quadratic, 93 s of the plan step of 20 weights)


def read_ftab_text_cached(path):
    st = os.stat(path)
    key = (st.st_mtime_ns, st.st_size)
    hit = _FTAB_TEXT.get(path)
    if hit is None or hit[0] != key:
        hit = (key, read_ftab_text(path))
        _FTAB_TEXT[path] = hit
    return hit[1]


def read_import_values(ftab_dir, tabs, name, scale, total=None):
    """The fixed-point values of a column over all windows as the engine will hold them (`round(x × scale)`, half away from zero) → int64 array of the known rows. `total`: a list that gets the number of signal rows."""
    vals = []
    if total is not None:
        total.append(0)
    for w, _, _ in tabs:
        head, rows = read_ftab_text_cached(os.path.join(ftab_dir, f"ftab-{w}.csv"))
        j = head.index(name)
        seen = set()
        for r in rows:
            k = (r[0], r[1])
            if k in seen:
                continue
            seen.add(k)
            if total is not None:
                total[0] += 1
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
    tabs = read_tables(a.tables)
    rc = import_stats(a.run, tabs)
    if rc:
        return rc
    kc = key_check(a.run, tabs)  # the verifier's finding: a row without a key passes the filter; WARN above 1 %, exit 2 when nothing matched (before the sweep is spent)
    for ln in kc["lines"]:
        print(ln, file=sys.stderr if kc["level"] != "ok" else sys.stdout)
    if kc["level"] == "fail":
        return 2
    meta = json.load(open(os.path.join(a.run, "ftab", "feature.json"), encoding="utf-8"))
    base_line = next(ln for ln in open(a.base_line_file, encoding="utf-8") if ln.strip() and not ln.lstrip().startswith("#")).strip()
    bid, _, base_keys = base_line.partition(" ")
    if bid != "a":
        raise LaneError(f"{a.base_line_file}: the first line must be the unfiltered config `a …` (it is `{bid}`)")
    qs = [float(x) for x in a.qs.replace(",", " ").split()]
    ops = [x for x in a.ops.replace(",", " ").split()]
    wt = a.plan == "wt"
    ents = [("a", base_line, {"col": None})]
    wopts = [{"id": "one", "mean_weight": 1.0, "unknown": 0}]  # the stake weight options of the `wt` axis (wt mode)
    ctrl_of = {c: n for n, cs in meta.get("controls", {}).items() for c in cs}
    for name in meta["names"]:
        sc = meta["scales"][name]
        tot = []
        iv = read_import_values(os.path.join(a.run, "ftab"), tabs, name, sc, total=tot)
        if wt:
            if name in ("one", "two"):
                raise LaneError(f"column `{name}`: `one` and `two` are the engine's own stake weights; name the column differently")
            if iv.size == 0:
                raise LaneError(f"column {name}: no known value in any window (a weight of every signal would be 0)")
            if iv.min() < 0:
                raise LaneError(f"weight column {name}: {int((iv < 0).sum())} negative value(s), the smallest {iv.min() / sc:g}: a weight is in [0, 1]")
            if iv.max() > sc:
                raise LaneError(f"weight column {name}: {int((iv > sc).sum())} value(s) above 1, the largest {iv.max() / sc:g}: a weight above 1 is leverage and the engine refuses it; scale the feature into [0, 1]")
            wopts.append({"id": name, "mean_weight": float(iv.mean() / sc), "unknown": int(tot[0] - iv.size), "rows": int(tot[0]), **({"ctrl_of": ctrl_of[name]} if name in ctrl_of else {})})
        else:
            ents += mask_lines(name, sc, iv, qs, ops, base_keys, a.fu)
    ids = [e[0] for e in ents]
    if len(set(ids)) != len(ids):
        raise LaneError(f"entry ids are not unique: {ids}")
    with open(os.path.join(a.run, "entries.txt"), "w", encoding="utf-8") as f:
        for _, ln, _ in ents:
            f.write(ln + "\n")
    spec = [ln for ln in open(a.spec, encoding="utf-8").read().splitlines() if not re.match(r"^\s*en\s*=", ln)]
    if wt:
        if any(re.match(r"^\s*(wt|ln|cd)\s*=", ln) for ln in spec):
            raise LaneError(f"{a.spec}: the set's spec has a `wt`, `ln` or `cd` axis; the weight mode adds its own `wt` axis last and needs the others out")
        spec.append("wt = " + " ".join(o["id"] for o in wopts))
    spec.append("en = all")
    with open(os.path.join(a.run, "spec.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(spec) + "\n")
    e, p = spec_counts("\n".join(spec))
    if wt:
        plan = {"mode": "wt", "entries": wopts, "exit_configs": e, "port_variants": p, "variants": e * p, "key_check": kc}
    else:
        plan = {"mode": "mask", "entries": [{"id": i, **inf} for i, _, inf in ents], "exit_configs": e, "port_variants": p, "variants": e * p * len(ents), "key_check": kc}
    with open(os.path.join(a.run, "plan.json"), "w", encoding="utf-8") as f:
        json.dump(plan, f, indent=1)
    if wt:
        real = [o for o in wopts[1:] if "ctrl_of" not in o]
        print(f"plan: stake-weight mode: weights one + {len(real)} column(s) {','.join(o['id'] for o in real)} + {len(wopts) - 1 - len(real)} shuffled control(s); {e} exit configs x {p // len(wopts)} portfolio x {len(wopts)} weights = {plan['variants']} variants")
    else:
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


def answer(run, entries, spec_text, top_note="", wt=False, pre=None):
    """The answer table of a masked sweep (text, dict). Per exit config e and entry k the best box over the portfolio cells is the value; ids are `e * N * P + k * P + rest`.
    `wt`: the options are the values of the `wt` axis (`one` first), one entry config; `wt` is the LAST axis of the grid (stride 1) and an exact axis (a box holds one weight), so ids are `e * P + cell * N + k`."""
    js = json.load(open(os.path.join(run, "run.json"), encoding="utf-8"))
    E, P = spec_counts(spec_text)
    N = len(entries)
    Ne = 1 if wt else N  # entry configs of the engine
    total = js["variants"] + js.get("invalid_variants", 0)
    if E * Ne * P != total:
        raise LaneError(f"the grid {E} exit x {Ne} entries x {P} portfolio = {E * Ne * P} variants, run.json counts {total}: the id layout is not what this reader expects")
    if wt and P % N:
        raise LaneError(f"the weight axis has {N} values, the portfolio grid {P} cells: not a multiple, the id layout is not what this reader expects")
    rid, cells, net, n3 = read_dump(run)
    if int(cells.sum()) != js["variants"]:
        raise LaneError(f"the dump's boxes cover {int(cells.sum())} variants, run.json {js['variants']}")
    e_i = rid // (Ne * P)
    k_i = (rid % P) % N if wt else (rid // P) % N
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
    if wt:
        for k, ent in enumerate(entries):
            rows[k]["kept"] = ent.get("mean_weight")
            if "ctrl_of" in ent:
                rows[k]["ctrl_of"] = ent["ctrl_of"]
        real = {ent["id"]: k for k, ent in enumerate(entries) if k > 0 and "ctrl_of" not in ent}
        for name, k in real.items():
            cs = [rows[j] for j, ent in enumerate(entries) if ent.get("ctrl_of") == name]
            if cs:
                r = rows[k]
                nb = [c["best_net"] for c in cs]
                ni = [c["improved"] for c in cs]
                r["ctrl"] = {
                    "k": len(cs),
                    "best_net_min": min(nb), "best_net_median": float(np.median(nb)), "best_net_max": max(nb),
                    "improved_min": min(ni), "improved_median": float(np.median(ni)), "improved_max": max(ni),
                    "p_best_net": (1 + sum(x >= r["best_net"] for x in nb)) / (len(nb) + 1),
                    "p_improved": (1 + sum(x >= r["improved"] for x in ni)) / (len(ni) + 1),
                }
    dims = {"E": E, "P": P // N if wt else P, "N": N, "boxes": int(len(rid)), "wt": wt}
    if pre is not None:  # TK-1117: one (entry, exit config) chosen before the look (promote: the best row of the screening answer), read out of the held-back windows
        k, e = pre
        j, jb = int(best_box[k, e]), int(best_box[0, e])
        dm = net[j, :NM] - net[jb, :NM]
        dims["pre"] = {
            "entry": entries[k]["id"], "exit": int(e), "net": float(best[k, e]), "base_net": float(best[0, e]), "delta": float(best[k, e] - best[0, e]),
            "trades": int(trades[j]), "trades_base": int(trades[jb]), "months_lt0": int((net[j, :16] < 0).sum()), "net_months": [float(x) for x in net[j, :NM]], "delta_months": [float(x) for x in dm],
        }
    return rows, js, dims


def fmt_pct(x):
    return "-" if x is None else (">100%" if x > 1.0 else f"{100 * x:.0f}%")


def render(rows, js, dims, head):
    wt = bool(dims.get("wt"))
    L = []
    L.append(head)
    if wt:
        L.append(
            f"grid: {dims['E']} exit configs x {dims['P']} portfolio x {dims['N']} stake weights (`one` = the engine's stake, then the columns and their shuffled controls) = {js['variants']} variants in {dims['boxes']} boxes; sweep wall {js.get('wall_s', float('nan')):.2f} s, {js.get('threads', '?')} threads"
        )
        L.append(
            "unit: net = percent of the deposit (engine money = the engine's net of a trade x its weight), sum over the 16 window buckets; value of an exit config = its best box over the portfolio cells; a weight is in [0, 1] (no leverage), "
            "so a weight shrinks the stake (a losing exit config gets better under any weight below 1): read `d vs base` beside `mean weight`; a signal without a value has weight 0 (it keeps its place in the book, pays nothing); in-sample, the best of the exit configs x portfolio cells (read the controls below)"
        )
    else:
        L.append(
            f"grid: {dims['E']} exit configs x {dims['P']} portfolio x {dims['N']} entries = {js['variants']} variants in {dims['boxes']} boxes; sweep wall {js.get('wall_s', float('nan')):.2f} s, {js.get('threads', '?')} threads"
        )
        L.append(
            "unit: net = percent of the deposit (engine money), sum over the 16 window buckets; value of an exit config = its best box over the portfolio cells; in-sample, the best of K entries x exit configs (read the null lines below)"
        )
    L.append("")
    hdr = f"{'weight' if wt else 'entry':<24}{'mean weight' if wt else 'known kept':>12}{'exits better':>16}{'median d':>10}{'best row net':>14}{'d vs base':>11}{'trades kept':>12}{'months<0':>9}{'best-month share':>17}"
    L.append(hdr)
    L.append("-" * len(hdr))
    for r in rows:
        if r.get("ctrl_of"):
            continue  # a shuffled control: summarised below
        if r["id"] in ("a", "one") and r is rows[0]:
            L.append(f"{r['id'] + ' (base)':<24}{'100%':>12}{'-':>16}{'-':>10}{r['best_net']:>14.3f}{'-':>11}{'-':>12}{r['months_lt0']:>9}{'-':>17}")
        else:
            imp = f"{r['improved']} of {dims['E']}"
            L.append(
                f"{r['id']:<24}{fmt_pct(r['kept']):>12}{imp:>16}{r['median_delta']:>+10.3f}{r['best_net']:>14.3f}{r['delta_best']:>+11.3f}{fmt_pct(r['trades_kept']):>12}{r['months_lt0']:>9}{fmt_pct(r['best_month_share']):>17}"
            )
    L.append("")
    shown = [r for r in rows[1:] if not r.get("ctrl_of")]
    if wt:
        for r in shown:
            c = r.get("ctrl")
            if c:
                L.append(
                    f"controls of {r['id']} ({c['k']} shuffles of its values among the signals of a window and 30-day stratum): best row net min {c['best_net_min']:.3f} / median {c['best_net_median']:.3f} / max {c['best_net_max']:.3f} against {r['best_net']:.3f}, "
                    f"p {c['p_best_net']:.3f} = (1 + shuffles at or above) / ({c['k']} + 1); exits better min {c['improved_min']} / median {c['improved_median']:.0f} / max {c['improved_max']} of {dims['E']} against {r['improved']}, p {c['p_improved']:.3f}"
                )
            else:
                L.append(f"controls of {r['id']}: none (WT_CTRL=0)")
        if shown:
            L.append("")
    if shown:
        b = max(shown, key=lambda r: r["best_net"])
        L.append(f"best {'weight' if wt else 'entry'} by its best row: {b['id']} (exit config {b['best_exit']}); net by bucket m01..m16,b17 (percent of the deposit), {'weight' if wt else 'entry'} vs base at the same exit config:")
        L.append(f"  {'weight' if wt else 'entry '} " + " ".join(f"{x:7.2f}" for x in b["net_months"]))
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


# ───────────────────────────── TK-1117 part W: the family ledger, the family null, the held-back windows ─────────────────────────────


def _read_json(p):
    with open(p, encoding="utf-8") as f:
        return json.load(f)


def hold_split(windows, hold=True):
    """The held-back windows: the LAST quarter of the set's windows in the set's order (chronological), fixed, no choice made after a look: 16 windows → 12 shown + 4 held (`u16`: wb wc n1 fwd), 5 → 4 + 1,
    fewer than 4 → none. `hold=False` (HOLD=off) holds nothing and the answer says so. Returns (visible, held)."""
    ws = list(windows)
    n = len(ws) // 4 if hold else 0
    return ws[: len(ws) - n], ws[len(ws) - n:]


def windows_text(a):
    held = a.held.split() if getattr(a, "held", "") else []
    vis = a.visible.split() if getattr(a, "visible", "") else []
    if held and vis:
        return f"{len(vis)} of {len(vis) + len(held)} ({len(held)} held back: {' '.join(held)}; `idea.sh --promote <feature>` reveals them and says so in the family ledger)"
    if vis:
        return f"{len(vis)} (NO HOLDOUT: {'HOLD=off' if getattr(a, 'hold', 'on') == 'off' else 'the set has fewer than 4 windows'})"
    return str(a.windows)


def family_record(a, plan, meta, js, rows):
    """The ledger record of this run (TK-1117): feature-code hash, family, signal-set key, plan mode, held-back windows, and per judged cell its statistic and all its draws (from the engine's `signull-draws.json`)."""
    import family as FAM

    run = a.run
    mode = plan.get("mode", "mask")
    stamp_txt = open(a.stamp, encoding="utf-8").read() if a.stamp and os.path.exists(a.stamp) else ""
    set_key = FAM.set_key_of(stamp_txt) if stamp_txt.strip() else FAM.sha_text("no-stamp", a.set)[:16]
    entries_txt = open(os.path.join(run, "entries.txt"), encoding="utf-8").read()
    spec_txt = open(os.path.join(run, "spec.txt"), encoding="utf-8").read()
    columns = list(meta.get("real_names", meta["names"]))
    vis, held = a.visible.split(), a.held.split()
    cells = real = draws = wt = None
    null, seed, nd, note, stream = {"kind": "off"}, None, 0, "", None
    if mode == "mask":
        dpath = os.path.join(run, "xgrid", "signull-draws.json")
        if not os.path.exists(dpath):
            note = "the engine wrote no signull-draws.json (an engine older than TK-1117, the null is off, or no cell had an action): the run is counted in K and not judged"
            null = {"kind": "off", "why": note}
        else:
            dj = _read_json(dpath)
            try:
                cells, real, draws = FAM.judged_cells(dj, {e["id"]: e for e in plan["entries"]})
            except FAM.FamilyError as e:
                note = f"the judged cells could not be read ({e}): the run is counted in K and not judged"
                null = {"kind": "error", "why": note}
            else:
                seed, nd, stream = dj["seed"], dj["draws"], dj.get("stream")
                sm = dj.get("sample")
                null = {"kind": "sample", "asked": sm["asked"], "taken": sm["taken"], "population": sm["population"]} if sm else {"kind": "best_rows", "cells": len(cells)}
    else:
        feats = [{"col": r["id"], "p_ctrl": r["ctrl"]["p_best_net"], "k": r["ctrl"]["k"]} for r in rows if r.get("ctrl")]
        wt = {"features": feats}
        null = {"kind": "controls", "k": feats[0]["k"] if feats else 0}
    run_key = FAM.run_key_of(entries_txt, spec_txt, {"mode": mode, "seed": seed, "stream": stream, "draws": nd, "null": {k: v for k, v in null.items() if k in ("kind", "asked")}, "windows": vis})
    rec = FAM.make_run_record(
        family=a.family, ts=time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), tag=os.path.basename(run.rstrip("/")), set_name=a.set, set_key=set_key, code_sha256=meta["sha256"],
        feature_file=meta["feature"], mode=mode, run_key=run_key, windows=vis, held=held, columns=columns,
        screened={"columns": len(columns), "entries": len(plan["entries"]) - 1, "exit_configs": plan["exit_configs"], "variants": plan["variants"]},
        null=null, seed=seed, stream=stream, draws=nd, cells=cells, real=real, draw_scores=draws, wt=wt,
    )
    if meta.get("unchecked_known_at"):
        rec["unchecked_known_at"] = meta["unchecked_known_at"]
    if note:
        rec["note"] = note
    return rec


def family_block(a, plan, meta, js, rows):
    """The family-wide null with this run in it, as card lines, and the run's line appended to the family ledger. Returns (lines, summary dict | None, wall s). Never stops the answer."""
    if not getattr(a, "family_ledger", ""):
        return ["family null: off (no family ledger given)"], None, 0.0
    t0 = time.time()
    try:
        import family as FAM

        rec = family_record(a, plan, meta, js, rows)
        prior = FAM.read_records(a.family_ledger, a.family)
        rep = FAM.family_null(prior + [rec])
        mine = [(rec["mode"], rec["set_key"], rec["code_sha256"], c) for c in rec["columns"]]
        lines = FAM.render(rep, mine, a.family)
        if rec.get("note"):
            lines.append("  " + rec["note"])
        FAM.append_record(a.family_ledger, rec)
        keep = set(mine)
        summ = {k: rep[k] for k in ("stat", "K", "K_sets", "K_runs", "K_variants", "K_in_max", "reveals", "lean_runs", "ok", "why", "draws", "seed")}
        summ["features"] = [f for f in rep["features"] if (f["mode"], f["set_key"], f["code"], f["col"]) in keep]
        summ.update(family=a.family, run_key=rec["run_key"], set_key=rec["set_key"], ledger=a.family_ledger, wall_s=round(time.time() - t0, 3))
        return lines, summ, time.time() - t0
    except Exception as e:  # the answer is not lost to the counter, and the failure is printed, not hidden
        print(f"idea: FAMILY STEP FAILED: {type(e).__name__}: {e}", file=sys.stderr)
        return [f"family null: «не посчитано» — the family step failed: {type(e).__name__}: {e}"], {"failed": f"{type(e).__name__}: {e}"}, time.time() - t0


def stream_of_sha(sha: str) -> int:
    """The draw-stream identity of a feature code (TK-1117): the first 15 hex digits of its sha256 as a number (60 bits: `idea.sh` computes the same in shell arithmetic), never 0 (0 means «no identity» to the engine)."""
    return int(sha[:15], 16) or 1


def cmd_stream(a):
    """Print the draw-stream identity of the feature of the run (`--signal-null-stream` of the engine): every code its own draws, a rerun of the same code the same draws."""
    meta = json.load(open(os.path.join(a.run, "ftab", "feature.json"), encoding="utf-8"))
    print(stream_of_sha(meta["sha256"]))
    return 0


def cmd_answer(a):
    plan = json.load(open(os.path.join(a.run, "plan.json"), encoding="utf-8"))
    meta = json.load(open(os.path.join(a.run, "ftab", "feature.json"), encoding="utf-8"))
    spec_text = open(os.path.join(a.run, "spec.txt"), encoding="utf-8").read()
    xr = os.path.join(a.run, "xgrid")
    wt = plan.get("mode") == "wt"
    rows, js, dims = answer(xr, plan["entries"], spec_text, wt=wt)
    head = f"IDEA ANSWER{' (stake weight)' if wt else ''}  feature {os.path.basename(meta['feature'])} sha256 {meta['sha256'][:12]}  columns {','.join(meta.get('real_names', meta['names']))}  set {a.set}  windows {windows_text(a)}"
    unch = meta.get("unchecked_known_at")
    if unch:
        head += "\n!! UNCHECKED known_at: " + " | ".join(unch) + "  (a feature that reads a later bar looks like a win here; this run does not exclude it)"
    else:
        head += "\nknown_at check: " + meta.get("known_at_check", "not recorded (feature.json of an older run)")
    kc = plan.get("key_check")
    if kc:
        head += "\n" + "\n".join(kc["lines"])
    if wt:
        real = [o for o in plan["entries"][1:] if "ctrl_of" not in o]
        head += "\nweight columns: " + "; ".join(f"{o['id']} mean {o['mean_weight']:.3f}, {o['unknown']} of {o['rows']} signals without a value (weight 0)" for o in real)
    nl = null_lines(xr, js)
    if wt:
        nl = ["engine nulls: off in the weight mode (the sign-flip null and the signal-level null of the engine were not exercised with weights, TK-1114 part S; the placebo of a weight is its shuffled controls above)"]
    fl, fsum, fwall = family_block(a, plan, meta, js, rows)
    txt = render(rows, js, dims, head) + "\n" + "\n".join(nl) + "\n" + "\n".join(fl) + "\n"
    with open(os.path.join(a.run, "answer.txt"), "w", encoding="utf-8") as f:
        f.write(txt)
    with open(os.path.join(a.run, "answer.json"), "w", encoding="utf-8") as f:
        json.dump({"rows": rows, "dims": dims, "ledger": js.get("ledger"), "family": fsum}, f, indent=1, default=float)
    print(txt)
    print(f"idea: family step {fwall:.3f} s", file=sys.stderr)
    if kc and kc["level"] == "fail":
        print("idea: no key of the table was found in the feature file / the engine's filter: the answer above is of an unfiltered run, exit 2", file=sys.stderr)
        return 2


def cmd_promote(a):
    """The reveal of the held-back windows (TK-1117): the feature run again on them with the entries, the spec and the scales of the screening run (nothing chosen after a look), the held answer, the variant the
    screening answer ranked first read out of them, and a `promote` line in the family ledger with the number of this reveal."""
    import family as FAM

    run = a.run
    plan = _read_json(os.path.join(run, "plan.json"))
    meta = _read_json(os.path.join(run, "ftab", "feature.json"))
    spec_text = open(os.path.join(run, "spec.txt"), encoding="utf-8").read()
    hd = os.path.join(run, "held")
    meta_h = _read_json(os.path.join(hd, "ftab", "feature.json"))
    if meta_h["sha256"] != meta["sha256"]:
        raise LaneError("the code of the feature changed since its screening run: a saved edit is a new feature and must be screened first")
    # the key check of the held-back windows (the plan step is skipped by a promote): a candidate without a key in the feature file PASSES the filter, so a held window whose keys do not meet runs unfiltered; the same
    # import_stats + key_check as `plan`, before anything is written (no reveal is counted for an invalid run)
    tabs = read_tables(a.tables)
    rc = import_stats(run, tabs)
    if rc:
        return rc
    kc = key_check(run, tabs)
    for ln in kc["lines"]:
        print(ln, file=sys.stderr if kc["level"] != "ok" else sys.stdout)
    if kc["level"] == "fail":
        print("idea: promote refused: no key of the held-back windows was found in the feature file / the engine's filter, the held run is unfiltered, exit 2", file=sys.stderr)
        return 2
    wt = plan.get("mode") == "wt"
    ans = _read_json(os.path.join(run, "answer.json"))
    shown = [r for r in ans["rows"][1:] if not r.get("ctrl_of")]
    if not shown:
        raise LaneError("the screening answer has no entry to promote")
    b = max(shown, key=lambda r: r["best_net"])  # the row the screening answer printed as the best: chosen before the held-back windows were looked at
    k = [e["id"] for e in plan["entries"]].index(b["id"])
    xr = os.path.join(hd, "xgrid")
    rows, js, dims = answer(xr, plan["entries"], spec_text, wt=wt, pre=(k, b["best_exit"]))
    pre = dims["pre"]
    held = a.held.split()
    recs = FAM.read_records(a.family_ledger, a.family) if a.family_ledger else []
    stamp_txt = open(a.stamp, encoding="utf-8").read() if a.stamp and os.path.exists(a.stamp) else ""
    set_key = FAM.set_key_of(stamp_txt) if stamp_txt.strip() else FAM.sha_text("no-stamp", a.set)[:16]
    if a.family_ledger and not any(r.get("kind") == "run" and r["code_sha256"] == meta["sha256"] and r["set_key"] == set_key for r in recs):
        raise LaneError(f"family {a.family}: no screening record of this feature code on this set in {a.family_ledger}: screen it first (promote reveals the held-back windows of a screened feature only)")
    n_rev = 1 + sum(1 for r in recs if r.get("kind") == "promote" and r.get("set_key") == set_key)
    head = f"IDEA PROMOTE — the held-back windows are revealed (reveal #{n_rev} of this set in family {a.family})  feature {os.path.basename(meta['feature'])} sha256 {meta['sha256'][:12]}  set {a.set}  held windows {' '.join(held)}"
    head += "\nentries, thresholds, spec and scales are those of the screening run; nothing was re-chosen on these windows"
    head += "\n" + "\n".join(kc["lines"])
    L = [render(rows, js, dims, head), ""]
    same = (pre["delta"] > 0) == (b["delta_best"] > 0)
    L.append(f"pre-registered variant = the best row of the screening answer: entry {pre['entry']}, exit config {pre['exit']}")
    L.append(f"  screening windows: net {b['best_net']:.3f}, d vs base {b['delta_best']:+.3f}, trades kept {fmt_pct(b.get('trades_kept'))}, months<0 {b['months_lt0']}")
    L.append(f"  held-back windows: net {pre['net']:.3f}, d vs base {pre['delta']:+.3f} (base {pre['base_net']:.3f}), trades {pre['trades']} of {pre['trades_base']}, months<0 {pre['months_lt0']}; the sign of d is {'the same as' if same else 'the opposite of'} the screening's")
    L += null_lines(xr, js)
    L.append(f"the held-back windows of this set have now been looked at {n_rev} time(s) in this family: each reveal makes them less clean for the next feature; the p lines above belong to the held run's own blind sample, not to the pre-registered variant")
    txt = "\n".join(L) + "\n"
    with open(os.path.join(hd, "answer.txt"), "w", encoding="utf-8") as f:
        f.write(txt)
    with open(os.path.join(hd, "answer.json"), "w", encoding="utf-8") as f:
        json.dump({"rows": rows, "dims": dims}, f, indent=1, default=float)
    if a.family_ledger:
        sn = (js.get("signal_null") or {}).get("best_of_cells") or {}
        FAM.append_record(a.family_ledger, FAM.make_promote_record(
            family=a.family, ts=time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), tag=os.path.basename(run.rstrip("/")), set_name=a.set, set_key=set_key, code_sha256=meta["sha256"], held=held, reveal_no=n_rev,
            cell={"entry": pre["entry"], "exit_config": pre["exit"], "screening_net": b["best_net"], "screening_delta": b["delta_best"]},
            result={"net": pre["net"], "base_net": pre["base_net"], "delta": pre["delta"], "trades": pre["trades"], "trades_base": pre["trades_base"], "months_lt0": pre["months_lt0"], "same_sign": bool(same), "blind_sample_p": sn.get("p")}))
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
        "mode": plan.get("mode", "mask"),
        "known_at_check": meta.get("known_at_check", "not recorded"),
        "unchecked_known_at": meta.get("unchecked_known_at"),
        "entries": len(plan["entries"]),
        "variants": plan["variants"],
        "spec_fnv64": ld.get("spec_fnv64"),
        "family": a.family or None,  # TK-1117: the family, the signal-set key, the windows shown and the windows held back
        "set_key": __import__("family").set_key_of(open(a.stamp, encoding="utf-8").read()) if a.stamp and os.path.exists(a.stamp) else None,
        "windows_shown": a.visible.split(),
        "held_back": a.held.split(),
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
    names = [ln.split("\t")[0] for ln in lines]
    vis, held = hold_split(names, getattr(a, "hold", "on") != "off")  # TK-1117: the answer is built on `vis`; `held` waits for `promote`
    for suffix, part in ((".vis", vis), (".held", held)):
        with open(a.out + suffix, "w", encoding="utf-8") as f:
            f.write("".join(ln + "\n" for ln in lines if ln.split("\t")[0] in part))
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


# ───────────────────────────── the key check: a candidate whose key is not in the table passes the filter ─────────────────────────────

NO_KEY_WARN_PCT = 1  # above this share of the candidates (percent) the check says WARN; every candidate without a key: FAIL (exit 2)


def key_gap(label, cands, no_key, hint=""):
    """THE rule, written once (the plan and the answer of `idea.sh`, `build_set.sh` list mode through `keycheck`, the tests). A candidate whose `(sym, sig_ms)` is not in the table has no value, and no value PASSES the
    filter (`ftab::passes`, phase 1's semantics, unchanged): a list whose `sig_ms` do not meet the ftab runs unfiltered and only the counters show it. → (level, line): `ok` | `warn` (no_key / cands > 1 %) | `fail` (every
    candidate without a key: nothing matched)."""
    if cands <= 0:
        return "ok", f"key check {label}: no candidates"
    pct = 100.0 * no_key / cands
    if no_key >= cands:
        return "fail", f"!! FAIL key check {label}: no_key {no_key} of {cands} candidates (100 %): nothing matched, every row passes the filter and the filter filters nothing{hint}"
    if no_key * 100 > cands * NO_KEY_WARN_PCT:
        return "warn", f"!! WARN key check {label}: no_key {no_key} of {cands} candidates ({pct:.1f} %, above {NO_KEY_WARN_PCT} %): these rows have no key in the table and PASS the filter unfiltered{hint}"
    return "ok", f"key check {label}: no_key {no_key} of {cands} candidates ({pct:.2f} %)"


KEY_HINT = "; the list's sig_ms do not meet the table's (epoch ms instead of the engine's ms from the grid start? another window?)"


def key_report(per_window, label):
    """`{window: (cands, no_key)}` → {level, cands, no_key, lines} through `key_gap`; a WARN / FAIL names the windows with the largest share."""
    if not per_window:
        return {"level": "ok", "cands": 0, "no_key": 0, "lines": [f"key check {label}: no counters"]}
    c = sum(v[0] for v in per_window.values())
    n = sum(v[1] for v in per_window.values())
    level, line = key_gap(label, c, n, KEY_HINT)
    lines = [line]
    if level != "ok":
        worst = sorted(((w, v) for w, v in per_window.items() if v[1]), key=lambda x: (-x[1][1] / max(x[1][0], 1), x[0]))[:6]
        lines.append("  windows (no_key of cands): " + ", ".join(f"{w} {v[1]}/{v[0]}" for w, v in worst))
    return {"level": level, "cands": c, "no_key": n, "lines": lines}


def engine_filter_counters(engine_dirs):
    """`{window: <window>/engine}` → `{window: (cands, no_key)}`: the engine's own counters `filter_[cands,dropped,no_key,no_value]` of every variant's `meta.json` (a side section) summed; a window without a
    filtered variant is not in the result."""
    out = {}
    for w, d in engine_dirs.items():
        c = n = 0
        seen = False
        for mp in sorted(glob.glob(os.path.join(d, "*", "meta.json"))):
            try:
                m = json.load(open(mp, encoding="utf-8"))
            except (OSError, ValueError):
                continue
            for sec in m.values():
                st = sec.get("filter_[cands,dropped,no_key,no_value]") if isinstance(sec, dict) else None
                if st:
                    seen = True
                    c += int(st[0])
                    n += int(st[2])
        if seen:
            out[w] = (c, n)
    return out


def import_counters(run, tabs):
    """The importer's counters of the windows of a run: `{window: (table rows, table rows without a value)}` (a row without a value = its key is not in the feature file; a NaN value is not counted). The rows are the
    table's `n_sig` (the run's link to `xtable.json`); without that file: matched keys + rows without a value."""
    out = {}
    for w, _, _ in tabs:
        p = os.path.join(run, f"import-{w}.log")
        m = IMP_RE.search(open(p, encoding="utf-8").read()) if os.path.exists(p) else None
        if not m:
            continue
        ma, rp, wo = int(m.group(2)), int(m.group(4)), int(m.group(5))
        rows = ma - rp + wo
        xp = os.path.join(run, "tables", w, "batch", "super", "xtable.json")
        if os.path.exists(xp):
            try:
                rows = int(json.load(open(xp, encoding="utf-8"))["n_sig"])
            except (OSError, ValueError, KeyError):
                pass
        out[w] = (rows, wo)
    return out


def key_check(run, tabs):
    """The key check of a run: the importer's counters (the feature column the mask / weight is made of) and, when the set's entry line carries an engine filter, the engine's `filter_[…]` counters of the set's batches
    (`<set>/<window>/engine`, found through the run's link to the batch). → {level, lines, import, engine}; the worst level wins."""
    imp = key_report(import_counters(run, tabs), "import (table rows without a key in the feature file)")
    dirs = {}
    for w, _, _ in tabs:
        x = os.path.realpath(os.path.join(run, "tables", w, "batch", "xbatch.json"))
        dirs[w] = os.path.join(os.path.dirname(os.path.dirname(x)), "engine")
    eng = engine_filter_counters(dirs)
    lines = list(imp["lines"])
    parts = [imp]
    if eng:
        e = key_report(eng, "engine filter (the set's entry line)")
        lines += e["lines"]
        parts.append(e)
    rank = {"ok": 0, "warn": 1, "fail": 2}
    level = max((p["level"] for p in parts), key=rank.get)
    return {"level": level, "lines": lines, "import": {k: imp[k] for k in ("cands", "no_key")}, "engine": ({k: parts[-1][k] for k in ("cands", "no_key")} if eng else None)}


def cmd_keycheck(a):
    """`keycheck --set-dir <set> --windows "w1 w2 …"`: the engine's filter counters of a set's batches (`build_set.sh` list mode). Exit 2 when every candidate is without a key."""
    ws = a.windows.replace(",", " ").split()
    eng = engine_filter_counters({w: os.path.join(a.set_dir, w, "engine") for w in ws})
    if not eng:
        print("key check engine filter: no filter counters in the batches (the set's entry line has no `fa fo fv`)")
        return 0
    r = key_report(eng, "engine filter of the set")
    print("\n".join(r["lines"]))
    return 2 if r["level"] == "fail" else 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sp = ap.add_subparsers(dest="cmd", required=True)
    f = sp.add_parser("feat")
    f.add_argument("--tables", required=True, help="tab file: window, t0_epoch_ms, signal-known columns")
    f.add_argument("--indir", required=True, help="the exported signals ftab-<window>.csv")
    f.add_argument("--feature", required=True)
    f.add_argument("--out", required=True)
    f.add_argument("--probe", default="error", choices=["error", "warn", "off"])
    f.add_argument("--allow-unchecked", action="store_true", help="run a feature whose known_at is not checked (a values.csv without asof_ms, PROBE=warn|off); the answer and the ledger carry «UNCHECKED known_at»")
    f.add_argument("--wt-controls", type=int, default=0, help="stake-weight mode: this many shuffled copies of each column (within window and 30-day stratum) go along as the placebo of the weight")
    f.add_argument("--scales-json", default="", help="promote: the feature.json of the screening run, whose scales are kept")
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
    p.add_argument("--plan", default="mask", choices=["mask", "wt"], help="mask: the feature is a filter (entries with `fa fo fv`); wt: the feature is a stake weight in [0, 1] (axis `wt`)")
    p.set_defaults(fn=cmd_plan)
    r = sp.add_parser("answer")
    r.add_argument("--run", required=True)
    r.add_argument("--set", default="?")
    r.add_argument("--windows", default="?")
    r.add_argument("--visible", default="", help="the windows the answer is built on (TK-1117)")
    r.add_argument("--held", default="", help="the held-back windows")
    r.add_argument("--hold", default="on", choices=["on", "off"])
    r.add_argument("--family", default="", help="the family the run belongs to (default: the session)")
    r.add_argument("--family-ledger", default="", help="the family ledger file (all sets); empty: the family step is off")
    r.add_argument("--stamp", default="", help="the set's stamp (rows_key of every window): the signal-set key")
    r.set_defaults(fn=cmd_answer)
    st = sp.add_parser("stream", help="the draw-stream identity of the run's feature code (for --signal-null-stream)")
    st.add_argument("--run", required=True)
    st.set_defaults(fn=cmd_stream)
    q = sp.add_parser("promote", help="reveal the held-back windows for a screened feature")
    q.add_argument("--run", required=True)
    q.add_argument("--set", default="?")
    q.add_argument("--held", required=True)
    q.add_argument("--tables", required=True, help="the tables.tsv of the held-back windows: their importer logs and engine filter counters are key-checked")
    q.add_argument("--family", default="")
    q.add_argument("--family-ledger", default="")
    q.add_argument("--stamp", default="")
    q.set_defaults(fn=cmd_promote)
    g = sp.add_parser("ledger")
    g.add_argument("--run", required=True)
    g.add_argument("--set", default="?")
    g.add_argument("--tag", required=True)
    g.add_argument("--file", required=True)
    g.add_argument("--stages", default="")
    g.add_argument("--family", default="")
    g.add_argument("--stamp", default="")
    g.add_argument("--visible", default="")
    g.add_argument("--held", default="")
    g.set_defaults(fn=cmd_ledger)
    i = sp.add_parser("inspect")
    i.add_argument("--supers", required=True, help="w=dir,w=dir: the superset table directory of each window")
    i.add_argument("--out", required=True)
    i.add_argument("--stamp", required=True)
    i.add_argument("--hold", default="on", choices=["on", "off"], help="TK-1117: hold back the last quarter of the windows (the default); off: nothing is held, the answer says so")
    i.set_defaults(fn=cmd_inspect)
    k = sp.add_parser("keycheck")
    k.add_argument("--set-dir", required=True, help="the set directory: <set>/<window>/engine/<variant>/meta.json")
    k.add_argument("--windows", required=True)
    k.set_defaults(fn=cmd_keycheck)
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
