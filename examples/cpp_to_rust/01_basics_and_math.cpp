#include <iostream>
#include <iomanip>

int add(int a, int b) {
    return a + b;
}

double rect_perimeter(double w, double h) {
    return 2.0 * (w + h);
}

bool is_multiple(int n, int k) {
    return n % k == 0;
}

int main() {
    int a = 18;
    int b = 24;
    int sum = add(a, b);
    double ratio = static_cast<double>(b) / static_cast<double>(a);

    std::cout << "sum = " << sum << std::endl;
    std::cout << "perim = " << std::fixed << std::setprecision(2) << rect_perimeter(3.5, 4.5) << std::endl;
    std::cout << "ratio = " << std::fixed << std::setprecision(3) << ratio << std::endl;
    std::cout << "mult(24, 6) = " << std::boolalpha << is_multiple(b, 6) << std::endl;
    return 0;
}
