p='/root/tk1129-hlverify/bot-fix/wire/src/limits.rs'
s=open(p).read()
a="        let fits = self.all_under(now_ms, SPARE_TEN_S, SPARE_MINUTE);\n"
assert s.count(a)==1
# a cancel and a question are counted, never held; a close is held by the count of orders alone
s=s.replace(a,"        let fits = true;\n")
b="        if !self.all_under(now_ms, ALL_TEN_S, ALL_MINUTE) {"
assert s.count(b)==1
s=s.replace(b,"        if self.count(now_ms, TEN_S, ALL_TEN_S) >= ALL_TEN_S || self.count(now_ms, MINUTE, ALL_MINUTE) >= ALL_MINUTE {")
open(p,'w').write(s)
