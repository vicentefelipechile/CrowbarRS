// Thin C ABI around the vendored LZHAM decompressor (public domain).
// Mirrors Crowbar++ LzhamApi.Decompress: memory decompression with
// OUTPUT_UNBUFFERED and a caller-provided dictionary size.
#include <string.h>
#include "lzham.h"
#include "lzham_decomp.h"

extern "C" int cp_lzham_decompress_memory(
    const unsigned char* pSrc, unsigned long long src_len,
    unsigned char* pDst, unsigned long long* pDst_len,
    unsigned int dict_size_log2)
{
    lzham_decompress_params params;
    memset(&params, 0, sizeof(params));
    params.m_struct_size = sizeof(lzham_decompress_params);
    params.m_dict_size_log2 = dict_size_log2;
    params.m_decompress_flags = LZHAM_DECOMP_FLAG_OUTPUT_UNBUFFERED;
    lzham_uint32 adler = 0;
    size_t dst_len = (size_t)*pDst_len;
    lzham_decompress_status_t st = lzham::lzham_lib_decompress_memory(
        &params, pDst, &dst_len, pSrc, (size_t)src_len, &adler);
    *pDst_len = (unsigned long long)dst_len;
    return (int)st;
}
