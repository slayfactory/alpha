#!/usr/bin/env python3
"""TK-974: the feature map → a load for the Chronicle DB (`python tools/chron.py map import <payload.json>`) + the md table of the card.

  python fmap_db.py <fmap.json (srv fmap.py output)> <map.jsonl (mapping)> <bank.json (chron.py hyp list --era P-42 --json)> <payload.json> <out.md>

Claim (axis 1) = the bank status: работает / кандидат / не ясно / не работает («in work» → не ясно).
Cell (axis 2, В-264: claim × truth) — named rules on the decisive item (the first stored pair / booking of the row), Δ = variant − base per year,
«+» = Δ $ of the year ≥ +NOISE, «−» = ≤ −NOISE, «0» between (NOISE = 30 $ a year ≈ 0,03 pp/month):
  positive claim (работает / кандидат): + in both years → ИП; 0 / − in a year → ЛП («gain only in …»); one year stored → не проверено (missing: the other year);
  negative claim (не работает): no + year → ИО; + in both years → ЛО (reopen); + in one year, − in the other → ИО («no edge in both years»);
     one year stored and + → ЛО (stored numbers contradict the claim), one year stored and not + → не проверено (missing: the other year — old data is no true minus);
  не ясно: не проверено; the missing check named (both years + → a critic / prereg for «кандидат»; no stored pair → an engine pair on K5N / K0N).
  No stored trades → не проверено + the missing check; a TK-972 «transfer» booking is an upper bound (far take): never ИП on its own.
"""
import collections
import json
import sys

NOISE = 30.0
# rows whose stored pair is not the claim itself (named, from the mapping notes and the cards) — the decisive evidence is re-set:
#   "first": the item whose label starts with this text becomes the decisive one; "component": the stored pairs are only a part of the claim → no decisive pair
OVERRIDE = {
    "H-288": ("first", "same model skip on top of K5N", "the claim is «the model replaces the levers»: the decisive pair is the model on top of K5N, not the model vs the weaker K0z base"),
    "H-262": ("component", "", "only the e 0,25 component is stored (that is H-214); the 2025-picked set (R6 skip, young-after-small) is list-level, never an engine cell"),
    "H-301": ("component", "", "only the lot-2 30 % part of the size score is stored (that is H-220); the score itself is list-level"),
    "H-310": ("component", "", "the stored cells are the market-wide liquidation-spike exit, not the coin's own short-liquidation exit the row is about"),
}
YEARS = ("2025", "2026")
LINE_RU = {"1": "стопы", "2": "мелкие минусы", "3": "объём на хороших", "4": "плюсовые сделки"}

# caveats from the cards that change how a reopen reads (the stored numbers alone hide them)
CAVEAT = {
    "H-222": "other book: n_bounce 1 runs only with lz 0 — 25× the trades (9 496 vs 391), dd 700 $ = 140 % of margin (TK-886); not a clean test of «one bounce»",
    "H-292": "a size lever (add-on lot): +$ comes from more volume; the random add-on null was not run; best of 24 variants (TK-953)",
    "H-240": "the +0,1 %/month is the bid trigger xc 1, one of 8 cutters; the delayed return rs 10 s is the second item",
}


def ratio_text(it):
    """skip / filter: $ of winning trades given up per 1 $ of stops + small losses saved; size: share of the size gain paid back on stops + small losses"""
    a = {k: sum(it[y][k] for y in YEARS if it.get(y)) for k in ("st_usd", "sm_usd", "sz_usd", "w_usd")}
    saved, lost = a["st_usd"] + a["sm_usd"], a["sz_usd"] + a["w_usd"]
    if a["sz_usd"] >= NOISE and saved < 0:
        null = " (случайный ×1,5 — 63 %, TK-972)" if "×1,5" in it["label"] else ""
        return "стопы и мелкие забирают %d %% прироста на плюсовых%s" % (round(100 * -saved / max(lost, 1e-9)) if lost > 0 else 100, null)
    if saved >= NOISE and lost < 0:
        return "отдаёт %s $ плюсовых на 1 $ сэкономленных стопов и мелких" % ("%.2f" % (-lost / saved)).replace(".", ",")
    return ""



def sgn(v):
    return 0 if v is None or abs(v) < NOISE else (1 if v > 0 else -1)


def fpct(v):
    return ("%+.2f" % v).replace(".", ",").replace("-", "−")


def cell_of(claim, it, check):
    ys = [y for y in YEARS if it and it.get(y)]
    if not it or not ys:
        miss = "stored engine pair on K5N / K0N (both years)"
        return "не проверено", "no stored trades — missing: " + miss
    s = {y: sgn(it[y]["usd"]) for y in ys}
    txt = "; ".join("%s %s %%/mo (%s $)" % (y, fpct(it[y]["pct"]), ("%+.0f" % it[y]["usd"]).replace("-", "−")) for y in ys)
    crit = (check or {}).get("critic") or ""
    bo = (check or {}).get("best_of") or ""
    extra = (" · critic: %s" % crit[:80] if crit else "") + (" · best of %s" % bo[:40] if bo else "")
    transfer = it.get("kind", "").endswith("transfer")
    if claim in ("работает", "кандидат"):
        if len(ys) < 2:
            return "не проверено", "only %s stored (%s) — missing: the other year%s" % (ys[0], txt, extra)
        if all(v > 0 for v in s.values()) and not transfer:
            return "ИП", "+ in both years: " + txt + extra
        if all(v > 0 for v in s.values()):
            return "не проверено", "+ in both years but a transfer (upper bound): " + txt + " — missing: an engine cell on the line"
        bad = [y for y in ys if s[y] <= 0]
        return "ЛП", "no gain in %s: %s%s" % (", ".join(bad), txt, extra)
    if claim == "не работает":
        if len(ys) < 2:
            if s[ys[0]] > 0:
                return "ЛО", "only %s stored and it is +: %s — the claim contradicts the stored numbers%s" % (ys[0], txt, extra)
            return "не проверено", "only %s stored (%s) — missing: the other year (one year is no true minus)%s" % (ys[0], txt, extra)
        if all(v > 0 for v in s.values()):
            return "ЛО", "+ in both years: %s — reopen%s" % (txt, extra)
        if any(v > 0 for v in s.values()):
            return "ИО", "+ in one year only: %s — no edge in both years%s" % (txt, extra)
        return "ИО", "no + year: " + txt + extra
    if len(ys) == 1:
        lean, need = "only %s stored" % ys[0], "the other year"
    elif all(v > 0 for v in s.values()):
        lean, need = "+ in both years", "a critic + prereg read → «кандидат»"
    elif all(v <= 0 for v in s.values()):
        lean, need = "no + year", "a critic read → «не работает»"
    else:
        lean, need = "+ in one year only (leans no edge)", "a critic read of the minus year"
    return "не проверено", "no claim; numbers: %s (%s) — missing: %s%s" % (lean, txt, need, extra)


def flat(it, y):
    s = it.get(y) if it else None
    if not s:
        return {}
    k = "y" + y[2:] + "_"
    return {k + c: (round(s[c], 4) if isinstance(s[c], float) else s[c]) for c in ("months", "n0", "n1", "st_n", "st_usd", "sm_n", "sm_usd", "sz_usd", "w_n", "w_usd",
                                                                                    "usd", "pct0", "pct", "lift", "weak", "dpp", "gap0", "gap1", "wr0", "wr1") if s.get(c) is not None}


def main():
    fm, mp, bk, out_js, out_md = sys.argv[1:6]
    F = {r["id"]: r for r in json.load(open(fm, encoding="utf-8"))["rows"]}
    M = {}
    for l in open(mp, encoding="utf-8"):
        if l.strip():
            m = json.loads(l)
            M[m["id"]] = m
    bank = {r["id"]: r for r in json.load(open(bk, encoding="utf-8"))}
    rows, main_items = [], []
    for hid in sorted(M, key=lambda x: int(x[2:])):
        b = bank[hid]
        claim = {"in work": "не ясно"}.get(b["status"], b["status"])
        f = F.get(hid) or {"items": []}
        chk = M[hid].get("check") or {}
        items, sig = [], set()
        for it in f["items"]:   # the same stored pair given twice (another run of identical cells) → once
            k = tuple((round(it[y]["usd"], 0), it[y]["n0"]) if it.get(y) else None for y in YEARS)
            if k not in sig:
                sig.add(k)
                items.append(it)
        # the evidence of the row: per year, the first item (decisive first) that has the year — a row whose 2025 and 2026 pairs sit on different runs
        ev = {"kind": items[0]["kind"] if items else ""}
        for y in YEARS:
            src = next((it for it in items if it.get(y)), None)
            if src:
                ev[y] = src[y]
        if not items:
            cell, why = cell_of(claim, None, chk)
            nw = M[hid].get("none_why") or ""
            cn = M[hid].get("card_numbers") or ""
            rows.append(dict(hyp=hid, main=1, item=None, kind="none", claim=claim, cell=cell, cell_check=why, source=None, windows=None,
                             note=(nw + (" · card: " + cn if cn else ""))[:1500] + (" · " + chk.get("other", "") if chk.get("other") else "")))
            main_items.append((hid, b, claim, cell, None))
            continue
        ov = OVERRIDE.get(hid)
        if ov and ov[0] == "first":
            items.sort(key=lambda it: 0 if it["label"].startswith(ov[1]) else 1)
            ev = {"kind": items[0]["kind"], **{y: items[0][y] for y in YEARS if items[0].get(y)}}
        rcell, rwhy = cell_of(claim, ev, chk)
        if ov and ov[0] == "component":
            rcell, rwhy = "не проверено", "the stored pair is a component, not the claim — missing: an engine cell of the claim itself"
        if ov:
            rwhy += " · " + ov[2]
        if hid in CAVEAT:
            rwhy += " · caveat: " + CAVEAT[hid]
        elif rcell in ("ЛП", "ЛО") and chk.get("other"):
            rwhy += " · caveat: " + chk["other"][:220]
        for i, it in enumerate(items):
            cell, why = (rcell, rwhy) if i == 0 else cell_of(claim, it, chk)
            r = dict(hyp=hid, main=1 if i == 0 else 0, item=it["label"], kind=it["kind"], claim=claim, cell=cell, cell_check=why, source=it["source"],
                     windows=it.get("windows"), paid_gain=it["paid"]["gain"], paid_pay=it["paid"]["pay"], paid=it["paid"]["text"], sep=it["sep"],
                     note="; ".join(x for x in ((it.get("params_diff") or ""), ("missing windows: " + it["missing"]) if it.get("missing") else "", chk.get("other", "") if i == 0 else "") if x)[:1500])
            for y in YEARS:
                r.update(flat(it, y))
            rows.append(r)
            if i == 0:   # a component pair is another row's lever: kept on the page, not counted in the conclusions
                main_items.append((hid, b, claim, cell, None if (ov and ov[0] == "component") else it))
    # row-level cell = the decisive item's cell; conclusions over decisive items
    concl = []
    pair_cnt, atom_cnt = collections.Counter(), collections.Counter()
    pair_ex, atom_ex = collections.defaultdict(list), collections.defaultdict(list)
    free, same = [], []
    for hid, b, claim, cell, it in main_items:
        if not it:
            continue
        g, p = it["paid"]["gain"], it["paid"]["pay"]
        if g or p:
            pair_cnt[(g, p)] += 1
            pair_ex[(g, p)].append(hid)
            for x in g:
                for y in p:
                    atom_cnt[(x, y)] += 1
                    atom_ex[(x, y)].append(hid)
        ys = [y for y in YEARS if it.get(y)]
        if g and not p and all(sgn(it[y]["usd"]) > 0 for y in ys):
            free.append((hid, b["title"], it["label"], " · ".join("%s %s" % (y, fpct(it[y]["pct"])) for y in ys)))
        if it["sep"] == "одинаково":
            rt = ratio_text(it)
            same.append((hid, b["title"], it["label"], it["paid"]["text"] + ("; " + rt if rt else ""), " · ".join("%s %s" % (y, fpct(it[y]["pct"])) for y in ys)))
    words = lambda ks: " + ".join(LINE_RU[k] for k in ks) or "ничего"
    n_items = sum(1 for x in main_items if x[4])
    for (x, y), n in atom_cnt.most_common(6):
        concl.append(dict(kind="gain→payment", text="«+%s» оплачено «−%s»: %d из %d признаков с сохранёнными сделками (%s)" % (LINE_RU[x], LINE_RU[y], n, n_items, ", ".join(atom_ex[(x, y)][:8])),
                          refs=" ".join(atom_ex[(x, y)])))
    for (g, p), n in pair_cnt.most_common(4):
        concl.append(dict(kind="gain→payment", text="целиком: «+%s → −%s» — %d (%s)" % (words(g), words(p), n, ", ".join(pair_ex[(g, p)][:8])), refs=" ".join(pair_ex[(g, p)])))
    for hid, t, lab, pct in free or []:
        concl.append(dict(kind="pays nothing", text="%s %s — %s: ни одна линия не хуже чем на 30 $ за год, нетто %s %%/мес" % (hid, t[:70], lab[:60], pct), refs=hid))
    if not free:
        concl.append(dict(kind="pays nothing", text="нет: каждый ход с выигрышем ≥ 30 $/год на одной линии платит ≥ 30 $/год на другой", refs=""))
    for hid, t, lab, pd, pct in same:
        concl.append(dict(kind="same both years", text="%s %s — %s: %s; нетто %s %%/мес" % (hid, t[:70], lab[:60], pd, pct), refs=hid))
    for hid, b, claim, cell, it in main_items:
        if cell in ("ЛП", "ЛО"):
            r = next(x for x in rows if x["hyp"] == hid and x["main"])
            concl.append(dict(kind="reopen", text="%s %s — %s (заявка «%s»): %s" % (hid, cell, b["title"][:70], claim, r["cell_check"][:200]), refs=hid))
    cells = collections.Counter(x[3] for x in main_items)
    concl.append(dict(kind="note", text="признаков %d: с сохранёнными сделками %d, без них %d; клетки: %s" % (
        len(main_items), n_items, len(main_items) - n_items, " · ".join("%s %d" % (k, cells[k]) for k in ("ИП", "ЛП", "ИО", "ЛО", "не проверено") if cells[k])), refs=""))
    payload = dict(note="TK-974 feature map: %d bank rows, %d with stored trades" % (len(main_items), n_items),
                   src="tools/p42/tk974/fmap.py + fmap_db.py; srv /data/tk974/", rows=rows, concl=concl)
    json.dump(payload, open(out_js, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    W = ["| row | claim | cell | item | 2025 Δ %/mo · 1 · 2 · 3 · 4 | 2026 Δ %/mo · 1 · 2 · 3 · 4 | paid | both years |", "|---|---|---|---|---|---|---|---|"]

    def yv(r, y):
        k = "y" + y[2:] + "_"
        if r.get(k + "months") is None:
            return "—"
        return "%s · %+d/%+.0f · %+d/%+.0f · %+.0f · %+d/%+.0f" % (fpct(r[k + "pct"]), r[k + "st_n"], r[k + "st_usd"], r[k + "sm_n"], r[k + "sm_usd"], r.get(k + "sz_usd", 0),
                                                                    r[k + "w_n"], r[k + "w_usd"])
    for r in rows:
        W.append("| %s%s | %s | %s | %s | %s | %s | %s | %s |" % (r["hyp"], "" if r["main"] else " (extra)", r["claim"], r["cell"], (r["item"] or "— no stored trades"),
                                                                yv(r, "2025"), yv(r, "2026"), r.get("paid") or "—", r.get("sep") or "—"))
    W += ["", "## Conclusions", ""] + ["- [%s] %s" % (c["kind"], c["text"]) for c in concl]
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("rows %d (bank rows %d), with stored trades %d; cells %s" % (len(rows), len(main_items), n_items, dict(cells)))


if __name__ == "__main__":
    main()
