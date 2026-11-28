#include <iostream>
#include <vector>
#include <string>
#include <unordered_map>
#include <algorithm>

int main() {
    std::vector<int> nums = {15, 3, 27, 9, 42, 11};
    nums.push_back(5);
    std::sort(nums.begin(), nums.end());

    std::cout << "sorted first=" << nums[0] << " last=" << nums[nums.size() - 1] << "\n";
    std::reverse(nums.begin(), nums.end());
    std::cout << "reversed first=" << nums[0] << "\n";

    int sum = 0;
    for (const auto& x : nums) {
        sum += x;
    }
    std::cout << "sum=" << sum << "\n";

    std::unordered_map<std::string, int> counts;
    counts["rust"] = 10;
    counts["cpp"] = 20;
    std::cout << "rust=" << counts["rust"] << " has_cpp=" << std::boolalpha << (counts.count("cpp") > 0) << "\n";
    return 0;
}
