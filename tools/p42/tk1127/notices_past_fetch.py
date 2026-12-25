# Glue: TK-1127 H-570, the PAST of Binance's announcement list (1.01.2024 - 11.12.2025): titles of all posts, then bodies of the ids `alpha-look notices-past` asked for; computes nothing.
# usage (beside notices_fetch.py, whose request rule it uses: public endpoint, no key, one request in 3 s, stop at a refusal):
#   python3 -I notices_past_fetch.py titles <titles.jsonl>
#   python3 -I notices_past_fetch.py bodies <titles.jsonl> <ids.txt> <past.jsonl>
# A post outside the window is dropped on arrival: neither kept nor counted nor printed.
import json, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from notices_fetch import BASE, get, plain  # noqa: E402

FROM_MS = 1704067200000  # 2024-01-01 00:00 UTC
TO_MS = 1765497600000  # 2025-12-12 00:00 UTC: the days from here to 30.09.2026 are shut
CATALOGS = {48: "New Cryptocurrency Listing", 49: "Latest Binance News", 161: "Delisting"}


def titles(path):
    items = {}
    for cid, name in CATALOGS.items():
        page = 1
        while True:
            d = get(f"{BASE}/list/query?type=1&catalogId={cid}&pageNo={page}&pageSize=50")
            arts = d["catalogs"][0]["articles"] if d.get("catalogs") else d.get("articles")
            if not arts:
                break
            for a in arts:
                if FROM_MS <= a["releaseDate"] < TO_MS:
                    items[a["id"]] = {"id": a["id"], "code": a["code"], "catalog_id": cid, "catalog": name,
                                      "release_ms": a["releaseDate"], "title": a["title"]}
            if max(a["releaseDate"] for a in arts) < FROM_MS:
                break
            page += 1
        print(f"catalog {cid}: kept {sum(1 for x in items.values() if x['catalog_id'] == cid)}", flush=True)
    with open(path, "w", encoding="utf-8") as f:
        for a in sorted(items.values(), key=lambda x: (x["release_ms"], x["id"])):
            f.write(json.dumps(a, ensure_ascii=False) + "\n")


def bodies(titles_path, ids_path, out_path):
    with open(ids_path, encoding="utf-8") as f:
        wanted = {int(x) for x in f.read().split()}
    done = set()
    if os.path.exists(out_path):
        with open(out_path, encoding="utf-8") as f:
            done = {json.loads(l)["id"] for l in f}
    with open(titles_path, encoding="utf-8") as f:
        rows = [json.loads(l) for l in f]
    with open(out_path, "a", encoding="utf-8") as out:
        for row in rows:
            if row["id"] not in wanted or row["id"] in done:
                continue
            d = get(f"{BASE}/detail/query?articleCode={row['code']}")
            # whole: a cut table loses contracts
            row.update(text=plain(d.get("body"), None), publish_ms=d.get("publishDate"))
            out.write(json.dumps(row, ensure_ascii=False) + "\n")
            out.flush()
    print("done", flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "titles":
        titles(sys.argv[2])
    else:
        bodies(sys.argv[2], sys.argv[3], sys.argv[4])
