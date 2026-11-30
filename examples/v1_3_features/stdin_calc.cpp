#include <iostream>
#include <string>

int main() {
    int x = 0;
    if (std::cin >> x) {
        if (x > 0) {
            std::cout << "POS:" << x << "\n";
        } else if (x < 0) {
            std::cout << "NEG:" << x << "\n";
        } else {
            std::cout << "ZERO\n";
        }
        return 0;
    }
    std::cout << "EMPTY\n";
    return 0;
}
