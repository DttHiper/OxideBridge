#include <iostream>

#define OP_LIST \
    X(add, +)   \
    X(sub, -)   \
    X(mul, *)

#define X(name, sym) \
    int op_##name(int a, int b) { return a sym b; }
OP_LIST
#undef X

typedef int (*OpFunc)(int, int);

int main() {
    OpFunc table[] = {
        #define X(name, sym) op_##name,
        OP_LIST
        #undef X
    };

    const char* names[] = {
        #define X(name, sym) #name,
        OP_LIST
        #undef X
    };

    for (int i = 0; i < 3; ++i) {
        std::cout << names[i] << ": " << table[i](10, 4) << "\n";
    }
    return 0;
}
