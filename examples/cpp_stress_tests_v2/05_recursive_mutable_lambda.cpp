#include <iostream>
#include <functional>
#include <vector>

int main() {
    int multiplier = 2;
    std::vector<int> log;

    std::function<int(int)> compute = [=, &log, &compute](int n) mutable -> int {
        if (n <= 0) return 0;
        multiplier += 1; // Kendi kopyasini degistiriyor
        log.push_back(n * multiplier);
        return n * multiplier + compute(n - 1);
    };

    int result = compute(3);
    std::cout << "Sonuc: " << result
              << " | Dis multiplier: " << multiplier
              << " | Log boyutu: " << log.size() << "\n";
    return 0;
}
