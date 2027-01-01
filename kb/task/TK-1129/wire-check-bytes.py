# Glue: TK-1129 - reads the requests `wire-probe.rs.txt` wrote and compares each with its order by the documentation's words (hedge mode, sorted query, HMAC).
import hashlib
import hmac
import json
import re
import sys
from decimal import Decimal

E8 = Decimal(10) ** 8


def places(step):
    return max(0, -(Decimal(step) / E8).normalize().as_tuple().exponent)


n = 0
longest = 0
seen = {}
for line in open(sys.argv[1], encoding="utf-8"):
    kind, side, px, qty, tick, step, start, oid, now, text = line.rstrip("\n").split("\t")
    m = json.loads(text)
    p = m["params"]
    assert m["id"] == "n" + oid and m["method"] == "order.place", line
    opens = kind == "Entry"
    want = "BUY" if (side == "Long") == opens else "SELL"
    assert p["side"] == want and p["positionSide"] == side.upper(), line
    assert "reduceOnly" not in p, line
    if kind == "Market":
        assert p["type"] == "MARKET" and "price" not in p and "timeInForce" not in p, line
    else:
        assert p["type"] == "LIMIT" and p["timeInForce"] == ("GTX" if opens else "GTC"), line
        assert isinstance(p["price"], str) and Decimal(p["price"]) == Decimal(px) / E8, line
        assert Decimal(p["price"]) % (Decimal(tick) / E8) == 0, line
        assert len(p["price"].partition(".")[2]) == places(tick), line
    assert isinstance(p["quantity"], str) and Decimal(p["quantity"]) == Decimal(qty) / E8, line
    assert Decimal(p["quantity"]) % (Decimal(step) / E8) == 0, line
    assert len(p["quantity"].partition(".")[2]) == places(step), line
    client = p["newClientOrderId"]
    assert re.fullmatch(r"[\.A-Z\:/a-z0-9_-]{1,36}", client) and client == f"r{start}-{oid}", line
    longest = max(longest, len(client))
    assert p["timestamp"] == int(now), line
    signature = p.pop("signature")
    query = "&".join(f"{k}={v}" for k, v in sorted(p.items()))
    assert signature == hmac.new(b"made-up-secret", query.encode(), hashlib.sha256).hexdigest(), line
    key = (kind, side, p["side"], p["positionSide"], p["type"], p.get("timeInForce", "-"))
    seen[key] = seen.get(key, 0) + 1
    n += 1
print(n, "requests equal their orders, the signature computed again; the longest id", longest)
for k, v in sorted(seen.items()):
    print(*k, v)
