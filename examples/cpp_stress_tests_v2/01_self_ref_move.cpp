#include <iostream>
#include <cstring>
#include <utility>

struct Buffer {
    char data[32];
    char* cursor;

    Buffer(const char* text) {
        std::strncpy(data, text, 31);
        data[31] = '\0';
        cursor = data + 2; // Kendi ic alanini isaret ediyor
    }

    Buffer(Buffer&& other) noexcept {
        std::memcpy(data, other.data, 32);
        std::ptrdiff_t offset = other.cursor - other.data;
        cursor = data + offset; // Tasininca pointer yeniden hesaplaniyor
        other.cursor = nullptr;
    }

    const char* read() const { return cursor ? cursor : ""; }
};

Buffer make_buffer() {
    Buffer b("MerhabaRust");
    return b;
}

int main() {
    Buffer a = make_buffer();
    Buffer b = std::move(a);
    b.data[2] = 'X';
    std::cout << b.read() << "\n";
    return 0;
}
