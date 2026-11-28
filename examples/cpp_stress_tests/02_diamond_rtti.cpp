#include <iostream>

class Base {
public:
    int id;
    Base(int i) : id(i) {}
    virtual void speak() const { std::cout << "Base: " << id << "\n"; }
    virtual ~Base() = default;
};

class Left : virtual public Base {
public:
    Left(int i) : Base(i) {}
    void speak() const override { std::cout << "Left: " << id << "\n"; }
};

class Right : virtual public Base {
public:
    Right(int i) : Base(i) {}
    void speak() const override { std::cout << "Right: " << id << "\n"; }
};

class Diamond : public Left, public Right {
public:
    Diamond(int i) : Base(i), Left(i), Right(i) {}
    void speak() const override { std::cout << "Diamond: " << id << "\n"; }
};

void inspect(Base* b) {
    b->speak();
    if (auto* d = dynamic_cast<Diamond*>(b)) {
        std::cout << "RTTI onaylandi, id: " << d->id << "\n";
    }
}

int main() {
    Diamond d(42);
    inspect(&d);
    return 0;
}
