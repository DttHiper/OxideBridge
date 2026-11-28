#include <iostream>
#include <vector>

enum class Status {
    Active,
    Paused,
    Stopped
};

class Counter {
public:
    int value;
    int step;

    Counter(int value, int step) : value(value), step(step) {}

    void increment() {
        this->value += this->step;
    }

    int get_value() const {
        return this->value;
    }
};

void print_status(Status s) {
    switch (s) {
        case Status::Active:
            std::cout << "Status: Active\n";
            break;
        case Status::Paused:
            std::cout << "Status: Paused\n";
            break;
        case Status::Stopped:
            std::cout << "Status: Stopped\n";
            break;
    }
}

int main() {
    Counter c(10, 5);
    c.increment();
    c.increment();
    std::cout << "counter = " << c.get_value() << "\n";

    std::vector<Counter> list;
    list.push_back(Counter(1, 2));
    list.push_back(Counter(100, 10));
    std::cout << "list len = " << list.size() << " first = " << list[0].get_value() << "\n";

    print_status(Status::Active);
    print_status(Status::Stopped);
    return 0;
}
