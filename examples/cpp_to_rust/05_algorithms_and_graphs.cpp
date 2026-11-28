#include <iostream>
#include <vector>
#include <algorithm>

int binary_search_idx(const std::vector<int>& arr, int target) {
    int low = 0;
    int high = static_cast<int>(arr.size()) - 1;
    while (low <= high) {
        int mid = low + (high - low) / 2;
        if (arr[mid] == target) {
            return mid;
        } else if (arr[mid] < target) {
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    return -1;
}

int knapsack(int capacity, const std::vector<int>& weights, const std::vector<int>& values) {
    size_t n = weights.size();
    std::vector<int> dp(capacity + 1, 0);
    for (size_t i = 0; i < n; i++) {
        int w = weights[i];
        int v = values[i];
        int c = capacity;
        while (c >= w) {
            dp[c] = std::max(dp[c], dp[c - w] + v);
            c--;
        }
    }
    return dp[capacity];
}

int main() {
    std::vector<int> arr = {2, 5, 8, 12, 16, 23, 38, 56, 72, 91};
    std::cout << "idx(23) = " << binary_search_idx(arr, 23) << "\n";
    std::cout << "idx(40) = " << binary_search_idx(arr, 40) << "\n";

    std::vector<int> weights = {1, 3, 4, 5};
    std::vector<int> values = {1, 4, 5, 7};
    std::cout << "knapsack(7) = " << knapsack(7, weights, values) << "\n";
    return 0;
}
