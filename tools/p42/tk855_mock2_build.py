#!/usr/bin/env python3
"""TK-855 mockup v2: inject the data into the template.

  python tk855_mock2_build.py <mock2.json (tk855_mock2.py)> <mock.json (tk855_mock_data.py: $ and % per trade)> <template> <out html> <lightweight-charts.standalone.production.js>

Closed trades get `usd3` ($ at the 1 500 $ position, fees and funding included) and `pct` (% of the 500 $ margin) from the engine's trade rows.
"""
import datetime
import json
import sys


def main(m2, m1, tpl, out, lwc):
    d = json.load(open(m2, encoding="utf-8"))
    money = {(x["sym"], x["entry"]): x for x in json.load(open(m1, encoding="utf-8"))}
    for it in d["items"]:
        e = datetime.datetime.fromtimestamp(it["entry"] / 1000, datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
        x = money[(it["sym"], e)]
        it["usd3"], it["pct"] = x["usd3"], x["pct"]
    html = open(tpl, encoding="utf-8").read().replace("/*DATA*/null", json.dumps(d, separators=(",", ":"), ensure_ascii=False))
    # lightweight-charts 4.2.3 standalone (the chart engine of «Сделки», trades-app) inlined: the page works offline
    html = html.replace("/*LWC*/", open(lwc, encoding="utf-8").read().replace("</script", "<\/script"), 1)
    open(out, "w", encoding="utf-8", newline="\n").write(html)


if __name__ == "__main__":
    main(*sys.argv[1:])
