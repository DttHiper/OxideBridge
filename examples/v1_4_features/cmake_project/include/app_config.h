#pragma once

#define APP_TAG "OxideCMake"

#ifndef APP_MULTIPLIER
#define APP_MULTIPLIER 1
#endif

inline int scale_value(int x) {
    return x * APP_MULTIPLIER;
}
