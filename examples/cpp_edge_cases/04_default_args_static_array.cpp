#include <iostream>
#include <array>

int power(int base, int exp = 2) {
    int res = 1;
    for (int i = 0; i < exp; ++i) {
        res *= base;
    }
    return res;
}

int next_id() {
    static int counter = 100;
    counter++;
    return counter;
}

int main() {
    std::cout << "p5=" << power(5) << " p2_4=" << power(2, 4) << "\n";
    std::cout << "ids=" << next_id() << "," << next_id() << "," << next_id() << "\n";

    std::array<int, 4> arr;
    arr.fill(7);
    arr[2] = 99;
    int s = 0;
    for (int v : arr) s += v;
    std::cout << "arr_sum=" << s << " len=" << arr.size() << "\n";
    return 0;
}
