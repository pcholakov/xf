/* Asks the operating system to start reading, without waiting. Each system has its own call. */
#ifndef __APPLE__
#define _POSIX_C_SOURCE 200112L /* For `posix_fadvise`. */
#endif
#include <fcntl.h>
#include <limits.h>
#include <stdint.h>

int32_t xf_read_ahead(int32_t fd, int64_t at, int64_t len) {
    if (at < 0 || len <= 0) return -1; /* To Linux, no length means all of the file. */
#ifdef __APPLE__
    int count = len > INT_MAX ? INT_MAX : (int)len;
    struct radvisory range = {.ra_offset = at, .ra_count = count};
    return fcntl(fd, F_RDADVISE, &range);
#else
    return posix_fadvise(fd, at, len, POSIX_FADV_WILLNEED);
#endif
}
