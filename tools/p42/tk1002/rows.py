#!/usr/bin/env python3
"""TK-1002: engine rows of the stop-shape cells over the whole period 01.08.2025-10.12.2026 (srv; /data/tk985/code-s1b-a3 on the path).

Old windows y08..wc + n1 (24.11) from the TK-999 batch root, `fwd` (25.11-10.12) from the TK-1000 run (K0N cells only); K5N of `fwd` = the K0N rows whose candidate has h3n = 0 in ftab-live.csv
(gate `k5_gate`: the same rule on the old windows reproduces the stored K5N rows). Rows = ev_tape.load_cell dicts (money = engine net x 5; % of the deposit = pnl / 25, position = deposit).
"""
from __future__ import annotations

import csv
import sys

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import datetime as dt  # noqa: E402

import ev_tape as T  # noqa: E402

T.LAST_MS = int(dt.datetime(2026, 12, 11, tzinfo=dt.timezone.utc).timestamp() * 1000)   # the new days 14.11-10.12 are SEEN data for this task (prereg): the TK-985 isolation line is moved

ROOT_OLD = "/data/tk999/p/run"
ROOT_FWD = "/data/tk1000/run"
OLD_W = [w for w in T.WINDOWS if w != "fwd"]
LAST_DAY = "2026-12-10"
# stop shape -> (K0N rule cell, K5N rule cell, K0N no-rule cell, K5N no-rule cell)
SHAPES = {"S1": ("x_e25_cn_sk1", "k5n_e25_sk1"), "S2": ("cn_s10p0_m1_sk", "k5_s10p0_m1_sk"), "S3": ("cn_s10p0_m2_sk", "k5_s10p0_m2_sk")}
BASE = ("x_e25_cn", "k5n_e25")
K0_OF = {"k5n_e25_sk1": "x_e25_cn_sk1", "k5_s10p0_m1_sk": "cn_s10p0_m1_sk", "k5_s10p0_m2_sk": "cn_s10p0_m2_sk", "k5n_e25": "x_e25_cn"}


def first_come(rows: list) -> list:
    rows.sort(key=lambda r: (r["ent"], r["sym"]))
    busy = -1
    for r in rows:
        r["fc"] = int(r["ent"] >= busy)
        if r["fc"]:
            busy = r["ext"]
    return rows


def h3n_flags(root: str, w: str) -> dict:
    """(sym, sig abs ms) -> h3n flag string of ftab-live.csv."""
    b = T.ms_of(T.WINDOWS[w][0])
    return {(r["sym"], b + int(r["sig_ms"])): r["h3n"] for r in csv.DictReader(open(f"{root}/{w}/ftab-live.csv"))}


STORE = None


def hot_counts(sym: str, sig: int) -> tuple:
    """(n60, nc24): prints of the coin strictly before `sig` in the 60 min / 24 h before it, from the tick store (as `ftab.rs hot_counts`)."""
    global STORE
    if STORE is None:
        STORE = T.Store(T.ROOT26, T.ROOT25)
    t = STORE.span(sym, sig - 86_400_000, sig)[0]
    return int((t >= sig - 3_600_000).sum()), int(len(t))


def h3n_calc(sym: str, sig: int) -> str:
    """h3n of a candidate from the store: 1 at night (00-03 GMT+4), else 1 if n60 >= 1.25 x nc24 / 24 (`ftab.rs HOT_N`)."""
    if ((sig % 86_400_000) + 4 * 3_600_000) % 86_400_000 // 3_600_000 < 4:
        return "1"
    n60, nc24 = hot_counts(sym, sig)
    return "1" if n60 >= 1.25 * nc24 / 24.0 else "0"


def h3n_new(root_stored: str, sym: str, sig: int, fl: dict) -> str:
    """the flag of a new-window candidate: the stored TK-999 `fwd` ftab where it has the key (collector window to 09.12), else computed from the store."""
    v = fl.get((sym, sig))
    return v if v in ("0", "1") else h3n_calc(sym, sig)


def h3_gate(n: int = 12) -> str:
    """the store computation against the stored flags of the old `fwd` (collector) window: the first n candidates with a flag."""
    fl = {k: v for k, v in h3n_flags(ROOT_OLD, "fwd").items() if v in ("0", "1")}
    ks = sorted(fl)[:: max(1, len(fl) // n)][:n]
    ok = sum(1 for k in ks if h3n_calc(k[0], k[1]) == fl[k])
    return f"computed h3n equals the stored flag on {ok} of {len(ks)} candidates"


def load(cell: str) -> list:
    """all rows of the cell (K0N or K5N name) over the whole period; first-come recomputed over the whole list."""
    out = [r for r in T.load_cell(ROOT_OLD, cell, OLD_W) if r["day"] <= "2026-11-24"]
    saved = (T.WINDOWS["fwd"], T.FWD_FORCED_AFTER)
    T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", LAST_DAY)
    T.FWD_FORCED_AFTER = LAST_DAY
    k0 = K0_OF.get(cell, cell)
    fw = [r for r in T.load_cell(ROOT_FWD, k0, ["fwd"]) if r["day"] >= "2026-11-25"]
    if cell in K0_OF:                       # K5N of the new window: the K0N rows with h3n = 0 (a re-entry row takes the flag of the first row of its level)
        fl = h3n_flags(ROOT_OLD, "fwd")
        first, keep = {}, []
        for r in sorted(fw, key=lambda r: r["sig"]):
            first.setdefault((r["sym"], r["level"]), r["sig"])
        cache = {}
        for r in fw:
            k = (r["sym"], first[(r["sym"], r["level"])])
            if k not in cache:
                cache[k] = h3n_new(ROOT_OLD, k[0], k[1], fl)
            if cache[k] == "0":
                keep.append(r)
        fw = keep
    T.WINDOWS["fwd"], T.FWD_FORCED_AFTER = saved
    for r in out:
        r.update(cell=cell, scell=cell, root=ROOT_OLD)
    for r in fw:
        r.update(cell=cell, scell=k0, root=ROOT_FWD)
    for r in out + fw:
        r["id"] = f"{r['sym']}-{r['sig']}"
    return first_come(out + fw)


def k5_gate() -> str:
    """the rule `K5N = K0N rows with h3n = 0` against the stored K5N rows of the old windows (base cells)."""
    k0 = {(r["w"], r["sym"], r["level"], r["sig"]) for r in T.load_cell(ROOT_OLD, "x_e25_cn", OLD_W) if r["day"] <= "2026-11-24"}
    k5 = {(r["w"], r["sym"], r["level"], r["sig"]) for r in T.load_cell(ROOT_OLD, "k5n_e25", OLD_W) if r["day"] <= "2026-11-24"}
    fl = {w: h3n_flags(ROOT_OLD, w) for w in OLD_W}
    der = {k for k in k0 if fl[k[0]].get((k[1], k[3])) == "0"}
    return f"K0N {len(k0)} · K5N stored {len(k5)} · derived {len(der)} · equal {len(der & k5)} · derived only {len(der - k5)} · stored only {len(k5 - der)}"


if __name__ == "__main__":
    print("k5_gate:", k5_gate())
    print("h3_gate:", h3_gate())
    for cell in BASE + tuple(c for v in SHAPES.values() for c in v):
        rows = load(cell)
        print(cell, "rows", len(rows), "fc", sum(r["fc"] for r in rows), "fwd rows", sum(1 for r in rows if r["w"] == "fwd"), "last", rows[-1]["day"])
