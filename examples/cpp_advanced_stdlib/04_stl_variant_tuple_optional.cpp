#include <iostream>
#include <variant>
#include <tuple>
#include <optional>
#include <string>

std::optional<int> safe_div(int a, int b) {
    if (b == 0) return std::nullopt;
    return std::make_optional(a / b);
}

int main() {
    std::variant<int, double, std::string> v = 42;
    std::cout << "is_int=" << std::boolalpha << std::holds_alternative<int>(v)
              << " val=" << std::get<int>(v) << "\n";

    v = std::string("merhaba");
    std::cout << "is_str=" << std::holds_alternative<std::string>(v)
              << " val=" << std::get<std::string>(v) << "\n";

    auto t = std::make_tuple(10, 2.5, std::string("tuple"));
    std::cout << "tup=" << std::get<0>(t) << "," << std::get<1>(t) << "," << std::get<2>(t) << "\n";

    std::cout << "div1=" << safe_div(20, 4).value_or(-1)
              << " div2=" << safe_div(20, 0).value_or(-1) << "\n";
    return 0;
}
