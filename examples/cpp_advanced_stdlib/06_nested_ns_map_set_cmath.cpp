#include <iostream>
#include <map>
#include <unordered_set>
#include <cmath>
#include <string>

namespace Outer {
    namespace Inner {
        double hyp(double a, double b) {
            return std::sqrt(std::pow(a, 2.0) + std::pow(b, 2.0));
        }
    }
}

int main() {
    std::map<std::string, int> scores;
    scores["ali"] = 90;
    scores["veli"] = 85;
    scores["zeynep"] = 98;

    for (const auto& [k, v] : scores) {
        std::cout << k << "=" << v << " ";
    }
    std::cout << "\n";

    std::unordered_set<int> us = {1, 2, 3};
    us.insert(4);
    std::cout << "uset=" << us.size()
              << " hyp=" << Outer::Inner::hyp(3.0, 4.0)
              << " floor=" << std::floor(3.9) << "\n";
    return 0;
}
