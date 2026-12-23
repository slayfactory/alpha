# Glue: TK-1125 H-511 - the count by hand beside the walker: one exit's rows (`bybit venue-hand`) replayed by another program. It only checks the
# Rust walk; no number of the note comes from it but the agreement. No money.
# awk -v arrive=<ms> -v sd=<1|-1> -v coins=<n> -f bybit_venue_hand.awk hand.tsv
# Prints the last state at or before the arrival and the first state after it: best prices, the levels of our side our size eats, the $ within
# each band from the best, the price by the walker's banded arithmetic and the price level by level.
BEGIN {
    FS = "\t"
    nb = split("0.05 0.1 0.2 0.3 0.5 0.75 1 1.5 2 3 4 5 7 10", pct, " ")
}
NR == 1 { next }
{
    t = $1 + 0
    if (t > arrive && !done_last) { show("last state at or before the arrival"); done_last = 1; after = t }
    if (done_last && t > after) { exit }
    if ($2 == "snapshot" && prev_kind != "snapshot") { split("", bid); split("", ask) }
    prev_kind = $2
    stamp = t
    if ($5 == "bid") { if ($7 + 0 > 0) bid[$6] = $7 + 0; else delete bid[$6] }
    else { if ($7 + 0 > 0) ask[$6] = $7 + 0; else delete ask[$6] }
}
END { if (done_last) show("first state after the arrival") }
# the levels of our side, best first: px[1..n], q[1..n]
function side(   k, n, i, j, x, y) {
    n = 0
    if (sd > 0) { for (k in bid) { n++; px[n] = k + 0; q[n] = bid[k] } }
    else { for (k in ask) { n++; px[n] = k + 0; q[n] = ask[k] } }
    for (i = 2; i <= n; i++) {
        x = px[i]; y = q[i]
        for (j = i - 1; j >= 1 && (sd > 0 ? px[j] < x : px[j] > x); j--) { px[j + 1] = px[j]; q[j + 1] = q[j] }
        px[j + 1] = x; q[j + 1] = y
    }
    return n
}
function best(side_is_bid,   k, b) {
    b = ""
    if (side_is_bid) { for (k in bid) if (b == "" || k + 0 > b) b = k + 0 }
    else { for (k in ask) if (b == "" || k + 0 < b) b = k + 0 }
    return b
}
function show(label,   n, i, k, top, far, d, usd, below, near, cost, w, g, part, left, take, paid) {
    n = side()
    top = px[1]
    printf "%s: state stamped %.0f (%.0f ms from the arrival), best bid %.10g, best ask %.10g, levels of our side %d\n", label, stamp, stamp - arrive, best(1), best(0), n
    left = coins
    paid = 0
    for (i = 1; i <= n && left > 0; i++) {
        take = q[i] < left ? q[i] : left
        paid += take * px[i]
        left -= take
        if (i <= 8) printf "  level %d: price %.10g size %.10g, we take %.10g\n", i, px[i], q[i], take
    }
    printf "  levels eaten %d, price level by level %.12g%s\n", i - 1, paid / (coins - (left > 0 ? left : 0)), (left > 0 ? " (depth short)" : "")
    for (k = 1; k <= nb; k++) {
        d[k] = 0
        for (i = 1; i <= n; i++) if (sd > 0 ? px[i] >= top * (1 - pct[k] / 100) * (1 - 1e-12) : px[i] <= top * (1 + pct[k] / 100) * (1 + 1e-12)) d[k] += px[i] * q[i]
    }
    usd = coins * top
    below = 0; near = 0; cost = 0
    printf "  $ within the bands:"
    for (k = 1; k <= nb; k++) {
        far = pct[k] / 100
        w = d[k] - below
        g = usd - below; if (g < 0) g = 0; if (g > w) g = w
        part = w > 0 ? g / w : 0
        cost += g * (near + (far - near) * part / 2)
        below = d[k]; near = far
        if (k <= 4) printf " %s%%=%.2f", pct[k], d[k]
    }
    printf " ... 10%%=%.2f, our size %.2f $\n", d[nb], usd
    printf "  price by the banded walk %.12g\n", top * (1 - sd * cost / usd)
}
