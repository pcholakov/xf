#!/bin/bash
# Prints one line for each run of the driver, or its waits, from what the runs printed.
#
#   compare/summary.sh runs RESULTS > compare/summary.tsv
#   compare/summary.sh waits RESULTS > compare/waits.tsv
#
# RESULTS is `compare/results` of the branch `bench-results`. `runs` has the speed and the costs of
# every run. `waits` has the distribution of times, in microseconds, of the runs whose driver
# reported all of it. A column without a value has `-`.
set -euo pipefail

[ $# = 2 ] && [[ $1 =~ ^(runs|waits)$ ]] || { sed -n '4,5p' "$0" >&2; exit 2; }
cd "$2"
find . -name '*.md' -printf '%P\n' | sort | xargs awk -F ' *[|] *' -v kind="$1" '
function set(name, value) { sub(/ MiB$/, "", value); of[name] = value }
function get(name) { return name in of ? of[name] : "-" }
function finish(    i, line) {
    if (!is_run || kind == "waits") return
    line = run OFS engine OFS disk OFS settings
    for (i = 1; i <= n; i++) line = line OFS get(columns[i])
    print line OFS contents
}
function print_wait(phase, what) {
    print run, engine, disk, settings, phase, what, $3, $4, $5, $6, $7, $8, $9, $10
}
BEGIN {
    OFS = "\t"
    n = split("records_per_s fill_s steady_s fill_cpu_s steady_cpu_s fill_written_mib " \
        "steady_written_mib fill_read_mib steady_read_mib received_mib written_per_byte " \
        "files_mib memory_mib txn_p50_us txn_p99_us txn_p999_us txn_max_us wait_p50_us " \
        "wait_p99_us wait_p999_us wait_max_us", columns, " ")
    printf "run\tengine\tdisk\tsettings"
    if (kind == "runs") {
        for (i = 1; i <= n; i++) printf "\t%s", columns[i]
        print "\tcontents"
    } else {
        print "\tphase\twhat\tcount\tmean\tp50\tp90\tp99\tp999\tp9999\tmax"
    }
}
FNR == 1 {
    finish()
    delete of
    contents = "-"
    run = FILENAME
    sub(/\.md$/, "", run)
    is_run = 0
}
/^(xf|group|rocksdb) \/mnt\// {
    # RocksDB says something before this line.
    is_run = split($0, words, " ")
    engine = words[1]
    disk = words[2]
    sub(/^\/mnt\//, "", disk)
    sub(/\/.*/, "", disk)
    settings = ""
    for (i = 3; i in words; i++)
        if (words[i] !~ /^(timeline|statistics)=/)
            settings = settings (settings == "" ? "" : " ") words[i]
}
!is_run { next }
$2 == "microseconds" { for (i = 3; i < NF; i++) at[$i] = i; has_all = "99.99%" in at }
$2 == "transaction" || $2 ~ /^record, from arrival/ {
    name = $2 == "transaction" ? "txn" : "wait"
    set(name "_p50_us", $at["half within"])
    set(name "_p99_us", $at["99%"])
    set(name "_p999_us", $at["99.9%"])
    set(name "_max_us", $at["worst"])
    if (kind == "waits" && has_all) print_wait("steady", name == "txn" ? "transaction" : "arrival")
}
$2 ~ /while filling$/ && kind == "waits" { print_wait("fill", "transaction") }
$2 == "seconds" { set("fill_s", $3); set("steady_s", $4) }
$2 ~ /^received/ { set("received_mib", $4) }
$2 ~ /^written, as Linux/ { set("fill_written_mib", $3); set("steady_written_mib", $4) }
$2 == "read from the disk" { set("fill_read_mib", $3); set("steady_read_mib", $4) }
$2 == "CPU seconds, all threads" { set("fill_cpu_s", $3); set("steady_cpu_s", $4) }
$2 == "records a second, elapsed" { set("records_per_s", $3) }
$2 ~ /^written for each byte/ { set("written_per_byte", $3) }
$2 == "files at the end" { sub(/.*, /, "", $3); set("files_mib", $3) }
$2 == "memory at most" { set("memory_mib", $3) }
$2 == "contents" { contents = $3; sub(/.*digest /, "", contents) }
ENDFILE { delete at }
END { finish() }
'
