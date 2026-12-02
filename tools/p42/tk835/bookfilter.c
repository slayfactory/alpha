// TK-835 (PS-1133) book filter: stdin = decompressed collector shard (docs/collector-ws-format.md), argv[1] = windows file.
// Windows file lines: "SYMBOL<space>lo_ms<space>hi_ms" - exchange-time window of the book update; several lines per symbol allowed.
// Record b: b dns lag ET sym du bid bsz ask asz.  rx_ns += dns of every row of every type (the first row of the file is absolute); E = rx_ms - lag; T = E - ET.
// Output (tsv, arrival order): sym T rx_ms bid bsz ask asz  - only b rows of listed symbols whose T is inside one of its windows.
// Optional argv[2] = thin ms. Stops after rx_ms > max(hi) + 120000 (the file is in arrival order). Counts go to stderr. Build: cc -O2 -o bookfilter bookfilter.c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAXW 8192
#define MAXS 512
#define HS 2048
typedef struct { char name[24]; int w0, w1; } Sym;
static Sym syms[MAXS];
static int nsym;
static int slot[HS];
static char wsym_[MAXW][24];
static long long wlo[MAXW], whi[MAXW];
static int widx[MAXW];
static int nw;

static unsigned h(const char *s) {
    unsigned x = 2166136261u;
    while (*s) { x ^= (unsigned char)*s++; x *= 16777619u; }
    return x & (HS - 1);
}

static int find(const char *s) {
    unsigned i = h(s);
    while (slot[i] >= 0) {
        if (strcmp(syms[slot[i]].name, s) == 0) return slot[i];
        i = (i + 1) & (HS - 1);
    }
    return -1;
}

int main(int argc, char **argv) {
    if (argc < 2) return 2;
    FILE *wf = fopen(argv[1], "r");
    if (!wf) return 3;
    for (int i = 0; i < HS; i++) slot[i] = -1;
    long long gmax = 0;
    static char nm[24];
    long long lo, hi;
    while (nw < MAXW && fscanf(wf, "%23s %lld %lld", nm, &lo, &hi) == 3) {
        strcpy(wsym_[nw], nm);
        wlo[nw] = lo;
        whi[nw] = hi;
        if (hi > gmax) gmax = hi;
        nw++;
    }
    fclose(wf);
    // group windows by symbol: sort indices by symbol order of first appearance
    int *order = malloc(sizeof(int) * (nw + 1));
    int m = 0;
    for (int i = 0; i < nw; i++) {
        int s = find(wsym_[i]);
        if (s < 0) {
            if (nsym >= MAXS) return 4;
            s = nsym++;
            strcpy(syms[s].name, wsym_[i]);
            unsigned j = h(wsym_[i]);
            while (slot[j] >= 0) j = (j + 1) & (HS - 1);
            slot[j] = s;
            syms[s].w0 = -1;
        }
    }
    for (int s = 0; s < nsym; s++) {
        syms[s].w0 = m;
        for (int i = 0; i < nw; i++)
            if (strcmp(wsym_[i], syms[s].name) == 0) order[m++] = i;
        syms[s].w1 = m;
    }
    long long rx_ns = 0, rows = 0, kept = 0, brows = 0;
    long long thin = argc > 2 ? atoll(argv[2]) : 0;  // thin > 0: keep at most one row per symbol per `thin` ms of exchange time (day spread sample)
    static long long last_emit[MAXS];
    char *line = NULL;
    size_t cap = 0;
    ssize_t n;
    while ((n = getline(&line, &cap, stdin)) > 0) {
        rows++;
        if (line[1] != '\t') continue;
        rx_ns += atoll(line + 2);  // dns of EVERY record type: the first row of a file (any type, often `c`) carries the absolute rx time
        if (line[0] != 'b') continue;
        brows++;
        char *f[11];
        int k = 0;
        char *p = line;
        f[k++] = p;
        while (*p && k < 11) {
            if (*p == '\t') { *p = 0; f[k++] = p + 1; }
            p++;
        }
        if (k < 10) continue;
        char *nl = strchr(f[9], '\n');
        if (nl) *nl = 0;
        long long rx_ms = rx_ns / 1000000LL;
        if (rx_ms > gmax + 120000) break;
        int s = find(f[4]);
        if (s < 0) continue;
        long long T = rx_ms - atoll(f[2]) - atoll(f[3]);
        int hit = 0;
        for (int i = syms[s].w0; i < syms[s].w1; i++) {
            int w = order[i];
            if (T >= wlo[w] && T <= whi[w]) { hit = 1; break; }
        }
        if (!hit) continue;
        if (thin > 0) {
            if (T < last_emit[s] + thin) continue;
            last_emit[s] = T;
        }
        kept++;
        printf("%s\t%lld\t%lld\t%s\t%s\t%s\t%s\n", f[4], T, rx_ms, f[6], f[7], f[8], f[9]);
    }
    fprintf(stderr, "rows %lld b-rows %lld kept %lld last_rx_ms %lld\n", rows, brows, kept, rx_ns / 1000000LL);
    return 0;
}
