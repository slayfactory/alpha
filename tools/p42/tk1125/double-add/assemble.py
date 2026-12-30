# Glue: TK-1125 H-641. Puts the written text and the laid-out tables into double-add.md; computes nothing.
import sys
p = "kb/task/TK-1125/double-add.md"
s = open(p, encoding="utf-8").read().split("\n## Item 1: the count")[0].split("\n## Result")
head = s[0]
if len(s) > 1:
    head += "\n## The rule and the cells" + s[1].split("\n## The rule and the cells", 1)[1]
top_at = head.index("\n## The rule and the cells")
t = sys.argv[1]
result = open(t + "/result.md", encoding="utf-8").read()
tail = open(t + "/tail.md", encoding="utf-8").read()
for name in ["t1", "t4_main", "t4_sides", "t4_months", "t4_control", "roads"]:
    f = open(t + "/" + name + ".md", encoding="utf-8").read().rstrip()
    tail = tail.replace("{" + name + "}", f)
open(p, "w", encoding="utf-8", newline="\n").write(head[:top_at] + "\n" + result + head[top_at:].rstrip() + "\n\n" + tail)
