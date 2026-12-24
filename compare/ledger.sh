#!/bin/bash
# Measures one commit of `xf` on a workload that never changes, and adds a line to `ledger.tsv`.
#
#   compare/ledger.sh XF_COMPARE /mnt/nvme/xf-ledger COMMIT [LEDGER]
#
# Run it on perf-box, through `trial/bench-lock`, with a program that was built from COMMIT. LEDGER
# is a copy of `compare/ledger.tsv`, by default the one in this repository.
#
# The first columns count what the program did, for each record. They hardly depend on what else the
# machine does, so a change of one percent means something. The times do depend on it. Needs `perf`
# and sudo.
#
# To compare two versions of the driver or of the settings, use another file. A line of the ledger
# only means something beside lines of the same work, so `work` changes whenever the settings do.
set -euo pipefail

[ $# -ge 3 ] || { echo "usage: ledger.sh XF_COMPARE DIR COMMIT [LEDGER]" >&2; exit 2; }
here=$(dirname "$(realpath "$0")")
program=$(realpath "$1") dir=$2 commit=$3 ledger=${4:-$here/ledger.tsv}
work=1
settings=(records=1000000 batch=2 retained=100000)
events=instructions:u,cycles:u,L1-dcache-load-misses:u,l2_rqsts.miss:u,raw_syscalls:sys_enter

scratch=$(mktemp -d)
trap 'rm -rf "$scratch" "$dir/store"' EXIT
mkdir -p "$dir"
rm -rf "$dir/store"
sync
mkfifo "$scratch/perf"

# The counters start with the steady phase. Without `--no-big-num`, numbers have commas in them.
"$here/../trial/run.sh" 1G "$dir" sudo perf stat --no-big-num -x ' ' -o "$scratch/counts" \
    -e "$events" --delay=-1 --control "fifo:$scratch/perf" -- \
    sudo -u "$USER" "$program" xf "$dir/store" "${settings[@]}" \
    "perf=$scratch/perf" "summary=$scratch/summary" >&2

[ -e "$ledger" ] || printf '%s\n' "work commit machine instructions cycles l1_misses l2_misses \
syscalls read_bytes written_bytes p99_ms p999_ms memory_mib files_mib contents" |
    tr ' ' '\t' > "$ledger"
sudo cat "$scratch/counts" | awk -v commit="$commit" -v machine="$(hostname)" -v work="$work" '
    FNR == NR { of[$1] = $2; next }
    NF >= 3 && $1 !~ /^#/ { count[++n] = $1 }
    END {
        if (n != 5) { print "perf counted " n " events, not 5" > "/dev/stderr"; exit 1 }
        OFS = "\t"; r = of["records"]
        print work, commit, machine, int(count[1] / r), int(count[2] / r), int(count[3] / r), \
            int(count[4] / r), sprintf("%.2f", count[5] / r), int(of["read_bytes"] / r), \
            int(of["written_bytes"] / r), of["p99_ms"], of["p999_ms"], \
            int(of["memory_bytes"] / 1048576), int(of["file_bytes"] / 1048576), of["contents"]
    }' "$scratch/summary" - >> "$ledger"

# This run beside the one before it.
tail -n 2 "$ledger" | awk -F '\t' -v header="$(head -n 1 "$ledger")" '
    {
        for (i = 4; i <= NF; i++) { before[i] = now[i]; now[i] = $i }
        first = first ? first : $2; last = $2
    }
    END {
        split(header, name, "\t")
        if (NR < 2) { print "the first line of the ledger"; exit }
        print "| for each record | " first " | " last " | change |\n|---|---|---|---|"
        for (i = 4; i < 15; i++) printf "| %s | %s | %s | %s |\n", name[i], before[i], now[i], \
            before[i] + 0 ? sprintf("%+.1f%%", (now[i] / before[i] - 1) * 100) : "-"
    }'
