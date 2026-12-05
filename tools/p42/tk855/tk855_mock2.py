#!/usr/bin/env python3
"""TK-855 mockup v2 data (srv only, stdlib): closed trades, the open position and watched levels at a snapshot moment, each with 1m bars and
the engine's order journal for the chart.

  python3 tk855_mock2.py <full run>/<line> <cut run>/<line> <tree n2> <T0> <first forward day> <snapshot UTC 'YYYY-MM-DD HH:MM:SS'> [top] > mock2.json

<full run> — the line's run on whole days with `--keep-orders` and `P42_LEVELS=1` (trades, orders, setup, levels); <cut run> — the same line on the
day cut at the snapshot with `P42_WATCH=1 P42_LEVELS=1` (`short-watch.csv`, levels as the bot sees them then). Each chart gets 1m bars of up to
`HIST` before the event (history for scrolling back) and the coin's level versions inside that window (`[from, to, price, level number]`). Closed = exit before the snapshot; open = entry before, exit after (orders cut at the snapshot); watched — the
`top` levels nearest to their zone, with the coin's aggTrades count over the 1 440 closed minutes before the snapshot minute (activity filter nc24).
Prices are real; times — unix ms UTC.
"""
from __future__ import annotations

import csv
import datetime
import json
import os
import subprocess
import sys

E8 = 1e8
NC24 = 190_000
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # srv: flat code copy
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))   # repo: tools/p42/tk855/ → position.py in tools/p42
from position import MARGIN_USD, SCALE  # noqa: E402
U = 1e6  # size_u → engine $ (notional of the fill at its lot's entry price)
HIST, PAD_AFTER = 3 * 86_400_000, 6 * 3600_000
PIV_PAD, HIST_MAX = 12 * 3600_000, 10 * 86_400_000  # history reaches back to the main level's first pivot − 12 h, at most 10 days
LV_TF = 30 * 60_000  # level timeframe: pivot bars of `members` are 30-min bars from t0
INF = 2**32 - 1


def utc_ms(s: str) -> int:
    return int(datetime.datetime.fromisoformat(s).replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)


def day_of(ms: int) -> str:
    return datetime.datetime.fromtimestamp(ms / 1000, datetime.timezone.utc).strftime("%Y-%m-%d")


def bars(tree, sym, a, b):
    """1m bars with a ≤ open_time < b, columns: `t` — minutes from `t0`, o/h/l/c — integers in units of 10^-dec, `v` — quote volume, $."""
    rows, d = [], a - a % 86_400_000
    while d < b:
        p = os.path.join(tree, "tree", "klines", sym, day_of(d) + ".csv")
        if os.path.exists(p):
            for r in csv.reader(open(p)):
                if r[0].isdigit() and a <= int(r[0]) < b:
                    rows.append(r)
        d += 86_400_000
    if not rows:
        return None
    dec = max(len(x.split(".")[1]) if "." in x else 0 for r in rows for x in r[1:5])
    t0 = int(rows[0][0])
    q = lambda x: round(float(x) * 10**dec)
    return {"t0": t0, "dec": dec, "t": [(int(r[0]) - t0) // 60_000 for r in rows], "o": [q(r[1]) for r in rows], "h": [q(r[2]) for r in rows],
            "l": [q(r[3]) for r in rows], "c": [q(r[4]) for r in rows], "v": [round(float(r[7])) for r in rows]}


def read_levels(path, base, end_ms):
    """Level versions by coin: [from ms, to ms, price, level number, pivots [[ms, price], …]] (P42_LEVELS dump; end u32::MAX — to the end of the
    data; pivots = members of that version, the 30-min bars the level price was built from)."""
    out = {}
    for r in csv.DictReader(open(path)):
        end = int(r["end"])
        end = end_ms if end >= INF else base + end * 60_000
        segs = [(int(m), int(px) / E8) for m, px in (x.split(":") for x in r["segs"].split("|") if x)]
        mem = [[[base + int(b) * LV_TF, int(px) / E8] for b, px in (y.split(":") for y in g.split(",") if y)] for g in r["members"].split("|")]
        for i, (m, px) in enumerate(segs):
            a = base + m * 60_000
            b = base + segs[i + 1][0] * 60_000 if i + 1 < len(segs) else end
            if b > a:
                out.setdefault(r["sym"], []).append([a, b, px, int(r["level"]), mem[i] if i < len(mem) else []])
    return out


def lv_in(levels, sym, a, b):
    return [v for v in levels.get(sym, []) if v[1] > a and v[0] < b]


def hist_from(levels, sym, no, at):
    """Start of the chart history: `at` − HIST, earlier if the level `no` (versions alive at `at`) was built from older pivots; ≥ `at` − HIST_MAX."""
    piv = [m for v in levels.get(sym, []) if v[3] == no and v[0] <= at for m, _ in v[4]]
    a = min([at - HIST] + [m - PIV_PAD for m in piv])
    return max(a, at - HIST_MAX)


def day_cat(tree, sym, day):
    """Shell source of the coin's aggTrades of a day: the zip, else the live-day `.csv` (paper bot); None — no file."""
    base = os.path.join(tree, "tree", "aggtrades", sym, f"{sym}-aggTrades-{day}")
    if os.path.exists(base + ".zip"):
        return f"unzip -p '{base}.zip'"
    return f"cat '{base}.csv'" if os.path.exists(base + ".csv") else None


def tape_fp(tree, sym, a, b):
    """TK-890: version of the aggTrades tape a ≤ t ≤ b of a trade — per day the source kind and the size of the zip (`z<bytes>`, the archive replaces the collector's
    `.csv` of the day: `c`; none: `-`). The МПП / МПУ cache entry is valid only for the tape it was computed from."""
    out, d = [], a - a % 86_400_000
    while d <= b:
        base = os.path.join(tree, "tree", "aggtrades", sym, f"{sym}-aggTrades-{day_of(d)}")
        out.append(f"z{os.path.getsize(base + '.zip')}" if os.path.exists(base + ".zip") else "c" if os.path.exists(base + ".csv") else "-")
        d += 86_400_000
    return ",".join(out)


def ext_get(ext, ck, fp):
    """The cached [МПП, МПУ] of a closed trade if its entry was computed from the same tape (`fp`), else None (old entries have no fingerprint)."""
    e = ext.get(ck)
    return e[:2] if e and len(e) == 3 and e[2] == fp else None


def agg_count(tree, sym, a, b):
    """aggTrades of the coin with a ≤ transact_time < b (zips of the forward tree, the live day's .csv)."""
    n, d = 0, a - a % 86_400_000
    while d < b:
        src = day_cat(tree, sym, day_of(d))
        if src:
            z = subprocess.run(f"{src} | awk -F, -v a={a} -v b={b} '$6>=a && $6<b' | wc -l", shell=True, capture_output=True, text=True)
            n += int(z.stdout.strip() or 0)
        d += 86_400_000
    return n


def last_price(tree, sym, snap):
    src = day_cat(tree, sym, day_of(snap))
    z = subprocess.run(f"{src} | awk -F, -v b={snap} '$6<b {{px=$2; t=$6}} END {{print px, t}}'", shell=True, capture_output=True, text=True)
    px, t = z.stdout.split()
    return float(px), int(t)


def path_ext(tree, sym, ods, a, b):
    """МПП / МПУ (max potential profit / loss) of a short trade: the best and the worst P&L of the position on every aggTrade a ≤ t ≤ b —
    realised part of the lots already exited + open lots marked at the trade price (1 − p / entry); lot sizes as filled (`size_u`), no fees.
    $ at the 1 500 $ position (× SCALE). `ods` — the trade's fills, absolute ms, with `lot`, `role`, `px`, `size`."""
    fills = sorted((o for o in ods if o["event"] == "fill"), key=lambda o: o["ms"])
    st = {"ent": {}, "rem": {}, "real": 0.0, "hi": 0.0, "lo": 0.0, "i": 0}

    def mark(p):
        v = st["real"] + sum(q * (1 - p / st["ent"][k]) for k, q in st["rem"].items() if q > 0)
        st["hi"], st["lo"] = max(st["hi"], v), min(st["lo"], v)

    def apply(upto, p):
        while st["i"] < len(fills) and fills[st["i"]]["ms"] <= upto:
            f = fills[st["i"]]
            st["i"] += 1
            if f["role"] in ("e1", "e2"):
                st["ent"][f["lot"]], st["rem"][f["lot"]] = f["px"], st["rem"].get(f["lot"], 0) + f["size"]
            elif f["lot"] in st["ent"]:
                q = min(f["size"], st["rem"][f["lot"]])
                st["real"] += q * (1 - f["px"] / st["ent"][f["lot"]])
                st["rem"][f["lot"]] -= q
            mark(f["px"] if p is None else p)      # the exit fill itself is a point of the path (its price, the open lots at the last trade)
    d, last = a - a % 86_400_000, None
    while d <= b:
        src = day_cat(tree, sym, day_of(d))
        d += 86_400_000
        if not src:
            continue
        z = subprocess.run(f"{src} | awk -F, -v a={a} -v b={b} '$6>=a && $6<=b {{print $6, $2}}'", shell=True, capture_output=True, text=True)
        for ln in z.stdout.splitlines():
            t, p = ln.split()
            t, last = int(t), float(p)
            apply(t, last)
            mark(last)
    apply(b, last)      # fills after the last trade inside the window (the exit fill comes a few ms after its trigger trade)
    hi, lo = st["hi"], st["lo"]
    return round(hi * SCALE, 2), round(lo * SCALE, 2)


def read_zm(path):
    """TK-885: size factor per candidate from the engine's `ftab-live.csv` (`--ftab @hot`, column `zm` = 1,5 for the 3-day-rise set S1, else 1): (sym, sig_ms) → factor. No file — {}."""
    if not path:
        return {}
    return {(r["sym"], r["sig_ms"]): float(r["zm"]) for r in csv.DictReader(open(path))}


def main(full, cut, tree, t0, lo, snap_s, top="14"):
    base, lo_ms, snap = utc_ms(t0), utc_ms(lo), utc_ms(snap_s)
    zm_path = os.environ.get("BOT_ZM", "")      # the candidate line (f190c): net and fills of the flagged trades × zm; the closed-trade МПП / МПУ cache is then its own file
    zms = read_zm(zm_path)
    lv_full = read_levels(os.path.join(full, "short-levels.csv"), base, snap)
    lv_cut = read_levels(os.path.join(cut, "short-levels.csv"), base, snap)
    orders = {}
    for r in csv.DictReader(open(os.path.join(full, "short-orders.csv"))):
        orders.setdefault((r["sym"], r["sig_ms"]), []).append(r)
    lvl = {}
    for r in csv.DictReader(open(os.path.join(full, "short-setup.csv"))):
        if r["role"] == "main_pierce":
            lvl[(r["sym"], r["sig_ms"])] = (int(r["px_e8"]) / E8, int(r["level"]))
    items = []
    ext_p = os.path.join(tree, "state", os.environ.get("BOT_EXT") or ("mpp-mpu-c.json" if zm_path else "mpp-mpu.json"))      # МПП / МПУ of closed trades — computed once (TK-889: BOT_EXT — the line's own file)
    ext = json.load(open(ext_p)) if os.path.exists(ext_p) else {}
    for r in csv.DictReader(open(os.path.join(full, "short-trades.csv"))):
        sig, ent, ex = (base + int(r[k]) for k in ("sig_ms", "entry_ms", "exit_ms"))
        if ent < lo_ms or ent >= snap:
            continue
        k = (r["sym"], r["sig_ms"])
        zm = zms.get(k, 1.0)
        if zm_path and k not in zms:
            raise SystemExit(f"ftab-live.csv has no row for the trade {k}")
        state = "closed" if ex < snap and r["kind"] != "forced" else "open"      # forced = the position open at the data end (paper bot)
        ods = [{"role": o["role"], "lot": int(o["lot"]), "event": o["event"], "ms": base + int(o["ms"]), "px": int(o["px_e8"]) / E8,
                "share_pm": int(o["share_pm"]), "size": int(o["size_u"]) / U * zm} for o in orders.get(k, [])]
        if state == "open":
            ods = [o for o in ods if o["ms"] < snap]
        end = min(ex + PAD_AFTER, snap) if state == "closed" else snap
        lp, li = lvl.get(k, (None, None))
        lvs = lv_full if state == "closed" else lv_cut
        h0 = hist_from(lvs, r["sym"], li, ent)
        it = {"state": state, "sym": r["sym"], "level": lp, "level_no": li, "sig": sig, "entry": ent, "exit": ex if state == "closed" else None,
              "kind": r["kind"] if state == "closed" else None, "orders": ods, "bars": bars(tree, r["sym"], h0, end),
              "levels": lv_in(lvs, r["sym"], h0, end)}
        ck = f'{r["sym"]}|{r["sig_ms"]}'
        fp = tape_fp(tree, r["sym"], ent, ex if state == "closed" else snap)
        hit = ext_get(ext, ck, fp) if state == "closed" else None      # TK-890: an entry without / with another tape fingerprint is recomputed
        if hit:
            it["mpp3"], it["mpu3"] = hit
        else:
            it["mpp3"], it["mpu3"] = path_ext(tree, r["sym"], ods, ent, ex if state == "closed" else snap)
            if state == "open":
                ext.pop(ck, None)
            else:
                ext[ck] = [it["mpp3"], it["mpu3"], fp]
        if state == "open":
            it["price"], it["price_ms"] = last_price(tree, r["sym"], snap)
        else:
            it["usd3"] = round(float(r["net"]) * zm * SCALE, 2)      # $ at the 1 500 $ position, fees and funding included (as tk855_mock_data.py)
            it["pct"] = round(it["usd3"] / MARGIN_USD * 100, 2)
        if zm_path:
            it["zm"] = zm
        items.append(it)
    if os.path.isdir(os.path.dirname(ext_p)):
        json.dump(ext, open(ext_p, "w"))
    w = list(csv.DictReader(open(os.path.join(cut, "short-watch.csv"))))
    for x in w:
        x["px"], x["close"] = int(x["px_e8"]) / E8, int(x["close_e8"]) / E8
        x["zone"] = int(x["zone_e8"]) / E8 if x["zone_e8"] else None
        x["to_zone"] = (x["close"] / x["zone"] - 1) * 100 if x["zone"] else None
        x["to_level"] = (x["close"] / x["px"] - 1) * 100
    # all watched levels with a zone bound; the coins passing the activity filter (the bot can trade them) first, then by the distance to the zone
    # short only: a live level is below the price (the price has to come down to it); a level at or above the close is pierced — not shown
    w = [x for x in w if x["close"] > x["px"]]
    near = sorted((x for x in w if x["to_zone"] is not None), key=lambda x: abs(x["to_zone"]))
    smin = snap - snap % 60_000
    nc = {}
    for x in near:
        if x["sym"] not in nc:
            nc[x["sym"]] = agg_count(tree, x["sym"], smin - 1440 * 60_000, smin)
    checked, n_act = len(near), sum(nc[x["sym"]] >= NC24 for x in near)
    near = sorted(near, key=lambda x: (nc[x["sym"]] < NC24, abs(x["to_zone"])))[: int(top)]
    watched = []
    for x in near:
        h0 = hist_from(lv_cut, x["sym"], int(x["level"]), snap)
        n = nc[x["sym"]]
        watched.append({"state": "watch", "sym": x["sym"], "level": x["px"], "zone": x["zone"], "close": x["close"],
                        "level_no": int(x["level"]), "set": base + int(x["set_min"]) * 60_000, "last": base + int(x["last_min"]) * 60_000,
                        "to_zone": round(x["to_zone"], 3), "to_level": round(x["to_level"], 3), "nc24": n, "active": n >= NC24,
                        "bars": bars(tree, x["sym"], h0, snap), "levels": lv_in(lv_cut, x["sym"], h0, snap)})
    coins = int(os.environ.get("BOT_COINS", "0")) or None      # the paper bot passes its universe size (the page's «Монет»)
    json.dump({"snapshot": snap, "coins": coins, "watch_total": len(w), "watch_coins": len({x["sym"] for x in w}), "checked": checked, "checked_active": n_act, "items": items, "watched": watched},
              sys.stdout, separators=(",", ":"))


if __name__ == "__main__":
    if len(sys.argv) not in (7, 8):
        print(__doc__)
        sys.exit(2)
    main(*sys.argv[1:])
