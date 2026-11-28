#ifndef COMMON_H
#define COMMON_H

extern int g_total_ticks;
extern int g_bonus;

inline int clamp_score(int v, int lo, int hi) {
    if (v < lo) return lo;
    if (v > hi) return hi;
    return v;
}

inline int scale_points(int base, int factor) {
    return base * factor + g_bonus;
}

#endif
