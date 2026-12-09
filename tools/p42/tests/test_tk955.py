"""TK-955: the trimmed (±1,5 % of the mid) integer replay holds exactly the full tk930/l2 book's view after every message (snapshots,
chain breaks, missing hours), through the packed coin-hour files and the reader; pack round trip; the window rule; touch centre."""
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk955"))
sys.path.insert(0, os.path.join(HERE, "..", "tk930"))
import extract955 as X  # noqa: E402
import l2  # noqa: E402
import pack955  # noqa: E402
import replay955 as R  # noqa: E402
import setups  # noqa: E402
import validate955 as V  # noqa: E402
import window  # noqa: E402

H = 3_600_000
T0 = 1_760_000_400_000 // H * H
TICK = 0.001


def book_hours(n_hours, gap_at=None, snap_at=None, seed=1, drift=0.0, early=0):
    """synthetic orderbook hours (l2.load format, floats): a message per 500 ms, 1–3 rows, levels 0.94 … 1.08 around a drifting
    mid; a chain break and a checkpoint snapshot at the given ms."""
    rng = np.random.default_rng(seed)
    out, u = {}, 1_000
    for k in range(n_hours):
        h = T0 + k * H
        T, S, U, PU, B, P, Q = [], [], [], [], [], [], []
        for t in range(h - (early if k else 0), h + H - early, 500):  # early: the file starts that many ms before its hour (CHFT)
            c = round(1.005 + drift * np.sin((t - T0) / 1_800_000), 3)
            if snap_at is not None and t == snap_at:
                for i, px in enumerate(np.round(np.arange(0.95, 1.07, TICK), 3)):
                    T.append(t), S.append(True), U.append(u + 5), PU.append(np.nan), B.append(px <= c), P.append(float(px)), Q.append(float(10 + i % 7))
                u += 5
                continue
            pu = u
            u += 1 + int(rng.integers(0, 3))
            if gap_at is not None and t == gap_at:
                pu -= 7
            for _ in range(int(rng.integers(1, 4))):
                bid = bool(rng.integers(0, 2))
                off = int(rng.integers(0, 70))
                px = round(c - off * TICK, 3) if bid else round(c + 0.001 + off * TICK, 3)
                q = 0.0 if rng.random() < 0.25 else float(rng.integers(1, 500)) + 0.125
                T.append(t), S.append(False), U.append(u), PU.append(pu), B.append(bid), P.append(px), Q.append(q)
        out[h] = dict(t=np.array(T, np.int64), snap=np.array(S, bool), u=np.array(U, float), pu=np.array(PU, float), bid=np.array(B, bool),
                      px=np.array(P, float), qty=np.array(Q, float))
    return out


def to_int(d):
    x = {k: d[k] for k in ("t", "snap", "u", "pu", "bid")}
    x["p"] = np.rint(d["px"] * R.PX).astype(np.int64)
    x["q"] = np.rint(d["qty"] * R.QX).astype(np.int64)
    return x


def trade_hours(n_hours, seed=2):
    rng = np.random.default_rng(seed)
    out, i = {}, 0
    for k in range(n_hours):
        h = T0 + k * H
        t = np.arange(h + 137, h + H, 1_700, dtype=np.int64)
        p = np.rint(np.round(1.0055 + rng.normal(0, 0.002, len(t)), 3) * R.PX).astype(np.int64)
        out[h] = dict(t=t, id=np.arange(i, i + len(t), dtype=np.int64), p=p, q=rng.integers(1, 50, len(t)).astype(np.int64) * R.QX,
                      bm=rng.integers(0, 2, len(t)).astype(bool))
        i += len(t)
    return out


def l2_view(bk):
    b = {int(round(p * R.PX)): int(round(q * R.QX)) for p, q in bk.b.items()}
    a = {int(round(p * R.PX)): int(round(q * R.QX)) for p, q in bk.a.items()}
    return V.view_int(b, a, 1000 - R.VIEW_PM, 1000 + R.VIEW_PM)


@pytest.mark.parametrize("drift", [0.0, 0.03])
def test_view_equals_full_l2_after_every_message(drift):
    ob = book_hours(2, gap_at=T0 + 20 * 60_000, snap_at=T0 + H + 10 * 60_000, drift=drift)
    ib = R.IntBook()
    rows = []
    for h in sorted(ob):
        d, di = ob[h], to_int(ob[h])
        ib.add_g(di["p"])
        st = R.messages(di)
        for j in range(len(st) - 1):
            i0, i1 = st[j], st[j + 1]
            ib.message(int(di["t"][i0]), bool(di["snap"][i0]), float(di["u"][i0]), float(di["pu"][i0]), di["bid"][i0:i1].tolist(),
                       di["p"][i0:i1].tolist(), di["q"][i0:i1].tolist())
        rows += ib.out
        ib.out = []
    cons = R.ViewReplay(*(np.array(c) for c in zip(*rows)))
    ref = V.RefBook([ob[h] for h in sorted(ob)])
    n = 0
    for h in sorted(ob):
        for T in sorted(set(ob[h]["t"].tolist())) + [h + H]:
            vb, va = R.trim(*cons.apply(T))
            r = l2_view(ref.run(T))
            if r is None:  # one side still empty (the replay start, the restart after the break): no mid, nothing to compare
                continue
            assert (max(vb), min(va), vb, va) == r, T
            n += 1
    assert n > 10_000 and ib.gaps == ref.gaps == [T0 + 20 * 60_000] and ib.snaps == ref.bk.snaps
    assert any(r[1] == 2 and r[0] == T0 + 20 * 60_000 for r in rows)  # the break restarts the book (a reset row)
    if drift:  # the view really moves: levels enter (no leave rows: stale levels stay in the copy, trim() drops them)
        stale = sum(1 for p in cons.b if p < min(vb)) + sum(1 for p in cons.a if p > max(va))
        assert stale > 0


class Stub:
    def __init__(self, ob, tr, missing=()):
        self.sym, self.ob, self.tr, self.missing = "XUSDT", ob, tr, set(missing)
        self.bytes = self.nfiles = 0
        self.n404 = []

    def get(self, h, kind):
        if kind == "orderbook":
            return None if h in self.missing or h not in self.ob else f"ob:{h}"
        if kind == "trades":
            return f"tr:{h}" if h in self.tr else None
        return None

    def drop(self, h, kind):
        pass


@pytest.fixture
def run_segment(tmp_path, monkeypatch):
    def go(ob, tr, setups_, missing=()):
        monkeypatch.setattr(R, "load_book", lambda p: to_int(ob[int(p.split(":")[1])]))
        monkeypatch.setattr(X, "book_prices", lambda p: to_int(ob[int(p.split(":")[1])])["p"])
        monkeypatch.setattr(X, "load_trades", lambda p: (tr[int(p.split(":")[1])], np.zeros(0, np.int64), np.zeros(0, np.int64)))
        monkeypatch.setattr(X, "OUT", str(tmp_path))
        monkeypatch.setattr(X, "RAW", str(tmp_path))
        F = Stub(ob, tr, missing)
        out = []
        with ThreadPoolExecutor(2) as ex:
            for s0, s1, g in X.segments(setups_, merge=not X.NOSNAP):
                out += X.do_segment(F, s0, s1, g, ex)[0]
        return str(tmp_path), out
    return go


def mk_setup(ev, anchor, w1=None):
    w0, w1_ = setups.window(anchor, w1)
    return dict(ev=ev, src="engine", w="t", sym="XUSDT", anchor=anchor, L=1.0, out="win", kind="rt", pnl="1", exit="", w0=w0, w1=w1_,
                day="2025-10-09")


def test_files_reader_equal_l2_with_missing_hour(run_segment):
    ob = book_hours(5, snap_at=T0 + 2 * H + 20 * 60_000, drift=0.02)
    anchor = T0 + H + 50 * 60_000
    root, metas = run_segment(ob, trade_hours(5), [mk_setup("trade", anchor, anchor + 2 * H)], missing={T0 + 3 * H})
    m = metas[0]
    assert m["status"] == "partial" and m["cov"]["ob_missing"] == [X.hname(T0 + 3 * H)] and len(m["files"]) == 3
    w = window.Window(root, m)
    times = list(range(m["w0"], m["w1"], 7_001))
    seg0 = anchor - X.PRE_REPLAY
    ref = l2.Book()
    hh = None
    for (T, vb, va) in w.book_at(times, raw=True):
        for h in range(seg0 // H * H, T + 1, H):
            if hh is not None and h < hh:
                continue
            if h == T0 + 3 * H:
                ref = l2.Book()
                hh = h + H
                continue
            d = ob[h]
            if h == seg0 // H * H:
                d = {k: v[d["t"] >= seg0] for k, v in d.items()}
            ref.run(d, until=T)
            hh = h
        r = l2_view(ref)
        if r is None:
            assert not vb and not va
        else:
            assert (max(vb), min(va), vb, va) == r, T
    tr = w.trades
    assert tr["t"].min() >= m["w0"] and tr["t"].max() <= m["w1"] and abs(tr["p"].mean() - 1.0055) < 0.01
    z = w.old_format(anchor)
    assert len(z["u_t"]) and z["u_t"].min() >= anchor - 60_000 and z["u_t"].max() <= anchor + 60_000


def test_hour_files_starting_before_the_hour(run_segment):
    ob = book_hours(4, drift=0.02, early=3_000)
    anchor = T0 + H + 50 * 60_000
    root, metas = run_segment(ob, trade_hours(4), [mk_setup("trade", anchor, anchor + H)])
    w = window.Window(root, metas[0])
    edges = [T0 + 2 * H + d for d in range(-3_100, 600, 50)]  # the window ends in hour T0 + 2H
    seg0 = w.hours[0]["seg0"]
    ds = []
    for h in sorted(ob):
        d = {k: v[ob[h]["t"] >= seg0] for k, v in ob[h].items()}
        if len(d["t"]):
            ds.append(d)
    ref = V.RefBook(ds)
    for (T, vb, va) in w.book_at(edges, raw=True):
        r = l2_view(ref.run(T))
        assert r is not None and (max(vb), min(va), vb, va) == r, (T - T0, max(vb), r[0], min(va), r[1], len(vb), len(r[2]))


def test_touch_centre_and_overlapping_setups_share_hours(run_segment):
    ob, tr = book_hours(5), trade_hours(5)
    a1 = T0 + 2 * H + 30 * 60_000
    a2 = a1 + 20 * 60_000
    root, metas = run_segment(ob, tr, [mk_setup("touch", a1), mk_setup("trade", a2)])
    m1 = [m for m in metas if m["ev"] == "touch"][0]
    x = tr[T0 + 2 * H]
    sel = (x["t"] >= a1) & (x["t"] < a1 + 60_000)
    assert m1["t"] == int(x["t"][sel][np.argmin(x["p"][sel])])
    assert set(metas[0]["files"]) & set(metas[1]["files"])  # one segment, shared coin-hour files
    assert all(m["status"] == "ok" for m in metas)
    assert m1["n_norm"] > 1_000 and set(window.Window(root, m1).norm) == {"norm1", "norm5", "normsum"}


def test_nosnap_warm_variant(run_segment, monkeypatch):
    """TK-968 968-A: --nosnap drops the provider's snapshot rows (a 2025 hour file has none), every setup is its own segment (warm-up 90 min
    at the anchor, own hour files), and the book equals the reference replay of the same hours with the snapshot rows removed."""
    ob = book_hours(6, snap_at=T0 + 2 * H + 20 * 60_000, drift=0.02)
    a1 = T0 + 2 * H + 30 * 60_000  # the snapshot 10 min before the anchor: stored = exact, warm = a break at the first diff after it
    a2 = a1 + 20 * 60_000
    sets = [mk_setup("trade", a1), mk_setup("trade", a2)]
    root0, m0 = run_segment(ob, trade_hours(6), sets)  # stored (merged): one segment, shared files, the snapshot on
    assert all(m["cov"]["exact"] for m in m0) and set(m0[0]["files"]) & set(m0[1]["files"])
    monkeypatch.setattr(X, "NOSNAP", True)
    root, metas = run_segment(ob, trade_hours(6), sets)
    by = {m["anchor"]: m for m in metas}
    assert len(by) == 2 and not set(by[a1]["files"]) & set(by[a2]["files"]) and all("~" in f for m in metas for f in m["files"])
    for a, m in by.items():
        cv = m["cov"]
        assert cv["nosnap"] and cv["exact"] is False and cv["checkpoints_in_window"] == 0 and cv["replay_start_rel_w0"] == -(X.PRE_REPLAY - 180_000)
        assert cv["snaps_ignored_rel_w0"] == [T0 + 2 * H + 20 * 60_000 - m["w0"]]
        assert len(cv["gaps_segment_rel_w0"]) == 1 and abs(cv["gaps_segment_rel_w0"][0] - cv["snaps_ignored_rel_w0"][0]) <= 1_000
    w = window.Window(root, by[a1])
    seg0 = a1 - X.PRE_REPLAY
    ds = []
    for h in sorted(ob):
        d = {k: v[(ob[h]["t"] >= seg0) & ~ob[h]["snap"]] for k, v in ob[h].items()}
        if len(d["t"]):
            ds.append(d)
    ref = V.RefBook(ds)
    for (T, vb, va) in w.book_at(list(range(by[a1]["w0"], by[a1]["w1"], 9_001)), raw=True):
        r = l2_view(ref.run(T))
        if r is None:
            assert not vb and not va
        else:
            assert (max(vb), min(va), vb, va) == r, T
    assert ref.gaps  # the snapshot's chain did not continue the diffs: the warm replay restarts there, nothing repairs it
    assert not any(c["checkpoints_in_window"] for c in (m["cov"] for m in metas)) and by[a1]["status"] == "partial"  # the break leaves an unverified span


def test_drop_snapshots_counts_messages():
    ob = book_hours(1, snap_at=T0 + 600_000)
    d = to_int(ob[T0])
    n_rows = len(d["t"])
    out, ts = X.drop_snapshots(d)
    assert ts == [T0 + 600_000] and not out["snap"].any() and len(out["t"]) < n_rows and len(out["t"]) == int((~d["snap"]).sum())
    again, none = X.drop_snapshots(out)
    assert none == [] and len(again["t"]) == len(out["t"])


def test_pack_round_trip():
    cols = dict(a=np.array([5, 7, 7, 1_000_000_000_000]), b=np.array([True, False, True]), c=np.array([-3, 2, 40_000]), e=np.zeros(0, np.int64))
    b = pack955.pack(cols, delta=("a", "c"), meta={"x": 1}, level=3)
    meta, out = pack955.unpack(b)
    assert meta == {"x": 1}
    for k, v in cols.items():
        assert np.array_equal(out[k], v), k


def test_pack_encodings_round_trip():
    rng = np.random.default_rng(5)
    n = 5_000
    k = rng.integers(0, 3, n)
    cols = dict(bt=np.sort(rng.integers(10 ** 12, 10 ** 12 + 3_600_000, n)), bk=k, bp=np.where(k == 2, 0, 5_000 + rng.integers(-300, 300, n)),
                bq=rng.integers(0, 70_000, n) * 1_000, tq=np.zeros(0, np.int64), tbm=rng.integers(0, 2, n).astype(bool))
    b = pack955.pack(cols, meta={"g": 7}, level=3, enc=pack955.ENC)
    meta, out = pack955.unpack(b)
    assert meta == {"g": 7} and b[:6] == pack955.MAGIC
    for c, v in cols.items():
        assert np.array_equal(out[c], v), c
    assert len(b) < len(pack955.pack(cols, delta=("bt", "bp"), level=3))


def test_window_rule():
    assert setups.window(1_000_000, None) == (1_000_000 - 180_000, 1_000_000 + 3_600_000)
    assert setups.window(1_000_000, 1_000_000 + 5_000) == (820_000, 4_600_000)
    assert setups.window(1_000_000, 1_000_000 + 7_200_000) == (820_000, 8_200_000)


def test_dom_tick_ignores_rare_off_grid_rows():
    on = np.arange(1000, 3000) * 10_000  # a 1e-4 book (1e-8 units)
    assert X.dom_tick([on]) == 10_000
    assert X.dom_tick([on, [123_450_000]]) == 10_000  # 1 off-grid row of 2 001: the gcd would say 1e-5 (TK-968)
    mixed = np.concatenate([on, np.arange(1000, 1100) * 10_000 + 5_000])  # 5 % of rows on the 5e-5 grid: the tick is 5e-5
    assert X.dom_tick([mixed]) == 5_000
    assert X.dom_tick([]) is None
