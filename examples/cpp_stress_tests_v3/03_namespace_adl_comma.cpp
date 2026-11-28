#include <iostream>

namespace Math {
    struct Num {
        int v;
        Num(int x) : v(x) {}               // Implicit: int -> Num
        operator int() const { return v; } // Implicit: Num -> int
    };

    Num operator,(Num a, Num b) {
        return Num(a.v * 10 + b.v);
    }

    int combine(Num a, Num b) {
        return a.v + b.v;
    }
}

int main() {
    Math::Num a = 4;
    Math::Num b = 7;
    Math::Num c = (a, b);  // Overloaded comma operator
    int x = c;             // Implicit operator int()
    int y = combine(c, 3); // ADL + implicit int -> Num
    std::cout << x << " " << y << "\n";
    return 0;
}
