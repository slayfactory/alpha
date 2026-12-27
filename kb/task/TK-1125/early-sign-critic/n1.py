# the page's own tables: which rows beat no part, in $ and at the same fall; the at-once control beside; the set
import csv, os
D = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "early-sign"); rd = lambda n: list(csv.DictReader(open(os.path.join(D, n + ".tsv")), delimiter="\t"))
A, B = ({(r["row"], r["side"]): r for r in rd(n)} for n in ("usd-feb", "usd-seen")); f = lambda r, k: float(r[k])
for sd in ("all", "long", "short"):
    ks = [k for k in A if k[1] == sd and k[0] != "none"]; a0, b0 = A[("none", sd)], B[("none", sd)]; sg = [k for k in ks if "limit" not in k[0] and "at once" not in k[0]]
    print("==", sd, "sign rows", len(sg), "| more $ than no part: Feb-Jul", sum(f(A[k], "vs_none") > 0 for k in sg), "Oct-Dec", sum(f(B[k], "vs_none") > 0 for k in sg), "both", [k[0] for k in sg if f(A[k], "vs_none") > 0 and f(B[k], "vs_none") > 0], "| told apart below 0 (95 %) on both", sum(f(A[k], "none95") < 0 and f(B[k], "none95") < 0 for k in sg), "| a smaller fall on both", sum(f(A[k], "fall") < f(a0, "fall") and f(B[k], "fall") < f(b0, "fall") for k in sg))
    eq = lambda X, k, z: f(X[k], "usd") * f(z, "fall") / f(X[k], "fall")
    r = sorted(ks, key=lambda k: -min(eq(A, k, a0) / f(a0, "usd"), eq(B, k, b0) / f(b0, "usd"))); print("  at no part's fall, $ (no part %.0f, %.0f):" % (f(a0, "usd"), f(b0, "usd")), [(k[0], round(eq(A, k, a0)), round(eq(B, k, b0)), f"{f(A[k],'usd'):.0f}/{f(A[k],'fall'):.0f} {f(B[k],'usd'):.0f}/{f(B[k],'fall'):.0f}") for k in r[:9]]); print("  at once:", [(k[0], round(eq(A, k, a0)), round(eq(B, k, b0))) for k in ks if "at once" in k[0]])
SA, SB = ({(r["row"], r["part_on"]): r for r in rd(n)} for n in ("set-fj", "set-od"))
print("set rows", len(SA), "| more $ than no part on both:", [k for k in SA if k[0] != "none" and f(SA[k], "vs_none") > 0 and k in SB and f(SB[k], "vs_none") > 0]); print([(k, v["usd"], v["fall"], SB[k]["usd"], SB[k]["fall"]) for k, v in SA.items() if k[0] in ("none", "mix limit", "half limit")])
z = sorted((k for k in SA if k[0] != "none"), key=lambda k: -min(f(SA[k], "usd") / f(SA[k], "fall") / (f(SA[("none", "both")], "usd") / f(SA[("none", "both")], "fall")), f(SB[k], "usd") / f(SB[k], "fall") / (f(SB[("none", "both")], "usd") / f(SB[("none", "both")], "fall")))); print("set, best $ per $ of fall on both:", [(k, SA[k]["usd"], SA[k]["fall"], SB[k]["usd"], SB[k]["fall"]) for k in z[:8]])
