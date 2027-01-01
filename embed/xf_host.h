#ifndef XF_HOST_H
#define XF_HOST_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Host callbacks that any non-Rust embedder must define and link alongside
 * libxf_embed.a. None of these callbacks may unwind into Blood.
 *
 * Keep these declarations in sync with `embed/operators.blood` and
 * `docs/C_API.md`.
 */

uint64_t xf_host_id(uint64_t context);

int32_t xf_host_apply(
    uint64_t context,
    const uint8_t *key,
    size_t key_len,
    uint32_t has_value,
    const uint8_t *value,
    size_t value_len,
    const uint8_t *operand,
    size_t operand_len,
    uint8_t *out,
    size_t out_len,
    uint64_t *len
);

int32_t xf_host_combine(
    uint64_t context,
    const uint8_t *key,
    size_t key_len,
    const uint8_t *older,
    size_t older_len,
    const uint8_t *newer,
    size_t newer_len,
    uint8_t *out,
    size_t out_len,
    uint64_t *len
);

int32_t xf_host_keep(
    uint64_t context,
    const uint8_t *key,
    size_t key_len,
    const uint8_t *value,
    size_t value_len
);

void xf_host_lend(
    uint64_t lent,
    const uint8_t *at,
    size_t len
);

#ifdef __cplusplus
}
#endif

#endif /* XF_HOST_H */
