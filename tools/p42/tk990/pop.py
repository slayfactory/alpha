#!/usr/bin/env python3
"""TK-990 population (prereg § 1): the breakouts of the two lines + the levels traded only by other stored TK-960 cells, from the stored engine outputs.

  nice -n 10 python3 pop.py <out dir>        (srv, stdlib only; reads /data/tk960/b{1,2,3}/run/<window>/<cell>/short-*.csv, ~1 min, no engine run)

Out: pop.jsonl (one record per breakout key (window, sym, level)), coverage.json (per window: engine meta of the K0N cell + counts), gate.json (tie-out
to the TK-985 rows files: n, first-come n, sum pnl per line-year).
Times in the engine files are ms from the window start T0; here every time is absolute ms (UTC). Money = engine net x 5 (as TK-983 / TK-985).
Line first-come flag: as TK-983 `slots_check.first_come` (sorted by (entry, sym), kept when entry >= exit of the last kept).
"""
import collections
import csv
import datetime as dt
import json
import os
import sys

DAY = 86_400_000
UTC = dt.timezone.utc
LAST_DAY = "2026-11-13"        # TK-985 isolation: tick days >= 14.11.2026 are never opened -> block T / M entries <= 13.11
LINES = (("K0N", "/data/tk960/b2/run", "x_e25_cn"), ("K5N", "/data/tk960/b3/run", "k5n_e25"))
OTHER = (("/data/tk960/b1/run", "c0"), ("/data/tk960/b1/run", "e40"), ("/data/tk960/b1/run", "nc95"), ("/data/tk960/b1/run", "t60"))
FTAB_ROOT = "/data/tk960/b2/run"      # the K0N batch's engine-made candidate table (sym, sig_ms -> n60, nc24, h3, s0004, h3n, m3, s1, zm)

T25 = {"y01": "2024-12-12", "y02": "2025-01-12", "y03": "2025-02-09", "y04": "2025-03-12", "y05": "2025-04-11", "y06": "2025-05-12", "y07": "2025-06-11",
       "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11"}
WINDOWS = {f"y{m:02d}": (T25[f"y{m:02d}"], f"2025-{m:02d}-01", (dt.date(2025 + m // 12, m % 12 + 1, 1) - dt.timedelta(days=1)).isoformat()) for m in range(1, 13)}
WINDOWS.update({"m01": ("2025-12-12", "2026-01-01", "2026-01-31"), "m02": ("2026-01-12", "2026-02-01", "2026-02-28"), "m03": ("2026-02-09", "2026-03-01", "2026-03-31"),
                "m04": ("2026-03-12", "2026-04-01", "2026-04-30"), "m05": ("2026-04-11", "2026-05-01", "2026-05-31"), "m06": ("2026-05-12", "2026-06-01", "2026-06-30"),
                "wa": ("2026-06-17", "2026-07-01", "2026-08-25"), "wb": ("2026-07-25", "2026-08-26", "2026-09-24"), "wc": ("2026-09-01", "2026-09-25", "2026-11-13"),
                "n1": ("2026-10-25", "2026-11-14", "2026-11-24"), "fwd": ("2026-11-05", "2026-11-25", "2026-12-04")})
FWD_FORCED_AFTER = "2026-12-03"


def ms_of(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=UTC).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, UTC).date().isoformat()


def kv(s):
    out = {}
    for part in s.split(";"):
        if "=" in part:
            k, v = part.split("=", 1)
            out[k.strip()] = v.strip()
    return out


def num(d, k, default=None):
    try:
        return float(d[k])
    except (KeyError, ValueError):
        return default


def load_cell(root, cell, w):
    """All owned trades of one cell in one window: dict key -> record (absolute ms)."""
    t0, lo, hi = WINDOWS[w]
    b = ms_of(t0)
    p = f"{root}/{w}/{cell}"
    if not os.path.exists(f"{p}/short-trades.csv"):
        return {}, None
    meta = json.load(open(f"{p}/meta.json", encoding="utf-8"))["short"]
    lots = {(r["sym"], r["level"], r["sig_ms"]): r for r in csv.DictReader(open(f"{p}/short-lots.csv", encoding="utf-8"))}
    orders = collections.defaultdict(list)
    for r in csv.DictReader(open(f"{p}/short-orders.csv", encoding="utf-8")):
        orders[(r["sym"], r["level"], r["sig_ms"])].append(r)
    setup = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{p}/short-setup.csv", encoding="utf-8")):
        k = (r["sym"], r["level"], r["sig_ms"])
        if r["role"] == "level":
            setup[k]["L"] = int(r["px_e8"])
        elif r["role"] in ("age", "consol", "tick"):
            setup[k][r["role"]] = kv(r["reason"])
        elif r["role"] == "zone_entry":
            setup[k]["zone"] = kv(r["reason"])
    out = {}
    for r in csv.DictReader(open(f"{p}/short-trades.csv", encoding="utf-8")):
        ent = b + int(r["entry_ms"])
        d = day_of(ent)
        if not (lo <= d <= hi):
            continue
        if w == "fwd" and d > FWD_FORCED_AFTER and r["kind"] == "forced":
            continue
        k = (r["sym"], r["level"], r["sig_ms"])
        od = orders[k]
        fills = [o for o in od if o["role"] in ("e1", "e2") and o["event"] == "fill"]
        notional = sum(int(o["size_u"]) for o in fills) / 1e6          # engine $ (x5 = $ at 2 500)
        touch = [b + int(o["ms"]) for o in od if o["role"] == "rt" and o["event"] == "place" and o["note"] == "touched"]
        take_fills = [b + int(o["ms"]) for o in od if o["role"].startswith("take") and o["event"] == "fill"]
        stop_fill = [b + int(o["ms"]) for o in od if o["role"] == "stop" and o["event"] == "fill"]
        pnl = float(r["net"]) * 5
        lot = lots.get(k, {})
        out[k] = dict(w=w, sym=r["sym"], lvl=int(r["level"]), sig=b + int(r["sig_ms"]), sig_rel=int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]), day=d, mo=d[:7],
                      kind=r["kind"], takes=int(r["takes"]), pnl=pnl, gross=float(r["gross"]) * 5, fees=float(r["fees"]) * 5, fund=float(r["funding"]) * 5,
                      ent_px=int(r["entry_px_e8"]), notional=notional * 5, lot2=int(lot.get("lot2", 0) or 0),
                      cl="stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small",
                      touch=min(touch) if touch else None, take_fills=take_fills, stop_fill=stop_fill[0] if stop_fill else None, **setup.get(k, {}))
    return out, meta


def first_come(rows):
    """TK-983 first-come: sorted by (entry, sym); kept when entry >= exit of the last kept."""
    busy, kept = -1, set()
    for r in sorted(rows, key=lambda r: (r["ent"], r["sym"])):
        if r["ent"] >= busy:
            kept.add((r["w"], r["sym"], r["lvl"], r["sig"]))
            busy = r["ext"]
    return kept


def ftab(w):
    p = f"{FTAB_ROOT}/{w}/ftab-live.csv"
    out = {}
    if os.path.exists(p):
        for r in csv.DictReader(open(p, encoding="utf-8")):
            out[(r["sym"], int(r["sig_ms"]))] = {k: (float(v) if v != "" else None) for k, v in r.items() if k not in ("sym", "sig_ms")}
    return out


def main(out_dir):
    os.makedirs(out_dir, exist_ok=True)
    recs, cov, gate = {}, {}, collections.defaultdict(lambda: [0, 0, 0.0])
    for w in WINDOWS:
        t0 = ms_of(WINDOWS[w][0])
        ft = ftab(w)
        lines, metas = {}, {}
        for line, root, cell in LINES:
            rows, meta = load_cell(root, cell, w)
            lines[line], metas[line] = rows, meta
        # first-come per line over the window's owned trades (TK-983 is global per line-year; windows do not overlap in owned days)
        for line in lines:
            for k, r in lines[line].items():
                r["_k"] = k
        allrows = {line: list(lines[line].values()) for line in lines}
        kept = {line: first_come(allrows[line]) for line in lines}     # window-wise first-come (the carry over a window border is the TK-985 gate)
        keys = collections.OrderedDict()
        for line in lines:
            for k, r in lines[line].items():
                kk = (w, r["sym"], r["lvl"], r["sig"])
                keys.setdefault(kk, {})[line] = dict({a: v for a, v in r.items() if a not in ("_k",)}, fc=int(kk in kept[line]))
        for kk, ln in keys.items():
            base = next(iter(ln.values()))
            rec = dict(key=list(kk), w=w, sym=kk[1], lvl=kk[2], sig=kk[3], L=base.get("L"), lines=ln,
                       feat=ft.get((kk[1], base["sig_rel"])), age=base.get("age"), consol=base.get("consol"), tick=base.get("tick"), zone=base.get("zone"))
            recs[kk] = rec
        # other stored cells: levels not traded by either line; ONE breakout per (window, sym, level price) = the earliest signal (prereg § 1 Dedupe), all cells that traded it listed
        pl_levels = {(rec["sym"], rec["L"]) for kk, rec in recs.items() if kk[0] == w and rec["lines"]}
        po = {}
        for root, cell in OTHER:
            rows, meta = load_cell(root, cell, w)
            for k, r in rows.items():
                if (r["sym"], r.get("L")) in pl_levels or any((x[0], x[1], x[2]) == (w, r["sym"], r["lvl"]) for x in keys):
                    continue
                kp = (w, r["sym"], r.get("L"))
                if kp in po and (po[kp]["sig"], po[kp]["other"]["cell"]) <= (r["sig"], cell):
                    po[kp]["other_cells"].append(cell)
                    continue
                rec = dict(key=[w, r["sym"], r["lvl"], r["sig"]], w=w, sym=r["sym"], lvl=r["lvl"], sig=r["sig"], L=r.get("L"), lines={}, other=dict(cell=cell, **{a: v for a, v in r.items() if a in (
                    "ent", "ext", "kind", "pnl", "gross", "ent_px", "notional", "touch")}),
                    feat=ft.get((r["sym"], r["sig_rel"])), age=r.get("age"), consol=r.get("consol"), tick=r.get("tick"), zone=r.get("zone"),
                    other_cells=[cell] + (po[kp]["other_cells"] if kp in po else []))
                po[kp] = rec
        n_other = len(po)
        for kp, rec in po.items():
            recs[(w, rec["sym"], rec["lvl"], rec["sig"], "O")] = rec
        m = metas["K0N"] or {}
        cov[w] = dict(window=w, signals_total=m.get("signals_total"), trades_k0n=m.get("trades"), rej=m.get("rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]"),
                      filt=m.get("filter_[cands,dropped,no_key,no_value]"), entry_rej=m.get("entry_rej_[beyond,stale]"), levels_k0n=len(lines["K0N"]),
                      levels_k5n=len(lines["K5N"]), levels_lines=len(keys), levels_other_cells=n_other)
        for line in lines:
            for r in allrows[line]:
                yr = r["day"][:4]
                g = gate[f"{line}|{yr}"]
                g[0] += 1
                g[1] += int((w, r["sym"], r["lvl"], r["sig"]) in kept[line])
                g[2] += r["pnl"]
    with open(f"{out_dir}/pop.jsonl", "w", encoding="utf-8") as fh:
        for r in recs.values():
            fh.write(json.dumps(r, separators=(",", ":")) + "\n")
    json.dump(cov, open(f"{out_dir}/coverage.json", "w"), indent=1)
    json.dump({k: dict(n=v[0], fc=v[1], pnl=round(v[2], 2)) for k, v in gate.items()}, open(f"{out_dir}/gate.json", "w"), indent=1)
    print(len(recs), "records;", {k: v for k, v in sorted(gate.items())})


if __name__ == "__main__":
    main(sys.argv[1])
