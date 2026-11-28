#include <iostream>
#include <type_traits>

// CRTP (Curiously Recurring Template Pattern)
template <typename Derived>
struct Counter {
    static inline int count = 0;
    Counter() { ++count; }
    void ping() { static_cast<Derived*>(this)->impl(); }
};

struct Worker : Counter<Worker> {
    void impl() { std::cout << "Worker #" << count << "\n"; }
};

// SFINAE + Variadic Template
template <typename T, typename = std::enable_if_t<std::is_arithmetic_v<T>>>
auto smart_sum(T first) {
    return first;
}

template <typename T, typename... Args,
          typename = std::enable_if_t<std::is_arithmetic_v<T>>>
auto smart_sum(T first, Args... rest) {
    return first + smart_sum(rest...);
}

int main() {
    Worker w1, w2;
    w2.ping();
    std::cout << "Toplam: " << smart_sum(1, 2.5, 3L, 4.5f) << "\n";
    return 0;
}
