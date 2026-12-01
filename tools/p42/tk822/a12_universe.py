#!/usr/bin/env python3
"""TK-822 A12: survivorship of the window universes - counts only (no engine). Reads list files, contracts.csv, zip names of
contracts outside c539, and my base R2 trades. Writes table a12 into tk822.sqlite."""
import csv, datetime as dt, json, os, sqlite3
D = dt.date.fromisoformat
T = "/data/p42-tk621"
WIN = {  # T0, symbols file, first / last entry day, month list
 "m01": ("2025-12-12", "/data/p42-tk700/universe/m01.txt", "2026-01-01", "2026-01-31", "/data/p42-tk695/jan/plan/universe.json"),
 "m02": ("2026-01-12", "/data/p42-tk700/universe/m02.txt", "2026-02-01", "2026-02-28", "/data/p42-tk695/feb/plan/universe.json"),
 "m03": ("2026-02-09", "/data/p42-tk700/universe/m03.txt", "2026-03-01", "2026-03-31", "/data/p42-tk695/mar/plan/universe.json"),
 "m04": ("2026-03-12", "/data/p42-tk700/universe/m04.txt", "2026-04-01", "2026-04-30", "/data/p42-tk695/apr/plan/universe.json"),
 "m05": ("2026-04-11", "/data/p42-tk700/universe/m05.txt", "2026-05-01", "2026-05-31", "/data/p42-tk695/may/plan/universe.json"),
 "m06": ("2026-05-12", "/data/p42-tk700/universe/m06.txt", "2026-06-01", "2026-06-30", "/data/p42-tk686/plan-crypto/universe.json"),
 "wa": ("2026-06-17", T + "/wa/symbols-crypto.txt", "2026-07-01", "2026-08-25", None),
 "wb": ("2026-07-25", T + "/wb/symbols-crypto.txt", "2026-08-26", "2026-09-24", None),
 "wc": ("2026-09-01", "/data/p42-tk790/syms-wc.txt", "2026-09-25", "2026-11-13", None),
 "n1": ("2026-10-25", "/data/p42-tk790/syms-n1.txt", "2026-11-14", "2026-11-24", "/data/p42-tk710/fwd0/plan/universe.json"),
}
def rd(p):
    t = open(p).read().strip()
    return json.loads(t) if t.startswith("[") else t.replace(",", " ").split()
c539 = set(rd(T + "/universe/symbols-crypto.txt")); call = set(rd(T + "/universe/symbols-all.txt")); ctf = set(rd(T + "/universe/symbols-tradfi.txt"))
tf695 = set(open("/data/p42-tk695/tradfi.txt").read().split())
con = {r["symbol"]: r for r in csv.DictReader(open(T + "/universe/contracts.csv"))}
print("c539", len(c539), "all", len(call), "tradfi", len(ctf), "contracts.csv", len(con), "tk695 tradfi", len(tf695))
st = {}
for s in c539:
    st[con[s]["status"]] = st.get(con[s]["status"], 0) + 1
print("c539 status:", st, "delisted_in_window=1:", sum(con[s]["delisted_in_window"] == "1" for s in c539),
      "min first_agg", min(con[s]["first_agg_day"] for s in c539), "max last_agg", max(con[s]["last_agg_day"] for s in c539))
def days(win, sym):
    d = f"{T}/{win}/aggtrades/{sym}"
    if not os.path.isdir(d): return None
    z = sorted(f[-14:-4] for f in os.listdir(d) if f.endswith(".zip"))
    return (z[0], z[-1], len(z)) if z else ("", "", 0)
rows = []
for w, (t0, sf, lo, hi, ml) in WIN.items():
    u = rd(sf); us = set(u)
    out = []; nml = None
    if ml:
        m = set(rd(ml)); nml = len(m)
        out = sorted(m - us)
    # coins of the universe: data span inside this window tree
    nodata = 0; ended = []; late = []
    for s in u:
        z = days(w, s)
        if not z or z[2] == 0: nodata += 1; continue
        if z[1] < hi: ended.append((s, z[1]))          # tape stops before the last scoring day
        if z[0] > lo: late.append((s, z[0]))           # listed after the first scoring day
    endin = [x for x in ended if x[1] >= lo]
    # delisted after the window end (status of contracts.csv, snapshot 19.11): contracts not TRADING or last_agg_day < 2026-11-13
    later = [s for s in u if s in con and (con[s]["status"] != "TRADING" or con[s]["last_agg_day"] < "2026-11-13")]
    # R2 trades of my base run
    tr = {}
    p = f"/data/p42-tk822/base/{w}/r2/short-trades.csv"
    t0d = D(t0)
    for r in csv.DictReader(open(p)):
        day = t0d + dt.timedelta(days=int(r["entry_ms"]) // 86_400_000)
        if D(lo) <= day <= D(hi):
            a = tr.setdefault(r["sym"], [0, 0.0]); a[0] += 1; a[1] += 3 * float(r["net"])
    tl = [s for s in tr if s in later]
    # contracts of the month list outside the universe: data in this window tree
    oinfo = []
    for s in out:
        z = days(w, s)
        oinfo.append((s, "tradfi" if (s in ctf or s in tf695) else "crypto", "in775" if s in con else "not775", z))
    ocr = [x for x in oinfo if x[1] == "crypto"]
    ocr_data = [x for x in ocr if x[3] and x[3][2] > 0]
    ocr_score = [x for x in ocr_data if x[3][1] >= lo]            # has trades inside the scoring days
    cache = sum(os.path.exists(f"{T}/{w}/cache/{x[0]}.b42") for x in ocr)
    print(f"{w}: universe {len(u)} (c539 {len(us & c539)}, outside c539 {len(us - c539)}); no tape in tree {nodata}; tape ends before window end {len(ended)} (inside scoring days {len(endin)}); listed after first scoring day {len(late)}; "
          f"not TRADING on 19.11 {len(later)}; traded by R2 {len(tr)} coins / {sum(a[0] for a in tr.values())} trades, of them later-delisted coins {len(tl)}, sum $ {sum(tr[s][1] for s in tl):+.2f} of {sum(a[1] for a in tr.values()):+.2f}")
    if ml:
        print(f"    month list {nml}; outside universe {len(out)}: crypto {len(ocr)} (with tape {len(ocr_data)}, tape inside scoring days {len(ocr_score)}, with cache {cache}, in 775 {sum(x[2]=='in775' for x in ocr)}), tradfi {len(oinfo) - len(ocr)}")
        print("    crypto outside:", " ".join(f"{x[0]}[{x[3][0]}..{x[3][1]}:{x[3][2]}]" if x[3] else f"{x[0]}[no dir]" for x in ocr)[:1500])
    print("    ended inside scoring days:", " ".join(f"{s}:{d}" for s, d in endin)[:600])
    rows.append((w, len(u), len(us & c539), nml, len(out), len(ocr), len(ocr_data), len(ocr_score), cache, nodata, len(endin), len(late), len(later), len(tr), sum(a[0] for a in tr.values()), len(tl), sum(tr[s][1] for s in tl)))
db = sqlite3.connect("/data/p42-tk822/tk822.sqlite")
db.execute("drop table if exists a12")
db.execute("create table a12 (win, universe, in_c539, month_list, outside, outside_crypto, outside_crypto_tape, outside_crypto_tape_scoring, outside_crypto_cache, no_tape, ended_in_scoring, listed_late, not_trading_1911, r2_coins, r2_trades, r2_later_delisted_coins, r2_later_delisted_usd)")
db.executemany("insert into a12 values (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", rows); db.commit()
