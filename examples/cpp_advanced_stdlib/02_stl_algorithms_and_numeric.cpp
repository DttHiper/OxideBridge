#include <iostream>
#include <vector>
#include <numeric>
#include <algorithm>

int main() {
    std::vector<int> v(5, 0);
    std::iota(v.begin(), v.end(), 1); // 1, 2, 3, 4, 5

    int total = std::accumulate(v.begin(), v.end(), 0);
    int evens = std::count_if(v.begin(), v.end(), [](int x) { return x % 2 == 0; });
    bool any_gt4 = std::any_of(v.begin(), v.end(), [](int x) { return x > 4; });
    bool all_pos = std::all_of(v.begin(), v.end(), [](int x) { return x > 0; });
    int mn = *std::min_element(v.begin(), v.end());
    int mx = *std::max_element(v.begin(), v.end());

    std::cout << "sum=" << total << " evens=" << evens
              << " gt4=" << std::boolalpha << any_gt4
              << " pos=" << all_pos << " min=" << mn << " max=" << mx << "\n";
    return 0;
}
