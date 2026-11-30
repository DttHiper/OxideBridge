#ifndef FFI_BRIDGE_H
#define FFI_BRIDGE_H

#include <stdint.h>

typedef struct Vec2 {
    double x;
    double y;
} Vec2;

double vec2_dot(const Vec2* a, const Vec2* b);
int32_t ffi_add(int32_t a, int32_t b);
int32_t ffi_greet(const char* name);

#endif
