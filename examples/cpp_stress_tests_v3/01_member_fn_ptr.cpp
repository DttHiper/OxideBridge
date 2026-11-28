#include <iostream>

struct Base {
    int factor;
    Base(int f) : factor(f) {}
    virtual int apply(int x) const { return x * factor; }
    int add(int x) const { return x + factor; }
    virtual ~Base() = default;
};

struct Derived : Base {
    Derived(int f) : Base(f) {}
    int apply(int x) const override { return x * factor + 100; }
};

int run_member(const Base* obj, int (Base::*fn)(int) const, int val) {
    return (obj->*fn)(val);
}

int main() {
    Derived d(3);
    int (Base::*f1)(int) const = &Base::apply; // Virtual uye isaretcisi
    int (Base::*f2)(int) const = &Base::add;   // Normal uye isaretcisi

    std::cout << run_member(&d, f1, 5) << " " << run_member(&d, f2, 5) << "\n";
    return 0;
}
