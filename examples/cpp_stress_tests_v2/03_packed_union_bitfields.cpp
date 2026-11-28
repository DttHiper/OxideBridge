#include <iostream>
#include <cstdint>

#pragma pack(push, 1)
union Packet {
    uint32_t raw;
    struct {
        uint32_t version : 4;
        uint32_t flags   : 4;
        uint32_t length  : 8;
        uint32_t payload : 16;
    } fields;
};
#pragma pack(pop)

void print_val(const uint32_t& ref) {
    std::cout << "Raw: 0x" << std::hex << ref << std::dec << "\n";
}

int main() {
    Packet p{};
    p.fields.version = 3;
    p.fields.flags = 0xA;
    p.fields.length = 25;
    p.fields.payload = 0x1234;

    std::cout << "Size: " << sizeof(Packet) << "\n";
    std::cout << "Len: " << p.fields.length << "\n";
    print_val(p.raw);
    return 0;
}
