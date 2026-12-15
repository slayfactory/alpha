#!/usr/bin/env python3
"""TK-1114 part P: the independent reader of the rules on past trades — a replay of the first-come pass with a rule over STORED per-trade lists, written from the definition and sharing no code
with the grid (`walk.rs`, `fold_path`).

usage: pr_reader.py <tables root> <list root> <cells file> <kept dir> <dump dir> [--src par|xref] [--tamper <name>] [--entry x_e25_cn] [--exclude <cell>,<cell>…] [--show <cell>,<cell>…]

  <tables root>  the TK-1108 tables, layout <root>/<window>/<entry id>/xtable.json — only the window's `t0_epoch_ms`, `own_lo`, `own_hi` and `syms` are read
  <list root>    the per-trade lists of the plain cells: with `--src par` (default) the grid's own book list, the `--out` of `xgrid --parity`, layout <root>/<window>/<cell>.csv; with `--src xref` the engine's
                 stored files `P42_XCELLS` wrote beside the tables, layout <root>/<window>/<entry id>/xref-<cell>.csv (the engine's money differs from the grid's by float noise: the month nets are
                 compared to 1e-5 of an f32 record, the sets, the order and the statuses exactly)
  <cells file>   the variants of the list run: `<name> <engine keys> [ln=N] [cd=M]`; a cell `<base>__<tag>` is the rule twin of the plain cell `<base>`
  <kept dir>     the lines the grid wrote with `P42_XPR_KEPT` (`kept-*.csv`: id,window,sym,level,sig_ms,ent_ms,ext_ms,stop,net,status) — one per candidate of the pass of a rule cell
  <dump dir>     the box dump of the same list run (`dump-*.bin`, 112-byte records)

What is compared, per rule cell (id = its line in the cells file, 0-based) and per window: (1) the candidates of the pass — the stored list of the plain cell, the owned trades, sorted by (entry, coin) —
are the candidates the grid's pass saw, in the same order; (2) the status of each (0 place taken, 1 counted, 2 skipped by `ln`, 4 by `cd`, 6 both) equals the grid's; (3) the 17 month nets (the money of a
counted trade is `net / 5` per cent of the 500 $ deposit, added in the order the trades were counted, windows in the order of their first owned day), the three class counts and class sums and the
count of trades equal the grid's dump record to the bit of an f32.

The rules, from their definition: a counted trade is one the pass took (one place at a time: a candidate enters only when the last counted trade has exited). `ln = N`: a candidate is skipped when, among
the counted trades that had exited at or before its SIGNAL and were counted after the last skip of this rule, the losses in a row (net below 0; a net of 0 or more ends the row) at the end number N
or more; a skip uses the row up. `cd = T` minutes: a candidate is skipped when its signal is less than T after the exit of the latest counted STOP that had exited by then. A skipped candidate takes no
place and is not a trade.

--tamper <name> changes the reader's rule on purpose, the negative control (the comparison must then find a difference): `ln_plus1` (N + 1), `strict` (a trade exiting AT the signal is not read),
`entry` (the exit is compared with the candidate's entry, not its signal: the look-ahead of a few ms), `cd_le` (the cooldown includes its last millisecond), `no_reset` (a skip does not use the row up),
`stopless` (any loss starts the cooldown)."""
import csv
import datetime as dt
import glob
import json
import os
import struct
import sys
from collections import defaultdict

DAY0 = dt.date(2025, 8, 1)
LAST = dt.date(2026, 11, 13)
HI = dt.date(2026, 12, 10)
UTC = dt.timezone.utc
REC = 112
MIN_MS = 60_000


def bucket_of(ms):
    """Month bucket of an entry time: 0..15 = 2025-08 .. 2026-11 (to 13.11.2026), 16 = 14.11 .. 10.12.2026, None outside."""
    d = dt.datetime.fromtimestamp(ms / 1000, UTC).date()
    if d < DAY0 or d > HI:
        return None
    if d > LAST:
        return 16
    return (d.year - 2025) * 12 + d.month - 8


def day_of(ms):
    return dt.datetime.fromtimestamp(ms / 1000, UTC).date().isoformat()


def f32(x):
    return struct.pack("<f", x)


# ───────────────────────────── the stored lists ─────────────────────────────


def windows_of(tables, entry):
    """The windows in the order the grid walks them (by the first owned day), with what the reader needs of each."""
    out = []
    for d in sorted(glob.glob(os.path.join(tables, "*", entry, "xtable.json"))):
        j = json.load(open(d, encoding="utf-8"))
        out.append(dict(name=j["window"], t0=j["t0_epoch_ms"], lo=j["own_lo"], hi=j["own_hi"], syms=j.get("syms") or []))
    out.sort(key=lambda w: w["lo"])
    return out


def read_list(path, w):
    """The owned trades of a stored per-trade file: absolute ms, the coin's index in the window's table, the engine's class flags."""
    idx = {s: i for i, s in enumerate(w["syms"])}
    rows = []
    for r in csv.DictReader(open(path, newline="", encoding="utf-8")):
        ent = w["t0"] + int(r["entry_ms"])
        if not (w["lo"] <= day_of(ent) <= w["hi"]):
            continue
        b = bucket_of(ent)
        if b is None:
            continue
        rows.append(
            dict(
                sym=r["sym"], si=idx.get(r["sym"], 0), level=r["level"], sig_rel=int(r["sig_ms"]), sig=w["t0"] + int(r["sig_ms"]), ent=ent, ext=w["t0"] + int(r["exit_ms"]),
                stop=r["kind"] == "stop", net=float(r["net"]), net_text=r["net"], bucket=b,
            )
        )
    return rows


# ───────────────────────────── the rules, from their definition ─────────────────────────────


def replay(windows, lists, ln, cd_ms, tamper=None, census=None):
    """The first-come pass with the rules over the windows in order. -> (per window: [(candidate, status)], the counted trades in the order they were counted)."""
    accepted = []
    base = 0
    busy = None
    per_window = []
    n_ln = ln + 1 if tamper == "ln_plus1" and ln else ln
    for w in windows:
        cands = sorted(lists[w["name"]], key=lambda t: (t["ent"], t["si"]))
        st = []
        for t in cands:
            status = 0
            if busy is None or t["ent"] >= busy:
                ref = t["ent"] if tamper == "entry" else t["sig"]
                if census is not None:
                    # the cases that tell the rule's boundaries apart: a counted trade exits in the gap (signal, entry] of this candidate / exactly at its signal
                    for a in accepted:
                        if t["sig"] < a["ext"] <= t["ent"]:
                            census["gap"] += 1
                        elif a["ext"] == t["sig"]:
                            census["at_signal"] += 1
                if tamper == "strict":
                    closed = [i for i, a in enumerate(accepted) if a["ext"] < ref]
                else:
                    closed = [i for i, a in enumerate(accepted) if a["ext"] <= ref]
                if n_ln:
                    series = 0
                    for i in reversed(closed):
                        if i < base or not accepted[i]["net"] < 0.0:
                            break
                        series += 1
                    if series >= n_ln:
                        status |= 2
                        if tamper != "no_reset":
                            base = len(accepted)
                if cd_ms:
                    for i in reversed(closed):
                        a = accepted[i]
                        is_stop = a["net"] < 0.0 if tamper == "stopless" else a["stop"]
                        if is_stop:
                            gap = ref - a["ext"]
                            if census is not None and gap == cd_ms:
                                census["cd_edge"] += 1
                            if gap < cd_ms or (tamper == "cd_le" and gap == cd_ms):
                                status |= 4
                            break
                if status == 0:
                    status = 1
                    busy = t["ext"]
                    accepted.append(t)
            st.append((t, status))
        per_window.append((w["name"], st))
    return per_window, accepted


def vector(accepted):
    """What the dump holds of a variant: 17 month nets, the three class counts and sums (stop, small minus, win), the trade count."""
    net = [0.0] * 17
    n = [0, 0, 0]
    sm = [0.0, 0.0, 0.0]
    for a in accepted:
        pct = a["net"] / 5.0
        net[a["bucket"]] += pct
        c = 0 if a["stop"] else (2 if a["net"] > 0.0 else 1)
        n[c] += 1
        sm[c] += pct
    return net, n, sm, len(accepted)


# ───────────────────────────── the grid's outputs ─────────────────────────────


def read_kept(d):
    """id -> window -> [line fields in the order the pass saw the candidates]"""
    out = defaultdict(lambda: defaultdict(list))
    for f in sorted(glob.glob(os.path.join(d, "kept-*.csv"))):
        with open(f, newline="", encoding="utf-8") as fh:
            rd = csv.DictReader(fh)
            for r in rd:
                out[int(r["id"])][r["window"]].append(r)
    return out


def read_dump(d):
    out = {}
    for f in sorted(glob.glob(os.path.join(d.rstrip("/"), "dump-*.bin"))):
        b = open(f, "rb").read()
        assert len(b) % REC == 0, f
        for i in range(0, len(b), REC):
            r = b[i : i + REC]
            id_, cells = struct.unpack_from("<QQ", r, 0)
            out[id_] = dict(cells=cells, net=struct.unpack_from("<17f", r, 16), n=struct.unpack_from("<3I", r, 84), sm=struct.unpack_from("<3f", r, 96), unres=struct.unpack_from("<I", r, 108)[0])
    return out


def cells_of(path):
    cells = []
    for line in open(path, encoding="utf-8"):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        name, rest = line.split(None, 1) if " " in line else (line, "")
        ln = cd = 0
        for tok in rest.split():
            if tok.startswith("ln="):
                ln = int(tok[3:])
            elif tok.startswith("cd="):
                cd = int(tok[3:]) * MIN_MS
        cells.append((name, ln, cd))
    return cells


def main():
    a = [x for x in sys.argv[1:]]
    opts = {"--src": "par", "--tamper": None, "--entry": "x_e25_cn", "--exclude": "", "--show": ""}
    for k in list(opts):
        if k in a:
            i = a.index(k)
            opts[k] = a[i + 1]
            del a[i : i + 2]
    tables, lroot, cells_file, kept_dir, dump_dir = a[:5]
    tamper = opts["--tamper"]
    wins = windows_of(tables, opts["--entry"])
    cells = cells_of(cells_file)
    kept = read_kept(kept_dir)
    dump = read_dump(dump_dir)
    plain_cache = {}

    def plain_lists(base):
        if base not in plain_cache:
            ls = {}
            for w in wins:
                if opts["--src"] == "par":
                    p = os.path.join(lroot, w["name"], f"{base}.csv")
                else:
                    p = os.path.join(lroot, w["name"], opts["--entry"], f"xref-{base}.csv")
                ls[w["name"]] = read_list(p, w) if os.path.exists(p) else None
            plain_cache[base] = ls
        return plain_cache[base]

    tot = defaultdict(int)
    census = defaultdict(int)
    shown = []
    bad = []
    for id_, (name, ln, cd) in enumerate(cells):
        if not (ln or cd):
            continue
        base = name.split("__")[0]
        if base in opts["--exclude"].split(","):
            tot["excluded"] += 1
            continue
        lists = plain_lists(base)
        if any(v is None for v in lists.values()):
            tot["cells_without_list"] += 1
            continue
        per_window, accepted = replay(wins, lists, ln, cd, tamper, census)
        tot["cells"] += 1
        # (1) + (2): the candidates and their statuses, window by window
        for wname, st in per_window:
            g = kept[id_].get(wname, [])
            tot["candidates"] += len(st)
            if len(g) != len(st):
                tot["count_mismatch"] += 1
                bad.append((name, wname, f"candidates: reader {len(st)} grid {len(g)}"))
                continue
            for (t, s), r in zip(st, g):
                tot["status_" + str(s)] += 1
                same_key = (r["sym"], r["level"], int(r["sig_ms"])) == (t["sym"], t["level"], t["sig_rel"])
                if not same_key:
                    tot["order_mismatch"] += 1
                    bad.append((name, wname, f"candidate {(t['sym'], t['level'], t['sig_rel'])} vs grid {(r['sym'], r['level'], r['sig_ms'])}"))
                    continue
                if int(r["status"]) != s:
                    tot["status_mismatch"] += 1
                    bad.append((name, wname, f"{t['sym']} {t['level']} {t['sig_rel']}: reader status {s}, grid {r['status']}"))
                if int(r["stop"]) != int(t["stop"]):
                    tot["stop_flag_mismatch"] += 1
                if opts["--src"] == "par" and r["net"] != t["net_text"] and float(r["net"]) != t["net"]:
                    tot["net_mismatch"] += 1
        # (3) the dump record
        rec = dump.get(id_)
        net, n, sm, ntr = vector(accepted)
        tot["accepted"] += ntr
        sk_ln = sum(1 for _, st in per_window for _, s in st if s & 2)
        sk_cd = sum(1 for _, st in per_window for _, s in st if s & 4)
        tot["skipped_ln"] += sk_ln
        tot["skipped_cd"] += sk_cd
        if base in opts["--show"].split(","):
            ncand = sum(len(st) for _, st in per_window)
            n16 = sum(1 for t in accepted if t["bucket"] < 16)
            shown.append(f"{name}: candidates {ncand}, counted {ntr} ({n16} in the 16 buckets), skipped by ln {sk_ln}, by cd {sk_cd}")
        if rec is None:
            tot["dump_missing"] += 1
            bad.append((name, "", "no dump record"))
            continue
        if opts["--src"] == "par":
            ok = all(f32(x) == f32(y) for x, y in zip(net, rec["net"])) and tuple(n) == rec["n"] and all(f32(x) == f32(y) for x, y in zip(sm, rec["sm"]))
        else:
            ok = tuple(n) == rec["n"] and all(abs(x - y) <= 1e-5 * max(1.0, abs(y)) for x, y in zip(net, rec["net"]))
        tot["dump_records"] += 1
        if not ok:
            tot["dump_mismatch"] += 1
            bad.append((name, "", f"dump: reader {ntr} trades {n}, grid {rec['n']}"))
    if tot["excluded"]:
        print("excluded rule cells (the plain cell differs from the engine's file in the stored panel, link 1): {}".format(tot["excluded"]))
    print(
        "reader {} (src {}, tamper {}): rule cells {}, candidates {}, counted {}, status 0/1/2/4/6 = {}/{}/{}/{}/{}, skipped by ln {} / cd {}".format(
            "replay", opts["--src"], tamper or "none", tot["cells"], tot["candidates"], tot["accepted"], tot["status_0"], tot["status_1"], tot["status_2"], tot["status_4"], tot["status_6"],
            tot["skipped_ln"], tot["skipped_cd"],
        )
    )
    print(
        "differences: candidate counts {}, candidate order {}, status {}, stop flag {}, net text {}, dump records {} of {} (missing {})".format(
            tot["count_mismatch"], tot["order_mismatch"], tot["status_mismatch"], tot["stop_flag_mismatch"], tot["net_mismatch"], tot["dump_mismatch"], tot["dump_records"], tot["dump_missing"]
        )
    )
    for line in shown:
        print("  ", line)
    names = []
    for b in bad:
        if b[0] not in names:
            names.append(b[0])
    if names:
        print("cells with a difference ({}): {}".format(len(names), ", ".join(names[:40])))
    print(
        "boundary cases the panel holds (rule cells, counted over the candidates of the pass): a counted trade exits in the gap (signal, entry] of a later candidate {}; exits exactly at a signal {}; "
        "the cooldown gap is exactly T {}".format(census["gap"], census["at_signal"], census["cd_edge"])
    )
    for b in bad[:20]:
        print("  ", *b)
    fail = sum(tot[k] for k in ("count_mismatch", "order_mismatch", "status_mismatch", "stop_flag_mismatch", "net_mismatch", "dump_mismatch", "dump_missing", "cells_without_list"))
    if tamper:
        print("negative control: {} — {}".format(tamper, "FOUND" if fail else "NOT FOUND"))
        sys.exit(0 if fail else 1)
    print("parity", "PASS" if (not fail and tot["cells"]) else "FAIL")
    sys.exit(0 if (not fail and tot["cells"]) else 1)


if __name__ == "__main__":
    main()
