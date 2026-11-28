#include <iostream>
#include <vector>
#include <algorithm>

int main() {
    auto square = [](int x) { return x * x; };
    std::cout << "sq(6)=" << square(6) << "\n";

    std::vector<int> v = {4, 1, 9, 2, 7, 5};
    std::sort(v.begin(), v.end(), [](int a, int b) { return a > b; });

    for (size_t i = 0; i < v.size(); ++i) {
        if (i > 0) std::cout << ",";
        std::cout << v[i];
    }
    std::cout << "\n";
    return 0;
}
