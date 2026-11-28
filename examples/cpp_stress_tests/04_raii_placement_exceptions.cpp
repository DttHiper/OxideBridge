#include <iostream>
#include <new>
#include <stdexcept>

struct Resource {
    int id;
    Resource(int i) : id(i) {
        std::cout << "Acildi: " << id << "\n";
        if (id < 0) throw std::runtime_error("Negatif ID!");
    }
    ~Resource() { std::cout << "Kapandi: " << id << "\n"; }
};

int main() {
    alignas(Resource) unsigned char buffer[sizeof(Resource)];
    Resource* r = nullptr;

    try {
        Resource guard(1);
        r = new (buffer) Resource(2); // Placement new
        Resource fail(-1);            // Stack unwinding tetikler
    } catch (const std::exception& e) {
        std::cout << "Hata yakalandi: " << e.what() << "\n";
    }

    if (r) {
        r->~Resource(); // Manuel destructor cagrisi
    }
    return 0;
}
