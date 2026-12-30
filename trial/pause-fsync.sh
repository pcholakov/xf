#!/bin/bash
# Delays fsync and fdatasync on one store's directory for two seconds while a sibling store in the
# same Env keeps applying and publishing, and a Reader keeps serving from memory:
#
#   trial/pause-fsync.sh
#
# Builds a tiny LD_PRELOAD shim in a temporary directory and leaves nothing behind.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d /tmp/xf-pause-fsync.XXXXXX)
trap 'rm -rf "$work"' EXIT

cat > "$work/shim.c" <<'C'
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

static int (*real_fsync)(int);
static int (*real_fdatasync)(int);
static pthread_once_t resolve_once = PTHREAD_ONCE_INIT;
static int paused;

static void resolve_reals(void) {
    real_fsync = (int (*)(int))dlsym(RTLD_NEXT, "fsync");
    real_fdatasync = (int (*)(int))dlsym(RTLD_NEXT, "fdatasync");
}

static int under_target(int fd) {
    const char *dir = getenv("XF_PAUSE_FSYNC_DIR");
    if (!dir || !*dir) return 0;
    char link[64], path[4096];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t len = readlink(link, path, sizeof path - 1);
    if (len <= 0) return 0;
    path[len] = '\0';
    size_t dir_len = strlen(dir);
    return strncmp(path, dir, dir_len) == 0 &&
        (path[dir_len] == '/' || path[dir_len] == '\0');
}

static void maybe_pause(int fd, const char *call) {
    const char *arm = getenv("XF_PAUSE_FSYNC_ARM");
    if (!arm || access(arm, F_OK) != 0) return;
    if (!under_target(fd)) return;
    if (!__sync_bool_compare_and_swap(&paused, 0, 1)) return;
    const char *log = getenv("XF_PAUSE_FSYNC_LOG");
    if (log) {
        int out = open(log, O_WRONLY | O_CREAT | O_APPEND, 0644);
        if (out >= 0) {
            (void)!write(out, call, strlen(call));
            (void)!write(out, " paused\n", 8);
            close(out);
        }
    }
    struct timespec rest = {2, 0};
    while (nanosleep(&rest, &rest) != 0) {}
}

int fsync(int fd) {
    if (pthread_once(&resolve_once, resolve_reals) != 0 || !real_fsync) {
        errno = ENOSYS;
        return -1;
    }
    maybe_pause(fd, "fsync");
    return real_fsync(fd);
}

int fdatasync(int fd) {
    if (pthread_once(&resolve_once, resolve_reals) != 0 || !real_fdatasync) {
        errno = ENOSYS;
        return -1;
    }
    maybe_pause(fd, "fdatasync");
    return real_fdatasync(fd);
}
C

cc -shared -fPIC -O2 -o "$work/shim.so" "$work/shim.c" -ldl -lpthread
(
    cd "$root/rust"
    LD_PRELOAD="$work/shim.so" \
    XF_PAUSE_FSYNC_DIR="$work/a" \
    XF_PAUSE_FSYNC_ARM="$work/arm" \
    XF_PAUSE_FSYNC_LOG="$work/paused.log" \
    XF_PAUSE_FSYNC_WORK="$work" \
    cargo test --release --test os_faults -- \
        --exact pause_fsync_stalls_only_one_store --nocapture --test-threads=1
)
grep -q ' paused' "$work/paused.log" || { echo "FAILED: no fsync was paused"; exit 1; }
