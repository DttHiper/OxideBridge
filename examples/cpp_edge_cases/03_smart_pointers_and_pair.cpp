#include <iostream>
#include <memory>
#include <utility>
#include <string>

struct Item {
    int id;
    int price;
    Item(int id, int price) : id(id), price(price) {}
    int total(int qty) const { return price * qty; }
};

std::pair<int, int> min_max(int a, int b) {
    if (a < b) return std::make_pair(a, b);
    return std::make_pair(b, a);
}

int main() {
    std::unique_ptr<Item> u = std::make_unique<Item>(1, 25);
    std::shared_ptr<Item> s = std::make_shared<Item>(2, 40);
    std::cout << "u=" << u->total(3) << " s=" << s->total(2) << "\n";

    std::pair<int, int> p = min_max(42, 17);
    auto [lo, hi] = min_max(99, 12);
    std::cout << "p=(" << p.first << "," << p.second << ") bind=(" << lo << "," << hi << ")\n";
    return 0;
}
