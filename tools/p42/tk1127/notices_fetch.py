# Glue: TK-1127 H-559, downloads Binance's public announcement list and each body as plain text; computes nothing, `alpha-look notices` does the reading.
# usage: python3 -I notices_fetch.py <out.jsonl>   (public endpoint, no key, no login; one request in 3 s after a 429 at 3 a second; resumes by id)
import html, json, os, re, sys, time, urllib.error, urllib.request

BASE = "https://www.binance.com/bapi/composite/v1/public/cms/article"
FROM_MS = 1790812800000  # 2026-10-01 00:00 UTC
TO_MS = 1797638400000  # 2026-12-19 00:00 UTC: later notices are not kept
BLOCK = {"p", "li", "tr", "h1", "h2", "h3", "h4", "div", "br", "table"}


STRIKES = []


def get(url):
    time.sleep(3.0)
    req = urllib.request.Request(url, headers={"User-Agent": "research-client"})
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            if r.status != 200:
                sys.exit(f"HTTP {r.status}, not an answer: stop")
            body = r.read()
    except urllib.error.HTTPError as e:
        if e.code == 429 and not STRIKES:  # the server's own "too fast": wait as long as it asks, once
            STRIKES.append(1)
            wait = int(e.headers.get("Retry-After") or 600)
            print(f"HTTP 429, waiting {wait} s", flush=True)
            time.sleep(wait)
            return get(url)
        sys.exit(f"refused HTTP {e.code}: stop")
    except OSError as e:
        sys.exit(f"no answer ({e}): stop")
    try:
        data = json.loads(body).get("data")
    except (ValueError, AttributeError):
        sys.exit(f"HTTP 200 with a broken body of {len(body)} bytes: stop")
    if not data:
        sys.exit("HTTP 200 without data: stop")
    return data


def walk(node, out):
    if isinstance(node, list):
        for c in node:
            walk(c, out)
        return
    if not isinstance(node, dict):
        return
    if node.get("node") == "text":
        out.append(node.get("text", ""))
    tag = node.get("tag")
    walk(node.get("child", []), out)
    if tag in ("td", "th"):
        out.append(" | ")
    elif tag in BLOCK:
        out.append("\n")


def plain(body, limit=20000):
    if not body:
        return None
    out = []
    try:
        walk(json.loads(body), out)
    except ValueError:
        out = [re.sub(r"<[^>]+>", " ", body)]
    s = html.unescape("".join(out)).replace("\xa0", " ")
    s = re.sub(r"[ \t]+", " ", s)
    return re.sub(r"\s*\n\s*", "\n", s).strip()[:limit]


def main(path):
    done = set()
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            done = {json.loads(l)["id"] for l in f}
    cats = get(f"{BASE}/list/query?type=1&pageNo=1&pageSize=1")["catalogs"]
    items = {}
    for c in cats:
        page, old = 1, 0
        while old < 2:
            d = get(f"{BASE}/list/query?type=1&catalogId={c['catalogId']}&pageNo={page}&pageSize=50")
            arts = d["catalogs"][0]["articles"] if d.get("catalogs") else d.get("articles")
            if not arts:
                break
            for a in arts:
                if FROM_MS <= a["releaseDate"] < TO_MS:
                    items[a["id"]] = dict(a, catalogId=c["catalogId"], catalog=c["catalogName"])
            old = old + 1 if max(a["releaseDate"] for a in arts) < FROM_MS else 0
            page += 1
        kept = sum(1 for x in items.values() if x["catalogId"] == c["catalogId"])
        print(f"catalog {c['catalogId']} {c['catalogName']}: pages {page - 1}, kept {kept}", flush=True)
    empty = 0
    with open(path, "a", encoding="utf-8") as f:
        for i, a in enumerate(sorted(items.values(), key=lambda x: x["releaseDate"])):
            if a["id"] in done:
                continue
            d = get(f"{BASE}/detail/query?articleCode={a['code']}")
            text = plain(d.get("body"))
            empty += text is None
            row = {"id": a["id"], "code": a["code"], "catalog_id": a["catalogId"], "catalog": a["catalog"],
                   "release_ms": a["releaseDate"], "publish_ms": d.get("publishDate"), "version": d.get("version"),
                   "title": a["title"], "text": text}
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
            f.flush()
            if i % 50 == 0:
                print(f"{i} of {len(items)}", flush=True)
    print(f"done: items {len(items)}, body empty {empty}")


if __name__ == "__main__":
    main(sys.argv[1])
