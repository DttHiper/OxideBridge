#include <iostream>
#include <span>
#include <string>
#include <string_view>
#include <vector>

int sum_slice(std::span<const int> nums) {
    int total = 0;
    for (int n : nums) {
        total += n;
    }
    return total;
}

int count_prefix(const std::vector<int>& nums, int limit) {
    int cnt = 0;
    for (int n : nums) {
        if (n <= limit) {
            cnt++;
        }
    }
    return cnt;
}

std::string_view pick_longer(std::string_view a, std::string_view b) {
    if (a.size() >= b.size()) {
        return a;
    }
    return b;
}

std::string normalize_tag(const std::string& tag) {
    if (tag.empty()) {
        return "default";
    }
    return tag;
}

int main() {
    std::vector<int> vals = {3, 7, 12, 20};
    std::cout << "sum=" << sum_slice(vals) << "\n";
    std::cout << "cnt=" << count_prefix(vals, 10) << "\n";
    std::cout << "longer=" << pick_longer("rust", "oxidebridge") << "\n";
    std::cout << "tag1=" << normalize_tag("") << " tag2=" << normalize_tag("v1.4") << "\n";
    return 0;
}
