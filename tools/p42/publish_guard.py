"""The guard publish.sh runs before any upload: the root of :8090 is the stick page (tk1125/macd_site), the old template is old.html.
Refuses (exit 2) a builder that would write index.html and a live page whose layout is another one. Computes nothing.
usage: python publish_guard.py <builder tk593_page.py> <live root page> <live old.html> <HTTP code of old.html>
"""
import sys

STICK = "<title>Импульсы и MACD</title>"
OLD = "<title>П-42"


def refusal(builder, root, old, old_code):
    if 'f"{out_dir}/old.html", "w"' not in builder or 'f"{out_dir}/index.html", "w"' in builder:
        return "the builder of this SHA does not write old.html: it would overwrite the root page"
    if STICK not in root:
        return f"the live root index.html is not the stick page ({STICK})"
    if old_code != "404" and not (old_code == "200" and OLD in old):
        return f"the live old.html (HTTP {old_code}) is not the old template: it would be overwritten"
    return None


if __name__ == "__main__":
    texts = []
    for p in sys.argv[1:4]:
        with open(p, encoding="utf-8", errors="replace") as f:
            texts.append(f.read())
    why = refusal(*texts, sys.argv[4])
    if why:
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
        print(f"PUBLISH REFUSED, nothing uploaded: {why}")
        sys.exit(2)
