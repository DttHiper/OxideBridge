#include <iostream>

struct Vec2 {
    int x;
    int y;

    Vec2(int x, int y) : x(x), y(y) {}

    Vec2 operator+(const Vec2& o) const {
        return Vec2(x + o.x, y + o.y);
    }

    Vec2 operator-(const Vec2& o) const {
        return Vec2(x - o.x, y - o.y);
    }

    Vec2 operator*(int s) const {
        return Vec2(x * s, y * s);
    }

    bool operator==(const Vec2& o) const {
        return x == o.x && y == o.y;
    }
};

int main() {
    Vec2 a(3, 4);
    Vec2 b(1, 2);
    Vec2 c = a + b;
    Vec2 d = a - b;
    Vec2 e = b * 3;
    std::cout << "c=(" << c.x << "," << c.y << ") d=(" << d.x << "," << d.y << ") e=(" << e.x << "," << e.y << ")\n";
    std::cout << "eq=" << std::boolalpha << (c == Vec2(4, 6)) << "\n";
    return 0;
}
