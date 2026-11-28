#include <iostream>

int gcd(int a, int b) {
    while (b != 0) {
        int tmp = b;
        b = a % b;
        a = tmp;
    }
    return a;
}

int fib(int n) {
    if (n <= 1) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

bool is_prime(int n) {
    if (n < 2) {
        return false;
    }
    for (int d = 2; d * d <= n; d++) {
        if (n % d == 0) {
            return false;
        }
    }
    return true;
}

void describe_day(int day) {
    switch (day) {
        case 1:
            std::cout << "Monday\n";
            break;
        case 5:
            std::cout << "Friday\n";
            break;
        default:
            std::cout << "Other\n";
            break;
    }
}

int main() {
    std::cout << "gcd(48, 18) = " << gcd(48, 18) << "\n";
    std::cout << "fib(10) = " << fib(10) << "\n";

    int primes = 0;
    for (int i = 1; i <= 25; i++) {
        if (is_prime(i)) {
            primes++;
        }
    }
    std::cout << "primes <= 25: " << primes << "\n";

    describe_day(1);
    describe_day(5);
    describe_day(3);
    return 0;
}
