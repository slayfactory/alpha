#!/usr/bin/env python3
"""TK-974: the feature map → a load for the Chronicle DB (`python tools/chron.py map import <payload.json>`) + the md table of the card.

  python fmap_db.py <fmap.json (srv fmap.py output)> <map.jsonl (mapping)> <bank.json (chron.py hyp list --era P-42 --json)> <payload.json> <out.md>

Load 2 (Fable critic FIX, docs/research/reviews/tk974-fable-2026-12-09.md, F1–F10). The cell comes from the SOURCE verdict first, never from the sign of Δ $:
  1. a named per-row source (SRC below: the critic's findings, each against its own Chronicle entry);
  2. the bank field fable_reval (TK-968 part 2, two-axis re-read): FALSE+ → ЛП, true+ → ИП, true− → ИО; «не ясно» (old data / one year / blind),
     «мало сделок» → не проверено with the missing check named;
  3. no two-axis verdict: the bank status as the claim, read against the stored trades with the F6 rule — a «+» needs, in BOTH years, Δ $ ≥ 30 $,
     affected trades ≥ 20 (else «мало сделок»), more months + than − and Σ without the best month > 0.
Axis 1 (claim) = the claim that was tested: a refuted positive claim stays «работает» / «кандидат» (ЛП), not the lowered bank status (F4).
The stored numbers are a flag «числа расходятся с вердиктом» when they disagree (F5). All owner-page texts are Russian (F10).
"""
import collections
import json
import re
import sys

NOISE = 30.0
MIN_AFF = 20
YEARS = ("2025", "2026")
LINE_RU = {"1": "стопы", "2": "мелкие минусы", "3": "$ на тех же плюсовых", "4": "плюсовые сделки"}

# Fable 09.12 two-axis re-read (bank fable_reval), family → plain Russian reason (the bank text is English)
FAM = {
    "A1": "оба года, обе линии затрат, 90 задержек — измерено",
    "A2": "более тесный стоп 2,0 / 1,5 %: каждое срабатывание — стоп",
    "A3": "слепо: ключ действует после тейка 1, ни один стоповый лот не взял тейк; безубыток после +X пунктов до тейка 1 не проверялся",
    "A4": "только 2026 на старых данных; 2025 (год стопов) не прочитан",
    "A5": "3 базы, 2 года: следующая сделка после стопа — стоп 0 из 64, 1 из 37",
    "A6": "мало данных: в 2026 почти нет молодых монет",
    "A7": "короткий список по прошлой Σ — истинно отрицательно; другие списки не проверены",
    "A8": "не проходит 2025 (−341 $)",
    "A9": "семья ленты, оба года",
    "A10": "слепо: разрывы в несколько % не образуются (кластеры в 0,2 %)",
    "A11": "реальная книга L2, все 50 стопов просмотрены",
    "A12": "36 из 36 не проходят; выход = обычный ценовой выход",
    "A13": "истинно отрицательно на 2026, 2025 не прочитан — один год",
    "A14": "мало сделок (8 / 5)",
    "A15": "не проходит 2026",
    "A16": "проходит своё правило в оба года на обеих базах (+7…+70 $), закрыт только по числу стопов",
    "A17": "спот: тиковый ряд не запускался (спот-тики до 28.06.2025 удалены) / переворачивается",
    "A18": "0 из 48 / 0 из 96 / 0 из 48, причинные нули, оба года",
    "A19": "проверенные резаки мелких минусов: мелкие минусы падают, плюсовые падают сильнее",
    "A20": "≈ +1 000 $ в год на обеих базах, но +301 стоп и просадка ×2–4 в 2026, не прочитан по счётчикам владельца",
    "A21": "старая вселенная h775 / старый движок, один период — старые данные",
    "B1": "2025 вне выборки: 8 из 62 стопов на 8,5 % сделок; обе половины 2026",
    "B2": "истинно положительно по деньгам (+758 $ [+31; +1 442]), не по стопам — убирает тонкие плюсовые",
    "B3": "найден на 2026 после ≈ 376 ячеек; в 2025 стопы не обогащает, −397,6 $; вместе −107,5 $",
    "B4": "срез стопов подтверждён (плато 0,22–0,28, оба года); $ = ноябрь 2025 → $ не ясно",
    "B5": "только 2026: в 2025 сверх случайного ×1,5 P 0,19–0,44, авг–дек 2025 Δ −35 / −45 $",
    "B6": "выше случайного ×1,5 в оба года на обеих базах, но K5N 2026 — 19 сделок, держится на 2",
    "B7": "R30 обогащает стопы 2025 (19 против 14,1 ожидаемых)",
    "B8": "только 2026: в 2025 обогащения нет, ΔΣ −480 / −300 $",
    "B9": "×1,5-часть 2025 Δ −23 $ (P 0,80), авг–дек −35 $; по затратам открыт",
    "B10": "переворачивается в 2025",
    "B11": "3 + 1 и 4 стопа — случай",
    "B12": "лучшая из 15 226 комбинаций, на книге до исправления тиков D9, не пересчитан",
    "B13": "честная скользящая проверка −20 $",
    "B14": "×1,5 на низком P(стоп) модели парковки — ложно положительно (измерено)",
    "B15": "84 меры × 2 действия, ни одна не лучше случайного по всему поиску",
}

# named per-row sources (critic F1–F3, F7; each against its own Chronicle entry): hid → (cell, claim tested, scope, Russian source text)
SRC = {
    "H-214": ("ИП", "кандидат", "только линия 1 (стопы); нетто $ — не проверено",
              "L-843: срез стопов подтверждён (плато e 0,22–0,28, оба года) — истинно положительно по линии 1; нетто $ 2025 = ноябрь (+312 $, без ноября −16 $; "
              "месяцы 5 + / 7 −), перехай не изменился → $ не ясно; линия 2 хуже (+15 / +4 мелких минуса)"),
    "H-306": ("не проверено", "кандидат", "мало сделок",
              "L-859: «не ясно, мало сделок» — 2026 затронуто 14–19 сделок, K5N 2026 держится на 2; 2026 +61 $ = июль +38 и март +18, 8 из 11 месяцев 0. "
              "Нужно: вперёд до 20 затронутых сделок (≈ 12 месяцев на K5N), прогон не поможет"),
    "H-240": ("ИО", "не работает", "",
              "L-844: оба варианта растят линию мелких минусов (xc 1: +5 · −87 $ и +11 · −137 $), месяцы 5 + / 6 − в оба года; та же семья «дать подышать», "
              "что задержанный возврат rs 10 с (владелец 08.12 отклонил). Не проверены (новые ячейки): e2 0, w2 70 %, выход лота 2 на 5 / 15 пунктов"),
    "H-292": ("ИО", "не работает", "",
              "L-832: против той же маржи (вся база ×1,5) 2026 −152…−117 $, безусловная доливка −345 $ → прироста сверх объёма нет; причинное правило — "
              "истинно отрицательно. +$ здесь = маржа 750 $ против 500 $. Открыто по источнику: лот 2 у срабатывания (m0) — нужен покрытый прогон"),
    "H-222": ("не проверено", "не работает", "",
              "L-722 / L-739: «не ясно» — другая книга: один отскок работает только без lz, 9 384 сделки против 391, просадка 700–918 $, худшая сделка "
              "−72,6 % маржи; %/мес не сопоставим с базой. Нужно: изменение движка (один отскок при включённом lz) + прогон. Статус банка «не работает» "
              "завышает источник — координатору: «не ясно»"),
    "H-288": ("ИО", "не работает", "",
              "L-849: K0z + модель хуже K5N по всем ключевым метрикам — решающее сравнение. Модель поверх K5N — 7 и 5 затронутых сделок, «не ясно, мало сделок»"),
    "H-293": ("ИО", "не работает", "",
              "L-855 / L-856: пропуск по модели «стоп близко» на K5N — нетто минус в оба года (критик: ИО подтверждено). ×1,5 на низком P(стоп) той же "
              "модели — ложно положительно (Fable B14), не сохранён ячейкой"),
    "H-209": (None, None, "", "Fable A2: истинно отрицательно — только для более тесных стопов 2,0 / 1,5 %; сам стоп 2,5 % против 4 % — по сохранённым сделкам ниже"),
    "H-258": ("не проверено", "не ясно", "",
              "Fable A7 / B15: короткий список по прошлой Σ — истинно отрицательно; остальные списки и ×1,5 по характеру монеты — не проверены"),
}
# extra items whose own cell differs from the row's (critic F3)
EXTRA_CELL = {("H-292", "add-on lot at w2 fire, as first written"): ("ЛП", "заглядывание вперёд по покрытию — ложно положительно, исправлено L-832")}
POS_CLAIM = {"H-212": "работает"}   # refuted positive claims: what was claimed when tested (H-212 was in the base)
NO_PCT = {"H-222"}                   # another book — %/month is not comparable (critic F3)
DECISIVE = {"H-288": "trade-outcome model"}   # the decisive stored item (label prefix); the rest are extras
COMPONENT = {
    "H-262": "сохранена только составляющая e 0,25 (это H-214); набор, подобранный на 2025, — уровень списка, не ячейка движка",
    "H-301": "сохранена только доля лота 2 30 % (это H-220); сам счёт размера — уровень списка",
    "H-310": "сохранён выход по всплеску ликвидаций всего рынка, не по ликвидациям шортов самой монеты",
}

NO_TRADE = (   # F10: no-trade rows grouped by why, with the missing check in plain words
    (r"base itself", "это сама база (правила R2), не рычаг — вычитать нечего"),
    (r"static|tape replay|tape features|range-ratio", "статичный прогон по ленте, ячейки движка нет — нужно: пара ячеек движка на K5N, оба года"),
    (r"In work|never run|nothing to run|separation test", "как правило не запускался — нужно: прогон"),
    (r"list-level|Not engine-bookable|trade list|derived on base trades|flag",
     "флаг на списке сделок, не ячейка движка — нужно: флаг на сохранённых сделках K5N + e по месяцам (как рычаги ×1,5)"),
    (r"TK-85[0-5]|TK-856|h775|R2 era|old|pre-|before", "старый движок / старая вселенная (до сохранения сделок) — нужно: пара ячеек движка на K5N, оба года"),
)


def no_trade_group(why):
    for pat, ru in NO_TRADE:
        if re.search(pat, why or "", re.I):
            return ru
    return "нет сохранённых сделок — нужно: пара ячеек движка на K5N, оба года"


def fable_cell(fr):
    """bank fable_reval → (cell, Russian text) or (None, '')"""
    if not fr:
        return None, ""
    fams = [f for f in re.findall(r"\b([AB]\d+)\b", fr.split(")", 1)[-1]) if f in FAM]
    why = "; ".join(dict.fromkeys(FAM[f] for f in fams)) or "см. банк"
    body = fr.split(")", 1)[-1]
    if re.search(r"FALSE\s*\+", body):
        return "ЛП", "Fable 09.12: ложно положительно — " + why
    if re.search(r"не ясно|мало сделок|blind|не проверено", body) and not re.search(r"true\s*[−-]\s*;", body):
        if re.search(r"true\s*\+", body):
            return None, ""
        return "не проверено", "Fable 09.12: не ясно — " + why
    if re.search(r"true\s*\+", body):
        return "ИП", "Fable 09.12: истинно положительно — " + why
    if re.search(r"true\s*[−-]", body):
        return "ИО", "Fable 09.12: истинно отрицательно — " + why
    return None, ""


def sgn(v):
    return 0 if v is None or abs(v) < NOISE else (1 if v > 0 else -1)


def num(v, d=0):
    return "—" if v is None else ("%+.*f" % (d, v)).replace(".", ",").replace("-", "−")


def robust(s):
    """F6: a year counts as «+» only with Δ ≥ 30 $, ≥ 20 affected trades, more months + than −, Σ without the best month > 0"""
    if not s:
        return None
    if sgn(s["usd"]) <= 0:
        return "−" if sgn(s["usd"]) < 0 else "0"
    if s["aff"] < MIN_AFF:
        return "мало"
    if s["mpos"] <= s["mneg"] or s["xbest"] <= 0:
        return "месяц"
    return "+"


def facts(ev):
    """the F6 facts per year in Russian"""
    out = []
    for y in YEARS:
        s = ev.get(y)
        if not s:
            continue
        xs = "" if s.get("xs_usd") is None else ", сверх случайного %s $" % num(s["xs_usd"])
        out.append("%s: Δ %s $, затронуто %d сд., месяцы + / − %d / %d, без лучшего месяца %s $%s" % (
            y, num(s["usd"]), s["aff"], s["mpos"], s["mneg"], num(s["xbest"]), xs))
    return "; ".join(out)


def numeric_cell(claim, ev):
    """rule 3 (no two-axis verdict): the bank status read against the stored trades with the F6 rule"""
    ys = [y for y in YEARS if ev.get(y)]
    r = {y: robust(ev[y]) for y in ys}
    if claim in ("работает", "кандидат"):
        if len(ys) < 2:
            return "не проверено", "один год (%s) — нужен второй год" % ys[0]
        if all(v == "+" for v in r.values()):
            return "ИП", "+ в оба года по правилу (Δ ≥ 30 $, ≥ 20 затронутых сделок, месяцев + больше, без лучшего месяца > 0)"
        if any(v in ("−", "0") for v in r.values()):
            return "ЛП", "нет прироста в %s" % ", ".join(y for y in ys if r[y] in ("−", "0"))
        if any(v == "мало" for v in r.values()):
            return "не проверено", "мало сделок (< 20 затронутых в году)"
        return "не проверено", "прирост держится на одном месяце / месяцы делятся"
    if claim == "не работает":
        if len(ys) == 2 and all(v == "+" for v in r.values()):
            return "ЛО", "числа против заявки: + в оба года по правилу — переоткрыть"
        if len(ys) < 2 and r[ys[0]] == "+":
            return "не проверено", "один год (%s) и он + — нужен второй год" % ys[0]
        if len(ys) < 2:
            return "не проверено", "один год (%s) — старые данные не истинный минус" % ys[0]
        return "ИО", "нет + в оба года по правилу"
    lean = "+ в оба года по правилу" if len(ys) == 2 and all(v == "+" for v in r.values()) else "нет + в оба года по правилу" if len(ys) == 2 else "один год"
    return "не проверено", "без заявки; числа: %s — нужно: чтение критиком" % lean


def disagree(cell, ev):
    """F5: the stored numbers as a flag against the source verdict"""
    ys = [y for y in YEARS if ev.get(y)]
    r = [robust(ev[y]) for y in ys]
    if cell in ("ИО", "ЛП") and len(ys) == 2 and all(v == "+" for v in r):
        return "числа расходятся с вердиктом: сохранённые сделки + в оба года по правилу"
    if cell == "ИП" and any(v in ("−", "0") for v in r):
        return "числа расходятся с вердиктом: нет прироста в одном из лет"
    return ""


def base_of(it):
    lab = it["label"] + " " + it.get("source", "")
    m = re.search(r"on (K0z|K5N|K0N|K0|K5|K1|old K0|old f190 base|old b25 base|old base b25|c5n|c0)\b( \+ e 0,25)?", lab)
    if m:
        b = {"c5n": "K5N", "c0": "K0", "old f190 base": "f190 (старая)", "old b25 base": "b25 (старая)", "old base b25": "b25 (старая)", "old K0": "K0 (старая)"}.get(m.group(1), m.group(1))
        return b + (" + e" if m.group(2) else "")
    for k, v in (("k5n_e25", "K5N + e"), ("x_e25_cn", "K0N + e"), ("/c5n", "K5N"), ("/cn", "K0N"), ("/c0", "K0"), ("/c5", "K5")):
        if k in lab:
            return v
    return "—"


L3_SIZE = ("×1,5", "add-on", "lot-2", "lot 2", "w2 30", "share")


def l3_of(it):
    return "объём" if any(w in it["label"] for w in L3_SIZE) or it["kind"].startswith("TK-972") else "выход / вход"


def flat(it, y, no_pct=False):
    s = it.get(y) if it else None
    if not s:
        return {}
    k = "y" + y[2:] + "_"
    out = {}
    for c in ("months", "n0", "n1", "st_n", "st_usd", "sm_n", "sm_usd", "sz_usd", "w_n", "w_usd", "usd", "pct0", "pct", "lift", "weak", "dpp", "gap0", "gap1",
              "wr0", "wr1", "aff", "mpos", "mneg", "xbest", "best_mo", "null_usd", "xs_usd", "price", "price0"):
        v = s.get(c)
        if v is None or (no_pct and c in ("pct", "pct0", "dpp", "lift", "weak")):
            continue
        out[k + c] = round(v, 4) if isinstance(v, float) else v
    if s.get("price_kind") != "skip" and it.get("null_kind") is None:
        out.pop(k + "price0", None)    # random ×1,5 payback is no reference for an exit / entry lever
    return out


def month_rows(it):
    out = []
    for mo, m in sorted((it.get("months") or {}).items()):
        if not m.get("n0") and not m.get("n1"):
            continue
        out.append({k: (round(v, 3) if isinstance(v, float) else v) for k, v in dict(m, mo=mo).items()
                    if k in ("mo", "aff", "n0", "n1", "b_usd", "v_usd", "st_n", "st_usd", "sm_n", "sm_usd", "sz_usd", "w_n", "w_usd", "usd", "wr0", "wr1") and v is not None})
    return out


def main():
    fm, mp, bk, out_js, out_md = sys.argv[1:6]
    F = {r["id"]: r for r in json.load(open(fm, encoding="utf-8"))["rows"]}
    M = {}
    for line in open(mp, encoding="utf-8"):
        if line.strip():
            m = json.loads(line)
            M[m["id"]] = m
    bank = {r["id"]: r for r in json.load(open(bk, encoding="utf-8"))}
    rows, main_items = [], []
    for hid in sorted(M, key=lambda x: int(x[2:])):
        b = bank[hid]
        status = {"in work": "не ясно"}.get(b["status"], b["status"])
        f = F.get(hid) or {"items": []}
        items, sig = [], set()
        for it in f["items"]:   # the same stored pair given twice (another run of identical cells) → once
            k = tuple((round(it[y]["usd"], 0), it[y]["n0"]) if it.get(y) else None for y in YEARS)
            if k not in sig:
                sig.add(k)
                items.append(it)
        if hid in DECISIVE:
            items.sort(key=lambda it: 0 if it["label"].startswith(DECISIVE[hid]) else 1)
        ev, ev_base = {}, {}
        for y in YEARS:   # the evidence per year: the first item (decisive first) that has the year
            src = next((it for it in items if it.get(y)), None)
            if src:
                ev[y], ev_base[y] = src[y], base_of(src)
        # the cell: named source → bank two-axis verdict → numbers by the F6 rule
        scell, sclaim, scope, stext = SRC.get(hid, (None, None, "", ""))
        fcell, ftext = (None, "") if hid in SRC and not scell else fable_cell(b.get("fable_reval"))   # SRC with no cell: the bank re-read is about another variant
        if scell:
            cell, claim, why, src_v = scell, sclaim, stext, "источник"
        elif fcell:
            cell, why, src_v = fcell, ftext, "Fable 09.12"
            claim = {"ЛП": POS_CLAIM.get(hid, "кандидат"), "ИП": status if status in ("работает", "кандидат") else "работает", "ИО": "не работает"}.get(fcell, status)
            if stext:
                why += " · " + stext
        elif hid in COMPONENT:
            cell, claim, why, src_v = "не проверено", status, "сохранённая пара — только часть заявки: " + COMPONENT[hid] + " — нужно: ячейка самой заявки", "часть"
        elif ev:
            claim = status
            cell, why = numeric_cell(status, ev)
            why = "банк «%s», по сохранённым сделкам: %s" % (status, why) + (" · " + stext if stext else "")
            src_v = "числа"
        else:
            claim = status
            cell, why, src_v = "не проверено", no_trade_group(M[hid].get("none_why")), "нет сделок"
        if ev:
            fl = disagree(cell, ev) if src_v != "числа" else ""
            why += " · " + facts(ev) + (" · " + fl if fl else "")
        if len(set(ev_base.values())) > 1:
            why += " · годы из разных пар: %s (F7)" % " / ".join("%s %s" % (y, ev_base[y]) for y in YEARS if y in ev_base)
        if claim != status:
            why += " · в банке сейчас «%s»" % b["status"]
        if not items:
            nw, cn = M[hid].get("none_why") or "", M[hid].get("card_numbers") or ""
            rows.append(dict(hyp=hid, main=1, item=None, kind="none", claim=claim, cell=cell, cell_check=why, src_verdict=src_v, cell_scope=scope,
                             source=(nw + (" · card: " + cn if cn else ""))[:1500], windows=None, note=no_trade_group(nw)))
            main_items.append((hid, b, claim, cell, None))
            continue
        for i, it in enumerate(items):
            c, w = cell, why
            own = [v for (h, pre), v in EXTRA_CELL.items() if h == hid and it["label"].startswith(pre)]
            if own:
                c, w = own[0]
            elif i > 0:
                w = "клетка строки (решающая пара выше)" + (" · " + disagree(c, it) if disagree(c, it) else "")
            r = dict(hyp=hid, main=1 if i == 0 else 0, item=it["label"], kind=it["kind"], claim=claim, cell=c, cell_check=w, source=it["source"],
                     windows=it.get("windows"), paid_gain=it["paid"]["gain"], paid_pay=it["paid"]["pay"], paid=it["paid"]["text"], sep=it["sep"],
                     base=base_of(it), src_verdict=src_v if i == 0 else "строка", cell_scope=scope if i == 0 else "", l3=l3_of(it), null_kind=it.get("null_kind"),
                     price_kind=next((it[y].get("price_kind") for y in YEARS if it.get(y) and it[y].get("price_kind")), None),
                     note="; ".join(x for x in ((it.get("params_diff") or ""), ("missing windows: " + it["missing"]) if it.get("missing") else "") if x)[:1500],
                     months=month_rows(it))
            for y in YEARS:
                r.update(flat(it, y, hid in NO_PCT))
            rows.append(r)
            if i == 0:
                main_items.append((hid, b, claim, cell, None if hid in COMPONENT else it))
    concl = conclusions(rows, main_items)
    cells = collections.Counter(x[3] for x in main_items)
    n_items = sum(1 for x in main_items if x[4])
    concl.append(dict(kind="note", text="признаков %d: с сохранёнными сделками %d, без них %d; клетки (сначала вердикт источника, числа — флаг): %s" % (
        len(main_items), n_items, len(main_items) - n_items, " · ".join("%s %d" % (k, cells[k]) for k in ("ИП", "ЛП", "ИО", "ЛО", "не проверено") if cells[k])), refs=""))
    payload = dict(note="TK-974 load 2 (Fable critic FIX): %d bank rows, %d with stored trades, months per item" % (len(main_items), n_items),
                   src="tools/p42/tk974/fmap.py + fmap_db.py; srv /data/tk974/", rows=rows, concl=concl)
    json.dump(payload, open(out_js, "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
    write_md(rows, concl, out_md)
    print("rows %d (bank rows %d), with stored trades %d; cells %s" % (len(rows), len(main_items), n_items, dict(cells)))


def conclusions(rows, main_items):
    """F8: gain → payment with the price vs a random skip / ×1,5 of the same count; excess over the null in both years; pays nothing (with n);
    the far take with its cost; the full 4 × 4 table is drawn by the site from the rows."""
    concl = []
    T = [(hid, b, it) for hid, b, claim, cell, it in main_items if it]
    n = len(T)
    atom, ex = collections.Counter(), collections.defaultdict(list)
    for hid, b, it in T:
        for x in it["paid"]["gain"]:
            for y in it["paid"]["pay"]:
                atom[(x, y)] += 1
                ex[(x, y)].append(hid)
    for (x, y), k in atom.most_common(5):
        concl.append(dict(kind="gain→payment", text="«+%s» оплачено «−%s»: %d из %d (%s)" % (LINE_RU[x], LINE_RU[y], k, n, ", ".join(ex[(x, y)][:10])),
                          refs=" ".join(ex[(x, y)])))
    # the price of a skip vs a random skip of the same number (= the base profit factor), per year
    cheap, dear = [], []
    for hid, b, it in T:
        ys = [y for y in YEARS if it.get(y)]
        if not ys or it.get("null_kind") not in ("skip", "flag") or any(it[y].get("price_kind") != "skip" or it[y].get("price0") is None for y in ys):
            continue
        txt = "%s %s: %s" % (hid, it["label"][:50], " · ".join("%s отдаёт %s $ плюсовых на 1 $ (случайный пропуск %s)" % (
            y, ("%.2f" % it[y]["price"]).replace(".", ","), ("%.2f" % it[y]["price0"]).replace(".", ",")) for y in ys))
        (cheap if all(it[y]["price"] < it[y]["price0"] for y in ys) and len(ys) == 2 else dear).append((hid, txt))
    concl.append(dict(kind="gain→payment", text="«+стопы → −плюсовые» — арифметика любого пропуска; цена против случайного пропуска того же числа сделок "
                      "(= профит-фактор базы): дешевле случайного в оба года — %d: %s; не дешевле — %d" % (
                          len(cheap), ", ".join(h for h, _ in cheap) or "нет", len(dear)), refs=" ".join(h for h, _ in cheap)))
    for hid, txt in cheap:
        concl.append(dict(kind="gain→payment", text=txt, refs=hid))
    # excess over the random null of the same affected count, both years (replaces «same in both years», which every ×1,5 / skip meets by construction)
    up = []
    for hid, b, it in T:
        if it["sep"] == "выше случайного в оба года":
            cell = next(r["cell"] for r in rows if r["hyp"] == hid and r["main"])
            up.append((hid, "%s %s — %s: сверх случайного %s; затронуто %s; клетка %s" % (
                hid, b["title"][:60], it["label"][:50], " · ".join("%s %s $" % (y, num(it[y]["xs_usd"])) for y in YEARS),
                " / ".join(str(it[y]["aff"]) for y in YEARS), cell)))
    for hid, txt in up:
        concl.append(dict(kind="same both years", text=txt, refs=hid))
    if not up:
        concl.append(dict(kind="same both years", text="нет признака выше случайного в оба года", refs=""))
    # pays nothing: no line worse by ≥ 30 $ a year — with the affected count
    for hid, b, it in T:
        g, p = it["paid"]["gain"], it["paid"]["pay"]
        ys = [y for y in YEARS if it.get(y)]
        if g and not p and all(sgn(it[y]["usd"]) > 0 for y in ys):
            few = any(it[y]["aff"] < MIN_AFF for y in ys)
            concl.append(dict(kind="pays nothing", text="%s %s — %s: ни одна линия не хуже 30 $ за год; %s; затронуто %s%s" % (
                hid, b["title"][:60], it["label"][:50], " · ".join("%s %s $" % (y, num(it[y]["usd"])) for y in ys), " / ".join(str(it[y]["aff"]) for y in ys),
                " — мало сделок" if few else "") + ("" if len(ys) == 2 else " — один год"), refs=hid))
    # weak months: the far take with its cost; H-222 named as not comparable
    for hid, b, it in T:
        ys = [y for y in YEARS if it.get(y)]
        if hid == "H-232":
            c = " · ".join("%s: слабых месяцев поднято %d из %d; стопов %s (%s $), WR %d → %d %%, перехай %d → %d дн., месяцев хуже %d" % (
                y, it[y]["lift"], it[y]["weak"], num(it[y]["st_n"]), num(it[y]["st_usd"]), round(it[y]["wr0"]), round(it[y]["wr1"]), it[y]["gap0"], it[y]["gap1"],
                it[y]["mneg"]) for y in ys)
            concl.append(dict(kind="note", text="Слабые месяцы (< 3 %%/мес) поднимает только дальний тейк — и платит стопами: %s; просадка ×1,8–4,3 в 2026, "
                              "0 из 34 средств от просадки не прошли (банк)" % c, refs=hid))
    concl.append(dict(kind="note", text="H-222 (один отскок) поднимает 9 из 11 слабых месяцев, но это другая книга (в 25 раз больше сделок, просадка до 918 $) — "
                      "не сравнимо, в выводы не входит", refs="H-222"))
    for hid, b, claim, cell, it in main_items:
        if cell in ("ЛП", "ЛО"):
            r = next(x for x in rows if x["hyp"] == hid and x["main"])
            src = re.split(r" · (?=2025: Δ|2026: Δ)", r["cell_check"])[0]   # the source verdict only; the numbers are in the row
            concl.append(dict(kind="reopen", text="%s %s — %s (заявка «%s»): %s" % (hid, cell, b["title"][:70], claim, src), refs=hid))
    return concl


def write_md(rows, concl, out_md):
    W = ["| row | claim | cell | scope | source | base | item | 2025: Δ $ · aff · months +/− · w/o best · over random | 2026: same | 1 · 2 · 3 · 4 (2025 / 2026) | paid | vs random |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|"]

    def yv(r, y):
        k = "y" + y[2:] + "_"
        if r.get(k + "months") is None:
            return "—"
        return "%s · %s · %s/%s · %s · %s" % (num(r[k + "usd"]), r.get(k + "aff"), r.get(k + "mpos"), r.get(k + "mneg"), num(r.get(k + "xbest")), num(r.get(k + "xs_usd")))

    def ln(r):
        return " / ".join("%+d·%s %+d·%s %s %+d·%s" % (r[k + "st_n"], num(r[k + "st_usd"]), r[k + "sm_n"], num(r[k + "sm_usd"]), num(r.get(k + "sz_usd")), r[k + "w_n"],
                                                       num(r[k + "w_usd"])) for k in ("y25_", "y26_") if r.get(k + "months") is not None) or "—"
    for r in rows:
        W.append("| %s%s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (
            r["hyp"], "" if r["main"] else " (extra)", r["claim"], r["cell"], r.get("cell_scope") or "", r.get("src_verdict") or "", r.get("base") or "—",
            r["item"] or "— нет сохранённых сделок", yv(r, "2025"), yv(r, "2026"), ln(r), r.get("paid") or "—", r.get("sep") or "—"))
    W += ["", "## Cell checks (main rows)", ""] + ["- %s %s: %s" % (r["hyp"], r["cell"], r["cell_check"]) for r in rows if r["main"]]
    W += ["", "## Conclusions", ""] + ["- [%s] %s" % (c["kind"], c["text"]) for c in concl]
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
