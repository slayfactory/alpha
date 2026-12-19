"""TK-1125: fill the placeholders of the latency-msgs README template from text files (formatting only). usage: python latency_readme_build.py <dir with README.template.md> <name=file> ..."""
import sys
d = sys.argv[1]
t = open(f"{d}/README.template.md", encoding="utf-8").read()
for a in sys.argv[2:]:
    k, f = a.split("=", 1)
    t = t.replace("{{" + k + "}}", open(f, encoding="utf-8").read().rstrip("\n"))
open(f"{d}/README.md", "w", encoding="utf-8", newline="\n").write(t)
