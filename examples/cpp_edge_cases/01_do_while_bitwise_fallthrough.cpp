#include <iostream>

int main() {
    int count = 0;
    int acc = 1;
    do {
        acc *= 2;
        count++;
    } while (count < 5);

    int mask = 0x0F;
    mask |= 0x30;
    mask &= 0x3A;
    mask ^= 0x02;
    mask <<= 1;
    mask >>= 1;

    int group_sum = 0;
    for (int i = 1; i <= 5; ++i) {
        switch (i) {
            case 1:
            case 2:
                group_sum += 10;
                break;
            case 3:
            case 4:
                group_sum += 100;
                break;
            default:
                group_sum += 1000;
                break;
        }
    }

    std::cout << "acc=" << acc << " mask=0x" << std::hex << mask << std::dec << " sum=" << group_sum << "\n";
    return 0;
}
