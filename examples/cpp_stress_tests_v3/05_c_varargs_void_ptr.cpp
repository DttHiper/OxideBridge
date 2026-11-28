#include <iostream>
#include <cstdarg>

using Callback = void(*)(int, void*);

void process_all(Callback cb, void* ctx, int count, ...) {
    va_list args;
    va_start(args, count);
    for (int i = 0; i < count; ++i) {
        int val = va_arg(args, int);
        cb(val, ctx);
    }
    va_end(args);
}

struct Acc {
    int total = 0;
    int weight = 2;
};

void accumulate(int v, void* ctx) {
    auto* acc = static_cast<Acc*>(ctx);
    acc->total += v * acc->weight;
}

int main() {
    Acc state;
    process_all(accumulate, &state, 4, 10, 20, 30, 5);
    std::cout << "Sonuc: " << state.total << "\n";
    return 0;
}
