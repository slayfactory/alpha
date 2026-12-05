#!/usr/bin/env python3
"""TK-855 «Бот» page: inline lightweight-charts 4.2.3 (the chart engine of «Сделки») and, for a mockup, the data.

  python tk855_mock2_build.py <mock2.json | -> <mock.json | -> <template> <out html> <lightweight-charts.standalone.production.js>

`<mock2.json>` = `-` → the live page (loads data/bot/bot.json of the paper bot). `<mock.json>` (tk855_mock_data.py: $ and % per trade) = `-` →
the items already carry `usd3` ($ at the 1 500 $ position, fees and funding included) and `pct` (% of the 500 $ margin).
"""
import datetime
import json
import sys


def main(m2, m1, tpl, out, lwc):
    lib = open(lwc, encoding="utf-8").read().replace("</script", "<\\/script")
    html = open(tpl, encoding="utf-8").read().replace("/*LWC*/", lib, 1)
    if m2 != "-":
        d = json.load(open(m2, encoding="utf-8"))
        money = {(x["sym"], x["entry"]): x for x in json.load(open(m1, encoding="utf-8"))} if m1 != "-" else {}
        for it in (x for x in d["items"] if "usd3" not in x and x["state"] == "closed"):
            e = datetime.datetime.fromtimestamp(it["entry"] / 1000, datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
            x = money[(it["sym"], e)]
            it["usd3"], it["pct"] = x["usd3"], x["pct"]
        html = html.replace("/*DATA*/null", json.dumps(d, separators=(",", ":"), ensure_ascii=False))
    open(out, "w", encoding="utf-8", newline="\n").write(html)


if __name__ == "__main__":
    main(*sys.argv[1:])
