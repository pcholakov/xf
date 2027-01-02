#!/bin/bash
# Profiles a command with hardware PMCs, user/kernel call-graph sampling, and syscall counts,
# writing an AI-readable Markdown summary and a self-contained HTML flame graph to OUT_DIR.
#
#   trial/profile.sh OUT_DIR [--no-strace] [--] COMMAND [ARGS...]
#
# Uses `--user-callchains` automatically when `perf_event_paranoid >= 2` (rootless devboxes) and
# flags the resulting kernel blind spot in `summary.md`. Run through `trial/bench-lock` on shared
# machines, and delete OUT_DIR (or put it under `/nvme/scratch`) once results are recorded.
set -euo pipefail

usage() {
    echo "usage: profile.sh OUT_DIR [--no-strace] [--] COMMAND [ARGS...]" >&2
    exit 2
}

[ $# -ge 2 ] || usage
out=$1
shift

run_strace=1
while [ $# -gt 0 ]; do
    case $1 in
        --no-strace) run_strace=0; shift ;;
        --) shift; break ;;
        -*) usage ;;
        *) break ;;
    esac
done
[ $# -ge 1 ] || usage

for tool in perf python3; do
    command -v "$tool" > /dev/null 2>&1 || { echo "profile.sh: missing $tool" >&2; exit 1; }
done
if [ "$run_strace" -eq 1 ] && ! command -v strace > /dev/null 2>&1; then
    echo "profile.sh: strace missing; continuing without syscall trace" >&2
    run_strace=0
fi

mkdir -p "$out"
out=$(realpath "$out")

paranoid=$(cat /proc/sys/kernel/perf_event_paranoid 2>/dev/null || echo 2)
if [ "$paranoid" -ge 2 ]; then
    perf_event="cycles:u"
    perf_callchain="--user-callchains"
    kernel_mode="user-only (perf_event_paranoid=$paranoid; kernel frames hidden)"
else
    perf_event="cycles"
    perf_callchain=""
    kernel_mode="user+kernel (perf_event_paranoid=$paranoid)"
fi

{
    echo "command: $*"
    echo "host: $(uname -n) $(uname -m) $(uname -r)"
    echo "paranoid: $paranoid ($kernel_mode)"
    echo "thp_enabled: $(cat /sys/kernel/mm/transparent_hugepage/enabled 2>/dev/null || echo n/a)"
    echo "thp_defrag: $(cat /sys/kernel/mm/transparent_hugepage/defrag 2>/dev/null || echo n/a)"
} > "$out/meta.txt"

echo "profile: 1/3 perf stat -d ..." >&2
perf stat -d -o "$out/pmc.txt" -- "$@" > "$out/cmd-pmc.out" 2> "$out/cmd-pmc.err"

echo "profile: 2/3 perf record ($perf_event) ..." >&2
# shellcheck disable=SC2086 # Intentional optional flag word-splitting when empty.
perf record -F 999 -e "$perf_event" --call-graph dwarf,16384 $perf_callchain \
    -o "$out/perf.data" -- "$@" > "$out/cmd-perf.out" 2> "$out/cmd-perf.err"

perf report -i "$out/perf.data" --stdio --no-children --percent-limit 0.5 --no-call-graph \
    > "$out/top-self.txt" 2>/dev/null || true
perf report -i "$out/perf.data" --stdio --children --percent-limit 1.5 --no-call-graph \
    > "$out/top-children.txt" 2>/dev/null || true
perf report -i "$out/perf.data" --stdio --no-children --sort=dso,comm --no-call-graph \
    > "$out/dso.txt" 2>/dev/null || true

if [ "$run_strace" -eq 1 ]; then
    echo "profile: 3/3 strace -c -f ..." >&2
    strace -c -f -o "$out/strace.txt" -- "$@" > "$out/cmd-strace.out" 2> "$out/cmd-strace.err"
else
    echo "profile: 3/3 strace skipped (--no-strace)" >&2
fi

python3 - "$out" "$kernel_mode" <<'PY'
import html, os, re, subprocess, sys
from collections import Counter

out = sys.argv[1]
kernel_mode = sys.argv[2]

def clean(sym):
    sym = sym.strip()
    if sym.startswith("blood$"):
        s = sym[6:]
        s = re.sub(r"\$[0-9a-f]{32}$", "", s)
        s = re.sub(r"_[0-9a-f]{20,}$", "", s)
        s = s.replace("xf_xf.", "xf::")
        s = s.replace("xf.disk_xf.disk.", "disk::")
        s = s.replace("xf.embed_xf.embed.", "embed::")
        return s
    return sym if len(sym) <= 64 else sym[:61] + "..."

def classify(name):
    if "std.hash" in name or "blake3" in name.lower():
        return ("stdlib_hash", "#e05252")
    if name.startswith(("xf::", "disk::", "embed::")):
        return ("engine", "#d98a2b")
    if name.startswith(("std.", "qfnthunk")):
        return ("runtime", "#b565d9")
    if any(k in name for k in ("libc", "memcpy", "memmove", "memset", "malloc", "free")):
        return ("libc", "#56b6c2")
    return ("app_other", "#3b82a6")

proc = subprocess.Popen(
    ["perf", "script", "-i", os.path.join(out, "perf.data"), "-F", "comm,ip,sym"],
    stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
)
stacks = Counter()
leaf_cats = Counter()
comm, frames = None, []
for line in proc.stdout:
    s = line.strip()
    if not s:
        if comm and frames:
            leaf_cats[classify(frames[0])[0]] += 1
            frames.reverse()
            stacks[comm + ";" + ";".join(frames)] += 1
        comm, frames = None, []
    elif line[0] != "\t":
        comm = s
    else:
        parts = s.split(None, 1)
        sym = parts[1] if len(parts) > 1 else "[unknown]"
        if sym != "[unknown]":
            frames.append(clean(sym))
if comm and frames:
    leaf_cats[classify(frames[0])[0]] += 1
    frames.reverse()
    stacks[comm + ";" + ";".join(frames)] += 1
proc.wait()

total = sum(stacks.values())
folded_path = os.path.join(out, "stacks.folded")
with open(folded_path, "w") as f:
    for k, v in stacks.most_common():
        f.write(f"{k} {v}\n")

# Build self-contained SVG flame graph.
ordered = sorted((k.split(";"), v) for k, v in stacks.items())
rects, open_f, x, max_d = [], {}, 0, 1
for frs, cnt in ordered:
    frs = frs[:16]
    max_d = max(max_d, len(frs))
    c = 0
    while c < len(frs) and c in open_f and open_f[c][0] == frs[c]:
        c += 1
    for d in list(open_f):
        if d >= c:
            n, sx, w = open_f.pop(d)
            if total and w / total >= 0.004:
                rects.append((d, sx, w, n))
    for d in range(c):
        open_f[d][2] += cnt
    for d in range(c, len(frs)):
        open_f[d] = [frs[d], x, cnt]
    x += cnt
for d, (n, sx, w) in open_f.items():
    if total and w / total >= 0.004:
        rects.append((d, sx, w, n))

W, rh, pad = 1120, 20, 12
H = (max_d + 1) * rh + 12
cw = W - 2 * pad
svg_el = []
for d, sx, w, name in sorted(rects, key=lambda r: (r[0], r[1])):
    rx = pad + (sx / total) * cw
    rw = max(1.0, (w / total) * cw - 0.8)
    ry = H - (d + 1) * rh - 4
    _, color = classify(name)
    if d == 0:
        color = "#4a6580"
    pct = 100.0 * w / total
    mc = int(rw / 6.2)
    txt = ""
    if mc >= 4:
        shown = name if len(name) <= mc else name[:mc - 1] + "..."
        txt = (f'<text x="{rx+3:.1f}" y="{ry+13.5:.1f}" fill="#0e1116" font-size="11" '
               f'font-family="monospace" font-weight="600">{html.escape(shown)}</text>')
    svg_el.append(
        f'<g><title>{html.escape(name)} ({pct:.1f}%, {w} samples)</title>'
        f'<rect x="{rx:.1f}" y="{ry:.1f}" width="{rw:.1f}" height="{rh-2}" rx="2" '
        f'fill="{color}" fill-opacity="0.92"/>{txt}</g>'
    )
svg = (f'<svg viewBox="0 0 {W} {H}" width="100%" style="background:#0d1117;'
       f'border:1px solid #30363d;border-radius:8px">{"".join(svg_el)}</svg>')

def read_file(p, limit=40):
    if not os.path.exists(p):
        return ""
    return "\n".join(open(p).read().splitlines()[:limit])

meta = read_file(os.path.join(out, "meta.txt"), 20)
pmc = read_file(os.path.join(out, "pmc.txt"), 35)
top_self = read_file(os.path.join(out, "top-self.txt"), 30)
strace = read_file(os.path.join(out, "strace.txt"), 20)

with open(os.path.join(out, "report.html"), "w") as f:
    f.write(f"""<!doctype html><html><head><meta charset="utf-8">
<title>Profile Report</title><style>
body{{margin:0;padding:20px;background:#0b0f14;color:#e6edf3;font-family:system-ui,sans-serif}}
pre{{background:#161b22;border:1px solid #30363d;border-radius:8px;padding:12px;overflow:auto;
font-size:12px}}
h2{{font-size:14px;color:#8b949e;text-transform:uppercase;margin:18px 0 8px}}
</style></head><body>
<h2>Flame Graph ({total} samples · {html.escape(kernel_mode)})</h2>
{svg}
<h2>Metadata &amp; PMCs</h2><pre>{html.escape(meta)}\n\n{html.escape(pmc)}</pre>
<h2>Syscalls (strace -c -f)</h2><pre>{html.escape(strace or "skipped")}</pre>
</body></html>""")

cat_lines = [
    f"| {cat} | {cnt} | {100.0*cnt/total:.1f}% |" if total else f"| {cat} | 0 | 0.0% |"
    for cat, cnt in leaf_cats.most_common()
]
with open(os.path.join(out, "summary.md"), "w") as f:
    f.write("# Profile Summary\n\n")
    f.write(f"```\n{meta}\n```\n\n")
    f.write(f"Samples: `{total}` (`{kernel_mode}`). ")
    if "user-only" in kernel_mode:
        f.write("Kernel frames are hidden in `perf`; check the `strace -c -f` table below.\n\n")
    else:
        f.write("\n\n")
    f.write("## Origin Category Breakdown (Leaf Samples)\n\n")
    f.write("| category | samples | share |\n|---|---:|---:|\n")
    f.write("\n".join(cat_lines) + "\n\n")
    f.write("## Hardware PMCs (`perf stat -d`)\n\n```text\n" + pmc + "\n```\n\n")
    f.write("## Top Self-CPU Symbols\n\n```text\n" + top_self + "\n```\n\n")
    if strace:
        f.write("## Syscalls (`strace -c -f`)\n\n```text\n" + strace + "\n```\n")
PY

echo "profile: wrote $out/summary.md and $out/report.html" >&2
