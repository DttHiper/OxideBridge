#include <iostream>

constexpr int LIMIT = 100;
using i64 = long long;

template <typename T>
struct BoxVal {
    T val;
    BoxVal(T v) : val(v) {}
    T get() const { return val; }
};

template <typename T>
T clamp_val(T v, T lo, T hi) {
    if (v < lo) return lo;
    if (v > hi) return hi;
    return v;
}

int main() {
    BoxVal<int> b(42);
    i64 big = 1000000;
    std::cout << "box=" << b.get() << " big=" << big
              << " clamp=" << clamp_val(150, 0, LIMIT) << "\n";
    return 0;
}
