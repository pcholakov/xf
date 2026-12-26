/* Asks the operating system to start reading, without waiting. Each system has its own call. */
#include <fcntl.h>
#include <limits.h>
#include <stdint.h>

int32_t xf_read_ahead(int32_t fd, int64_t at, int64_t len) {
#ifdef __APPLE__
    int count = len > INT_MAX ? INT_MAX : (int)len;
    struct radvisory range = {.ra_offset = at, .ra_count = count};
    return fcntl(fd, F_RDADVISE, &range);
#else
    return posix_fadvise(fd, at, len, POSIX_FADV_WILLNEED);
#endif
}
