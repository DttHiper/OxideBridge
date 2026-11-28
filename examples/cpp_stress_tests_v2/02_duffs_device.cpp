#include <iostream>

void duff_copy(int* to, const int* from, int count) {
    int n = (count + 3) / 4;
    switch (count % 4) {
        case 0: do { *to++ = *from++;
        case 3:      *to++ = *from++;
        case 2:      *to++ = *from++;
        case 1:      *to++ = *from++;
                } while (--n > 0);
    }
}

int main() {
    int src[6] = {10, 20, 30, 40, 50, 60};
    int dst[6] = {0};
    duff_copy(dst, src, 6);
    for (int x : dst) std::cout << x << " ";
    std::cout << "\n";
    return 0;
}
